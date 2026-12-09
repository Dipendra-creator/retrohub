//! Audio output for RetroHub.
//!
//! ```text
//!  core (i16 @ native rate) ─► Resampler (rubato, dynamic ratio) ─► RingBuffer ─► cpal callback (f32 @ 48 kHz)
//! ```
//!
//! The emulator thread owns an [`AudioSink`]. Each frame it pushes the core's
//! samples; the sink resamples them to the device rate and nudges the ratio by
//! up to ±0.5 % so the ring buffer hovers around the target latency (dynamic
//! rate control). That keeps audio glitch-free while video is paced by the
//! display clock.

mod resampler;
mod ring;

pub use resampler::Resampler;
pub use ring::{ring_buffer, Consumer, Producer};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

pub const OUTPUT_RATE: u32 = 48_000;
/// Maximum relative resampling correction used for rate control.
const MAX_SKEW: f64 = 0.005;

/// State shared with the realtime callback.
#[derive(Debug)]
pub struct AudioShared {
    volume_bits: AtomicU32,
    muted: AtomicBool,
    pub underruns: AtomicU64,
}

impl AudioShared {
    fn new(volume: f32, muted: bool) -> Self {
        Self {
            volume_bits: AtomicU32::new(volume.to_bits()),
            muted: AtomicBool::new(muted),
            underruns: AtomicU64::new(0),
        }
    }
    pub fn set_volume(&self, v: f32) {
        self.volume_bits.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume_bits.load(Ordering::Relaxed))
    }
    pub fn set_muted(&self, m: bool) {
        self.muted.store(m, Ordering::Relaxed);
    }
    pub fn muted(&self) -> bool {
        self.muted.load(Ordering::Relaxed)
    }
}

/// Owns the cpal stream (must stay on the thread that created it).
pub struct AudioSink {
    _stream: Option<cpal::Stream>,
    producer: Option<Producer>,
    resampler: Resampler,
    shared: Arc<AudioShared>,
    out_rate: u32,
    target_frames: usize,
    /// The core's sample rate and the game speed: the core's audio is played
    /// as if recorded at `core_rate * speed`, so it stays in step with the
    /// picture at any speed (lower and slower, or higher and faster).
    core_rate: f64,
    speed: f64,
    scratch_in: Vec<f32>,
    scratch_out: Vec<f32>,
    fast_forward: bool,
    /// Pushes left in the warm-up phase, during which over-target chunks are
    /// dropped outright (cores often emit a burst of audio while booting).
    warmup: u32,
}

/// About two seconds of core frames.
const WARMUP_PUSHES: u32 = 120;

impl AudioSink {
    /// Open the default output device. On failure the sink still works but
    /// discards audio (so emulation keeps running without a device).
    pub fn new(core_rate: f64, volume: f32, muted: bool, latency_ms: u32) -> Self {
        let shared = Arc::new(AudioShared::new(volume, muted));
        let latency_ms = latency_ms.clamp(16, 250);
        let (stream, producer, out_rate) = match open_stream(shared.clone(), latency_ms) {
            Ok((s, p, r)) => (Some(s), Some(p), r),
            Err(e) => {
                log::warn!("audio disabled: {e:#}");
                (None, None, OUTPUT_RATE)
            }
        };
        let target_frames = (out_rate as usize * latency_ms as usize) / 1000;
        Self {
            _stream: stream,
            producer,
            resampler: Resampler::new(core_rate.max(1000.0), out_rate as f64),
            shared,
            out_rate,
            target_frames,
            core_rate: core_rate.max(1000.0),
            speed: 1.0,
            scratch_in: Vec::with_capacity(8192),
            scratch_out: Vec::with_capacity(16384),
            fast_forward: false,
            warmup: WARMUP_PUSHES,
        }
    }

    pub fn shared(&self) -> Arc<AudioShared> {
        self.shared.clone()
    }

    pub fn is_active(&self) -> bool {
        self.producer.is_some()
    }

