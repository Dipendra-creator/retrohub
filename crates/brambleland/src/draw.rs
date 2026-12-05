//! Drawing a level: parallax backgrounds, tiles, creatures and effects.

use crate::art::art;
use crate::boss::{ACORN, FEATHER};
use crate::font;
use crate::gfx::{hash, mix, shade, Blit, Fb, H, W};
use crate::level::{BossKind, Theme, ROWS, T};
use crate::world::{Ent, Kind, Phase, Power, World, PW};

/// Colors for one theme.
pub struct Look {
    pub sky: (u32, u32),
    pub ground: Vec<u32>,
    pub top: &'static str,
    pub body: &'static str,
    pub brick: Vec<u32>,
    pub clouds: bool,
}

pub fn look(theme: Theme) -> Look {
    let a = art();
    let g = |c: &[(char, u32)]| a.recolor("ground", c);
    let b = |c: &[(char, u32)]| a.recolor("brick", c);
    let (top, body) = if theme.castle() {
        ("castle_top", "castle")
    } else if theme == Theme::Sky {
        ("cloud_top", "cloud")
    } else {
        ("ground_top", "ground")
    };
    let (sky, ground, brick) = match theme {
        Theme::Meadow => ((0x5cb4ff, 0xc8ecff), g(&[]), b(&[])),
        Theme::Burrow => (
            (0x141224, 0x2a2840),
            g(&[
                ('a', 0x7ad6a8),
                ('b', 0x3e9c7c),
                ('c', 0x276a58),
                ('d', 0x6e6c8e),
                ('e', 0x4c4a6a),
                ('f', 0x343250),
                ('k', 0x12121e),
            ]),
            b(&[('m', 0x12121e), ('r', 0x6a78a0), ('R', 0x46527a), ('h', 0xa0b0d8)]),
        ),
        Theme::Keep => (
            (0x1e1a2a, 0x3a3048),
            g(&[('a', 0xc8c4d4), ('b', 0x9a96ae), ('d', 0x7a7690), ('e', 0x625e78), ('f', 0x4a4660), ('k', 0x1c1a26)]),
            b(&[]),
        ),
        Theme::Dusk => (
            (0xff7a5a, 0xffd89a),
            g(&[('a', 0xf0c860), ('b', 0xc89a34), ('c', 0x8a6420), ('d', 0xc87a4a), ('e', 0x9e5a3a), ('f', 0x6e3a28)]),
            b(&[]),
        ),
        Theme::Crystal => (
            (0x0e1430, 0x22305a),
            g(&[
                ('a', 0x9ae8ff),
                ('b', 0x4ab4e4),
                ('c', 0x2a74a8),
                ('d', 0x5c4a8c),
                ('e', 0x403272),
                ('f', 0x2c2254),
                ('k', 0x140e28),
            ]),
            b(&[('m', 0x140e28), ('r', 0x7a5ab0), ('R', 0x56408a), ('h', 0xb08ae0)]),
        ),
        Theme::Fort => (
            (0x2a1e1a, 0x4a3426),
            g(&[('a', 0xe0cca2), ('b', 0xb09a70), ('d', 0x9a8460), ('e', 0x7e6a4a), ('f', 0x5e4e36), ('k', 0x241c10)]),
            b(&[]),
        ),
        Theme::Sky => {
            ((0x58b8ff, 0xe8f8ff), g(&[('a', 0xffffff), ('b', 0xeaf2ff), ('c', 0xc8d8f4), ('k', 0x8aa0c8)]), b(&[]))
        }
        Theme::Canopy => (
            (0x88d8c0, 0xeaf8d8),
            g(&[
                ('a', 0x9ae86a),
                ('b', 0x56c044),
                ('c', 0x2e8030),
                ('d', 0xa8743e),
                ('e', 0x80542c),
                ('f', 0x5a3a1c),
                ('k', 0x24140a),
            ]),
            b(&[]),
        ),
        Theme::Tower => (
            (0x2a3450, 0x6a7898),
            g(&[('a', 0xb4c0d8), ('b', 0x8a96b4), ('d', 0x6a7896), ('e', 0x56627e), ('f', 0x404a66), ('k', 0x161a28)]),
            b(&[]),
        ),
        Theme::Ash => (
            (0x2a0810, 0xa8381c),
            g(&[
                ('a', 0x8a7070),
                ('b', 0x5e4a4a),
                ('c', 0x3a2e2e),
                ('d', 0x4a3838),
                ('e', 0x362828),
                ('f', 0x241a1a),
                ('k', 0x120a0a),
            ]),
            b(&[('m', 0x120a0a), ('r', 0x6a4a44), ('R', 0x4a302c), ('h', 0x9a7068)]),
        ),
        Theme::Depths => (
            (0x140606, 0x3a1010),
            g(&[
                ('a', 0xa05a3a),
                ('b', 0x6a3428),
                ('c', 0x4a2018),
                ('d', 0x4a2a2a),
                ('e', 0x341c1c),
                ('f', 0x221010),
                ('k', 0x100606),
            ]),
            b(&[('m', 0x100606), ('r', 0x8a3a2a), ('R', 0x5a2418), ('h', 0xc0603a)]),
        ),
        Theme::Citadel => (
            (0x1a0e1a, 0x3a1a2a),
            g(&[('a', 0x9a86a8), ('b', 0x74627e), ('d', 0x5e4e6a), ('e', 0x4a3c56), ('f', 0x342a40), ('k', 0x140e1a)]),
            b(&[]),
        ),
    };
    Look { sky, ground, top, body, brick, clouds: theme == Theme::Sky }
}

// ------------------------------------------------------------------ scenery

fn gradient(fb: &mut Fb, top: u32, bottom: u32) {
    for y in 0..H {
        fb.rect(0, y, W, 1, mix(top, bottom, (y * 256 / H) as u32));
    }
}

