//! Per-source time-varying transition DSP (gain, 3-band EQ, and LP/HP filter sweeps)
//! driven by `TrackCurves` inside `Meter<S>` and transition previews.

use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

use crate::mix::{FilterMode, TrackCurves, cutoff_hz_from_norm};

const BLOCK: u32 = 32;
const NOT_DENORMAL: f64 = 1e-20;

const LOW_HZ: f64 = 100.0;
const MID_HZ: f64 = 1000.0;
const MID_Q: f64 = 0.8;
const HIGH_HZ: f64 = 8000.0;
const SWEEP_Q: f64 = FRAC_1_SQRT_2;

#[derive(Clone)]
struct Biquad {
    coefs: [f64; 5],
    state: Vec<[f64; 2]>,
    active: bool,
}

impl Biquad {
    fn new(channels: usize) -> Self {
        Self {
            coefs: [1.0, 0.0, 0.0, 0.0, 0.0],
            state: vec![[0.0; 2]; channels.max(1)],
            active: false,
        }
    }

    fn set_identity(&mut self) {
        self.coefs = [1.0, 0.0, 0.0, 0.0, 0.0];
        if self.state.iter().flatten().all(|d| d.abs() < 1e-7) {
            self.state.fill([0.0; 2]);
            self.active = false;
        }
    }

    fn design_low_shelf(&mut self, db: f32, rate: f64) {
        if db.abs() < 0.05 || LOW_HZ >= rate * 0.45 {
            self.set_identity();
            return;
        }
        let a = 10f64.powf(db as f64 / 40.0);
        let (sin, cos) = (TAU * LOW_HZ / rate).sin_cos();
        let slope = 2.0 * a.sqrt() * sin * FRAC_1_SQRT_2;
        let (up, down) = (a + 1.0, a - 1.0);
        let a0 = up + down * cos + slope;
        self.coefs = [
            a * (up - down * cos + slope),
            2.0 * a * (down - up * cos),
            a * (up - down * cos - slope),
            -2.0 * (down + up * cos),
            up + down * cos - slope,
        ]
        .map(|c| c / a0);
        self.active = true;
    }

    fn design_high_shelf(&mut self, db: f32, rate: f64) {
        if db.abs() < 0.05 || HIGH_HZ >= rate * 0.45 {
            self.set_identity();
            return;
        }
        let a = 10f64.powf(db as f64 / 40.0);
        let (sin, cos) = (TAU * HIGH_HZ / rate).sin_cos();
        let slope = 2.0 * a.sqrt() * sin * FRAC_1_SQRT_2;
        let (up, down) = (a + 1.0, a - 1.0);
        let a0 = up - down * cos + slope;
        self.coefs = [
            a * (up + down * cos + slope),
            -2.0 * a * (down + up * cos),
            a * (up + down * cos - slope),
            2.0 * (down - up * cos),
            up - down * cos - slope,
        ]
        .map(|c| c / a0);
        self.active = true;
    }

    fn design_peaking(&mut self, hz: f64, q: f64, db: f32, rate: f64) {
        if db.abs() < 0.05 || hz >= rate * 0.45 {
            self.set_identity();
            return;
        }
        let a = 10f64.powf(db as f64 / 40.0);
        let w0 = 2.0 * PI * hz / rate;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha / a;
        self.coefs = [
            (1.0 + alpha * a) / a0,
            -2.0 * cos / a0,
            (1.0 - alpha * a) / a0,
            -2.0 * cos / a0,
            (1.0 - alpha / a) / a0,
        ];
        self.active = true;
    }

