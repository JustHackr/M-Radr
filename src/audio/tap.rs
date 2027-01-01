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
/// Keep a sample this loud at most: a decoder glitch shouldn't explode the FFT.
const SAMPLE_LIMIT: f32 = 8.0;

/// Finite audio in `-SAMPLE_LIMIT..=SAMPLE_LIMIT`. NaN, Inf, and wild peaks become silence
/// or a clipped peak so one bad frame can't poison the visualizer.
#[inline]
pub fn sanitize_sample(s: f32) -> f32 {
    if s.is_finite() { s.clamp(-SAMPLE_LIMIT, SAMPLE_LIMIT) } else { 0.0 }
}

/// A 0..1 meter value, or 0 if it isn't a finite number.
#[inline]
pub fn finite01(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}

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
        self.buf[idx].store(sanitize_sample(mono).to_bits(), Ordering::Relaxed);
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
            *slot = sanitize_sample(f32::from_bits(self.buf[idx].load(Ordering::Relaxed)));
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

impl AudioFeatures {
    /// Drop NaN/Inf and clamp every meter to `0.0..=1.0`.
    pub fn sanitized(mut self) -> Self {
        self.bass = finite01(self.bass);
        self.mid = finite01(self.mid);
        self.treble = finite01(self.treble);
        self.energy = finite01(self.energy);
        for b in &mut self.bands {
            *b = finite01(*b);
        }
        self
    }

    /// True while a pause or silence fade still has something to draw.
    pub fn alive(&self) -> bool {
        self.energy > 0.012 || self.bass > 0.012 || self.bands.iter().any(|&b| b > 0.012)
    }
}

/// UI-owned `rustfft` analyzer draining 2048 samples from `PcmTap`, applying a Hann
/// window, and computing smoothed bass/mid/treble/RMS energy plus 32 logarithmic bins.
pub struct VisualizerAnalyzer {
    fft: Arc<dyn Fft<f32>>,
    window: [f32; TAP_SIZE],
    raw: [f32; TAP_SIZE],
    spectrum: Vec<Complex<f32>>,
    mag: [f32; TAP_SIZE / 2 + 1],
    scratch: Vec<Complex<f32>>,
    features: AudioFeatures,
    last_pos: u64,
    last_ui_time: Option<f64>,
    track_hash: u64,
}

impl Default for VisualizerAnalyzer {
    fn default() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(TAP_SIZE);
        let scratch = vec![Complex::new(0.0, 0.0); fft.get_inplace_scratch_len()];
        // Periodic Hann: TAP_SIZE, so the last sample isn't a duplicate of the first.
        let window = std::array::from_fn(|i| 0.5 * (1.0 - (TAU * i as f32 / TAP_SIZE as f32).cos()));
        Self {
            fft,
            window,
            raw: [0.0; TAP_SIZE],
            spectrum: vec![Complex::new(0.0, 0.0); TAP_SIZE],
            mag: [0.0; TAP_SIZE / 2 + 1],
            scratch,
            features: AudioFeatures::default(),
            last_pos: 0,
            last_ui_time: None,
            track_hash: 0,
        }
    }
}

impl VisualizerAnalyzer {
    /// Drain the latest PCM window when active, apply a Hann window, run `rustfft`,
    /// and update smoothed [`AudioFeatures`]. Decays smoothly to zero when paused.
    #[cfg(test)]
    pub fn update(&mut self, tap: &PcmTap, dt: f32, active: bool) -> AudioFeatures {
        self.update_at(tap, dt, active, None)
    }

    /// Same as [`Self::update`], but a second call in the same UI frame (`ui_time`)
    /// returns the features already computed so Pioneer VFD and Now Playing don't
    /// advance the envelopes twice.
    pub fn update_at(&mut self, tap: &PcmTap, dt: f32, active: bool, ui_time: Option<f64>) -> AudioFeatures {
        if let Some(t) = ui_time {
            if self.last_ui_time == Some(t) {
                return self.features.clone();
            }
            self.last_ui_time = Some(t);
        }

        let dt = if dt.is_finite() { dt.clamp(1.0 / 240.0, 0.1) } else { 1.0 / 60.0 };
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
            let s = sanitize_sample(self.raw[i]);
            self.raw[i] = s;
            rms_acc += s * s;
            self.spectrum[i] = Complex::new(s * self.window[i], 0.0);
        }
        let rms = (rms_acc / TAP_SIZE as f32).sqrt();
        let rms_db = 20.0 * rms.max(1e-6).log10();
        let target_energy = finite01((rms_db + FLOOR_DB) / FLOOR_DB);

