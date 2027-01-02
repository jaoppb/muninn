//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

use crate::domain::{MethodNotAccepted, RecurrenceError, Reference};

/// A repository that failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Likely to pass: the client may retry.
    #[error("the recurrences store is busy")]
    Busy(#[source] Cause),
    /// Anything else.
    #[error("the recurrences store failed")]
    Failed(#[source] Cause),
}

/// Marks a cause as temporary.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("busy")]
pub struct Busy;

/// Why a change was not stored.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// A declaration with an id that is in use.
    #[error("the id is taken")]
    IdTaken,
    /// Someone else changed the recurrence first.
    #[error("the recurrence changed meanwhile")]
    Stale,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why a record the terms refer to was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ReferenceRefusal {
    /// The person has no such record.
    #[error("there is no such record")]
    Unknown(Reference),
    /// An archived record the recurrence did not already refer to.
    #[error("the record is archived")]
    Archived(Reference),
    /// An account or card in another currency than the value.
    #[error("the currencies differ")]
    CurrencyMismatch,
}

/// Why a recurrence use case refused.
#[derive(Debug, thiserror::Error)]
pub enum RecurrenceRefusal {
    /// The person has no such recurrence.
    #[error("there is no such recurrence")]
    Unknown,
    /// The recurrence does not accept the change.
    #[error(transparent)]
    State(#[from] RecurrenceError),
    /// A record it refers to.
    #[error(transparent)]
    Reference(#[from] ReferenceRefusal),
    /// The payment method.
    #[error(transparent)]
    Method(#[from] MethodNotAccepted),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The id given to the entry of an occurrence is in use.
    #[error("the id of the entry is taken")]
    EntryTaken,
    /// The rules of entries refuse the entry of an occurrence. The cause says how to answer.
    #[error("the entry is refused")]
    Entry(#[source] Cause),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
