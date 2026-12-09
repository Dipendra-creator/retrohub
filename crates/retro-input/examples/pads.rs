//! Print gamepad events, to check a controller is seen and how its buttons
//! are named: `cargo run -p retro-input --example pads [seconds]`.

use retro_common::config::InputConfig;
use retro_input::InputManager;
use std::time::{Duration, Instant};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let secs = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(30);
    let input = InputManager::new(InputConfig::default());
    println!("Listening for {secs}s. Press buttons and move the sticks.");
    let end = Instant::now() + Duration::from_secs(secs);
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        if let Ok(ev) = input.events().recv_timeout(left) {
            println!("{ev:?}");
        }
    }
    println!("connected: {:?}", input.connected_pads());
}
