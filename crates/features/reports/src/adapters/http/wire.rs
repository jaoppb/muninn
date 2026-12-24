//! The JSON of a month.

use std::borrow::Borrow;

use muninn_core::icon::Icon;
use muninn_core::money::{Money, MoneyError};
use muninn_shared::http::{IconKey, MoneyAmount};
use serde::{Serialize, Serializer};
use utoipa::ToSchema;

use crate::domain::{
    AccountRow, Balances, ByTag, Due, DueByTag, Label, MonthReport, Overlap, Section, Standing,
    TagRow, Totals,
};

/// Income and expenses.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthTotals {
    income: MoneyAmount,
    expenses: MoneyAmount,
}

/// A tag or an account.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthLabel {
    #[serde(rename = "id")]
    record_id: String,
    /// Its current name.
    name: String,
    #[schema(required = true, value_type = Option<IconKey>)]
    icon: Option<&'static str>,
    #[serde(rename = "archived", serialize_with = "archived_flag")]
    #[schema(value_type = bool)]
    standing: Standing,
}

/// The entries with one tag.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthTag {
    #[serde(flatten)]
    label: MonthLabel,
    #[serde(flatten)]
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
    #[serde(flatten)]
    label: MonthLabel,
    /// Every entry dated in the month, those before the opening date included.
    #[serde(flatten)]
    totals: MonthTotals,
    #[serde(flatten)]
    balances: MonthBalances,
}

/// What a currency adds up to, every entry once.
#[derive(Serialize, ToSchema)]
pub(super) struct CurrencyTotals {
    /// An ISO 4217 code.
    currency: String,
    income: MoneyAmount,
    expenses: MoneyAmount,
    /// Income less expenses.
    net: MoneyAmount,
}

/// The same entries by tag.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthByTag {
    /// The tags with entries in the month, newest first.
    tags: Vec<MonthTag>,
    /// The entries without a tag.
    untagged: MonthTotals,
    /// Some entry has several tags and counts in each, so the tags add up to more than the month.
    #[serde(rename = "tagsOverlap", serialize_with = "overlap_flag")]
    #[schema(value_type = bool)]
    overlap: Overlap,
}

/// What one card charges on statements due in the month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthDueCard {
    #[serde(rename = "id")]
    card_id: String,
    amount: MoneyAmount,
}

/// What the purchases with one tag charge on statements due in the month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthDueTag {
    #[serde(flatten)]
    label: MonthLabel,
    amount: MoneyAmount,
}

/// The card installments on statements due in the month, those of earlier purchases included,
/// without carried amounts or interest. It is in no other total and moves no balance.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MonthDue {
    total: MoneyAmount,
    /// Newest card first.
    cards: Vec<MonthDueCard>,
    #[serde(flatten)]
    by_tag: MonthDueByTag,
}

/// The same installments by tag.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MonthDueByTag {
    /// Newest tag first.
    tags: Vec<MonthDueTag>,
    untagged: MoneyAmount,
    /// Some purchase has several tags and counts in each.
    #[serde(rename = "tagsOverlap", serialize_with = "overlap_flag")]
    #[schema(value_type = bool)]
    overlap: Overlap,
}

/// The month in one currency.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthCurrency {
    #[serde(flatten)]
    totals: CurrencyTotals,
    #[serde(flatten)]
    by_tag: MonthByTag,
    /// Newest first.
    accounts: Vec<MonthAccount>,
    #[serde(rename = "cardDue")]
    due: MonthDue,
}

/// A month, one section per currency.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthResource {
    /// `YYYY-MM`.
    month: String,
    currencies: Vec<MonthCurrency>,
}

fn label(record_id: String, label: &Label) -> MonthLabel {
    MonthLabel {
        record_id,
        name: label.title().as_str().to_owned(),
        icon: label.icon().map(Icon::key),
        standing: label.standing(),
    }
}

fn archived_flag<S: Serializer>(
    standing: impl Borrow<Standing>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(*standing.borrow() == Standing::Archived)
}

fn overlap_flag<S: Serializer>(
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
            label: label(tag.tag_id().to_string(), tag.label()),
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
            label: label(account.account_id().to_string(), account.label()),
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
            income: totals.income().into(),
            expenses: totals.expenses().into(),
            net: net.into(),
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

impl From<&DueByTag> for MonthDueByTag {
    fn from(by_tag: &DueByTag) -> Self {
        let tags = by_tag.tags().iter().map(|found| {
            let tag = found.tag();
            MonthDueTag {
                label: label(tag.tag_id().to_string(), tag.label()),
                amount: found.amount().into(),
            }
        });
        Self {
            tags: tags.collect(),
            untagged: by_tag.untagged().into(),
            overlap: by_tag.overlap(),
        }
    }
}

impl From<&Due> for MonthDue {
    fn from(due: &Due) -> Self {
        let cards = due.cards().iter().map(|found| MonthDueCard {
            card_id: found.card().to_string(),
            amount: found.amount().into(),
        });
        Self {
            total: due.total().into(),
            cards: cards.collect(),
            by_tag: due.by_tag().into(),
        }
    }
}

impl TryFrom<&Section> for MonthCurrency {
    type Error = MoneyError;

    fn try_from(section: &Section) -> Result<Self, MoneyError> {
        Ok(Self {
            totals: section.totals().try_into()?,
            by_tag: section.by_tag().into(),
            accounts: section.accounts().iter().map(MonthAccount::from).collect(),
            due: section.due().into(),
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
