-- 0001_init: Core tables

CREATE TABLE IF NOT EXISTS library_items (
    id              TEXT PRIMARY KEY NOT NULL,
    item_type       TEXT NOT NULL CHECK(item_type IN ('movie', 'cd', 'book', 'game')),
    title           TEXT NOT NULL,
    original_title  TEXT,
    year            INTEGER,
    description     TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS user_item (
    item_id     TEXT PRIMARY KEY NOT NULL REFERENCES library_items(id) ON DELETE CASCADE,
    status      TEXT NOT NULL DEFAULT 'planned'
                CHECK(status IN ('planned', 'in_progress', 'done', 'dropped')),
    rating      INTEGER CHECK(rating IS NULL OR (rating >= 1 AND rating <= 10)),
    comment     TEXT,
    started_at  TEXT,
    finished_at TEXT
);

CREATE TABLE IF NOT EXISTS app_settings (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_library_items_type ON library_items(item_type);
CREATE INDEX IF NOT EXISTS idx_library_items_title ON library_items(title);
CREATE INDEX IF NOT EXISTS idx_user_item_status ON user_item(status);
