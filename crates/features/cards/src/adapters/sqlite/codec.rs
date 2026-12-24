//! The stored JSON of the card events. One wire struct per released version, never changed.

use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{
    CardDetails, CardEvent, CardLabels, CardName, CreditLimit, Cycle, DayOfMonth, Issuer,
    Registration,
};

pub(super) const REGISTERED: &str = "cards.CreditCardRegistered";
pub(super) const EDITED: &str = "cards.CreditCardEdited";
pub(super) const ARCHIVED: &str = "cards.CreditCardArchived";
pub(super) const REDRAWN: &str = "cards.CreditCardIconChanged";

/// The stored types of the card events: registered, edited, archived and icon changed.
pub const EVENT_TYPES: [&str; 4] = [REGISTERED, EDITED, ARCHIVED, REDRAWN];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

#[derive(Serialize, Deserialize)]
struct LabelsV1 {
    name: String,
    issuer: String,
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

/// A registration is the values of a card and the icon picked for it, if any.
#[derive(Serialize, Deserialize)]
struct RegisteredV1 {
    #[serde(flatten)]
    card: CreditCardV1,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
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

fn stored(details: &CardDetails) -> CreditCardV1 {
    let limit = details.limit().money();
    CreditCardV1 {
        labels: LabelsV1 {
            name: details.name().as_str().to_owned(),
            issuer: details.issuer().as_str().to_owned(),
        },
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
        card: stored(registration.details()),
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

fn details(record: CreditCardV1) -> Result<CardDetails, Cause> {
    let record = checked(record)?;
    let name = CardName::parse(&record.labels.name)?;
    let labels = CardLabels::new(name, Issuer::parse(&record.labels.issuer)?);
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
    Ok(CardEvent::Registered(
        registration.drawn(read(record.icon)?),
    ))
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
            CardEvent::Edited(details) => (EDITED, serde_json::to_vec(&stored(details))?),
            CardEvent::IconChanged(icon) => (REDRAWN, redrawn(*icon)?),
            CardEvent::Archived => (ARCHIVED, serde_json::to_vec(&Map::new())?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<CardEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (REGISTERED, 1) => decode_registered(json),
            (EDITED, 1) => Ok(CardEvent::Edited(details(serde_json::from_slice(json)?)?)),
            (REDRAWN, 1) => decode_redrawn(json),
            (ARCHIVED, 1) => decode_archived(json),
            _ => Err("unknown card event".into()),
        }
    }
}
