//! In-memory `.zip` / `.7z` handling.
//!
//! Cartridge games are often distributed zipped. RetroHub extracts the first
//! entry with a known ROM extension into memory and hands the bytes to the
//! core. Arcade and DOS cores want the archive itself, which the caller decides
//! through [`ArchiveKind`].

use anyhow::{bail, Context, Result};
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

/// Largest single entry RetroHub will extract into memory (512 MiB).
pub const MAX_ENTRY: u64 = 512 * 1024 * 1024;

/// Disc index files: they name other files (tracks) that must sit next to them.
pub const DISC_INDEX_EXTS: &[&str] = &["cue", "gdi", "ccd", "m3u", "toc", "mds"];

#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub name: String,
    pub size: u64,
    pub crc32: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    SevenZ,
}

impl ArchiveKind {
    pub fn from_path(path: &Path) -> Option<Self> {
        match crate::ext_lower(path).as_str() {
            "zip" => Some(Self::Zip),
            "7z" => Some(Self::SevenZ),
            _ => None,
        }
    }
}

/// List the entries of an archive (directories excluded).
pub fn list(path: &Path) -> Result<Vec<ArchiveEntry>> {
    match ArchiveKind::from_path(path) {
        Some(ArchiveKind::Zip) => {
            let file = std::fs::File::open(path)?;
            let mut zip = zip::ZipArchive::new(file).context("not a valid zip archive")?;
            let mut out = Vec::with_capacity(zip.len());
            for i in 0..zip.len() {
                let e = zip.by_index_raw(i)?;
                if e.is_dir() {
                    continue;
                }
                out.push(ArchiveEntry { name: e.name().to_string(), size: e.size(), crc32: Some(e.crc32()) });
            }
            Ok(out)
        }
        Some(ArchiveKind::SevenZ) => {
            let mut out = Vec::new();
            let reader = sevenz_rust::SevenZReader::open(path, sevenz_rust::Password::empty())
                .context("not a valid 7z archive")?;
            for entry in &reader.archive().files {
                if entry.is_directory() {
                    continue;
                }
                out.push(ArchiveEntry {
                    name: entry.name().to_string(),
                    size: entry.size(),
                    crc32: entry.has_crc.then_some(entry.crc as u32),
                });
            }
            Ok(out)
        }
        None => bail!("{} is not an archive", path.display()),
    }
}

/// Extract one entry (by exact name) into memory.
pub fn extract(path: &Path, name: &str) -> Result<Vec<u8>> {
    match ArchiveKind::from_path(path) {
        Some(ArchiveKind::Zip) => {
            let file = std::fs::File::open(path)?;
            let mut zip = zip::ZipArchive::new(file)?;
            let mut entry = zip.by_name(name)?;
            if entry.size() > MAX_ENTRY {
                bail!("{name} is too large to extract in memory");
            }
            let mut buf = Vec::with_capacity(entry.size() as usize);
            entry.read_to_end(&mut buf)?;
            Ok(buf)
        }
        Some(ArchiveKind::SevenZ) => {
            let mut reader = sevenz_rust::SevenZReader::open(path, sevenz_rust::Password::empty())?;
            let mut found: Option<Vec<u8>> = None;
            reader.for_each_entries(|entry, rd| {
                if entry.name() == name {
                    if entry.size() > MAX_ENTRY {
                        return Ok(false);
                    }
                    let mut buf = Vec::with_capacity(entry.size() as usize);
                    rd.read_to_end(&mut buf)?;
                    found = Some(buf);
                    return Ok(false);
                }
                // Drain so the solid stream advances.
                std::io::copy(rd, &mut std::io::sink())?;
                Ok(true)
            })?;
            found.with_context(|| format!("{name} not found (or too large) in archive"))
        }
        None => bail!("{} is not an archive", path.display()),
    }
}

