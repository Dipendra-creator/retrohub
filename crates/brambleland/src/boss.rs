//! The four keep guardians.
//!
//! * Mudmaw (world 1): a giant mud blob that hops and spits mudlets.
//! * Shellord (world 2): a giant snail that hides and spins across the room.
//! * Stormwing (world 3): a storm bird that drops feathers and swoops low.
//! * Baron Gnarl (world 4): an armored boar who throws acorn bombs and charges;
//!   his helmet only cracks while he is dazed from hitting a wall.

use crate::audio::Sfx;
use crate::level::{BossKind, ROWS};
use crate::world::{Ctx, Ent, Kind, Part, World, PW, SCREEN_W, TS};

/// Shot kinds (stored in `arg`).
pub const FEATHER: i32 = 1;
pub const ACORN: i32 = 2;
pub const WAVE: i32 = 3;

impl World {
    /// Ground level (pixels) under the middle of the arena.
    fn arena_floor(&self, arena: f32) -> f32 {
        let tx = ((arena + SCREEN_W / 2.0) / TS) as i32;
        let mut y = ROWS - 1;
        while y > 0 && self.solid_at(tx, y - 1) {
            y -= 1;
        }
        y as f32 * TS
    }

    fn fall(&self, e: &mut Ent) -> bool {
        e.vy = (e.vy + 0.35).min(6.0);
        let (ny, stop) = self.sweep_y(e.x, e.y, e.w, e.h, e.vy, false);
        e.y = ny;
        let landed = stop && e.vy > 0.0;
        if stop {
            e.vy = 0.0;
        }
        e.ground = landed;
        landed
    }

    fn slide(&self, e: &mut Ent, vx: f32) -> bool {
        let (nx, hit) = self.sweep_x(e.x, e.y, e.w, e.h, vx);
        e.x = nx;
        // Stay inside the locked screen.
        let (l, r) = (e.ox + 16.0, e.ox + SCREEN_W - 16.0 - e.w);
        if e.x < l {
            e.x = l;
            return true;
        }
        if e.x > r {
            e.x = r;
            return true;
        }
        hit
    }

