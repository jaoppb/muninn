//! The SQLite event store of `docs/event-store.md`: opening it (database, migrations, master key,
//! file checks), its adapters and its migrations.

pub mod events;
mod keys;
pub mod migrations;
pub mod read_models;
mod sources;
mod sqlite;
mod warnings;

#[cfg(test)]
mod tests;

use std::io;
use std::path::PathBuf;

use muninn_core::calendar::Instant;
use muninn_core::event_store::{Aggregate, Cause};
use muninn_core::ids::UserId;
use rusqlite::Connection;
use tokio::task::JoinError;

pub use keys::{MasterKeyError, PASSWORD_PEPPER, Subkey};
pub use sources::Sources;
pub use sqlite::DatabaseError;
pub use warnings::FileWarning;

use events::{EventCodec, EventLog, SqliteEventStream};
use keys::{KeyFile, SecretKey, Vault, derive, destroy, unlock};
use migrations::{MigrationError, SHARED, SliceMigrations, migrate};
use read_models::ReadModels;
use sqlite::{Database, prepare};

/// Why the store cannot be opened. The server must not start.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    /// The database file.
    #[error("cannot open the database (MUNINN_DATABASE_PATH)")]
    Database(#[from] DatabaseError),
    /// The schema.
    #[error("cannot migrate the database")]
    Migration(#[from] MigrationError),
    /// The key file (`MUNINN_MASTER_KEY_FILE`).
    #[error("cannot unlock the database (MUNINN_MASTER_KEY_FILE)")]
    MasterKey(#[from] MasterKeyError),
    /// The file permissions cannot be inspected.
    #[error("cannot inspect the database and key files")]
    Inspect(#[from] io::Error),
    /// The blocking task failed.
    #[error("opening the database was interrupted")]
    Task(#[from] JoinError),
}

/// A failed operation on an open store.
#[derive(Debug, thiserror::Error)]
#[error("the event store failed")]
pub struct StoreError(#[source] Cause);

/// What to open.
#[derive(Debug, Clone)]
pub struct StoreSettings {
    database: PathBuf,
    master_key: PathBuf,
    migrations: Vec<SliceMigrations>,
    read_models: ReadModels,
}

impl StoreSettings {
    /// The database file and the master key file.
    #[must_use]
    pub fn new(database: impl Into<PathBuf>, master_key: impl Into<PathBuf>) -> Self {
        Self {
            database: database.into(),
            master_key: master_key.into(),
            migrations: vec![SHARED],
            read_models: ReadModels::default(),
        }
    }

    /// Also applies the migrations of a slice, after the store's own.
    #[must_use]
    pub fn with_migrations(mut self, slice: SliceMigrations) -> Self {
        self.migrations.push(slice);
        self
    }

    /// The read models every append applies. `docs/event-store.md`, Read models.
    #[must_use]
    pub fn with_read_models(mut self, read_models: ReadModels) -> Self {
        self.read_models = read_models;
        self
    }
}

/// An open store and what the operator should hear about its files.
#[derive(Debug)]
pub struct Opened {
    store: Store,
    warnings: Vec<FileWarning>,
}

impl Opened {
    /// The store.
    #[must_use]
    pub const fn store(&self) -> &Store {
        &self.store
    }

    /// Files that are less private than they should be.
    #[must_use]
    pub fn warnings(&self) -> &[FileWarning] {
        &self.warnings
    }
}

/// Opens the database, creating its file and directory, and brings the schema up to date.
async fn migrated(settings: &StoreSettings, now: Instant) -> Result<Database, OpenError> {
    let path = settings.database.clone();
    prepare(&path).await.map_err(DatabaseError::File)?;
    let database = tokio::task::spawn_blocking(move || Database::open(&path)).await??;
    let slices = settings.migrations.clone();
    database
        .call(move |connection| migrate(connection, &slices, now))
        .await??;
    Ok(database)
}

/// The open event store. Clones share one connection.
#[derive(Debug, Clone)]
pub struct Store {
    database: Database,
    master: SecretKey,
    sources: Sources,
    read_models: ReadModels,
}

impl Store {
    /// Opens the database, applies pending migrations in one transaction, unlocks it with the
    /// master key and inspects the files.
    ///
    /// # Errors
    ///
    /// Whenever the server must not start: see `docs/event-store.md`.
    pub async fn open(settings: StoreSettings, sources: Sources) -> Result<Opened, OpenError> {
        let now = sources.clock().now();
        let database = migrated(&settings, now).await?;
        let master = unlock(&database, KeyFile::new(&settings.master_key), now).await?;
        let warnings = warnings::inspect(&settings.database, &settings.master_key).await?;
        let store = Self {
            database,
            master,
            sources,
            read_models: settings.read_models,
        };
        Ok(Opened { store, warnings })
    }

    /// The SQLite adapter for one aggregate, encoding with its slice's `codec`.
    #[must_use]
    pub fn events<A: Aggregate, C: EventCodec<A::Event>>(
        &self,
        codec: C,
    ) -> SqliteEventStream<A, C> {
        SqliteEventStream::new(self.clone(), codec)
    }

    /// The record-level log of every event.
    #[must_use]
    pub fn log(&self) -> EventLog {
        EventLog::new(self.clone())
    }

    /// The subkey of the master key for `label`; the master key itself never leaves.
    #[must_use]
    pub fn subkey(&self, label: &str) -> Option<Subkey> {
        derive(&self.master, label)
    }

    /// Destroys a user's key, leaving a tombstone. Their events stay and can no longer be read.
    ///
    /// # Errors
    ///
    /// When the database fails.
    pub async fn destroy_user_key(&self, user: UserId) -> Result<(), StoreError> {
        let now = self.sources.clock().now();
        let destroyed = self
            .database
            .call(move |connection| destroy(connection, user, now))
            .await;
        let destroyed = destroyed.map_err(|error| StoreError(error.into()))?;
        destroyed.map_err(|error| StoreError(error.into()))
    }

    /// Runs `job` on the connection off the async threads, for a slice's own tables. Events are
    /// written only through [`Store::events`].
    ///
    /// # Errors
    ///
    /// When `job` or the database fails.
    pub async fn call<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, StoreError> {
        let done = self.database.call(job).await;
        let done = done.map_err(|error| StoreError(error.into()))?;
        done.map_err(|error| StoreError(error.into()))
    }

    /// Whether the database answers a query.
    ///
    /// # Errors
    ///
    /// When it does not.
    pub async fn ping(&self) -> Result<(), StoreError> {
        let query = "SELECT COUNT(*) FROM schema_migrations";
        let answered = self
            .database
            .call(move |connection| connection.query_row(query, [], |row| row.get::<_, i64>(0)));
        let answered = answered.await.map_err(|error| StoreError(error.into()))?;
        answered.map(drop).map_err(|error| StoreError(error.into()))
    }

    /// The keys as seen through `connection`.
    const fn vault<'open>(&'open self, connection: &'open Connection) -> Vault<'open> {
        Vault::new(connection, &self.master)
    }

    const fn database(&self) -> &Database {
        &self.database
    }

    const fn master(&self) -> &SecretKey {
        &self.master
    }

    const fn sources(&self) -> &Sources {
        &self.sources
    }

    const fn read_models(&self) -> &ReadModels {
        &self.read_models
    }
}
