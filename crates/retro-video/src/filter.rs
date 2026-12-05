//! CPU "shader" passes.
//!
//! GPUI samples its sprite atlas bilinearly and does not expose custom
//! fragment shaders, so the filters run on the emulator thread and produce an
//! image close to the on-screen size. The GPU then only has a small (< 2×)
//! bilinear step left, which keeps pixels crisp and CRT masks intact.

use crate::VideoFrame;

/// Which filter to run (mirrors `retro_common::config::ShaderMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FilterMode {
    #[default]
    Sharp,
    Smooth,
    CrtEasymode,
    Scanlines,
}

use FilterMode as ShaderMode;

#[derive(Clone, Copy, Debug)]
pub struct FilterParams {
    pub mode: FilterMode,
    /// On-screen size of the game image in device pixels (0 = unknown).
    pub target_w: u32,
    pub target_h: u32,
    /// Upper bound for the output size in pixels.
    pub max_pixels: u32,
}

impl Default for FilterParams {
    fn default() -> Self {
        Self { mode: ShaderMode::Sharp, target_w: 0, target_h: 0, max_pixels: 6_000_000 }
    }
}

fn factors(src: &VideoFrame, p: &FilterParams, min_x: u32, min_y: u32, max: u32) -> (u32, u32) {
    let (w, h) = (src.width.max(1), src.height.max(1));
    let (tw, th) = if p.target_w == 0 || p.target_h == 0 { (w * 3, h * 3) } else { (p.target_w, p.target_h) };
    let mut kx = (tw / w).clamp(min_x, max);
    let mut ky = (th / h).clamp(min_y, max);
    while (w * kx) as u64 * (h * ky) as u64 > p.max_pixels as u64 && (kx > 1 || ky > 1) {
        if ky >= kx && ky > 1 {
            ky -= 1;
        } else if kx > 1 {
            kx -= 1;
        }
    }
    (kx.max(1), ky.max(1))
}

/// Run the selected filter from `src` into `dst`.
pub fn apply_filter(src: &VideoFrame, p: &FilterParams, dst: &mut VideoFrame) {
    if src.is_empty() {
        dst.clone_from(src);
        return;
    }
    match p.mode {
        ShaderMode::Smooth => dst.clone_from(src),
        ShaderMode::Sharp => {
            let (kx, ky) = factors(src, p, 1, 1, 8);
            if kx == 1 && ky == 1 {
                dst.clone_from(src);
            } else {
                scale_nearest(src, kx, ky, dst, |_, _| [256, 256, 256]);
            }
        }
        ShaderMode::Scanlines => {
            let (kx, ky) = factors(src, p, 1, 2, 8);
            let dark = 115u32; // ~45 %
            scale_nearest(
                src,
                kx,
                ky,
                dst,
                move |row, _| {
                    if row == ky - 1 {
                        [dark, dark, dark]
                    } else {
                        [256, 256, 256]
                    }
                },
            );
        }
        ShaderMode::CrtEasymode => crt_easymode(src, p, dst),
    }
    dst.aspect = src.aspect;
    dst.seq = src.seq;
}

/// Nearest-neighbour scale with a per-(sub-row, column) RGB multiplier
/// (8.8 fixed point).
fn scale_nearest(src: &VideoFrame, kx: u32, ky: u32, dst: &mut VideoFrame, mul: impl Fn(u32, u32) -> [u32; 3]) {
    let (w, h) = (src.width as usize, src.height as usize);
    let (ow, oh) = (w * kx as usize, h * ky as usize);
    dst.width = ow as u32;
    dst.height = oh as u32;
    dst.data.resize(ow * oh * 4, 0);
    let identity = (0..ky).all(|r| mul(r, 0) == [256, 256, 256]);
    for y in 0..h {
        let srow = &src.data[y * w * 4..(y + 1) * w * 4];
        // Build the first output line of this source row (horizontal scale).
        let base = y * ky as usize * ow * 4;
        {
            let line = &mut dst.data[base..base + ow * 4];
            for x in 0..w {
                let px = &srow[x * 4..x * 4 + 4];
                for k in 0..kx as usize {
                    let o = (x * kx as usize + k) * 4;
                    line[o..o + 4].copy_from_slice(px);
                }
            }
        }
        // Replicate (and modulate) for the remaining sub-rows.
        for r in (0..ky).rev() {
            let m = mul(r, 0);
            let off = base + r as usize * ow * 4;
            if r > 0 {
                dst.data.copy_within(base..base + ow * 4, off);
            }
            if !identity && m != [256, 256, 256] {
                for px in dst.data[off..off + ow * 4].as_chunks_mut::<4>().0 {
                    px[0] = ((px[0] as u32 * m[0]) >> 8).min(255) as u8;
                    px[1] = ((px[1] as u32 * m[1]) >> 8).min(255) as u8;
                    px[2] = ((px[2] as u32 * m[2]) >> 8).min(255) as u8;
                }
            }
        }
    }
}

