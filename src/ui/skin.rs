//! 1:1 Upstream-Imported UI Skins & Modular UI Customization Engine:
//! - Imported assets from `mfayaadh/spicetify-persona`: Inaba sunset, Rainy Night,
//!   and Midnight Channel wallpapers, diagonal yellow CRT TV cabinet framing with
//!   SMPTE color bars, speaker grille, rotary dials, chin navigation buttons, clickable
//!   calendar pill, highlighted section plaques, P4 dialogue player box + artist
//!   nameplate, and tilted Arcana tarot card.
//! - Imported assets from `adainstarks/PioneerVFD`: `Neuropol` & `Musieer` typefaces,
//!   genuine OEL firmware gauge/dolphin/racing/cruising/wave phosphor sprites,
//!   brushed metallic/dark chrome DEH-P7600MP car stereo faceplate, dual machined rotary
//!   knobs, tactile hardware buttons, recessed black glass VFD telemetry, ATT/DIM/OEL
//!   controls, and 15 phosphor tints + Adaptive album color.
//! - Universal UI modding controls for any preset: skin override, font override, custom
//!   wallpaper image loader, panel opacity, corner/border scaling, shelf plaques, and CRT FX.

use std::f32::consts::PI;
use std::path::Path;

use egui::{
    Align2, Color32, ColorImage, CornerRadius, Painter, Rect, Sense, Stroke,
    TextureHandle, TextureOptions, Ui, pos2, vec2,
};

use super::visualizer_3ds::AudioFeatures;
use crate::theme::{self, icon};

// ------------------------------------------------------------------ Upstream Embedded Assets

const WP_INABA: &[u8] = include_bytes!("../../assets/skins/p4-bg-inaba.jpg");
const WP_RAIN: &[u8] = include_bytes!("../../assets/skins/p4-bg-rain.jpg");
const WP_MIDNIGHT: &[u8] = include_bytes!("../../assets/skins/p4-bg-midnight.jpg");

const PVFD_LOGO_PNG: &[u8] = include_bytes!("../../assets/skins/pvfd_logo_8px_oel_384.png");
const PVFD_OEL_DOLPHINS: &[u8] = include_bytes!("../../assets/skins/pvfd_oel_dolphins.png");
const PVFD_OEL_GAUGES: &[u8] = include_bytes!("../../assets/skins/pvfd_oel_gauges.png");
const PVFD_OEL_RACING: &[u8] = include_bytes!("../../assets/skins/pvfd_oel_racing.png");
const PVFD_OEL_CRUISING: &[u8] = include_bytes!("../../assets/skins/pvfd_oel_cruising.png");
const PVFD_OEL_WAVE: &[u8] = include_bytes!("../../assets/skins/pvfd_oel_wave.png");

const SMPTE_BARS: [Color32; 7] = [
    Color32::from_rgb(192, 192, 192),
    Color32::from_rgb(192, 192, 0),
    Color32::from_rgb(0, 192, 192),
    Color32::from_rgb(0, 192, 0),
    Color32::from_rgb(192, 0, 192),
    Color32::from_rgb(192, 0, 0),
    Color32::from_rgb(0, 0, 192),
];

// ------------------------------------------------------------------ Skin & Modding Types

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ActiveSkin {
    #[default]
    None,
    Persona4,
    PioneerVfd,
}

impl ActiveSkin {
    pub const ALL: [Self; 3] = [Self::None, Self::Persona4, Self::PioneerVfd];

