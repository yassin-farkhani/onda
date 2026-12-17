//! Reads tags and audio properties with lofty. Read only: files are never written.

use std::path::Path;

use lofty::file::{AudioFile, FileType, TaggedFile, TaggedFileExt};
use lofty::picture::{Picture, PictureType};
use lofty::tag::{Accessor, ItemKey, Tag};

use crate::db::library::Format;

pub const UNKNOWN_ARTIST: &str = "Unknown artist";

/// What Onda keeps from one audio file's tags and stream properties.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackTags {
    pub title: String,
    pub artist: String,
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
}

/// Tags plus the embedded front cover, if any.
pub struct ReadFile {
    pub tags: TrackTags,
    pub cover: Option<Vec<u8>>,
}

/// Format Onda plays, from the file extension. Anything else is ignored by the scanner.
pub fn format_from_path(path: &Path) -> Option<Format> {
    let ext = path.extension()?.to_str()?;
    if ext.eq_ignore_ascii_case("flac") {
        Some(Format::Flac)
    } else if ext.eq_ignore_ascii_case("mp3") {
        Some(Format::Mp3)
    } else {
        None
    }
}

/// Reads one file. The error is a short reason shown to the user in the skipped-files list.
pub fn read(path: &Path) -> Result<ReadFile, String> {
    let format = format_from_path(path).ok_or("not a FLAC or MP3 file")?;
    let file = lofty::read_from_path(path).map_err(|e| format!("unreadable tags: {e}"))?;
    let expected = match format {
        Format::Flac => FileType::Flac,
        Format::Mp3 => FileType::Mpeg,
    };
    if file.file_type() != expected {
        return Err(format!(
            "content does not match the .{} extension",
            format.as_str()
        ));
    }
    let tags = map(&file, path, format);
    if tags.duration_ms == 0 {
        return Err("no audio found".into());
    }
    let cover = front_cover(file.tags()).map(|p| p.data().to_vec());
    Ok(ReadFile { tags, cover })
}

/// Maps lofty's view of a file to Onda's, with fallbacks for missing tags:
/// the file name for the title, "Unknown artist", and the folder name for the album.
pub fn map(file: &TaggedFile, path: &Path, format: Format) -> TrackTags {
    let tag = file.primary_tag().or_else(|| file.first_tag());
    let text = |get: fn(&Tag) -> Option<std::borrow::Cow<'_, str>>| {
        tag.and_then(get).and_then(|v| clean(&v))
    };

    let title = text(|t| t.title()).unwrap_or_else(|| {
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    let artist = text(|t| t.artist()).unwrap_or_else(|| UNKNOWN_ARTIST.to_string());
    let album_artist = tag
        .and_then(|t| t.get_string(ItemKey::AlbumArtist))
        .and_then(clean);
    let album = text(|t| t.album()).unwrap_or_else(|| {
        path.parent()
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Unknown album".to_string())
    });
    let year = tag.and_then(|t| {
        t.date()
            .map(|d| i32::from(d.year))
            .or_else(|| t.get_string(ItemKey::Year).and_then(parse_year))
    });

    let props = file.properties();
    TrackTags {
        title,
        artist,
        album_artist,
        album,
        track_number: tag.and_then(|t| t.track()).filter(|&n| n > 0),
        disc_number: tag.and_then(|t| t.disk()).filter(|&n| n > 0),
        year: year.filter(|&y| (1000..=9999).contains(&y)),
        duration_ms: props.duration().as_millis() as u64,
        format,
        sample_rate: props.sample_rate(),
        bit_depth: props.bit_depth(),
        bitrate: props.audio_bitrate(),
    }
}

/// The front cover if tagged as such, otherwise the first picture.
fn front_cover(tags: &[Tag]) -> Option<&Picture> {
    let pictures = || tags.iter().flat_map(|t| t.pictures());
    pictures()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures().next())
}

fn clean(value: &str) -> Option<String> {
    let v = value.trim().trim_matches('\0').trim();
    (!v.is_empty()).then(|| v.to_string())
}

