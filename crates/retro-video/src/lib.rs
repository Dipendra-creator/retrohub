//! Video pipeline: libretro framebuffer → BGRA8 frame ready for the GPU.
//!
//! The emulator thread converts the core's native pixel format into BGRA8 (the
//! layout of GPUI's Metal sprite atlas), applies rotation, then runs the
//! selected filter ("shader") which pre-scales the image so that the final
//! bilinear GPU scale is small:
//!
//! * **Sharp**: nearest-neighbour integer pre-scale ("sharp bilinear").
//! * **Smooth**: no pre-scale, plain bilinear.
//! * **CRT (crt-easymode)**: per-scanline beam profile, RGB aperture mask, glow.
//! * **Scanlines**: darkened gaps between lines.

mod filter;

pub use filter::{apply_filter, FilterMode, FilterParams};

use anyhow::Result;
use std::path::Path;

/// libretro pixel formats (`RETRO_PIXEL_FORMAT_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PixelFormat {
    /// 0RGB1555, native endian. The libretro default.
    #[default]
    Rgb1555,
    /// XRGB8888, native endian.
    Xrgb8888,
    /// RGB565, native endian.
    Rgb565,
}

impl PixelFormat {
    pub fn from_raw(v: u32) -> Option<Self> {
        match v {
            0 => Some(Self::Rgb1555),
            1 => Some(Self::Xrgb8888),
            2 => Some(Self::Rgb565),
            _ => None,
        }
    }
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Xrgb8888 => 4,
            _ => 2,
        }
    }
}

/// A BGRA8 image. `aspect` is the intended display aspect ratio.
#[derive(Clone, Debug, Default)]
pub struct VideoFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
    pub aspect: f32,
    /// Monotonic frame counter (set by the producer).
    pub seq: u64,
    /// Size of the core's image before any pre-scaling filter (0 = same as width/height).
    pub src_w: u32,
    pub src_h: u32,
}

impl VideoFrame {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0; width as usize * height as usize * 4],
            aspect: width as f32 / height.max(1) as f32,
            seq: 0,
            src_w: width,
            src_h: height,
        }
    }

    /// Unscaled core resolution.
    pub fn source_size(&self) -> (u32, u32) {
        if self.src_w == 0 || self.src_h == 0 {
            (self.width, self.height)
        } else {
            (self.src_w, self.src_h)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0 || self.data.is_empty()
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.data.resize(width as usize * height as usize * 4, 0);
    }

    /// Encode as PNG (RGBA).
    pub fn to_png(&self) -> Result<Vec<u8>> {
        let mut rgba = self.data.clone();
        for px in rgba.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
            px[3] = 255;
        }
        let img = image::RgbaImage::from_raw(self.width, self.height, rgba)
            .ok_or_else(|| anyhow::anyhow!("frame buffer has the wrong size"))?;
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png)?;
        Ok(out.into_inner())
    }

    pub fn save_png(&self, path: &Path) -> Result<()> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(path, self.to_png()?)?;
        Ok(())
    }

    /// Box-filtered downscale so the result fits in `max_w` × `max_h`,
    /// honouring the display aspect.
    pub fn thumbnail(&self, max_w: u32, max_h: u32) -> VideoFrame {
        if self.is_empty() {
            return VideoFrame::default();
        }
        let aspect = if self.aspect > 0.0 { self.aspect } else { self.width as f32 / self.height as f32 };
        let (mut tw, mut th) = (max_w as f32, max_w as f32 / aspect);
        if th > max_h as f32 {
            th = max_h as f32;
            tw = th * aspect;
        }
        let (tw, th) = (tw.max(1.0) as u32, th.max(1.0) as u32);
        let mut out = VideoFrame::new(tw, th);
        out.aspect = aspect;
        let sx = self.width as f32 / tw as f32;
        let sy = self.height as f32 / th as f32;
        for y in 0..th {
            let y0 = (y as f32 * sy) as u32;
            let y1 = (((y + 1) as f32 * sy) as u32).clamp(y0 + 1, self.height);
            for x in 0..tw {
                let x0 = (x as f32 * sx) as u32;
                let x1 = (((x + 1) as f32 * sx) as u32).clamp(x0 + 1, self.width);
                let mut acc = [0u32; 4];
                let mut n = 0u32;
                for yy in y0..y1 {
                    for xx in x0..x1 {
                        let i = ((yy * self.width + xx) * 4) as usize;
                        for (a, &v) in acc.iter_mut().zip(&self.data[i..i + 4]) {
                            *a += v as u32;
                        }
                        n += 1;
                    }
                }
                let o = ((y * tw + x) * 4) as usize;
                for (d, a) in out.data[o..o + 4].iter_mut().zip(acc) {
                    *d = (a / n.max(1)) as u8;
                }
            }
        }
        out
    }
}

