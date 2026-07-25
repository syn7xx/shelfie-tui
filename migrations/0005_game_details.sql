-- 0005_game_support: Game details

CREATE TABLE IF NOT EXISTS game_details (
    item_id     TEXT PRIMARY KEY NOT NULL REFERENCES library_items(id) ON DELETE CASCADE,
    platform    TEXT,
    developer   TEXT,
    publisher   TEXT,
    genres      TEXT,
    modes       TEXT,
    cover_url   TEXT
);
