//! One append: one `BEGIN IMMEDIATE` transaction, all or nothing.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate, AppendError, Cause, EventContext, ExpectedVersion, StreamVersion, StreamWrite,
};
use muninn_core::ids::UserId;
use rusqlite::{Connection, OptionalExtension as _, Transaction, TransactionBehavior, params};

use super::codec::EncodedEvent;
use super::position_for;
use super::record::{Envelope, EventHeader, EventKind, StreamName, StreamPosition, Written};
use super::row::{PAYLOAD_SCHEME, version_at};
use crate::store::Store;
use crate::store::keys::{SecretKey, UserKeyError, find_or_create};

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

struct Head {
    owner: String,
    version: StreamVersion,
}

fn storage(error: impl Into<Cause>) -> AppendError {
    AppendError::Storage(error.into())
}

pub(super) fn append(
    connection: &mut Connection,
    store: &Store,
    batch: &Batch,
) -> Result<StreamVersion, AppendError> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(storage)?;
    let position = position(&transaction, batch)?;
    let key = user_key(&transaction, store, batch.target.owner)?;
    let writer = Writer {
        transaction: &transaction,
        store,
        key,
        stamp: Stamp {
            batch,
            recorded_at: store.sources().clock().now(),
        },
    };
    let version = writer.insert_all(position)?;
    transaction.commit().map_err(storage)?;
    Ok(version)
}

/// Where the stream is, after checking that it is the owner's and where the caller expects.
fn position(transaction: &Transaction<'_>, batch: &Batch) -> Result<u64, AppendError> {
    let head = head(transaction, batch.target).map_err(storage)?;
    let owner = batch.target.owner.to_string();
    if head.as_ref().is_some_and(|head| head.owner != owner) {
        return Err(AppendError::NotFound);
    }
    // A destroyed key fails the append whatever version was expected.
    let destroyed = transaction
        .query_row(
            "SELECT 1 FROM user_keys WHERE user_id = ?1 AND destroyed_at IS NOT NULL",
            [owner],
            |_| Ok(()),
        )
        .optional()
        .map_err(storage)?;
    if destroyed.is_some() {
        return Err(AppendError::KeyDestroyed);
    }
    position_for(head.map(|head| head.version), batch.expected)
}

fn head(transaction: &Transaction<'_>, target: Target) -> rusqlite::Result<Option<Head>> {
    let query = "SELECT owner_id, version FROM events
                 WHERE stream_type = ?1 AND stream_id = ?2 ORDER BY version DESC LIMIT 1";
    let stream = params![target.stream_type(), target.stream_id().to_string()];
    let read = |row: &rusqlite::Row<'_>| {
        Ok(Head {
            owner: row.get(0)?,
            version: version_at(row, 1)?,
        })
    };
    transaction.query_row(query, stream, read).optional()
}

fn user_key(
    transaction: &Transaction<'_>,
    store: &Store,
    owner: UserId,
) -> Result<SecretKey, AppendError> {
    let now = store.sources().clock().now();
    find_or_create(store.vault(transaction), owner, now).map_err(|error| match error {
        UserKeyError::Destroyed => AppendError::KeyDestroyed,
        other => storage(other),
    })
}

fn version_after(position: u64, offset: u64) -> Result<StreamVersion, AppendError> {
    let version = position
        .checked_add(offset)
        .and_then(std::num::NonZeroU64::new);
    version
        .map(StreamVersion::new)
        .ok_or_else(|| storage("the stream is full"))
}

/// What every event of one append shares.
struct Stamp<'append> {
    batch: &'append Batch,
    recorded_at: Instant,
}

struct Writer<'append> {
    transaction: &'append Transaction<'append>,
    store: &'append Store,
    key: SecretKey,
    stamp: Stamp<'append>,
}

impl Writer<'_> {
    /// Inserts the events after `position` and returns the new version.
    fn insert_all(&self, position: u64) -> Result<StreamVersion, AppendError> {
        let versions = (1..).map(|offset| version_after(position, offset));
        let mut numbered = versions.zip(&self.stamp.batch.events);
        let last = numbered.try_fold(None, |_, (next, event)| self.insert_at(next, event))?;
        last.ok_or_else(|| storage("nothing to append"))
    }

    fn insert_at(
        &self,
        next: Result<StreamVersion, AppendError>,
        event: &EncodedEvent,
    ) -> Result<Option<StreamVersion>, AppendError> {
        let version = next?;
        let envelope = self.envelope(version, event);
        let payload = self.key.seal(event.json(), &envelope.binding());
        let payload = payload.map_err(storage)?;
        insert(self.transaction, &envelope, &payload).map_err(storage)?;
        Ok(Some(version))
    }

    fn envelope(&self, version: StreamVersion, event: &EncodedEvent) -> Envelope {
        let Stamp { batch, recorded_at } = self.stamp;
        let event_id = self.store.sources().ids().next_uuid().into();
        let header = EventHeader::new(0, event_id, recorded_at);
        let name = StreamName::new(batch.target.stream_type.to_owned(), batch.target.stream_id);
        let stream = StreamPosition::new(name, batch.target.owner, version);
        let kind = EventKind::new(event.event_type().to_owned(), event.schema_version());
        Envelope::new(header, stream, Written::new(kind, batch.context))
    }
}

const INSERT: &str = "INSERT INTO events (event_id, stream_type, stream_id, version, event_type,
    schema_version, payload_scheme, payload, owner_id, actor_id, occurred_at, recorded_at,
    correlation_id, causation_id)
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)";

fn insert(transaction: &Transaction<'_>, envelope: &Envelope, payload: &[u8]) -> Result<(), Cause> {
    let (header, stream, kind) = (envelope.header(), envelope.stream(), envelope.kind());
    let context = envelope.context();
    let row = params![
        header.event_id().to_string(),
        stream.stream_type(),
        stream.stream_id().to_string(),
        i64::try_from(stream.version().get().get())?,
        kind.event_type(),
        kind.schema_version(),
        PAYLOAD_SCHEME,
        payload,
        stream.owner().to_string(),
        context.actor().to_string(),
        context.occurred_at().unix_millis(),
        header.recorded_at().unix_millis(),
        context.correlation().to_string(),
        context.causation().map(|cause| cause.to_string()),
    ];
    transaction.execute(INSERT, row)?;
    Ok(())
}
