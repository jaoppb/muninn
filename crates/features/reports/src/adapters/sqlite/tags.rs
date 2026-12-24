//! The tag rows.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_entries::events::{ItemEvent, Label};
use muninn_shared::store::events::StreamPosition;
use rusqlite::Transaction;

use super::dated::Dated;

fn insert(
    transaction: &Transaction<'_>,
    [tag_id, owner]: [&str; 2],
    label: &Label,
) -> rusqlite::Result<usize> {
    let icon = label.icon().map(Icon::key);
    let color = label.color().map(Color::key);
    let query = "INSERT INTO reports_tags (tag_id, owner_id, name, icon, color)
                 VALUES (?1, ?2, ?3, ?4, ?5)";
    let row = rusqlite::params![tag_id, owner, label.name().as_str(), icon, color];
    transaction.execute(query, row)
}

fn shelve(
    transaction: &Transaction<'_>,
    tag_id: &str,
    since: Option<Instant>,
) -> rusqlite::Result<usize> {
    let row = rusqlite::params![tag_id, since.map(Instant::unix_millis)];
    transaction.execute(
        "UPDATE reports_tags SET archived_at = ?2 WHERE tag_id = ?1",
        row,
    )
}

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    dated: &Dated<ItemEvent>,
) -> Result<(), Cause> {
    let tag_id = stream.stream_id().to_string();
    let owner = stream.owner().to_string();
    match dated.event() {
        ItemEvent::Created(label) => insert(transaction, [&tag_id, &owner], label),
        ItemEvent::Renamed(name) => transaction.execute(
            "UPDATE reports_tags SET name = ?2 WHERE tag_id = ?1",
            [&tag_id, name.as_str()],
        ),
        ItemEvent::Archived => shelve(transaction, &tag_id, Some(dated.happened())),
        ItemEvent::Unarchived => shelve(transaction, &tag_id, None),
        ItemEvent::IconChanged(icon) => transaction.execute(
            "UPDATE reports_tags SET icon = ?2 WHERE tag_id = ?1",
            rusqlite::params![tag_id, icon.map(Icon::key)],
        ),
        ItemEvent::ColorChanged(color) => transaction.execute(
            "UPDATE reports_tags SET color = ?2 WHERE tag_id = ?1",
            rusqlite::params![tag_id, color.map(Color::key)],
        ),
    }?;
    Ok(())
}
