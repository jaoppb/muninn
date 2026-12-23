//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

use crate::domain::AccountError;

/// A repository or another slice that failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Likely to pass: the client may retry.
    #[error("the accounts store is busy")]
    Busy(#[source] Cause),
    /// Anything else.
    #[error("the accounts store failed")]
    Failed(#[source] Cause),
}

/// Marks a cause as temporary.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("busy")]
pub struct Busy;

/// Why a change was not stored.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// A new account with an id that is used.
    #[error("a record with this id exists")]
    IdTaken,
    /// Someone else changed the account first.
    #[error("the record changed meanwhile")]
    Stale,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why an account use case refused.
#[derive(Debug, thiserror::Error)]
pub enum AccountRefusal {
    /// The person has no such account.
    #[error("there is no such account")]
    Unknown,
    /// The person has no bank with the id an opening names.
    #[error("there is no such bank")]
    UnknownBank,
    /// The bank an opening names is archived.
    #[error("the bank is archived")]
    ArchivedBank,
    /// The account refuses the change.
    #[error(transparent)]
    State(#[from] AccountError),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
