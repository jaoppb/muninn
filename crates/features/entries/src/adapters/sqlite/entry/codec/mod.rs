//! The stored JSON of the entry events. One wire struct per released version, never changed. What
//! the kinds share is here.

mod expense;
mod income;
mod method;

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, RecordedEvent};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::SqliteEntryKind;
use crate::domain::{
    AccountId, Amount, CardId, CounterpartyId, Description, EntryDetails, EntryEvent, Note,
    PaidFrom, Posting, TagId, TagSet,
};

use method::MethodV2;

pub use expense::ExpenseCodec;
pub use income::IncomeCodec;

/// An amount as stored (`event-store.md`, Wire conventions).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

/// What moves money until version 2, always on an account.
#[derive(Serialize, Deserialize)]
struct PostingV1 {
    value: MoneyV1,
    date: String,
    account_id: String,
}

/// What moves money since version 3 of an expense, which may be a card.
#[derive(Serialize, Deserialize)]
struct PostingV3 {
    value: MoneyV1,
    date: String,
    paid_from: PaidFromV3,
}

/// What paid, as stored.
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum PaidFromV3 {
    Account { account_id: String },
    CreditCard { card_id: String },
}

impl From<PostingV1> for PostingV3 {
    fn from(old: PostingV1) -> Self {
        Self {
            value: old.value,
            date: old.date,
            paid_from: PaidFromV3::Account {
                account_id: old.account_id,
            },
        }
    }
}

impl From<Money> for MoneyV1 {
    fn from(money: Money) -> Self {
        Self {
            minor_units: money.minor_units(),
            currency: money.currency().code().to_owned(),
        }
    }
}

/// An income is never paid from a card, so its posting is on an account.
impl From<&Posting> for PostingV1 {
    fn from(posting: &Posting) -> Self {
        let account = posting.paid_from().account();
        Self {
            value: posting.amount().money().into(),
            date: posting.date().to_string(),
            account_id: account.map_or_else(String::new, |found| found.to_string()),
        }
    }
}

impl From<&Posting> for PostingV3 {
    fn from(posting: &Posting) -> Self {
        let paid_from = match posting.paid_from() {
            PaidFrom::Account(account) => PaidFromV3::Account {
                account_id: account.to_string(),
            },
            PaidFrom::CreditCard(card) => PaidFromV3::CreditCard {
                card_id: card.to_string(),
            },
        };
        Self {
            value: posting.amount().money().into(),
            date: posting.date().to_string(),
            paid_from,
        }
    }
}

fn source(paid: &PaidFromV3) -> Result<PaidFrom, Cause> {
    Ok(match paid {
        PaidFromV3::Account { account_id } => AccountId::from(Uuid::parse_str(account_id)?).into(),
        PaidFromV3::CreditCard { card_id } => CardId::from(Uuid::parse_str(card_id)?).into(),
    })
}

fn amount(value: &MoneyV1) -> Result<Amount, Cause> {
    let money = Money::new(value.minor_units, value.currency.parse()?);
    Ok(Amount::new(money)?)
}

impl TryFrom<PostingV1> for Posting {
    type Error = Cause;

    fn try_from(record: PostingV1) -> Result<Self, Cause> {
        PostingV3::from(record).try_into()
    }
}

impl TryFrom<PostingV3> for Posting {
    type Error = Cause;

    fn try_from(record: PostingV3) -> Result<Self, Cause> {
        let paid = source(&record.paid_from)?;
        Ok(Self::new(
            amount(&record.value)?,
            record.date.parse()?,
            paid,
        ))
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
    Serialize + for<'details> From<&'details EntryDetails<K>> + TryInto<EntryDetails<K>, Error = Cause>
{
    /// The version written.
    const VERSION: u32;

    /// The newest record from the stored one of `version`, older ones upcast.
    fn read(version: u32, json: &[u8]) -> Result<Self, Cause>;
}

fn parsed<T: DeserializeOwned>(json: &[u8]) -> Result<T, Cause> {
    Ok(serde_json::from_slice(json)?)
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
    let (event_type, version, json) = match event {
        EntryEvent::Registered(details) => (
            registered,
            R::VERSION,
            serde_json::to_vec(&R::from(details)),
        ),
        EntryEvent::Amended(details) => {
            (amended, R::VERSION, serde_json::to_vec(&R::from(details)))
        }
        EntryEvent::Voided => (void, 1, serde_json::to_vec(&Map::new())),
    };
    Ok(EncodedEvent::new(event_type, version, json?))
}

fn details<K: SqliteEntryKind, R: Record<K>>(
    record: &RecordedEvent<'_>,
) -> Result<EntryDetails<K>, Cause> {
    R::read(record.schema_version(), record.json())?.try_into()
}

fn decode<K: SqliteEntryKind, R: Record<K>>(
    record: RecordedEvent<'_>,
) -> Result<EntryEvent<K>, Cause> {
    let [registered, amended, void] = K::EVENTS;
    let kind = record.event_type();
    match record.schema_version() {
        _ if kind == registered => details::<K, R>(&record).map(EntryEvent::Registered),
        _ if kind == amended => details::<K, R>(&record).map(EntryEvent::Amended),
        1 if kind == void => voided(record.json()),
        _ => Err("unknown event".into()),
    }
}
