//! The stored JSON of the expense events. One wire struct per released version, never changed.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::SqliteEntryKind;
use crate::domain::{
    AccountId, Amount, Description, EntryDetails, EntryEvent, ExpenseKind, Note, PlaceId, Posting,
    TagId, TagSet,
};

/// An amount as stored (`event-store.md`, Wire conventions).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

/// What moves the balance, as stored.
#[derive(Serialize, Deserialize)]
struct PostingV1 {
    value: MoneyV1,
    date: String,
    account_id: String,
}

/// What explains an expense, as stored.
#[derive(Serialize, Deserialize)]
struct DescriptionV1 {
    place_id: String,
    note: Option<String>,
    tag_ids: Vec<String>,
}

/// The record of a registration and of an amendment of an expense: the two above, flat.
/// `unknown` stands in for `deny_unknown_fields`, which does not work with `flatten`.
#[derive(Serialize, Deserialize)]
struct ExpenseV1 {
    #[serde(flatten)]
    posting: PostingV1,
    #[serde(flatten)]
    description: DescriptionV1,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

impl From<&Posting> for PostingV1 {
    fn from(posting: &Posting) -> Self {
        let money = posting.amount().money();
        Self {
            value: MoneyV1 {
                minor_units: money.minor_units(),
                currency: money.currency().code().to_owned(),
            },
            date: posting.date().to_string(),
            account_id: posting.account().to_string(),
        }
    }
}

impl From<&Description<ExpenseKind>> for DescriptionV1 {
    fn from(description: &Description<ExpenseKind>) -> Self {
        Self {
            place_id: description.counterparty().to_string(),
            note: description.note().map(|note| note.as_str().to_owned()),
            tag_ids: description
                .tags()
                .iter()
                .map(|tag| tag.to_string())
                .collect(),
        }
    }
}

impl TryFrom<PostingV1> for Posting {
    type Error = Cause;

    fn try_from(record: PostingV1) -> Result<Self, Cause> {
        let money = Money::new(record.value.minor_units, record.value.currency.parse()?);
        let account = AccountId::from(Uuid::parse_str(&record.account_id)?);
        let amount = Amount::new(money)?;
        Ok(Self::new(amount, record.date.parse()?, account))
    }
}

impl TryFrom<DescriptionV1> for Description<ExpenseKind> {
    type Error = Cause;

    fn try_from(record: DescriptionV1) -> Result<Self, Cause> {
        let note = record.note.map(|text| Note::parse(&text)).transpose()?;
        let tags = record.tag_ids.iter().map(|text| Uuid::parse_str(text));
        let tags = tags.collect::<Result<Vec<_>, _>>()?;
        let tags = TagSet::new(tags.into_iter().map(TagId::from))?;
        let place = PlaceId::from(Uuid::parse_str(&record.place_id)?);
        Ok(Self::new(place).noted(note.flatten()).tagged(tags))
    }
}

impl From<&EntryDetails<ExpenseKind>> for ExpenseV1 {
    fn from(details: &EntryDetails<ExpenseKind>) -> Self {
        Self {
            posting: details.posting().into(),
            description: details.description().into(),
            unknown: Map::new(),
        }
    }
}

impl TryFrom<ExpenseV1> for EntryDetails<ExpenseKind> {
    type Error = Cause;

    fn try_from(record: ExpenseV1) -> Result<Self, Cause> {
        let known = record.unknown.is_empty().then_some(());
        known.ok_or_else(|| Cause::from("the event holds an unknown field"))?;
        let posting = record.posting.try_into()?;
        Ok(Self::new(posting, record.description.try_into()?))
    }
}

fn details(json: &[u8]) -> Result<EntryDetails<ExpenseKind>, Cause> {
    let record: ExpenseV1 = serde_json::from_slice(json)?;
    record.try_into()
}

fn record_of(details: &EntryDetails<ExpenseKind>) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&ExpenseV1::from(details))
}

/// Voiding records nothing: its record is the empty object.
fn voided(json: &[u8]) -> Result<EntryEvent<ExpenseKind>, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(EntryEvent::Voided)
        .ok_or_else(|| "the event holds no field".into())
}

/// The codec of the expense events.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExpenseCodec;

impl EventCodec<EntryEvent<ExpenseKind>> for ExpenseCodec {
    fn encode(&self, event: &EntryEvent<ExpenseKind>) -> Result<EncodedEvent, Cause> {
        let [registered, amended, void] = ExpenseKind::EVENTS;
        let (event_type, json) = match event {
            EntryEvent::Registered(details) => (registered, record_of(details)),
            EntryEvent::Amended(details) => (amended, record_of(details)),
            EntryEvent::Voided => (void, serde_json::to_vec(&Map::new())),
        };
        Ok(EncodedEvent::new(event_type, 1, json?))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<EntryEvent<ExpenseKind>, Cause> {
        let [registered, amended, void] = ExpenseKind::EVENTS;
        let (json, kind) = (record.json(), record.event_type());
        match record.schema_version() {
            1 if kind == registered => details(json).map(EntryEvent::Registered),
            1 if kind == amended => details(json).map(EntryEvent::Amended),
            1 if kind == void => voided(json),
            _ => Err("unknown event".into()),
        }
    }
}
