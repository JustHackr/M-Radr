//! Phone layout: safe areas, larger touch targets, and a bottom tab bar.
//! Desktop keeps its sidebar; this only runs on Android/iOS or a narrow preview window.

use egui::{Sense, Ui, vec2};

use super::widgets::{icon_at, named};
use super::{Action, App, LibTab, Page};
use crate::theme::{self, icon};

/// Bottom tab bar height, before the home-indicator inset.
pub const NAV_H: f32 = 56.0;

/// Phone chrome: always on a phone build, and on a desktop window narrower than the
/// desktop minimum so a resized preview still gets the compact layout.
pub fn active(ctx: &egui::Context) -> bool {
    crate::platform::mobile() || ctx.content_rect().width() < 700.0
}

/// Finger-sized controls. Desktop spacing is left alone.
pub fn apply_touch(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style.spacing.interact_size = vec2(44.0, 44.0);
        style.spacing.button_padding = vec2(10.0, 8.0);
        style.spacing.icon_spacing = 8.0;
        style.spacing.item_spacing = vec2(10.0, 8.0);
    });
}

/// Status bar / notch at the top, home indicator at the bottom, in points.
pub fn insets(ctx: &egui::Context) -> (f32, f32, f32, f32) {
    let (left, right, top, bottom) = safe_area(ctx);
    let top = if top > 0.0 { top } else if crate::platform::mobile() { 28.0 } else { 0.0 };
    let bottom = if bottom > 0.0 { bottom } else if crate::platform::mobile() { 16.0 } else { 0.0 };
    (left, right, top, bottom)
}

fn safe_area(ctx: &egui::Context) -> (f32, f32, f32, f32) {
    ctx.input(|i| {
        i.raw.safe_area_insets.map(|s| (s.0.left, s.0.right, s.0.top, s.0.bottom)).unwrap_or((0.0, 0.0, 0.0, 0.0))
    })
}

/// Home, Explore, Library, Search, Settings.
pub fn nav(app: &mut App, ui: &mut Ui) {
    let page = app.page.clone();
    let accent = app.accent_color();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let w = ui.available_width() / 5.0;
        tab(app, ui, w, Tab { glyph: icon::HOUSE, label: crate::tr!("settings-home"), page: Page::Home, on: matches!(page, Page::Home | Page::ListenAgain(_)), accent });
        tab(app, ui, w, Tab { glyph: icon::COMPASS, label: crate::tr!("nav-explore"), page: Page::Explore, on: matches!(page, Page::Explore | Page::NewReleases | Page::Mood(_)), accent });
        tab(app, ui, w, Tab { glyph: icon::LIBRARY, label: crate::tr!("nav-library"), page: Page::Library(LibTab::Playlists), on: matches!(page, Page::Library(_)), accent });
        tab(app, ui, w, Tab { glyph: icon::SEARCH, label: crate::tr!("nav-search"), page: Page::Search(String::new()), on: matches!(page, Page::Search(_)), accent });
        tab(app, ui, w, Tab { glyph: icon::SETTINGS, label: crate::tr!("settings-title"), page: Page::Settings, on: page == Page::Settings, accent });
    });
}

struct Tab {
    glyph: char,
    label: &'static str,
    page: Page,
    on: bool,
    accent: egui::Color32,
}

fn tab(app: &mut App, ui: &mut Ui, width: f32, tab: Tab) {
    let Tab { glyph, label, page, on, accent } = tab;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, NAV_H), Sense::click());
    let resp = named(resp, label).on_hover_cursor(egui::CursorIcon::PointingHand);
    let color = if on { accent } else { theme::text_dim() };
    icon_at(ui, rect.center() - vec2(0.0, 8.0), glyph, 22.0, color);
    ui.painter().text(rect.center() + vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(11.0), color);
    if resp.clicked() {
        app.actions.push(Action::Go(page));
    }
}
