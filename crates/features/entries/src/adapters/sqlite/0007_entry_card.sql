-- An expense may be charged on a card instead of an account, so `account_id` may be NULL. SQLite
-- cannot drop NOT NULL, and the rows are rebuilt from the events anyway.
DROP TABLE entries_entries;

CREATE TABLE entries_entries (
    entry_id        TEXT    NOT NULL,
    owner_id        TEXT    NOT NULL,
    kind            TEXT    NOT NULL CHECK (kind IN ('expense', 'income')),
    account_id      TEXT,
    card_id         TEXT,
    counterparty_id TEXT    NOT NULL,
    minor_units     INTEGER NOT NULL CHECK (minor_units > 0),
    currency        TEXT    NOT NULL,
    date            TEXT    NOT NULL,
    note            TEXT,
    note_key        TEXT,
    method          TEXT    CHECK (method IN ('pix', 'boleto', 'debit', 'cash', 'ted')),
    method_due_date TEXT,
    voided          INTEGER NOT NULL CHECK (voided IN (0, 1)),
    version         INTEGER NOT NULL CHECK (version >= 1),
    PRIMARY KEY (kind, entry_id),
    CHECK ((account_id IS NULL) <> (card_id IS NULL))
) STRICT;

CREATE INDEX entries_entries_by_account ON entries_entries (owner_id, account_id, date);
CREATE INDEX entries_entries_by_card ON entries_entries (owner_id, card_id);
CREATE INDEX entries_entries_by_date ON entries_entries (owner_id, date, entry_id, kind);
