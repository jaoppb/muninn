//! The start-up check: which read models are behind the events.

use rusqlite::{Connection, OptionalExtension as _, Transaction, TransactionBehavior, params};

use super::{ReadModel, ReadModelError, ReadModels};
use crate::store::Store;

/// What `read_models` records for one name.
struct Row {
    revision: i64,
    last_sequence: i64,
}

impl Store {
    /// The registered read models that are behind, which the server must not start with. On a
    /// database with no events it first writes the row of each, so none is behind.
    ///
    /// # Errors
    ///
    /// When the database fails.
    pub async fn behind_read_models(&self) -> Result<Vec<&'static str>, ReadModelError> {
        let read_models = self.read_models().clone();
        let check = move |connection: &mut Connection| behind(connection, &read_models);
        self.database().call(check).await?
    }
}

fn behind(
    connection: &mut Connection,
    read_models: &ReadModels,
) -> Result<Vec<&'static str>, ReadModelError> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let newest = newest(&transaction)?;
    let behind = match newest {
        0 => written_fresh(&transaction, read_models)?,
        _ => behind_of(&transaction, read_models, newest)?,
    };
    transaction.commit()?;
    Ok(behind)
}

/// Writes the row of every read model: with no events, none is behind.
fn written_fresh(
    transaction: &Transaction<'_>,
    read_models: &ReadModels,
) -> rusqlite::Result<Vec<&'static str>> {
    read_models
        .iter()
        .try_for_each(|model| record(transaction, model, 0))?;
    Ok(Vec::new())
}

fn behind_of(
    transaction: &Transaction<'_>,
    read_models: &ReadModels,
    newest: i64,
) -> rusqlite::Result<Vec<&'static str>> {
    let mut behind = Vec::new();
    for model in read_models.iter() {
        behind.extend(is_behind(transaction, model, newest)?.then(|| model.name()));
    }
    Ok(behind)
}

/// The sequence of the newest event, 0 when there is none.
pub(super) fn newest(transaction: &Transaction<'_>) -> rusqlite::Result<i64> {
    let query = "SELECT COALESCE(MAX(global_sequence), 0) FROM events";
    transaction.query_row(query, [], |row| row.get(0))
}

/// Records that `model`, at its revision, has applied everything up to `sequence`.
pub(super) fn record(
    transaction: &Transaction<'_>,
    model: &dyn ReadModel,
    sequence: i64,
) -> rusqlite::Result<()> {
    let query = "INSERT INTO read_models (name, revision, last_sequence) VALUES (?1, ?2, ?3)
                 ON CONFLICT (name) DO UPDATE SET revision = ?2, last_sequence = ?3";
    let row = params![model.name(), model.revision(), sequence];
    transaction.execute(query, row)?;
    Ok(())
}

fn is_behind(
    transaction: &Transaction<'_>,
    model: &dyn ReadModel,
    newest: i64,
) -> rusqlite::Result<bool> {
    let query = "SELECT revision, last_sequence FROM read_models WHERE name = ?1";
    let read = |row: &rusqlite::Row<'_>| {
        Ok(Row {
            revision: row.get(0)?,
            last_sequence: row.get(1)?,
        })
    };
    let found = transaction
        .query_row(query, [model.name()], read)
        .optional()?;
    Ok(found.is_none_or(|row| {
        row.revision != i64::from(model.revision()) || row.last_sequence < newest
    }))
}
