//! The stored JSON of the card events. One wire struct per released version, never changed.

use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{
    CardDetails, CardEvent, CardLabels, CardName, CreditLimit, Cycle, DayOfMonth, Issuer,
};

pub(super) const REGISTERED: &str = "cards.CreditCardRegistered";
pub(super) const EDITED: &str = "cards.CreditCardEdited";
pub(super) const ARCHIVED: &str = "cards.CreditCardArchived";

/// The stored types of the card events: registered, edited and archived.
pub const EVENT_TYPES: [&str; 3] = [REGISTERED, EDITED, ARCHIVED];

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

fn values(details: &CardDetails) -> Result<Vec<u8>, serde_json::Error> {
    let limit = details.limit().money();
    serde_json::to_vec(&CreditCardV1 {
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
    })
}

fn record(json: &[u8]) -> Result<CreditCardV1, Cause> {
    let record: CreditCardV1 = serde_json::from_slice(json)?;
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

fn details(json: &[u8]) -> Result<CardDetails, Cause> {
    let record = record(json)?;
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

/// The codec of [`CardEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct CardCodec;

impl EventCodec<CardEvent> for CardCodec {
    fn encode(&self, event: &CardEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            CardEvent::Registered(details) => (REGISTERED, values(details)?),
            CardEvent::Edited(details) => (EDITED, values(details)?),
            CardEvent::Archived => (ARCHIVED, serde_json::to_vec(&Map::new())?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<CardEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (REGISTERED, 1) => Ok(CardEvent::Registered(details(json)?)),
            (EDITED, 1) => Ok(CardEvent::Edited(details(json)?)),
            (ARCHIVED, 1) => decode_archived(json),
            _ => Err("unknown card event".into()),
        }
    }
}
