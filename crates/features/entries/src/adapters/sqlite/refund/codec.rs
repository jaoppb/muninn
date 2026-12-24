//! The stored JSON of the refund events. One wire struct per released version, never changed.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::{InstallmentRefund, Money};
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};

use crate::domain::{
    Amount, CardId, Note, RefundDetails, RefundEvent, RefundId, RefundTerms, Registration,
};

const REGISTERED: &str = "entries.RefundRegistered";
const AMENDED: &str = "entries.RefundAmended";
const VOIDED: &str = "entries.RefundVoided";

/// The stored types of the refund events: registered, amended and voided.
pub const REFUND_TYPES: [&str; 3] = [REGISTERED, AMENDED, VOIDED];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

#[derive(Serialize, Deserialize)]
struct DaysV1 {
    date: String,
    posted_on: String,
}

#[derive(Serialize, Deserialize)]
struct DetailsV1 {
    value: MoneyV1,
    #[serde(flatten)]
    days: DaysV1,
    installment_refund: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct RegisteredV1 {
    refund_id: String,
    card_id: String,
    #[serde(flatten)]
    details: DetailsV1,
}

#[derive(Serialize, Deserialize)]
struct AmendedV1 {
    refund_id: String,
    #[serde(flatten)]
    details: DetailsV1,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VoidedV1 {
    refund_id: String,
}

fn stored(details: &RefundDetails) -> DetailsV1 {
    let money = details.amount().money();
    DetailsV1 {
        value: MoneyV1 {
            minor_units: money.minor_units(),
            currency: money.currency().code().to_owned(),
        },
        days: DaysV1 {
            date: details.date().to_string(),
            posted_on: details.posted().to_string(),
        },
        installment_refund: details.terms().rule().code().to_owned(),
        note: details.terms().note().map(|note| note.as_str().to_owned()),
    }
}

fn read(record: DetailsV1) -> Result<RefundDetails, Cause> {
    let currency = record.value.currency.parse()?;
    let amount = Amount::new(Money::new(record.value.minor_units, currency))?;
    let rule = InstallmentRefund::parse(&record.installment_refund);
    let rule = rule.ok_or("unknown installment refund")?;
    let note = record.note.map(|text| Note::parse(&text)).transpose()?;
    let terms = RefundTerms::new(rule, note.flatten());
    let details = RefundDetails::new(amount, record.days.date.parse()?, terms);
    Ok(details.posted_on(record.days.posted_on.parse()?))
}

fn refund_id(text: &str) -> Result<RefundId, Cause> {
    Ok(RefundId::from(Uuid::parse_str(text)?))
}

fn registered(registration: &Registration) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&RegisteredV1 {
        refund_id: registration.refund_id().to_string(),
        card_id: registration.card().to_string(),
        details: stored(registration.details()),
    })
}

fn amended(refund: RefundId, details: &RefundDetails) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&AmendedV1 {
        refund_id: refund.to_string(),
        details: stored(details),
    })
}

fn voided(refund: RefundId) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&VoidedV1 {
        refund_id: refund.to_string(),
    })
}

fn decode_registered(json: &[u8]) -> Result<RefundEvent, Cause> {
    let record: RegisteredV1 = serde_json::from_slice(json)?;
    let card = CardId::from(Uuid::parse_str(&record.card_id)?);
    let registration =
        Registration::new(refund_id(&record.refund_id)?, card, read(record.details)?);
    Ok(RefundEvent::Registered(registration))
}

fn decode_amended(json: &[u8]) -> Result<RefundEvent, Cause> {
    let record: AmendedV1 = serde_json::from_slice(json)?;
    let refund = refund_id(&record.refund_id)?;
    Ok(RefundEvent::Amended(refund, read(record.details)?))
}

fn decode_voided(json: &[u8]) -> Result<RefundEvent, Cause> {
    let record: VoidedV1 = serde_json::from_slice(json)?;
    refund_id(&record.refund_id).map(RefundEvent::Voided)
}

/// The codec of [`RefundEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct RefundCodec;

impl EventCodec<RefundEvent> for RefundCodec {
    fn encode(&self, event: &RefundEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            RefundEvent::Registered(registration) => (REGISTERED, registered(registration)?),
            RefundEvent::Amended(refund, details) => (AMENDED, amended(*refund, details)?),
            RefundEvent::Voided(refund) => (VOIDED, voided(*refund)?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<RefundEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (REGISTERED, 1) => decode_registered(json),
            (AMENDED, 1) => decode_amended(json),
            (VOIDED, 1) => decode_voided(json),
            _ => Err("unknown refund event".into()),
        }
    }
}
