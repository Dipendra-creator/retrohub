//! Drawing into the 0RGB framebuffer.

use crate::art::Sprite;
use crate::{HEIGHT, WIDTH};

pub const W: i32 = WIDTH as i32;
pub const H: i32 = HEIGHT as i32;

pub struct Fb<'a> {
    pub px: &'a mut [u32],
}

#[derive(Clone, Copy, Default)]
pub struct Blit {
    pub flip: bool,
    pub vflip: bool,
    /// Draw every opaque pixel in this color (hit flash, shadows).
    pub solid: Option<u32>,
}

impl Blit {
    pub fn flip(flip: bool) -> Self {
        Blit { flip, ..Default::default() }
    }
}

impl<'a> Fb<'a> {
    pub fn new(px: &'a mut [u32]) -> Self {
        debug_assert_eq!(px.len(), WIDTH * HEIGHT);
        Fb { px }
    }

    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: u32) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.px[(y * W + x) as usize] = c;
        }
    }

    pub fn clear(&mut self, c: u32) {
        self.px.fill(c);
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (x0, y0) = (x.max(0), y.max(0));
        let (x1, y1) = ((x + w).min(W), (y + h).min(H));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for yy in y0..y1 {
            let row = (yy * W) as usize;
            self.px[row + x0 as usize..row + x1 as usize].fill(c);
        }
    }

    /// Blend `c` over a rectangle; `a` is 0 (none) to 256 (opaque).
    pub fn blend_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, a: u32) {
        let (x0, y0) = (x.max(0), y.max(0));
        let (x1, y1) = ((x + w).min(W), (y + h).min(H));
        for yy in y0..y1 {
            for xx in x0..x1 {
                let i = (yy * W + xx) as usize;
                self.px[i] = mix(self.px[i], c, a);
            }
        }
    }

    /// Scale the whole picture toward black; `keep` is 0..=256.
    pub fn fade(&mut self, keep: u32) {
        if keep >= 256 {
            return;
        }
        for p in self.px.iter_mut() {
            *p = mix(0, *p, keep);
        }
    }

    pub fn blit(&mut self, s: &Sprite, pal: &[u32], x: i32, y: i32, o: Blit) {
        for sy in 0..s.h {
            let dy = y + sy;
            if !(0..H).contains(&dy) {
                continue;
            }
            let ry = if o.vflip { s.h - 1 - sy } else { sy };
            for sx in 0..s.w {
                let dx = x + sx;
                if !(0..W).contains(&dx) {
                    continue;
                }
                let rx = if o.flip { s.w - 1 - sx } else { sx };
                let i = s.px[(ry * s.w + rx) as usize];
                if i != 0 {
                    let c = o.solid.unwrap_or_else(|| pal.get(i as usize - 1).copied().unwrap_or(0xff00ff));
                    self.px[(dy * W + dx) as usize] = c;
                }
            }
        }
    }

    /// Blit at 2x or more (bosses, logo).
    pub fn blit_scaled(&mut self, s: &Sprite, pal: &[u32], x: i32, y: i32, scale: i32, o: Blit) {
        for sy in 0..s.h {
            let ry = if o.vflip { s.h - 1 - sy } else { sy };
            for sx in 0..s.w {
                let rx = if o.flip { s.w - 1 - sx } else { sx };
                let i = s.px[(ry * s.w + rx) as usize];
                if i != 0 {
                    let c = o.solid.unwrap_or_else(|| pal.get(i as usize - 1).copied().unwrap_or(0xff00ff));
                    self.rect(x + sx * scale, y + sy * scale, scale, scale, c);
                }
            }
        }
    }

    /// Filled ellipse.
    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u32) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for dy in -ry..=ry {
            let t = 1.0 - (dy as f32 / ry as f32).powi(2);
            let half = (rx as f32 * t.max(0.0).sqrt()).round() as i32;
            self.rect(cx - half, cy + dy, half * 2 + 1, 1, c);
        }
    }

    /// Soft glow: an ellipse blended over the picture, strongest in the middle.
    pub fn glow(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u32, a: u32) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for dy in -ry..=ry {
            let y = cy + dy;
            if !(0..H).contains(&y) {
                continue;
            }
            for dx in -rx..=rx {
                let x = cx + dx;
                if !(0..W).contains(&x) {
                    continue;
                }
                let d = (dx as f32 / rx as f32).powi(2) + (dy as f32 / ry as f32).powi(2);
                if d < 1.0 {
                    let i = (y * W + x) as usize;
                    self.px[i] = mix(self.px[i], c, (a as f32 * (1.0 - d)) as u32);
                }
            }
        }
    }

    /// Ellipse with a 1px outline.
    pub fn ellipse_outlined(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, fill: u32, line: u32) {
        self.ellipse(cx, cy, rx + 1, ry + 1, line);
        self.ellipse(cx, cy, rx, ry, fill);
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Filled triangle (used for mountains and wings).
    pub fn tri(&mut self, p: [(i32, i32); 3], c: u32) {
        let mut v = p;
        v.sort_by_key(|q| q.1);
        let [(x0, y0), (x1, y1), (x2, y2)] = v;
        let edge = |xa: i32, ya: i32, xb: i32, yb: i32, y: i32| -> f32 {
            if yb == ya {
                xa as f32
            } else {
                xa as f32 + (xb - xa) as f32 * (y - ya) as f32 / (yb - ya) as f32
            }
        };
        for y in y0.max(0)..=y2.min(H - 1) {
            let a = edge(x0, y0, x2, y2, y);
            let b = if y < y1 { edge(x0, y0, x1, y1, y) } else { edge(x1, y1, x2, y2, y) };
            let (l, r) = if a < b { (a, b) } else { (b, a) };
            let (l, r) = (l.round() as i32, r.round() as i32);
            self.rect(l, y, r - l + 1, 1, c);
        }
    }
}

/// Blend `b` over `a`; `t` is 0 (all a) to 256 (all b).
#[inline]
pub fn mix(a: u32, b: u32, t: u32) -> u32 {
    let t = t.min(256);
    let u = 256 - t;
    let ch = |s: u32| (((a >> s) & 0xff) * u + ((b >> s) & 0xff) * t) >> 8;
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Lighten (`amt` > 0) or darken (`amt` < 0) a color, -256..=256.
pub fn shade(c: u32, amt: i32) -> u32 {
    if amt >= 0 {
        mix(c, 0xffffff, amt as u32)
    } else {
        mix(c, 0x000000, (-amt) as u32)
    }
}

/// Deterministic hash noise for decorations.
pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}
