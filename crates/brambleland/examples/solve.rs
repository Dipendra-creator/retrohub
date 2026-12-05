//! Prove every stage can be finished: a best-first search over real game
//! frames (enemies removed, moving platforms kept) for a run from the start to
//! the goal gate, or into the guardian's arena.
//!
//!   cargo run --release -p brambleland --example solve [-- <stage numbers>]
use brambleland::level::Foe;
use brambleland::levels::LEVELS;
use brambleland::world::{Ctx, Kind, Phase, World};
use brambleland::{Buttons, Power, Run};
use std::collections::{BinaryHeap, HashSet};

const STEP: usize = 6;
const ACTIONS: [u16; 9] = [
    Buttons::RIGHT,
    Buttons::RIGHT | Buttons::RUN,
    Buttons::RIGHT | Buttons::JUMP,
    Buttons::RIGHT | Buttons::RUN | Buttons::JUMP,
    Buttons::LEFT,
    Buttons::LEFT | Buttons::JUMP,
    Buttons::JUMP,
    0,
    Buttons::LEFT | Buttons::RUN | Buttons::JUMP,
];

struct Node {
    w: World,
    run: Run,
    prev: u16,
    parent: u32,
    action: u8,
    frames: u32,
}

fn key(n: &Node) -> (i32, i32, i32, i32, bool, i32, u32, bool, u32) {
    let p = &n.w.p;
    let plat_near =
        n.w.ents
            .iter()
            .any(|e| matches!(e.kind, Kind::PlatH | Kind::PlatV | Kind::PlatFall) && (e.x - n.w.cam).abs() < 500.0);
    let phase = if plat_near { (n.w.t / 12) % 60 } else { 0 };
    (
        (p.x / 3.0) as i32,
        (p.y / 3.0) as i32,
        (p.vx * 3.0).round() as i32,
        p.vy.round() as i32,
        p.ground,
        (n.w.cam / 24.0) as i32,
        p.plat.unwrap_or(0),
        p.jumping,
        phase,
    )
}

fn solve(idx: usize, power: Power) -> Result<(u32, Vec<u16>), f32> {
    let mut w = World::new(idx, power, false);
    // By default only the level itself is checked; SOLVE_ENEMIES=1 keeps the
    // enemies in (used to record demos).
    if std::env::var("SOLVE_ENEMIES").is_err() {
        w.spawns.retain(|s| matches!(s.foe, Foe::PlatH(_) | Foe::PlatV(_) | Foe::PlatFall));
        w.spawned = vec![false; w.spawns.len()];
    }
    let run = Run { lives: 5, gems: 0, score: 0, power };
    let mut nodes = vec![Node { w, run, prev: 0, parent: u32::MAX, action: 0, frames: 0 }];
    let mut heap = BinaryHeap::new();
    heap.push((0i32, 0i32, 0u32));
    let mut seen = HashSet::new();
    let mut best_x = 0.0f32;
    let mut sfx = Vec::new();
    while let Some((_, _, i)) = heap.pop() {
        if nodes.len() > 1_500_000 {
            break;
        }
        for (a, &act) in ACTIONS.iter().enumerate() {
            let base = &nodes[i as usize];
            let mut w = base.w.clone();
            let mut run = base.run.clone();
            let mut prev = base.prev;
            let mut ok = true;
            let mut done = false;
            for _ in 0..STEP {
                let mut cx = Ctx { run: &mut run, sfx: &mut sfx };
                w.update(Buttons(act), Buttons(prev), &mut cx);
                sfx.clear();
                prev = act;
                match w.phase {
                    Phase::Play => {}
                    Phase::Goal { .. } => {
                        done = true;
                        break;
                    }
                    _ => {
                        ok = false;
                        break;
                    }
                }
                if w.boss_started {
                    done = true;
                    break;
                }
            }
            if !ok || run.power != power {
                continue;
            }
            let frames = base.frames + STEP as u32;
            let node = Node { w, run, prev, parent: i, action: a as u8, frames };
            if done {
                let total = node.frames;
                nodes.push(node);
                let mut path = Vec::new();
                let mut j = (nodes.len() - 1) as u32;
                while j != 0 {
                    let n = &nodes[j as usize];
                    for _ in 0..STEP {
                        path.push(ACTIONS[n.action as usize]);
                    }
                    j = n.parent;
                }
                path.reverse();
                return Ok((total, path));
            }
            if !seen.insert(key(&node)) {
                continue;
            }
            best_x = best_x.max(node.w.p.x);
            let pri = (node.w.p.x / 4.0) as i32;
            let j = nodes.len() as u32;
            heap.push((pri, -(node.frames as i32), j));
            nodes.push(node);
        }
    }
    Err(best_x)
}

fn main() {
    let only: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse::<usize>().ok()).collect();
    let out = std::env::var("SOLVE_OUT").ok();
    let mut failed = false;
    for (idx, def) in LEVELS.iter().enumerate() {
        if !only.is_empty() && !only.contains(&(idx + 1)) {
            continue;
        }
        for power in [Power::Small, Power::Big] {
            let t0 = std::time::Instant::now();
            match solve(idx, power) {
                Ok((frames, path)) => {
                    println!(
                        "{:>4} {:<20} {:?}: solved in {:.1}s of play ({:.1}s search)",
                        brambleland::stage_name(idx),
                        def.name,
                        power,
                        frames as f32 / 60.0,
                        t0.elapsed().as_secs_f32()
                    );
                    if let (Some(dir), Power::Small) = (&out, power) {
                        let s: Vec<String> = path.iter().map(|b| b.to_string()).collect();
                        std::fs::write(format!("{dir}/path-{:02}.txt", idx + 1), s.join(" ")).unwrap();
                    }
                }
                Err(x) => {
                    failed = true;
                    println!(
                        "{:>4} {:<20} {:?}: STUCK, furthest x = {:.0} (tile {})",
                        brambleland::stage_name(idx),
                        def.name,
                        power,
                        x,
                        (x / 16.0) as i32
                    );
                }
            }
        }
    }
    if failed {
        std::process::exit(1);
    }
}
