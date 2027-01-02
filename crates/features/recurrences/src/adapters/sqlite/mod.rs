//! Recurrences on SQLite: the event codec, the read model, its table and the repository.

mod codec;
mod read_model;
mod repository;

use muninn_shared::store::migrations::{Migration, SliceMigrations};

pub use codec::{EVENT_TYPES, RecurrenceCodec};
pub use read_model::RecurrencesReadModel;
pub use repository::SqliteRecurrences;

/// The slice's tables.
pub const MIGRATIONS: SliceMigrations = SliceMigrations::new(
    "recurrences",
    &[Migration::new(1, include_str!("0001_recurrences.sql"))],
);
