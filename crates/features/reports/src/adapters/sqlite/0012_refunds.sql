-- The refunds of the card purchases that count: they correct the month of the purchase and go on
-- its card's statements.
CREATE TABLE reports_refunds (
    refund_id   TEXT    NOT NULL PRIMARY KEY,
    entry_id    TEXT    NOT NULL,
    minor_units INTEGER NOT NULL CHECK (minor_units > 0),
    currency    TEXT    NOT NULL,
    date        TEXT    NOT NULL,
    posted_on   TEXT    NOT NULL,
    rule        TEXT    NOT NULL
) STRICT;

CREATE INDEX reports_refunds_by_entry ON reports_refunds (entry_id);
