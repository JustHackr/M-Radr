//! Interactive egui modal for editing a transition between two adjacent playlist tracks.

use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::audio::AudioCmd;
use crate::mix::{
    CurvePoint, FilterMode, MAX_EQ_DB, MAX_OVERLAP_MS, MIN_EQ_DB, MIN_OVERLAP_MS, MixPreset,
    TrackAudioMeta, TrackCurves, TrackTransition, harmonic_compatible,
};
use crate::model::Track;
use crate::theme::{self, icon};

use super::{Action, App, dialogs, notes, widgets};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CurveParam {
    Volume,
    LowEq,
    MidEq,
    HighEq,
    Filter,
}

impl CurveParam {
    const ALL: [Self; 5] = [Self::Volume, Self::LowEq, Self::MidEq, Self::HighEq, Self::Filter];

    fn label(self) -> &'static str {
        match self {
            Self::Volume => "Volume",
            Self::LowEq => "Low EQ",
            Self::MidEq => "Mid EQ",
            Self::HighEq => "High EQ",
            Self::Filter => "Filter Sweep",
        }
    }

    fn range(self) -> (f32, f32) {
        match self {
            Self::Volume => (0.0, 1.0),
            Self::LowEq | Self::MidEq | Self::HighEq => (MIN_EQ_DB, MAX_EQ_DB),
            Self::Filter => (0.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditTarget {
    Both,
    OutOnly,
    InOnly,
}

pub(super) struct TransitionEditor {
    pub(super) playlist_id: String,
    pub(super) index: usize,
    pub(super) from: Track,
    pub(super) to: Track,
    pub(super) transition: TrackTransition,
    param: CurveParam,
    target: EditTarget,
    dragging: Option<(bool, usize)>,
}

impl TransitionEditor {
    pub(super) fn new(
        playlist_id: String,
        index: usize,
        from: Track,
        to: Track,
        transition: TrackTransition,
    ) -> Self {
        Self {
            playlist_id,
            index,
            from,
            to,
            transition,
            param: CurveParam::Volume,
            target: EditTarget::Both,
            dragging: None,
        }
    }

    /// Draw the Transition Editor modal; returns `true` once dismissed.
    pub(super) fn show(&mut self, app: &mut App, ctx: &egui::Context) -> bool {
        let modal_id = egui::Id::unique(("mix-transition-editor", &self.playlist_id, self.index));
        widgets::modal_extras(ctx, modal_id);

        let accent = app.accent_color();
        let meta_a = app.mix_store.meta(&self.from.id).cloned();
        let meta_b = app.mix_store.meta(&self.to.id).cloned();
        let previewing = app.audio.status.previewing.load(std::sync::atomic::Ordering::Relaxed);
        let live_dur_s = app
            .current()
            .is_some_and(|t| t.id == self.from.id)
            .then(|| (app.audio.status.duration_ms.load(std::sync::atomic::Ordering::Relaxed) / 1000) as u32)
            .filter(|&d| d > 0);
        let dur_a_s = self.from.duration.filter(|&d| d > 0).or(live_dur_s).unwrap_or(240);
        let dur_b_s = self.to.duration.filter(|&d| d > 0).unwrap_or(240);
        let playhead_a_ms = app
            .current()
            .is_some_and(|t| t.id == self.from.id)
            .then(|| app.current_at().as_millis().min(u128::from(u32::MAX)) as u32);
        let playhead_b_ms = app
            .current()
            .is_some_and(|t| t.id == self.to.id)
            .then(|| app.current_at().as_millis().min(u128::from(u32::MAX)) as u32);

        let modal = egui::Modal::new(modal_id)
            .frame(notes::surface())
            .backdrop_color(theme::shade(0.6))
            .show(ctx, |ui| {
                let width = 700.0_f32.min(ctx.content_rect().width() - 48.0);
                ui.set_width(width);
                egui::Frame::new()
                    .inner_margin(egui::Margin { left: 24, right: 24, top: 22, bottom: 20 })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        let (changed, close, toggle_preview) = self.draw_body(
                            ui,
                            accent,
                            meta_a.as_ref(),
                            meta_b.as_ref(),
                            (dur_a_s, dur_b_s, playhead_a_ms, playhead_b_ms),
                            previewing,
                        );
                        (changed, close, toggle_preview)
                    })
                    .inner
            });

        let (changed, close_clicked, toggle_preview) = modal.inner;
        if changed {
            self.transition.sanitize();
            app.actions.push(Action::UpdateTransition {
                playlist_id: self.playlist_id.clone(),
                index: self.index,
                transition: self.transition.clone(),
            });
        }
        if toggle_preview {
            if previewing {
                app.audio.send(AudioCmd::EndPreview);
            } else {
                app.actions.push(Action::PreviewTransition {
                    from: self.from.clone(),
                    to: self.to.clone(),
                    transition: self.transition.clone(),
                });
            }
        }
        let dismissed = close_clicked || dialogs::dismissed(&modal);
        if dismissed && previewing {
            app.audio.send(AudioCmd::EndPreview);
        }
        dismissed
    }

    fn draw_body(
        &mut self,
        ui: &mut Ui,
        accent: Color32,
        meta_a: Option<&TrackAudioMeta>,
        meta_b: Option<&TrackAudioMeta>,
        cues: (u32, u32, Option<u32>, Option<u32>),
        previewing: bool,
    ) -> (bool, bool, bool) {
        let (dur_a_s, dur_b_s, playhead_a_ms, playhead_b_ms) = cues;
        let mut changed = false;
        let mut close = false;
        let mut toggle_preview = false;
        let out_color = Color32::from_rgb(245, 145, 86);
        let in_color = accent;

        // Title & track comparison row
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Edit Mix Transition").font(theme::bold(20.0)).color(theme::text()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::pill(ui, "Done", None, false).clicked() {
                    close = true;
                }
            });
        });

        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(&self.from.title).font(theme::semibold(13.5)).color(out_color));
            if let Some(m) = meta_a {
                let badge = format_meta_short(m);
                if !badge.is_empty() {
                    ui.label(egui::RichText::new(format!("({badge})")).font(theme::regular(12.0)).color(theme::text_dim()));
                }
            }
            ui.label(egui::RichText::new("→").font(theme::bold(14.0)).color(theme::text_dim()));
            ui.label(egui::RichText::new(&self.to.title).font(theme::semibold(13.5)).color(in_color));
            if let Some(m) = meta_b {
                let badge = format_meta_short(m);
                if !badge.is_empty() {
                    ui.label(egui::RichText::new(format!("({badge})")).font(theme::regular(12.0)).color(theme::text_dim()));
                }
            }
            if let (Some(a), Some(b)) = (meta_a, meta_b)
                && harmonic_compatible(a.camelot.as_deref(), b.camelot.as_deref())
            {
                ui.label(egui::RichText::new("• Harmonic match").font(theme::semibold(12.0)).color(accent));
            }
        });

        // Preset buttons + Overlap slider
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Preset:").font(theme::semibold(13.0)).color(theme::text_dim()));
            for preset in MixPreset::ALL {
                let active = self.transition.preset == preset;
                if widgets::pill(ui, preset.label(), None, active).clicked() {
                    self.transition.apply_preset(preset, meta_a, meta_b);
                    changed = true;
                }
            }
        });

        // Overlapping outro/intro window waveform + drag handle
        changed |= self.draw_overlap_window(ui, out_color, in_color, meta_a, meta_b);

        // Timing & Cue sliders (Overlap duration + Transition anywhere in Track A / Track B)
        let overlap_s = self.transition.overlap_ms as f32 / 1000.0;
        let max_a_s = (dur_a_s as f32 - overlap_s).max(1.0);
        let max_b_s = (dur_b_s as f32 - overlap_s).max(1.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            let mut ov_s = overlap_s;
            ui.label(egui::RichText::new("Overlap").font(theme::semibold(12.5)).color(theme::text_dim()));
            if ui
                .add(
                    egui::Slider::new(&mut ov_s, MIN_OVERLAP_MS as f32 / 1000.0..=MAX_OVERLAP_MS as f32 / 1000.0)
                        .suffix(" s")
                        .step_by(0.1),
                )
                .changed()
            {
                let prev_overlap = self.transition.overlap_ms;
                self.transition.overlap_ms = (ov_s * 1000.0).round() as u32;
                if self.transition.outro_cue_ms <= prev_overlap {
                    self.transition.outro_cue_ms = self.transition.overlap_ms;
                } else {
                    self.transition.outro_cue_ms = self.transition.outro_cue_ms.max(self.transition.overlap_ms);
                }
                changed = true;
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            ui.label(egui::RichText::new("Track A Out").font(theme::semibold(12.5)).color(out_color));
            let is_end = self.transition.out_start_ms.is_none();
            if widgets::pill(ui, "At Outro", None, is_end).clicked() {
                self.transition.out_start_ms = None;
                self.transition.outro_cue_ms = self.transition.overlap_ms;
                changed = true;
            }
            let mut out_s = self
                .transition
                .out_start_ms
                .map_or((dur_a_s as f32 - self.transition.outro_cue_ms as f32 / 1000.0).max(0.0), |ms| ms as f32 / 1000.0)
                .clamp(0.0, max_a_s);
            ui.spacing_mut().slider_width = 175.0;
            if ui
                .add(
                    egui::Slider::new(&mut out_s, 0.0..=max_a_s)
                        .step_by(0.5)
                        .custom_formatter(|v, _| super::fmt_time(v.max(0.0).round() as u32)),
                )
                .changed()
            {
                self.transition.out_start_ms = Some((out_s * 1000.0).round() as u32);
                changed = true;
            }
            if let Some(cur_ms) = playhead_a_ms
                && widgets::pill(ui, &format!("Use Now ({})", super::fmt_time(cur_ms / 1000)), None, false).clicked()
            {
                self.transition.out_start_ms = Some(cur_ms.min((max_a_s * 1000.0).round() as u32));
                changed = true;
            }

            ui.add_space(6.0);
            ui.label(egui::RichText::new("Track B In").font(theme::semibold(12.5)).color(in_color));
            let mut in_s = (self.transition.intro_cue_ms as f32 / 1000.0).clamp(0.0, max_b_s);
            if ui
                .add(
                    egui::Slider::new(&mut in_s, 0.0..=max_b_s)
                        .step_by(0.5)
                        .custom_formatter(|v, _| super::fmt_time(v.max(0.0).round() as u32)),
                )
                .changed()
            {
                self.transition.intro_cue_ms = (in_s * 1000.0).round() as u32;
                changed = true;
            }
            if self.transition.intro_cue_ms > 0 && widgets::pill(ui, "0:00", None, false).clicked() {
                self.transition.intro_cue_ms = 0;
                changed = true;
            }
            if let Some(cur_ms) = playhead_b_ms
                && widgets::pill(ui, &format!("Use Now ({})", super::fmt_time(cur_ms / 1000)), None, false).clicked()
            {
                self.transition.intro_cue_ms = cur_ms.min((max_b_s * 1000.0).round() as u32);
                changed = true;
            }
        });

        // Parameter tabs & Track focus selector
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for p in CurveParam::ALL {
                let on = self.param == p;
                if widgets::pill(ui, p.label(), None, on).clicked() {
                    self.param = p;
                    self.dragging = None;
                }
            }
            ui.add_space(10.0);
            for (t, label) in [(EditTarget::Both, "A+B"), (EditTarget::OutOnly, "A"), (EditTarget::InOnly, "B")] {
                if widgets::pill(ui, label, None, self.target == t).clicked() {
                    self.target = t;
                }
            }
        });

        if self.param == CurveParam::Filter {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Track A Filter:").font(theme::regular(12.5)).color(out_color));
                for mode in [FilterMode::Bypass, FilterMode::LowPass, FilterMode::HighPass] {
                    if widgets::pill(ui, mode.label(), None, self.transition.out_curves.filter_mode == mode).clicked() {
                        self.transition.out_curves.filter_mode = mode;
                        changed = true;
                    }
                }
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Track B Filter:").font(theme::regular(12.5)).color(in_color));
                for mode in [FilterMode::Bypass, FilterMode::LowPass, FilterMode::HighPass] {
                    if widgets::pill(ui, mode.label(), None, self.transition.in_curves.filter_mode == mode).clicked() {
                        self.transition.in_curves.filter_mode = mode;
                        changed = true;
                    }
                }
            });
        }

        // Interactive Curve Editor Canvas
        changed |= self.draw_curve_canvas(ui, out_color, in_color);

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Tip: Drag handles to sculpt curves, double-click a line to add a point, right-click an interior point to remove.")
                    .font(theme::regular(11.5))
                    .color(theme::text_faint()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let preview_label = if previewing { "Stop Preview" } else { "Preview Transition" };
                let preview_icon = if previewing { Some(icon::PAUSE) } else { Some(icon::PLAY) };
                if widgets::pill(ui, preview_label, preview_icon, true).clicked() {
                    toggle_preview = true;
                }
            });
        });

        (changed, close, toggle_preview)
    }

    fn draw_overlap_window(
        &mut self,
        ui: &mut Ui,
        out_color: Color32,
        in_color: Color32,
        meta_a: Option<&TrackAudioMeta>,
        meta_b: Option<&TrackAudioMeta>,
    ) -> bool {
        let mut changed = false;
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(width, 76.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, theme::corner(10.0), theme::glass(0.06));
        p.rect_stroke(rect, theme::corner(10.0), Stroke::new(1.0, theme::glass(0.10)), egui::StrokeKind::Inside);

        // Map a 24s window: [0..=24s] shows Track A tail fading out on top lane, Track B
        // entering from `overlap_start` on bottom lane.
        const SPAN_MS: f32 = 24_000.0;
        let overlap_frac = (self.transition.overlap_ms as f32 / SPAN_MS).clamp(0.04, 0.85);
        let center_x = rect.center().x;
        let overlap_w = (rect.width() - 28.0) * overlap_frac;
        let overlap_left = (center_x - overlap_w * 0.5).max(rect.left() + 14.0);
        let overlap_right = (center_x + overlap_w * 0.5).min(rect.right() - 14.0);

        let overlap_rect = Rect::from_min_max(pos2(overlap_left, rect.top() + 4.0), pos2(overlap_right, rect.bottom() - 4.0));
        p.rect_filled(overlap_rect, 4.0, theme::with_alpha(in_color, 0.08));

        // Top lane: Track A (left edge to overlap_right)
        let lane_a = Rect::from_min_max(pos2(rect.left() + 14.0, rect.top() + 10.0), pos2(overlap_right, rect.center().y - 3.0));
        paint_env_bars(p, lane_a, meta_a.map(|m| m.outro_env.as_slice()).unwrap_or(&[]), out_color, true);
        let a_lbl = match self.transition.out_start_ms {
            Some(ms) => format!("Track A Out @ {}", super::fmt_time(ms / 1000)),
            None => format!("Track A Outro (-{:.1}s)", self.transition.outro_cue_ms as f32 / 1000.0),
        };
        p.text(pos2(lane_a.left() + 4.0, lane_a.top() + 1.0), Align2::LEFT_TOP, a_lbl, theme::semibold(10.5), out_color);

        // Bottom lane: Track B (overlap_left to right edge)
        let lane_b = Rect::from_min_max(pos2(overlap_left, rect.center().y + 3.0), pos2(rect.right() - 14.0, rect.bottom() - 10.0));
        paint_env_bars(p, lane_b, meta_b.map(|m| m.intro_env.as_slice()).unwrap_or(&[]), in_color, false);
        let b_lbl = if self.transition.intro_cue_ms > 0 {
            format!("Track B In @ {}", super::fmt_time(self.transition.intro_cue_ms / 1000))
        } else {
            "Track B Intro (0:00)".to_owned()
        };
        p.text(pos2(lane_b.right() - 4.0, lane_b.bottom() - 1.0), Align2::RIGHT_BOTTOM, b_lbl, theme::semibold(10.5), in_color);

        // Interactive right-edge drag handle for overlap duration
        let handle_rect = Rect::from_center_size(pos2(overlap_right, rect.center().y), vec2(14.0, rect.height() - 10.0));
        let handle_resp = ui
            .interact(handle_rect, ui.scope_id().with("overlap-handle"), Sense::drag())
            .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        let h_color = if handle_resp.hovered() || handle_resp.dragged() { Color32::WHITE } else { in_color };
        p.vline(overlap_right, rect.top() + 6.0..=rect.bottom() - 6.0, Stroke::new(2.0, h_color));
        p.rect_filled(Rect::from_center_size(pos2(overlap_right, rect.center().y), vec2(8.0, 22.0)), 4.0, h_color);

        if handle_resp.dragged() {
            let half = (ui.input(|i| i.pointer.interact_pos()).map_or(overlap_right, |pt| pt.x) - overlap_left).clamp(16.0, rect.width() - 28.0);
            let new_ms = ((half / (rect.width() - 28.0)) * SPAN_MS).round() as u32;
            self.transition.overlap_ms = new_ms.clamp(MIN_OVERLAP_MS, MAX_OVERLAP_MS);
            self.transition.outro_cue_ms = self.transition.outro_cue_ms.max(self.transition.overlap_ms);
            changed = true;
        }
        changed
    }

    fn draw_curve_canvas(&mut self, ui: &mut Ui, out_color: Color32, in_color: Color32) -> bool {
        let mut changed = false;
        let width = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 168.0), Sense::click_and_drag());
        let canvas = rect.shrink2(vec2(14.0, 14.0));
        let p = ui.painter();

        p.rect_filled(rect, theme::corner(10.0), theme::glass(0.06));
        p.rect_stroke(rect, theme::corner(10.0), Stroke::new(1.0, theme::glass(0.10)), egui::StrokeKind::Inside);

        let (min_v, max_v) = self.param.range();
        for step in 0..=4 {
            let frac = step as f32 / 4.0;
            let y = egui::lerp(canvas.bottom()..=canvas.top(), frac);
            p.hline(canvas.x_range(), y, Stroke::new(1.0, theme::glass(0.08)));
            let val = min_v + (max_v - min_v) * frac;
            let txt = match self.param {
                CurveParam::Volume => format!("{:.0}%", val * 100.0),
                CurveParam::LowEq | CurveParam::MidEq | CurveParam::HighEq => format!("{val:+.0} dB"),
                CurveParam::Filter => {
                    let hz = crate::mix::cutoff_hz_from_norm(val);
                    if hz >= 1000.0 { format!("{:.1}k", hz / 1000.0) } else { format!("{hz:.0}") }
                }
            };
            p.text(pos2(canvas.left() + 2.0, y), Align2::LEFT_CENTER, txt, theme::regular(10.0), theme::text_faint());
        }

        let to_screen = |pt: CurvePoint| -> Pos2 {
            let x = egui::lerp(canvas.left()..=canvas.right(), pt.t.clamp(0.0, 1.0));
            let u = ((pt.value - min_v) / (max_v - min_v)).clamp(0.0, 1.0);
            let y = egui::lerp(canvas.bottom()..=canvas.top(), u);
            pos2(x, y)
        };
        let from_screen = |pos: Pos2| -> CurvePoint {
            let t = ((pos.x - canvas.left()) / canvas.width().max(1.0)).clamp(0.0, 1.0);
            let u = ((canvas.bottom() - pos.y) / canvas.height().max(1.0)).clamp(0.0, 1.0);
            CurvePoint::new(t, min_v + u * (max_v - min_v))
        };

        // Paint curves
        if self.target != EditTarget::InOnly {
            let pts = curve_mut(&mut self.transition.out_curves, self.param);
            paint_curve(p, pts, &to_screen, out_color);
        }
        if self.target != EditTarget::OutOnly {
            let pts = curve_mut(&mut self.transition.in_curves, self.param);
            paint_curve(p, pts, &to_screen, in_color);
        }

        // Pointer interactions (drag handle, double-click add, right-click delete)
        let pointer_pos = ui.input(|i| i.pointer.interact_pos());
        if resp.drag_started()
            && let Some(pos) = pointer_pos
        {
            self.dragging = self.hit_test_point(pos, &to_screen);
        }
        if resp.dragged()
            && let (Some((is_out, idx)), Some(pos)) = (self.dragging, pointer_pos)
        {
            let curves = if is_out { &mut self.transition.out_curves } else { &mut self.transition.in_curves };
            let pts = curve_mut(curves, self.param);
            if idx < pts.len() {
                let last = pts.len() - 1;
                let mut np = from_screen(pos);
                if idx == 0 {
                    np.t = 0.0;
                } else if idx == last {
                    np.t = 1.0;
                } else {
                    let lo = pts[idx - 1].t + 0.01;
                    let hi = pts[idx + 1].t - 0.01;
                    np.t = np.t.clamp(lo, hi.max(lo));
                }
                pts[idx] = np;
                changed = true;
            }
        }
        if resp.drag_stopped() {
            self.dragging = None;
        }

        if resp.double_clicked()
            && let Some(pos) = pointer_pos
        {
            let is_out = match self.target {
                EditTarget::OutOnly => true,
                EditTarget::InOnly => false,
                EditTarget::Both => {
                    let np = from_screen(pos);
                    let d_out = (crate::mix::eval_curve(curve_mut(&mut self.transition.out_curves, self.param), np.t, min_v) - np.value).abs();
                    let d_in = (crate::mix::eval_curve(curve_mut(&mut self.transition.in_curves, self.param), np.t, min_v) - np.value).abs();
                    d_out <= d_in
                }
            };
            let curves = if is_out { &mut self.transition.out_curves } else { &mut self.transition.in_curves };
            let pts = curve_mut(curves, self.param);
            let mut np = from_screen(pos);
            np.t = np.t.clamp(0.02, 0.98);
            pts.push(np);
            pts.sort_by(|a, b| a.t.total_cmp(&b.t));
            changed = true;
        }

        if resp.secondary_clicked()
            && let Some(pos) = pointer_pos
            && let Some((is_out, idx)) = self.hit_test_point(pos, &to_screen)
        {
            let curves = if is_out { &mut self.transition.out_curves } else { &mut self.transition.in_curves };
            let pts = curve_mut(curves, self.param);
            if idx > 0 && idx + 1 < pts.len() {
                pts.remove(idx);
                changed = true;
            }
        }

        changed
    }

    fn hit_test_point(&self, pos: Pos2, to_screen: &dyn Fn(CurvePoint) -> Pos2) -> Option<(bool, usize)> {
        let mut best: Option<(bool, usize, f32)> = None;
        let check = |is_out: bool, pts: &[CurvePoint], best: &mut Option<(bool, usize, f32)>| {
            for (i, pt) in pts.iter().enumerate() {
                let d = to_screen(*pt).distance(pos);
                if d <= 14.0 && best.is_none_or(|(_, _, prev)| d < prev) {
                    *best = Some((is_out, i, d));
                }
            }
        };
        if self.target != EditTarget::InOnly {
            check(true, curve_ref(&self.transition.out_curves, self.param), &mut best);
        }
        if self.target != EditTarget::OutOnly {
            check(false, curve_ref(&self.transition.in_curves, self.param), &mut best);
        }
        best.map(|(out, idx, _)| (out, idx))
    }
}

