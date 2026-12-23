//! The tag rows.

use muninn_core::event_store::Cause;
use muninn_entries::events::ItemEvent;
use muninn_shared::store::events::StreamPosition;
use rusqlite::Transaction;

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    event: &ItemEvent,
) -> Result<(), Cause> {
    let tag_id = stream.stream_id().to_string();
    let owner = stream.owner().to_string();
    let archived = "UPDATE reports_tags SET archived = ?2 WHERE tag_id = ?1";
    match event {
        ItemEvent::Created(label) => transaction.execute(
            "INSERT INTO reports_tags (tag_id, owner_id, name, archived) VALUES (?1, ?2, ?3, 0)",
            [&tag_id, &owner, label.name().as_str()],
        ),
        ItemEvent::Renamed(name) => transaction.execute(
            "UPDATE reports_tags SET name = ?2 WHERE tag_id = ?1",
            [&tag_id, name.as_str()],
        ),
        ItemEvent::Archived => transaction.execute(archived, rusqlite::params![tag_id, 1]),
        ItemEvent::Unarchived => transaction.execute(archived, rusqlite::params![tag_id, 0]),
        ItemEvent::IconChanged(_) => Ok(0),
    }?;
    Ok(())
}
