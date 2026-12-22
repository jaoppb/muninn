//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

use crate::domain::TagError;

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
    /// A new tag with an id that is used.
    #[error("a tag with this id exists")]
    IdTaken,
    /// Another tag of the person has the name.
    #[error("another tag has this name")]
    NameTaken,
    /// Someone else changed the tag first.
    #[error("the tag changed meanwhile")]
    Stale,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why a tag use case refused.
#[derive(Debug, thiserror::Error)]
pub enum TagRefusal {
    /// The person has no such tag.
    #[error("there is no such tag")]
    Unknown,
    /// The state of the tag refuses the change.
    #[error(transparent)]
    State(#[from] TagError),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
