//! The tags of an entry.

use rusqlite::Connection;

use super::accounts::uuid;
use crate::domain::TagId;

/// The tags of the expense `entry_id`.
pub(super) fn tags_of(connection: &Connection, entry_id: &str) -> rusqlite::Result<Vec<TagId>> {
    let query = "SELECT tag_id FROM reports_entry_tags
                 WHERE kind = 'entries.expense' AND entry_id = ?1";
    let mut statement = connection.prepare(query)?;
    let found = statement.query_map([entry_id], |row| uuid(row, 0).map(TagId::from))?;
    found.collect()
}
