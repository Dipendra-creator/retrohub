//! The game library: scanning ROM folders and keeping play statistics.

use crate::detect::{self, clean_title, title_tags};
use crate::romdb::RomDb;
use crate::system::SystemId;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEntry {
    /// Stable id derived from the path.
    pub id: String,
    pub path: PathBuf,
    pub title: String,
    #[serde(default)]
    pub tags: String,
    pub system: SystemId,
    #[serde(default)]
    pub archive_entry: Option<String>,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub crc32: Option<u32>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub play_count: u32,
    #[serde(default)]
    pub last_played: Option<u64>,
    #[serde(default)]
    pub playtime_secs: u64,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub added: u64,
    /// Preferred core for this one game (overrides the per-system choice).
    #[serde(default)]
    pub core_override: Option<String>,
}

impl GameEntry {
    pub fn from_path(path: &Path, db: Option<&RomDb>) -> Option<GameEntry> {
        let det = detect::detect(path, db)?;
        let stem = crate::paths::stem(path);
        let (title, tags) = match &det.db_title {
            Some(t) => (clean_title(t), title_tags(t)),
            None => (clean_title(&stem), title_tags(&stem)),
        };
        let genre = det.crc32.and_then(|c| db.and_then(|db| db.lookup_crc(c))).and_then(|e| e.genre.clone());
        Some(GameEntry {
            id: game_id(path),
            path: path.to_path_buf(),
            title,
            tags,
            system: det.system,
            archive_entry: det.archive_entry,
            size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
            crc32: det.crc32,
            genre,
            play_count: 0,
            last_played: None,
            playtime_secs: 0,
            favorite: false,
            added: crate::unix_now(),
            core_override: None,
        })
    }

    /// Key used for save-state folders: `<system>/<file stem>`.
    pub fn state_key(&self) -> String {
        format!("{}-{}", self.system.slug(), crate::paths::stem(&self.path))
    }

    pub fn playtime_label(&self) -> String {
        let m = self.playtime_secs / 60;
        if m < 1 {
            "never played".into()
        } else if m < 60 {
            format!("{m} min")
        } else {
            format!("{}h {:02}m", m / 60, m % 60)
        }
    }
}

pub fn game_id(path: &Path) -> String {
    format!("{:08x}", crate::hash::crc32(path.to_string_lossy().as_bytes()))
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Library {
    #[serde(default)]
    pub games: Vec<GameEntry>,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ScanReport {
    pub added: usize,
    pub removed: usize,
    pub total: usize,
}

impl Library {
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                log::warn!("library file invalid ({e}); starting empty");
                Library::default()
            }),
            Err(_) => Library::default(),
        }
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let text = toml::to_string(self)?;
        crate::config::write_atomic(path, text.as_bytes())
    }

    pub fn get(&self, id: &str) -> Option<&GameEntry> {
        self.games.iter().find(|g| g.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut GameEntry> {
        self.games.iter_mut().find(|g| g.id == id)
    }

    /// Add (or refresh) a single file, e.g. from drag-and-drop.
    pub fn add_file(&mut self, path: &Path, db: Option<&RomDb>) -> Option<GameEntry> {
        let id = game_id(path);
        if let Some(existing) = self.get(&id) {
            return Some(existing.clone());
        }
        let entry = GameEntry::from_path(path, db)?;
        self.games.push(entry.clone());
        self.sort();
        Some(entry)
    }

    /// Rescan `dirs`, keeping statistics of known games and dropping files
    /// that disappeared from those folders.
    pub fn scan(&mut self, dirs: &[PathBuf], db: Option<&RomDb>) -> ScanReport {
        let mut found: Vec<PathBuf> = Vec::new();
        for d in dirs {
            walk(d, 0, &mut found);
        }
        let found_set: HashSet<&PathBuf> = found.iter().collect();
        let before = self.games.len();
        self.games.retain(|g| found_set.contains(&g.path) || !dirs.iter().any(|d| g.path.starts_with(d)));
        let removed = before - self.games.len();

        let known: HashSet<PathBuf> = self.games.iter().map(|g| g.path.clone()).collect();
        let mut added = 0;
        for p in &found {
            if known.contains(p) {
                continue;
            }
            if let Some(e) = GameEntry::from_path(p, db) {
                self.games.push(e);
                added += 1;
            }
        }
        self.sort();
        ScanReport { added, removed, total: self.games.len() }
    }

    fn sort(&mut self) {
        self.games.sort_by_key(|a| a.title.to_lowercase());
    }

    /// Most recently played first.
    pub fn recent(&self, n: usize) -> Vec<&GameEntry> {
        let mut v: Vec<&GameEntry> = self.games.iter().filter(|g| g.last_played.is_some()).collect();
        v.sort_by_key(|g| std::cmp::Reverse(g.last_played));
        v.truncate(n);
        v
    }

    pub fn record_start(&mut self, id: &str) {
        if let Some(g) = self.get_mut(id) {
            g.play_count += 1;
            g.last_played = Some(crate::unix_now());
        }
    }

    pub fn record_playtime(&mut self, id: &str, secs: u64) {
        if let Some(g) = self.get_mut(id) {
            g.playtime_secs += secs;
            g.last_played = Some(crate::unix_now());
        }
    }

    /// Case-insensitive match on title, console name/slug, genre or tags.
    pub fn filter<'a>(&'a self, query: &str, system: Option<SystemId>) -> Vec<&'a GameEntry> {
        let q = query.trim().to_lowercase();
        self.games
            .iter()
            .filter(|g| system.is_none_or(|s| g.system == s))
            .filter(|g| {
                q.is_empty()
                    || g.title.to_lowercase().contains(&q)
                    || g.system.slug().contains(&q)
                    || g.system.name().to_lowercase().contains(&q)
                    || g.system.short().to_lowercase() == q
                    || g.tags.to_lowercase().contains(&q)
                    || g.genre.as_ref().is_some_and(|x| x.to_lowercase().contains(&q))
            })
            .collect()
    }
}

