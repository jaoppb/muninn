//! From a refused use case to an error body. Causes are logged and never returned.

use std::error::Error;

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use crate::application::{BankProblem, CardRefusal, PortError, WriteError};
use crate::domain::CardError;

fn port(error: &PortError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "cards failed");
    let code = match error {
        PortError::Busy(_) => ErrorCode::Unavailable,
        PortError::Failed(_) => ErrorCode::InternalError,
    };
    code.into()
}

fn state(error: CardError) -> Failure {
    match error {
        CardError::Archived => ErrorCode::CardArchived.into(),
        CardError::CurrencyMismatch => ErrorCode::CurrencyMismatch.naming("limit"),
        CardError::Unregistered | CardError::RegisteredTwice => ErrorCode::InternalError.into(),
    }
}

fn write(error: &WriteError) -> Failure {
    match error {
        WriteError::IdTaken => ErrorCode::AlreadyExists.naming("id"),
        WriteError::Stale | WriteError::Moved => ErrorCode::VersionConflict.into(),
        WriteError::Port(error) => port(error),
    }
}

fn bank(problem: BankProblem) -> Failure {
    match problem {
        BankProblem::Unknown => ErrorCode::UnknownBank.naming("issuer.bankId"),
        BankProblem::Archived => ErrorCode::ArchivedBank.naming("issuer.bankId"),
        BankProblem::Product => ErrorCode::UnknownCardProduct.naming("issuer.product"),
    }
}

/// The answer to `error`.
pub(super) fn refusal(error: &CardRefusal) -> Failure {
    match error {
        CardRefusal::Unknown => ErrorCode::NotFound.into(),
        CardRefusal::State(error) => state(*error),
        CardRefusal::Bank(problem) => bank(*problem),
        CardRefusal::Write(error) => write(error),
        CardRefusal::Port(error) => port(error),
        // Only the statement actions refuse this way, and they answer it themselves.
        CardRefusal::Ledger(_) | CardRefusal::Account(_) | CardRefusal::Currency(_) => {
            ErrorCode::InternalError.into()
        }
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused(error: &CardRefusal, seen: Precondition) -> Failure {
    match error {
        CardRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other),
    }
}
