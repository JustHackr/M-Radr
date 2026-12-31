//! Lightweight tempo (BPM), musical key (Camelot + tonic), and edge RMS envelope
//! extraction over prefetched `Shared` buffers or downloaded audio files.

use std::f32::consts::TAU;
use std::sync::Arc;

use realfft::RealFftPlanner;
use rodio::Source;

use crate::mix::TrackAudioMeta;
use crate::stream::{self, Shared};

const FFT_SIZE: usize = 2048;
const HOP_SIZE: usize = 512;
/// Analyze up to 45 seconds per track to keep CPU/latency low on prefetched buffers.
const MAX_ANALYZE_SECS: usize = 45;
const EDGE_BARS: usize = 48;
const EDGE_SECS: usize = 16;

/// Krumhansl-Schmuckler tonal profiles (C..B).
const MAJOR_PROFILE: [f32; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
const MINOR_PROFILE: [f32; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];

const KEY_NAMES_MAJOR: [&str; 12] = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
const KEY_NAMES_MINOR: [&str; 12] = ["Cm", "C#m", "Dm", "Ebm", "Em", "Fm", "F#m", "Gm", "G#m", "Am", "Bbm", "Bm"];

const CAMELOT_MAJOR: [&str; 12] = ["8B", "3B", "10B", "5B", "12B", "7B", "2B", "9B", "4B", "11B", "6B", "1B"];
const CAMELOT_MINOR: [&str; 12] = ["5A", "12A", "7A", "2A", "9A", "4A", "11A", "6A", "1A", "8A", "3A", "10A"];

/// Analyze a prefetched or in-memory `Shared` stream buffer.
pub fn analyze_shared(shared: Arc<Shared>) -> anyhow::Result<TrackAudioMeta> {
    anyhow::ensure!(!shared.is_live(), "live stream cannot be analyzed");
    let source = if shared.is_complete() {
        stream::decoder_in_memory(shared)?
    } else {
        stream::decoder(shared, false)?
    };
    Ok(analyze_source(source))
}

/// Computes BPM, key, and compact intro/outro RMS envelopes from any `rodio::Source`.
pub fn analyze_source<S: Source<Item = rodio::Sample>>(mut source: S) -> TrackAudioMeta {
    let rate = source.sample_rate().get().max(1);
    let ch = source.channels().get().max(1) as usize;
    let total_est_frames = source
        .total_duration()
        .map(|d| (d.as_secs_f64() * rate as f64) as usize)
        .unwrap_or(rate as usize * 180);

    // Collect mono samples: first `MAX_ANALYZE_SECS` for BPM/key + intro envelope, plus
    // a rolling ring for the outro envelope when the whole track is available.
    let max_head_frames = rate as usize * MAX_ANALYZE_SECS;
    let edge_frames = rate as usize * EDGE_SECS;
    let mut head_mono = Vec::with_capacity(max_head_frames.min(total_est_frames));
    let mut tail_ring = vec![0.0f32; edge_frames];
    let mut tail_written = 0usize;

    let mut frame_idx = 0usize;
    'outer: loop {
        let mut sum = 0.0f32;
        for _ in 0..ch {
            let Some(s) = source.next() else {
                break 'outer;
            };
            sum += s;
        }
        let mono = sum / ch as f32;
        if head_mono.len() < max_head_frames {
            head_mono.push(mono);
        }
        if !tail_ring.is_empty() {
            tail_ring[tail_written % edge_frames] = mono;
            tail_written += 1;
        }
        frame_idx += 1;
        // Stop early on huge streams/podcasts so background analysis stays bounded.
        if frame_idx >= rate as usize * 12 * 60 {
            break;
        }
    }

    if head_mono.len() < FFT_SIZE * 4 {
        return TrackAudioMeta::default();
    }

    let (bpm, key, camelot) = analyze_pcm(&head_mono, rate);

    let intro_slice = &head_mono[..head_mono.len().min(edge_frames)];
    let intro_env = downsample_rms(intro_slice, EDGE_BARS);

    let outro_samples = if tail_written >= edge_frames {
        let start = tail_written % edge_frames;
        let mut linear = Vec::with_capacity(edge_frames);
        linear.extend_from_slice(&tail_ring[start..]);
        linear.extend_from_slice(&tail_ring[..start]);
        linear
    } else {
        tail_ring[..tail_written].to_vec()
    };
    let outro_env = downsample_rms(&outro_samples, EDGE_BARS);

    TrackAudioMeta {
        bpm,
        key: key.map(str::to_owned),
        camelot: camelot.map(str::to_owned),
        intro_env,
        outro_env,
    }
}

