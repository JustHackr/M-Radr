//! Nintendo 3DS Sound-inspired 3D/2.5D & retro real-time audio visualizers.
//!
//! Includes refined authentic 3DS Sound visualizers (`StarFox3DS`, `Excitebike3DS`,
//! `GameAndWatch3DS`, `Clockwork3DS`, `CyberGrid3DS`, `Kaleidoscope3DS`) plus
//! selectable legacy test presets (`TestTunnel3DS`, `TestStarfield3DS`, `TestOcean3DS`,
//! `TestSkyline3DS`). Zero `.unwrap()` calls; renders purely via `egui::Painter` + `egui::Mesh`.

use std::collections::VecDeque;
use std::f32::consts::TAU;

use egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2};

pub use crate::audio::tap::{finite01, AudioFeatures};

/// Neon cyan / magenta / gold fallback and explicit Retro Neon palette.
pub const NEON_PALETTE: [Color32; 3] = [
    Color32::from_rgb(0, 230, 255),
    Color32::from_rgb(255, 50, 170),
    Color32::from_rgb(255, 210, 60),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PaletteMode {
    #[default]
    Album,
    RetroNeon,
}

impl PaletteMode {
    pub const ALL: [Self; 2] = [Self::Album, Self::RetroNeon];

    pub fn key(self) -> &'static str {
        match self {
            Self::Album => "album",
            Self::RetroNeon => "neon",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "neon" | "retro_neon" => Self::RetroNeon,
            _ => Self::Album,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Album => "Album Colors",
            Self::RetroNeon => "Retro Neon",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VisualizerPreset {
    BlurredCover,
    #[default]
    StarFox3DS,
    Excitebike3DS,
    GameAndWatch3DS,
    Clockwork3DS,
    CyberGrid3DS,
    Kaleidoscope3DS,
    // Studio / non-3DS visualizers
    PlasmaWarp,
    SpectrumBars,
    CircularScope,
    AuroraCurtain,
    VfdMatrixScope,
    // Fun & Playful
    AudioLavaLamp,
    BouncingSlimes,
    PinballMatrix,
    FireworksShow,
    EqualizerCity,
    RhythmHighway,
    // Abstract & Generative
    SpirographLissajous,
    SacredGeometry,
    VoronoiCells,
    LiquidRipples,
    DNAHelix,
    GravityBlackHole,
    // Previous lightweight presets kept selectable for comparison/testing.
    TestTunnel3DS,
    TestStarfield3DS,
    TestOcean3DS,
    TestSkyline3DS,
}

impl VisualizerPreset {
    pub const ALL: [Self; 28] = [
        Self::BlurredCover,
        Self::StarFox3DS,
        Self::Excitebike3DS,
        Self::GameAndWatch3DS,
        Self::Clockwork3DS,
        Self::CyberGrid3DS,
        Self::Kaleidoscope3DS,
        Self::PlasmaWarp,
        Self::SpectrumBars,
        Self::CircularScope,
        Self::AuroraCurtain,
        Self::VfdMatrixScope,
        Self::AudioLavaLamp,
        Self::BouncingSlimes,
        Self::PinballMatrix,
        Self::FireworksShow,
        Self::EqualizerCity,
        Self::RhythmHighway,
        Self::SpirographLissajous,
        Self::SacredGeometry,
        Self::VoronoiCells,
        Self::LiquidRipples,
        Self::DNAHelix,
        Self::GravityBlackHole,
        Self::TestTunnel3DS,
        Self::TestStarfield3DS,
        Self::TestOcean3DS,
        Self::TestSkyline3DS,
    ];

    pub const MAIN: [Self; 7] = [
        Self::BlurredCover,
        Self::StarFox3DS,
        Self::Excitebike3DS,
        Self::GameAndWatch3DS,
        Self::Clockwork3DS,
        Self::CyberGrid3DS,
        Self::Kaleidoscope3DS,
    ];

    pub const MODERN: [Self; 5] = [
        Self::PlasmaWarp,
        Self::SpectrumBars,
        Self::CircularScope,
        Self::AuroraCurtain,
        Self::VfdMatrixScope,
    ];

    pub const FUN: [Self; 6] = [
        Self::AudioLavaLamp,
        Self::BouncingSlimes,
        Self::PinballMatrix,
        Self::FireworksShow,
        Self::EqualizerCity,
        Self::RhythmHighway,
    ];

    pub const ABSTRACT: [Self; 6] = [
        Self::SpirographLissajous,
        Self::SacredGeometry,
        Self::VoronoiCells,
        Self::LiquidRipples,
        Self::DNAHelix,
        Self::GravityBlackHole,
    ];

    pub const LEGACY_TESTS: [Self; 4] = [
        Self::TestTunnel3DS,
        Self::TestStarfield3DS,
        Self::TestOcean3DS,
        Self::TestSkyline3DS,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::BlurredCover => "blurred",
            Self::StarFox3DS => "starfox_3ds",
            Self::Excitebike3DS => "excitebike_3ds",
            Self::GameAndWatch3DS => "game_and_watch_3ds",
            Self::Clockwork3DS => "clockwork_3ds",
            Self::CyberGrid3DS => "cybergrid_3ds",
            Self::Kaleidoscope3DS => "kaleidoscope_3ds",
            Self::PlasmaWarp => "plasma_warp",
            Self::SpectrumBars => "spectrum_bars",
            Self::CircularScope => "circular_scope",
            Self::AuroraCurtain => "aurora_curtain",
            Self::VfdMatrixScope => "vfd_matrix_scope",
            Self::AudioLavaLamp => "lava_lamp",
            Self::BouncingSlimes => "bouncing_slimes",
            Self::PinballMatrix => "neon_pinball",
            Self::FireworksShow => "fireworks_show",
            Self::EqualizerCity => "eq_city",
            Self::RhythmHighway => "rhythm_highway",
            Self::SpirographLissajous => "spirograph_lissajous",
            Self::SacredGeometry => "sacred_geometry",
            Self::VoronoiCells => "voronoi_cells",
            Self::LiquidRipples => "liquid_ripples",
            Self::DNAHelix => "dna_helix",
            Self::GravityBlackHole => "event_horizon",
            Self::TestTunnel3DS => "tunnel_3ds",
            Self::TestStarfield3DS => "starfield_3ds",
            Self::TestOcean3DS => "ocean_3ds",
            Self::TestSkyline3DS => "skyline_3ds",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "blurred" | "off" => Self::BlurredCover,
            "excitebike" | "excitebike_3ds" => Self::Excitebike3DS,
            "gameandwatch" | "game_and_watch" | "game_and_watch_3ds" => Self::GameAndWatch3DS,
            "clockwork" | "clockwork_3ds" | "gears" => Self::Clockwork3DS,
            "cybergrid" | "cybergrid_3ds" => Self::CyberGrid3DS,
            "kaleidoscope" | "kaleidoscope_3ds" => Self::Kaleidoscope3DS,
            "plasma" | "plasma_warp" | "milkdrop" => Self::PlasmaWarp,
            "spectrum" | "spectrum_bars" | "led_spectrum" => Self::SpectrumBars,
            "scope" | "circular_scope" | "oscilloscope" => Self::CircularScope,
            "aurora" | "aurora_curtain" => Self::AuroraCurtain,
            "vfd_matrix" | "vfd_matrix_scope" => Self::VfdMatrixScope,
            "lava_lamp" => Self::AudioLavaLamp,
            "bouncing_slimes" => Self::BouncingSlimes,
            "neon_pinball" => Self::PinballMatrix,
            "fireworks_show" => Self::FireworksShow,
            "eq_city" => Self::EqualizerCity,
            "rhythm_highway" => Self::RhythmHighway,
            "spirograph_lissajous" => Self::SpirographLissajous,
            "sacred_geometry" => Self::SacredGeometry,
            "voronoi_cells" => Self::VoronoiCells,
            "liquid_ripples" => Self::LiquidRipples,
            "dna_helix" => Self::DNAHelix,
            "event_horizon" => Self::GravityBlackHole,
            "tunnel_3ds" | "test_tunnel" => Self::TestTunnel3DS,
            "starfield_3ds" | "test_starfield" => Self::TestStarfield3DS,
            "ocean_3ds" | "test_ocean" => Self::TestOcean3DS,
            "skyline_3ds" | "test_skyline" => Self::TestSkyline3DS,
            _ => Self::StarFox3DS,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::BlurredCover => "Off / Blurred Art",
            Self::StarFox3DS => "3DS Star Wing",
            Self::Excitebike3DS => "3DS Excitebike",
            Self::GameAndWatch3DS => "3DS Soccer LCD",
            Self::Clockwork3DS => "3DS Clockwork",
            Self::CyberGrid3DS => "3DS Cyber Grid",
            Self::Kaleidoscope3DS => "3DS Kaleidoscope",
            Self::PlasmaWarp => "MilkDrop Plasma",
            Self::SpectrumBars => "LED Spectrum",
            Self::CircularScope => "Oscilloscope Halo",
            Self::AuroraCurtain => "Northern Aurora",
            Self::VfdMatrixScope => "VFD Matrix Scope",
            Self::AudioLavaLamp => "Lava Lamp",
            Self::BouncingSlimes => "Beat Slimes",
            Self::PinballMatrix => "Neon Pinball",
            Self::FireworksShow => "Beat Fireworks",
            Self::EqualizerCity => "Neon Rain City",
            Self::RhythmHighway => "Synth Highway",
            Self::SpirographLissajous => "Lissajous Harmonics",
            Self::SacredGeometry => "Sacred Mandala",
            Self::VoronoiCells => "Stained Voronoi",
            Self::LiquidRipples => "Sonic Ripples",
            Self::DNAHelix => "Double Helix",
            Self::GravityBlackHole => "Event Horizon",
            Self::TestTunnel3DS => "Test: Tunnel",
            Self::TestStarfield3DS => "Test: Starfield",
            Self::TestOcean3DS => "Test: Ocean",
            Self::TestSkyline3DS => "Test: Skyline",
        }
    }

    pub fn is_active(self) -> bool {
        self != Self::BlurredCover
    }
}

/// Optional per-frame interaction & track metadata fed from Now Playing.
#[derive(Clone, Debug, Default)]
pub struct VisualizerInput {
    pub pointer_pos: Option<Pos2>,
    pub track_hash: u64,
    pub track_progress: f32,
    pub move_x: f32,
    pub move_y: f32,
    pub fire_laser: bool,
    pub boost_left: bool,
    pub boost_right: bool,
    pub step_left: bool,
    pub step_right: bool,
}

/// Fast-attack, exponential-decay audio transient envelopes.
#[derive(Clone, Debug, Default)]
pub struct AudioEnvelopes {
    pub kick_punch: f32,
    pub snare_flash: f32,
    pub smooth_energy: f32,
    bass_base: f32,
    mid_treble_base: f32,
    kick_cooldown: f32,
    snare_cooldown: f32,
}

impl AudioEnvelopes {
    pub fn update(&mut self, audio: &AudioFeatures, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(1.0 / 240.0, 0.05) } else { 1.0 / 60.0 };
        self.kick_cooldown = (self.kick_cooldown - dt).max(0.0);
        self.snare_cooldown = (self.snare_cooldown - dt).max(0.0);
        let bass = finite01(audio.bass);
        let mid = finite01(audio.mid);
        let treble = finite01(audio.treble);
        let energy = finite01(audio.energy);

        let base_k = 1.0 - (-dt * 2.4).exp();
        self.bass_base += (bass - self.bass_base) * base_k;

        let hi = (mid * 0.55 + treble * 0.65).clamp(0.0, 1.0);
        self.mid_treble_base += (hi - self.mid_treble_base) * base_k;

        let kick_decay = (-dt * 8.5).exp();
        self.kick_punch *= kick_decay;
        if self.kick_cooldown <= 0.0 && bass > (self.bass_base * 1.18 + 0.05) {
            let amp = ((bass - self.bass_base * 0.72) * 1.75).clamp(0.55, 1.0);
            self.kick_punch = self.kick_punch.max(amp);
            self.kick_cooldown = 0.11;
        } else {
            self.kick_punch = self.kick_punch.max((bass - 0.12).max(0.0) * 0.85).clamp(0.0, 1.0);
        }

        let snare_decay = (-dt * 11.5).exp();
        self.snare_flash *= snare_decay;
        if self.snare_cooldown <= 0.0 && hi > (self.mid_treble_base * 1.16 + 0.04) {
            let amp = ((hi - self.mid_treble_base * 0.70) * 1.9).clamp(0.5, 1.0);
            self.snare_flash = self.snare_flash.max(amp);
            self.snare_cooldown = 0.09;
        } else {
            self.snare_flash = self.snare_flash.max((treble - 0.18).max(0.0) * 0.8).clamp(0.0, 1.0);
        }

        let e_k = if energy > self.smooth_energy {
            1.0 - (-dt * 15.0).exp()
        } else {
            1.0 - (-dt * 5.0).exp()
        };
        self.smooth_energy = (self.smooth_energy + (energy - self.smooth_energy) * e_k).clamp(0.0, 1.0);
        self.kick_punch = finite01(self.kick_punch);
        self.snare_flash = finite01(self.snare_flash);
        self.smooth_energy = finite01(self.smooth_energy);
    }
}

/// Peak-hold caps: they jump up with the bar and fall with gravity.
#[derive(Clone, Debug)]
pub struct PeakHold<const N: usize> {
    pub caps: [f32; N],
    vel: [f32; N],
}

impl<const N: usize> Default for PeakHold<N> {
    fn default() -> Self {
        Self { caps: [0.0; N], vel: [0.0; N] }
    }
}

impl<const N: usize> PeakHold<N> {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn follow(&mut self, i: usize, target: f32, dt: f32) -> f32 {
        if i >= N {
            return 0.0;
        }
        let target = finite01(target);
        let dt = if dt.is_finite() { dt.clamp(1.0 / 240.0, 0.08) } else { 1.0 / 60.0 };
        if target >= self.caps[i] {
            self.caps[i] = target;
            self.vel[i] = 0.0;
        } else {
            self.vel[i] = (self.vel[i] + dt * 1.85).min(3.4);
            self.caps[i] = (self.caps[i] - self.vel[i] * dt).max(target);
        }
        self.caps[i] = finite01(self.caps[i]);
        self.caps[i]
    }
}

/// Overlay bars along Now Playing: smoothed heights plus peak caps.
#[derive(Clone, Debug, Default)]
pub struct OverlayMeter {
    shown: [f32; crate::audio::spectrum::BARS],
    peaks: PeakHold<{ crate::audio::spectrum::BARS }>,
}

impl OverlayMeter {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn update(&mut self, bars: &[f32], dt: f32, live: bool) {
        let dt = if dt.is_finite() { dt.clamp(1.0 / 240.0, 0.08) } else { 1.0 / 60.0 };
        let attack = 1.0 - (-dt * 22.0).exp();
        let release = 1.0 - (-dt * 6.8).exp();
        for (i, shown) in self.shown.iter_mut().enumerate() {
            let raw = bars.get(i).copied().map(finite01).unwrap_or(0.0);
            let target = if live { raw } else { 0.0 };
            let k = if target > *shown { attack } else { release };
            *shown = finite01(*shown + (target - *shown) * k);
            self.peaks.follow(i, *shown, dt);
        }
    }

    pub fn alive(&self) -> bool {
        self.shown.iter().any(|&v| v > 0.012) || self.peaks.caps.iter().any(|&v| v > 0.012)
    }
}

/// Bar geometry that stays inside a narrow phone or a resized window.
pub fn bar_metrics(width: f32, n: usize, gap: f32, pad: f32) -> (f32, f32, f32) {
    let n = n.max(1) as f32;
    let width = if width.is_finite() { width.max(1.0) } else { 1.0 };
    let pad = if pad.is_finite() { pad.max(0.0).min(width * 0.18) } else { 0.0 };
    let inner = (width - pad * 2.0).max(1.0);
    let gap = if gap.is_finite() { gap.max(0.0).min(inner / (n * 3.2)) } else { 0.0 };
    let w = ((inner - gap * (n - 1.0).max(0.0)) / n).max(0.5);
    (pad, w, gap)
}

// ------------------------------------------------------------------ Refined 3DS State

struct CanyonRing {
    z: f32,
    x: f32,
    y: f32,
    tilt: f32,
    band_idx: usize,
}

struct Monolith {
    z: f32,
    x: f32,
    half_w: f32,
    height: f32,
    color_idx: usize,
    band_idx: usize,
}

struct OctaTarget {
    pos: [f32; 3],
    rot: [f32; 3],
    radius: f32,
    color_idx: usize,
    alive: bool,
}

struct LaserBolt {
    pos: [f32; 3],
    vel_z: f32,
}

struct TriShard {
    pos: [f32; 3],
    vel: [f32; 3],
    rot: f32,
    rot_vel: f32,
    size: f32,
    life: f32,
    max_life: f32,
    color: Color32,
}

struct StarFoxState {
    ship_x: f32,
    ship_y: f32,
    ship_bank: f32,
    ship_pitch: f32,
    scroll: f32,
    fire_cooldown: f32,
    target_cooldown: f32,
    trail_l: VecDeque<[f32; 3]>,
    trail_r: VecDeque<[f32; 3]>,
    rings: Vec<CanyonRing>,
    monoliths: Vec<Monolith>,
    targets: Vec<OctaTarget>,
    lasers: Vec<LaserBolt>,
    shards: Vec<TriShard>,
    stars: Vec<(f32, f32, f32)>,
}

impl Default for StarFoxState {
    fn default() -> Self {
        let rings = (0..6)
            .map(|i| {
                let fi = i as f32;
                CanyonRing {
                    z: 6.0 + fi * 6.5,
                    x: (fi * 1.7).sin() * 0.9,
                    y: -0.25 + (fi * 1.1).cos() * 0.25,
                    tilt: (fi * 0.8).sin() * 0.25,
                    band_idx: (i * 5) % 32,
                }
            })
            .collect();
        let monoliths = (0..10)
            .map(|i| {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let fi = i as f32;
                Monolith {
                    z: 4.5 + fi * 3.8,
                    x: side * (2.6 + (fi * 1.3).sin().abs() * 1.6),
                    half_w: 0.34 + (i % 3) as f32 * 0.1,
                    height: 2.2 + (i % 4) as f32 * 0.75,
                    color_idx: i % 3,
                    band_idx: (i * 3) % 32,
                }
            })
            .collect();
        let stars = (0..55)
            .map(|i| {
                let fi = i as f32;
                let nx = ((fi * 12.9898).sin() * 43758.547).fract().abs();
                let ny = ((fi * 78.233).sin() * 19341.123).fract().abs();
                (nx, ny * 0.52, 0.7 + (i % 4) as f32 * 0.55)
            })
            .collect();
        Self {
            ship_x: 0.0,
            ship_y: 0.32,
            ship_bank: 0.0,
            ship_pitch: 0.0,
            scroll: 0.0,
            fire_cooldown: 0.0,
            target_cooldown: 0.0,
            trail_l: VecDeque::with_capacity(18),
            trail_r: VecDeque::with_capacity(18),
            rings,
            monoliths,
            targets: Vec::with_capacity(12),
            lasers: Vec::with_capacity(16),
            shards: Vec::with_capacity(64),
            stars,
        }
    }
}

struct Biker {
    lane: usize,
    world_x: f32,
    y_above_ground: f32,
    vy: f32,
    boost_timer: f32,
    wheel_rot: f32,
    tilt: f32,
    tumble_timer: f32,
    airborne: bool,
    pink_easter_egg: bool,
}

struct ExhaustPuff {
    world_x: f32,
    y: f32,
    life: f32,
    radius: f32,
}

struct ExcitebikeState {
    camera_x: f32,
    bikers: [Biker; 2],
    puffs: Vec<ExhaustPuff>,
    pink_runner: Option<Biker>,
    last_track_hash: u64,
    trophy_bob: f32,
}

impl Default for ExcitebikeState {
    fn default() -> Self {
        Self {
            camera_x: 0.0,
            bikers: [
                Biker {
                    lane: 1,
                    world_x: 110.0,
                    y_above_ground: 0.0,
                    vy: 0.0,
                    boost_timer: 0.0,
                    wheel_rot: 0.0,
                    tilt: 0.0,
                    tumble_timer: 0.0,
                    airborne: false,
                    pink_easter_egg: false,
                },
                Biker {
                    lane: 2,
                    world_x: 88.0,
                    y_above_ground: 0.0,
                    vy: 0.0,
                    boost_timer: 0.0,
                    wheel_rot: 0.0,
                    tilt: 0.0,
                    tumble_timer: 0.0,
                    airborne: false,
                    pink_easter_egg: false,
                },
            ],
            puffs: Vec::with_capacity(48),
            pink_runner: None,
            last_track_hash: 0,
            trophy_bob: 0.0,
        }
    }
}

struct ClockworkState {
    angle_main: f32,
    wedge_phase: f32,
}

impl Default for ClockworkState {
    fn default() -> Self {
        Self {
            angle_main: 0.0,
            wedge_phase: 0.0,
        }
    }
}

struct KaleidoTrail {
    rot_outer: f32,
    scale: f32,
    color: Color32,
}

struct KaleidoscopeState {
    rot_core: f32,
    rot_mid: f32,
    rot_outer: f32,
    trails: VecDeque<KaleidoTrail>,
}

impl Default for KaleidoscopeState {
    fn default() -> Self {
        Self {
            rot_core: 0.0,
            rot_mid: 0.0,
            rot_outer: 0.0,
            trails: VecDeque::with_capacity(8),
        }
    }
}

struct SoccerBall {
    from_col: usize,
    to_col: usize,
    t: f32,
    duration: f32,
    peak_h: f32,
    spin: f32,
}

struct GameAndWatchState {
    player_col: usize,
    target_col: usize,
    manual_cooldown: f32,
    score: u32,
    balls: Vec<SoccerBall>,
    spawn_cooldown: f32,
    catch_flash: f32,
    helper_kick: f32,
}

impl Default for GameAndWatchState {
    fn default() -> Self {
        Self {
            player_col: 1,
            target_col: 1,
            manual_cooldown: 0.0,
            score: 0,
            balls: vec![SoccerBall {
                from_col: 0,
                to_col: 1,
                t: 0.25,
                duration: 1.05,
                peak_h: 0.52,
                spin: 0.0,
            }],
            spawn_cooldown: 0.8,
            catch_flash: 0.0,
            helper_kick: 0.0,
        }
    }
}

// ------------------------------------------------------------------ Legacy Test Presets State

struct FloatingCube {
    angle: f32,
    radius: f32,
    z: f32,
    rot: [f32; 3],
    rot_speed: [f32; 3],
    band_idx: usize,
}

struct Star {
    x: f32,
    y: f32,
    z: f32,
    color_idx: usize,
}

struct Bubble {
    x: f32,
    y: f32,
    speed: f32,
    base_radius: f32,
    wobble_phase: f32,
    band_idx: usize,
}

struct LegacyState {
    tunnel_offset: f32,
    scroll: f32,
    cubes: Vec<FloatingCube>,
    stars: Vec<Star>,
    bubbles: Vec<Bubble>,
}

impl Default for LegacyState {
    fn default() -> Self {
        let cubes = (0..18)
            .map(|i| {
                let fi = i as f32;
                FloatingCube {
                    angle: (fi * 2.39996) % TAU,
                    radius: 1.3 + (fi * 0.37).sin().abs() * 1.4,
                    z: 2.0 + (fi / 18.0) * 18.0,
                    rot: [fi * 0.5, fi * 0.8, fi * 0.3],
                    rot_speed: [0.8 + (i % 3) as f32 * 0.4, 1.1, 0.6],
                    band_idx: (i * 2) % 32,
                }
            })
            .collect();

        let stars = (0..140)
            .map(|i| {
                let fi = i as f32;
                let angle = fi * 2.39996;
                let dist = 0.2 + ((fi * 17.3).sin().abs()) * 4.5;
                Star {
                    x: angle.cos() * dist,
                    y: angle.sin() * dist,
                    z: 0.5 + (fi / 140.0) * 16.0,
                    color_idx: i % 3,
                }
            })
            .collect();

        let bubbles = (0..45)
            .map(|i| {
                let fi = i as f32;
                Bubble {
                    x: (fi * 0.6180339) % 1.0,
                    y: (fi * 0.371) % 1.0,
                    speed: 0.08 + (i % 5) as f32 * 0.03,
                    base_radius: 4.0 + (i % 6) as f32 * 3.5,
                    wobble_phase: fi * 1.3,
                    band_idx: i % 32,
                }
            })
            .collect();

        Self {
            tunnel_offset: 0.0,
            scroll: 0.0,
            cubes,
            stars,
            bubbles,
        }
    }
}

struct ModernState {
    peaks: PeakHold<32>,
    shockwave: f32,
}

impl Default for ModernState {
    fn default() -> Self {
        Self { peaks: PeakHold::default(), shockwave: 0.0 }
    }
}

struct FireworkSpark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    color_idx: usize,
}