/// Convert a libretro software framebuffer into BGRA8.
///
/// # Safety-relevant contract
/// `src` must contain at least `pitch * (height - 1) + width * bpp` bytes;
/// shorter buffers are handled by converting only the complete rows.
pub fn convert_frame(src: &[u8], width: u32, height: u32, pitch: usize, fmt: PixelFormat, dst: &mut VideoFrame) {
    dst.resize(width, height);
    let w = width as usize;
    let bpp = fmt.bytes_per_pixel();
    for y in 0..height as usize {
        let start = y * pitch;
        let end = start + w * bpp;
        if end > src.len() {
            break;
        }
        let row = &src[start..end];
        let out = &mut dst.data[y * w * 4..(y + 1) * w * 4];
        match fmt {
            PixelFormat::Xrgb8888 => {
                // Little-endian XRGB8888 is B,G,R,X in memory: already BGRA.
                out.copy_from_slice(row);
                for px in out.as_chunks_mut::<4>().0 {
                    px[3] = 255;
                }
            }
            PixelFormat::Rgb565 => {
                for (o, p) in out.as_chunks_mut::<4>().0.iter_mut().zip(row.as_chunks::<2>().0) {
                    let v = u16::from_le_bytes([p[0], p[1]]);
                    let r = ((v >> 11) & 0x1f) as u8;
                    let g = ((v >> 5) & 0x3f) as u8;
                    let b = (v & 0x1f) as u8;
                    o[0] = (b << 3) | (b >> 2);
                    o[1] = (g << 2) | (g >> 4);
                    o[2] = (r << 3) | (r >> 2);
                    o[3] = 255;
                }
            }
            PixelFormat::Rgb1555 => {
                for (o, p) in out.as_chunks_mut::<4>().0.iter_mut().zip(row.as_chunks::<2>().0) {
                    let v = u16::from_le_bytes([p[0], p[1]]);
                    let r = ((v >> 10) & 0x1f) as u8;
                    let g = ((v >> 5) & 0x1f) as u8;
                    let b = (v & 0x1f) as u8;
                    o[0] = (b << 3) | (b >> 2);
                    o[1] = (g << 3) | (g >> 2);
                    o[2] = (r << 3) | (r >> 2);
                    o[3] = 255;
                }
            }
        }
    }
}

/// Convert an OpenGL `glReadPixels` RGBA buffer (bottom-up rows when
/// `flip` is true) into a top-down BGRA frame.
pub fn convert_gl_rgba(src: &[u8], width: u32, height: u32, flip: bool, dst: &mut VideoFrame) {
    dst.resize(width, height);
    let row = width as usize * 4;
    for y in 0..height as usize {
        let sy = if flip { height as usize - 1 - y } else { y };
        let s = &src[sy * row..(sy + 1) * row];
        let d = &mut dst.data[y * row..(y + 1) * row];
        for (o, p) in d.as_chunks_mut::<4>().0.iter_mut().zip(s.as_chunks::<4>().0) {
            o[0] = p[2];
            o[1] = p[1];
            o[2] = p[0];
            o[3] = 255;
        }
    }
}

/// Rotate counter-clockwise by `quarter_turns` × 90° (libretro `SET_ROTATION`).
pub fn rotate(src: &VideoFrame, quarter_turns: u32, dst: &mut VideoFrame) {
    let (w, h) = (src.width as usize, src.height as usize);
    match quarter_turns % 4 {
        0 => {
            dst.clone_from(src);
        }
        2 => {
            dst.resize(src.width, src.height);
            for y in 0..h {
                for x in 0..w {
                    let s = (y * w + x) * 4;
                    let d = ((h - 1 - y) * w + (w - 1 - x)) * 4;
                    dst.data[d..d + 4].copy_from_slice(&src.data[s..s + 4]);
                }
            }
            dst.aspect = src.aspect;
        }
        q => {
            dst.resize(src.height, src.width);
            for y in 0..h {
                for x in 0..w {
                    let s = (y * w + x) * 4;
                    // 90° CCW: (x, y) -> (y, w-1-x); 270°: (x, y) -> (h-1-y, x)
                    let (nx, ny) = if q == 1 { (y, w - 1 - x) } else { (h - 1 - y, x) };
                    let d = (ny * h + nx) * 4;
                    dst.data[d..d + 4].copy_from_slice(&src.data[s..s + 4]);
                }
            }
            dst.aspect = if src.aspect > 0.0 { 1.0 / src.aspect } else { 0.0 };
        }
    }
    dst.seq = src.seq;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb565_white_and_red() {
        let src = [0xFF, 0xFF, 0x00, 0xF8];
        let mut f = VideoFrame::default();
        convert_frame(&src, 2, 1, 4, PixelFormat::Rgb565, &mut f);
        assert_eq!(&f.data[..4], &[255, 255, 255, 255]);
        assert_eq!(&f.data[4..8], &[0, 0, 255, 255]);
    }

    #[test]
    fn xrgb_alpha_forced() {
        let src = [1, 2, 3, 0];
        let mut f = VideoFrame::default();
        convert_frame(&src, 1, 1, 4, PixelFormat::Xrgb8888, &mut f);
        assert_eq!(f.data, vec![1, 2, 3, 255]);
    }

    #[test]
    fn short_buffer_does_not_panic() {
        let src = [0u8; 10];
        let mut f = VideoFrame::default();
        convert_frame(&src, 4, 4, 8, PixelFormat::Rgb565, &mut f);
        assert_eq!(f.width, 4);
    }

    #[test]
    fn rotate_90() {
        let mut f = VideoFrame::new(2, 1);
        f.data = vec![1, 1, 1, 255, 2, 2, 2, 255];
        let mut out = VideoFrame::default();
        rotate(&f, 1, &mut out);
        assert_eq!((out.width, out.height), (1, 2));
        assert_eq!(out.data[0], 2);
    }

    #[test]
    fn thumbnail_fits() {
        let f = VideoFrame::new(256, 224);
        let t = f.thumbnail(160, 120);
        assert!(t.width <= 160 && t.height <= 120);
    }
}