fn analyze_pcm(mono: &[f32], rate: u32) -> (Option<f32>, Option<&'static str>, Option<&'static str>) {
    let mut planner = RealFftPlanner::<f32>::new();
    let r2c = planner.plan_fft_forward(FFT_SIZE);
    let mut input = vec![0.0f32; FFT_SIZE];
    let mut spectrum = r2c.make_output_vec();
    let window: Vec<f32> = (0..FFT_SIZE)
        .map(|i| 0.5 * (1.0 - (TAU * i as f32 / (FFT_SIZE - 1) as f32).cos()))
        .collect();

    let n_bins = spectrum.len();
    let mut prev_mag = vec![0.0f32; n_bins];
    let mut flux = Vec::with_capacity(mono.len() / HOP_SIZE);
    let mut chroma = [0.0f32; 12];

    let mut pos = 0usize;
    while pos + FFT_SIZE <= mono.len() {
        for i in 0..FFT_SIZE {
            input[i] = mono[pos + i] * window[i];
        }
        if r2c.process(&mut input, &mut spectrum).is_err() {
            break;
        }
        let mut frame_flux = 0.0f32;
        for (bin, c) in spectrum.iter().enumerate() {
            let mag = (c.re * c.re + c.im * c.im).sqrt();
            let diff = mag - prev_mag[bin];
            if diff > 0.0 {
                frame_flux += diff;
            }
            prev_mag[bin] = mag;

            let hz = bin as f32 * rate as f32 / FFT_SIZE as f32;
            if (65.0..=2000.0).contains(&hz) {
                let midi = 69.0 + 12.0 * (hz / 440.0).log2();
                let pc = (midi.round() as i32).rem_euclid(12) as usize;
                chroma[pc] += mag;
            }
        }
        flux.push(frame_flux);
        pos += HOP_SIZE;
    }

    let bpm = estimate_bpm(&flux, rate);
    let (key, camelot) = estimate_key(&chroma);
    (bpm, key, camelot)
}

fn estimate_bpm(flux: &[f32], rate: u32) -> Option<f32> {
    if flux.len() < 32 {
        return None;
    }
    let mean = flux.iter().sum::<f32>() / flux.len() as f32;
    let centered: Vec<f32> = flux.iter().map(|v| (v - mean).max(0.0)).collect();
    let fps = rate as f32 / HOP_SIZE as f32;

    let mut best_bpm = None;
    let mut best_score = 0.0f32;
    // Test 65..=175 BPM at 0.5 BPM resolution using multi-harmonic comb correlation.
    for step in 130..=350 {
        let bpm = step as f32 * 0.5;
        let lag = (fps * 60.0 / bpm).round() as usize;
        if lag == 0 || lag * 2 >= centered.len() {
            continue;
        }
        let mut score = 0.0f32;
        for i in lag..centered.len() {
            score += centered[i] * centered[i - lag];
            if i >= lag * 2 {
                score += 0.5 * centered[i] * centered[i - lag * 2];
            }
        }
        // Slight perceptual preference around 100-135 BPM to discourage half/double-time errors.
        let prior = 1.0 - ((bpm - 118.0) / 140.0).powi(2) * 0.15;
        let weighted = score * prior;
        if weighted > best_score {
            best_score = weighted;
            best_bpm = Some(bpm.round());
        }
    }
    best_bpm.filter(|_| best_score > 0.0)
}

