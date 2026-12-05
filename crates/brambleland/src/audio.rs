//! A small chiptune synthesizer: two pulse voices, a triangle bass and
//! noise drums play the music; sound effects get two voices of their own.

use crate::music::{self, Note, Song};

pub const RATE: u32 = 44_100;
/// Stereo frames per video frame at 60 fps.
pub const PER_FRAME: usize = (RATE / 60) as usize;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Jump,
    BigJump,
    Stomp,
    Gem,
    Bump,
    Break,
    Sprout,
    PowerUp,
    PowerDown,
    Life,
    Spark,
    Kick,
    Chime,
    Pause,
    Tick,
    Thud,
    BossHit,
    BossDown,
    Clank,
    Swoop,
    Lantern,
    Hurry,
    Menu,
    Confirm,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wave {
    Pulse(u8),
    Tri,
    Noise,
}

/// One piece of a sound effect: a tone or noise sliding from `f0` to `f1`
/// while the volume goes from `v0` to `v1`.
#[derive(Clone, Copy)]
struct Seg {
    wave: Wave,
    f0: f32,
    f1: f32,
    secs: f32,
    v0: f32,
    v1: f32,
}

const fn seg(wave: Wave, f0: f32, f1: f32, secs: f32, v0: f32, v1: f32) -> Seg {
    Seg { wave, f0, f1, secs, v0, v1 }
}

const P8: Wave = Wave::Pulse(1);
const P4: Wave = Wave::Pulse(2);
const P2: Wave = Wave::Pulse(4);

fn notes(wave: Wave, freqs: &[f32], each: f32, vol: f32) -> Vec<Seg> {
    freqs.iter().map(|&f| seg(wave, f, f, each, vol, vol * 0.7)).collect()
}

/// The voices (played at once) of a sound effect, each a list of segments.
fn sfx_def(s: Sfx) -> Vec<Vec<Seg>> {
    use Sfx::*;
    match s {
        Jump => vec![vec![seg(P4, 280.0, 720.0, 0.13, 0.55, 0.05)]],
        BigJump => vec![vec![seg(P4, 200.0, 520.0, 0.16, 0.6, 0.05)]],
        Stomp => {
            vec![vec![seg(P2, 620.0, 140.0, 0.09, 0.6, 0.0)], vec![seg(Wave::Noise, 2400.0, 300.0, 0.07, 0.5, 0.0)]]
        }
        Gem => vec![vec![seg(P4, 1318.5, 1318.5, 0.05, 0.45, 0.4), seg(P4, 1975.5, 1975.5, 0.22, 0.45, 0.0)]],
        Bump => vec![vec![seg(Wave::Tri, 190.0, 80.0, 0.09, 0.9, 0.0)]],
        Break => vec![
            vec![seg(Wave::Noise, 1800.0, 200.0, 0.28, 0.8, 0.0)],
            vec![seg(Wave::Tri, 160.0, 60.0, 0.12, 0.8, 0.0)],
        ],
        Sprout => vec![notes(P2, &[392.0, 523.3, 659.3, 784.0, 1046.5], 0.045, 0.4)],
        PowerUp => vec![notes(P4, &[523.3, 659.3, 784.0, 1046.5, 784.0, 1046.5, 1318.5, 1568.0], 0.04, 0.45)],
        PowerDown => vec![notes(P2, &[784.0, 698.5, 587.3, 523.3, 440.0, 392.0, 349.2], 0.05, 0.45)],
        Life => vec![notes(P4, &[659.3, 784.0, 1318.5, 1046.5, 1174.7, 1568.0], 0.07, 0.45)],
        Spark => {
            vec![vec![seg(P8, 900.0, 1500.0, 0.06, 0.35, 0.0)], vec![seg(Wave::Noise, 5000.0, 2000.0, 0.06, 0.25, 0.0)]]
        }
        Kick => vec![vec![seg(P2, 180.0, 640.0, 0.06, 0.5, 0.0)], vec![seg(Wave::Noise, 900.0, 300.0, 0.05, 0.4, 0.0)]],
        Chime => vec![vec![seg(P8, 1046.5, 1046.5, 0.09, 0.45, 0.35), seg(P8, 1568.0, 1568.0, 0.35, 0.45, 0.0)]],
        Pause => vec![vec![
            seg(P2, 880.0, 880.0, 0.05, 0.4, 0.4),
            seg(P2, 0.0, 0.0, 0.03, 0.0, 0.0),
            seg(P2, 1174.7, 1174.7, 0.07, 0.4, 0.0),
        ]],
        Tick => vec![vec![seg(P4, 1760.0, 1760.0, 0.025, 0.25, 0.0)]],
        Thud => {
            vec![vec![seg(Wave::Tri, 130.0, 40.0, 0.22, 1.0, 0.0)], vec![seg(Wave::Noise, 400.0, 60.0, 0.16, 0.5, 0.0)]]
        }
        BossHit => {
            vec![vec![seg(P2, 320.0, 90.0, 0.22, 0.6, 0.0)], vec![seg(Wave::Noise, 1600.0, 300.0, 0.2, 0.6, 0.0)]]
        }
        BossDown => {
            vec![vec![seg(Wave::Tri, 220.0, 30.0, 0.9, 1.0, 0.0)], vec![seg(Wave::Noise, 1400.0, 50.0, 0.9, 0.7, 0.0)]]
        }
        Clank => {
            vec![vec![seg(P8, 1500.0, 1300.0, 0.08, 0.45, 0.0)], vec![seg(Wave::Noise, 6000.0, 3000.0, 0.05, 0.3, 0.0)]]
        }
        Swoop => vec![vec![seg(Wave::Noise, 300.0, 1600.0, 0.32, 0.05, 0.4)]],
        Lantern => vec![notes(P4, &[1046.5, 1318.5, 1568.0, 2093.0, 1568.0, 2093.0], 0.08, 0.4)],
        Hurry => vec![notes(P2, &[1046.5, 1318.5, 1046.5, 1318.5, 1046.5, 1318.5], 0.07, 0.4)],
        Menu => vec![vec![seg(P2, 660.0, 660.0, 0.04, 0.35, 0.0)]],
        Confirm => vec![vec![seg(P4, 660.0, 990.0, 0.1, 0.45, 0.0)]],
    }
}

