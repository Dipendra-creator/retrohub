//! Themes: colour tokens, presets and styling helpers.
//!
//! Every colour in the UI goes through [`c`] / [`ca`]. The named constants
//! below are *tokens* (values above `0xFFFFFF`) that resolve against the active
//! palette when drawn, so switching themes or editing a colour takes effect
//! immediately everywhere. Plain `0xRRGGBB` values are literal colours.

use gpui_kit::*;
use retro_common::config::{AppearanceConfig, CornerStyle};
use std::sync::RwLock;

const T: u32 = 0x0100_0000;

/// Window background (behind the panels).
pub const BG: u32 = T;
/// Side rail and details panel.
pub const RAIL: u32 = T + 1;
/// The main content panel.
pub const SURFACE: u32 = T + 2;
/// Dialogs, inputs, raised blocks.
pub const PANEL: u32 = T + 3;
pub const PANEL_2: u32 = T + 4;
pub const CARD: u32 = T + 5;
pub const CARD_HOVER: u32 = T + 6;
pub const BORDER: u32 = T + 7;
pub const TEXT: u32 = T + 8;
pub const TEXT_DIM: u32 = T + 9;
pub const TEXT_FAINT: u32 = T + 10;
pub const ACCENT: u32 = T + 11;
pub const ACCENT_HOVER: u32 = T + 12;
/// Secondary highlight (active filter pills).
pub const ACCENT_2: u32 = T + 13;
/// Call to action ("Open Game").
pub const HOT: u32 = T + 14;
/// Text drawn on ACCENT / HOT.
pub const ON_ACCENT: u32 = T + 15;
pub const GOOD: u32 = T + 16;
pub const WARN: u32 = T + 17;
pub const BAD: u32 = T + 18;
/// Background glow.
pub const GLOW: u32 = T + 19;

pub const TOKEN_COUNT: usize = 20;

/// Config names and descriptions of the tokens, in token order.
pub const TOKENS: [(&str, &str); TOKEN_COUNT] = [
    ("bg", "Window background"),
    ("rail", "Side panels"),
    ("surface", "Main panel"),
    ("panel", "Dialogs and inputs"),
    ("panel_2", "Raised controls"),
    ("card", "Cards"),
    ("card_hover", "Cards (hover)"),
    ("border", "Borders"),
    ("text", "Text"),
    ("text_dim", "Secondary text"),
    ("text_faint", "Hints"),
    ("accent", "Accent"),
    ("accent_hover", "Accent (hover)"),
    ("accent_2", "Second accent"),
    ("hot", "Call to action"),
    ("on_accent", "Text on accent"),
    ("good", "Success"),
    ("warn", "Warning"),
    ("bad", "Error"),
    ("glow", "Background glow"),
];

pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub palette: [u32; TOKEN_COUNT],
}