fn hills(fb: &mut Fb, off: f32, base: i32, amp: f32, color: u32, rim: u32) {
    for x in 0..W {
        let u = x as f32 + off;
        let h = base - ((u * 0.012).sin() * amp + (u * 0.027 + 1.3).sin() * amp * 0.5) as i32;
        fb.rect(x, h, 1, H - h, color);
        fb.rect(x, h, 1, 2, rim);
    }
}

fn crags(fb: &mut Fb, off: f32, base: i32, amp: f32, color: u32) {
    for x in 0..W {
        let u = x as f32 + off;
        let saw = ((u * 0.021).fract() - 0.5).abs() * 2.0;
        let h = base - (saw * amp + (u * 0.05).sin() * amp * 0.2) as i32;
        fb.rect(x, h, 1, H - h, color);
    }
}

fn puff(fb: &mut Fb, cx: i32, cy: i32, s: i32, white: u32, shadow: u32) {
    fb.ellipse(cx, cy + 3 * s, 20 * s, 6 * s, shadow);
    fb.ellipse(cx - 12 * s, cy, 11 * s, 7 * s, white);
    fb.ellipse(cx + 1, cy - 4 * s, 13 * s, 10 * s, white);
    fb.ellipse(cx + 14 * s, cy + s, 10 * s, 6 * s, white);
}

fn clouds(fb: &mut Fb, off: f32, cell: i32, s: i32, white: u32, shadow: u32, ymax: u32) {
    let k0 = (off as i32).div_euclid(cell) - 1;
    for k in k0..k0 + W / cell + 3 {
        let h = hash(k as u32 ^ 0x51ed);
        let cx = k * cell - off as i32 + (h % 60) as i32;
        let cy = 22 + ((h >> 8) % ymax) as i32;
        puff(fb, cx, cy, s, white, shadow);
    }
}

fn sun(fb: &mut Fb, x: i32, y: i32, r: i32, c: u32, halo: u32) {
    fb.ellipse(x, y, r + 8, r + 8, halo);
    fb.ellipse(x, y, r, r, c);
}

fn cave(fb: &mut Fb, off: f32, rock: u32, far: u32, t: u32, theme: Theme) {
    // Far pillars.
    let cell = 70;
    let k0 = ((off * 0.5) as i32).div_euclid(cell) - 1;
    for k in k0..k0 + W / cell + 3 {
        let h = hash(k as u32 ^ 0xc0de);
        let x = k * cell - (off * 0.5) as i32;
        let w = 18 + (h % 20) as i32;
        fb.rect(x, 0, w, H, far);
    }
    // Stalactites and stalagmites.
    let cell = 46;
    let k0 = (off as i32).div_euclid(cell) - 1;
    for k in k0..k0 + W / cell + 3 {
        let h = hash(k as u32 ^ 0xbeef);
        let cx = k * cell - off as i32 + (h % 20) as i32;
        let w = 12 + ((h >> 5) % 18) as i32;
        let len = 24 + ((h >> 9) % 60) as i32;
        fb.tri([(cx - w / 2, 0), (cx + w / 2, 0), (cx, len)], rock);
        let len2 = 20 + ((h >> 15) % 50) as i32;
        fb.tri([(cx + 20 - w / 2, H), (cx + 20 + w / 2, H), (cx + 20, H - len2 - 40)], rock);
        if theme == Theme::Crystal && h.is_multiple_of(3) {
            let (c1, c2) = if h.is_multiple_of(2) { (0x6ae8ff, 0xc8f8ff) } else { (0xff7ad0, 0xffc8f0) };
            let bx = cx + 8;
            let by = H - 60 - ((h >> 20) % 50) as i32;
            fb.tri([(bx - 5, by + 20), (bx + 5, by + 20), (bx, by - 4)], c1);
            fb.tri([(bx - 1, by + 20), (bx + 5, by + 20), (bx + 1, by)], c2);
            fb.tri([(bx + 4, by + 22), (bx + 12, by + 22), (bx + 9, by + 6)], c1);
        }
    }
    if theme == Theme::Depths {
        for y in H - 70..H {
            let a = ((y - (H - 70)) * 120 / 70) as u32;
            fb.blend_rect(0, y, W, 1, 0xff4a1a, a);
        }
        embers(fb, t, 26, 0xff8a3a);
    }
}

fn embers(fb: &mut Fb, t: u32, n: u32, c: u32) {
    for i in 0..n {
        let h = hash(i * 977 + 13);
        let speed = 1 + h % 3;
        let x = ((h >> 4) % W as u32) as i32 + ((t as f32 * 0.02 + i as f32).sin() * 6.0) as i32;
        let y = H - ((t * speed + (h >> 12)) % (H as u32 + 20)) as i32;
        fb.rect(x, y, 2, 2, c);
    }
}