        self.fft.process_with_scratch(&mut self.spectrum, &mut self.scratch);

        // Coherent gain compensation for complex FFT + Hann window (~0.5 * 0.5 = 0.25)
        let norm = 4.0 / TAP_SIZE as f32;
        let nyquist = TAP_SIZE / 2;
        self.mag[0] = self.spectrum[0].re.abs() * norm;
        for (bin, slot) in self.mag.iter_mut().enumerate().take(nyquist + 1).skip(1) {
            let c = self.spectrum[bin];
            *slot = (c.re * c.re + c.im * c.im).sqrt() * norm;
        }

        let bin_hz = rate as f32 / TAP_SIZE as f32;
        let min_hz = MIN_HZ.max(bin_hz);
        let max_hz = MAX_HZ.min(rate as f32 * 0.48).max(min_hz * 2.0);
        let ratio = (max_hz / min_hz).max(1.01);

        let attack = 1.0 - (-dt * 32.0).exp();
        let release = 1.0 - (-dt * 7.4).exp();

        for i in 0..BAND_COUNT {
            let f0 = min_hz * ratio.powf(i as f32 / BAND_COUNT as f32);
            let f1 = min_hz * ratio.powf((i + 1) as f32 / BAND_COUNT as f32);
            let centre = (f0 * f1).sqrt();
            let val = band_level(&self.mag, bin_hz, f0, f1, perceptual_tilt(centre));
            let slot = &mut self.features.bands[i];
            let k = if val > *slot { attack } else { release };
            *slot = finite01(*slot + (val - *slot) * k);
        }

        let bass_raw = band_level(&self.mag, bin_hz, 20.0, 150.0, 1.0);
        let mid_raw = band_level(&self.mag, bin_hz, 150.0, 2_000.0, 1.15);
        let treble_raw = band_level(&self.mag, bin_hz, 2_000.0, max_hz.max(2_200.0), 1.45);

        self.features.bass = smooth(self.features.bass, bass_raw, attack, release);
        self.features.mid = smooth(self.features.mid, mid_raw, attack, release);
        self.features.treble = smooth(self.features.treble, treble_raw, attack, release);
        self.features.energy = smooth(self.features.energy, target_energy, attack, release);
        self.features.clone()
    }

    /// Drop the last song's spectrum so a skip doesn't keep its bars.
    pub fn reset(&mut self) {
        self.features = AudioFeatures::default();
        self.last_pos = 0;
        self.raw = [0.0; TAP_SIZE];
        self.mag = [0.0; TAP_SIZE / 2 + 1];
        self.last_ui_time = None;
        self.track_hash = 0;
    }

    /// Reset when the playing song changes.
    pub fn follow_track(&mut self, hash: u64) {
        if hash != 0 && hash != self.track_hash {
            self.reset();
            self.track_hash = hash;
        }
    }

    fn decay_only(&mut self, dt: f32) {
        let release = 1.0 - (-dt * 6.2).exp();
        let keep = 1.0 - release;
        for b in &mut self.features.bands {
            *b = finite01(*b * keep);
        }
        self.features.bass = finite01(self.features.bass * keep);
        self.features.mid = finite01(self.features.mid * keep);
        self.features.treble = finite01(self.features.treble * keep);
        self.features.energy = finite01(self.features.energy * keep);
    }
}

/// Log-spaced band edges in Hz, low to high, for tests and drawing.
#[cfg(test)]
pub fn band_edges(rate: u32, index: usize) -> (f32, f32) {
    let rate = rate.max(8_000) as f32;
    let bin_hz = rate / TAP_SIZE as f32;
    let min_hz = MIN_HZ.max(bin_hz);
    let max_hz = MAX_HZ.min(rate * 0.48).max(min_hz * 2.0);
    let ratio = (max_hz / min_hz).max(1.01);
    let i = index.min(BAND_COUNT - 1);
    let f0 = min_hz * ratio.powf(i as f32 / BAND_COUNT as f32);
    let f1 = min_hz * ratio.powf((i + 1) as f32 / BAND_COUNT as f32);
    (f0, f1)
}

