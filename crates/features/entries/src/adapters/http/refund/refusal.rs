//! From a refused use case on a refund to an error body.

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use super::super::refusal::{port, write};
use crate::application::{RefundRefusal, WriteError};
use crate::domain::RefundError;

fn state(error: RefundError) -> Failure {
    match error {
        RefundError::Voided => ErrorCode::RefundVoided.into(),
        RefundError::Unknown => ErrorCode::NotFound.into(),
        RefundError::RegisteredTwice => ErrorCode::InternalError.into(),
    }
}

/// The answer to `error`.
pub(super) fn refusal(error: &RefundRefusal) -> Failure {
    match error {
        RefundRefusal::Unknown => ErrorCode::NotFound.into(),
        RefundRefusal::UnknownExpense => ErrorCode::UnknownExpense.naming("expenseId"),
        RefundRefusal::ExpenseVoided => ErrorCode::ExpenseVoided.naming("expenseId"),
        RefundRefusal::NotACardPurchase => ErrorCode::NotACardPurchase.naming("expenseId"),
        RefundRefusal::BeforePurchase => ErrorCode::RefundBeforePurchase.naming("date"),
        RefundRefusal::ExceedsPurchase => ErrorCode::RefundExceedsPurchase.naming("value"),
        RefundRefusal::Currency => ErrorCode::CurrencyMismatch.naming("value"),
        RefundRefusal::StatementClosed => ErrorCode::StatementClosed.into(),
        RefundRefusal::State(error) => state(*error),
        RefundRefusal::Write(error) => write(error),
        RefundRefusal::Port(error) => port(error),
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused(error: &RefundRefusal, seen: Precondition) -> Failure {
    match error {
        RefundRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other),
    }
}
