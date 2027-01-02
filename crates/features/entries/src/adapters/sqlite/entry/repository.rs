//! [`EntryRepository`] over the read model and the event stream.

use muninn_core::event_store::{
    AppendError, AtomicAppend as _, AtomicError, EventStream as _, ExpectedVersion, NonEmpty,
    StreamRef, StreamWrite,
};
use rusqlite::{Connection, OptionalExtension as _};

use super::row::{SELECT, profile};
use super::{SqliteEntries, SqliteEntryKind};
use crate::adapters::atomic::{Unwritten, unwritten};
use crate::adapters::sqlite::port_error;
use crate::application::{EntryChange, EntryRepository, PortError, Together, WriteError};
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

fn unwritten_as(expected: ExpectedVersion, error: AtomicError) -> WriteError {
    match unwritten(error) {
        Unwritten::Own(error) => refused(expected, error),
        Unwritten::Moved => WriteError::Moved,
        Unwritten::Store(cause) => port_error(cause).into(),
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

    async fn write(&self, change: EntryChange<K>, with: Together) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.entry_id());
        let entries = self.store.events::<Entry<K>, _>(K::Codec::default());
        let staged = entries.stage(stream, write);
        let entry = staged.map_err(|error| refused(change.expected(), error))?;
        let appended = self.store.append(with.after(entry)).await;
        appended.map_err(|error| unwritten_as(change.expected(), error))
    }
}
