//! Console auto-detection.
//!
//! Order of evidence (strongest first):
//! 1. ROM database hit (CRC32 of the file or archive member)
//! 2. Header magic (iNES, N64 byte orders, GB/GBA logos, `SEGA` headers, ISO 9660
//!    system identifiers, CHD track metadata, ...)
//! 3. Folder name (`roms/psx/...`)
//! 4. File extension

use crate::archive::{self, ArchiveEntry};
use crate::romdb::RomDb;
use crate::system::{systems_for_extension, SystemId, SYSTEMS};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confidence {
    Extension = 1,
    Folder = 2,
    Header = 3,
    Database = 4,
}

#[derive(Debug, Clone)]
pub struct Detection {
    pub system: SystemId,
    pub confidence: Confidence,
    /// Name from the ROM database, when found.
    pub db_title: Option<String>,
    /// For archives holding a cartridge ROM: the member to load.
    pub archive_entry: Option<String>,
    pub crc32: Option<u32>,
}

impl Detection {
    fn new(system: SystemId, confidence: Confidence) -> Self {
        Self { system, confidence, db_title: None, archive_entry: None, crc32: None }
    }
}

/// Cartridge files at or below this size are hashed for the DB lookup.
const HASH_LIMIT: u64 = 64 * 1024 * 1024;

/// Detect the console for `path`. Never panics; returns `None` for files that
/// are not games (or not recognised).
pub fn detect(path: &Path, db: Option<&RomDb>) -> Option<Detection> {
    let ext = crate::ext_lower(path);
    if ext.is_empty() {
        return None;
    }
    let folder = folder_hint(path);

    if ext == "zip" || ext == "7z" {
        return detect_archive(path, folder, db);
    }

    let candidates = systems_for_extension(&ext);
    let generic = matches!(
        ext.as_str(),
        "bin" | "iso" | "chd" | "cue" | "img" | "m3u" | "pbp" | "cso" | "exe" | "rom" | "ccd" | "toc" | "mds" | "elf"
    );
    if candidates.is_empty() && !generic {
        return None;
    }

    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);

    // 1. Database (cartridge-sized files only).
    let mut crc = None;
    if size > 0 && size <= HASH_LIMIT && !is_disc_ext(&ext) {
        if let Ok(data) = std::fs::read(path) {
            let c = crate::hash::crc32(&data);
            crc = Some(c);
            // No-Intro NES/FDS DATs hash the ROM without its 16-byte header.
            let headerless = (data.starts_with(b"NES\x1a") || data.starts_with(b"FDS\x1a")) && data.len() > 16;
            let hit = db.and_then(|db| {
                db.lookup_crc(c)
                    .or_else(|| headerless.then(|| db.lookup_crc(crate::hash::crc32(&data[16..]))).flatten())
            });
            if let Some(hit) = hit {
                let mut d = Detection::new(hit.system, Confidence::Database);
                d.db_title = Some(hit.name.clone());
                d.crc32 = crc;
                return Some(d);
            }
        }
    }

    // 2. Header magic.
    if let Some(sys) = sniff_file(path, &ext, size) {
        // A folder hint may refine a generic disc guess (e.g. CHD defaults).
        let sys = match folder {
            Some(f) if f != sys && is_disc_ext(&ext) && f.def().disc && !header_is_certain(path, &ext) => f,
            _ => sys,
        };
        let mut d = Detection::new(sys, Confidence::Header);
        d.crc32 = crc;
        return Some(d);
    }

    // 3. Folder name.
    if let Some(f) = folder {
        if candidates.contains(&f) || generic {
            let mut d = Detection::new(f, Confidence::Folder);
            d.crc32 = crc;
            return Some(d);
        }
    }

    // 4. Extension.
    let sys = *candidates.first()?;
    let mut d = Detection::new(sys, Confidence::Extension);
    d.crc32 = crc;
    Some(d)
}

fn is_disc_ext(ext: &str) -> bool {
    matches!(
        ext,
        "iso"
            | "cue"
            | "chd"
            | "pbp"
            | "cso"
            | "cdi"
            | "gdi"
            | "img"
            | "ccd"
            | "mds"
            | "m3u"
            | "toc"
            | "rvz"
            | "gcz"
            | "wbfs"
            | "gcm"
            | "ecm"
    )
}

