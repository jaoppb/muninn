//! Per-slice, append-only migrations, recorded with a SHA-256 checksum.

mod runner;

pub use runner::{MigrationError, migrate};

/// One step of a slice's schema. A released step is never edited.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    version: u32,
    sql: &'static str,
}

impl Migration {
    /// Step `version`, numbered from 1.
    #[must_use]
    pub const fn new(version: u32, sql: &'static str) -> Self {
        Self { version, sql }
    }
}

/// The steps of one owner of tables, in order.
#[derive(Debug, Clone, Copy)]
pub struct SliceMigrations {
    slice: &'static str,
    migrations: &'static [Migration],
}

impl SliceMigrations {
    /// The steps of `slice`.
    #[must_use]
    pub const fn new(slice: &'static str, migrations: &'static [Migration]) -> Self {
        Self { slice, migrations }
    }
}

/// The event store's own schema. The store always applies it first.
pub const SHARED: SliceMigrations = SliceMigrations::new(
    "shared",
    &[
        Migration::new(1, include_str!("0001_event_store.sql")),
        Migration::new(2, include_str!("0002_read_models.sql")),
    ],
);
