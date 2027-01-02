//! The repository over the event store and the index.

use muninn_core::Uuid;
use muninn_core::event_store::{Cause, EventStream as _, Part, StreamRef, StreamWrite};
use muninn_core::ids::UserId;
use muninn_shared::store::Store;
use muninn_shared::store::events::SqliteEventStream;
use rusqlite::{Connection, params};

use super::codec::RecurrenceCodec;
use crate::adapters::stored;
use crate::application::{Busy, PageQuery, PortError, RecurrenceWrite, Recurrences, WriteError};
use crate::domain::{Recurrence, RecurrenceId, RecurrenceKey, RecurrenceProfile};

/// Recurrences in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteRecurrences(Store);

/// Whether SQLite said another connection holds the database.
fn is_busy(error: &(dyn std::error::Error + 'static)) -> bool {
    let sqlite = error.downcast_ref::<rusqlite::Error>();
    let code = sqlite.and_then(rusqlite::Error::sqlite_error_code);
    matches!(
        code,
        Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked)
    )
}

/// The port error of a failure, temporary when the database was busy.
fn port_error(error: impl Into<Cause>) -> PortError {
    let cause: Cause = error.into();
    let first: &(dyn std::error::Error + 'static) = cause.as_ref();
    let mut chain = std::iter::successors(Some(first), |error| (*error).source());
    if chain.any(is_busy) {
        return PortError::Busy(Busy.into());
    }
    PortError::Failed(cause)
}

fn select_ids(
    connection: &Connection,
    owner: UserId,
    query: PageQuery,
) -> rusqlite::Result<Vec<String>> {
    let sql = "SELECT recurrence_id FROM recurrences_index
               WHERE owner_id = ?1 AND (?2 IS NULL OR recurrence_id < ?2)
               ORDER BY recurrence_id DESC LIMIT ?3";
    let mut statement = connection.prepare(sql)?;
    let cursor = query.cursor().map(|found| found.to_string());
    let row = params![owner.to_string(), cursor, query.reach()];
    let found = statement.query_map(row, |row| row.get(0))?;
    found.collect()
}

fn select_all(connection: &Connection, owner: UserId) -> rusqlite::Result<Vec<String>> {
    let sql = "SELECT recurrence_id FROM recurrences_index
               WHERE owner_id = ?1 ORDER BY recurrence_id";
    let mut statement = connection.prepare(sql)?;
    let found = statement.query_map(params![owner.to_string()], |row| row.get(0))?;
    found.collect()
}

/// What the store is asked to append for `change`.
fn staged(change: &RecurrenceWrite) -> StreamWrite<Recurrence> {
    StreamWrite::new(change.expected(), change.events().clone(), change.context())
}

const fn stream(change: &RecurrenceWrite) -> StreamRef<Recurrence> {
    let key = change.key();
    StreamRef::new(key.owner(), key.recurrence_id())
}

fn key(owner: UserId, text: &str) -> Result<RecurrenceKey, PortError> {
    let found = Uuid::parse_str(text).map_err(port_error)?;
    Ok(RecurrenceKey::new(owner, RecurrenceId::from(found)))
}

async fn loaded(
    recurrences: &SqliteRecurrences,
    owner: UserId,
    ids: Vec<String>,
) -> Result<Vec<RecurrenceProfile>, PortError> {
    let mut profiles = Vec::new();
    for found in ids {
        profiles.extend(recurrences.load(key(owner, &found)?).await?);
    }
    Ok(profiles)
}

impl SqliteRecurrences {
    /// Over `store`, which must have the slice's migrations and read model.
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self(store)
    }

    fn streams(&self) -> SqliteEventStream<Recurrence, RecurrenceCodec> {
        self.0.events(RecurrenceCodec)
    }

    async fn ids(&self, owner: UserId, query: PageQuery) -> Result<Vec<String>, PortError> {
        let found = self
            .0
            .call(move |connection| select_ids(connection, owner, query));
        found.await.map_err(port_error)
    }
}

impl Recurrences for SqliteRecurrences {
    async fn load(&self, key: RecurrenceKey) -> Result<Option<RecurrenceProfile>, PortError> {
        let stream = StreamRef::new(key.owner(), key.recurrence_id());
        let loaded = self.streams().load(stream).await;
        stored::profile(key, loaded, port_error)
    }

    async fn page(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> Result<Vec<RecurrenceProfile>, PortError> {
        let ids = self.ids(owner, query).await?;
        loaded(self, owner, ids).await
    }

    async fn all(&self, owner: UserId) -> Result<Vec<RecurrenceProfile>, PortError> {
        let found = self.0.call(move |connection| select_all(connection, owner));
        let ids = found.await.map_err(port_error)?;
        loaded(self, owner, ids).await
    }

    async fn write(&self, change: RecurrenceWrite) -> Result<(), WriteError> {
        let streams = self.streams();
        let appended = streams.append(stream(&change), staged(&change));
        let refused = |error| stored::refused(change.expected(), error, port_error);
        appended.await.map(drop).map_err(refused)
    }

    fn stage(&self, change: RecurrenceWrite) -> Result<Part, WriteError> {
        let streams = self.streams();
        let part = streams.stage(stream(&change), staged(&change));
        part.map_err(|error| stored::refused(change.expected(), error, port_error))
    }
}