/// Recursive directory walk, collecting candidate game files.
fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 6 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files = Vec::new();
    let mut subdirs = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            let lower = name.to_ascii_lowercase();
            if matches!(lower.as_str(), "saves" | "states" | "screenshots" | "covers" | "bios" | "system") {
                continue;
            }
            subdirs.push(p);
        } else {
            files.push(p);
        }
    }

    // Files referenced by playlists / cue sheets are not separate games.
    let mut referenced: HashSet<String> = HashSet::new();
    for f in &files {
        let ext = crate::ext_lower(f);
        if matches!(ext.as_str(), "cue" | "gdi" | "m3u" | "ccd" | "toc") {
            if let Ok(text) = std::fs::read_to_string(f) {
                for name in referenced_files(&text, &ext) {
                    referenced.insert(name.to_ascii_lowercase());
                }
            }
        }
        if ext == "ccd" {
            // CloneCD: .img/.sub siblings.
            let stem = crate::paths::stem(f).to_ascii_lowercase();
            referenced.insert(format!("{stem}.img"));
            referenced.insert(format!("{stem}.sub"));
        }
    }

    let exts = crate::system::all_extensions();
    for f in files {
        let fname = f.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if referenced.contains(&fname) {
            continue;
        }
        let ext = crate::ext_lower(&f);
        if !exts.contains(&ext.as_str()) {
            continue;
        }
        // Skip neogeo.zip and other well-known BIOS sets.
        if matches!(
            fname.as_str(),
            "neogeo.zip"
                | "pgm.zip"
                | "decocass.zip"
                | "skns.zip"
                | "isgsm.zip"
                | "nmk004.zip"
                | "cchip.zip"
                | "ym2608.zip"
        ) {
            continue;
        }
        out.push(f);
    }
    for d in subdirs {
        walk(&d, depth + 1, out);
    }
}

/// Names of files referenced by a cue / gdi / m3u sheet.
pub fn referenced_files(text: &str, ext: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        match ext {
            "cue" => {
                if l.to_ascii_uppercase().starts_with("FILE") {
                    if let (Some(a), Some(b)) = (l.find('"'), l.rfind('"')) {
                        if b > a {
                            out.push(l[a + 1..b].to_string());
                        }
                    } else if let Some(n) = l.split_whitespace().nth(1) {
                        out.push(n.to_string());
                    }
                }
            }
            "gdi" => {
                // "1 0 4 2352 track01.bin 0" (names may be quoted)
                if let (Some(a), Some(b)) = (l.find('"'), l.rfind('"')) {
                    if b > a {
                        out.push(l[a + 1..b].to_string());
                    }
                } else if let Some(n) = l.split_whitespace().nth(4) {
                    out.push(n.to_string());
                }
            }
            "m3u" if !l.is_empty() && !l.starts_with('#') => {
                out.push(l.to_string());
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cue_refs() {
        let cue = "FILE \"Game (Track 1).bin\" BINARY\n  TRACK 01 MODE2/2352\nFILE \"Game (Track 2).bin\" BINARY\n";
        assert_eq!(referenced_files(cue, "cue"), vec!["Game (Track 1).bin", "Game (Track 2).bin"]);
        assert_eq!(referenced_files("1 0 4 2352 track01.bin 0\n", "gdi"), vec!["track01.bin"]);
    }
}