    pub fn from_theme_id(id: &str) -> Self {
        match id {
            "persona-4-golden" => Self::Persona4,
            "pioneervfd" => Self::PioneerVfd,
            _ => Self::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Standard M-Radr",
            Self::Persona4 => "Persona 4 Golden",
            Self::PioneerVfd => "Pioneer DEH-P7600MP",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum UiFontMod {
    #[default]
    ThemeDefault,
    Inter,
    Figtree,
    InstrumentSans,
    Neuropol,
    Musieer,
}

impl UiFontMod {
    pub const ALL: [Self; 6] = [
        Self::ThemeDefault,
        Self::Inter,
        Self::Figtree,
        Self::InstrumentSans,
        Self::Neuropol,
        Self::Musieer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ThemeDefault => "Theme Default",
            Self::Inter => "Inter",
            Self::Figtree => "Figtree",
            Self::InstrumentSans => "Instrument Sans",
            Self::Neuropol => "Neuropol (VFD)",
            Self::Musieer => "Musieer (Classic)",
        }
    }

    pub fn font_name(self) -> &'static str {
        match self {
            Self::ThemeDefault => "",
            Self::Inter => "Inter",
            Self::Figtree => "Figtree",
            Self::InstrumentSans => "Instrument Sans",
            Self::Neuropol => "Neuropol",
            Self::Musieer => "Musieer",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum P4Wallpaper {
    #[default]
    InabaAfterSchool,
    RainyNight,
    MidnightChannel,
}

impl P4Wallpaper {
    pub const ALL: [Self; 3] = [Self::InabaAfterSchool, Self::RainyNight, Self::MidnightChannel];

    pub fn label(self) -> &'static str {
        match self {
            Self::InabaAfterSchool => "Inaba After School",
            Self::RainyNight => "Rainy Night",
            Self::MidnightChannel => "Midnight Channel",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::InabaAfterSchool => Self::RainyNight,
            Self::RainyNight => Self::MidnightChannel,
            Self::MidnightChannel => Self::InabaAfterSchool,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum VfdTint {
    #[default]
    Cyan,
    Teal,
    Lime,
    Amber,
    Orange,
    Red,
    Pink,
    Magenta,
    Violet,
    Blue,
    Green,
    Yellow,
    Indigo,
    MonoWhite,
    Adaptive,
}

impl VfdTint {
    pub const ALL: [Self; 15] = [
        Self::Cyan,
        Self::Teal,
        Self::Lime,
        Self::Amber,
        Self::Orange,
        Self::Red,
        Self::Pink,
        Self::Magenta,
        Self::Violet,
        Self::Blue,
        Self::Green,
        Self::Yellow,
        Self::Indigo,
        Self::MonoWhite,
        Self::Adaptive,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cyan => "Cyan",
            Self::Teal => "Teal",
            Self::Lime => "Lime",
            Self::Amber => "Amber",
            Self::Orange => "Orange",
            Self::Red => "Red",
            Self::Pink => "Pink",
            Self::Magenta => "Magenta",
            Self::Violet => "Violet",
            Self::Blue => "Blue",
            Self::Green => "Green",
            Self::Yellow => "Yellow",
            Self::Indigo => "Indigo",
            Self::MonoWhite => "White",
            Self::Adaptive => "Adaptive",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Self::Cyan => "CYAN",
            Self::Teal => "TEAL",
            Self::Lime => "LIME",
            Self::Amber => "AMBR",
            Self::Orange => "ORNG",
            Self::Red => "RED",
            Self::Pink => "PINK",
            Self::Magenta => "MGNT",
            Self::Violet => "VLIT",
            Self::Blue => "BLUE",
            Self::Green => "GREN",
            Self::Yellow => "YELW",
            Self::Indigo => "INDG",
            Self::MonoWhite => "WHT",
            Self::Adaptive => "ADPT",
        }
    }

    pub fn cycle(self) -> Self {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn color(self, album_accent: Color32) -> Color32 {
        match self {
            Self::Cyan => Color32::from_rgb(5, 199, 220),
            Self::Teal => Color32::from_rgb(137, 243, 210),
            Self::Lime => Color32::from_rgb(197, 243, 137),
            Self::Amber => Color32::from_rgb(255, 223, 154),
            Self::Orange => Color32::from_rgb(255, 192, 137),
            Self::Red => Color32::from_rgb(255, 138, 137),
            Self::Pink => Color32::from_rgb(255, 137, 197),
            Self::Magenta => Color32::from_rgb(243, 137, 255),
            Self::Violet => Color32::from_rgb(143, 92, 255),
            Self::Blue => Color32::from_rgb(79, 143, 255),
            Self::Green => Color32::from_rgb(106, 224, 138),
            Self::Yellow => Color32::from_rgb(255, 234, 102),
            Self::Indigo => Color32::from_rgb(101, 114, 255),
            Self::MonoWhite => Color32::from_rgb(235, 245, 255),
            Self::Adaptive => album_accent,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum VfdChrome {
    #[default]
    Metallic,
    Dark,
}

impl VfdChrome {
    pub const ALL: [Self; 2] = [Self::Metallic, Self::Dark];
    pub fn label(self) -> &'static str {
        match self {
            Self::Metallic => "Metallic Chrome",
            Self::Dark => "Dark Gunmetal",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum VfdOelMode {
    #[default]
    #[serde(alias = "Field")]
    Dolphins,
    Gauges,
    Racing,
    Cruising,
    Spectrum,
    #[serde(alias = "Liquid")]
    Wave,
    Off,
}

impl VfdOelMode {
    pub const ALL: [Self; 7] = [
        Self::Dolphins,
        Self::Gauges,
        Self::Racing,
        Self::Cruising,
        Self::Spectrum,
        Self::Wave,
        Self::Off,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dolphins => "DOLPHIN",
            Self::Gauges => "GAUGES",
            Self::Racing => "RACING",
            Self::Cruising => "CRUISE",
            Self::Spectrum => "SPECTRUM",
            Self::Wave => "WAVE",
            Self::Off => "OFF",
        }
    }

    pub fn cycle(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum VfdGlow {
    #[default]
    Soft,
    Hard,
    Off,
}

impl VfdGlow {
    pub const ALL: [Self; 3] = [Self::Soft, Self::Hard, Self::Off];
    pub fn label(self) -> &'static str {
        match self {
            Self::Soft => "Soft",
            Self::Hard => "Hard",
            Self::Off => "Off",
        }
    }
}

/// Persisted UI modding settings across any theme & dedicated 1:1 skins.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ThemeCustom {
    pub skin_override: Option<ActiveSkin>,
    pub ui_font: UiFontMod,
    pub custom_wallpaper: Option<String>,
    pub wallpaper_dim: f32,
    pub panel_alpha: f32,
    pub shelf_plaques: Option<bool>,
    pub radius_scale: f32,
    pub border_scale: f32,
    pub surface_alpha: f32,
    pub scanlines: bool,
    pub scanline_alpha: f32,
    pub crt_vignette: bool,

    // Persona 4 Golden controls
    pub p4_tv_frame: bool,
    pub p4_tv_nav: bool,
    pub p4_scanlines: bool,
    pub p4_calendar: bool,
    pub p4_day_banner: bool,
    pub p4_dialog_bar: bool,
    pub p4_arcana_frame: bool,
    pub p4_album_colors: bool,
    pub p4_wallpaper: P4Wallpaper,

    // PioneerVFD DEH-P7600MP controls
    pub vfd_tint: VfdTint,
    pub vfd_chrome: VfdChrome,
    pub vfd_oel: VfdOelMode,
    pub vfd_classic_logo: bool,
    pub vfd_grid: bool,
    pub vfd_dim: f32,
    pub vfd_glow: VfdGlow,
    #[serde(skip)]
    pub vfd_att_muted: bool,
    #[serde(skip)]
    pub vfd_pre_att_vol: f32,

    // Runtime animation tracking
    #[serde(skip)]
    pub last_track_id: String,
    #[serde(skip)]
    pub track_banner_until: f64,
    #[serde(skip)]
    pub banner_title: String,
}

impl Default for ThemeCustom {
    fn default() -> Self {
        Self {
            skin_override: None,
            ui_font: UiFontMod::ThemeDefault,
            custom_wallpaper: None,
            wallpaper_dim: 0.48,
            panel_alpha: 0.84,
            shelf_plaques: None,
            radius_scale: 1.0,
            border_scale: 1.0,
            surface_alpha: 1.0,
            scanlines: false,
            scanline_alpha: 0.12,
            crt_vignette: false,

            p4_tv_frame: true,
            p4_tv_nav: true,
            p4_scanlines: true,
            p4_calendar: true,
            p4_day_banner: true,
            p4_dialog_bar: true,
            p4_arcana_frame: true,
            p4_album_colors: false,
            p4_wallpaper: P4Wallpaper::InabaAfterSchool,

            vfd_tint: VfdTint::Cyan,
            vfd_chrome: VfdChrome::Metallic,
            vfd_oel: VfdOelMode::Dolphins,
            vfd_classic_logo: false,
            vfd_grid: true,
            vfd_dim: 1.0,
            vfd_glow: VfdGlow::Soft,
            vfd_att_muted: false,
            vfd_pre_att_vol: 1.0,

            last_track_id: String::new(),
            track_banner_until: 0.0,
            banner_title: String::new(),
        }
    }
}

impl ThemeCustom {
    pub fn load(json: Option<String>) -> Self {
        let mut s: Self = json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        s.wallpaper_dim = s.wallpaper_dim.clamp(0.0, 0.90);
        s.panel_alpha = s.panel_alpha.clamp(0.35, 1.0);
        s.radius_scale = s.radius_scale.clamp(0.25, 2.0);
        s.border_scale = s.border_scale.clamp(0.0, 2.0);
        s.surface_alpha = s.surface_alpha.clamp(0.45, 1.0);
        s.scanline_alpha = s.scanline_alpha.clamp(0.0, 0.35);
        s.vfd_dim = s.vfd_dim.clamp(0.35, 1.0);
        s
    }

    pub fn saved(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn effective_skin(&self, theme_id: &str) -> ActiveSkin {
        self.skin_override.unwrap_or_else(|| ActiveSkin::from_theme_id(theme_id))
    }

    pub fn plaques_on(&self, theme_id: &str) -> bool {
        self.shelf_plaques.unwrap_or_else(|| self.effective_skin(theme_id) == ActiveSkin::Persona4)
    }

    pub fn effective_accent(&self, skin: ActiveSkin, base_accent: Color32, cover_accent: Color32) -> Color32 {
        match skin {
            ActiveSkin::Persona4 => {
                if self.p4_album_colors {
                    cover_accent
                } else {
                    Color32::from_rgb(255, 225, 0)
                }
            }
            ActiveSkin::PioneerVfd => {
                let c = self.vfd_tint.color(cover_accent);
                let dim = self.vfd_dim.clamp(0.35, 1.0);
                Color32::from_rgb((c.r() as f32 * dim) as u8, (c.g() as f32 * dim) as u8, (c.b() as f32 * dim) as u8)
            }
            ActiveSkin::None => base_accent,
        }
    }

    pub fn note_track_change(&mut self, track_id: &str, title: &str, now: f64) {
        if !self.last_track_id.is_empty() && self.last_track_id != track_id {
            self.track_banner_until = now + 2.6;
            self.banner_title = title.to_owned();
        }
        self.last_track_id = track_id.to_owned();
    }
}

// ------------------------------------------------------------------ Lazy Asset Textures

fn decode_wallpaper_tex(ctx: &egui::Context, id_str: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let key = egui::Id::unique("skin-wp").with(id_str);
    if let Some(h) = ctx.data(|d| d.get_temp::<Option<TextureHandle>>(key)) {
        return h;
    }
    let handle = image::load_from_memory(bytes).ok().map(|img| {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let ci = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        ctx.load_texture(format!("skin-wp-{id_str}"), ci, TextureOptions::LINEAR)
    });
    ctx.data_mut(|d| d.insert_temp(key, handle.clone()));
    handle
}

fn custom_wallpaper_tex(ctx: &egui::Context, path: &str) -> Option<TextureHandle> {
    let key = egui::Id::unique("skin-custom-wp").with(path);
    if let Some(h) = ctx.data(|d| d.get_temp::<Option<TextureHandle>>(key)) {
        return h;
    }
    let handle = std::fs::read(Path::new(path)).ok().and_then(|bytes| {
        let img = image::load_from_memory(&bytes).ok()?;
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let ci = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        Some(ctx.load_texture(format!("skin-custom-wp-{path}"), ci, TextureOptions::LINEAR))
    });
    ctx.data_mut(|d| d.insert_temp(key, handle.clone()));
    handle
}

fn phosphor_sprite_tex(ctx: &egui::Context, name: &str, bytes: &[u8], nearest: bool) -> Option<TextureHandle> {
    let key = egui::Id::unique("skin-pvfd-tex").with(name);
    if let Some(h) = ctx.data(|d| d.get_temp::<Option<TextureHandle>>(key)) {
        return h;
    }
    let handle = image::load_from_memory(bytes).ok().map(|img| {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let mut pixels = Vec::with_capacity(size[0] * size[1]);
        for px in rgba.pixels() {
            // Treat pixel luminance as pure phosphor intensity alpha over transparent black glass.
            let luma = ((px[0] as u16 * 77 + px[1] as u16 * 150 + px[2] as u16 * 29) >> 8) as u8;
            let a = luma.min(px[3]);
            pixels.push(Color32::from_rgba_unmultiplied(255, 255, 255, a));
        }
        let ci = ColorImage::new(size, pixels);
        let opts = if nearest { TextureOptions::NEAREST } else { TextureOptions::LINEAR };
        ctx.load_texture(format!("pvfd-spr-{name}"), ci, opts)
    });
    ctx.data_mut(|d| d.insert_temp(key, handle.clone()));
    handle
}

fn logo_tex(ctx: &egui::Context) -> Option<TextureHandle> {
    let key = egui::Id::unique("skin-pvfd-logo");
    if let Some(h) = ctx.data(|d| d.get_temp::<Option<TextureHandle>>(key)) {
        return h;
    }
    let handle = image::load_from_memory(PVFD_LOGO_PNG).ok().map(|img| {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let ci = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        ctx.load_texture("pvfd-logo-384", ci, TextureOptions::LINEAR)
    });
    ctx.data_mut(|d| d.insert_temp(key, handle.clone()));
    handle
}

/// Paint `tex` filling `rect` evenly (CSS `object-fit: cover`) with tint color.
fn paint_cover_image(painter: &Painter, rect: Rect, tex: &TextureHandle, tint: Color32) {
    let [tw, th] = tex.size();
    if tw == 0 || th == 0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let img_ar = tw as f32 / th as f32;
    let rect_ar = rect.width() / rect.height();
    let uv = if rect_ar > img_ar {
        let h = img_ar / rect_ar;
        let pad = (1.0 - h) * 0.5;
        Rect::from_min_max(pos2(0.0, pad), pos2(1.0, 1.0 - pad))
    } else {
        let w = rect_ar / img_ar;
        let pad = (1.0 - w) * 0.5;
        Rect::from_min_max(pos2(pad, 0.0), pos2(1.0 - pad, 1.0))
    };
    painter.image(tex.id(), rect, uv, tint);
}

// ------------------------------------------------------------------ Persona 4 Calendar & Arcana

#[derive(Clone, Debug)]
pub struct P4CalendarInfo {
    pub month: u32,
    pub day: u32,
    pub weekday: &'static str,
    pub is_saturday: bool,
    pub is_sunday: bool,
    pub period: &'static str,
    pub weather_glyph: &'static str,
    pub is_rain: bool,
    pub is_midnight: bool,
}

/// Howard Hinnant civil-from-days on local Unix seconds.
pub fn p4_calendar_now() -> P4CalendarInfo {
    let ms = crate::unix_ms();
    let offset_min = crate::ytmapi::utc_offset_minutes() as i64;
    let local_secs = (ms / 1000) as i64 + offset_min * 60;
    let days = local_secs.div_euclid(86_400);
    let secs_of_day = local_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3600;

    let wd_idx = ((days + 4).rem_euclid(7)) as usize;
    const DAYS: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let _year = y + if m <= 2 { 1 } else { 0 };

    let period = match hour {
        0 => "Midnight",
        1..=5 => "Late Night",
        6..=8 => "Early Morning",
        9..=11 => "Morning",
        12..=14 => "Lunchtime",
        15..=17 => "After School",
        18..=20 => "Evening",
        _ => "Night",
    };

    let seed = (days.wrapping_mul(2654435761) ^ (days >> 3)).rem_euclid(7);
    let (weather_glyph, is_rain) = match seed {
        0..=2 => ("☀", false),
        3 | 4 => ("☁", false),
        _ => ("☂", true),
    };

    P4CalendarInfo {
        month: m as u32,
        day: d as u32,
        weekday: DAYS[wd_idx],
        is_saturday: wd_idx == 6,
        is_sunday: wd_idx == 0,
        period,
        weather_glyph,
        is_rain,
        is_midnight: hour == 0,
    }
}

const ARCANA: [(&str, &str); 24] = [
    ("0", "THE FOOL"),
    ("I", "MAGICIAN"),
    ("II", "PRIESTESS"),
    ("III", "EMPRESS"),
    ("IV", "EMPEROR"),
    ("V", "HIEROPHANT"),
    ("VI", "LOVERS"),
    ("VII", "CHARIOT"),
    ("VIII", "JUSTICE"),
    ("IX", "HERMIT"),
    ("X", "FORTUNE"),
    ("XI", "STRENGTH"),
    ("XII", "HANGED MAN"),
    ("XIII", "DEATH"),
    ("XIV", "TEMPERANCE"),
    ("XV", "DEVIL"),
    ("XVI", "TOWER"),
    ("XVII", "STAR"),
    ("XVIII", "MOON"),
    ("XIX", "SUN"),
    ("XX", "JUDGEMENT"),
    ("XXI", "WORLD"),
    ("XX", "AEON"),
    ("0", "JESTER"),
];

pub fn arcana_for_track(id: &str) -> (&'static str, &'static str) {
    let mut h: u32 = 2166136261;
    for b in id.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619);
    }
    ARCANA[(h as usize) % ARCANA.len()]
}

// ------------------------------------------------------------------ Shared Stripes & Helpers

fn diagonal_stripe_tex(painter: &Painter) -> TextureHandle {
    let ctx = painter.ctx();
    let key = egui::Id::unique("skin-diag-tile-32");
    if let Some(h) = ctx.data(|d| d.get_temp::<TextureHandle>(key)) {
        return h;
    }
    const N: usize = 32;
    let mut pixels = Vec::with_capacity(N * N);
    for y in 0..N {
        for x in 0..N {
            // Seamless 45-degree stripe with 1px soft edge
            let d = ((x + N - y) % N) as f32;
            let dist = (d - N as f32 * 0.5).abs().min(N as f32 - (d - N as f32 * 0.5).abs());
            let stripe_half = N as f32 * 0.17;
            let cov = (stripe_half + 0.8 - dist).clamp(0.0, 1.0);
            let a = (cov * 255.0).round() as u8;
            pixels.push(Color32::from_rgba_unmultiplied(255, 255, 255, a));
        }
    }
    let ci = ColorImage::new([N, N], pixels);
    let opts = TextureOptions {
        wrap_mode: egui::TextureWrapMode::Repeat,
        ..TextureOptions::LINEAR
    };
    let h = ctx.load_texture("skin-diag-tile-32", ci, opts);
    ctx.data_mut(|d| d.insert_temp(key, h.clone()));
    h
}

fn paint_diagonal_stripes(painter: &Painter, rect: Rect, clip_radius: CornerRadius, color: Color32, step: f32, _width: f32) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 || color.a() == 0 {
        return;
    }
    let tex = diagonal_stripe_tex(painter);
    let tile_px = (step * std::f32::consts::SQRT_2).max(8.0);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(rect.width() / tile_px, rect.height() / tile_px));
    painter.add(egui::epaint::RectShape::filled(rect, clip_radius, color).with_texture(tex.id(), uv));
}

fn paint_smpte_strip(painter: &Painter, rect: Rect, alpha: u8) {
    let w = rect.width() / 7.0;
    for (i, c) in SMPTE_BARS.iter().enumerate() {
        let seg = Rect::from_min_max(pos2(rect.left() + i as f32 * w, rect.top()), pos2(rect.left() + (i + 1) as f32 * w + 0.5, rect.bottom()));
        painter.rect_filled(seg, 0.0, Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha));
    }
}

// ------------------------------------------------------------------ Window Wallpaper & Atmosphere

/// Draws the genuine P4G wallpaper (`p4-bg-*.jpg`) or user custom image across the
/// full window behind translucent chrome, plus Midnight Channel static / polka-dot texture.
pub fn paint_skin_atmosphere(painter: &Painter, rect: Rect, skin: ActiveSkin, custom: &ThemeCustom, accent: Color32, now: f64) {
    let ctx = painter.ctx().clone();
    let custom_tex = custom.custom_wallpaper.as_deref().and_then(|p| custom_wallpaper_tex(&ctx, p));
    if let Some(tex) = custom_tex {
        paint_cover_image(painter, rect, &tex, Color32::WHITE);
        let a = (custom.wallpaper_dim.clamp(0.0, 0.90) * 255.0) as u8;
        painter.rect_filled(rect, 0.0, Color32::from_black_alpha(a));
    } else if skin == ActiveSkin::Persona4 {
        let (id, bytes, default_dim) = match custom.p4_wallpaper {
            P4Wallpaper::InabaAfterSchool => ("inaba", WP_INABA, 0.52_f32),
            P4Wallpaper::RainyNight => ("rain", WP_RAIN, 0.18_f32),
            P4Wallpaper::MidnightChannel => ("midnight", WP_MIDNIGHT, 0.40_f32),
        };
        if let Some(tex) = decode_wallpaper_tex(&ctx, id, bytes) {
            paint_cover_image(painter, rect, &tex, Color32::WHITE);
        }
        let dim = default_dim.max(custom.wallpaper_dim * 0.85);
        painter.rect_filled(rect, 0.0, Color32::from_black_alpha((dim.clamp(0.0, 0.9) * 255.0) as u8));
    }

    match skin {
        ActiveSkin::Persona4 => {
            let cal = p4_calendar_now();
            if custom.p4_wallpaper == P4Wallpaper::RainyNight {
                let t = now as f32;
                for i in 0..24 {
                    let fx = ((i as f32 * 0.6180339) % 1.0) * rect.width() + rect.left();
                    let fy = ((t * (0.38 + (i % 4) as f32 * 0.12) + i as f32 * 0.19) % 1.0) * rect.height() + rect.top();
                    painter.line_segment(
                        [pos2(fx, fy), pos2(fx - 3.0, fy + 22.0)],
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 225, 0, 26)),
                    );
                }
            } else if custom.p4_wallpaper == P4Wallpaper::MidnightChannel || (cal.is_rain && cal.is_midnight) {
                let band_y = rect.top() + (((now as f32 * 0.22) % 1.0) * rect.height());
                painter.rect_filled(
                    Rect::from_min_max(pos2(rect.left(), band_y), pos2(rect.right(), band_y + 28.0)),
                    0.0,
                    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), 0, 20),
                );
            }
        }
        ActiveSkin::PioneerVfd => {
            // Subtle dark phosphor floor sheen at the top edge
            if custom.vfd_grid {
                let glow = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 14);
                painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 34.0)), 0.0, glow);
            }
        }
        ActiveSkin::None => {}
    }
}

