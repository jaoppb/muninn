-- When a transfer was voided, in Unix milliseconds, NULL while it counts. It takes the place of
-- the flag. Filled by the read model, so a database from before this needs a rebuild.
ALTER TABLE accounts_transfers ADD COLUMN voided_at INTEGER;
ALTER TABLE accounts_transfers DROP COLUMN voided;
