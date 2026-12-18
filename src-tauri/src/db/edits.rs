//! Edits made in Onda to track and album details.
//!
//! They live in the database next to what the tags say, keyed by path, and are
//! applied on top of the tags when a track or album is stored. The music files
//! are never written, and an edit is undone by setting the field back to the
//! tag's value.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Deserializer, Serialize};

use super::library::{self, CoverSource, TagValues};
use crate::error::{Error, Result};

/// Album artist of an album whose tracks name different artists.
pub const VARIOUS_ARTISTS: &str = "Various artists";

/// Reads a field that is present, `null` included, as `Some`, so an absent
/// field (`None`: not edited) differs from one cleared on purpose (`Some(None)`).
fn present<'de, D, T>(d: D) -> std::result::Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

/// Edited fields of one track. `None` leaves a field as the tags say.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackEdit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub track_number: Option<Option<u32>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub disc_number: Option<Option<u32>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub year: Option<Option<i32>>,
}

/// What Onda shows for a track: its tags with the edit applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackDetails {
    pub title: String,
    pub artist: String,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub year: Option<i32>,
}

impl TrackEdit {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Trims text and rejects values Onda cannot show (an empty title, track 0).
    pub fn validated(mut self) -> Result<Self> {
        self.title = required_text(self.title, "title")?;
        self.artist = required_text(self.artist, "artist")?;
        for (n, what) in [
            (self.track_number, "track number"),
            (self.disc_number, "disc number"),
        ] {
            if let Some(Some(n)) = n
                && !(1..=999).contains(&n)
            {
                return Err(Error::Invalid(format!(
                    "the {what} must be between 1 and 999"
                )));
            }
        }
        check_year(self.year)?;
        Ok(self)
    }

    /// This edit with `changes` applied, minus the fields that now match the tags.
    pub fn merged(&self, changes: &TrackEdit, tags: &TagValues) -> TrackEdit {
        let mut e = self.clone();
        overlay(&mut e.title, &changes.title);
        overlay(&mut e.artist, &changes.artist);
        overlay(&mut e.track_number, &changes.track_number);
        overlay(&mut e.disc_number, &changes.disc_number);
        overlay(&mut e.year, &changes.year);
        drop_if(&mut e.title, |v| *v == tags.title);
        drop_if(&mut e.artist, |v| *v == tags.artist);
        drop_if(&mut e.track_number, |v| *v == tags.track_number);
        drop_if(&mut e.disc_number, |v| *v == tags.disc_number);
        drop_if(&mut e.year, |v| *v == tags.year);
        e
    }

    pub fn apply(&self, tags: &TagValues) -> TrackDetails {
        TrackDetails {
            title: self.title.clone().unwrap_or_else(|| tags.title.clone()),
            artist: self.artist.clone().unwrap_or_else(|| tags.artist.clone()),
            track_number: self.track_number.unwrap_or(tags.track_number),
            disc_number: self.disc_number.unwrap_or(tags.disc_number),
            year: self.year.unwrap_or(tags.year),
        }
    }
}

/// Edited fields of one album, plus a cover picked in Onda.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumEdit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub year: Option<Option<i32>>,
    /// Content hash of the picked cover, cached like the others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
}

/// An album's title, artist and year, as derived from its tracks or as shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumDetails {
    pub title: String,
    pub artist: String,
    pub year: Option<i32>,
}

impl AlbumEdit {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn validated(mut self) -> Result<Self> {
        self.title = required_text(self.title, "title")?;
        self.artist = required_text(self.artist, "artist")?;
        check_year(self.year)?;
        Ok(self)
    }

    /// This edit with the title, artist and year of `changes` applied, minus
    /// the fields that now match what the tracks say. The cover is kept.
    pub fn merged(&self, changes: &AlbumEdit, original: &AlbumDetails) -> AlbumEdit {
        let mut e = self.clone();
        overlay(&mut e.title, &changes.title);
        overlay(&mut e.artist, &changes.artist);
        overlay(&mut e.year, &changes.year);
        drop_if(&mut e.title, |v| *v == original.title);
        drop_if(&mut e.artist, |v| *v == original.artist);
        drop_if(&mut e.year, |v| *v == original.year);
        e
    }

