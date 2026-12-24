-- The month also shows the card installments due in it, computed from each card's days. The rows
-- are rebuilt from the events.
ALTER TABLE reports_entries ADD COLUMN card_id TEXT;
ALTER TABLE reports_entries ADD COLUMN installments INTEGER NOT NULL DEFAULT 1;
ALTER TABLE reports_entries ADD COLUMN installments_kept INTEGER;
ALTER TABLE reports_entries ADD COLUMN installments_total INTEGER;

-- Every closing and due day a card had, oldest first by `version`.
CREATE TABLE reports_card_cycles (
    card_id     TEXT    NOT NULL,
    version     INTEGER NOT NULL,
    owner_id    TEXT    NOT NULL,
    changed_on  TEXT    NOT NULL,
    closing_day INTEGER NOT NULL,
    due_day     INTEGER NOT NULL,
    PRIMARY KEY (card_id, version)
) STRICT;

CREATE TABLE reports_card_due_dates (
    card_id  TEXT NOT NULL,
    closing  TEXT NOT NULL,
    owner_id TEXT NOT NULL,
    due      TEXT NOT NULL,
    PRIMARY KEY (card_id, closing)
) STRICT;
