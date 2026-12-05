//! Core options (`SET_VARIABLES`, `SET_CORE_OPTIONS`, `SET_CORE_OPTIONS_V2`).

use crate::ffi::*;
use std::collections::HashMap;
use std::ffi::{c_char, CStr, CString};

#[derive(Debug, Clone)]
pub struct OptionDef {
    pub key: String,
    pub desc: String,
    pub info: String,
    /// (value, label)
    pub values: Vec<(String, String)>,
    pub default: String,
    pub category: Option<String>,
    pub visible: bool,
}

#[derive(Debug, Default)]
pub struct Options {
    pub defs: Vec<OptionDef>,
    /// Current values. CStrings stay alive until replaced, as libretro expects
    /// pointers returned by `GET_VARIABLE` to remain valid.
    values: HashMap<String, CString>,
    /// Old CStrings kept alive for the session (cores may hold pointers).
    graveyard: Vec<CString>,
    /// User / RetroHub overrides applied on top of core defaults.
    overrides: HashMap<String, String>,
    pub dirty: bool,
}

unsafe fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}

impl Options {
    pub fn with_overrides(overrides: HashMap<String, String>) -> Self {
        Self { overrides, ..Default::default() }
    }

    pub fn get_ptr(&self, key: &str) -> Option<*const c_char> {
        self.values.get(key).map(|c| c.as_ptr())
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.values.get(key).map(|c| c.to_string_lossy().into_owned())
    }

    /// Set a value (from the UI or `SET_VARIABLE`). Marks options dirty.
    pub fn set(&mut self, key: &str, value: &str) {
        let Ok(c) = CString::new(value) else { return };
        if let Some(old) = self.values.insert(key.to_string(), c) {
            self.graveyard.push(old);
        }
        self.overrides.insert(key.to_string(), value.to_string());
        self.dirty = true;
    }

    pub fn set_visible(&mut self, key: &str, visible: bool) {
        if let Some(d) = self.defs.iter_mut().find(|d| d.key == key) {
            d.visible = visible;
        }
    }

    fn install(&mut self, defs: Vec<OptionDef>) {
        for d in &defs {
            let chosen = self
                .overrides
                .get(&d.key)
                .filter(|v| d.values.is_empty() || d.values.iter().any(|(val, _)| val == *v))
                .cloned()
                .or_else(|| self.values.get(&d.key).map(|c| c.to_string_lossy().into_owned()))
                .unwrap_or_else(|| d.default.clone());
            if let Ok(c) = CString::new(chosen) {
                if let Some(old) = self.values.insert(d.key.clone(), c) {
                    self.graveyard.push(old);
                }
            }
        }
        self.defs = defs;
        self.dirty = true;
    }

    /// `RETRO_ENVIRONMENT_SET_VARIABLES`: "Description; a|b|c" (first is default).
    ///
    /// # Safety
    /// `vars` must point to a `key == NULL` terminated array.
    pub unsafe fn set_variables(&mut self, mut vars: *const retro_variable) {
        let mut defs = Vec::new();
        while !vars.is_null() && !(*vars).key.is_null() {
            let key = cstr((*vars).key);
            let spec = cstr((*vars).value);
            let (desc, list) = spec.split_once(';').unwrap_or((spec.as_str(), ""));
            let values: Vec<(String, String)> =
                list.trim().split('|').filter(|s| !s.is_empty()).map(|s| (s.to_string(), s.to_string())).collect();
            let default = values.first().map(|v| v.0.clone()).unwrap_or_default();
            defs.push(OptionDef {
                key,
                desc: desc.trim().to_string(),
                info: String::new(),
                values,
                default,
                category: None,
                visible: true,
            });
            vars = vars.add(1);
        }
        self.install(defs);
    }

    unsafe fn read_values(
        values: &[retro_core_option_value; RETRO_NUM_CORE_OPTION_VALUES_MAX],
    ) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for v in values.iter() {
            if v.value.is_null() {
                break;
            }
            let val = cstr(v.value);
            let label = if v.label.is_null() { val.clone() } else { cstr(v.label) };
            out.push((val, label));
        }
        out
    }

    /// `RETRO_ENVIRONMENT_SET_CORE_OPTIONS` (v1).
    ///
    /// # Safety
    /// `defs` must point to a `key == NULL` terminated array.
    pub unsafe fn set_v1(&mut self, mut defs: *const retro_core_option_definition) {
        let mut out = Vec::new();
        while !defs.is_null() && !(*defs).key.is_null() {
            let d = &*defs;
            let values = Self::read_values(&d.values);
            let default = if d.default_value.is_null() {
                values.first().map(|v| v.0.clone()).unwrap_or_default()
            } else {
                cstr(d.default_value)
            };
            out.push(OptionDef {
                key: cstr(d.key),
                desc: cstr(d.desc),
                info: cstr(d.info),
                values,
                default,
                category: None,
                visible: true,
            });
            defs = defs.add(1);
        }
        self.install(out);
    }

    /// `RETRO_ENVIRONMENT_SET_CORE_OPTIONS_V2`.
    ///
    /// # Safety
    /// `opts` must be a valid `retro_core_options_v2` (or null).
    pub unsafe fn set_v2(&mut self, opts: *const retro_core_options_v2) {
        if opts.is_null() {
            return;
        }
        let mut defs = (*opts).definitions;
        let mut out = Vec::new();
        while !defs.is_null() && !(*defs).key.is_null() {
            let d = &*defs;
            let values = Self::read_values(&d.values);
            let default = if d.default_value.is_null() {
                values.first().map(|v| v.0.clone()).unwrap_or_default()
            } else {
                cstr(d.default_value)
            };
            out.push(OptionDef {
                key: cstr(d.key),
                desc: cstr(d.desc),
                info: cstr(d.info),
                values,
                default,
                category: (!d.category_key.is_null()).then(|| cstr(d.category_key)),
                visible: true,
            });
            defs = defs.add(1);
        }
        self.install(out);
    }

    pub fn snapshot(&self) -> Vec<(OptionDef, String)> {
        self.defs.iter().map(|d| (d.clone(), self.get(&d.key).unwrap_or_else(|| d.default.clone()))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v0_variables_with_override() {
        let k1 = CString::new("core_speed").unwrap();
        let v1 = CString::new("Speed; normal|fast|slow").unwrap();
        let vars = [
            retro_variable { key: k1.as_ptr(), value: v1.as_ptr() },
            retro_variable { key: std::ptr::null(), value: std::ptr::null() },
        ];
        let mut o = Options::with_overrides([("core_speed".to_string(), "fast".to_string())].into());
        unsafe { o.set_variables(vars.as_ptr()) };
        assert_eq!(o.get("core_speed").as_deref(), Some("fast"));
        assert_eq!(o.defs[0].default, "normal");
        assert_eq!(o.defs[0].desc, "Speed");
        // Invalid overrides fall back to the default.
        let mut o2 = Options::with_overrides([("core_speed".to_string(), "bogus".to_string())].into());
        unsafe { o2.set_variables(vars.as_ptr()) };
        assert_eq!(o2.get("core_speed").as_deref(), Some("normal"));
    }
}
