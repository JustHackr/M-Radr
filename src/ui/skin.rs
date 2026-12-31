//! 1:1 Theme Skins & Live Theme Customizer:
//! - Persona 4 Golden: CRT TV viewport bezel, top channel + ON AIR readout, bottom TV
//!   chin dials & power LED, clickable P4 calendar, striped NOW PLAYING transition banner,
//!   P4 dialog-box artist nameplate on player bar, Arcana tarot card frame in Now Playing.
//! - PioneerVFD (DEH-P7600MP): brushed metallic / dark chrome head-unit chassis, 15 phosphor
//!   tints + Adaptive album color, real-time audio-reactive OEL display (Gauges, Spectrum,
//!   Field, Liquid), phosphor LCD grid, DIM control, and ATT mute toggle.
//! - Universal theme overrides usable on any preset (corner scale, border weight, surface
//!   opacity, CRT scanlines, and corner vignette).

use std::f32::consts::{PI, TAU};

use egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::visualizer_3ds::AudioFeatures;
use crate::theme::{self};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ActiveSkin {
    #[default]
    None,
    Persona4,
    PioneerVfd,
}

impl ActiveSkin {
    pub fn from_theme_id(id: &str) -> Self {
        match id {
            "persona-4-golden" => Self::Persona4,
            "pioneervfd" => Self::PioneerVfd,
            _ => Self::None,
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
            Self::MonoWhite => "White/Black",
            Self::Adaptive => "Adaptive",
        }
    }

