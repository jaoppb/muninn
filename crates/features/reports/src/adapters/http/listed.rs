//! The JSON of the statements due and the transfers of a month.

use muninn_shared::http::{LookResource, MoneyAmount, Timestamp};
use serde::Serialize;
use utoipa::ToSchema;

use super::wire::{MonthLabel, archived_at, bank_label, label};
use crate::domain::{Falling, Party, Status, Transfer};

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

/// The current name, icon and color of the card, and when it was archived.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatementName {
    name: String,
    #[serde(flatten)]
    look: LookResource,
    /// When it was archived, `null` while it is not.
    #[serde(rename = "archivedAt")]
    #[schema(required = true)]
    archived_at: Option<Timestamp>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatementDates {
    /// `YYYY-MM-DD`, which identifies the statement.
    #[serde(rename = "closingDate")]
    closing: String,
    /// `YYYY-MM`, the month the statement is called by.
    month: String,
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
                    look: card.label().look().into(),
                    archived_at: archived_at(card.label().standing()),
                },
                bank: bank_label(card),
            },
            dates: MonthStatementDates {
                closing: dates.closing().to_string(),
                month: dates.month().to_string(),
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