    fn design_low_pass(&mut self, hz: f64, rate: f64) {
        let ceiling = (rate * 0.44).min(19_000.0);
        if hz >= ceiling {
            self.set_identity();
            return;
        }
        let hz = hz.clamp(25.0, rate * 0.45);
        let w0 = TAU * hz / rate;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * SWEEP_Q);
        let a0 = 1.0 + alpha;
        self.coefs = [
            ((1.0 - cos) * 0.5) / a0,
            (1.0 - cos) / a0,
            ((1.0 - cos) * 0.5) / a0,
            (-2.0 * cos) / a0,
            (1.0 - alpha) / a0,
        ];
        self.active = true;
    }

    fn design_high_pass(&mut self, hz: f64, rate: f64) {
        if hz <= 25.0 {
            self.set_identity();
            return;
        }
        let hz = hz.clamp(20.0, rate * 0.45);
        let w0 = TAU * hz / rate;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * SWEEP_Q);
        let a0 = 1.0 + alpha;
        self.coefs = [
            ((1.0 + cos) * 0.5) / a0,
            -(1.0 + cos) / a0,
            ((1.0 + cos) * 0.5) / a0,
            (-2.0 * cos) / a0,
            (1.0 - alpha) / a0,
        ];
        self.active = true;
    }

    #[inline]
    fn process(&mut self, x: f64, channel: usize) -> f64 {
        if !self.active {
            return x;
        }
        let d = &mut self.state[channel];
        let [b0, b1, b2, a1, a2] = self.coefs;
        let x = x + NOT_DENORMAL;
        let y = b0 * x + d[0];
        *d = [b1 * x - a1 * y + d[1], b2 * x - a2 * y];
        y
    }
}

/// Time-interpolated per-track transition processor (gain + 3-band EQ + LP/HP filter sweep).
#[derive(Clone)]
pub struct TransitionDsp {
    rate: f64,
    block_pos: u32,
    gain: f32,
    low: Biquad,
    mid: Biquad,
    high: Biquad,
    sweep: Biquad,
}

impl TransitionDsp {
    pub fn new(rate: u32, channels: u16) -> Self {
        let ch = channels.max(1) as usize;
        Self {
            rate: rate.max(1) as f64,
            block_pos: 0,
            gain: 1.0,
            low: Biquad::new(ch),
            mid: Biquad::new(ch),
            high: Biquad::new(ch),
            sweep: Biquad::new(ch),
        }
    }

    fn update_block(&mut self, t: f32, curves: &TrackCurves) {
        self.gain = curves.eval_volume(t);
        let [lo, mid, hi] = curves.eval_eq(t);
        self.low.design_low_shelf(lo, self.rate);
        self.mid.design_peaking(MID_HZ, MID_Q, mid, self.rate);
        self.high.design_high_shelf(hi, self.rate);
        let fc_hz = cutoff_hz_from_norm(curves.eval_filter_norm(t));
        match curves.filter_mode {
            FilterMode::Bypass => self.sweep.set_identity(),
            FilterMode::LowPass => self.sweep.design_low_pass(fc_hz, self.rate),
            FilterMode::HighPass => self.sweep.design_high_pass(fc_hz, self.rate),
        }
    }

    /// Process one interleaved sample for `channel` at normalized transition progress `t` in `0.0..=1.0`.
    pub fn process_sample(&mut self, sample: f32, channel: usize, t: f32, curves: &TrackCurves) -> f32 {
        if channel == 0 {
            if self.block_pos == 0 {
                self.update_block(t, curves);
            }
            self.block_pos = (self.block_pos + 1) % BLOCK;
        }
        let mut x = (sample * self.gain) as f64;
        x = self.low.process(x, channel);
        x = self.mid.process(x, channel);
        x = self.high.process(x, channel);
        x = self.sweep.process(x, channel);
        x as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mix::CurvePoint;

    #[test]
    fn volume_and_filter_attenuate_high_frequencies_in_lowpass() {
        let rate = 48_000;
        let mut dsp = TransitionDsp::new(rate, 1);
        let mut curves = TrackCurves::flat_full(FilterMode::LowPass);
        curves.filter_cutoff = vec![CurvePoint::new(0.0, 0.15), CurvePoint::new(1.0, 0.15)];
        // Feed 10 kHz tone; cutoff ~56 Hz should heavily attenuate it.
        let mut energy = 0.0f32;
        for i in 0..4800 {
            let s = (i as f32 * std::f32::consts::TAU * 10_000.0 / rate as f32).sin();
            let y = dsp.process_sample(s, 0, 0.5, &curves);
            if i > 1000 {
                energy += y * y;
            }
        }
        assert!(energy / 3800.0 < 0.01);
    }
}
