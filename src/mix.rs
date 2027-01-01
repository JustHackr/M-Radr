//! Playlist DJ Mix mode data model, preset automation curves, and local persistence.
//!
//! Per-playlist transition configurations live in `playlist_mixes.json` inside `data_dir()`,
//! and analyzed audio metadata (BPM, musical key, Camelot notation, intro/outro envelopes)
//! is cached in `mix_meta.db` (SQLite) keyed by track video ID.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::model::Track;

const MIX_FILE: &str = "playlist_mixes.json";
const META_DB: &str = "mix_meta.db";

pub const MIN_OVERLAP_MS: u32 = 500;
pub const MAX_OVERLAP_MS: u32 = 16_000;
pub const MAX_CUE_MS: u32 = 3_600_000;
pub const MIN_EQ_DB: f32 = -24.0;
pub const MAX_EQ_DB: f32 = 6.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MixPreset {
    #[default]
    Auto,
    Fade,
    Rise,
    Cut,
}

impl MixPreset {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Fade, Self::Rise, Self::Cut];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Fade => "Fade",
            Self::Rise => "Rise",
            Self::Cut => "Cut",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterMode {
    #[default]
    Bypass,
    LowPass,
    HighPass,
}

impl FilterMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Bypass => "Off",
            Self::LowPass => "Low-Pass",
            Self::HighPass => "High-Pass",
        }
    }
}

/// A normalized automation control point inside `[0.0, 1.0]` over the transition overlap.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub t: f32,
    pub value: f32,
}

impl CurvePoint {
    pub const fn new(t: f32, value: f32) -> Self {
        Self { t, value }
    }
}

/// Evaluate a sorted curve at normalized position `t` in `[0.0, 1.0]`.
pub fn eval_curve(points: &[CurvePoint], t: f32, default: f32) -> f32 {
    if points.is_empty() {
        return default;
    }
    let t = t.clamp(0.0, 1.0);
    if t <= points[0].t {
        return points[0].value;
    }
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        if t <= b.t {
            let span = (b.t - a.t).max(1e-5);
            let u = ((t - a.t) / span).clamp(0.0, 1.0);
            return a.value + (b.value - a.value) * u;
        }
    }
    points[points.len() - 1].value
}

/// Sort control points by `t`, clamp to `[0.0, 1.0]` and `[min_v, max_v]`, and keep endpoints.
pub fn normalize_curve(points: &mut Vec<CurvePoint>, min_v: f32, max_v: f32, fallback_start: f32, fallback_end: f32) {
    for p in points.iter_mut() {
        p.t = if p.t.is_finite() { p.t.clamp(0.0, 1.0) } else { 0.0 };
        p.value = if p.value.is_finite() { p.value.clamp(min_v, max_v) } else { fallback_start };
    }
    points.sort_by(|a, b| a.t.total_cmp(&b.t));
    if points.is_empty() {
        points.push(CurvePoint::new(0.0, fallback_start));
        points.push(CurvePoint::new(1.0, fallback_end));
        return;
    }
    points.first_mut().unwrap().t = 0.0;
    if points.len() == 1 {
        let v = points[0].value;
        points.push(CurvePoint::new(1.0, v));
    } else {
        points.last_mut().unwrap().t = 1.0;
    }
}

/// Maps normalized cutoff `[0.0, 1.0]` exponentially onto `[20 Hz, 20000 Hz]`.
pub fn cutoff_hz_from_norm(norm: f32) -> f64 {
    let x = norm.clamp(0.0, 1.0) as f64;
    20.0 * (1000.0_f64).powf(x)
}

/// Automation curves for one side of a transition (either outgoing Track A or incoming Track B).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackCurves {
    /// Amplitude gain in `[0.0, 1.0]`.
    pub volume: Vec<CurvePoint>,
    /// 3-band EQ gains in dB (`[-24.0, +6.0]`).
    pub eq_low: Vec<CurvePoint>,
    pub eq_mid: Vec<CurvePoint>,
    pub eq_high: Vec<CurvePoint>,
    pub filter_mode: FilterMode,
    /// Normalized cutoff in `[0.0, 1.0]` mapped to `20 Hz .. 20 kHz`.
    pub filter_cutoff: Vec<CurvePoint>,
}

