//! Feeding events to read models, and recording how far each one got.

use rusqlite::{Transaction, params};

use super::{ReadModel, ReadModelError, ReadModels};
use crate::store::events::StoredEvent;

/// Applies the events of one append, then advances the row of every registered read model. A row
/// that is missing or of another revision fails the append, so a server left running while a newer
/// binary rebuilt the database cannot write into its tables.
pub(in crate::store) fn apply_appended(
    transaction: &Transaction<'_>,
    read_models: &ReadModels,
    events: &[StoredEvent],
) -> Result<(), ReadModelError> {
    for event in events {
        apply_one(transaction, read_models, event)?;
    }
    let Some(last) = events.last() else {
        return Ok(());
    };
    let sequence = last.envelope().header().sequence();
    read_models
        .iter()
        .try_for_each(|model| advance(transaction, model, sequence))
}

/// Hands `event` to every read model that applies its type.
pub(super) fn apply_one(
    transaction: &Transaction<'_>,
    read_models: &ReadModels,
    event: &StoredEvent,
) -> Result<(), ReadModelError> {
    let event_type = event.envelope().kind().event_type();
    let wanted = read_models
        .iter()
        .filter(|model| model.event_types().contains(&event_type));
    for model in wanted {
        model
            .apply(transaction, event)
            .map_err(|cause| ReadModelError::Model {
                name: model.name(),
                cause,
            })?;
    }
    Ok(())
}

fn advance(
    transaction: &Transaction<'_>,
    model: &dyn ReadModel,
    sequence: u64,
) -> Result<(), ReadModelError> {
    let query = "UPDATE read_models SET last_sequence = ?1 WHERE name = ?2 AND revision = ?3";
    let sequence = i64::try_from(sequence).unwrap_or(i64::MAX);
    let row = params![sequence, model.name(), model.revision()];
    let advanced = transaction.execute(query, row)?;
    (advanced == 1)
        .then_some(())
        .ok_or_else(|| ReadModelError::Stale(model.name()))
}