/// Mild high-frequency lift so hats still show, without letting them swamp the bass.
fn perceptual_tilt(hz: f32) -> f32 {
    (hz.max(20.0) / 700.0).powf(0.18).clamp(0.82, 1.55)
}

/// RMS of the magnitude spectrum between `f_lo` and `f_hi`, with fractional-bin edges
/// so the lowest log bands don't all collapse onto the same FFT bin.
fn band_level(mag: &[f32], bin_hz: f32, f_lo: f32, f_hi: f32, tilt: f32) -> f32 {
    if !(bin_hz.is_finite() && bin_hz > 0.0 && f_lo.is_finite() && f_hi.is_finite()) {
        return 0.0;
    }
    let nyquist = mag.len().saturating_sub(1) as f32;
    let x0 = (f_lo / bin_hz).clamp(1.0, (nyquist - 0.5).max(1.0));
    let x1 = (f_hi / bin_hz).clamp(x0 + 0.35, nyquist);
    let mut sum_sq = 0.0f32;
    let mut weight = 0.0f32;
    let start = x0.floor() as usize;
    let end = (x1.ceil() as usize).min(mag.len() - 1);
    for (bin, &m) in mag.iter().enumerate().take(end + 1).skip(start) {
        let left = bin as f32;
        let right = left + 1.0;
        let overlap = (right.min(x1) - left.max(x0)).max(0.0);
        if overlap <= 0.0 {
            continue;
        }
        if m.is_finite() {
            sum_sq += m * m * overlap;
            weight += overlap;
        }
    }
    if weight <= 1e-6 {
        return 0.0;
    }
    let mag_rms = (sum_sq / weight).sqrt();
    let db = 20.0 * (mag_rms * tilt).max(1e-6).log10();
    finite01((db + FLOOR_DB) / FLOOR_DB)
}

