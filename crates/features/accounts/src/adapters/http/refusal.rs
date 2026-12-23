//! From a refused use case to an error body. Causes are logged and never returned.

use std::error::Error;

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use crate::application::{AccountRefusal, PortError, WriteError};
use crate::domain::AccountError;

pub(super) fn port(error: &PortError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "accounts failed");
    let code = match error {
        PortError::Busy(_) => ErrorCode::Unavailable,
        PortError::Failed(_) => ErrorCode::InternalError,
    };
    code.into()
}

fn state(error: AccountError) -> Failure {
    match error {
        AccountError::Archived => ErrorCode::AccountArchived.into(),
        AccountError::CurrencyMismatch => ErrorCode::CurrencyMismatch.naming("opening.balance"),
        AccountError::Unopened | AccountError::OpenedTwice => ErrorCode::InternalError.into(),
    }
}

pub(super) fn write(error: &WriteError) -> Failure {
    match error {
        WriteError::IdTaken => ErrorCode::AlreadyExists.naming("id"),
        WriteError::Stale => ErrorCode::VersionConflict.into(),
        WriteError::Port(error) => port(error),
    }
}

/// The answer to `error`.
pub(super) fn refusal(error: &AccountRefusal) -> Failure {
    match error {
        AccountRefusal::Unknown => ErrorCode::NotFound.into(),
        AccountRefusal::UnknownBank => ErrorCode::UnknownBank.naming("bankId"),
        AccountRefusal::ArchivedBank => ErrorCode::ArchivedBank.naming("bankId"),
        AccountRefusal::State(error) => state(*error),
        AccountRefusal::Write(error) => write(error),
        AccountRefusal::Port(error) => port(error),
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused(error: &AccountRefusal, seen: Precondition) -> Failure {
    match error {
        AccountRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other),
    }
}