    pub fn apply(&self, original: &AlbumDetails) -> AlbumDetails {
        AlbumDetails {
            title: self.title.clone().unwrap_or_else(|| original.title.clone()),
            artist: self
                .artist
                .clone()
                .unwrap_or_else(|| original.artist.clone()),
            year: self.year.unwrap_or(original.year),
        }
    }
}

fn overlay<T: Clone>(field: &mut Option<T>, change: &Option<T>) {
    if let Some(v) = change {
        *field = Some(v.clone());
    }
}

fn drop_if<T>(field: &mut Option<T>, matches: impl FnOnce(&T) -> bool) {
    if field.as_ref().is_some_and(matches) {
        *field = None;
    }
}

fn required_text(value: Option<String>, what: &str) -> Result<Option<String>> {
    match value.map(|v| v.trim().to_string()) {
        Some(v) if v.is_empty() => Err(Error::Invalid(format!("the {what} cannot be empty"))),
        other => Ok(other),
    }
}

fn check_year(year: Option<Option<i32>>) -> Result<()> {
    match year {
        Some(Some(y)) if !(1000..=9999).contains(&y) => {
            Err(Error::Invalid("the year must have four digits".into()))
        }
        _ => Ok(()),
    }
}

// --- Deriving an album from its tracks -------------------------------------------

/// What one track of an album says about the album.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackFacts {
    /// The album tag.
    pub album: Option<String>,
    /// The album artist tag.
    pub album_artist: Option<String>,
    /// The track artist and year as shown (edits applied).
    pub artist: String,
    pub year: Option<i32>,
}

/// An album's details before edits:
/// - title: the album tag when every track has the same one, otherwise the folder name;
/// - artist: the album artist (or, without one, the track artist) when every
///   track agrees, otherwise "Various artists";
/// - year: the most common year among the tracks, the earliest on a tie.
pub fn derive_album(folder_name: &str, tracks: &[TrackFacts]) -> AlbumDetails {
    let title = shared(tracks.iter().map(|t| t.album.as_deref()))
        .unwrap_or_else(|| folder_name.to_string());
    let artist = shared(
        tracks
            .iter()
            .map(|t| Some(t.album_artist.as_deref().unwrap_or(&t.artist))),
    )
    .unwrap_or_else(|| VARIOUS_ARTISTS.to_string());

    let mut counts: BTreeMap<i32, usize> = BTreeMap::new();
    for year in tracks.iter().filter_map(|t| t.year) {
        *counts.entry(year).or_default() += 1;
    }
    // max_by_key keeps the last maximum; iterating years newest first makes that the earliest.
    let year = counts
        .iter()
        .rev()
        .max_by_key(|(_, n)| **n)
        .map(|(y, _)| *y);

    AlbumDetails {
        title,
        artist,
        year,
    }
}

/// The value when every item has one and they are equal ignoring case.
fn shared<'a>(mut values: impl Iterator<Item = Option<&'a str>>) -> Option<String> {
    let first = values.next()??;
    let key = first.to_lowercase();
    for v in values {
        if v?.to_lowercase() != key {
            return None;
        }
    }
    Some(first.to_string())
}

/// The folder's own name, which stands in for a missing or mixed album tag.
pub fn folder_name(dir: &str) -> String {
    Path::new(dir)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| dir.to_string())
}

// --- Storage ---------------------------------------------------------------

fn parse<T: for<'de> Deserialize<'de>>(json: &str, what: &str) -> Result<T> {
    serde_json::from_str(json)
        .map_err(|e| Error::Invalid(format!("stored {what} is not valid: {e}")))
}

fn to_json<T: Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|e| Error::Invalid(e.to_string()))
}

pub fn track_edit(conn: &Connection, path: &str) -> Result<TrackEdit> {
    let json: Option<String> = conn
        .prepare_cached("SELECT fields FROM track_edits WHERE path = ?1")?
        .query_row([path], |r| r.get(0))
        .optional()?;
    json.map_or(Ok(TrackEdit::default()), |j| parse(&j, "track edit"))
}

