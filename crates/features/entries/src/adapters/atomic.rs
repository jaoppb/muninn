//! How an atomic append that wrote nothing reads for the stream it was made for.

use muninn_core::event_store::{AppendError, AtomicError, Cause};

/// Why nothing was written.
pub(super) enum Unwritten {
    /// The first part, the stream the write is about, was refused.
    Own(AppendError),
    /// Another stream written or relied on changed first.
    Moved,
    /// The store failed.
    Store(Cause),
}

/// Reads `error` for the stream of the first part.
pub(super) fn unwritten(error: AtomicError) -> Unwritten {
    use AppendError::{NotFound, VersionConflict};
    match error {
        AtomicError::Part { index, error } if index.get() == 0 => Unwritten::Own(error),
        AtomicError::Part {
            error: VersionConflict { .. } | NotFound,
            ..
        }
        | AtomicError::Guard { .. } => Unwritten::Moved,
        AtomicError::Part { error, .. } => Unwritten::Store(error.into()),
        AtomicError::Storage(cause) => Unwritten::Store(cause),
    }
}