impl TrackCurves {
    #[allow(dead_code)]
    pub fn flat_full(filter_mode: FilterMode) -> Self {
        let init_cutoff = match filter_mode {
            FilterMode::HighPass => 0.0,
            FilterMode::LowPass | FilterMode::Bypass => 1.0,
        };
        Self {
            volume: vec![CurvePoint::new(0.0, 1.0), CurvePoint::new(1.0, 1.0)],
            eq_low: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(1.0, 0.0)],
            eq_mid: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(1.0, 0.0)],
            eq_high: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(1.0, 0.0)],
            filter_mode,
            filter_cutoff: vec![CurvePoint::new(0.0, init_cutoff), CurvePoint::new(1.0, init_cutoff)],
        }
    }

    pub fn eval_volume(&self, t: f32) -> f32 {
        eval_curve(&self.volume, t, 1.0).clamp(0.0, 1.0)
    }

    pub fn eval_eq(&self, t: f32) -> [f32; 3] {
        [
            eval_curve(&self.eq_low, t, 0.0).clamp(MIN_EQ_DB, MAX_EQ_DB),
            eval_curve(&self.eq_mid, t, 0.0).clamp(MIN_EQ_DB, MAX_EQ_DB),
            eval_curve(&self.eq_high, t, 0.0).clamp(MIN_EQ_DB, MAX_EQ_DB),
        ]
    }

    pub fn eval_filter_norm(&self, t: f32) -> f32 {
        let default = match self.filter_mode {
            FilterMode::HighPass => 0.0,
            FilterMode::LowPass | FilterMode::Bypass => 1.0,
        };
        eval_curve(&self.filter_cutoff, t, default).clamp(0.0, 1.0)
    }

    pub fn sanitize(&mut self) {
        normalize_curve(&mut self.volume, 0.0, 1.0, 1.0, 0.0);
        normalize_curve(&mut self.eq_low, MIN_EQ_DB, MAX_EQ_DB, 0.0, 0.0);
        normalize_curve(&mut self.eq_mid, MIN_EQ_DB, MAX_EQ_DB, 0.0, 0.0);
        normalize_curve(&mut self.eq_high, MIN_EQ_DB, MAX_EQ_DB, 0.0, 0.0);
        let fc_def = if self.filter_mode == FilterMode::HighPass { 0.0 } else { 1.0 };
        normalize_curve(&mut self.filter_cutoff, 0.0, 1.0, fc_def, fc_def);
    }
}

/// Analyzed audio characteristics for a track, cached locally once measured.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrackAudioMeta {
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub camelot: Option<String>,
    /// Compact RMS envelope of the first ~16s (values in `0.0..=1.0`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intro_env: Vec<f32>,
    /// Compact RMS envelope of the last ~16s (values in `0.0..=1.0`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outro_env: Vec<f32>,
}

/// Transition specification between two adjacent tracks in a playlist.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackTransition {
    pub from_track_id: String,
    pub to_track_id: String,
    pub preset: MixPreset,
    /// Duration of the overlapping crossfade window in milliseconds.
    pub overlap_ms: u32,
    /// Distance before Track A's end where Track B enters and curves begin (`t = 0`),
    /// used when `out_start_ms` is `None`.
    pub outro_cue_ms: u32,
    /// Optional timestamp from Track A's start (in ms) where the transition begins anywhere
    /// in the song. `None` triggers relative to Track A's end via `outro_cue_ms`.
    #[serde(default)]
    pub out_start_ms: Option<u32>,
    /// Start offset into Track B where the transition enters (`t = 0`).
    pub intro_cue_ms: u32,
    pub out_curves: TrackCurves,
    pub in_curves: TrackCurves,
}

