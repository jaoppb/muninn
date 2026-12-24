-- The color picked for an account, NULL when it has none. Filled by the read model, so a database
-- from before this needs a rebuild.
ALTER TABLE accounts_bank_accounts ADD COLUMN color TEXT;
