-- Which recurrences each person declared, applied from the events, so they can be listed.
CREATE TABLE recurrences_index (
    owner_id      TEXT NOT NULL,
    recurrence_id TEXT NOT NULL,
    PRIMARY KEY (owner_id, recurrence_id)
) STRICT;
