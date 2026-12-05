//! Crash containment for calls into cores (see `shim.c`).
//!
//! A segfault inside a core normally kills the whole app. Guarded calls turn
//! it into a [`CoreCrash`] error; the session then abandons the core without
//! calling it again (its globals are corrupt) and keeps the library mapped,
//! because the core's own threads may still be executing its code.

use parking_lot::Mutex;
use std::collections::HashSet;
use std::ffi::{c_int, c_void};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

extern "C" {
    fn retrohub_crash_guard_init_thread();
    fn retrohub_guard_void(f: unsafe extern "C" fn()) -> c_int;
    fn retrohub_guard_bool_ptr(
        f: unsafe extern "C" fn(*const c_void) -> bool,
        arg: *const c_void,
        out: *mut bool,
    ) -> c_int;
    fn retrohub_guard_bool_ptr_size(
        f: unsafe extern "C" fn(*mut c_void, usize) -> bool,
        arg: *mut c_void,
        size: usize,
        out: *mut bool,
    ) -> c_int;
    fn retrohub_guard_size(f: unsafe extern "C" fn() -> usize, out: *mut usize) -> c_int;
}

/// The core raised a fatal signal.
#[derive(Debug, Clone, Copy)]
pub struct CoreCrash(pub i32);

impl CoreCrash {
    /// POSIX signal numbers on every platform (on Windows `shim.c` maps the
    /// structured exception onto them; 100 is a stack overflow).
    pub fn signal_name(&self) -> &'static str {
        if cfg!(windows) {
            return match self.0 {
                11 => "access violation",
                4 => "illegal instruction",
                8 => "integer division by zero",
                100 => "stack overflow",
                _ => "exception",
            };
        }
        match self.0 {
            11 => "SIGSEGV",
            10 => "SIGBUS",
            4 => "SIGILL",
            8 => "SIGFPE",
            _ => "signal",
        }
    }
}

impl std::fmt::Display for CoreCrash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the core crashed ({})", self.signal_name())
    }
}

impl std::error::Error for CoreCrash {}

/// Prepare the calling thread (alternate signal stack + handlers).
pub fn init_thread() {
    // SAFETY: installs process-wide handlers once and a per-thread altstack.
    unsafe { retrohub_crash_guard_init_thread() };
}

fn check(sig: c_int) -> Result<(), CoreCrash> {
    if sig == 0 {
        Ok(())
    } else {
        Err(CoreCrash(sig))
    }
}

/// # Safety
/// `f` must be a valid core entry point taking no arguments.
pub unsafe fn void(f: unsafe extern "C" fn()) -> Result<(), CoreCrash> {
    check(retrohub_guard_void(f))
}

/// # Safety
/// `f` must be a valid core entry point of type `bool (*)(const T*)`.
pub unsafe fn bool_ptr<T>(f: unsafe extern "C" fn(*const T) -> bool, arg: *const T) -> Result<bool, CoreCrash> {
    let mut out = false;
    // SAFETY: same ABI for any pointer type.
    let f: unsafe extern "C" fn(*const c_void) -> bool = std::mem::transmute(f);
    check(retrohub_guard_bool_ptr(f, arg as *const c_void, &mut out))?;
    Ok(out)
}

/// # Safety
/// `f` must be `retro_serialize` / `retro_unserialize` and `buf` valid for `size` bytes.
pub unsafe fn bool_buf(
    f: unsafe extern "C" fn(*mut c_void, usize) -> bool,
    buf: *mut c_void,
    size: usize,
) -> Result<bool, CoreCrash> {
    let mut out = false;
    check(retrohub_guard_bool_ptr_size(f, buf, size, &mut out))?;
    Ok(out)
}

/// # Safety
/// `f` must be a valid core entry point returning `size_t`.
pub unsafe fn size(f: unsafe extern "C" fn() -> usize) -> Result<usize, CoreCrash> {
    let mut out = 0usize;
    check(retrohub_guard_size(f, &mut out))?;
    Ok(out)
}

fn poisoned() -> &'static Mutex<HashSet<PathBuf>> {
    static P: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Remember that a core crashed: its library stays loaded with corrupt state.
pub fn poison(core: &Path) {
    poisoned().lock().insert(core.to_path_buf());
}

pub fn is_poisoned(core: &Path) -> bool {
    poisoned().lock().contains(core)
}
