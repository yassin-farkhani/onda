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

// v3: albums are folders. Each direct subfolder of a library folder is one
// album, and files right in the library folder belong to no album. What the
// tags say is kept apart from edits made in Onda, so edits can be undone and
// never touch the files.
//
// SQLite cannot change a column's constraints in place, so `covers`, `albums`
// and `tracks` are rebuilt with the same ids (playlists and the saved queue
// keep pointing at the same rows). `migrate` turns foreign keys off around
// this, as https://sqlite.org/lang_altertable.html#otheralter describes.
const V3: &str = r#"
DROP TRIGGER tracks_ai;
DROP TRIGGER tracks_ad;
DROP TRIGGER tracks_au;
DROP TRIGGER albums_ai;
DROP TRIGGER albums_ad;
DROP TRIGGER albums_au;

CREATE TABLE covers_v3 (
    id      INTEGER PRIMARY KEY,
    hash    TEXT    NOT NULL UNIQUE,
    source  TEXT    NOT NULL CHECK (source IN ('embedded', 'file', 'custom')),
    width   INTEGER,
    height  INTEGER
);
INSERT INTO covers_v3 (id, hash, source, width, height)
    SELECT id, hash, source, width, height FROM covers;
DROP TABLE covers;
ALTER TABLE covers_v3 RENAME TO covers;

CREATE TABLE albums_v3 (
    id              INTEGER PRIMARY KEY,
    -- The album's folder. NULL only on albums from before v3, which the next scan replaces.
    dir             TEXT    UNIQUE,
    title           TEXT    NOT NULL COLLATE NOCASE,
    artist_id       INTEGER NOT NULL REFERENCES artists (id),
    year            INTEGER,
    -- The cover shown: one picked in Onda, otherwise found_cover_id.
    cover_id        INTEGER REFERENCES covers (id) ON DELETE SET NULL,
    -- The cover found in the tags or the folder.
    found_cover_id  INTEGER REFERENCES covers (id) ON DELETE SET NULL,
    added_at        INTEGER NOT NULL
);
INSERT INTO albums_v3 (id, title, artist_id, year, cover_id, found_cover_id, added_at)
    SELECT id, title, artist_id, year, cover_id, cover_id, added_at FROM albums;
DROP TABLE albums;
ALTER TABLE albums_v3 RENAME TO albums;

CREATE TABLE tracks_v3 (
    id            INTEGER PRIMARY KEY,
    path          TEXT    NOT NULL UNIQUE,
    folder_id     INTEGER NOT NULL REFERENCES folders (id) ON DELETE CASCADE,
    -- NULL for a file right in the library folder ("Unassigned").
    album_id      INTEGER REFERENCES albums (id),
    -- title, artist_id, track_number, disc_number and year are what Onda shows:
    -- the tags with the edits applied.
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
    added_at      INTEGER NOT NULL,
    superseded    INTEGER NOT NULL DEFAULT 0,
    -- What the file's tags say, as JSON.
    tags          TEXT    NOT NULL
);
-- An mtime of 0 makes the next scan read every file again and file it under its folder album.
INSERT INTO tracks_v3 (id, path, folder_id, album_id, artist_id, title, track_number, disc_number,
                       year, duration_ms, format, sample_rate, bit_depth, bitrate, size, mtime,
                       added_at, superseded, tags)
    SELECT t.id, t.path, t.folder_id, t.album_id, t.artist_id, t.title, t.track_number, t.disc_number,
           t.year, t.duration_ms, t.format, t.sample_rate, t.bit_depth, t.bitrate, t.size, 0,
           t.added_at, t.superseded,
           json_object('title', t.title,
                       'artist', (SELECT name FROM artists WHERE id = t.artist_id),
                       'album', (SELECT title FROM albums WHERE id = t.album_id),
                       'trackNumber', t.track_number,
                       'discNumber', t.disc_number,
                       'year', t.year)
    FROM tracks t;
DROP TABLE tracks;
ALTER TABLE tracks_v3 RENAME TO tracks;
CREATE INDEX tracks_album  ON tracks (album_id, disc_number, track_number);
CREATE INDEX tracks_artist ON tracks (artist_id);
CREATE INDEX tracks_folder ON tracks (folder_id);

