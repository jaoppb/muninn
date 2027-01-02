//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

use crate::domain::ItemError;

/// A repository that failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Likely to pass: the client may retry.
    #[error("the entries store is busy")]
    Busy(#[source] Cause),
    /// Anything else.
    #[error("the entries store failed")]
    Failed(#[source] Cause),
}

/// Marks a cause as temporary.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("busy")]
pub struct Busy;

/// Why a change was not stored.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// A new item with an id that is used.
    #[error("this id is used")]
    IdTaken,
    /// Another item of the kind and person has the name.
    #[error("the name is taken")]
    NameTaken,
    /// Someone else changed the item first.
    #[error("it changed meanwhile")]
    Stale,
    /// Something written or relied on in the same transaction changed first.
    #[error("what it relies on changed meanwhile")]
    Moved,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why a use case on an item refused.
#[derive(Debug, thiserror::Error)]
pub enum ItemRefusal {
    /// The person has no such item.
    #[error("there is no such item")]
    Unknown,
    /// The state of the item refuses the change.
    #[error(transparent)]
    State(#[from] ItemError),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