struct SlimeAgent {
    x: f32,
    y: f32,
    vy: f32,
    squash: f32,
    color_idx: usize,
    phase: f32,
}

struct PinballBall {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    color_idx: usize,
}

struct RhythmNote {
    lane: usize,
    z: f32,
    color_idx: usize,
}

struct RippleRing {
    x: f32,
    y: f32,
    radius: f32,
    alpha: f32,
    color_idx: usize,
}

struct FireworkRocket {
    x: f32,
    y: f32,
    target_y: f32,
    vy: f32,
    color_idx: usize,
    burst_style: usize,
}

struct NoteParticle {
    x: f32,
    y: f32,
    vy: f32,
    life: f32,
    color_idx: usize,
    double_note: bool,
}

struct CreativeState {
    sparks: Vec<FireworkSpark>,
    rockets: Vec<FireworkRocket>,
    slimes: Vec<SlimeAgent>,
    slime_notes: Vec<NoteParticle>,
    balls: Vec<PinballBall>,
    notes: Vec<RhythmNote>,
    ripples: Vec<RippleRing>,
    spawn_cd: f32,
    highway_beat_timer: f32,
    lava_phase: f32,
    prev_bands: [f32; 32],
    lane_flash: [f32; 5],
}

impl Default for CreativeState {
    fn default() -> Self {
        let slimes = (0..7)
            .map(|i| {
                let fi = i as f32;
                SlimeAgent {
                    x: 0.14 + (i as f32 / 6.0) * 0.72,
                    y: 0.0,
                    vy: 0.0,
                    squash: 0.0,
                    color_idx: i % 3,
                    phase: fi * 0.9,
                }
            })
            .collect();
        let balls = (0..4)
            .map(|i| {
                let fi = i as f32;
                PinballBall {
                    x: 0.25 + (i as f32 * 0.16),
                    y: 0.28 + (i % 2) as f32 * 0.25,
                    vx: (fi * 1.7 + 0.6).cos() * 0.35,
                    vy: (fi * 2.3 + 0.5).sin() * 0.42,
                    color_idx: i % 3,
                }
            })
            .collect();
        Self {
            sparks: Vec::with_capacity(260),
            rockets: Vec::with_capacity(16),
            slimes,
            slime_notes: Vec::with_capacity(24),
            balls,
            notes: Vec::with_capacity(48),
            ripples: Vec::with_capacity(32),
            spawn_cd: 0.0,
            highway_beat_timer: 0.0,
            lava_phase: 0.0,
            prev_bands: [0.0; 32],
            lane_flash: [0.0; 5],
        }
    }
}

pub struct Retro3DSVisualizer {
    pub preset: VisualizerPreset,
    pub dim_alpha: f32,
    time: f32,
    scroll: f32,
    envelopes: AudioEnvelopes,
    starfox: StarFoxState,
    excitebike: ExcitebikeState,
    clockwork: ClockworkState,
    kaleido: KaleidoscopeState,
    gw: GameAndWatchState,
    modern: ModernState,
    creative: CreativeState,
    legacy: LegacyState,
    last_track_hash: u64,
    overlay: OverlayMeter,
}

impl Default for Retro3DSVisualizer {
    fn default() -> Self {
        Self {
            preset: VisualizerPreset::StarFox3DS,
            dim_alpha: 0.45,
            time: 0.0,
            scroll: 0.0,
            envelopes: AudioEnvelopes::default(),
            starfox: StarFoxState::default(),
            excitebike: ExcitebikeState::default(),
            clockwork: ClockworkState::default(),
            kaleido: KaleidoscopeState::default(),
            gw: GameAndWatchState::default(),
            modern: ModernState::default(),
            creative: CreativeState::default(),
            legacy: LegacyState::default(),
            last_track_hash: 0,
            overlay: OverlayMeter::default(),
        }
    }
}

impl Retro3DSVisualizer {
    pub fn new(preset: VisualizerPreset, dim_alpha: f32) -> Self {
        Self {
            preset,
            dim_alpha: dim_alpha.clamp(0.0, 0.85),
            ..Default::default()
        }
    }

