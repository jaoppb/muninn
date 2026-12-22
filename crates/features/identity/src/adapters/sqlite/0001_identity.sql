CREATE TABLE identity_users (
    user_id TEXT    PRIMARY KEY,
    email   TEXT    NOT NULL UNIQUE,
    locale  TEXT    NOT NULL,
    version INTEGER NOT NULL CHECK (version >= 1)
) STRICT;

CREATE TABLE identity_credentials (
    user_id TEXT PRIMARY KEY,
    hash    TEXT NOT NULL
) STRICT;

CREATE TABLE identity_sessions (
    token_hash BLOB    PRIMARY KEY CHECK (length(token_hash) = 32),
    user_id    TEXT    NOT NULL,
    opened_at  INTEGER NOT NULL,
    seen_at    INTEGER NOT NULL
) STRICT;

CREATE INDEX identity_sessions_by_user ON identity_sessions (user_id);