    pub fn color(self, album_accent: Color32) -> Color32 {
        match self {
            Self::Cyan => Color32::from_rgb(5, 199, 220),
            Self::Teal => Color32::from_rgb(0, 229, 168),
            Self::Lime => Color32::from_rgb(136, 255, 0),
            Self::Amber => Color32::from_rgb(255, 176, 0),
            Self::Orange => Color32::from_rgb(255, 106, 0),
            Self::Red => Color32::from_rgb(255, 42, 60),
            Self::Pink => Color32::from_rgb(255, 72, 176),
            Self::Magenta => Color32::from_rgb(224, 64, 255),
            Self::Violet => Color32::from_rgb(139, 92, 255),
            Self::Blue => Color32::from_rgb(40, 136, 255),
            Self::Green => Color32::from_rgb(0, 230, 92),
            Self::Yellow => Color32::from_rgb(255, 230, 0),
            Self::Indigo => Color32::from_rgb(82, 109, 255),
            Self::MonoWhite => Color32::from_rgb(230, 244, 255),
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
            Self::Metallic => "Metallic",
            Self::Dark => "Dark",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum VfdOelMode {
    #[default]
    Gauges,
    Spectrum,
    Field,
    Liquid,
    Off,
}

impl VfdOelMode {
    pub const ALL: [Self; 5] = [Self::Gauges, Self::Spectrum, Self::Field, Self::Liquid, Self::Off];
    pub fn label(self) -> &'static str {
        match self {
            Self::Gauges => "GAUGES",
            Self::Spectrum => "SPECTRUM",
            Self::Field => "FIELD",
            Self::Liquid => "LIQUID",
            Self::Off => "OFF",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Gauges => Self::Spectrum,
            Self::Spectrum => Self::Field,
            Self::Field => Self::Liquid,
            Self::Liquid => Self::Off,
            Self::Off => Self::Gauges,
        }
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

/// Persisted user customizations across themes & dedicated 1:1 skins.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ThemeCustom {
    pub radius_scale: f32,
    pub border_scale: f32,
    pub surface_alpha: f32,
    pub scanlines: bool,
    pub scanline_alpha: f32,
    pub crt_vignette: bool,

    // Persona 4 Golden controls
    pub p4_tv_frame: bool,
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
    pub vfd_grid: bool,
    pub vfd_dim: f32,
    pub vfd_glow: VfdGlow,
    #[serde(skip)]
    pub vfd_att_muted: bool,
    #[serde(skip)]
    pub vfd_pre_att_vol: f32,

    // Runtime animation tracking for song-change banners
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
            radius_scale: 1.0,
            border_scale: 1.0,
            surface_alpha: 1.0,
            scanlines: false,
            scanline_alpha: 0.10,
            crt_vignette: false,

            p4_tv_frame: true,
            p4_scanlines: true,
            p4_calendar: true,
            p4_day_banner: true,
            p4_dialog_bar: true,
            p4_arcana_frame: true,
            p4_album_colors: false,
            p4_wallpaper: P4Wallpaper::InabaAfterSchool,

            vfd_tint: VfdTint::Cyan,
            vfd_chrome: VfdChrome::Metallic,
            vfd_oel: VfdOelMode::Gauges,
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

    // 1970-01-01 was Thursday (index 4, where 0=SUN .. 6=SAT)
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
    ("I", "THE MAGICIAN"),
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
    ("XXI", "THE WORLD"),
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

// ------------------------------------------------------------------ Renderers

/// Atmospheric background flavor under pages & Now Playing for P4G / VFD.
pub fn paint_skin_atmosphere(painter: &Painter, rect: Rect, skin: ActiveSkin, custom: &ThemeCustom, accent: Color32, now: f64) {
    match skin {
        ActiveSkin::Persona4 => {
            let cal = p4_calendar_now();
            match custom.p4_wallpaper {
                P4Wallpaper::InabaAfterSchool => {
                    let horizon = Rect::from_min_max(pos2(rect.left(), rect.bottom() - rect.height() * 0.42), rect.max);
                    painter.rect_filled(horizon, 0.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 14));
                }
                P4Wallpaper::RainyNight => {
                    painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(12, 22, 46, 70));
                    let t = now as f32;
                    for i in 0..24 {
                        let fx = ((i as f32 * 0.6180339) % 1.0) * rect.width() + rect.left();
                        let fy = ((t * (0.35 + (i % 4) as f32 * 0.12) + i as f32 * 0.19) % 1.0) * rect.height() + rect.top();
                        painter.line_segment(
                            [pos2(fx, fy), pos2(fx - 3.0, fy + 20.0)],
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 225, 0, 22)),
                        );
                    }
                }
                P4Wallpaper::MidnightChannel => {
                    painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), 0, 18));
                    let band_y = rect.top() + (((now as f32 * 0.22) % 1.0) * rect.height());
                    painter.rect_filled(
                        Rect::from_min_max(pos2(rect.left(), band_y), pos2(rect.right(), band_y + 24.0)),
                        0.0,
                        Color32::from_rgba_unmultiplied(255, 240, 120, 16),
                    );
                }
            }
            if cal.is_rain && cal.is_midnight {
                // Midnight Channel Rain Easter Egg: subtle rolling TV static snow.
                let t = (now * 24.0) as u32;
                for i in 0..32 {
                    let h = t.wrapping_mul(2654435761).wrapping_add(i * 374761393);
                    let x = rect.left() + ((h & 0xffff) as f32 / 65535.0) * rect.width();
                    let y = rect.top() + (((h >> 16) & 0xffff) as f32 / 65535.0) * rect.height();
                    painter.rect_filled(Rect::from_min_size(pos2(x, y), vec2(18.0, 2.0)), 0.0, Color32::from_rgba_unmultiplied(255, 245, 160, 26));
                }
            }
        }
        ActiveSkin::PioneerVfd if custom.vfd_grid => {
            let tint = accent;
            let glow = Color32::from_rgba_unmultiplied(tint.r(), tint.g(), tint.b(), 14);
            painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 36.0)), 0.0, glow);
        }
        _ => {}
    }
}

