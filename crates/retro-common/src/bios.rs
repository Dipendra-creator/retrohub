//! BIOS presence and checksum verification.

use crate::system::{BiosDef, SystemId, BIOS};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct BiosStatus {
    pub def: &'static BiosDef,
    pub present: bool,
    /// `Some(true)` when the SHA-1 matched, `Some(false)` on mismatch,
    /// `None` when not checked (missing file or no reference hash).
    pub hash_ok: Option<bool>,
}

/// Check every known BIOS file in `bios_dir`.
pub fn check_all(bios_dir: &Path) -> Vec<BiosStatus> {
    BIOS.iter().map(|d| check_one(bios_dir, d)).collect()
}

pub fn check_one(bios_dir: &Path, def: &'static BiosDef) -> BiosStatus {
    let path = bios_dir.join(def.file);
    if def.file.ends_with('/') {
        let present = std::fs::read_dir(&path)
            .map(|mut rd| rd.any(|e| e.map(|e| e.path().is_file()).unwrap_or(false)))
            .unwrap_or(false);
        return BiosStatus { def, present, hash_ok: None };
    }
    let present = path.is_file();
    let hash_ok = if present && !def.sha1.is_empty() {
        let small = std::fs::metadata(&path).map(|m| m.len() < 32 * 1024 * 1024).unwrap_or(false);
        if small {
            crate::hash::file_sha1(&path).ok().map(|h| h.eq_ignore_ascii_case(def.sha1))
        } else {
            None
        }
    } else {
        None
    };
    BiosStatus { def, present, hash_ok }
}

/// A requirement group that is not satisfied.
#[derive(Debug, Clone)]
pub struct MissingBios {
    pub system: SystemId,
    /// Any one of these files satisfies the requirement.
    pub files: Vec<&'static BiosDef>,
}

/// Required BIOS groups that are missing for the installed cores.
/// A group is satisfied when any one of its files is present.
pub fn missing_required(bios_dir: &Path, installed_cores: &[String]) -> Vec<MissingBios> {
    let statuses = check_all(bios_dir);
    let mut groups: BTreeMap<&str, (SystemId, bool, Vec<&'static BiosDef>, bool)> = BTreeMap::new();
    for st in &statuses {
        let relevant = st.def.cores.iter().any(|c| !has_hle_bios(c) && installed_cores.iter().any(|i| i == c));
        if !relevant {
            continue;
        }
        let entry = groups.entry(st.def.group).or_insert((st.def.system, false, Vec::new(), false));
        entry.1 |= st.present;
        entry.2.push(st.def);
        entry.3 |= st.def.required;
    }
    groups
        .into_values()
        .filter(|(_, present, _, required)| *required && !*present)
        .map(|(system, _, files, _)| MissingBios { system, files })
        .collect()
}

/// Cores that run without a BIOS dump thanks to a built-in (HLE) replacement.
/// A real dump still improves compatibility, but it is never required.
const HLE_BIOS_CORES: &[&str] = &["pcsx_rearmed"];

/// Does `core_id` have its own BIOS replacement?
pub fn has_hle_bios(core_id: &str) -> bool {
    HLE_BIOS_CORES.contains(&core_id)
}

/// Missing required BIOS for one system and core (used before launching).
pub fn missing_for(bios_dir: &Path, system: SystemId, core_id: &str) -> Vec<&'static BiosDef> {
    if has_hle_bios(core_id) {
        return Vec::new();
    }
    missing_required(bios_dir, &[core_id.to_string()])
        .into_iter()
        .filter(|m| m.system == system)
        .flat_map(|m| m.files)
        .collect()
}
