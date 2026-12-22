//! Reading stored rows, and opening their payloads.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{EventContext, StreamVersion};
use muninn_core::ids::{EventId, UserId};
use rusqlite::Row;
use rusqlite::types::Type;

use super::record::{Envelope, EventHeader, EventKind, StreamName, StreamPosition, Written};
use crate::store::keys::SecretKey;

/// The only payload scheme: XChaCha20-Poly1305 under the owner's key.
pub(super) const PAYLOAD_SCHEME: i64 = 1;

/// The columns [`SealedEvent::from_row`] reads, in its order.
pub(super) const COLUMNS: &str = "global_sequence, event_id, recorded_at, stream_type, stream_id, \
     owner_id, version, event_type, schema_version, actor_id, occurred_at, correlation_id, \
     causation_id, payload_scheme, payload";

/// A row as stored.
#[derive(Debug)]
pub(super) struct SealedEvent {
    envelope: Envelope,
    scheme: i64,
    payload: Vec<u8>,
}

impl SealedEvent {
    pub(super) const fn envelope(&self) -> &Envelope {
        &self.envelope
    }

    pub(super) fn into_envelope(self) -> Envelope {
        self.envelope
    }

    pub(super) fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        let header = EventHeader::new(
            converted(0, u64::try_from(row.get::<_, i64>(0)?))?,
            EventId::from(uuid_at(row, 1)?),
            Instant::from_unix_millis(row.get(2)?),
        );
        let kind = EventKind::new(row.get(7)?, row.get(8)?);
        let written = Written::new(kind, context_at(row)?);
        let envelope = Envelope::new(header, stream_at(row)?, written);
        Ok(Self {
            envelope,
            scheme: row.get(13)?,
            payload: row.get(14)?,
        })
    }

    /// The record, if the scheme is known and the payload opens with `key` for this row.
    pub(super) fn open(&self, key: &SecretKey) -> Option<Vec<u8>> {
        let known = (self.scheme == PAYLOAD_SCHEME).then_some(key)?;
        known.open(&self.payload, &self.envelope.binding()).ok()
    }
}

fn stream_at(row: &Row<'_>) -> rusqlite::Result<StreamPosition> {
    let name = StreamName::new(row.get(3)?, uuid_at(row, 4)?);
    let owner = UserId::from(uuid_at(row, 5)?);
    Ok(StreamPosition::new(name, owner, version_at(row, 6)?))
}

fn context_at(row: &Row<'_>) -> rusqlite::Result<EventContext> {
    let actor = UserId::from(uuid_at(row, 9)?);
    let occurred = Instant::from_unix_millis(row.get(10)?);
    let context = EventContext::new(actor, occurred, uuid_at(row, 11)?.into());
    let cause: Option<String> = row.get(12)?;
    cause.map_or(Ok(context), |cause| {
        let cause = converted(12, Uuid::parse_str(&cause))?;
        Ok(context.caused_by(cause.into()))
    })
}

fn uuid_at(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    converted(column, Uuid::parse_str(&row.get::<_, String>(column)?))
}

/// A stored version: a positive integer.
pub(super) fn version_at(row: &Row<'_>, column: usize) -> rusqlite::Result<StreamVersion> {
    let position = converted(column, u64::try_from(row.get::<_, i64>(column)?))?;
    let position = std::num::NonZeroU64::try_from(position);
    converted(column, position).map(StreamVersion::new)
}

fn converted<T, E>(column: usize, value: Result<T, E>) -> rusqlite::Result<T>
where
    E: std::error::Error + Send + Sync + 'static,
{
    value.map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(error))
    })
}