fn castle_wall(fb: &mut Fb, off: f32, wall: u32, mortar: u32, window: u32, t: u32, storm: bool) {
    fb.clear(wall);
    let o = off as i32;
    for row in 0..(H / 16 + 1) {
        let y = row * 16;
        fb.rect(0, y, W, 1, mortar);
        let shift = if row % 2 == 0 { 0 } else { 16 };
        let mut x = -((o + shift).rem_euclid(32));
        while x < W {
            fb.rect(x, y, 1, 16, mortar);
            fb.rect(x + 1, y + 1, 30, 1, shade(wall, 24));
            x += 32;
        }
    }
    let flash = storm && hash(t / 100).is_multiple_of(3) && t % 100 < 5;
    let cell = 224;
    let k0 = o.div_euclid(cell) - 1;
    for k in k0..k0 + W / cell + 3 {
        let wx = k * cell - o + 60;
        // An arched window.
        let sky = if flash { 0xe8f0ff } else { window };
        fb.rect(wx - 4, 44, 36, 60, shade(wall, -60));
        fb.ellipse(wx + 14, 44, 18, 16, shade(wall, -60));
        fb.rect(wx, 46, 28, 56, sky);
        fb.ellipse(wx + 14, 46, 14, 12, sky);
        for s in 0..4 {
            let h = hash((k * 31 + s) as u32);
            fb.set(wx + 3 + (h % 22) as i32, 40 + ((h >> 8) % 50) as i32, 0xfff8d0);
        }
        fb.rect(wx + 13, 36, 2, 66, shade(wall, -60));
        fb.rect(wx, 72, 28, 2, shade(wall, -60));
        // A torch.
        let tx = wx + 112;
        fb.rect(tx - 2, 96, 4, 14, 0x4a3020);
        fb.rect(tx - 5, 94, 10, 3, 0x6a4a30);
        let f = (hash((t / 4).wrapping_add(k as u32)) % 3) as i32;
        fb.glow(tx, 86, 22, 20, 0xffa040, 70);
        fb.ellipse(tx, 88 - f, 4, 7 + f, 0xff8a1a);
        fb.ellipse(tx, 90 - f, 2, 4, 0xffe08a);
    }
}

fn volcano(fb: &mut Fb, cam: f32, t: u32) {
    let off = cam * 0.15;
    let cell = 260;
    let k0 = (off as i32).div_euclid(cell) - 1;
    for k in k0..k0 + W / cell + 3 {
        let h = hash(k as u32 ^ 0xf1e);
        let cx = k * cell - off as i32 + (h % 80) as i32;
        let top = 70 + ((h >> 8) % 30) as i32;
        fb.tri([(cx - 120, H), (cx + 120, H), (cx - 14, top)], 0x3a0e14);
        fb.tri([(cx - 120, H), (cx + 120, H), (cx + 14, top)], 0x3a0e14);
        fb.rect(cx - 14, top, 29, 4, 0xff6a1a);
        for s in 0..4 {
            let age = ((t / 2 + s * 40 + (h % 40)) % 160) as i32;
            let r = 6 + age / 10;
            fb.glow(cx + age / 6, top - 8 - age, r, r * 2 / 3, 0x6a4a4a, (160 - age as u32).min(140));
        }
    }
    crags(fb, cam * 0.4, 190, 40.0, 0x220a0e);
    embers(fb, t, 30, 0xffa040);
}

fn canopy(fb: &mut Fb, cam: f32) {
    for (par, color, bark, w) in [(0.2, 0x9ac8a8, 0x86b496, 26), (0.45, 0x6a4a2a, 0x523820, 40)] {
        let off = cam * par;
        let cell = if w > 30 { 150 } else { 90 };
        let k0 = (off as i32).div_euclid(cell) - 1;
        for k in k0..k0 + W / cell + 3 {
            let h = hash(k as u32 ^ w as u32);
            let x = k * cell - off as i32 + (h % 40) as i32;
            fb.rect(x, 0, w, H, color);
            for s in 0..6 {
                let hh = hash(h + s);
                fb.rect(x + 4 + (hh % (w as u32 - 8)) as i32, ((hh >> 8) % H as u32) as i32, 2, 18, bark);
            }
            fb.ellipse(x + w / 2, 6, w + 30, 26, if w > 30 { 0x3a8a3a } else { 0x8ac89a });
        }
    }
    for x in (0..W).step_by(6) {
        let u = x as f32 + cam * 0.6;
        let y = 18 + ((u * 0.05).sin() * 8.0) as i32;
        fb.ellipse(x, y, 8, 6, 0x4a9a4a);
    }
}

// ------------------------------------------------------------------ world

impl World {
    pub fn draw(&self, fb: &mut Fb, power: Power) {
        let lk = look(self.theme);
        let jitter = if self.shake > 0 { ((self.t * 7) % 5) as i32 - 2 } else { 0 };
        let cam = self.cam.floor() as i32 + jitter;
        self.draw_bg(fb, &lk);

        // Items still rising out of their blocks go behind the tiles.
        for e in self.ents.iter().filter(|e| e.st == 0 && is_item(e.kind)) {
            self.draw_ent(fb, e, cam);
        }
        self.draw_tiles(fb, &lk, cam);
        for e in &self.ents {
            if matches!(e.kind, Kind::Goal | Kind::Checkpoint | Kind::Lantern) {
                self.draw_ent(fb, e, cam);
            }
        }
        for e in &self.ents {
            if !matches!(e.kind, Kind::Goal | Kind::Checkpoint | Kind::Lantern | Kind::Popup)
                && !(e.st == 0 && is_item(e.kind))
            {
                self.draw_ent(fb, e, cam);
            }
        }
        self.draw_player(fb, power, cam);
        self.draw_parts(fb, cam);
        for e in self.ents.iter().filter(|e| e.kind == Kind::Popup) {
            let s = if e.arg < 0 { "1UP".to_string() } else { e.arg.to_string() };
            let c = if e.arg < 0 { 0x8aff8a } else { 0xffffff };
            font::text(fb, e.x as i32 - cam, e.y as i32, &s, c, 1);
        }
        if self.flash > 0 {
            fb.blend_rect(0, 0, W, H, 0xfff8e0, (self.flash as u32 * 7).min(200));
        }
    }

