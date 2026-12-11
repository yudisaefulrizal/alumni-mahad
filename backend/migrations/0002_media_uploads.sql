-- Tambah dukungan URL foto profil (avatar) dan foto kiriman linimasa
ALTER TABLE users ADD COLUMN avatar_url TEXT NOT NULL DEFAULT '';
ALTER TABLE posts ADD COLUMN image_url TEXT NOT NULL DEFAULT '';
