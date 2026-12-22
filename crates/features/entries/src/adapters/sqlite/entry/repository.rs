//! [`EntryRepository`] over the read model and the event stream.

use muninn_core::event_store::{
    AppendError, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamWrite,
};
use rusqlite::{Connection, OptionalExtension as _};

use super::row::{SELECT, profile};
use super::{SqliteEntries, SqliteEntryKind};
use crate::adapters::sqlite::port_error;
use crate::application::{EntryChange, EntryRepository, PortError, WriteError};
use crate::domain::{Entry, EntryId, EntryProfile};

fn select<K: SqliteEntryKind>(
    connection: &Connection,
    entry_id: EntryId,
) -> rusqlite::Result<Option<EntryProfile<K>>> {
    let query = format!("{SELECT} WHERE entry_id = ?1 AND kind = ?2");
    let row = [entry_id.to_string(), K::KIND.to_owned()];
    connection.query_row(&query, row, profile::<K>).optional()
}

fn refused(expected: ExpectedVersion, error: AppendError) -> WriteError {
    use AppendError::{NotFound, VersionConflict};
    let new = expected == ExpectedVersion::NoStream;
    match error {
        VersionConflict { .. } | NotFound if new => WriteError::IdTaken,
        VersionConflict { .. } => WriteError::Stale,
        other => port_error(other).into(),
    }
}

impl<K: SqliteEntryKind> EntryRepository for SqliteEntries<K> {
    type Kind = K;

    async fn by_id(&self, entry_id: EntryId) -> Result<Option<EntryProfile<K>>, PortError> {
        let found = self
            .store
            .call(move |connection| select::<K>(connection, entry_id));
        found.await.map_err(port_error)
    }

    async fn write(&self, change: EntryChange<K>) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.entry_id());
        let entries = self.store.events::<Entry<K>, _>(K::Codec::default());
        let appended = entries.append(stream, write).await;
        appended
            .map(drop)
            .map_err(|error| refused(change.expected(), error))
    }
}
