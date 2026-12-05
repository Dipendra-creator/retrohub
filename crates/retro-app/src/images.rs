//! Cover art and save-state thumbnails, decoded into GPUI images.
//!
//! Images are cached by path and refreshed when the file's modification time
//! changes (save-state thumbnails are overwritten in place).

use gpui_kit::RenderImage;
use retro_common::library::GameEntry;
use retro_common::AppPaths;
use smallvec::SmallVec;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

struct Entry {
    mtime: Option<SystemTime>,
    image: Option<Arc<RenderImage>>,
    /// Nearly black everywhere (e.g. a screenshot taken during a fade).
    blank: bool,
    checked: Instant,
}

#[derive(Default)]
pub struct ImageCache {
    entries: HashMap<PathBuf, Entry>,
    covers: HashMap<String, (Option<PathBuf>, Instant)>,
}

/// How often a cached file is re-checked on disk.
const RECHECK: Duration = Duration::from_secs(2);
const MAX_SIDE: u32 = 512;

impl ImageCache {
    /// Decoded image for `path`, or `None` if missing / unreadable.
    pub fn get(&mut self, path: &Path) -> Option<Arc<RenderImage>> {
        self.entry(path).image.clone()
    }

    fn entry(&mut self, path: &Path) -> &Entry {
        let now = Instant::now();
        let mtime = match self.entries.get(path) {
            Some(e) if now.duration_since(e.checked) < RECHECK => None,
            _ => Some(std::fs::metadata(path).and_then(|m| m.modified()).ok()),
        };
        if let Some(mtime) = mtime {
            let fresh = self.entries.get(path).is_some_and(|e| e.mtime == mtime);
            if fresh {
                if let Some(e) = self.entries.get_mut(path) {
                    e.checked = now;
                }
            } else {
                let loaded = mtime.and_then(|_| load(path));
                let blank = loaded.as_ref().is_some_and(|(_, b)| *b);
                self.entries.insert(
                    path.to_path_buf(),
                    Entry { mtime, image: loaded.map(|(img, _)| Arc::new(img)), blank, checked: now },
                );
            }
        }
        &self.entries[path]
    }

    /// Cover for a game: user art first, then the last auto-save screenshot.
    pub fn cover(&mut self, paths: &AppPaths, game: &GameEntry) -> Option<Arc<RenderImage>> {
        let now = Instant::now();
        let cached = self.covers.get(&game.id).cloned();
        let path = match cached {
            Some((p, t)) if now.duration_since(t) < Duration::from_secs(5) => p,
            _ => {
                let p = find_cover(paths, game);
                self.covers.insert(game.id.clone(), (p.clone(), now));
                p
            }
        };
        let entry = self.entry(&path?);
        if entry.blank {
            return None;
        }
        entry.image.clone()
    }
}

fn find_cover(paths: &AppPaths, game: &GameEntry) -> Option<PathBuf> {
    let stem = retro_common::paths::stem(&game.path);
    let title = retro_common::paths::sanitize(&game.title);
    let slug = game.system.slug();
    let mut candidates = Vec::new();
    for name in [&stem, &title] {
        for ext in ["png", "jpg", "jpeg"] {
            candidates.push(paths.covers.join(slug).join(format!("{name}.{ext}")));
            candidates.push(paths.covers.join(format!("{name}.{ext}")));
        }
    }
    if let Some(dir) = game.path.parent() {
        for ext in ["png", "jpg"] {
            candidates.push(dir.join(format!("{stem}.{ext}")));
            candidates.push(dir.join("covers").join(format!("{stem}.{ext}")));
        }
    }
    let states = paths.states_for(&game.state_key());
    candidates.push(states.join("auto.png"));
    candidates.into_iter().find(|p| p.is_file()).or_else(|| newest_slot_thumb(&states))
}

fn newest_slot_thumb(dir: &Path) -> Option<PathBuf> {
    let rd = std::fs::read_dir(dir).ok()?;
    rd.flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "png"))
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
}

/// Decode to BGRA (what GPUI's RenderImage expects), capped to MAX_SIDE.
/// Also reports whether the picture is blank (nearly black everywhere).
fn load(path: &Path) -> Option<(RenderImage, bool)> {
    let img = image::open(path).ok()?;
    let img = if img.width() > MAX_SIDE || img.height() > MAX_SIDE { img.thumbnail(MAX_SIDE, MAX_SIDE) } else { img };
    let mut rgba = img.to_rgba8();
    let mut brightest = 0u8;
    for px in rgba.pixels_mut() {
        brightest = brightest.max(px.0[0]).max(px.0[1]).max(px.0[2]);
        px.0.swap(0, 2);
    }
    let blank = brightest < 12;
    Some((RenderImage::new(SmallVec::from_elem(image::Frame::new(rgba), 1)), blank))
}