struct SfxVoice {
    segs: Vec<Seg>,
    i: usize,
    pos: u32,
    phase: f32,
    noise_acc: f32,
}

#[derive(Default, Clone, Copy)]
struct Chan {
    idx: usize,
    left: u32,
    phase: f32,
    freq: f32,
    env: f32,
    gate: u32,
    on: bool,
    drum: u8,
    drum_t: u32,
    done: bool,
}

pub struct Mixer {
    song: Option<Song>,
    parsed: [Vec<Note>; 4],
    looping: bool,
    chans: [Chan; 4],
    step_len: f32,
    step_acc: f32,
    pub tempo: f32,
    sfx: Vec<SfxVoice>,
    lfsr: u16,
    noise_out: f32,
    noise_acc: f32,
    lp: (f32, f32),
    pub out: Vec<i16>,
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

fn hz(n: u8) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

impl Mixer {
    pub fn new() -> Mixer {
        Mixer {
            song: None,
            parsed: Default::default(),
            looping: false,
            chans: [Chan::default(); 4],
            step_len: 1.0,
            step_acc: 0.0,
            tempo: 1.0,
            sfx: Vec::new(),
            lfsr: 1,
            noise_out: 1.0,
            noise_acc: 0.0,
            lp: (0.0, 0.0),
            out: Vec::with_capacity(PER_FRAME * 2),
        }
    }

    /// Switch songs (no-op if `song` is already playing).
    pub fn play(&mut self, song: Option<Song>) {
        if song == self.song {
            return;
        }
        self.song = song;
        self.chans = [Chan::default(); 4];
        self.step_acc = 0.0;
        let Some(s) = song else { return };
        let def = music::def(s);
        for (i, src) in def.chans.iter().enumerate() {
            self.parsed[i] = music::parse_channel(src, i == 3).unwrap_or_default();
        }
        self.looping = def.looping;
        self.step_len = RATE as f32 * 60.0 / def.bpm / 4.0;
        // Start every channel on its first note.
        for c in 0..4 {
            self.chans[c].idx = usize::MAX;
            self.next_note(c);
        }
    }

    pub fn sfx(&mut self, s: Sfx) {
        for segs in sfx_def(s) {
            if self.sfx.len() >= 4 {
                self.sfx.remove(0);
            }
            self.sfx.push(SfxVoice { segs, i: 0, pos: 0, phase: 0.0, noise_acc: 0.0 });
        }
    }

    fn next_note(&mut self, c: usize) {
        let notes = &self.parsed[c];
        let ch = &mut self.chans[c];
        if notes.is_empty() {
            ch.done = true;
            ch.on = false;
            return;
        }
        let mut idx = ch.idx.wrapping_add(1);
        if idx >= notes.len() {
            if !self.looping {
                ch.done = true;
                ch.on = false;
                ch.left = u32::MAX;
                return;
            }
            idx = 0;
        }
        let n = notes[idx];
        ch.idx = idx;
        ch.left = n.len as u32;
        if n.n == 0 {
            ch.on = false;
        } else if c == 3 {
            ch.drum = n.n;
            ch.drum_t = 0;
            ch.on = true;
        } else {
            ch.freq = hz(n.n);
            ch.env = 1.0;
            ch.on = true;
            ch.gate = (n.len as f32 * self.step_len * 0.86 / self.tempo) as u32;
        }
    }

    fn noise(&mut self, rate: f32, short: bool) -> f32 {
        self.noise_acc += rate / RATE as f32;
        while self.noise_acc >= 1.0 {
            self.noise_acc -= 1.0;
            let tap = if short { 6 } else { 1 };
            let bit = (self.lfsr ^ (self.lfsr >> tap)) & 1;
            self.lfsr = (self.lfsr >> 1) | (bit << 14);
            self.noise_out = if self.lfsr & 1 == 1 { 1.0 } else { -1.0 };
        }
        self.noise_out
    }

