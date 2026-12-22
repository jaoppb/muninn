//! What goes into and comes out of the store port.

use super::{Aggregate, EventContext, ExpectedVersion, NonEmpty, StreamVersion};
use crate::ids::UserId;

/// One stream of an aggregate, as seen by its owner: the acting user.
#[derive(Debug)]
pub struct StreamRef<A: Aggregate> {
    owner: UserId,
    identity: A::Identity,
}

impl<A: Aggregate> Clone for StreamRef<A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A: Aggregate> Copy for StreamRef<A> {}

impl<A: Aggregate> StreamRef<A> {
    /// The stream of aggregate `aggregate_id`, owned by `owner`.
    #[must_use]
    pub const fn new(owner: UserId, aggregate_id: A::Identity) -> Self {
        Self {
            owner,
            identity: aggregate_id,
        }
    }

    /// The acting user.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The aggregate id.
    #[must_use]
    pub const fn aggregate_id(&self) -> A::Identity {
        self.identity
    }
}

/// The events of one atomic append.
#[derive(Debug)]
pub struct StreamWrite<A: Aggregate> {
    expected: ExpectedVersion,
    events: NonEmpty<A::Event>,
    context: EventContext,
}

impl<A: Aggregate> StreamWrite<A> {
    /// Appends `events` if the stream is where `expected` says.
    #[must_use]
    pub const fn new(
        expected: ExpectedVersion,
        events: NonEmpty<A::Event>,
        context: EventContext,
    ) -> Self {
        Self {
            expected,
            events,
            context,
        }
    }

    /// Where the caller believes the stream is.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// The events to append, in order.
    #[must_use]
    pub const fn events(&self) -> &NonEmpty<A::Event> {
        &self.events
    }

    /// The metadata of the events.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }

    /// Takes the events.
    #[must_use]
    pub fn into_events(self) -> NonEmpty<A::Event> {
        self.events
    }
}

/// A stream as read from the store.
#[derive(Debug)]
pub struct LoadedStream<A: Aggregate> {
    events: NonEmpty<A::Event>,
    version: StreamVersion,
}

impl<A: Aggregate> LoadedStream<A> {
    /// The events of a stream at `version`.
    #[must_use]
    pub const fn new(events: NonEmpty<A::Event>, version: StreamVersion) -> Self {
        Self { events, version }
    }

    /// The events in stream order.
    #[must_use]
    pub const fn events(&self) -> &NonEmpty<A::Event> {
        &self.events
    }

    /// The version to expect on the next append.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }

    /// Takes the events.
    #[must_use]
    pub fn into_events(self) -> NonEmpty<A::Event> {
        self.events
    }
}