/// Draw CRT scanlines and/or vignette across `rect` when enabled by the theme or user customizer.
pub fn paint_crt_overlay(painter: &Painter, rect: Rect, skin: ActiveSkin, custom: &ThemeCustom) {
    let want_scan = custom.scanlines || (skin == ActiveSkin::PioneerVfd && custom.vfd_grid);
    if want_scan && rect.height() > 20.0 {
        let a = if custom.scanlines { custom.scanline_alpha } else { 0.055 };
        let line_col = Color32::from_black_alpha((a * 255.0).clamp(0.0, 95.0) as u8);
        let step = if skin == ActiveSkin::PioneerVfd { 3.0 } else { 4.0 };
        let mut y = rect.top().round();
        while y < rect.bottom() {
            painter.hline(rect.x_range(), y, Stroke::new(1.0, line_col));
            y += step;
        }
    }
    if custom.crt_vignette {
        let w = (rect.width() * 0.045).clamp(16.0, 44.0);
        let h = (rect.height() * 0.045).clamp(16.0, 44.0);
        let edge_a = 45;
        painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.left() + w, rect.bottom())), 0.0, Color32::from_black_alpha(edge_a));
        painter.rect_filled(Rect::from_min_max(pos2(rect.right() - w, rect.top()), rect.max), 0.0, Color32::from_black_alpha(edge_a));
        painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + h)), 0.0, Color32::from_black_alpha(edge_a));
        painter.rect_filled(Rect::from_min_max(pos2(rect.left(), rect.bottom() - h), rect.max), 0.0, Color32::from_black_alpha(edge_a));
    }
}

// ------------------------------------------------------------------ Persona 4 Golden 1:1 Skin

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum P4NavAction {
    Back,
    Forward,
    Home,
}

pub struct P4TvCabinet<'a> {
    pub outer: Rect,
    pub screen: Rect,
    pub channel: &'a str,
    pub playing: bool,
    pub can_back: bool,
    pub can_fwd: bool,
    pub now: f64,
    pub accent: Color32,
}

