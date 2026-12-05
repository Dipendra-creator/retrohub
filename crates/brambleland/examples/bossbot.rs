//! Fight each guardian with a simple bot to check the fights can be won:
//! `cargo run --release -p brambleland --example bossbot`
use brambleland::level::BossKind;
use brambleland::levels::LEVELS;
use brambleland::world::{Ctx, Kind, Outcome, Phase, World, PW};
use brambleland::{Buttons, Power, Run};

fn rng(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}

fn fight(idx: usize, power: Power, seed: u32) -> (bool, u32, i32) {
    let mut w = World::new(idx, power, false);
    let (bx, kind) = w.boss.expect("a keep");
    let ph = if power == Power::Small { 14.0 } else { 26.0 };
    w.p.x = (bx + 5) as f32 * 16.0;
    w.p.y = 11.0 * 16.0 - ph;
    w.cam = (bx * 16) as f32 - 60.0;
    let mut run = Run { lives: 5, gems: 0, score: 0, power };
    let mut sfx = Vec::new();
    let mut prev = Buttons(0);
    let mut s = seed.max(1);
    let mut hold = 0;
    for f in 0..60 * 120 {
        let pc = w.p.x + PW / 2.0;
        let mut b = 0u16;
        let boss = w.ents.iter().find(|e| e.kind == Kind::Boss && e.dying == 0).cloned();
        if let Some(e) = &boss {
            let dx = e.cx() - pc;
            let toward = if dx > 0.0 { Buttons::RIGHT } else { Buttons::LEFT };
            let away = if dx > 0.0 { Buttons::LEFT } else { Buttons::RIGHT };
            let stompable = e.inv == 0
                && match kind {
                    BossKind::Mudmaw => e.st != 0,
                    BossKind::Shellord => e.st == 1 || e.st == 4,
                    BossKind::Stormwing => e.st == 3,
                    BossKind::Gnarl => e.st == 4,
                };
            let danger = match kind {
                BossKind::Shellord => e.st == 3,
                BossKind::Gnarl => e.st == 3,
                BossKind::Stormwing => e.st == 2,
                _ => false,
            };
            let coming = e.dir * dx < 0.0;
            if stompable {
                b |= toward;
                if dx.abs() < 46.0 && w.p.ground {
                    hold = 22;
                }
            } else if danger {
                if dx.abs() < 85.0 && w.p.ground && (coming || kind == BossKind::Stormwing) {
                    hold = 20;
                    b |= away;
                }
                if dx.abs() > 85.0 {
                    b |= away;
                }
            } else if dx.abs() < 90.0 {
                b |= away;
            }
            // Dodge shots that come close.
            for sh in w.ents.iter().filter(|x| x.kind == Kind::Shot && x.dying == 0) {
                if (sh.cx() - pc).abs() < 34.0 && sh.y > w.p.y - 40.0 && w.p.ground {
                    hold = 14;
                }
            }
            if power == Power::Ember && f % 16 == 0 {
                b |= Buttons::RUN;
            }
            // Face the boss when throwing.
            if power == Power::Ember && f % 16 < 2 {
                b = (b & !(Buttons::LEFT | Buttons::RIGHT)) | toward;
            }
        } else if let Some(l) = w.ents.iter().find(|e| e.kind == Kind::Lantern && e.st == 1) {
            b |= if l.cx() > pc { Buttons::RIGHT } else { Buttons::LEFT };
        }
        if rng(&mut s) % 100 < 4 {
            b = [Buttons::LEFT, Buttons::RIGHT, Buttons::JUMP, 0][(rng(&mut s) % 4) as usize];
        }
        if hold > 0 {
            b |= Buttons::JUMP;
            hold -= 1;
        }
        let inv_before = w.p.inv;
        let power_before = run.power;
        let mut cx = Ctx { run: &mut run, sfx: &mut sfx };
        w.update(Buttons(b), prev, &mut cx);
        if std::env::var("TRACE").is_ok() && (run.power != power_before || matches!(w.phase, Phase::Dying { t: 0 })) {
            let pc = w.p.x + PW / 2.0;
            eprintln!("f{f} hurt: player x {:.0} y {:.0} inv {inv_before} ground {}", pc, w.p.y, w.p.ground);
            for e in w.ents.iter().filter(|e| e.dying == 0 && !matches!(e.kind, Kind::Popup)) {
                eprintln!(
                    "   {:?} st {} x {:.0}..{:.0} y {:.0}..{:.0} dir {}",
                    e.kind,
                    e.st,
                    e.x,
                    e.x + e.w,
                    e.y,
                    e.y + e.h,
                    e.dir
                );
            }
        }
        sfx.clear();
        prev = Buttons(b);
        match w.phase {
            Phase::Lantern { .. } | Phase::Done(Outcome::WorldCleared) => return (true, f, 0),
            Phase::Dying { .. } | Phase::Done(Outcome::Died) => {
                let hp = boss.map(|e| e.hp).unwrap_or(0);
                return (false, f, hp);
            }
            _ => {}
        }
    }
    let hp = w.ents.iter().find(|e| e.kind == Kind::Boss).map(|e| e.hp).unwrap_or(-1);
    (false, 60 * 120, hp)
}

fn main() {
    if std::env::var("TRACE").is_ok() {
        let r = fight(std::env::var("TRACE").unwrap().parse().unwrap_or(8), Power::Big, 7919);
        eprintln!("{r:?}");
        return;
    }
    for idx in [2, 5, 8, 11] {
        for power in [Power::Big, Power::Ember] {
            let mut wins = 0;
            let mut times = Vec::new();
            let mut left = Vec::new();
            for seed in 1..=20 {
                let (won, f, hp) = fight(idx, power, seed * 7919);
                if won {
                    wins += 1;
                    times.push(f / 60);
                } else {
                    left.push(hp);
                }
            }
            println!(
                "{} {:<16} {:?}: {wins}/20 wins, seconds {:?}, boss hp left when lost {:?}",
                brambleland::stage_name(idx),
                LEVELS[idx].guardian.unwrap_or("-"),
                power,
                times,
                left
            );
        }
    }
}