    pub fn update_and_paint_interactive(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        input: &VisualizerInput,
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        if rect.width() <= 1.0 || rect.height() <= 1.0 {
            return;
        }
        let dt = if dt.is_finite() { dt.clamp(1.0 / 240.0, 0.05) } else { 1.0 / 60.0 };
        let audio_owned = audio.clone().sanitized();
        let audio = &audio_owned;
        if input.track_hash != 0 && input.track_hash != self.last_track_hash {
            self.last_track_hash = input.track_hash;
            self.modern.peaks.reset();
            self.overlay.reset();
        }
        self.time += dt;
        self.envelopes.update(audio, dt);

        let parallax = input
            .pointer_pos
            .map(|p| {
                let nx = ((p.x - rect.center().x) / (rect.width() * 0.5).max(1.0)).clamp(-1.0, 1.0);
                let ny = ((p.y - rect.center().y) / (rect.height() * 0.5).max(1.0)).clamp(-1.0, 1.0);
                (nx * 0.45, ny * 0.35)
            })
            .unwrap_or((0.0, 0.0));

        match self.preset {
            VisualizerPreset::BlurredCover => return,
            VisualizerPreset::StarFox3DS => {
                self.paint_starfox(painter, rect, dt, parallax, input, audio, palette);
            }
            VisualizerPreset::Excitebike3DS => {
                self.paint_excitebike(painter, rect, dt, input, audio, palette);
            }
            VisualizerPreset::GameAndWatch3DS => {
                self.paint_game_and_watch(painter, rect, dt, input, audio, palette);
            }
            VisualizerPreset::Clockwork3DS => {
                self.paint_clockwork(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::CyberGrid3DS => {
                self.paint_cybergrid(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::Kaleidoscope3DS => {
                self.paint_kaleidoscope(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::PlasmaWarp => {
                self.paint_plasma_warp(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::SpectrumBars => {
                self.paint_spectrum_bars(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::CircularScope => {
                self.paint_circular_scope(painter, rect, parallax, audio, palette);
            }
            VisualizerPreset::AuroraCurtain => {
                self.paint_aurora_curtain(painter, rect, parallax, audio, palette);
            }
            VisualizerPreset::VfdMatrixScope => {
                self.paint_vfd_matrix_scope(painter, rect, audio, palette);
            }
            VisualizerPreset::AudioLavaLamp => {
                self.paint_lava_lamp(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::BouncingSlimes => {
                self.paint_bouncing_slimes(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::PinballMatrix => {
                self.paint_pinball_matrix(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::FireworksShow => {
                self.paint_fireworks_show(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::EqualizerCity => {
                self.paint_eq_city(painter, rect, parallax, audio, palette);
            }
            VisualizerPreset::RhythmHighway => {
                self.paint_rhythm_highway(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::SpirographLissajous => {
                self.paint_spirograph_lissajous(painter, rect, parallax, audio, palette);
            }
            VisualizerPreset::SacredGeometry => {
                self.paint_sacred_geometry(painter, rect, parallax, audio, palette);
            }
            VisualizerPreset::VoronoiCells => {
                self.paint_voronoi_cells(painter, rect, parallax, audio, palette);
            }
            VisualizerPreset::LiquidRipples => {
                self.paint_liquid_ripples(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::DNAHelix => {
                self.paint_dna_helix(painter, rect, parallax, audio, palette);
            }
            VisualizerPreset::GravityBlackHole => {
                self.paint_event_horizon(painter, rect, parallax, audio, palette);
            }
            VisualizerPreset::TestTunnel3DS => {
                self.paint_legacy_tunnel(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::TestStarfield3DS => {
                self.paint_legacy_starfield(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::TestOcean3DS => {
                self.paint_legacy_ocean(painter, rect, dt, parallax, audio, palette);
            }
            VisualizerPreset::TestSkyline3DS => {
                self.paint_legacy_skyline(painter, rect, dt, parallax, audio, palette);
            }
        }
        self.creative.prev_bands = audio.bands;

        // Soft idle wash so a paused or silent track still has a little life.
        if audio.energy < 0.08 {
            let pulse = 0.04 + 0.03 * (self.time * 1.3).sin().abs();
            painter.rect_filled(rect, 0.0, palette[0].linear_multiply(pulse * (1.0 - audio.energy * 8.0).clamp(0.0, 1.0)));
        }

        if self.dim_alpha > 0.0 {
            let alpha = (self.dim_alpha.clamp(0.0, 0.85) * 255.0) as u8;
            painter.rect_filled(rect, 0.0, Color32::from_black_alpha(alpha));
        }

        paint_vignette(painter, rect);
    }

    /// Now Playing's bottom bars: smoothed, peak-capped, and fitted to the window.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_overlay_bars(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        bottom: f32,
        dt: f32,
        bars: &[f32],
        live: bool,
        accent: Color32,
        palette: [Color32; 3],
    ) {
        if rect.width() <= 8.0 || rect.height() <= 8.0 {
            return;
        }
        self.overlay.update(bars, dt, live);
        let n = crate::audio::spectrum::BARS;
        let gap = (rect.width() * 0.008).clamp(2.0, 5.0);
        let (pad, w, gap) = bar_metrics(rect.width(), n, gap, rect.width() * 0.03);
        let max_h = (rect.height() * 0.20).clamp(18.0, 140.0);
        let bottom = bottom.clamp(rect.top() + max_h + 4.0, rect.bottom() - 2.0);
        for i in 0..n {
            let v = self.overlay.shown[i];
            let peak = self.overlay.peaks.caps[i];
            let h = (v * max_h).max(2.0);
            let x = rect.left() + pad + i as f32 * (w + gap);
            let x1 = (x + w).min(rect.right() - pad * 0.25);
            if x1 <= x {
                continue;
            }
            let top = bottom - h;
            let frac = i as f32 / (n - 1).max(1) as f32;
            let col = if frac < 0.5 { lerp_color(palette[0], accent, 0.35 + frac) } else { lerp_color(accent, palette[2], (frac - 0.5) * 1.4) };
            painter.rect_filled(Rect::from_min_max(Pos2::new(x - 1.0, top - 2.0), Pos2::new(x1 + 1.0, bottom + 1.0)), (w * 0.4).min(4.0), col.linear_multiply(0.10 + v * 0.12));
            add_quad_gradient(
                painter,
                [Pos2::new(x, top), Pos2::new(x1, top), Pos2::new(x1, bottom), Pos2::new(x, bottom)],
                [lerp_color(col, Color32::WHITE, 0.28).linear_multiply(0.55 + v * 0.3), lerp_color(col, Color32::WHITE, 0.28).linear_multiply(0.55 + v * 0.3), col.linear_multiply(0.28), col.linear_multiply(0.28)],
            );
            let cap_y = (bottom - peak * max_h).clamp(rect.top() + 2.0, bottom);
            painter.rect_filled(Rect::from_min_max(Pos2::new(x, cap_y - 2.2), Pos2::new(x1, cap_y)), 1.0, lerp_color(col, Color32::WHITE, 0.45).linear_multiply(0.7));
        }
    }

    pub fn overlay_alive(&self) -> bool {
        self.overlay.alive()
    }

    pub fn reset_track_fx(&mut self) {
        self.modern.peaks.reset();
        self.overlay.reset();
    }

    pub fn note_track(&mut self, hash: u64) {
        if hash != 0 && hash != self.last_track_hash {
            self.last_track_hash = hash;
            self.reset_track_fx();
        }
    }

    // -------------------------------------------------------------- Studio / Non-3DS Visualizers

    fn paint_plasma_warp(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        parallax: (f32, f32),
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(6, 5, 12));
        if self.envelopes.kick_punch > 0.7 {
            self.modern.shockwave = 0.02;
        } else if self.modern.shockwave > 0.0 {
            self.modern.shockwave += dt * (1.2 + self.envelopes.smooth_energy);
            if self.modern.shockwave > 1.3 {
                self.modern.shockwave = 0.0;
            }
        }
        let cols = 20usize;
        let rows = 14usize;
        let mut mesh = egui::Mesh::default();
        let t = self.time * (0.7 + self.envelopes.smooth_energy * 0.9);
        for r in 0..=rows {
            let v = r as f32 / rows as f32;
            for c in 0..=cols {
                let u = c as f32 / cols as f32;
                let warp_x = (v * TAU * 1.4 + t).sin() * 14.0 * (0.4 + audio.mid) + parallax.0 * 24.0;
                let warp_y = (u * TAU * 1.2 - t * 0.8).cos() * 14.0 * (0.4 + audio.bass) + parallax.1 * 24.0;
                let px = rect.left() + u * rect.width() + warp_x;
                let py = rect.top() + v * rect.height() + warp_y;
                let phase = ((u * 4.5 + t * 0.6).sin() + (v * 3.8 - t * 0.5).cos() + ((u + v) * 3.0 + t).sin()) * 0.333;
                let band = audio.bands[(c + r * 3) % 32];
                let mix = (phase * 0.5 + 0.5 + band * 0.35).clamp(0.0, 1.0);
                let base_col = if mix < 0.5 {
                    lerp_color(palette[0], palette[1], mix * 2.0)
                } else {
                    lerp_color(palette[1], palette[2], (mix - 0.5) * 2.0)
                };
                let intensity = (0.32 + self.envelopes.kick_punch * 0.25 + band * 0.42).clamp(0.0, 1.0);
                mesh.colored_vertex(Pos2::new(px, py), base_col.linear_multiply(intensity));
            }
        }
        let stride = (cols + 1) as u32;
        for r in 0..rows as u32 {
            for c in 0..cols as u32 {
                let i0 = r * stride + c;
                let i1 = i0 + 1;
                let i2 = i0 + stride;
                let i3 = i2 + 1;
                mesh.add_triangle(i0, i1, i2);
                mesh.add_triangle(i1, i3, i2);
            }
        }
        painter.add(Shape::mesh(mesh));

        // Harmonic Lissajous glow ribbons
        let center = rect.center() + Vec2::new(parallax.0 * 30.0, parallax.1 * 20.0);
        let rx = rect.width() * (0.28 + self.envelopes.kick_punch * 0.08);
        let ry = rect.height() * (0.28 + audio.mid * 0.08);
        for pass in 0..2 {
            let pts: Vec<Pos2> = (0..=96)
                .map(|k| {
                    let a = (k as f32 / 96.0) * TAU;
                    let b = audio.bands[k % 32];
                    let mul = 1.0 + b * 0.25;
                    let x = center.x + (a * (2.0 + pass as f32) + self.time * 1.1).sin() * rx * mul;
                    let y = center.y + (a * 3.0 - self.time * 0.85).cos() * ry * mul;
                    Pos2::new(x, y)
                })
                .collect();
            let col = palette[(pass + 1) % 3].linear_multiply(0.55 + self.envelopes.snare_flash * 0.45);
            painter.add(Shape::line(pts, Stroke::new(5.5, col.linear_multiply(0.24))));
        }

        if self.modern.shockwave > 0.0 {
            let radius = self.modern.shockwave * rect.width().max(rect.height()) * 0.6;
            let fade = (1.0 - (self.modern.shockwave / 1.3)).clamp(0.0, 1.0);
            painter.circle_stroke(center, radius, Stroke::new(3.5, palette[2].linear_multiply(fade * 0.65)));
        }
    }

    fn paint_spectrum_bars(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        parallax: (f32, f32),
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        let sky_top = lerp_color(Color32::from_rgb(6, 7, 14), palette[0], 0.08);
        let sky_bot = lerp_color(Color32::from_rgb(10, 8, 20), palette[1], 0.12);
        add_quad_gradient(painter, [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()], [sky_top, sky_top, sky_bot, sky_bot]);
        let bars = 32usize;
        let (pad_x, bw, gap) = bar_metrics(rect.width(), bars, (rect.width() * 0.012).clamp(2.0, 7.0), rect.width() * 0.055);
        let base_y = (rect.bottom() - rect.height() * 0.13 + parallax.1 * 12.0).clamp(rect.top() + 24.0, rect.bottom() - 8.0);
        let max_h = (base_y - rect.top() - rect.height() * 0.10).max(18.0);
        let idle = 0.028 + 0.012 * (self.time * 1.6).sin();

        for i in 0..bars {
            let live = finite01(audio.bands[i]).powf(0.86);
            let floor = idle * (1.0 - audio.energy * 0.85);
            let target = (live.max(floor) * (0.96 + self.envelopes.kick_punch * 0.18)).clamp(0.0, 1.0);
            let peak = self.modern.peaks.follow(i, target, dt);
            let h = (target * max_h).max(2.0);
            let x0 = (rect.left() + pad_x + i as f32 * (bw + gap) + parallax.0 * 10.0).max(rect.left() + 1.0);
            let x1 = (x0 + bw).min(rect.right() - 1.0);
            if x1 <= x0 {
                continue;
            }
            let top = (base_y - h).max(rect.top() + 2.0);
            painter.rect_filled(Rect::from_min_max(Pos2::new(x0 - 1.5, top - 3.0), Pos2::new(x1 + 1.5, base_y + 2.0)), (bw * 0.45).min(5.0), palette[i % 3].linear_multiply(0.10 + target * 0.16));
            let segs = ((h / 7.0).ceil() as usize).clamp(1, 28);
            for s in 0..segs {
                let frac = s as f32 / segs.max(1) as f32;
                let col = if frac < 0.55 { lerp_color(palette[0], palette[1], frac / 0.55) } else { lerp_color(palette[1], palette[2], (frac - 0.55) / 0.45) };
                let sy1 = base_y - s as f32 * (h / segs as f32);
                let sy0 = (sy1 - (h / segs as f32) * 0.72).max(top);
                painter.rect_filled(Rect::from_min_max(Pos2::new(x0, sy0), Pos2::new(x1, sy1)), (bw * 0.28).min(2.4), col.linear_multiply(0.78 + target * 0.2));
            }
            let cap = lerp_color(palette[2], Color32::WHITE, 0.28 + peak * 0.25);
            let cap_y = (base_y - peak * max_h).clamp(rect.top() + 2.0, base_y);
            painter.rect_filled(Rect::from_min_max(Pos2::new(x0, cap_y - 3.2), Pos2::new(x1, cap_y)), 1.2, cap.linear_multiply(0.95));
            let refl_h = (h * 0.20).min(rect.bottom() - base_y - 3.0).max(0.0);
            if refl_h > 1.0 {
                painter.rect_filled(Rect::from_min_max(Pos2::new(x0, base_y + 3.0), Pos2::new(x1, base_y + 3.0 + refl_h)), 1.2, palette[0].linear_multiply(0.14));
            }
        }
    }

    fn paint_circular_scope(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        parallax: (f32, f32),
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(6, 8, 16));
        let center = rect.center() + Vec2::new(parallax.0 * 32.0, parallax.1 * 24.0);
        let base_r = rect.height().min(rect.width()) * 0.24;

        for ring in 0..3 {
            let mul = 1.0 + ring as f32 * 0.28 + self.envelopes.kick_punch * 0.14;
            let spin = self.time * (0.45 - ring as f32 * 0.2) * if ring % 2 == 0 { 1.0 } else { -1.0 };
            let pts_count = 96usize;
            let mut pts = Vec::with_capacity(pts_count + 1);
            for k in 0..=pts_count {
                let a = (k as f32 / pts_count as f32) * TAU;
                let band_a = audio.bands[(k * 32 / pts_count) % 32];
                let wave = ((a * (6.0 + ring as f32 * 2.0) + spin * 3.0).sin()) * (8.0 + audio.treble * 26.0);
                let r = base_r * mul + band_a * 72.0 + wave;
                pts.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
            }
            let col = palette[ring % 3].linear_multiply(0.85);
            painter.add(Shape::line(pts.clone(), Stroke::new(6.0, col.linear_multiply(0.18))));
            painter.add(Shape::line(pts, Stroke::new(2.0 + self.envelopes.snare_flash * 1.4, col)));
        }

        // Orbiting harmonic nodes
        for i in 0..24 {
            let a = (i as f32 / 24.0) * TAU + self.time * 0.6;
            let band = audio.bands[i];
            let r = base_r * 1.95 + band * 55.0;
            let pos = Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r);
            painter.circle_filled(pos, 2.2 + band * 4.5, palette[i % 3].linear_multiply(0.75));
        }
    }

    fn paint_aurora_curtain(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        parallax: (f32, f32),
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(4, 8, 18));
        // Subtle night sky stars
        for s in &self.legacy.stars {
            let px = rect.left() + ((s.x * 0.14 + 0.5).clamp(0.02, 0.98)) * rect.width() + parallax.0 * 14.0;
            let py = rect.top() + ((s.y * 0.12 + 0.35).clamp(0.02, 0.68)) * rect.height() + parallax.1 * 10.0;
            let twinkle = 0.35 + 0.65 * ((self.time * 2.0 + s.z).sin().abs()) * (0.6 + audio.treble * 0.5);
            painter.circle_filled(Pos2::new(px, py), 1.3, Color32::from_white_alpha((twinkle * 180.0) as u8));
        }

        for layer in 0..3 {
            let fl = layer as f32;
            let cols = 32usize;
            let mut mesh = egui::Mesh::default();
            let base_y = rect.top() + rect.height() * (0.28 + fl * 0.11) + parallax.1 * (16.0 + fl * 8.0);
            for c in 0..=cols {
                let u = c as f32 / cols as f32;
                let x = rect.left() + u * rect.width();
                let band = audio.bands[(c + layer * 4) % 32];
                let wave = (u * 5.0 + self.time * (0.45 + fl * 0.15) + fl).sin() * (28.0 + audio.mid * 36.0);
                let top_y = base_y + wave - (65.0 + band * 150.0 + self.envelopes.kick_punch * 45.0);
                let bot_y = base_y + wave + 55.0;
                let col = palette[(layer + (c / 11)) % 3];
                let top_col = col.linear_multiply(0.02);
                let mid_col = col.linear_multiply(0.32 + band * 0.45 + self.envelopes.snare_flash * 0.2);
                mesh.colored_vertex(Pos2::new(x, top_y), top_col);
                mesh.colored_vertex(Pos2::new(x, (top_y + bot_y) * 0.5), mid_col);
                mesh.colored_vertex(Pos2::new(x, bot_y), Color32::TRANSPARENT);
            }
            for c in 0..cols as u32 {
                let b = c * 3;
                mesh.add_triangle(b, b + 3, b + 1);
                mesh.add_triangle(b + 3, b + 4, b + 1);
                mesh.add_triangle(b + 1, b + 4, b + 2);
                mesh.add_triangle(b + 4, b + 5, b + 2);
            }
            painter.add(Shape::mesh(mesh));
        }
    }

    fn paint_vfd_matrix_scope(&mut self, painter: &egui::Painter, rect: Rect, audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(2, 6, 12));
        let phosphor = palette[0];
        let bright = lerp_color(phosphor, Color32::WHITE, 0.35);
        // Perspective dot grid
        let horizon = rect.top() + rect.height() * 0.46;
        let rows = 8;
        for r in 0..rows {
            let t = r as f32 / rows as f32;
            let y = egui::lerp(horizon..=rect.bottom(), t * t);
            painter.hline(rect.x_range(), y, Stroke::new(1.0, phosphor.linear_multiply(0.18 + t * 0.25)));
        }
        for i in -8..=8 {
            let fi = i as f32 / 8.0;
            let top = Pos2::new(rect.center().x + fi * rect.width() * 0.18, horizon);
            let bot = Pos2::new(rect.center().x + fi * rect.width() * 0.85, rect.bottom());
            painter.line_segment([top, bot], Stroke::new(1.0, phosphor.linear_multiply(0.2)));
        }
        // Segmented VFD phosphor matrix cells
        let cols = 28usize;
        let pad_x = rect.width() * 0.08;
        let cell_w = ((rect.width() - pad_x * 2.0) / cols as f32).max(6.0);
        let max_rows = 18usize;
        let cell_h = (rect.height() * 0.44 / max_rows as f32).max(4.0);
        let base_y = horizon - 12.0;
        for c in 0..cols {
            let band = audio.bands[(c * 32 / cols) % 32];
            let lit_rows = ((band * max_rows as f32) as usize).min(max_rows);
            for r in 0..max_rows {
                let x = rect.left() + pad_x + c as f32 * cell_w + 1.5;
                let y = base_y - (r as f32 + 1.0) * cell_h;
                let r_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(cell_w - 3.0, cell_h - 2.0));
                let col = if r < lit_rows {
                    if r > max_rows - 4 { palette[1] } else if r == lit_rows - 1 { bright } else { phosphor }
                } else {
                    phosphor.linear_multiply(0.08)
                };
                painter.rect_filled(r_rect, 1.0, col);
            }
        }
        paint_scanlines(painter, rect, 28);
    }

    // -------------------------------------------------------------- Fun & Playful Visualizers

    fn paint_lava_lamp(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        self.creative.lava_phase += dt * (0.24 + self.envelopes.smooth_energy * 0.18);
        let lp = self.creative.lava_phase;
        let top = lerp_color(Color32::from_rgb(8, 5, 16), palette[0], 0.14);
        let bot = lerp_color(Color32::from_rgb(18, 8, 24), palette[1], 0.22);
        add_quad_gradient(painter, [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()], [top, top, bot, bot]);
        let min_d = rect.width().min(rect.height());
        let env = &self.envelopes;

        // Warm lamp base & top convective glow
        let glow_alpha = 0.10 + env.smooth_energy * 0.10 + audio.bass * 0.06;
        painter.circle_filled(Pos2::new(rect.center().x, rect.bottom() + min_d * 0.25), min_d * 0.72, palette[1].linear_multiply(glow_alpha));
        painter.circle_filled(Pos2::new(rect.center().x, rect.top() - min_d * 0.25), min_d * 0.58, palette[0].linear_multiply(glow_alpha * 0.75));

        for i in 0..11 {
            let fi = i as f32;
            let band = audio.bands[(i * 2) % 32];
            let speed = 0.22 + (i % 4) as f32 * 0.065;
            let y_norm = 1.18 - ((lp * speed + fi * 0.37) % 1.38);
            let wobble = (lp * (0.65 + fi * 0.09) + fi * 1.7).sin() * 0.055;
            let x_norm = 0.16 + ((fi * 0.6180339) % 0.68) + wobble + parallax.0 * 0.035;
            let cx = rect.left() + x_norm * rect.width();
            let cy = rect.top() + y_norm * rect.height() + parallax.1 * 14.0;
            let pulse = 1.0 + env.smooth_energy * 0.12 + band * 0.08;
            let base_r = min_d * (0.048 + (i % 5) as f32 * 0.017) * pulse;
            let stretch = 1.10 + (lp * 0.65 + fi * 1.1).sin().abs() * 0.14 + audio.bass * 0.08;
            let col = lerp_color(palette[i % 3], palette[(i + 1) % 3], ((lp * 0.15 + fi * 0.2).sin() * 0.5 + 0.5).clamp(0.0, 1.0));
            painter.circle_filled(Pos2::new(cx, cy), base_r * 1.65, col.linear_multiply(0.11));
            painter.circle_filled(Pos2::new(cx, cy), base_r * 1.18, col.linear_multiply(0.28));
            let pts: Vec<Pos2> = (0..=28)
                .map(|k| {
                    let a = (k as f32 / 28.0) * TAU;
                    let r_wobble = 1.0 + (a * 3.0 + lp * 0.8 + fi).sin() * 0.055 + (a * 2.0 - lp * 0.5).cos() * 0.035;
                    Pos2::new(cx + a.cos() * base_r * r_wobble, cy + a.sin() * base_r * stretch * r_wobble)
                })
                .collect();
            painter.add(Shape::convex_polygon(pts, lerp_color(col, Color32::WHITE, 0.22 + env.smooth_energy * 0.14).linear_multiply(0.84), Stroke::NONE));
            painter.circle_filled(Pos2::new(cx - base_r * 0.28, cy - base_r * 0.34), (base_r * 0.20).max(2.0), Color32::from_white_alpha(105));
        }
    }

    fn paint_bouncing_slimes(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(9, 10, 20));
        let floor_y = rect.bottom() - rect.height() * 0.16 + parallax.1 * 14.0;
        let floor_col = lerp_color(palette[0], palette[1], 0.5);
        add_quad_gradient(
            painter,
            [Pos2::new(rect.left(), floor_y), Pos2::new(rect.right(), floor_y), rect.right_bottom(), rect.left_bottom()],
            [floor_col.linear_multiply(0.28), floor_col.linear_multiply(0.28), Color32::from_rgb(5, 6, 12), Color32::from_rgb(5, 6, 12)],
        );
        add_glow_segment(painter, Pos2::new(rect.left(), floor_y), Pos2::new(rect.right(), floor_y), 2.0, palette[2], (self.envelopes.kick_punch * 0.7).max(0.25));

        let min_d = rect.width().min(rect.height());
        let global_hit = self.envelopes.kick_punch > 0.32 || self.envelopes.snare_flash > 0.34;
        for (i, slime) in self.creative.slimes.iter_mut().enumerate() {
            let b_idx = (i * 4 + 1).min(31);
            let band = audio.bands[b_idx];
            let delta = (band - self.creative.prev_bands[b_idx]).max(0.0);
            let groove = audio.energy > 0.10 && (self.time * 4.6 + slime.phase).sin() > 0.88;
            if slime.y <= 0.002 && (global_hit || delta > 0.042 || band > 0.36 || groove) {
                let boost = (delta * 4.5).clamp(0.0, 0.85) + self.envelopes.kick_punch * 0.65;
                slime.vy = 1.65 + band * 1.45 + boost;
                slime.squash = -0.44;
                if self.creative.slime_notes.len() < 18 && (delta > 0.035 || self.envelopes.kick_punch > 0.4) {
                    self.creative.slime_notes.push(NoteParticle {
                        x: slime.x,
                        y: floor_y - min_d * 0.08,
                        vy: min_d * (0.14 + band * 0.12),
                        life: 1.0,
                        color_idx: slime.color_idx,
                        double_note: (i + (self.time * 4.0) as usize).is_multiple_of(2),
                    });
                }
            }
            slime.vy -= 4.8 * dt;
            slime.y += slime.vy * dt;
            if slime.y < 0.0 {
                if slime.vy < -0.35 {
                    slime.squash = 0.52;
                }
                slime.y = 0.0;
                slime.vy = 0.0;
            }
            slime.squash += (0.0 - slime.squash) * (1.0 - (-dt * 14.0).exp());

            let sx = rect.left() + (slime.x + (self.time * 1.1 + slime.phase).sin() * (0.018 + audio.mid * 0.018) + parallax.0 * 0.04) * rect.width();
            let base_r = min_d * (0.050 + band * 0.018);
            let w_scale = (1.0 + slime.squash * 0.72).clamp(0.65, 1.55);
            let h_scale = (1.0 - slime.squash * 0.60 + (slime.vy.abs() * 0.14)).clamp(0.50, 1.65);
            let rx = base_r * w_scale;
            let ry = base_r * h_scale;
            let sy = floor_y - slime.y * rect.height() * 0.34;
            let col = palette[slime.color_idx];

            // Floor shadow & bounce glow puddle
            let shad_w = rx * (1.18 - slime.y * 0.35).clamp(0.42, 1.25);
            painter.rect_filled(Rect::from_center_size(Pos2::new(sx, floor_y + 3.0), Vec2::new(shad_w * 2.0, 5.5)), 2.8, Color32::from_black_alpha(125));
            painter.circle_filled(Pos2::new(sx, sy - ry * 0.55), rx * 1.48, col.linear_multiply(0.14 + band * 0.14));

            // Dome slime polygon
            let mut body: Vec<Pos2> = Vec::with_capacity(20);
            for k in 0..=16 {
                let a = std::f32::consts::PI * (k as f32 / 16.0);
                body.push(Pos2::new(sx - a.cos() * rx, sy - a.sin() * ry * 1.48));
            }
            painter.add(Shape::convex_polygon(body, lerp_color(col, Color32::WHITE, 0.22 + band * 0.2), Stroke::new(1.6, Color32::from_white_alpha(175))));
            // Glossy jelly highlight
            painter.circle_filled(Pos2::new(sx - rx * 0.34, sy - ry * 1.02), (base_r * 0.16).max(2.0), Color32::from_white_alpha(110));

            // Expressive eyes (happy arcs near apex!)
            let eye_y = sy - ry * 0.72;
            let airborne_joy = slime.y > 0.32 && slime.vy.abs() < 0.65;
            for ex in [-rx * 0.32, rx * 0.32] {
                if airborne_joy {
                    let e_r = (base_r * 0.16).max(3.0);
                    painter.line_segment([Pos2::new(sx + ex - e_r, eye_y + 1.5), Pos2::new(sx + ex, eye_y - 2.0)], Stroke::new(2.0, Color32::from_rgb(12, 14, 22)));
                    painter.line_segment([Pos2::new(sx + ex, eye_y - 2.0), Pos2::new(sx + ex + e_r, eye_y + 1.5)], Stroke::new(2.0, Color32::from_rgb(12, 14, 22)));
                } else {
                    painter.circle_filled(Pos2::new(sx + ex, eye_y), (base_r * 0.15).max(2.2), Color32::from_rgb(12, 14, 22));
                    painter.circle_filled(Pos2::new(sx + ex - 1.0, eye_y - 1.0), (base_r * 0.055).max(1.0), Color32::WHITE);
                }
            }
        }

        // Floating rising musical note particles
        let mut ni = 0;
        while ni < self.creative.slime_notes.len() {
            let np = &mut self.creative.slime_notes[ni];
            np.life -= dt * 0.95;
            if np.life <= 0.0 {
                self.creative.slime_notes.swap_remove(ni);
                continue;
            }
            np.y -= np.vy * dt;
            let nx = rect.left() + np.x * rect.width() + (np.life * 8.0).sin() * 8.0 + parallax.0 * 14.0;
            let ny = np.y;
            let fade = np.life.clamp(0.0, 1.0);
            let ncol = lerp_color(palette[np.color_idx], Color32::WHITE, 0.35).linear_multiply(fade);
            painter.circle_filled(Pos2::new(nx, ny), 3.6, ncol);
            painter.line_segment([Pos2::new(nx + 2.8, ny), Pos2::new(nx + 2.8, ny - 13.0)], Stroke::new(1.8, ncol));
            if np.double_note {
                painter.circle_filled(Pos2::new(nx + 9.0, ny + 1.5), 3.6, ncol);
                painter.line_segment([Pos2::new(nx + 11.8, ny + 1.5), Pos2::new(nx + 11.8, ny - 11.5)], Stroke::new(1.8, ncol));
                painter.line_segment([Pos2::new(nx + 2.8, ny - 13.0), Pos2::new(nx + 11.8, ny - 11.5)], Stroke::new(2.2, ncol));
            } else {
                painter.line_segment([Pos2::new(nx + 2.8, ny - 13.0), Pos2::new(nx + 8.5, ny - 9.5)], Stroke::new(2.0, ncol));
            }
            ni += 1;
        }
    }

    fn paint_pinball_matrix(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(6, 8, 18));
        let min_d = rect.width().min(rect.height());
        let env = &self.envelopes;

        // Playfield rails
        let rail_pad = rect.width() * 0.08;
        let table = Rect::from_min_max(Pos2::new(rect.left() + rail_pad, rect.top() + 18.0), Pos2::new(rect.right() - rail_pad, rect.bottom() - 18.0));
        painter.rect_stroke(table, 14.0, Stroke::new(2.5, palette[0].linear_multiply(0.45)), egui::StrokeKind::Inside);

        let bumpers = [
            (0.32_f32, 0.34_f32, 0.075_f32, 2usize, 0usize),
            (0.68, 0.34, 0.075, 6, 1),
            (0.50, 0.48, 0.085, 12, 2),
            (0.28, 0.65, 0.062, 18, 1),
            (0.72, 0.65, 0.062, 24, 0),
        ];

        for &(bx_n, by_n, br_n, band_idx, c_idx) in &bumpers {
            let bp = Pos2::new(rect.left() + bx_n * rect.width() + parallax.0 * 18.0, rect.top() + by_n * rect.height() + parallax.1 * 18.0);
            let mag = audio.bands[band_idx];
            let r = min_d * br_n * (1.0 + mag * 0.35 + env.kick_punch * 0.18);
            let col = palette[c_idx];
            painter.circle_filled(bp, r * 1.4, col.linear_multiply(0.12 + mag * 0.18));
            painter.circle_filled(bp, r, lerp_color(Color32::from_rgb(16, 18, 30), col, 0.42 + mag * 0.45));
            painter.circle_stroke(bp, r, Stroke::new(2.5 + env.snare_flash * 1.5, lerp_color(col, Color32::WHITE, mag * 0.6)));
            painter.circle_stroke(bp, r * 0.58, Stroke::new(1.5, Color32::from_white_alpha(170)));
        }

        let speed_mul = 0.7 + env.smooth_energy * 1.2 + env.kick_punch * 0.9;
        for ball in &mut self.creative.balls {
            ball.x += ball.vx * speed_mul * dt;
            ball.y += ball.vy * speed_mul * dt;
            if ball.x < 0.12 || ball.x > 0.88 {
                ball.vx = -ball.vx;
                ball.x = ball.x.clamp(0.12, 0.88);
            }
            if ball.y < 0.08 || ball.y > 0.92 {
                ball.vy = -ball.vy;
                ball.y = ball.y.clamp(0.08, 0.92);
            }
            for &(bx_n, by_n, br_n, _, c_idx) in &bumpers {
                let dx = ball.x - bx_n;
                let dy = ball.y - by_n;
                let d2 = dx * dx + dy * dy;
                let hit_r = br_n * 1.15;
                if d2 < hit_r * hit_r && d2 > 1e-6 {
                    let d = d2.sqrt();
                    let (nx, ny) = (dx / d, dy / d);
                    let dot = ball.vx * nx + ball.vy * ny;
                    ball.vx = (ball.vx - 2.0 * dot * nx).clamp(-0.85, 0.85);
                    ball.vy = (ball.vy - 2.0 * dot * ny).clamp(-0.85, 0.85);
                    ball.x = bx_n + nx * (hit_r + 0.005);
                    ball.y = by_n + ny * (hit_r + 0.005);
                    ball.color_idx = c_idx;
                }
            }
            let bp = Pos2::new(rect.left() + ball.x * rect.width(), rect.top() + ball.y * rect.height());
            let r = (min_d * 0.018).clamp(6.0, 12.0);
            let col = palette[ball.color_idx];
            painter.circle_filled(bp, r * 2.1, col.linear_multiply(0.2));
            painter.circle_filled(bp, r, lerp_color(col, Color32::WHITE, 0.65));
        }
    }

    fn paint_fireworks_show(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        let flash_glow = (self.envelopes.kick_punch * 0.14 + self.envelopes.snare_flash * 0.12).clamp(0.0, 0.25);
        let sky = lerp_color(Color32::from_rgb(4, 5, 13), palette[0], 0.08 + flash_glow * 0.5);
        painter.rect_filled(rect, 0.0, sky);
        self.creative.spawn_cd = (self.creative.spawn_cd - dt).max(0.0);

        let want_launch = self.envelopes.kick_punch > 0.28 || self.envelopes.snare_flash > 0.30 || audio.bass > 0.42 || audio.energy > 0.24;
        if want_launch && self.creative.spawn_cd <= 0.0 && self.creative.rockets.len() < 12 {
            let seed = self.time * 17.3 + audio.energy * 9.0;
            let x = 0.16 + (seed.sin().abs()) * 0.68;
            let target_y = 0.16 + ((seed * 1.7).cos().abs()) * 0.36;
            self.creative.rockets.push(FireworkRocket {
                x,
                y: 0.96,
                target_y,
                vy: -(0.78 + self.envelopes.smooth_energy * 0.55 + (seed * 0.7).cos().abs() * 0.25),
                color_idx: ((self.time * 7.0) as usize) % 3,
                burst_style: ((self.time * 3.0) as usize) % 3,
            });
            self.creative.spawn_cd = if self.envelopes.kick_punch > 0.55 { 0.11 } else { 0.19 };
        }

        // Advance rising mortar rockets & detonate at apex
        let mut ri = 0;
        while ri < self.creative.rockets.len() {
            let prev = {
                let r = &mut self.creative.rockets[ri];
                let p = Pos2::new(rect.left() + r.x * rect.width() + parallax.0 * 14.0, rect.top() + r.y * rect.height() + parallax.1 * 14.0);
                r.y += r.vy * dt;
                r.vy *= 1.0 - 0.55 * dt;
                p
            };
            let cur_y = self.creative.rockets[ri].y;
            let tgt_y = self.creative.rockets[ri].target_y;
            let rx = self.creative.rockets[ri].x;
            let c_idx = self.creative.rockets[ri].color_idx;
            let style = self.creative.rockets[ri].burst_style;
            let cur = Pos2::new(rect.left() + rx * rect.width() + parallax.0 * 14.0, rect.top() + cur_y * rect.height() + parallax.1 * 14.0);
            add_glow_segment(painter, prev, cur, 2.2, lerp_color(palette[c_idx], Color32::WHITE, 0.55), 0.7);
            if cur_y <= tgt_y || self.creative.rockets[ri].vy > -0.18 {
                let det = self.creative.rockets.swap_remove(ri);
                // Flash halo at detonation
                painter.circle_filled(cur, 34.0 + self.envelopes.kick_punch * 28.0, palette[det.color_idx].linear_multiply(0.32));
                if self.creative.sparks.len() < 240 {
                    let count = match det.burst_style {
                        0 => 32usize, // Chrysanthemum sphere
                        1 => 28usize, // Dual ring
                        _ => 24usize, // Golden willow trails
                    };
                    let phase = self.time * 9.1;
                    for k in 0..count {
                        let a = (k as f32 / count as f32) * TAU + (phase % 0.5);
                        let ring_mul = if style == 1 && k % 2 == 1 { 0.58 } else { 1.0 };
                        let spd = (0.18 + ((k as f32 * 0.43).sin().abs()) * 0.24 + audio.energy * 0.16) * ring_mul;
                        let max_l = if style == 2 { 1.35 } else { 0.95 + ((k % 4) as f32) * 0.18 };
                        self.creative.sparks.push(FireworkSpark {
                            x: det.x,
                            y: det.y,
                            vx: a.cos() * spd,
                            vy: a.sin() * spd,
                            life: max_l,
                            max_life: max_l,
                            color_idx: if style == 1 && k % 2 == 1 { (det.color_idx + 1) % 3 } else { (det.color_idx + (k % 2)) % 3 },
                        });
                    }
                }
            } else {
                ri += 1;
            }
        }

        // Sharp snare air-pops for instant micro-bursts on snappy snares
        if self.envelopes.snare_flash > 0.52 && self.creative.sparks.len() < 200 && self.creative.spawn_cd <= 0.08 {
            let seed = self.time * 23.1;
            let cx = 0.22 + (seed.cos().abs()) * 0.56;
            let cy = 0.20 + ((seed * 1.3).sin().abs()) * 0.32;
            let c_idx = ((self.time * 11.0) as usize) % 3;
            for k in 0..14 {
                let a = (k as f32 / 14.0) * TAU + seed;
                let spd = 0.16 + audio.treble * 0.18;
                self.creative.sparks.push(FireworkSpark {
                    x: cx,
                    y: cy,
                    vx: a.cos() * spd,
                    vy: a.sin() * spd,
                    life: 0.75,
                    max_life: 0.75,
                    color_idx: c_idx,
                });
            }
        }

        let mut i = 0;
        while i < self.creative.sparks.len() {
            let s = &mut self.creative.sparks[i];
            s.life -= dt;
            if s.life <= 0.0 {
                self.creative.sparks.swap_remove(i);
                continue;
            }
            let prev = Pos2::new(rect.left() + s.x * rect.width() + parallax.0 * 16.0, rect.top() + s.y * rect.height() + parallax.1 * 16.0);
            s.vy += 0.24 * dt;
            s.vx *= 1.0 - 0.85 * dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            let cur = Pos2::new(rect.left() + s.x * rect.width() + parallax.0 * 16.0, rect.top() + s.y * rect.height() + parallax.1 * 16.0);
            let fade = (s.life / s.max_life).clamp(0.0, 1.0);
            let col = lerp_color(palette[s.color_idx], Color32::WHITE, (fade * 0.45).clamp(0.0, 0.5)).linear_multiply(fade);
            add_glow_segment(painter, prev, cur, 2.0 * fade + 0.7, col, fade * 0.75);
            i += 1;
        }
    }

    fn paint_eq_city(&self, painter: &egui::Painter, rect: Rect, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        let sky_top = Color32::from_rgb(7, 9, 20);
        let sky_bot = lerp_color(Color32::from_rgb(20, 16, 40), palette[1], 0.22);
        add_quad_gradient(painter, [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()], [sky_top, sky_top, sky_bot, sky_bot]);

        // Sweeping spotlights behind buildings
        for s in 0..3 {
            let fx = rect.left() + (0.2 + s as f32 * 0.3) * rect.width();
            let sweep = (self.time * (0.7 + s as f32 * 0.25) + s as f32).sin() * rect.width() * 0.22;
            let p_top = Pos2::new(fx + sweep, rect.top());
            let p_bot = Pos2::new(fx, rect.bottom());
            add_tri_gradient(
                painter,
                [p_bot, Pos2::new(p_top.x - 42.0, p_top.y), Pos2::new(p_top.x + 42.0, p_top.y)],
                [palette[s % 3].linear_multiply(0.18 + self.envelopes.snare_flash * 0.14), Color32::TRANSPARENT, Color32::TRANSPARENT],
            );
        }

        let buildings = 22usize;
        let bw = rect.width() / buildings as f32;
        for b in 0..buildings {
            let bx = rect.left() + b as f32 * bw + parallax.0 * 14.0;
            let band = audio.bands[(b * 32) / buildings];
            let base_h = rect.height() * (0.24 + ((b as f32 * 2.13).sin().abs()) * 0.32);
            let h = base_h + band * rect.height() * 0.26;
            let b_rect = Rect::from_min_max(Pos2::new(bx + 2.0, rect.bottom() - h), Pos2::new(bx + bw - 2.0, rect.bottom()));
            painter.rect_filled(b_rect, 2.0, Color32::from_rgb(10, 12, 22));
            painter.rect_stroke(b_rect, 2.0, Stroke::new(1.0, palette[b % 3].linear_multiply(0.35)), egui::StrokeKind::Inside);

            // Equalizer lit window grid
            let rows = ((h / 14.0) as usize).clamp(2, 18);
            let lit_rows = (rows as f32 * (0.3 + band * 0.7)).round() as usize;
            let col = palette[(b / 2) % 3];
            for r in 0..lit_rows {
                for w_col in 0..2 {
                    let wy = b_rect.bottom() - 10.0 - r as f32 * 13.0;
                    let wx = b_rect.left() + 6.0 + w_col as f32 * (bw * 0.38);
                    if wx + 6.0 < b_rect.right() && wy > b_rect.top() + 4.0 {
                        let a = if r + 1 == lit_rows { 0.9 } else { 0.45 };
                        painter.rect_filled(Rect::from_min_size(Pos2::new(wx, wy), Vec2::new((bw * 0.24).clamp(4.0, 12.0), 6.0)), 1.0, col.linear_multiply(a));
                    }
                }
            }
        }

        // Neon diagonal rain streaks
        for r in 0..32 {
            let fr = r as f32;
            let rx = rect.left() + ((fr * 0.6180339 + self.time * 0.08) % 1.0) * rect.width();
            let ry = rect.top() + ((self.time * (0.9 + (r % 3) as f32 * 0.2) + fr * 0.31) % 1.0) * rect.height();
            painter.line_segment([Pos2::new(rx, ry), Pos2::new(rx - 5.0, ry + 18.0)], Stroke::new(1.1, palette[0].linear_multiply(0.28)));
        }
    }

    fn paint_rhythm_highway(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(7, 6, 15));
        let top_y = rect.top() + rect.height() * 0.14 + parallax.1 * 12.0;
        let bot_y = rect.bottom() - rect.height() * 0.08;
        let hit_y = rect.bottom() - rect.height() * 0.17;
        let top_hw = rect.width() * 0.11;
        let bot_hw = rect.width() * 0.42;
        let cx = rect.center().x + parallax.0 * 24.0;

        // 5 spectral lanes: detect per-band rising edges + rhythmic beat cadence so notes stream reliably
        self.creative.spawn_cd = (self.creative.spawn_cd - dt).max(0.0);
        self.creative.highway_beat_timer = (self.creative.highway_beat_timer - dt).max(0.0);
        let speed = 0.72 + self.envelopes.smooth_energy * 0.58;

        const LANE_RANGES: [(usize, usize); 5] = [(0, 5), (5, 10), (10, 17), (17, 24), (24, 32)];
        let mut lane_delta = [0.0_f32; 5];
        let mut lane_level = [0.0_f32; 5];
        let mut best_lane = 0usize;
        let mut best_score = -1.0_f32;
        for (l, &(s, e)) in LANE_RANGES.iter().enumerate() {
            let count = (e - s).max(1) as f32;
            let cur: f32 = audio.bands[s..e].iter().sum::<f32>() / count;
            let prev: f32 = self.creative.prev_bands[s..e].iter().sum::<f32>() / count;
            let d = (cur - prev).max(0.0);
            lane_level[l] = cur;
            lane_delta[l] = d;
            let score = d * 3.0 + cur * 0.45;
            if score > best_score {
                best_score = score;
                best_lane = l;
            }
        }
        let max_delta = lane_delta[best_lane];
        let beat_trigger = max_delta > 0.032
            || self.envelopes.kick_punch > 0.28
            || self.envelopes.snare_flash > 0.30
            || (self.creative.highway_beat_timer <= 0.0 && audio.energy > 0.04);

        if beat_trigger && self.creative.spawn_cd <= 0.0 && self.creative.notes.len() < 44 {
            self.creative.notes.push(RhythmNote { lane: best_lane, z: 0.015, color_idx: best_lane % 3 });
            // Double chord on strong transients or multi-band peaks
            let second_lane = (best_lane + 2 + ((self.time * 3.0) as usize % 2)) % 5;
            if self.envelopes.kick_punch > 0.48 || lane_delta[second_lane] > 0.038 {
                self.creative.notes.push(RhythmNote { lane: second_lane, z: 0.015, color_idx: second_lane % 3 });
            }
            self.creative.spawn_cd = 0.095;
            self.creative.highway_beat_timer = (0.34 - self.envelopes.smooth_energy * 0.14).clamp(0.15, 0.34);
        }

        // Highway deck trapezoid + glowing scrolling frets + 5 perspective lanes
        add_quad_gradient(
            painter,
            [Pos2::new(cx - top_hw, top_y), Pos2::new(cx + top_hw, top_y), Pos2::new(cx + bot_hw, bot_y), Pos2::new(cx - bot_hw, bot_y)],
            [Color32::from_rgb(13, 12, 24), Color32::from_rgb(13, 12, 24), Color32::from_rgb(24, 20, 42), Color32::from_rgb(24, 20, 42)],
        );
        // Perspective scrolling fret bars
        let fret_scroll = (self.time * speed * 4.5) % 1.0;
        for f in 0..8 {
            let zf = (f as f32 + fret_scroll) / 8.0;
            let persp = zf * zf * 0.55 + zf * 0.45;
            let fy = egui::lerp(top_y..=bot_y, persp);
            let hw = egui::lerp(top_hw..=bot_hw, persp);
            painter.line_segment([Pos2::new(cx - hw, fy), Pos2::new(cx + hw, fy)], Stroke::new(1.0 + persp * 1.1, palette[0].linear_multiply(0.14 + persp * 0.18)));
        }
        for l in 0..=5 {
            let u = (l as f32 / 5.0) * 2.0 - 1.0;
            let p0 = Pos2::new(cx + u * top_hw, top_y);
            let p1 = Pos2::new(cx + u * bot_hw, bot_y);
            painter.line_segment([p0, p1], Stroke::new(if l == 0 || l == 5 { 2.6 } else { 1.2 }, palette[0].linear_multiply(if l == 0 || l == 5 { 0.72 } else { 0.35 })));
        }

        // Strum line receptors
        let hit_t = (hit_y - top_y) / (bot_y - top_y).max(1.0);
        let hit_hw = egui::lerp(top_hw..=bot_hw, hit_t);
        for l in 0..5 {
            self.creative.lane_flash[l] = (self.creative.lane_flash[l] - dt * 4.5).max(0.0);
            let u = ((l as f32 + 0.5) / 5.0) * 2.0 - 1.0;
            let rx = cx + u * hit_hw;
            let col = palette[l % 3];
            let flash = self.creative.lane_flash[l].max(lane_level[l] * 0.45);
            let r = (rect.width() * 0.022).clamp(10.0, 19.0) * (1.0 + flash * 0.35);
            painter.circle_filled(Pos2::new(rx, hit_y), r * (1.1 + flash * 0.5), col.linear_multiply(0.18 + flash * 0.55));
            painter.circle_stroke(Pos2::new(rx, hit_y), r, Stroke::new(2.2, lerp_color(col, Color32::WHITE, flash)));
        }

        let mut i = 0;
        while i < self.creative.notes.len() {
            let n = &mut self.creative.notes[i];
            let prev_z = (n.z - 0.045).max(0.01);
            n.z += speed * dt;
            if (n.z - hit_t).abs() < 0.032 {
                self.creative.lane_flash[n.lane] = 1.0;
            }
            if n.z > 1.05 {
                self.creative.notes.swap_remove(i);
                continue;
            }
            let persp = n.z * n.z * 0.55 + n.z * 0.45;
            let prev_persp = prev_z * prev_z * 0.55 + prev_z * 0.45;
            let y = egui::lerp(top_y..=bot_y, persp);
            let py = egui::lerp(top_y..=bot_y, prev_persp);
            let hw = egui::lerp(top_hw..=bot_hw, persp);
            let phw = egui::lerp(top_hw..=bot_hw, prev_persp);
            let u = ((n.lane as f32 + 0.5) / 5.0) * 2.0 - 1.0;
            let x = cx + u * hw;
            let px = cx + u * phw;
            let nr = (rect.width() * 0.014 + persp * 11.0).clamp(5.0, 20.0);
            let col = palette[n.color_idx];
            add_glow_segment(painter, Pos2::new(px, py), Pos2::new(x, y), nr * 0.48, col.linear_multiply(0.55), 0.35);
            painter.circle_filled(Pos2::new(x, y), nr * 1.45, col.linear_multiply(0.24));
            painter.circle_filled(Pos2::new(x, y), nr, col);
            painter.circle_filled(Pos2::new(x, y), nr * 0.52, Color32::WHITE.linear_multiply(0.85));
            i += 1;
        }
    }

    // -------------------------------------------------------------- Abstract & Generative Visualizers

    fn paint_spirograph_lissajous(&self, painter: &egui::Painter, rect: Rect, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(6, 5, 13));
        let center = rect.center() + Vec2::new(parallax.0 * 32.0, parallax.1 * 24.0);
        let rx = rect.width() * (0.34 + self.envelopes.kick_punch * 0.05);
        let ry = rect.height() * (0.34 + audio.mid * 0.05);

        for (curve, &base_col) in palette.iter().enumerate() {
            let fc = curve as f32;
            let fx = 3.0 + fc;
            let fy = 4.0 + fc * 0.5;
            let phase = self.time * (0.45 + fc * 0.22) + fc * 1.1;
            let pts: Vec<Pos2> = (0..=160)
                .map(|k| {
                    let a = (k as f32 / 160.0) * TAU;
                    let mod_r = 1.0 + audio.bands[k % 32] * 0.16;
                    Pos2::new(
                        center.x + (a * fx + phase).sin() * rx * mod_r,
                        center.y + (a * fy - phase * 0.7).cos() * ry * mod_r,
                    )
                })
                .collect();
            let col = base_col.linear_multiply(0.65 + self.envelopes.snare_flash * 0.35);
            add_glow_line(painter, &pts, 1.4 + fc * 0.3, col, self.envelopes.snare_flash * 0.5);
        }
    }

    fn paint_sacred_geometry(&self, painter: &egui::Painter, rect: Rect, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(7, 6, 15));
        let center = rect.center() + Vec2::new(parallax.0 * 28.0, parallax.1 * 28.0);
        let max_r = rect.width().min(rect.height()) * (0.40 + self.envelopes.kick_punch * 0.04);

        // Flower of Life rings + rotating sacred stars
        let petal_count = 12usize;
        let ring_r = max_r * (0.38 + audio.bass * 0.12);
        for p in 0..petal_count {
            let a = (p as f32 / petal_count as f32) * TAU + self.time * 0.22;
            let band = audio.bands[(p * 2) % 32];
            let pc = center + Vec2::new(a.cos(), a.sin()) * ring_r;
            let col = palette[p % 3].linear_multiply(0.32 + band * 0.45);
            painter.circle_stroke(pc, ring_r * (0.9 + band * 0.2), Stroke::new(1.5 + self.envelopes.snare_flash, col));
        }
        for layer in 0..4 {
            let fl = layer as f32;
            let sides = 3 + layer * 3;
            let dir = if layer % 2 == 0 { 1.0 } else { -1.0 };
            let r = max_r * (0.28 + fl * 0.22 + audio.bands[layer * 7] * 0.08);
            let rot = self.time * (0.25 + fl * 0.08) * dir;
            let mut pts: Vec<Pos2> = (0..sides)
                .map(|s| {
                    let a = (s as f32 / sides as f32) * TAU + rot;
                    center + Vec2::new(a.cos(), a.sin()) * r
                })
                .collect();
            if let Some(&first) = pts.first() {
                pts.push(first);
            }
            add_glow_line(painter, &pts, 1.4, palette[layer % 3], self.envelopes.kick_punch * 0.5);
        }
        painter.circle_filled(center, max_r * 0.12 * (1.0 + self.envelopes.kick_punch * 0.5), palette[2].linear_multiply(0.45));
    }

    fn paint_voronoi_cells(&self, painter: &egui::Painter, rect: Rect, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(6, 7, 14));
        let sites = 18usize;
        let pts: Vec<(Pos2, usize, f32)> = (0..sites)
            .map(|i| {
                let fi = i as f32;
                let bx = 0.12 + ((fi * 0.6180339) % 0.76);
                let by = 0.12 + ((fi * 0.3712 + 0.17) % 0.76);
                let dx = (self.time * (0.45 + (i % 3) as f32 * 0.15) + fi).sin() * 0.06;
                let dy = (self.time * (0.38 + (i % 4) as f32 * 0.12) + fi * 1.4).cos() * 0.06;
                let pos = Pos2::new(rect.left() + (bx + dx + parallax.0 * 0.04) * rect.width(), rect.top() + (by + dy + parallax.1 * 0.04) * rect.height());
                (pos, i % 3, audio.bands[(i * 32) / sites])
            })
            .collect();

        let cell_r = rect.width().min(rect.height()) * (0.14 + self.envelopes.kick_punch * 0.03);
        for (idx, &(site, c_idx, band)) in pts.iter().enumerate() {
            let sides = 6 + (idx % 3);
            let r = cell_r * (0.85 + band * 0.45);
            let rot = self.time * 0.18 + idx as f32 * 0.5;
            let poly: Vec<Pos2> = (0..sides)
                .map(|s| {
                    let a = (s as f32 / sides as f32) * TAU + rot;
                    let nr = r * (0.85 + 0.25 * (a * 2.0 + idx as f32).sin());
                    site + Vec2::new(a.cos(), a.sin()) * nr
                })
                .collect();
            let fill = palette[c_idx].linear_multiply(0.14 + band * 0.28 + self.envelopes.kick_punch * 0.12);
            let edge = palette[(c_idx + 1) % 3].linear_multiply(0.45 + self.envelopes.snare_flash * 0.35);
            painter.add(Shape::convex_polygon(poly, fill, Stroke::new(1.5, edge)));
            painter.circle_filled(site, 2.5 + band * 4.5, lerp_color(palette[c_idx], Color32::WHITE, 0.45));
        }
    }

    fn paint_liquid_ripples(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(5, 9, 18));
        self.creative.spawn_cd = (self.creative.spawn_cd - dt).max(0.0);
        if (self.envelopes.kick_punch > 0.55 || self.envelopes.snare_flash > 0.6) && self.creative.spawn_cd <= 0.0 && self.creative.ripples.len() < 26 {
            let seed = self.time * 7.3;
            self.creative.ripples.push(RippleRing {
                x: 0.22 + (seed.sin().abs()) * 0.56,
                y: 0.22 + ((seed * 1.4).cos().abs()) * 0.56,
                radius: 0.01,
                alpha: 1.0,
                color_idx: ((self.time * 3.0) as usize) % 3,
            });
            self.creative.spawn_cd = 0.18;
        }
        let max_d = rect.width().max(rect.height()) * 0.65;
        let mut i = 0;
        while i < self.creative.ripples.len() {
            let rp = &mut self.creative.ripples[i];
            rp.radius += dt * (0.28 + self.envelopes.smooth_energy * 0.35);
            rp.alpha -= dt * 0.52;
            if rp.alpha <= 0.0 {
                self.creative.ripples.swap_remove(i);
                continue;
            }
            let c = Pos2::new(rect.left() + rp.x * rect.width() + parallax.0 * 24.0, rect.top() + rp.y * rect.height() + parallax.1 * 24.0);
            let col = palette[rp.color_idx].linear_multiply(rp.alpha.clamp(0.0, 1.0));
            painter.circle_stroke(c, rp.radius * max_d, Stroke::new(2.2 + self.envelopes.kick_punch * 2.0, col));
            painter.circle_stroke(c, (rp.radius * 0.72) * max_d, Stroke::new(1.1, col.linear_multiply(0.55)));
            i += 1;
        }

        // Standing harmonic wave across middle
        let pts: Vec<Pos2> = (0..=64)
            .map(|k| {
                let u = k as f32 / 64.0;
                let band = audio.bands[k % 32];
                let y = rect.center().y + (u * TAU * 3.0 + self.time * 2.4).sin() * (22.0 + band * 70.0) + parallax.1 * 20.0;
                Pos2::new(rect.left() + u * rect.width(), y)
            })
            .collect();
        add_glow_line(painter, &pts, 1.8, palette[1], self.envelopes.snare_flash * 0.5);
    }

    fn paint_dna_helix(&self, painter: &egui::Painter, rect: Rect, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(7, 7, 16));
        let steps = 32usize;
        let pad_x = rect.width() * 0.08;
        let span_w = (rect.width() - pad_x * 2.0).max(80.0);
        let cy = rect.center().y + parallax.1 * 28.0;
        let amp = rect.height() * (0.20 + self.envelopes.kick_punch * 0.06);

        let mut top_pts = Vec::with_capacity(steps);
        let mut bot_pts = Vec::with_capacity(steps);
        for (i, &band) in audio.bands.iter().enumerate().take(steps) {
            let u = i as f32 / (steps - 1) as f32;
            let x = rect.left() + pad_x + u * span_w + parallax.0 * 18.0;
            let angle = u * TAU * 2.2 + self.time * (1.4 + self.envelopes.smooth_energy * 1.4);
            let local_amp = amp * (0.85 + band * 0.55);
            let y1 = cy + angle.sin() * local_amp;
            let y2 = cy - angle.sin() * local_amp;
            let z = angle.cos();
            let depth = (z * 0.35 + 0.65).clamp(0.25, 1.0);
            top_pts.push(Pos2::new(x, y1));
            bot_pts.push(Pos2::new(x, y2));

            let rung_col = palette[2].linear_multiply(depth * (0.35 + band * 0.55));
            painter.line_segment([Pos2::new(x, y1), Pos2::new(x, y2)], Stroke::new(1.5 + band * 2.0, rung_col));
            let node_r = 3.2 + depth * 4.0 + band * 4.0;
            painter.circle_filled(Pos2::new(x, y1), node_r, palette[0].linear_multiply(depth));
            painter.circle_filled(Pos2::new(x, y2), node_r, palette[1].linear_multiply(depth));
        }
        add_glow_line(painter, &top_pts, 1.6, palette[0], self.envelopes.snare_flash * 0.4);
        add_glow_line(painter, &bot_pts, 1.6, palette[1], self.envelopes.snare_flash * 0.4);
    }

    fn paint_event_horizon(&self, painter: &egui::Painter, rect: Rect, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(3, 3, 9));
        let center = rect.center() + Vec2::new(parallax.0 * 32.0, parallax.1 * 24.0);
        let core_r = rect.width().min(rect.height()) * (0.11 + self.envelopes.kick_punch * 0.02);

        // Polar relativistic jets pulsing with kick & treble
        let jet_len = rect.height() * (0.36 + self.envelopes.kick_punch * 0.14);
        for dir in [-1.0_f32, 1.0_f32] {
            add_tri_gradient(
                painter,
                [center + Vec2::new(-core_r * 0.35, 0.0), center + Vec2::new(core_r * 0.35, 0.0), Pos2::new(center.x, center.y + dir * jet_len)],
                [palette[2].linear_multiply(0.45), palette[2].linear_multiply(0.45), Color32::TRANSPARENT],
            );
        }

        // Accretion disk elliptical orbital streaks
        let tilt = 0.28 + parallax.1 * 0.12;
        for orbit in 0..16 {
            let fo = orbit as f32;
            let band = audio.bands[(orbit * 2) % 32];
            let r = core_r * (1.25 + fo * 0.24) * (1.0 + band * 0.15);
            let spin = self.time * (2.6 / (1.0 + fo * 0.18)) * (1.0 + self.envelopes.smooth_energy * 0.9);
            let arc_len = 1.4 + band * 1.2;
            let pts: Vec<Pos2> = (0..=18)
                .map(|k| {
                    let a = spin + fo * 0.9 + (k as f32 / 18.0) * arc_len;
                    Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r * tilt)
                })
                .collect();
            let col = lerp_color(palette[orbit % 2], palette[2], band);
            add_glow_line(painter, &pts, 1.3 + band * 1.8, col, self.envelopes.snare_flash * 0.35);
        }

        // Photon ring + event horizon void
        painter.circle_filled(center, core_r * 1.55, palette[2].linear_multiply(0.18 + self.envelopes.kick_punch * 0.16));
        painter.circle_filled(center, core_r, Color32::BLACK);
        painter.circle_stroke(center, core_r * 1.04, Stroke::new(2.5 + self.envelopes.kick_punch * 2.0, lerp_color(palette[1], Color32::WHITE, 0.5)));
    }

    // -------------------------------------------------------------- 1. StarFox3DS (Corneria + 3DS Wing Corridor)

    #[allow(clippy::too_many_arguments)]
    fn paint_starfox(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        parallax: (f32, f32),
        input: &VisualizerInput,
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        let env = self.envelopes.clone();
        let speed = 13.0 + env.smooth_energy * 22.0 + env.kick_punch * 10.0;
        self.starfox.scroll += speed * dt;
        self.starfox.fire_cooldown = (self.starfox.fire_cooldown - dt).max(0.0);
        self.starfox.target_cooldown = (self.starfox.target_cooldown - dt).max(0.0);

        let steer_x = if input.move_x.abs() > 0.05 { input.move_x * 1.45 } else { parallax.0 * 3.1 };
        let steer_y = if input.move_y.abs() > 0.05 { 0.35 + input.move_y * 0.72 } else { 0.34 + parallax.1 * 1.35 };
        let prev_sx = self.starfox.ship_x;
        let prev_sy = self.starfox.ship_y;
        self.starfox.ship_x += (steer_x.clamp(-1.8, 1.8) - self.starfox.ship_x) * (1.0 - (-dt * 11.0).exp());
        self.starfox.ship_y += (steer_y.clamp(-0.35, 0.92) - self.starfox.ship_y) * (1.0 - (-dt * 11.0).exp());
        let vx = (self.starfox.ship_x - prev_sx) / dt.max(0.001);
        let vy = (self.starfox.ship_y - prev_sy) / dt.max(0.001);
        self.starfox.ship_bank += ((-vx * 0.16).clamp(-0.62, 0.62) - self.starfox.ship_bank) * (1.0 - (-dt * 10.0).exp());
        self.starfox.ship_pitch += ((vy * 0.12).clamp(-0.35, 0.35) - self.starfox.ship_pitch) * (1.0 - (-dt * 10.0).exp());

        if input.fire_laser && self.starfox.fire_cooldown <= 0.0 {
            let z_ship = 2.65;
            self.starfox.lasers.push(LaserBolt { pos: [self.starfox.ship_x - 0.34, self.starfox.ship_y + 0.04, z_ship], vel_z: 58.0 });
            self.starfox.lasers.push(LaserBolt { pos: [self.starfox.ship_x + 0.34, self.starfox.ship_y + 0.04, z_ship], vel_z: 58.0 });
            self.starfox.fire_cooldown = 0.13;
        }

        if (env.kick_punch > 0.62 || env.snare_flash > 0.68)
            && self.starfox.target_cooldown <= 0.0
            && self.starfox.targets.len() < 8
        {
            let idx = (self.time * 17.0) as usize;
            self.starfox.targets.push(OctaTarget {
                pos: [((idx as f32 * 1.9).sin()) * 1.65, 0.05 + ((idx as f32 * 2.7).cos().abs()) * 0.72, 34.0],
                rot: [idx as f32 * 0.3, idx as f32 * 0.7, 0.0],
                radius: 0.42 + env.kick_punch * 0.16,
                color_idx: idx % 3,
                alive: true,
            });
            self.starfox.target_cooldown = 0.42;
        }

        let sky_top = lerp_color(Color32::from_rgb(8, 12, 26), palette[0], 0.22);
        let horizon_col = lerp_color(Color32::from_rgb(20, 32, 62), palette[1], 0.32 + env.snare_flash * 0.25);
        let bounce_y = -env.kick_punch * rect.height() * 0.018;
        let horizon_y = rect.top() + rect.height() * 0.46 + parallax.1 * rect.height() * 0.07 + bounce_y;

        add_quad_gradient(
            painter,
            [rect.left_top(), rect.right_top(), Pos2::new(rect.right(), horizon_y), Pos2::new(rect.left(), horizon_y)],
            [sky_top, sky_top, horizon_col, horizon_col],
        );

        for &(nx, ny, r) in &self.starfox.stars {
            let p = Pos2::new(rect.left() + nx * rect.width(), rect.top() + ny * (horizon_y - rect.top()));
            let twinkle = 0.45 + 0.55 * (self.time * 2.5 + nx * 19.0).sin().abs();
            painter.circle_filled(p, r, Color32::from_white_alpha((twinkle * 165.0) as u8));
        }

        // Authentic 3DS Sound corridor slats (Screenshot 7) receding above horizon flanks!
        let center_x = rect.center().x + parallax.0 * 42.0;
        let rib_count = 7usize;
        let rib_scroll = (self.starfox.scroll * 0.06) % 1.0;
        for side in [-1.0f32, 1.0f32] {
            for r in (0..rib_count).rev() {
                let d = (r as f32 + 1.0 - rib_scroll) / rib_count as f32;
                let band = audio.bands[(r * 4) % 32];
                let x_in = center_x + side * (rect.width() * (0.08 + d * 0.46) - band * 18.0);
                let x_out = x_in + side * rect.width() * (0.04 + d * 0.14);
                let y_top = horizon_y - rect.height() * (0.08 + d * 0.36);
                let y_bot = horizon_y - rect.height() * (0.02 + d * 0.14);
                let col = palette[0].linear_multiply(0.08 + d * 0.16 + env.snare_flash * 0.08);
                let edge = palette[1].linear_multiply(0.18 + d * 0.25);
                let pts = [
                    Pos2::new(x_in, y_top),
                    Pos2::new(x_out, y_top - 10.0 * d),
                    Pos2::new(x_out, y_bot - 6.0 * d),
                    Pos2::new(x_in, y_bot),
                ];
                add_quad_gradient(painter, pts, [col, col, col.linear_multiply(0.5), col.linear_multiply(0.5)]);
                painter.line_segment([pts[0], pts[3]], Stroke::new(1.2, edge));
            }
        }

        // Corneria flat-shaded snow-capped jagged horizon mountains (Screenshot 8).
        let peak_count = 14usize;
        let seg_w = rect.width() / peak_count as f32;
        for i in 0..peak_count {
            let x0 = rect.left() + i as f32 * seg_w - parallax.0 * 24.0;
            let x2 = x0 + seg_w;
            let xm = (x0 + x2) * 0.5;
            let band = audio.bands[(i * 2) % 32];
            let h = rect.height() * (0.07 + ((i as f32 * 1.43).sin().abs()) * 0.09 + band * 0.045);
            let peak = Pos2::new(xm, horizon_y - h);
            let bl = Pos2::new(x0, horizon_y);
            let bm = Pos2::new(xm, horizon_y);
            let br = Pos2::new(x2, horizon_y);
            let lit = lerp_color(palette[0], horizon_col, 0.48);
            let dark = lerp_color(Color32::from_rgb(12, 16, 28), palette[0], 0.25);
            add_tri_gradient(painter, [bl, peak, bm], [dark, lit, dark]);
            add_tri_gradient(painter, [bm, peak, br], [dark, lerp_color(lit, Color32::WHITE, 0.14), Color32::from_rgb(10, 12, 22)]);
            let cap_l = bl.lerp(peak, 0.62);
            let cap_r = br.lerp(peak, 0.62);
            let cap_col = lerp_color(palette[2], Color32::WHITE, 0.72);
            add_tri_gradient(painter, [cap_l, peak, cap_r], [lit, cap_col, lerp_color(cap_col, dark, 0.35)]);
        }

        let far_ground = lerp_color(Color32::from_rgb(10, 22, 24), palette[0], 0.22);
        let near_ground = lerp_color(Color32::from_rgb(6, 14, 18), palette[0], 0.14);
        add_quad_gradient(
            painter,
            [Pos2::new(rect.left(), horizon_y), Pos2::new(rect.right(), horizon_y), rect.right_bottom(), rect.left_bottom()],
            [far_ground, far_ground, near_ground, near_ground],
        );

        let cam_x = self.starfox.ship_x * 0.48 + parallax.0 * 0.55;
        let cam_y = 0.85 - self.starfox.ship_y * 0.25 + parallax.1 * 0.35;
        let roll = self.starfox.ship_bank * 0.28 + parallax.0 * 0.08;
        let fov = rect.height().max(rect.width()) * (0.58 + env.kick_punch * 0.09);
        let center = Pos2::new(rect.center().x, horizon_y);
        let project = |p: [f32; 3]| -> Option<Pos2> { project_pt(center, fov, [cam_x, cam_y, 0.0], roll, p) };

        // Canyon valley floor & jagged side canyon ridges.
        let far_z = 38.0f32;
        let slices = 16usize;
        let slice_len = far_z / slices as f32;
        let z_off = (self.starfox.scroll * 0.22) % slice_len;
        let ground_y = -0.95f32;
        let x_cols = [-9.5f32, -5.2, -3.1, -1.5, 0.0, 1.5, 3.1, 5.2, 9.5];

        for s in (0..slices).rev() {
            let z1 = (s as f32 + 1.0) * slice_len - z_off + 0.8;
            let z0 = ((s as f32) * slice_len - z_off + 0.8).max(0.55);
            if z1 <= 0.6 {
                continue;
            }
            let stripe_alt = ((s + (self.starfox.scroll * 0.22 / slice_len) as usize) % 2) == 0;
            for c in 0..(x_cols.len() - 1) {
                let (x_l, x_r) = (x_cols[c], x_cols[c + 1]);
                let (is_wall_l, is_wall_r) = (c <= 1, c >= x_cols.len() - 3);
                let wall_h = |cx: f32, depth: usize| -> f32 {
                    if cx.abs() < 3.2 {
                        ground_y
                    } else {
                        let band = audio.bands[(depth * 3 + cx.abs() as usize) % 32];
                        let jag = ((depth as f32 * 1.6 + cx * 0.9).sin().abs()) * 1.3;
                        ground_y + 0.8 + jag + band * 1.5 + (cx.abs() - 3.2) * 0.35
                    }
                };
                let (Some(p00), Some(p01), Some(p10), Some(p11)) = (
                    project([x_l, wall_h(x_l, s), z0]),
                    project([x_r, wall_h(x_r, s), z0]),
                    project([x_l, wall_h(x_l, s + 1), z1]),
                    project([x_r, wall_h(x_r, s + 1), z1]),
                ) else {
                    continue;
                };
                let base_col = if is_wall_l || is_wall_r {
                    lerp_color(palette[usize::from(stripe_alt)], Color32::from_rgb(16, 18, 34), 0.48)
                } else if stripe_alt {
                    lerp_color(palette[0], Color32::from_rgb(10, 26, 28), 0.56)
                } else {
                    lerp_color(palette[0], Color32::from_rgb(8, 18, 22), 0.68)
                };
                let c_near = fog_color(base_col, far_ground, z0, far_z);
                let c_far = fog_color(base_col, far_ground, z1, far_z);
                add_quad_gradient(painter, [p00, p01, p11, p10], [c_near, c_near, c_far, c_far]);

                if !is_wall_l && !is_wall_r && stripe_alt && (2..=5).contains(&c) {
                    let dot_fade = (1.0 - z0 / far_z).clamp(0.0, 1.0);
                    if let Some(dp) = project([(x_l + x_r) * 0.5, ground_y + 0.02, (z0 + z1) * 0.5]) {
                        painter.circle_filled(dp, (1.0 + dot_fade * 2.1).max(0.8), lerp_color(horizon_col, palette[2], dot_fade * 0.8));
                    }
                }
            }
        }

        for m in &mut self.starfox.monoliths {
            m.z -= speed * dt;
            if m.z < 0.7 {
                m.z += 38.0;
            }
        }
        for r in &mut self.starfox.rings {
            r.z -= speed * dt * 0.92;
            if r.z < 0.7 {
                r.z += 39.0;
            }
        }

        let mut mono_order: Vec<usize> = (0..self.starfox.monoliths.len()).collect();
        mono_order.sort_by(|&a, &b| self.starfox.monoliths[b].z.total_cmp(&self.starfox.monoliths[a].z));
        for idx in mono_order {
            let m = &self.starfox.monoliths[idx];
            let band = audio.bands[m.band_idx];
            let h = m.height * (0.82 + band * 0.85 + env.kick_punch * 0.22);
            let fade = (1.0 - m.z / 38.0).clamp(0.0, 1.0);
            let c_front = fog_color(palette[m.color_idx], far_ground, m.z, 38.0);
            let c_side = fog_color(lerp_color(palette[m.color_idx], Color32::BLACK, 0.45), far_ground, m.z, 38.0);
            draw_3d_pillar(painter, m.x, ground_y, m.z, m.half_w, h, m.half_w, c_front, c_side, &project);
            if let (Some(t0), Some(t1)) = (project([m.x - m.half_w, ground_y + h, m.z - m.half_w]), project([m.x + m.half_w, ground_y + h, m.z - m.half_w])) {
                add_glow_segment(painter, t0, t1, 1.3 + fade * 1.4, palette[m.color_idx], env.snare_flash * fade);
            }
        }

        for ring in &self.starfox.rings {
            let band = audio.bands[ring.band_idx];
            let radius = 1.15 + band * 0.48 + env.kick_punch * 0.22;
            let fade = (1.0 - ring.z / 39.0).clamp(0.0, 1.0);
            let mut pts = Vec::with_capacity(9);
            for k in 0..=8 {
                let a = (k as f32 / 8.0) * TAU + ring.tilt + self.time * 0.5;
                if let Some(sp) = project([ring.x + a.cos() * radius, ring.y + a.sin() * radius, ring.z]) {
                    pts.push(sp);
                }
            }
            if pts.len() >= 3 {
                add_glow_line(painter, &pts, 1.4 + fade * 1.8, lerp_color(palette[0], palette[2], band).linear_multiply(0.35 + fade * 0.65), env.snare_flash * fade);
            }
        }

        for laser in &mut self.starfox.lasers {
            laser.pos[2] += laser.vel_z * dt;
        }
        self.starfox.lasers.retain(|l| l.pos[2] < 42.0);
        for t in &mut self.starfox.targets {
            t.pos[2] -= speed * dt * 0.72;
            t.rot[0] += dt * (1.2 + env.smooth_energy * 2.5);
            t.rot[1] += dt * (1.7 + env.kick_punch * 2.0);
            t.rot[2] += dt * 0.9;
            if t.pos[2] < 1.2 {
                t.alive = false;
            }
        }

        for laser in &self.starfox.lasers {
            for target in &mut self.starfox.targets {
                if !target.alive {
                    continue;
                }
                let dx = laser.pos[0] - target.pos[0];
                let dy = laser.pos[1] - target.pos[1];
                let dz = laser.pos[2] - target.pos[2];
                let hit_r = target.radius + 0.55;
                if dx * dx + dy * dy + dz * dz <= hit_r * hit_r {
                    target.alive = false;
                    let col = palette[target.color_idx];
                    for k in 0..10 {
                        let a = (k as f32 / 10.0) * TAU + target.rot[1];
                        self.starfox.shards.push(TriShard {
                            pos: target.pos,
                            vel: [a.cos() * 4.5, ((k % 3) as f32 - 0.5) * 3.5 + 1.8, a.sin() * 4.5 - 6.0],
                            rot: a,
                            rot_vel: if k % 2 == 0 { 8.0 } else { -8.0 },
                            size: target.radius * 0.52,
                            life: 0.75,
                            max_life: 0.75,
                            color: col,
                        });
                    }
                }
            }
        }
        self.starfox.targets.retain(|t| t.alive);

        for target in &self.starfox.targets {
            let fade = (1.0 - target.pos[2] / 36.0).clamp(0.0, 1.0);
            let col = fog_color(palette[target.color_idx], horizon_col, target.pos[2], 36.0);
            draw_3d_octahedron(painter, target.pos, target.radius * (1.0 + env.kick_punch * 0.25), target.rot, col, fade, env.snare_flash, &project);
        }

        for shard in &mut self.starfox.shards {
            shard.life -= dt;
            shard.vel[1] -= 8.0 * dt;
            shard.pos[0] += shard.vel[0] * dt;
            shard.pos[1] += shard.vel[1] * dt;
            shard.pos[2] += shard.vel[2] * dt;
            shard.rot += shard.rot_vel * dt;
        }
        self.starfox.shards.retain(|s| s.life > 0.0 && s.pos[2] > 0.5);
        for shard in &self.starfox.shards {
            let a = (shard.life / shard.max_life).clamp(0.0, 1.0);
            let mut pts = Vec::with_capacity(3);
            for v in 0..3 {
                let ang = shard.rot + (v as f32 / 3.0) * TAU;
                if let Some(p) = project([shard.pos[0] + ang.cos() * shard.size, shard.pos[1] + ang.sin() * shard.size, shard.pos[2]]) {
                    pts.push(p);
                }
            }
            if pts.len() == 3 {
                let col = lerp_color(shard.color, Color32::WHITE, a * 0.45).linear_multiply(a);
                add_tri_gradient(painter, [pts[0], pts[1], pts[2]], [col, col, col]);
            }
        }

        for laser in &self.starfox.lasers {
            if let (Some(a), Some(b)) = (project(laser.pos), project([laser.pos[0], laser.pos[1], laser.pos[2] + 1.45])) {
                add_glow_segment(painter, a, b, 2.4, palette[2], 0.9);
            }
        }

        let z_ship = 2.65;
        let (sb, cb) = self.starfox.ship_bank.sin_cos();
        for p in &mut self.starfox.trail_l {
            p[2] -= speed * dt * 0.28;
        }
        for p in &mut self.starfox.trail_r {
            p[2] -= speed * dt * 0.28;
        }
        self.starfox.trail_l.push_front([self.starfox.ship_x - cb * 0.44, self.starfox.ship_y - sb * 0.44, z_ship - 0.16]);
        self.starfox.trail_r.push_front([self.starfox.ship_x + cb * 0.44, self.starfox.ship_y + sb * 0.44, z_ship - 0.16]);
        while self.starfox.trail_l.len() > 14 {
            self.starfox.trail_l.pop_back();
        }
        while self.starfox.trail_r.len() > 14 {
            self.starfox.trail_r.pop_back();
        }
        let paint_trail = |trail: &VecDeque<[f32; 3]>, col: Color32| {
            let pts: Vec<Pos2> = trail.iter().filter_map(|&p| project(p)).collect();
            if pts.len() >= 2 {
                add_glow_line(painter, &pts, 2.0 + env.kick_punch * 1.5, col, 0.5 + env.snare_flash * 0.5);
            }
        };
        paint_trail(&self.starfox.trail_l, palette[0]);
        paint_trail(&self.starfox.trail_r, palette[1]);

        draw_arwing(painter, [self.starfox.ship_x, self.starfox.ship_y, z_ship], self.starfox.ship_bank, self.starfox.ship_pitch, ground_y, palette, env.kick_punch, &project);
        paint_scanlines(painter, rect, 20);
    }

    // -------------------------------------------------------------- 2. Excitebike3DS (Matches Screenshots 1-3)

    fn paint_excitebike(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        input: &VisualizerInput,
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        let env = self.envelopes.clone();

        if input.track_hash != 0 && input.track_hash != self.excitebike.last_track_hash {
            self.excitebike.last_track_hash = input.track_hash;
            let roll = (input.track_hash.wrapping_mul(6364136223846793005).wrapping_add(1) >> 32) % 10;
            self.excitebike.pink_runner = if roll == 0 {
                Some(Biker {
                    lane: 0,
                    world_x: self.excitebike.camera_x + 20.0,
                    y_above_ground: 0.0,
                    vy: 0.0,
                    boost_timer: 1.5,
                    wheel_rot: 0.0,
                    tilt: -0.18,
                    tumble_timer: 0.0,
                    airborne: false,
                    pink_easter_egg: true,
                })
            } else {
                None
            };
        }

        let px_unit = (rect.height() / 160.0).clamp(2.0, 4.0).round();
        let snap = |v: f32| (v / px_unit).round() * px_unit;
        let snap_pos = |p: Pos2| Pos2::new(snap(p.x), snap(p.y));

        // Authentic 3DS Sound Excitebike proportions: stands (16%), sky apron (18%), grass rim (7%), 4-lane track (59%).
        let stadium_h = snap(rect.height() * 0.16);
        let sky_bot_y = snap(rect.top() + rect.height() * 0.34);
        let sky_top = lerp_color(Color32::from_rgb(16, 108, 200), palette[0], 0.18);
        let sky_bot = lerp_color(Color32::from_rgb(48, 174, 240), palette[1], 0.18);
        add_quad_gradient(
            painter,
            [rect.left_top(), rect.right_top(), Pos2::new(rect.right(), sky_bot_y), Pos2::new(rect.left(), sky_bot_y)],
            [sky_top, sky_top, sky_bot, sky_bot],
        );

        let crowd_rect = Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), rect.top() + stadium_h * 0.72));
        painter.rect_filled(crowd_rect, 0.0, Color32::from_rgb(36, 42, 74));
        let cell = px_unit * 4.0;
        let cols = (rect.width() / cell) as i32 + 2;
        let bob = (env.kick_punch * 1.6).round() * px_unit * 0.5;
        for row in 0..3 {
            let row_y = crowd_rect.top() + px_unit * 1.5 + row as f32 * (px_unit * 3.8);
            for col in -1..cols {
                let cx = rect.left() + col as f32 * cell - ((self.excitebike.camera_x * 0.25) % cell);
                let cheer = if ((col + row * 31) as f32 * 1.73).sin().abs() > 0.55 { bob } else { 0.0 };
                let shirt = palette[(col.unsigned_abs() as usize + row as usize) % 3];
                painter.rect_filled(Rect::from_min_size(snap_pos(Pos2::new(cx, row_y + px_unit * 1.4 - cheer)), Vec2::new(px_unit * 2.4, px_unit * 1.8)), 0.0, shirt);
                painter.rect_filled(Rect::from_min_size(snap_pos(Pos2::new(cx + px_unit * 0.4, row_y - cheer)), Vec2::new(px_unit * 1.5, px_unit * 1.4)), 0.0, Color32::from_rgb(245, 212, 180));
            }
        }

        let parapet_y = crowd_rect.bottom();
        let parapet_bot = rect.top() + stadium_h;
        painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), parapet_y), Pos2::new(rect.right(), parapet_bot)), 0.0, Color32::from_rgb(22, 128, 140));
        let pen_w = px_unit * 4.2;
        let pen_count = (rect.width() / pen_w) as i32 + 2;
        for i in -1..pen_count {
            let px = snap(rect.left() + i as f32 * pen_w - (self.excitebike.camera_x * 0.4) % pen_w);
            let pcol = if i % 2 == 0 { palette[1] } else { palette[2] };
            add_tri_gradient(
                painter,
                [Pos2::new(px, parapet_bot), Pos2::new(px + pen_w * 0.85, parapet_bot), Pos2::new(px + pen_w * 0.42, parapet_bot + px_unit * 2.8)],
                [pcol, pcol, pcol],
            );
        }

        let grass_band = Rect::from_min_max(Pos2::new(rect.left(), sky_bot_y), Pos2::new(rect.right(), sky_bot_y + px_unit * 8.0));
        let grass_col = lerp_color(Color32::from_rgb(132, 224, 52), palette[0], 0.16);
        painter.rect_filled(grass_band, 0.0, grass_col);
        let dirt_top = grass_band.bottom();
        let dirt_rect = Rect::from_min_max(Pos2::new(rect.left(), dirt_top), rect.right_bottom());
        let dirt_main = Color32::from_rgb(212, 144, 68);
        let dirt_dark = Color32::from_rgb(168, 102, 42);
        add_quad_gradient(painter, [dirt_rect.left_top(), dirt_rect.right_top(), dirt_rect.right_bottom(), dirt_rect.left_bottom()], [dirt_main, dirt_main, dirt_dark, dirt_dark]);

        let lane_h = (dirt_rect.height() / 4.0).max(16.0);
        if input.boost_left {
            self.excitebike.bikers[0].boost_timer = 0.75;
        }
        if input.boost_right {
            self.excitebike.bikers[1].boost_timer = 0.75;
        }

        let base_world_speed = 135.0 + env.smooth_energy * 215.0 + env.kick_punch * 75.0;
        self.excitebike.camera_x += base_world_speed * dt;
        self.excitebike.trophy_bob += dt * 4.0;

        let hill_at = |wx: f32| -> (f32, f32) {
            let rel = (wx - self.excitebike.camera_x) / rect.width().max(200.0);
            let bin = ((rel.clamp(0.0, 1.0) * 15.0) as usize).min(31);
            let amp = (audio.bass * 0.65 + audio.mid * 0.35 + audio.bands[bin] * 0.5).clamp(0.0, 1.5);
            let w1 = (wx * 0.0095).sin().max(0.0);
            let w2 = ((wx * 0.017) + 1.2).sin().max(0.0);
            let h1 = w1.powf(2.0) * (rect.height() * 0.14) * (0.35 + amp);
            let h2 = w2.powf(2.2) * (rect.height() * 0.09) * (0.35 + audio.mid);
            let eps = 8.0;
            let nxt_w1 = ((wx + eps) * 0.0095).sin().max(0.0);
            let nxt_w2 = (((wx + eps) * 0.017) + 1.2).sin().max(0.0);
            let nxt_h = nxt_w1.powf(2.0) * (rect.height() * 0.14) * (0.35 + amp) + nxt_w2.powf(2.2) * (rect.height() * 0.09) * (0.35 + audio.mid);
            (h1 + h2, (nxt_h - (h1 + h2)) / eps)
        };

        // Back-edge distance markers & isometric NES/3DS Excitebike hills sitting on grass/track seam (Screenshot 3).
        let marker_step = 150.0;
        let marker_off = self.excitebike.camera_x % marker_step;
        let marker_cnt = (rect.width() / marker_step) as i32 + 2;
        for m in -1..marker_cnt {
            let mx = snap(rect.left() + m as f32 * marker_step - marker_off);
            let mh = px_unit * 4.5;
            painter.rect_filled(Rect::from_min_size(Pos2::new(mx, grass_band.top() - mh * 0.4), Vec2::new(px_unit * 4.5, mh)), 0.0, Color32::from_rgb(235, 245, 210));
            painter.rect_stroke(Rect::from_min_size(Pos2::new(mx, grass_band.top() - mh * 0.4), Vec2::new(px_unit * 4.5, mh)), 0.0, Stroke::new(px_unit * 0.5, Color32::from_rgb(24, 92, 28)), egui::StrokeKind::Inside);
        }

        let sample_cols = 44usize;
        let col_w = rect.width() / sample_cols as f32;
        let hill_base_y = dirt_top + px_unit * 2.0;
        for c in 0..sample_cols {
            let sx0 = rect.left() + c as f32 * col_w;
            let sx1 = sx0 + col_w + 1.0;
            let wx0 = self.excitebike.camera_x + c as f32 * col_w;
            let wx1 = self.excitebike.camera_x + (c + 1) as f32 * col_w;
            let (h0, slope0) = hill_at(wx0);
            let (h1, _) = hill_at(wx1);
            if h0 > 3.0 || h1 > 3.0 {
                let p0 = Pos2::new(sx0, hill_base_y - h0);
                let p1 = Pos2::new(sx1, hill_base_y - h1);
                let b0 = Pos2::new(sx0, hill_base_y);
                let b1 = Pos2::new(sx1, hill_base_y);
                let ramp_col = if slope0 >= 0.04 {
                    Color32::from_rgb(138, 224, 72)
                } else if slope0 <= -0.04 {
                    Color32::from_rgb(212, 236, 172)
                } else {
                    grass_col
                };
                add_quad_gradient(painter, [p0, p1, b1, b0], [ramp_col, ramp_col, Color32::from_rgb(50, 148, 34), Color32::from_rgb(50, 148, 34)]);
                painter.line_segment([p0, p1], Stroke::new(px_unit, Color32::from_rgb(24, 88, 24)));
            }
        }

        for lane in 1..4 {
            let ly = snap(dirt_top + lane as f32 * lane_h);
            let step = px_unit * 12.0;
            let off = self.excitebike.camera_x % step;
            let count = (rect.width() / step) as i32 + 2;
            for i in -1..count {
                let dx = snap(rect.left() + i as f32 * step - off);
                painter.rect_filled(Rect::from_min_size(Pos2::new(dx, ly), Vec2::new(px_unit * 5.0, px_unit)), 0.0, Color32::from_rgba_unmultiplied(110, 62, 24, 150));
            }
        }

        if input.track_progress >= 0.95 {
            let t_end = ((input.track_progress - 0.95) / 0.05).clamp(0.0, 1.0);
            let arch_x = snap(rect.right() - t_end * rect.width() * 0.58);
            let arch_top = dirt_top - px_unit * 22.0;
            let arch_bot = dirt_rect.bottom();
            painter.rect_filled(Rect::from_min_max(Pos2::new(arch_x - px_unit * 2.0, arch_top), Pos2::new(arch_x, arch_bot)), 0.0, Color32::WHITE);
            let check = px_unit * 3.0;
            for r in 0..(((arch_bot - dirt_top) / check) as usize) {
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(arch_x, dirt_top + r as f32 * check), Vec2::splat(check)),
                    0.0,
                    if r % 2 == 0 { Color32::BLACK } else { Color32::WHITE },
                );
            }
            draw_pixel_trophy(painter, Pos2::new(arch_x - px_unit * 6.0, arch_top + self.excitebike.trophy_bob.sin() * px_unit), px_unit * 1.4, Color32::from_rgb(255, 215, 50));
        }

        let update_biker = |biker: &mut Biker, rel_target_x: f32, col_body: Color32, puffs: &mut Vec<ExhaustPuff>| {
            biker.boost_timer = (biker.boost_timer - dt).max(0.0);
            let target_wx = self.excitebike.camera_x + rect.width() * rel_target_x + if biker.boost_timer > 0.0 { 70.0 } else { 0.0 };
            let pull = (target_wx - biker.world_x) * (2.6 + if biker.pink_easter_egg { 2.5 } else { 0.0 });
            biker.world_x += (base_world_speed + pull) * dt;

            let (ground_h, slope) = hill_at(biker.world_x);
            if biker.tumble_timer > 0.0 {
                biker.tumble_timer = (biker.tumble_timer - dt).max(0.0);
                biker.tilt += dt * 11.0;
            } else {
                if !biker.airborne && slope > 0.14 && env.smooth_energy > 0.3 {
                    biker.vy = (130.0 + env.kick_punch * 180.0 + if biker.boost_timer > 0.0 { 95.0 } else { 0.0 }).min(320.0);
                    biker.airborne = true;
                }
                if biker.airborne {
                    biker.vy -= 540.0 * dt;
                    biker.y_above_ground += biker.vy * dt;
                    if biker.y_above_ground <= 0.0 {
                        if biker.vy < -280.0 && slope < -0.18 {
                            biker.tumble_timer = 0.65;
                        }
                        biker.y_above_ground = -px_unit * 1.2;
                        biker.vy = 0.0;
                        biker.airborne = false;
                    }
                } else {
                    biker.y_above_ground += (0.0 - biker.y_above_ground) * (1.0 - (-dt * 18.0).exp());
                }
                let target_tilt = if biker.boost_timer > 0.0 {
                    -0.38
                } else if biker.airborne {
                    (-biker.vy * 0.0022).clamp(-0.55, 0.55)
                } else {
                    (-slope * 0.85 - env.kick_punch * 0.12).clamp(-0.42, 0.35)
                };
                biker.tilt += (target_tilt - biker.tilt) * (1.0 - (-dt * 14.0).exp());
            }
            biker.wheel_rot += dt * (12.0 + env.smooth_energy * 24.0);

            let screen_x = snap(rect.left() + (biker.world_x - self.excitebike.camera_x));
            let base_lane_y = snap(dirt_top + (biker.lane as f32 + 0.55) * lane_h - ground_h * 0.45);
            let bike_y = snap(base_lane_y - biker.y_above_ground);

            if (biker.boost_timer > 0.0 || env.kick_punch > 0.45) && puffs.len() < 42 {
                puffs.push(ExhaustPuff { world_x: biker.world_x - 16.0, y: bike_y - px_unit * 3.0, life: 0.45, radius: px_unit * (1.4 + env.kick_punch * 1.2) });
            }

            let shadow_scale = (1.0 - biker.y_above_ground / 140.0).clamp(0.4, 1.0);
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(screen_x, base_lane_y + px_unit * 1.5), Vec2::new(px_unit * 11.0 * shadow_scale, px_unit * 2.5 * shadow_scale)),
                px_unit,
                Color32::from_black_alpha(120),
            );
            draw_pixel_biker(
                painter,
                Pos2::new(screen_x, bike_y),
                px_unit * 1.15,
                biker.tilt,
                biker.wheel_rot,
                col_body,
                if biker.pink_easter_egg { Color32::from_rgb(255, 110, 210) } else { Color32::WHITE },
            );
        };

        let puffs = &mut self.excitebike.puffs;
        for p in puffs.iter_mut() {
            p.life -= dt;
            p.y -= 18.0 * dt;
        }
        puffs.retain(|p| p.life > 0.0);
        for p in puffs.iter() {
            let sx = rect.left() + (p.world_x - self.excitebike.camera_x);
            let a = (p.life / 0.45).clamp(0.0, 1.0);
            painter.circle_filled(Pos2::new(sx, p.y), p.radius * (1.6 - a * 0.6), Color32::from_white_alpha((a * 140.0) as u8));
        }

        if let Some(ref mut pink) = self.excitebike.pink_runner {
            update_biker(pink, 0.56 + (self.time * 1.4).sin() * 0.14, Color32::from_rgb(255, 70, 185), puffs);
        }
        let [ref mut b0, ref mut b1] = self.excitebike.bikers;
        update_biker(b0, 0.24 + (self.time * 0.8).sin() * 0.04, Color32::from_rgb(50, 130, 245), puffs);
        update_biker(b1, 0.30 + (self.time * 0.9 + 1.5).cos() * 0.05, Color32::from_rgb(235, 75, 145), puffs);
    }

    // -------------------------------------------------------------- 3. GameAndWatch3DS (Matches Screenshots 4-6)

    fn paint_game_and_watch(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        input: &VisualizerInput,
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        let env = self.envelopes.clone();
        let sky_lcd = lerp_color(Color32::from_rgb(208, 224, 162), palette[0], 0.10);
        let pitch_top = lerp_color(Color32::from_rgb(220, 232, 182), palette[2], 0.08);
        let pitch_bot = lerp_color(Color32::from_rgb(196, 212, 148), palette[0], 0.12);
        let horizon_y = rect.top() + rect.height() * 0.48;

        add_quad_gradient(painter, [rect.left_top(), rect.right_top(), Pos2::new(rect.right(), horizon_y), Pos2::new(rect.left(), horizon_y)], [sky_lcd, sky_lcd, pitch_top, pitch_top]);
        add_quad_gradient(painter, [Pos2::new(rect.left(), horizon_y), Pos2::new(rect.right(), horizon_y), rect.right_bottom(), rect.left_bottom()], [pitch_top, pitch_top, pitch_bot, pitch_bot]);

        let bush_col = lerp_color(Color32::from_rgb(142, 174, 96), palette[0], 0.15);
        let bush_dark = lerp_color(Color32::from_rgb(122, 154, 80), palette[0], 0.15);
        for (nx, nr, dark) in [(0.06, 0.11, true), (0.15, 0.08, false), (0.28, 0.07, true), (0.40, 0.09, false), (0.56, 0.09, true), (0.68, 0.07, false), (0.79, 0.10, true), (0.90, 0.08, false), (0.97, 0.07, true)] {
            let r = rect.height().min(rect.width()) * nr * (1.0 + env.kick_punch * 0.04);
            painter.circle_filled(Pos2::new(rect.left() + nx * rect.width(), horizon_y + r * 0.18), r, if dark { bush_dark } else { bush_col });
        }

        let line_col = Color32::from_rgba_unmultiplied(248, 252, 232, 205);
        let field_top_y = horizon_y + rect.height() * 0.03;
        painter.line_segment([Pos2::new(rect.left(), field_top_y), Pos2::new(rect.right(), field_top_y)], Stroke::new(2.0, line_col));
        painter.line_segment([Pos2::new(rect.center().x, field_top_y), Pos2::new(rect.center().x, rect.bottom())], Stroke::new(3.0, line_col));
        let ring_c = Pos2::new(rect.center().x, field_top_y + (rect.bottom() - field_top_y) * 0.44);
        let ring_rx = rect.width() * 0.36;
        let ring_ry = (rect.bottom() - field_top_y) * 0.36;
        let ring_pts: Vec<Pos2> = (0..=48).map(|i| {
            let a = (i as f32 / 48.0) * TAU;
            Pos2::new(ring_c.x + a.cos() * ring_rx, ring_c.y + a.sin() * ring_ry)
        }).collect();
        painter.add(Shape::line(ring_pts, Stroke::new(2.5, line_col)));

        // Blue sideline bench on left (Screenshots 4-6).
        let bench_rect = Rect::from_min_size(Pos2::new(rect.left() + rect.width() * 0.10, horizon_y - rect.height() * 0.024), Vec2::new(rect.width() * 0.16, rect.height() * 0.022));
        painter.rect_filled(bench_rect, 1.0, lerp_color(Color32::from_rgb(76, 148, 204), palette[1], 0.18));

        // 4-digit dot-matrix LED/LCD scoreboard matching Screenshots 4-6!
        let sb_w = (rect.width() * 0.21).clamp(115.0, 220.0);
        let sb_h = sb_w * 0.45;
        let sb_rect = Rect::from_center_size(Pos2::new(rect.center().x, horizon_y - sb_h * 0.68), Vec2::new(sb_w, sb_h));
        painter.rect_filled(sb_rect, 4.0, Color32::from_rgb(76, 86, 88));
        painter.rect_stroke(sb_rect, 4.0, Stroke::new(2.0, Color32::from_rgb(44, 52, 54)), egui::StrokeKind::Inside);
        painter.rect_filled(Rect::from_min_size(Pos2::new(sb_rect.left() + sb_w * 0.14, sb_rect.bottom()), Vec2::new(sb_w * 0.06, sb_h * 0.35)), 0.0, Color32::from_rgb(56, 64, 66));
        painter.rect_filled(Rect::from_min_size(Pos2::new(sb_rect.right() - sb_w * 0.20, sb_rect.bottom()), Vec2::new(sb_w * 0.06, sb_h * 0.35)), 0.0, Color32::from_rgb(56, 64, 66));
        draw_dotmatrix_number(painter, sb_rect.shrink2(Vec2::new(sb_w * 0.10, sb_h * 0.16)), self.gw.score % 10000);

        let col_x = |col: usize| -> f32 {
            rect.left() + rect.width() * match col { 0 => 0.31, 1 => 0.50, _ => 0.69 }
        };
        let ground_y = field_top_y + (rect.bottom() - field_top_y) * 0.52;

        self.gw.manual_cooldown = (self.gw.manual_cooldown - dt).max(0.0);
        if input.step_left {
            self.gw.target_col = self.gw.target_col.saturating_sub(1);
            self.gw.manual_cooldown = 5.0;
        }
        if input.step_right {
            self.gw.target_col = (self.gw.target_col + 1).min(2);
            self.gw.manual_cooldown = 5.0;
        }
        if input.fire_laser
            && let Some(p) = input.pointer_pos
        {
            let rel = (p.x - rect.left()) / rect.width().max(1.0);
            self.gw.target_col = if rel < 0.42 { 0 } else if rel > 0.58 { 2 } else { 1 };
            self.gw.manual_cooldown = 5.0;
        }
        if self.gw.manual_cooldown <= 0.0
            && let Some(soonest) = self.gw.balls.iter().max_by(|a, b| a.t.total_cmp(&b.t))
            && soonest.t > 0.52
        {
            self.gw.target_col = soonest.to_col;
        }
        self.gw.player_col = self.gw.target_col;

        self.gw.spawn_cooldown = (self.gw.spawn_cooldown - dt).max(0.0);
        self.gw.catch_flash = (self.gw.catch_flash - dt * 5.0).max(0.0);
        self.gw.helper_kick = (self.gw.helper_kick - dt * 3.0).max(0.0);
        let desired_balls = if env.smooth_energy > 0.62 || env.kick_punch > 0.72 { 3 } else if env.smooth_energy > 0.30 { 2 } else { 1 };
        if self.gw.balls.len() < desired_balls && self.gw.spawn_cooldown <= 0.0 {
            self.gw.helper_kick = 1.0;
            self.gw.balls.push(SoccerBall {
                from_col: self.gw.player_col,
                to_col: (self.gw.player_col + 1) % 3,
                t: 0.05,
                duration: (1.18 - env.smooth_energy * 0.38).clamp(0.65, 1.35),
                peak_h: 0.42 + env.kick_punch * 0.16,
                spin: 0.0,
            });
            self.gw.spawn_cooldown = 0.55;
        }

        let cadence_mult = 0.85 + env.smooth_energy * 0.8 + env.kick_punch * 0.45;
        let mut misses = Vec::new();
        for (bi, ball) in self.gw.balls.iter_mut().enumerate() {
            ball.t += (dt * cadence_mult) / ball.duration.max(0.4);
            ball.spin += dt * (4.0 + env.smooth_energy * 6.0);
            if ball.t >= 1.0 {
                if ball.to_col == self.gw.player_col {
                    self.gw.score = self.gw.score.saturating_add(1);
                    self.gw.catch_flash = 1.0;
                    ball.from_col = ball.to_col;
                    ball.to_col = match ball.from_col {
                        0 => if bi % 2 == 0 { 1 } else { 2 },
                        1 => if (self.gw.score as usize + bi) % 2 == 0 { 0 } else { 2 },
                        _ => if bi % 2 == 0 { 1 } else { 0 },
                    };
                    ball.t = 0.0;
                    ball.duration = (1.15 - env.smooth_energy * 0.40 - audio.treble * 0.15).clamp(0.58, 1.30);
                    ball.peak_h = 0.42 + env.kick_punch * 0.20;
                } else {
                    misses.push(bi);
                }
            }
        }
        if !misses.is_empty() {
            for idx in misses.into_iter().rev() {
                self.gw.balls.remove(idx);
            }
            if self.gw.balls.is_empty() {
                self.gw.score = 0;
                self.gw.balls.push(SoccerBall { from_col: self.gw.player_col, to_col: (self.gw.player_col + 1) % 3, t: 0.0, duration: 1.05, peak_h: 0.46, spin: 0.0 });
            }
        }

        let figure_h = (rect.height() * 0.22).clamp(64.0, 145.0);
        for c in 0..3 {
            let fx = col_x(c);
            if c == self.gw.player_col {
                painter.rect_filled(Rect::from_center_size(Pos2::new(fx, ground_y + figure_h * 0.03), Vec2::new(figure_h * 0.56, figure_h * 0.10)), figure_h * 0.05, Color32::from_black_alpha(155));
                draw_gw_juggler(painter, Pos2::new(fx, ground_y), figure_h, Color32::from_rgb(16, 18, 16), self.gw.catch_flash, c);
            } else {
                draw_gw_juggler(painter, Pos2::new(fx, ground_y), figure_h, Color32::from_rgba_unmultiplied(24, 30, 20, 24), 0.0, c);
            }
        }

        // Sideline helper character on left tossing in spare balls (Screenshots 4-6).
        let helper_pos = Pos2::new(rect.left() + rect.width() * 0.11, field_top_y + figure_h * 0.14);
        draw_gw_juggler(painter, helper_pos, figure_h * 0.55, Color32::from_rgb(20, 22, 18), self.gw.helper_kick, 2);
        draw_lcd_soccer_ball(painter, helper_pos + Vec2::new(figure_h * 0.26, -figure_h * 0.16), (figure_h * 0.10).clamp(6.0, 13.0), self.time * 1.5);

        let arc_max_px = rect.height() * 0.42;
        let ball_r = (figure_h * 0.18).clamp(11.0, 24.0);
        let hand_y = ground_y - figure_h * 0.52;
        for ball in &self.gw.balls {
            let bx = col_x(ball.from_col) + (col_x(ball.to_col) - col_x(ball.from_col)) * ball.t;
            let arc = 4.0 * ball.t * (1.0 - ball.t);
            let by = hand_y - arc * ball.peak_h * arc_max_px;
            let shadow_s = (1.0 - arc * 0.55).clamp(0.35, 1.0);
            painter.rect_filled(Rect::from_center_size(Pos2::new(bx, ground_y + figure_h * 0.02), Vec2::new(ball_r * 2.1 * shadow_s, ball_r * 0.45 * shadow_s)), ball_r * 0.3, Color32::from_black_alpha((125.0 * shadow_s) as u8));
            draw_lcd_soccer_ball(painter, Pos2::new(bx, by), ball_r, ball.spin);
        }
        paint_scanlines(painter, rect, 14);
    }

    // -------------------------------------------------------------- 4. Clockwork3DS (Matches Screenshot 9)

    fn paint_clockwork(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        parallax: (f32, f32),
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        let env = self.envelopes.clone();
        let spin = 0.28 + env.smooth_energy * 0.95 + env.kick_punch * 0.7;
        self.clockwork.angle_main += spin * dt;
        self.clockwork.wedge_phase += (0.55 + env.smooth_energy * 1.4) * dt;

        // Deep clockwork indigo-slate backdrop for crisp readability + luminous clock face.
        let bg_top = lerp_color(Color32::from_rgb(12, 16, 26), palette[0], 0.14);
        let bg_bot = lerp_color(Color32::from_rgb(24, 28, 42), palette[1], 0.14);
        add_quad_gradient(painter, [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()], [bg_top, bg_top, bg_bot, bg_bot]);

        let p_off = Vec2::new(parallax.0 * 32.0, parallax.1 * 24.0);
        let dial_c = Pos2::new(rect.left() + rect.width() * 0.56, rect.top() + rect.height() * 0.46) + p_off;
        let dial_r = rect.height().min(rect.width()) * (0.28 + env.kick_punch * 0.015);

        // Interlocking background mechanical gears (Screenshot 9).
        let gears = [
            (dial_c + Vec2::new(-dial_r * 1.05, -dial_r * 0.15), dial_r * 0.62, 14, -1.0, lerp_color(Color32::from_rgb(28, 34, 48), palette[0], 0.25)),
            (dial_c + Vec2::new(-dial_r * 0.72, dial_r * 0.88), dial_r * 0.78, 18, 0.75, lerp_color(Color32::from_rgb(22, 26, 38), palette[1], 0.22)),
            (dial_c + Vec2::new(dial_r * 0.96, dial_r * 0.55), dial_r * 0.54, 12, -1.15, lerp_color(Color32::from_rgb(32, 38, 54), palette[2], 0.22)),
            (dial_c + Vec2::new(dial_r * 0.88, -dial_r * 0.82), dial_r * 0.46, 11, 1.35, lerp_color(Color32::from_rgb(26, 30, 44), palette[0], 0.25)),
            (Pos2::new(rect.left() + rect.width() * 0.16, rect.bottom() - rect.height() * 0.20) + p_off * 0.6, dial_r * 1.15, 22, 0.45, Color32::from_rgb(18, 22, 32)),
        ];
        for (gc, gr, teeth, dir, gcol) in gears {
            draw_cog_wheel(painter, gc, gr, teeth, self.clockwork.angle_main * dir, gcol);
        }

        // Main circular clock face with soft outer rim + radial audio-reactive sweep wedge.
        painter.circle_filled(dial_c, dial_r * 1.04, Color32::from_rgb(235, 240, 245));
        painter.circle_filled(dial_c, dial_r * 0.96, Color32::from_rgb(22, 26, 36));
        painter.circle_stroke(dial_c, dial_r, Stroke::new(3.0, palette[0].linear_multiply(0.85)));

        // Radial audio spectrum spokes & rotating glowing clock wedge (Screenshot 9).
        let wedge_a0 = -self.clockwork.wedge_phase;
        let wedge_span = 0.65 + env.kick_punch * 0.85 + env.snare_flash * 0.45;
        let wedge_segs = 12usize;
        for w in 0..wedge_segs {
            let t0 = w as f32 / wedge_segs as f32;
            let t1 = (w + 1) as f32 / wedge_segs as f32;
            let a0 = wedge_a0 + t0 * wedge_span;
            let a1 = wedge_a0 + t1 * wedge_span;
            let c_in = palette[0].linear_multiply(0.25 + t0 * 0.45);
            let c_out = palette[1].linear_multiply(0.18 + env.snare_flash * 0.4);
            add_tri_gradient(
                painter,
                [dial_c, dial_c + Vec2::new(a0.cos(), a0.sin()) * (dial_r * 0.92), dial_c + Vec2::new(a1.cos(), a1.sin()) * (dial_r * 0.92)],
                [c_in, c_out, c_out],
            );
        }

        for (i, &band) in audio.bands.iter().enumerate() {
            let a = (i as f32 / 32.0) * TAU - std::f32::consts::FRAC_PI_2;
            let r0 = dial_r * 0.72;
            let r1 = dial_r * (0.74 + band * 0.20);
            let col = lerp_color(palette[0], palette[2], band);
            painter.line_segment([dial_c + Vec2::new(a.cos() * r0, a.sin() * r0), dial_c + Vec2::new(a.cos() * r1, a.sin() * r1)], Stroke::new(2.2, col));
        }

        // Crisp 12-hour ticks & central escapement gear.
        for h in 0..12 {
            let a = (h as f32 / 12.0) * TAU;
            let r0 = dial_r * 0.85;
            let r1 = dial_r * 0.94;
            painter.line_segment([dial_c + Vec2::new(a.cos() * r0, a.sin() * r0), dial_c + Vec2::new(a.cos() * r1, a.sin() * r1)], Stroke::new(2.5, Color32::WHITE));
        }
        draw_cog_wheel(painter, dial_c, dial_r * 0.34, 12, self.clockwork.angle_main * 1.4, lerp_color(palette[2], Color32::from_rgb(200, 175, 110), 0.4));
        // Minute & second hands.
        let min_a = self.clockwork.angle_main * 0.25 - std::f32::consts::FRAC_PI_2;
        let sec_a = self.clockwork.angle_main * 1.8 - std::f32::consts::FRAC_PI_2;
        add_glow_segment(painter, dial_c, dial_c + Vec2::new(min_a.cos(), min_a.sin()) * (dial_r * 0.62), 2.8, Color32::WHITE, env.kick_punch * 0.5);
        add_glow_segment(painter, dial_c, dial_c + Vec2::new(sec_a.cos(), sec_a.sin()) * (dial_r * 0.82), 1.6, palette[2], env.snare_flash);
        painter.circle_filled(dial_c, dial_r * 0.06, Color32::WHITE);
    }

    // -------------------------------------------------------------- 5. CyberGrid3DS

    fn paint_cybergrid(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        parallax: (f32, f32),
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        let env = self.envelopes.clone();
        let speed = 5.0 + env.smooth_energy * 14.0 + env.kick_punch * 7.0;
        self.scroll = (self.scroll + speed * dt) % 1.0;

        let horizon_y = rect.top() + rect.height() * 0.47 + parallax.1 * rect.height() * 0.06 - env.kick_punch * rect.height() * 0.015;
        let sky_top = Color32::from_rgb(6, 4, 16);
        let sky_mid = lerp_color(Color32::from_rgb(24, 10, 48), palette[1], 0.28);
        let horizon_col = lerp_color(palette[1], palette[2], 0.42 + env.snare_flash * 0.25);

        add_quad_gradient(painter, [rect.left_top(), rect.right_top(), Pos2::new(rect.right(), horizon_y), Pos2::new(rect.left(), horizon_y)], [sky_top, sky_top, sky_mid, sky_mid]);

        for i in 0..40 {
            let fi = i as f32;
            let sx = rect.left() + ((fi * 17.31).sin().abs()) * rect.width();
            let sy = rect.top() + ((fi * 7.93).cos().abs()) * (horizon_y - rect.top()) * 0.72;
            let tw = 0.4 + 0.6 * (self.time * 2.0 + fi).sin().abs();
            painter.circle_filled(Pos2::new(sx, sy), 1.2, Color32::from_white_alpha((tw * 160.0) as u8));
        }

        let sun_r = rect.height().min(rect.width()) * (0.20 + env.kick_punch * 0.032 + env.smooth_energy * 0.015);
        let sun_c = Pos2::new(rect.center().x + parallax.0 * 48.0, horizon_y - sun_r * 0.34);
        painter.circle_filled(sun_c, sun_r * 1.45, horizon_col.linear_multiply(0.14 + env.snare_flash * 0.14));
        painter.circle_filled(sun_c, sun_r * 1.18, horizon_col.linear_multiply(0.22));
        draw_segmented_sun(painter, sun_c, sun_r, horizon_y, palette[2], palette[1], palette[0]);

        let ground_bg = Color32::from_rgb(7, 5, 16);
        painter.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), horizon_y), rect.right_bottom()), 0.0, ground_bg);

        let fov = rect.height().max(rect.width()) * (0.58 + env.kick_punch * 0.07);
        let cam = [parallax.0 * 0.65, 1.35 + parallax.1 * 0.35, 0.0];
        let roll = parallax.0 * 0.06;
        let center = Pos2::new(rect.center().x, horizon_y);
        let project = |p: [f32; 3]| -> Option<Pos2> { project_pt(center, fov, cam, roll, p) };

        let (rows, cols, far_z) = (16usize, 16usize, 26.0f32);
        let z_step = far_z / rows as f32;
        let floor_y = -0.35f32;

        let vert_at = |col: usize, z: f32, depth_row: usize| -> [f32; 3] {
            let x = ((col as f32 / cols as f32) * 2.0 - 1.0) * 9.5;
            let abs_x = x.abs();
            let y = if abs_x < 1.85 {
                floor_y
            } else {
                let flank = ((abs_x - 1.85) / 7.65).clamp(0.0, 1.0);
                let band = audio.bands[((flank * 24.0) as usize + depth_row) % 32];
                floor_y + flank.powf(1.25) * (0.9 + band * 4.4 + env.kick_punch * 0.75)
            };
            [x, y, z]
        };

        for r in (0..rows).rev() {
            let z_far = (r as f32 + 1.0 - self.scroll) * z_step + 1.0;
            let z_near = ((r as f32 - self.scroll) * z_step + 1.0).max(0.55);
            if z_far <= 0.6 {
                continue;
            }
            for c in 0..cols {
                let v00 = vert_at(c, z_near, r);
                let v01 = vert_at(c + 1, z_near, r);
                let v10 = vert_at(c, z_far, r + 1);
                let v11 = vert_at(c + 1, z_far, r + 1);
                if let (Some(p00), Some(p01), Some(p10), Some(p11)) = (project(v00), project(v01), project(v10), project(v11)) {
                    let fill = if v00[0].abs() < 1.9 && v01[0].abs() < 1.9 { Color32::from_rgb(10, 8, 24) } else { lerp_color(Color32::from_rgb(12, 8, 28), palette[0], 0.16) };
                    let f0 = fog_color(fill, ground_bg, z_near, far_z);
                    let f1 = fog_color(fill, ground_bg, z_far, far_z);
                    add_quad_gradient(painter, [p00, p01, p11, p10], [f0, f0, f1, f1]);
                }
            }
            let fade = (1.0 - z_near / far_z).clamp(0.0, 1.0);
            let row_pts: Vec<Pos2> = (0..=cols).filter_map(|c| project(vert_at(c, z_near, r))).collect();
            if row_pts.len() >= 2 {
                let line_col = lerp_color(palette[1], palette[0], r as f32 / rows as f32).linear_multiply(0.25 + fade * 0.75);
                add_glow_line(painter, &row_pts, 1.1 + fade * 1.4, line_col, env.snare_flash * fade * 0.8);
            }
            for c in 0..=cols {
                let v0 = vert_at(c, z_near, r);
                let v1 = vert_at(c, z_far, r + 1);
                if let (Some(p0), Some(p1)) = (project(v0), project(v1)) {
                    let is_shoulder = (v0[0].abs() - 1.85).abs() < 0.7;
                    let col = if is_shoulder { palette[2] } else { palette[0] }.linear_multiply(0.25 + fade * 0.75);
                    add_glow_segment(painter, p0, p1, if is_shoulder { 1.8 + fade * 1.4 } else { 1.0 + fade }, col, env.kick_punch * fade * 0.5);
                }
            }
        }
        paint_scanlines(painter, rect, 24);
    }

    // -------------------------------------------------------------- 6. Kaleidoscope3DS

    fn paint_kaleidoscope(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        dt: f32,
        parallax: (f32, f32),
        audio: &AudioFeatures,
        palette: [Color32; 3],
    ) {
        let env = self.envelopes.clone();
        painter.rect_filled(rect, 0.0, Color32::from_rgb(7, 6, 14));

        self.kaleido.rot_core += dt * (0.45 + env.kick_punch * 1.6);
        self.kaleido.rot_mid -= dt * (0.35 + env.smooth_energy * 1.25);
        self.kaleido.rot_outer += dt * (0.28 + audio.treble * 1.8 + env.snare_flash * 1.4);

        let center = Pos2::new(rect.center().x + parallax.0 * 42.0, rect.center().y + parallax.1 * 42.0);
        let max_r = rect.height().min(rect.width()) * (0.46 + env.kick_punch * 0.04);

        if self.kaleido.trails.len() >= 6 {
            self.kaleido.trails.pop_back();
        }
        self.kaleido.trails.push_front(KaleidoTrail {
            rot_outer: self.kaleido.rot_outer,
            scale: 1.0 + env.kick_punch * 0.08,
            color: lerp_color(palette[1], palette[2], env.snare_flash),
        });

        painter.circle_filled(center, max_r * (0.55 + env.snare_flash * 0.35), palette[0].linear_multiply(0.11 + env.kick_punch * 0.14));
        painter.circle_filled(center, max_r * (0.28 + env.kick_punch * 0.12), palette[1].linear_multiply(0.18 + env.snare_flash * 0.22));

        for (ti, trail) in self.kaleido.trails.iter().enumerate().skip(1) {
            let fade = (1.0 - ti as f32 / 6.0).clamp(0.0, 1.0) * 0.22;
            let r_ring = max_r * 0.72 * trail.scale;
            let pts: Vec<Pos2> = (0..=8).map(|f| {
                let a = (f as f32 / 8.0) * TAU + trail.rot_outer;
                Pos2::new(center.x + a.cos() * r_ring, center.y + a.sin() * r_ring)
            }).collect();
            painter.add(Shape::line(pts, Stroke::new(1.8, trail.color.linear_multiply(fade))));
        }

        let folds = 8usize;
        for f in 0..folds {
            let base_a = (f as f32 / folds as f32) * TAU + self.kaleido.rot_outer;
            let half_a = TAU / (folds as f32 * 2.0);
            let band = audio.bands[(20 + (f * 3) % 12).min(31)];
            let r_in = max_r * (0.48 + audio.mid * 0.12);
            let r_tip = max_r * (0.76 + audio.treble * 0.24 + band * 0.14 + env.snare_flash * 0.12);
            let tip = Pos2::new(center.x + base_a.cos() * r_tip, center.y + base_a.sin() * r_tip);
            let left = Pos2::new(center.x + (base_a - half_a * 0.68).cos() * r_in, center.y + (base_a - half_a * 0.68).sin() * r_in);
            let right = Pos2::new(center.x + (base_a + half_a * 0.68).cos() * r_in, center.y + (base_a + half_a * 0.68).sin() * r_in);
            let root = Pos2::new(center.x + base_a.cos() * (r_in * 0.65), center.y + base_a.sin() * (r_in * 0.65));
            let tip_c = lerp_color(palette[2], Color32::WHITE, env.snare_flash * 0.55);
            let side_c = palette[f % 3].linear_multiply(0.55);
            let root_c = palette[0].linear_multiply(0.22);
            add_tri_gradient(painter, [root, left, tip], [root_c, side_c, tip_c]);
            add_tri_gradient(painter, [root, tip, right], [root_c, tip_c, side_c]);
            add_glow_line(painter, &[left, tip, right], 1.2 + band * 1.4, tip_c, env.snare_flash);
        }

        for f in 0..folds {
            let base_a = (f as f32 / folds as f32) * TAU + self.kaleido.rot_mid;
            let next_a = ((f + 1) as f32 / folds as f32) * TAU + self.kaleido.rot_mid;
            let mid_a = (base_a + next_a) * 0.5;
            let band = audio.bands[6 + (f * 2) % 16];
            let p0 = Pos2::new(center.x + base_a.cos() * (max_r * (0.24 + env.kick_punch * 0.08)), center.y + base_a.sin() * (max_r * (0.24 + env.kick_punch * 0.08)));
            let ctrl = Pos2::new(center.x + mid_a.cos() * (max_r * (0.58 + audio.mid * 0.22 + band * 0.14)), center.y + mid_a.sin() * (max_r * (0.58 + audio.mid * 0.22 + band * 0.14)));
            let p2 = Pos2::new(center.x + next_a.cos() * (max_r * (0.44 + audio.mid * 0.14)), center.y + next_a.sin() * (max_r * (0.44 + audio.mid * 0.14)));
            let curve: Vec<Pos2> = (0..=10).map(|step| {
                let t = step as f32 / 10.0;
                let u = 1.0 - t;
                Pos2::new(u * u * p0.x + 2.0 * u * t * ctrl.x + t * t * p2.x, u * u * p0.y + 2.0 * u * t * ctrl.y + t * t * p2.y)
            }).collect();
            add_glow_line(painter, &curve, 1.5 + band * 2.0, lerp_color(palette[1], palette[2], band), env.snare_flash * 0.7);

            let c_in = Pos2::new(center.x + base_a.cos() * (max_r * 0.18), center.y + base_a.sin() * (max_r * 0.18));
            let c_out = Pos2::new(center.x + base_a.cos() * (max_r * (0.46 + band * 0.16)), center.y + base_a.sin() * (max_r * (0.46 + band * 0.16)));
            let c_l = Pos2::new(center.x + (base_a - 0.16).cos() * (max_r * 0.34), center.y + (base_a - 0.16).sin() * (max_r * 0.34));
            let c_r = Pos2::new(center.x + (base_a + 0.16).cos() * (max_r * 0.34), center.y + (base_a + 0.16).sin() * (max_r * 0.34));
            let fc0 = palette[0].linear_multiply(0.45);
            let fc1 = lerp_color(palette[1], palette[2], band).linear_multiply(0.85);
            add_tri_gradient(painter, [c_in, c_l, c_out], [fc0, fc1.linear_multiply(0.6), fc1]);
            add_tri_gradient(painter, [c_in, c_out, c_r], [fc0, fc1, fc1.linear_multiply(0.6)]);
        }

        let core_r = max_r * (0.14 + audio.bass * 0.12 + env.kick_punch * 0.11);
        for f in 0..folds {
            let a = (f as f32 / folds as f32) * TAU + self.kaleido.rot_core;
            let tip = Pos2::new(center.x + a.cos() * core_r, center.y + a.sin() * core_r);
            let pl = Pos2::new(center.x + (a - TAU / 16.8).cos() * (core_r * 0.45), center.y + (a - TAU / 16.8).sin() * (core_r * 0.45));
            let pr = Pos2::new(center.x + (a + TAU / 16.8).cos() * (core_r * 0.45), center.y + (a + TAU / 16.8).sin() * (core_r * 0.45));
            let c_center = lerp_color(palette[2], Color32::WHITE, env.kick_punch * 0.65);
            add_tri_gradient(painter, [center, pl, tip], [c_center, palette[f % 2], c_center]);
            add_tri_gradient(painter, [center, tip, pr], [c_center, c_center, palette[f % 2]]);
        }
    }

    // -------------------------------------------------------------- 7-10. Previous Test Presets

    fn paint_legacy_tunnel(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        let speed = 3.5 + audio.bass * 12.0 + audio.energy * 4.0;
        self.legacy.tunnel_offset = (self.legacy.tunnel_offset + speed * dt) % 1.0;
        painter.rect_filled(rect, 0.0, Color32::from_rgb(8, 10, 18));
        let center = rect.center();
        let fov = rect.height().max(rect.width()) * 0.65;
        let cam_x = (self.time * 0.7).sin() * (0.25 + audio.mid * 0.35) + parallax.0;
        let cam_y = (self.time * 0.5).cos() * (0.20 + audio.mid * 0.30) + parallax.1;
        let project = |x: f32, y: f32, z: f32| -> Option<Pos2> {
            (z > 0.15).then(|| Pos2::new(center.x + ((x - cam_x) / z) * fov, center.y + ((y - cam_y) / z) * fov))
        };
        let (ring_count, sides) = (20usize, 8usize);
        for i in (0..ring_count).rev() {
            let z = i as f32 + (1.0 - self.legacy.tunnel_offset);
            if z < 0.2 {
                continue;
            }
            let depth_fade = (1.0 - z / ring_count as f32).clamp(0.0, 1.0);
            let twist = z * 0.14 + self.time * 0.45;
            let base_radius = 2.4 + audio.bass * 0.45;
            let mut ring_pts = Vec::with_capacity(sides + 1);
            for s in 0..sides {
                let r = base_radius + audio.bands[(s * 4 + i) % 32] * 0.55;
                let theta = (s as f32 / sides as f32) * TAU + twist;
                if let Some(pt) = project(theta.cos() * r, theta.sin() * r, z) {
                    ring_pts.push(pt);
                }
            }
            if ring_pts.len() == sides {
                let color = lerp_color(palette[0], palette[1], i as f32 / ring_count as f32).linear_multiply(depth_fade * 0.85);
                ring_pts.push(ring_pts[0]);
                painter.add(Shape::line(ring_pts, Stroke::new((1.2 + depth_fade * 2.2) * (1.0 + audio.bass * 0.4), color)));
            }
        }
        for cube in &mut self.legacy.cubes {
            cube.z -= speed * dt * 1.15;
            if cube.z < 0.4 {
                cube.z += 18.0;
            }
            cube.angle += dt * (0.4 + audio.treble * 1.2);
            for axis in 0..3 {
                cube.rot[axis] += cube.rot_speed[axis] * dt * (1.0 + audio.energy * 2.0);
            }
            let scale = 0.18 + audio.bands[cube.band_idx] * 0.35 + audio.bass * 0.12;
            let orbit_r = cube.radius - audio.bass * 0.25;
            let fade = (1.0 - cube.z / 18.0).clamp(0.0, 1.0);
            draw_wireframe_cube(painter, [cube.angle.cos() * orbit_r, cube.angle.sin() * orbit_r, cube.z], scale, cube.rot, Stroke::new(1.5 + fade * 1.5, palette[2].linear_multiply(fade * 0.95)), &project);
        }
    }

    fn paint_legacy_starfield(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(5, 7, 15));
        let center = rect.center();
        let fov = rect.height() * 0.65;
        let warp = 3.0 + audio.bass * 18.0 + audio.energy * 6.0;
        let (sr, cr) = ((self.time * 0.35).sin() * 0.25 + parallax.0 * 0.4).sin_cos();
        for star in &mut self.legacy.stars {
            let prev_z = star.z;
            star.z -= warp * dt;
            if star.z <= 0.2 {
                star.z += 16.0;
                continue;
            }
            let rx = star.x * cr - star.y * sr - parallax.0;
            let ry = star.x * sr + star.y * cr - parallax.1;
            let p_now = Pos2::new(center.x + (rx / star.z) * fov, center.y + (ry / star.z) * fov);
            let p_old = Pos2::new(center.x + (rx / prev_z) * fov, center.y + (ry / prev_z) * fov);
            if !rect.contains(p_now) {
                continue;
            }
            let fade = (1.0 - star.z / 16.0).clamp(0.0, 1.0);
            let col = palette[star.color_idx].linear_multiply(fade);
            let radius = 1.2 + fade * (2.5 + audio.treble * 2.5);
            if audio.bass > 0.35 {
                painter.line_segment([p_old, p_now], Stroke::new(radius, col));
            } else {
                painter.circle_filled(p_now, radius, col);
            }
        }
    }

    fn paint_legacy_ocean(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(6, 22, 36));
        for layer in 0..3 {
            let fl = layer as f32;
            let base_y = rect.top() + rect.height() * (0.16 + fl * 0.05) + parallax.1 * 20.0;
            let amp = 10.0 + audio.bass * 28.0 + fl * 6.0;
            let freq = 0.008 + fl * 0.003;
            let phase = self.time * (1.2 + fl * 0.4) + fl + parallax.0 * 2.0;
            let pts: Vec<Pos2> = (0..=48).map(|step| {
                let x = rect.left() + (step as f32 / 48.0) * rect.width();
                let band = audio.bands[(step * 2 + layer * 5) % 32];
                Pos2::new(x, base_y + (x * freq + phase).sin() * amp - band * 18.0)
            }).collect();
            painter.add(Shape::line(pts, Stroke::new(2.2, palette[layer % 3].linear_multiply(0.45 - fl * 0.1))));
        }
        for b in &mut self.legacy.bubbles {
            b.y -= (b.speed + audio.energy * 0.18) * dt;
            if b.y < -0.05 {
                b.y = 1.05;
            }
            let px = rect.left() + b.x * rect.width() + (self.time * 2.2 + b.wobble_phase).sin() * 14.0 + parallax.0 * 25.0;
            let py = rect.top() + b.y * rect.height();
            let r = b.base_radius * (1.0 + audio.bands[b.band_idx] * 1.4 + audio.bass * 0.35);
            painter.circle_stroke(Pos2::new(px, py), r, Stroke::new(1.5, palette[b.band_idx % 3].linear_multiply(0.55)));
            painter.circle_filled(Pos2::new(px - r * 0.32, py - r * 0.32), (r * 0.22).max(1.2), Color32::from_white_alpha(140));
        }
    }

    fn paint_legacy_skyline(&mut self, painter: &egui::Painter, rect: Rect, dt: f32, parallax: (f32, f32), audio: &AudioFeatures, palette: [Color32; 3]) {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(10, 8, 20));
        let horizon_y = rect.top() + rect.height() * 0.42 + parallax.1 * 45.0;
        let center_x = rect.center().x + parallax.0 * 60.0;
        self.legacy.scroll = (self.legacy.scroll + (2.5 + audio.bass * 7.0) * dt) % 1.0;
        let (cols, rows) = (16, 12);
        for row in (0..rows).rev() {
            let z = (row as f32 + (1.0 - self.legacy.scroll)) * 0.85 + 0.6;
            let fade = (1.0 - z / 11.0).clamp(0.0, 1.0);
            let scale = 1.0 / z;
            let ground_y = horizon_y + scale * rect.height() * 0.55;
            for col_idx in 0..cols {
                let norm_x = (col_idx as f32 / (cols - 1) as f32) * 2.0 - 1.0;
                let band = audio.bands[(col_idx * 2 + row) % 32];
                let w = (rect.width() / cols as f32) * scale * 1.9;
                let h = (12.0 + band * 160.0 + audio.bass * 35.0) * scale;
                let x = center_x + norm_x * rect.width() * 0.85 * scale;
                let bar_rect = Rect::from_min_max(Pos2::new(x - w * 0.42, ground_y - h), Pos2::new(x + w * 0.42, ground_y));
                painter.rect_filled(bar_rect, 1.0, palette[col_idx % 2].linear_multiply(fade * 0.35));
                painter.rect_stroke(bar_rect, 1.0, Stroke::new(1.2, palette[2].linear_multiply(fade * 0.85)), egui::StrokeKind::Inside);
            }
        }
    }
}

