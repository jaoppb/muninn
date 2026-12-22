//! One key per user, wrapped by the master key, and destroyed by leaving a tombstone.

use muninn_core::calendar::Instant;
use muninn_core::ids::UserId;
use rusqlite::{Connection, OptionalExtension as _, params};

use super::cipher::{CipherError, SecretKey};

/// The only wrapping scheme: XChaCha20-Poly1305 under the master key.
const WRAPPING: i64 = 1;

/// Why a user's key cannot be used.
#[derive(Debug, thiserror::Error)]
pub(in super::super) enum UserKeyError {
    /// The key was destroyed.
    #[error("the user's key was destroyed")]
    Destroyed,
    /// The wrapping scheme is unknown or the key does not open.
    #[error("the user's key cannot be unwrapped")]
    Unwrap,
    /// The key could not be made or wrapped.
    #[error("cannot protect the user's key")]
    Cipher(#[from] CipherError),
    /// The database failed.
    #[error("cannot access the user's key")]
    Sqlite(#[from] rusqlite::Error),
}

/// The connection that holds the keys and the key that wraps them.
#[derive(Debug, Clone, Copy)]
pub(in super::super) struct Vault<'open> {
    connection: &'open Connection,
    master: &'open SecretKey,
}

impl<'open> Vault<'open> {
    pub(in super::super) const fn new(
        connection: &'open Connection,
        master: &'open SecretKey,
    ) -> Self {
        Self { connection, master }
    }
}

struct Row {
    wrapping: i64,
    wrapped: Option<Vec<u8>>,
}

fn associated(user: UserId) -> Vec<u8> {
    format!("muninn-user-key\n{user}").into_bytes()
}

/// The user's key, or `None` if they have none yet.
///
/// # Errors
///
/// When the key was destroyed or cannot be unwrapped.
pub(in super::super) fn find(
    vault: Vault<'_>,
    user: UserId,
) -> Result<Option<SecretKey>, UserKeyError> {
    let Vault { connection, master } = vault;
    let query = "SELECT wrapping, wrapped_key FROM user_keys WHERE user_id = ?1";
    let row = connection
        .query_row(query, [user.to_string()], |row| {
            Ok(Row {
                wrapping: row.get(0)?,
                wrapped: row.get(1)?,
            })
        })
        .optional()?;
    row.map(|row| unwrap(master, user, &row)).transpose()
}

fn unwrap(master: &SecretKey, user: UserId, row: &Row) -> Result<SecretKey, UserKeyError> {
    let wrapped = row.wrapped.as_ref().ok_or(UserKeyError::Destroyed)?;
    if row.wrapping != WRAPPING {
        return Err(UserKeyError::Unwrap);
    }
    let opened = master.open(wrapped, &associated(user));
    let bytes = opened.map_err(|_| UserKeyError::Unwrap)?;
    let key = <[u8; 32]>::try_from(bytes.as_slice()).map_err(|_| UserKeyError::Unwrap)?;
    Ok(SecretKey::from(key))
}

/// The user's key, created on their first append.
///
/// # Errors
///
/// As [`find`], or when the new key cannot be stored.
pub(in super::super) fn find_or_create(
    vault: Vault<'_>,
    user: UserId,
    now: Instant,
) -> Result<SecretKey, UserKeyError> {
    let Vault { connection, master } = vault;
    if let Some(key) = find(vault, user)? {
        return Ok(key);
    }
    let key = SecretKey::generate()?;
    let wrapped = master.seal(key.bytes(), &associated(user))?;
    connection.execute(
        "INSERT INTO user_keys (user_id, wrapping, wrapped_key, created_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![user.to_string(), WRAPPING, wrapped, now.unix_millis()],
    )?;
    Ok(key)
}

/// Destroys the user's key, leaving a tombstone even for a user who had none, and truncates the
/// write-ahead log so the wrapped key does not linger there.
///
/// # Errors
///
/// When the database fails.
pub(in super::super) fn destroy(
    connection: &Connection,
    user: UserId,
    now: Instant,
) -> Result<(), rusqlite::Error> {
    connection.execute(
        "INSERT INTO user_keys (user_id, wrapping, wrapped_key, created_at, destroyed_at)
         VALUES (?1, ?2, NULL, ?3, ?3)
         ON CONFLICT (user_id) DO UPDATE
         SET wrapped_key = NULL, destroyed_at = excluded.destroyed_at
         WHERE destroyed_at IS NULL",
        params![user.to_string(), WRAPPING, now.unix_millis()],
    )?;
    truncate_log(connection)
}

fn truncate_log(connection: &Connection) -> Result<(), rusqlite::Error> {
    let busy: bool =
        connection.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
    if busy {
        let code = rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY);
        return Err(rusqlite::Error::SqliteFailure(code, None));
    }
    Ok(())
}
