//! Play through the title and the first stage and write the sound to a WAV,
//! printing loudness numbers: `cargo run -p brambleland --example listen -- out.wav`
use brambleland::{Buttons, Game, SAMPLE_RATE};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "listen.wav".into());
    let mut g = Game::new();
    let mut pcm: Vec<i16> = Vec::new();
    let report = |name: &str, s: &[i16]| {
        let peak = s.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
        let rms = (s.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / s.len().max(1) as f64).sqrt();
        let clipped = s.iter().filter(|v| v.unsigned_abs() >= 32700).count();
        println!("{name:<10} peak {peak:>5}  rms {rms:>7.0}  clipped {clipped}");
    };
    let mut seg = Vec::new();
    for f in 0..600 {
        g.step(Buttons(if f == 300 { Buttons::START } else { 0 }));
        seg.extend_from_slice(g.audio());
    }
    report("title", &seg);
    pcm.append(&mut seg);
    for f in 0..1500 {
        let b = Buttons::RIGHT | if f % 50 < 18 { Buttons::JUMP } else { 0 };
        g.step(Buttons(b));
        seg.extend_from_slice(g.audio());
    }
    report("stage 1-1", &seg);
    pcm.append(&mut seg);
    let mut wav = Vec::new();
    let data = (pcm.len() * 2) as u32;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    let rate = SAMPLE_RATE as u32;
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 4).to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    for s in pcm {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(&out, wav).unwrap();
}
