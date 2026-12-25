//! The JSON of the statements due and the transfers of a month.

use muninn_shared::http::{MoneyAmount, RecordRef};
use serde::Serialize;
use utoipa::ToSchema;

use super::wire::{CardRef, card_ref, record};
use crate::domain::{Dates, Falling, Party, Status, Transfer};

/// Where a statement stands.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum MonthStatementStatus {
    Open,
    Closed,
    PartlyPaid,
    Paid,
}

/// The days whose purchases a statement holds.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthPeriod {
    /// The closing date before it, `YYYY-MM-DD`.
    #[serde(rename = "firstDay")]
    first: String,
    /// `YYYY-MM-DD`, which identifies the statement.
    #[serde(rename = "closingDate")]
    closing: String,
}

/// A statement that falls due in the month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatement {
    card: CardRef,
    #[serde(flatten)]
    dates: MonthStatementDates,
    status: MonthStatementStatus,
    amounts: MonthStatementAmounts,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatementDates {
    period: MonthPeriod,
    /// `YYYY-MM-DD`, in the month asked.
    #[serde(rename = "dueDate")]
    due: String,
    /// `YYYY-MM`, the month the statement is called by.
    month: String,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthStatementAmounts {
    total: MoneyAmount,
    paid: MoneyAmount,
    /// What is still to pay or carry.
    outstanding: MoneyAmount,
}

/// A transfer of the month. It is never income or expense.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthTransfer {
    #[serde(rename = "id")]
    record_id: String,
    date: String,
    value: MoneyAmount,
    #[serde(flatten)]
    ends: MonthTransferEnds,
}

#[derive(Serialize, ToSchema)]
pub(super) struct MonthTransferEnds {
    source: RecordRef,
    destination: RecordRef,
}

const fn status(found: Status) -> MonthStatementStatus {
    match found {
        Status::Open => MonthStatementStatus::Open,
        Status::Closed => MonthStatementStatus::Closed,
        Status::PartlyPaid => MonthStatementStatus::PartlyPaid,
        Status::Paid => MonthStatementStatus::Paid,
    }
}

fn dates_of(dates: Dates) -> MonthStatementDates {
    MonthStatementDates {
        period: MonthPeriod {
            first: dates.opening().to_string(),
            closing: dates.closing().to_string(),
        },
        due: dates.due().to_string(),
        month: dates.month().to_string(),
    }
}

impl From<&Falling> for MonthStatement {
    fn from(found: &Falling) -> Self {
        let due = found.due();
        let owed = due.owed();
        Self {
            card: card_ref(found.card()),
            dates: dates_of(due.dates()),
            status: status(due.status()),
            amounts: MonthStatementAmounts {
                total: owed.total().into(),
                paid: owed.paid().into(),
                outstanding: owed.outstanding().into(),
            },
        }
    }
}

fn party(found: &Party) -> RecordRef {
    record(found.account_id().to_string(), found.label())
}

impl From<&Transfer> for MonthTransfer {
    fn from(found: &Transfer) -> Self {
        let moved = found.moved();
        Self {
            record_id: moved.transfer().to_string(),
            date: moved.date().to_string(),
            value: moved.amount().into(),
            ends: MonthTransferEnds {
                source: party(found.source()),
                destination: party(found.destination()),
            },
        }
    }
}
