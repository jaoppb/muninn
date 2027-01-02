//! `recurrences.index`: one row per declared recurrence.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::StoredEvent;
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::codec::DECLARED;

/// The read model that lists recurrences.
#[derive(Debug, Clone, Copy, Default)]
pub struct RecurrencesReadModel;

impl ReadModel for RecurrencesReadModel {
    fn name(&self) -> &'static str {
        "recurrences.index"
    }

    fn revision(&self) -> u32 {
        1
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[DECLARED]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let stream = event.envelope().stream();
        let stream_id = stream.stream_id();
        let row = params![stream.owner().to_string(), stream_id.to_string()];
        let query = "INSERT INTO recurrences_index (owner_id, recurrence_id) VALUES (?1, ?2)";
        transaction.execute(query, row)?;
        Ok(())
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM recurrences_index", [])?;
        Ok(())
    }
}
