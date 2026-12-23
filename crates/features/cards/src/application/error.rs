//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

use crate::domain::CardError;

/// A repository that failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Likely to pass: the client may retry.
    #[error("the cards store is busy")]
    Busy(#[source] Cause),
    /// Anything else.
    #[error("the cards store failed")]
    Failed(#[source] Cause),
}

/// Marks a cause as temporary.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("busy")]
pub struct Busy;

/// Why a change was not stored.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// A new card with an id that is used.
    #[error("a card with this id exists")]
    IdTaken,
    /// Someone else changed the card first.
    #[error("the card changed meanwhile")]
    Stale,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why a card use case refused.
#[derive(Debug, thiserror::Error)]
pub enum CardRefusal {
    /// The person has no such card.
    #[error("there is no such card")]
    Unknown,
    /// The card refuses the change.
    #[error(transparent)]
    State(#[from] CardError),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
