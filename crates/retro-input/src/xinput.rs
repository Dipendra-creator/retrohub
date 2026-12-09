//! Userspace driver for Xbox 360-protocol ("XInput") USB pads on macOS.
//!
//! macOS drives HID pads and Xbox One/Series pads itself, but not pads that
//! speak the Xbox 360 wired protocol. Many third-party pads sold "for PC"
//! (the PowerA Battle Dragon, for one) use that protocol on a vendor-specific
//! interface (class 0xFF, subclass 0x5D, protocol 0x01), so neither macOS nor
//! gilrs sees them. This module claims that interface through libusb, decodes
//! its input reports, and puts the pad in the same tables as gilrs pads, with
//! gilrs button names, so mapping profiles and player ports work the same.
//!
//! Linux (xpad) and Windows (XInput) drive these pads natively, so this
//! module is only built on macOS.

use super::{connect, disconnect, with_pad, AxisSlot, PadEvent, Shared};
use crossbeam_channel::Sender;
use parking_lot::Mutex;
use rusb::{Device, DeviceHandle, Direction, GlobalContext, TransferType};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Pad ids from this driver start here, well clear of gilrs ids (small indices).
const ID_BASE: usize = 1 << 20;
static NEXT_ID: AtomicUsize = AtomicUsize::new(ID_BASE);

const SCAN_INTERVAL: Duration = Duration::from_secs(1);
/// How long to wait before trying again to open a pad that failed to open.
const RETRY_AFTER: Duration = Duration::from_secs(5);
const READ_TIMEOUT: Duration = Duration::from_millis(100);
const CONTROL_TIMEOUT: Duration = Duration::from_millis(250);

/// Interface class, subclass and protocol of a wired Xbox 360 pad.
const XINPUT_INTERFACE: (u8, u8, u8) = (0xFF, 0x5D, 0x01);

/// Same thresholds gilrs uses to turn an analog trigger into a button.
const TRIGGER_PRESS: f32 = 0.75;
const TRIGGER_RELEASE: f32 = 0.65;
/// `AxisMoved` fires when an axis passes this, as on the gilrs path.
const AXIS_MOVED: f32 = 0.6;

/// Bit in the report's button word → gilrs button name. Bit 11 is unused.
const BUTTONS: [(u8, &str); 15] = [
    (0, "DPadUp"),
    (1, "DPadDown"),
    (2, "DPadLeft"),
    (3, "DPadRight"),
    (4, "Start"),
    (5, "Select"), // Back / View
    (6, "LeftThumb"),
    (7, "RightThumb"),
    (8, "LeftTrigger"),  // LB
    (9, "RightTrigger"), // RB
    (10, "Mode"),        // Guide
    (12, "South"),       // A
    (13, "East"),        // B
    (14, "West"),        // X
    (15, "North"),       // Y
];

/// gilrs axis names, in [`AxisSlot`] order.
const AXIS_NAMES: [&str; 6] = ["LeftStickX", "LeftStickY", "RightStickX", "RightStickY", "LeftZ", "RightZ"];

/// One decoded input report.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Report {
    buttons: u16,
    /// LT, RT (0 ..= 255).
    triggers: [u8; 2],
    /// Left X, left Y, right X, right Y. +Y is up, as gilrs reports it.
    sticks: [i16; 4],
}

impl Report {
    /// Decode `00 14 <buttons:2> <lt> <rt> <lx:2> <ly:2> <rx:2> <ry:2> ...`.
    /// Other messages (LED, rumble and link status) give `None`.
    fn parse(buf: &[u8]) -> Option<Self> {
        if buf.len() < 14 || buf[0] != 0x00 {
            return None;
        }
        let word = |i: usize| i16::from_le_bytes([buf[i], buf[i + 1]]);
        Some(Self {
            buttons: u16::from_le_bytes([buf[2], buf[3]]),
            triggers: [buf[4], buf[5]],
            sticks: [word(6), word(8), word(10), word(12)],
        })
    }

    fn held(&self, bit: u8) -> bool {
        self.buttons & (1 << bit) != 0
    }

