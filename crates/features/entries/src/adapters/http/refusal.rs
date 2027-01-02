//! From a refused use case to an error body. Causes are logged and never returned.

use std::error::Error;

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use super::HttpKind;
use crate::application::{ItemRefusal, PortError, WriteError};
use crate::domain::ItemError;

pub(super) fn port(error: &PortError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "entries failed");
    let code = match error {
        PortError::Busy(_) => ErrorCode::Unavailable,
        PortError::Failed(_) => ErrorCode::InternalError,
    };
    code.into()
}

fn state<K: HttpKind>(error: ItemError) -> Failure {
    let code = match error {
        ItemError::AlreadyArchived => K::ALREADY_ARCHIVED,
        ItemError::NotArchived => K::NOT_ARCHIVED,
        ItemError::Uncreated | ItemError::CreatedTwice => ErrorCode::InternalError,
    };
    code.into()
}

pub(super) fn write(error: &WriteError) -> Failure {
    match error {
        WriteError::IdTaken => ErrorCode::AlreadyExists.naming("id"),
        WriteError::NameTaken => ErrorCode::NameTaken.naming("name"),
        WriteError::Stale | WriteError::Moved => ErrorCode::VersionConflict.into(),
        WriteError::Port(error) => port(error),
    }
}

/// The answer to `error`.
pub(super) fn refusal<K: HttpKind>(error: &ItemRefusal) -> Failure {
    match error {
        ItemRefusal::Unknown => ErrorCode::NotFound.into(),
        ItemRefusal::State(error) => state::<K>(*error),
        ItemRefusal::Write(error) => write(error),
        ItemRefusal::Port(error) => port(error),
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused<K: HttpKind>(error: &ItemRefusal, seen: Precondition) -> Failure {
    match error {
        ItemRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal::<K>(other),
    }
}
