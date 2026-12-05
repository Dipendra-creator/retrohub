//! Combo keys for fighting games: one keyboard key plays a whole combo.
//!
//! A mod pack's `[combos]` section lists, for each fighter, the combos that
//! the keys in `keys` play (first key, first combo). While the pack's
//! `combos` mod is on, pressing one of those keys replaces controller 1's
//! input with the combo, frame by frame.
//!
//! Combos are written in fighting-game notation, relative to the way the
//! fighter faces:
//!
//! | text        | meaning                                              |
//! |-------------|------------------------------------------------------|
//! | `f b u d`   | forward, back, up, down (`df db uf ub` diagonals)    |
//! | `n`         | neutral: nothing pressed                             |
//! | `1` … `4`   | the game's buttons, as named in `buttons`            |
//! | `df+2`      | pressed together                                     |
//! | `d df f+2`  | one after the other, `hold` frames each (a motion)   |
//! | `1, 2`      | a string: release, wait `gap` frames, then the next  |
//! | `w12`       | wait 12 frames with nothing pressed                  |
//! | `f*20`      | hold for 20 frames                                   |
//!
//! `forward` is right when the `facing` byte in RAM is 0, left otherwise.

use crate::config::RetroButton;
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

fn default_hold() -> u32 {
    2
}

fn default_gap() -> u32 {
    10
}

/// The `[combos]` section of a mod pack.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ComboSet {
    /// Keyboard keys; the n-th key plays a fighter's n-th combo.
    pub keys: Vec<String>,
    /// Controller port the combos are played on (0 = player 1).
    #[serde(default)]
    pub port: u8,
    /// RAM byte holding the fighter's id (`fighter.id`). Without it the
    /// first fighter's combos are used.
    #[serde(default)]
    pub character: Option<u32>,
    /// RAM byte that is 0 while the fighter faces right. Without it forward
    /// is always right.
    #[serde(default)]
    pub facing: Option<u32>,
    /// Frames each input is held.
    #[serde(default = "default_hold")]
    pub hold: u32,
    /// Frames between the inputs of a string written with commas.
    #[serde(default = "default_gap")]
    pub gap: u32,
    /// The game's button names (`"1"`, `"LP"`, …) and the RetroPad button each is on.
    pub buttons: BTreeMap<String, RetroButton>,
    #[serde(rename = "fighter")]
    pub fighters: Vec<Fighter>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Fighter {
    /// Values of the `character` byte for this fighter.
    pub ids: Vec<u8>,
    pub name: String,
    #[serde(default)]
    pub moves: Vec<Combo>,
    /// Shown instead when a key has no combo for this fighter.
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Combo {
    pub name: String,
    pub input: String,
    /// Hits and damage measured in the game (shown in the menu).
    #[serde(default)]
    pub hits: u32,
    #[serde(default)]
    pub damage: u32,
}

/// One parsed piece of a combo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// Directions (as `Dir` bits) and buttons, held for `frames`.
    Press { dirs: u8, buttons: u16, frames: u32 },
    /// Nothing pressed for `frames`.
    Wait(u32),
}

const FWD: u8 = 1;
const BACK: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;

fn direction(word: &str) -> Option<u8> {
    Some(match word {
        "f" => FWD,
        "b" => BACK,
        "u" => UP,
        "d" => DOWN,
        "df" => DOWN | FWD,
        "db" => DOWN | BACK,
        "uf" => UP | FWD,
        "ub" => UP | BACK,
        "n" => 0,
        _ => return None,
    })
}

impl ComboSet {
    pub fn validate(&self) -> Result<()> {
        if self.keys.is_empty() {
            bail!("combos: no keys");
        }
        if self.hold == 0 {
            bail!("combos: hold must be at least 1 frame");
        }
        for f in &self.fighters {
            if f.moves.len() > self.keys.len() {
                bail!("combos: {} has {} combos for {} keys", f.name, f.moves.len(), self.keys.len());
            }
            for m in &f.moves {
                self.frames(&m.input, false).with_context(|| format!("combo {:?} of {}", m.name, f.name))?;
            }
        }
        Ok(())
    }