// ------------------------------------------------------------------ Shared Helpers

fn project_pt(center: Pos2, fov: f32, cam: [f32; 3], roll: f32, p: [f32; 3]) -> Option<Pos2> {
    let z = p[2] - cam[2];
    if z <= 0.15 {
        return None;
    }
    let (dx, dy) = (p[0] - cam[0], p[1] - cam[1]);
    let (sr, cr) = roll.sin_cos();
    Some(Pos2::new(center.x + ((dx * cr - dy * sr) / z) * fov, center.y - ((dx * sr + dy * cr) / z) * fov))
}

fn fog_color(c: Color32, fog: Color32, z: f32, far_z: f32) -> Color32 {
    let t = (z / far_z.max(1.0)).clamp(0.0, 1.0);
    lerp_color(c, fog, t * t)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

fn add_tri_gradient(painter: &egui::Painter, pts: [Pos2; 3], cols: [Color32; 3]) {
    let mut mesh = egui::Mesh::default();
    for i in 0..3 {
        mesh.vertices.push(egui::epaint::Vertex { pos: pts[i], uv: Pos2::ZERO, color: cols[i] });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2]);
    painter.add(Shape::mesh(mesh));
}

fn add_quad_gradient(painter: &egui::Painter, pts: [Pos2; 4], cols: [Color32; 4]) {
    let mut mesh = egui::Mesh::default();
    for i in 0..4 {
        mesh.vertices.push(egui::epaint::Vertex { pos: pts[i], uv: Pos2::ZERO, color: cols[i] });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));
}

