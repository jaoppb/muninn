//! Every stored event after a sequence, at record level, for replays and reports.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::num::NonZeroU32;

use muninn_core::event_store::Cause;
use muninn_core::ids::UserId;
use rusqlite::{Connection, params};

use super::record::{StoredEvent, StoredPayload};
use super::row::{COLUMNS, SealedEvent};
use crate::store::Store;
use crate::store::keys::{SecretKey, UserKeyError, Vault, find};

/// Why the log could not be read.
#[derive(Debug, thiserror::Error)]
pub enum LogError {
    /// A payload does not decrypt, or has an unknown scheme.
    #[error("the stored event at sequence {0} cannot be decrypted")]
    Undecodable(u64),
    /// The store failed.
    #[error("the event log failed")]
    Storage(#[source] Cause),
}

fn storage(error: impl Into<Cause>) -> LogError {
    LogError::Storage(error.into())
}

/// The events to read: up to `limit` above the sequence `after`.
#[derive(Clone, Copy)]
pub(in crate::store) struct Range {
    after: u64,
    limit: NonZeroU32,
}

impl Range {
    pub(in crate::store) const fn new(after: u64, limit: NonZeroU32) -> Self {
        Self { after, limit }
    }
}

/// The key of each owner seen, `None` once destroyed.
type Keys = HashMap<UserId, Option<SecretKey>>;

/// Reads the whole store in order.
#[derive(Debug, Clone)]
pub struct EventLog(Store);

impl EventLog {
    pub(crate) const fn new(store: Store) -> Self {
        Self(store)
    }

    /// Up to `limit` events with a sequence above `after`, in order.
    ///
    /// # Errors
    ///
    /// When a payload cannot be opened, or a key is missing without a tombstone.
    pub async fn read_from(
        &self,
        after: u64,
        limit: NonZeroU32,
    ) -> Result<Vec<StoredEvent>, LogError> {
        let master = self.0.master().clone();
        let database = self.0.database();
        let range = Range::new(after, limit);
        let read = database.call(move |connection| read(connection, &master, range));
        read.await.map_err(storage)?
    }
}

pub(in crate::store) fn read(
    connection: &Connection,
    master: &SecretKey,
    range: Range,
) -> Result<Vec<StoredEvent>, LogError> {
    let rows = rows(connection, range).map_err(storage)?;
    let mut keys = Keys::new();
    let mut events = Vec::with_capacity(rows.len());
    for row in rows {
        let owner = row.envelope().stream().owner();
        let key = match keys.entry(owner) {
            Entry::Occupied(seen) => seen.into_mut(),
            Entry::Vacant(unseen) => unseen.insert(key_of(connection, master, owner)?),
        };
        events.push(revealed(row, key.as_ref())?);
    }
    Ok(events)
}

fn rows(connection: &Connection, range: Range) -> rusqlite::Result<Vec<SealedEvent>> {
    let query = format!(
        "SELECT {COLUMNS} FROM events WHERE global_sequence > ?1
         ORDER BY global_sequence LIMIT ?2"
    );
    let mut statement = connection.prepare(&query)?;
    let after = i64::try_from(range.after).unwrap_or(i64::MAX);
    let range = params![after, range.limit.get()];
    statement.query_map(range, SealedEvent::from_row)?.collect()
}

fn key_of(
    connection: &Connection,
    master: &SecretKey,
    owner: UserId,
) -> Result<Option<SecretKey>, LogError> {
    match find(Vault::new(connection, master), owner) {
        Ok(Some(key)) => Ok(Some(key)),
        Ok(None) => Err(storage("the owner of a stream has no key")),
        Err(UserKeyError::Destroyed) => Ok(None),
        Err(error) => Err(storage(error)),
    }
}

fn revealed(row: SealedEvent, key: Option<&SecretKey>) -> Result<StoredEvent, LogError> {
    let payload = match key {
        None => StoredPayload::KeyDestroyed,
        Some(key) => {
            let sequence = row.envelope().header().sequence();
            StoredPayload::Json(row.open(key).ok_or(LogError::Undecodable(sequence))?)
        }
    };
    Ok(StoredEvent::new(row.into_envelope(), payload))
}