fn save_track_edit(conn: &Connection, path: &str, edit: &TrackEdit) -> Result<()> {
    if edit.is_empty() {
        conn.execute("DELETE FROM track_edits WHERE path = ?1", [path])?;
    } else {
        conn.execute(
            "INSERT INTO track_edits (path, fields) VALUES (?1, ?2)
             ON CONFLICT (path) DO UPDATE SET fields = excluded.fields",
            params![path, to_json(edit)?],
        )?;
    }
    Ok(())
}

pub fn album_edit(conn: &Connection, dir: &str) -> Result<AlbumEdit> {
    let json: Option<String> = conn
        .prepare_cached("SELECT fields FROM album_edits WHERE dir = ?1")?
        .query_row([dir], |r| r.get(0))
        .optional()?;
    json.map_or(Ok(AlbumEdit::default()), |j| parse(&j, "album edit"))
}

fn save_album_edit(conn: &Connection, dir: &str, edit: &AlbumEdit) -> Result<()> {
    if edit.is_empty() {
        conn.execute("DELETE FROM album_edits WHERE dir = ?1", [dir])?;
    } else {
        conn.execute(
            "INSERT INTO album_edits (dir, fields) VALUES (?1, ?2)
             ON CONFLICT (dir) DO UPDATE SET fields = excluded.fields",
            params![dir, to_json(edit)?],
        )?;
    }
    Ok(())
}

/// Hashes of every cover picked in Onda, including those of albums that are
/// gone for now: their thumbnails stay cached for when the album comes back.
pub fn custom_cover_hashes(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT json_extract(fields, '$.cover') FROM album_edits
         WHERE json_extract(fields, '$.cover') IS NOT NULL",
    )?;
    let rows = stmt.query_map([], |r| r.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

// --- Albums --------------------------------------------------------------------

/// An album's folder and what its tracks say, or `None` for an album that no
/// longer exists or predates folder albums.
fn album_facts(conn: &Connection, album_id: i64) -> Result<Option<(String, Vec<TrackFacts>)>> {
    let dir: Option<Option<String>> = conn
        .query_row("SELECT dir FROM albums WHERE id = ?1", [album_id], |r| {
            r.get(0)
        })
        .optional()?;
    let Some(Some(dir)) = dir else {
        return Ok(None);
    };
    let mut stmt = conn.prepare_cached(
        "SELECT t.tags, ar.name, t.year FROM tracks t
         JOIN artists ar ON ar.id = t.artist_id
         WHERE t.album_id = ?1",
    )?;
    let rows = stmt.query_map([album_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<i32>>(2)?,
        ))
    })?;
    let mut facts = Vec::new();
    for row in rows {
        let (tags, artist, year) = row?;
        let tags: TagValues = parse(&tags, "tags")?;
        facts.push(TrackFacts {
            album: tags.album,
            album_artist: tags.album_artist,
            artist,
            year,
        });
    }
    Ok(Some((dir, facts)))
}

/// Sets an album's title, artist, year and cover from its tracks and its edit.
/// Call it after the album's tracks change.
pub fn resolve_album(conn: &Connection, album_id: i64) -> Result<()> {
    let Some((dir, facts)) = album_facts(conn, album_id)? else {
        return Ok(());
    };
    if facts.is_empty() {
        // Left for prune_orphans.
        return Ok(());
    }
    let edit = album_edit(conn, &dir)?;
    let shown = edit.apply(&derive_album(&folder_name(&dir), &facts));
    let artist_id = library::upsert_artist(conn, &shown.artist)?;
    let custom = edit
        .cover
        .as_deref()
        .map(|hash| library::upsert_cover(conn, hash, CoverSource::Custom, None, None))
        .transpose()?;
    // Only written when something changed: a title change re-indexes every track of the album.
    conn.execute(
        "UPDATE albums SET title = ?2, artist_id = ?3, year = ?4,
                           cover_id = coalesce(?5, found_cover_id)
         WHERE id = ?1
           AND (title IS NOT (?2 COLLATE BINARY) OR artist_id IS NOT ?3 OR year IS NOT ?4
                OR cover_id IS NOT coalesce(?5, found_cover_id))",
        params![album_id, shown.title, artist_id, shown.year, custom],
    )?;
    Ok(())
}

