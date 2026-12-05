//! GPUI key names → libretro `RETROK_*` codes (for DOS / computer cores).

pub fn retrok(key: &str) -> Option<u32> {
    let k = key.to_ascii_lowercase();
    if k.len() == 1 {
        let c = k.as_bytes()[0];
        return match c {
            b'a'..=b'z' | b'0'..=b'9' => Some(c as u32),
            b'-' | b'=' | b'[' | b']' | b'\\' | b';' | b'\'' | b',' | b'.' | b'/' | b'`' | b' ' => Some(c as u32),
            _ => None,
        };
    }
    if let Some(n) = k.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
        if (1..=15).contains(&n) {
            return Some(281 + n);
        }
    }
    Some(match k.as_str() {
        "backspace" => 8,
        "tab" => 9,
        "enter" | "return" => 13,
        "escape" => 27,
        "space" => 32,
        "delete" => 127,
        "up" => 273,
        "down" => 274,
        "right" => 275,
        "left" => 276,
        "insert" => 277,
        "home" => 278,
        "end" => 279,
        "pageup" => 280,
        "pagedown" => 281,
        "capslock" => 301,
        "rshift" => 303,
        "shift" => 304,
        "rcontrol" | "rctrl" => 305,
        "control" | "ctrl" => 306,
        "ralt" => 307,
        "alt" => 308,
        "cmd" | "super" => 310,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapping() {
        assert_eq!(retrok("a"), Some(97));
        assert_eq!(retrok("F1"), Some(282));
        assert_eq!(retrok("enter"), Some(13));
        assert_eq!(retrok("left"), Some(276));
        assert_eq!(retrok("nonsense"), None);
    }
}