    pub(crate) fn boss_update(&mut self, e: &mut Ent, cx: &mut Ctx) {
        let Some(kind) = e.boss else { return };
        e.t += 1;
        let px = self.p.x + PW / 2.0;
        let toward = if px < e.cx() { -1.0 } else { 1.0 };
        match kind {
            BossKind::Mudmaw => match e.st {
                0 => {
                    if self.fall(e) {
                        e.st = 1;
                        e.t = 0;
                        self.shake = 20;
                        cx.sfx.push(Sfx::Thud);
                    }
                }
                1 => {
                    if e.t % 50 == 1 {
                        e.dir = toward;
                    }
                    let speed = 0.5 + (6 - e.hp) as f32 * 0.1;
                    if self.slide(e, e.dir * speed) {
                        e.dir = -e.dir;
                    }
                    self.fall(e);
                    if e.t > 170 {
                        e.st = 2;
                        e.t = 0;
                        e.vy = -5.5;
                        e.dir = toward;
                    }
                }
                _ => {
                    if self.slide(e, e.dir * 1.3) {
                        e.dir = -e.dir;
                    }
                    if self.fall(e) {
                        e.st = 1;
                        e.t = 0;
                        self.shake = 14;
                        cx.sfx.push(Sfx::Thud);
                        let alive = self.ents.iter().filter(|m| m.kind == Kind::Mudlet && !m.gone).count();
                        if alive < 1 {
                            let mut m = Ent::new(Kind::Mudlet, e.cx() - 7.0, e.y + e.h - 16.0, 14.0, 14.0);
                            m.dir = toward;
                            m.vy = -3.0;
                            self.add(m);
                        }
                    }
                }
            },
            BossKind::Shellord => match e.st {
                0 => {
                    if self.fall(e) {
                        e.st = 1;
                        e.t = 0;
                        self.shake = 20;
                        cx.sfx.push(Sfx::Thud);
                    }
                }
                1 => {
                    if e.t % 60 == 1 {
                        e.dir = toward;
                    }
                    if self.slide(e, e.dir * 0.55) {
                        e.dir = -e.dir;
                    }
                    self.fall(e);
                    if e.t > 170 {
                        e.st = 2;
                        e.t = 0;
                    }
                }
                2 => {
                    self.fall(e);
                    if e.t > 36 {
                        e.st = 3;
                        e.t = 0;
                        e.dir = toward;
                    }
                }
                3 => {
                    let speed = 3.0 + (6 - e.hp) as f32 * 0.15;
                    if self.slide(e, e.dir * speed) {
                        e.dir = -e.dir;
                        self.shake = 6;
                        cx.sfx.push(Sfx::Thud);
                    }
                    self.fall(e);
                    if e.t > 180 {
                        e.st = 4;
                        e.t = 0;
                    }
                }
                _ => {
                    self.fall(e);
                    if e.t > 30 {
                        e.st = 1;
                        e.t = 0;
                    }
                }
            },
            BossKind::Stormwing => {
                let home_x = e.ox + SCREEN_W / 2.0 - e.w / 2.0;
                let floor = self.arena_floor(e.ox);
                match e.st {
                    0 => {
                        e.x += (home_x - e.x).clamp(-2.0, 2.0);
                        e.y += (36.0 - e.y).clamp(-2.0, 2.0);
                        if (e.y - 36.0).abs() < 2.0 && (e.x - home_x).abs() < 2.0 {
                            e.st = 1;
                            e.t = 0;
                        }
                    }
                    1 => {
                        let tx = home_x + (e.t as f32 * 0.02).sin() * 130.0;
                        e.x += (tx - e.x).clamp(-2.5, 2.5);
                        e.y = 36.0 + (e.t as f32 * 0.05).sin() * 10.0;
                        e.dir = toward;
                        let every = if e.hp <= 3 { 70 } else { 100 };
                        if e.t % every == 0 {
                            let mut f = Ent::new(Kind::Shot, e.cx() - 4.0, e.y + e.h, 8.0, 8.0);
                            f.arg = FEATHER;
                            f.vx = toward * 0.8;
                            f.vy = 1.3;
                            self.add(f);
                        }
                        if e.t > 260 {
                            e.st = 2;
                            e.t = 0;
                            e.arg2 = px as i32;
                            cx.sfx.push(Sfx::Swoop);
                        }
                    }
                    2 => {
                        // Hang in the air for a moment so the dive can be seen coming.
                        if e.t < 30 {
                            e.y -= 0.3;
                            return;
                        }
                        e.y += 3.2;
                        e.x += (e.arg2 as f32 - e.cx()).clamp(-1.2, 1.2);
                        if e.y >= floor - e.h - 6.0 {
                            e.y = floor - e.h - 6.0;
                            e.st = 3;
                            e.t = 0;
                            e.dir = toward;
                        }
                    }
                    3 => {
                        // Winded after the dive: it rests on the ground, then
                        // skims along it before flying back up.
                        if e.t < 75 {
                            e.y = floor - e.h - 6.0 + ((e.t / 8) % 2) as f32;
                        } else if self.slide(e, e.dir * 1.7) || e.t > 190 {
                            e.st = 4;
                            e.t = 0;
                        }
                    }
                    _ => {
                        e.y -= 2.0;
                        e.x += (home_x - e.x).clamp(-1.5, 1.5);
                        if e.y <= 36.0 {
                            e.st = 1;
                            e.t = 0;
                        }
                    }
                }
            }
            BossKind::Gnarl => match e.st {
                0 => {
                    if self.fall(e) {
                        e.st = 1;
                        e.t = 0;
                        self.shake = 24;
                        cx.sfx.push(Sfx::Thud);
                    }
                }
                1 => {
                    e.dir = toward;
                    let near = (px - e.cx()).abs() < 40.0;
                    if !near && self.slide(e, e.dir * 0.5) {
                        e.dir = -e.dir;
                    }
                    let landed = self.fall(e);
                    if e.t % 80 == 40 && e.ground {
                        let dist = (px - e.cx()).abs();
                        let mut b = Ent::new(Kind::Shot, e.cx() - 5.0, e.y - 4.0, 10.0, 10.0);
                        b.arg = ACORN;
                        b.vx = toward * (dist / 42.0).clamp(1.0, 3.6);
                        b.vy = -4.5;
                        self.add(b);
                        cx.sfx.push(Sfx::Spark);
                    }
                    if e.hp <= 4 && e.t == 120 && e.ground {
                        e.vy = -6.0;
                        e.arg = 1;
                    }
                    if landed && e.arg == 1 {
                        e.arg = 0;
                        self.shake = 18;
                        cx.sfx.push(Sfx::Thud);
                        for dir in [-1.0, 1.0] {
                            let mut w = Ent::new(Kind::Shot, e.cx() - 6.0, e.y + e.h - 10.0, 12.0, 10.0);
                            w.arg = WAVE;
                            w.vx = dir * 2.2;
                            self.add(w);
                        }
                    }
                    if e.t > 210 && e.ground {
                        e.st = 2;
                        e.t = 0;
                    }
                }
                2 => {
                    e.dir = toward;
                    self.fall(e);
                    if e.t > 40 {
                        e.st = 3;
                        e.t = 0;
                        cx.sfx.push(Sfx::Swoop);
                    }
                }
                3 => {
                    let speed = 3.4 + (8 - e.hp) as f32 * 0.1;
                    let hit = self.slide(e, e.dir * speed);
                    self.fall(e);
                    if hit {
                        e.st = 4;
                        e.t = 0;
                        self.shake = 24;
                        cx.sfx.push(Sfx::Thud);
                    }
                }
                _ => {
                    self.fall(e);
                    if e.t > 110 {
                        e.st = 1;
                        e.t = 0;
                    }
                }
            },
        }
    }