    fn draw_bg(&self, fb: &mut Fb, lk: &Look) {
        let cam = self.cam;
        let t = self.t;
        match self.theme {
            Theme::Meadow => {
                gradient(fb, lk.sky.0, lk.sky.1);
                clouds(fb, cam * 0.12, 190, 1, 0xffffff, 0xd8ecff, 60);
                hills(fb, cam * 0.25, 150, 18.0, 0x8ccfb0, 0xa8e0c8);
                hills(fb, cam * 0.5, 178, 14.0, 0x5cb85a, 0x7ad070);
            }
            Theme::Dusk => {
                gradient(fb, lk.sky.0, lk.sky.1);
                sun(fb, 290 - (cam * 0.04) as i32, 122, 26, 0xfff0b0, 0xffc890);
                clouds(fb, cam * 0.12, 210, 1, 0xffd0b8, 0xf0a088, 50);
                hills(fb, cam * 0.25, 150, 18.0, 0xb0607a, 0xc47a8a);
                hills(fb, cam * 0.5, 178, 14.0, 0x7a4a6a, 0x8a5a7a);
            }
            Theme::Sky => {
                gradient(fb, lk.sky.0, lk.sky.1);
                sun(fb, 330, 36, 16, 0xfffbe0, 0xfff0a0);
                clouds(fb, cam * 0.1, 230, 2, 0xf4faff, 0xd0e4f8, 30);
                clouds(fb, cam * 0.3, 160, 1, 0xffffff, 0xd8ecff, 110);
            }
            Theme::Canopy => {
                gradient(fb, lk.sky.0, lk.sky.1);
                canopy(fb, cam);
            }
            Theme::Burrow => {
                gradient(fb, lk.sky.0, lk.sky.1);
                cave(fb, cam * 0.4, 0x24223a, 0x1c1a30, t, self.theme);
            }
            Theme::Crystal => {
                gradient(fb, lk.sky.0, lk.sky.1);
                cave(fb, cam * 0.4, 0x1a2450, 0x141c40, t, self.theme);
            }
            Theme::Depths => {
                gradient(fb, lk.sky.0, lk.sky.1);
                cave(fb, cam * 0.4, 0x2a0c0c, 0x200808, t, self.theme);
            }
            Theme::Keep => castle_wall(fb, cam * 0.5, 0x2e2840, 0x221e30, 0x1a2450, t, false),
            Theme::Fort => castle_wall(fb, cam * 0.5, 0x4a3828, 0x382a1e, 0x3a2a50, t, false),
            Theme::Tower => castle_wall(fb, cam * 0.5, 0x2e3650, 0x222840, 0x4a5a80, t, true),
            Theme::Citadel => castle_wall(fb, cam * 0.5, 0x2e1a28, 0x22121e, 0x5a1a1a, t, false),
            Theme::Ash => {
                gradient(fb, lk.sky.0, lk.sky.1);
                volcano(fb, cam, t);
            }
        }
    }

    fn draw_tiles(&self, fb: &mut Fb, lk: &Look, cam: i32) {
        let a = art();
        let x0 = cam.div_euclid(16);
        // Pits fade into darkness so they read as holes (in the sky there is
        // only more sky below).
        let pits = if self.theme == Theme::Sky { 0..0 } else { x0..x0 + W / 16 + 2 };
        for tx in pits {
            if self.tile(tx, ROWS - 1) == T::Empty && tx >= 0 && tx < self.w {
                for y in 168..H {
                    let k = ((y - 168) * 230 / (H - 168)) as u32;
                    fb.blend_rect(tx * 16 - cam, y, 16, 1, 0x05030a, k);
                }
            }
        }
        let rune_glow = {
            let k = ((self.t as f32 * 0.08).sin() * 0.5 + 0.5) * 200.0;
            mix(0xffd84a, 0xfffbe0, k as u32)
        };
        let rune_pal = a.recolor("block", &[('s', rune_glow)]);
        for ty in 0..ROWS {
            for tx in x0..=x0 + W / 16 + 1 {
                let t = self.tile(tx, ty);
                if t == T::Empty || t.hidden() {
                    continue;
                }
                let bump = self
                    .bumps
                    .iter()
                    .find(|b| b.0 == tx && b.1 == ty)
                    .map(|b| -[0, 3, 5, 6, 6, 5, 4, 3, 2, 1][b.2.clamp(0, 9) as usize])
                    .unwrap_or(0);
                let (sx, sy) = (tx * 16 - cam, ty * 16 + bump);
                let above = self.tile(tx, ty - 1);
                let (name, pal): (&str, &[u32]) = match t {
                    T::Ground => {
                        let exposed = ty > 0 && !above.solid();
                        (if exposed { lk.top } else { lk.body }, &lk.ground)
                    }
                    T::Brick | T::BrickGems | T::BrickPower | T::BrickComet => ("brick", &lk.brick),
                    T::RuneGem | T::RunePower | T::RuneComet | T::RuneLife => ("rune", &rune_pal),
                    T::Used => ("used", a.pal("block")),
                    T::Stone => ("stone", a.pal("stone")),
                    T::Plank => {
                        if lk.clouds {
                            ("puff", a.pal("puff"))
                        } else {
                            ("plank", a.pal("wood"))
                        }
                    }
                    T::Spikes => ("spikes", a.pal("spike")),
                    T::Lava => {
                        if above == T::Lava {
                            ("lava", a.pal("lava"))
                        } else if (self.t / 20).is_multiple_of(2) {
                            ("lava_top0", a.pal("lava"))
                        } else {
                            ("lava_top1", a.pal("lava"))
                        }
                    }
                    T::Gem => {
                        let f = ["gem0", "gem1", "gem2", "gem1"][((self.t / 8).wrapping_add(tx as u32) % 4) as usize];
                        (f, a.pal("gem"))
                    }
                    T::StumpTL => ("stump_tl", a.pal("wood")),
                    T::StumpTR => ("stump_tr", a.pal("wood")),
                    T::StumpL => ("stump_l", a.pal("wood")),
                    T::StumpR => ("stump_r", a.pal("wood")),
                    _ => continue,
                };
                let s = a.get(name);
                let flip = matches!(t, T::Gem) && ((self.t / 8).wrapping_add(tx as u32) % 4) == 3;
                fb.blit(s, pal, sx, sy, Blit::flip(flip));
            }
        }
    }

