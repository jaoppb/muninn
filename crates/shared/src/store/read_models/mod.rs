//! Tables derived from events: applied inside the append, checked at start and rebuilt by replay
//! (`docs/event-store.md`, Read models).

mod apply;
mod check;
mod rebuild;
mod registry;

use muninn_core::event_store::Cause;
use rusqlite::Transaction;

use super::events::{LogError, StoredEvent};

pub(in crate::store) use apply::apply_appended;
pub use rebuild::{Rebuilt, Selection};
pub use registry::{DuplicateName, ReadModels};

/// One read model of a slice. Its tables come from the slice's migrations.
pub trait ReadModel: Send + Sync + 'static {
    /// The name in the `read_models` table and on the command line.
    fn name(&self) -> &'static str;

    /// Bumped when its tables or its logic change, which asks for a rebuild.
    fn revision(&self) -> u32;

    /// The `<slice>.<EventName>` types it applies.
    fn event_types(&self) -> &'static [&'static str];

    /// Updates its tables for one event. Inside an append, a failure rolls the append back.
    ///
    /// # Errors
    ///
    /// When the record does not decode or the tables cannot be written.
    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause>;

    /// Empties its tables, before a replay.
    ///
    /// # Errors
    ///
    /// When the tables cannot be written.
    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause>;
}

/// Why the read models cannot be updated, checked or rebuilt.
#[derive(Debug, thiserror::Error)]
pub enum ReadModelError {
    /// No registered read model has this name.
    #[error("there is no read model `{name}`; the registered ones are: {registered}")]
    Unknown {
        /// What was asked for.
        name: String,
        /// Every registered name.
        registered: String,
    },
    /// A read model refused an event or could not be emptied.
    #[error("the read model `{name}` failed")]
    Model {
        /// The read model.
        name: &'static str,
        /// What it reported.
        #[source]
        cause: Cause,
    },
    /// The row is missing or has another revision: another binary rebuilt the database.
    #[error("the row of the read model `{0}` does not match this binary; stop this server")]
    Stale(&'static str),
    /// The events cannot be read.
    #[error("cannot replay the events")]
    Log(#[from] LogError),
    /// The database.
    #[error("SQLite failed on the read models")]
    Sqlite(#[from] rusqlite::Error),
    /// The blocking task failed.
    #[error("the read-model work was interrupted")]
    Task(#[from] tokio::task::JoinError),
}
