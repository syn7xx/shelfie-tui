-- 0003_cd_support: CD (music) details

CREATE TABLE IF NOT EXISTS cd_details (
    item_id         TEXT PRIMARY KEY NOT NULL REFERENCES library_items(id) ON DELETE CASCADE,
    artist          TEXT,
    album_type      TEXT,
    label           TEXT,
    catalog_number  TEXT,
    cd_format       TEXT,   -- CD, Digipak, Vinyl, Cassette, Digital
    disc_count      INTEGER,
    genres          TEXT,   -- JSON array of genres
    countries       TEXT,   -- JSON array of countries
    deezer_id       INTEGER,
    rating          INTEGER,
    comment         TEXT
);