impl TrackTransition {
    /// Build a transition from a named preset (or choose smartly for `MixPreset::Auto`).
    pub fn from_preset(
        from_track_id: String,
        to_track_id: String,
        preset: MixPreset,
        meta_a: Option<&TrackAudioMeta>,
        meta_b: Option<&TrackAudioMeta>,
    ) -> Self {
        let resolved = match preset {
            MixPreset::Auto => choose_auto_preset(meta_a, meta_b),
            other => other,
        };
        let (overlap_ms, out_curves, in_curves) = match resolved {
            MixPreset::Fade | MixPreset::Auto => (
                6000,
                TrackCurves {
                    volume: vec![
                        CurvePoint::new(0.0, 1.0),
                        CurvePoint::new(0.35, 0.82),
                        CurvePoint::new(0.68, 0.42),
                        CurvePoint::new(1.0, 0.0),
                    ],
                    eq_low: vec![
                        CurvePoint::new(0.0, 0.0),
                        CurvePoint::new(0.45, -2.0),
                        CurvePoint::new(0.85, -10.0),
                        CurvePoint::new(1.0, -16.0),
                    ],
                    eq_mid: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(1.0, -2.0)],
                    eq_high: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(1.0, -2.0)],
                    filter_mode: FilterMode::Bypass,
                    filter_cutoff: vec![CurvePoint::new(0.0, 1.0), CurvePoint::new(1.0, 1.0)],
                },
                TrackCurves {
                    volume: vec![
                        CurvePoint::new(0.0, 0.0),
                        CurvePoint::new(0.32, 0.42),
                        CurvePoint::new(0.65, 0.82),
                        CurvePoint::new(1.0, 1.0),
                    ],
                    eq_low: vec![
                        CurvePoint::new(0.0, -16.0),
                        CurvePoint::new(0.35, -8.0),
                        CurvePoint::new(0.7, 0.0),
                        CurvePoint::new(1.0, 0.0),
                    ],
                    eq_mid: vec![CurvePoint::new(0.0, -2.0), CurvePoint::new(0.5, 0.0), CurvePoint::new(1.0, 0.0)],
                    eq_high: vec![CurvePoint::new(0.0, -2.0), CurvePoint::new(0.5, 0.0), CurvePoint::new(1.0, 0.0)],
                    filter_mode: FilterMode::Bypass,
                    filter_cutoff: vec![CurvePoint::new(0.0, 1.0), CurvePoint::new(1.0, 1.0)],
                },
            ),
            MixPreset::Rise => (
                8000,
                TrackCurves {
                    volume: vec![
                        CurvePoint::new(0.0, 1.0),
                        CurvePoint::new(0.55, 0.85),
                        CurvePoint::new(0.85, 0.45),
                        CurvePoint::new(1.0, 0.0),
                    ],
                    eq_low: vec![
                        CurvePoint::new(0.0, 0.0),
                        CurvePoint::new(0.35, -10.0),
                        CurvePoint::new(0.7, -22.0),
                        CurvePoint::new(1.0, -24.0),
                    ],
                    eq_mid: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(0.8, 0.0), CurvePoint::new(1.0, -6.0)],
                    eq_high: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(0.7, 2.0), CurvePoint::new(1.0, -4.0)],
                    filter_mode: FilterMode::HighPass,
                    filter_cutoff: vec![
                        CurvePoint::new(0.0, 0.02),
                        CurvePoint::new(0.45, 0.34),
                        CurvePoint::new(0.85, 0.62),
                        CurvePoint::new(1.0, 0.72),
                    ],
                },
                TrackCurves {
                    volume: vec![
                        CurvePoint::new(0.0, 0.15),
                        CurvePoint::new(0.4, 0.62),
                        CurvePoint::new(0.75, 0.92),
                        CurvePoint::new(1.0, 1.0),
                    ],
                    eq_low: vec![
                        CurvePoint::new(0.0, -24.0),
                        CurvePoint::new(0.45, -14.0),
                        CurvePoint::new(0.58, -2.0),
                        CurvePoint::new(1.0, 0.0),
                    ],
                    eq_mid: vec![CurvePoint::new(0.0, -4.0), CurvePoint::new(0.6, 0.0), CurvePoint::new(1.0, 0.0)],
                    eq_high: vec![CurvePoint::new(0.0, -6.0), CurvePoint::new(0.65, 0.0), CurvePoint::new(1.0, 0.0)],
                    filter_mode: FilterMode::LowPass,
                    filter_cutoff: vec![
                        CurvePoint::new(0.0, 0.35),
                        CurvePoint::new(0.5, 0.68),
                        CurvePoint::new(0.85, 0.96),
                        CurvePoint::new(1.0, 1.0),
                    ],
                },
            ),
            MixPreset::Cut => (
                1500,
                TrackCurves {
                    volume: vec![
                        CurvePoint::new(0.0, 1.0),
                        CurvePoint::new(0.48, 0.95),
                        CurvePoint::new(0.55, 0.2),
                        CurvePoint::new(1.0, 0.0),
                    ],
                    eq_low: vec![
                        CurvePoint::new(0.0, 0.0),
                        CurvePoint::new(0.45, 0.0),
                        CurvePoint::new(0.52, -24.0),
                        CurvePoint::new(1.0, -24.0),
                    ],
                    eq_mid: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(0.55, 0.0), CurvePoint::new(1.0, -12.0)],
                    eq_high: vec![CurvePoint::new(0.0, 0.0), CurvePoint::new(0.6, 0.0), CurvePoint::new(1.0, -12.0)],
                    filter_mode: FilterMode::Bypass,
                    filter_cutoff: vec![CurvePoint::new(0.0, 1.0), CurvePoint::new(1.0, 1.0)],
                },
                TrackCurves {
                    volume: vec![
                        CurvePoint::new(0.0, 0.0),
                        CurvePoint::new(0.45, 0.2),
                        CurvePoint::new(0.55, 0.95),
                        CurvePoint::new(1.0, 1.0),
                    ],
                    eq_low: vec![
                        CurvePoint::new(0.0, -24.0),
                        CurvePoint::new(0.48, -24.0),
                        CurvePoint::new(0.54, 0.0),
                        CurvePoint::new(1.0, 0.0),
                    ],
                    eq_mid: vec![CurvePoint::new(0.0, -8.0), CurvePoint::new(0.5, 0.0), CurvePoint::new(1.0, 0.0)],
                    eq_high: vec![CurvePoint::new(0.0, -8.0), CurvePoint::new(0.5, 0.0), CurvePoint::new(1.0, 0.0)],
                    filter_mode: FilterMode::Bypass,
                    filter_cutoff: vec![CurvePoint::new(0.0, 1.0), CurvePoint::new(1.0, 1.0)],
                },
            ),
        };
        Self {
            from_track_id,
            to_track_id,
            preset,
            overlap_ms,
            outro_cue_ms: overlap_ms,
            out_start_ms: None,
            intro_cue_ms: 0,
            out_curves,
            in_curves,
        }
    }

    pub fn apply_preset(&mut self, preset: MixPreset, meta_a: Option<&TrackAudioMeta>, meta_b: Option<&TrackAudioMeta>) {
        let mut next = Self::from_preset(self.from_track_id.clone(), self.to_track_id.clone(), preset, meta_a, meta_b);
        next.out_start_ms = self.out_start_ms;
        next.intro_cue_ms = self.intro_cue_ms;
        *self = next;
    }

    pub fn sanitize(&mut self) {
        self.overlap_ms = self.overlap_ms.clamp(MIN_OVERLAP_MS, MAX_OVERLAP_MS);
        self.outro_cue_ms = self.outro_cue_ms.max(self.overlap_ms).min(MAX_CUE_MS);
        self.out_start_ms = self.out_start_ms.map(|ms| ms.min(MAX_CUE_MS));
        self.intro_cue_ms = self.intro_cue_ms.min(MAX_CUE_MS);
        self.out_curves.sanitize();
        self.in_curves.sanitize();
    }
}

