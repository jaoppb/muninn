//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

use crate::domain::BankError;

/// A repository that failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Likely to pass: the client may retry.
    #[error("the banks store is busy")]
    Busy(#[source] Cause),
    /// Anything else.
    #[error("the banks store failed")]
    Failed(#[source] Cause),
}

/// Marks a cause as temporary.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("busy")]
pub struct Busy;

/// Why a change was not stored.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// A new bank with an id that is used.
    #[error("a bank with this id exists")]
    IdTaken,
    /// Another bank of the person has the name.
    #[error("the name is taken")]
    NameTaken,
    /// Someone else changed the bank first.
    #[error("the bank changed meanwhile")]
    Stale,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why a bank use case refused.
#[derive(Debug, thiserror::Error)]
pub enum BankRefusal {
    /// The person has no such bank.
    #[error("there is no such bank")]
    Unknown,
    /// The state of the bank refuses the change.
    #[error(transparent)]
    State(#[from] BankError),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
