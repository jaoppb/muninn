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

/// The full values of a card, the record of both registering and editing it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CreditCardV1 {
    name: String,
    issuer: String,
    limit: MoneyV1,
    closing_day: u8,
    due_day: u8,
}

fn values(details: &CardDetails) -> Result<Vec<u8>, serde_json::Error> {
    let limit = details.limit().money();
    serde_json::to_vec(&CreditCardV1 {
        name: details.name().as_str().to_owned(),
        issuer: details.issuer().as_str().to_owned(),
        limit: MoneyV1 {
            minor_units: limit.minor_units(),
            currency: limit.currency().code().to_owned(),
        },
        closing_day: details.cycle().closing().get(),
        due_day: details.cycle().due().get(),
    })
}

fn details(json: &[u8]) -> Result<CardDetails, Cause> {
    let record: CreditCardV1 = serde_json::from_slice(json)?;
    let labels = CardLabels::new(
        CardName::parse(&record.name)?,
        Issuer::parse(&record.issuer)?,
    );
    let currency = record.limit.currency.parse()?;
    let limit = CreditLimit::new(Money::new(record.limit.minor_units, currency))?;
    let closing = DayOfMonth::new(record.closing_day.into())?;
    let cycle = Cycle::new(closing, DayOfMonth::new(record.due_day.into())?);
    Ok(CardDetails::new(labels, limit, cycle))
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
