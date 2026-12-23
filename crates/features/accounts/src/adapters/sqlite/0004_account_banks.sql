-- An account is held at a saved bank, or, when its opening is from before banks, at the typed
-- institution that a read adopts as one. Exactly one of the two is set. SQLite cannot drop a
-- NOT NULL, so the table is made again with its rows.
CREATE TABLE accounts_bank_accounts_banked (
    account_id          TEXT    PRIMARY KEY,
    owner_id            TEXT    NOT NULL,
    name                TEXT    NOT NULL,
    institution         TEXT,
    opening_minor_units INTEGER NOT NULL,
    currency            TEXT    NOT NULL,
    opening_date        TEXT    NOT NULL,
    archived            INTEGER NOT NULL CHECK (archived IN (0, 1)),
    version             INTEGER NOT NULL CHECK (version >= 1),
    icon                TEXT,
    bank_id             TEXT,
    CHECK ((institution IS NULL) <> (bank_id IS NULL))
) STRICT;

INSERT INTO accounts_bank_accounts_banked
    (account_id, owner_id, name, institution, opening_minor_units, currency, opening_date,
     archived, version, icon)
SELECT account_id, owner_id, name, institution, opening_minor_units, currency, opening_date,
    archived, version, icon
FROM accounts_bank_accounts;

DROP TABLE accounts_bank_accounts;

ALTER TABLE accounts_bank_accounts_banked RENAME TO accounts_bank_accounts;

CREATE INDEX accounts_bank_accounts_by_owner ON accounts_bank_accounts (owner_id, account_id);
