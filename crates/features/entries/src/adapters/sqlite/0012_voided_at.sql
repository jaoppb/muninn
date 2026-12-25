-- When an entry or a refund was voided, in Unix milliseconds, NULL while it counts. It takes the
-- place of the flag. Filled by the read models, so a database from before this needs a rebuild.
ALTER TABLE entries_entries ADD COLUMN voided_at INTEGER;
ALTER TABLE entries_entries DROP COLUMN voided;
ALTER TABLE entries_refunds ADD COLUMN voided_at INTEGER;
ALTER TABLE entries_refunds DROP COLUMN voided;
