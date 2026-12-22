CREATE TABLE events (
    global_sequence INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id        TEXT    NOT NULL UNIQUE,
    stream_type     TEXT    NOT NULL,
    stream_id       TEXT    NOT NULL,
    version         INTEGER NOT NULL CHECK (version >= 1),
    event_type      TEXT    NOT NULL,
    schema_version  INTEGER NOT NULL CHECK (schema_version >= 1),
    payload_scheme  INTEGER NOT NULL CHECK (payload_scheme >= 1),
    payload         BLOB    NOT NULL,
    owner_id        TEXT    NOT NULL,
    actor_id        TEXT    NOT NULL,
    occurred_at     INTEGER NOT NULL,
    recorded_at     INTEGER NOT NULL,
    correlation_id  TEXT    NOT NULL,
    causation_id    TEXT,
    UNIQUE (stream_type, stream_id, version)
) STRICT;

CREATE INDEX events_by_owner ON events (owner_id, global_sequence);

CREATE TRIGGER events_reject_update BEFORE UPDATE ON events
BEGIN SELECT RAISE(ABORT, 'stored events are immutable'); END;

CREATE TRIGGER events_reject_delete BEFORE DELETE ON events
BEGIN SELECT RAISE(ABORT, 'stored events are immutable'); END;

CREATE TRIGGER events_contiguous_version BEFORE INSERT ON events
WHEN NEW.version <> (SELECT COALESCE(MAX(version), 0) + 1 FROM events
                     WHERE stream_type = NEW.stream_type AND stream_id = NEW.stream_id)
BEGIN SELECT RAISE(ABORT, 'stream version is not contiguous'); END;

CREATE TRIGGER events_single_owner BEFORE INSERT ON events
WHEN EXISTS (SELECT 1 FROM events
             WHERE stream_type = NEW.stream_type AND stream_id = NEW.stream_id
               AND owner_id <> NEW.owner_id)
BEGIN SELECT RAISE(ABORT, 'a stream belongs to one user'); END;

CREATE TABLE master_key_check (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    check_value BLOB    NOT NULL,
    created_at  INTEGER NOT NULL
) STRICT;

CREATE TABLE user_keys (
    user_id      TEXT    PRIMARY KEY,
    wrapping     INTEGER NOT NULL CHECK (wrapping >= 1),
    wrapped_key  BLOB,
    created_at   INTEGER NOT NULL,
    destroyed_at INTEGER,
    CHECK ((wrapped_key IS NULL) = (destroyed_at IS NOT NULL))
) STRICT;

CREATE TRIGGER user_keys_reject_delete BEFORE DELETE ON user_keys
BEGIN SELECT RAISE(ABORT, 'a user key is destroyed, never deleted'); END;

CREATE TRIGGER user_keys_destroy_only BEFORE UPDATE ON user_keys
WHEN OLD.destroyed_at IS NOT NULL OR NEW.wrapped_key IS NOT NULL OR NEW.user_id <> OLD.user_id
BEGIN SELECT RAISE(ABORT, 'a user key can only be destroyed'); END;
