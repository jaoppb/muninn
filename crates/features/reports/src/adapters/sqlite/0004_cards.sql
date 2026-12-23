-- A purchase on a card has no account, and counts in the month's expenses by currency. SQLite
-- cannot drop NOT NULL, and the rows are rebuilt from the events anyway.
DROP TABLE reports_entries;

CREATE TABLE reports_entries (
    kind               TEXT    NOT NULL,
    entry_id           TEXT    NOT NULL,
    owner_id           TEXT    NOT NULL,
    account_id         TEXT,
    signed_minor_units INTEGER NOT NULL,
    currency           TEXT    NOT NULL,
    date               TEXT    NOT NULL,
    voided             INTEGER NOT NULL CHECK (voided IN (0, 1)),
    PRIMARY KEY (kind, entry_id)
) STRICT;

CREATE INDEX reports_entries_by_account ON reports_entries (owner_id, account_id, date);

-- Monthly expenses of the purchases on cards that are not voided. `entries` counts them: a row
-- with none is deleted.
CREATE TABLE reports_card_totals (
    owner_id TEXT    NOT NULL,
    month    TEXT    NOT NULL,
    currency TEXT    NOT NULL,
    expenses INTEGER NOT NULL,
    entries  INTEGER NOT NULL,
    PRIMARY KEY (owner_id, month, currency)
) STRICT;
