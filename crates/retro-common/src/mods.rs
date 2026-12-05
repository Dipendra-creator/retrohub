//! Game mods: menus of RAM edits for specific games ("trainers").
//!
//! A *mod pack* is a TOML file that names the game it is for (by ROM CRC32 or
//! title) and lists mods. Each mod writes bytes into the console's work RAM:
//!
//! - `toggle`: while on, the bytes are written before every frame (frozen),
//!   optionally only while a button is held (`hold = "a"`);
//! - `action`: written once when chosen;
//! - `choice`: one of several options, written once when picked, or every
//!   frame when `freeze = true`;
//! - `combos`: while on, the keys of the pack's `[combos]` section play whole
//!   combos (see [`crate::combos`]).
//!
//! Addresses are offsets into the core's system RAM
//! (`RETRO_MEMORY_SYSTEM_RAM`); on the NES that is CPU address `$0000-$07FF`.
//! Packs ship with RetroHub (`assets/mods/`) and users can add their own in
//! the `mods/` folder of the data directory.

use crate::combos::ComboSet;
use crate::config::RetroButton;
use crate::system::SystemId;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Mod packs built into RetroHub.
const BUILTIN: &[(&str, &str)] = &[
    ("super-mario-bros.toml", include_str!("../../../assets/mods/super-mario-bros.toml")),
    ("tekken-3.toml", include_str!("../../../assets/mods/tekken-3.toml")),
];

/// One byte written into system RAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct RamWrite {
    pub addr: u32,
    pub value: u8,
}

/// A frozen write as the emulator applies it: before every frame, and only
/// while `held` is pressed on controller 1 when set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Freeze {
    pub addr: u32,
    pub value: u8,
    pub held: Option<RetroButton>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModKind {
    Toggle,
    Action,
    Choice,
    /// On / off switch for the pack's combo keys.
    Combos,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ModOption {
    pub label: String,
    #[serde(default)]
    pub set: Vec<RamWrite>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ModDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Groups mods in the menu ("Player", "World", …).
    #[serde(default)]
    pub category: String,
    #[serde(rename = "type")]
    pub kind: ModKind,
    /// Toggle / action: the bytes to write.
    #[serde(default)]
    pub set: Vec<RamWrite>,
    /// Toggle: only while this button is held on controller 1.
    #[serde(default)]
    pub hold: Option<RetroButton>,
    /// Choice: the options.
    #[serde(default)]
    pub options: Vec<ModOption>,
    /// Choice: keep the picked option written every frame.
    #[serde(default)]
    pub freeze: bool,
}

/// A live value shown at the top of the mod menu.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Watch {
    pub label: String,
    /// Bytes to read; each is shown as a number (plus `add`), joined by `join`.
    pub addrs: Vec<u32>,
    #[serde(default)]
    pub add: i32,
    #[serde(default)]
    pub join: String,
    /// Names for values (index = value), instead of numbers.
    #[serde(default)]
    pub labels: Vec<String>,
}

impl Watch {
    /// Format the bytes read at `addrs`.
    pub fn format(&self, values: &[u8]) -> String {
        if !self.labels.is_empty() {
            if let Some(v) = values.first() {
                return self.labels.get(*v as usize).cloned().unwrap_or_else(|| v.to_string());
            }
        }
        values.iter().map(|v| (*v as i32 + self.add).to_string()).collect::<Vec<_>>().join(&self.join)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ModPack {
    pub id: String,
    pub name: String,
    pub system: SystemId,
    /// ROM CRC32s (headerless, as in No-Intro), hex.
    #[serde(default)]
    pub crc32: Vec<String>,
    /// Game titles, compared after removing punctuation and region tags.
    #[serde(default)]
    pub titles: Vec<String>,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default, rename = "watch")]
    pub watches: Vec<Watch>,
    #[serde(default, rename = "mods")]
    pub mods: Vec<ModDef>,
    /// Keys that play whole combos (fighting games).
    #[serde(default)]
    pub combos: Option<ComboSet>,
}

impl ModPack {
    pub fn parse(text: &str) -> anyhow::Result<ModPack> {
        let pack: ModPack = toml::from_str(text)?;
        pack.validate()?;
        Ok(pack)
    }

    fn validate(&self) -> anyhow::Result<()> {
        let mut ids = BTreeSet::new();
        for m in &self.mods {
            if !ids.insert(m.id.as_str()) {
                anyhow::bail!("mod id {:?} is used twice", m.id);
            }
            match m.kind {
                ModKind::Choice if m.options.is_empty() => anyhow::bail!("choice {:?} has no options", m.id),
                ModKind::Toggle | ModKind::Action if m.set.is_empty() => {
                    anyhow::bail!("{:?} has nothing to write (set = [...])", m.id)
                }
                ModKind::Combos if self.combos.is_none() => {
                    anyhow::bail!("{:?} switches combo keys, but the pack has no [combos]", m.id)
                }
                _ => {}
            }
        }
        if let Some(c) = &self.combos {
            c.validate()?;
        }
        Ok(())
    }