/// Takes the first four digits as the year ("2021-03-04" → 2021).
fn parse_year(value: &str) -> Option<i32> {
    let digits: String = value
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.len() >= 4 {
        digits[..4].parse().ok()
    } else {
        None
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    //! Short silent FLAC and MP3 files generated in the test, so no real audio is needed.

    use std::path::{Path, PathBuf};

    use lofty::config::WriteOptions;
    use lofty::file::TaggedFileExt;
    use lofty::tag::{Accessor, ItemKey, Tag, TagExt, TagType};

    /// A fresh empty directory under the system temp dir.
    pub fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "onda-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// One second of 16-bit/44.1 kHz mono FLAC, metadata only (STREAMINFO).
    pub fn flac_bytes() -> Vec<u8> {
        let mut out = b"fLaC".to_vec();
        // Last-metadata-block flag + type 0 (STREAMINFO), length 34.
        out.extend_from_slice(&[0x80, 0x00, 0x00, 0x22]);
        out.extend_from_slice(&4096u16.to_be_bytes()); // min block size
        out.extend_from_slice(&4096u16.to_be_bytes()); // max block size
        out.extend_from_slice(&[0, 0, 0]); // min frame size (unknown)
        out.extend_from_slice(&[0, 0, 0]); // max frame size (unknown)
        // 20 bits sample rate, 3 bits channels-1, 5 bits bps-1, 36 bits total samples.
        let sample_rate: u64 = 44_100;
        let channels_minus_1: u64 = 0;
        let bps_minus_1: u64 = 15;
        let total_samples: u64 = 44_100;
        let packed =
            (sample_rate << 44) | (channels_minus_1 << 41) | (bps_minus_1 << 36) | total_samples;
        out.extend_from_slice(&packed.to_be_bytes());
        out.extend_from_slice(&[0; 16]); // MD5 of the audio (unset)
        out
    }

    /// About one second of silent MPEG-1 Layer III frames at 128 kbps, 44.1 kHz.
    pub fn mp3_bytes() -> Vec<u8> {
        const FRAME_LEN: usize = 417; // 144 * 128000 / 44100
        let mut out = Vec::with_capacity(FRAME_LEN * 40);
        for _ in 0..40 {
            let mut frame = vec![0u8; FRAME_LEN];
            frame[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0xC4]);
            out.extend_from_slice(&frame);
        }
        out
    }

    #[derive(Default)]
    pub struct Meta<'a> {
        pub title: Option<&'a str>,
        pub artist: Option<&'a str>,
        pub album_artist: Option<&'a str>,
        pub album: Option<&'a str>,
        pub track: Option<u32>,
        pub disc: Option<u32>,
        pub year: Option<&'a str>,
    }

    /// Writes a fixture file and tags it. Only ever used on files the test created.
    pub fn write(path: &Path, meta: &Meta) {
        let is_flac = path.extension().is_some_and(|e| e == "flac");
        std::fs::write(path, if is_flac { flac_bytes() } else { mp3_bytes() }).unwrap();

        let tag_type = if is_flac {
            TagType::VorbisComments
        } else {
            TagType::Id3v2
        };
        let mut tag = Tag::new(tag_type);
        if let Some(v) = meta.title {
            tag.set_title(v.into());
        }
        if let Some(v) = meta.artist {
            tag.set_artist(v.into());
        }
        if let Some(v) = meta.album {
            tag.set_album(v.into());
        }
        if let Some(v) = meta.album_artist {
            tag.insert_text(ItemKey::AlbumArtist, v.into());
        }
        if let Some(v) = meta.track {
            tag.set_track(v);
        }
        if let Some(v) = meta.disc {
            tag.set_disk(v);
        }
        if let Some(v) = meta.year {
            tag.insert_text(ItemKey::RecordingDate, v.into());
        }
        if !tag.is_empty() {
            tag.save_to_path(path, WriteOptions::default()).unwrap();
        }
        // The file must still parse after tagging.
        lofty::read_from_path(path).unwrap().tags();
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{Meta, temp_dir, write};
    use super::*;

    #[test]
    fn maps_flac_vorbis_comments() {
        let dir = temp_dir("tags-flac");
        let path = dir.join("01.flac");
        write(
            &path,
            &Meta {
                title: Some("  Overpass Hymn "),
                artist: Some("The Drain Choir"),
                album_artist: Some("The Drain Choir"),
                album: Some("Overpass Hymn"),
                track: Some(2),
                disc: Some(1),
                year: Some("2022-03-04"),
            },
        );
        let t = read(&path).unwrap().tags;
        assert_eq!(t.title, "Overpass Hymn");
        assert_eq!(t.artist, "The Drain Choir");
        assert_eq!(t.album_artist.as_deref(), Some("The Drain Choir"));
        assert_eq!(t.album, "Overpass Hymn");
        assert_eq!(
            (t.track_number, t.disc_number, t.year),
            (Some(2), Some(1), Some(2022))
        );
        assert_eq!(t.format, Format::Flac);
        assert_eq!((t.sample_rate, t.bit_depth), (Some(44_100), Some(16)));
        assert_eq!(t.duration_ms, 1000);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn maps_mp3_id3v2() {
        let dir = temp_dir("tags-mp3");
        let path = dir.join("track.mp3");
        write(
            &path,
            &Meta {
                title: Some("Tunnel Radio"),
                artist: Some("Neon Orchard"),
                album: Some("Soft Hazard"),
                track: Some(6),
                year: Some("2018"),
                ..Meta::default()
            },
        );
        let t = read(&path).unwrap().tags;
        assert_eq!(
            (t.title.as_str(), t.artist.as_str(), t.album.as_str()),
            ("Tunnel Radio", "Neon Orchard", "Soft Hazard")
        );
        assert_eq!(
            (t.track_number, t.year, t.album_artist),
            (Some(6), Some(2018), None)
        );
        assert_eq!(t.format, Format::Mp3);
        assert_eq!(t.sample_rate, Some(44_100));
        assert!(
            t.duration_ms > 900 && t.duration_ms < 1200,
            "{}",
            t.duration_ms
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn falls_back_to_file_and_folder_names() {
        let dir = temp_dir("tags-empty").join("Night Bus Theory");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("03 Nightline.flac");
        write(&path, &Meta::default());
        let t = read(&path).unwrap().tags;
        assert_eq!(t.title, "03 Nightline");
        assert_eq!(t.artist, UNKNOWN_ARTIST);
        assert_eq!(t.album, "Night Bus Theory");
        assert_eq!((t.track_number, t.year), (None, None));
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn rejects_broken_and_mislabelled_files() {
        let dir = temp_dir("tags-bad");
        let garbage = dir.join("broken.flac");
        std::fs::write(&garbage, b"not audio at all").unwrap();
        assert!(read(&garbage).is_err());

        let fake = dir.join("really-flac.mp3");
        std::fs::write(&fake, super::fixtures::flac_bytes()).unwrap();
        assert!(read(&fake).is_err());

        assert!(read(&dir.join("cover.jpg")).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn year_parsing() {
        assert_eq!(parse_year("2021-03-04"), Some(2021));
        assert_eq!(parse_year(" 1999 "), Some(1999));
        assert_eq!(parse_year("99"), None);
        assert_eq!(parse_year("n/a"), None);
    }
}
