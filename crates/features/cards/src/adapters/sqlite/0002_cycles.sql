-- One row per registration and edit of a card: the closing day it has from the day it was set.
-- Filled by the read model, so a database from before this needs a rebuild.
CREATE TABLE cards_cycles (
    card_id     TEXT    NOT NULL,
    version     INTEGER NOT NULL CHECK (version >= 1),
    changed_on  TEXT    NOT NULL,
    closing_day INTEGER NOT NULL CHECK (closing_day BETWEEN 1 AND 31),
    PRIMARY KEY (card_id, version)
) STRICT;
