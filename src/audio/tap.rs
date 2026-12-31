//! Lock-free audio PCM ring buffer tap and per-frame 32-band `rustfft` analyzer for
//! Nintendo 3DS Sound-inspired full-screen visualizers.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

pub const TAP_SIZE: usize = 2048;
pub const BAND_COUNT: usize = 32;
const MIN_HZ: f32 = 20.0;
const MAX_HZ: f32 = 16_000.0;
const FLOOR_DB: f32 = 60.0;

/// Lock-free single-producer / UI-consumer ring buffer storing recent mono PCM samples
/// pushed from the audio device's `Bridge` thread without locking or allocations.
pub struct PcmTap {
    buf: Box<[AtomicU32; TAP_SIZE]>,
    write_pos: AtomicU64,
    sample_rate: AtomicU32,
    enabled: AtomicBool,
}

impl Default for PcmTap {
    fn default() -> Self {
        Self {
            buf: vec![0; TAP_SIZE]
                .into_iter()
                .map(AtomicU32::new)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap_or_else(|_| unreachable!()),
            write_pos: AtomicU64::new(0),
            sample_rate: AtomicU32::new(48_000),
            enabled: AtomicBool::new(false),
        }
    }
}

impl PcmTap {
    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_sample_rate(&self, rate: u32) {
        self.sample_rate.store(rate.max(8_000), Ordering::Relaxed);
    }

    /// Push one mono frame from the real-time audio thread (lock-free).
    #[inline]
    pub fn push_frame(&self, mono: f32) {
        let pos = self.write_pos.load(Ordering::Relaxed);
        let idx = (pos as usize) & (TAP_SIZE - 1);
        self.buf[idx].store(mono.to_bits(), Ordering::Relaxed);
        self.write_pos.store(pos.wrapping_add(1), Ordering::Release);
    }

    /// Copy the latest `TAP_SIZE` chronological mono samples into `out`.
    /// Returns `(sample_rate, write_pos)`.
    pub fn snapshot(&self, out: &mut [f32; TAP_SIZE]) -> (u32, u64) {
        let pos = self.write_pos.load(Ordering::Acquire);
        let rate = self.sample_rate.load(Ordering::Relaxed).max(8_000);
        let start = pos.wrapping_sub(TAP_SIZE as u64);
        for (i, slot) in out.iter_mut().enumerate() {
            let idx = ((start.wrapping_add(i as u64)) as usize) & (TAP_SIZE - 1);
            *slot = f32::from_bits(self.buf[idx].load(Ordering::Relaxed));
        }
        (rate, pos)
    }
}

/// Smoothed audio features fed into [`crate::ui::visualizer_3ds::Retro3DSVisualizer`].
#[derive(Clone, Debug, Default)]
pub struct AudioFeatures {
    /// 20–150 Hz normalized level (`0.0..=1.0`).
    pub bass: f32,
    /// 150 Hz–2 kHz normalized level (`0.0..=1.0`).
    pub mid: f32,
    /// 2–16 kHz normalized level (`0.0..=1.0`).
    pub treble: f32,
    /// Frame RMS loudness (`0.0..=1.0`).
    pub energy: f32,
    /// 32 logarithmic FFT bins normalized to `0.0..=1.0`.
    pub bands: [f32; BAND_COUNT],
}

/// UI-owned `rustfft` analyzer draining 2048 samples from `PcmTap`, applying a Hann
/// window, and computing smoothed bass/mid/treble/RMS energy plus 32 logarithmic bins.
pub struct VisualizerAnalyzer {
    fft: Arc<dyn Fft<f32>>,
    window: [f32; TAP_SIZE],
    raw: [f32; TAP_SIZE],
    spectrum: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    features: AudioFeatures,
    last_pos: u64,
}

impl Default for VisualizerAnalyzer {
    fn default() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(TAP_SIZE);
        let scratch = vec![Complex::new(0.0, 0.0); fft.get_inplace_scratch_len()];
        let window = std::array::from_fn(|i| 0.5 * (1.0 - (TAU * i as f32 / (TAP_SIZE - 1) as f32).cos()));
        Self {
            fft,
            window,
            raw: [0.0; TAP_SIZE],
            spectrum: vec![Complex::new(0.0, 0.0); TAP_SIZE],
            scratch,
            features: AudioFeatures::default(),
            last_pos: 0,
        }
    }
}

