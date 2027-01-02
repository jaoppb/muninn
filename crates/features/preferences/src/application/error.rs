//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

/// A repository that failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Likely to pass: the client may retry.
    #[error("the preferences store is busy")]
    Busy(#[source] Cause),
    /// Anything else.
    #[error("the preferences store failed")]
    Failed(#[source] Cause),
}

/// Marks a cause as temporary.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("busy")]
pub struct Busy;

/// Why a change was not stored.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// Someone else changed the choice first.
    #[error("the choice changed meanwhile")]
    Stale,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why a preference use case refused.
#[derive(Debug, thiserror::Error)]
pub enum PreferenceRefusal {
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
