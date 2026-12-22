//! The errors of the store port.

use std::error::Error;

use super::{ExpectedVersion, StreamVersion};

/// The adapter's own error, kept as the source of a port error.
pub type Cause = Box<dyn Error + Send + Sync>;

/// Why a stream could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// The stream does not exist, or another user owns it.
    #[error("stream not found")]
    NotFound,
    /// The owner's key was destroyed.
    #[error("the owner's key was destroyed")]
    KeyDestroyed,
    /// A stored event cannot be decoded.
    #[error("a stored event cannot be decoded")]
    Undecodable(#[source] Cause),
    /// The store failed.
    #[error("the event store failed")]
    Storage(#[source] Cause),
}

/// Why events could not be appended. Nothing was written.
#[derive(Debug, thiserror::Error)]
pub enum AppendError {
    /// Someone else wrote first. The store never retries.
    #[error("expected {expected:?}, but the stream is at {actual:?}")]
    VersionConflict {
        /// What the caller expected.
        expected: ExpectedVersion,
        /// Where the stream is.
        actual: StreamVersion,
    },
    /// The stream does not exist, or another user owns it.
    #[error("stream not found")]
    NotFound,
    /// The owner's key was destroyed.
    #[error("the owner's key was destroyed")]
    KeyDestroyed,
    /// The store failed.
    #[error("the event store failed")]
    Storage(#[source] Cause),
}
