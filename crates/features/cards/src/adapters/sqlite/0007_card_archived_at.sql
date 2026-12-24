-- When a card was archived, in Unix milliseconds, NULL while it is not. It takes the place of the
-- flag. Filled by the read model, so a database from before this needs a rebuild.
ALTER TABLE cards_credit_cards ADD COLUMN archived_at INTEGER;
ALTER TABLE cards_credit_cards DROP COLUMN archived;
