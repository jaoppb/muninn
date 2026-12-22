//! Reading one stream: owner first, then the key, then every payload.

use muninn_core::event_store::{LoadError, StreamVersion};
use muninn_core::ids::UserId;
use rusqlite::{Connection, params};

use super::append::Target;
use super::record::EventKind;
use super::row::{COLUMNS, SealedEvent};
use crate::store::keys::{SecretKey, UserKeyError, Vault, find};

/// The decrypted records of a stream, still to be decoded.
#[derive(Debug)]
pub(super) struct Records {
    records: Vec<Record>,
    version: StreamVersion,
}

impl Records {
    pub(super) fn records(&self) -> &[Record] {
        &self.records
    }

    pub(super) const fn version(&self) -> StreamVersion {
        self.version
    }
}

#[derive(Debug)]
pub(super) struct Record {
    kind: EventKind,
    json: Vec<u8>,
}

impl Record {
    pub(super) const fn kind(&self) -> &EventKind {
        &self.kind
    }

    pub(super) fn json(&self) -> &[u8] {
        &self.json
    }
}

fn storage(error: impl Into<muninn_core::event_store::Cause>) -> LoadError {
    LoadError::Storage(error.into())
}

pub(super) fn load(
    connection: &Connection,
    master: &SecretKey,
    target: Target,
) -> Result<Records, LoadError> {
    let rows = rows(connection, target).map_err(storage)?;
    let owned = rows
        .last()
        .filter(|head| head.envelope().stream().owner() == target.owner());
    let version = owned
        .ok_or(LoadError::NotFound)?
        .envelope()
        .stream()
        .version();
    let key = key_of(connection, master, target.owner())?;
    let records = rows
        .into_iter()
        .map(|row| opened(row, &key))
        .collect::<Result<_, _>>()?;
    Ok(Records { records, version })
}

fn rows(connection: &Connection, target: Target) -> rusqlite::Result<Vec<SealedEvent>> {
    let query = format!(
        "SELECT {COLUMNS} FROM events WHERE stream_type = ?1 AND stream_id = ?2 ORDER BY version"
    );
    let mut statement = connection.prepare(&query)?;
    let stream = params![target.stream_type(), target.stream_id().to_string()];
    statement
        .query_map(stream, SealedEvent::from_row)?
        .collect()
}

fn key_of(
    connection: &Connection,
    master: &SecretKey,
    owner: UserId,
) -> Result<SecretKey, LoadError> {
    let found = find(Vault::new(connection, master), owner).map_err(|error| match error {
        UserKeyError::Destroyed => LoadError::KeyDestroyed,
        other => storage(other),
    })?;
    found.ok_or_else(|| storage("the owner of a stream has no key"))
}

fn opened(row: SealedEvent, key: &SecretKey) -> Result<Record, LoadError> {
    let json = row.open(key);
    let json = json.ok_or_else(|| LoadError::Undecodable("a payload does not decrypt".into()))?;
    Ok(Record {
        kind: row.into_envelope().kind().clone(),
        json,
    })
}
