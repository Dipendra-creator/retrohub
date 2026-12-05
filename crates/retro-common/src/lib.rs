//! Shared building blocks for RetroHub.
//!
//! * [`paths`]   – the on-disk layout (`~/Library/Application Support/RetroHub`, `%APPDATA%\\RetroHub`)
//! * [`system`]  – the console / core / BIOS database
//! * [`config`]  – persisted user settings (`config.toml`)
//! * [`hash`]    – CRC32 / SHA-1 helpers used for ROM identification
//! * [`archive`] – in-memory `.zip` / `.7z` extraction
//! * [`detect`]  – console auto-detection (extension, header magic, ROM database)
//! * [`romdb`]   – No-Intro / Redump style DAT loader
//! * [`library`] – the game library (scan, play statistics)
//! * [`bios`]    – BIOS presence / checksum verification

pub mod archive;
pub mod bios;
pub mod combos;
pub mod config;
pub mod detect;
pub mod hash;
pub mod library;
pub mod mods;
pub mod paths;
pub mod romdb;
pub mod starter;
pub mod system;
pub mod update;

pub use config::Config;
pub use paths::AppPaths;
pub use system::{CoreDef, SystemDef, SystemId};

/// Seconds since the Unix epoch.
pub fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Returns a lowercase extension (without dot) for `path`, or an empty string.
pub fn ext_lower(path: &std::path::Path) -> String {
    path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default()
}