impl VisualizerAnalyzer {
    /// Drain the latest PCM window when active, apply a Hann window, run `rustfft`,
    /// and update smoothed [`AudioFeatures`]. Decays smoothly to zero when paused.
    pub fn update(&mut self, tap: &PcmTap, dt: f32, active: bool) -> AudioFeatures {
        let dt = dt.clamp(1.0 / 240.0, 0.1);
        if !active {
            self.decay_only(dt);
            return self.features.clone();
        }

        let (rate, pos) = tap.snapshot(&mut self.raw);
        if pos == self.last_pos && pos != 0 {
            self.decay_only(dt);
            return self.features.clone();
        }
        self.last_pos = pos;

        let mut rms_acc = 0.0f32;
        for i in 0..TAP_SIZE {
            let s = self.raw[i];
            rms_acc += s * s;
            self.spectrum[i] = Complex::new(s * self.window[i], 0.0);
        }
        let rms = (rms_acc / TAP_SIZE as f32).sqrt();
        let rms_db = 20.0 * rms.max(1e-6).log10();
        let target_energy = ((rms_db + FLOOR_DB) / FLOOR_DB).clamp(0.0, 1.0);

        self.fft.process_with_scratch(&mut self.spectrum, &mut self.scratch);

        // Coherent gain compensation for complex FFT + Hann window (~0.5 * 0.5 = 0.25)
        let norm = 4.0 / TAP_SIZE as f32;
        let nyquist = TAP_SIZE / 2;
        let bin_hz = rate as f32 / TAP_SIZE as f32;
        let max_hz = MAX_HZ.min(rate as f32 * 0.48);
        let ratio = max_hz / MIN_HZ;

        let attack = 1.0 - (-dt * 28.0).exp();
        let release = 1.0 - (-dt * 9.5).exp();

        let band_rms_db = |f_lo: f32, f_hi: f32, tilt: f32| -> f32 {
            let b0 = ((f_lo / bin_hz).floor() as usize).clamp(1, nyquist - 1);
            let b1 = ((f_hi / bin_hz).ceil() as usize).clamp(b0 + 1, nyquist);
            let mut sum_sq = 0.0f32;
            for c in &self.spectrum[b0..b1] {
                let mag = (c.re * c.re + c.im * c.im).sqrt() * norm;
                sum_sq += mag * mag;
            }
            let mag_rms = (sum_sq / (b1 - b0) as f32).sqrt();
            let db = 20.0 * (mag_rms * tilt).max(1e-6).log10();
            ((db + FLOOR_DB) / FLOOR_DB).clamp(0.0, 1.0)
        };

        for (i, slot) in self.features.bands.iter_mut().enumerate() {
            let f0 = MIN_HZ * ratio.powf(i as f32 / BAND_COUNT as f32);
            let f1 = MIN_HZ * ratio.powf((i + 1) as f32 / BAND_COUNT as f32);
            let tilt = 1.0 + (i as f32 / BAND_COUNT as f32) * 1.4;
            let val = band_rms_db(f0, f1, tilt);
            let k = if val > *slot { attack } else { release };
            *slot = (*slot + (val - *slot) * k).clamp(0.0, 1.0);
        }

        let bass_raw = band_rms_db(20.0, 150.0, 1.0);
        let mid_raw = band_rms_db(150.0, 2_000.0, 1.4);
        let treble_raw = band_rms_db(2_000.0, max_hz.max(2_200.0), 2.2);

        self.features.bass = smooth(self.features.bass, bass_raw, attack, release);
        self.features.mid = smooth(self.features.mid, mid_raw, attack, release);
        self.features.treble = smooth(self.features.treble, treble_raw, attack, release);
        self.features.energy = smooth(self.features.energy, target_energy, attack, release);
        self.features.clone()
    }

    fn decay_only(&mut self, dt: f32) {
        let release = 1.0 - (-dt * 8.0).exp();
        for b in &mut self.features.bands {
            *b *= 1.0 - release;
        }
        self.features.bass *= 1.0 - release;
        self.features.mid *= 1.0 - release;
        self.features.treble *= 1.0 - release;
        self.features.energy *= 1.0 - release;
    }
}

#[inline]
fn smooth(cur: f32, target: f32, attack: f32, release: f32) -> f32 {
    let k = if target > cur { attack } else { release };
    (cur + (target - cur) * k).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tap_ring_reads_latest_samples() {
        let tap = PcmTap::default();
        tap.set_sample_rate(44_100);
        for i in 0..3000 {
            tap.push_frame(i as f32);
        }
        let mut out = [0.0; TAP_SIZE];
        let (rate, pos) = tap.snapshot(&mut out);
        assert_eq!(rate, 44_100);
        assert_eq!(pos, 3000);
        assert_eq!(out[0], (3000 - TAP_SIZE) as f32);
        assert_eq!(out[TAP_SIZE - 1], 2999.0);
    }

    #[test]
    fn fft_analyzer_separates_bass_and_treble() {
        let tap = PcmTap::default();
        tap.set_sample_rate(48_000);
        for i in 0..TAP_SIZE {
            let t = i as f32 / 48_000.0;
            tap.push_frame((TAU * 80.0 * t).sin() * 0.7);
        }
        let mut analyzer = VisualizerAnalyzer::default();
        let low = analyzer.update(&tap, 0.05, true);
        assert!(low.bass > low.treble * 2.0, "bass={} treble={}", low.bass, low.treble);
        assert!(low.energy > 0.4);
        assert!(low.bands.iter().all(|&b| (0.0..=1.0).contains(&b)));
    }
}