/// Draw the 1:1 Spicetify Persona 4 Golden CRT Television housing framing the main viewport
/// (`tv.outer` is the CentralPanel cabinet; `tv.screen` is the inner CRT glass viewport).
/// Draws diagonal yellow housing bezel around `tv.screen`, top `CH XX · ON AIR`, inner
/// dark plastic CRT bevel, scanlines inside the glass only, SMPTE bottom strip, and interactive chin!
pub fn paint_p4_tv_cabinet(ui: &mut Ui, tv: P4TvCabinet<'_>, custom: &ThemeCustom) -> Option<P4NavAction> {
    let P4TvCabinet {
        outer: tv_outer,
        screen: tv_screen,
        channel: channel_label,
        playing,
        can_back,
        can_fwd,
        now,
        accent,
    } = tv;
    if tv_outer.width() < 260.0 || tv_outer.height() < 200.0 {
        return None;
    }
    let mut nav = None;
    let p = ui.painter().clone();
    let outer = tv_outer.shrink(2.0);
    let ink = Color32::from_rgb(11, 10, 6);

    // 1. Yellow striped plastic TV housing frame (rounded cleanly at outer corners only)
    let r_out: u8 = 18;
    let cr_outer = CornerRadius::same(r_out);
    let frame_strips = [
        (
            Rect::from_min_max(outer.min, pos2(outer.right(), tv_screen.top())),
            CornerRadius { nw: r_out, ne: r_out, sw: 0, se: 0 },
        ),
        (
            Rect::from_min_max(pos2(outer.left(), tv_screen.bottom()), outer.max),
            CornerRadius { nw: 0, ne: 0, sw: r_out, se: r_out },
        ),
        (
            Rect::from_min_max(pos2(outer.left(), tv_screen.top()), pos2(tv_screen.left(), tv_screen.bottom())),
            CornerRadius::ZERO,
        ),
        (
            Rect::from_min_max(pos2(tv_screen.right(), tv_screen.top()), pos2(outer.right(), tv_screen.bottom())),
            CornerRadius::ZERO,
        ),
    ];
    for (strip, cr) in frame_strips {
        if strip.width() > 0.5 && strip.height() > 0.5 {
            p.rect_filled(strip, cr, accent);
            paint_diagonal_stripes(&p, strip, cr, Color32::from_rgba_unmultiplied(255, 255, 255, 34), 16.0, 4.0);
        }
    }
    // Outer drop shadow & ink outline + inner CRT dark bezel
    p.rect_stroke(outer, cr_outer, Stroke::new(2.5, ink), egui::StrokeKind::Inside);
    p.rect_stroke(tv_screen.expand(3.5), CornerRadius::same(16), Stroke::new(5.5, Color32::from_rgb(38, 33, 18)), egui::StrokeKind::Outside);
    p.rect_stroke(tv_screen.expand(1.0), CornerRadius::same(14), Stroke::new(2.5, ink), egui::StrokeKind::Outside);

    // 2. CRT screen glass effects (kept strictly inside `tv_screen` like upstream CSS!)
    let glass = p.with_clip_rect(tv_screen);
    if custom.p4_scanlines {
        let mut y = tv_screen.top().round();
        let scan_col = Color32::from_black_alpha(32);
        while y < tv_screen.bottom() {
            glass.hline(tv_screen.x_range(), y, Stroke::new(1.0, scan_col));
            y += 3.0;
        }
    }
    // Curved CRT top highlight reflection & inner corner shadow
    glass.rect_filled(
        Rect::from_min_max(tv_screen.min, pos2(tv_screen.right(), tv_screen.top() + 14.0)),
        0.0,
        Color32::from_white_alpha(8),
    );
    glass.rect_stroke(tv_screen, CornerRadius::same(14), Stroke::new(6.0, Color32::from_black_alpha(72)), egui::StrokeKind::Inside);

    // 3. SMPTE 7-color bars along bottom inner lip of CRT screen
    let smpte_rect = Rect::from_min_max(pos2(tv_screen.left() + 8.0, tv_screen.bottom() - 6.0), pos2(tv_screen.right() - 8.0, tv_screen.bottom() - 1.0));
    paint_smpte_strip(&p, smpte_rect, 225);

    // 4. Top Bezel: CH XX · PAGE (left) + ON AIR pill (right inside top bezel)
    let top_y = (outer.top() + tv_screen.top()) * 0.5;
    p.text(pos2(tv_screen.left() + 6.0, top_y), Align2::LEFT_CENTER, channel_label, theme::bold(11.0), ink);
    if playing {
        let pulse = 0.55 + 0.45 * (now as f32 * 3.5).sin().abs();
        let badge = Rect::from_min_size(pos2(tv_screen.right() - 70.0, top_y - 8.5), vec2(66.0, 17.0));
        p.rect_filled(badge, CornerRadius::same(4), ink);
        let red = Color32::from_rgba_unmultiplied(255, 59, 59, (pulse * 255.0) as u8);
        p.circle_filled(pos2(badge.left() + 10.0, badge.center().y), 3.0, red);
        p.text(pos2(badge.left() + 18.0, badge.center().y), Align2::LEFT_CENTER, "ON AIR", theme::bold(9.5), red);
    }

    // 5. Bottom TV Chin: rotary dials, LED, clickable < > Home nav, 26-slit grille, P4G logo
    let chin_y = (tv_screen.bottom() + outer.bottom()) * 0.5 + 1.0;
    let lx = tv_screen.left() + 14.0;
    for (idx, angle) in [-0.6_f32, 1.05_f32].into_iter().enumerate() {
        let c = pos2(lx + idx as f32 * 28.0, chin_y);
        p.circle_filled(c, 10.0, Color32::from_rgb(32, 28, 18));
        p.circle_stroke(c, 10.0, Stroke::new(1.8, ink));
        p.line_segment([c, pos2(c.x + angle.sin() * 7.0, c.y - angle.cos() * 7.0)], Stroke::new(2.2, accent));
    }
    let led_pos = pos2(lx + 52.0, chin_y);
    let led_col = if playing { Color32::from_rgb(61, 255, 110) } else { Color32::from_rgb(90, 16, 16) };
    p.circle_filled(led_pos, 3.8, led_col);
    p.circle_stroke(led_pos, 3.8, Stroke::new(1.5, ink));

    if custom.p4_tv_nav {
        let mut bx = led_pos.x + 16.0;
        let buttons = [
            ("<", P4NavAction::Back, can_back, "Back"),
            (">", P4NavAction::Forward, can_fwd, "Forward"),
            ("⌂", P4NavAction::Home, true, "Home"),
        ];
        for (glyph, act, enabled, tip) in buttons {
            let r = Rect::from_center_size(pos2(bx + 15.0, chin_y), vec2(30.0, 22.0));
            let resp = ui.interact(r, ui.scope_id().with(("p4-chin-nav", glyph)), Sense::click())
                .on_hover_text(tip);
            let hovered = enabled && resp.hovered();
            let bg = if !enabled {
                Color32::from_rgba_unmultiplied(11, 10, 6, 90)
            } else if hovered {
                Color32::WHITE
            } else {
                ink
            };
            let fg = if !enabled {
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 100)
            } else if hovered {
                ink
            } else {
                accent
            };
            p.rect_filled(r.translate(vec2(0.0, 2.0)), CornerRadius::same(6), Color32::from_black_alpha(90));
            p.rect_filled(r, CornerRadius::same(6), bg);
            p.text(r.center(), Align2::CENTER_CENTER, glyph, theme::bold(13.0), fg);
            if enabled && resp.clicked() {
                nav = Some(act);
            }
            bx += 36.0;
        }
    }

    // Center-right speaker grille slits + P4G crest
    p.text(pos2(tv_screen.right() - 8.0, chin_y), Align2::RIGHT_CENTER, "P4G", theme::bold(19.0), ink);
    let grille_right = tv_screen.right() - 62.0;
    let grille_left = (grille_right - 170.0).max(led_pos.x + 145.0);
    let mut gx = grille_left;
    while gx < grille_right {
        p.line_segment([pos2(gx, chin_y - 5.0), pos2(gx, chin_y + 5.0)], Stroke::new(2.2, Color32::from_black_alpha(95)));
        gx += 7.0;
    }

    nav
}

/// Interactive Persona 4 Golden top-bar calendar (`12/10  THU / After School  ☀`) in solid striped yellow.
pub fn p4_calendar_badge(ui: &mut Ui, custom: &mut ThemeCustom, accent: Color32) {
    let cal = p4_calendar_now();
    let ink = Color32::from_rgb(11, 10, 6);
    let day_col = if cal.is_sunday {
        Color32::from_rgb(196, 22, 28)
    } else if cal.is_saturday {
        Color32::from_rgb(31, 79, 209)
    } else {
        ink
    };
    let date_s = format!("{:02}/{:02}", cal.month, cal.day);
    let dg = ui.painter().layout_no_wrap(date_s, theme::bold(18.0), ink);
    let wg = ui.painter().layout_no_wrap(cal.weekday.to_owned(), theme::bold(10.0), day_col);
    let pg = ui.painter().layout_no_wrap(cal.period.to_owned(), theme::semibold(9.5), ink);
    let w = dg.size().x + wg.size().x.max(pg.size().x) + 46.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("P4G Calendar — Wallpaper: {} (click to cycle)", custom.p4_wallpaper.label()));
    let h = theme::anim_bool(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.14);
    let fill = if h > 0.01 { theme::lerp_color(accent, Color32::from_rgb(255, 240, 106), h) } else { accent };
    let p = ui.painter();
    p.rect_filled(rect.translate(vec2(3.0, 3.0)), CornerRadius::same(10), ink);
    p.rect_filled(rect, CornerRadius::same(10), fill);
    paint_diagonal_stripes(p, rect, CornerRadius::same(10), Color32::from_rgba_unmultiplied(255, 255, 255, 42), 14.0, 4.0);
    p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(2.0, ink), egui::StrokeKind::Inside);

    p.galley(pos2(rect.left() + 10.0, rect.center().y - dg.size().y / 2.0), dg, ink);
    let mx = rect.left() + 62.0;
    p.galley(pos2(mx, rect.center().y - 11.0), wg, day_col);
    p.galley(pos2(mx, rect.center().y + 1.0), pg, ink);
    p.text(pos2(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, cal.weather_glyph, theme::bold(16.0), ink);

    if resp.clicked() {
        custom.p4_wallpaper = custom.p4_wallpaper.cycle();
    }
}

/// Striped yellow "NOW PLAYING" banner sliding in when a song changes under Persona 4 Golden.
pub fn paint_p4_day_banner(painter: &Painter, screen: Rect, custom: &ThemeCustom, accent: Color32, now: f64) {
    if !custom.p4_day_banner || now >= custom.track_banner_until {
        return;
    }
    let rem = (custom.track_banner_until - now) as f32;
    let total = 2.6_f32;
    let elapsed = total - rem;
    let slide = if elapsed < 0.28 {
        elapsed / 0.28
    } else if rem < 0.35 {
        rem / 0.35
    } else {
        1.0
    }
    .clamp(0.0, 1.0);
    let ink = Color32::from_rgb(11, 10, 6);
    let banner_h = 40.0;
    let banner_w = (screen.width() * 0.42).clamp(280.0, 460.0);
    let x = egui::lerp(screen.right() + 20.0..=screen.right() - banner_w - 22.0, slide);
    let r = Rect::from_min_size(pos2(x, screen.top() + 58.0), vec2(banner_w, banner_h));
    painter.rect_filled(r.translate(vec2(4.0, 4.0)), CornerRadius::same(8), ink);
    painter.rect_filled(r, CornerRadius::same(8), accent);
    painter.rect_stroke(r, CornerRadius::same(8), Stroke::new(2.0, ink), egui::StrokeKind::Inside);
    for i in 0..4 {
        let sx = r.left() + 10.0 + i as f32 * 14.0;
        painter.line_segment([pos2(sx, r.bottom() - 4.0), pos2(sx + 10.0, r.top() + 4.0)], Stroke::new(4.0, ink));
    }
    let msg = if custom.banner_title.is_empty() {
        "NOW PLAYING".to_owned()
    } else {
        format!("NOW PLAYING · {}", custom.banner_title)
    };
    let clip = painter.with_clip_rect(r.shrink2(vec2(68.0, 2.0)));
    clip.text(pos2(r.left() + 72.0, r.center().y), Align2::LEFT_CENTER, msg, theme::bold(14.0), ink);
}

