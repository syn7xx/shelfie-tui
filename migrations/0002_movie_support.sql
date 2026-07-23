-- 0002_movie_support: Movie details

CREATE TABLE IF NOT EXISTS movie_details (
    item_id      TEXT PRIMARY KEY NOT NULL REFERENCES library_items(id) ON DELETE CASCADE,
    runtime_min  INTEGER,
    countries    TEXT,   -- JSON array of countries
    genres       TEXT,   -- JSON array of genres
    edition_type TEXT    -- DVD, Blu-ray, 4K UHD
);
