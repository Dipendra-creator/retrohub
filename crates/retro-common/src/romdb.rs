//! ROM database (CRC32 → console + canonical name).
//!
//! Drop No-Intro / Redump / libretro-database `.dat` files into `db/`
//! (`scripts/download-db.sh` fetches the libretro ones). Both clrmamepro
//! (`game ( rom ( crc ... ) )`) and Logiqx XML (`<rom crc="..."/>`) formats are
//! understood. The console is taken from the DAT header name or file name.

use crate::system::{SystemId, SYSTEMS};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct DbEntry {
    pub name: String,
    pub system: SystemId,
    pub genre: Option<String>,
}

#[derive(Debug, Default)]
pub struct RomDb {
    by_crc: HashMap<u32, DbEntry>,
    pub files_loaded: usize,
}

impl RomDb {
    pub fn len(&self) -> usize {
        self.by_crc.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_crc.is_empty()
    }

    pub fn lookup_crc(&self, crc: u32) -> Option<&DbEntry> {
        self.by_crc.get(&crc)
    }

    pub fn insert(&mut self, crc: u32, name: String, system: SystemId, genre: Option<String>) {
        let e = self.by_crc.entry(crc).or_insert(DbEntry { name, system, genre: None });
        if e.genre.is_none() {
            e.genre = genre;
        }
    }

    /// Load every `.dat` / `.xml` in `dir`. Missing directory → empty DB.
    pub fn load_dir(dir: &Path) -> Self {
        let mut db = RomDb::default();
        let Ok(rd) = std::fs::read_dir(dir) else {
            return db;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            let ext = crate::ext_lower(&p);
            if ext != "dat" && ext != "xml" {
                continue;
            }
            match std::fs::read_to_string(&p) {
                Ok(text) => {
                    let fname = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    if db.load_text(&text, &fname) {
                        db.files_loaded += 1;
                    }
                }
                Err(e) => log::warn!("could not read {}: {e}", p.display()),
            }
        }
        log::info!("ROM database: {} entries from {} files", db.len(), db.files_loaded);
        db
    }

    /// Parse one DAT. Returns `false` when the console could not be determined.
    pub fn load_text(&mut self, text: &str, file_stem: &str) -> bool {
        let header_name = header_name(text);
        let system = header_name.as_deref().and_then(system_for_db_name).or_else(|| system_for_db_name(file_stem));
        let Some(system) = system else {
            log::debug!("DAT {file_stem}: unknown console, skipped");
            return false;
        };
        if text.trim_start().starts_with('<') {
            parse_xml(text, |name, crc| self.insert(crc, name, system, None));
        } else {
            parse_clrmamepro(text, |name, crc, genre| self.insert(crc, name, system, genre));
        }
        true
    }
}

/// Map a DAT / database name such as "Nintendo - Super Nintendo Entertainment System"
/// to a console.
pub fn system_for_db_name(name: &str) -> Option<SystemId> {
    let lower = name.to_ascii_lowercase();
    // Longest db_name first so "Game Boy Color" beats "Game Boy".
    let mut defs: Vec<_> = SYSTEMS.iter().collect();
    defs.sort_by_key(|s| std::cmp::Reverse(s.db_name.len()));
    defs.into_iter().find(|s| lower.starts_with(&s.db_name.to_ascii_lowercase())).map(|s| s.id)
}

fn header_name(text: &str) -> Option<String> {
    // clrmamepro: clrmamepro ( name "..." )
    if let Some(start) = text.find("clrmamepro") {
        let block = &text[start..text.len().min(start + 2000)];
        if let Some(n) = quoted_after(block, "name") {
            return Some(n);
        }
    }
    // Logiqx: <header><name>...</name>
    if let Some(h) = text.find("<header>") {
        let block = &text[h..text.len().min(h + 2000)];
        if let (Some(a), Some(b)) = (block.find("<name>"), block.find("</name>")) {
            if b > a {
                return Some(block[a + 6..b].trim().to_string());
            }
        }
    }
    None
}

