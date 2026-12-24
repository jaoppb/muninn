-- When a bank was archived, in Unix milliseconds, NULL while it is not. It takes the place of the
-- flag. Filled by the read model, so a database from before this needs a rebuild.
ALTER TABLE banks_banks ADD COLUMN archived_at INTEGER;
ALTER TABLE banks_banks DROP COLUMN archived;