fn curve_ref(curves: &TrackCurves, param: CurveParam) -> &[CurvePoint] {
    match param {
        CurveParam::Volume => &curves.volume,
        CurveParam::LowEq => &curves.eq_low,
        CurveParam::MidEq => &curves.eq_mid,
        CurveParam::HighEq => &curves.eq_high,
        CurveParam::Filter => &curves.filter_cutoff,
    }
}

fn curve_mut(curves: &mut TrackCurves, param: CurveParam) -> &mut Vec<CurvePoint> {
    match param {
        CurveParam::Volume => &mut curves.volume,
        CurveParam::LowEq => &mut curves.eq_low,
        CurveParam::MidEq => &mut curves.eq_mid,
        CurveParam::HighEq => &mut curves.eq_high,
        CurveParam::Filter => &mut curves.filter_cutoff,
    }
}

fn paint_curve(painter: &egui::Painter, pts: &[CurvePoint], to_screen: &dyn Fn(CurvePoint) -> Pos2, color: Color32) {
    if pts.is_empty() {
        return;
    }
    let screen_pts: Vec<Pos2> = pts.iter().map(|p| to_screen(*p)).collect();
    if screen_pts.len() >= 2 {
        painter.add(egui::Shape::line(screen_pts.clone(), Stroke::new(2.2, color)));
    }
    for sp in screen_pts {
        painter.circle_filled(sp, 5.0, color);
        painter.circle_stroke(sp, 5.0, Stroke::new(1.5, Color32::WHITE));
    }
}

