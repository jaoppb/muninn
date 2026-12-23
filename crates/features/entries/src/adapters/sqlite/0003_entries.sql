-- One row per entry of any kind; `counterparty_id` is the place of an expense or the source of an
-- income. An id is unique within its kind, as its stream is. `minor_units` is above zero: the kind says which way the money went.
CREATE TABLE entries_entries (
    entry_id        TEXT    NOT NULL,
    owner_id        TEXT    NOT NULL,
    kind            TEXT    NOT NULL CHECK (kind IN ('expense', 'income')),
    account_id      TEXT    NOT NULL,
    counterparty_id TEXT    NOT NULL,
    minor_units     INTEGER NOT NULL CHECK (minor_units > 0),
    currency        TEXT    NOT NULL,
    date            TEXT    NOT NULL,
    note            TEXT,
    voided          INTEGER NOT NULL CHECK (voided IN (0, 1)),
    version         INTEGER NOT NULL CHECK (version >= 1),
    PRIMARY KEY (kind, entry_id)
) STRICT;

CREATE INDEX entries_entries_by_account ON entries_entries (owner_id, account_id, date);

CREATE TABLE entries_entry_tags (
    kind     TEXT NOT NULL CHECK (kind IN ('expense', 'income')),
    entry_id TEXT NOT NULL,
    tag_id   TEXT NOT NULL,
    PRIMARY KEY (kind, entry_id, tag_id)
) STRICT;