/// Approximation of crt-easymode: Gaussian beam whose width grows with
/// brightness, an aperture-grille RGB mask and a brightness boost.
fn crt_easymode(src: &VideoFrame, p: &FilterParams, dst: &mut VideoFrame) {
    let (kx, ky) = factors(src, p, 2, 3, 8);
    let (w, h) = (src.width as usize, src.height as usize);
    let (ow, oh) = (w * kx as usize, h * ky as usize);
    dst.width = ow as u32;
    dst.height = oh as u32;
    dst.data.resize(ow * oh * 4, 0);

    // Beam weights: [sub-row][brightness bucket 0..16] in 8.8 fixed point.
    const BUCKETS: usize = 16;
    let boost = 1.35f32;
    let mut beam = vec![[0u32; BUCKETS]; ky as usize];
    for (r, row) in beam.iter_mut().enumerate() {
        let t = (r as f32 + 0.5) / ky as f32 - 0.5;
        for (b, v) in row.iter_mut().enumerate() {
            let lum = b as f32 / (BUCKETS - 1) as f32;
            let sigma = 0.20 + 0.16 * lum;
            let wgt = (-(t * t) / (2.0 * sigma * sigma)).exp();
            *v = (wgt * boost * 256.0) as u32;
        }
    }
    // Aperture grille: 3-pixel R/G/B triads (strength 25 %).
    let mask: [[u32; 3]; 3] = [[256, 192, 192], [192, 256, 192], [192, 192, 256]];

    for y in 0..h {
        let srow = &src.data[y * w * 4..(y + 1) * w * 4];
        for (r, weights) in beam.iter().enumerate().take(ky as usize) {
            let off = (y * ky as usize + r) * ow * 4;
            let line = &mut dst.data[off..off + ow * 4];
            for x in 0..w {
                let px = &srow[x * 4..x * 4 + 4];
                // Slight horizontal blend with the right neighbour for softness.
                let nx = if x + 1 < w { x + 1 } else { x };
                let npx = &srow[nx * 4..nx * 4 + 4];
                let maxc = px[0].max(px[1]).max(px[2]) as usize;
                let wgt = weights[maxc * (BUCKETS - 1) / 255];
                for k in 0..kx as usize {
                    let ox = x * kx as usize + k;
                    let m = &mask[ox % 3];
                    let blend = (k * 64 / kx as usize) as u32; // 0..64 toward the neighbour
                    let o = ox * 4;
                    for c in 0..3 {
                        let v = (px[c] as u32 * (256 - blend) + npx[c] as u32 * blend) >> 8;
                        let v = (((v * wgt) >> 8) * m[c]) >> 8;
                        line[o + c] = v.min(255) as u8;
                    }
                    line[o + 3] = 255;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(w: u32, h: u32, v: u8) -> VideoFrame {
        let mut f = VideoFrame::new(w, h);
        f.data.iter_mut().for_each(|b| *b = v);
        f
    }

    #[test]
    fn sharp_scales_to_target() {
        let src = frame(256, 224, 200);
        let mut dst = VideoFrame::default();
        let p = FilterParams { mode: ShaderMode::Sharp, target_w: 1024, target_h: 896, ..Default::default() };
        apply_filter(&src, &p, &mut dst);
        assert_eq!((dst.width, dst.height), (1024, 896));
        assert!(dst.data.iter().step_by(4).all(|&b| b == 200));
    }

    #[test]
    fn crt_and_scanlines_do_not_panic() {
        let src = frame(320, 240, 255);
        let mut dst = VideoFrame::default();
        for mode in [ShaderMode::CrtEasymode, ShaderMode::Scanlines, ShaderMode::Smooth] {
            let p = FilterParams { mode, target_w: 1280, target_h: 960, ..Default::default() };
            apply_filter(&src, &p, &mut dst);
            assert!(dst.width >= 320 && dst.height >= 240);
        }
    }

    #[test]
    fn respects_pixel_cap() {
        let src = frame(640, 480, 1);
        let mut dst = VideoFrame::default();
        let p = FilterParams { mode: ShaderMode::Sharp, target_w: 6400, target_h: 4800, max_pixels: 2_000_000 };
        apply_filter(&src, &p, &mut dst);
        assert!(dst.width as u64 * dst.height as u64 <= 2_000_000);
    }
}
