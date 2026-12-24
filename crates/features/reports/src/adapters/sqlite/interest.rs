//! The tag each person's carried interest counts in.

use muninn_core::event_store::Cause;
use muninn_entries::events::InterestEvent;
use muninn_shared::store::events::StreamPosition;
use rusqlite::{Transaction, params};

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    event: InterestEvent,
) -> Result<(), Cause> {
    let InterestEvent::TagChosen(tag) = event;
    let row = params![stream.owner().to_string(), tag.to_string()];
    let query = "INSERT INTO reports_interest_tags (owner_id, tag_id) VALUES (?1, ?2)";
    transaction.execute(query, row)?;
    Ok(())
}
