//! How a slice turns its domain events into versioned JSON records and back.

use muninn_core::event_store::Cause;

/// A domain event as its slice writes it: the newest version of its JSON shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedEvent {
    event_type: &'static str,
    schema_version: u32,
    json: Vec<u8>,
}

impl EncodedEvent {
    /// The record of one event. `event_type` is a constant such as
    /// `accounts.BankAccountOpened`, never built from request data.
    #[must_use]
    pub const fn new(event_type: &'static str, schema_version: u32, json: Vec<u8>) -> Self {
        Self {
            event_type,
            schema_version,
            json,
        }
    }

    pub(super) const fn event_type(&self) -> &'static str {
        self.event_type
    }

    pub(super) const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub(super) fn json(&self) -> &[u8] {
        &self.json
    }
}

/// A stored record to decode, in whatever version it was written.
#[derive(Debug, Clone, Copy)]
pub struct RecordedEvent<'record> {
    event_type: &'record str,
    schema_version: u32,
    json: &'record [u8],
}

impl<'record> RecordedEvent<'record> {
    /// A record as stored.
    #[must_use]
    pub const fn new(event_type: &'record str, schema_version: u32, json: &'record [u8]) -> Self {
        Self {
            event_type,
            schema_version,
            json,
        }
    }

    /// The stored `<slice>.<EventName>`.
    #[must_use]
    pub const fn event_type(&self) -> &'record str {
        self.event_type
    }

    /// The version of the JSON shape.
    #[must_use]
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// The JSON record.
    #[must_use]
    pub const fn json(&self) -> &'record [u8] {
        self.json
    }
}

/// A slice's wire format: it writes the newest version and reads every released one.
pub trait EventCodec<E>: Send + Sync + 'static {
    /// The record of `event`.
    ///
    /// # Errors
    ///
    /// When the event cannot be serialized.
    fn encode(&self, event: &E) -> Result<EncodedEvent, Cause>;

    /// The domain event of `record`.
    ///
    /// # Errors
    ///
    /// For an unknown type or version, or a record that does not parse. It is never skipped.
    fn decode(&self, record: RecordedEvent<'_>) -> Result<E, Cause>;
}
