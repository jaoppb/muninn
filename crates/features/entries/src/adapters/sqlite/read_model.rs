//! One table per kind, with one row per item, which also keeps names unique per person.

use muninn_core::calendar::Instant;
use muninn_core::event_store::Cause;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use rusqlite::{Transaction, params};

use super::SqliteKind;
use crate::domain::{Color, Icon, ItemEvent, Label, Name};

fn decoded<K: SqliteKind>(event: &StoredEvent) -> Result<ItemEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    K::Codec::default().decode(record)
}

fn insert<K: SqliteKind>(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    label: &Label,
) -> Result<(), Cause> {
    let key = label.name().key();
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        label.name().as_str(),
        key.as_str(),
        i64::try_from(stream.version().get().get())?,
        label.icon().map(Icon::key),
        label.color().map(Color::key),
    ];
    let query = format!(
        "INSERT INTO {} ({}, owner_id, name, name_key, version, icon, color)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        K::TABLE,
        K::ID_COLUMN,
    );
    transaction.execute(&query, row)?;
    Ok(())
}

fn rename<K: SqliteKind>(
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
    let query = format!(
        "UPDATE {} SET name = ?1, name_key = ?2, version = ?3 WHERE {} = ?4",
        K::TABLE,
        K::ID_COLUMN,
    );
    transaction.execute(&query, row)?;
    Ok(())
}

fn set_archived<K: SqliteKind>(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    since: Option<Instant>,
) -> Result<(), Cause> {
    let row = params![
        since.map(Instant::unix_millis),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = format!(
        "UPDATE {} SET archived_at = ?1, version = ?2 WHERE {} = ?3",
        K::TABLE,
        K::ID_COLUMN,
    );
    transaction.execute(&query, row)?;
    Ok(())
}

fn set_icon<K: SqliteKind>(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    icon: Option<Icon>,
) -> Result<(), Cause> {
    let row = params![
        icon.map(Icon::key),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = format!(
        "UPDATE {} SET icon = ?1, version = ?2 WHERE {} = ?3",
        K::TABLE,
        K::ID_COLUMN,
    );
    transaction.execute(&query, row)?;
    Ok(())
}

fn set_color<K: SqliteKind>(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    color: Option<Color>,
) -> Result<(), Cause> {
    let row = params![
        color.map(Color::key),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = format!(
        "UPDATE {} SET color = ?1, version = ?2 WHERE {} = ?3",
        K::TABLE,
        K::ID_COLUMN,
    );
    transaction.execute(&query, row)?;
    Ok(())
}

/// Writes what `event` says into the table of the kind.
pub(super) fn apply<K: SqliteKind>(
    transaction: &Transaction<'_>,
    event: &StoredEvent,
) -> Result<(), Cause> {
    let stream = event.envelope().stream();
    match decoded::<K>(event)? {
        ItemEvent::Created(label) => insert::<K>(transaction, stream, &label),
        ItemEvent::Renamed(name) => rename::<K>(transaction, stream, &name),
        ItemEvent::Archived => {
            let at = event.envelope().context().occurred_at();
            set_archived::<K>(transaction, stream, Some(at))
        }
        ItemEvent::Unarchived => set_archived::<K>(transaction, stream, None),
        ItemEvent::IconChanged(icon) => set_icon::<K>(transaction, stream, icon),
        ItemEvent::ColorChanged(color) => set_color::<K>(transaction, stream, color),
    }
}

/// Empties the table of the kind.
pub(super) fn reset<K: SqliteKind>(transaction: &Transaction<'_>) -> Result<(), Cause> {
    transaction.execute(&format!("DELETE FROM {}", K::TABLE), [])?;
    Ok(())
}
