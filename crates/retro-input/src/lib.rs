//! Input for RetroHub: gamepads (gilrs), keyboard state and RetroPad mapping.
//!
//! A background thread owns `gilrs` and keeps a table of connected pads
//! (hot-plug aware). On macOS a second driver (`xinput`) adds Xbox 360-protocol
//! USB pads, which macOS itself does not support. Pads are assigned to player
//! ports in connection order.
//! The UI feeds keyboard state in; the emulator thread asks for a
//! [`PortState`] snapshot once per frame (`retro_input_poll`).

mod hotkey;
#[cfg(target_os = "macos")]
mod xinput;

pub use hotkey::Hotkey;

use crossbeam_channel::{Receiver, Sender};
use parking_lot::{Mutex, RwLock};
use retro_common::config::{ButtonMap, InputConfig, RetroButton};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub const MAX_PORTS: usize = 4;
const MAX_PADS: usize = 8;

/// Axis slots kept per pad.
#[derive(Clone, Copy, Debug)]
#[repr(usize)]
enum AxisSlot {
    LX = 0,
    LY = 1,
    RX = 2,
    RY = 3,
    LT = 4,
    RT = 5,
}

#[derive(Clone, Debug, Default)]
struct PadState {
    connected: bool,
    /// gilrs gamepad id, or an id handed out by the XInput driver.
    id: usize,
    name: String,
    pressed: HashSet<String>,
    /// Buttons pressed since the last snapshot (so a tap shorter than a
    /// frame is still seen by the core once).
    tapped: HashSet<String>,
    axes: [f32; 6],
}

/// RetroPad state for one player port.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PortState {
    /// Bit n = `RETRO_DEVICE_ID_JOYPAD_n`.
    pub buttons: u16,
    /// Left X, left Y, right X, right Y (libretro convention: +Y is down).
    pub analog: [i16; 4],
    /// Analog L2 / R2 (0 ..= 0x7fff).
    pub triggers: [i16; 2],
}

impl PortState {
    pub fn pressed(&self, b: RetroButton) -> bool {
        self.buttons & (1 << b.id()) != 0
    }
}

/// Events forwarded to the UI (hot-plug toasts, mapping capture, menu button).
#[derive(Clone, Debug)]
pub enum PadEvent {
    Connected {
        port: Option<usize>,
        name: String,
    },
    Disconnected {
        name: String,
    },
    ButtonPressed {
        port: Option<usize>,
        button: String,
    },
    ButtonReleased {
        port: Option<usize>,
        button: String,
    },
    /// A stick or trigger moved past 0.6 (used by the mapping UI).
    AxisMoved {
        port: Option<usize>,
        axis: String,
        value: f32,
    },
}

#[derive(Debug, Clone)]
pub struct PadInfo {
    pub port: usize,
    pub name: String,
}

/// What a pad is doing right now, for the controller test on the Controls screen.
#[derive(Debug, Clone, Default)]
pub struct PadLive {
    /// gilrs button names held now.
    pub pressed: HashSet<String>,
    /// Left X, left Y, right X, right Y (-1 ..= 1, +Y up), then LT, RT (0 ..= 1).
    pub axes: [f32; 6],
}

struct Shared {
    pads: RwLock<Vec<PadState>>,
    /// Pad id → port, in connection order.
    ports: RwLock<Vec<Option<usize>>>,
    keys: Mutex<HashSet<String>>,
    /// Keys pressed since the last snapshot (latched for one poll).
    taps: Mutex<HashSet<String>>,
    config: RwLock<InputConfig>,
    /// Library id of the running game, so its own mapping profile applies.
    game: RwLock<Option<String>>,
    running: AtomicBool,
}

/// Cheap to clone; all clones share the same state.
#[derive(Clone)]
pub struct InputManager {
    shared: Arc<Shared>,
    events: Receiver<PadEvent>,
}

impl InputManager {
    /// Start the gamepad thread. Works without gamepad support (keyboard only).
    pub fn new(config: InputConfig) -> Self {
        let shared = Arc::new(Shared {
            pads: RwLock::new(vec![PadState::default(); MAX_PADS]),
            ports: RwLock::new(vec![None; MAX_PORTS]),
            keys: Mutex::new(HashSet::new()),
            taps: Mutex::new(HashSet::new()),
            config: RwLock::new(config),
            game: RwLock::new(None),
            running: AtomicBool::new(true),
        });
        let (tx, rx) = crossbeam_channel::bounded(256);
        #[cfg(target_os = "macos")]
        xinput::spawn(shared.clone(), tx.clone());
        let thread_shared = shared.clone();
        let spawned = std::thread::Builder::new()
            .name("retrohub-gamepad".into())
            .spawn(move || gamepad_thread(thread_shared, tx));
        if let Err(e) = spawned {
            log::warn!("could not start gamepad thread: {e}");
        }
        Self { shared, events: rx }
    }