/// What the album editor needs: what the tracks say, the edit, and the cover found on disk.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumEditor {
    pub id: i64,
    pub dir: String,
    pub original: AlbumDetails,
    pub edit: AlbumEdit,
    pub found_cover_hash: Option<String>,
}

pub fn album_editor(conn: &Connection, album_id: i64) -> Result<AlbumEditor> {
    let (dir, facts) = album_facts(conn, album_id)?.ok_or(Error::NotFound("album"))?;
    let found_cover_hash = conn.query_row(
        "SELECT c.hash FROM albums al LEFT JOIN covers c ON c.id = al.found_cover_id
         WHERE al.id = ?1",
        [album_id],
        |r| r.get(0),
    )?;
    Ok(AlbumEditor {
        id: album_id,
        original: derive_album(&folder_name(&dir), &facts),
        edit: album_edit(conn, &dir)?,
        dir,
        found_cover_hash,
    })
}

/// Applies `changes` (title, artist, year) to an album.
pub fn edit_album(conn: &Connection, album_id: i64, changes: &AlbumEdit) -> Result<()> {
    let editor = album_editor(conn, album_id)?;
    let edit = editor.edit.merged(changes, &editor.original);
    save_album_edit(conn, &editor.dir, &edit)?;
    resolve_album(conn, album_id)
}

/// Shows a cover picked in Onda (by its hash), or the one found on disk again with `None`.
pub fn set_custom_cover(conn: &Connection, album_id: i64, hash: Option<String>) -> Result<()> {
    let editor = album_editor(conn, album_id)?;
    let edit = AlbumEdit {
        cover: hash,
        ..editor.edit
    };
    save_album_edit(conn, &editor.dir, &edit)?;
    resolve_album(conn, album_id)
}

// --- Tracks ---------------------------------------------------------------------

/// What the track editor needs: what the tags say and the edit.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackEditor {
    pub id: i64,
    pub path: String,
    pub tags: TagValues,
    pub edit: TrackEdit,
}

pub fn track_editors(conn: &Connection, ids: &[i64]) -> Result<Vec<TrackEditor>> {
    let mut stmt = conn.prepare_cached("SELECT path, tags FROM tracks WHERE id = ?1")?;
    let mut editors = Vec::with_capacity(ids.len());
    for &id in ids {
        let (path, tags): (String, String) = stmt
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?
            .ok_or(Error::NotFound("track"))?;
        editors.push(TrackEditor {
            id,
            tags: parse(&tags, "tags")?,
            edit: track_edit(conn, &path)?,
            path,
        });
    }
    Ok(editors)
}

