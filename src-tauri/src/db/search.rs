//! Full-text search over tracks, albums, artists and playlists (FTS5).

use rusqlite::{Connection, params};
use serde::Serialize;

use super::library::{TRACK_COLUMNS, TRACK_JOINS, Track, track_from_row};
use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumHit {
    pub id: i64,
    pub title: String,
    pub artist: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedHit {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub tracks: Vec<Track>,
    pub albums: Vec<AlbumHit>,
    pub artists: Vec<NamedHit>,
    pub playlists: Vec<NamedHit>,
}

/// Turns what the user typed into a safe FTS5 query where every word must
/// match as a prefix: `night bu` becomes `"night"* "bu"*`.
/// Returns `None` when there is nothing to search for.
pub fn fts_query(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\"*"))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

/// Best matches of each kind, most relevant first.
pub fn search(conn: &Connection, input: &str, limit: u32) -> Result<SearchResults> {
    let Some(query) = fts_query(input) else {
        return Ok(SearchResults::default());
    };

    let tracks = {
        let sql = format!(
            "SELECT {TRACK_COLUMNS}
             FROM tracks_fts f
             JOIN tracks t ON t.id = f.rowid
             {TRACK_JOINS}
             WHERE tracks_fts MATCH ?1 AND t.superseded = 0
             ORDER BY f.rank
             LIMIT ?2"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![query, limit], |r| track_from_row(r, 0))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };

    let albums = {
        let mut stmt = conn.prepare(
            "SELECT al.id, al.title, ar.name
             FROM albums_fts f
             JOIN albums al ON al.id = f.rowid
             JOIN artists ar ON ar.id = al.artist_id
             WHERE albums_fts MATCH ?1
             ORDER BY f.rank
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![query, limit], |r| {
            Ok(AlbumHit {
                id: r.get(0)?,
                title: r.get(1)?,
                artist: r.get(2)?,
            })
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };

    let named = |table: &str, source: &str| -> Result<Vec<NamedHit>> {
        let sql = format!(
            "SELECT s.id, s.name
             FROM {table} f
             JOIN {source} s ON s.id = f.rowid
             WHERE {table} MATCH ?1
             ORDER BY f.rank
             LIMIT ?2"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![query, limit], |r| {
            Ok(NamedHit {
                id: r.get(0)?,
                name: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    };

    Ok(SearchResults {
        tracks,
        albums,
        artists: named("artists_fts", "artists")?,
        playlists: named("playlists_fts", "playlists")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::library::{
        add_folder, delete_tracks, prune_orphans, tests::sample, upsert_track,
    };
    use crate::db::{open_in_memory, playlists};

    #[test]
    fn builds_prefix_queries_and_strips_syntax() {
        assert_eq!(fts_query("night bu").as_deref(), Some(r#""night"* "bu"*"#));
        assert_eq!(
            fts_query(r#"  "AND" OR* (x) "#).as_deref(),
            Some(r#""AND"* "OR"* "x"*"#)
        );
        assert_eq!(fts_query("Beyoncé").as_deref(), Some(r#""Beyoncé"*"#));
        assert_eq!(fts_query(" -* ()"), None);
    }

    fn library() -> Connection {
        let mut conn = open_in_memory().unwrap();
        let f = add_folder(&conn, r"D:\Music").unwrap();
        upsert_track(
            &conn,
            &sample(
                f.id,
                "1.flac",
                "Nightline",
                "Night Bus Theory",
                "Lowtide Unit",
            ),
        )
        .unwrap();
        upsert_track(
            &conn,
            &sample(
                f.id,
                "2.flac",
                "Night Shift Hymn",
                "Overpass Hymn",
                "The Drain Choir",
            ),
        )
        .unwrap();
        upsert_track(
            &conn,
            &sample(
                f.id,
                "3.flac",
                "Sodium Lamps",
                "Rooftop Static",
                "Juno Vale",
            ),
        )
        .unwrap();
        upsert_track(
            &conn,
            &sample(f.id, "4.flac", "Café Lights", "Rooftop Static", "Juno Vale"),
        )
        .unwrap();
        upsert_track(
            &conn,
            &sample(f.id, "5.flac", "Ferry", "Harbour", "Night Ferry Club"),
        )
        .unwrap();
        let p = playlists::create(&conn, "Late night drive").unwrap();
        playlists::add_tracks(&mut conn, p.id, &[1], None).unwrap();
        conn
    }

    #[test]
    fn finds_every_kind_by_prefix() {
        let conn = library();
        let r = search(&conn, "nig", 10).unwrap();
        let mut tracks: Vec<_> = r.tracks.iter().map(|t| t.title.as_str()).collect();
        tracks.sort();
        // "Ferry" matches through its artist, "Night Ferry Club".
        assert_eq!(tracks, ["Ferry", "Night Shift Hymn", "Nightline"]);
        let mut albums: Vec<_> = r.albums.iter().map(|a| a.title.as_str()).collect();
        albums.sort();
        // "Harbour" matches through its album artist.
        assert_eq!(albums, ["Harbour", "Night Bus Theory"]);
        assert_eq!(
            r.artists
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>(),
            ["Night Ferry Club"]
        );
        assert_eq!(
            r.playlists
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["Late night drive"]
        );
    }

    #[test]
    fn all_words_must_match_and_accents_are_ignored() {
        let conn = library();
        let r = search(&conn, "juno sod", 10).unwrap();
        assert_eq!(r.tracks.len(), 1);
        assert_eq!(r.tracks[0].title, "Sodium Lamps");
        assert_eq!(
            search(&conn, "cafe", 10).unwrap().tracks[0].title,
            "Café Lights"
        );
        assert_eq!(search(&conn, "zzz", 10).unwrap(), SearchResults::default());
        assert_eq!(search(&conn, "  ", 10).unwrap(), SearchResults::default());
    }

    #[test]
    fn index_follows_deletes_and_renames() {
        let conn = library();
        delete_tracks(&conn, &["5.flac"]).unwrap();
        prune_orphans(&conn).unwrap();
        let r = search(&conn, "ferry", 10).unwrap();
        assert!(r.tracks.is_empty() && r.artists.is_empty() && r.albums.is_empty());

        let p = playlists::list(&conn).unwrap()[0].id;
        playlists::rename(&conn, p, "Gym, loud").unwrap();
        assert!(search(&conn, "late", 10).unwrap().playlists.is_empty());
        assert_eq!(search(&conn, "gym", 10).unwrap().playlists.len(), 1);
    }
}
