-- The color picked for an item, NULL when it has none. Filled by the read models, so a database
-- from before this needs a rebuild.
ALTER TABLE entries_tags ADD COLUMN color TEXT;
ALTER TABLE entries_places ADD COLUMN color TEXT;
ALTER TABLE entries_sources ADD COLUMN color TEXT;
