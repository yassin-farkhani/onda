//! Album covers: pick the image, cache square JPEG thumbnails (300 and 600 px).
//!
//! Thumbnails live in the app cache dir and are named after a content hash, so
//! identical covers share one set of files. Originals are never modified.

use std::collections::HashSet;
use std::fs;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;

/// Thumbnail edge lengths in pixels.
pub const SIZES: [u32; 2] = [300, 600];

/// Cover files looked for in an album folder, in order of preference.
const FOLDER_NAMES: [&str; 3] = ["cover", "folder", "front"];
const FOLDER_EXTENSIONS: [&str; 3] = ["jpg", "jpeg", "png"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCover {
    pub hash: String,
    pub width: u32,
    pub height: u32,
}

/// 64-bit FNV-1a. Stable across builds (unlike `DefaultHasher`), so cached
/// file names stay valid. Not for security: it only names cache files.
pub fn content_hash(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}{:08x}", bytes.len() as u32)
}

pub fn thumbnail_path(cache_dir: &Path, hash: &str, size: u32) -> PathBuf {
    cache_dir.join(format!("{hash}-{size}.jpg"))
}

/// `cover.jpg`, `folder.jpg` or `front.jpg` (also .jpeg/.png, any case) in `dir`.
pub fn find_folder_cover(dir: &Path) -> Option<PathBuf> {
    let entries: Vec<PathBuf> = fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    FOLDER_NAMES.iter().find_map(|name| {
        entries
            .iter()
            .find(|p| cover_file_name(p) == Some(name))
            .cloned()
    })
}

/// Whether `path` is named like a folder cover (`cover.jpg`, `Folder.PNG`…).
pub fn is_cover_file(path: &Path) -> bool {
    cover_file_name(path).is_some()
}

fn cover_file_name(path: &Path) -> Option<&'static str> {
    let stem = path.file_stem()?.to_str()?;
    let ext = path.extension()?.to_str()?;
    if !FOLDER_EXTENSIONS
        .iter()
        .any(|x| ext.eq_ignore_ascii_case(x))
    {
        return None;
    }
    FOLDER_NAMES
        .iter()
        .copied()
        .find(|name| stem.eq_ignore_ascii_case(name))
}

/// Decodes `bytes` and writes the thumbnails, unless they are already cached.
pub fn store(bytes: &[u8], cache_dir: &Path) -> Result<StoredCover, String> {
    let hash = content_hash(bytes);
    let img = image::load_from_memory(bytes).map_err(|e| format!("unreadable cover: {e}"))?;
    let (width, height) = (img.width(), img.height());

    fs::create_dir_all(cache_dir).map_err(|e| e.to_string())?;
    for size in SIZES {
        let path = thumbnail_path(cache_dir, &hash, size);
        if path.exists() {
            continue;
        }
        let thumb = img
            .resize_to_fill(size, size, FilterType::CatmullRom)
            .to_rgb8();
        // Write to a temp name first so a crash never leaves a half-written thumbnail.
        let tmp = path.with_extension("tmp");
        let file = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        JpegEncoder::new_with_quality(BufWriter::new(file), 85)
            .encode_image(&thumb)
            .map_err(|e| e.to_string())?;
        fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    }
    Ok(StoredCover {
        hash,
        width,
        height,
    })
}

/// Deletes cached thumbnails whose hash is not in `keep`. Returns how many files were removed.
pub fn clean_cache(cache_dir: &Path, keep: &HashSet<String>) -> usize {
    let Ok(entries) = fs::read_dir(cache_dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let hash = name.split('-').next().unwrap_or("");
        if !keep.contains(hash) && fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::library::tags::fixtures::temp_dir;

    pub fn png_bytes(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, 128])
        });
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn hash_is_stable_and_content_based() {
        assert_eq!(content_hash(b"onda"), content_hash(b"onda"));
        assert_ne!(content_hash(b"onda"), content_hash(b"adno"));
        assert_eq!(content_hash(b""), "cbf29ce48422232500000000");
    }

    #[test]
    fn finds_folder_cover_by_preference() {
        let dir = temp_dir("covers-find");
        assert_eq!(find_folder_cover(&dir), None);
        fs::write(dir.join("Front.JPG"), b"x").unwrap();
        assert_eq!(
            find_folder_cover(&dir).unwrap().file_name().unwrap(),
            "Front.JPG"
        );
        fs::write(dir.join("folder.png"), b"x").unwrap();
        assert_eq!(
            find_folder_cover(&dir).unwrap().file_name().unwrap(),
            "folder.png"
        );
        fs::write(dir.join("cover.jpg"), b"x").unwrap();
        fs::write(dir.join("back.jpg"), b"x").unwrap();
        assert_eq!(
            find_folder_cover(&dir).unwrap().file_name().unwrap(),
            "cover.jpg"
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn stores_square_thumbnails_once_and_cleans_up() {
        let dir = temp_dir("covers-store");
        let bytes = png_bytes(800, 600);
        let stored = store(&bytes, &dir).unwrap();
        assert_eq!((stored.width, stored.height), (800, 600));
        for size in SIZES {
            let thumb = image::open(thumbnail_path(&dir, &stored.hash, size)).unwrap();
            assert_eq!((thumb.width(), thumb.height()), (size, size));
        }
        // Same content again reuses the files.
        assert_eq!(store(&bytes, &dir).unwrap(), stored);
        assert!(store(b"not an image", &dir).is_err());

        let other = store(&png_bytes(50, 50), &dir).unwrap();
        let keep: HashSet<String> = [other.hash.clone()].into();
        assert_eq!(clean_cache(&dir, &keep), 2);
        assert!(thumbnail_path(&dir, &other.hash, 300).exists());
        assert!(!thumbnail_path(&dir, &stored.hash, 300).exists());
        let _ = fs::remove_dir_all(dir);
    }
}