    pub(crate) fn shot(&mut self, e: &mut Ent) {
        e.t += 1;
        match e.arg {
            FEATHER => {
                e.x += e.vx + (e.t as f32 * 0.15).sin() * 0.6;
                e.y += e.vy;
                if self.solid_at((e.cx() / TS) as i32, ((e.y + e.h) / TS) as i32) {
                    e.gone = true;
                    self.parts.push(Part {
                        x: e.cx(),
                        y: e.y + e.h,
                        vx: 0.0,
                        vy: -0.2,
                        g: 0.0,
                        t: 14,
                        kind: 2,
                        c: 0xc8d0f0,
                    });
                }
            }
            ACORN => {
                e.vy = (e.vy + 0.2).min(6.0);
                e.x += e.vx;
                let (ny, stop) = self.sweep_y(e.x, e.y, e.w, e.h, e.vy, false);
                e.y = ny;
                if stop && e.vy > 0.0 || self.solid_at((e.cx() / TS) as i32, (e.cy() / TS) as i32) {
                    e.gone = true;
                    for i in 0..8 {
                        let a = i as f32 * 0.785;
                        self.parts.push(Part {
                            x: e.cx(),
                            y: e.cy(),
                            vx: a.cos() * 2.0,
                            vy: a.sin() * 2.0 - 1.0,
                            g: 0.1,
                            t: 24,
                            kind: 3,
                            c: 0,
                        });
                    }
                }
            }
            _ => {
                let (nx, hit) = self.sweep_x(e.x, e.y, e.w, e.h, e.vx);
                e.x = nx;
                if hit || e.t > 160 {
                    e.gone = true;
                }
            }
        }
        if e.y > 240.0 || e.x < self.cam - 32.0 || e.x > self.cam + SCREEN_W + 32.0 {
            e.gone = true;
        }
    }

