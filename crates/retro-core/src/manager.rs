//! Discovery of installed cores in `cores/`.

use crate::core::{core_id_from_path, CoreLib};
use retro_common::system::{systems_for_core, CoreDef, SystemId};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct InstalledCore {
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub systems: Vec<SystemId>,
    /// Extensions reported by the core (only filled for unknown cores).
    pub extensions: Vec<String>,
    pub known: bool,
    pub hw_render: bool,
}

impl InstalledCore {
    /// Part of RetroHub rather than a file in the cores folder.
    pub fn is_builtin(&self) -> bool {
        crate::builtin::is_builtin(&self.path)
    }
}

#[derive(Debug, Default, Clone)]
pub struct CoreManager {
    pub dir: PathBuf,
    pub cores: Vec<InstalledCore>,
}

impl CoreManager {
    /// Scan `dir` for `*_libretro.dylib` (`.dll` on Windows). Known cores are identified by file
    /// name (no loading, keeps start-up fast); unknown ones are loaded once to
    /// read the extensions they support.
    pub fn scan(dir: &Path) -> Self {
        let mut cores = Vec::new();
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let suffix = format!("_libretro.{}", std::env::consts::DLL_EXTENSION);
                if !name.to_ascii_lowercase().ends_with(&suffix) {
                    continue;
                }
                let id = core_id_from_path(&p);
                if let Some(def) = CoreDef::find(&id) {
                    cores.push(InstalledCore {
                        id,
                        path: p,
                        name: def.name.to_string(),
                        systems: def.systems.to_vec(),
                        extensions: Vec::new(),
                        known: true,
                        hw_render: def.hw_render,
                    });
                } else {
                    match CoreLib::load(&p) {
                        Ok(lib) => {
                            let exts = lib.info.valid_extensions.clone();
                            let mut systems: Vec<SystemId> = SystemId::all()
                                .filter(|s| s.def().extensions.iter().any(|x| exts.iter().any(|e| e == x)))
                                .collect();
                            systems.extend(systems_for_core(&id));
                            systems.sort();
                            systems.dedup();
                            cores.push(InstalledCore {
                                name: if lib.info.library_name.is_empty() {
                                    id.clone()
                                } else {
                                    lib.info.library_name.clone()
                                },
                                id,
                                path: p,
                                systems,
                                extensions: exts,
                                known: false,
                                hw_render: false,
                            });
                        }
                        Err(e) => log::warn!("skipping {}: {e:#}", p.display()),
                    }
                }
            }
        }
        // Brambleland is part of RetroHub itself, so it is always there.
        if let Some(def) = CoreDef::find(crate::builtin::ID) {
            cores.push(InstalledCore {
                id: def.id.to_string(),
                path: crate::builtin::path(dir),
                name: def.name.to_string(),
                systems: def.systems.to_vec(),
                extensions: Vec::new(),
                known: true,
                hw_render: false,
            });
        }
        cores.sort_by(|a, b| a.id.cmp(&b.id));
        log::info!("found {} cores in {}", cores.len(), dir.display());
        Self { dir: dir.to_path_buf(), cores }
    }

    pub fn find(&self, id: &str) -> Option<&InstalledCore> {
        self.cores.iter().find(|c| c.id == id)
    }

    pub fn ids(&self) -> Vec<String> {
        self.cores.iter().map(|c| c.id.clone()).collect()
    }

    /// Installed cores able to run `system`, best first.
    pub fn cores_for(&self, system: SystemId) -> Vec<&InstalledCore> {
        let order = system.def().core_order();
        let mut v: Vec<&InstalledCore> = self.cores.iter().filter(|c| c.systems.contains(&system)).collect();
        v.sort_by_key(|c| order.iter().position(|o| *o == c.id).unwrap_or(usize::MAX));
        v
    }

    /// The core to use: explicit preference if installed, else the best one.
    pub fn pick(&self, system: SystemId, preferred: Option<&str>) -> Option<&InstalledCore> {
        if let Some(p) = preferred.and_then(|p| self.find(p)) {
            return Some(p);
        }
        self.cores_for(system).into_iter().next()
    }

    /// Systems with at least one installed core.
    pub fn supported_systems(&self) -> Vec<SystemId> {
        let mut v: Vec<SystemId> = self.cores.iter().flat_map(|c| c.systems.iter().copied()).collect();
        v.sort();
        v.dedup();
        v
    }
}