    /// Is this pack for `game`?
    pub fn matches(&self, system: SystemId, title: &str, crc32: Option<u32>) -> bool {
        if system != self.system {
            return false;
        }
        if let Some(crc) = crc32 {
            if self.crc32.iter().any(|c| u32::from_str_radix(c.trim_start_matches("0x"), 16).ok() == Some(crc)) {
                return true;
            }
        }
        let t = normalize_title(title);
        self.titles.iter().any(|x| normalize_title(x) == t)
    }

    /// Every address the watches read, in order.
    pub fn watch_addrs(&self) -> Vec<u32> {
        self.watches.iter().flat_map(|w| w.addrs.iter().copied()).collect()
    }

    /// What the app asks the emulator to read every frame: the watches, then
    /// the combo keys' character and facing bytes.
    pub fn live_addrs(&self) -> Vec<u32> {
        let mut v = self.watch_addrs();
        if let Some(c) = &self.combos {
            v.extend(c.watch_addrs());
        }
        v
    }

    /// The combo keys' part of values read at [`Self::live_addrs`].
    pub fn combo_values<'a>(&self, values: &'a [u8]) -> &'a [u8] {
        values.get(self.watch_addrs().len()..).unwrap_or(&[])
    }

    /// Is the combo-keys mod on?
    pub fn combos_on(&self, state: &ModState) -> bool {
        self.combos.is_some() && self.mods.iter().any(|m| m.kind == ModKind::Combos && state.on.contains(&m.id))
    }

    /// Format the watches from values read at [`Self::watch_addrs`].
    pub fn format_watches(&self, values: &[u8]) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut i = 0;
        for w in &self.watches {
            let n = w.addrs.len();
            let v = values.get(i..i + n).unwrap_or(&[]);
            out.push((w.label.clone(), if v.len() == n { w.format(v) } else { "–".into() }));
            i += n;
        }
        out
    }

    /// Categories in the order they first appear.
    pub fn categories(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for m in &self.mods {
            if !out.contains(&m.category) {
                out.push(m.category.clone());
            }
        }
        out
    }
}

/// Which mods are on: toggles that are enabled and the picked option of each choice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModState {
    pub on: BTreeSet<String>,
    pub picked: BTreeMap<String, usize>,
}

impl ModState {
    /// The writes to freeze every frame for this state.
    pub fn freezes(&self, pack: &ModPack) -> Vec<Freeze> {
        let mut out = Vec::new();
        for m in &pack.mods {
            match m.kind {
                ModKind::Toggle if self.on.contains(&m.id) => {
                    out.extend(m.set.iter().map(|w| Freeze { addr: w.addr, value: w.value, held: m.hold }));
                }
                ModKind::Choice if m.freeze => {
                    if let Some(opt) = self.picked.get(&m.id).and_then(|i| m.options.get(*i)) {
                        out.extend(opt.set.iter().map(|w| Freeze { addr: w.addr, value: w.value, held: None }));
                    }
                }
                _ => {}
            }
        }
        out
    }
}

/// Lowercase, letters and digits only, without "(USA)"-style tags.
fn normalize_title(title: &str) -> String {
    let mut s = String::new();
    let mut depth = 0;
    for ch in title.chars() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            c if depth == 0 && c.is_alphanumeric() => s.extend(c.to_lowercase()),
            _ => {}
        }
    }
    s
}

/// All packs: built in, then `*.toml` in `dir` (a user pack with the same id
/// replaces the built-in one). Invalid files are skipped with a warning.
pub fn load_packs(dir: &Path) -> Vec<ModPack> {
    let mut packs: Vec<ModPack> = Vec::new();
    let mut add = |pack: ModPack| {
        packs.retain(|p| p.id != pack.id);
        packs.push(pack);
    };
    for (name, text) in BUILTIN {
        match ModPack::parse(text) {
            Ok(p) => add(p),
            Err(e) => log::error!("built-in mod pack {name}: {e:#}"),
        }
    }
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("toml")))
        .collect();
    files.sort();
    for path in files {
        match std::fs::read_to_string(&path).map_err(anyhow::Error::from).and_then(|t| ModPack::parse(&t)) {
            Ok(p) => {
                log::info!("mod pack {} from {}", p.id, path.display());
                add(p)
            }
            Err(e) => log::warn!("skipping mod pack {}: {e:#}", path.display()),
        }
    }
    packs
}

