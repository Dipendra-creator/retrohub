//! Remappable hotkeys written GPUI-style: `"f11"`, `"shift-r"`, `"cmd-alt-s"`.

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Hotkey {
    pub key: String,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub cmd: bool,
}

impl Hotkey {
    pub fn parse(s: &str) -> Option<Hotkey> {
        let s = s.trim().to_ascii_lowercase();
        if s.is_empty() {
            return None;
        }
        let mut hk = Hotkey::default();
        let parts: Vec<&str> = s.split('-').collect();
        // A trailing "-" means the minus key itself ("shift--").
        let (mods, key) = if s.ends_with("--") {
            (&parts[..parts.len().saturating_sub(2)], "-")
        } else {
            (&parts[..parts.len() - 1], parts[parts.len() - 1])
        };
        for m in mods {
            match *m {
                "shift" => hk.shift = true,
                "ctrl" | "control" => hk.ctrl = true,
                "alt" | "option" => hk.alt = true,
                "cmd" | "super" | "command" => hk.cmd = true,
                "" => {}
                _ => return None,
            }
        }
        if key.is_empty() {
            return None;
        }
        hk.key = key.to_string();
        Some(hk)
    }

    /// Does a key press match? `key` is the GPUI key name.
    pub fn matches(&self, key: &str, shift: bool, ctrl: bool, alt: bool, cmd: bool) -> bool {
        self.key.eq_ignore_ascii_case(key)
            && self.shift == shift
            && self.ctrl == ctrl
            && self.alt == alt
            && self.cmd == cmd
    }

    /// Human-readable: `⌃⇧F` on macOS, `Ctrl+Shift+F` elsewhere.
    pub fn label(&self) -> String {
        if !cfg!(target_os = "macos") {
            let mut parts: Vec<String> = Vec::new();
            for (on, name) in [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift"), (self.cmd, "Win")] {
                if on {
                    parts.push(name.into());
                }
            }
            parts.push(self.key.to_uppercase());
            return parts.join("+");
        }
        let mut s = String::new();
        if self.cmd {
            s.push('⌘');
        }
        if self.ctrl {
            s.push('⌃');
        }
        if self.alt {
            s.push('⌥');
        }
        if self.shift {
            s.push('⇧');
        }
        s.push_str(&self.key.to_uppercase());
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_match() {
        let h = Hotkey::parse("shift-r").unwrap();
        assert!(h.matches("r", true, false, false, false));
        assert!(!h.matches("r", false, false, false, false));
        let f = Hotkey::parse("F11").unwrap();
        assert!(f.matches("f11", false, false, false, false));
        assert_eq!(Hotkey::parse("bogus-x"), None);
        assert_eq!(h.label(), if cfg!(target_os = "macos") { "⇧R" } else { "Shift+R" });
    }
}
