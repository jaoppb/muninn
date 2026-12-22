//! From a refused use case to an error body. Causes are logged and never returned.

use std::error::Error;

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use crate::application::{PortError, TagRefusal, WriteError};
use crate::domain::TagError;

fn port(error: &PortError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "entries failed");
    let code = match error {
        PortError::Busy(_) => ErrorCode::Unavailable,
        PortError::Failed(_) => ErrorCode::InternalError,
    };
    code.into()
}

fn state(error: TagError) -> Failure {
    let code = match error {
        TagError::AlreadyArchived => ErrorCode::TagAlreadyArchived,
        TagError::NotArchived => ErrorCode::TagNotArchived,
        TagError::Uncreated | TagError::CreatedTwice => ErrorCode::InternalError,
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
pub(super) fn refusal(error: &TagRefusal) -> Failure {
    match error {
        TagRefusal::Unknown => ErrorCode::NotFound.into(),
        TagRefusal::State(error) => state(*error),
        TagRefusal::Write(error) => write(error),
        TagRefusal::Port(error) => port(error),
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused(error: &TagRefusal, seen: Precondition) -> Failure {
    match error {
        TagRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other),
    }
}
