//! The JSON of the statements due and the transfers of a month.

use muninn_core::icon::Icon;
use muninn_shared::http::{IconKey, MoneyAmount};
use serde::Serialize;
use utoipa::ToSchema;

use super::wire::{MonthLabel, archived_flag, bank_label, label};
use crate::domain::{Falling, Party, Standing, Status, Transfer};

/// Where a statement stands.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum MonthStatementStatus {
    Open,
    Closed,
    PartlyPaid,
    Paid,
}

/// A statement that falls due in the month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatement {
    #[serde(flatten)]
    card: MonthStatementCard,
    #[serde(flatten)]
    dates: MonthStatementDates,
    status: MonthStatementStatus,
    #[serde(flatten)]
    owed: MonthStatementOwed,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatementCard {
    #[serde(rename = "cardId")]
    card_id: String,
    #[serde(flatten)]
    named: MonthStatementName,
    bank: MonthLabel,
}

/// The current name and icon of the card, and whether it is archived.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatementName {
    name: String,
    #[schema(required = true, value_type = Option<IconKey>)]
    icon: Option<&'static str>,
    #[serde(rename = "archived", serialize_with = "archived_flag")]
    #[schema(value_type = bool)]
    standing: Standing,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatementDates {
    /// `YYYY-MM-DD`, which names the statement.
    #[serde(rename = "closingDate")]
    closing: String,
    /// `YYYY-MM-DD`, in the month asked.
    #[serde(rename = "dueDate")]
    due: String,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatementOwed {
    total: MoneyAmount,
    /// What is still to pay or carry.
    outstanding: MoneyAmount,
}

/// A transfer of the month. It is never income or expense.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthTransfer {
    #[serde(rename = "id")]
    record_id: String,
    date: String,
    amount: MoneyAmount,
    #[serde(flatten)]
    ends: MonthTransferEnds,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthTransferEnds {
    #[serde(rename = "from")]
    source: MonthLabel,
    #[serde(rename = "to")]
    destination: MonthLabel,
}

const fn status(found: Status) -> MonthStatementStatus {
    match found {
        Status::Open => MonthStatementStatus::Open,
        Status::Closed => MonthStatementStatus::Closed,
        Status::PartlyPaid => MonthStatementStatus::PartlyPaid,
        Status::Paid => MonthStatementStatus::Paid,
    }
}

impl From<&Falling> for MonthStatement {
    fn from(found: &Falling) -> Self {
        let (card, due) = (found.card(), found.due());
        let (dates, owed) = (due.dates(), due.owed());
        Self {
            card: MonthStatementCard {
                card_id: card.card_id().to_string(),
                named: MonthStatementName {
                    name: card.label().title().as_str().to_owned(),
                    icon: card.label().icon().map(Icon::key),
                    standing: card.label().standing(),
                },
                bank: bank_label(card),
            },
            dates: MonthStatementDates {
                closing: dates.closing().to_string(),
                due: dates.due().to_string(),
            },
            status: status(due.status()),
            owed: MonthStatementOwed {
                total: owed.total().into(),
                outstanding: owed.outstanding().into(),
            },
        }
    }
}

fn party(found: &Party) -> MonthLabel {
    label(found.account_id().to_string(), found.label())
}

impl From<&Transfer> for MonthTransfer {
    fn from(found: &Transfer) -> Self {
        let moved = found.moved();
        Self {
            record_id: moved.transfer().to_string(),
            date: moved.date().to_string(),
            amount: moved.amount().into(),
            ends: MonthTransferEnds {
                source: party(found.source()),
                destination: party(found.destination()),
            },
        }
    }
}
