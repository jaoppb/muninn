//! The stored JSON of the account events. One wire struct per released version, never changed.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::bank_columns::{bank_of, saved, typed};
use super::brands::brand_of;
use crate::domain::{AccountDetails, AccountEvent, AccountName, Institution, Opening};

pub(super) const OPENED: &str = "accounts.BankAccountOpened";
pub(super) const RENAMED: &str = "accounts.BankAccountRenamed";
pub(super) const CORRECTED: &str = "accounts.OpeningBalanceCorrected";
pub(super) const ARCHIVED: &str = "accounts.BankAccountArchived";
pub(super) const REDRAWN: &str = "accounts.BankAccountIconChanged";

/// The stored types of the account events: opened, renamed, opening corrected, archived and
/// icon changed.
pub const EVENT_TYPES: [&str; 5] = [OPENED, RENAMED, CORRECTED, ARCHIVED, REDRAWN];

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

/// What tells an account apart, in version 2 of its opening.
#[derive(Serialize, Deserialize)]
struct LabelsV2 {
    name: String,
    /// Exactly one of the two: the institution typed before banks, or the saved bank.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    institution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bank_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct HeldV2 {
    opening_balance: MoneyV1,
    opening_date: String,
}

/// `flatten` rules out `deny_unknown_fields`, so what is left over is collected and refused.
#[derive(Serialize, Deserialize)]
struct BankAccountOpenedV2 {
    #[serde(flatten)]
    labels: LabelsV2,
    #[serde(flatten)]
    held: HeldV2,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

/// Nothing in it means no icon.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BankAccountIconChangedV1 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
}

/// A version 1 opening gets the brand its institution answered to.
impl TryFrom<BankAccountOpenedV1> for BankAccountOpenedV2 {
    type Error = Cause;

    fn try_from(record: BankAccountOpenedV1) -> Result<Self, Cause> {
        let brand = brand_of(&Institution::parse(&record.institution)?);
        let labels = LabelsV2 {
            name: record.name,
            institution: Some(record.institution),
            bank_id: None,
            icon: brand.map(owned),
        };
        let held = HeldV2 {
            opening_balance: record.opening_balance,
            opening_date: record.opening_date,
        };
        Ok(Self {
            labels,
            held,
            unknown: Map::new(),
        })
    }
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

fn owned(icon: Icon) -> String {
    icon.key().to_owned()
}

fn read(icon: Option<String>) -> Result<Option<Icon>, Cause> {
    Ok(icon.map(|key| Icon::parse(&key)).transpose()?)
}

fn opening(balance: &MoneyV1, date: &str) -> Result<Opening, Cause> {
    let balance = Money::new(balance.minor_units, balance.currency.parse()?);
    Ok(Opening::new(balance, date.parse::<CalendarDate>()?))
}

fn opened(details: &AccountDetails) -> Result<Vec<u8>, serde_json::Error> {
    let labels = LabelsV2 {
        name: details.name().as_str().to_owned(),
        institution: typed(details.bank()),
        bank_id: saved(details.bank()),
        icon: details.icon().map(owned),
    };
    let held = HeldV2 {
        opening_balance: money(details.opening().balance()),
        opening_date: details.opening().date().to_string(),
    };
    serde_json::to_vec(&BankAccountOpenedV2 {
        labels,
        held,
        unknown: Map::new(),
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

fn opened_from(record: BankAccountOpenedV2) -> Result<AccountEvent, Cause> {
    if !record.unknown.is_empty() {
        return Err("an unknown field".into());
    }
    let (labels, held) = (record.labels, record.held);
    let name = AccountName::parse(&labels.name)?;
    let bank = bank_of(labels.institution, labels.bank_id)?;
    let opening = opening(&held.opening_balance, &held.opening_date)?;
    let details = AccountDetails::new(name, bank, opening);
    Ok(AccountEvent::Opened(details.drawn(read(labels.icon)?)))
}

fn decode_opened_v1(json: &[u8]) -> Result<AccountEvent, Cause> {
    let record: BankAccountOpenedV1 = serde_json::from_slice(json)?;
    opened_from(record.try_into()?)
}

fn decode_redrawn(json: &[u8]) -> Result<AccountEvent, Cause> {
    let record: BankAccountIconChangedV1 = serde_json::from_slice(json)?;
    read(record.icon).map(AccountEvent::IconChanged)
}

fn redrawn(icon: Option<Icon>) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&BankAccountIconChangedV1 {
        icon: icon.map(owned),
    })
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
        let (event_type, version, json) = match event {
            AccountEvent::Opened(details) => (OPENED, 2, opened(details)?),
            AccountEvent::Renamed(name) => (RENAMED, 1, renamed(name)?),
            AccountEvent::OpeningCorrected(opening) => (CORRECTED, 1, corrected(*opening)?),
            AccountEvent::Archived => (ARCHIVED, 1, serde_json::to_vec(&Map::new())?),
            AccountEvent::IconChanged(icon) => (REDRAWN, 1, redrawn(*icon)?),
        };
        Ok(EncodedEvent::new(event_type, version, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<AccountEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (OPENED, 1) => decode_opened_v1(json),
            (OPENED, 2) => opened_from(serde_json::from_slice(json)?),
            (REDRAWN, 1) => decode_redrawn(json),
            (RENAMED, 1) => decode_renamed(json),
            (CORRECTED, 1) => decode_corrected(json),
            (ARCHIVED, 1) => decode_archived(json),
            _ => Err("unknown account event".into()),
        }
    }
}
