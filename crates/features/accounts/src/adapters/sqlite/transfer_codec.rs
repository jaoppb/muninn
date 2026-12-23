//! The stored JSON of the transfer events. One wire struct per released version, never changed.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{
    Annotation, BankAccountId, Movement, Note, Route, TagId, TagSet, TransferAmount,
    TransferDetails, TransferEvent,
};

pub(super) const REGISTERED: &str = "accounts.TransferRegistered";
pub(super) const AMENDED: &str = "accounts.TransferAmended";
pub(super) const VOIDED: &str = "accounts.TransferVoided";

/// The stored types of the transfer events: registered, amended and voided.
pub const TRANSFER_TYPES: [&str; 3] = [REGISTERED, AMENDED, VOIDED];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

/// What moved, as stored.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MovementV1 {
    source_account_id: String,
    destination_account_id: String,
    value: MoneyV1,
    date: String,
}

/// The record of a registration and of an amendment.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TransferV1 {
    movement: MovementV1,
    note: Option<String>,
    tag_ids: Vec<String>,
}

impl From<&Movement> for MovementV1 {
    fn from(movement: &Movement) -> Self {
        let money = movement.amount().money();
        Self {
            source_account_id: movement.route().source().to_string(),
            destination_account_id: movement.route().destination().to_string(),
            value: MoneyV1 {
                minor_units: money.minor_units(),
                currency: money.currency().code().to_owned(),
            },
            date: movement.date().to_string(),
        }
    }
}

impl From<&TransferDetails> for TransferV1 {
    fn from(details: &TransferDetails) -> Self {
        let annotation = details.annotation();
        Self {
            movement: details.movement().into(),
            note: annotation.note().map(|note| note.as_str().to_owned()),
            tag_ids: annotation
                .tags()
                .iter()
                .map(|tag| tag.to_string())
                .collect(),
        }
    }
}

fn account(text: &str) -> Result<BankAccountId, Cause> {
    Ok(BankAccountId::from(Uuid::parse_str(text)?))
}

impl MovementV1 {
    fn movement(&self) -> Result<Movement, Cause> {
        let source = account(&self.source_account_id)?;
        let route = Route::new(source, account(&self.destination_account_id)?)?;
        let money = Money::new(self.value.minor_units, self.value.currency.parse()?);
        let amount = TransferAmount::new(money)?;
        Ok(Movement::new(route, amount, self.date.parse()?))
    }
}

impl TransferV1 {
    fn annotation(&self) -> Result<Annotation, Cause> {
        let note = self.note.as_deref().map(Note::parse).transpose()?;
        let tags = self.tag_ids.iter().map(|text| Uuid::parse_str(text));
        let tags = tags.collect::<Result<Vec<_>, _>>()?;
        let tags = TagSet::new(tags.into_iter().map(TagId::from))?;
        Ok(Annotation::new(note.flatten(), tags))
    }
}

fn details(json: &[u8]) -> Result<TransferDetails, Cause> {
    let record: TransferV1 = serde_json::from_slice(json)?;
    Ok(TransferDetails::new(
        record.movement.movement()?,
        record.annotation()?,
    ))
}

/// Voiding records nothing: its record is the empty object.
fn voided(json: &[u8]) -> Result<TransferEvent, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(TransferEvent::Voided)
        .ok_or_else(|| "the event holds no field".into())
}

/// The codec of [`TransferEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct TransferCodec;

impl EventCodec<TransferEvent> for TransferCodec {
    fn encode(&self, event: &TransferEvent) -> Result<EncodedEvent, Cause> {
        let record = |details| serde_json::to_vec(&TransferV1::from(details));
        let (event_type, json) = match event {
            TransferEvent::Registered(details) => (REGISTERED, record(details)),
            TransferEvent::Amended(details) => (AMENDED, record(details)),
            TransferEvent::Voided => (VOIDED, serde_json::to_vec(&Map::new())),
        };
        Ok(EncodedEvent::new(event_type, 1, json?))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<TransferEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (REGISTERED, 1) => details(json).map(TransferEvent::Registered),
            (AMENDED, 1) => details(json).map(TransferEvent::Amended),
            (VOIDED, 1) => voided(json),
            _ => Err("unknown transfer event".into()),
        }
    }
}
