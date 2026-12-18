//! Playlists and their ordered entries.
//!
//! Entries have their own id, so the same track can appear twice in a playlist.
//! Positions are kept dense (0, 1, 2, …) by every write.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::Serialize;

use super::library::{TRACK_COLUMNS, TRACK_JOINS, Track, track_from_row};
use super::now;
use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub track_count: u32,
    pub duration_ms: u64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    pub entry_id: i64,
    pub position: u32,
    pub track: Track,
}

fn clean_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("playlist name is empty".into()));
    }
    Ok(name)
}

pub fn create(conn: &Connection, name: &str) -> Result<Playlist> {
    let name = clean_name(name)?;
    let t = now();
    conn.execute(
        "INSERT INTO playlists (name, created_at, updated_at) VALUES (?1, ?2, ?2)",
        params![name, t],
    )?;
    get(conn, conn.last_insert_rowid())
}

pub fn get(conn: &Connection, id: i64) -> Result<Playlist> {
    conn.query_row(
        "SELECT p.id, p.name, count(t.id), coalesce(sum(t.duration_ms), 0), p.created_at, p.updated_at
         FROM playlists p
         LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
         LEFT JOIN tracks t ON t.id = pt.track_id
         WHERE p.id = ?1
         GROUP BY p.id",
        [id],
        playlist_from_row,
    )
    .optional()?
    .ok_or(Error::NotFound("playlist"))
}

