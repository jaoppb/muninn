//! The JSON of a month.

use std::borrow::Borrow;

use muninn_core::money::{Money, MoneyError};
use muninn_shared::http::{MoneyAmount, RecordRef, Timestamp};
use serde::{Serialize, Serializer};
use utoipa::ToSchema;

use super::detail::MonthDetail;
use super::due::MonthDue;
use crate::domain::{
    AccountRow, Balances, ByTag, Card, Label, MonthReport, Overlap, Section, Standing, TagRow,
    Totals,
};

/// Income and expenses.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthTotals {
    income: MoneyAmount,
    expenses: MoneyAmount,
}

/// A card: what it is called, as it is now, and its bank.
#[derive(Serialize, ToSchema)]
pub(super) struct CardRef {
    #[serde(flatten)]
    card: RecordRef,
    bank: RecordRef,
}

/// The entries with one tag.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthTag {
    tag: RecordRef,
    totals: MonthTotals,
}

/// The balances around a month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthBalances {
    /// The balance before the first day; `null` when that day is before the opening date.
    #[schema(required)]
    start: Option<MoneyAmount>,
    /// The balance after the last day; `null` when that day is before the opening date.
    #[schema(required)]
    end: Option<MoneyAmount>,
}

/// One bank account in the month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthAccount {
    account: RecordRef,
    /// Every entry dated in the month, those before the opening date included.
    totals: MonthTotals,
    balances: MonthBalances,
}

/// What a currency adds up to, every entry once.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthSums {
    income: MoneyAmount,
    expenses: MoneyAmount,
    /// Income less expenses.
    net: MoneyAmount,
}

/// A currency and what it adds up to.
#[derive(Serialize, ToSchema)]
pub(super) struct CurrencyTotals {
    /// An ISO 4217 code.
    currency: String,
    totals: MonthSums,
}

/// The same entries by tag.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthByTag {
    /// The tags with entries in the month, newest first.
    tags: Vec<MonthTag>,
    /// The entries without a tag.
    untagged: MonthTotals,
    /// Some entry has several tags and counts in each, so the tags add up to more than the month.
    #[serde(serialize_with = "overlap_flag")]
    #[schema(value_type = bool)]
    overlap: Overlap,
}

/// The accounts of a currency and its card charges due.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthListing {
    /// Newest first.
    accounts: Vec<MonthAccount>,
    #[serde(rename = "cardDue")]
    due: MonthDue,
}

/// The month in one currency.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthCurrency {
    #[serde(flatten)]
    totals: CurrencyTotals,
    #[serde(rename = "byTag")]
    by_tag: MonthByTag,
    #[serde(flatten)]
    #[schema(inline)]
    listing: MonthListing,
    #[serde(flatten)]
    detail: MonthDetail,
}

/// A month, one section per currency.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthResource {
    /// `YYYY-MM`.
    month: String,
    currencies: Vec<MonthCurrency>,
}

pub(super) fn record(record_id: String, label: &Label) -> RecordRef {
    let name = label.title().as_str().to_owned();
    let found = RecordRef::new(record_id, name, label.look().into());
    found.archived_since(archived_at(label.standing()))
}

/// `card` with its bank.
pub(super) fn card_ref(card: &Card) -> CardRef {
    let bank = card.bank();
    CardRef {
        card: record(card.card_id().to_string(), card.label()),
        bank: record(bank.bank_id().to_string(), bank.label()),
    }
}

pub(super) fn archived_at(standing: Standing) -> Option<Timestamp> {
    match standing {
        Standing::Active => None,
        Standing::Archived(since) => Some(since.into()),
    }
}

pub(super) fn overlap_flag<S: Serializer>(
    overlap: impl Borrow<Overlap>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(*overlap.borrow() == Overlap::Shared)
}

impl From<Totals> for MonthTotals {
    fn from(totals: Totals) -> Self {
        Self {
            income: totals.income().into(),
            expenses: totals.expenses().into(),
        }
    }
}

impl From<&TagRow> for MonthTag {
    fn from(row: &TagRow) -> Self {
        let tag = row.tag();
        Self {
            tag: record(tag.tag_id().to_string(), tag.label()),
            totals: row.totals().into(),
        }
    }
}

impl From<Balances> for MonthBalances {
    fn from(balances: Balances) -> Self {
        Self {
            start: balances.start().map(MoneyAmount::from),
            end: balances.end().map(MoneyAmount::from),
        }
    }
}

impl From<&AccountRow> for MonthAccount {
    fn from(row: &AccountRow) -> Self {
        let account = row.account();
        Self {
            account: record(account.account_id().to_string(), account.label()),
            totals: row.totals().into(),
            balances: row.balances().into(),
        }
    }
}

impl TryFrom<Totals> for CurrencyTotals {
    type Error = MoneyError;

    fn try_from(totals: Totals) -> Result<Self, MoneyError> {
        let net: Money = totals.net()?;
        Ok(Self {
            currency: totals.currency().code().to_owned(),
            totals: MonthSums {
                income: totals.income().into(),
                expenses: totals.expenses().into(),
                net: net.into(),
            },
        })
    }
}

impl From<&ByTag> for MonthByTag {
    fn from(by_tag: &ByTag) -> Self {
        Self {
            tags: by_tag.tags().iter().map(MonthTag::from).collect(),
            untagged: by_tag.untagged().into(),
            overlap: by_tag.overlap(),
        }
    }
}

impl TryFrom<&Section> for MonthCurrency {
    type Error = MoneyError;

    fn try_from(section: &Section) -> Result<Self, MoneyError> {
        Ok(Self {
            totals: section.totals().try_into()?,
            by_tag: section.by_tag().into(),
            listing: MonthListing {
                accounts: section.accounts().iter().map(MonthAccount::from).collect(),
                due: section.due().into(),
            },
            detail: section.detail().into(),
        })
    }
}

impl TryFrom<&MonthReport> for MonthResource {
    type Error = MoneyError;

    fn try_from(report: &MonthReport) -> Result<Self, MoneyError> {
        let sections = report.sections().iter();
        Ok(Self {
            month: report.month().to_string(),
            currencies: sections
                .map(MonthCurrency::try_from)
                .collect::<Result<_, _>>()?,
        })
    }
}
