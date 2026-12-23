-- The note folded for searching, filled by the read model, so a database from before this needs a
-- rebuild. The index serves the list of entries, newest first.
ALTER TABLE entries_entries ADD COLUMN note_key TEXT;

CREATE INDEX entries_entries_by_date ON entries_entries (owner_id, date, entry_id, kind);
