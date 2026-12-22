CREATE TABLE accounts_bank_accounts (
    account_id          TEXT    PRIMARY KEY,
    owner_id            TEXT    NOT NULL,
    name                TEXT    NOT NULL,
    institution         TEXT    NOT NULL,
    opening_minor_units INTEGER NOT NULL,
    currency            TEXT    NOT NULL,
    opening_date        TEXT    NOT NULL,
    archived            INTEGER NOT NULL CHECK (archived IN (0, 1)),
    version             INTEGER NOT NULL CHECK (version >= 1)
) STRICT;

CREATE INDEX accounts_bank_accounts_by_owner ON accounts_bank_accounts (owner_id, account_id);
