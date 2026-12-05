//! Filesystem layout.
//!
//! Everything lives under `~/Library/Application Support/RetroHub/` on macOS
//! or `%APPDATA%\RetroHub\` on Windows unless the
//! `RETROHUB_HOME` environment variable points somewhere else (used by tests and
//! portable installs).

use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root: PathBuf,
    pub cores: PathBuf,
    pub bios: PathBuf,
    pub saves: PathBuf,
    pub states: PathBuf,
    pub screenshots: PathBuf,
    pub covers: PathBuf,
    pub db: PathBuf,
    pub roms: PathBuf,
    pub core_assets: PathBuf,
    /// User mod packs (`*.toml`).
    pub mods: PathBuf,
    pub config_file: PathBuf,
    pub library_file: PathBuf,
}

impl AppPaths {
    /// Resolve the default location (or `$RETROHUB_HOME`).
    pub fn resolve() -> Self {
        let root = std::env::var_os("RETROHUB_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::data_dir().map(|d| d.join("RetroHub")))
            .unwrap_or_else(|| PathBuf::from("RetroHub"));
        Self::with_root(root)
    }

    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            cores: root.join("cores"),
            bios: root.join("bios"),
            saves: root.join("saves"),
            states: root.join("states"),
            screenshots: root.join("screenshots"),
            covers: root.join("covers"),
            db: root.join("db"),
            roms: root.join("roms"),
            core_assets: root.join("assets"),
            mods: root.join("mods"),
            config_file: root.join("config.toml"),
            library_file: root.join("library.toml"),
            root,
        }
    }

    /// Create every directory of the layout. Errors are logged, not fatal.
    pub fn ensure(&self) {
        for dir in [
            &self.root,
            &self.cores,
            &self.bios,
            &self.saves,
            &self.states,
            &self.screenshots,
            &self.covers,
            &self.db,
            &self.roms,
            &self.core_assets,
            &self.mods,
        ] {
            if let Err(e) = std::fs::create_dir_all(dir) {
                log::warn!("could not create {}: {e}", dir.display());
            }
        }
    }

    /// Directory holding save states for one game.
    pub fn states_for(&self, game_key: &str) -> PathBuf {
        self.states.join(sanitize(game_key))
    }
}

/// Make a string safe to use as a single path component.
pub fn sanitize(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "untitled".to_string()
    } else {
        trimmed.chars().take(200).collect()
    }
}

/// File stem as a `String` (lossy).
pub fn stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "untitled".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_separators() {
        assert_eq!(sanitize("a/b:c"), "a_b_c");
        assert_eq!(sanitize("..."), "untitled");
    }
}
