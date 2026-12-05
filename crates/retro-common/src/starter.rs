//! The games RetroHub ships with, so a new library is not empty.
//!
//! Only games whose licenses allow redistribution belong here. Commercial ROMs
//! never do: RetroHub does not distribute copyrighted games.

use crate::paths::AppPaths;
use crate::system::SystemId;
use std::path::PathBuf;

pub struct StarterGame {
    pub system: SystemId,
    pub file_name: &'static str,
    pub data: &'static [u8],
    /// Written next to the game: its copyright and license notice.
    pub notice_name: &'static str,
    pub notice: &'static str,
    /// Cover art, written next to the game as `<name>.png`.
    pub cover: Option<&'static [u8]>,
    /// The starter set (see [`LATEST`]) that first included this game.
    pub since: u32,
}

/// Bumped whenever a game joins the starter set, so people who already have
/// the earlier games get only the new one.
pub const LATEST: u32 = 2;

pub const STARTER_GAMES: &[StarterGame] = &[
    // *Concentration Room* by Damian Yerrick: GPL-3.0, with an explicit
    // exception allowing exact copies of the released ROM to be distributed.
    StarterGame {
        system: SystemId::Nes,
        file_name: "Concentration Room.nes",
        data: include_bytes!("../../../assets/games/nes/Concentration Room.nes"),
        notice_name: "Concentration Room - license.txt",
        notice: include_str!("../../../assets/games/nes/Concentration Room - license.txt"),
        cover: None,
        since: 1,
    },
    // Brambleland, RetroHub's own game. The file only names it; the game is
    // the built-in `brambleland` core.
    StarterGame {
        system: SystemId::Originals,
        file_name: "Brambleland.bramble",
        data: include_bytes!("../../../assets/games/originals/Brambleland.bramble"),
        notice_name: "Brambleland - read me.txt",
        notice: include_str!("../../../assets/games/originals/Brambleland - read me.txt"),
        cover: Some(include_bytes!("../../../assets/games/originals/Brambleland.png")),
        since: 2,
    },
];

/// Copy the starter games added after set `after` into `roms/<console>/`,
/// never overwriting an existing file. Returns the game files now in place.
pub fn install(paths: &AppPaths, after: u32) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for g in STARTER_GAMES.iter().filter(|g| g.since > after) {
        let dir = paths.roms.join(g.system.slug());
        let path = dir.join(g.file_name);
        let result = std::fs::create_dir_all(&dir).and_then(|_| {
            if !path.exists() {
                std::fs::write(&path, g.data)?;
            }
            let notice = dir.join(g.notice_name);
            if !notice.exists() {
                std::fs::write(&notice, g.notice)?;
            }
            if let Some(cover) = g.cover {
                let png = path.with_extension("png");
                if !png.exists() {
                    std::fs::write(&png, cover)?;
                }
            }
            Ok(())
        });
        match result {
            Ok(()) => out.push(path),
            Err(e) => log::warn!("could not install {}: {e}", g.file_name),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_roms_are_valid_ines_images() {
        for g in STARTER_GAMES.iter().filter(|g| g.system == SystemId::Nes) {
            assert_eq!(&g.data[..4], b"NES\x1a", "{}", g.file_name);
            assert!(g.notice.contains("Damian Yerrick"));
        }
    }

    #[test]
    fn every_starter_set_is_counted_and_covers_are_png() {
        for g in STARTER_GAMES {
            assert!((1..=LATEST).contains(&g.since), "{}", g.file_name);
            if let Some(c) = g.cover {
                assert_eq!(&c[1..4], b"PNG", "{}", g.file_name);
            }
            let ext = g.file_name.rsplit('.').next().unwrap();
            assert!(g.system.def().extensions.contains(&ext), "{}", g.file_name);
        }
        assert!(STARTER_GAMES.iter().any(|g| g.since == LATEST));
    }
}