/// P4 yellow diagonal-striped highlight plaque for shelf / section titles.
pub fn paint_p4_shelf_plaque(ui: &mut Ui, galley: std::sync::Arc<egui::Galley>, accent: Color32) {
    let ink = Color32::from_rgb(11, 10, 6);
    let size = galley.size() + vec2(26.0, 8.0);
    let (r, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(r.translate(vec2(3.0, 3.0)), CornerRadius::same(7), ink);
    p.rect_filled(r, CornerRadius::same(7), accent);
    paint_diagonal_stripes(p, r, CornerRadius::same(7), Color32::from_rgba_unmultiplied(255, 255, 255, 42), 14.0, 4.0);
    p.rect_stroke(r, CornerRadius::same(7), Stroke::new(2.0, ink), egui::StrokeKind::Inside);
    p.galley(r.center() - galley.size() / 2.0, galley, ink);
}

/// P4 Golden dialogue box styling + artist nameplate + tilted Arcana tarot portrait card on the bottom-right.
pub fn paint_p4_dialog_overlay(
    ui: &mut Ui,
    bar: Rect,
    artist: &str,
    track_id: &str,
    thumbs: &[crate::model::Thumb],
    accent: Color32,
) -> bool {
    if bar.width() < 280.0 {
        return false;
    }
    let ink = Color32::from_rgb(11, 10, 6);
    let p = ui.painter();
    // Subtle dark yellow diagonal stripes across the dialogue box + hard offset black shadow
    paint_diagonal_stripes(p, bar, CornerRadius::same(18), Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 12), 16.0, 4.0);
    p.rect_stroke(bar, CornerRadius::same(18), Stroke::new(3.0, accent), egui::StrokeKind::Inside);
    // SMPTE color strip along bottom lip of the dialogue box
    let smpte = Rect::from_min_max(pos2(bar.left() + 20.0, bar.bottom() - 4.0), pos2(bar.right() - 20.0, bar.bottom() - 1.0));
    paint_smpte_strip(p, smpte, 200);

    // Top-left Artist Nameplate (#p4-nameplate) rendered above `bar.top()` without clip cutoff
    if !artist.is_empty() {
        let np_painter = ui.ctx().layer_painter(ui.layer_id());
        let g = np_painter.layout_no_wrap(artist.to_owned(), theme::bold(12.0), ink);
        let w = g.size().x.min(250.0) + 26.0;
        let tab = Rect::from_min_size(pos2(bar.left() + 20.0, bar.top() - 13.0), vec2(w, 22.0));
        np_painter.rect_filled(tab.translate(vec2(3.0, 3.0)), CornerRadius::same(8), ink);
        np_painter.rect_filled(tab, CornerRadius::same(8), accent);
        paint_diagonal_stripes(&np_painter, tab, CornerRadius::same(8), Color32::from_rgba_unmultiplied(255, 255, 255, 38), 12.0, 3.5);
        np_painter.rect_stroke(tab, CornerRadius::same(8), Stroke::new(2.0, ink), egui::StrokeKind::Inside);
        let clip = np_painter.with_clip_rect(tab.shrink2(vec2(10.0, 0.0)));
        clip.text(pos2(tab.left() + 12.0, tab.center().y), Align2::LEFT_CENTER, artist, theme::bold(12.0), ink);
    }

    // Floating Arcana Tarot Portrait Card on the bottom-right corner
    if !track_id.is_empty() && bar.width() > 680.0 {
        let (numeral, name) = arcana_for_track(track_id);
        let card_size = vec2(74.0, 112.0);
        let card_rect = Rect::from_min_size(pos2(bar.right() - card_size.x - 16.0, bar.bottom() - card_size.y - 6.0), card_size);
        let card_layer_id = egui::LayerId::new(egui::Order::Middle, egui::Id::unique("p4-arcana-port"));
        let resp = ui.interact(card_rect, ui.scope_id().with("p4-arcana-btn"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!("{numeral} · {name} — Open Now Playing"));
        let lift = if resp.hovered() { -12.0 } else { 0.0 };
        let r = card_rect.translate(vec2(0.0, lift));
        let card_ui = ui.new_child(egui::UiBuilder::new().layer_id(card_layer_id).max_rect(r));
        let card_layer = card_ui.painter().clone();

        card_layer.rect_filled(r.translate(vec2(4.0, 4.0)), CornerRadius::same(8), ink);
        card_layer.rect_filled(r, CornerRadius::same(8), Color32::from_rgb(16, 14, 7));
        card_layer.rect_stroke(r, CornerRadius::same(8), Stroke::new(2.5, accent), egui::StrokeKind::Inside);
        card_layer.text(pos2(r.center().x, r.top() + 11.0), Align2::CENTER_CENTER, numeral, theme::bold(11.0), accent);

        let art_rect = Rect::from_min_max(pos2(r.left() + 7.0, r.top() + 20.0), pos2(r.right() - 7.0, r.bottom() - 22.0));
        if !thumbs.is_empty() {
            super::widgets::paint_cover(&card_ui, art_rect, thumbs, 4.0, 1.0);
        } else {
            card_layer.rect_filled(art_rect, CornerRadius::same(4), Color32::from_rgb(28, 26, 18));
        }
        card_layer.rect_stroke(art_rect, CornerRadius::same(4), Stroke::new(1.5, accent), egui::StrokeKind::Inside);

        let banner = Rect::from_min_max(pos2(r.left() + 2.0, r.bottom() - 18.0), pos2(r.right() - 2.0, r.bottom() - 2.0));
        card_layer.rect_filled(banner, CornerRadius::same(4), accent);
        let clip = card_layer.with_clip_rect(banner.shrink2(vec2(3.0, 0.0)));
        clip.text(banner.center(), Align2::CENTER_CENTER, name, theme::bold(8.5), ink);

        return resp.clicked();
    }
    false
}

/// Tarot / Arcana card gold frame rendered around album art in Now Playing when P4G Arcana frame is enabled.
pub fn paint_p4_arcana_card(painter: &Painter, cover_rect: Rect, track_id: &str, accent: Color32) {
    let (numeral, name) = arcana_for_track(track_id);
    let ink = Color32::from_rgb(11, 10, 6);
    let frame = cover_rect.expand(8.0);
    painter.rect_stroke(frame, CornerRadius::same(14), Stroke::new(2.5, accent), egui::StrokeKind::Outside);
    painter.rect_stroke(frame.expand(4.0), CornerRadius::same(16), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 248, 220, 140)), egui::StrokeKind::Outside);
    let label = format!("{numeral} · {name}");
    let g = painter.layout_no_wrap(label, theme::bold(11.0), ink);
    let pill = Rect::from_center_size(pos2(frame.center().x, frame.bottom() + 2.0), vec2(g.size().x + 20.0, 20.0));
    painter.rect_filled(pill, CornerRadius::same(6), accent);
    painter.rect_stroke(pill, CornerRadius::same(6), Stroke::new(1.5, ink), egui::StrokeKind::Inside);
    painter.galley(pill.center() - g.size() / 2.0, g, ink);
}

// ------------------------------------------------------------------ PioneerVFD 1:1 DEH-P7600MP Deck

/// Metallic satin or dark gunmetal chrome top bezel across top bar when PioneerVFD skin is active.
pub fn paint_pioneer_top_bezel(painter: &Painter, rect: Rect, custom: &ThemeCustom, accent: Color32) {
    let (top_c, mid_c, bot_c) = match custom.vfd_chrome {
        VfdChrome::Metallic => (
            Color32::from_rgb(76, 84, 96),
            Color32::from_rgb(54, 61, 71),
            Color32::from_rgb(36, 41, 49),
        ),
        VfdChrome::Dark => (
            Color32::from_rgb(42, 47, 55),
            Color32::from_rgb(28, 33, 40),
            Color32::from_rgb(16, 20, 26),
        ),
    };
    let mid_y = rect.center().y;
    let r1 = Rect::from_min_max(rect.min, pos2(rect.right(), mid_y));
    let r2 = Rect::from_min_max(pos2(rect.left(), mid_y), rect.max);
    super::shell::vgradient(painter, r1, top_c, mid_c);
    super::shell::vgradient(painter, r2, mid_c, bot_c);
    // Top specular anodized trim + recessed dark divider & phosphor cyan pinstripe
    painter.hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, Color32::from_white_alpha(48)));
    painter.hline(rect.x_range(), rect.bottom() - 2.5, Stroke::new(1.0, theme::with_alpha(accent, 0.55)));
    painter.hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(2.0, Color32::from_rgb(8, 12, 16)));
}

pub struct PioneerDeckInput<'a> {
    pub title: &'a str,
    pub artist: &'a str,
    pub playing: bool,
    pub live: bool,
    pub pos_secs: f32,
    pub total_secs: f32,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat_label: &'a str,
    pub repeat_active: bool,
    pub liked: bool,
    pub mix_on: bool,
    pub queue_open: bool,
    pub np_open: bool,
    pub accent: Color32,
    pub audio: &'a AudioFeatures,
    pub now: f64,
}

#[derive(Default)]
pub struct PioneerDeckAction {
    pub toggle_play: bool,
    pub prev: bool,
    pub next: bool,
    pub toggle_shuffle: bool,
    pub cycle_repeat: bool,
    pub toggle_like: bool,
    pub toggle_queue: bool,
    pub toggle_now_playing: bool,
    pub open_home: bool,
    pub open_theme_mod: bool,
    pub set_volume: Option<f32>,
    pub seek_secs: Option<f32>,
    pub toggle_att: bool,
}

