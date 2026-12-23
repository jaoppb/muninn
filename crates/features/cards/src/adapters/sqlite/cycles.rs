//! `cards_cycles`: the closing days each card had.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::StoredEvent;
use rusqlite::{Connection, Row, Transaction, params};

use crate::domain::{CardDetails, CreditCardId, CycleChange, CycleHistory, DayOfMonth};

/// Notes the closing day `details` gives the card from the day of `event`.
pub(super) fn record(
    transaction: &Transaction<'_>,
    event: &StoredEvent,
    details: &CardDetails,
) -> Result<(), Cause> {
    let envelope = event.envelope();
    let stream = envelope.stream();
    let row = params![
        stream.stream_id().to_string(),
        i64::try_from(stream.version().get().get())?,
        envelope.context().occurred_at().utc_date().to_string(),
        details.cycle().closing().get(),
    ];
    let query = "INSERT INTO cards_cycles (card_id, version, changed_on, closing_day)
                 VALUES (?1, ?2, ?3, ?4)";
    transaction.execute(query, row)?;
    Ok(())
}

fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn change(row: &Row<'_>) -> rusqlite::Result<CycleChange> {
    let set_on = row.get::<_, String>(0)?.parse();
    let set_on = set_on.map_err(|error| invalid(0, error))?;
    let closing = DayOfMonth::new(row.get(1)?).map_err(|error| invalid(1, error))?;
    Ok(CycleChange::new(set_on, closing))
}

/// The history of the card, oldest first.
pub(super) fn history(
    connection: &Connection,
    card_id: CreditCardId,
) -> rusqlite::Result<CycleHistory> {
    let query = "SELECT changed_on, closing_day FROM cards_cycles
                 WHERE card_id = ?1 ORDER BY version";
    let mut statement = connection.prepare(query)?;
    let changes = statement.query_map([card_id.to_string()], change)?;
    Ok(CycleHistory::new(
        changes.collect::<rusqlite::Result<Vec<_>>>()?,
    ))
}