/// Some header results are unambiguous and must not be overridden by folders.
fn header_is_certain(path: &Path, ext: &str) -> bool {
    match ext {
        "cue" | "iso" | "bin" | "img" => read_disc_id(path, ext).is_some(),
        _ => false,
    }
}

/// Walk up to three parent folders looking for a known console name.
pub fn folder_hint(path: &Path) -> Option<SystemId> {
    let mut dir = path.parent();
    for _ in 0..3 {
        let d = dir?;
        if let Some(name) = d.file_name().and_then(|n| n.to_str()) {
            let name = name.to_ascii_lowercase();
            for s in SYSTEMS {
                if s.folder_hints.iter().any(|h| *h == name) || s.slug == name {
                    return Some(s.id);
                }
            }
        }
        dir = d.parent();
    }
    None
}

fn read_at(f: &mut File, offset: u64, len: usize) -> Option<Vec<u8>> {
    f.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = vec![0u8; len];
    let mut read = 0;
    while read < len {
        match f.read(&mut buf[read..]) {
            Ok(0) => break,
            Ok(n) => read += n,
            Err(_) => return None,
        }
    }
    buf.truncate(read);
    Some(buf)
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// Inspect file contents for well-known signatures.
fn sniff_file(path: &Path, ext: &str, size: u64) -> Option<SystemId> {
    let mut f = File::open(path).ok()?;
    let head = read_at(&mut f, 0, 0x10000)?;
    if let Some(sys) = sniff_cartridge(&head, size) {
        // Disc images can contain anything; trust only cartridge-like files.
        if !is_disc_ext(ext) {
            return Some(sys);
        }
    }
    match ext {
        "bin" | "img" | "iso" => {
            if let Some(sys) = read_disc_id(path, ext) {
                return Some(sys);
            }
            if ext == "bin" {
                if head.len() >= 0x104 && &head[0x100..0x104] == b"SEGA" {
                    return Some(SystemId::Genesis);
                }
                if size > 0 && size <= 64 * 1024 {
                    return Some(SystemId::Atari2600);
                }
                return Some(SystemId::Genesis);
            }
            if ext == "iso" {
                return Some(if size > 1_000_000_000 { SystemId::Ps2 } else { SystemId::Psx });
            }
            None
        }
        "cue" => read_disc_id(path, ext).or(Some(SystemId::Psx)),
        "chd" => sniff_chd(&head),
        "pbp" => {
            let data = read_at(&mut f, 0, 0x20_0000)?;
            if contains(&data, b"PSISOIMG") || contains(&data, b"PSTITLEIMG") {
                Some(SystemId::Psx)
            } else {
                Some(SystemId::Psp)
            }
        }
        "cso" => Some(SystemId::Psp),
        "exe" => {
            if head.starts_with(b"PS-X EXE") {
                Some(SystemId::Psx)
            } else if head.starts_with(b"MZ") {
                Some(SystemId::Dos)
            } else {
                None
            }
        }
        "m3u" => {
            let text = std::fs::read_to_string(path).ok()?;
            let first = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'))?;
            let p = path.parent()?.join(first);
            let e = crate::ext_lower(&p);
            if e == "m3u" {
                return None;
            }
            let sz = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            sniff_file(&p, &e, sz).or_else(|| systems_for_extension(&e).first().copied())
        }
        "rom" => Some(SystemId::Msx),
        _ => None,
    }
}

/// Signatures for cartridge dumps.
pub fn sniff_cartridge(head: &[u8], size: u64) -> Option<SystemId> {
    let at = |o: usize, sig: &[u8]| head.len() >= o + sig.len() && &head[o..o + sig.len()] == sig;
    if at(0, b"NES\x1a") {
        return Some(SystemId::Nes);
    }
    if at(0, b"FDS\x1a") || at(1, b"*NINTENDO-HVC*") {
        return Some(SystemId::Nes);
    }
    // N64 in its three byte orders.
    if at(0, &[0x80, 0x37, 0x12, 0x40]) || at(0, &[0x37, 0x80, 0x40, 0x12]) || at(0, &[0x40, 0x12, 0x37, 0x80]) {
        return Some(SystemId::N64);
    }
    // GBA: fixed byte 0x96 at 0xB2 + start of Nintendo logo at 0x04.
    if head.len() > 0xB2 && head[0xB2] == 0x96 && at(4, &[0x24, 0xFF, 0xAE, 0x51]) {
        return Some(SystemId::Gba);
    }
    // GB / GBC: Nintendo logo at 0x104, CGB flag at 0x143.
    if at(0x104, &[0xCE, 0xED, 0x66, 0x66, 0xCC, 0x0D]) {
        let cgb = head.get(0x143).copied().unwrap_or(0);
        return Some(if cgb == 0xC0 || cgb == 0x80 { SystemId::Gbc } else { SystemId::Gb });
    }
    if at(0x100, b"SEGA 32X") {
        return Some(SystemId::Sega32x);
    }
    if at(0x100, b"SEGA") {
        return Some(SystemId::Genesis);
    }
    // Super Magic Drive interleaved Genesis dump.
    if head.len() > 10 && head[8] == 0xAA && head[9] == 0xBB && size % 16384 == 512 {
        return Some(SystemId::Genesis);
    }
    for off in [0x1FF0usize, 0x3FF0, 0x7FF0] {
        if at(off, b"TMR SEGA") {
            return Some(SystemId::Sms);
        }
    }
    if at(0, b"COPYRIGHT BY SNK CORPORATION") || at(0, b" LICENSED BY SNK CORPORATION") {
        return Some(SystemId::Ngp);
    }
    if at(0, b"LYNX") {
        return Some(SystemId::Lynx);
    }
    if at(1, b"ATARI7800") {
        return Some(SystemId::Atari7800);
    }
    if at(0, b"C64 CARTRIDGE") || at(0, b"C64-TAPE-RAW") || at(0, b"C64S tape") {
        return Some(SystemId::C64);
    }
    if at(0, b"PS-X EXE") {
        return Some(SystemId::Psx);
    }
    if at(0x2CC0, b"VBOY") {
        return Some(SystemId::Vb);
    }
    None
}

/// Locate the first data track of a `.cue` sheet.
fn cue_first_track(cue: &Path) -> Option<(PathBuf, bool)> {
    let text = std::fs::read_to_string(cue).ok()?;
    let mut file: Option<PathBuf> = None;
    for line in text.lines() {
        let line = line.trim();
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("FILE") {
            let name = if let (Some(a), Some(b)) = (line.find('"'), line.rfind('"')) {
                if b > a {
                    line[a + 1..b].to_string()
                } else {
                    continue;
                }
            } else {
                line.split_whitespace().nth(1)?.to_string()
            };
            file = Some(cue.parent()?.join(name));
        } else if upper.starts_with("TRACK") {
            let raw = !upper.contains("/2048");
            if !upper.contains("AUDIO") {
                return file.map(|f| (f, raw));
            }
        }
    }
    file.map(|f| (f, true))
}

/// Identify a CD image by its boot sector / ISO 9660 primary volume descriptor.
fn read_disc_id(path: &Path, ext: &str) -> Option<SystemId> {
    let (track, raw_hint) = if ext == "cue" { cue_first_track(path)? } else { (path.to_path_buf(), ext != "iso") };
    let mut f = File::open(&track).ok()?;
    let head = read_at(&mut f, 0, 0x30)?;
    let sync = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00];
    let raw = head.len() >= 12 && head[..12] == sync;
    let _ = raw_hint;

    // Sector 0 user data starts at 0x10 (mode 1 raw), 0x18 (mode 2 raw) or 0.
    let sector0 = read_at(&mut f, 0, 0x100)?;
    let at = |o: usize, sig: &[u8]| sector0.len() >= o + sig.len() && &sector0[o..o + sig.len()] == sig;
    for base in [0usize, 0x10, 0x18] {
        if at(base, b"SEGA SEGASATURN") {
            return Some(SystemId::Saturn);
        }
        if at(base, b"SEGADISCSYSTEM") || at(base, b"SEGABOOTDISC") {
            return Some(SystemId::SegaCd);
        }
        if at(base, b"SEGA SEGAKATANA") {
            return Some(SystemId::Dreamcast);
        }
        // 3DO "Opera" filesystem.
        if sector0.len() > base + 7
            && sector0[base] == 0x01
            && sector0[base + 1..base + 6] == [0x5A; 5]
            && sector0[base + 6] == 0x01
        {
            return Some(SystemId::ThreeDo);
        }
    }

    // ISO 9660 PVD at sector 16.
    let (sector_size, data_off) = if raw { (2352u64, 0x18u64) } else { (2048, 0) };
    let mut pvd = read_at(&mut f, 16 * sector_size + data_off, 0x30)?;
    if raw && !(pvd.len() > 6 && &pvd[1..6] == b"CD001") {
        // Mode 1 raw: user data at 0x10.
        pvd = read_at(&mut f, 16 * sector_size + 0x10, 0x30)?;
    }
    if pvd.len() > 40 && &pvd[1..6] == b"CD001" {
        let system_id = String::from_utf8_lossy(&pvd[8..40]).to_ascii_uppercase();
        if system_id.contains("PSP GAME") {
            return Some(SystemId::Psp);
        }
        if system_id.contains("PLAYSTATION") {
            let size = std::fs::metadata(&track).map(|m| m.len()).unwrap_or(0);
            return Some(if size > 1_000_000_000 { SystemId::Ps2 } else { SystemId::Psx });
        }
        if system_id.contains("SEGA") {
            return Some(SystemId::Saturn);
        }
    }

    // PC Engine CD: signature lives in the second sector of the data track.
    let probe = read_at(&mut f, 0, 2352 * 4)?;
    if contains(&probe, b"PC Engine CD-ROM SYSTEM") {
        return Some(SystemId::Pce);
    }
    if contains(&probe, b"NEO-GEO") {
        return Some(SystemId::NeoGeoCd);
    }
    None
}