    fn boss_stompable(e: &Ent) -> bool {
        match e.boss {
            Some(BossKind::Mudmaw) => e.st != 0,
            Some(BossKind::Shellord) => matches!(e.st, 1 | 4),
            Some(BossKind::Stormwing) => e.st != 0,
            Some(BossKind::Gnarl) => e.st == 4,
            None => false,
        }
    }

    fn boss_sparkable(e: &Ent) -> bool {
        match e.boss {
            Some(BossKind::Shellord) => matches!(e.st, 1 | 4),
            Some(BossKind::Gnarl) => e.st != 3,
            Some(_) => e.st != 0,
            None => false,
        }
    }

    /// Juni touched the boss. Returns true if that hurts Juni.
    pub(crate) fn boss_contact(&mut self, i: usize, stomp: bool, cx: &mut Ctx) -> bool {
        let e = &self.ents[i];
        let st = e.st;
        let kind = e.boss;
        if stomp {
            if Self::boss_stompable(e) {
                if e.inv == 0 {
                    self.boss_damage(i, 2, cx);
                }
                self.bounce_boss(cx);
                if kind == Some(BossKind::Stormwing) && !self.ents[i].gone && self.ents[i].dying == 0 {
                    self.ents[i].st = 4;
                    self.ents[i].t = 0;
                }
                return false;
            }
            // Shells and helmets: Juni bounces off without harm.
            let armored = matches!((kind, st), (Some(BossKind::Shellord), 2 | 3) | (Some(BossKind::Gnarl), 1..=3));
            if armored {
                self.bounce_boss(cx);
                cx.sfx.push(Sfx::Clank);
                return false;
            }
        }
        // A boss still flashing from a hit, or a dazed boar, is harmless.
        self.ents[i].inv == 0 && !(kind == Some(BossKind::Gnarl) && st == 4)
    }

    fn bounce_boss(&mut self, cx: &mut Ctx) {
        self.p.vy = if self.held_jump { -5.6 } else { -4.6 };
        self.p.jumping = self.held_jump;
        self.p.ground = false;
        cx.sfx.push(Sfx::Stomp);
    }

    pub(crate) fn boss_damage(&mut self, i: usize, dmg: i32, cx: &mut Ctx) {
        let e = &mut self.ents[i];
        if e.inv > 0 || e.dying != 0 {
            return;
        }
        let ok = if dmg >= 2 { Self::boss_stompable(e) } else { Self::boss_sparkable(e) };
        if !ok {
            cx.sfx.push(Sfx::Clank);
            return;
        }
        e.hp -= dmg;
        e.inv = if dmg >= 2 { 70 } else { 24 };
        cx.sfx.push(Sfx::BossHit);
        if e.boss == Some(BossKind::Gnarl) && e.st == 4 {
            e.st = 1;
            e.t = 0;
        }
        if e.hp <= 0 {
            self.boss_defeat(i, cx);
        }
    }

    fn boss_defeat(&mut self, i: usize, cx: &mut Ctx) {
        let arena = self.ents[i].ox;
        {
            let e = &mut self.ents[i];
            e.dying = 2;
            e.vy = -5.0;
            e.vx = 0.6;
        }
        self.boss_beaten = true;
        self.shake = 30;
        cx.sfx.push(Sfx::BossDown);
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        self.score_at(cx, 5000, x, y);
        for e in self.ents.iter_mut() {
            if e.dying == 0 && (e.kind.killable() || e.kind == Kind::Shot) {
                e.dying = 2;
                e.vy = -3.0;
            }
        }
        let floor = self.arena_floor(arena);
        self.lantern_x = arena + SCREEN_W / 2.0;
        let l = Ent::new(Kind::Lantern, self.lantern_x - 12.0, floor - 44.0, 24.0, 44.0);
        self.add(l);
    }
}