/// The first `len` bytes of member `name`, without extracting the rest (to
/// sniff a disc header). In a solid 7z the members stored before it must be
/// decompressed too: give up once more than `max_skip` bytes stand in the way.
pub fn read_head(path: &Path, name: &str, len: usize, max_skip: u64) -> Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(len);
    match ArchiveKind::from_path(path) {
        Some(ArchiveKind::Zip) => {
            let mut zip = zip::ZipArchive::new(std::fs::File::open(path)?).context("not a valid zip archive")?;
            zip.by_name(name)?.take(len as u64).read_to_end(&mut buf)?;
            Ok(buf)
        }
        Some(ArchiveKind::SevenZ) => {
            let mut reader = sevenz_rust::SevenZReader::open(path, sevenz_rust::Password::empty())?;
            let (mut found, mut skipped) = (false, 0u64);
            reader.for_each_entries(|entry, rd| {
                if entry.name() == name {
                    rd.take(len as u64).read_to_end(&mut buf)?;
                    found = true;
                    return Ok(false);
                }
                skipped += entry.size();
                if skipped > max_skip {
                    return Ok(false);
                }
                std::io::copy(rd, &mut std::io::sink())?;
                Ok(true)
            })?;
            if !found {
                bail!("{name} not found near the start of {}", path.display());
            }
            Ok(buf)
        }
        None => bail!("{} is not an archive", path.display()),
    }
}

/// An archive member name as a relative path, or `None` if it would escape the
/// destination folder (`..`, absolute paths, drive letters).
fn safe_relative(name: &str) -> Option<PathBuf> {
    let unified = name.replace('\\', "/");
    let mut out = PathBuf::new();
    for c in Path::new(&unified).components() {
        match c {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

/// Where member `name` lands when the archive is extracted into `dir`.
pub fn extracted_path(dir: &Path, name: &str) -> Option<PathBuf> {
    safe_relative(name).map(|r| dir.join(r))
}

/// Extract every file of an archive into `dir`, keeping its folders. Files are
/// streamed to disk, so there is no size limit. Members whose names would land
/// outside `dir` are skipped.
pub fn extract_all(path: &Path, dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let write = |name: &str, reader: &mut dyn Read| -> std::io::Result<()> {
        let Some(out) = extracted_path(dir, name) else {
            log::warn!("skipping unsafe archive member {name:?}");
            return std::io::copy(reader, &mut std::io::sink()).map(|_| ());
        };
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(&out)?);
        std::io::copy(reader, &mut file)?;
        Ok(())
    };
    match ArchiveKind::from_path(path) {
        Some(ArchiveKind::Zip) => {
            let mut zip = zip::ZipArchive::new(std::fs::File::open(path)?).context("not a valid zip archive")?;
            for i in 0..zip.len() {
                let mut entry = zip.by_index(i)?;
                if entry.is_dir() {
                    continue;
                }
                let name = entry.name().to_string();
                write(&name, &mut entry).with_context(|| format!("could not extract {name}"))?;
            }
            Ok(())
        }
        Some(ArchiveKind::SevenZ) => {
            let mut reader = sevenz_rust::SevenZReader::open(path, sevenz_rust::Password::empty())
                .context("not a valid 7z archive")?;
            reader.for_each_entries(|entry, rd| {
                if !entry.is_directory() {
                    write(entry.name(), rd)?;
                }
                Ok(true)
            })?;
            Ok(())
        }
        None => bail!("{} is not an archive", path.display()),
    }
}

/// Extract a whole archive once into a folder under `cache_root` and return
/// that folder. Later calls reuse it while the archive is unchanged (same path,
/// size and modification time). Only the `keep` most recently used folders are
/// kept, so big disc images don't pile up.
pub fn extract_cached(path: &Path, cache_root: &Path, keep: usize) -> Result<PathBuf> {
    let meta = std::fs::metadata(path)?;
    let mtime =
        meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let key = format!("{}|{}|{}", path.display(), meta.len(), mtime);
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let safe: String = stem.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).take(40).collect();
    let dir = cache_root.join(format!("{safe}-{:08x}", crc32fast::hash(key.as_bytes())));
    let marker = dir.join(".retrohub-complete");
    if !marker.exists() {
        let partial = dir.with_extension("partial");
        let _ = std::fs::remove_dir_all(&partial);
        let _ = std::fs::remove_dir_all(&dir);
        if let Err(e) = extract_all(path, &partial) {
            let _ = std::fs::remove_dir_all(&partial);
            return Err(e);
        }
        std::fs::rename(&partial, &dir)?;
    }
    // The marker's time records the last use.
    std::fs::write(&marker, key)?;
    prune_cache(cache_root, keep);
    Ok(dir)
}

fn prune_cache(cache_root: &Path, keep: usize) {
    let mut dirs: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(cache_root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .map(|p| {
            let used = std::fs::metadata(p.join(".retrohub-complete")).and_then(|m| m.modified());
            (used.unwrap_or(std::time::UNIX_EPOCH), p)
        })
        .collect();
    dirs.sort_by_key(|a| std::cmp::Reverse(a.0));
    for (_, old) in dirs.into_iter().skip(keep) {
        log::info!("removing old extracted archive {}", old.display());
        let _ = std::fs::remove_dir_all(old);
    }
}

/// Pick the entry that looks like a ROM for one of `exts` (largest wins).
pub fn pick_rom_entry<'a>(entries: &'a [ArchiveEntry], exts: &[&str]) -> Option<&'a ArchiveEntry> {
    entries
        .iter()
        .filter(|e| {
            let ext = Path::new(&e.name)
                .extension()
                .and_then(|x| x.to_str())
                .map(|x| x.to_ascii_lowercase())
                .unwrap_or_default();
            exts.contains(&ext.as_str())
        })
        .max_by_key(|e| e.size)
}

