-- The language and the theme a person chose, applied from the events.
CREATE TABLE preferences_display_choices (
    owner_id TEXT    NOT NULL,
    setting  TEXT    NOT NULL,
    version  INTEGER NOT NULL,
    value    TEXT    NOT NULL,
    PRIMARY KEY (owner_id, setting)
) STRICT;
