-- A card purchase may be in installments. `installments_kept` and `installments_total` are set
-- once later installments were cancelled: `minor_units` is then what stays billed.
ALTER TABLE entries_entries ADD COLUMN installments INTEGER NOT NULL DEFAULT 1
    CHECK (installments BETWEEN 1 AND 24);
ALTER TABLE entries_entries ADD COLUMN installments_kept INTEGER;
ALTER TABLE entries_entries ADD COLUMN installments_total INTEGER;