    pub fn output_rate(&self) -> u32 {
        self.out_rate
    }

    /// The core changed its sample rate (`SET_SYSTEM_AV_INFO`).
    pub fn set_core_rate(&mut self, rate: f64) {
        if rate > 1000.0 {
            self.core_rate = rate;
            self.resampler = Resampler::new(rate * self.speed, self.out_rate as f64);
            self.warmup = WARMUP_PUSHES;
        }
    }

    /// Game speed (1.0 = normal): the audio is stretched to match.
    pub fn set_speed(&mut self, speed: f64) {
        if speed > 0.0 && speed != self.speed {
            self.speed = speed;
            self.resampler = Resampler::new(self.core_rate * speed, self.out_rate as f64);
        }
    }

    /// The latency the queue is kept at.
    pub fn target_ms(&self) -> f32 {
        self.target_frames as f32 * 1000.0 / self.out_rate as f32
    }

    pub fn set_fast_forward(&mut self, on: bool) {
        if self.fast_forward && !on {
            // Fast-forward leaves the buffer full: resync quickly.
            self.warmup = WARMUP_PUSHES;
        }
        self.fast_forward = on;
    }

    /// Frames currently queued for the device.
    pub fn buffered_frames(&self) -> usize {
        self.producer.as_ref().map(|p| p.len() / 2).unwrap_or(0)
    }

    pub fn buffered_ms(&self) -> f32 {
        self.buffered_frames() as f32 * 1000.0 / self.out_rate as f32
    }

    /// Push interleaved stereo i16 samples from the core.
    pub fn push(&mut self, samples: &[i16]) {
        let Some(producer) = self.producer.as_mut() else {
            return;
        };
        if samples.is_empty() {
            return;
        }
        let fill = producer.len() / 2;
        if self.fast_forward && fill > self.target_frames {
            // Drop audio while fast-forwarding rather than building latency.
            return;
        }
        if self.warmup > 0 {
            self.warmup -= 1;
            if fill > self.target_frames {
                return;
            }
        }
        // Dynamic rate control: below target → slightly more output samples.
        let err = (self.target_frames as f64 - fill as f64) / self.target_frames.max(1) as f64;
        let adjust = 1.0 + (err * MAX_SKEW).clamp(-MAX_SKEW, MAX_SKEW);

        self.scratch_in.clear();
        self.scratch_in.extend(samples.iter().map(|&s| s as f32 * (1.0 / 32768.0)));
        self.scratch_out.clear();
        self.resampler.process(&self.scratch_in, adjust, &mut self.scratch_out);

        // Never let latency run away (e.g. after a hiccup): at most 2× target.
        let cap = self.target_frames * 2 * 2;
        if producer.len() + self.scratch_out.len() > cap {
            return;
        }
        producer.push(&self.scratch_out);
    }

    /// Drop everything queued (used on pause / state load).
    pub fn clear(&mut self) {
        if let Some(p) = self.producer.as_mut() {
            p.request_clear();
        }
        self.warmup = WARMUP_PUSHES;
    }
}

