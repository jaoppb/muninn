//! What one append writes, and where.

use muninn_core::Uuid;
use muninn_core::event_store::{Aggregate, EventContext, ExpectedVersion, StreamWrite};
use muninn_core::ids::UserId;

use super::codec::EncodedEvent;

/// The stream written to, with its names already checked.
#[derive(Debug, Clone, Copy)]
pub(super) struct Target {
    stream_type: &'static str,
    stream_id: Uuid,
    owner: UserId,
}

impl Target {
    pub(super) const fn new(stream_type: &'static str, stream_id: Uuid, owner: UserId) -> Self {
        Self {
            stream_type,
            stream_id,
            owner,
        }
    }

    pub(super) const fn stream_type(&self) -> &'static str {
        self.stream_type
    }

    pub(super) const fn stream_id(&self) -> Uuid {
        self.stream_id
    }

    pub(super) const fn owner(&self) -> UserId {
        self.owner
    }

    pub(super) const fn key(&self) -> StreamKey {
        StreamKey {
            stream_type: self.stream_type,
            stream_id: self.stream_id,
        }
    }
}

/// A stream whoever owns it: two writes of one append may not share it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct StreamKey {
    stream_type: &'static str,
    stream_id: Uuid,
}

/// The encoded events of one append.
#[derive(Debug)]
pub(super) struct Batch {
    target: Target,
    expected: ExpectedVersion,
    events: Vec<EncodedEvent>,
    context: EventContext,
}

impl Batch {
    pub(super) const fn target(&self) -> Target {
        self.target
    }

    pub(super) const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    pub(super) const fn context(&self) -> EventContext {
        self.context
    }

    pub(super) fn events(&self) -> &[EncodedEvent] {
        &self.events
    }

    /// The encoded `events` of `write`.
    pub(super) const fn new<A: Aggregate>(
        target: Target,
        write: &StreamWrite<A>,
        events: Vec<EncodedEvent>,
    ) -> Self {
        Self {
            target,
            expected: write.expected(),
            events,
            context: write.context(),
        }
    }
}