#[inline]
fn smooth(cur: f32, target: f32, attack: f32, release: f32) -> f32 {
    let cur = finite01(cur);
    let target = finite01(target);
    let k = if target > cur { attack } else { release };
    finite01(cur + (target - cur) * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill_tone(tap: &PcmTap, hz: f32, amp: f32, rate: u32) {
        tap.set_sample_rate(rate);
        for i in 0..TAP_SIZE {
            let t = i as f32 / rate as f32;
            tap.push_frame((TAU * hz * t).sin() * amp);
        }
    }

    #[test]
    fn tap_ring_reads_latest_samples() {
        let tap = PcmTap::default();
        tap.set_sample_rate(44_100);
        for i in 0..3000 {
            tap.push_frame((i % 17) as f32 * 0.1);
        }
        let mut out = [0.0; TAP_SIZE];
        let (rate, pos) = tap.snapshot(&mut out);
        assert_eq!(rate, 44_100);
        assert_eq!(pos, 3000);
        assert_eq!(out[0], ((3000 - TAP_SIZE) % 17) as f32 * 0.1);
        assert_eq!(out[TAP_SIZE - 1], (2999 % 17) as f32 * 0.1);
    }

    #[test]
    fn nan_and_inf_samples_become_silence() {
        let tap = PcmTap::default();
        tap.push_frame(f32::NAN);
        tap.push_frame(f32::INFINITY);
        tap.push_frame(f32::NEG_INFINITY);
        tap.push_frame(0.25);
        let mut out = [1.0; TAP_SIZE];
        tap.snapshot(&mut out);
        assert!(out.iter().all(|s| s.is_finite()));
        assert_eq!(out[TAP_SIZE - 1], 0.25);
        assert_eq!(out[TAP_SIZE - 2], 0.0);
    }

    #[test]
    fn fft_analyzer_separates_bass_and_treble() {
        let tap = PcmTap::default();
        fill_tone(&tap, 80.0, 0.7, 48_000);
        let mut analyzer = VisualizerAnalyzer::default();
        let low = analyzer.update(&tap, 0.05, true);
        assert!(low.bass > low.treble * 2.0, "bass={} treble={}", low.bass, low.treble);
        assert!(low.energy > 0.4);
        assert!(low.bands.iter().all(|&b| (0.0..=1.0).contains(&b)));
    }

    #[test]
    fn treble_tone_lights_high_bands() {
        let tap = PcmTap::default();
        fill_tone(&tap, 8_000.0, 0.7, 48_000);
        let mut analyzer = VisualizerAnalyzer::default();
        let high = analyzer.update(&tap, 0.05, true);
        assert!(high.treble > high.bass * 1.4, "bass={} treble={}", high.bass, high.treble);
        let low_avg: f32 = high.bands[..8].iter().sum::<f32>() / 8.0;
        let high_avg: f32 = high.bands[24..].iter().sum::<f32>() / 8.0;
        assert!(high_avg > low_avg, "low={low_avg} high={high_avg} bands={:?}", high.bands);
    }

    #[test]
    fn log_bands_are_strictly_increasing() {
        let mut prev = 0.0;
        for i in 0..BAND_COUNT {
            let (f0, f1) = band_edges(48_000, i);
            assert!(f1 > f0, "band {i}: {f0}..{f1}");
            assert!(f0 >= prev - 0.01, "band {i} starts before the previous end");
            prev = f1;
        }
        let (first0, _) = band_edges(48_000, 0);
        let (_, last1) = band_edges(48_000, BAND_COUNT - 1);
        assert!(first0 >= 20.0);
        assert!(last1 <= 16_000.0 * 1.01);
    }

    #[test]
    fn silence_stays_empty_and_finite() {
        let tap = PcmTap::default();
        tap.set_sample_rate(48_000);
        for _ in 0..TAP_SIZE {
            tap.push_frame(0.0);
        }
        let mut analyzer = VisualizerAnalyzer::default();
        let silent = analyzer.update(&tap, 0.016, true);
        assert!(silent.energy < 0.05);
        assert!(silent.bands.iter().all(|&b| b < 0.05 && b.is_finite()));
    }

    #[test]
    fn pause_decays_and_reset_clears() {
        let tap = PcmTap::default();
        fill_tone(&tap, 80.0, 0.8, 48_000);
        let mut analyzer = VisualizerAnalyzer::default();
        let loud = analyzer.update(&tap, 0.05, true);
        assert!(loud.energy > 0.3);
        let mut faded = loud;
        for _ in 0..24 {
            faded = analyzer.update(&tap, 0.04, false);
        }
        assert!(faded.energy < 0.08, "energy={}", faded.energy);
        analyzer.reset();
        let cleared = analyzer.update(&tap, 0.016, false);
        assert_eq!(cleared.energy, 0.0);
        assert!(cleared.bands.iter().all(|&b| b == 0.0));
    }

    #[test]
    fn same_ui_frame_does_not_advance_twice() {
        let tap = PcmTap::default();
        fill_tone(&tap, 80.0, 0.7, 48_000);
        let mut analyzer = VisualizerAnalyzer::default();
        let a = analyzer.update_at(&tap, 0.05, true, Some(1.25));
        let b = analyzer.update_at(&tap, 0.05, true, Some(1.25));
        assert_eq!(a.energy, b.energy);
        assert_eq!(a.bands, b.bands);
    }

    #[test]
    fn nan_features_sanitize_to_zero() {
        let dirty = AudioFeatures { bass: f32::NAN, mid: f32::INFINITY, treble: -4.0, energy: f32::NAN, bands: [f32::NAN; BAND_COUNT] }.sanitized();
        assert_eq!(dirty.bass, 0.0);
        assert_eq!(dirty.mid, 0.0);
        assert_eq!(dirty.treble, 0.0);
        assert_eq!(dirty.energy, 0.0);
        assert!(dirty.bands.iter().all(|&b| b == 0.0));
        assert!(!dirty.alive());
        assert_eq!(AudioFeatures { energy: 1.7, ..Default::default() }.sanitized().energy, 1.0);
    }
}
