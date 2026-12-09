//! Headless runner: loads a core + game through the real emulator session,
//! optionally presses buttons on a schedule, and writes PNG screenshots.
//!
//! ```text
//! retro-headless --core cores/fceumm_libretro.dylib --rom game.nes \
//!     --frames 600 --shots 120,300,600 --out /tmp/shot \
//!     --press start@150-160 --press a@200-260 --state-test 400
//! ```
//! Buttons: up down left right a b x y l r l2 r2 start select.
//! `--load-state file.state` starts from a RetroHub save state.
//!
//! Mods / RAM (addresses in system RAM, decimal or 0x hex):
//! `--freeze 0x75a=8` (every frame), `--freeze 0x9f=0xfc@a` (while A is held),
//! `--poke 300:0x756=2,0x754=0` (once, at frame 300), `--watch 0x75a,0x75e`
//! (printed at every screenshot), `--freeze-from 400` (start freezing at frame 400).
//! `--mod lives --mod power=Fire` uses the built-in mod pack for the ROM: toggles
//! freeze from `--freeze-from`, actions and choices are poked at that frame.

use anyhow::{bail, Context, Result};
use retro_common::config::{InputConfig, RetroButton};
use retro_common::mods::{self, Freeze, ModKind, ModState, RamWrite};
use retro_core::{Command, Event, GameSource, Session, SessionConfig};
use retro_input::InputManager;
use retro_video::{FilterMode, VideoFrame};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

fn num(s: &str) -> Result<u32> {
    let s = s.trim();
    Ok(match s.strip_prefix("0x") {
        Some(h) => u32::from_str_radix(h, 16)?,
        None => s.parse()?,
    })
}

fn write(s: &str) -> Result<RamWrite> {
    let (a, v) = s.split_once('=').context("expected addr=value")?;
    Ok(RamWrite { addr: num(a)?, value: u8::try_from(num(v)?)? })
}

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
    let mut load_state: Option<PathBuf> = None;
    let mut fast = false;
    let mut bios: Option<PathBuf> = None;
    let mut options: HashMap<String, String> = HashMap::new();
    let mut freezes: Vec<Freeze> = Vec::new();
    let mut pokes: Vec<(u64, Vec<RamWrite>)> = Vec::new();
    let mut watch: Vec<u32> = Vec::new();
    let mut freeze_from: u64 = 0;
    let mut mod_args: Vec<String> = Vec::new();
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
            "--load-state" => load_state = Some(PathBuf::from(val()?)),
            "--option" => {
                let v = val()?;
                let (k, x) = v.split_once('=').context("--option key=value")?;
                options.insert(k.into(), x.into());
            }
            "--freeze" => {
                let v = val()?;
                let (w, held) = match v.split_once('@') {
                    Some((w, b)) => (w.to_string(), Some(button(b)?)),
                    None => (v.clone(), None),
                };
                let w = write(&w)?;
                freezes.push(Freeze { addr: w.addr, value: w.value, held });
            }
            "--poke" => {
                let v = val()?;
                let (f, ws) = v.split_once(':').context("--poke frame:addr=value[,addr=value]")?;
                pokes.push((f.parse()?, ws.split(',').map(write).collect::<Result<_>>()?));
            }
            "--mod" => mod_args.push(val()?),
            "--freeze-from" => freeze_from = val()?.parse()?,
            "--watch" => watch = val()?.split(',').map(num).collect::<Result<_>>()?,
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
    if !mod_args.is_empty() {
        let packs = mods::load_packs(std::path::Path::new("/nonexistent"));
        let sys: retro_common::system::SystemId = serde_plain_system(&system).context("--mod needs --system")?;
        let title =
            rom.as_ref().and_then(|r| r.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let pack = mods::pack_for(&packs, sys, &title, None).with_context(|| format!("no mod pack for {title}"))?;
        let mut state = ModState::default();
        let mut once = Vec::new();
        for a in &mod_args {
            let (id, opt) = a.split_once('=').map_or((a.as_str(), None), |(i, o)| (i, Some(o)));
            let m = pack.mods.iter().find(|m| m.id == id).with_context(|| format!("no mod {id} in {}", pack.id))?;
            match (m.kind, opt) {
                (ModKind::Toggle | ModKind::Combos, _) => {
                    state.on.insert(m.id.clone());
                }
                (ModKind::Action, _) => once.extend(m.set.iter().copied()),
                (ModKind::Choice, Some(o)) => {
                    let i = m.options.iter().position(|x| x.label == o).with_context(|| format!("no option {o}"))?;
                    state.picked.insert(m.id.clone(), i);
                    once.extend(m.options[i].set.iter().copied());
                }
                (ModKind::Choice, None) => bail!("--mod {id}=<option>"),
            }
        }
        println!("mod pack {}: {:?}", pack.id, mod_args);
        freezes.extend(state.freezes(pack));
        if !once.is_empty() {
            pokes.push((freeze_from, once));
        }
        if watch.is_empty() {
            watch = pack.watch_addrs();
        }
    }
    if shots.is_empty() {
        shots.push(frames);
    }

    let keymap = InputConfig::default_keyboard();
    let input = InputManager::new(InputConfig::default());
    let tmp = std::env::temp_dir().join("retrohub-headless");
    std::fs::create_dir_all(tmp.join("states"))?;
    if let Some(p) = &load_state {
        // The session loads `auto.state` from its states folder at start.
        std::fs::copy(p, tmp.join("states/auto.state")).with_context(|| format!("could not read {}", p.display()))?;
    }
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
        auto_load_state: load_state.is_some(),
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
    let mut freezes_sent = freezes.is_empty();
    if !watch.is_empty() {
        session.send(Command::Watch(watch.clone()));
    }
    pokes.sort_by_key(|p| p.0);
    let mut next_poke = 0usize;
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

        if !freezes_sent && n >= freeze_from {
            session.send(Command::SetFreezes(freezes.clone()));
            freezes_sent = true;
        }
        while next_poke < pokes.len() && n >= pokes[next_poke].0 {
            session.send(Command::Poke(pokes[next_poke].1.clone()));
            println!("poke at frame {n}: {:?}", pokes[next_poke].1);
            next_poke += 1;
        }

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
            if !watch.is_empty() {
                let v = session.stats.ram_watch.lock().clone();
                let pairs: Vec<String> = watch.iter().zip(v).map(|(a, v)| format!("{a:#05x}={v}")).collect();
                println!(
                    "  ram: {} (system RAM {} bytes)",
                    pairs.join(" "),
                    session.stats.ram_size.load(Ordering::Relaxed)
                );
            }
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

fn button(name: &str) -> Result<RetroButton> {
    RetroButton::ALL
        .into_iter()
        .find(|b| format!("{b:?}").eq_ignore_ascii_case(name))
        .with_context(|| format!("unknown button {name}"))
}

fn serde_plain_system(s: &str) -> Option<retro_common::system::SystemId> {
    retro_common::system::SystemId::from_slug(s)
}
