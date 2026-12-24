-- The color of each account, tag, card and bank, NULL when it has none. Filled by the read model,
-- so a database from before this needs a rebuild.
ALTER TABLE reports_accounts ADD COLUMN color TEXT;
ALTER TABLE reports_tags ADD COLUMN color TEXT;
ALTER TABLE reports_cards ADD COLUMN color TEXT;
ALTER TABLE reports_banks ADD COLUMN color TEXT;