fn open_stream(shared: Arc<AudioShared>, latency_ms: u32) -> anyhow::Result<(cpal::Stream, Producer, u32)> {
    let host = cpal::default_host();
    let device = host.default_output_device().ok_or_else(|| anyhow::anyhow!("no default output device"))?;
    let default = device.default_output_config()?;
    let channels = default.channels().max(1) as usize;

    // Prefer 48 kHz stereo; fall back to the device default rate.
    let supports_48k = device
        .supported_output_configs()
        .map(|mut it| it.any(|c| c.min_sample_rate() <= OUTPUT_RATE && c.max_sample_rate() >= OUTPUT_RATE))
        .unwrap_or(false);
    let rate = if supports_48k { OUTPUT_RATE } else { default.sample_rate() };

    // Ring holds 4× the target latency.
    let target = (rate as usize * latency_ms as usize) / 1000;
    let (producer, mut consumer) = ring_buffer((target * 2 * 4).next_power_of_two());

    let mut stereo = vec![0f32; 4096];
    let cb_shared = shared.clone();
    let data_cb = move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
        let frames = out.len() / channels;
        if stereo.len() < frames * 2 {
            stereo.resize(frames * 2, 0.0);
        }
        let got = consumer.pop(&mut stereo[..frames * 2]);
        if got < frames * 2 {
            stereo[got..frames * 2].iter_mut().for_each(|s| *s = 0.0);
            if got == 0 {
                cb_shared.underruns.fetch_add(1, Ordering::Relaxed);
            }
        }
        let vol = if cb_shared.muted() { 0.0 } else { cb_shared.volume() };
        for (i, frame) in out.chunks_exact_mut(channels).enumerate() {
            let l = stereo[i * 2] * vol;
            let r = stereo[i * 2 + 1] * vol;
            match channels {
                1 => frame[0] = (l + r) * 0.5,
                _ => {
                    frame[0] = l;
                    frame[1] = r;
                    for s in frame.iter_mut().skip(2) {
                        *s = 0.0;
                    }
                }
            }
        }
    };
    let err_cb = |e: cpal::Error| log::warn!("audio stream error: {e}");

    let buffer_frames = (rate / 100).next_power_of_two(); // ~10 ms
    let config = cpal::StreamConfig {
        channels: channels as u16,
        sample_rate: rate,
        buffer_size: cpal::BufferSize::Fixed(buffer_frames),
    };
    let stream = match device.build_output_stream::<f32, _, _>(config, data_cb, err_cb, None) {
        Ok(s) => s,
        Err(e) => {
            log::info!("fixed buffer size rejected ({e}); using device default");
            // Rebuild with default buffer size; the closure was consumed, so
            // create a fresh ring and callback.
            return open_stream_default(shared, latency_ms, rate, channels);
        }
    };
    stream.play()?;
    log::info!("audio: {rate} Hz, {channels} ch, buffer {buffer_frames} frames, target {latency_ms} ms");
    Ok((stream, producer, rate))
}

fn open_stream_default(
    shared: Arc<AudioShared>,
    latency_ms: u32,
    rate: u32,
    channels: usize,
) -> anyhow::Result<(cpal::Stream, Producer, u32)> {
    let host = cpal::default_host();
    let device = host.default_output_device().ok_or_else(|| anyhow::anyhow!("no default output device"))?;
    let target = (rate as usize * latency_ms as usize) / 1000;
    let (producer, mut consumer) = ring_buffer((target * 2 * 4).next_power_of_two());
    let mut stereo = vec![0f32; 8192];
    let data_cb = move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
        let frames = out.len() / channels;
        if stereo.len() < frames * 2 {
            stereo.resize(frames * 2, 0.0);
        }
        let got = consumer.pop(&mut stereo[..frames * 2]);
        stereo[got..frames * 2].iter_mut().for_each(|s| *s = 0.0);
        let vol = if shared.muted() { 0.0 } else { shared.volume() };
        for (i, frame) in out.chunks_exact_mut(channels).enumerate() {
            for (c, s) in frame.iter_mut().enumerate() {
                *s = if c < 2 { stereo[i * 2 + c] * vol } else { 0.0 };
            }
        }
    };
    let config =
        cpal::StreamConfig { channels: channels as u16, sample_rate: rate, buffer_size: cpal::BufferSize::Default };
    let stream =
        device.build_output_stream::<f32, _, _>(config, data_cb, |e| log::warn!("audio stream error: {e}"), None)?;
    stream.play()?;
    Ok((stream, producer, rate))
}

/// Name of the system's default output device, for the settings screen.
pub fn default_output_name() -> Option<String> {
    let device = cpal::default_host().default_output_device()?;
    device.description().ok().map(|d| d.name().to_string())
}
