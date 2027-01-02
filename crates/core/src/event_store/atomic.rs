//! One append over several streams: every part is written, or none is.

use std::any::Any;
use std::fmt;
use std::future::Future;

use super::{Aggregate, AppendError, Cause, ExpectedVersion, NonEmpty, StreamRef, StreamVersion};
use crate::Uuid;
use crate::ids::UserId;

/// The stored type of a stream, [`Aggregate::STREAM_TYPE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StreamKind(&'static str);

/// A stream an atomic append does not write, and where it must still be when the append commits.
///
/// It is plain data, so the slice that owns a record can hand it to the slice that relies on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guard {
    kind: StreamKind,
    stream_id: Uuid,
    owner: UserId,
    expected: ExpectedVersion,
}

impl Guard {
    /// `stream` must be where `expected` says.
    #[must_use]
    pub fn expecting<A: Aggregate>(stream: StreamRef<A>, expected: ExpectedVersion) -> Self {
        Self {
            kind: StreamKind(A::STREAM_TYPE),
            stream_id: stream.aggregate_id().into(),
            owner: stream.owner(),
            expected,
        }
    }

    /// `stream` must still be at `version`.
    #[must_use]
    pub fn held_at<A: Aggregate>(stream: StreamRef<A>, version: StreamVersion) -> Self {
        Self::expecting(stream, ExpectedVersion::Exact(version))
    }

    /// The stored type of the stream.
    #[must_use]
    pub const fn stream_type(&self) -> &'static str {
        self.kind.0
    }

    /// The id of the stream.
    #[must_use]
    pub const fn stream_id(&self) -> Uuid {
        self.stream_id
    }

    /// The user who must own the stream.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// Where the stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }
}

/// The write of one stream, staged by [`EventStream::stage`](super::EventStream::stage) for an
/// atomic append. Only the store that staged it can read it, so it can cross a slice boundary.
pub struct Part(Box<dyn Any + Send>);

impl fmt::Debug for Part {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Part").finish_non_exhaustive()
    }
}

impl Part {
    /// A part holding what an adapter staged.
    #[must_use]
    pub fn new(staged: impl Any + Send) -> Self {
        Self(Box::new(staged))
    }

    /// What the adapter staged, when it is a `T`.
    #[must_use]
    pub fn into_staged<T: Any>(self) -> Option<T> {
        self.0.downcast().ok().map(|staged| *staged)
    }
}

/// The streams one atomic append relies on.
#[derive(Debug, Default)]
struct Guards(Vec<Guard>);

/// The parts of one atomic append and the streams it relies on. Each part writes another stream.
#[derive(Debug)]
pub struct AtomicWrite {
    parts: NonEmpty<Part>,
    guards: Guards,
}

impl AtomicWrite {
    /// An append of `first` alone.
    #[must_use]
    pub fn new(first: Part) -> Self {
        Self {
            parts: NonEmpty::new(first),
            guards: Guards::default(),
        }
    }

    /// Also writes `parts`, after the ones already here.
    #[must_use]
    pub fn and(mut self, parts: impl IntoIterator<Item = Part>) -> Self {
        self.parts.extend(parts);
        self
    }

    /// Also relies on `guards`.
    #[must_use]
    pub fn guarded(mut self, guards: impl IntoIterator<Item = Guard>) -> Self {
        self.guards.0.extend(guards);
        self
    }

    /// The streams relied on.
    #[must_use]
    pub fn guards(&self) -> &[Guard] {
        &self.guards.0
    }

    /// Takes the parts, in the order they were given.
    #[must_use]
    pub fn into_parts(self) -> NonEmpty<Part> {
        self.parts
    }
}

/// Which part of an atomic append, counted from 0 in the order given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartIndex(usize);

impl PartIndex {
    /// The part at `position`.
    #[must_use]
    pub const fn new(position: usize) -> Self {
        Self(position)
    }

    /// The position, from 0.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

/// Why an atomic append wrote nothing.
#[derive(Debug, thiserror::Error)]
pub enum AtomicError {
    /// One part was refused.
    #[error("part {} was refused", index.get())]
    Part {
        /// Which part.
        index: PartIndex,
        /// Why.
        #[source]
        error: AppendError,
    },
    /// A stream relied on is not where the guard says.
    #[error("a guarded stream moved")]
    Guard {
        /// The guard that failed.
        guard: Guard,
        /// How: a conflict, or not found.
        #[source]
        error: AppendError,
    },
    /// The store failed.
    #[error("the event store failed")]
    Storage(#[source] Cause),
}

/// Appends to several streams in one transaction.
pub trait AtomicAppend: Send + Sync {
    /// Checks every guard and writes every part, or changes nothing.
    fn append(&self, write: AtomicWrite) -> impl Future<Output = Result<(), AtomicError>> + Send;
}
