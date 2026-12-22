-- Sessions opened before CSRF protection have no token, so they end and people sign in again.
DROP TABLE identity_sessions;

CREATE TABLE identity_sessions (
    token_hash BLOB    PRIMARY KEY CHECK (length(token_hash) = 32),
    user_id    TEXT    NOT NULL,
    opened_at  INTEGER NOT NULL,
    seen_at    INTEGER NOT NULL,
    csrf_token BLOB    NOT NULL CHECK (length(csrf_token) = 32)
) STRICT;

CREATE INDEX identity_sessions_by_user ON identity_sessions (user_id);
