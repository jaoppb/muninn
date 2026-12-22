//! [`Sessions`] in an ordinary table, so they can be deleted.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::ids::UserId;
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use super::{SqliteIdentity, invalid, store_error};
use crate::application::{PortError, Sessions, Verified};
use crate::domain::{CsrfToken, Session, SessionKeys, TokenDigest};

/// Inserts only while the checked hash is still the user's.
const OPEN: &str = "INSERT INTO identity_sessions
    (token_hash, user_id, opened_at, seen_at, csrf_token)
    SELECT ?1, ?2, ?3, ?4, ?6 WHERE EXISTS
    (SELECT 1 FROM identity_credentials WHERE user_id = ?2 AND hash = ?5)";

fn session(digest: TokenDigest, row: &Row<'_>) -> rusqlite::Result<Session> {
    let user = Uuid::parse_str(&row.get::<_, String>(0)?);
    let user = user.map_err(|error| invalid(0, error))?;
    let opened = Instant::from_unix_millis(row.get(1)?);
    let seen = Instant::from_unix_millis(row.get(2)?);
    let keys = SessionKeys::new(digest, CsrfToken::new(row.get(3)?));
    Ok(Session::open(UserId::from(user), keys, opened).seen_at(seen))
}

fn insert(connection: &Connection, verified: &Verified) -> rusqlite::Result<usize> {
    let session = verified.session();
    let digest = session.digest();
    let csrf = session.csrf();
    let row = params![
        digest.bytes(),
        session.user().to_string(),
        session.opened().unix_millis(),
        session.seen().unix_millis(),
        verified.hash().phc(),
        csrf.bytes(),
    ];
    connection.execute(OPEN, row)
}

fn select(connection: &Connection, digest: TokenDigest) -> rusqlite::Result<Option<Session>> {
    let query = "SELECT user_id, opened_at, seen_at, csrf_token
        FROM identity_sessions WHERE token_hash = ?1";
    let read = |row: &Row<'_>| session(digest, row);
    connection
        .query_row(query, [digest.bytes()], read)
        .optional()
}

fn update(connection: &Connection, digest: TokenDigest, seen: Instant) -> rusqlite::Result<usize> {
    let query = "UPDATE identity_sessions SET seen_at = ?1 WHERE token_hash = ?2";
    connection.execute(query, params![seen.unix_millis(), digest.bytes()])
}

fn delete(connection: &Connection, digest: TokenDigest) -> rusqlite::Result<usize> {
    let query = "DELETE FROM identity_sessions WHERE token_hash = ?1";
    connection.execute(query, [digest.bytes()])
}

impl Sessions for SqliteIdentity {
    async fn open(&self, verified: Verified) -> Result<bool, PortError> {
        let done = self
            .store()
            .call(move |connection| insert(connection, &verified));
        done.await.map(|rows| rows == 1).map_err(store_error)
    }

    async fn find(&self, digest: TokenDigest) -> Result<Option<Session>, PortError> {
        let found = self
            .store()
            .call(move |connection| select(connection, digest));
        found.await.map_err(store_error)
    }

    async fn touch(&self, digest: TokenDigest, seen: Instant) -> Result<(), PortError> {
        let done = self
            .store()
            .call(move |connection| update(connection, digest, seen));
        done.await.map(drop).map_err(store_error)
    }

    async fn end(&self, digest: TokenDigest) -> Result<(), PortError> {
        let done = self
            .store()
            .call(move |connection| delete(connection, digest));
        done.await.map(drop).map_err(store_error)
    }
}
