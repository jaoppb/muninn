-- The color picked for a bank, NULL when it has none. Filled by the read model, so a database
-- from before this needs a rebuild.
ALTER TABLE banks_banks ADD COLUMN color TEXT;
