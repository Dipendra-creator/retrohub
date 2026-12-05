//! One level in play: the hero, tiles, enemies, items and bosses.

use crate::audio::Sfx;
use crate::level::{BossKind, Foe, Spawn, Theme, ROWS, T};
use crate::levels;
use crate::{Buttons, Run};
use serde::{Deserialize, Serialize};

pub const TS: f32 = 16.0;
pub const SCREEN_W: f32 = crate::WIDTH as f32;
/// Player hitbox width; heights depend on size.
pub const PW: f32 = 12.0;
const SMALL_H: f32 = 14.0;
const BIG_H: f32 = 26.0;

const WALK: f32 = 1.5;
const RUN: f32 = 2.7;
const ACC: f32 = 0.06;
const ACC_RUN: f32 = 0.085;
const FRICTION: f32 = 0.08;
const SKID: f32 = 0.2;
const AIR_ACC: f32 = 0.07;
const G_HOLD: f32 = 0.22;
const G: f32 = 0.5;
const MAX_FALL: f32 = 5.5;

/// Frames of one clock unit (the HUD timer counts these down).
pub const TIME_UNIT: i32 = 24;

const STOMP_POINTS: [u32; 10] = [100, 200, 400, 500, 800, 1000, 2000, 4000, 5000, 8000];

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Power {
    #[default]
    Small,
    Big,
    Ember,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Mudlet,
    Snail,
    Flitter,
    Thornhog,
    Hopper,
    Cinder,
    Dropstone,
    Mace,
    PlatH,
    PlatV,
    PlatFall,
    Sunberry,
    Sparkseed,
    Comet,
    Clover,
    GemPop,
    Spark,
    Checkpoint,
    Goal,
    Lantern,
    Boss,
    Shot,
    Popup,
}

