-- One row per refund of a card purchase. `version` is that of the stream of the purchase's
-- refunds, which its refunds share.
CREATE TABLE entries_refunds (
    refund_id   TEXT    NOT NULL PRIMARY KEY,
    owner_id    TEXT    NOT NULL,
    expense_id  TEXT    NOT NULL,
    card_id     TEXT    NOT NULL,
    minor_units INTEGER NOT NULL CHECK (minor_units > 0),
    currency    TEXT    NOT NULL,
    date        TEXT    NOT NULL,
    posted_on   TEXT    NOT NULL,
    rule        TEXT    NOT NULL,
    note        TEXT,
    voided      INTEGER NOT NULL DEFAULT 0,
    version     INTEGER NOT NULL
) STRICT;

CREATE INDEX entries_refunds_by_expense ON entries_refunds (owner_id, expense_id);
CREATE INDEX entries_refunds_by_card ON entries_refunds (owner_id, card_id);
