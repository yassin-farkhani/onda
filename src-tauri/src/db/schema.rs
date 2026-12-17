//! Schema migrations, tracked with `PRAGMA user_version`.
//!
//! Each entry in [`MIGRATIONS`] moves the schema one version up. Never edit a
//! migration that has shipped; add a new one instead.

use rusqlite::Connection;

use crate::error::{Error, Result};

const V1: &str = r#"
CREATE TABLE folders (
    id        INTEGER PRIMARY KEY,
    path      TEXT    NOT NULL UNIQUE,
    added_at  INTEGER NOT NULL
);

CREATE TABLE artists (
    id    INTEGER PRIMARY KEY,
    name  TEXT NOT NULL UNIQUE COLLATE NOCASE
);

CREATE TABLE covers (
    id      INTEGER PRIMARY KEY,
    -- Content hash of the original image; also names the cached thumbnails.
    hash    TEXT    NOT NULL UNIQUE,
    source  TEXT    NOT NULL CHECK (source IN ('embedded', 'file')),
    width   INTEGER,
    height  INTEGER
);

CREATE TABLE albums (
    id         INTEGER PRIMARY KEY,
    title      TEXT    NOT NULL COLLATE NOCASE,
    artist_id  INTEGER NOT NULL REFERENCES artists (id),
    year       INTEGER,
    cover_id   INTEGER REFERENCES covers (id) ON DELETE SET NULL,
    added_at   INTEGER NOT NULL,
    UNIQUE (artist_id, title)
);

CREATE TABLE tracks (
    id            INTEGER PRIMARY KEY,
    -- A track is identified by its absolute path.
    path          TEXT    NOT NULL UNIQUE,
    folder_id     INTEGER NOT NULL REFERENCES folders (id) ON DELETE CASCADE,
    album_id      INTEGER NOT NULL REFERENCES albums (id),
    artist_id     INTEGER NOT NULL REFERENCES artists (id),
    title         TEXT    NOT NULL,
    track_number  INTEGER,
    disc_number   INTEGER,
    year          INTEGER,
    duration_ms   INTEGER NOT NULL,
    format        TEXT    NOT NULL CHECK (format IN ('flac', 'mp3')),
    sample_rate   INTEGER,
    bit_depth     INTEGER,
    bitrate       INTEGER,
    size          INTEGER NOT NULL,
    mtime         INTEGER NOT NULL,
    added_at      INTEGER NOT NULL
);
CREATE INDEX tracks_album  ON tracks (album_id, disc_number, track_number);
CREATE INDEX tracks_artist ON tracks (artist_id);
CREATE INDEX tracks_folder ON tracks (folder_id);

CREATE TABLE playlists (
    id          INTEGER PRIMARY KEY,
    name        TEXT    NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

CREATE TABLE playlist_tracks (
    id           INTEGER PRIMARY KEY,
    playlist_id  INTEGER NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
    track_id     INTEGER NOT NULL REFERENCES tracks (id) ON DELETE CASCADE,
    position     INTEGER NOT NULL
);
CREATE INDEX playlist_tracks_order ON playlist_tracks (playlist_id, position);
CREATE INDEX playlist_tracks_track ON playlist_tracks (track_id);

CREATE TABLE settings (
    key    TEXT PRIMARY KEY,
    -- JSON-encoded value.
    value  TEXT NOT NULL
) WITHOUT ROWID;

-- Full-text search. Each index uses the rowid of the row it mirrors and is
-- kept in sync by the triggers below.
CREATE VIRTUAL TABLE tracks_fts    USING fts5 (title, artist, album, tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3');
CREATE VIRTUAL TABLE albums_fts    USING fts5 (title, artist, tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3');
CREATE VIRTUAL TABLE artists_fts   USING fts5 (name, tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3');
CREATE VIRTUAL TABLE playlists_fts USING fts5 (name, tokenize = 'unicode61 remove_diacritics 2', prefix = '2 3');

CREATE TRIGGER tracks_ai AFTER INSERT ON tracks BEGIN
    INSERT INTO tracks_fts (rowid, title, artist, album) VALUES (
        new.id, new.title,
        (SELECT name FROM artists WHERE id = new.artist_id),
        (SELECT title FROM albums WHERE id = new.album_id));
END;
CREATE TRIGGER tracks_ad AFTER DELETE ON tracks BEGIN
    DELETE FROM tracks_fts WHERE rowid = old.id;
END;
CREATE TRIGGER tracks_au AFTER UPDATE OF title, artist_id, album_id ON tracks BEGIN
    DELETE FROM tracks_fts WHERE rowid = old.id;
    INSERT INTO tracks_fts (rowid, title, artist, album) VALUES (
        new.id, new.title,
        (SELECT name FROM artists WHERE id = new.artist_id),
        (SELECT title FROM albums WHERE id = new.album_id));
END;

CREATE TRIGGER albums_ai AFTER INSERT ON albums BEGIN
    INSERT INTO albums_fts (rowid, title, artist) VALUES (
        new.id, new.title, (SELECT name FROM artists WHERE id = new.artist_id));
END;
CREATE TRIGGER albums_ad AFTER DELETE ON albums BEGIN
    DELETE FROM albums_fts WHERE rowid = old.id;
END;
CREATE TRIGGER albums_au AFTER UPDATE OF title, artist_id ON albums BEGIN
    DELETE FROM albums_fts WHERE rowid = old.id;
    INSERT INTO albums_fts (rowid, title, artist) VALUES (
        new.id, new.title, (SELECT name FROM artists WHERE id = new.artist_id));
END;

CREATE TRIGGER artists_ai AFTER INSERT ON artists BEGIN
    INSERT INTO artists_fts (rowid, name) VALUES (new.id, new.name);
END;
CREATE TRIGGER artists_ad AFTER DELETE ON artists BEGIN
    DELETE FROM artists_fts WHERE rowid = old.id;
END;

CREATE TRIGGER playlists_ai AFTER INSERT ON playlists BEGIN
    INSERT INTO playlists_fts (rowid, name) VALUES (new.id, new.name);
END;
CREATE TRIGGER playlists_ad AFTER DELETE ON playlists BEGIN
    DELETE FROM playlists_fts WHERE rowid = old.id;
END;
CREATE TRIGGER playlists_au AFTER UPDATE OF name ON playlists BEGIN
    DELETE FROM playlists_fts WHERE rowid = old.id;
    INSERT INTO playlists_fts (rowid, name) VALUES (new.id, new.name);
END;
"#;

// v2: hide an MP3 when the same track exists as FLAC ("Prefer FLAC over MP3").
const V2: &str = r#"
ALTER TABLE tracks ADD COLUMN superseded INTEGER NOT NULL DEFAULT 0;
"#;

/// Migrations in order; index `i` takes the schema from version `i` to `i + 1`.
const MIGRATIONS: &[&str] = &[V1, V2];

/// The schema version this build expects.
pub const VERSION: i64 = MIGRATIONS.len() as i64;

/// Brings the schema up to [`VERSION`], applying each pending migration in its own transaction.
pub fn migrate(conn: &mut Connection) -> Result<()> {
    let current: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if current > VERSION {
        return Err(Error::SchemaTooNew {
            found: current,
            supported: VERSION,
        });
    }

    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", index as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}