    /// The fighter whose `character` byte is `id` (the first fighter when
    /// the pack does not read one).
    pub fn fighter(&self, id: Option<u8>) -> Option<&Fighter> {
        match (self.character, id) {
            (None, _) => self.fighters.first(),
            (Some(_), Some(id)) => self.fighters.iter().find(|f| f.ids.contains(&id)),
            (Some(_), None) => None,
        }
    }

    /// Which combo slot `key` plays.
    pub fn slot(&self, key: &str) -> Option<usize> {
        self.keys.iter().position(|k| k.eq_ignore_ascii_case(key))
    }

    /// RAM addresses the app has to watch: character, then facing.
    pub fn watch_addrs(&self) -> Vec<u32> {
        self.character.into_iter().chain(self.facing).collect()
    }

    /// Read [`Self::watch_addrs`] values: (character id, faces left).
    pub fn read(&self, values: &[u8]) -> (Option<u8>, bool) {
        let mut it = values.iter().copied();
        let ch = self.character.and_then(|_| it.next());
        let left = self.facing.and_then(|_| it.next()).is_some_and(|v| v != 0);
        (ch, left)
    }

    fn parse(&self, input: &str) -> Result<Vec<Step>> {
        let mut steps = Vec::new();
        // Commas are separators that add the string gap.
        for (i, chunk) in input.split(',').enumerate() {
            if i > 0 && self.gap > 0 {
                steps.push(Step::Wait(self.gap));
            }
            for word in chunk.split_whitespace() {
                steps.push(self.step(word).with_context(|| format!("in {word:?}"))?);
            }
        }
        if !steps.iter().any(|s| matches!(s, Step::Press { .. })) {
            bail!("nothing to press");
        }
        Ok(steps)
    }

    fn step(&self, word: &str) -> Result<Step> {
        if let Some(n) = word.strip_prefix('w') {
            if let Ok(n) = n.parse::<u32>() {
                return Ok(Step::Wait(n));
            }
        }
        let (body, frames) = match word.split_once('*') {
            Some((b, n)) => (b, n.parse::<u32>().with_context(|| format!("bad hold {n:?}"))?),
            None => (word, self.hold),
        };
        if frames == 0 {
            bail!("hold for 0 frames");
        }
        let (mut dirs, mut buttons) = (0u8, 0u16);
        for part in body.split('+') {
            if let Some(d) = direction(part) {
                dirs |= d;
            } else if let Some(b) = self.buttons.get(part) {
                buttons |= 1 << b.id();
            } else {
                bail!("unknown input {part:?}");
            }
        }
        Ok(Step::Press { dirs, buttons, frames })
    }

    /// The RetroPad buttons to hold on each frame (bit n = `RETRO_DEVICE_ID_JOYPAD_n`).
    pub fn frames(&self, input: &str, faces_left: bool) -> Result<Vec<u16>> {
        let (fwd, back) =
            if faces_left { (RetroButton::Left, RetroButton::Right) } else { (RetroButton::Right, RetroButton::Left) };
        let mut out = Vec::new();
        for step in self.parse(input)? {
            match step {
                Step::Wait(n) => out.extend(std::iter::repeat_n(0, n as usize)),
                Step::Press { dirs, buttons, frames } => {
                    let mut m = buttons;
                    for (bit, b) in [(FWD, fwd), (BACK, back), (UP, RetroButton::Up), (DOWN, RetroButton::Down)] {
                        if dirs & bit != 0 {
                            m |= 1 << b.id();
                        }
                    }
                    out.extend(std::iter::repeat_n(m, frames as usize));
                }
            }
        }
        // Let go at the end.
        out.push(0);
        Ok(out)
    }
}