    /// Events for the UI. Drain regularly; old events are dropped when full.
    pub fn events(&self) -> &Receiver<PadEvent> {
        &self.events
    }

    pub fn set_config(&self, config: InputConfig) {
        *self.shared.config.write() = config;
    }

    pub fn config(&self) -> InputConfig {
        self.shared.config.read().clone()
    }

    /// The library id of the game being played (`None` when none is), so
    /// [`InputManager::snapshot`] uses that game's own mapping if it has one.
    pub fn set_game(&self, game_id: Option<String>) {
        *self.shared.game.write() = game_id;
    }

    /// Keyboard key state from the UI (GPUI key names: `"z"`, `"enter"`, `"up"`).
    pub fn set_key(&self, key: &str, pressed: bool) {
        let mut keys = self.shared.keys.lock();
        if pressed {
            keys.insert(key.to_ascii_lowercase());
            self.shared.taps.lock().insert(key.to_ascii_lowercase());
        } else {
            keys.remove(&key.to_ascii_lowercase());
        }
    }

    pub fn release_all_keys(&self) {
        self.shared.keys.lock().clear();
        self.shared.taps.lock().clear();
    }

    /// Currently held keyboard keys.
    pub fn keys(&self) -> HashSet<String> {
        self.shared.keys.lock().clone()
    }

    pub fn connected_pads(&self) -> Vec<PadInfo> {
        let pads = self.shared.pads.read();
        let ports = self.shared.ports.read();
        ports
            .iter()
            .enumerate()
            .filter_map(|(port, slot)| {
                let id = (*slot)?;
                let pad = pads.iter().find(|p| p.connected && p.id == id)?;
                Some(PadInfo { port, name: pad.name.clone() })
            })
            .collect()
    }

    /// Buttons held and axis positions of the pad on a player port.
    pub fn live(&self, port: usize) -> Option<PadLive> {
        let id = (*self.shared.ports.read().get(port)?)?;
        let pads = self.shared.pads.read();
        let pad = pads.iter().find(|p| p.connected && p.id == id)?;
        Some(PadLive { pressed: pad.pressed.clone(), axes: pad.axes })
    }