fn add_glow_segment(painter: &egui::Painter, a: Pos2, b: Pos2, core_w: f32, color: Color32, glow: f32) {
    painter.line_segment([a, b], Stroke::new(core_w * 3.2 + glow * 4.5, color.linear_multiply(0.18 + glow * 0.14)));
    painter.line_segment([a, b], Stroke::new(core_w * 1.7 + glow * 2.0, color.linear_multiply(0.45 + glow * 0.2)));
    painter.line_segment([a, b], Stroke::new(core_w, lerp_color(color, Color32::WHITE, 0.35 + glow * 0.35)));
}

fn add_glow_line(painter: &egui::Painter, pts: &[Pos2], core_w: f32, color: Color32, glow: f32) {
    if pts.len() < 2 {
        return;
    }
    painter.add(Shape::line(pts.to_vec(), Stroke::new(core_w * 3.0 + glow * 4.0, color.linear_multiply(0.16 + glow * 0.14))));
    painter.add(Shape::line(pts.to_vec(), Stroke::new(core_w * 1.65 + glow * 1.8, color.linear_multiply(0.42 + glow * 0.2))));
    painter.add(Shape::line(pts.to_vec(), Stroke::new(core_w, lerp_color(color, Color32::WHITE, 0.35 + glow * 0.35))));
}

