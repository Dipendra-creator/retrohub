//! Drive a libretro core frame by frame from another program (research for
//! mod packs and combos). Start it with the game, then send one command per
//! line on stdin; each answers with one line starting with `ok` or `err`.
//!
//! ```text
//! retro-lab --core cores/pcsx_rearmed_libretro.dylib --rom game.cue [--bios dir] [--option k=v]
//!
//! loadfile <path>          load a RetroHub .state file
//! step <n> <p1> [p2]       run n frames holding these joypad masks (decimal or 0x hex)
//! play <p2> <m1> <m2> ...  run one frame per mask on port 1 (port 2 held at p2)
//! save <name> / load <name>   save states kept in memory
//! savefile <path>          write the current state to a file
//! ram <path>               dump work RAM
//! peek <addr> <len>        read work RAM (hex)
//! poke <addr> <hex bytes>  write work RAM
//! shot <path>              save the last picture as PNG
//! pack <path>              load a mod pack's [combos] (buttons, hold, gap)
//! fighters <atk-facing> <dummy-facing> <dummy-health>   RAM addresses for trials
//! trial <port> <guard> <tail> <input>
//!     play a combo on <port> (the other port is the dummy) and report the
//!     hits and damage the dummy took: `hits=N dmg=D first=F last=L len=T
//!     trace=frame:damage,...`. The dummy walks forward until it is hit, then
//!     `stand` guards, `crouch` guards low, `none` keeps walking in.
//! branch <port> <guard> <tail> <guarding 0|1> <snap-frame> <snap-name> <input>
//!     like trial, but the dummy starts guarding when <guarding> is 1, and the
//!     state after <snap-frame> frames is kept as <snap-name> (-1: none), so
//!     longer combos can continue from there.
//! frames / quit
//! ```
//!
//! Joypad bits follow libretro: B=0 Y=1 Select=2 Start=3 Up=4 Down=5 Left=6
//! Right=7 A=8 X=9 L=10 R=11 L2=12 R2=13 L3=14 R3=15.
use anyhow::{bail, Context, Result};
use retro_common::combos::ComboSet;
use retro_core::lab::Lab;
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;

fn num(s: &str) -> Result<u64> {
    let s = s.trim();
    Ok(match s.strip_prefix("0x") {
        Some(h) => u64::from_str_radix(h, 16)?,
        None => s.parse()?,
    })
}

/// How a trial is run.
struct Trial<'a> {
    /// The attacker's port; the dummy is on the other one.
    port: usize,
    /// What the dummy does once hit: `stand`, `crouch` or `none`.
    guard: &'a str,
    /// Frames to keep watching after the input ends.
    tail: usize,
    /// The dummy guards from the start (it was hit before).
    guarding: bool,
    /// Keep the state from just before this frame.
    snap_at: Option<usize>,
}