    /// Build per-port RetroPad state for a core.
    ///
    /// The mapping profile is the running game's own (see
    /// [`InputManager::set_game`]), else the core's (`core_id`), else the
    /// system's (`system_slug`), else `"default"`.
    /// `analog_core` disables stick-to-D-pad for cores that read analog.
    pub fn snapshot(&self, core_id: &str, system_slug: &str, analog_core: bool) -> [PortState; MAX_PORTS] {
        let cfg = self.shared.config.read();
        let pad_map = cfg.gamepad_profile(self.shared.game.read().as_deref(), core_id, system_slug);
        let reverse = invert(&pad_map);
        let deadzone = cfg.deadzone.clamp(0.0, 0.9);
        let stick_dpad = cfg.stick_as_dpad && !analog_core;

        let mut out = [PortState::default(); MAX_PORTS];
        {
            let mut pads = self.shared.pads.write();
            let ports = self.shared.ports.read();
            for (port, slot) in ports.iter().enumerate() {
                let Some(id) = *slot else { continue };
                let Some(pad) = pads.iter_mut().find(|p| p.connected && p.id == id) else {
                    continue;
                };
                let tapped = std::mem::take(&mut pad.tapped);
                let pad = &*pad;
                let st = &mut out[port];
                for name in pad.pressed.iter().chain(tapped.iter()) {
                    if let Some(buttons) = reverse.get(name.as_str()) {
                        for b in buttons {
                            st.buttons |= 1 << b.id();
                        }
                    }
                }
                let ax = |slot: AxisSlot| apply_deadzone(pad.axes[slot as usize], deadzone);
                let to_i16 = |v: f32| (v * 32767.0).clamp(-32767.0, 32767.0) as i16;
                st.analog = [
                    to_i16(ax(AxisSlot::LX)),
                    to_i16(-ax(AxisSlot::LY)),
                    to_i16(ax(AxisSlot::RX)),
                    to_i16(-ax(AxisSlot::RY)),
                ];
                let lt =
                    pad.axes[AxisSlot::LT as usize].max(if pad.pressed.contains("LeftTrigger2") { 1.0 } else { 0.0 });
                let rt =
                    pad.axes[AxisSlot::RT as usize].max(if pad.pressed.contains("RightTrigger2") { 1.0 } else { 0.0 });
                st.triggers = [(lt * 32767.0) as i16, (rt * 32767.0) as i16];
                if stick_dpad {
                    let (x, y) = (pad.axes[AxisSlot::LX as usize], pad.axes[AxisSlot::LY as usize]);
                    if x < -0.5 {
                        st.buttons |= 1 << RetroButton::Left.id();
                    }
                    if x > 0.5 {
                        st.buttons |= 1 << RetroButton::Right.id();
                    }
                    if y > 0.5 {
                        st.buttons |= 1 << RetroButton::Up.id();
                    }
                    if y < -0.5 {
                        st.buttons |= 1 << RetroButton::Down.id();
                    }
                }
            }
        }

        // Keyboard drives player 1 in addition to any pad.
        let mut keys = self.shared.keys.lock().clone();
        keys.extend(self.shared.taps.lock().drain());
        if !keys.is_empty() {
            for (button, key) in &cfg.keyboard {
                let Some(b) = RetroButton::from_key(button) else { continue };
                let held = keys.contains(key.as_str())
                    || (key == "rshift" && keys.contains("shift"))
                    || (key == "shift" && keys.contains("rshift"));
                if held {
                    out[0].buttons |= 1 << b.id();
                }
            }
            // Keyboard L2/R2 are digital: report full analog travel.
            if out[0].pressed(RetroButton::L2) {
                out[0].triggers[0] = 0x7fff;
            }
            if out[0].pressed(RetroButton::R2) {
                out[0].triggers[1] = 0x7fff;
            }
        }
        out
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

fn apply_deadzone(v: f32, dz: f32) -> f32 {
    if v.abs() < dz {
        0.0
    } else {
        v.signum() * (v.abs() - dz) / (1.0 - dz)
    }
}

/// gilrs button name → RetroPad buttons.
fn invert(map: &ButtonMap) -> HashMap<&str, Vec<RetroButton>> {
    let mut out: HashMap<&str, Vec<RetroButton>> = HashMap::new();
    for (retro, pad) in map {
        if let Some(b) = RetroButton::from_key(retro) {
            out.entry(pad.as_str()).or_default().push(b);
        }
    }
    out
}

/// Stable string name for a gilrs button (`"South"`, `"Code(12)"`).
pub fn button_name(button: gilrs::Button, code: gilrs::ev::Code) -> String {
    match button {
        gilrs::Button::Unknown => format!("Code({})", code.into_u32()),
        b => format!("{b:?}"),
    }
}

fn gamepad_thread(shared: Arc<Shared>, tx: Sender<PadEvent>) {
    let mut gilrs = match gilrs::Gilrs::new() {
        Ok(g) => g,
        Err(gilrs::Error::NotImplemented(g)) => {
            log::warn!("gamepads not supported on this platform");
            g
        }
        Err(e) => {
            log::warn!("gamepad init failed: {e}");
            return;
        }
    };

    let send = |ev: PadEvent| {
        let _ = tx.try_send(ev);
    };

    // Pads connected before start-up.
    let initial: Vec<(usize, String)> =
        gilrs.gamepads().map(|(id, gp)| (usize::from(id), gp.name().to_string())).collect();
    for (id, name) in initial {
        let port = connect(&shared, id, &name);
        log::info!("gamepad connected: {name} → port {port:?}");
        send(PadEvent::Connected { port, name });
    }

    while shared.running.load(Ordering::Relaxed) {
        let Some(ev) = gilrs.next_event_blocking(Some(Duration::from_millis(50))) else {
            continue;
        };
        let id = usize::from(ev.id);
        let port = port_of(&shared, id);
        match ev.event {
            gilrs::EventType::Connected => {
                let name = gilrs.gamepad(ev.id).name().to_string();
                let port = connect(&shared, id, &name);
                log::info!("gamepad connected: {name} → port {port:?}");
                send(PadEvent::Connected { port, name });
            }
            gilrs::EventType::Disconnected => {
                let name = disconnect(&shared, id);
                log::info!("gamepad disconnected: {name}");
                send(PadEvent::Disconnected { name });
            }
            gilrs::EventType::ButtonPressed(b, code) => {
                let name = button_name(b, code);
                with_pad(&shared, id, |p| {
                    p.pressed.insert(name.clone());
                    p.tapped.insert(name.clone());
                });
                send(PadEvent::ButtonPressed { port, button: name });
            }
            gilrs::EventType::ButtonReleased(b, code) => {
                let name = button_name(b, code);
                with_pad(&shared, id, |p| {
                    p.pressed.remove(&name);
                });
                send(PadEvent::ButtonReleased { port, button: name });
            }
            gilrs::EventType::ButtonChanged(b, value, _) => {
                let slot = match b {
                    gilrs::Button::LeftTrigger2 => Some(AxisSlot::LT),
                    gilrs::Button::RightTrigger2 => Some(AxisSlot::RT),
                    _ => None,
                };
                if let Some(slot) = slot {
                    with_pad(&shared, id, |p| p.axes[slot as usize] = value);
                }
            }
            gilrs::EventType::AxisChanged(axis, value, _) => {
                let slot = match axis {
                    gilrs::Axis::LeftStickX => Some(AxisSlot::LX),
                    gilrs::Axis::LeftStickY => Some(AxisSlot::LY),
                    gilrs::Axis::RightStickX => Some(AxisSlot::RX),
                    gilrs::Axis::RightStickY => Some(AxisSlot::RY),
                    gilrs::Axis::LeftZ => Some(AxisSlot::LT),
                    gilrs::Axis::RightZ => Some(AxisSlot::RT),
                    _ => None,
                };
                if let Some(slot) = slot {
                    with_pad(&shared, id, |p| p.axes[slot as usize] = value);
                }
                // Some pads report the D-pad as a hat axis.
                if matches!(axis, gilrs::Axis::DPadX | gilrs::Axis::DPadY) {
                    with_pad(&shared, id, |p| {
                        let (neg, pos) =
                            if axis == gilrs::Axis::DPadX { ("DPadLeft", "DPadRight") } else { ("DPadDown", "DPadUp") };
                        p.pressed.remove(neg);
                        p.pressed.remove(pos);
                        if value < -0.5 {
                            p.pressed.insert(neg.into());
                        } else if value > 0.5 {
                            p.pressed.insert(pos.into());
                        }
                    });
                }
                if value.abs() > 0.6 {
                    send(PadEvent::AxisMoved { port, axis: format!("{axis:?}"), value });
                }
            }
            _ => {}
        }
    }
}

fn with_pad(shared: &Shared, id: usize, f: impl FnOnce(&mut PadState)) {
    let mut pads = shared.pads.write();
    if let Some(p) = pads.iter_mut().find(|p| p.connected && p.id == id) {
        f(p);
    }
}

fn port_of(shared: &Shared, id: usize) -> Option<usize> {
    shared.ports.read().iter().position(|s| *s == Some(id))
}

fn connect(shared: &Shared, id: usize, name: &str) -> Option<usize> {
    {
        let mut pads = shared.pads.write();
        if !pads.iter().any(|p| p.connected && p.id == id) {
            if let Some(slot) = pads.iter_mut().find(|p| !p.connected) {
                *slot = PadState { connected: true, id, name: name.to_string(), ..Default::default() };
            }
        }
    }
    let mut ports = shared.ports.write();
    if let Some(p) = ports.iter().position(|s| *s == Some(id)) {
        return Some(p);
    }
    let free = ports.iter().position(|s| s.is_none())?;
    ports[free] = Some(id);
    Some(free)
}

fn disconnect(shared: &Shared, id: usize) -> String {
    let mut name = String::from("gamepad");
    {
        let mut pads = shared.pads.write();
        if let Some(p) = pads.iter_mut().find(|p| p.connected && p.id == id) {
            name = p.name.clone();
            *p = PadState::default();
        }
    }
    let mut ports = shared.ports.write();
    for s in ports.iter_mut() {
        if *s == Some(id) {
            *s = None;
        }
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_maps_to_port_zero() {
        let im = InputManager::new(InputConfig::default());
        im.set_key("z", true);
        im.set_key("enter", true);
        let s = im.snapshot("fceumm", "nes", false);
        assert!(s[0].pressed(RetroButton::B));
        assert!(s[0].pressed(RetroButton::Start));
        assert!(!s[0].pressed(RetroButton::A));
        im.release_all_keys();
        assert_eq!(im.snapshot("fceumm", "nes", false)[0].buttons, 0);
    }

    #[test]
    fn deadzone() {
        assert_eq!(apply_deadzone(0.1, 0.2), 0.0);
        assert!((apply_deadzone(1.0, 0.2) - 1.0).abs() < 1e-6);
    }
}
