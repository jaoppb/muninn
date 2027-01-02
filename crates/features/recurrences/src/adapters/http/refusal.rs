//! From a refused use case to an error body. Causes are logged and never returned.

use std::error::Error;

use muninn_core::event_store::Cause;
use muninn_shared::http::{ErrorCode, Failure, Precondition};

use crate::application::{PortError, RecurrenceRefusal, ReferenceRefusal, WriteError};
use crate::domain::{RecurrenceError, Reference};

fn port(error: &PortError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "recurrences failed");
    let code = match error {
        PortError::Busy(_) => ErrorCode::Unavailable,
        PortError::Failed(_) => ErrorCode::InternalError,
    };
    code.into()
}

fn state(error: RecurrenceError) -> Failure {
    let (code, field) = match error {
        RecurrenceError::Ended => (ErrorCode::RecurrenceEnded, None),
        RecurrenceError::AlreadyPaused => (ErrorCode::RecurrenceAlreadyPaused, None),
        RecurrenceError::NotPaused => (ErrorCode::RecurrenceNotPaused, None),
        RecurrenceError::BeforeStart => (ErrorCode::StartsBeforeRecurrence, Some("from")),
        RecurrenceError::FlowChanged => (ErrorCode::RecurrenceKindFixed, Some("terms.type")),
        RecurrenceError::NoRhythmToKeep => (ErrorCode::NoRhythmToKeep, Some("rhythm")),
        RecurrenceError::NoDate => (ErrorCode::NoRecurrenceDate, Some("rule")),
        other => return occurrence(other),
    };
    field.map_or_else(|| code.into(), |field| code.naming(field))
}

/// The answer to what an occurrence refuses. A recurrence that was never declared, or an entry
/// voided for an occurrence it does not confirm, cannot come from a request.
fn occurrence(error: RecurrenceError) -> Failure {
    match error {
        RecurrenceError::NoOccurrence => ErrorCode::NotFound.into(),
        RecurrenceError::OccurrenceConfirmed => ErrorCode::OccurrenceConfirmed.into(),
        RecurrenceError::OccurrenceSkipped => ErrorCode::OccurrenceSkipped.into(),
        RecurrenceError::OccurrenceNotSkipped => ErrorCode::OccurrenceNotSkipped.into(),
        RecurrenceError::OverdueChoiceRequired => {
            ErrorCode::OverdueChoiceRequired.naming("overdue")
        }
        RecurrenceError::AdjustedCurrency => ErrorCode::CurrencyMismatch.naming("value"),
        _ => ErrorCode::InternalError.into(),
    }
}

/// An entry that its own rules refuse, with the answer they give. `crates/server` gives it as
/// the cause of a refused confirmation, so that the answer is the one the entry would get.
#[derive(Debug, thiserror::Error)]
#[error("the entry is refused")]
pub struct EntryRefused(Failure);

impl EntryRefused {
    /// The refusal that answers `failure`.
    #[must_use]
    pub const fn new(failure: Failure) -> Self {
        Self(failure)
    }
}

/// The answer the entries gave, returned as it is.
fn entry(cause: &Cause) -> Failure {
    let refused = cause.downcast_ref::<EntryRefused>();
    let answer = refused.map(|found| found.0.clone());
    answer.unwrap_or_else(|| {
        tracing::error!(cause = %cause, "an entry was refused without an answer");
        ErrorCode::InternalError.into()
    })
}

/// The field of the terms that names a record, and the codes for it.
struct Naming {
    field: &'static str,
    unknown: ErrorCode,
    archived: ErrorCode,
}

impl Naming {
    const fn new(field: &'static str, unknown: ErrorCode) -> Self {
        let archived = match unknown {
            ErrorCode::UnknownAccount => ErrorCode::AccountArchived,
            ErrorCode::UnknownCard => ErrorCode::CardArchived,
            ErrorCode::UnknownPlace => ErrorCode::PlaceArchived,
            ErrorCode::UnknownSource => ErrorCode::SourceArchived,
            _ => ErrorCode::TagArchived,
        };
        Self {
            field,
            unknown,
            archived,
        }
    }

    const fn pointing_at(reference: Reference) -> Self {
        match reference {
            Reference::Account(_) => Self::new("accountId", ErrorCode::UnknownAccount),
            Reference::Card(_) => Self::new("cardId", ErrorCode::UnknownCard),
            Reference::Place(_) => Self::new("placeId", ErrorCode::UnknownPlace),
            Reference::Source(_) => Self::new("sourceId", ErrorCode::UnknownSource),
            Reference::Tag(_) => Self::new("tagIds", ErrorCode::UnknownTag),
        }
    }

    fn refusal(&self, code: ErrorCode) -> Failure {
        code.naming(&format!("terms.{}", self.field))
    }
}

fn reference(refused: ReferenceRefusal) -> Failure {
    match refused {
        ReferenceRefusal::Unknown(found) => {
            let naming = Naming::pointing_at(found);
            naming.refusal(naming.unknown)
        }
        ReferenceRefusal::Archived(found) => {
            let naming = Naming::pointing_at(found);
            naming.refusal(naming.archived)
        }
        ReferenceRefusal::CurrencyMismatch => ErrorCode::CurrencyMismatch.naming("terms.value"),
    }
}

fn write(error: &WriteError) -> Failure {
    match error {
        WriteError::IdTaken => ErrorCode::AlreadyExists.naming("id"),
        WriteError::Stale => ErrorCode::VersionConflict.into(),
        WriteError::Port(error) => port(error),
    }
}

/// The answer to `error`.
pub(super) fn refusal(error: &RecurrenceRefusal) -> Failure {
    match error {
        RecurrenceRefusal::Unknown => ErrorCode::NotFound.into(),
        RecurrenceRefusal::State(error) => state(*error),
        RecurrenceRefusal::Reference(refused) => reference(*refused),
        RecurrenceRefusal::Method(_) => ErrorCode::MethodNotAccepted.naming("terms.method"),
        RecurrenceRefusal::Write(error) => write(error),
        RecurrenceRefusal::Port(error) => port(error),
        RecurrenceRefusal::EntryTaken => ErrorCode::AlreadyExists.naming("entryId"),
        RecurrenceRefusal::Entry(cause) => entry(cause),
    }
}

/// The answer to a refused change: a stale version answers as the request stated it.
pub(super) fn refused(error: &RecurrenceRefusal, seen: Precondition) -> Failure {
    match error {
        RecurrenceRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other),
    }
}