/// CHD: inspect the (uncompressed) track metadata tags.
fn sniff_chd(head: &[u8]) -> Option<SystemId> {
    if head.len() < 16 || &head[..8] != b"MComprHD" {
        return None;
    }
    if contains(head, b"CHGD") {
        return Some(SystemId::Dreamcast);
    }
    if contains(head, b"DVD") && !contains(head, b"CHT2") {
        return Some(SystemId::Ps2);
    }
    // Metadata usually lives at the end of the file; the 64 KiB head often
    // includes it for small CHDs only. Default to the most common console.
    if contains(head, b"TYPE:MODE2") {
        return Some(SystemId::Psx);
    }
    if contains(head, b"TYPE:MODE1") {
        return Some(SystemId::Saturn);
    }
    Some(SystemId::Psx)
}

/// Archive handling: cartridge-in-zip, DOS game, Neo Geo or arcade romset.
fn detect_archive(path: &Path, folder: Option<SystemId>, db: Option<&RomDb>) -> Option<Detection> {
    let entries = archive::list(path).ok()?;
    if entries.is_empty() {
        return None;
    }

    // Arcade sets first when the folder says so.
    if matches!(folder, Some(SystemId::Arcade) | Some(SystemId::NeoGeo)) {
        let sys = if looks_neogeo(&entries) { SystemId::NeoGeo } else { folder.unwrap_or(SystemId::Arcade) };
        return Some(Detection::new(sys, Confidence::Folder));
    }
    if matches!(folder, Some(SystemId::Dos)) {
        return Some(Detection::new(SystemId::Dos, Confidence::Folder));
    }

    // Database lookup by member CRC.
    if let Some(db) = db {
        for e in &entries {
            if let Some(hit) = e.crc32.and_then(|c| db.lookup_crc(c)) {
                let mut d = Detection::new(hit.system, Confidence::Database);
                d.db_title = Some(hit.name.clone());
                d.archive_entry = Some(e.name.clone());
                d.crc32 = e.crc32;
                return Some(d);
            }
        }
    }

    // A single cartridge ROM (plus readme/nfo noise).
    let rom_like: Vec<&ArchiveEntry> = entries
        .iter()
        .filter(|e| {
            let ext = crate::ext_lower(Path::new(&e.name));
            !systems_for_extension(&ext).is_empty()
                && !matches!(
                    ext.as_str(),
                    "zip" | "7z" | "exe" | "com" | "bat" | "conf" | "rom" | "bin" | "iso" | "img"
                )
        })
        .collect();
    if rom_like.len() == 1 || (rom_like.len() > 1 && entries.len() <= 4) {
        let e = rom_like.iter().max_by_key(|e| e.size)?;
        let ext = crate::ext_lower(Path::new(&e.name));
        let mut sys = folder
            .filter(|f| f.def().extensions.contains(&ext.as_str()))
            .or_else(|| systems_for_extension(&ext).first().copied())?;
        // Sniff header bytes for GB/GBC & friends.
        if e.size <= HASH_LIMIT {
            if let Ok(data) = archive::extract(path, &e.name) {
                if let Some(s) = sniff_cartridge(archive::head(&data, 0x10000), data.len() as u64) {
                    if s.def().extensions.contains(&ext.as_str()) || matches!((sys, s), (SystemId::Gb, SystemId::Gbc)) {
                        sys = s;
                    }
                }
            }
        }
        let mut d = Detection::new(sys, Confidence::Extension);
        d.archive_entry = Some(e.name.clone());
        d.crc32 = e.crc32;
        return Some(d);
    }

    // Cartridge with a generic .bin inside and a hinting folder.
    if let Some(f) = folder {
        if !f.def().disc && entries.len() <= 3 {
            if let Some(e) = entries.iter().max_by_key(|e| e.size) {
                let mut d = Detection::new(f, Confidence::Folder);
                d.archive_entry = Some(e.name.clone());
                d.crc32 = e.crc32;
                return Some(d);
            }
        }
    }

    // DOS games ship executables.
    if entries.iter().any(|e| {
        let ext = crate::ext_lower(Path::new(&e.name));
        matches!(ext.as_str(), "exe" | "com" | "bat")
    }) {
        return Some(Detection::new(SystemId::Dos, Confidence::Header));
    }

    if looks_neogeo(&entries) {
        return Some(Detection::new(SystemId::NeoGeo, Confidence::Header));
    }
    Some(Detection::new(SystemId::Arcade, Confidence::Extension))
}

