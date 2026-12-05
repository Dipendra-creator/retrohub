//! Colours and small styling helpers (dark theme).

use gpui_kit::*;

pub const BG: u32 = 0x11131a;
pub const PANEL: u32 = 0x181b24;
pub const PANEL_2: u32 = 0x1f2330;
pub const CARD: u32 = 0x232838;
pub const CARD_HOVER: u32 = 0x2c3246;
pub const BORDER: u32 = 0x2f3547;
pub const TEXT: u32 = 0xe8eaf2;
pub const TEXT_DIM: u32 = 0x9aa1b5;
pub const TEXT_FAINT: u32 = 0x6b7286;
pub const ACCENT: u32 = 0x7c6cf2;
pub const ACCENT_HOVER: u32 = 0x8f81ff;
pub const GOOD: u32 = 0x4cc38a;
pub const WARN: u32 = 0xf0b44c;
pub const BAD: u32 = 0xef5f6b;

pub fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub fn ca(hex: u32, alpha: f32) -> Hsla {
    let mut h: Hsla = rgb(hex).into();
    h.a = alpha;
    h
}

/// Mix a colour towards black (amount 0..1).
pub fn darken(hex: u32, amount: f32) -> u32 {
    let f = 1.0 - amount.clamp(0.0, 1.0);
    let r = (((hex >> 16) & 0xff) as f32 * f) as u32;
    let g = (((hex >> 8) & 0xff) as f32 * f) as u32;
    let b = ((hex & 0xff) as f32 * f) as u32;
    (r << 16) | (g << 8) | b
}
