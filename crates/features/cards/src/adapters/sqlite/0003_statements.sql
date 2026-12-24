-- The due day joins the closing day of each change. Read models rebuild by replay.
DROP TABLE cards_cycles;

CREATE TABLE cards_cycles (
    card_id     TEXT    NOT NULL,
    version     INTEGER NOT NULL CHECK (version >= 1),
    changed_on  TEXT    NOT NULL,
    closing_day INTEGER NOT NULL CHECK (closing_day BETWEEN 1 AND 31),
    due_day     INTEGER NOT NULL CHECK (due_day BETWEEN 1 AND 31),
    PRIMARY KEY (card_id, version)
) STRICT;

-- One row per statement payment, for what it took from a bank account.
CREATE TABLE cards_payments (
    card_id     TEXT    NOT NULL,
    payment_id  TEXT    NOT NULL,
    owner_id    TEXT    NOT NULL,
    account_id  TEXT    NOT NULL,
    minor_units INTEGER NOT NULL CHECK (minor_units > 0),
    currency    TEXT    NOT NULL,
    date        TEXT    NOT NULL,
    voided      INTEGER NOT NULL CHECK (voided IN (0, 1)),
    PRIMARY KEY (card_id, payment_id)
) STRICT;

CREATE INDEX cards_payments_by_account ON cards_payments (owner_id, account_id, date);