/// Draw CRT scanlines and/or vignette across `rect` when enabled by the theme or user customizer.
pub fn paint_crt_overlay(painter: &Painter, rect: Rect, skin: ActiveSkin, custom: &ThemeCustom) {
    let want_scan = custom.scanlines || (skin == ActiveSkin::Persona4 && custom.p4_scanlines) || (skin == ActiveSkin::PioneerVfd && custom.vfd_grid);
    if want_scan && rect.height() > 20.0 {
        let alpha = ((if custom.scanlines { custom.scanline_alpha } else if skin == ActiveSkin::PioneerVfd { 0.075 } else { 0.085 }) * 255.0).clamp(0.0, 95.0) as u8;
        let line_col = Color32::from_black_alpha(alpha);
        let step = if skin == ActiveSkin::PioneerVfd { 3.0 } else { 4.0 };
        let mut y = rect.top().round();
        while y < rect.bottom() {
            painter.hline(rect.x_range(), y, Stroke::new(1.0, line_col));
            y += step;
        }
    }
    if custom.crt_vignette || (skin == ActiveSkin::Persona4 && custom.p4_tv_frame) {
        let edge_a = if skin == ActiveSkin::Persona4 && custom.p4_tv_frame { 70 } else { 55 };
        let w = (rect.width() * 0.045).clamp(16.0, 48.0);
        let h = (rect.height() * 0.045).clamp(16.0, 48.0);
        painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.left() + w, rect.bottom())), 0.0, Color32::from_black_alpha(edge_a / 2));
        painter.rect_filled(Rect::from_min_max(pos2(rect.right() - w, rect.top()), rect.max), 0.0, Color32::from_black_alpha(edge_a / 2));
        painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + h)), 0.0, Color32::from_black_alpha(edge_a / 2));
        painter.rect_filled(Rect::from_min_max(pos2(rect.left(), rect.bottom() - h), rect.max), 0.0, Color32::from_black_alpha(edge_a / 2));
    }
}

/// Authentic Persona 4 Golden CRT TV bezel around the main content area (`CH XX` top readout,
/// `ON AIR` pulsing badge, and bottom rotary dial + green LED chin).
pub fn paint_p4_tv_frame(painter: &Painter, rect: Rect, channel_label: &str, playing: bool, now: f64, accent: Color32) {
    if rect.width() < 260.0 || rect.height() < 200.0 {
        return;
    }
    let inner = rect.shrink(6.0);
    // Yellow CRT television housing border
    painter.rect_stroke(inner, CornerRadius::same(18), Stroke::new(4.5, accent), egui::StrokeKind::Inside);
    painter.rect_stroke(inner.shrink(4.0), CornerRadius::same(14), Stroke::new(1.5, Color32::from_rgb(18, 15, 8)), egui::StrokeKind::Inside);

    // Top-right TV bezel channel & ON AIR plaque
    let badge_w = 198.0;
    let badge_h = 22.0;
    let plaque = Rect::from_min_size(pos2(inner.right() - badge_w - 18.0, inner.top() + 3.0), vec2(badge_w, badge_h));
    painter.rect_filled(plaque, CornerRadius::same(6), Color32::from_rgb(14, 12, 7));
    painter.rect_stroke(plaque, CornerRadius::same(6), Stroke::new(1.5, accent), egui::StrokeKind::Inside);
    painter.text(
        pos2(plaque.left() + 8.0, plaque.center().y),
        Align2::LEFT_CENTER,
        channel_label,
        theme::bold(10.5),
        Color32::from_rgb(255, 248, 220),
    );
    let pulse = if playing { 0.55 + 0.45 * (now as f32 * 3.5).sin().abs() } else { 0.3 };
    let on_air_col = if playing {
        Color32::from_rgba_unmultiplied(255, 62, 62, (pulse * 255.0) as u8)
    } else {
        Color32::from_gray(95)
    };
    let dot = pos2(plaque.right() - 56.0, plaque.center().y);
    painter.circle_filled(dot, 3.2, on_air_col);
    painter.text(pos2(dot.x + 6.0, plaque.center().y), Align2::LEFT_CENTER, "ON AIR", theme::bold(9.5), on_air_col);

    // Bottom CRT chin: two rotary channel dials + power LED + P4G crest
    let chin = Rect::from_min_size(pos2(inner.center().x - 74.0, inner.bottom() - 21.0), vec2(148.0, 18.0));
    painter.rect_filled(chin, CornerRadius::same(5), Color32::from_rgb(14, 12, 7));
    painter.rect_stroke(chin, CornerRadius::same(5), Stroke::new(1.5, accent), egui::StrokeKind::Inside);
    let led = if playing { Color32::from_rgb(64, 240, 110) } else { Color32::from_rgb(230, 80, 60) };
    painter.circle_filled(pos2(chin.left() + 14.0, chin.center().y), 3.0, led);
    for dx in [34.0, 54.0] {
        let dc = pos2(chin.left() + dx, chin.center().y);
        painter.circle_stroke(dc, 5.2, Stroke::new(1.3, Color32::from_rgb(217, 200, 138)));
        painter.line_segment([dc, dc + vec2(3.0, -3.0)], Stroke::new(1.3, accent));
    }
    painter.text(pos2(chin.right() - 10.0, chin.center().y), Align2::RIGHT_CENTER, "P4G", theme::bold(10.5), accent);
}

