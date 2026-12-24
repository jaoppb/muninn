-- When a tag, place or source was archived, in Unix milliseconds, NULL while it is not. It takes
-- the place of the flag. Filled by the read models, so a database from before this needs a rebuild.
ALTER TABLE entries_tags ADD COLUMN archived_at INTEGER;
ALTER TABLE entries_tags DROP COLUMN archived;
ALTER TABLE entries_places ADD COLUMN archived_at INTEGER;
ALTER TABLE entries_places DROP COLUMN archived;
ALTER TABLE entries_sources ADD COLUMN archived_at INTEGER;
ALTER TABLE entries_sources DROP COLUMN archived;
