//! Headless runner: loads a core + game through the real emulator session,
//! optionally presses buttons on a schedule, and writes PNG screenshots.
//!
//! ```text
//! retro-headless --core cores/fceumm_libretro.dylib --rom game.nes \
//!     --frames 600 --shots 120,300,600 --out /tmp/shot \
//!     --press start@150-160 --press a@200-260 --state-test 400
//! ```
//! Buttons: up down left right a b x y l r l2 r2 start select.

use anyhow::{bail, Context, Result};
use retro_common::config::InputConfig;
use retro_core::{Command, Event, GameSource, Session, SessionConfig};
use retro_input::InputManager;
use retro_video::{FilterMode, VideoFrame};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

struct Press {
    button: String,
    from: u64,
    to: u64,
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let mut args = std::env::args().skip(1);
    let mut core: Option<PathBuf> = None;
    let mut rom: Option<PathBuf> = None;
    let mut entry: Option<String> = None;
    let mut frames: u64 = 300;
    let mut shots: Vec<u64> = Vec::new();
    let mut out = PathBuf::from("shot");
    let mut presses: Vec<Press> = Vec::new();
    let mut system = String::from("unknown");
    let mut state_test: Option<u64> = None;
    let mut fast = false;
    let mut bios: Option<PathBuf> = None;
    let mut options: HashMap<String, String> = HashMap::new();
    while let Some(a) = args.next() {
        let mut val = || args.next().context(format!("{a} needs a value"));
        match a.as_str() {
            "--core" => core = Some(PathBuf::from(val()?)),
            "--rom" => rom = Some(PathBuf::from(val()?)),
            "--entry" => entry = Some(val()?),
            "--frames" => frames = val()?.parse()?,
            "--shots" => shots = val()?.split(',').map(|s| s.trim().parse()).collect::<Result<_, _>>()?,
            "--out" => out = PathBuf::from(val()?),
            "--system" => system = val()?,
            "--bios" => bios = Some(PathBuf::from(val()?)),
            "--fast" => fast = true,
            "--state-test" => state_test = Some(val()?.parse()?),
            "--option" => {
                let v = val()?;
                let (k, x) = v.split_once('=').context("--option key=value")?;
                options.insert(k.into(), x.into());
            }
            "--press" => {
                let v = val()?;
                let (b, range) = v.split_once('@').context("--press button@from-to")?;
                let (f, t) = range.split_once('-').context("--press button@from-to")?;
                presses.push(Press { button: b.into(), from: f.parse()?, to: t.parse()? });
            }
            other => bail!("unknown argument {other}"),
        }
    }
    let core = core.context("--core is required")?;
    if shots.is_empty() {
        shots.push(frames);
    }

    let keymap = InputConfig::default_keyboard();
    let input = InputManager::new(InputConfig::default());
    let tmp = std::env::temp_dir().join("retrohub-headless");
    std::fs::create_dir_all(&tmp)?;
    let cfg = SessionConfig {
        core_id: retro_core::core::core_id_from_path(&core),
        core_path: core,
        system_slug: system,
        analog_core: false,
        game: rom.map(|path| GameSource { path, archive_entry: entry }),
        system_dir: bios.unwrap_or_else(|| tmp.join("bios")),
        save_dir: tmp.join("saves"),
        assets_dir: tmp.join("assets"),
        sram_path: None,
        states_dir: tmp.join("states"),
        screenshots_dir: tmp.join("shots"),
        screenshot_stem: "headless".into(),
        option_overrides: options,
        volume: 0.0,
        muted: true,
        latency_ms: 64,
        filter: FilterMode::Smooth,
        auto_load_state: false,
        auto_save_state: false,
        input: Some(input.clone()),
        max_frames: Some(frames),
        unthrottled: fast,
        no_audio: true,
    };

    let started = Instant::now();
    let mut session = Session::start(cfg)?;
    let mut last = VideoFrame::default();
    let mut next_shot = 0usize;
    let mut state_saved = false;
    let mut state_loaded = false;
    let mut stopped_err: Option<String> = None;
    let mut held: Vec<String> = Vec::new();
    loop {
        while let Ok(f) = session.frames.try_recv() {
            last = f;
        }
        let n = session.stats.frames.load(Ordering::Relaxed);

        // Scripted input.
        let want: Vec<String> = presses
            .iter()
            .filter(|p| n >= p.from && n <= p.to)
            .filter_map(|p| keymap.get(&p.button).cloned())
            .collect();
        for k in &held {
            if !want.contains(k) {
                input.set_key(k, false);
            }
        }
        for k in &want {
            input.set_key(k, true);
        }
        held = want;

        if let Some(at) = state_test {
            if n >= at && !state_saved {
                session.send(Command::SaveState(1));
                state_saved = true;
            }
            if n >= at + 60 && state_saved && !state_loaded {
                session.send(Command::LoadState(1));
                state_loaded = true;
            }
        }

        while next_shot < shots.len() && n >= shots[next_shot] && !last.is_empty() {
            let p = PathBuf::from(format!("{}-{:05}.png", out.display(), shots[next_shot]));
            last.save_png(&p)?;
            println!("screenshot frame {} -> {} ({}x{})", shots[next_shot], p.display(), last.width, last.height);
            next_shot += 1;
        }

        let mut done = false;
        while let Ok(ev) = session.events.try_recv() {
            match ev {
                Event::Started(info) => println!(
                    "started: {} {} — {:.3} fps, {:.0} Hz, {}x{}, aspect {:.3}, hw={}",
                    info.core_name,
                    info.core_version,
                    info.fps,
                    info.sample_rate,
                    info.base_size.0,
                    info.base_size.1,
                    info.aspect,
                    info.hw_render
                ),
                Event::Message(m) => println!("message: {m}"),
                Event::Error(e) => println!("error: {e}"),
                Event::StateSaved(s) => println!("state saved to slot {s}"),
                Event::StateLoaded(s) => println!("state loaded from slot {s}"),
                Event::Screenshot(p) => println!("screenshot {}", p.display()),
                Event::Options(o) => println!("core options: {}", o.len()),
                Event::Stopped { error, .. } => {
                    stopped_err = error;
                    done = true;
                }
            }
        }
        if done {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    while let Ok(f) = session.frames.try_recv() {
        last = f;
    }
    for s in &shots[next_shot..] {
        if !last.is_empty() {
            let p = PathBuf::from(format!("{}-{:05}.png", out.display(), s));
            last.save_png(&p)?;
            println!("screenshot frame {s} (final) -> {}", p.display());
        }
    }
    session.stop();
    let n = session.stats.frames.load(Ordering::Relaxed);
    let secs = started.elapsed().as_secs_f64();
    println!("ran {n} frames in {secs:.2}s ({:.1} fps)", n as f64 / secs);
    if let Some(e) = stopped_err {
        bail!("session ended with error: {e}");
    }
    Ok(())
}