impl Kind {
    /// Enemies that sparks, shells, comets and bumps defeat.
    pub fn killable(self) -> bool {
        matches!(self, Kind::Mudlet | Kind::Snail | Kind::Flitter | Kind::Thornhog | Kind::Hopper)
    }
    pub fn platform(self) -> bool {
        matches!(self, Kind::PlatH | Kind::PlatV | Kind::PlatFall)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Ent {
    pub id: u32,
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub w: f32,
    pub h: f32,
    pub dir: f32,
    pub st: u8,
    pub t: i32,
    pub hp: i32,
    pub ox: f32,
    pub oy: f32,
    pub arg: i32,
    pub arg2: i32,
    pub ground: bool,
    pub gone: bool,
    /// 0 alive, 1 squashed, 2 knocked off the screen.
    pub dying: u8,
    pub inv: i32,
    pub boss: Option<BossKind>,
}

impl Ent {
    pub fn new(kind: Kind, x: f32, y: f32, w: f32, h: f32) -> Ent {
        Ent {
            id: 0,
            kind,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            w,
            h,
            dir: -1.0,
            st: 0,
            t: 0,
            hp: 1,
            ox: x,
            oy: y,
            arg: 0,
            arg2: 0,
            ground: false,
            gone: false,
            dying: 0,
            inv: 0,
            boss: None,
        }
    }
    pub fn cx(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn cy(&self) -> f32 {
        self.y + self.h / 2.0
    }
    pub fn hits(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.x < x + w && x < self.x + self.w && self.y < y + h && y < self.y + self.h
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub face: f32,
    pub ground: bool,
    pub coyote: i32,
    pub jbuf: i32,
    pub jumping: bool,
    pub crouch: bool,
    pub skid: bool,
    pub inv: i32,
    pub comet: i32,
    pub anim: f32,
    pub throw_t: i32,
    pub combo: u32,
    pub plat: Option<u32>,
    pub air_max: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Part {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub g: f32,
    pub t: i32,
    /// 0 debris, 1 sparkle, 2 dust, 3 ember.
    pub kind: u8,
    pub c: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Died,
    Cleared,
    WorldCleared,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Play,
    /// Growing or shrinking: the world stands still while Juni flickers.
    Grow {
        t: i32,
        from: Power,
    },
    Dying {
        t: i32,
    },
    Goal {
        t: i32,
    },
    Lantern {
        t: i32,
    },
    Done(Outcome),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct World {
    pub idx: usize,
    pub theme: Theme,
    pub w: i32,
    pub tiles: Vec<u8>,
    pub spawns: Vec<Spawn>,
    pub spawned: Vec<bool>,
    pub cam: f32,
    pub lock: Option<f32>,
    pub p: Player,
    pub ents: Vec<Ent>,
    pub parts: Vec<Part>,
    /// Bumped tiles: column, row, frames since.
    pub bumps: Vec<(i32, i32, i32)>,
    /// Many-gem bricks: tile index and gems left.
    pub multi: Vec<(i32, i32)>,
    pub time: i32,
    pub tsub: i32,
    pub t: u32,
    pub phase: Phase,
    pub boss: Option<(i32, BossKind)>,
    pub boss_started: bool,
    pub boss_beaten: bool,
    pub got_checkpoint: bool,
    pub next_id: u32,
    pub shake: i32,
    pub flash: i32,
    pub lantern_x: f32,
    pub held_jump: bool,
}

pub struct Ctx<'a> {
    pub run: &'a mut Run,
    pub sfx: &'a mut Vec<Sfx>,
}

#[derive(Default)]
struct Deferred {
    hurt: bool,
    die: bool,
}

impl World {
    pub fn new(idx: usize, power: Power, from_checkpoint: bool) -> World {
        let def = &levels::LEVELS[idx];
        let lv = (def.build)();
        let start = match (from_checkpoint, lv.checkpoint) {
            (true, Some(c)) => c,
            _ => lv.start,
        };
        let ph = if power == Power::Small { SMALL_H } else { BIG_H };
        let p = Player {
            x: start.0 as f32 * TS + 2.0,
            y: (start.1 + 1) as f32 * TS - ph,
            face: 1.0,
            ground: true,
            ..Default::default()
        };
        let n = lv.spawns.len();
        let mut w = World {
            idx,
            theme: def.theme,
            w: lv.w,
            tiles: lv.tiles,
            spawns: lv.spawns,
            spawned: vec![false; n],
            cam: 0.0,
            lock: None,
            p,
            ents: Vec::new(),
            parts: Vec::new(),
            bumps: Vec::new(),
            multi: Vec::new(),
            time: def.time,
            tsub: 0,
            t: 0,
            phase: Phase::Play,
            boss: lv.boss,
            boss_started: false,
            boss_beaten: false,
            got_checkpoint: from_checkpoint,
            next_id: 1,
            shake: 0,
            flash: 0,
            lantern_x: 0.0,
            held_jump: false,
        };
        if let Some((cx, cy)) = lv.checkpoint {
            let mut e = Ent::new(Kind::Checkpoint, cx as f32 * TS, (cy + 1) as f32 * TS - 32.0, 16.0, 32.0);
            e.st = from_checkpoint as u8;
            w.add(e);
        }
        if let Some((gx, gy)) = lv.goal {
            let e = Ent::new(Kind::Goal, gx as f32 * TS, gy as f32 * TS - 96.0, 64.0, 96.0);
            w.add(e);
        }
        w.cam = (w.p.x - SCREEN_W * 0.42).clamp(0.0, w.max_cam());
        w
    }

    pub fn max_cam(&self) -> f32 {
        (self.w as f32 * TS - SCREEN_W).max(0.0)
    }

    pub fn add(&mut self, mut e: Ent) -> u32 {
        e.id = self.next_id;
        self.next_id += 1;
        let id = e.id;
        self.ents.push(e);
        id
    }

    // ------------------------------------------------------------- tiles

    pub fn tile(&self, x: i32, y: i32) -> T {
        if (0..self.w).contains(&x) && (0..ROWS).contains(&y) {
            T::from_u8(self.tiles[(y * self.w + x) as usize])
        } else {
            T::Empty
        }
    }

    fn set_tile(&mut self, x: i32, y: i32, t: T) {
        if (0..self.w).contains(&x) && (0..ROWS).contains(&y) {
            self.tiles[(y * self.w + x) as usize] = t as u8;
        }
    }

    /// Solid for movement; the level's left and right edges are walls.
    pub fn solid_at(&self, x: i32, y: i32) -> bool {
        if x < 0 || x >= self.w {
            return true;
        }
        self.tile(x, y).solid()
    }

    fn cols(x: f32, w: f32) -> std::ops::RangeInclusive<i32> {
        ((x / TS).floor() as i32)..=(((x + w - 0.01) / TS).floor() as i32)
    }

    pub fn sweep_x(&self, x: f32, y: f32, w: f32, h: f32, dx: f32) -> (f32, bool) {
        let nx = x + dx;
        if dx > 0.0 {
            let tx = ((nx + w - 0.01) / TS).floor() as i32;
            for ty in Self::cols(y, h) {
                if self.solid_at(tx, ty) {
                    return (tx as f32 * TS - w, true);
                }
            }
        } else if dx < 0.0 {
            let tx = (nx / TS).floor() as i32;
            for ty in Self::cols(y, h) {
                if self.solid_at(tx, ty) {
                    return ((tx + 1) as f32 * TS, true);
                }
            }
        }
        (nx, false)
    }

    /// Vertical move; returns the new y and whether something stopped it.
    pub fn sweep_y(&self, x: f32, y: f32, w: f32, h: f32, dy: f32, semis: bool) -> (f32, bool) {
        if dy > 0.0 {
            let ty = ((y + h + dy - 0.01) / TS).floor() as i32;
            for tx in Self::cols(x, w) {
                let t = self.tile(tx, ty);
                if (t.solid() && tx >= 0 && tx < self.w) || (semis && t.semisolid() && y + h <= ty as f32 * TS + 0.01) {
                    return (ty as f32 * TS - h, true);
                }
            }
            (y + dy, false)
        } else if dy < 0.0 {
            let ty = ((y + dy) / TS).floor() as i32;
            for tx in Self::cols(x, w) {
                if ty >= 0 && self.solid_at(tx, ty) {
                    return ((ty + 1) as f32 * TS, true);
                }
            }
            (y + dy, false)
        } else {
            (y, false)
        }
    }

    fn box_solid(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        for ty in Self::cols(y, h) {
            for tx in Self::cols(x, w) {
                if ty >= 0 && self.solid_at(tx, ty) {
                    return true;
                }
            }
        }
        false
    }

    pub fn player_h(&self, power: Power) -> f32 {
        if power == Power::Small || self.p.crouch {
            SMALL_H
        } else {
            BIG_H
        }
    }

    // ------------------------------------------------------------- update

    pub fn update(&mut self, input: Buttons, prev: Buttons, cx: &mut Ctx) {
        self.t = self.t.wrapping_add(1);
        if self.shake > 0 {
            self.shake -= 1;
        }
        if self.flash > 0 {
            self.flash -= 1;
        }
        match self.phase {
            Phase::Play => self.play(input, prev, cx),
            Phase::Grow { t, from } => {
                self.phase = if t >= 48 { Phase::Play } else { Phase::Grow { t: t + 1, from } };
            }
            Phase::Dying { t } => self.dying(t),
            Phase::Goal { t } => self.goal_walk(t, cx),
            Phase::Lantern { t } => self.lantern_scene(t, cx),
            Phase::Done(_) => {}
        }
        self.update_parts();
    }

    fn play(&mut self, input: Buttons, prev: Buttons, cx: &mut Ctx) {
        self.held_jump = input.has(Buttons::JUMP);
        if !self.boss_beaten {
            self.tsub += 1;
            if self.tsub >= TIME_UNIT {
                self.tsub = 0;
                self.time -= 1;
                if self.time == 100 {
                    cx.sfx.push(Sfx::Hurry);
                }
                if self.time <= 0 {
                    self.time = 0;
                    self.kill_player(cx);
                    return;
                }
            }
        }
        self.update_platforms();
        self.update_player(input, prev, cx);
        if self.phase != Phase::Play {
            return;
        }
        self.spawn_near();
        self.boss_trigger();
        self.update_ents(cx);
        self.interact(cx);
        self.update_camera();
        for b in &mut self.bumps {
            b.2 += 1;
        }
        self.bumps.retain(|b| b.2 < 10);
        if self.phase == Phase::Play && self.p.y > (ROWS as f32 + 1.0) * TS {
            self.kill_player(cx);
        }
    }

    fn update_platforms(&mut self) {
        let pid = self.p.plat;
        for e in self.ents.iter_mut() {
            if !e.kind.platform() || e.gone {
                continue;
            }
            let (ox, oy) = (e.x, e.y);
            let span = e.arg.unsigned_abs() as f32 * TS;
            match e.kind {
                Kind::PlatH | Kind::PlatV => {
                    e.t += 1;
                    let k = std::f32::consts::PI * 0.7 / span.max(16.0);
                    let off = (1.0 - (e.t as f32 * k).cos()) * 0.5 * span * (e.arg.signum() as f32);
                    if e.kind == Kind::PlatH {
                        e.x = e.ox + off;
                    } else {
                        e.y = e.oy + off;
                    }
                }
                _ => {
                    if e.st == 0 {
                        if pid == Some(e.id) {
                            e.t += 1;
                            if e.t > 24 {
                                e.st = 1;
                            }
                        }
                    } else {
                        e.arg2 = (e.arg2 + 1).min(40);
                        e.y += e.arg2 as f32 * 0.1;
                        if e.y > (ROWS + 2) as f32 * TS {
                            e.gone = true;
                        }
                    }
                }
            }
            e.vx = e.x - ox;
            e.vy = e.y - oy;
            if pid == Some(e.id) {
                self.p.x += e.vx;
                self.p.y += e.vy;
            }
        }
    }

    fn update_player(&mut self, input: Buttons, prev: Buttons, cx: &mut Ctx) {
        let power = cx.run.power;
        let pressed = Buttons(input.0 & !prev.0);
        let mut p = std::mem::take(&mut self.p);
        let mut d = Deferred::default();
        let big = power != Power::Small;

        p.inv = (p.inv - 1).max(0);
        p.comet = (p.comet - 1).max(0);
        p.throw_t = (p.throw_t - 1).max(0);

        // Crouch (big only), standing up only where there is room.
        let want_crouch = big && input.has(Buttons::DOWN) && p.ground;
        if want_crouch && !p.crouch {
            p.y += BIG_H - SMALL_H;
            p.crouch = true;
        } else if !want_crouch && p.crouch {
            let ny = p.y - (BIG_H - SMALL_H);
            if !big || !self.box_solid(p.x, ny, PW, BIG_H) {
                if big {
                    p.y = ny;
                }
                p.crouch = false;
            }
        }
        let ph = if !big || p.crouch { SMALL_H } else { BIG_H };

        // Running and walking.
        let dir = if p.crouch && p.ground {
            0.0
        } else {
            (input.has(Buttons::RIGHT) as i32 - input.has(Buttons::LEFT) as i32) as f32
        };
        let run = input.has(Buttons::RUN);
        let maxv = if run { RUN } else { WALK };
        p.skid = false;
        if p.ground {
            if dir != 0.0 {
                p.face = dir;
                if p.vx * dir < 0.0 {
                    p.vx += dir * SKID;
                    p.skid = p.vx.abs() > 0.5;
                } else if p.vx.abs() < maxv {
                    p.vx += dir * if run { ACC_RUN } else { ACC };
                    if p.vx.abs() > maxv {
                        p.vx = maxv * dir;
                    }
                } else {
                    p.vx -= p.vx.signum() * FRICTION;
                    if p.vx.abs() < maxv {
                        p.vx = maxv * p.vx.signum();
                    }
                }
            } else {
                let f = if p.crouch { 0.05 } else { FRICTION };
                if p.vx.abs() <= f {
                    p.vx = 0.0;
                } else {
                    p.vx -= p.vx.signum() * f;
                }
            }
        } else if dir != 0.0 {
            p.face = dir;
            p.vx += dir * AIR_ACC;
            let lim = p.air_max.max(WALK);
            p.vx = p.vx.clamp(-lim, lim);
        }

        // Jumping, with a little forgiveness before landing and after leaving a ledge.
        if pressed.has(Buttons::JUMP) {
            p.jbuf = 7;
        }
        if p.ground {
            p.coyote = 6;
        } else if p.coyote > 0 {
            p.coyote -= 1;
        }
        if p.jbuf > 0 && p.coyote > 0 {
            p.vy = -(4.95 + p.vx.abs() * 0.2);
            p.jumping = true;
            p.ground = false;
            p.coyote = 0;
            p.jbuf = 0;
            p.plat = None;
            p.air_max = maxv.max(p.vx.abs());
            cx.sfx.push(if big { Sfx::BigJump } else { Sfx::Jump });
        }
        if p.jbuf > 0 {
            p.jbuf -= 1;
        }
        if !input.has(Buttons::JUMP) {
            p.jumping = false;
        }
        let g = if p.vy < 0.0 && p.jumping { G_HOLD } else { G };
        p.vy = (p.vy + g).min(MAX_FALL);

        // Throwing sparks.
        if pressed.has(Buttons::RUN)
            && power == Power::Ember
            && !p.crouch
            && self.ents.iter().filter(|e| e.kind == Kind::Spark && !e.gone).count() < 2
        {
            let mut s = Ent::new(Kind::Spark, p.x + PW / 2.0 + p.face * 6.0 - 4.0, p.y + 8.0, 8.0, 8.0);
            s.vx = p.face * 4.2;
            s.vy = 1.0;
            self.add(s);
            p.throw_t = 10;
            cx.sfx.push(Sfx::Spark);
        }

        // Horizontal movement.
        let (nx, hit) = self.sweep_x(p.x, p.y, PW, ph, p.vx);
        p.x = nx;
        if hit {
            p.vx = 0.0;
        }
        let minx = self.cam;
        let maxx = match self.lock {
            Some(_) => self.cam + SCREEN_W - PW,
            None => self.w as f32 * TS - PW,
        };
        if p.x < minx {
            p.x = minx;
            p.vx = p.vx.max(0.0);
        }
        if p.x > maxx {
            p.x = maxx;
            p.vx = p.vx.min(0.0);
        }

        // Vertical movement.
        p.ground = false;
        if let Some(pid) = p.plat {
            match self.ents.iter().find(|e| e.id == pid && !e.gone) {
                Some(pl) if p.vy >= 0.0 && p.x + PW > pl.x && p.x < pl.x + pl.w => {
                    p.y = pl.y - ph;
                    p.vy = 0.0;
                    p.ground = true;
                }
                _ => p.plat = None,
            }
        }
        if !p.ground {
            let dy = p.vy;
            if dy < 0.0 {
                self.head(&mut p, dy, big, cx);
            } else {
                let (ny, landed) = self.sweep_y(p.x, p.y, PW, ph, dy, true);
                if landed {
                    p.y = ny;
                    p.vy = 0.0;
                    p.ground = true;
                    p.combo = 0;
                } else {
                    let prev_bottom = p.y + ph;
                    p.y = ny;
                    for pl in self.ents.iter().filter(|e| e.kind.platform() && !e.gone) {
                        if p.x + PW > pl.x && p.x < pl.x + pl.w && prev_bottom <= pl.y - pl.vy + 2.0 && p.y + ph >= pl.y
                        {
                            p.y = pl.y - ph;
                            p.vy = 0.0;
                            p.ground = true;
                            p.plat = Some(pl.id);
                            p.combo = 0;
                            break;
                        }
                    }
                }
            }
        }
        if p.ground {
            p.anim += p.vx.abs() * 0.11;
        }

        // Hazards and pick-ups in the tiles Juni touches.
        for ty in Self::cols(p.y - 1.0, ph + 2.0) {
            for tx in Self::cols(p.x - 1.0, PW + 2.0) {
                match self.tile(tx, ty) {
                    T::Spikes => {
                        let top = ty as f32 * TS + 4.0;
                        if p.y + ph >= top && p.x + PW > tx as f32 * TS + 2.0 && p.x < (tx + 1) as f32 * TS - 2.0 {
                            d.hurt = true;
                        }
                    }
                    T::Lava => {
                        if p.y + ph > ty as f32 * TS + 8.0 {
                            d.die = true;
                        }
                    }
                    T::Gem => {
                        let (gx, gy) = (tx as f32 * TS + 3.0, ty as f32 * TS + 2.0);
                        if p.x < gx + 10.0 && gx < p.x + PW && p.y < gy + 12.0 && gy < p.y + ph {
                            self.set_tile(tx, ty, T::Empty);
                            self.gem(cx, gx, gy);
                        }
                    }
                    _ => {}
                }
            }
        }

        self.p = p;
        if d.die {
            self.kill_player(cx);
        } else if d.hurt {
            self.hurt_player(cx);
        }
    }

    /// Moving up: bump blocks, find hidden ones, slip around corners.
    fn head(&mut self, p: &mut Player, dy: f32, big: bool, cx: &mut Ctx) {
        let ny = p.y + dy;
        let ty = (ny / TS).floor() as i32;
        if ty < 0 {
            p.y = ny;
            return;
        }
        let x0 = (p.x / TS).floor() as i32;
        let x1 = ((p.x + PW - 0.01) / TS).floor() as i32;
        let below = p.y >= (ty + 1) as f32 * TS - 0.01;
        let hit = |w: &World, tx: i32| w.solid_at(tx, ty) || (below && w.tile(tx, ty).hidden());
        let h0 = hit(self, x0);
        let h1 = x1 != x0 && hit(self, x1);
        if !h0 && !h1 {
            p.y = ny;
            return;
        }
        // Corner correction: brush past a block caught by a few pixels.
        if h0 && !h1 && x1 != x0 && (x0 + 1) as f32 * TS - p.x <= 5.0 {
            p.x = (x0 + 1) as f32 * TS;
            p.y = ny;
            return;
        }
        if h1 && !h0 && p.x + PW - x1 as f32 * TS <= 5.0 {
            p.x = x1 as f32 * TS - PW;
            p.y = ny;
            return;
        }
        let mid = ((p.x + PW / 2.0) / TS).floor() as i32;
        let tx = if hit(self, mid) {
            mid
        } else if h0 {
            x0
        } else {
            x1
        };
        p.y = (ty + 1) as f32 * TS;
        p.vy = 0.5;
        p.jumping = false;
        self.bump(tx, ty, big, cx);
    }

    fn bump(&mut self, tx: i32, ty: i32, big: bool, cx: &mut Ctx) {
        let t = self.tile(tx, ty);
        let (x, y) = (tx as f32 * TS, ty as f32 * TS);
        let mut anim = true;
        match t {
            T::Brick if big => {
                self.set_tile(tx, ty, T::Empty);
                for (vx, vy) in [(-1.2, -5.0), (1.2, -5.0), (-1.0, -3.5), (1.0, -3.5)] {
                    self.parts.push(Part {
                        x: x + 4.0 + if vx > 0.0 { 6.0 } else { 0.0 },
                        y: y + 4.0,
                        vx,
                        vy,
                        g: 0.3,
                        t: 60,
                        kind: 0,
                        c: 0,
                    });
                }
                cx.run.score += 50;
                cx.sfx.push(Sfx::Break);
                anim = false;
            }
            T::Brick => cx.sfx.push(Sfx::Bump),
            T::RuneGem | T::HiddenGem => {
                self.set_tile(tx, ty, T::Used);
                self.gem_pop(cx, x, y);
            }
            T::BrickGems => {
                let idx = ty * self.w + tx;
                let left = match self.multi.iter_mut().find(|m| m.0 == idx) {
                    Some(m) => {
                        m.1 -= 1;
                        m.1
                    }
                    None => {
                        self.multi.push((idx, 9));
                        9
                    }
                };
                if left <= 0 {
                    self.set_tile(tx, ty, T::Used);
                }
                self.gem_pop(cx, x, y);
            }
            T::RunePower | T::BrickPower => {
                self.set_tile(tx, ty, T::Used);
                let kind = if cx.run.power == Power::Small { Kind::Sunberry } else { Kind::Sparkseed };
                self.sprout(kind, x, y);
                cx.sfx.push(Sfx::Sprout);
            }
            T::RuneComet | T::BrickComet => {
                self.set_tile(tx, ty, T::Used);
                self.sprout(Kind::Comet, x, y);
                cx.sfx.push(Sfx::Sprout);
            }
            T::RuneLife | T::HiddenLife => {
                self.set_tile(tx, ty, T::Used);
                self.sprout(Kind::Clover, x, y);
                cx.sfx.push(Sfx::Sprout);
            }
            _ => {
                cx.sfx.push(Sfx::Bump);
                anim = false;
            }
        }
        if anim {
            self.bumps.retain(|b| !(b.0 == tx && b.1 == ty));
            self.bumps.push((tx, ty, 0));
        }
        // Knock over whatever stands on the block.
        let mut points = Vec::new();
        for e in self.ents.iter_mut() {
            if e.gone || e.dying != 0 {
                continue;
            }
            let on_top = (e.y + e.h - y).abs() < 4.0 && e.x + e.w > x - 2.0 && e.x < x + TS + 2.0;
            if !on_top {
                continue;
            }
            if e.kind.killable() {
                e.dying = 2;
                e.vy = -3.5;
                e.vx = if e.cx() < x + 8.0 { -0.8 } else { 0.8 };
                points.push((e.x, e.y));
            } else if matches!(e.kind, Kind::Sunberry | Kind::Clover | Kind::Comet) && e.st == 1 {
                e.vy = -3.5;
                e.dir = if e.cx() < x + 8.0 { -1.0 } else { 1.0 };
            }
        }
        for (px, py) in points {
            cx.sfx.push(Sfx::Kick);
            self.score_at(cx, 100, px, py);
        }
    }

    fn sprout(&mut self, kind: Kind, x: f32, y: f32) {
        let mut e = Ent::new(kind, x + 1.0, y + 1.0, 14.0, 15.0);
        e.dir = 1.0;
        self.add(e);
    }

    fn gem_pop(&mut self, cx: &mut Ctx, x: f32, y: f32) {
        let mut e = Ent::new(Kind::GemPop, x, y - 16.0, 16.0, 16.0);
        e.vy = -5.0;
        self.add(e);
        self.gem(cx, x, y - 16.0);
    }

    fn gem(&mut self, cx: &mut Ctx, _x: f32, _y: f32) {
        cx.run.gems += 1;
        cx.run.score += 100;
        if cx.run.gems >= 100 {
            cx.run.gems -= 100;
            cx.run.lives = cx.run.lives.saturating_add(1).min(99);
            cx.sfx.push(Sfx::Life);
        } else {
            cx.sfx.push(Sfx::Gem);
        }
    }

    pub(crate) fn score_at(&mut self, cx: &mut Ctx, pts: u32, x: f32, y: f32) {
        cx.run.score += pts;
        let mut e = Ent::new(Kind::Popup, x, y, 0.0, 0.0);
        e.arg = pts as i32;
        self.add(e);
    }

    fn one_up(&mut self, cx: &mut Ctx, x: f32, y: f32) {
        cx.run.lives = cx.run.lives.saturating_add(1).min(99);
        cx.sfx.push(Sfx::Life);
        let mut e = Ent::new(Kind::Popup, x, y, 0.0, 0.0);
        e.arg = -1;
        self.add(e);
    }

    fn stomp_points(&mut self, cx: &mut Ctx, x: f32, y: f32) {
        let n = self.p.combo as usize;
        self.p.combo += 1;
        if n < STOMP_POINTS.len() {
            self.score_at(cx, STOMP_POINTS[n], x, y);
        } else {
            self.one_up(cx, x, y);
        }
    }

    /// Bring every enemy and platform in at once (previews and tools).
    pub fn spawn_all(&mut self) {
        for i in 0..self.spawns.len() {
            if !self.spawned[i] {
                self.spawned[i] = true;
                let e = make_foe(self.spawns[i], self.t);
                self.add(e);
            }
        }
    }

    fn spawn_near(&mut self) {
        let right = self.cam + SCREEN_W + 32.0;
        let left = self.cam - 48.0;
        for i in 0..self.spawns.len() {
            if self.spawned[i] {
                continue;
            }
            let s = self.spawns[i];
            let x = s.x as f32 * TS;
            if x <= right && x + TS >= left {
                self.spawned[i] = true;
                let e = make_foe(s, self.t);
                self.add(e);
            }
        }
    }

    fn boss_trigger(&mut self) {
        let Some((bx, kind)) = self.boss else { return };
        if self.boss_started || self.p.x < (bx + 4) as f32 * TS {
            return;
        }
        self.boss_started = true;
        self.lock = Some(bx as f32 * TS);
        let (w, h, hp) = match kind {
            BossKind::Mudmaw => (30.0, 26.0, 6),
            BossKind::Shellord => (30.0, 24.0, 6),
            BossKind::Stormwing => (30.0, 20.0, 6),
            BossKind::Gnarl => (32.0, 28.0, 8),
        };
        let mut e = Ent::new(Kind::Boss, bx as f32 * TS + 300.0, -40.0, w, h);
        e.hp = hp;
        e.boss = Some(kind);
        e.ox = bx as f32 * TS;
        self.add(e);
    }

    fn update_camera(&mut self) {
        let max = self.max_cam();
        match self.lock {
            Some(l) => self.cam += (l - self.cam).clamp(-3.0, 3.0),
            None => {
                let target = self.p.x + PW / 2.0 - SCREEN_W * 0.42;
                if target > self.cam {
                    self.cam = target;
                }
            }
        }
        self.cam = self.cam.clamp(0.0, max);
    }

    fn update_parts(&mut self) {
        for p in self.parts.iter_mut() {
            p.x += p.vx;
            p.y += p.vy;
            p.vy += p.g;
            p.t -= 1;
        }
        self.parts.retain(|p| p.t > 0 && p.y < 260.0);
        // Effects only: drop the oldest if a burst piles up too many.
        const MAX_PARTS: usize = 300;
        if self.parts.len() > MAX_PARTS {
            let extra = self.parts.len() - MAX_PARTS;
            self.parts.drain(..extra);
        }
    }

    pub fn sparkle(&mut self, x: f32, y: f32, n: usize, seed: u32) {
        for i in 0..n {
            let h = crate::gfx::hash(seed.wrapping_add(i as u32 * 7919).wrapping_add(self.t));
            let a = (h % 628) as f32 / 100.0;
            let s = 0.5 + (h >> 10) as f32 % 100.0 / 60.0;
            self.parts.push(Part { x, y, vx: a.cos() * s, vy: a.sin() * s, g: 0.02, t: 30, kind: 1, c: 0 });
        }
    }

    // ------------------------------------------------------------- entities

    fn update_ents(&mut self, cx: &mut Ctx) {
        let mut ents = std::mem::take(&mut self.ents);
        for e in ents.iter_mut() {
            if e.gone || e.kind.platform() {
                continue;
            }
            if e.dying == 1 {
                e.t += 1;
                if e.t > 30 {
                    e.gone = true;
                }
                continue;
            }
            if e.dying == 2 {
                e.vy += 0.3;
                e.x += e.vx;
                e.y += e.vy;
                if e.y > 260.0 {
                    e.gone = true;
                }
                continue;
            }
            if e.inv > 0 {
                e.inv -= 1;
            }
            match e.kind {
                Kind::Mudlet => self.walk(e, 0.5, false),
                Kind::Thornhog => self.walk(e, 0.55, true),
                Kind::Snail => match e.st {
                    0 => self.walk(e, 0.45, true),
                    1 => {
                        e.t += 1;
                        self.walk(e, 0.0, false);
                        if e.t > 380 {
                            e.st = 0;
                            e.dir = if self.p.x < e.x { -1.0 } else { 1.0 };
                        }
                    }
                    _ => {
                        let before = e.dir;
                        self.walk(e, 3.4, false);
                        if e.dir != before && (e.x - self.cam).abs() < SCREEN_W {
                            cx.sfx.push(Sfx::Thud);
                        }
                        e.arg = (e.arg - 1).max(0);
                    }
                },
                Kind::Flitter => {
                    e.t += 1;
                    e.x += e.dir * 0.65;
                    e.y = e.oy + (e.t as f32 * 0.07).sin() * 18.0;
                }
                Kind::Hopper => {
                    e.t += 1;
                    if e.ground && e.t > 80 {
                        e.t = 0;
                        e.dir = if self.p.x < e.x { -1.0 } else { 1.0 };
                        e.vy = -4.6;
                        e.vx = e.dir * 1.3;
                        e.ground = false;
                    }
                    if e.ground {
                        e.vx = 0.0;
                    }
                    let (nx, hit) = self.sweep_x(e.x, e.y, e.w, e.h, e.vx);
                    e.x = nx;
                    if hit {
                        e.vx = -e.vx;
                    }
                    e.vy = (e.vy + 0.25).min(5.0);
                    let (ny, stop) = self.sweep_y(e.x, e.y, e.w, e.h, e.vy, true);
                    e.y = ny;
                    if stop && e.vy > 0.0 {
                        e.ground = true;
                    }
                    if stop {
                        e.vy = 0.0;
                    }
                }
                Kind::Cinder => {
                    if e.st == 0 {
                        e.t -= 1;
                        if e.t <= 0 {
                            e.st = 1;
                            e.vy = -(2.0 * 0.16 * (e.arg as f32 * TS + 16.0)).sqrt();
                        }
                    } else {
                        e.vy += 0.16;
                        e.y += e.vy;
                        if e.vy > 0.0 && e.y >= e.oy {
                            e.y = e.oy;
                            e.st = 0;
                            e.t = 60 + (crate::gfx::hash(e.id + self.t) % 50) as i32;
                        }
                    }
                }
                Kind::Dropstone => match e.st {
                    0 => {
                        if (self.p.x + PW / 2.0 - e.cx()).abs() < 30.0 && self.p.y > e.y {
                            e.st = 1;
                            e.t = 0;
                        }
                    }
                    1 => {
                        e.t += 1;
                        if e.t > 22 {
                            e.st = 2;
                        }
                    }
                    _ => {
                        e.vy = (e.vy + 0.35).min(6.0);
                        let (ny, landed) = self.sweep_y(e.x, e.y, e.w, e.h, e.vy, false);
                        e.y = ny;
                        if landed {
                            e.gone = true;
                            for i in 0..5 {
                                let a = i as f32 * 0.6 + 0.4;
                                self.parts.push(Part {
                                    x: e.cx(),
                                    y: e.y + e.h - 4.0,
                                    vx: -a.cos() * 1.6,
                                    vy: -a.sin() * 2.5 - 1.0,
                                    g: 0.25,
                                    t: 40,
                                    kind: 2,
                                    c: 0x8a8aa0,
                                });
                            }
                            if (e.x - self.cam).abs() < SCREEN_W {
                                cx.sfx.push(Sfx::Thud);
                            }
                        }
                    }
                },
                Kind::Mace => e.t += 1,
                Kind::Sunberry => {
                    if e.st == 0 {
                        rise(e);
                    } else {
                        self.walk(e, 1.0, false);
                    }
                }
                Kind::Clover => {
                    if e.st == 0 {
                        rise(e);
                    } else {
                        self.walk(e, 1.2, false);
                    }
                }
                Kind::Sparkseed => {
                    if e.st == 0 {
                        rise(e);
                    }
                }
                Kind::Comet => {
                    if e.st == 0 {
                        rise(e);
                    } else {
                        let (nx, hit) = self.sweep_x(e.x, e.y, e.w, e.h, e.dir * 1.4);
                        e.x = nx;
                        if hit {
                            e.dir = -e.dir;
                        }
                        e.vy = (e.vy + 0.25).min(5.0);
                        let (ny, stop) = self.sweep_y(e.x, e.y, e.w, e.h, e.vy, true);
                        e.y = ny;
                        if stop {
                            e.vy = if e.vy > 0.0 { -4.2 } else { 0.0 };
                        }
                    }
                }
                Kind::GemPop => {
                    e.t += 1;
                    e.vy += 0.4;
                    e.y += e.vy;
                    if e.t > 26 {
                        e.gone = true;
                    }
                }
                Kind::Spark => {
                    e.t += 1;
                    let (nx, hit) = self.sweep_x(e.x, e.y, e.w, e.h, e.vx);
                    e.x = nx;
                    e.vy = (e.vy + 0.4).min(5.0);
                    let (ny, stop) = self.sweep_y(e.x, e.y, e.w, e.h, e.vy, true);
                    e.y = ny;
                    if stop {
                        e.vy = if e.vy > 0.0 { -3.0 } else { 0.0 };
                    }
                    if hit || e.t > 150 || e.x < self.cam - 16.0 || e.x > self.cam + SCREEN_W + 16.0 {
                        e.gone = true;
                        self.parts.push(Part {
                            x: e.x,
                            y: e.y,
                            vx: 0.0,
                            vy: -0.3,
                            g: 0.0,
                            t: 12,
                            kind: 2,
                            c: 0xffd84a,
                        });
                    }
                }
                Kind::Popup => {
                    e.t += 1;
                    e.y -= 0.6;
                    if e.t > 40 {
                        e.gone = true;
                    }
                }
                Kind::Shot => self.shot(e),
                Kind::Boss => self.boss_update(e, cx),
                Kind::Lantern => {
                    e.t += 1;
                    if e.st == 0 && e.t > 70 {
                        e.st = 1;
                    }
                }
                Kind::Checkpoint => {
                    if e.st == 0 && self.p.x > e.x {
                        e.st = 1;
                        self.got_checkpoint = true;
                        cx.sfx.push(Sfx::Chime);
                        let (x, y) = (e.cx(), e.y + 6.0);
                        self.sparkle(x, y, 10, e.id);
                    }
                }
                Kind::Goal | Kind::PlatH | Kind::PlatV | Kind::PlatFall => {}
            }
            let keep = matches!(e.kind, Kind::Checkpoint | Kind::Goal | Kind::Lantern | Kind::Boss | Kind::Mace);
            if !keep && e.x + e.w < self.cam - 96.0 {
                e.gone = true;
            }
            if e.y > (ROWS + 3) as f32 * TS {
                e.gone = true;
            }
        }
        let spawned = std::mem::take(&mut self.ents);
        ents.extend(spawned);
        ents.retain(|e| !e.gone);
        self.ents = ents;
        self.projectiles(cx);
    }

    /// Walk with gravity, turning at walls (and at ledges, if `cautious`).
    fn walk(&self, e: &mut Ent, speed: f32, cautious: bool) {
        e.vx = e.dir * speed;
        let (nx, hit) = self.sweep_x(e.x, e.y, e.w, e.h, e.vx);
        e.x = nx;
        if hit {
            e.dir = -e.dir;
        }
        e.vy = (e.vy + 0.35).min(5.0);
        let (ny, stop) = self.sweep_y(e.x, e.y, e.w, e.h, e.vy, true);
        e.y = ny;
        e.ground = stop && e.vy > 0.0;
        if stop {
            e.vy = 0.0;
        }
        if cautious && e.ground {
            let fx = if e.dir > 0.0 { e.x + e.w + 1.0 } else { e.x - 1.0 };
            let ty = ((e.y + e.h + 2.0) / TS).floor() as i32;
            let t = self.tile((fx / TS).floor() as i32, ty);
            if !(t.solid() || t.semisolid()) {
                e.dir = -e.dir;
            }
        }
    }

    /// Sparks and sliding shells against enemies.
    fn projectiles(&mut self, cx: &mut Ctx) {
        let n = self.ents.len();
        let mut kills: Vec<(usize, usize)> = Vec::new();
        for i in 0..n {
            let a = &self.ents[i];
            let spark = a.kind == Kind::Spark;
            let shell = a.kind == Kind::Snail && a.st == 2;
            if a.gone || a.dying != 0 || !(spark || shell) {
                continue;
            }
            for (j, b) in self.ents.iter().enumerate() {
                if i == j || b.gone || b.dying != 0 {
                    continue;
                }
                let target = b.kind.killable() || (spark && b.kind == Kind::Boss);
                if target && a.hits(b.x, b.y, b.w, b.h) {
                    kills.push((i, j));
                    break;
                }
            }
        }
        for (i, j) in kills {
            if self.ents[i].gone || self.ents[j].dying != 0 {
                continue;
            }
            let spark = self.ents[i].kind == Kind::Spark;
            if spark {
                self.ents[i].gone = true;
            }
            if self.ents[j].kind == Kind::Boss {
                self.boss_damage(j, 1, cx);
                continue;
            }
            let dir = if self.ents[i].vx < 0.0 { -1.0 } else { 1.0 };
            let b = &mut self.ents[j];
            b.dying = 2;
            b.vy = -3.5;
            b.vx = dir * 1.0;
            let (x, y) = (b.x, b.y);
            // A shell hitting a shell stops both.
            if !spark && self.ents[j].kind == Kind::Snail && self.ents[j].st == 2 {
                self.ents[i].dying = 2;
                self.ents[i].vy = -3.5;
            }
            cx.sfx.push(Sfx::Kick);
            let pts = if spark { 200 } else { 400 };
            self.score_at(cx, pts, x, y);
        }
    }

    // ------------------------------------------------------------- the hero

    fn interact(&mut self, cx: &mut Ctx) {
        if self.phase != Phase::Play {
            return;
        }
        let power = cx.run.power;
        let ph = self.player_h(power);
        let (px, py, pw, phh) = (self.p.x + 1.0, self.p.y + 1.0, PW - 2.0, ph - 1.0);
        let prev_bottom = self.p.y + ph - self.p.vy.max(0.0);
        let falling = self.p.vy > 0.0;
        let comet = self.p.comet > 0;
        let mut d = Deferred::default();
        for i in 0..self.ents.len() {
            let e = &self.ents[i];
            if e.gone || e.dying != 0 {
                continue;
            }
            if e.kind == Kind::Mace {
                let a = e.t as f32 * e.arg2 as f32 * 0.0025;
                for k in 1..=e.arg {
                    let bx = e.ox + a.cos() * k as f32 * 9.0;
                    let by = e.oy + a.sin() * k as f32 * 9.0;
                    if bx + 4.0 > px && bx - 4.0 < px + pw && by + 4.0 > py && by - 4.0 < py + phh {
                        d.hurt = true;
                    }
                }
                continue;
            }
            if e.kind == Kind::Checkpoint || e.kind == Kind::Popup || e.kind.platform() {
                continue;
            }
            if e.kind == Kind::Goal {
                if self.p.x + PW / 2.0 > e.x + 30.0 {
                    self.phase = Phase::Goal { t: 0 };
                    self.p.vx = 0.0;
                    cx.sfx.push(Sfx::Lantern);
                    return;
                }
                continue;
            }
            if !e.hits(px, py, pw, phh) {
                continue;
            }
            let stomp = falling && prev_bottom <= e.y + 7.0;
            match e.kind {
                Kind::Mudlet | Kind::Flitter | Kind::Hopper => {
                    if comet {
                        self.knock(i, cx);
                    } else if stomp {
                        let (x, y) = (e.x, e.y);
                        let k = e.kind;
                        let e = &mut self.ents[i];
                        if k == Kind::Mudlet {
                            e.dying = 1;
                            e.t = 0;
                        } else {
                            e.dying = 2;
                            e.vy = 0.0;
                            e.vx = 0.0;
                        }
                        self.bounce(cx);
                        self.stomp_points(cx, x, y);
                    } else if self.p.inv == 0 {
                        d.hurt = true;
                    }
                }
                Kind::Thornhog => {
                    if comet {
                        self.knock(i, cx);
                    } else if self.p.inv == 0 {
                        d.hurt = true;
                    }
                }
                Kind::Snail => {
                    let st = e.st;
                    let (x, y, ecx) = (e.x, e.y, e.cx());
                    if comet {
                        self.knock(i, cx);
                    } else if st == 1 || (st == 0 && stomp) {
                        if st == 0 {
                            let e = &mut self.ents[i];
                            e.st = 1;
                            e.t = 0;
                            e.vx = 0.0;
                            self.bounce(cx);
                            self.stomp_points(cx, x, y);
                        } else {
                            let pc = self.p.x + PW / 2.0;
                            let dir = if (ecx - pc).abs() < 2.0 { self.p.face } else { (ecx - pc).signum() };
                            let e = &mut self.ents[i];
                            e.st = 2;
                            e.dir = dir;
                            e.arg = 12;
                            e.x += dir * 4.0;
                            cx.sfx.push(Sfx::Kick);
                            if stomp {
                                self.bounce(cx);
                            }
                            self.score_at(cx, 100, x, y);
                        }
                    } else if st == 2 && stomp {
                        let e = &mut self.ents[i];
                        e.st = 1;
                        e.t = 0;
                        self.bounce(cx);
                        self.stomp_points(cx, x, y);
                    } else if st == 2 && e.arg > 0 {
                        // Just kicked: give Juni a moment to get clear.
                    } else if self.p.inv == 0 {
                        d.hurt = true;
                    }
                }
                Kind::Cinder | Kind::Dropstone | Kind::Shot => {
                    if !comet && self.p.inv == 0 {
                        d.hurt = true;
                    }
                }
                Kind::Boss => {
                    if self.boss_contact(i, stomp, cx) && !comet && self.p.inv == 0 {
                        d.hurt = true;
                    }
                }
                Kind::Sunberry | Kind::Sparkseed | Kind::Comet | Kind::Clover => {
                    if e.st == 0 {
                        continue;
                    }
                    let (k, x, y) = (e.kind, e.x, e.y);
                    self.ents[i].gone = true;
                    self.collect(k, x, y, cx);
                }
                Kind::Lantern if e.st == 1 => {
                    self.phase = Phase::Lantern { t: 0 };
                    self.p.vx = 0.0;
                    cx.sfx.push(Sfx::Lantern);
                    return;
                }
                _ => {}
            }
        }
        if d.hurt {
            self.hurt_player(cx);
        }
    }

    fn knock(&mut self, i: usize, cx: &mut Ctx) {
        let dir = if self.ents[i].cx() < self.p.x { -1.0 } else { 1.0 };
        let e = &mut self.ents[i];
        e.dying = 2;
        e.vy = -3.5;
        e.vx = dir;
        let (x, y) = (e.x, e.y);
        cx.sfx.push(Sfx::Kick);
        self.stomp_points(cx, x, y);
    }

    fn bounce(&mut self, cx: &mut Ctx) {
        self.p.vy = -4.2;
        self.p.jumping = false;
        if self.held_jump {
            self.p.vy = -5.4;
            self.p.jumping = true;
        }
        self.p.ground = false;
        self.p.plat = None;
        cx.sfx.push(Sfx::Stomp);
    }

    fn collect(&mut self, k: Kind, x: f32, y: f32, cx: &mut Ctx) {
        let from = cx.run.power;
        match k {
            Kind::Sunberry => {
                if from == Power::Small {
                    cx.run.power = Power::Big;
                    self.grow(from);
                }
                cx.sfx.push(Sfx::PowerUp);
                self.score_at(cx, 1000, x, y);
            }
            Kind::Sparkseed => {
                if from != Power::Ember {
                    cx.run.power = Power::Ember;
                    self.grow(from);
                }
                cx.sfx.push(Sfx::PowerUp);
                self.score_at(cx, 1000, x, y);
            }
            Kind::Comet => {
                self.p.comet = 600;
                cx.sfx.push(Sfx::PowerUp);
                self.score_at(cx, 1000, x, y);
            }
            Kind::Clover => self.one_up(cx, x, y),
            _ => {}
        }
    }

    fn grow(&mut self, from: Power) {
        if from == Power::Small {
            self.p.y -= BIG_H - SMALL_H;
        }
        self.phase = Phase::Grow { t: 0, from };
    }

    pub fn hurt_player(&mut self, cx: &mut Ctx) {
        if self.p.inv > 0 || self.p.comet > 0 || self.phase != Phase::Play {
            return;
        }
        let from = cx.run.power;
        match from {
            Power::Small => self.kill_player(cx),
            Power::Big | Power::Ember => {
                cx.run.power = if from == Power::Ember { Power::Big } else { Power::Small };
                if cx.run.power == Power::Small {
                    if !self.p.crouch {
                        self.p.y += BIG_H - SMALL_H;
                    }
                    self.p.crouch = false;
                }
                self.p.inv = 150;
                self.phase = Phase::Grow { t: 0, from };
                cx.sfx.push(Sfx::PowerDown);
            }
        }
    }

    pub fn kill_player(&mut self, cx: &mut Ctx) {
        if matches!(self.phase, Phase::Dying { .. } | Phase::Done(_)) {
            return;
        }
        if cx.run.power != Power::Small && !self.p.crouch {
            self.p.y += BIG_H - SMALL_H;
        }
        cx.run.power = Power::Small;
        self.p.crouch = false;
        self.p.comet = 0;
        self.phase = Phase::Dying { t: 0 };
    }

    fn dying(&mut self, t: i32) {
        if t == 30 {
            self.p.vy = -5.5;
        }
        if t > 30 {
            self.p.vy += 0.25;
            self.p.y += self.p.vy;
        }
        self.phase = if t >= 170 { Phase::Done(Outcome::Died) } else { Phase::Dying { t: t + 1 } };
    }

    fn goal_walk(&mut self, t: i32, cx: &mut Ctx) {
        let gate = self.ents.iter().find(|e| e.kind == Kind::Goal).map(|e| e.x).unwrap_or(self.p.x);
        let ph = self.player_h(cx.run.power);
        if self.p.x < gate + 52.0 {
            self.p.face = 1.0;
            self.p.vx = 1.2;
            let (nx, _) = self.sweep_x(self.p.x, self.p.y, PW, ph, self.p.vx);
            self.p.x = nx;
            self.p.anim += 0.13;
        } else {
            self.p.vx = 0.0;
        }
        self.p.vy = (self.p.vy + G).min(MAX_FALL);
        let (ny, stop) = self.sweep_y(self.p.x, self.p.y, PW, ph, self.p.vy, true);
        self.p.y = ny;
        if stop {
            self.p.vy = 0.0;
            self.p.ground = true;
        }
        if t % 12 == 0 && t < 120 {
            let (x, y) = (gate + 32.0, self.p.y.min(150.0) - 40.0);
            self.sparkle(x, y, 6, t as u32);
        }
        self.update_camera();
        self.phase = self.tally(t, 110, Outcome::Cleared, cx);
    }

    fn lantern_scene(&mut self, t: i32, cx: &mut Ctx) {
        self.p.vx = 0.0;
        if t % 8 == 0 && t < 150 {
            let (x, y) = (self.lantern_x, 120.0);
            self.sparkle(x, y, 8, t as u32 * 3);
        }
        if t == 20 {
            self.flash = 30;
        }
        self.phase = self.tally(t, 200, Outcome::WorldCleared, cx);
    }

    /// After `start` frames, turn the clock into points, then finish.
    fn tally(&mut self, t: i32, start: i32, done: Outcome, cx: &mut Ctx) -> Phase {
        let next = |t| match done {
            Outcome::Cleared => Phase::Goal { t },
            _ => Phase::Lantern { t },
        };
        if t < start {
            return next(t + 1);
        }
        if self.time > 0 {
            let n = self.time.min(2);
            self.time -= n;
            cx.run.score += 50 * n as u32;
            if t % 4 == 0 {
                cx.sfx.push(Sfx::Tick);
            }
            return next(t + 1);
        }
        if self.tsub < 70 {
            self.tsub += 1;
            return next(t + 1);
        }
        Phase::Done(done)
    }
}

fn rise(e: &mut Ent) {
    e.t += 1;
    e.y -= 1.0;
    if e.t >= 16 {
        e.st = 1;
        e.t = 0;
    }
}

fn make_foe(s: Spawn, t: u32) -> Ent {
    let (x, y) = (s.x as f32 * TS, s.y as f32 * TS);
    match s.foe {
        Foe::Mudlet => Ent::new(Kind::Mudlet, x + 1.0, y + 2.0, 14.0, 14.0),
        Foe::Snail => Ent::new(Kind::Snail, x + 1.0, y + 3.0, 14.0, 13.0),
        Foe::Flitter => Ent::new(Kind::Flitter, x + 1.0, y + 3.0, 14.0, 9.0),
        Foe::Thornhog => Ent::new(Kind::Thornhog, x + 1.0, y + 3.0, 14.0, 13.0),
        Foe::Hopper => {
            let mut e = Ent::new(Kind::Hopper, x + 1.0, y + 4.0, 14.0, 12.0);
            e.t = (crate::gfx::hash(s.x as u32 ^ t) % 60) as i32;
            e
        }
        Foe::Cinder(h) => {
            let mut e = Ent::new(Kind::Cinder, x + 2.0, (ROWS - 1) as f32 * TS + 4.0, 12.0, 12.0);
            e.arg = h;
            e.t = (crate::gfx::hash(s.x as u32) % 60) as i32 + 20;
            e
        }
        Foe::Dropstone => Ent::new(Kind::Dropstone, x + 1.0, y, 14.0, 14.0),
        Foe::Mace(n, sp) => {
            let mut e = Ent::new(Kind::Mace, x, y, 16.0, 16.0);
            e.ox = x + 8.0;
            e.oy = y + 8.0;
            e.arg = n;
            e.arg2 = sp;
            e
        }
        Foe::PlatH(r) => {
            let mut e = Ent::new(Kind::PlatH, x, y, 48.0, 8.0);
            e.arg = r;
            e
        }
        Foe::PlatV(r) => {
            let mut e = Ent::new(Kind::PlatV, x, y, 48.0, 8.0);
            e.arg = r;
            e
        }
        Foe::PlatFall => Ent::new(Kind::PlatFall, x, y, 32.0, 8.0),
    }
}