/// Interactive Persona 4 top-bar calendar badge (`12/31 THU · Night · ☀`). Clicking cycles wallpaper mode.
pub fn p4_calendar_badge(ui: &mut Ui, custom: &mut ThemeCustom, accent: Color32) {
    let cal = p4_calendar_now();
    let date_col = if cal.is_sunday {
        Color32::from_rgb(255, 86, 86)
    } else if cal.is_saturday {
        Color32::from_rgb(90, 175, 255)
    } else {
        Color32::from_rgb(255, 248, 220)
    };
    let text = format!("{:02}/{:02} {} · {} {}", cal.month, cal.day, cal.weekday, cal.period, cal.weather_glyph);
    let g = ui.painter().layout_no_wrap(text.clone(), theme::bold(12.0), date_col);
    let w = (g.size().x + 22.0).max(120.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(format!("P4G Calendar — Wallpaper: {} (click to cycle)", custom.p4_wallpaper.label()));
    let h = theme::anim_bool(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.14);
    let fill = if h > 0.01 { Color32::from_rgb(43, 37, 19) } else { Color32::from_rgb(14, 12, 7) };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.5, accent), egui::StrokeKind::Inside);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, date_col);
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
    };
    let slide = slide.clamp(0.0, 1.0);
    let banner_h = 40.0;
    let banner_w = (screen.width() * 0.42).clamp(280.0, 460.0);
    let x = egui::lerp(screen.right() + 20.0..=screen.right() - banner_w - 22.0, slide);
    let r = Rect::from_min_size(pos2(x, screen.top() + 58.0), vec2(banner_w, banner_h));
    painter.rect_filled(r, CornerRadius::same(8), accent);
    painter.rect_stroke(r, CornerRadius::same(8), Stroke::new(2.0, Color32::from_rgb(14, 12, 7)), egui::StrokeKind::Inside);
    // Diagonal dark warning stripes on the left edge
    for i in 0..4 {
        let sx = r.left() + 10.0 + i as f32 * 14.0;
        painter.line_segment([pos2(sx, r.bottom() - 4.0), pos2(sx + 10.0, r.top() + 4.0)], Stroke::new(4.0, Color32::from_rgb(14, 12, 7)));
    }
    let msg = if custom.banner_title.is_empty() {
        "NOW PLAYING".to_owned()
    } else {
        format!("NOW PLAYING · {}", custom.banner_title)
    };
    let clip = painter.with_clip_rect(r.shrink2(vec2(68.0, 2.0)));
    clip.text(pos2(r.left() + 72.0, r.center().y), Align2::LEFT_CENTER, msg, theme::bold(14.0), Color32::from_rgb(14, 12, 7));
}