    fn draw_player(&self, fb: &mut Fb, power: Power, cam: i32) {
        let a = art();
        let p = &self.p;
        let blink = p.inv > 0 && (p.inv / 3) % 2 == 1;
        let (form, frame) = match self.phase {
            Phase::Dying { .. } => (Power::Small, "juni_die"),
            Phase::Grow { t, from } => {
                let f = if (t / 4) % 2 == 0 { from } else { power };
                (f, "")
            }
            _ => (power, ""),
        };
        if blink && matches!(self.phase, Phase::Play) {
            return;
        }
        let small = form == Power::Small;
        let name = if !frame.is_empty() {
            frame.to_string()
        } else {
            let walking = p.vx.abs() > 0.1;
            let step = if (p.anim as i32) % 2 == 0 { "walk1" } else { "walk2" };
            let pose = if p.crouch && !small {
                "crouch"
            } else if !p.ground && !matches!(self.phase, Phase::Goal { .. } | Phase::Lantern { .. }) {
                "jump"
            } else if p.skid {
                "skid"
            } else if p.throw_t > 0 && !small {
                "throw"
            } else if walking {
                step
            } else {
                "stand"
            };
            format!("juni_{}_{pose}", if small { "s" } else { "b" })
        };
        let s = a.get(&name);
        let pal = if p.comet > 0 {
            a.pal(["juni_comet0", "juni_comet1", "juni_comet2"][((self.t / 3) % 3) as usize])
        } else if form == Power::Ember {
            a.pal("juni_ember")
        } else {
            a.pal("juni")
        };
        let ph = if small || p.crouch { 14.0 } else { 26.0 };
        let sx = (p.x + PW / 2.0) as i32 - 8 - cam;
        let sy = (p.y + ph) as i32 - s.h;
        let sy = if matches!(self.phase, Phase::Dying { .. }) { p.y as i32 - 2 } else { sy + 1 };
        fb.blit(s, pal, sx, sy, Blit::flip(p.face < 0.0 && !name.ends_with("die")));
        if p.comet > 0 && self.t.is_multiple_of(4) {
            fb.blit(
                a.get("sparkle"),
                a.pal("sparkle"),
                sx + (self.t as i32 * 5) % 16,
                sy + (self.t as i32 * 3) % 20,
                Blit::default(),
            );
        }
    }

    fn draw_parts(&self, fb: &mut Fb, cam: i32) {
        let a = art();
        for p in &self.parts {
            let (x, y) = (p.x as i32 - cam, p.y as i32);
            match p.kind {
                0 => {
                    let lk = look(self.theme);
                    fb.blit(
                        a.get("debris"),
                        &lk.brick_debris(),
                        x,
                        y,
                        Blit { flip: (p.t / 4) % 2 == 0, ..Default::default() },
                    )
                }
                1 => {
                    if p.t > 8 || p.t % 2 == 0 {
                        fb.blit(a.get("sparkle"), a.pal("sparkle"), x - 3, y - 3, Blit::default());
                    }
                }
                2 => fb.rect(x - 2, y - 2, 4, 4, if p.c == 0 { 0xd8d0c8 } else { p.c }),
                _ => {
                    let c = if p.t % 4 < 2 { 0xffd84a } else { 0xff6a1a };
                    fb.rect(x - 1, y - 1, 3, 3, c);
                }
            }
        }
    }

