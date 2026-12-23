-- How the entry was paid, both NULL when it records no method. Filled by the read model, so a
-- database from before this needs a rebuild.
ALTER TABLE entries_entries ADD COLUMN method TEXT
    CHECK (method IN ('pix', 'boleto', 'debit', 'cash', 'ted'));
ALTER TABLE entries_entries ADD COLUMN method_due_date TEXT;
