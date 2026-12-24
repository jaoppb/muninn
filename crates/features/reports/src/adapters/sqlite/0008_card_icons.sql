-- The icon of each card, NULL when it has none. Filled from the events, so a database from before
-- this needs a rebuild.
ALTER TABLE reports_cards ADD COLUMN icon TEXT;
