-- Every choice of a person, applied from the events. The latest version is the choice.
CREATE TABLE preferences_time_zone_choices (
    owner_id   TEXT    NOT NULL,
    version    INTEGER NOT NULL,
    changed_at INTEGER NOT NULL,
    zone       TEXT,
    PRIMARY KEY (owner_id, version)
) STRICT;

-- Every default the server has had. It is not derived from events, so a rebuild keeps it.
CREATE TABLE preferences_default_time_zones (
    recorded_at INTEGER NOT NULL,
    zone        TEXT    NOT NULL
) STRICT;
