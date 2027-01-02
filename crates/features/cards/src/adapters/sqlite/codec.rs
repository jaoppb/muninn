//! The stored JSON of the card events. One wire struct per released version, never changed.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::color_codec::{decode_tinted, read_color, tinted};
use super::refund_codec::{decode_ruled, read_rule, ruled, stored_rule};
use crate::domain::{
    BankId, CardBank, CardDetails, CardEvent, CardLabels, CardName, CreditLimit, Cycle, DayOfMonth,
    LastFour, ProductKey, Registration, Revision,
};

pub(super) const REGISTERED: &str = "cards.CreditCardRegistered";
pub(super) const EDITED: &str = "cards.CreditCardEdited";
pub(super) const ARCHIVED: &str = "cards.CreditCardArchived";
pub(super) const REDRAWN: &str = "cards.CreditCardIconChanged";
pub(super) const TINTED: &str = "cards.CreditCardColorChanged";
pub(super) const RULED: &str = "cards.CreditCardInstallmentRefundChanged";

/// The stored types of the card events: registered, edited, archived, icon changed, color changed
/// and installment refund changed.
pub const EVENT_TYPES: [&str; 6] = [REGISTERED, EDITED, ARCHIVED, REDRAWN, TINTED, RULED];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

#[derive(Serialize, Deserialize)]
struct LabelsV1 {
    name: String,
    bank_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    product: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_four: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct DaysV1 {
    closing_day: u8,
    due_day: u8,
}

/// The full values of a card, the record of both registering and editing it. `flatten` rules
/// out `deny_unknown_fields`, so what is left over is collected and refused.
#[derive(Serialize, Deserialize)]
struct CreditCardV1 {
    #[serde(flatten)]
    labels: LabelsV1,
    limit: MoneyV1,
    #[serde(flatten)]
    days: DaysV1,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

/// An edit since version 2, which states the day it was made.
#[derive(Serialize, Deserialize)]
struct EditedV2 {
    set_on: String,
    #[serde(flatten)]
    card: CreditCardV1,
}

/// A registration is the values of a card and what was picked for it, if anything.
#[derive(Serialize, Deserialize)]
struct RegisteredV1 {
    #[serde(flatten)]
    card: CreditCardV1,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    installment_refund: Option<String>,
}

/// Nothing in it means no icon.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IconChangedV1 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
}

fn owned(icon: Icon) -> String {
    icon.key().to_owned()
}

fn read(icon: Option<String>) -> Result<Option<Icon>, Cause> {
    Ok(icon.map(|key| Icon::parse(&key)).transpose()?)
}

fn labelled(details: &CardDetails) -> LabelsV1 {
    let bank = details.bank();
    LabelsV1 {
        name: details.name().as_str().to_owned(),
        bank_id: bank.bank_id().to_string(),
        product: bank.product().map(|key| key.as_str().to_owned()),
        last_four: bank.last_four().map(|digits| digits.as_str().to_owned()),
    }
}

fn stored(details: &CardDetails) -> CreditCardV1 {
    let limit = details.limit().money();
    CreditCardV1 {
        labels: labelled(details),
        limit: MoneyV1 {
            minor_units: limit.minor_units(),
            currency: limit.currency().code().to_owned(),
        },
        days: DaysV1 {
            closing_day: details.cycle().closing().get(),
            due_day: details.cycle().due().get(),
        },
        unknown: Map::new(),
    }
}

fn registered(registration: &Registration) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&RegisteredV1 {
        icon: registration.icon().map(owned),
        color: registration.color().map(|color| color.key().to_owned()),
        card: stored(registration.details()),
        installment_refund: stored_rule(registration.installment_refund()),
    })
}

fn checked(record: CreditCardV1) -> Result<CreditCardV1, Cause> {
    record
        .unknown
        .is_empty()
        .then_some(record)
        .ok_or_else(|| "the event holds an unknown field".into())
}

fn cycle(days: &DaysV1) -> Result<Cycle, Cause> {
    let closing = DayOfMonth::new(days.closing_day.into())?;
    Ok(Cycle::new(closing, DayOfMonth::new(days.due_day.into())?))
}

