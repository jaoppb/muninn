//! The envelope of a stored event and what binds its payload to it.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{EventContext, StreamVersion};
use muninn_core::ids::{EventId, UserId};

/// Where an event sits in the store as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventHeader {
    sequence: u64,
    event_id: EventId,
    recorded_at: Instant,
}

impl EventHeader {
    pub(super) const fn new(sequence: u64, event_id: EventId, recorded_at: Instant) -> Self {
        Self {
            sequence,
            event_id,
            recorded_at,
        }
    }

    /// The global sequence, from 1.
    #[must_use]
    pub const fn sequence(&self) -> u64 {
        self.sequence
    }

    /// The event's id.
    #[must_use]
    pub const fn event_id(&self) -> EventId {
        self.event_id
    }

    /// When the store inserted it.
    #[must_use]
    pub const fn recorded_at(&self) -> Instant {
        self.recorded_at
    }
}

/// The stream of an event and its place in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamPosition {
    stream_type: String,
    stream_id: Uuid,
    owner: UserId,
    version: StreamVersion,
}

impl StreamPosition {
    pub(super) fn new(name: StreamName, owner: UserId, version: StreamVersion) -> Self {
        Self {
            stream_type: name.stream_type,
            stream_id: name.stream_id,
            owner,
            version,
        }
    }

    /// The `<slice>.<aggregate>`.
    #[must_use]
    pub fn stream_type(&self) -> &str {
        &self.stream_type
    }

    /// The aggregate id.
    #[must_use]
    pub const fn stream_id(&self) -> Uuid {
        self.stream_id
    }

    /// The user the stream belongs to.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The event's version in the stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

/// What kind of event a payload is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventKind {
    event_type: String,
    schema_version: u32,
}

/// A stream's type and id.
#[derive(Debug)]
pub(super) struct StreamName {
    stream_type: String,
    stream_id: Uuid,
}

impl StreamName {
    pub(super) const fn new(stream_type: String, stream_id: Uuid) -> Self {
        Self {
            stream_type,
            stream_id,
        }
    }
}

/// What an event is and why it happened.
#[derive(Debug)]
pub(super) struct Written {
    kind: EventKind,
    context: EventContext,
}

impl Written {
    pub(super) const fn new(kind: EventKind, context: EventContext) -> Self {
        Self { kind, context }
    }
}

impl EventKind {
    pub(super) const fn new(event_type: String, schema_version: u32) -> Self {
        Self {
            event_type,
            schema_version,
        }
    }

    /// The `<slice>.<EventName>`.
    #[must_use]
    pub fn event_type(&self) -> &str {
        &self.event_type
    }

    /// The version of its JSON shape.
    #[must_use]
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }
}

/// Everything about a stored event that is in the clear.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    header: EventHeader,
    stream: StreamPosition,
    kind: EventKind,
    context: EventContext,
}

impl Envelope {
    pub(super) fn new(header: EventHeader, stream: StreamPosition, written: Written) -> Self {
        Self {
            header,
            stream,
            kind: written.kind,
            context: written.context,
        }
    }

    /// The same envelope at the sequence the database gave it, which the binding leaves out.
    pub(super) const fn sequenced(mut self, sequence: u64) -> Self {
        self.header.sequence = sequence;
        self
    }

    /// The store-wide position and identity.
    #[must_use]
    pub const fn header(&self) -> &EventHeader {
        &self.header
    }

    /// The stream and version.
    #[must_use]
    pub const fn stream(&self) -> &StreamPosition {
        &self.stream
    }

    /// The type and shape version.
    #[must_use]
    pub const fn kind(&self) -> &EventKind {
        &self.kind
    }

    /// Who caused it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }

    /// The associated data that binds a payload to this row.
    pub(super) fn binding(&self) -> Vec<u8> {
        let Self { stream, kind, .. } = self;
        format!(
            "{}\n{}\n{}\n{}\n{}\n{}\n{}\n",
            self.header.event_id,
            stream.stream_type,
            stream.stream_id,
            stream.version.get(),
            kind.event_type,
            kind.schema_version,
            stream.owner,
        )
        .into_bytes()
    }
}

/// The payload of an event read from the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredPayload {
    /// The decrypted JSON record.
    Json(Vec<u8>),
    /// The owner's key was destroyed: the record is gone for good.
    KeyDestroyed,
}

/// One event as the log yields it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredEvent {
    envelope: Envelope,
    payload: StoredPayload,
}

impl StoredEvent {
    pub(super) const fn new(envelope: Envelope, payload: StoredPayload) -> Self {
        Self { envelope, payload }
    }

    /// The cleartext part.
    #[must_use]
    pub const fn envelope(&self) -> &Envelope {
        &self.envelope
    }

    /// The record, or why there is none.
    #[must_use]
    pub const fn payload(&self) -> &StoredPayload {
        &self.payload
    }
}
