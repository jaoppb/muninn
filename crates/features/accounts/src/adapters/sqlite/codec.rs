//! The stored JSON of the account events. One wire struct per released version, never changed.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{AccountDetails, AccountEvent, AccountName, Institution, Opening};

pub(super) const OPENED: &str = "accounts.BankAccountOpened";
pub(super) const RENAMED: &str = "accounts.BankAccountRenamed";
pub(super) const CORRECTED: &str = "accounts.OpeningBalanceCorrected";
pub(super) const ARCHIVED: &str = "accounts.BankAccountArchived";

/// The stored types of the account events: opened, renamed, opening corrected and archived.
pub const EVENT_TYPES: [&str; 4] = [OPENED, RENAMED, CORRECTED, ARCHIVED];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BankAccountOpenedV1 {
    name: String,
    institution: String,
    opening_balance: MoneyV1,
    opening_date: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BankAccountRenamedV1 {
    name: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OpeningBalanceCorrectedV1 {
    opening_balance: MoneyV1,
    opening_date: String,
}

fn money(balance: Money) -> MoneyV1 {
    MoneyV1 {
        minor_units: balance.minor_units(),
        currency: balance.currency().code().to_owned(),
    }
}

fn opening(balance: &MoneyV1, date: &str) -> Result<Opening, Cause> {
    let balance = Money::new(balance.minor_units, balance.currency.parse()?);
    Ok(Opening::new(balance, date.parse::<CalendarDate>()?))
}

fn opened(details: &AccountDetails) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&BankAccountOpenedV1 {
        name: details.name().as_str().to_owned(),
        institution: details.institution().as_str().to_owned(),
        opening_balance: money(details.opening().balance()),
        opening_date: details.opening().date().to_string(),
    })
}

fn renamed(name: &AccountName) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&BankAccountRenamedV1 {
        name: name.as_str().to_owned(),
    })
}

fn corrected(opening: Opening) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&OpeningBalanceCorrectedV1 {
        opening_balance: money(opening.balance()),
        opening_date: opening.date().to_string(),
    })
}

fn decode_opened(json: &[u8]) -> Result<AccountEvent, Cause> {
    let record: BankAccountOpenedV1 = serde_json::from_slice(json)?;
    let name = AccountName::parse(&record.name)?;
    let institution = Institution::parse(&record.institution)?;
    let opening = opening(&record.opening_balance, &record.opening_date)?;
    let details = AccountDetails::new(name, institution, opening);
    Ok(AccountEvent::Opened(details))
}

fn decode_renamed(json: &[u8]) -> Result<AccountEvent, Cause> {
    let record: BankAccountRenamedV1 = serde_json::from_slice(json)?;
    Ok(AccountEvent::Renamed(AccountName::parse(&record.name)?))
}

fn decode_corrected(json: &[u8]) -> Result<AccountEvent, Cause> {
    let record: OpeningBalanceCorrectedV1 = serde_json::from_slice(json)?;
    let opening = opening(&record.opening_balance, &record.opening_date)?;
    Ok(AccountEvent::OpeningCorrected(opening))
}

/// Archiving records nothing: its record is the empty object.
fn decode_archived(json: &[u8]) -> Result<AccountEvent, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(AccountEvent::Archived)
        .ok_or_else(|| "the event holds no field".into())
}

/// The codec of [`AccountEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct AccountCodec;

impl EventCodec<AccountEvent> for AccountCodec {
    fn encode(&self, event: &AccountEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            AccountEvent::Opened(details) => (OPENED, opened(details)?),
            AccountEvent::Renamed(name) => (RENAMED, renamed(name)?),
            AccountEvent::OpeningCorrected(opening) => (CORRECTED, corrected(*opening)?),
            AccountEvent::Archived => (ARCHIVED, serde_json::to_vec(&Map::new())?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<AccountEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (OPENED, 1) => decode_opened(json),
            (RENAMED, 1) => decode_renamed(json),
            (CORRECTED, 1) => decode_corrected(json),
            (ARCHIVED, 1) => decode_archived(json),
            _ => Err("unknown account event".into()),
        }
    }
}
