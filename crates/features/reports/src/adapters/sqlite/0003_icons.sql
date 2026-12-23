-- The icon of an account or tag, NULL when it has none. Filled by the read model, so a database
-- from before this needs a rebuild.
ALTER TABLE reports_accounts ADD COLUMN icon TEXT;
ALTER TABLE reports_tags ADD COLUMN icon TEXT;
