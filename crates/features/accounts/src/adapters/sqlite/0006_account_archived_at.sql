-- When an account was archived, in Unix milliseconds, NULL while it is not. It takes the place of
-- the flag. Filled by the read model, so a database from before this needs a rebuild.
ALTER TABLE accounts_bank_accounts ADD COLUMN archived_at INTEGER;
ALTER TABLE accounts_bank_accounts DROP COLUMN archived;
