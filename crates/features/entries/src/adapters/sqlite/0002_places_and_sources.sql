CREATE TABLE entries_places (
    place_id  TEXT    PRIMARY KEY,
    owner_id TEXT    NOT NULL,
    name     TEXT    NOT NULL,
    name_key TEXT    NOT NULL,
    archived INTEGER NOT NULL CHECK (archived IN (0, 1)),
    version  INTEGER NOT NULL CHECK (version >= 1),
    UNIQUE (owner_id, name_key)
) STRICT;

CREATE INDEX entries_places_by_owner ON entries_places (owner_id, place_id);

CREATE TABLE entries_sources (
    source_id  TEXT    PRIMARY KEY,
    owner_id TEXT    NOT NULL,
    name     TEXT    NOT NULL,
    name_key TEXT    NOT NULL,
    archived INTEGER NOT NULL CHECK (archived IN (0, 1)),
    version  INTEGER NOT NULL CHECK (version >= 1),
    UNIQUE (owner_id, name_key)
) STRICT;

CREATE INDEX entries_sources_by_owner ON entries_sources (owner_id, source_id);