fn labels(record: &LabelsV1) -> Result<CardLabels, Cause> {
    let bank_id = BankId::from(Uuid::parse_str(&record.bank_id)?);
    let product = record.product.as_deref().map(ProductKey::parse);
    let digits = record.last_four.as_deref().map(LastFour::parse);
    let bank = CardBank::new(bank_id).as_product(product.transpose()?);
    let name = CardName::parse(&record.name)?;
    Ok(CardLabels::new(name, bank.ending(digits.transpose()?)))
}

fn details(record: CreditCardV1) -> Result<CardDetails, Cause> {
    let record = checked(record)?;
    let labels = labels(&record.labels)?;
    let currency = record.limit.currency.parse()?;
    let limit = CreditLimit::new(Money::new(record.limit.minor_units, currency))?;
    Ok(CardDetails::new(labels, limit, cycle(&record.days)?))
}

/// Archiving records nothing: its record is the empty object.
fn decode_archived(json: &[u8]) -> Result<CardEvent, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(CardEvent::Archived)
        .ok_or_else(|| "the event holds no field".into())
}

fn decode_registered(json: &[u8]) -> Result<CardEvent, Cause> {
    let record: RegisteredV1 = serde_json::from_slice(json)?;
    let registration = Registration::from(details(record.card)?);
    let registration = registration.drawn(read(record.icon)?);
    let registration = registration.tinted(read_color(record.color)?);
    let registration = registration.refunding(read_rule(record.installment_refund)?);
    Ok(CardEvent::Registered(registration))
}

/// An edit without a stated day keeps the first version of the record.
fn edited(revision: &Revision) -> Result<EncodedEvent, serde_json::Error> {
    let card = stored(revision.details());
    let Some(day) = revision.stated_day() else {
        return Ok(EncodedEvent::new(EDITED, 1, serde_json::to_vec(&card)?));
    };
    let set_on = day.to_string();
    let json = serde_json::to_vec(&EditedV2 { set_on, card })?;
    Ok(EncodedEvent::new(EDITED, 2, json))
}

fn decode_edited(json: &[u8]) -> Result<CardEvent, Cause> {
    let record = serde_json::from_slice(json)?;
    Ok(CardEvent::Edited(Revision::new(details(record)?)))
}

fn decode_edited_on(json: &[u8]) -> Result<CardEvent, Cause> {
    let record: EditedV2 = serde_json::from_slice(json)?;
    let revision = Revision::new(details(record.card)?);
    Ok(CardEvent::Edited(revision.dated(record.set_on.parse()?)))
}

fn decode_redrawn(json: &[u8]) -> Result<CardEvent, Cause> {
    let record: IconChangedV1 = serde_json::from_slice(json)?;
    read(record.icon).map(CardEvent::IconChanged)
}

fn redrawn(icon: Option<Icon>) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&IconChangedV1 {
        icon: icon.map(owned),
    })
}

/// The codec of [`CardEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct CardCodec;

impl EventCodec<CardEvent> for CardCodec {
    fn encode(&self, event: &CardEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            CardEvent::Registered(registration) => (REGISTERED, registered(registration)?),
            CardEvent::Edited(revision) => return Ok(edited(revision)?),
            CardEvent::IconChanged(icon) => (REDRAWN, redrawn(*icon)?),
            CardEvent::ColorChanged(color) => (TINTED, tinted(*color)?),
            CardEvent::Archived => (ARCHIVED, serde_json::to_vec(&Map::new())?),
            CardEvent::InstallmentRefundChanged(rule) => (RULED, ruled(*rule)?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<CardEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (REGISTERED, 1) => decode_registered(json),
            (EDITED, 1) => decode_edited(json),
            (EDITED, 2) => decode_edited_on(json),
            (REDRAWN, 1) => decode_redrawn(json),
            (TINTED, 1) => decode_tinted(json),
            (ARCHIVED, 1) => decode_archived(json),
            (RULED, 1) => decode_ruled(json),
            _ => Err("unknown card event".into()),
        }
    }
}