/// P4 Golden dialog-box nameplate perched on top of the player bar.
pub fn paint_p4_dialog_nameplate(painter: &Painter, bar: Rect, artist: &str, accent: Color32) {
    if artist.is_empty() || bar.width() < 280.0 {
        return;
    }
    painter.rect_stroke(bar, CornerRadius::same(18), Stroke::new(2.5, accent), egui::StrokeKind::Inside);
    let g = painter.layout_no_wrap(artist.to_owned(), theme::bold(11.5), Color32::from_rgb(14, 12, 7));
    let w = g.size().x.min(220.0) + 20.0;
    let tab = Rect::from_min_size(pos2(bar.left() + 18.0, bar.top() - 12.0), vec2(w, 20.0));
    painter.rect_filled(tab, CornerRadius::same(5), accent);
    painter.rect_stroke(tab, CornerRadius::same(5), Stroke::new(1.5, Color32::from_rgb(14, 12, 7)), egui::StrokeKind::Inside);
    let clip = painter.with_clip_rect(tab.shrink2(vec2(8.0, 0.0)));
    clip.text(pos2(tab.left() + 10.0, tab.center().y), Align2::LEFT_CENTER, artist, theme::bold(11.5), Color32::from_rgb(14, 12, 7));
}

/// Tarot / Arcana card gold frame rendered around album art in Now Playing when P4G Arcana frame is enabled.
pub fn paint_p4_arcana_card(painter: &Painter, cover_rect: Rect, track_id: &str, accent: Color32) {
    let (numeral, name) = arcana_for_track(track_id);
    let frame = cover_rect.expand(8.0);
    painter.rect_stroke(frame, CornerRadius::same(14), Stroke::new(2.5, accent), egui::StrokeKind::Outside);
    painter.rect_stroke(frame.expand(4.0), CornerRadius::same(16), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 248, 220, 140)), egui::StrokeKind::Outside);
    let label = format!("{numeral} · {name}");
    let g = painter.layout_no_wrap(label.clone(), theme::bold(11.0), Color32::from_rgb(14, 12, 7));
    let pill = Rect::from_center_size(pos2(frame.center().x, frame.bottom() + 2.0), vec2(g.size().x + 20.0, 20.0));
    painter.rect_filled(pill, CornerRadius::same(6), accent);
    painter.rect_stroke(pill, CornerRadius::same(6), Stroke::new(1.5, Color32::from_rgb(14, 12, 7)), egui::StrokeKind::Inside);
    painter.galley(pill.center() - g.size() / 2.0, g, Color32::from_rgb(14, 12, 7));
}

// ------------------------------------------------------------------ PioneerVFD Head Unit

/// Metallic or dark chrome Pioneer DEH-P7600MP head-unit surround + live OEL analyzer strip.
pub fn paint_vfd_faceplate(painter: &Painter, bar: Rect, custom: &ThemeCustom, accent: Color32) {
    let chrome = match custom.vfd_chrome {
        VfdChrome::Metallic => Color32::from_rgb(112, 118, 124),
        VfdChrome::Dark => Color32::from_rgb(30, 36, 44),
    };
    let bezel = match custom.vfd_chrome {
        VfdChrome::Metallic => Color32::from_rgb(176, 180, 186),
        VfdChrome::Dark => Color32::from_rgb(56, 66, 78),
    };
    painter.rect_stroke(bar, CornerRadius::ZERO, Stroke::new(3.0, chrome), egui::StrokeKind::Inside);
    painter.hline(bar.x_range(), bar.top() + 1.0, Stroke::new(1.5, bezel));
    painter.hline(bar.x_range(), bar.top() + 3.0, Stroke::new(1.5, accent));
    if custom.vfd_grid {
        let lcd = Rect::from_min_max(pos2(bar.left() + 6.0, bar.top() + 5.0), pos2(bar.right() - 6.0, bar.bottom() - 4.0));
        painter.rect_stroke(lcd, CornerRadius::same(3), Stroke::new(1.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 70)), egui::StrokeKind::Inside);
    }
}

