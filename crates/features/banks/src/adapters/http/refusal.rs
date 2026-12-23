//! From a refused use case to an error body. Causes are logged and never returned.

use std::error::Error;

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use crate::application::{BankRefusal, PortError, WriteError};
use crate::domain::BankError;

fn port(error: &PortError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "banks failed");
    let code = match error {
        PortError::Busy(_) => ErrorCode::Unavailable,
        PortError::Failed(_) => ErrorCode::InternalError,
    };
    code.into()
}

fn state(error: BankError) -> Failure {
    let code = match error {
        BankError::AlreadyArchived => ErrorCode::BankAlreadyArchived,
        BankError::NotArchived => ErrorCode::BankNotArchived,
        BankError::Uncreated | BankError::CreatedTwice => ErrorCode::InternalError,
    };
    code.into()
}

fn write(error: &WriteError) -> Failure {
    match error {
        WriteError::IdTaken => ErrorCode::AlreadyExists.naming("id"),
        WriteError::NameTaken => ErrorCode::NameTaken.naming("name"),
        WriteError::Stale => ErrorCode::VersionConflict.into(),
        WriteError::Port(error) => port(error),
    }
}

/// The answer to `error`.
pub(super) fn refusal(error: &BankRefusal) -> Failure {
    match error {
        BankRefusal::Unknown => ErrorCode::NotFound.into(),
        BankRefusal::State(error) => state(*error),
        BankRefusal::Write(error) => write(error),
        BankRefusal::Port(error) => port(error),
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused(error: &BankRefusal, seen: Precondition) -> Failure {
    match error {
        BankRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other),
    }
}