    /// Values for `PadState::axes`, indexed by [`AxisSlot`].
    fn axes(&self) -> [f32; 6] {
        let stick = |v: i16| (f32::from(v) / 32767.0).clamp(-1.0, 1.0);
        let trigger = |v: u8| f32::from(v) / 255.0;
        let mut axes = [0.0; 6];
        axes[AxisSlot::LX as usize] = stick(self.sticks[0]);
        axes[AxisSlot::LY as usize] = stick(self.sticks[1]);
        axes[AxisSlot::RX as usize] = stick(self.sticks[2]);
        axes[AxisSlot::RY as usize] = stick(self.sticks[3]);
        axes[AxisSlot::LT as usize] = trigger(self.triggers[0]);
        axes[AxisSlot::RT as usize] = trigger(self.triggers[1]);
        axes
    }
}

/// What changed since the previous report, as gilrs-style events.
#[derive(Debug, Default, PartialEq)]
struct Changes {
    /// Button name, and whether it is now pressed.
    buttons: Vec<(&'static str, bool)>,
    /// Axes that just moved past [`AXIS_MOVED`]: gilrs axis name, value.
    moved: Vec<(&'static str, f32)>,
}

/// Turns the stream of reports into press / release events.
#[derive(Default)]
struct Decoder {
    last: Report,
    /// Digital LT / RT state, with hysteresis.
    triggers: [bool; 2],
}

impl Decoder {
    fn update(&mut self, now: Report) -> Changes {
        let mut out = Changes::default();
        for (bit, name) in BUTTONS {
            let held = now.held(bit);
            if held != self.last.held(bit) {
                out.buttons.push((name, held));
            }
        }

        let axes = now.axes();
        for (i, name) in ["LeftTrigger2", "RightTrigger2"].into_iter().enumerate() {
            let v = axes[AxisSlot::LT as usize + i];
            let held = if self.triggers[i] { v > TRIGGER_RELEASE } else { v >= TRIGGER_PRESS };
            if held != self.triggers[i] {
                self.triggers[i] = held;
                out.buttons.push((name, held));
            }
        }

        let before = self.last.axes();
        for (i, name) in AXIS_NAMES.into_iter().enumerate() {
            let crossed = before[i].abs() <= AXIS_MOVED || before[i].signum() != axes[i].signum();
            if axes[i].abs() > AXIS_MOVED && crossed {
                out.moved.push((name, axes[i]));
            }
        }

        self.last = now;
        out
    }
}

/// The XInput interface of a device and its interrupt endpoints.
#[derive(Clone, Copy, Debug)]
struct Pipes {
    interface: u8,
    setting: u8,
    input: u8,
    input_size: usize,
    output: Option<u8>,
}

fn find_pipes(device: &Device<GlobalContext>) -> Option<Pipes> {
    let config = device.active_config_descriptor().ok()?;
    for iface in config.interfaces() {
        for alt in iface.descriptors() {
            if (alt.class_code(), alt.sub_class_code(), alt.protocol_code()) != XINPUT_INTERFACE {
                continue;
            }
            let mut input = None;
            let mut output = None;
            for ep in alt.endpoint_descriptors() {
                if ep.transfer_type() != TransferType::Interrupt {
                    continue;
                }
                match ep.direction() {
                    Direction::In => {
                        input.get_or_insert((ep.address(), usize::from(ep.max_packet_size())));
                    }
                    Direction::Out => {
                        output.get_or_insert(ep.address());
                    }
                }
            }
            let Some((input, input_size)) = input else { continue };
            return Some(Pipes {
                interface: alt.interface_number(),
                setting: alt.setting_number(),
                input,
                input_size,
                output,
            });
        }
    }
    None
}

struct Pad {
    handle: DeviceHandle<GlobalContext>,
    pipes: Pipes,
    name: String,
}

impl Pad {
    fn open(device: &Device<GlobalContext>, pipes: Pipes) -> rusb::Result<Self> {
        let desc = device.device_descriptor()?;
        let handle = device.open()?;
        handle.claim_interface(pipes.interface)?;
        if pipes.setting != 0 {
            handle.set_alternate_setting(pipes.interface, pipes.setting)?;
        }
        // Some third-party pads send no input until the host reads this
        // vendor request (Linux's xpad driver does the same). The reply is
        // not needed, and pads that don't know the request are fine.
        let mut reply = [0u8; 20];
        if let Err(e) = handle.read_control(0xC1, 0x01, 0x0100, 0x0000, &mut reply, CONTROL_TIMEOUT) {
            log::debug!("XInput start-up request not answered: {e}");
        }
        let name = handle
            .read_product_string_ascii(&desc)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("XInput controller {:04x}:{:04x}", desc.vendor_id(), desc.product_id()));
        Ok(Self { handle, pipes, name })
    }

    /// Light the ring quadrant for player 1–4, or turn it off.
    fn set_led(&self, port: Option<usize>) {
        let Some(ep) = self.pipes.output else { return };
        // 0x06 ..= 0x09: quadrant 1–4 steady on; 0x00: off.
        let pattern = port.filter(|p| *p < 4).map_or(0x00, |p| 0x06 + p as u8);
        if let Err(e) = self.handle.write_interrupt(ep, &[0x01, 0x03, pattern], CONTROL_TIMEOUT) {
            log::debug!("XInput LED write failed: {e}");
        }
    }

    /// Read reports until the pad goes away or the input manager stops.
    fn run(self, shared: &Shared, tx: &Sender<PadEvent>) {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let port = connect(shared, id, &self.name);
        log::info!("gamepad connected (XInput): {} → port {port:?}", self.name);
        let _ = tx.try_send(PadEvent::Connected { port, name: self.name.clone() });
        self.set_led(port);

        let mut buf = vec![0u8; self.pipes.input_size.max(64)];
        let mut decoder = Decoder::default();
        while shared.running.load(Ordering::Relaxed) {
            let n = match self.handle.read_interrupt(self.pipes.input, &mut buf, READ_TIMEOUT) {
                Ok(n) => n,
                Err(rusb::Error::Timeout | rusb::Error::Interrupted | rusb::Error::Overflow) => continue,
                Err(e) => {
                    log::info!("XInput pad {} stopped: {e}", self.name);
                    break;
                }
            };
            let Some(report) = Report::parse(&buf[..n]) else { continue };
            let changes = decoder.update(report);
            let axes = report.axes();
            with_pad(shared, id, |p| {
                p.axes = axes;
                for &(name, down) in &changes.buttons {
                    if down {
                        p.pressed.insert(name.to_string());
                        p.tapped.insert(name.to_string());
                    } else {
                        p.pressed.remove(name);
                    }
                }
            });
            for (name, down) in changes.buttons {
                let button = name.to_string();
                let ev = if down {
                    PadEvent::ButtonPressed { port, button }
                } else {
                    PadEvent::ButtonReleased { port, button }
                };
                let _ = tx.try_send(ev);
            }
            for (axis, value) in changes.moved {
                let _ = tx.try_send(PadEvent::AxisMoved { port, axis: axis.to_string(), value });
            }
        }

        let _ = self.handle.release_interface(self.pipes.interface);
        let name = disconnect(shared, id);
        log::info!("gamepad disconnected (XInput): {name}");
        let _ = tx.try_send(PadEvent::Disconnected { name });
    }
}

/// Start the driver: a thread that watches USB for XInput pads and runs
/// each one it finds on a thread of its own.
pub(crate) fn spawn(shared: Arc<Shared>, tx: Sender<PadEvent>) {
    let spawned = std::thread::Builder::new().name("retrohub-xinput".into()).spawn(move || scan(shared, tx));
    if let Err(e) = spawned {
        log::warn!("could not start the XInput driver: {e}");
    }
}

/// USB bus number and device address.
type Key = (u8, u8);

fn scan(shared: Arc<Shared>, tx: Sender<PadEvent>) {
    // Pads being driven. Each pad thread removes its own entry when it ends,
    // so a pad that is unplugged and plugged back in is picked up again.
    let active: Arc<Mutex<HashSet<Key>>> = Arc::default();
    // Pads that failed to open, and when we last tried.
    let mut failed: HashMap<Key, Instant> = HashMap::new();

    while shared.running.load(Ordering::Relaxed) {
        let list = match rusb::devices() {
            Ok(list) => list,
            Err(e) => {
                log::warn!("XInput driver off: cannot list USB devices: {e}");
                return;
            }
        };
        let mut present = HashSet::new();
        for device in list.iter() {
            let key = (device.bus_number(), device.address());
            present.insert(key);
            if active.lock().contains(&key) || failed.get(&key).is_some_and(|t| t.elapsed() < RETRY_AFTER) {
                continue;
            }
            let Some(pipes) = find_pipes(&device) else { continue };
            let pad = match Pad::open(&device, pipes) {
                Ok(pad) => pad,
                Err(e) => {
                    if failed.insert(key, Instant::now()).is_none() {
                        log::warn!("found an XInput pad but could not open it ({e}); is another app using it?");
                    }
                    continue;
                }
            };
            failed.remove(&key);
            active.lock().insert(key);
            let (shared, tx, active) = (shared.clone(), tx.clone(), active.clone());
            let spawned = std::thread::Builder::new().name("retrohub-xinput-pad".into()).spawn(move || {
                pad.run(&shared, &tx);
                active.lock().remove(&key);
            });
            if let Err(e) = spawned {
                log::warn!("could not start an XInput pad thread: {e}");
            }
        }
        failed.retain(|k, _| present.contains(k));
        std::thread::sleep(SCAN_INTERVAL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(buttons: u16, triggers: [u8; 2], sticks: [i16; 4]) -> Vec<u8> {
        let mut b = vec![0x00, 0x14];
        b.extend(buttons.to_le_bytes());
        b.extend(triggers);
        for s in sticks {
            b.extend(s.to_le_bytes());
        }
        b.resize(20, 0);
        b
    }

    #[test]
    fn parses_input_report() {
        // D-pad up + Start, A, LT fully pulled, left stick right and down.
        let r = Report::parse(&report(0x1011, [255, 0], [32767, -32768, 0, 0])).unwrap();
        assert!(r.held(0) && r.held(4) && r.held(12));
        assert!(!r.held(13));
        let axes = r.axes();
        assert_eq!(axes[AxisSlot::LX as usize], 1.0);
        assert_eq!(axes[AxisSlot::LY as usize], -1.0);
        assert_eq!(axes[AxisSlot::LT as usize], 1.0);
        assert_eq!(axes[AxisSlot::RT as usize], 0.0);
    }

    #[test]
    fn ignores_other_messages() {
        assert_eq!(Report::parse(&[0x01, 0x03, 0x06]), None); // LED status
        assert_eq!(Report::parse(&[0x03, 0x03, 0x03]), None); // rumble status
        assert_eq!(Report::parse(&[0x00, 0x14, 0x00]), None); // truncated
    }

    #[test]
    fn buttons_press_and_release_once() {
        let mut d = Decoder::default();
        let a = Report::parse(&report(1 << 12, [0, 0], [0; 4])).unwrap();
        assert_eq!(d.update(a).buttons, vec![("South", true)]);
        assert!(d.update(a).buttons.is_empty());
        assert_eq!(d.update(Report::default()).buttons, vec![("South", false)]);
    }

    #[test]
    fn triggers_have_hysteresis() {
        let mut d = Decoder::default();
        let lt = |v| Report { triggers: [v, 0], ..Default::default() };
        assert_eq!(d.update(lt(200)).buttons, vec![("LeftTrigger2", true)]); // 0.78
        assert!(d.update(lt(180)).buttons.is_empty()); // 0.71: still held
        assert_eq!(d.update(lt(160)).buttons, vec![("LeftTrigger2", false)]); // 0.63
    }

    #[test]
    fn axis_moved_fires_when_crossing() {
        let mut d = Decoder::default();
        let lx = |v| Report { sticks: [v, 0, 0, 0], ..Default::default() };
        let moved = d.update(lx(30000)).moved;
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0].0, "LeftStickX");
        assert!(d.update(lx(31000)).moved.is_empty());
        assert_eq!(d.update(lx(-30000)).moved.len(), 1); // flipped side
    }
}
