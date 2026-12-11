-- Tambah kategori 'agenda' pada tabel posts agar agenda kajian/dauroh/reuni terpusat di Linimasa
CREATE TABLE posts_new (
    id TEXT PRIMARY KEY NOT NULL,
    author_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN (
        'wawasan', 'catatan_kajian', 'kabar_studi', 'kiprah_dakwah', 'tanya_jawab', 'lowongan', 'agenda'
    )),
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    tags TEXT NOT NULL DEFAULT '',
    likes_count INTEGER NOT NULL DEFAULT 0,
    comments_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    image_url TEXT NOT NULL DEFAULT '',
    reports_count INTEGER NOT NULL DEFAULT 0
);

INSERT INTO posts_new (
    id, author_id, category, title, content, tags,
    likes_count, comments_count, created_at, updated_at, image_url, reports_count
)
SELECT
    id, author_id, category, title, content, tags,
    likes_count, comments_count, created_at, updated_at, image_url, reports_count
FROM posts;

CREATE TEMP TABLE _bak_post_comments AS SELECT * FROM post_comments;
CREATE TEMP TABLE _bak_post_likes AS SELECT * FROM post_likes;
CREATE TEMP TABLE _bak_post_reports AS SELECT * FROM post_reports;

DROP TABLE post_comments;
DROP TABLE post_likes;
DROP TABLE post_reports;
DROP TABLE posts;

ALTER TABLE posts_new RENAME TO posts;

CREATE INDEX IF NOT EXISTS idx_posts_created ON posts(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_posts_author ON posts(author_id);
CREATE INDEX IF NOT EXISTS idx_posts_category ON posts(category);

CREATE TABLE post_comments (
    id TEXT PRIMARY KEY NOT NULL,
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    author_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_post_comments_post ON post_comments(post_id, created_at);

CREATE TABLE post_likes (
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (post_id, user_id)
);

CREATE TABLE post_reports (
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    reason TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (post_id, user_id)
);

INSERT INTO post_comments SELECT * FROM _bak_post_comments;
INSERT INTO post_likes SELECT * FROM _bak_post_likes;
INSERT INTO post_reports SELECT * FROM _bak_post_reports;

DROP TABLE _bak_post_comments;
DROP TABLE _bak_post_likes;
DROP TABLE _bak_post_reports;