fn estimate_key(chroma: &[f32; 12]) -> (Option<&'static str>, Option<&'static str>) {
    let total: f32 = chroma.iter().sum();
    if total <= 1e-6 {
        return (None, None);
    }
    let mut best_corr = f32::NEG_INFINITY;
    let mut best_tonic = 0usize;
    let mut best_major = true;
    for tonic in 0..12 {
        let maj = pearson(chroma, &MAJOR_PROFILE, tonic);
        if maj > best_corr {
            best_corr = maj;
            best_tonic = tonic;
            best_major = true;
        }
        let min = pearson(chroma, &MINOR_PROFILE, tonic);
        if min > best_corr {
            best_corr = min;
            best_tonic = tonic;
            best_major = false;
        }
    }
    if best_major {
        (Some(KEY_NAMES_MAJOR[best_tonic]), Some(CAMELOT_MAJOR[best_tonic]))
    } else {
        (Some(KEY_NAMES_MINOR[best_tonic]), Some(CAMELOT_MINOR[best_tonic]))
    }
}

fn pearson(chroma: &[f32; 12], profile: &[f32; 12], tonic: usize) -> f32 {
    let c_mean = chroma.iter().sum::<f32>() / 12.0;
    let p_mean = profile.iter().sum::<f32>() / 12.0;
    let mut num = 0.0f32;
    let mut c_var = 0.0f32;
    let mut p_var = 0.0f32;
    for i in 0..12 {
        let c = chroma[(tonic + i) % 12] - c_mean;
        let p = profile[i] - p_mean;
        num += c * p;
        c_var += c * c;
        p_var += p * p;
    }
    let denom = (c_var * p_var).sqrt();
    if denom <= 1e-8 { 0.0 } else { num / denom }
}

fn downsample_rms(samples: &[f32], bars: usize) -> Vec<f32> {
    if samples.is_empty() || bars == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(bars);
    let mut peak = 1e-4f32;
    for i in 0..bars {
        let from = i * samples.len() / bars;
        let to = ((i + 1) * samples.len() / bars).clamp(from + 1, samples.len());
        let rms = (samples[from..to].iter().map(|s| s * s).sum::<f32>() / (to - from) as f32).sqrt();
        peak = peak.max(rms);
        out.push(rms);
    }
    for v in &mut out {
        *v = (*v / peak).clamp(0.0, 1.0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SineWave {
        hz: f32,
        rate: u32,
        pos: usize,
        len: usize,
    }

    impl Iterator for SineWave {
        type Item = f32;
        fn next(&mut self) -> Option<f32> {
            if self.pos >= self.len {
                return None;
            }
            let s = (self.pos as f32 * TAU * self.hz / self.rate as f32).sin() * 0.4;
            self.pos += 1;
            Some(s)
        }
    }

    impl Source for SineWave {
        fn current_span_len(&self) -> Option<usize> { None }
        fn channels(&self) -> rodio::ChannelCount { std::num::NonZero::new(1).unwrap() }
        fn sample_rate(&self) -> rodio::SampleRate { std::num::NonZero::new(self.rate).unwrap() }
        fn total_duration(&self) -> Option<std::time::Duration> { Some(std::time::Duration::from_secs(self.len as u64 / self.rate as u64)) }
    }

    #[test]
    fn sine_wave_produces_non_empty_envelopes() {
        let meta = analyze_source(SineWave { hz: 440.0, rate: 44_100, pos: 0, len: 44_100 * 3 });
        assert_eq!(meta.intro_env.len(), EDGE_BARS);
        assert_eq!(meta.outro_env.len(), EDGE_BARS);
    }
}
