-- A card is of a saved bank, with an optional product and last 4 digits, instead of a typed
-- issuer. No release has had cards, so no row is carried over: the read model is replayed, and
-- card events with an issuer, which only development databases hold, no longer decode.
DROP TABLE cards_credit_cards;

CREATE TABLE cards_credit_cards (
    card_id           TEXT    PRIMARY KEY,
    owner_id          TEXT    NOT NULL,
    name              TEXT    NOT NULL,
    bank_id           TEXT    NOT NULL,
    limit_minor_units INTEGER NOT NULL CHECK (limit_minor_units > 0),
    currency          TEXT    NOT NULL,
    closing_day       INTEGER NOT NULL CHECK (closing_day BETWEEN 1 AND 31),
    due_day           INTEGER NOT NULL CHECK (due_day BETWEEN 1 AND 31),
    archived          INTEGER NOT NULL CHECK (archived IN (0, 1)),
    version           INTEGER NOT NULL CHECK (version >= 1),
    icon              TEXT,
    product           TEXT,
    last_four         TEXT    CHECK (length(last_four) = 4)
) STRICT;

CREATE INDEX cards_credit_cards_by_owner ON cards_credit_cards (owner_id, card_id);