fn quoted_after(s: &str, key: &str) -> Option<String> {
    let mut search = 0;
    while let Some(pos) = s[search..].find(key) {
        let i = search + pos + key.len();
        let rest = s[i..].trim_start();
        if let Some(stripped) = rest.strip_prefix('"') {
            let end = stripped.find('"')?;
            return Some(stripped[..end].to_string());
        }
        search = i;
    }
    None
}

fn parse_clrmamepro(text: &str, mut add: impl FnMut(String, u32, Option<String>)) {
    let mut game_name: Option<String> = None;
    let mut genre: Option<String> = None;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with("game (") || l == "game (" || l.starts_with("game(") {
            game_name = None;
            genre = None;
            continue;
        }
        if l.starts_with("genre ") {
            genre = quoted_after(l, "genre");
            continue;
        }
        if game_name.is_none() && l.starts_with("name ") {
            game_name = quoted_after(l, "name");
            continue;
        }
        if l.starts_with("rom (") || l.starts_with("rom(") {
            if let Some(idx) = l.find(" crc ") {
                let hex: String = l[idx + 5..].trim_start().chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                if let (Ok(crc), Some(name)) = (u32::from_str_radix(&hex, 16), game_name.clone()) {
                    add(name, crc, genre.clone());
                }
            }
        }
    }
}

fn parse_xml(text: &str, mut add: impl FnMut(String, u32)) {
    let mut rest = text;
    while let Some(g) = rest.find("<game ").or_else(|| rest.find("<machine ")) {
        rest = &rest[g..];
        let name = attr(rest, "name").unwrap_or_default();
        let end = rest.find("</game>").or_else(|| rest.find("</machine>")).unwrap_or(rest.len());
        let block = &rest[..end];
        let mut r = block;
        while let Some(p) = r.find("<rom ") {
            r = &r[p + 5..];
            if let Some(crc) = attr(r, "crc").and_then(|c| u32::from_str_radix(&c, 16).ok()) {
                add(unescape(&name), crc);
            }
        }
        rest = &rest[end.max(1)..];
    }
}

fn attr(s: &str, key: &str) -> Option<String> {
    let tag_end = s.find('>').unwrap_or(s.len());
    let tag = &s[..tag_end];
    let pat = format!("{key}=\"");
    let i = tag.find(&pat)? + pat.len();
    let j = tag[i..].find('"')? + i;
    Some(tag[i..j].to_string())
}

fn unescape(s: &str) -> String {
    s.replace("&amp;", "&").replace("&apos;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clrmamepro() {
        let dat = r#"clrmamepro (
	name "Nintendo - Game Boy Color"
)

game (
	name "Tobu Tobu Girl (World)"
	rom ( name "Tobu Tobu Girl (World).gbc" size 131072 crc 1A2B3C4D md5 x sha1 y )
)
"#;
        let mut db = RomDb::default();
        assert!(db.load_text(dat, "x"));
        let e = db.lookup_crc(0x1A2B3C4D).unwrap();
        assert_eq!(e.system, SystemId::Gbc);
        assert_eq!(e.name, "Tobu Tobu Girl (World)");
    }

    #[test]
    fn logiqx() {
        let dat = r#"<?xml version="1.0"?><datafile><header><name>Sega - Mega Drive - Genesis</name></header>
<game name="Sonic &amp; Knuckles (World)"><rom name="a.md" size="1" crc="0658F691"/></game></datafile>"#;
        let mut db = RomDb::default();
        assert!(db.load_text(dat, "x"));
        let e = db.lookup_crc(0x0658F691).unwrap();
        assert_eq!(e.system, SystemId::Genesis);
        assert_eq!(e.name, "Sonic & Knuckles (World)");
    }

    #[test]
    fn db_names() {
        assert_eq!(system_for_db_name("Nintendo - Game Boy"), Some(SystemId::Gb));
        assert_eq!(system_for_db_name("Nintendo - Game Boy Color"), Some(SystemId::Gbc));
        assert_eq!(system_for_db_name("Sony - PlayStation Portable"), Some(SystemId::Psp));
        assert_eq!(system_for_db_name("Sony - PlayStation"), Some(SystemId::Psx));
    }
}
