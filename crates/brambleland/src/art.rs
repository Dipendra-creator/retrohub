//! Sprites and palettes, parsed once from `assets/sprites.txt`.

use std::collections::HashMap;
use std::sync::OnceLock;

/// An indexed-color image: 0 is transparent, `n` is palette entry `n - 1`.
#[derive(Debug, Clone)]
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
    /// The palette the sprite was drawn with.
    pub pal: usize,
}

#[derive(Debug, Clone)]
pub struct Palette {
    pub chars: Vec<char>,
    pub colors: Vec<u32>,
}

pub struct Art {
    sprites: HashMap<String, Sprite>,
    palettes: Vec<Palette>,
    pal_names: HashMap<String, usize>,
}

static ART: OnceLock<Art> = OnceLock::new();

pub fn art() -> &'static Art {
    ART.get_or_init(|| match Art::parse(include_str!("../assets/sprites.txt")) {
        Ok(a) => a,
        Err(e) => panic!("sprites.txt: {e}"),
    })
}

impl Art {
    pub fn parse(src: &str) -> Result<Art, String> {
        let mut art = Art { sprites: HashMap::new(), palettes: Vec::new(), pal_names: HashMap::new() };
        let mut lines = src.lines().enumerate().peekable();
        while let Some((n, line)) = lines.next() {
            let line = line.trim_end();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            match parts.next() {
                Some("@pal") => {
                    let name = parts.next().ok_or(format!("line {}: palette without a name", n + 1))?;
                    let mut pal = Palette { chars: Vec::new(), colors: Vec::new() };
                    for p in parts {
                        let (k, v) = p.split_once('=').ok_or(format!("line {}: bad entry {p}", n + 1))?;
                        if k == "from" {
                            let base = art.pal_names.get(v).ok_or(format!("line {}: unknown palette {v}", n + 1))?;
                            pal = art.palettes[*base].clone();
                            continue;
                        }
                        let ch = k.chars().next().filter(|_| k.chars().count() == 1);
                        let ch = ch.ok_or(format!("line {}: palette keys are single characters", n + 1))?;
                        let color = u32::from_str_radix(v, 16).map_err(|_| format!("line {}: bad color {v}", n + 1))?;
                        match pal.chars.iter().position(|c| *c == ch) {
                            Some(i) => pal.colors[i] = color,
                            None => {
                                pal.chars.push(ch);
                                pal.colors.push(color);
                            }
                        }
                    }
                    art.pal_names.insert(name.to_string(), art.palettes.len());
                    art.palettes.push(pal);
                }
                Some("@sprite") => {
                    let name = parts.next().ok_or(format!("line {}: sprite without a name", n + 1))?;
                    let pal_name = parts.next().ok_or(format!("line {}: {name} has no palette", n + 1))?;
                    let size = parts.next().ok_or(format!("line {}: {name} has no size", n + 1))?;
                    let (w, h) = size.split_once('x').ok_or(format!("line {}: bad size {size}", n + 1))?;
                    let w: i32 = w.parse().map_err(|_| format!("line {}: bad width", n + 1))?;
                    let h: i32 = h.parse().map_err(|_| format!("line {}: bad height", n + 1))?;
                    let pal =
                        *art.pal_names.get(pal_name).ok_or(format!("line {}: unknown palette {pal_name}", n + 1))?;
                    let chars = &art.palettes[pal].chars;
                    let mut px = Vec::with_capacity((w * h) as usize);
                    for row in 0..h {
                        let (rn, r) = lines.next().ok_or(format!("{name}: missing row {row}"))?;
                        let r = r.trim_end();
                        if r.chars().count() != w as usize {
                            return Err(format!(
                                "line {}: {name} row {row} is {} wide, expected {w}",
                                rn + 1,
                                r.chars().count()
                            ));
                        }
                        for ch in r.chars() {
                            if ch == '.' {
                                px.push(0);
                            } else {
                                let i = chars
                                    .iter()
                                    .position(|c| *c == ch)
                                    .ok_or(format!("line {}: {name} uses '{ch}', not in {pal_name}", rn + 1))?;
                                px.push(i as u8 + 1);
                            }
                        }
                    }
                    if art.sprites.insert(name.to_string(), Sprite { w, h, px, pal }).is_some() {
                        return Err(format!("line {}: sprite {name} defined twice", n + 1));
                    }
                }
                _ => return Err(format!("line {}: unexpected {line:?}", n + 1)),
            }
        }
        Ok(art)
    }

    pub fn get(&self, name: &str) -> &Sprite {
        match self.sprites.get(name) {
            Some(s) => s,
            None => panic!("no sprite named {name}"),
        }
    }

    /// Palette by name (variants share the character order of their base).
    pub fn pal(&self, name: &str) -> &[u32] {
        match self.pal_names.get(name) {
            Some(i) => &self.palettes[*i].colors,
            None => panic!("no palette named {name}"),
        }
    }

    pub fn default_pal(&self, s: &Sprite) -> &[u32] {
        &self.palettes[s.pal].colors
    }

    /// Palette of `base` with the characters in `over` replaced.
    pub fn recolor(&self, base: &str, over: &[(char, u32)]) -> Vec<u32> {
        let i = self.pal_names[base];
        let p = &self.palettes[i];
        let mut colors = p.colors.clone();
        for (ch, c) in over {
            if let Some(j) = p.chars.iter().position(|x| x == ch) {
                colors[j] = *c;
            }
        }
        colors
    }

    pub fn names(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.sprites.keys().map(|s| s.as_str()).collect();
        v.sort_unstable();
        v
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sprite_sheet_parses() {
        let a = super::art();
        assert!(a.names().len() > 40);
        assert_eq!(a.get("juni_s_stand").w, 16);
        assert_eq!(a.get("juni_b_stand").h, 28);
        // Variant palettes keep the base character order.
        assert_eq!(a.pal("juni").len(), a.pal("juni_ember").len());
    }
}
