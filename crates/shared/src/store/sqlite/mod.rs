//! The one SQLite connection, shared by reads and writes and driven off the async worker threads.

mod files;

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rusqlite::Connection;
use tokio::task::JoinError;

pub(super) use files::{prepare, readable_by_others};

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Why the database could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    /// The database file or its directory cannot be created.
    #[error("cannot create the database file or its directory")]
    File(#[from] std::io::Error),
    /// SQLite refused.
    #[error("SQLite failed")]
    Sqlite(#[from] rusqlite::Error),
}

/// A handle on the connection. Clones share it.
#[derive(Debug, Clone)]
pub(super) struct Database(Arc<Mutex<Connection>>);

impl Database {
    /// Opens the database at `path` and sets the pragmas every connection needs. It blocks, and
    /// [`prepare`] creates the file for its owner only beforehand.
    ///
    /// # Errors
    ///
    /// When the file cannot be opened or is not a database.
    pub(super) fn open(path: &Path) -> Result<Self, DatabaseError> {
        let connection = Connection::open(path)?;
        connection.busy_timeout(BUSY_TIMEOUT)?;
        connection.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA recursive_triggers = ON;
             PRAGMA secure_delete = ON;",
        )?;
        Ok(Self(Arc::new(Mutex::new(connection))))
    }

    /// Runs `job` with the connection, on the calling thread.
    pub(super) fn with<T>(&self, job: impl FnOnce(&mut Connection) -> T) -> T {
        // A panic mid-transaction rolls it back when it unwinds, so the connection stays usable.
        let mut connection = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        job(&mut connection)
    }

    /// Runs `job` with the connection on a blocking thread.
    ///
    /// # Errors
    ///
    /// When `job` panics or the runtime is shutting down.
    pub(super) async fn call<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Connection) -> T + Send + 'static,
    ) -> Result<T, JoinError> {
        let database = self.clone();
        tokio::task::spawn_blocking(move || database.with(job)).await
    }
}
