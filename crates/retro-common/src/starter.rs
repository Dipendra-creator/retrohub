//! The game RetroHub ships with, so a new library is not empty.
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
}

/// *Concentration Room* by Damian Yerrick: GPL-3.0, with an explicit
/// exception allowing exact copies of the released ROM to be distributed.
pub const STARTER_GAMES: &[StarterGame] = &[StarterGame {
    system: SystemId::Nes,
    file_name: "Concentration Room.nes",
    data: include_bytes!("../../../assets/games/nes/Concentration Room.nes"),
    notice_name: "Concentration Room - license.txt",
    notice: include_str!("../../../assets/games/nes/Concentration Room - license.txt"),
}];

/// Copy the starter games into `roms/<console>/`, never overwriting an
/// existing file. Returns the game files now in place.
pub fn install(paths: &AppPaths) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for g in STARTER_GAMES {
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
        for g in STARTER_GAMES {
            assert_eq!(&g.data[..4], b"NES\x1a", "{}", g.file_name);
            assert!(g.notice.contains("Damian Yerrick"));
        }
    }
}