/// Neo Geo romsets use distinctive chip names (`xxx-p1.p1`, `xxx-c1.c1`, ...).
fn looks_neogeo(entries: &[ArchiveEntry]) -> bool {
    let mut hits = 0;
    for e in entries {
        let n = e.name.to_ascii_lowercase();
        let ext = crate::ext_lower(Path::new(&n));
        if matches!(ext.as_str(), "p1" | "p2" | "c1" | "c2" | "s1" | "m1" | "v1" | "v2")
            || n.contains("-p1.")
            || n.contains("-c1.")
            || n.contains("-s1.")
            || n.contains("-m1.")
            || n.contains("-v1.")
        {
            hits += 1;
        }
    }
    hits >= 3
}

/// Strip No-Intro style tags: `"Sonic (USA, Europe) [!]"` → `"Sonic"`.
pub fn clean_title(stem: &str) -> String {
    let mut out = String::with_capacity(stem.len());
    let mut depth = 0i32;
    for c in stem.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    let t = out.replace('_', " ");
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() {
        stem.to_string()
    } else {
        t
    }
}

/// Region / revision tags of a No-Intro name: `"(USA, Europe) (Rev 1)"`.
pub fn title_tags(stem: &str) -> String {
    let mut tags = Vec::new();
    let mut cur = String::new();
    let mut depth = 0;
    for c in stem.chars() {
        match c {
            '(' => {
                depth += 1;
                if depth == 1 {
                    cur.clear();
                    continue;
                }
            }
            ')' => {
                depth -= 1;
                if depth == 0 {
                    tags.push(cur.clone());
                    continue;
                }
            }
            _ => {}
        }
        if depth > 0 {
            cur.push(c);
        }
    }
    tags.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles() {
        assert_eq!(clean_title("Sonic the Hedgehog (USA, Europe) [!]"), "Sonic the Hedgehog");
        assert_eq!(clean_title("Tekken_3"), "Tekken 3");
        assert_eq!(title_tags("Tekken 3 (USA) (Rev 1)"), "USA · Rev 1");
    }

    #[test]
    fn cartridge_magic() {
        let mut nes = vec![0u8; 64];
        nes[..4].copy_from_slice(b"NES\x1a");
        assert_eq!(sniff_cartridge(&nes, 40976), Some(SystemId::Nes));
        let mut md = vec![0u8; 0x200];
        md[0x100..0x104].copy_from_slice(b"SEGA");
        assert_eq!(sniff_cartridge(&md, 512 * 1024), Some(SystemId::Genesis));
        let n64 = [0x80, 0x37, 0x12, 0x40, 0, 0, 0, 0];
        assert_eq!(sniff_cartridge(&n64, 8 * 1024 * 1024), Some(SystemId::N64));
        assert_eq!(sniff_cartridge(&[0u8; 16], 16), None);
    }

    #[test]
    fn folder_hints() {
        assert_eq!(folder_hint(Path::new("/x/roms/psx/game.chd")), Some(SystemId::Psx));
        assert_eq!(folder_hint(Path::new("/x/roms/Mega Drive/game.bin")), Some(SystemId::Genesis));
        assert_eq!(folder_hint(Path::new("/x/y/z/w/game.bin")), None);
    }
}