/// The pack for a game, if any.
pub fn pack_for<'a>(packs: &'a [ModPack], system: SystemId, title: &str, crc32: Option<u32>) -> Option<&'a ModPack> {
    packs.iter().find(|p| p.matches(system, title, crc32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_packs_parse_and_match() {
        let packs = load_packs(Path::new("/nonexistent"));
        let smb = pack_for(&packs, SystemId::Nes, "Super Mario Bros.", Some(0x3337_ec46)).expect("SMB pack");
        assert_eq!(smb.id, "smb1");
        assert!(smb.mods.len() >= 8);
        // By title too, but not the sequels or other consoles.
        assert!(pack_for(&packs, SystemId::Nes, "Super Mario Bros. (World)", None).is_some());
        assert!(pack_for(&packs, SystemId::Nes, "Super Mario Bros. 3", None).is_none());
        assert!(pack_for(&packs, SystemId::Snes, "Super Mario Bros.", None).is_none());
        // Every write is inside the NES's 2 KB of RAM.
        for m in &smb.mods {
            let writes = m.set.iter().chain(m.options.iter().flat_map(|o| o.set.iter()));
            for w in writes {
                assert!(w.addr < 0x800, "{} writes outside RAM", m.id);
            }
        }
        assert!(smb.watch_addrs().iter().all(|a| *a < 0x800));
    }

    #[test]
    fn tekken_pack_has_combo_keys() {
        let packs = load_packs(Path::new("/nonexistent"));
        let t3 = pack_for(&packs, SystemId::Psx, "Tekken 3 OT Golden Leon", Some(0xa41f_b9e4)).expect("Tekken 3 pack");
        assert!(pack_for(&packs, SystemId::Psx, "Tekken 3 OT Golden Leon (Hack)", None).is_some());
        // Other releases keep their fighters elsewhere in RAM, so they don't match.
        assert!(pack_for(&packs, SystemId::Psx, "Tekken 3", None).is_none());
        let set = t3.combos.as_ref().expect("combo keys");
        let keys: Vec<&str> = set.keys.iter().map(String::as_str).collect();
        assert_eq!(keys, "e r t y u i o p d f g h j k l v b n m".split(' ').collect::<Vec<_>>());
        assert!(t3.mods.iter().any(|m| m.kind == ModKind::Combos));
        // Every fighter of the game (ids 0-20) has an entry. One without a move for
        // every key has a note saying why (shown when such a key is pressed).
        for id in 0..=20u8 {
            let f = set.fighter(Some(id)).unwrap_or_else(|| panic!("fighter {id}"));
            if f.moves.len() < keys.len() {
                assert!(!f.note.is_empty(), "{} needs a note", f.name);
            }
            for m in &f.moves {
                assert!(m.hits >= 1 && m.damage > 0, "{} {}", f.name, m.name);
                assert!(!set.frames(&m.input, true).unwrap().is_empty());
            }
        }
        // Fighters with a full set play a true combo (2+ hits) on every key.
        let full: Vec<_> = set.fighters.iter().filter(|f| f.moves.len() == keys.len()).collect();
        assert!(full.len() >= 10);
        for f in full {
            assert!(f.moves.iter().all(|m| m.hits >= 2), "{}", f.name);
        }
        // The values it reads are in the PlayStation's 2 MB of RAM.
        assert!(t3.live_addrs().iter().all(|a| *a < 0x20_0000));
        // Combo keys start off, and turning them on is what makes them play.
        let mut st = ModState::default();
        assert!(!t3.combos_on(&st));
        st.on.insert("combos".into());
        assert!(t3.combos_on(&st));
        assert!(st.freezes(t3).is_empty());
    }

    #[test]
    fn freezes_follow_state() {
        let pack = ModPack::parse(
            r#"
            id = "t"
            name = "T"
            system = "nes"
            [[mods]]
            id = "lives"
            name = "Lives"
            type = "toggle"
            set = [{ addr = 0x75a, value = 8 }]
            [[mods]]
            id = "jump"
            name = "Jump"
            type = "toggle"
            hold = "a"
            set = [{ addr = 0x9f, value = 0xfc }]
            [[mods]]
            id = "power"
            name = "Power"
            type = "choice"
            freeze = true
            [[mods.options]]
            label = "Small"
            set = [{ addr = 0x756, value = 0 }]
            [[mods.options]]
            label = "Fire"
            set = [{ addr = 0x756, value = 2 }]
            "#,
        )
        .unwrap();
        let mut st = ModState::default();
        assert!(st.freezes(&pack).is_empty());
        st.on.insert("lives".into());
        st.on.insert("jump".into());
        st.picked.insert("power".into(), 1);
        let f = st.freezes(&pack);
        assert_eq!(f.len(), 3);
        assert_eq!(f[1], Freeze { addr: 0x9f, value: 0xfc, held: Some(RetroButton::A) });
        assert_eq!(f[2], Freeze { addr: 0x756, value: 2, held: None });
    }

    #[test]
    fn watches_format() {
        let w = Watch { label: "World".into(), addrs: vec![0, 1], add: 1, join: "-".into(), labels: vec![] };
        assert_eq!(w.format(&[0, 2]), "1-3");
        let p = Watch {
            label: "Power".into(),
            addrs: vec![5],
            add: 0,
            join: String::new(),
            labels: vec!["Small".into(), "Super".into()],
        };
        assert_eq!(p.format(&[1]), "Super");
        assert_eq!(p.format(&[7]), "7");
    }

    #[test]
    fn bad_packs_are_rejected() {
        assert!(ModPack::parse("id='x'\nname='x'\nsystem='nes'\n[[mods]]\nid='a'\nname='a'\ntype='toggle'\n").is_err());
        assert!(ModPack::parse("id='x'\nname='x'\nsystem='nes'\n[[mods]]\nid='a'\nname='a'\ntype='choice'\n").is_err());
    }
}
