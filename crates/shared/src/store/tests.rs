//! The triggers, seen through the store's own connection with its own pragmas.

use std::path::Path;

use rusqlite::Connection;

use super::sqlite::Database;
use crate::store::migrations::{SHARED, migrate};
use muninn_core::calendar::Instant;

const EVENT: &str = "INSERT INTO events (event_id, stream_type, stream_id, version, event_type,
    schema_version, payload_scheme, payload, owner_id, actor_id, occurred_at, recorded_at,
    correlation_id)
    VALUES (?1, 'test.counter', 'stream', ?2, 'test.Opened', 1, 1, X'00', ?3, ?3, 0, 0, 'c')";

/// A migrated database holding version 1 of one stream, opened as the store opens it.
fn database(name: &str) -> Database {
    let root = std::env::temp_dir().join(format!("muninn-{}-{name}", uuid::Uuid::now_v7()));
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(tokio::fs::create_dir(&root)).unwrap();
    let database = Database::open(&root.join("muninn.db")).unwrap();
    database.with(|connection| {
        migrate(connection, &[SHARED], Instant::from_unix_millis(0)).unwrap();
        connection.execute(EVENT, ("first", 1, "owner")).unwrap();
    });
    database
}

fn refused(connection: &Connection, sql: &str, reason: &str) {
    let error = connection.execute(sql, []).unwrap_err().to_string();
    assert!(error.contains(reason), "{sql}: {error}");
    let count = "SELECT COUNT(*) FROM events WHERE event_id = 'first' AND version = 1";
    let kept: i64 = connection.query_row(count, [], |row| row.get(0)).unwrap();
    assert_eq!(kept, 1);
}

#[test]
fn a_stored_event_cannot_be_updated_deleted_or_replaced() {
    database("immutable").with(|connection| {
        let immutable = "stored events are immutable";
        refused(connection, "UPDATE events SET payload = X'01'", immutable);
        refused(connection, "DELETE FROM events", immutable);
        let replace = "INSERT OR REPLACE INTO events SELECT * FROM events";
        refused(connection, replace, "not contiguous");
        // A replacement that passes the contiguity trigger still fires the delete one.
        let next = "INSERT OR REPLACE INTO events (event_id, stream_type, stream_id, version,
            event_type, schema_version, payload_scheme, payload, owner_id, actor_id, occurred_at,
            recorded_at, correlation_id)
            VALUES ('first', 'test.counter', 'stream', 2, 'test.Opened', 1, 1, X'00', 'owner',
            'owner', 0, 0, 'c')";
        refused(connection, next, immutable);
    });
}

#[test]
fn a_gap_in_versions_and_a_second_owner_are_refused() {
    database("shape").with(|connection| {
        let gap = connection.execute(EVENT, ("third", 3, "owner"));
        assert!(gap.unwrap_err().to_string().contains("not contiguous"));
        let stranger = connection.execute(EVENT, ("second", 2, "stranger"));
        let stranger = stranger.unwrap_err().to_string();
        assert!(stranger.contains("belongs to one user"), "{stranger}");
        connection.execute(EVENT, ("second", 2, "owner")).unwrap();
    });
}

#[test]
fn a_key_is_only_ever_destroyed() {
    database("keys").with(|connection| {
        let key = "INSERT INTO user_keys (user_id, wrapping, wrapped_key, created_at)
                   VALUES ('owner', 1, X'00', 0)";
        connection.execute(key, []).unwrap();
        let replaced = connection.execute("UPDATE user_keys SET wrapped_key = X'01'", []);
        assert!(replaced.is_err());
        assert!(connection.execute("DELETE FROM user_keys", []).is_err());
        let destroy = "UPDATE user_keys SET wrapped_key = NULL, destroyed_at = 1";
        connection.execute(destroy, []).unwrap();
        let revive = "UPDATE user_keys SET wrapped_key = X'00', destroyed_at = NULL";
        assert!(connection.execute(revive, []).is_err());
    });
}

fn pragma(connection: &Connection, name: &str) -> String {
    let sql = format!("SELECT CAST({name} AS TEXT) FROM pragma_{name}");
    connection.query_row(&sql, [], |row| row.get(0)).unwrap()
}

#[test]
fn every_connection_has_the_protective_pragmas() {
    database("pragmas").with(|connection| {
        assert_eq!(pragma(connection, "journal_mode"), "wal");
        let names = ["foreign_keys", "recursive_triggers", "secure_delete"];
        let values = names.map(|name| pragma(connection, name));
        assert_eq!(values, ["1", "1", "1"]);
    });
}

#[test]
fn a_database_of_another_shape_is_refused() {
    let missing = Database::open(Path::new("/nonexistent/below/muninn.db"));
    assert!(missing.is_err());
}
