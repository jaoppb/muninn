//! The master key file and its check value: the start-up table of `docs/event-store.md`.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use muninn_core::calendar::Instant;
use rusqlite::{Connection, OptionalExtension as _, params};
use tokio::fs::{File, OpenOptions};
use tokio::io::AsyncWriteExt as _;
use tokio::task::JoinError;

use super::cipher::{CipherError, SecretKey};
use crate::store::sqlite::Database;

const CHECK_TEXT: &[u8] = b"muninn-master-key-check";

/// Why the server must not start with this key file.
#[derive(Debug, thiserror::Error)]
pub enum MasterKeyError {
    /// The file cannot be read or created.
    #[error("cannot use the master key file {}", path.display())]
    File {
        /// The configured path.
        path: PathBuf,
        /// The filesystem's reason.
        #[source]
        source: io::Error,
    },
    /// The file is not a key.
    #[error("the master key file {} does not hold exactly 32 bytes", .0.display())]
    Length(PathBuf),
    /// The database was written under another key.
    #[error("the master key file {} is not the key of this database", .0.display())]
    Wrong(PathBuf),
    /// The database needs a key that is not there. A new one would not open it.
    #[error("the master key file {} is missing and the database already has a key", .0.display())]
    Missing(PathBuf),
    /// The key could not be made or used.
    #[error("cannot use the master key")]
    Cipher(#[from] CipherError),
    /// The database failed.
    #[error("cannot read the master key check")]
    Sqlite(#[from] rusqlite::Error),
    /// The blocking task failed.
    #[error("unlocking the database was interrupted")]
    Task(#[from] JoinError),
}

/// The configured key file.
#[derive(Debug, Clone, Copy)]
pub(in super::super) struct KeyFile<'path>(&'path Path);

impl<'path> KeyFile<'path> {
    pub(in super::super) const fn new(path: &'path Path) -> Self {
        Self(path)
    }

    fn failed(self, source: io::Error) -> MasterKeyError {
        MasterKeyError::File {
            path: self.0.to_owned(),
            source,
        }
    }

    async fn read(self) -> Result<Option<SecretKey>, MasterKeyError> {
        let bytes = match tokio::fs::read(self.0).await {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(self.failed(error)),
        };
        let key = <[u8; 32]>::try_from(bytes.as_slice());
        let key = key.map_err(|_| MasterKeyError::Length(self.0.to_owned()))?;
        Ok(Some(SecretKey::from(key)))
    }

    /// Writes a new key, never over an existing file, and makes it durable.
    async fn create(self) -> Result<SecretKey, MasterKeyError> {
        let key = SecretKey::generate()?;
        let written = self.write(&key).await;
        written.map_err(|error| self.failed(error))?;
        tracing::info!(
            path = %self.0.display(),
            "created the master key file; back it up apart from the database"
        );
        Ok(key)
    }

    async fn write(self, key: &SecretKey) -> io::Result<()> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true).mode(0o600);
        let mut file = options.open(self.0).await?;
        file.write_all(key.bytes()).await?;
        file.sync_all().await?;
        let parent = self.0.parent().filter(|path| !path.as_os_str().is_empty());
        let directory = File::open(parent.unwrap_or_else(|| Path::new("."))).await?;
        directory.sync_all().await
    }
}

/// What the database remembers about its key.
struct Remembered {
    check: Option<Vec<u8>>,
    history: History,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum History {
    NoEvents,
    HasEvents,
}

/// Applies the start-up table: returns the key that opens this database, creating the file only
/// for a database that has neither a check value nor an event.
///
/// # Errors
///
/// In every case the table refuses to start.
pub(in super::super) async fn unlock(
    database: &Database,
    file: KeyFile<'_>,
    now: Instant,
) -> Result<SecretKey, MasterKeyError> {
    let remembered = database.call(|connection| remembered(connection)).await??;
    let key = match file.read().await? {
        Some(key) => key,
        None if remembered.check.is_none() && remembered.history == History::NoEvents => {
            file.create().await?
        }
        None => return Err(MasterKeyError::Missing(file.0.to_owned())),
    };
    match remembered.check {
        Some(value) => verify(&key, &value, file)?,
        None => record(database, key.clone(), now).await?,
    }
    Ok(key)
}

fn remembered(connection: &Connection) -> Result<Remembered, rusqlite::Error> {
    let check = "SELECT check_value FROM master_key_check";
    let any = "SELECT EXISTS (SELECT 1 FROM events)";
    let has_events: bool = connection.query_row(any, [], |row| row.get(0))?;
    Ok(Remembered {
        check: connection
            .query_row(check, [], |row| row.get(0))
            .optional()?,
        history: if has_events {
            History::HasEvents
        } else {
            History::NoEvents
        },
    })
}

fn verify(key: &SecretKey, value: &[u8], file: KeyFile<'_>) -> Result<(), MasterKeyError> {
    let opened = key.open(value, CHECK_TEXT);
    let matches = opened.is_ok_and(|text| text == CHECK_TEXT);
    matches
        .then_some(())
        .ok_or_else(|| MasterKeyError::Wrong(file.0.to_owned()))
}

async fn record(database: &Database, key: SecretKey, now: Instant) -> Result<(), MasterKeyError> {
    let value = key.seal(CHECK_TEXT, CHECK_TEXT)?;
    let insert = "INSERT INTO master_key_check (id, check_value, created_at) VALUES (1, ?1, ?2)";
    database
        .call(move |connection| connection.execute(insert, params![value, now.unix_millis()]))
        .await??;
    Ok(())
}