fn choose_auto_preset(meta_a: Option<&TrackAudioMeta>, meta_b: Option<&TrackAudioMeta>) -> MixPreset {
    if let (Some(a), Some(b)) = (meta_a, meta_b) {
        if let (Some(bpm_a), Some(bpm_b)) = (a.bpm, b.bpm) {
            let delta = (bpm_a - bpm_b).abs();
            if delta > 20.0 {
                return MixPreset::Cut;
            }
            if delta <= 8.0 && harmonic_compatible(a.camelot.as_deref(), b.camelot.as_deref()) {
                return MixPreset::Rise;
            }
        } else if harmonic_compatible(a.camelot.as_deref(), b.camelot.as_deref()) {
            return MixPreset::Rise;
        }
    }
    MixPreset::Fade
}

/// Checks Camelot wheel compatibility: same code, +/-1 number with same letter, or relative major/minor.
pub fn harmonic_compatible(a: Option<&str>, b: Option<&str>) -> bool {
    let parse = |s: &str| -> Option<(i32, char)> {
        let s = s.trim();
        let letter = s.chars().last()?;
        let num: i32 = s[..s.len() - letter.len_utf8()].parse().ok()?;
        ((1..=12).contains(&num) && matches!(letter, 'A' | 'B')).then_some((num, letter))
    };
    let (Some(a), Some(b)) = (a.and_then(parse), b.and_then(parse)) else {
        return false;
    };
    if a == b || (a.0 == b.0 && a.1 != b.1) {
        return true;
    }
    let diff = (a.0 - b.0).rem_euclid(12);
    a.1 == b.1 && (diff == 1 || diff == 11)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PlaylistMix {
    pub enabled: bool,
    pub transitions: Vec<TrackTransition>,
}

/// Local storage for per-playlist mix settings (`playlist_mixes.json`) and analyzed track
/// BPM/key cache (`mix_meta.db`).
pub struct MixStore {
    json_path: PathBuf,
    db_path: PathBuf,
    playlists: BTreeMap<String, PlaylistMix>,
    meta_cache: HashMap<String, TrackAudioMeta>,
    dirty: bool,
}

impl Default for MixStore {
    fn default() -> Self {
        Self {
            json_path: PathBuf::new(),
            db_path: PathBuf::new(),
            playlists: BTreeMap::new(),
            meta_cache: HashMap::new(),
            dirty: false,
        }
    }
}

impl MixStore {
    pub fn load(data_dir: &Path) -> Self {
        let json_path = data_dir.join(MIX_FILE);
        let db_path = data_dir.join(META_DB);
        let mut playlists: BTreeMap<String, PlaylistMix> = match std::fs::read(&json_path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                log::warn!("mix settings unreadable: {e}");
                BTreeMap::new()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => {
                log::warn!("mix settings not read: {e}");
                BTreeMap::new()
            }
        };
        for mix in playlists.values_mut() {
            for tr in &mut mix.transitions {
                tr.sanitize();
            }
        }
        let meta_cache = load_meta_db(&db_path).unwrap_or_else(|e| {
            log::warn!("mix meta db not read: {e}");
            HashMap::new()
        });
        Self { json_path, db_path, playlists, meta_cache, dirty: false }
    }

    pub fn save(&mut self) {
        if !self.dirty || self.json_path.as_os_str().is_empty() {
            return;
        }
        let written = serde_json::to_vec(&self.playlists)
            .map_err(std::io::Error::from)
            .and_then(|json| crate::cache::write_atomic(&self.json_path, &json));
        match written {
            Ok(()) => self.dirty = false,
            Err(e) => log::warn!("mix settings not saved: {e}"),
        }
    }

    pub fn is_enabled(&self, playlist_id: &str) -> bool {
        self.playlists.get(playlist_id).is_some_and(|m| m.enabled)
    }

    pub fn meta(&self, video_id: &str) -> Option<&TrackAudioMeta> {
        self.meta_cache.get(video_id)
    }

    pub fn insert_meta(&mut self, video_id: String, meta: TrackAudioMeta) {
        if !self.db_path.as_os_str().is_empty()
            && let Err(e) = save_meta_row(&self.db_path, &video_id, &meta)
        {
            log::warn!("mix meta row save failed for {video_id}: {e}");
        }
        self.meta_cache.insert(video_id, meta);
    }

    /// Toggles Mix mode for `playlist_id`. Turning ON preserves existing transitions and
    /// auto-populates missing adjacent pairs; turning OFF preserves all saved transitions.
    pub fn toggle(&mut self, playlist_id: &str, tracks: &[Track]) -> bool {
        let now_on = !self.is_enabled(playlist_id);
        {
            let entry = self.playlists.entry(playlist_id.to_owned()).or_default();
            entry.enabled = now_on;
        }
        if now_on {
            self.sync_transitions(playlist_id, tracks);
        }
        self.dirty = true;
        now_on
    }

    /// Aligns saved transitions to `tracks`, keeping customized transitions for matching
    /// adjacent `(from_track_id, to_track_id)` pairs and creating `Auto` transitions for new pairs.
    pub fn sync_transitions(&mut self, playlist_id: &str, tracks: &[Track]) {
        let Some(entry) = self.playlists.get_mut(playlist_id) else {
            return;
        };
        if !entry.enabled {
            return;
        }
        let prev = std::mem::take(&mut entry.transitions);
        let mut by_pair: HashMap<(String, String), TrackTransition> = prev
            .into_iter()
            .map(|tr| ((tr.from_track_id.clone(), tr.to_track_id.clone()), tr))
            .collect();
        let mut next = Vec::with_capacity(tracks.len().saturating_sub(1));
        for pair in tracks.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let key = (a.id.clone(), b.id.clone());
            let mut tr = by_pair.remove(&key).unwrap_or_else(|| {
                TrackTransition::from_preset(
                    a.id.clone(),
                    b.id.clone(),
                    MixPreset::Auto,
                    self.meta_cache.get(&a.id),
                    self.meta_cache.get(&b.id),
                )
            });
            tr.sanitize();
            next.push(tr);
        }
        if entry.transitions != next {
            entry.transitions = next;
            self.dirty = true;
        }
    }

    pub fn transition_between(&self, playlist_id: &str, from_id: &str, to_id: &str) -> Option<&TrackTransition> {
        let mix = self.playlists.get(playlist_id).filter(|m| m.enabled)?;
        mix.transitions.iter().find(|t| t.from_track_id == from_id && t.to_track_id == to_id)
    }

    pub fn transition_at(&self, playlist_id: &str, index: usize) -> Option<&TrackTransition> {
        self.playlists.get(playlist_id)?.transitions.get(index)
    }

    pub fn update_transition(&mut self, playlist_id: &str, index: usize, mut tr: TrackTransition) {
        tr.sanitize();
        let entry = self.playlists.entry(playlist_id.to_owned()).or_default();
        if let Some(slot) = entry.transitions.get_mut(index) {
            *slot = tr;
        } else if let Some(slot) = entry.transitions.iter_mut().find(|t| t.from_track_id == tr.from_track_id && t.to_track_id == tr.to_track_id) {
            *slot = tr;
        } else {
            entry.transitions.push(tr);
        }
        self.dirty = true;
    }
}