    /// Render one video frame of audio into `out`.
    pub fn render(&mut self) {
        self.out.clear();
        for _ in 0..PER_FRAME {
            let (l, r) = self.sample();
            self.out.push((l.clamp(-1.0, 1.0) * 30000.0) as i16);
            self.out.push((r.clamp(-1.0, 1.0) * 30000.0) as i16);
        }
    }

    fn sample(&mut self) -> (f32, f32) {
        let mut lead = 0.0;
        let mut harm = 0.0;
        let mut bass = 0.0;
        let mut drums = 0.0;
        if self.song.is_some() {
            self.step_acc += self.tempo;
            if self.step_acc >= self.step_len {
                self.step_acc -= self.step_len;
                for c in 0..4 {
                    if self.chans[c].done {
                        continue;
                    }
                    self.chans[c].left = self.chans[c].left.saturating_sub(1);
                    if self.chans[c].left == 0 {
                        self.next_note(c);
                    }
                }
            }
            for (c, ch) in self.chans.iter_mut().enumerate().take(3) {
                if !ch.on {
                    continue;
                }
                ch.phase = (ch.phase + ch.freq / RATE as f32).fract();
                if ch.gate > 0 {
                    ch.gate -= 1;
                    let sustain = if c == 2 { 1.0 } else { 0.6 };
                    ch.env += (sustain - ch.env) * 0.0004;
                } else {
                    ch.env *= 0.9985;
                }
                let v = match c {
                    0 => pulse(ch.phase, 0.25),
                    1 => pulse(ch.phase, 0.5),
                    _ => tri(ch.phase),
                } * ch.env;
                match c {
                    0 => lead = v,
                    1 => harm = v,
                    _ => bass = v,
                }
            }
            let d = self.chans[3];
            if d.on {
                let t = d.drum_t as f32 / RATE as f32;
                drums = match d.drum {
                    1 => {
                        let f = 150.0 * (-t * 30.0).exp() + 45.0;
                        let ph = (self.chans[3].phase + f / RATE as f32).fract();
                        self.chans[3].phase = ph;
                        (ph * std::f32::consts::TAU).sin() * (-t * 22.0).exp() * 1.3
                    }
                    2 => self.noise(9000.0, false) * (-t * 26.0).exp() * 0.8,
                    _ => self.noise(22000.0, true) * (-t * 90.0).exp() * 0.45,
                };
                self.chans[3].drum_t += 1;
                if t > 0.3 {
                    self.chans[3].on = false;
                }
            }
        }
        let mut fx = 0.0;
        let mut i = 0;
        while i < self.sfx.len() {
            let v = &mut self.sfx[i];
            let s = v.segs[v.i];
            let n = (s.secs * RATE as f32) as u32;
            let k = v.pos as f32 / n.max(1) as f32;
            let f = s.f0 + (s.f1 - s.f0) * k;
            let vol = s.v0 + (s.v1 - s.v0) * k;
            let out = match s.wave {
                Wave::Pulse(d) => {
                    v.phase = (v.phase + f / RATE as f32).fract();
                    pulse(v.phase, d as f32 / 8.0)
                }
                Wave::Tri => {
                    v.phase = (v.phase + f / RATE as f32).fract();
                    tri(v.phase)
                }
                Wave::Noise => {
                    v.noise_acc += f / RATE as f32;
                    if v.noise_acc >= 1.0 {
                        v.noise_acc -= v.noise_acc.floor();
                        let bit = (self.lfsr ^ (self.lfsr >> 1)) & 1;
                        self.lfsr = (self.lfsr >> 1) | (bit << 14);
                    }
                    if self.lfsr & 1 == 1 {
                        1.0
                    } else {
                        -1.0
                    }
                }
            };
            fx += out * vol;
            let v = &mut self.sfx[i];
            v.pos += 1;
            if v.pos >= n {
                v.pos = 0;
                v.i += 1;
                if v.i >= v.segs.len() {
                    self.sfx.remove(i);
                    continue;
                }
            }
            i += 1;
        }
        let l = lead * 0.12 + harm * 0.08 + bass * 0.2 + drums * 0.14 + fx * 0.2;
        let r = lead * 0.12 + harm * 0.06 + bass * 0.2 + drums * 0.14 + fx * 0.2;
        // Take the edge off the square waves.
        self.lp.0 += (l - self.lp.0) * 0.55;
        self.lp.1 += (r - self.lp.1) * 0.55;
        (self.lp.0, self.lp.1)
    }
}

fn pulse(phase: f32, duty: f32) -> f32 {
    if phase < duty {
        1.0
    } else {
        -1.0
    }
}

fn tri(phase: f32) -> f32 {
    if phase < 0.5 {
        phase * 4.0 - 1.0
    } else {
        3.0 - phase * 4.0
    }
}