#[allow(clippy::too_many_arguments)]
fn draw_3d_pillar<F: Fn([f32; 3]) -> Option<Pos2>>(
    painter: &egui::Painter,
    cx: f32,
    base_y: f32,
    cz: f32,
    hw: f32,
    h: f32,
    hd: f32,
    c_front: Color32,
    c_side: Color32,
    project: &F,
) {
    let (y0, y1, zf, zb) = (base_y, base_y + h, cz - hd, cz + hd);
    if let (Some(fl0), Some(fr0), Some(fl1), Some(fr1)) = (project([cx - hw, y0, zf]), project([cx + hw, y0, zf]), project([cx - hw, y1, zf]), project([cx + hw, y1, zf])) {
        add_quad_gradient(painter, [fl1, fr1, fr0, fl0], [c_front, c_front, lerp_color(c_front, Color32::BLACK, 0.35), lerp_color(c_front, Color32::BLACK, 0.35)]);
    }
    if cx < 0.0 {
        if let (Some(r0f), Some(r0b), Some(r1f), Some(r1b)) = (project([cx + hw, y0, zf]), project([cx + hw, y0, zb]), project([cx + hw, y1, zf]), project([cx + hw, y1, zb])) {
            add_quad_gradient(painter, [r1f, r1b, r0b, r0f], [c_side, c_side, Color32::from_rgb(8, 10, 18), Color32::from_rgb(8, 10, 18)]);
        }
    } else if let (Some(l0f), Some(l0b), Some(l1f), Some(l1b)) = (project([cx - hw, y0, zf]), project([cx - hw, y0, zb]), project([cx - hw, y1, zf]), project([cx - hw, y1, zb])) {
        add_quad_gradient(painter, [l1b, l1f, l0f, l0b], [c_side, c_side, Color32::from_rgb(8, 10, 18), Color32::from_rgb(8, 10, 18)]);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_3d_octahedron<F: Fn([f32; 3]) -> Option<Pos2>>(
    painter: &egui::Painter,
    center: [f32; 3],
    r: f32,
    rot: [f32; 3],
    color: Color32,
    fade: f32,
    snare_flash: f32,
    project: &F,
) {
    const VERTS: [[f32; 3]; 6] = [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0]];
    const FACES: [[usize; 3]; 8] = [[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 1], [5, 2, 1], [5, 3, 2], [5, 4, 3], [5, 1, 4]];
    let ((sx, cx), (sy, cy)) = (rot[0].sin_cos(), rot[1].sin_cos());
    let mut world = [[0.0f32; 3]; 6];
    let mut proj = [None; 6];
    for (i, v) in VERTS.iter().enumerate() {
        let (y1, z1) = (v[1] * r * cx - v[2] * r * sx, v[1] * r * sx + v[2] * r * cx);
        let (x2, z2) = (v[0] * r * cy + z1 * sy, -v[0] * r * sy + z1 * cy);
        let p = [center[0] + x2, center[1] + y1, center[2] + z2];
        world[i] = p;
        proj[i] = project(p);
    }
    let mut order: Vec<(usize, f32)> = FACES.iter().enumerate().map(|(fi, t)| (fi, (world[t[0]][2] + world[t[1]][2] + world[t[2]][2]) / 3.0)).collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (fi, _) in order {
        let t = FACES[fi];
        if let (Some(p0), Some(p1), Some(p2)) = (proj[t[0]], proj[t[1]], proj[t[2]]) {
            let c = lerp_color(Color32::from_rgb(10, 12, 20), color, (if fi < 4 { 0.9 } else { 0.45 }) * fade);
            add_tri_gradient(painter, [p0, p1, p2], [c, c, lerp_color(c, Color32::WHITE, 0.25)]);
            add_glow_line(painter, &[p0, p1, p2, p0], 1.1 + fade, color, snare_flash * fade);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_arwing<F: Fn([f32; 3]) -> Option<Pos2>>(
    painter: &egui::Painter,
    center: [f32; 3],
    bank: f32,
    pitch: f32,
    ground_y: f32,
    palette: [Color32; 3],
    kick_punch: f32,
    project: &F,
) {
    let ((sb, cb), (sp, cp)) = (bank.sin_cos(), pitch.sin_cos());
    let xform = |l: [f32; 3]| -> [f32; 3] {
        let (y1, z1) = (l[1] * cp - l[2] * sp, l[1] * sp + l[2] * cp);
        [center[0] + l[0] * cb - y1 * sb, center[1] + l[0] * sb + y1 * cb, center[2] + z1]
    };

    if let (Some(sn), Some(sl), Some(sr), Some(sbk)) = (
        project([center[0], ground_y + 0.02, center[2] + 0.65]),
        project([center[0] - cb * 0.95, ground_y + 0.02, center[2] - 0.18]),
        project([center[0] + cb * 0.95, ground_y + 0.02, center[2] - 0.18]),
        project([center[0], ground_y + 0.02, center[2] - 0.36]),
    ) {
        let sc = Color32::from_black_alpha(120);
        add_tri_gradient(painter, [sn, sl, sbk], [sc, sc, sc]);
        add_tri_gradient(painter, [sn, sbk, sr], [sc, sc, sc]);
    }

    // Authentic Super-FX Arwing proportions matching Screenshot 8 (broad swept outer wings + tall blue inner fins + crimson tail base).
    let nose = xform([0.0, 0.01, 0.72]);
    let hull_top = xform([0.0, 0.21, -0.10]);
    let hull_l = xform([-0.22, -0.04, -0.22]);
    let hull_r = xform([0.22, -0.04, -0.22]);
    let wing_l_tip = xform([-1.05, -0.34, -0.28]);
    let wing_l_in = xform([-0.24, -0.03, 0.08]);
    let wing_r_tip = xform([1.05, -0.34, -0.28]);
    let wing_r_in = xform([0.24, -0.03, 0.08]);
    let fin_l_top = xform([-0.34, 0.34, -0.20]);
    let fin_r_top = xform([0.34, 0.34, -0.20]);
    let canopy_f = xform([0.0, 0.14, 0.26]);
    let canopy_l = xform([-0.10, 0.06, -0.02]);
    let canopy_r = xform([0.10, 0.06, -0.02]);

    let wing_lit = lerp_color(palette[0], Color32::from_rgb(190, 206, 224), 0.62);
    let wing_dark = lerp_color(wing_lit, Color32::from_rgb(42, 50, 74), 0.48);
    let fin_col = lerp_color(palette[0], Color32::from_rgb(35, 88, 220), 0.65);
    let body_top = lerp_color(Color32::from_rgb(232, 238, 246), palette[0], 0.16);

    if let (Some(li), Some(ll), Some(lt)) = (project(wing_l_in), project(hull_l), project(wing_l_tip)) {
        add_tri_gradient(painter, [li, ll, lt], [wing_lit, wing_dark, wing_lit]);
        add_glow_line(painter, &[li, lt, ll], 1.1, wing_lit, 0.2);
    }
    if let (Some(ri), Some(rl), Some(rt)) = (project(wing_r_in), project(hull_r), project(wing_r_tip)) {
        add_tri_gradient(painter, [ri, rt, rl], [wing_lit, wing_lit, wing_dark]);
        add_glow_line(painter, &[ri, rt, rl], 1.1, wing_lit, 0.2);
    }
    if let (Some(li), Some(ll), Some(fl)) = (project(wing_l_in), project(hull_l), project(fin_l_top)) {
        add_tri_gradient(painter, [li, fl, ll], [fin_col, lerp_color(fin_col, Color32::WHITE, 0.22), fin_col]);
    }
    if let (Some(ri), Some(rl), Some(fr)) = (project(wing_r_in), project(hull_r), project(fin_r_top)) {
        add_tri_gradient(painter, [ri, rl, fr], [fin_col, fin_col, lerp_color(fin_col, Color32::WHITE, 0.22)]);
    }
    if let (Some(np), Some(ht), Some(hl), Some(hr)) = (project(nose), project(hull_top), project(hull_l), project(hull_r)) {
        add_tri_gradient(painter, [np, ht, hl], [body_top, body_top, wing_dark]);
        add_tri_gradient(painter, [np, hr, ht], [body_top, wing_dark, body_top]);
        let rear_red = Color32::from_rgb(205, 42, 68);
        add_tri_gradient(painter, [hl, ht, hr], [rear_red, body_top, rear_red]);
    }
    if let (Some(cf), Some(cl), Some(cr), Some(ht)) = (project(canopy_f), project(canopy_l), project(canopy_r), project(hull_top)) {
        let glass = lerp_color(palette[2], Color32::from_rgb(80, 220, 255), 0.5);
        add_tri_gradient(painter, [cf, cl, ht], [glass, glass.linear_multiply(0.75), Color32::WHITE]);
        add_tri_gradient(painter, [cf, ht, cr], [glass, Color32::WHITE, glass.linear_multiply(0.75)]);
    }
    if let Some(thr) = project(xform([0.0, 0.04, -0.25])) {
        let glow_r = 5.0 + kick_punch * 5.0;
        painter.circle_filled(thr, glow_r * 1.6, palette[2].linear_multiply(0.32));
        painter.circle_filled(thr, glow_r, Color32::from_rgb(255, 110, 60));
        painter.circle_filled(thr, glow_r * 0.45, Color32::WHITE);
    }
}

fn draw_wireframe_cube<F: Fn(f32, f32, f32) -> Option<Pos2>>(painter: &egui::Painter, center: [f32; 3], half_size: f32, rot: [f32; 3], stroke: Stroke, project: &F) {
    const VERTS: [[f32; 3]; 8] = [[-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]];
    const EDGES: [(usize, usize); 12] = [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)];
    let ((sx, cx), (sy, cy), (sz, cz)) = (rot[0].sin_cos(), rot[1].sin_cos(), rot[2].sin_cos());
    let mut projected = [None; 8];
    for (i, v) in VERTS.iter().enumerate() {
        let (y1, z1) = (v[1] * half_size * cx - v[2] * half_size * sx, v[1] * half_size * sx + v[2] * half_size * cx);
        let (x2, z2) = (v[0] * half_size * cy + z1 * sy, -v[0] * half_size * sy + z1 * cy);
        let (x3, y3) = (x2 * cz - y1 * sz, x2 * sz + y1 * cz);
        projected[i] = project(center[0] + x3, center[1] + y3, center[2] + z2);
    }
    for &(a, b) in &EDGES {
        if let (Some(p1), Some(p2)) = (projected[a], projected[b]) {
            painter.line_segment([p1, p2], stroke);
        }
    }
}

fn draw_pixel_biker(painter: &egui::Painter, base: Pos2, px: f32, tilt: f32, wheel_rot: f32, body_col: Color32, helmet_col: Color32) {
    let (st, ct) = tilt.sin_cos();
    let xform = |dx: f32, dy: f32| Pos2::new(base.x + (dx * ct - dy * st) * px, base.y + (dx * st + dy * ct) * px);
    let rect_rot = |cx: f32, cy: f32, w: f32, h: f32, col: Color32| {
        let (hw, hh) = (w * 0.5, h * 0.5);
        add_quad_gradient(painter, [xform(cx - hw, cy - hh), xform(cx + hw, cy - hh), xform(cx + hw, cy + hh), xform(cx - hw, cy + hh)], [col, col, col, col]);
    };
    let draw_wheel = |wx: f32, wy: f32| {
        let wc = xform(wx, wy);
        let wr = px * 3.1;
        painter.circle_stroke(wc, wr, Stroke::new(px * 1.45, Color32::from_rgb(16, 16, 18)));
        painter.circle_filled(wc, wr * 0.58, Color32::from_rgb(220, 228, 236));
        for k in 0..3 {
            let a = wheel_rot + (k as f32 / 3.0) * std::f32::consts::PI;
            let d = Vec2::new(a.cos() * wr * 0.65, a.sin() * wr * 0.65);
            painter.line_segment([wc - d, wc + d], Stroke::new(px * 0.7, Color32::from_rgb(40, 44, 52)));
        }
    };
    draw_wheel(-5.2, -3.2);
    draw_wheel(5.6, -3.2);
    rect_rot(-2.0, -4.4, 8.0, 2.5, Color32::from_rgb(20, 22, 26));
    rect_rot(-0.5, -6.2, 7.8, 2.8, body_col);
    rect_rot(3.8, -6.8, 2.2, 6.0, Color32::from_rgb(235, 242, 248));
    rect_rot(-1.8, -9.2, 4.2, 5.0, Color32::from_rgb(18, 18, 22));
    rect_rot(-1.8, -9.2, 3.4, 4.4, body_col);
    rect_rot(-1.0, -6.8, 3.0, 2.6, Color32::from_rgb(28, 30, 36));
    rect_rot(1.2, -10.0, 4.2, 2.0, helmet_col);
    rect_rot(-1.2, -13.0, 4.8, 4.2, Color32::from_rgb(18, 18, 22));
    rect_rot(-1.2, -13.0, 4.0, 3.4, helmet_col);
    rect_rot(0.6, -12.8, 2.2, 1.4, Color32::from_rgb(22, 24, 30));
    rect_rot(-0.4, -14.8, 3.0, 1.1, body_col);
}

fn draw_pixel_trophy(painter: &egui::Painter, at: Pos2, px: f32, gold: Color32) {
    let dark = lerp_color(gold, Color32::from_rgb(130, 80, 10), 0.55);
    painter.rect_filled(Rect::from_min_size(at, Vec2::new(px * 6.0, px * 4.0)), 0.0, gold);
    painter.rect_filled(Rect::from_min_size(at + Vec2::new(px * 1.2, px * 4.0), Vec2::new(px * 3.6, px * 2.5)), 0.0, dark);
    painter.rect_filled(Rect::from_min_size(at + Vec2::new(px * 2.0, px * 6.5), Vec2::new(px * 2.0, px * 2.5)), 0.0, gold);
    painter.rect_filled(Rect::from_min_size(at + Vec2::new(px * 0.8, px * 9.0), Vec2::new(px * 4.4, px * 1.8)), 0.0, dark);
}

fn draw_cog_wheel(painter: &egui::Painter, center: Pos2, radius: f32, teeth: usize, angle: f32, col: Color32) {
    let rim_col = lerp_color(col, Color32::WHITE, 0.14);
    let inner_r = radius * 0.80;
    let outer_r = radius * 1.02;
    painter.circle_filled(center, inner_r, col);
    painter.circle_stroke(center, inner_r * 0.72, Stroke::new((radius * 0.08).max(1.5), lerp_color(col, Color32::BLACK, 0.45)));
    painter.circle_filled(center, radius * 0.24, Color32::from_rgb(14, 18, 28));
    for t in 0..teeth {
        let a = angle + (t as f32 / teeth as f32) * TAU;
        let half = (TAU / teeth as f32) * 0.26;
        let p0 = center + Vec2::new((a - half).cos(), (a - half).sin()) * inner_r;
        let p1 = center + Vec2::new((a - half * 0.75).cos(), (a - half * 0.75).sin()) * outer_r;
        let p2 = center + Vec2::new((a + half * 0.75).cos(), (a + half * 0.75).sin()) * outer_r;
        let p3 = center + Vec2::new((a + half).cos(), (a + half).sin()) * inner_r;
        add_quad_gradient(painter, [p0, p1, p2, p3], [col, rim_col, rim_col, col]);
    }
}

fn draw_segmented_sun(painter: &egui::Painter, center: Pos2, r: f32, horizon_y: f32, top_col: Color32, mid_col: Color32, bot_col: Color32) {
    let strips = 26usize;
    for i in 0..strips {
        let (f0, f1) = ((i as f32 / strips as f32) * 2.0 - 1.0, ((i + 1) as f32 / strips as f32) * 2.0 - 1.0);
        let y0 = center.y + f0 * r;
        let y1 = (center.y + f1 * r).min(horizon_y);
        if y1 <= y0 || (f0 > 0.08 && (i % 3 == 1 || (f0 > 0.55 && i % 2 == 1))) {
            continue;
        }
        let mid_f = (f0 + f1) * 0.5;
        let half_w = r * (1.0 - mid_f * mid_f).max(0.0).sqrt();
        let t = ((mid_f + 1.0) * 0.5).clamp(0.0, 1.0);
        let col = if t < 0.5 { lerp_color(top_col, mid_col, t * 2.0) } else { lerp_color(mid_col, bot_col, (t - 0.5) * 2.0) };
        painter.rect_filled(Rect::from_min_max(Pos2::new(center.x - half_w, y0), Pos2::new(center.x + half_w, y1)), 0.0, col);
    }
}

fn draw_gw_juggler(painter: &egui::Painter, feet: Pos2, h: f32, col: Color32, flash: f32, stance: usize) {
    let u = h / 24.0;
    let body_col = if flash > 0.1 { lerp_color(col, Color32::from_rgb(45, 58, 42), flash * 0.4) } else { col };
    let head = Pos2::new(feet.x, feet.y - u * 18.0);
    painter.circle_filled(head, u * 3.8, body_col);
    painter.circle_filled(Pos2::new(head.x - u * 3.6, head.y - u * 0.5), u * 1.1, body_col);
    painter.circle_filled(Pos2::new(head.x + u * 3.6, head.y - u * 0.5), u * 1.1, body_col);
    if col.a() > 120 {
        let eye_dx = match stance { 0 => -0.7, 2 => 0.7, _ => 0.0 };
        let lcd_cut = Color32::from_rgb(208, 224, 162);
        painter.circle_filled(Pos2::new(head.x - u * 1.2 + eye_dx * u, head.y - u * 0.7), u * 0.85, lcd_cut);
        painter.circle_filled(Pos2::new(head.x + u * 1.2 + eye_dx * u, head.y - u * 0.7), u * 0.85, lcd_cut);
        // Classic Mr. Game & Watch open oval mouth cutout (Screenshots 4-6).
        painter.rect_filled(Rect::from_center_size(Pos2::new(head.x, head.y + u * 1.6), Vec2::new(u * 2.4, u * 1.2)), u * 0.5, lcd_cut);
    }
    painter.rect_filled(Rect::from_min_max(Pos2::new(feet.x - u * 1.9, feet.y - u * 14.5), Pos2::new(feet.x + u * 1.9, feet.y - u * 6.5)), u * 0.8, body_col);
    painter.line_segment([Pos2::new(feet.x - u * 1.0, feet.y - u * 7.0), Pos2::new(feet.x - u * 3.2, feet.y - u * 0.6)], Stroke::new(u * 2.1, body_col));
    painter.line_segment([Pos2::new(feet.x + u * 1.0, feet.y - u * 7.0), Pos2::new(feet.x + u * 3.2, feet.y - u * 0.6)], Stroke::new(u * 2.1, body_col));
    painter.rect_filled(Rect::from_min_size(Pos2::new(feet.x - u * 5.0, feet.y - u * 1.4), Vec2::new(u * 3.0, u * 1.4)), u * 0.5, body_col);
    painter.rect_filled(Rect::from_min_size(Pos2::new(feet.x + u * 2.0, feet.y - u * 1.4), Vec2::new(u * 3.0, u * 1.4)), u * 0.5, body_col);
    let lift = if flash > 0.25 { -u * 2.6 } else { 0.0 };
    painter.line_segment([Pos2::new(feet.x - u * 1.5, feet.y - u * 12.2), Pos2::new(feet.x - u * 6.2, feet.y - u * 13.5 + lift)], Stroke::new(u * 1.8, body_col));
    painter.line_segment([Pos2::new(feet.x + u * 1.5, feet.y - u * 12.2), Pos2::new(feet.x + u * 6.2, feet.y - u * 13.5 + lift)], Stroke::new(u * 1.8, body_col));
}

fn draw_lcd_soccer_ball(painter: &egui::Painter, center: Pos2, r: f32, spin: f32) {
    let dark = Color32::from_rgb(18, 22, 18);
    painter.circle_filled(center, r, Color32::from_rgb(236, 244, 210));
    painter.circle_stroke(center, r, Stroke::new((r * 0.14).max(1.5), dark));
    let mut pent = Vec::with_capacity(6);
    for k in 0..5 {
        let a = spin + (k as f32 / 5.0) * TAU;
        let inner = Pos2::new(center.x + a.cos() * r * 0.38, center.y + a.sin() * r * 0.38);
        let outer = Pos2::new(center.x + a.cos() * r * 0.94, center.y + a.sin() * r * 0.94);
        painter.line_segment([inner, outer], Stroke::new((r * 0.11).max(1.2), dark));
        pent.push(inner);
    }
    if let Some(&first) = pent.first() {
        pent.push(first);
    }
    painter.add(Shape::convex_polygon(pent, dark, Stroke::NONE));
}

/// 4-digit 3x5 dot-matrix LCD scoreboard matching Screenshots 4-6.
fn draw_dotmatrix_number(painter: &egui::Painter, area: Rect, value: u32) {
    const FONT_3X5: [[u8; 5]; 10] = [
        [0b111, 0b101, 0b101, 0b101, 0b111], // 0
        [0b010, 0b110, 0b010, 0b010, 0b111], // 1
        [0b111, 0b001, 0b111, 0b100, 0b111], // 2
        [0b111, 0b001, 0b111, 0b001, 0b111], // 3
        [0b101, 0b101, 0b111, 0b001, 0b001], // 4
        [0b111, 0b100, 0b111, 0b001, 0b111], // 5
        [0b111, 0b100, 0b111, 0b101, 0b111], // 6
        [0b111, 0b001, 0b001, 0b001, 0b001], // 7
        [0b111, 0b101, 0b111, 0b101, 0b111], // 8
        [0b111, 0b101, 0b111, 0b001, 0b111], // 9
    ];
    let digits = [(value / 1000) % 10, (value / 100) % 10, (value / 10) % 10, value % 10];
    let slot_w = area.width() / 4.0;
    let off_col = Color32::from_rgba_unmultiplied(230, 240, 232, 34);
    let on_col = Color32::from_rgb(236, 244, 236);
    for (i, d) in digits.iter().enumerate() {
        let cell = Rect::from_min_size(Pos2::new(area.left() + i as f32 * slot_w, area.top()), Vec2::new(slot_w, area.height())).shrink2(Vec2::new(slot_w * 0.14, 1.0));
        let dw = cell.width() / 3.0;
        let dh = cell.height() / 5.0;
        let dot_s = dw.min(dh) * 0.72;
        let glyph = FONT_3X5[(*d as usize) % 10];
        for (ry, row_bits) in glyph.iter().enumerate() {
            for cx in 0..3 {
                let on = (row_bits & (1 << (2 - cx))) != 0;
                let p = Pos2::new(cell.left() + (cx as f32 + 0.5) * dw, cell.top() + (ry as f32 + 0.5) * dh);
                painter.rect_filled(Rect::from_center_size(p, Vec2::splat(dot_s)), 0.5, if on { on_col } else { off_col });
            }
        }
    }
}

fn paint_scanlines(painter: &egui::Painter, rect: Rect, alpha: u8) {
    let col = Color32::from_black_alpha(alpha);
    let mut y = rect.top();
    for _ in 0..400 {
        if y >= rect.bottom() {
            break;
        }
        painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0, col));
        y += 4.0;
    }
}

fn paint_vignette(painter: &egui::Painter, rect: Rect) {
    let (center_c, edge_c, corner_c) = (Color32::TRANSPARENT, Color32::from_black_alpha(120), Color32::from_black_alpha(165));
    let mut mesh = egui::Mesh::default();
    let c = rect.center();
    let (l, r, t, b) = (rect.left(), rect.right(), rect.top(), rect.bottom());
    for (pos, color) in [(c, center_c), (Pos2::new(c.x, t), edge_c), (Pos2::new(r, c.y), edge_c), (Pos2::new(c.x, b), edge_c), (Pos2::new(l, c.y), edge_c), (Pos2::new(l, t), corner_c), (Pos2::new(r, t), corner_c), (Pos2::new(r, b), corner_c), (Pos2::new(l, b), corner_c)] {
        mesh.vertices.push(egui::epaint::Vertex { pos, uv: Pos2::ZERO, color });
    }
    mesh.indices.extend_from_slice(&[0, 5, 1, 0, 1, 6, 0, 6, 2, 0, 2, 7, 0, 7, 3, 0, 3, 8, 0, 8, 4, 0, 4, 5]);
    painter.add(Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_keys_round_trip_and_handle_legacy() {
        for preset in VisualizerPreset::ALL {
            assert_eq!(VisualizerPreset::from_key(preset.key()), preset);
        }
        assert_eq!(VisualizerPreset::from_key("off"), VisualizerPreset::BlurredCover);
        assert_eq!(VisualizerPreset::from_key("tunnel_3ds"), VisualizerPreset::TestTunnel3DS);
        assert_eq!(VisualizerPreset::from_key("starfield_3ds"), VisualizerPreset::TestStarfield3DS);
        assert_eq!(VisualizerPreset::from_key("ocean_3ds"), VisualizerPreset::TestOcean3DS);
        assert_eq!(VisualizerPreset::from_key("skyline_3ds"), VisualizerPreset::TestSkyline3DS);
    }

    #[test]
    fn palette_mode_round_trip() {
        for mode in PaletteMode::ALL {
            assert_eq!(PaletteMode::from_key(mode.key()), mode);
        }
    }

    #[test]
    fn envelopes_spike_and_decay_cleanly() {
        let mut env = AudioEnvelopes::default();
        let kick = AudioFeatures { bass: 0.9, mid: 0.4, treble: 0.3, energy: 0.75, bands: [0.5; 32] };
        env.update(&kick, 0.016);
        assert!(env.kick_punch > 0.6);
        let silence = AudioFeatures::default();
        for _ in 0..30 {
            env.update(&silence, 0.03);
        }
        assert!(env.kick_punch < 0.05);
        assert!(env.snare_flash < 0.05);
    }

    #[test]
    fn all_presets_including_tests_paint_without_panicking() {
        let ctx = egui::Context::default();
        let mut vis = Retro3DSVisualizer::default();
        let audio = AudioFeatures { bass: 0.82, mid: 0.6, treble: 0.7, energy: 0.75, bands: [0.55; 32] };
        let input = VisualizerInput {
            pointer_pos: Some(Pos2::new(320.0, 220.0)),
            track_hash: 0xABCD_1234,
            track_progress: 0.97,
            move_x: 0.5,
            move_y: -0.2,
            fire_laser: true,
            boost_left: true,
            boost_right: true,
            step_left: true,
            step_right: false,
        };
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(960.0, 640.0));
            let painter = ui.painter_at(rect);
            for preset in VisualizerPreset::ALL {
                vis.preset = preset;
                for _ in 0..3 {
                    vis.update_and_paint_interactive(&painter, rect, 0.016, &input, &audio, NEON_PALETTE);
                }
            }
        });
        out.textures_delta.clear();
    }

    #[test]
    fn nan_audio_and_tiny_rects_do_not_panic() {
        let ctx = egui::Context::default();
        let mut vis = Retro3DSVisualizer::default();
        let audio = AudioFeatures { bass: f32::NAN, mid: f32::INFINITY, treble: f32::NEG_INFINITY, energy: f32::NAN, bands: [f32::NAN; 32] };
        let input = VisualizerInput { track_hash: 7, ..Default::default() };
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            for size in [egui::vec2(960.0, 640.0), egui::vec2(360.0, 740.0), egui::vec2(48.0, 32.0)] {
                let rect = Rect::from_min_size(Pos2::ZERO, size);
                let painter = ui.painter_at(rect);
                for preset in VisualizerPreset::ALL {
                    vis.preset = preset;
                    vis.update_and_paint_interactive(&painter, rect, 0.016, &input, &audio, NEON_PALETTE);
                }
                vis.paint_overlay_bars(&painter, rect, rect.bottom() - 8.0, 0.016, &[f32::NAN; 24], true, NEON_PALETTE[0], NEON_PALETTE);
            }
        });
        out.textures_delta.clear();
    }

    #[test]
    fn peak_hold_rises_then_falls_with_gravity() {
        let mut peaks = PeakHold::<4>::default();
        assert_eq!(peaks.follow(0, 0.8, 0.016), 0.8);
        let fallen = peaks.follow(0, 0.1, 0.05);
        assert!((0.1..0.8).contains(&fallen), "{fallen}");
        peaks.reset();
        assert_eq!(peaks.caps[0], 0.0);
    }

    #[test]
    fn bar_metrics_stay_inside_narrow_and_wide_windows() {
        for width in [80.0, 360.0, 1280.0] {
            let (pad, w, gap) = bar_metrics(width, 24, 4.0, width * 0.03);
            let used = pad * 2.0 + w * 24.0 + gap * 23.0;
            assert!(w > 0.0 && used <= width + 0.6, "width={width} pad={pad} w={w} gap={gap} used={used}");
        }
    }

    #[test]
    fn overlay_meter_decays_when_paused() {
        let mut meter = OverlayMeter::default();
        meter.update(&[0.8; 24], 0.05, true);
        assert!(meter.alive());
        for _ in 0..30 {
            meter.update(&[0.8; 24], 0.04, false);
        }
        assert!(!meter.alive());
    }

    #[test]
    fn envelopes_ignore_nan() {
        let mut env = AudioEnvelopes::default();
        env.update(&AudioFeatures { bass: f32::NAN, mid: f32::INFINITY, treble: f32::NAN, energy: f32::NAN, bands: [0.0; 32] }, 0.016);
        assert!(env.kick_punch.is_finite() && env.snare_flash.is_finite() && env.smooth_energy.is_finite());
    }
}
