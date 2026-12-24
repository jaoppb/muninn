-- The card rows of a month name the card's bank, from the bank's own events. Upgrading replays
-- every event, which fills both.
CREATE TABLE reports_banks (
    bank_id  TEXT    PRIMARY KEY,
    owner_id TEXT    NOT NULL,
    name     TEXT    NOT NULL,
    archived INTEGER NOT NULL CHECK (archived IN (0, 1)),
    icon     TEXT
) STRICT;

ALTER TABLE reports_cards ADD COLUMN bank_id TEXT;
