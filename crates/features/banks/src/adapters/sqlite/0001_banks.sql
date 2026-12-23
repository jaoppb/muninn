CREATE TABLE banks_banks (
    bank_id   TEXT    PRIMARY KEY,
    owner_id  TEXT    NOT NULL,
    name      TEXT    NOT NULL,
    name_key  TEXT    NOT NULL,
    icon      TEXT,
    known_key TEXT,
    archived  INTEGER NOT NULL CHECK (archived IN (0, 1)),
    version   INTEGER NOT NULL CHECK (version >= 1),
    UNIQUE (owner_id, name_key)
) STRICT;
