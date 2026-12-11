-- Tambah fitur laporan (report) pada kiriman linimasa; > 3 laporan otomatis menghapus kiriman
ALTER TABLE posts ADD COLUMN reports_count INTEGER NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS post_reports (
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    reason TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (post_id, user_id)
);
