-- One row per statement payment: it moves one account's balance and no total.
CREATE TABLE reports_card_payments (
    card_id     TEXT    NOT NULL,
    payment_id  TEXT    NOT NULL,
    owner_id    TEXT    NOT NULL,
    account_id  TEXT    NOT NULL,
    minor_units INTEGER NOT NULL,
    currency    TEXT    NOT NULL,
    date        TEXT    NOT NULL,
    voided      INTEGER NOT NULL CHECK (voided IN (0, 1)),
    PRIMARY KEY (card_id, payment_id)
) STRICT;

CREATE INDEX reports_card_payments_by_account ON reports_card_payments (owner_id, account_id, date);