/// Read the first `n` bytes of an in-memory blob without panicking.
pub fn head(data: &[u8], n: usize) -> &[u8] {
    &data[..data.len().min(n)]
}

/// Try to open `data` as a zip (used for nested archives).
pub fn is_zip_bytes(data: &[u8]) -> bool {
    data.len() > 4 && &data[..4] == b"PK\x03\x04" && zip::ZipArchive::new(Cursor::new(data)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn unsafe_names_are_rejected() {
        assert_eq!(safe_relative("game/disc.cue"), Some(PathBuf::from("game/disc.cue")));
        assert_eq!(safe_relative("./a/./b.bin"), Some(PathBuf::from("a/b.bin")));
        assert_eq!(safe_relative("a\\b.bin"), Some(PathBuf::from("a/b.bin")));
        assert_eq!(safe_relative("../evil"), None);
        assert_eq!(safe_relative("a/../../evil"), None);
        assert_eq!(safe_relative("/etc/passwd"), None);
        assert_eq!(safe_relative(""), None);
    }

    #[test]
    fn disc_archive_extracts_with_tracks_and_is_cached() {
        let tmp = std::env::temp_dir().join(format!("retrohub-archive-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let zip_path = tmp.join("Game.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
            let opts = zip::write::SimpleFileOptions::default();
            z.start_file("Game/Game.cue", opts).unwrap();
            z.write_all(b"FILE \"Game.bin\" BINARY\n").unwrap();
            z.start_file("Game/Game.bin", opts).unwrap();
            z.write_all(&[7u8; 4096]).unwrap();
            z.start_file("../escape.txt", opts).unwrap();
            z.write_all(b"no").unwrap();
            z.finish().unwrap();
        }
        let cache = tmp.join("cache");
        let dir = extract_cached(&zip_path, &cache, 2).unwrap();
        assert!(dir.join("Game/Game.cue").exists());
        assert_eq!(std::fs::read(dir.join("Game/Game.bin")).unwrap().len(), 4096);
        assert!(!cache.join("escape.txt").exists() && !tmp.join("escape.txt").exists());
        // Second call reuses the same folder.
        std::fs::write(dir.join("Game/marker"), b"x").unwrap();
        assert_eq!(extract_cached(&zip_path, &cache, 2).unwrap(), dir);
        assert!(dir.join("Game/marker").exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