    fn draw_ent(&self, fb: &mut Fb, e: &Ent, cam: i32) {
        let a = art();
        let x = e.x as i32 - cam;
        let y = e.y as i32;
        if !(-80..=W + 80).contains(&x) {
            return;
        }
        let anim = (self.t / 12).is_multiple_of(2);
        let flipped = e.dying == 2;
        let mut o = Blit { vflip: flipped, ..Default::default() };
        let sprite = |n: &str| a.get(n);
        match e.kind {
            Kind::Mudlet => {
                let n = if e.dying == 1 {
                    "mudlet_flat"
                } else if anim {
                    "mudlet_a"
                } else {
                    "mudlet_b"
                };
                let s = sprite(n);
                fb.blit(s, a.default_pal(s), x - 1, y + e.h as i32 - 16, o);
            }
            Kind::Snail => {
                let n = match e.st {
                    0 => {
                        if anim {
                            "snail_a"
                        } else {
                            "snail_b"
                        }
                    }
                    1 if e.t > 290 && (e.t / 6) % 2 == 0 => "shell_peek",
                    _ => "shell",
                };
                o.flip = e.dir > 0.0;
                let s = sprite(n);
                let dy = if e.st == 2 && (self.t / 3).is_multiple_of(2) { 1 } else { 0 };
                fb.blit(s, a.default_pal(s), x - 1, y + e.h as i32 - 16 + dy, o);
            }
            Kind::Flitter => {
                let s = sprite(if (self.t / 8).is_multiple_of(2) { "flitter_a" } else { "flitter_b" });
                fb.blit(s, a.default_pal(s), x - 1, y - 4, o);
            }
            Kind::Thornhog => {
                o.flip = e.dir < 0.0;
                let s = sprite(if anim { "thornhog_a" } else { "thornhog_b" });
                fb.blit(s, a.default_pal(s), x - 1, y + e.h as i32 - 16, o);
            }
            Kind::Hopper => {
                let s = sprite(if e.ground { "hopper_sit" } else { "hopper_jump" });
                fb.blit(s, a.default_pal(s), x - 1, y + e.h as i32 - 16, o);
            }
            Kind::Cinder => {
                if e.st == 0 {
                    return;
                }
                o.vflip = e.vy > 0.0;
                let s = sprite(if (self.t / 6).is_multiple_of(2) { "cinder_a" } else { "cinder_b" });
                fb.blit(s, a.default_pal(s), x - 2, y - 2, o);
            }
            Kind::Dropstone => {
                let dx = if e.st == 1 { (self.t % 3) as i32 - 1 } else { 0 };
                let s = sprite("dropstone");
                fb.blit(s, a.default_pal(s), x - 1 + dx, y, o);
            }
            Kind::Mace => {
                let ang = e.t as f32 * e.arg2 as f32 * 0.0025;
                let (ox, oy) = (e.ox as i32 - cam, e.oy as i32);
                fb.rect(ox - 5, oy - 5, 10, 10, 0x3a3640);
                fb.rect(ox - 4, oy - 4, 8, 8, 0x6a6678);
                for k in 1..=e.arg {
                    let bx = ox + (ang.cos() * k as f32 * 9.0) as i32;
                    let by = oy + (ang.sin() * k as f32 * 9.0) as i32;
                    if k == e.arg {
                        let s = sprite("mace_ball");
                        fb.blit(s, a.default_pal(s), bx - 6, by - 6, Blit::default());
                    } else {
                        let s = sprite("mace_link");
                        fb.blit(s, a.default_pal(s), bx - 3, by - 3, Blit::default());
                    }
                }
            }
            Kind::PlatH | Kind::PlatV | Kind::PlatFall => {
                let w = e.w as i32;
                let shakey = if e.kind == Kind::PlatFall && e.st == 0 && e.t > 0 { (self.t % 2) as i32 } else { 0 };
                let (top, mid, bot) = if self.theme == Theme::Sky {
                    (0xffffff, 0xe8f0ff, 0xa8b8d8)
                } else if self.theme.castle() || e.kind == Kind::PlatFall {
                    (0xd0ccd8, 0x9a96ae, 0x5a566e)
                } else {
                    (0xf0c088, 0xc88a4a, 0x8a5a2e)
                };
                let y = y + shakey;
                fb.rect(x, y, w, 8, 0x2a1608);
                fb.rect(x + 1, y + 1, w - 2, 2, top);
                fb.rect(x + 1, y + 3, w - 2, 3, mid);
                fb.rect(x + 1, y + 6, w - 2, 1, bot);
                for i in (12..w - 4).step_by(16) {
                    fb.rect(x + i, y + 1, 1, 6, bot);
                }
            }
            Kind::Sunberry | Kind::Sparkseed | Kind::Comet | Kind::Clover => {
                let n = match e.kind {
                    Kind::Sunberry => "sunberry",
                    Kind::Sparkseed => "sparkseed",
                    Kind::Comet => "comet",
                    _ => "clover",
                };
                let s = sprite(n);
                let pal = if e.kind == Kind::Comet && (self.t / 4).is_multiple_of(2) {
                    a.recolor("star", &[('y', 0xffffff), ('Y', 0xffe03a)])
                } else {
                    a.default_pal(s).to_vec()
                };
                fb.blit(s, &pal, x - 1, y - 1, Blit::default());
            }
            Kind::GemPop => {
                let f = ["gem0", "gem1", "gem2", "gem1"][((e.t / 3) % 4) as usize];
                let s = sprite(f);
                fb.blit(s, a.default_pal(s), x, y, Blit::default());
            }
            Kind::Spark => {
                let s = sprite(if (self.t / 3).is_multiple_of(2) { "spark_a" } else { "spark_b" });
                fb.blit(s, a.default_pal(s), x, y, Blit::default());
            }
            Kind::Checkpoint => {
                fb.rect(x + 7, y + 12, 3, 20, 0x5a3a1a);
                fb.rect(x + 7, y + 12, 1, 20, 0x8a5a2e);
                let lit = e.st == 1;
                if lit {
                    fb.glow(x + 8, y + 7, 16, 16, 0xffe08a, 120);
                }
                let s = sprite(if lit { "lantern_lit" } else { "lantern_dark" });
                fb.blit(s, a.default_pal(s), x, y, Blit::default());
            }
            Kind::Goal => {
                let lit = matches!(self.phase, Phase::Goal { .. });
                let stone = (0xb8b4c8, 0x8a86a0, 0x1e1a24);
                for px in [x, x + 52] {
                    fb.rect(px, y + 8, 12, 88, stone.2);
                    fb.rect(px + 1, y + 9, 10, 86, stone.1);
                    fb.rect(px + 1, y + 9, 3, 86, stone.0);
                    for j in (20..90).step_by(16) {
                        fb.rect(px + 1, y + j, 10, 1, stone.2);
                    }
                }
                fb.rect(x - 4, y, 72, 10, stone.2);
                fb.rect(x - 3, y + 1, 70, 8, 0x9a7a4a);
                fb.rect(x - 3, y + 1, 70, 2, 0xc8a46a);
                // Ivy along the beam.
                for i in 0..9 {
                    let h = hash(i + 7);
                    fb.ellipse(x - 2 + i as i32 * 8, y + 9 + (h % 3) as i32, 3, 2, 0x3a9a3a);
                }
                fb.rect(x + 31, y + 10, 2, 6, 0x2a1608);
                if lit {
                    let r = 22 + ((self.t / 4) % 3) as i32;
                    fb.glow(x + 32, y + 22, r, r, 0xfff0b0, 200);
                }
                let s = sprite(if lit { "lantern_lit" } else { "lantern_dark" });
                fb.blit(s, a.default_pal(s), x + 24, y + 14, Blit::default());
            }
            Kind::Lantern => {
                if e.st == 0 {
                    if (e.t / 4) % 2 == 0 {
                        fb.blit(sprite("sparkle"), a.pal("sparkle"), x + 8, y + 18, Blit::default());
                    }
                    return;
                }
                let lit = matches!(self.phase, Phase::Lantern { .. });
                fb.rect(x + 9, y + 28, 6, 16, 0x5a4a6a);
                fb.rect(x + 4, y + 40, 16, 4, 0x3a2e40);
                if lit {
                    let r = 40 + ((self.t / 3) % 4) as i32;
                    fb.glow(x + 12, y + 12, r * 2, r * 2, 0xfff0b0, 120);
                    fb.glow(x + 12, y + 12, r, r, 0xfff6c8, 230);
                } else {
                    fb.glow(x + 12, y + 12, 24, 24, 0xffe08a, 70);
                }
                let s = sprite(if lit { "lantern_lit" } else { "lantern_dark" });
                fb.blit_scaled(s, a.default_pal(s), x - 4, y - 4, 2, Blit::default());
            }
            Kind::Boss => self.draw_boss(fb, e, x, y),
            Kind::Shot => match e.arg {
                FEATHER => {
                    fb.rect(x + 3, y, 2, 9, 0xe8ecf8);
                    fb.rect(x + 2, y + 2, 1, 5, 0x8a96c0);
                    fb.rect(x + 5, y + 2, 1, 5, 0x8a96c0);
                    fb.rect(x + 3, y + 8, 2, 2, 0x4a4a6a);
                }
                ACORN => {
                    fb.ellipse_outlined(x + 5, y + 6, 5, 5, 0xa0642a, 0x2a1608);
                    fb.rect(x, y, 11, 4, 0x5a3a1a);
                    fb.rect(x + 5, y - 3, 1, 3, 0x2a1608);
                    if (self.t / 2).is_multiple_of(2) {
                        fb.rect(x + 4, y - 5, 3, 3, 0xffd84a);
                    }
                }
                _ => {
                    let c = if (self.t / 2).is_multiple_of(2) { 0xff8a1a } else { 0xffd84a };
                    fb.ellipse(x + 6, y + 8, 6, 5, c);
                    fb.ellipse(x + 6, y + 9, 3, 2, 0xfff0b0);
                }
            },
            Kind::Popup => {}
        }
    }

