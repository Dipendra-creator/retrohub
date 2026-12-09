//! libretro frontend core for RetroHub.
//!
//! * [`core`]     – loading `*_libretro.dylib` / `.dll` and its C API
//! * [`callbacks`]– environment / video / audio / input callbacks
//! * [`gl`]       – OpenGL (CGL) context for hardware-rendered cores
//! * [`options`]  – core options (v0, v1, v2)
//! * [`session`]  – the emulator thread
//! * [`manager`]  – installed-core discovery
//! * [`builtin`]  – Brambleland, the game built into RetroHub, as a core
//! * [`lab`]      – a core run frame by frame, for research tools

pub mod builtin;
pub mod callbacks;
pub mod core;
pub mod ffi;
pub mod gl;
pub mod guard;
pub mod keyboard;
pub mod lab;
pub mod manager;
pub mod options;
pub mod session;

pub use manager::{CoreManager, InstalledCore};
pub use options::OptionDef;
pub use session::{Command, Event, GameSource, Session, SessionConfig, SessionInfo, SessionStats};

use retro_common::system::SystemId;

/// Game speeds offered by the speed control (1.0 = normal).
pub const SPEEDS: &[f32] = &[0.25, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 2.0, 3.0];

/// The speed `steps` presets away from `current` (clamped to the list).
pub fn step_speed(current: f32, steps: i32) -> f32 {
    // The nearest preset, so a speed from an older list still steps sensibly.
    let at = (0..SPEEDS.len())
        .min_by(|&a, &b| (SPEEDS[a] - current).abs().total_cmp(&(SPEEDS[b] - current).abs()))
        .unwrap_or(0);
    SPEEDS[(at as i32 + steps).clamp(0, SPEEDS.len() as i32 - 1) as usize]
}

/// `1×`, `0.75×`, `1.5×`.
pub fn speed_label(speed: f32) -> String {
    let text = format!("{speed:.2}");
    format!("{}×", text.trim_end_matches('0').trim_end_matches('.'))
}

/// Cores whose emulated time does not follow `retro_run`: Play! runs the PS2
/// on threads of its own and emulates one or more vblanks per call, depending
/// on how often the game redraws. Their speed is set by the audio clock.
pub fn paces_by_audio(core_id: &str) -> bool {
    matches!(core_id, "play")
}

/// Consoles whose cores read analog sticks (stick → D-pad emulation is off).
pub fn system_has_analog(system: SystemId) -> bool {
    matches!(
        system,
        SystemId::N64
            | SystemId::Psx
            | SystemId::Ps2
            | SystemId::Psp
            | SystemId::Dreamcast
            | SystemId::GameCube
            | SystemId::Saturn
    )
}

/// Core option defaults RetroHub applies (user overrides win).
pub fn recommended_options(core_id: &str, upscale: u32) -> Vec<(&'static str, String)> {
    let up = upscale.clamp(1, 8);
    match core_id {
        "mednafen_psx_hw" => vec![
            ("beetle_psx_hw_renderer", "hardware".into()),
            ("beetle_psx_hw_internal_resolution", if up == 1 { "1x(native)".into() } else { format!("{up}x") }),
        ],
        "swanstation" => vec![("swanstation_GPU_ResolutionScale", up.to_string())],
        // N64 on macOS: GLideN64 renders only black on Apple's OpenGL 4.1
        // driver (its draws fail with GL_INVALID_OPERATION), the HLE GL plugins
        // miss many homebrew/RDP effects, and ParaLLEl-RDP needs Vulkan. The
        // accurate software renderer (angrylion) runs many times faster than
        // real time on Apple Silicon, so both N64 cores default to it there.
        // Windows OpenGL drivers run GLideN64 fine, with upscaling.
        "mupen64plus_next" if cfg!(target_os = "macos") => {
            vec![("mupen64plus-rdp-plugin", "angrylion".into()), ("mupen64plus-rsp-plugin", "hle".into())]
        }
        "mupen64plus_next" => vec![
            ("mupen64plus-rdp-plugin", "gliden64".into()),
            ("mupen64plus-rsp-plugin", "hle".into()),
            ("mupen64plus-EnableNativeResFactor", up.to_string()),
        ],
        "parallel_n64" => vec![("parallel-n64-gfxplugin", "angrylion".into())],
        "flycast" => vec![("reicast_internal_resolution", format!("{}x{}", 640 * up, 480 * up))],
        "ppsspp" => vec![("ppsspp_internal_resolution", format!("{}x{}", 480 * up, 272 * up))],
        "pcsx_rearmed" => vec![("pcsx_rearmed_drc", "enabled".into())],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_steps_and_labels() {
        assert_eq!(step_speed(1.0, -1), 0.9);
        assert_eq!(step_speed(1.0, 1), 1.1);
        assert_eq!(step_speed(0.25, -1), 0.25);
        assert_eq!(step_speed(3.0, 5), 3.0);
        // A speed between presets steps from the nearest one.
        assert_eq!(step_speed(0.82, 1), 0.9);
        assert_eq!(speed_label(1.0), "1×");
        assert_eq!(speed_label(0.25), "0.25×");
        assert_eq!(speed_label(1.5), "1.5×");
        assert!(paces_by_audio("play") && !paces_by_audio("pcsx2"));
    }
}
