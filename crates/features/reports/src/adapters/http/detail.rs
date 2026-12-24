//! The JSON of the blocks a month lists beside its totals.

use muninn_shared::http::MoneyAmount;
use serde::Serialize;
use utoipa::ToSchema;

use super::listed::{MonthStatement, MonthTransfer};
use super::wire::{MonthLabel, bank_label, label, overlap_flag};
use crate::domain::{CardAmount, Detail, Left, Method, MethodAmount, Overlap, TagAmount};

/// What went to one card.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthCard {
    #[serde(flatten)]
    label: MonthLabel,
    bank: MonthLabel,
    amount: MoneyAmount,
}

/// How money was paid.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum MonthMethod {
    Pix,
    Boleto,
    Debit,
    Cash,
    Ted,
    CreditCard,
}

/// What was paid by one method.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthMethodAmount {
    /// `null` for expenses recorded before methods.
    #[schema(required = true)]
    method: Option<MonthMethod>,
    amount: MoneyAmount,
}

/// What counted in one tag.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthTagAmount {
    #[serde(flatten)]
    label: MonthLabel,
    amount: MoneyAmount,
}

/// What left the bank accounts in the month: the expenses paid from them by their date, and the
/// statement payments by the payment date.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthLeft {
    total: MoneyAmount,
    #[serde(flatten)]
    paid_by: MonthLeftBy,
    #[serde(flatten)]
    by_tag: MonthLeftByTag,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthLeftBy {
    /// The statement payments by card, the largest first.
    #[serde(rename = "byCard")]
    cards: Vec<MonthCard>,
    /// All of it by method, statement payments as `credit_card`; the largest first.
    #[serde(rename = "byMethod")]
    methods: Vec<MonthMethodAmount>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthLeftByTag {
    /// All of it by tag, a payment divided over what its statement holds; newest tag first.
    tags: Vec<MonthTagAmount>,
    untagged: MoneyAmount,
    /// Some part has several tags and counts in each.
    #[serde(rename = "tagsOverlap", serialize_with = "overlap_flag")]
    #[schema(value_type = bool)]
    overlap: Overlap,
}

/// The blocks of one currency.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthDetail {
    /// What was spent by card, purchases by their date and carried interest; the largest first.
    #[serde(rename = "byCard")]
    cards: Vec<MonthCard>,
    /// What was spent by method, the largest first.
    #[serde(rename = "byMethod")]
    methods: Vec<MonthMethodAmount>,
    #[serde(rename = "leftAccounts")]
    left: MonthLeft,
    #[serde(flatten)]
    listed: MonthListed,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthListed {
    /// The statements due in the month, soonest first.
    #[serde(rename = "statementsDue")]
    due: Vec<MonthStatement>,
    /// Newest first.
    transfers: Vec<MonthTransfer>,
}

impl From<&CardAmount> for MonthCard {
    fn from(row: &CardAmount) -> Self {
        let card = row.card();
        Self {
            label: label(card.card_id().to_string(), card.label()),
            bank: bank_label(card),
            amount: row.amount().into(),
        }
    }
}

const fn method(found: Method) -> Option<MonthMethod> {
    Some(match found {
        Method::Pix => MonthMethod::Pix,
        Method::Boleto => MonthMethod::Boleto,
        Method::Debit => MonthMethod::Debit,
        Method::Cash => MonthMethod::Cash,
        Method::Ted => MonthMethod::Ted,
        Method::CreditCard => MonthMethod::CreditCard,
        Method::Unstated => return None,
    })
}

impl From<&MethodAmount> for MonthMethodAmount {
    fn from(row: &MethodAmount) -> Self {
        Self {
            method: method(row.method()),
            amount: row.amount().into(),
        }
    }
}

impl From<&TagAmount> for MonthTagAmount {
    fn from(row: &TagAmount) -> Self {
        let tag = row.tag();
        Self {
            label: label(tag.tag_id().to_string(), tag.label()),
            amount: row.amount().into(),
        }
    }
}

impl From<&Left> for MonthLeft {
    fn from(left: &Left) -> Self {
        let by_tag = left.by_tag();
        Self {
            total: left.total().into(),
            paid_by: MonthLeftBy {
                cards: left.by_card().iter().map(MonthCard::from).collect(),
                methods: left
                    .by_method()
                    .iter()
                    .map(MonthMethodAmount::from)
                    .collect(),
            },
            by_tag: MonthLeftByTag {
                tags: by_tag.tags().iter().map(MonthTagAmount::from).collect(),
                untagged: by_tag.untagged().into(),
                overlap: by_tag.overlap(),
            },
        }
    }
}

impl From<&Detail> for MonthDetail {
    fn from(detail: &Detail) -> Self {
        Self {
            cards: detail.by_card().iter().map(MonthCard::from).collect(),
            methods: detail
                .by_method()
                .iter()
                .map(MonthMethodAmount::from)
                .collect(),
            left: detail.left().into(),
            listed: MonthListed {
                due: detail
                    .statements_due()
                    .iter()
                    .map(MonthStatement::from)
                    .collect(),
                transfers: detail.transfers().iter().map(MonthTransfer::from).collect(),
            },
        }
    }
}
