//! The streams of every aggregate in memory, so one append can write several of them.

use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::future::{Future, ready};
use std::num::NonZeroU64;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::event_store::{
    Aggregate, AppendError, AtomicAppend, AtomicError, AtomicWrite, Guard, Part, PartIndex,
    StreamVersion,
};

use super::MemoryEventStream;
use super::staged::Staged;
use crate::store::events::batch::{StreamKey, Target};
use crate::store::events::position_for;

/// The events of one stream: a `Vec` of its aggregate's events.
pub(super) struct Stream {
    target: Target,
    events: Box<dyn Any + Send + Sync>,
    length: u64,
}

impl Stream {
    pub(super) fn new(target: Target, events: Box<dyn Any + Send + Sync>) -> Self {
        Self {
            target,
            events,
            length: 0,
        }
    }

    pub(super) fn events<E: 'static>(&self) -> Option<&Vec<E>> {
        self.events.downcast_ref()
    }

    /// Adds `events`, unless the stream holds another type of event.
    pub(super) fn extend<E: 'static>(&mut self, events: Vec<E>) {
        let stored = self.events.downcast_mut::<Vec<E>>();
        let length = stored.map(|stored| extended(stored, events));
        let length = length.and_then(|length| u64::try_from(length).ok());
        self.length = length.unwrap_or(self.length);
    }

    pub(super) fn version(&self) -> Option<StreamVersion> {
        NonZeroU64::new(self.length).map(StreamVersion::new)
    }
}

/// The streams by stored type and id.
#[derive(Default)]
pub(super) struct Streams(HashMap<StreamKey, Stream>);

impl Streams {
    /// The stream at `target`, whoever owns it.
    pub(super) fn owned(&self, target: Target) -> Option<&Stream> {
        self.0.get(&target.key())
    }

    /// The stream `fresh` is for: the one already there, or `fresh`.
    pub(super) fn open(&mut self, fresh: Stream) -> &mut Stream {
        self.0.entry(fresh.target.key()).or_insert(fresh)
    }

    /// The version of the stream, which must be the owner's if it exists.
    pub(super) fn head(&self, target: Target) -> Result<Option<StreamVersion>, AppendError> {
        let found = self.owned(target);
        let mine = found.map(|stream| owned_by(stream, target));
        Ok(mine.transpose()?.and_then(Stream::version))
    }

    fn held(&self, guard: Guard) -> Result<(), AppendError> {
        let target = Target::new(guard.stream_type(), guard.stream_id(), guard.owner());
        position_for(self.head(target)?, guard.expected()).map(drop)
    }
}

/// Every stream held in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryStore {
    streams: Arc<Mutex<Streams>>,
}

impl fmt::Debug for MemoryStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MemoryStore")
            .finish_non_exhaustive()
    }
}

impl MemoryStore {
    /// The streams of one aggregate in this store.
    #[must_use]
    pub fn events<A: Aggregate>(&self) -> MemoryEventStream<A> {
        MemoryEventStream::within(self.clone())
    }

    pub(super) fn streams(&self) -> MutexGuard<'_, Streams> {
        self.streams.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn appended(&self, write: AtomicWrite) -> Result<(), AtomicError> {
        let mut streams = self.streams();
        let mut guards = write.guards().iter().copied();
        guards.try_for_each(|guard| held(&streams, guard))?;
        let parts = staged(write)?;
        let mut checks = parts.iter().enumerate();
        checks.try_for_each(|(position, part)| checked(&streams, position, part.as_ref()))?;
        commit(&mut streams, parts);
        drop(streams);
        Ok(())
    }
}

fn extended<E>(stored: &mut Vec<E>, events: Vec<E>) -> usize {
    stored.extend(events);
    stored.len()
}

fn commit(streams: &mut Streams, parts: Vec<Box<dyn Staged>>) {
    for part in parts {
        part.commit(streams);
    }
}

fn owned_by(stream: &Stream, target: Target) -> Result<&Stream, AppendError> {
    if stream.target.owner() == target.owner() {
        return Ok(stream);
    }
    Err(AppendError::NotFound)
}

fn held(streams: &Streams, guard: Guard) -> Result<(), AtomicError> {
    streams
        .held(guard)
        .map_err(|error| AtomicError::Guard { guard, error })
}

fn checked(streams: &Streams, position: usize, part: &dyn Staged) -> Result<(), AtomicError> {
    let index = PartIndex::new(position);
    part.check(streams)
        .map_err(|error| AtomicError::Part { index, error })
}

/// The staged parts of `write`, which must be this adapter's and each for another stream.
fn staged(write: AtomicWrite) -> Result<Vec<Box<dyn Staged>>, AtomicError> {
    let parts = write.into_parts().into_iter();
    let parts = parts.map(Part::into_staged::<Box<dyn Staged>>);
    let parts = parts.collect::<Option<Vec<_>>>();
    let parts = parts.ok_or_else(|| storage("a part was staged by another store"))?;
    let mut seen = HashSet::new();
    if parts.iter().all(|part| seen.insert(part.target().key())) {
        return Ok(parts);
    }
    Err(storage("two parts write the same stream"))
}

fn storage(reason: &str) -> AtomicError {
    AtomicError::Storage(reason.into())
}

impl AtomicAppend for MemoryStore {
    fn append(&self, write: AtomicWrite) -> impl Future<Output = Result<(), AtomicError>> + Send {
        ready(self.appended(write))
    }
}