fn paint_env_bars(painter: &egui::Painter, rect: Rect, env: &[f32], color: Color32, fade_out: bool) {
    let n = 36usize;
    let bar_w = (rect.width() / n as f32).max(2.0);
    for i in 0..n {
        let u = i as f32 / (n - 1).max(1) as f32;
        let amp = if env.is_empty() {
            let ripple = (u * 17.0).sin().abs() * 0.35 + 0.35;
            if fade_out { ripple * (1.0 - u * 0.45) } else { ripple * (0.55 + u * 0.45) }
        } else {
            let idx = (i * env.len() / n).min(env.len() - 1);
            env[idx].clamp(0.15, 1.0)
        };
        let h = rect.height() * amp;
        let x = rect.left() + i as f32 * bar_w;
        let bar = Rect::from_min_size(pos2(x + 1.0, rect.center().y - h * 0.5), vec2((bar_w - 2.0).max(1.0), h));
        painter.rect_filled(bar, 1.5, theme::with_alpha(color, 0.55));
    }
}

fn format_meta_short(m: &TrackAudioMeta) -> String {
    match (m.bpm, m.camelot.as_deref().or(m.key.as_deref())) {
        (Some(bpm), Some(k)) => format!("{bpm:.0} BPM • {k}"),
        (Some(bpm), None) => format!("{bpm:.0} BPM"),
        (None, Some(k)) => k.to_owned(),
        (None, None) => String::new(),
    }
}
