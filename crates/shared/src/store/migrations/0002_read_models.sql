CREATE TABLE read_models (
    name          TEXT    PRIMARY KEY,
    revision      INTEGER NOT NULL CHECK (revision >= 1),
    last_sequence INTEGER NOT NULL CHECK (last_sequence >= 0)
) STRICT;