/// A combo's input for people: waits become commas, hold counts go.
/// `"df+2 w20 1 w9 2*3"` reads `"df+2, 1, 2"`.
pub fn display(input: &str) -> String {
    let mut out = String::new();
    let mut sep = "";
    for chunk in input.split(',') {
        if !out.is_empty() {
            sep = ", ";
        }
        for word in chunk.split_whitespace() {
            let is_wait = word.strip_prefix('w').is_some_and(|n| n.parse::<u32>().is_ok());
            if is_wait {
                if !out.is_empty() {
                    sep = ", ";
                }
                continue;
            }
            out.push_str(sep);
            match word.split_once('*') {
                // A long hold is part of the move (crouch, charge): say so.
                Some((body, n)) if n.parse::<u32>().is_ok_and(|n| n > 4) => {
                    out.push_str(body);
                    out.push_str(" (hold)");
                }
                Some((body, _)) => out.push_str(body),
                None => out.push_str(word),
            }
            sep = " ";
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set() -> ComboSet {
        toml::from_str(
            r#"
            keys = ["e", "r"]
            character = 0x100
            facing = 0x101
            buttons = { "1" = "y", "2" = "x", "3" = "b", "4" = "a" }
            [[fighter]]
            ids = [0]
            name = "Paul"
            moves = [{ name = "Phoenix", input = "d df f+2" }, { name = "One two", input = "1, 2" }]
            [[fighter]]
            ids = [11, 21]
            name = "Kuma"
            moves = [{ name = "Jab", input = "1" }]
            "#,
        )
        .unwrap()
    }

    const R: u16 = 1 << 7;
    const L: u16 = 1 << 6;
    const D: u16 = 1 << 5;
    const Y: u16 = 1 << 1;
    const X: u16 = 1 << 9;

    #[test]
    fn motions_strings_and_facing() {
        let s = set();
        s.validate().unwrap();
        assert_eq!(s.frames("d df f+2", false).unwrap(), vec![D, D, D | R, D | R, R | X, R | X, 0]);
        // Facing left, forward is left.
        assert_eq!(s.frames("d df f+2", true).unwrap(), vec![D, D, D | L, D | L, L | X, L | X, 0]);
        // A comma waits `gap` (10) frames.
        let f = s.frames("1, 2", false).unwrap();
        assert_eq!(f.len(), 2 + 10 + 2 + 1);
        assert_eq!(&f[..2], &[Y, Y]);
        assert!(f[2..12].iter().all(|m| *m == 0));
        assert_eq!(&f[12..14], &[X, X]);
        // Explicit waits and holds.
        assert_eq!(s.frames("b*3 w2 n 1+2", false).unwrap(), vec![L, L, L, 0, 0, 0, 0, Y | X, Y | X, 0]);
        assert!(s.frames("1+9", false).is_err());
        assert!(s.frames("w5", false).is_err());
        assert!(s.frames("f*0", false).is_err());
    }

    #[test]
    fn fighters_and_slots() {
        let s = set();
        assert_eq!(s.fighter(Some(0)).unwrap().name, "Paul");
        assert_eq!(s.fighter(Some(21)).unwrap().name, "Kuma");
        assert!(s.fighter(Some(5)).is_none());
        assert_eq!(s.slot("R"), Some(1));
        assert_eq!(s.slot("q"), None);
        assert_eq!(s.watch_addrs(), vec![0x100, 0x101]);
        assert_eq!(s.read(&[11, 1]), (Some(11), true));
        assert_eq!(s.read(&[0, 0]), (Some(0), false));
    }

    #[test]
    fn display_hides_timing() {
        assert_eq!(display("df+2 w20 1 w9 2*3"), "df+2, 1, 2");
        assert_eq!(display("d df f+2"), "d df f+2");
        assert_eq!(display("1, 2,4"), "1, 2, 4");
        assert_eq!(display("w4 1"), "1");
        assert_eq!(display("d*12 n 2 w33 4"), "d (hold) n 2, 4");
    }
}
