//! Folders, artists, albums, covers and tracks.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use super::now;
use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: i64,
    pub path: String,
    pub added_at: i64,
}

/// Audio formats Onda plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Flac,
    Mp3,
}

impl Format {
    pub fn as_str(self) -> &'static str {
        match self {
            Format::Flac => "flac",
            Format::Mp3 => "mp3",
        }
    }

    fn parse(value: &str) -> rusqlite::Result<Self> {
        match value {
            "flac" => Ok(Format::Flac),
            "mp3" => Ok(Format::Mp3),
            other => Err(rusqlite::Error::FromSqlConversionFailure(
                0,
                rusqlite::types::Type::Text,
                format!("unknown format {other}").into(),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverSource {
    Embedded,
    File,
}

impl CoverSource {
    fn as_str(self) -> &'static str {
        match self {
            CoverSource::Embedded => "embedded",
            CoverSource::File => "file",
        }
    }
}

/// Everything the scanner knows about one file, ready to store.
#[derive(Debug, Clone, PartialEq)]
pub struct NewTrack {
    pub path: String,
    pub folder_id: i64,
    pub title: String,
    pub artist: String,
    /// Falls back to `artist` when the file has no album artist.
    pub album_artist: Option<String>,
    pub album: String,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub year: Option<i32>,
    pub duration_ms: u64,
    pub format: Format,
    pub sample_rate: Option<u32>,
    pub bit_depth: Option<u8>,
    pub bitrate: Option<u32>,
    pub size: u64,
    pub mtime: i64,
}

/// Size and modification time stored for a path, used to detect changed files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackStamp {
    pub id: i64,
    pub path: String,
    pub size: u64,
    pub mtime: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album_id: i64,
    pub album: String,
    pub album_artist: String,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub year: Option<i32>,
    pub duration_ms: u64,
    pub format: Format,
    pub sample_rate: Option<u32>,
    pub bit_depth: Option<u8>,
    pub bitrate: Option<u32>,
    pub size: u64,
    pub added_at: i64,
    /// Cover of the track's album, named by its content hash.
    pub cover_hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumSummary {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub artist_id: i64,
    pub year: Option<i32>,
    /// FLAC if any track of the album is FLAC.
    pub format: Format,
    pub track_count: u32,
    pub duration_ms: u64,
    pub cover_hash: Option<String>,
    pub added_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlbumSort {
    #[default]
    RecentlyAdded,
    Title,
    Artist,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub albums: u32,
    pub tracks: u32,
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pruned {
    pub albums: usize,
    pub artists: usize,
    pub covers: usize,
}

// --- Folders ---------------------------------------------------------------

/// Adds a watched folder. Adding a path that is already there returns the existing folder.
pub fn add_folder(conn: &Connection, path: &str) -> Result<Folder> {
    if path.trim().is_empty() {
        return Err(Error::Invalid("folder path is empty".into()));
    }
    conn.execute(
        "INSERT INTO folders (path, added_at) VALUES (?1, ?2) ON CONFLICT (path) DO NOTHING",
        params![path, now()],
    )?;
    Ok(conn.query_row(
        "SELECT id, path, added_at FROM folders WHERE path = ?1",
        [path],
        folder_from_row,
    )?)
}

pub fn list_folders(conn: &Connection) -> Result<Vec<Folder>> {
    let mut stmt = conn.prepare("SELECT id, path, added_at FROM folders ORDER BY path")?;
    let rows = stmt.query_map([], folder_from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderSummary {
    pub id: i64,
    pub path: String,
    pub added_at: i64,
    pub albums: u32,
    pub tracks: u32,
}

/// Folders with how many albums and tracks they hold.
pub fn folder_summaries(conn: &Connection) -> Result<Vec<FolderSummary>> {
    let mut stmt = conn.prepare(
        "SELECT f.id, f.path, f.added_at, count(DISTINCT t.album_id), count(t.id)
         FROM folders f
         LEFT JOIN tracks t ON t.folder_id = f.id AND t.superseded = 0
         GROUP BY f.id
         ORDER BY f.path",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(FolderSummary {
            id: r.get(0)?,
            path: r.get(1)?,
            added_at: r.get(2)?,
            albums: r.get(3)?,
            tracks: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Removes a folder and its tracks, then drops albums, artists and covers left without tracks.
pub fn remove_folder(conn: &mut Connection, folder_id: i64) -> Result<()> {
    let tx = conn.transaction()?;
    let removed = tx.execute("DELETE FROM folders WHERE id = ?1", [folder_id])?;
    if removed == 0 {
        return Err(Error::NotFound("folder"));
    }
    prune_orphans(&tx)?;
    tx.commit()?;
    Ok(())
}

fn folder_from_row(row: &Row) -> rusqlite::Result<Folder> {
    Ok(Folder {
        id: row.get(0)?,
        path: row.get(1)?,
        added_at: row.get(2)?,
    })
}

// --- Artists, albums, covers --------------------------------------------------

/// Returns the id of the artist with this name (case-insensitive), creating it if needed.
pub fn upsert_artist(conn: &Connection, name: &str) -> Result<i64> {
    Ok(conn.query_row(
        "INSERT INTO artists (name) VALUES (?1)
         ON CONFLICT (name) DO UPDATE SET name = artists.name
         RETURNING id",
        [name],
        |r| r.get(0),
    )?)
}

/// Returns the id of the album `title` by `artist_id`, creating it if needed.
/// A year is filled in if the album had none.
pub fn upsert_album(
    conn: &Connection,
    artist_id: i64,
    title: &str,
    year: Option<i32>,
) -> Result<i64> {
    Ok(conn.query_row(
        "INSERT INTO albums (title, artist_id, year, added_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (artist_id, title) DO UPDATE SET year = coalesce(albums.year, excluded.year)
         RETURNING id",
        params![title, artist_id, year, now()],
        |r| r.get(0),
    )?)
}

pub fn upsert_cover(
    conn: &Connection,
    hash: &str,
    source: CoverSource,
    width: Option<u32>,
    height: Option<u32>,
) -> Result<i64> {
    Ok(conn.query_row(
        "INSERT INTO covers (hash, source, width, height) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (hash) DO UPDATE SET hash = covers.hash
         RETURNING id",
        params![hash, source.as_str(), width, height],
        |r| r.get(0),
    )?)
}

pub fn set_album_cover(conn: &Connection, album_id: i64, cover_id: Option<i64>) -> Result<()> {
    let n = conn.execute(
        "UPDATE albums SET cover_id = ?2 WHERE id = ?1",
        params![album_id, cover_id],
    )?;
    if n == 0 {
        return Err(Error::NotFound("album"));
    }
    Ok(())
}

// --- Tracks ----------------------------------------------------------------

/// Inserts a track, or updates the one with the same path. Keeps the original `added_at`.
pub fn upsert_track(conn: &Connection, track: &NewTrack) -> Result<i64> {
    let artist_id = upsert_artist(conn, &track.artist)?;
    let album_artist_id = match &track.album_artist {
        Some(name) if !name.eq_ignore_ascii_case(&track.artist) => upsert_artist(conn, name)?,
        _ => artist_id,
    };
    let album_id = upsert_album(conn, album_artist_id, &track.album, track.year)?;

    Ok(conn.query_row(
        "INSERT INTO tracks (path, folder_id, album_id, artist_id, title, track_number, disc_number,
                             year, duration_ms, format, sample_rate, bit_depth, bitrate, size, mtime, added_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
         ON CONFLICT (path) DO UPDATE SET
             folder_id = excluded.folder_id, album_id = excluded.album_id, artist_id = excluded.artist_id,
             title = excluded.title, track_number = excluded.track_number, disc_number = excluded.disc_number,
             year = excluded.year, duration_ms = excluded.duration_ms, format = excluded.format,
             sample_rate = excluded.sample_rate, bit_depth = excluded.bit_depth, bitrate = excluded.bitrate,
             size = excluded.size, mtime = excluded.mtime
         RETURNING id",
        params![
            track.path,
            track.folder_id,
            album_id,
            artist_id,
            track.title,
            track.track_number,
            track.disc_number,
            track.year,
            track.duration_ms as i64,
            track.format.as_str(),
            track.sample_rate,
            track.bit_depth,
            track.bitrate,
            track.size as i64,
            track.mtime,
            now(),
        ],
        |r| r.get(0),
    )?)
}

/// Stored size and mtime of every track in a folder.
pub fn track_stamps(conn: &Connection, folder_id: i64) -> Result<Vec<TrackStamp>> {
    let mut stmt = conn
        .prepare("SELECT id, path, size, mtime FROM tracks WHERE folder_id = ?1 ORDER BY path")?;
    let rows = stmt.query_map([folder_id], |r| {
        Ok(TrackStamp {
            id: r.get(0)?,
            path: r.get(1)?,
            size: r.get::<_, i64>(2)? as u64,
            mtime: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Stamps of a folder's tracks at `path` or anywhere below it.
pub fn track_stamps_under(
    conn: &Connection,
    folder_id: i64,
    path: &str,
) -> Result<Vec<TrackStamp>> {
    let base = path.trim_end_matches(['\\', '/']);
    let prefix = format!("{base}{}", std::path::MAIN_SEPARATOR);
    // substr instead of LIKE, so `%` and `_` in folder names need no escaping.
    let mut stmt = conn.prepare_cached(
        "SELECT id, path, size, mtime FROM tracks
         WHERE folder_id = ?1 AND (path = ?2 OR substr(path, 1, length(?3)) = ?3)
         ORDER BY path",
    )?;
    let rows = stmt.query_map(params![folder_id, base, prefix], |r| {
        Ok(TrackStamp {
            id: r.get(0)?,
            path: r.get(1)?,
            size: r.get::<_, i64>(2)? as u64,
            mtime: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Deletes tracks by path. Returns how many were removed. Call [`prune_orphans`] afterwards.
pub fn delete_tracks(conn: &Connection, paths: &[&str]) -> Result<usize> {
    let mut stmt = conn.prepare_cached("DELETE FROM tracks WHERE path = ?1")?;
    let mut removed = 0;
    for path in paths {
        removed += stmt.execute([path])?;
    }
    Ok(removed)
}

/// Applies the "Prefer FLAC over MP3" setting: when enabled, an MP3 is hidden if
/// its album also has a FLAC of the same track (same disc and track number, or
/// the same title). Returns how many tracks end up hidden.
pub fn apply_prefer_flac(conn: &Connection, enabled: bool) -> Result<usize> {
    conn.execute("UPDATE tracks SET superseded = 0 WHERE superseded <> 0", [])?;
    if !enabled {
        return Ok(0);
    }
    Ok(conn.execute(
        "UPDATE tracks SET superseded = 1
         WHERE format = 'mp3' AND EXISTS (
             SELECT 1 FROM tracks f
             WHERE f.album_id = tracks.album_id AND f.format = 'flac'
               AND ((f.track_number IS NOT NULL AND f.track_number = tracks.track_number
                     AND coalesce(f.disc_number, 1) = coalesce(tracks.disc_number, 1))
                    OR f.title = tracks.title COLLATE NOCASE))",
        [],
    )?)
}

pub fn album_has_cover(conn: &Connection, album_id: i64) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT cover_id IS NOT NULL FROM albums WHERE id = ?1",
        [album_id],
        |r| r.get(0),
    )?)
}

/// Album of a stored track.
pub fn track_album_id(conn: &Connection, track_id: i64) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT album_id FROM tracks WHERE id = ?1",
        [track_id],
        |r| r.get(0),
    )?)
}

/// Hashes of every stored cover (thumbnails to keep in the cache).
pub fn cover_hashes(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT hash FROM covers")?;
    let rows = stmt.query_map([], |r| r.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Removes albums, artists and covers no longer used by any track.
pub fn prune_orphans(conn: &Connection) -> Result<Pruned> {
    let albums = conn.execute(
        "DELETE FROM albums WHERE NOT EXISTS (SELECT 1 FROM tracks WHERE tracks.album_id = albums.id)",
        [],
    )?;
    let artists = conn.execute(
        "DELETE FROM artists
         WHERE NOT EXISTS (SELECT 1 FROM tracks WHERE tracks.artist_id = artists.id)
           AND NOT EXISTS (SELECT 1 FROM albums WHERE albums.artist_id = artists.id)",
        [],
    )?;
    let covers = conn.execute(
        "DELETE FROM covers WHERE NOT EXISTS (SELECT 1 FROM albums WHERE albums.cover_id = covers.id)",
        [],
    )?;
    Ok(Pruned {
        albums,
        artists,
        covers,
    })
}

pub(crate) const TRACK_COLUMNS: &str = "t.id, t.path, t.title, ar.name, t.album_id, al.title, aa.name, t.track_number,
     t.disc_number, t.year, t.duration_ms, t.format, t.sample_rate, t.bit_depth, t.bitrate, t.size, t.added_at, tc.hash";

/// Joins for TRACK_COLUMNS; expects `tracks` aliased as `t`.
pub(crate) const TRACK_JOINS: &str = "JOIN artists ar ON ar.id = t.artist_id
     JOIN albums al ON al.id = t.album_id
     JOIN artists aa ON aa.id = al.artist_id
     LEFT JOIN covers tc ON tc.id = al.cover_id";

pub(crate) fn track_from_row(row: &Row, offset: usize) -> rusqlite::Result<Track> {
    Ok(Track {
        id: row.get(offset)?,
        path: row.get(offset + 1)?,
        title: row.get(offset + 2)?,
        artist: row.get(offset + 3)?,
        album_id: row.get(offset + 4)?,
        album: row.get(offset + 5)?,
        album_artist: row.get(offset + 6)?,
        track_number: row.get(offset + 7)?,
        disc_number: row.get(offset + 8)?,
        year: row.get(offset + 9)?,
        duration_ms: row.get::<_, i64>(offset + 10)? as u64,
        format: Format::parse(&row.get::<_, String>(offset + 11)?)?,
        sample_rate: row.get(offset + 12)?,
        bit_depth: row.get(offset + 13)?,
        bitrate: row.get(offset + 14)?,
        size: row.get::<_, i64>(offset + 15)? as u64,
        added_at: row.get(offset + 16)?,
        cover_hash: row.get(offset + 17)?,
    })
}

pub(crate) fn track_select() -> String {
    format!("SELECT {TRACK_COLUMNS} FROM tracks t {TRACK_JOINS}")
}

pub fn get_track(conn: &Connection, id: i64) -> Result<Track> {
    conn.query_row(&format!("{} WHERE t.id = ?1", track_select()), [id], |r| {
        track_from_row(r, 0)
    })
    .optional()?
    .ok_or(Error::NotFound("track"))
}

/// Tracks by id, in the order given. Ids that no longer exist are left out.
pub fn tracks_by_ids(conn: &Connection, ids: &[i64]) -> Result<Vec<Track>> {
    let mut stmt = conn.prepare_cached(&format!("{} WHERE t.id = ?1", track_select()))?;
    let mut tracks = Vec::with_capacity(ids.len());
    for &id in ids {
        if let Some(track) = stmt.query_row([id], |r| track_from_row(r, 0)).optional()? {
            tracks.push(track);
        }
    }
    Ok(tracks)
}

/// Tracks of an album in disc and track order.
pub fn album_tracks(conn: &Connection, album_id: i64) -> Result<Vec<Track>> {
    let sql = format!(
        "{} WHERE t.album_id = ?1 AND t.superseded = 0
         ORDER BY coalesce(t.disc_number, 1), t.track_number IS NULL, t.track_number, t.title COLLATE NOCASE",
        track_select()
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([album_id], |r| track_from_row(r, 0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

// --- Albums ----------------------------------------------------------------

fn album_order(sort: AlbumSort) -> &'static str {
    match sort {
        AlbumSort::RecentlyAdded => "al.added_at DESC, al.id DESC",
        AlbumSort::Title => "al.title COLLATE NOCASE, ar.name COLLATE NOCASE",
        AlbumSort::Artist => {
            "ar.name COLLATE NOCASE, al.year IS NULL, al.year, al.title COLLATE NOCASE"
        }
        AlbumSort::Year => {
            "al.year IS NULL, al.year DESC, ar.name COLLATE NOCASE, al.title COLLATE NOCASE"
        }
    }
}

/// Albums matching `filter` (an SQL condition on `al`/`ar`, `?1` bound to `param`).
fn query_albums(
    conn: &Connection,
    filter: &str,
    param: Option<i64>,
    sort: AlbumSort,
) -> Result<Vec<AlbumSummary>> {
    let sql = format!(
        "SELECT al.id, al.title, ar.name, al.year,
                max(t.format = 'flac'), count(t.id), sum(t.duration_ms), c.hash, al.added_at, al.artist_id
         FROM albums al
         JOIN artists ar ON ar.id = al.artist_id
         JOIN tracks t ON t.album_id = al.id AND t.superseded = 0
         LEFT JOIN covers c ON c.id = al.cover_id
         WHERE {filter}
         GROUP BY al.id
         ORDER BY {}",
        album_order(sort)
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let map = |r: &Row| {
        Ok(AlbumSummary {
            id: r.get(0)?,
            title: r.get(1)?,
            artist: r.get(2)?,
            year: r.get(3)?,
            format: if r.get::<_, bool>(4)? {
                Format::Flac
            } else {
                Format::Mp3
            },
            track_count: r.get(5)?,
            duration_ms: r.get::<_, i64>(6)? as u64,
            cover_hash: r.get(7)?,
            added_at: r.get(8)?,
            artist_id: r.get(9)?,
        })
    };
    let rows = match param {
        Some(p) => stmt.query_map([p], map)?,
        None => stmt.query_map([], map)?,
    };
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn list_albums(conn: &Connection, sort: AlbumSort) -> Result<Vec<AlbumSummary>> {
    query_albums(conn, "1", None, sort)
}

/// Albums whose album artist is `artist_id`.
pub fn artist_albums(
    conn: &Connection,
    artist_id: i64,
    sort: AlbumSort,
) -> Result<Vec<AlbumSummary>> {
    query_albums(conn, "al.artist_id = ?1", Some(artist_id), sort)
}

pub fn get_album(conn: &Connection, id: i64) -> Result<AlbumSummary> {
    query_albums(conn, "al.id = ?1", Some(id), AlbumSort::Title)?
        .pop()
        .ok_or(Error::NotFound("album"))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistSummary {
    pub id: i64,
    pub name: String,
    pub album_count: u32,
    pub track_count: u32,
    /// Cover of the artist's newest album that has one.
    pub cover_hash: Option<String>,
}

/// Album artists, by name.
pub fn list_artists(conn: &Connection) -> Result<Vec<ArtistSummary>> {
    let mut stmt = conn.prepare_cached(
        "SELECT ar.id, ar.name, count(DISTINCT al.id), count(t.id),
                (SELECT c.hash FROM albums a2 JOIN covers c ON c.id = a2.cover_id
                 WHERE a2.artist_id = ar.id
                 ORDER BY a2.year IS NULL, a2.year DESC, a2.id DESC LIMIT 1)
         FROM artists ar
         JOIN albums al ON al.artist_id = ar.id
         JOIN tracks t ON t.album_id = al.id AND t.superseded = 0
         GROUP BY ar.id
         ORDER BY ar.name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ArtistSummary {
            id: r.get(0)?,
            name: r.get(1)?,
            album_count: r.get(2)?,
            track_count: r.get(3)?,
            cover_hash: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Every visible track, ordered like the albums for the same sort.
pub fn list_tracks(conn: &Connection, sort: AlbumSort) -> Result<Vec<Track>> {
    let in_album = "coalesce(t.disc_number, 1), t.track_number IS NULL, t.track_number";
    let order = match sort {
        AlbumSort::RecentlyAdded => format!("t.added_at DESC, al.id DESC, {in_album}"),
        AlbumSort::Title => "t.title COLLATE NOCASE, ar.name COLLATE NOCASE".to_string(),
        AlbumSort::Artist => format!(
            "aa.name COLLATE NOCASE, al.year IS NULL, al.year, al.title COLLATE NOCASE, {in_album}"
        ),
        AlbumSort::Year => format!(
            "t.year IS NULL, t.year DESC, aa.name COLLATE NOCASE, al.title COLLATE NOCASE, {in_album}"
        ),
    };
    let sql = format!("{} WHERE t.superseded = 0 ORDER BY {order}", track_select());
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |r| track_from_row(r, 0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Albums in a folder that have no cover yet, each with the path of one of its
/// tracks, optionally only those with tracks at or below `under`.
pub fn albums_missing_cover(
    conn: &Connection,
    folder_id: i64,
    under: Option<&str>,
) -> Result<Vec<(i64, String)>> {
    let base = under.map(|p| p.trim_end_matches(['\\', '/']).to_string());
    let prefix = base
        .as_ref()
        .map(|b| format!("{b}{}", std::path::MAIN_SEPARATOR));
    let mut stmt = conn.prepare_cached(
        "SELECT al.id, min(t.path) FROM albums al
         JOIN tracks t ON t.album_id = al.id
         WHERE al.cover_id IS NULL AND t.folder_id = ?1
           AND (?2 IS NULL OR t.path = ?2 OR substr(t.path, 1, length(?3)) = ?3)
         GROUP BY al.id",
    )?;
    let rows = stmt.query_map(params![folder_id, base, prefix], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn library_stats(conn: &Connection) -> Result<LibraryStats> {
    Ok(conn.query_row(
        "SELECT count(DISTINCT album_id), count(*), coalesce(sum(size), 0) FROM tracks WHERE superseded = 0",
        [],
        |r| {
            Ok(LibraryStats {
                albums: r.get(0)?,
                tracks: r.get(1)?,
                bytes: r.get::<_, i64>(2)? as u64,
            })
        },
    )?)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::db::open_in_memory;

    pub fn sample(folder_id: i64, path: &str, title: &str, album: &str, artist: &str) -> NewTrack {
        NewTrack {
            path: path.into(),
            folder_id,
            title: title.into(),
            artist: artist.into(),
            album_artist: None,
            album: album.into(),
            track_number: Some(1),
            disc_number: Some(1),
            year: Some(2022),
            duration_ms: 200_000,
            format: Format::Flac,
            sample_rate: Some(44_100),
            bit_depth: Some(16),
            bitrate: Some(900),
            size: 25_000_000,
            mtime: 1_700_000_000,
        }
    }

    #[test]
    fn track_stamps_under_matches_whole_path_components() {
        let conn = open_in_memory().unwrap();
        let f = add_folder(&conn, r"D:\Music").unwrap();
        for path in [
            r"D:\Music\A\01.flac",
            r"D:\Music\A\B\02.flac",
            r"D:\Music\A 2\03.flac",
            r"D:\Music\100%_A\04.flac",
        ] {
            upsert_track(&conn, &sample(f.id, path, "T", "Album", "Artist")).unwrap();
        }
        let paths = |p: &str| -> Vec<String> {
            track_stamps_under(&conn, f.id, p)
                .unwrap()
                .into_iter()
                .map(|s| s.path)
                .collect()
        };
        assert_eq!(
            paths(r"D:\Music\A"),
            [r"D:\Music\A\01.flac", r"D:\Music\A\B\02.flac"]
        );
        assert_eq!(paths(r"D:\Music\A\"), paths(r"D:\Music\A"));
        assert_eq!(paths(r"D:\Music\A\01.flac"), [r"D:\Music\A\01.flac"]);
        assert_eq!(paths(r"D:\Music\100%_A"), [r"D:\Music\100%_A\04.flac"]);
        assert!(paths(r"D:\Music\A\01").is_empty());
        assert!(
            track_stamps_under(&conn, f.id + 1, r"D:\Music\A")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn add_folder_is_idempotent_and_rejects_empty() {
        let conn = open_in_memory().unwrap();
        let a = add_folder(&conn, r"D:\Music\Bandcamp").unwrap();
        let b = add_folder(&conn, r"D:\Music\Bandcamp").unwrap();
        assert_eq!(a, b);
        add_folder(&conn, r"D:\Music\CD rips").unwrap();
        assert_eq!(list_folders(&conn).unwrap().len(), 2);
        assert!(add_folder(&conn, "  ").is_err());
    }

    #[test]
    fn artists_and_albums_are_shared_case_insensitively() {
        let conn = open_in_memory().unwrap();
        let a = upsert_artist(&conn, "The Drain Choir").unwrap();
        let b = upsert_artist(&conn, "the drain choir").unwrap();
        assert_eq!(a, b);
        let x = upsert_album(&conn, a, "Overpass Hymn", None).unwrap();
        let y = upsert_album(&conn, a, "OVERPASS HYMN", Some(2022)).unwrap();
        assert_eq!(x, y);
        let year: Option<i32> = conn
            .query_row("SELECT year FROM albums WHERE id = ?1", [x], |r| r.get(0))
            .unwrap();
        assert_eq!(year, Some(2022));
    }

    #[test]
    fn upsert_track_updates_by_path_and_keeps_added_at() {
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        let mut t = sample(
            folder.id,
            r"D:\Music\a.flac",
            "Signal Fires",
            "Overpass Hymn",
            "The Drain Choir",
        );
        let id = upsert_track(&conn, &t).unwrap();
        conn.execute("UPDATE tracks SET added_at = 42 WHERE id = ?1", [id])
            .unwrap();

        t.title = "Signal Fires (Live)".into();
        t.size = 1;
        t.mtime = 1_800_000_000;
        assert_eq!(upsert_track(&conn, &t).unwrap(), id);

        let stored = get_track(&conn, id).unwrap();
        assert_eq!(stored.title, "Signal Fires (Live)");
        assert_eq!(stored.size, 1);
        assert_eq!(stored.added_at, 42);
        let stamps = track_stamps(&conn, folder.id).unwrap();
        assert_eq!(
            stamps,
            vec![TrackStamp {
                id,
                path: t.path.clone(),
                size: 1,
                mtime: 1_800_000_000
            }]
        );
    }

    #[test]
    fn album_artist_groups_compilation_tracks() {
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        let mut a = sample(folder.id, r"D:\Music\1.flac", "One", "Mixtape", "Juno Vale");
        a.album_artist = Some("Various Artists".into());
        let mut b = sample(
            folder.id,
            r"D:\Music\2.flac",
            "Two",
            "Mixtape",
            "Pila Okafor",
        );
        b.album_artist = Some("Various Artists".into());
        b.track_number = Some(2);
        let ia = upsert_track(&conn, &a).unwrap();
        let ib = upsert_track(&conn, &b).unwrap();

        let ta = get_track(&conn, ia).unwrap();
        let tb = get_track(&conn, ib).unwrap();
        assert_eq!(ta.album_id, tb.album_id);
        assert_eq!(ta.album_artist, "Various Artists");
        assert_eq!(tb.artist, "Pila Okafor");
        let titles: Vec<_> = album_tracks(&conn, ta.album_id)
            .unwrap()
            .into_iter()
            .map(|t| t.title)
            .collect();
        assert_eq!(titles, ["One", "Two"]);
    }

    #[test]
    fn album_tracks_follow_disc_then_track_order() {
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        for (path, title, disc, n) in [
            ("d2t1.flac", "C", Some(2), Some(1)),
            ("d1t2.flac", "B", Some(1), Some(2)),
            ("nonum.flac", "D", Some(2), None),
            ("d1t1.flac", "A", None, Some(1)),
        ] {
            let mut t = sample(folder.id, path, title, "Album", "Artist");
            t.disc_number = disc;
            t.track_number = n;
            upsert_track(&conn, &t).unwrap();
        }
        let album_id = list_albums(&conn, AlbumSort::Title).unwrap()[0].id;
        let titles: Vec<_> = album_tracks(&conn, album_id)
            .unwrap()
            .into_iter()
            .map(|t| t.title)
            .collect();
        assert_eq!(titles, ["A", "B", "C", "D"]);
    }

    #[test]
    fn artists_tracks_and_single_albums() {
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        let mut a1 = sample(folder.id, r"D:\Music\A\1.flac", "Second", "Apple", "Ava");
        a1.track_number = Some(2);
        let mut a2 = sample(folder.id, r"D:\Music\A\2.flac", "First", "Apple", "Ava");
        a2.track_number = Some(1);
        let mut b = sample(folder.id, r"D:\Music\B\1.flac", "Only", "Berry", "Ava");
        b.year = Some(2025);
        let c = sample(folder.id, r"D:\Music\C\1.flac", "Solo", "Cherry", "Cardo");
        for t in [&a1, &a2, &b, &c] {
            upsert_track(&conn, t).unwrap();
        }
        let cover = upsert_cover(&conn, "h1", CoverSource::File, None, None).unwrap();
        let berry = list_albums(&conn, AlbumSort::Title).unwrap()[1].id;
        set_album_cover(&conn, berry, Some(cover)).unwrap();

        let artists = list_artists(&conn).unwrap();
        assert_eq!(artists.len(), 2);
        assert_eq!(
            (
                artists[0].name.as_str(),
                artists[0].album_count,
                artists[0].track_count
            ),
            ("Ava", 2, 3)
        );
        assert_eq!(artists[0].cover_hash.as_deref(), Some("h1"));
        assert_eq!(artists[1].cover_hash, None);

        let ava = artist_albums(&conn, artists[0].id, AlbumSort::Title).unwrap();
        assert_eq!(
            ava.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(),
            ["Apple", "Berry"]
        );
        assert_eq!(
            get_album(&conn, berry).unwrap().cover_hash.as_deref(),
            Some("h1")
        );
        assert!(matches!(get_album(&conn, 9999), Err(Error::NotFound(_))));

        // By artist: albums by year, tracks in album order.
        let tracks = list_tracks(&conn, AlbumSort::Artist).unwrap();
        let titles: Vec<_> = tracks.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["First", "Second", "Only", "Solo"]);
        assert_eq!(tracks[2].cover_hash.as_deref(), Some("h1"));
        let by_title: Vec<_> = list_tracks(&conn, AlbumSort::Title)
            .unwrap()
            .into_iter()
            .map(|t| t.title)
            .collect();
        assert_eq!(by_title, ["First", "Only", "Second", "Solo"]);

        // By id: the caller's order, missing ids dropped.
        let ids = [tracks[3].id, 9999, tracks[0].id];
        let picked: Vec<_> = tracks_by_ids(&conn, &ids)
            .unwrap()
            .into_iter()
            .map(|t| t.title)
            .collect();
        assert_eq!(picked, ["Solo", "First"]);

        // Coverless albums, optionally under a path.
        let missing = albums_missing_cover(&conn, folder.id, None).unwrap();
        assert_eq!(missing.len(), 2);
        let under_c = albums_missing_cover(&conn, folder.id, Some(r"D:\Music\C")).unwrap();
        assert_eq!(under_c.len(), 1);
        assert_eq!(under_c[0].1, r"D:\Music\C\1.flac");
        assert!(
            albums_missing_cover(&conn, folder.id, Some(r"D:\Music\B"))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn list_albums_summarises_and_sorts() {
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        let mut old = sample(folder.id, "a.mp3", "x", "Zebra", "Ava Mireles");
        old.format = Format::Mp3;
        old.year = Some(2019);
        upsert_track(&conn, &old).unwrap();
        let mut b1 = sample(folder.id, "b1.flac", "y", "Apple", "Cardo Ruiz");
        b1.year = Some(2024);
        let mut b2 = b1.clone();
        b2.path = "b2.mp3".into();
        b2.format = Format::Mp3;
        upsert_track(&conn, &b1).unwrap();
        upsert_track(&conn, &b2).unwrap();
        conn.execute("UPDATE albums SET added_at = 1 WHERE title = 'Zebra'", [])
            .unwrap();

        let by_title = list_albums(&conn, AlbumSort::Title).unwrap();
        assert_eq!(
            by_title
                .iter()
                .map(|a| a.title.as_str())
                .collect::<Vec<_>>(),
            ["Apple", "Zebra"]
        );
        assert_eq!(by_title[0].format, Format::Flac);
        assert_eq!(by_title[0].track_count, 2);
        assert_eq!(by_title[0].duration_ms, 400_000);
        assert_eq!(by_title[1].format, Format::Mp3);

        let recent = list_albums(&conn, AlbumSort::RecentlyAdded).unwrap();
        assert_eq!(recent[0].title, "Apple");
        let by_year = list_albums(&conn, AlbumSort::Year).unwrap();
        assert_eq!(by_year[0].year, Some(2024));
        let by_artist = list_albums(&conn, AlbumSort::Artist).unwrap();
        assert_eq!(by_artist[0].artist, "Ava Mireles");

        let stats = library_stats(&conn).unwrap();
        assert_eq!(
            stats,
            LibraryStats {
                albums: 2,
                tracks: 3,
                bytes: 75_000_000
            }
        );
    }

    #[test]
    fn removing_tracks_and_folders_prunes_orphans() {
        let mut conn = open_in_memory().unwrap();
        let music = add_folder(&conn, r"D:\Music").unwrap();
        let rips = add_folder(&conn, r"D:\Rips").unwrap();
        upsert_track(
            &conn,
            &sample(music.id, "m1.flac", "a", "Kept", "Kemi Arroyo"),
        )
        .unwrap();
        upsert_track(&conn, &sample(rips.id, "r1.flac", "b", "Gone", "Juno Vale")).unwrap();
        let removed_track = upsert_track(
            &conn,
            &sample(music.id, "m2.flac", "c", "Single", "Mika Torrens"),
        )
        .unwrap();
        let cover =
            upsert_cover(&conn, "abc", CoverSource::Embedded, Some(600), Some(600)).unwrap();
        let single_album = get_track(&conn, removed_track).unwrap().album_id;
        set_album_cover(&conn, single_album, Some(cover)).unwrap();

        assert_eq!(
            delete_tracks(&conn, &["m2.flac", "missing.flac"]).unwrap(),
            1
        );
        let pruned = prune_orphans(&conn).unwrap();
        assert_eq!(
            pruned,
            Pruned {
                albums: 1,
                artists: 1,
                covers: 1
            }
        );

        remove_folder(&mut conn, rips.id).unwrap();
        let albums = list_albums(&conn, AlbumSort::Title).unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].title, "Kept");
        let artists: i64 = conn
            .query_row("SELECT count(*) FROM artists", [], |r| r.get(0))
            .unwrap();
        assert_eq!(artists, 1);
        assert!(matches!(
            remove_folder(&mut conn, rips.id),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn prefer_flac_hides_matching_mp3s_only() {
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        let track = |path: &str, title: &str, n: Option<u32>, format: Format| {
            let mut t = sample(folder.id, path, title, "Overpass Hymn", "The Drain Choir");
            t.track_number = n;
            t.format = format;
            upsert_track(&conn, &t).unwrap()
        };
        track("flac/01.flac", "Underpass Choir", Some(1), Format::Flac);
        track("flac/02.flac", "Overpass Hymn", Some(2), Format::Flac);
        let by_number = track("mp3/01.mp3", "Underpass Choir (edit)", Some(1), Format::Mp3);
        let by_title = track("mp3/x.mp3", "overpass hymn", None, Format::Mp3);
        let bonus = track("mp3/10.mp3", "Bonus", Some(10), Format::Mp3);
        // Same title on another album is not a duplicate.
        let mut other = sample(
            folder.id,
            "other.mp3",
            "Underpass Choir",
            "Live",
            "The Drain Choir",
        );
        other.format = Format::Mp3;
        let other = upsert_track(&conn, &other).unwrap();

        assert_eq!(apply_prefer_flac(&conn, true).unwrap(), 2);
        let hidden = |id: i64| -> bool {
            conn.query_row("SELECT superseded FROM tracks WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .unwrap()
        };
        assert!(hidden(by_number) && hidden(by_title));
        assert!(!hidden(bonus) && !hidden(other));

        let album = get_track(&conn, bonus).unwrap().album_id;
        assert_eq!(album_tracks(&conn, album).unwrap().len(), 3);
        assert_eq!(library_stats(&conn).unwrap().tracks, 4);
        let summary = list_albums(&conn, AlbumSort::Title).unwrap();
        assert_eq!(
            summary.iter().find(|a| a.id == album).unwrap().track_count,
            3
        );

        assert_eq!(apply_prefer_flac(&conn, false).unwrap(), 0);
        assert_eq!(album_tracks(&conn, album).unwrap().len(), 5);
    }

    #[test]
    fn format_is_constrained() {
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        upsert_track(&conn, &sample(folder.id, "a.flac", "a", "A", "B")).unwrap();
        let bad = conn.execute("UPDATE tracks SET format = 'ogg'", []);
        assert!(bad.is_err());
    }
}
