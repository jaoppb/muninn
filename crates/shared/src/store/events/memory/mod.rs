//! The in-memory adapter: domain events held directly, with no codec and no encryption.

mod staged;
mod store;

use std::fmt;
use std::future::{Future, ready};
use std::marker::PhantomData;

use muninn_core::Uuid;
use muninn_core::event_store::{
    Aggregate, AppendError, EventStream, LoadError, LoadedStream, Part, StreamRef, StreamVersion,
    StreamWrite,
};

use self::staged::{Pending, Staged};
pub use self::store::MemoryStore;
use super::batch::Target;
use super::names::slice_of;
use super::non_empty;

/// The streams of one aggregate in memory. Clones share them, and so do the adapters of one
/// [`MemoryStore`].
pub struct MemoryEventStream<A: Aggregate> {
    store: MemoryStore,
    aggregate: PhantomData<fn() -> A>,
}

impl<A: Aggregate> Clone for MemoryEventStream<A> {
    fn clone(&self) -> Self {
        Self::within(self.store.clone())
    }
}

impl<A: Aggregate> Default for MemoryEventStream<A> {
    fn default() -> Self {
        Self::within(MemoryStore::default())
    }
}

impl<A: Aggregate> fmt::Debug for MemoryEventStream<A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MemoryEventStream")
            .finish_non_exhaustive()
    }
}

impl<A: Aggregate> MemoryEventStream<A> {
    pub(super) const fn within(store: MemoryStore) -> Self {
        Self {
            store,
            aggregate: PhantomData,
        }
    }

    /// The store these streams are in, for an append over several of them.
    #[must_use]
    pub const fn store(&self) -> &MemoryStore {
        &self.store
    }

    fn target(stream: StreamRef<A>) -> Target {
        let stream_id: Uuid = stream.aggregate_id().into();
        Target::new(A::STREAM_TYPE, stream_id, stream.owner())
    }

    fn loaded(&self, stream: StreamRef<A>) -> Option<LoadedStream<A>> {
        let target = Self::target(stream);
        let streams = self.store.streams();
        let version = streams.head(target).ok()??;
        let events = streams.owned(target)?.events::<A::Event>()?.clone();
        drop(streams);
        Some(LoadedStream::new(non_empty(events)?, version))
    }

    fn staged(stream: StreamRef<A>, write: StreamWrite<A>) -> Result<Pending<A>, AppendError> {
        slice_of(A::STREAM_TYPE).map_err(|error| AppendError::Storage(error.into()))?;
        let expected = write.expected();
        let events = write.into_events().into_iter().collect();
        Ok(Pending::new(Self::target(stream), expected, events))
    }

    fn appended(
        &self,
        stream: StreamRef<A>,
        write: StreamWrite<A>,
    ) -> Result<StreamVersion, AppendError> {
        let staged = Box::new(Self::staged(stream, write)?);
        let mut streams = self.store.streams();
        staged.check(&streams)?;
        let target = staged.target();
        staged.commit(&mut streams);
        let version = streams.head(target);
        drop(streams);
        version?.ok_or_else(|| AppendError::Storage("the stream is full".into()))
    }
}

impl<A: Aggregate> EventStream<A> for MemoryEventStream<A> {
    fn load(
        &self,
        stream: StreamRef<A>,
    ) -> impl Future<Output = Result<LoadedStream<A>, LoadError>> + Send {
        ready(self.loaded(stream).ok_or(LoadError::NotFound))
    }

    fn append(
        &self,
        stream: StreamRef<A>,
        write: StreamWrite<A>,
    ) -> impl Future<Output = Result<StreamVersion, AppendError>> + Send {
        ready(self.appended(stream, write))
    }

    fn stage(&self, stream: StreamRef<A>, write: StreamWrite<A>) -> Result<Part, AppendError> {
        let staged: Box<dyn Staged> = Box::new(Self::staged(stream, write)?);
        Ok(Part::new(staged))
    }
}
