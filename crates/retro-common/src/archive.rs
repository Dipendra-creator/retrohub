//! In-memory `.zip` / `.7z` handling.
//!
//! Cartridge games are often distributed zipped. RetroHub extracts the first
//! entry with a known ROM extension into memory and hands the bytes to the
//! core. Arcade and DOS cores want the archive itself, which the caller decides
//! through [`ArchiveKind`].

use anyhow::{bail, Context, Result};
use std::io::{Cursor, Read};
use std::path::Path;

/// Largest single entry RetroHub will extract into memory (512 MiB).
const MAX_ENTRY: u64 = 512 * 1024 * 1024;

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
