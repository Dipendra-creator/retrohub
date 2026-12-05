//! Stereo resampler built on rubato's asynchronous polynomial resampler.
//!
//! rubato processes fixed-size input chunks, while cores deliver a variable
//! number of samples per video frame, so input is accumulated until a full
//! chunk is available.

use audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Adjustable as _, Async, FixedAsync, PolynomialDegree, Resampler as _};

const CHUNK: usize = 256;
const CHANNELS: usize = 2;

pub struct Resampler {
    inner: Option<Async<f32>>,
    ratio: f64,
    pending: Vec<f32>,
    out: Vec<f32>,
    last_adjust: f64,
}

impl Resampler {
    pub fn new(in_rate: f64, out_rate: f64) -> Self {
        let ratio = out_rate / in_rate;
        let inner = Async::<f32>::new_poly(ratio, 1.1, PolynomialDegree::Cubic, CHUNK, CHANNELS, FixedAsync::Input)
            .map_err(|e| log::warn!("resampler init failed ({e}); audio passes through"))
            .ok();
        let max_out = inner.as_ref().map(|r| r.output_frames_max()).unwrap_or(CHUNK * 2);
        Self {
            inner,
            ratio,
            pending: Vec::with_capacity(CHUNK * CHANNELS * 4),
            out: vec![0.0; max_out * CHANNELS],
            last_adjust: 1.0,
        }
    }

    pub fn ratio(&self) -> f64 {
        self.ratio
    }

    /// Resample interleaved stereo `input`, appending to `output`.
    /// `adjust` is the relative ratio correction (≈ 1.0 ± 0.005).
    pub fn process(&mut self, input: &[f32], adjust: f64, output: &mut Vec<f32>) {
        let Some(inner) = self.inner.as_mut() else {
            output.extend_from_slice(input);
            return;
        };
        if (adjust - self.last_adjust).abs() > 1e-6 && inner.set_resample_ratio_relative(adjust, true).is_ok() {
            self.last_adjust = adjust;
        }
        self.pending.extend_from_slice(input);
        loop {
            let need = inner.input_frames_next();
            if self.pending.len() < need * CHANNELS {
                break;
            }
            let out_frames = self.out.len() / CHANNELS;
            let processed = {
                let Ok(inp) = InterleavedSlice::new(&self.pending[..need * CHANNELS], CHANNELS, need) else {
                    break;
                };
                let Ok(mut outp) = InterleavedSlice::new_mut(&mut self.out[..], CHANNELS, out_frames) else {
                    break;
                };
                inner.process_into_buffer(&inp, &mut outp, None)
            };
            match processed {
                Ok((used, produced)) => {
                    output.extend_from_slice(&self.out[..produced * CHANNELS]);
                    self.pending.drain(..used * CHANNELS);
                }
                Err(e) => {
                    log::warn!("resampler error: {e}");
                    self.pending.clear();
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_rate() {
        let mut r = Resampler::new(32_000.0, 48_000.0);
        let input: Vec<f32> = (0..32_000 * 2).map(|i| ((i / 2) as f32 * 0.01).sin()).collect();
        let mut out = Vec::new();
        for chunk in input.chunks(534 * 2) {
            r.process(chunk, 1.0, &mut out);
        }
        let frames = out.len() / 2;
        // One second in → about one second out (minus buffering).
        assert!((46_000..=48_500).contains(&frames), "{frames}");
    }
}
