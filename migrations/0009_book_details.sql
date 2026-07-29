-- 0009_book_details: Book-specific detail fields
CREATE TABLE book_details (
    item_id    TEXT PRIMARY KEY REFERENCES library_items(id) ON DELETE CASCADE,
    author     TEXT,
    pages      INTEGER,
    publisher  TEXT,
    isbn       TEXT,
    genres     TEXT,
    cover_path TEXT
);