fn open_meta_db(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS track_mix_meta (
            video_id TEXT PRIMARY KEY,
            bpm REAL,
            key_name TEXT,
            camelot TEXT,
            intro_env TEXT,
            outro_env TEXT
        );",
    )?;
    Ok(conn)
}

fn load_meta_db(path: &Path) -> rusqlite::Result<HashMap<String, TrackAudioMeta>> {
    if !path.exists() {
        return Ok(HashMap::new());
    }
    let conn = open_meta_db(path)?;
    let mut stmt = conn.prepare("SELECT video_id, bpm, key_name, camelot, intro_env, outro_env FROM track_mix_meta")?;
    let rows = stmt.query_map([], |row| {
        let video_id: String = row.get(0)?;
        let bpm: Option<f64> = row.get(1)?;
        let key: Option<String> = row.get(2)?;
        let camelot: Option<String> = row.get(3)?;
        let intro_json: Option<String> = row.get(4)?;
        let outro_json: Option<String> = row.get(5)?;
        Ok((
            video_id,
            TrackAudioMeta {
                bpm: bpm.map(|v| v as f32),
                key,
                camelot,
                intro_env: intro_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(),
                outro_env: outro_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(),
            },
        ))
    })?;
    let mut out = HashMap::new();
    for (id, meta) in rows.flatten() {
        out.insert(id, meta);
    }
    Ok(out)
}