/// Applies the same `changes` to every track in `ids` (one, or a selection
/// edited together), then updates their albums.
pub fn edit_tracks(conn: &Connection, ids: &[i64], changes: &TrackEdit) -> Result<()> {
    let mut albums = HashSet::new();
    for editor in track_editors(conn, ids)? {
        let edit = editor.edit.merged(changes, &editor.tags);
        save_track_edit(conn, &editor.path, &edit)?;
        if let Some(album_id) = library::refresh_track(conn, editor.id)? {
            albums.insert(album_id);
        }
    }
    for album_id in albums {
        resolve_album(conn, album_id)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags() -> TagValues {
        TagValues {
            title: "Signal Fires".into(),
            artist: "The Drain Choir".into(),
            album: Some("Overpass Hymn".into()),
            album_artist: None,
            track_number: Some(3),
            disc_number: None,
            year: Some(2022),
        }
    }

    fn facts(
        album: Option<&str>,
        album_artist: Option<&str>,
        artist: &str,
        year: Option<i32>,
    ) -> TrackFacts {
        TrackFacts {
            album: album.map(Into::into),
            album_artist: album_artist.map(Into::into),
            artist: artist.into(),
            year,
        }
    }

    #[test]
    fn track_edits_apply_merge_and_undo() {
        let tags = tags();
        let changes = TrackEdit {
            title: Some("Signal Fires (Live)".into()),
            track_number: Some(None),
            year: Some(Some(2022)),
            ..TrackEdit::default()
        };
        let edit = TrackEdit::default().merged(&changes, &tags);
        // The year equals the tag, so it is not stored as an edit.
        assert_eq!(
            edit,
            TrackEdit {
                title: Some("Signal Fires (Live)".into()),
                track_number: Some(None),
                ..TrackEdit::default()
            }
        );
        let shown = edit.apply(&tags);
        assert_eq!(shown.title, "Signal Fires (Live)");
        assert_eq!(shown.artist, "The Drain Choir");
        assert_eq!((shown.track_number, shown.year), (None, Some(2022)));

        // Setting the tag's value again undoes the edit.
        let undo = TrackEdit {
            title: Some("Signal Fires".into()),
            track_number: Some(Some(3)),
            ..TrackEdit::default()
        };
        assert!(edit.merged(&undo, &tags).is_empty());
    }

    #[test]
    fn edits_round_trip_through_json_keeping_cleared_fields() {
        let edit = TrackEdit {
            artist: Some("Juno Vale".into()),
            disc_number: Some(None),
            ..TrackEdit::default()
        };
        let json = serde_json::to_string(&edit).unwrap();
        assert_eq!(json, r#"{"artist":"Juno Vale","discNumber":null}"#);
        assert_eq!(serde_json::from_str::<TrackEdit>(&json).unwrap(), edit);
        assert!(serde_json::from_str::<TrackEdit>("{}").unwrap().is_empty());
    }

    #[test]
    fn validation_trims_and_rejects_bad_values() {
        let ok = TrackEdit {
            title: Some("  Tunnel Radio ".into()),
            track_number: Some(Some(12)),
            year: Some(None),
            ..TrackEdit::default()
        }
        .validated()
        .unwrap();
        assert_eq!(ok.title.as_deref(), Some("Tunnel Radio"));

        let bad = [
            TrackEdit {
                title: Some("   ".into()),
                ..TrackEdit::default()
            },
            TrackEdit {
                track_number: Some(Some(0)),
                ..TrackEdit::default()
            },
            TrackEdit {
                year: Some(Some(99)),
                ..TrackEdit::default()
            },
        ];
        for edit in bad {
            assert!(edit.validated().is_err());
        }
        assert!(
            AlbumEdit {
                artist: Some(String::new()),
                ..AlbumEdit::default()
            }
            .validated()
            .is_err()
        );
    }

    #[test]
    fn album_title_comes_from_shared_tags_or_the_folder() {
        let same = [
            facts(Some("Overpass Hymn"), None, "The Drain Choir", Some(2022)),
            facts(Some("overpass hymn"), None, "The Drain Choir", Some(2022)),
        ];
        let album = derive_album("Drain Choir - Overpass Hymn (2022)", &same);
        assert_eq!(album.title, "Overpass Hymn");
        assert_eq!(album.artist, "The Drain Choir");
        assert_eq!(album.year, Some(2022));

        let mixed = [
            facts(Some("Overpass Hymn"), None, "A", None),
            facts(Some("Overpass Hymn (Deluxe)"), None, "A", None),
        ];
        assert_eq!(derive_album("Folder", &mixed).title, "Folder");
        let untagged = [
            facts(Some("Overpass Hymn"), None, "A", None),
            facts(None, None, "A", None),
        ];
        assert_eq!(derive_album("Folder", &untagged).title, "Folder");
    }

    #[test]
    fn album_artist_and_year_rules() {
        // A shared album artist wins over differing track artists.
        let comp = [
            facts(
                Some("Mixtape"),
                Some("Kemi Arroyo"),
                "Juno Vale",
                Some(2019),
            ),
            facts(
                Some("Mixtape"),
                Some("Kemi Arroyo"),
                "Pila Okafor",
                Some(2021),
            ),
            facts(Some("Mixtape"), None, "Kemi Arroyo", Some(2021)),
        ];
        let album = derive_album("x", &comp);
        assert_eq!(album.artist, "Kemi Arroyo");
        assert_eq!(album.year, Some(2021));

        let various = [
            facts(None, None, "Juno Vale", Some(2019)),
            facts(None, None, "Pila Okafor", Some(2018)),
        ];
        let album = derive_album("x", &various);
        assert_eq!(album.artist, VARIOUS_ARTISTS);
        // A tie goes to the earliest year.
        assert_eq!(album.year, Some(2018));
        assert_eq!(
            derive_album("x", &[facts(None, None, "A", None)]).year,
            None
        );
    }

    #[test]
    fn album_edits_merge_against_the_derived_details() {
        let original = AlbumDetails {
            title: "Overpass Hymn".into(),
            artist: "The Drain Choir".into(),
            year: Some(2022),
        };
        let with_cover = AlbumEdit {
            cover: Some("abc".into()),
            ..AlbumEdit::default()
        };
        let changes = AlbumEdit {
            title: Some("Overpass Hymn (Remaster)".into()),
            artist: Some("The Drain Choir".into()),
            year: Some(Some(2024)),
            cover: None,
        };
        let edit = with_cover.merged(&changes, &original);
        assert_eq!(edit.artist, None);
        assert_eq!(edit.cover.as_deref(), Some("abc"));
        let shown = edit.apply(&original);
        assert_eq!(
            (shown.title.as_str(), shown.year),
            ("Overpass Hymn (Remaster)", Some(2024))
        );
    }

    #[test]
    fn editing_tracks_updates_albums_and_search() {
        use crate::db::library::tests::{put, sample};
        use crate::db::{open_in_memory, search};

        let conn = open_in_memory().unwrap();
        let folder = library::add_folder(&conn, r"D:\Music").unwrap();
        let a = put(
            &conn,
            &sample(
                folder.id,
                r"D:\Music\M\1.flac",
                "One",
                "Mixtape",
                "Juno Vale",
            ),
        )
        .unwrap();
        let mut second = sample(
            folder.id,
            r"D:\Music\M\2.flac",
            "Two",
            "Mixtape",
            "Juno Vale",
        );
        second.tags.track_number = Some(2);
        let b = put(&conn, &second).unwrap();
        let album_id = library::get_track(&conn, a).unwrap().album_id.unwrap();

        // A different artist on one track makes the album "Various artists".
        let changes = TrackEdit {
            artist: Some("Pila Okafor".into()),
            ..TrackEdit::default()
        };
        edit_tracks(&conn, &[b], &changes).unwrap();
        assert_eq!(library::get_track(&conn, b).unwrap().artist, "Pila Okafor");
        assert_eq!(
            library::get_album(&conn, album_id).unwrap().artist,
            VARIOUS_ARTISTS
        );
        let editor = &track_editors(&conn, &[b]).unwrap()[0];
        assert_eq!(editor.tags.artist, "Juno Vale");
        assert_eq!(editor.edit.artist.as_deref(), Some("Pila Okafor"));

        // An album title edit reaches the tracks' search index too.
        edit_album(
            &conn,
            album_id,
            &AlbumEdit {
                title: Some("Night Bus Tapes".into()),
                ..AlbumEdit::default()
            },
        )
        .unwrap();
        let hits = search::search(&conn, "night bus", 10).unwrap();
        assert_eq!(hits.albums.len(), 1);
        assert_eq!(hits.tracks.len(), 2);

        // Setting the tag's value again removes the edit.
        edit_tracks(
            &conn,
            &[b],
            &TrackEdit {
                artist: Some("Juno Vale".into()),
                ..TrackEdit::default()
            },
        )
        .unwrap();
        assert!(track_editors(&conn, &[b]).unwrap()[0].edit.is_empty());
        assert_eq!(
            library::get_album(&conn, album_id).unwrap().artist,
            "Juno Vale"
        );
        assert!(matches!(
            edit_tracks(&conn, &[9999], &changes),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn folder_name_is_the_last_component() {
        assert_eq!(folder_name(r"D:\Music\Overpass Hymn"), "Overpass Hymn");
        assert_eq!(folder_name(r"D:\"), r"D:\");
    }
}
