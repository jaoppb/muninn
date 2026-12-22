CREATE TABLE entries_tags (
    tag_id   TEXT    PRIMARY KEY,
    owner_id TEXT    NOT NULL,
    name     TEXT    NOT NULL,
    name_key TEXT    NOT NULL,
    archived INTEGER NOT NULL CHECK (archived IN (0, 1)),
    version  INTEGER NOT NULL CHECK (version >= 1),
    UNIQUE (owner_id, name_key)
) STRICT;

CREATE INDEX entries_tags_by_owner ON entries_tags (owner_id, tag_id);