fn save_meta_row(path: &Path, video_id: &str, meta: &TrackAudioMeta) -> rusqlite::Result<()> {
    let conn = open_meta_db(path)?;
    let intro = serde_json::to_string(&meta.intro_env).unwrap_or_else(|_| "[]".to_owned());
    let outro = serde_json::to_string(&meta.outro_env).unwrap_or_else(|_| "[]".to_owned());
    let _existing: Option<String> = conn
        .query_row("SELECT video_id FROM track_mix_meta WHERE video_id = ?1", params![video_id], |r| r.get(0))
        .optional()?;
    conn.execute(
        "INSERT INTO track_mix_meta (video_id, bpm, key_name, camelot, intro_env, outro_env)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(video_id) DO UPDATE SET
            bpm = excluded.bpm,
            key_name = excluded.key_name,
            camelot = excluded.camelot,
            intro_env = excluded.intro_env,
            outro_env = excluded.outro_env",
        params![video_id, meta.bpm.map(f64::from), meta.key, meta.camelot, intro, outro],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harmonic_wheel_checks_adjacent_and_relative_keys() {
        assert!(harmonic_compatible(Some("8A"), Some("8A")));
        assert!(harmonic_compatible(Some("8A"), Some("8B")));
        assert!(harmonic_compatible(Some("8A"), Some("9A")));
        assert!(harmonic_compatible(Some("12A"), Some("1A")));
        assert!(!harmonic_compatible(Some("8A"), Some("3A")));
    }

    #[test]
    fn arbitrary_song_cue_timestamps_persist_and_survive_preset_change() {
        let mut tr = TrackTransition::from_preset("a".into(), "b".into(), MixPreset::Fade, None, None);
        tr.out_start_ms = Some(105_000);
        tr.intro_cue_ms = 92_000;
        tr.sanitize();
        assert_eq!(tr.out_start_ms, Some(105_000));
        assert_eq!(tr.intro_cue_ms, 92_000);
        tr.apply_preset(MixPreset::Rise, None, None);
        assert_eq!(tr.out_start_ms, Some(105_000));
        assert_eq!(tr.intro_cue_ms, 92_000);
    }

    #[test]
    fn preset_curves_stay_within_valid_bounds() {
        for preset in MixPreset::ALL {
            let tr = TrackTransition::from_preset("a".into(), "b".into(), preset, None, None);
            assert!((MIN_OVERLAP_MS..=MAX_OVERLAP_MS).contains(&tr.overlap_ms));
            for i in 0..=10 {
                let t = i as f32 / 10.0;
                let v_out = tr.out_curves.eval_volume(t);
                let v_in = tr.in_curves.eval_volume(t);
                assert!((0.0..=1.0).contains(&v_out));
                assert!((0.0..=1.0).contains(&v_in));
            }
        }
    }
}