/// Interactive Pioneer OEL mini display + ATT / DIM controls drawn neatly inside the bottom bar
/// when PioneerVFD skin is active and width permits. Returns `Some(new_att_muted)` if ATT toggled.
pub fn paint_vfd_bar_oel(ui: &mut Ui, bar: Rect, custom: &mut ThemeCustom, accent: Color32, audio: &AudioFeatures, now: f64, playing: bool) -> Option<bool> {
    if bar.width() < 780.0 {
        return None;
    }
    let mut toggled_att = None;
    let glow_mult = match custom.vfd_glow {
        VfdGlow::Off => 0.45,
        VfdGlow::Soft => 0.85,
        VfdGlow::Hard => 1.0,
    } * custom.vfd_dim;

    // Position the OEL display cleanly between song info and transport controls, or right-of-transport
    let oel_w = 138.0;
    let oel_h = 44.0;
    let oel_x = bar.center().x + 195.0;
    if oel_x + oel_w + 80.0 > bar.right() - 150.0 {
        return None;
    }
    let oel_rect = Rect::from_min_size(pos2(oel_x, bar.center().y - oel_h / 2.0 + 4.0), vec2(oel_w, oel_h));
    let oel_resp = ui.interact(oel_rect, egui::Id::unique("vfd-oel-click"), Sense::click());
    let oel_resp = oel_resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(format!("Pioneer OEL: {} (click to cycle)", custom.vfd_oel.label()));
    if oel_resp.clicked() {
        custom.vfd_oel = custom.vfd_oel.cycle();
    }

    let p = ui.painter();
    p.rect_filled(oel_rect, CornerRadius::same(3), Color32::from_rgb(2, 6, 12));
    p.rect_stroke(oel_rect, CornerRadius::same(3), Stroke::new(1.2, theme::with_alpha(accent, 0.7 * glow_mult)), egui::StrokeKind::Inside);

    let ph = theme::with_alpha(accent, glow_mult);
    let dim_ph = theme::with_alpha(accent, 0.25 * glow_mult);
    let t = now as f32;
    let level = if playing { audio.energy.max(audio.bass) } else { 0.05 };

    match custom.vfd_oel {
        VfdOelMode::Gauges => {
            for (i, val) in [if playing { audio.bass } else { 0.1 }, if playing { audio.mid.max(audio.treble) } else { 0.08 }].into_iter().enumerate() {
                let c = pos2(oel_rect.left() + 34.0 + i as f32 * 70.0, oel_rect.bottom() - 8.0);
                let r = 22.0;
                let mut arc = Vec::with_capacity(13);
                for k in 0..=12 {
                    let a = PI + (k as f32 / 12.0) * PI;
                    arc.push(pos2(c.x + a.cos() * r, c.y + a.sin() * r));
                }
                p.add(egui::Shape::line(arc, Stroke::new(1.4, dim_ph)));
                let needle_a = PI + (0.08 + val.clamp(0.0, 1.0) * 0.84) * PI;
                p.line_segment([c, pos2(c.x + needle_a.cos() * (r - 2.0), c.y + needle_a.sin() * (r - 2.0))], Stroke::new(2.0, ph));
                p.circle_filled(c, 2.5, ph);
            }
        }
        VfdOelMode::Spectrum => {
            let bars = 16;
            let bw = (oel_rect.width() - 12.0) / bars as f32;
            for b in 0..bars {
                let mag = if playing { audio.bands[(b * 2) % 32] } else { 0.06 };
                let h = (mag * (oel_rect.height() - 12.0)).max(2.0);
                let r = Rect::from_min_max(pos2(oel_rect.left() + 6.0 + b as f32 * bw + 1.0, oel_rect.bottom() - 5.0 - h), pos2(oel_rect.left() + 6.0 + (b + 1) as f32 * bw - 1.0, oel_rect.bottom() - 5.0));
                p.rect_filled(r, 0.5, ph);
            }
        }
        VfdOelMode::Field => {
            let pts: Vec<Pos2> = (0..=20)
                .map(|k| {
                    let u = k as f32 / 20.0;
                    let x = egui::lerp(oel_rect.left() + 4.0..=oel_rect.right() - 4.0, u);
                    let y = oel_rect.center().y + (u * TAU * 2.0 + t * (2.5 + level * 4.0)).sin() * (4.0 + level * 11.0);
                    pos2(x, y)
                })
                .collect();
            p.add(egui::Shape::line(pts, Stroke::new(1.8, ph)));
            // Dolphin jump arc silhouette!
            let jump_u = (t * 0.45) % 1.0;
            let jx = egui::lerp(oel_rect.left() + 14.0..=oel_rect.right() - 14.0, jump_u);
            let jy = oel_rect.center().y - (jump_u * PI).sin() * 14.0;
            p.circle_filled(pos2(jx, jy), 2.8, ph);
            p.circle_filled(pos2(jx - 3.5, jy + 1.5), 1.8, dim_ph);
        }
        VfdOelMode::Liquid => {
            for ring in 0..3 {
                let phase = ((t * (0.9 + level * 1.4) + ring as f32 * 0.33) % 1.0).clamp(0.0, 1.0);
                let r = phase * (oel_rect.height() * 0.55);
                p.circle_stroke(oel_rect.center(), r, Stroke::new(1.4, theme::with_alpha(accent, (1.0 - phase) * glow_mult)));
            }
        }
        VfdOelMode::Off => {
            p.text(oel_rect.center(), Align2::CENTER_CENTER, "PIONEER VFD", theme::bold(10.0), dim_ph);
        }
    }

    // Small ATT mute pill next to OEL
    let att_rect = Rect::from_min_size(pos2(oel_rect.right() + 6.0, oel_rect.top()), vec2(36.0, 20.0));
    let att_resp = ui.interact(att_rect, egui::Id::unique("vfd-att-btn"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("ATT (Attenuate / Mute)");
    let att_bg = if custom.vfd_att_muted { ph } else { Color32::from_rgb(6, 18, 30) };
    let att_fg = if custom.vfd_att_muted { Color32::from_rgb(2, 6, 12) } else { ph };
    ui.painter().rect_filled(att_rect, CornerRadius::same(2), att_bg);
    ui.painter().rect_stroke(att_rect, CornerRadius::same(2), Stroke::new(1.0, dim_ph), egui::StrokeKind::Inside);
    ui.painter().text(att_rect.center(), Align2::CENTER_CENTER, "ATT", theme::bold(9.5), att_fg);
    if att_resp.clicked() {
        toggled_att = Some(!custom.vfd_att_muted);
    }

    // Small mode badge below ATT
    let mode_rect = Rect::from_min_size(pos2(oel_rect.right() + 6.0, oel_rect.bottom() - 20.0), vec2(36.0, 20.0));
    ui.painter().rect_filled(mode_rect, CornerRadius::same(2), Color32::from_rgb(6, 18, 30));
    ui.painter().rect_stroke(mode_rect, CornerRadius::same(2), Stroke::new(1.0, dim_ph), egui::StrokeKind::Inside);
    ui.painter().text(mode_rect.center(), Align2::CENTER_CENTER, "EEQ", theme::bold(9.0), ph);

    toggled_att
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_defaults_and_roundtrips_theme_custom() {
        let c = ThemeCustom {
            p4_wallpaper: P4Wallpaper::MidnightChannel,
            vfd_tint: VfdTint::Amber,
            vfd_oel: VfdOelMode::Spectrum,
            scanlines: true,
            ..Default::default()
        };
        let loaded = ThemeCustom::load(Some(c.saved()));
        assert_eq!(loaded.p4_wallpaper, P4Wallpaper::MidnightChannel);
        assert_eq!(loaded.vfd_tint, VfdTint::Amber);
        assert_eq!(loaded.vfd_oel, VfdOelMode::Spectrum);
        assert!(loaded.scanlines);
    }
}
