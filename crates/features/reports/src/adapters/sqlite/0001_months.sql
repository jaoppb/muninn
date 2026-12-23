-- The accounts, tags and entries a report needs, as their events left them.
CREATE TABLE reports_accounts (
    account_id          TEXT    PRIMARY KEY,
    owner_id            TEXT    NOT NULL,
    name                TEXT    NOT NULL,
    opening_minor_units INTEGER NOT NULL,
    currency            TEXT    NOT NULL,
    opening_date        TEXT    NOT NULL,
    archived            INTEGER NOT NULL CHECK (archived IN (0, 1))
) STRICT;

CREATE INDEX reports_accounts_by_owner ON reports_accounts (owner_id);

CREATE TABLE reports_tags (
    tag_id   TEXT    PRIMARY KEY,
    owner_id TEXT    NOT NULL,
    name     TEXT    NOT NULL,
    archived INTEGER NOT NULL CHECK (archived IN (0, 1))
) STRICT;

-- One row per entry, so that an amendment or a void can take its old values out of the totals.
-- `kind` is its stream type; `signed_minor_units` is below zero for an expense.
CREATE TABLE reports_entries (
    kind               TEXT    NOT NULL,
    entry_id           TEXT    NOT NULL,
    owner_id           TEXT    NOT NULL,
    account_id         TEXT    NOT NULL,
    signed_minor_units INTEGER NOT NULL,
    currency           TEXT    NOT NULL,
    date               TEXT    NOT NULL,
    voided             INTEGER NOT NULL CHECK (voided IN (0, 1)),
    PRIMARY KEY (kind, entry_id)
) STRICT;

CREATE INDEX reports_entries_by_account ON reports_entries (owner_id, account_id, date);

CREATE TABLE reports_entry_tags (
    kind     TEXT NOT NULL,
    entry_id TEXT NOT NULL,
    tag_id   TEXT NOT NULL,
    PRIMARY KEY (kind, entry_id, tag_id)
) STRICT;

-- Monthly totals of the entries that are not voided. `month` is YYYY-MM and `entries` counts
-- them: a row with none is deleted.
CREATE TABLE reports_account_totals (
    owner_id   TEXT    NOT NULL,
    account_id TEXT    NOT NULL,
    month      TEXT    NOT NULL,
    currency   TEXT    NOT NULL,
    income     INTEGER NOT NULL,
    expenses   INTEGER NOT NULL,
    entries    INTEGER NOT NULL,
    PRIMARY KEY (owner_id, account_id, month)
) STRICT;

-- `tag_id` is empty for the entries without a tag.
CREATE TABLE reports_tag_totals (
    owner_id TEXT    NOT NULL,
    month    TEXT    NOT NULL,
    currency TEXT    NOT NULL,
    tag_id   TEXT    NOT NULL,
    income   INTEGER NOT NULL,
    expenses INTEGER NOT NULL,
    entries  INTEGER NOT NULL,
    PRIMARY KEY (owner_id, month, currency, tag_id)
) STRICT;

-- How many entries of a month have more than one tag.
CREATE TABLE reports_overlaps (
    owner_id TEXT    NOT NULL,
    month    TEXT    NOT NULL,
    currency TEXT    NOT NULL,
    entries  INTEGER NOT NULL,
    PRIMARY KEY (owner_id, month, currency)
) STRICT;