/// All playlists by name, with track counts for the sidebar.
pub fn list(conn: &Connection) -> Result<Vec<Playlist>> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.name, count(t.id), coalesce(sum(t.duration_ms), 0), p.created_at, p.updated_at
         FROM playlists p
         LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
         LEFT JOIN tracks t ON t.id = pt.track_id
         GROUP BY p.id
         ORDER BY p.name COLLATE NOCASE, p.id",
    )?;
    let rows = stmt.query_map([], playlist_from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn playlist_from_row(r: &rusqlite::Row) -> rusqlite::Result<Playlist> {
    Ok(Playlist {
        id: r.get(0)?,
        name: r.get(1)?,
        track_count: r.get(2)?,
        duration_ms: r.get::<_, i64>(3)? as u64,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
    })
}

pub fn rename(conn: &Connection, id: i64, name: &str) -> Result<()> {
    let name = clean_name(name)?;
    let n = conn.execute(
        "UPDATE playlists SET name = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, name, now()],
    )?;
    if n == 0 {
        return Err(Error::NotFound("playlist"));
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    let n = conn.execute("DELETE FROM playlists WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(Error::NotFound("playlist"));
    }
    Ok(())
}

/// Entries of a playlist in order.
pub fn entries(conn: &Connection, playlist_id: i64) -> Result<Vec<PlaylistEntry>> {
    let sql = format!(
        "SELECT pt.id, pt.position, {TRACK_COLUMNS}
         FROM playlist_tracks pt
         JOIN tracks t ON t.id = pt.track_id
         {TRACK_JOINS}
         WHERE pt.playlist_id = ?1
         ORDER BY pt.position"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([playlist_id], |r| {
        Ok(PlaylistEntry {
            entry_id: r.get(0)?,
            position: r.get(1)?,
            track: track_from_row(r, 2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Cover hashes of the first `limit` distinct albums with a cover, in playlist
/// order: the tiles of the playlist's mosaic.
pub fn cover_hashes(conn: &Connection, playlist_id: i64, limit: usize) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT c.hash
         FROM playlist_tracks pt
         JOIN tracks t ON t.id = pt.track_id
         JOIN albums al ON al.id = t.album_id
         JOIN covers c ON c.id = al.cover_id
         WHERE pt.playlist_id = ?1
         GROUP BY al.id
         ORDER BY min(pt.position)
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![playlist_id, limit as i64], |r| r.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Inserts tracks at `at` (clamped), or appends them when `at` is `None`.
pub fn add_tracks(
    conn: &mut Connection,
    playlist_id: i64,
    track_ids: &[i64],
    at: Option<u32>,
) -> Result<()> {
    let tx = conn.transaction()?;
    let len = entry_count(&tx, playlist_id)?;
    let at = at.map_or(len, |a| a.min(len));
    let shift = track_ids.len() as i64;
    // Move the tail out of the way in two passes, so positions never collide mid-update.
    tx.execute(
        "UPDATE playlist_tracks SET position = -position - 1 - ?3 WHERE playlist_id = ?1 AND position >= ?2",
        params![playlist_id, at, shift],
    )?;
    tx.execute(
        "UPDATE playlist_tracks SET position = -position - 1 WHERE playlist_id = ?1 AND position < 0",
        [playlist_id],
    )?;
    {
        let mut insert = tx.prepare(
            "INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
        )?;
        for (i, track_id) in track_ids.iter().enumerate() {
            insert.execute(params![playlist_id, track_id, at as i64 + i as i64])?;
        }
    }
    touch(&tx, playlist_id)?;
    tx.commit()?;
    Ok(())
}

/// Removes entries (not tracks) and closes the gaps.
pub fn remove_entries(conn: &mut Connection, playlist_id: i64, entry_ids: &[i64]) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut del =
            tx.prepare("DELETE FROM playlist_tracks WHERE playlist_id = ?1 AND id = ?2")?;
        for id in entry_ids {
            del.execute(params![playlist_id, id])?;
        }
    }
    renumber(&tx, playlist_id)?;
    touch(&tx, playlist_id)?;
    tx.commit()?;
    Ok(())
}

/// Moves one entry to `to` (clamped to the end).
pub fn move_entry(conn: &mut Connection, playlist_id: i64, entry_id: i64, to: u32) -> Result<()> {
    let tx = conn.transaction()?;
    let mut ids = ordered_ids(&tx, playlist_id)?;
    let from = ids
        .iter()
        .position(|&id| id == entry_id)
        .ok_or(Error::NotFound("playlist entry"))?;
    let id = ids.remove(from);
    let to = (to as usize).min(ids.len());
    ids.insert(to, id);
    write_order(&tx, &ids)?;
    touch(&tx, playlist_id)?;
    tx.commit()?;
    Ok(())
}

fn entry_count(tx: &Transaction, playlist_id: i64) -> Result<u32> {
    let exists: Option<i64> = tx
        .query_row(
            "SELECT id FROM playlists WHERE id = ?1",
            [playlist_id],
            |r| r.get(0),
        )
        .optional()?;
    if exists.is_none() {
        return Err(Error::NotFound("playlist"));
    }
    Ok(tx.query_row(
        "SELECT count(*) FROM playlist_tracks WHERE playlist_id = ?1",
        [playlist_id],
        |r| r.get(0),
    )?)
}

fn ordered_ids(tx: &Transaction, playlist_id: i64) -> Result<Vec<i64>> {
    let mut stmt =
        tx.prepare("SELECT id FROM playlist_tracks WHERE playlist_id = ?1 ORDER BY position, id")?;
    let ids = stmt.query_map([playlist_id], |r| r.get(0))?;
    Ok(ids.collect::<rusqlite::Result<_>>()?)
}

fn write_order(tx: &Transaction, ids: &[i64]) -> Result<()> {
    let mut stmt = tx.prepare("UPDATE playlist_tracks SET position = ?2 WHERE id = ?1")?;
    for (pos, id) in ids.iter().enumerate() {
        stmt.execute(params![id, pos as i64])?;
    }
    Ok(())
}

fn renumber(tx: &Transaction, playlist_id: i64) -> Result<()> {
    let ids = ordered_ids(tx, playlist_id)?;
    write_order(tx, &ids)
}

fn touch(tx: &Transaction, playlist_id: i64) -> Result<()> {
    tx.execute(
        "UPDATE playlists SET updated_at = ?2 WHERE id = ?1",
        params![playlist_id, now()],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::library::{add_folder, delete_tracks, tests::sample, upsert_track};
    use crate::db::open_in_memory;

    fn setup() -> (Connection, Vec<i64>) {
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        let ids = ["a", "b", "c", "d"]
            .iter()
            .map(|t| {
                upsert_track(
                    &conn,
                    &sample(folder.id, &format!("{t}.flac"), t, "Album", "Artist"),
                )
                .unwrap()
            })
            .collect();
        (conn, ids)
    }

    fn titles(conn: &Connection, playlist_id: i64) -> Vec<String> {
        let entries = entries(conn, playlist_id).unwrap();
        for (i, e) in entries.iter().enumerate() {
            assert_eq!(e.position as usize, i, "positions stay dense");
        }
        entries.into_iter().map(|e| e.track.title).collect()
    }

    #[test]
    fn create_rename_list_delete() {
        let (conn, _) = setup();
        let p = create(&conn, "  Late night drive ").unwrap();
        assert_eq!(p.name, "Late night drive");
        assert_eq!(p.track_count, 0);
        create(&conn, "Focus, no lyrics").unwrap();
        assert!(create(&conn, " ").is_err());

        rename(&conn, p.id, "Bandcamp Fridays").unwrap();
        let names: Vec<_> = list(&conn).unwrap().into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["Bandcamp Fridays", "Focus, no lyrics"]);

        delete(&conn, p.id).unwrap();
        assert_eq!(list(&conn).unwrap().len(), 1);
        assert!(matches!(delete(&conn, p.id), Err(Error::NotFound(_))));
        assert!(matches!(rename(&conn, p.id, "x"), Err(Error::NotFound(_))));
    }

    #[test]
    fn add_appends_and_inserts() {
        let (mut conn, ids) = setup();
        let p = create(&conn, "Mix").unwrap();
        add_tracks(&mut conn, p.id, &[ids[0], ids[1]], None).unwrap();
        add_tracks(&mut conn, p.id, &[ids[2], ids[3]], Some(1)).unwrap();
        assert_eq!(titles(&conn, p.id), ["a", "c", "d", "b"]);
        // Duplicates are allowed; out-of-range positions append.
        add_tracks(&mut conn, p.id, &[ids[0]], Some(99)).unwrap();
        assert_eq!(titles(&conn, p.id), ["a", "c", "d", "b", "a"]);

        let summary = get(&conn, p.id).unwrap();
        assert_eq!(summary.track_count, 5);
        assert_eq!(summary.duration_ms, 1_000_000);
        assert!(matches!(
            add_tracks(&mut conn, 999, &[ids[0]], None),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn move_and_remove_keep_order_dense() {
        let (mut conn, ids) = setup();
        let p = create(&conn, "Mix").unwrap();
        add_tracks(&mut conn, p.id, &ids, None).unwrap();
        let entry = |conn: &Connection, i: usize| entries(conn, p.id).unwrap()[i].entry_id;

        let e = entry(&conn, 0);
        move_entry(&mut conn, p.id, e, 2).unwrap();
        assert_eq!(titles(&conn, p.id), ["b", "c", "a", "d"]);
        let e = entry(&conn, 3);
        move_entry(&mut conn, p.id, e, 0).unwrap();
        assert_eq!(titles(&conn, p.id), ["d", "b", "c", "a"]);
        let e = entry(&conn, 0);
        move_entry(&mut conn, p.id, e, 50).unwrap();
        assert_eq!(titles(&conn, p.id), ["b", "c", "a", "d"]);

        let (e1, e3) = (entry(&conn, 1), entry(&conn, 3));
        remove_entries(&mut conn, p.id, &[e1, e3]).unwrap();
        assert_eq!(titles(&conn, p.id), ["b", "a"]);
        assert!(matches!(
            move_entry(&mut conn, p.id, 12345, 0),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn mosaic_takes_distinct_album_covers_in_order() {
        use crate::db::library::{CoverSource, set_found_cover, track_album_id, upsert_cover};
        let conn = open_in_memory().unwrap();
        let folder = add_folder(&conn, r"D:\Music").unwrap();
        let track = |path: &str, album: &str| {
            upsert_track(&conn, &sample(folder.id, path, path, album, "Artist")).unwrap()
        };
        let (a1, a2, b, c) = (
            track("a1", "A"),
            track("a2", "A"),
            track("b", "B"),
            track("c", "C"),
        );
        for (t, hash) in [(a1, "ha"), (b, "hb")] {
            let cover = upsert_cover(&conn, hash, CoverSource::File, None, None).unwrap();
            set_found_cover(
                &conn,
                track_album_id(&conn, t).unwrap().unwrap(),
                Some(cover),
            )
            .unwrap();
        }
        let mut conn = conn;
        let p = create(&conn, "Mix").unwrap();
        add_tracks(&mut conn, p.id, &[c, b, a1, a2], None).unwrap();
        // C has no cover; A appears twice but counts once.
        assert_eq!(cover_hashes(&conn, p.id, 4).unwrap(), ["hb", "ha"]);
        assert_eq!(cover_hashes(&conn, p.id, 1).unwrap(), ["hb"]);
    }

    #[test]
    fn deleted_tracks_leave_playlists() {
        let (mut conn, ids) = setup();
        let p = create(&conn, "Mix").unwrap();
        add_tracks(&mut conn, p.id, &ids, None).unwrap();
        delete_tracks(&conn, &["b.flac"]).unwrap();
        // The gap stays until the next write renumbers; order is still correct.
        let names: Vec<_> = entries(&conn, p.id)
            .unwrap()
            .into_iter()
            .map(|e| e.track.title)
            .collect();
        assert_eq!(names, ["a", "c", "d"]);
        remove_entries(&mut conn, p.id, &[]).unwrap();
        assert_eq!(titles(&conn, p.id), ["a", "c", "d"]);
    }
}
