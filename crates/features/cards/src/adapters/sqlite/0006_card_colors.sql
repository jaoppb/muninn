-- The color picked for a card, NULL when it has none. Filled by the read model, so a database
-- from before this needs a rebuild.
ALTER TABLE cards_credit_cards ADD COLUMN color TEXT;
