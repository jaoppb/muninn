-- One row per transfer and one per tag on it. `minor_units` is above zero: it leaves the source
-- and enters the destination. `note_key` is the note folded for searching.
CREATE TABLE accounts_transfers (
    transfer_id            TEXT    PRIMARY KEY,
    owner_id               TEXT    NOT NULL,
    source_account_id      TEXT    NOT NULL,
    destination_account_id TEXT    NOT NULL,
    minor_units            INTEGER NOT NULL CHECK (minor_units > 0),
    currency               TEXT    NOT NULL,
    date                   TEXT    NOT NULL,
    note                   TEXT,
    note_key               TEXT,
    voided                 INTEGER NOT NULL CHECK (voided IN (0, 1)),
    version                INTEGER NOT NULL CHECK (version >= 1)
) STRICT;

CREATE INDEX accounts_transfers_by_date ON accounts_transfers (owner_id, date, transfer_id);

CREATE INDEX accounts_transfers_by_source ON accounts_transfers (owner_id, source_account_id, date);

CREATE INDEX accounts_transfers_by_destination
    ON accounts_transfers (owner_id, destination_account_id, date);

CREATE TABLE accounts_transfer_tags (
    transfer_id TEXT NOT NULL,
    tag_id      TEXT NOT NULL,
    PRIMARY KEY (transfer_id, tag_id)
) STRICT;
