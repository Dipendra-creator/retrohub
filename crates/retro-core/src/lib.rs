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