/// Built-in themes. The first is the default.
pub const PRESETS: &[Preset] = &[
    Preset {
        id: "midnight",
        name: "Midnight",
        palette: [
            0x0b1024, 0x141a33, 0x10162d, 0x1a2142, 0x222b50, 0x1b2346, 0x26305c, 0x2b3663, 0xeef1ff, 0x9aa4cc,
            0x67719a, 0x4a7dff, 0x6b95ff, 0x22c3b0, 0xff8a5b, 0xffffff, 0x3ecf8e, 0xf5b54a, 0xf0566a, 0x3a5cff,
        ],
    },
    Preset {
        id: "violet",
        name: "Cyber Violet",
        palette: [
            0x0e0a1c, 0x17112c, 0x130e26, 0x1e1638, 0x271d47, 0x21183f, 0x2d2254, 0x342861, 0xf3eeff, 0xa99cc9,
            0x76699a, 0x8b5cf6, 0xa37bff, 0xec4899, 0xf5a524, 0xffffff, 0x34d399, 0xf5b54a, 0xf43f5e, 0x7c3aed,
        ],
    },
    Preset {
        id: "ember",
        name: "Ember",
        palette: [
            0x120c0a, 0x1c1411, 0x17100d, 0x241915, 0x2e201a, 0x281c17, 0x36261f, 0x3e2c23, 0xfff2ea, 0xc9a99a,
            0x8f7366, 0xff6b35, 0xff8a5c, 0xffc145, 0xff3d5a, 0x1a0d08, 0x4ade80, 0xffc145, 0xff4d5e, 0xff5a1f,
        ],
    },
    Preset {
        id: "forest",
        name: "Forest",
        palette: [
            0x08110d, 0x0f1a15, 0x0c1611, 0x14231b, 0x1a2d23, 0x16271e, 0x1f3629, 0x25402f, 0xecfff4, 0x9cc2ad,
            0x67887a, 0x34d399, 0x5ee3b0, 0xa3e635, 0xfbbf24, 0x052014, 0x4ade80, 0xfbbf24, 0xf87171, 0x10b981,
        ],
    },
    Preset {
        id: "ocean",
        name: "Ocean",
        palette: [
            0x061319, 0x0c1d25, 0x091820, 0x10252f, 0x15303c, 0x122a35, 0x1a3846, 0x204352, 0xe8faff, 0x94bccb,
            0x5f8796, 0x22b8e6, 0x4ccaf0, 0x5eead4, 0xf472b6, 0x03141b, 0x34d399, 0xfbbf24, 0xfb7185, 0x0ea5e9,
        ],
    },
    Preset {
        id: "crt",
        name: "Amber CRT",
        palette: [
            0x0b0904, 0x13100a, 0x100d07, 0x1b160c, 0x231c0f, 0x1d180d, 0x2a2212, 0x3a2e15, 0xffd58f, 0xd09f55,
            0x8f6d38, 0xffb000, 0xffc340, 0x9cff57, 0xff6a00, 0x1a1100, 0x9cff57, 0xffb000, 0xff5a36, 0xffa000,
        ],
    },
    Preset {
        id: "graphite",
        name: "Graphite",
        palette: [
            0x0e0e10, 0x161618, 0x121214, 0x1d1d20, 0x252528, 0x1f1f22, 0x2b2b2f, 0x333338, 0xf4f4f5, 0xa1a1aa,
            0x71717a, 0xf4f4f5, 0xffffff, 0xa1a1aa, 0xfacc15, 0x111113, 0x4ade80, 0xfacc15, 0xf87171, 0x52525b,
        ],
    },
    Preset {
        id: "daylight",
        name: "Daylight",
        palette: [
            0xe4e9f5, 0xffffff, 0xf5f7fc, 0xffffff, 0xeef1f8, 0xffffff, 0xf0f3fa, 0xd8deeb, 0x151a2e, 0x4b5574,
            0x8089a6, 0x3b6ff5, 0x2f5ee0, 0x0fb5a5, 0xff7a45, 0xffffff, 0x16a34a, 0xd97706, 0xdc2626, 0x9fb4ff,
        ],
    },
];

#[derive(Clone, Copy)]
struct Active {
    palette: [u32; TOKEN_COUNT],
    radius: f32,
}

static ACTIVE: RwLock<Active> = RwLock::new(Active { palette: PRESETS[0].palette, radius: 1.0 });

fn active() -> Active {
    *ACTIVE.read().unwrap_or_else(|e| e.into_inner())
}

/// The preset with this id (falls back to the default theme).
pub fn preset(id: &str) -> &'static Preset {
    PRESETS.iter().find(|p| p.id == id).unwrap_or(&PRESETS[0])
}

/// The palette an appearance config produces: preset → accent → per-colour overrides.
pub fn palette_for(a: &AppearanceConfig) -> [u32; TOKEN_COUNT] {
    let mut p = preset(&a.theme).palette;
    if let Some(accent) = a.accent.as_deref().and_then(parse_hex) {
        let idx = |t: u32| (t - T) as usize;
        p[idx(ACCENT)] = accent;
        p[idx(ACCENT_HOVER)] = if luminance(accent) > 0.6 { darken(accent, 0.12) } else { lighten(accent, 0.18) };
        p[idx(ON_ACCENT)] = if luminance(accent) > 0.6 { 0x111111 } else { 0xffffff };
        p[idx(GLOW)] = accent;
    }
    for (i, (name, _)) in TOKENS.iter().enumerate() {
        if let Some(v) = a.colors.get(*name).and_then(|s| parse_hex(s)) {
            p[i] = v;
        }
    }
    p
}

/// Make `a` the active appearance.
pub fn apply(a: &AppearanceConfig) {
    let palette = palette_for(a);
    let radius = match a.corners {
        CornerStyle::Sharp => 0.3,
        CornerStyle::Rounded => 1.0,
        CornerStyle::Round => 1.7,
    };
    *ACTIVE.write().unwrap_or_else(|e| e.into_inner()) = Active { palette, radius };
}

/// The concrete colour of a token (or `hex` itself if it is a literal colour).
pub fn resolve(hex: u32) -> u32 {
    if hex >= T {
        active().palette[((hex - T) as usize).min(TOKEN_COUNT - 1)]
    } else {
        hex
    }
}