-- Edits made in Onda, by path, so they outlive the track or album being
-- removed and found again. `fields` is a JSON object of the edited fields only.
CREATE TABLE track_edits (
    path    TEXT PRIMARY KEY,
    fields  TEXT NOT NULL
) WITHOUT ROWID;
CREATE TABLE album_edits (
    dir     TEXT PRIMARY KEY,
    fields  TEXT NOT NULL
) WITHOUT ROWID;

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
-- Album titles now change (edits, a retagged album), so the album column of
-- its tracks' index follows.
CREATE TRIGGER albums_au AFTER UPDATE OF title, artist_id ON albums BEGIN
    DELETE FROM albums_fts WHERE rowid = old.id;
    INSERT INTO albums_fts (rowid, title, artist) VALUES (
        new.id, new.title, (SELECT name FROM artists WHERE id = new.artist_id));
    DELETE FROM tracks_fts WHERE rowid IN (SELECT id FROM tracks WHERE album_id = new.id);
    INSERT INTO tracks_fts (rowid, title, artist, album)
        SELECT t.id, t.title, (SELECT name FROM artists WHERE id = t.artist_id), new.title
        FROM tracks t WHERE t.album_id = new.id;
END;
"#;

/// Migrations in order; index `i` takes the schema from version `i` to `i + 1`.
const MIGRATIONS: &[&str] = &[V1, V2, V3];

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

    if current == VERSION {
        return Ok(());
    }
    // Rebuilding a table means dropping the old one, which with foreign keys on
    // would cascade into every row pointing at it. The setting cannot change
    // inside a transaction, so it is turned off around all of them.
    let enforced: bool = conn.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
    conn.pragma_update(None, "foreign_keys", false)?;
    let result = apply(conn, current);
    conn.pragma_update(None, "foreign_keys", enforced)?;
    result
}

fn apply(conn: &mut Connection, from: i64) -> Result<()> {
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(from as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        let broken: i64 =
            tx.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |row| {
                row.get(0)
            })?;
        if broken > 0 {
            return Err(Error::Invalid(format!(
                "migration to version {} left {broken} broken references",
                index + 1
            )));
        }
        tx.pragma_update(None, "user_version", index as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v3_keeps_ids_playlists_and_tags_and_forces_a_rescan() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        conn.execute_batch(V1).unwrap();
        conn.execute_batch(V2).unwrap();
        conn.pragma_update(None, "user_version", 2).unwrap();
        conn.execute_batch(
            r#"
            INSERT INTO folders (id, path, added_at) VALUES (1, 'D:\Music', 0);
            INSERT INTO artists (id, name) VALUES (5, 'The Drain Choir');
            INSERT INTO covers (id, hash, source) VALUES (3, 'abc', 'file');
            INSERT INTO albums (id, title, artist_id, year, cover_id, added_at)
                VALUES (7, 'Overpass Hymn', 5, 2022, 3, 0);
            INSERT INTO tracks (id, path, folder_id, album_id, artist_id, title, track_number,
                                duration_ms, format, size, mtime, added_at)
                VALUES (42, 'D:\Music\OH\01.flac', 1, 7, 5, 'Signal Fires', 3, 1000, 'flac', 1, 99, 0);
            INSERT INTO playlists (id, name, created_at, updated_at) VALUES (1, 'Mix', 0, 0);
            INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (1, 42, 0);
            "#,
        )
        .unwrap();

        migrate(&mut conn).unwrap();

        let fk: bool = conn
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .unwrap();
        assert!(fk, "foreign keys are on again");
        let (mtime, tags, found): (i64, String, Option<i64>) = conn
            .query_row(
                "SELECT t.mtime, t.tags, al.found_cover_id FROM tracks t
                 JOIN albums al ON al.id = t.album_id WHERE t.id = 42",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!((mtime, found), (0, Some(3)));
        let tags: crate::db::library::TagValues = serde_json::from_str(&tags).unwrap();
        assert_eq!(tags.title, "Signal Fires");
        assert_eq!(tags.artist, "The Drain Choir");
        assert_eq!(tags.album.as_deref(), Some("Overpass Hymn"));
        assert_eq!(tags.track_number, Some(3));
        let entries: i64 = conn
            .query_row(
                "SELECT count(*) FROM playlist_tracks WHERE track_id = 42",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(entries, 1);

        // Triggers are back: a track's search row follows its updates.
        conn.execute(
            "UPDATE tracks SET title = 'Signal Flares' WHERE id = 42",
            [],
        )
        .unwrap();
        let hits: i64 = conn
            .query_row(
                "SELECT count(*) FROM tracks_fts WHERE tracks_fts MATCH 'flares'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(hits, 1);
        // Deleting the track still cascades to playlists.
        conn.execute("DELETE FROM tracks WHERE id = 42", [])
            .unwrap();
        let entries: i64 = conn
            .query_row("SELECT count(*) FROM playlist_tracks", [], |r| r.get(0))
            .unwrap();
        assert_eq!(entries, 0);
    }
}
