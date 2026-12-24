//! From a refused statement use case to an error body.

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use crate::adapters::http::refusal::refusal as card_refusal;
use crate::application::{AccountProblem, CardRefusal, WriteError};
use crate::domain::LedgerError;

fn ledger(error: LedgerError) -> Failure {
    match error {
        LedgerError::StatementOpen => ErrorCode::StatementOpen.into(),
        LedgerError::OutsideStatement => ErrorCode::PaymentDateOutsideStatement.naming("date"),
        LedgerError::CarryBeforeClosing => ErrorCode::CarryBeforeClosing.naming("carry"),
        LedgerError::NotPositive => ErrorCode::InvalidAmount.naming("amount"),
        LedgerError::ExceedsOutstanding => ErrorCode::PaymentExceedsOutstanding.naming("amount"),
        LedgerError::CarryBelowRemainder => ErrorCode::CarryBelowRemainder.naming("carry"),
        LedgerError::NothingToCarry => ErrorCode::InvalidAmount.naming("carry"),
        LedgerError::DuplicatePayment => ErrorCode::AlreadyExists.naming("id"),
        LedgerError::UnknownPayment => ErrorCode::NotFound.into(),
        LedgerError::Voided => ErrorCode::PaymentVoided.into(),
        LedgerError::NextStatementPaid => ErrorCode::NextStatementPaid.into(),
        LedgerError::DueBeforeClosing => ErrorCode::DueDateBeforeClosing.naming("dueDate"),
        LedgerError::Amounts => ErrorCode::InternalError.into(),
    }
}

fn account(problem: AccountProblem) -> Failure {
    let code = match problem {
        AccountProblem::Unknown => ErrorCode::UnknownAccount,
        AccountProblem::Archived => ErrorCode::AccountArchived,
        AccountProblem::Currency => ErrorCode::CurrencyMismatch,
    };
    code.naming("accountId")
}

pub(super) fn refusal(error: &CardRefusal) -> Failure {
    match error {
        CardRefusal::Ledger(error) => ledger(*error),
        CardRefusal::Account(problem) => account(*problem),
        CardRefusal::Currency(field) => ErrorCode::CurrencyMismatch.naming(field),
        other => card_refusal(other),
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused(error: &CardRefusal, seen: Precondition) -> Failure {
    match error {
        CardRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other),
    }
}
