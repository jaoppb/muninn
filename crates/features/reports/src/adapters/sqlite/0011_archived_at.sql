-- When an account, tag, bank or card was archived, in Unix milliseconds, NULL while it is not. It
-- takes the place of the flag. Filled by the read model, so a database from before this needs a
-- rebuild.
ALTER TABLE reports_accounts ADD COLUMN archived_at INTEGER;
ALTER TABLE reports_accounts DROP COLUMN archived;
ALTER TABLE reports_tags ADD COLUMN archived_at INTEGER;
ALTER TABLE reports_tags DROP COLUMN archived;
ALTER TABLE reports_banks ADD COLUMN archived_at INTEGER;
ALTER TABLE reports_banks DROP COLUMN archived;
ALTER TABLE reports_cards ADD COLUMN archived_at INTEGER;
ALTER TABLE reports_cards DROP COLUMN archived;