fn draw_bezel_chrome_rect(p: &Painter, r: Rect, cr: CornerRadius, dark: bool) {
    let (hi, lo, edge) = if dark {
        (Color32::from_rgb(66, 74, 84), Color32::from_rgb(32, 38, 46), Color32::from_rgb(12, 16, 22))
    } else {
        (Color32::from_rgb(186, 190, 196), Color32::from_rgb(112, 118, 124), Color32::from_rgb(64, 68, 74))
    };
    let mid = r.center().y;
    super::shell::vgradient(p, Rect::from_min_max(r.min, pos2(r.right(), mid)), hi, Color32::from_rgb((hi.r() as u16 + lo.r() as u16) as u8 / 2, (hi.g() as u16 + lo.g() as u16) as u8 / 2, (hi.b() as u16 + lo.b() as u16) as u8 / 2));
    super::shell::vgradient(p, Rect::from_min_max(pos2(r.left(), mid), r.max), Color32::from_rgb((hi.r() as u16 + lo.r() as u16) as u8 / 2, (hi.g() as u16 + lo.g() as u16) as u8 / 2, (hi.b() as u16 + lo.b() as u16) as u8 / 2), lo);
    p.rect_stroke(r, cr, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    p.hline(r.left() + 1.0..=r.right() - 1.0, r.top() + 1.0, Stroke::new(1.0, Color32::from_white_alpha(if dark { 45 } else { 115 })));
}

fn hardware_key_chrome(ui: &mut Ui, id_key: &str, r: Rect, tip: &str, active: bool, accent: Color32, custom: &ThemeCustom) -> (bool, Color32) {
    let resp = ui.interact(r, ui.scope_id().with(id_key), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip);
    let p = ui.painter();
    let dark = custom.vfd_chrome == VfdChrome::Dark;
    let fg = if active {
        p.rect_filled(r, CornerRadius::same(3), theme::with_alpha(accent, 0.88));
        p.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, accent), egui::StrokeKind::Inside);
        Color32::from_rgb(2, 6, 12)
    } else {
        draw_bezel_chrome_rect(p, r, CornerRadius::same(3), dark);
        if resp.hovered() {
            p.rect_filled(r, CornerRadius::same(3), Color32::from_white_alpha(32));
        }
        if custom.vfd_glow != VfdGlow::Off {
            let line_h = if custom.vfd_glow == VfdGlow::Hard { 2.0 } else { 2.5 };
            let alpha = if custom.vfd_glow == VfdGlow::Hard { 0.88 } else { 0.42 };
            p.rect_filled(Rect::from_min_max(pos2(r.left() + 3.0, r.bottom() - line_h), pos2(r.right() - 3.0, r.bottom())), 0.0, theme::with_alpha(accent, alpha));
        }
        if dark { Color32::from_rgb(220, 230, 240) } else { Color32::from_rgb(20, 26, 34) }
    };
    (resp.clicked(), fg)
}

fn hardware_key(ui: &mut Ui, id_key: &str, r: Rect, label_tip: (&str, &str), active: bool, style: (Color32, &ThemeCustom)) -> bool {
    let (label, tip) = label_tip;
    let (accent, custom) = style;
    let (clicked, fg) = hardware_key_chrome(ui, id_key, r, tip, active, accent, custom);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, theme::bold(9.5), fg);
    clicked
}

fn hardware_icon_key(ui: &mut Ui, id_key: &str, r: Rect, glyph: char, tip: &str, active: bool, style: (Color32, &ThemeCustom)) -> bool {
    let (accent, custom) = style;
    let (clicked, fg) = hardware_key_chrome(ui, id_key, r, tip, active, accent, custom);
    super::widgets::icon_at(ui, r.center(), glyph, 14.0, fg);
    clicked
}

/// Lock an OEL phosphor stage cleanly to native 4:1 wide strip aspect inside `slot` so sprites never distort vertically.
fn fit_oel_stage(slot: Rect) -> Rect {
    if slot.width() <= 4.0 || slot.height() <= 4.0 {
        return slot;
    }
    let h = slot.height().min((slot.width() / 2.6).max(32.0));
    let w = slot.width().min(h * 4.2);
    Rect::from_center_size(slot.center(), vec2(w, h))
}

/// Draw the animated PioneerVFD OEL graphics inside `oel_rect` using imported phosphor sprite sheets!
fn paint_oel_graphics(painter: &Painter, ctx: &egui::Context, oel_rect: Rect, mode: VfdOelMode, phosphor: Color32, input: &PioneerDeckInput<'_>) {
    painter.rect_filled(oel_rect, CornerRadius::same(2), Color32::from_rgb(1, 5, 10));
    painter.rect_stroke(oel_rect, CornerRadius::same(2), Stroke::new(1.0, theme::with_alpha(phosphor, 0.42)), egui::StrokeKind::Inside);

    let stage_r = fit_oel_stage(oel_rect.shrink(3.0));
    let playing = input.playing;
    let audio = input.audio;
    let now = input.now;
    let speed = if playing { 1.0 + audio.energy * 1.4 } else { 0.25 };
    match mode {
        VfdOelMode::Gauges => {
            if let Some(tex) = phosphor_sprite_tex(ctx, "gauges", PVFD_OEL_GAUGES, false) {
                let bass = if playing { audio.bass.clamp(0.0, 1.0) } else { 0.12 };
                let treble = if playing { audio.treble.max(audio.mid * 0.7).clamp(0.0, 1.0) } else { 0.08 };
                let fb = ((bass * 14.0).round() as usize).min(14);
                let ft = ((treble * 14.0).round() as usize).min(14);
                let w = 1.0 / 15.0;
                let left_uv = Rect::from_min_max(pos2(fb as f32 * w, 0.0), pos2((fb + 1) as f32 * w, 0.5));
                let right_uv = Rect::from_min_max(pos2(ft as f32 * w, 0.5), pos2((ft + 1) as f32 * w, 1.0));
                let mid = stage_r.center().x;
                let left_r = Rect::from_min_max(stage_r.min, pos2(mid - 2.0, stage_r.bottom()));
                let right_r = Rect::from_min_max(pos2(mid + 2.0, stage_r.top()), stage_r.max);
                painter.image(tex.id(), left_r, left_uv, phosphor);
                painter.image(tex.id(), right_r, right_uv, phosphor);
            }
        }
        VfdOelMode::Dolphins | VfdOelMode::Racing | VfdOelMode::Cruising | VfdOelMode::Wave => {
            let (name, bytes) = match mode {
                VfdOelMode::Dolphins => ("dolphins", PVFD_OEL_DOLPHINS),
                VfdOelMode::Racing => ("racing", PVFD_OEL_RACING),
                VfdOelMode::Cruising => ("cruising", PVFD_OEL_CRUISING),
                _ => ("wave", PVFD_OEL_WAVE),
            };
            if let Some(tex) = phosphor_sprite_tex(ctx, name, bytes, true) {
                let frames = 20usize;
                let frame = ((now * (7.0 * speed as f64)) as usize) % frames;
                let fw = 1.0 / frames as f32;
                let uv = Rect::from_min_max(pos2(frame as f32 * fw, 0.0), pos2((frame + 1) as f32 * fw, 1.0));
                painter.image(tex.id(), stage_r, uv, phosphor);
            }
        }
        VfdOelMode::Spectrum => {
            let bars = 24;
            let inner = oel_rect.shrink2(vec2(6.0, 4.0));
            let (pad, bw, gap) = super::visualizer_3ds::bar_metrics(inner.width(), bars, 1.6, 1.0);
            for b in 0..bars {
                let src = ((b as f32 + 0.5) * 32.0 / bars as f32) as usize;
                let mag = if playing { crate::audio::tap::finite01(audio.bands[src.min(31)]).powf(0.86) } else { 0.05 };
                let h = (mag * inner.height()).max(2.0);
                let x = inner.left() + pad + b as f32 * (bw + gap);
                let glow = Rect::from_min_max(pos2(x, inner.bottom() - h - 1.0), pos2(x + bw, inner.bottom()));
                painter.rect_filled(glow, 1.0, theme::with_alpha(phosphor, 0.18 + mag * 0.2));
                let seg_h = 3.0;
                let mut y = inner.bottom() - seg_h;
                while y >= inner.bottom() - h {
                    let r = Rect::from_min_max(pos2(x + 0.6, y), pos2(x + bw - 0.6, y + seg_h - 0.8));
                    painter.rect_filled(r, 0.6, phosphor);
                    y -= seg_h + 1.0;
                }
            }
        }
        VfdOelMode::Off => {
            if let Some(logo) = logo_tex(ctx) {
                let r = Rect::from_center_size(oel_rect.center(), vec2((oel_rect.width() * 0.72).min(180.0), 18.0));
                painter.image(logo.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), theme::with_alpha(phosphor, 0.6));
            }
        }
    }
}

