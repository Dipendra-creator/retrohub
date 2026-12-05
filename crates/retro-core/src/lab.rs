//! A core run in lockstep for research and tools: one frame at a time with
//! exact controller input, direct access to work RAM, and save states in
//! memory. The app uses [`crate::session`]; this is for `retro-lab`, which
//! finds RAM addresses and tests input sequences (mod packs, combos).
//!
//! Software-rendered cores only (no OpenGL context is set up).

use crate::callbacks::{self, with_state, CbState, STATE};
use crate::core::CoreLib;
use crate::ffi::*;
use crate::guard;
use crate::options::Options;
use crate::session::{prepare_content, GameSource};
use anyhow::{bail, Context, Result};
use retro_video::VideoFrame;
use std::collections::HashMap;
use std::ffi::{c_void, CString};
use std::path::Path;

pub struct Lab {
    core: CoreLib,
    frame: VideoFrame,
    frames: u64,
    _rom: Option<Vec<u8>>,
    _path: CString,
}

impl Lab {
    /// Load `core` and start `game` (`entry` picks a file inside an archive).
    pub fn open(
        core: &Path,
        game: &Path,
        entry: Option<String>,
        system_dir: &Path,
        options: HashMap<String, String>,
    ) -> Result<Lab> {
        guard::init_thread();
        let core = CoreLib::load(core)?;
        {
            let mut slot = STATE.lock();
            if slot.is_some() {
                bail!("another core is active");
            }
            let tmp = std::env::temp_dir().join("retrohub-lab");
            let saves = tmp.join("saves");
            std::fs::create_dir_all(&saves)?;
            *slot = Some(CbState::new(
                &system_dir.to_string_lossy(),
                &saves.to_string_lossy(),
                &tmp.to_string_lossy(),
                &core.path.to_string_lossy(),
                Options::with_overrides(options),
            ));
        }
        // SAFETY: valid callbacks for the whole run; plain calls into the core.
        unsafe {
            (core.api.retro_set_environment)(callbacks::environment);
            (core.api.retro_set_video_refresh)(callbacks::video_refresh);
            (core.api.retro_set_audio_sample)(callbacks::audio_sample);
            (core.api.retro_set_audio_sample_batch)(callbacks::audio_sample_batch);
            (core.api.retro_set_input_poll)(callbacks::input_poll);
            (core.api.retro_set_input_state)(callbacks::input_state);
            guard::void(core.api.retro_init).map_err(|c| anyhow::anyhow!("core crashed initialising: {c:?}"))?;
        }
        let (events, _rx) = crossbeam_channel::unbounded();
        let source = GameSource { path: game.to_path_buf(), archive_entry: entry };
        let (path, rom) = prepare_content(&core, &source, &events)?;
        let path_c = CString::new(path.to_string_lossy().as_bytes())?;
        let info = retro_game_info {
            path: path_c.as_ptr(),
            data: rom.as_ref().map_or(std::ptr::null(), |d| d.as_ptr() as *const c_void),
            size: rom.as_ref().map_or(0, |d| d.len()),
            meta: std::ptr::null(),
        };
        // SAFETY: `info` and its buffers outlive the call.
        let loaded = unsafe { guard::bool_ptr(core.api.retro_load_game, &info) }
            .map_err(|c| anyhow::anyhow!("core crashed loading the game: {c:?}"))?;
        if !loaded {
            bail!("the core refused {}", path.display());
        }
        let mut av = retro_system_av_info::default();
        // SAFETY: valid out-pointer.
        unsafe { (core.api.retro_get_system_av_info)(&mut av) };
        with_state(|s| s.av_info = av);
        for port in 0..2 {
            // SAFETY: plain call into the core.
            unsafe { (core.api.retro_set_controller_port_device)(port, RETRO_DEVICE_JOYPAD) };
        }
        Ok(Lab { core, frame: VideoFrame::default(), frames: 0, _rom: rom, _path: path_c })
    }

    /// Run one frame with these joypad buttons on ports 1 and 2
    /// (bit n = `RETRO_DEVICE_ID_JOYPAD_n`).
    pub fn step(&mut self, p1: u16, p2: u16) -> Result<()> {
        with_state(|s| s.pad_override = [Some(p1), Some(p2), None, None]);
        // SAFETY: the game is loaded.
        unsafe { guard::void(self.core.api.retro_run) }.map_err(|c| anyhow::anyhow!("core crashed: {c:?}"))?;
        self.frames += 1;
        with_state(|s| {
            s.audio.clear();
            if s.frame_ready && !s.frame_dupe {
                std::mem::swap(&mut self.frame, &mut s.frame);
            }
            s.frame_ready = false;
            s.frame_dupe = false;
            s.messages.clear();
        });
        Ok(())
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// The last picture the core drew.
    pub fn frame(&self) -> &VideoFrame {
        &self.frame
    }

    /// Work RAM (`RETRO_MEMORY_SYSTEM_RAM`).
    pub fn ram(&mut self) -> Result<&mut [u8]> {
        // SAFETY: the core owns this memory while the game is loaded; we only
        // touch it between frames, on this thread.
        unsafe {
            let size = (self.core.api.retro_get_memory_size)(RETRO_MEMORY_SYSTEM_RAM);
            let data = (self.core.api.retro_get_memory_data)(RETRO_MEMORY_SYSTEM_RAM);
            if size == 0 || data.is_null() {
                bail!("this core does not expose its work RAM");
            }
            Ok(std::slice::from_raw_parts_mut(data as *mut u8, size))
        }
    }

    pub fn save_state(&mut self) -> Result<Vec<u8>> {
        // SAFETY: plain calls into the core with a buffer of the size it asked for.
        unsafe {
            let size = guard::size(self.core.api.retro_serialize_size).map_err(|c| anyhow::anyhow!("{c:?}"))?;
            let mut buf = vec![0u8; size];
            let ok = (self.core.api.retro_serialize)(buf.as_mut_ptr() as *mut c_void, size);
            if !ok {
                bail!("the core could not save a state");
            }
            Ok(buf)
        }
    }

    pub fn load_state(&mut self, data: &[u8]) -> Result<()> {
        // SAFETY: the buffer outlives the call.
        let ok = unsafe { (self.core.api.retro_unserialize)(data.as_ptr() as *const c_void, data.len()) };
        if !ok {
            bail!("the core rejected the state");
        }
        Ok(())
    }

    /// Load a RetroHub state file (`.state`: the core's raw serialisation).
    pub fn load_state_file(&mut self, path: &Path) -> Result<()> {
        let data = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        self.load_state(&data)
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        // SAFETY: plain calls into the core, then the callback state goes.
        unsafe {
            let _ = guard::void(self.core.api.retro_unload_game);
            let _ = guard::void(self.core.api.retro_deinit);
        }
        STATE.lock().take();
    }
}
