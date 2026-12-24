-- What a month lists beyond its totals. The rows come from the events, so a database from
-- before this needs a rebuild.

-- `method` is NULL for a purchase on a card and for an entry that names none.
ALTER TABLE reports_entries ADD COLUMN method TEXT;

CREATE INDEX reports_entries_by_card ON reports_entries (owner_id, card_id);

DROP TABLE reports_card_payments;

-- `covered_minor_units` and `line_minor_units` are what a payment carried to the next
-- statement, both NULL when it carried nothing.
CREATE TABLE reports_card_payments (
    card_id             TEXT    NOT NULL,
    payment_id          TEXT    NOT NULL,
    owner_id            TEXT    NOT NULL,
    account_id          TEXT    NOT NULL,
    minor_units         INTEGER NOT NULL,
    currency            TEXT    NOT NULL,
    date                TEXT    NOT NULL,
    voided              INTEGER NOT NULL CHECK (voided IN (0, 1)),
    closing             TEXT    NOT NULL,
    covered_minor_units INTEGER,
    line_minor_units    INTEGER,
    PRIMARY KEY (card_id, payment_id)
) STRICT;

CREATE INDEX reports_card_payments_by_account ON reports_card_payments (owner_id, account_id, date);

CREATE TABLE reports_cards (
    card_id  TEXT    PRIMARY KEY,
    owner_id TEXT    NOT NULL,
    name     TEXT    NOT NULL,
    currency TEXT    NOT NULL,
    archived INTEGER NOT NULL CHECK (archived IN (0, 1))
) STRICT;

CREATE INDEX reports_cards_by_owner ON reports_cards (owner_id);

-- The tag carried interest counts in.
CREATE TABLE reports_interest_tags (
    owner_id TEXT PRIMARY KEY,
    tag_id   TEXT NOT NULL
) STRICT;