/// Full 1:1 Pioneer DEH-P7600MP Car Head Unit Deck replacing the standard bottom player bar.
pub fn paint_pioneer_deck(ui: &mut Ui, full: Rect, custom: &mut ThemeCustom, input: PioneerDeckInput<'_>) -> PioneerDeckAction {
    let mut act = PioneerDeckAction::default();
    let ctx = ui.ctx().clone();
    let dark = custom.vfd_chrome == VfdChrome::Dark;
    let glow_mult = match custom.vfd_glow {
        VfdGlow::Off => 0.55,
        VfdGlow::Soft => 0.88,
        VfdGlow::Hard => 1.0,
    } * custom.vfd_dim;
    let ph = theme::with_alpha(input.accent, glow_mult);
    let ph_dim = theme::with_alpha(input.accent, 0.30 * glow_mult);
    let lcd_bg = Color32::from_rgb(2, 6, 12);

    // 1. Brushed chrome head-unit background
    let p = ui.painter().clone();
    let (bg_hi, bg_mid, bg_lo) = if dark {
        (Color32::from_rgb(44, 50, 58), Color32::from_rgb(28, 34, 40), Color32::from_rgb(18, 22, 28))
    } else {
        (Color32::from_rgb(172, 176, 182), Color32::from_rgb(120, 126, 132), Color32::from_rgb(88, 94, 100))
    };
    super::shell::vgradient(&p, Rect::from_min_max(full.min, pos2(full.right(), full.center().y)), bg_hi, bg_mid);
    super::shell::vgradient(&p, Rect::from_min_max(pos2(full.left(), full.center().y), full.max), bg_mid, bg_lo);

    // 2. Top dark glass silkscreen strip (24px)
    let top_h = 24.0;
    let top_bar = Rect::from_min_size(full.min, vec2(full.width(), top_h));
    super::shell::vgradient(&p, top_bar, Color32::from_rgb(8, 12, 18), Color32::from_rgb(2, 4, 8));
    p.hline(top_bar.x_range(), top_bar.bottom(), Stroke::new(1.0, Color32::BLACK));
    p.text(pos2(top_bar.left() + 14.0, top_bar.center().y), Align2::LEFT_CENTER, "EEQ", theme::bold(11.0), Color32::from_rgb(0, 225, 110));
    p.text(pos2(top_bar.left() + 46.0, top_bar.center().y), Align2::LEFT_CENTER, "MOSFET 50W×4", theme::semibold(10.5), Color32::from_gray(190));

    let lyr_r = Rect::from_min_size(pos2(top_bar.left() + 144.0, top_bar.top() + 2.0), vec2(52.0, 20.0));
    let lyr_resp = ui.interact(lyr_r, ui.scope_id().with("pvfd-lyrics"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Toggle Lyrics / Now Playing");
    p.text(lyr_r.center(), Align2::CENTER_CENTER, "Lyrics", theme::neuropol(12.0), if input.np_open || lyr_resp.hovered() { Color32::WHITE } else { ph });
    if lyr_resp.clicked() {
        act.toggle_now_playing = true;
    }

    // Center `pioneer` wordmark
    let (word, font) = if custom.vfd_classic_logo { ("Pioneer", theme::musieer(16.0)) } else { ("pioneer", theme::neuropol(18.0)) };
    p.text(top_bar.center(), Align2::CENTER_CENTER, word, font, Color32::from_rgb(235, 248, 255));

    // Right labels + OPEN eject LED button
    let open_r = Rect::from_min_size(pos2(top_bar.right() - 62.0, top_bar.top() + 2.0), vec2(54.0, 20.0));
    let open_resp = ui.interact(open_r, ui.scope_id().with("pvfd-open"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Open / Close Queue");
    p.text(pos2(open_r.left() - 8.0, top_bar.center().y), Align2::RIGHT_CENTER, "WMA / MP3   DAB CONTROL", theme::semibold(10.5), Color32::from_gray(190));
    p.text(pos2(open_r.left() + 4.0, open_r.center().y), Align2::LEFT_CENTER, "OPEN", theme::semibold(10.0), if open_resp.hovered() { Color32::WHITE } else { Color32::from_gray(205) });
    p.circle_filled(pos2(open_r.right() - 8.0, open_r.center().y), 4.0, if input.queue_open { ph } else { Color32::from_rgb(0, 225, 110) });
    if open_resp.clicked() {
        act.toggle_queue = true;
    }

    // 3. Bottom Hardware Rocker Strip (24px) using crisp vector Lucide icons
    let bot_h = 24.0;
    let bot_bar = Rect::from_min_max(pos2(full.left() + 8.0, full.bottom() - bot_h - 4.0), pos2(full.right() - 8.0, full.bottom() - 4.0));
    enum RockerKind {
        Icon(char),
        Text(&'static str),
        Repeat(char, bool),
    }
    let key_specs = [
        (RockerKind::Text("QUE"), 46.0, "Queue Drawer", input.queue_open),
        (RockerKind::Icon(icon::SHUFFLE), 52.0, if input.shuffle { "Shuffle: On" } else { "Shuffle: Off" }, input.shuffle),
        (RockerKind::Icon(icon::SKIP_BACK), 0.0, "Previous Track", false),
        (RockerKind::Icon(if input.playing { icon::PAUSE } else { icon::PLAY }), 0.0, "Play / Pause", input.playing),
        (RockerKind::Icon(icon::SKIP_FORWARD), 0.0, "Next Track", false),
        (RockerKind::Repeat(icon::REPEAT, input.repeat_label == "ONE"), 0.0, "Repeat Mode", input.repeat_active),
        (RockerKind::Icon(icon::HEART), 48.0, "Like Song", input.liked),
        (RockerKind::Text("MOD"), 48.0, "Theme & UI Mod Studio", false),
    ];
    let fixed_w: f32 = key_specs.iter().map(|(_, w, _, _)| *w).sum();
    let gaps = (key_specs.len() as f32 - 1.0) * 4.0;
    let flex_w = ((bot_bar.width() - fixed_w - gaps) / 4.0).max(40.0);
    let mut kx = bot_bar.left();
    for (idx, (kind, fw, tip, on)) in key_specs.into_iter().enumerate() {
        let kw = if fw > 0.0 { fw } else { flex_w };
        let r = Rect::from_min_size(pos2(kx, bot_bar.top()), vec2(kw, bot_bar.height()));
        let clicked = match kind {
            RockerKind::Icon(g) => hardware_icon_key(ui, &format!("pvfd-rocker-{idx}"), r, g, tip, on, (ph, custom)),
            RockerKind::Text(lbl) => hardware_key(ui, &format!("pvfd-rocker-{idx}"), r, (lbl, tip), on, (ph, custom)),
            RockerKind::Repeat(g, is_one) => {
                let c = hardware_icon_key(ui, &format!("pvfd-rocker-{idx}"), r, g, tip, on, (ph, custom));
                if is_one {
                    let badge_c = if on { Color32::from_rgb(2, 6, 12) } else { ph };
                    ui.painter().text(pos2(r.center().x + 12.0, r.center().y - 4.0), Align2::LEFT_CENTER, "1", theme::bold(8.5), badge_c);
                }
                c
            }
        };
        if clicked {
            match idx {
                0 => act.toggle_queue = true,
                1 => act.toggle_shuffle = true,
                2 => act.prev = true,
                3 => act.toggle_play = true,
                4 => act.next = true,
                5 => act.cycle_repeat = true,
                6 => act.toggle_like = true,
                _ => act.open_theme_mod = true,
            }
        }
        kx += kw + 4.0;
    }

    // 4. Main Deck Row (Knobs + Side Keycaps + Center Recessed VFD Glass LCD)
    let row = Rect::from_min_max(pos2(full.left() + 10.0, top_bar.bottom() + 6.0), pos2(full.right() - 10.0, bot_bar.top() - 6.0));
    let knob_r = (row.height() * 0.45).clamp(32.0, 46.0);
    let compact_flanks = row.width() < 760.0;
    let flank_w = if compact_flanks { 0.0 } else { 54.0 };

    // Left Rotary Volume / Mute Knob (machined aluminum dial + cyan index dot, clean center cap)
    let lknob_c = pos2(row.left() + knob_r + 8.0, row.center().y);
    let lknob_rect = Rect::from_center_size(lknob_c, egui::Vec2::splat(knob_r * 2.0));
    let lknob_resp = ui.interact(lknob_rect, ui.scope_id().with("pvfd-vol-knob"), Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::ResizeVertical)
        .on_hover_text(format!("Volume {}% — Click: Play/Pause, Drag/Scroll: Volume", (input.volume * 100.0).round() as i32));
    p.circle_filled(lknob_c, knob_r + 4.0, Color32::from_rgb(8, 12, 16));
    p.circle_stroke(lknob_c, knob_r + 2.5, Stroke::new(2.2, ph));
    let ring_col = if dark { Color32::from_rgb(56, 63, 72) } else { Color32::from_rgb(164, 170, 178) };
    let cap_col = if dark { Color32::from_rgb(38, 44, 52) } else { Color32::from_rgb(138, 144, 152) };
    p.circle_filled(lknob_c, knob_r - 1.5, ring_col);
    p.circle_filled(lknob_c, knob_r - 8.0, cap_col);
    p.circle_stroke(lknob_c, knob_r - 8.0, Stroke::new(1.0, Color32::from_white_alpha(if dark { 30 } else { 85 })));
    p.circle_stroke(lknob_c, knob_r - 2.0, Stroke::new(1.2, Color32::from_black_alpha(120)));
    let vol_a = -PI * 0.75 + input.volume.clamp(0.0, 1.0) * PI * 1.5;
    p.circle_filled(pos2(lknob_c.x + vol_a.sin() * (knob_r * 0.60), lknob_c.y - vol_a.cos() * (knob_r * 0.60)), 3.2, ph);
    if lknob_resp.clicked() {
        act.toggle_play = true;
    }
    if lknob_resp.dragged() {
        let dy = lknob_resp.drag_delta().y;
        if dy.abs() > 0.1 {
            act.set_volume = Some((input.volume - dy * 0.008).clamp(0.0, 1.0));
        }
    }
    if lknob_resp.hovered() {
        let wy = super::autoscroll::wheel_y(ui);
        if wy != 0.0 {
            act.set_volume = Some((input.volume + wy * 0.0025).clamp(0.0, 1.0));
        }
    }

    // Right 4-Way Multi-Control Jog/D-Pad Knob (crisp geometric directional glyphs)
    let rknob_c = pos2(row.right() - knob_r - 8.0, row.center().y);
    let rknob_rect = Rect::from_center_size(rknob_c, egui::Vec2::splat(knob_r * 2.0));
    let rknob_resp = ui.interact(rknob_rect, ui.scope_id().with("pvfd-dpad"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("◄ Prev   ► Next   ▲/▼ Volume   Center: Like");
    p.circle_filled(rknob_c, knob_r + 4.0, Color32::from_rgb(8, 12, 16));
    p.circle_stroke(rknob_c, knob_r + 2.5, Stroke::new(2.2, ph));
    p.circle_filled(rknob_c, knob_r - 1.5, ring_col);
    p.circle_filled(rknob_c, knob_r * 0.36, cap_col);
    p.circle_stroke(rknob_c, knob_r * 0.36, Stroke::new(1.2, ph_dim));
    p.circle_filled(rknob_c, 2.5, theme::with_alpha(ph, 0.7));
    for (dir_glyph, ox, oy) in [
        (icon::CHEVRON_LEFT, -knob_r * 0.64, 0.0),
        (icon::CHEVRON_RIGHT, knob_r * 0.64, 0.0),
        (icon::CHEVRON_UP, 0.0, -knob_r * 0.64),
        (icon::CHEVRON_DOWN, 0.0, knob_r * 0.64),
    ] {
        super::widgets::icon_at(ui, pos2(rknob_c.x + ox, rknob_c.y + oy), dir_glyph, 13.0, ph);
    }
    if rknob_resp.clicked()
        && let Some(pt) = ui.ctx().pointer_interact_pos()
    {
        let d = pt - rknob_c;
        if d.length() < knob_r * 0.36 {
            act.toggle_like = true;
        } else if d.x.abs() > d.y.abs() {
            if d.x < 0.0 { act.prev = true; } else { act.next = true; }
        } else if d.y < 0.0 {
            act.set_volume = Some((input.volume + 0.08).clamp(0.0, 1.0));
        } else {
            act.set_volume = Some((input.volume - 0.08).clamp(0.0, 1.0));
        }
    }

    // Left & Right 3-Button Key Banks
    if !compact_flanks {
        let lx = lknob_rect.right() + 12.0;
        let rx = rknob_rect.left() - flank_w - 12.0;
        let bh = ((row.height() - 16.0) / 3.0).clamp(18.0, 28.0);
        let gap = (row.height() - bh * 3.0) / 2.0;
        for (i, (lbl, tip, on)) in [
            ("SRC", "Open Home", false),
            ("DIM", "Cycle VFD Brightness", custom.vfd_dim < 0.99),
            ("OEL", &format!("OEL: {}", custom.vfd_oel.label()), custom.vfd_oel != VfdOelMode::Off),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Rect::from_min_size(pos2(lx, row.top() + i as f32 * (bh + gap)), vec2(flank_w, bh));
            if hardware_key(ui, &format!("pvfd-l-{i}"), r, (lbl, tip), on, (ph, custom)) {
                match i {
                    0 => act.open_home = true,
                    1 => custom.vfd_dim = if custom.vfd_dim > 0.85 { 0.72 } else if custom.vfd_dim > 0.55 { 0.45 } else { 1.0 },
                    _ => custom.vfd_oel = custom.vfd_oel.cycle(),
                }
            }
        }
        let tint_lbl = custom.vfd_tint.short();
        for (i, (lbl, tip, on)) in [
            ("ATT", "Attenuate / Mute Audio", custom.vfd_att_muted),
            ("MENU", "Open Theme & UI Mod Studio", false),
            (tint_lbl, &format!("Tint: {} (click to cycle)", custom.vfd_tint.label()), false),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Rect::from_min_size(pos2(rx, row.top() + i as f32 * (bh + gap)), vec2(flank_w, bh));
            if hardware_key(ui, &format!("pvfd-r-{i}"), r, (lbl, tip), on, (ph, custom)) {
                match i {
                    0 => act.toggle_att = true,
                    1 => act.open_theme_mod = true,
                    _ => custom.vfd_tint = custom.vfd_tint.cycle(),
                }
            }
        }
    }

    // Center Recessed Black Glass VFD LCD Screen
    let lcd_left = lknob_rect.right() + if compact_flanks { 10.0 } else { flank_w + 22.0 };
    let lcd_right = rknob_rect.left() - if compact_flanks { 10.0 } else { flank_w + 22.0 };
    let lcd = Rect::from_min_max(pos2(lcd_left, row.top()), pos2(lcd_right, row.bottom()));
    p.rect_filled(lcd, CornerRadius::same(4), lcd_bg);
    p.rect_stroke(lcd, CornerRadius::same(4), Stroke::new(2.0, Color32::from_rgb(16, 28, 42)), egui::StrokeKind::Inside);

    let lcd_in = lcd.shrink(5.0);
    // Top meta + seek bar inside LCD (22px)
    let meta_r = Rect::from_min_size(lcd_in.min, vec2(lcd_in.width(), 20.0));
    let marquee = if input.artist.is_empty() {
        format!("▶ {}", input.title)
    } else {
        format!("▶ {} - {}", input.artist, input.title)
    };
    let title_clip = p.with_clip_rect(Rect::from_min_max(meta_r.min, pos2((meta_r.left() + meta_r.width() * 0.45).max(meta_r.left() + 80.0), meta_r.bottom())));
    title_clip.text(pos2(meta_r.left() + 4.0, meta_r.center().y), Align2::LEFT_CENTER, marquee, theme::neuropol(12.0), ph);

    let time_s = if input.live {
        "LIVE".to_owned()
    } else {
        format!("{} / {}", super::fmt_time(input.pos_secs.round() as u32), super::fmt_time(input.total_secs.round() as u32))
    };
    p.text(pos2(meta_r.right() - 4.0, meta_r.center().y), Align2::RIGHT_CENTER, time_s, theme::semibold(11.0), ph);

    // Interactive Seek Slider inside top LCD row
    let seek_left = (meta_r.left() + meta_r.width() * 0.46).min(meta_r.right() - 160.0);
    let seek_right = meta_r.right() - 86.0;
    if seek_right - seek_left > 40.0 {
        let seek_r = Rect::from_min_max(pos2(seek_left, meta_r.top()), pos2(seek_right, meta_r.bottom()));
        let resp = ui.interact(seek_r, ui.scope_id().with("pvfd-seek"), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let frac = if input.total_secs > 0.0 { (input.pos_secs / input.total_secs).clamp(0.0, 1.0) } else { 0.0 };
        p.hline(seek_r.left()..=seek_r.right(), seek_r.center().y, Stroke::new(2.0, ph_dim));
        let fill_x = egui::lerp(seek_r.left()..=seek_r.right(), frac);
        p.hline(seek_r.left()..=fill_x, seek_r.center().y, Stroke::new(3.0, ph));
        p.circle_filled(pos2(fill_x, seek_r.center().y), 4.5, Color32::WHITE);
        p.circle_stroke(pos2(fill_x, seek_r.center().y), 5.5, Stroke::new(1.5, ph));
        if (resp.clicked() || resp.dragged())
            && input.total_secs > 0.0
            && let Some(pt) = ui.ctx().pointer_interact_pos()
        {
            let f = ((pt.x - seek_r.left()) / seek_r.width()).clamp(0.0, 1.0);
            act.seek_secs = Some(f * input.total_secs);
        }
    }

    // Main lower LCD split: Left Telemetry | Center Animated OEL | Right Telemetry
    let stage = Rect::from_min_max(pos2(lcd_in.left(), meta_r.bottom() + 4.0), lcd_in.max);
    let side_w = if stage.width() > 460.0 { 132.0 } else if stage.width() > 300.0 { 88.0 } else { 0.0 };
    if side_w > 0.0 {
        let lbox = Rect::from_min_max(stage.min, pos2(stage.left() + side_w, stage.bottom()));
        p.rect_filled(lbox, CornerRadius::same(2), Color32::from_rgb(4, 14, 24));
        p.rect_stroke(lbox, CornerRadius::same(2), Stroke::new(1.0, ph_dim), egui::StrokeKind::Inside);
        let lp = p.with_clip_rect(lbox.shrink(4.0));
        let mode_s = if input.mix_on { "MIX" } else { "STD" };
        let grid_s = if custom.vfd_grid { "FULL" } else { "FLAT" };
        for (i, line) in [
            "PLAYBACK".to_owned(),
            format!("VOL  {:>3}%", (input.volume * 100.0).round() as i32),
            format!("MODE {mode_s}"),
            format!("TINT {}", custom.vfd_tint.short()),
            format!("LCD  {grid_s}"),
        ]
        .into_iter()
        .enumerate()
        {
            let col = if i == 0 { Color32::from_rgba_unmultiplied(ph.r(), ph.g(), ph.b(), 200) } else { ph };
            lp.text(pos2(lbox.left() + 6.0, lbox.top() + 5.0 + i as f32 * 13.0), Align2::LEFT_TOP, line, theme::semibold(9.5), col);
        }

        let rbox = Rect::from_min_max(pos2(stage.right() - side_w, stage.top()), stage.max);
        p.rect_filled(rbox, CornerRadius::same(2), Color32::from_rgb(4, 14, 24));
        p.rect_stroke(rbox, CornerRadius::same(2), Stroke::new(1.0, ph_dim), egui::StrokeKind::Inside);
        let rp = p.with_clip_rect(rbox.shrink(4.0));
        let prog = if input.total_secs > 0.0 { ((input.pos_secs / input.total_secs) * 100.0).round() as i32 } else { 0 };
        let rem = (input.total_secs - input.pos_secs).max(0.0).round() as u32;
        for (i, line) in [
            format!("PROG {prog:>3}%"),
            format!("LEFT -{}", super::fmt_time(rem)),
            format!("RPT  {}", input.repeat_label),
            format!("SHUF {}", if input.shuffle { "ON" } else { "OFF" }),
            format!("OEL  {}", custom.vfd_oel.label()),
        ]
        .into_iter()
        .enumerate()
        {
            rp.text(pos2(rbox.left() + 6.0, rbox.top() + 5.0 + i as f32 * 13.0), Align2::LEFT_TOP, line, theme::semibold(9.5), ph);
        }
        // Vertical 10-segment phosphor VU meter inside right panel
        if side_w >= 115.0 {
            let meter_lvl = if input.playing { input.audio.energy.max(input.audio.bass) } else { 0.05 };
            let lit = (meter_lvl * 10.0).ceil() as usize;
            for k in 0..10 {
                let y = rbox.bottom() - 8.0 - k as f32 * 6.5;
                let seg = Rect::from_min_size(pos2(rbox.right() - 18.0, y), vec2(12.0, 4.0));
                p.rect_filled(seg, 0.0, if k < lit { ph } else { ph_dim });
            }
        }
    }

    let oel_rect = Rect::from_min_max(pos2(stage.left() + side_w + if side_w > 0.0 { 6.0 } else { 0.0 }, stage.top()), pos2(stage.right() - side_w - if side_w > 0.0 { 6.0 } else { 0.0 }, stage.bottom()));
    let oel_resp = ui.interact(oel_rect, ui.scope_id().with("pvfd-oel-stage"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("Pioneer OEL Display: {} (click to cycle)", custom.vfd_oel.label()));
    paint_oel_graphics(&p, &ctx, oel_rect, custom.vfd_oel, ph, &input);
    if oel_resp.clicked() {
        custom.vfd_oel = custom.vfd_oel.cycle();
    }

    act
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_defaults_and_roundtrips_theme_custom() {
        let c = ThemeCustom {
            skin_override: Some(ActiveSkin::PioneerVfd),
            ui_font: UiFontMod::Neuropol,
            p4_wallpaper: P4Wallpaper::MidnightChannel,
            vfd_tint: VfdTint::Amber,
            vfd_oel: VfdOelMode::Gauges,
            scanlines: true,
            ..Default::default()
        };
        let loaded = ThemeCustom::load(Some(c.saved()));
        assert_eq!(loaded.skin_override, Some(ActiveSkin::PioneerVfd));
        assert_eq!(loaded.ui_font, UiFontMod::Neuropol);
        assert_eq!(loaded.p4_wallpaper, P4Wallpaper::MidnightChannel);
        assert_eq!(loaded.vfd_tint, VfdTint::Amber);
        assert_eq!(loaded.vfd_oel, VfdOelMode::Gauges);
        assert!(loaded.scanlines);
    }

    #[test]
    fn decodes_imported_upstream_skins_and_sprites() {
        assert!(image::load_from_memory(WP_INABA).is_ok());
        assert!(image::load_from_memory(WP_RAIN).is_ok());
        assert!(image::load_from_memory(WP_MIDNIGHT).is_ok());
        assert!(image::load_from_memory(PVFD_LOGO_PNG).is_ok());
        assert!(image::load_from_memory(PVFD_OEL_DOLPHINS).is_ok());
        let g = image::load_from_memory(PVFD_OEL_GAUGES).unwrap();
        assert_eq!((g.width(), g.height()), (1920, 132));
        assert!(image::load_from_memory(PVFD_OEL_RACING).is_ok());
        assert!(image::load_from_memory(PVFD_OEL_CRUISING).is_ok());
        assert!(image::load_from_memory(PVFD_OEL_WAVE).is_ok());
    }
}
