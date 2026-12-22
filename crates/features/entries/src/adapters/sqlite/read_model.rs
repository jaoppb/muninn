//! `entries.tags`: one row per tag, which also keeps names unique per person.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::codec::{ARCHIVED, CREATED, RENAMED, TagCodec, UNARCHIVED};
use crate::domain::{Name, TagEvent, TagState};

/// The read model of tags.
#[derive(Debug, Clone, Copy, Default)]
pub struct TagsReadModel;

fn decoded(event: &StoredEvent) -> Result<TagEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the tag is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    TagCodec.decode(record)
}

fn insert(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    name: &Name,
) -> Result<(), Cause> {
    let key = name.key();
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        name.as_str(),
        key.as_str(),
        i64::try_from(stream.version().get().get())?,
    ];
    let query = "INSERT INTO entries_tags (tag_id, owner_id, name, name_key, archived, version)
                 VALUES (?1, ?2, ?3, ?4, 0, ?5)";
    transaction.execute(query, row)?;
    Ok(())
}

fn rename(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    name: &Name,
) -> Result<(), Cause> {
    let key = name.key();
    let row = params![
        name.as_str(),
        key.as_str(),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE entries_tags SET name = ?1, name_key = ?2, version = ?3 WHERE tag_id = ?4";
    transaction.execute(query, row)?;
    Ok(())
}

fn set_state(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    state: TagState,
) -> Result<(), Cause> {
    let row = params![
        state == TagState::Archived,
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE entries_tags SET archived = ?1, version = ?2 WHERE tag_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

impl ReadModel for TagsReadModel {
    fn name(&self) -> &'static str {
        "entries.tags"
    }

    fn revision(&self) -> u32 {
        1
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[CREATED, RENAMED, ARCHIVED, UNARCHIVED]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let stream = event.envelope().stream();
        match decoded(event)? {
            TagEvent::Created(name) => insert(transaction, stream, &name),
            TagEvent::Renamed(name) => rename(transaction, stream, &name),
            TagEvent::Archived => set_state(transaction, stream, TagState::Archived),
            TagEvent::Unarchived => set_state(transaction, stream, TagState::Active),
        }
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM entries_tags", [])?;
        Ok(())
    }
}
