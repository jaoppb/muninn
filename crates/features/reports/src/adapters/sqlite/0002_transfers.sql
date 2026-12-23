-- One row per transfer: it moves the balances of two accounts and no total.
CREATE TABLE reports_transfers (
    transfer_id            TEXT    PRIMARY KEY,
    owner_id               TEXT    NOT NULL,
    source_account_id      TEXT    NOT NULL,
    destination_account_id TEXT    NOT NULL,
    minor_units            INTEGER NOT NULL,
    currency               TEXT    NOT NULL,
    date                   TEXT    NOT NULL,
    voided                 INTEGER NOT NULL CHECK (voided IN (0, 1))
) STRICT;

CREATE INDEX reports_transfers_by_owner ON reports_transfers (owner_id, date);
