//! The in-memory adapter: domain events held directly, with no codec and no encryption.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::Uuid;
use muninn_core::event_store::{
    Aggregate, AppendError, EventStream, LoadError, LoadedStream, StreamRef, StreamVersion,
    StreamWrite,
};
use muninn_core::ids::UserId;

use super::names::slice_of;
use super::{non_empty, position_for};

struct Stream<E> {
    owner: UserId,
    events: Vec<E>,
}

type Streams<E> = HashMap<Uuid, Stream<E>>;

/// The streams of one aggregate in memory. Clones share them.
pub struct MemoryEventStream<A: Aggregate> {
    streams: Arc<Mutex<Streams<A::Event>>>,
}

impl<A: Aggregate> Clone for MemoryEventStream<A> {
    fn clone(&self) -> Self {
        Self {
            streams: Arc::clone(&self.streams),
        }
    }
}

impl<A: Aggregate> Default for MemoryEventStream<A> {
    fn default() -> Self {
        Self {
            streams: Arc::default(),
        }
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
    fn streams(&self) -> MutexGuard<'_, Streams<A::Event>> {
        self.streams.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The events of a stream the owner has.
    fn history(&self, stream: StreamRef<A>) -> Option<Vec<A::Event>> {
        let key: Uuid = stream.aggregate_id().into();
        self.streams()
            .get(&key)
            .filter(|found| found.owner == stream.owner())
            .map(|found| found.events.clone())
    }

    fn loaded(&self, stream: StreamRef<A>) -> Option<LoadedStream<A>> {
        let events = self.history(stream)?;
        let version = version_of(&events)?;
        Some(LoadedStream::new(non_empty(events)?, version))
    }

    fn appended(
        &self,
        stream: StreamRef<A>,
        write: StreamWrite<A>,
    ) -> Result<StreamVersion, AppendError> {
        slice_of(A::STREAM_TYPE).map_err(|error| AppendError::Storage(error.into()))?;
        let mut streams = self.streams();
        let entry = streams.entry(stream.aggregate_id().into());
        let head = head_of(&entry, stream.owner())?;
        position_for(head, write.expected())?;
        let found = entry.or_insert_with(|| Stream {
            owner: stream.owner(),
            events: Vec::new(),
        });
        found.events.extend(write.into_events());
        let version = version_of(&found.events);
        drop(streams);
        version.ok_or_else(|| AppendError::Storage("the stream is full".into()))
    }
}

/// The version of the stream in `entry`, which must be the owner's if it exists.
fn head_of<E>(
    entry: &Entry<'_, Uuid, Stream<E>>,
    owner: UserId,
) -> Result<Option<StreamVersion>, AppendError> {
    let Entry::Occupied(found) = entry else {
        return Ok(None);
    };
    let mine = (found.get().owner == owner).then(|| found.get());
    let stream = mine.ok_or(AppendError::NotFound)?;
    Ok(version_of(&stream.events))
}

fn version_of<E>(events: &[E]) -> Option<StreamVersion> {
    let count = u64::try_from(events.len()).ok()?;
    std::num::NonZeroU64::new(count).map(StreamVersion::new)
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
}