fn trial(
    lab: &mut Lab,
    set: &ComboSet,
    (atk_facing, dummy_facing, dummy_health): (usize, usize, usize),
    t: &Trial,
    input: &str,
) -> Result<(String, Option<Vec<u8>>)> {
    let Trial { port, guard, tail, guarding, snap_at } = *t;
    const LEFT: u16 = 1 << 6;
    const RIGHT: u16 = 1 << 7;
    const DOWN: u16 = 1 << 5;
    let read = |lab: &mut Lab| -> Result<(bool, i16)> {
        let ram = lab.ram()?;
        let hp = i16::from_le_bytes([ram[dummy_health], ram[dummy_health + 1]]);
        Ok((ram[atk_facing] != 0, hp))
    };
    let (faces_left, start) = read(lab)?;
    let masks = set.frames(input, faces_left)?;
    let (mut prev, mut hits, mut first, mut last) = (start, 0, None, None);
    let mut trace = Vec::new();
    let mut snapshot = None;
    for i in 0..masks.len() + tail {
        if snap_at == Some(i) {
            snapshot = Some(lab.save_state()?);
        }
        let ram = lab.ram()?;
        let dl = ram[dummy_facing] != 0;
        let fwd = if dl { LEFT } else { RIGHT };
        let dummy = match (first.is_some() || guarding, guard) {
            (false, _) | (true, "none") => fwd,
            (true, "crouch") => DOWN | if dl { RIGHT } else { LEFT },
            _ => 0,
        };
        let atk = masks.get(i).copied().unwrap_or(0);
        if port == 0 {
            lab.step(atk, dummy)?;
        } else {
            lab.step(dummy, atk)?;
        }
        let (_, hp) = read(lab)?;
        if hp > prev {
            break; // the round was reset
        }
        if hp < prev {
            hits += 1;
            first.get_or_insert(i);
            last = Some(i);
            trace.push(format!("{i}:{}", prev - hp));
        }
        prev = hp;
    }
    let text = format!(
        "hits={hits} dmg={} first={} last={} len={} trace={}",
        start - prev,
        first.map_or(-1, |f| f as i64),
        last.map_or(-1, |f| f as i64),
        masks.len(),
        trace.join(",")
    );
    Ok((text, snapshot))
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let mut args = std::env::args().skip(1);
    let (mut core, mut rom, mut entry, mut bios) = (None, None, None, None);
    let mut options = HashMap::new();
    while let Some(a) = args.next() {
        let mut val = || args.next().context(format!("{a} needs a value"));
        match a.as_str() {
            "--core" => core = Some(PathBuf::from(val()?)),
            "--rom" => rom = Some(PathBuf::from(val()?)),
            "--entry" => entry = Some(val()?),
            "--bios" => bios = Some(PathBuf::from(val()?)),
            "--option" => {
                let v = val()?;
                let (k, x) = v.split_once('=').context("--option key=value")?;
                options.insert(k.to_string(), x.to_string());
            }
            other => bail!("unknown argument {other}"),
        }
    }
    let core = core.context("--core is required")?;
    let rom = rom.context("--rom is required")?;
    let bios = bios.unwrap_or_else(|| std::env::temp_dir().join("retrohub-lab").join("bios"));
    std::fs::create_dir_all(&bios)?;
    let mut lab = Lab::open(&core, &rom, entry, &bios, options)?;
    let mut slots: HashMap<String, Vec<u8>> = HashMap::new();
    let mut combos: Option<ComboSet> = None;
    let mut fighters = (0usize, 0usize, 0usize);
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    writeln!(out, "ok ready")?;
    out.flush()?;
    for line in stdin.lock().lines() {
        let line = line?;
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.is_empty() {
            continue;
        }
        // File paths are the rest of the line (they may contain spaces).
        let rest = line.trim().split_once(char::is_whitespace).map(|(_, r)| r.trim()).unwrap_or("");
        let path = || -> Result<&std::path::Path> {
            if rest.is_empty() {
                bail!("{} needs a path", w[0]);
            }
            Ok(std::path::Path::new(rest))
        };
        let reply = (|| -> Result<String> {
            Ok(match w[0] {
                "quit" => return Ok("quit".into()),
                "frames" => format!("{}", lab.frames()),
                "loadfile" => {
                    lab.load_state_file(path()?)?;
                    String::new()
                }
                "savefile" => {
                    let s = lab.save_state()?;
                    std::fs::write(path()?, s)?;
                    String::new()
                }
                "step" => {
                    let n = num(w.get(1).context("n")?)?;
                    let p1 = num(w.get(2).unwrap_or(&"0"))? as u16;
                    let p2 = num(w.get(3).unwrap_or(&"0"))? as u16;
                    for _ in 0..n {
                        lab.step(p1, p2)?;
                    }
                    String::new()
                }
                "play" => {
                    let p2 = num(w.get(1).context("p2")?)? as u16;
                    for m in &w[2..] {
                        lab.step(num(m)? as u16, p2)?;
                    }
                    String::new()
                }
                "save" => {
                    let s = lab.save_state()?;
                    slots.insert(w.get(1).context("name")?.to_string(), s);
                    String::new()
                }
                "load" => {
                    let s = slots.get(*w.get(1).context("name")?).context("no such slot")?.clone();
                    lab.load_state(&s)?;
                    String::new()
                }
                "ram" => {
                    let ram = lab.ram()?.to_vec();
                    std::fs::write(path()?, &ram)?;
                    format!("{}", ram.len())
                }
                "peek" => {
                    let a = num(w.get(1).context("addr")?)? as usize;
                    let n = num(w.get(2).unwrap_or(&"1"))? as usize;
                    let ram = lab.ram()?;
                    let end = (a + n).min(ram.len());
                    ram[a.min(end)..end].iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join("")
                }
                "poke" => {
                    let a = num(w.get(1).context("addr")?)? as usize;
                    let hex = w.get(2).context("bytes")?;
                    let ram = lab.ram()?;
                    for (i, ch) in hex.as_bytes().chunks(2).enumerate() {
                        let b = u8::from_str_radix(std::str::from_utf8(ch)?, 16)?;
                        *ram.get_mut(a + i).context("outside RAM")? = b;
                    }
                    String::new()
                }
                "pack" => {
                    let pack = retro_common::mods::ModPack::parse(&std::fs::read_to_string(path()?)?)?;
                    combos = Some(pack.combos.context("the pack has no [combos]")?);
                    String::new()
                }
                "fighters" => {
                    fighters = (
                        num(w.get(1).context("attacker facing")?)? as usize,
                        num(w.get(2).context("dummy facing")?)? as usize,
                        num(w.get(3).context("dummy health")?)? as usize,
                    );
                    String::new()
                }
                "trial" => {
                    let set = combos.as_ref().context("load a pack first")?;
                    let port = num(w.get(1).context("port")?)? as usize;
                    let guard = *w.get(2).context("guard")?;
                    let tail = num(w.get(3).context("tail")?)? as usize;
                    let input = w.get(4..).context("input")?.join(" ");
                    let t = Trial { port, guard, tail, guarding: false, snap_at: None };
                    trial(&mut lab, set, fighters, &t, &input)?.0
                }
                "branch" => {
                    let set = combos.as_ref().context("load a pack first")?;
                    let port = num(w.get(1).context("port")?)? as usize;
                    let guard = *w.get(2).context("guard")?;
                    let tail = num(w.get(3).context("tail")?)? as usize;
                    let guarding = *w.get(4).context("guarding")? == "1";
                    let snap: i64 = w.get(5).context("snap frame")?.parse()?;
                    let name = w.get(6).context("snap name")?.to_string();
                    let input = w.get(7..).context("input")?.join(" ");
                    let t = Trial { port, guard, tail, guarding, snap_at: usize::try_from(snap).ok() };
                    let (r, state) = trial(&mut lab, set, fighters, &t, &input)?;
                    if let Some(st) = state {
                        slots.insert(name, st);
                    }
                    r
                }
                "shot" => {
                    lab.frame().save_png(path()?)?;
                    String::new()
                }
                other => bail!("unknown command {other}"),
            })
        })();
        match reply {
            Ok(r) if r == "quit" => {
                writeln!(out, "ok bye")?;
                break;
            }
            Ok(r) => writeln!(out, "ok {r}")?,
            Err(e) => writeln!(out, "err {e:#}")?,
        }
        out.flush()?;
    }
    Ok(())
}