    fn draw_boss(&self, fb: &mut Fb, e: &Ent, x: i32, y: i32) {
        let Some(kind) = e.boss else { return };
        let hit = e.inv > 0 && (e.inv / 3) % 2 == 0;
        let w = e.w as i32;
        let h = e.h as i32;
        let cx = x + w / 2;
        let bottom = y + h;
        let face = if self.p.x + PW / 2.0 < e.cx() { -1 } else { 1 };
        let ink = 0x1a0c08;
        let col = |c: u32| if hit { 0xffffff } else { c };
        let upside = e.dying == 2;
        let ty = |dy: i32| if upside { bottom - (dy - y) - h } else { dy };
        match kind {
            BossKind::Mudmaw => {
                let squash = if e.st == 2 { -3 } else { ((self.t / 10) % 2) as i32 };
                let (rx, ry) = (18 - squash, 14 + squash);
                let by = ty(bottom - ry);
                fb.ellipse_outlined(cx, by, rx, ry, col(0x8a5a2e), ink);
                fb.ellipse(cx - 6, by - 6, 7, 4, col(0xb88250));
                // Sprout crown.
                fb.rect(cx, by - ry - 6, 2, 6, 0x3a8a32);
                fb.ellipse(cx - 5, by - ry - 7, 5, 3, 0x6ad04a);
                fb.ellipse(cx + 6, by - ry - 8, 5, 3, 0x6ad04a);
                for ex in [-7, 7] {
                    fb.ellipse(cx + ex, by - 3, 4, 4, 0xffffff);
                    fb.rect(cx + ex + face * 2 - 1, by - 3, 3, 3, ink);
                    fb.line(
                        cx + ex - 4,
                        by - 9 + if ex < 0 { 0 } else { 2 },
                        cx + ex + 3,
                        by - 9 + if ex < 0 { 2 } else { 0 },
                        ink,
                    );
                }
                fb.ellipse(cx, by + 6, 8, 3, 0x3a1a0a);
                for tx in [-5, -1, 3] {
                    fb.rect(cx + tx, by + 4, 2, 2, 0xffffff);
                }
            }
            BossKind::Shellord => {
                let hidden = matches!(e.st, 2 | 3);
                let by = ty(bottom - 12);
                if !hidden {
                    fb.ellipse_outlined(cx + face * 4, bottom - 6, 18, 6, col(0xe6cf7a), ink);
                    let hx = cx + face * 16;
                    fb.ellipse_outlined(hx, bottom - 12, 6, 8, col(0xe6cf7a), ink);
                    for s in [-3, 3] {
                        fb.line(hx + s, bottom - 18, hx + s + face * 3, bottom - 30, ink);
                        fb.ellipse(hx + s + face * 3, bottom - 31, 3, 3, 0xffffff);
                        fb.rect(hx + s + face * 4, bottom - 32, 2, 2, ink);
                    }
                }
                fb.ellipse_outlined(cx - face * 3, by - 4, 15, 14, col(0x3aa0d8), ink);
                let spin = if e.st == 3 { self.t as f32 * 0.4 * -e.dir } else { 0.0 };
                for r in [11.0f32, 7.0, 3.0] {
                    for k in 0..10 {
                        let a = spin + k as f32 * 0.63 + r * 0.3;
                        let px = cx - face * 3 + (a.cos() * r) as i32;
                        let py = by - 4 + (a.sin() * r) as i32;
                        fb.rect(px, py, 2, 2, col(0x246e9e));
                    }
                }
                fb.ellipse(cx - face * 3 - 5, by - 11, 4, 2, col(0xa8e4ff));
                for k in 0..4 {
                    let sx = cx - face * 3 - 12 + k * 8;
                    fb.tri([(sx - 3, by - 15), (sx + 3, by - 15), (sx, by - 22)], 0xffd84a);
                }
            }
            BossKind::Stormwing => {
                let flap = ((self.t as f32 * 0.3).sin() * 9.0) as i32;
                let by = ty(y + h / 2);
                let wing = col(0x4a5a90);
                fb.tri([(cx - 4, by - 2), (cx - 30, by - 10 + flap), (cx - 10, by + 6)], wing);
                fb.tri([(cx + 4, by - 2), (cx + 30, by - 10 + flap), (cx + 10, by + 6)], wing);
                fb.tri([(cx - face * 14, by + 2), (cx - face * 26, by + 8), (cx - face * 22, by - 2)], col(0x3a4a7a));
                fb.ellipse_outlined(cx, by, 14, 9, col(0x6a7ab0), ink);
                fb.ellipse(cx, by + 3, 9, 5, col(0xc8d0f0));
                let hx = cx + face * 12;
                fb.ellipse_outlined(hx, by - 7, 7, 6, col(0x6a7ab0), ink);
                fb.tri([(hx + face * 5, by - 8), (hx + face * 14, by - 5), (hx + face * 5, by - 3)], 0xffc83a);
                fb.rect(hx + face * 2 - 1, by - 10, 3, 3, 0xffffff);
                fb.rect(hx + face * 3 - 1, by - 9, 2, 2, ink);
                fb.line(hx - 4, by - 14, hx + face * 4, by - 12, ink);
                // A crest like a lightning bolt.
                fb.tri([(hx - face * 2, by - 12), (hx - face * 6, by - 20), (hx + face, by - 14)], 0xffe84a);
            }
            BossKind::Gnarl => {
                let run = matches!(e.st, 3) || (e.st == 1 && (self.t / 8).is_multiple_of(2));
                let by = ty(bottom - 14);
                // Cape.
                fb.tri([(cx - face * 6, by - 10), (cx - face * 26, by + 12), (cx - face * 4, by + 10)], col(0x7a2a6a));
                for (i, lx) in [-12, -5, 5, 12].iter().enumerate() {
                    let lift = if run && i % 2 == 0 { 3 } else { 0 };
                    fb.rect(cx + lx - 2, bottom - 8 - lift, 5, 8, col(0x3a2418));
                }
                fb.ellipse_outlined(cx, by, 17, 11, col(0x6a4a3a), ink);
                fb.ellipse(cx - face * 3, by - 5, 10, 4, col(0x8a6a52));
                let hx = cx + face * 15;
                fb.ellipse_outlined(hx, by - 4, 9, 8, col(0x7a5a48), ink);
                fb.ellipse_outlined(hx + face * 7, by - 1, 4, 3, col(0xd08a80), ink);
                fb.rect(hx + face * 7 - 1, by - 2, 1, 1, ink);
                fb.tri([(hx + face * 3, by + 2), (hx + face * 5, by + 2), (hx + face * 6, by - 6)], 0xfff8e0);
                fb.rect(hx + face * 2, by - 7, 3, 3, if e.st == 4 { 0xffffff } else { 0xff3a3a });
                // Helmet.
                let helm = if e.st == 4 { 0x7a7a8a } else { 0xb0b6c8 };
                fb.ellipse_outlined(hx - face * 2, by - 10, 9, 5, col(helm), ink);
                fb.tri(
                    [(hx - face * 2 - 2, by - 14), (hx - face * 2 + 2, by - 14), (hx - face * 2, by - 22)],
                    col(helm),
                );
                if e.st == 4 {
                    for k in 0..3 {
                        let a = self.t as f32 * 0.15 + k as f32 * 2.1;
                        let sx = hx + (a.cos() * 12.0) as i32;
                        let sy = by - 20 + (a.sin() * 4.0) as i32;
                        fb.blit(art().get("sparkle"), art().pal("sparkle"), sx - 3, sy - 3, Blit::default());
                    }
                }
                if e.st == 2 && (self.t / 3).is_multiple_of(2) {
                    fb.rect(cx - face * 18, bottom - 3, 6, 3, 0xd8d0c8);
                }
            }
        }
        // Name and health bar while the fight is on.
        if e.dying == 0 && e.st != 0 {
            let max = if kind == BossKind::Gnarl { 8 } else { 6 };
            let name = match kind {
                BossKind::Mudmaw => "MUDMAW",
                BossKind::Shellord => "SHELLORD",
                BossKind::Stormwing => "STORMWING",
                BossKind::Gnarl => "BARON GNARL",
            };
            let (bw, bx, by) = (120, W / 2 - 60, 28);
            font::center(fb, W / 2, 18, name, 0xffd8a0, 1);
            fb.rect(bx - 2, by - 2, bw + 4, 8, 0x140c1c);
            fb.rect(bx, by, bw, 4, 0x3a2a2a);
            let fill = bw * e.hp.max(0) / max;
            let c = if e.inv > 0 && (self.t / 3).is_multiple_of(2) { 0xffffff } else { 0xff5a5a };
            fb.rect(bx, by, fill, 4, c);
            fb.rect(bx, by, fill, 1, shade(c, 90));
            for i in 1..max {
                fb.rect(bx + bw * i / max, by, 1, 4, 0x140c1c);
            }
        }
    }
}

fn is_item(k: Kind) -> bool {
    matches!(k, Kind::Sunberry | Kind::Sparkseed | Kind::Comet | Kind::Clover)
}

impl Look {
    /// Brick shards take the brick colors.
    pub fn brick_debris(&self) -> Vec<u32> {
        // debris palette chars: k r R l  <- brick chars: m r R h
        vec![self.brick[0], self.brick[1], self.brick[2], self.brick[3]]
    }
}