pub fn c(hex: u32) -> Hsla {
    rgb(resolve(hex)).into()
}

pub fn ca(hex: u32, alpha: f32) -> Hsla {
    let mut h: Hsla = rgb(resolve(hex)).into();
    h.a = alpha;
    h
}

/// Mix a colour towards black (amount 0..1).
pub fn darken(hex: u32, amount: f32) -> u32 {
    mix(resolve(hex), 0x000000, amount)
}

/// Mix a colour towards white (amount 0..1).
pub fn lighten(hex: u32, amount: f32) -> u32 {
    mix(resolve(hex), 0xffffff, amount)
}

/// Linear mix of two colours (`t` = 0 → `a`, 1 → `b`).
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let (a, b, t) = (resolve(a), resolve(b), t.clamp(0.0, 1.0));
    let ch = |s: u32| {
        let x = ((a >> s) & 0xff) as f32;
        let y = ((b >> s) & 0xff) as f32;
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// Relative luminance, 0 (black) .. 1 (white).
pub fn luminance(hex: u32) -> f32 {
    let hex = resolve(hex);
    let lin = |v: u32| {
        let s = v as f32 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin((hex >> 16) & 0xff) + 0.7152 * lin((hex >> 8) & 0xff) + 0.0722 * lin(hex & 0xff)
}

/// A gradient background between two colours (angle in degrees, CSS style).
pub fn gradient(angle: f32, from: u32, to: u32) -> Background {
    linear_gradient(angle, linear_color_stop(c(from), 0.0), linear_color_stop(c(to), 1.0))
}

/// A soft coloured glow (box shadow with a large blur).
pub fn glow(color: u32, alpha: f32, blur: f32, spread: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: ca(color, alpha),
        offset: point(px(0.), px(0.)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    }]
}

/// Corner radii, scaled by the appearance setting.
pub fn r_sm() -> Pixels {
    px(6.0 * active().radius)
}
pub fn r_md() -> Pixels {
    px(10.0 * active().radius)
}
pub fn r_lg() -> Pixels {
    px(14.0 * active().radius)
}
pub fn r_xl() -> Pixels {
    px(22.0 * active().radius)
}

pub fn parse_hex(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    u32::from_str_radix(s, 16).ok()
}

pub fn hex_string(hex: u32) -> String {
    format!("#{:06x}", resolve(hex))
}

/// HSL (h in degrees, s and l 0..1) → 0xRRGGBB.
pub fn hsl_to_hex(h: f32, s: f32, l: f32) -> u32 {
    let h = h.rem_euclid(360.0) / 360.0;
    let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let hue = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    let to = |v: f32| ((v * 255.0).round() as u32).min(255);
    (to(hue(h + 1.0 / 3.0)) << 16) | (to(hue(h)) << 8) | to(hue(h - 1.0 / 3.0))
}

/// 0xRRGGBB → HSL (h in degrees, s and l 0..1).
pub fn hex_to_hsl(hex: u32) -> (f32, f32, f32) {
    let hex = resolve(hex);
    let r = ((hex >> 16) & 0xff) as f32 / 255.0;
    let g = ((hex >> 8) & 0xff) as f32 / 255.0;
    let b = (hex & 0xff) as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s, l)
}

#[cfg(test)]
mod tests {
    use super::{hex_to_hsl, hsl_to_hex, mix, parse_hex, PRESETS, TOKENS, TOKEN_COUNT};

    #[test]
    fn hsl_round_trip() {
        for hex in [0x4a7dff, 0xff6b35, 0x34d399, 0x808080, 0x000000, 0xffffff] {
            let (h, s, l) = hex_to_hsl(hex);
            let back = hsl_to_hex(h, s, l);
            for shift in [16, 8, 0] {
                let (a, b) = ((hex >> shift) & 0xff, (back >> shift) & 0xff);
                assert!(a.abs_diff(b) <= 1, "{hex:06x} -> {back:06x}");
            }
        }
    }

    #[test]
    fn helpers() {
        assert_eq!(parse_hex("#3B6FF5"), Some(0x3b6ff5));
        assert_eq!(parse_hex("nope"), None);
        assert_eq!(mix(0x000000, 0xffffff, 0.5), 0x808080);
        assert_eq!(TOKENS.len(), TOKEN_COUNT);
        let mut ids: Vec<&str> = PRESETS.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), PRESETS.len(), "preset ids must be unique");
    }
}
