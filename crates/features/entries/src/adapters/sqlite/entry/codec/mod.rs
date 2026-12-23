//! The stored JSON of the entry events. One wire struct per released version, never changed. What
//! the kinds share is here.

mod expense;
mod income;

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, RecordedEvent};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::SqliteEntryKind;
use crate::domain::{
    AccountId, Amount, CounterpartyId, Description, EntryDetails, EntryEvent, Note, Posting, TagId,
    TagSet,
};

pub use expense::ExpenseCodec;
pub use income::IncomeCodec;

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

impl TryFrom<PostingV1> for Posting {
    type Error = Cause;

    fn try_from(record: PostingV1) -> Result<Self, Cause> {
        let money = Money::new(record.value.minor_units, record.value.currency.parse()?);
        let account = AccountId::from(Uuid::parse_str(&record.account_id)?);
        let amount = Amount::new(money)?;
        Ok(Self::new(amount, record.date.parse()?, account))
    }
}

/// The tags of a description, as stored.
fn tag_ids<K: SqliteEntryKind>(description: &Description<K>) -> Vec<String> {
    description
        .tags()
        .iter()
        .map(|tag| tag.to_string())
        .collect()
}

/// The description with `counterparty`, from what is stored of the rest.
fn described<K: SqliteEntryKind>(
    counterparty: &str,
    note: Option<String>,
    tag_ids: &[String],
) -> Result<Description<K>, Cause> {
    let note = note.map(|text| Note::parse(&text)).transpose()?;
    let tags = tag_ids.iter().map(|text| Uuid::parse_str(text));
    let tags = tags.collect::<Result<Vec<_>, _>>()?;
    let tags = TagSet::new(tags.into_iter().map(TagId::from))?;
    let counterparty: CounterpartyId<K> = Uuid::parse_str(counterparty)?.into();
    Ok(Description::new(counterparty)
        .noted(note.flatten())
        .tagged(tags))
}

/// Refuses a record holding a field this version does not have.
fn known(unknown: &Map<String, Value>) -> Result<(), Cause> {
    let known = unknown.is_empty().then_some(());
    known.ok_or_else(|| Cause::from("the event holds an unknown field"))
}

/// The record of a registration and of an amendment of one kind.
trait Record<K: SqliteEntryKind>:
    Serialize
    + DeserializeOwned
    + for<'details> From<&'details EntryDetails<K>>
    + TryInto<EntryDetails<K>, Error = Cause>
{
}

fn details<K: SqliteEntryKind, R: Record<K>>(json: &[u8]) -> Result<EntryDetails<K>, Cause> {
    let record: R = serde_json::from_slice(json)?;
    record.try_into()
}

fn record_of<K: SqliteEntryKind, R: Record<K>>(
    details: &EntryDetails<K>,
) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&R::from(details))
}

/// Voiding records nothing: its record is the empty object.
fn voided<K: SqliteEntryKind>(json: &[u8]) -> Result<EntryEvent<K>, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(EntryEvent::Voided)
        .ok_or_else(|| "the event holds no field".into())
}

fn encode<K: SqliteEntryKind, R: Record<K>>(event: &EntryEvent<K>) -> Result<EncodedEvent, Cause> {
    let [registered, amended, void] = K::EVENTS;
    let (event_type, json) = match event {
        EntryEvent::Registered(details) => (registered, record_of::<K, R>(details)),
        EntryEvent::Amended(details) => (amended, record_of::<K, R>(details)),
        EntryEvent::Voided => (void, serde_json::to_vec(&Map::new())),
    };
    Ok(EncodedEvent::new(event_type, 1, json?))
}

fn decode<K: SqliteEntryKind, R: Record<K>>(
    record: RecordedEvent<'_>,
) -> Result<EntryEvent<K>, Cause> {
    let [registered, amended, void] = K::EVENTS;
    let (json, kind) = (record.json(), record.event_type());
    match record.schema_version() {
        1 if kind == registered => details::<K, R>(json).map(EntryEvent::Registered),
        1 if kind == amended => details::<K, R>(json).map(EntryEvent::Amended),
        1 if kind == void => voided(json),
        _ => Err("unknown event".into()),
    }
}
