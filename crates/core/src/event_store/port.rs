//! The store port that use cases call.

use std::future::Future;

use super::{
    Aggregate, AppendError, LoadError, LoadedStream, Part, StreamRef, StreamVersion, StreamWrite,
};

/// Loads and appends the streams of one aggregate. Implementations report a stream owned by
/// another user as not found, and check that before the version.
pub trait EventStream<A: Aggregate>: Send + Sync {
    /// The events of a stream and its version.
    fn load(
        &self,
        stream: StreamRef<A>,
    ) -> impl Future<Output = Result<LoadedStream<A>, LoadError>> + Send;

    /// Appends to one stream, atomically, and returns its new version.
    fn append(
        &self,
        stream: StreamRef<A>,
        write: StreamWrite<A>,
    ) -> impl Future<Output = Result<StreamVersion, AppendError>> + Send;

    /// Stages the write of one stream for [`AtomicAppend`](super::AtomicAppend). Nothing is
    /// written, and the stream is only checked, when the append runs.
    ///
    /// # Errors
    ///
    /// [`AppendError::Storage`] when the events cannot be prepared.
    fn stage(&self, stream: StreamRef<A>, write: StreamWrite<A>) -> Result<Part, AppendError>;
}
