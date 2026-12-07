//! The shared controls (spec §1.6, §3). Each paints from [`Tokens`] and reports itself to AccessKit
//! with a role and a label, which is what both screen readers and the kittest suites find it by.

pub mod art;

use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Margin, Rect, Response, RichText, Role, Sense,
    Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::theme::fonts::{Weight, mono, ui as ui_font};
use crate::theme::{self, HAIRLINE, Tokens, accent, radius};

/// Gives `response` a stable AccessKit author id — the old app's `data-*` test hooks (spec §6.2):
/// `screen:<id>`, `nav-count:<id>`, `action:start-tunnel`, …
pub fn tag(response: &Response, id: &str) {
    response
        .ctx
        .accesskit_node_builder(response.id, |node| node.set_author_id(id.to_owned()));
}

/// `text` in `font` and `color`.
pub fn rich(text: impl Into<String>, font: FontId, color: Color32) -> RichText {
    RichText::new(text).font(font).color(color)
}

/// How far along a hover or toggle transition is, 0–1. Snaps under reduced motion (spec §1.8).
pub fn ease(ui: &Ui, id: egui::Id, on: bool, seconds: f32) -> f32 {
    let time = if theme::reduced_motion(ui.ctx()) {
        0.0
    } else {
        seconds
    };
    ui.ctx().animate_bool_with_time(id, on, time)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// The 10.5/590 uppercase section label.
pub fn eyebrow(ui: &mut Ui, text: &str) -> Response {
    let t = theme::tokens(ui.ctx());
    ui.label(
        rich(
            text.to_uppercase(),
            ui_font(10.5, Weight::Semibold),
            t.muted,
        )
        .extra_letter_spacing(10.5 * 0.07),
    )
}

/// The card recipe: radius 14, hairline, `card` fill, the specular top edge, and (unless `flat`) the
/// card shadow. `flat` is for the old surfaces whose shadow class resolved to nothing (spec §9 item 12).
pub fn card<R>(
    ui: &mut Ui,
    margin: Margin,
    flat: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let t = theme::tokens(ui.ctx());
    let mut frame = Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(HAIRLINE, t.hair))
        .corner_radius(CornerRadius::same(radius::LG))
        .inner_margin(margin);
    if !flat {
        frame = frame.shadow(egui::Shadow {
            offset: [0, 1],
            blur: 3,
            spread: 0,
            color: Color32::from_black_alpha(36),
        });
    }
    let inner = frame.show(ui, add);
    spec_edge(ui, inner.response.rect, radius::LG, t.spec);
    inner
}

/// The 0.5pt specular line along the inside top edge.
pub fn spec_edge(ui: &Ui, rect: Rect, corner: u8, color: Color32) {
    let inset = f32::from(corner).min(rect.width() / 2.0);
    let y = rect.top() + HAIRLINE;
    ui.painter().line_segment(
        [pos2(rect.left() + inset, y), pos2(rect.right() - inset, y)],
        Stroke::new(HAIRLINE, color),
    );
}

/// What a [`button`] looks like.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Look {
    /// Hairline, `chip` fill, hover fill + spec. `danger` hovers red (Stop).
    Chip { danger: bool },
    /// The vertical green gradient with white ink and the green glow (Start, New Tunnel).
    Green,
    /// No surface: a text button (Skip, Reopen).
    Text(Color32),
}

/// A button painted to a recipe. `width` of `None` sizes to the label.
pub struct Button<'a> {
    pub label: &'a str,
    pub font: FontId,
    pub look: Look,
    pub padding: Vec2,
    pub corner: u8,
    pub enabled: bool,
    pub width: Option<f32>,
    pub plus: bool,
    /// Overrides the label's colour (the Stop button's `text` ink).
    pub ink: Option<Color32>,
    pub tooltip: Option<&'a str>,
}

impl<'a> Button<'a> {
    pub fn chip(label: &'a str) -> Self {
        Button {
            label,
            font: ui_font(12.0, Weight::Medium),
            look: Look::Chip { danger: false },
            padding: vec2(14.0, 7.0),
            corner: radius::SM,
            enabled: true,
            width: None,
            plus: false,
            ink: None,
            tooltip: None,
        }
    }

    pub fn green(label: &'a str) -> Self {
        Button {
            look: Look::Green,
            corner: radius::MD,
            padding: vec2(16.0, 8.0),
            font: ui_font(14.0, Weight::Medium),
            ..Button::chip(label)
        }
    }

    pub fn text(label: &'a str, color: Color32) -> Self {
        Button {
            look: Look::Text(color),
            padding: vec2(4.0, 4.0),
            ..Button::chip(label)
        }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let t = theme::tokens(ui.ctx());
        let galley = ui.painter().layout_no_wrap(
            self.label.to_owned(),
            self.font.clone(),
            Color32::PLACEHOLDER,
        );
        let icon = if self.plus { 15.0 + 7.0 } else { 0.0 };
        let natural = galley.size() + vec2(icon, 0.0) + self.padding * 2.0;
        let size = vec2(self.width.unwrap_or(natural.x), natural.y);
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(size, sense);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, self.enabled, self.label));
        if let Some(tip) = self.tooltip {
            response = response.on_hover_text(tip);
        }
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let hover = ease(ui, response.id, self.enabled && response.hovered(), 0.18);
        let corner = CornerRadius::same(self.corner);
        let opacity = if self.enabled { 1.0 } else { 0.4 };
        let mut painter = ui.painter().clone();
        painter.multiply_opacity(opacity);
        let mut ink = match self.look {
            Look::Chip { danger: true } => mix(t.text, t.hover_danger_text, hover),
            Look::Chip { danger: false } => mix(t.muted, t.hover_text, hover),
            Look::Green => accent::ON_ACCENT,
            Look::Text(color) => color,
        };
        if let Some(over) = self.ink {
            ink = if matches!(self.look, Look::Chip { danger: true }) {
                mix(over, t.hover_danger_text, hover)
            } else {
                over
            };
        }
        match self.look {
            Look::Chip { danger } => {
                let hovered_fill = if danger { t.hover_danger } else { t.hover_fill };
                painter.rect_filled(rect, corner, mix(t.chip, hovered_fill, hover));
                painter.rect_stroke(
                    rect,
                    corner,
                    Stroke::new(HAIRLINE, t.hair),
                    StrokeKind::Inside,
                );
                if hover > 0.0 {
                    spec_edge(
                        ui,
                        rect,
                        self.corner.min(9),
                        t.hover_spec.gamma_multiply(hover),
                    );
                }
            }
            Look::Green => {
                theme::drop_shadow(
                    &painter,
                    rect,
                    self.corner,
                    4.0,
                    14.0,
                    0.0,
                    Color32::from_rgba_unmultiplied(40, 184, 76, 120),
                );
                theme::gradient(
                    ui.ctx(),
                    &painter,
                    rect,
                    self.corner,
                    accent::GREEN_HI,
                    accent::GREEN_LO,
                    true,
                );
                painter.line_segment(
                    [
                        pos2(rect.left() + f32::from(self.corner), rect.top() + 1.0),
                        pos2(rect.right() - f32::from(self.corner), rect.top() + 1.0),
                    ],
                    Stroke::new(1.0, Color32::from_white_alpha(82)),
                );
                if hover > 0.0 {
                    painter.rect_filled(
                        rect,
                        corner,
                        Color32::from_black_alpha((hover * 20.0) as u8),
                    );
                }
            }
            Look::Text(_) => {}
        }
        let content = vec2(galley.size().x + icon, galley.size().y);
        let start = rect.center() - content / 2.0;
        if self.plus {
            art::plus(
                &painter,
                Rect::from_min_size(
                    pos2(start.x, rect.center().y - 7.5 - 1.0),
                    Vec2::splat(15.0),
                ),
                ink,
            );
        }
        painter.galley(pos2(start.x + icon, start.y), galley, ink);
        response
    }
}

/// The 38×22 switch (spec §3.2): green when on, `track` when off, a white knob in both themes.
pub fn switch(ui: &mut Ui, on: bool, enabled: bool, label: &str) -> Response {
    let t = theme::tokens(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(
        vec2(38.0, 22.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, on, label));
    let k = ease(ui, response.id, on, 0.26);
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(radius::PILL),
        mix(t.track, accent::GREEN, k),
    );
    let knob = Rect::from_min_size(rect.min + vec2(2.0 + 16.0 * k, 2.0), Vec2::splat(18.0));
    theme::drop_shadow(
        painter,
        knob,
        radius::PILL,
        1.0,
        3.0,
        0.0,
        Color32::from_black_alpha(71),
    );
    painter.circle_filled(knob.center(), 9.0, accent::ON_ACCENT);
    response
}

/// A pill segmented control (radio group). Returns the index clicked this frame.
pub fn segmented(
    ui: &mut Ui,
    labels: &[&str],
    selected: usize,
    font: FontId,
    padding: Vec2,
    bordered: bool,
) -> Option<usize> {
    let t = theme::tokens(ui.ctx());
    let mut clicked = None;
    let frame = Frame::new()
        .fill(t.seg)
        .corner_radius(CornerRadius::same(radius::PILL))
        .inner_margin(Margin::same(2))
        .stroke(if bordered {
            Stroke::new(HAIRLINE, t.hair)
        } else {
            Stroke::NONE
        });
    frame.show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.horizontal(|ui| {
            for (i, label) in labels.iter().enumerate() {
                let galley = ui.painter().layout_no_wrap(
                    (*label).to_owned(),
                    font.clone(),
                    Color32::PLACEHOLDER,
                );
                let (rect, response) =
                    ui.allocate_exact_size(galley.size() + padding * 2.0, Sense::click());
                let on = i == selected;
                response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, *label));
                let k = ease(ui, response.id, on, 0.22);
                if k > 0.0 {
                    let corner = CornerRadius::same(radius::PILL);
                    theme::drop_shadow(
                        ui.painter(),
                        rect,
                        radius::PILL,
                        1.0,
                        3.0,
                        0.0,
                        Color32::from_black_alpha((k * 60.0) as u8),
                    );
                    ui.painter()
                        .rect_filled(rect, corner, t.seg_on.gamma_multiply(k));
                }
                let ink = if on {
                    t.text
                } else if response.hovered() {
                    t.hover_text
                } else {
                    t.muted
                };
                ui.painter()
                    .galley(rect.center() - galley.size() / 2.0, galley, ink);
                if response.clicked() {
                    clicked = Some(i);
                }
            }
        });
    });
    clicked
}

/// The 5pt capacity meter (spec §2.3): `None` draws an empty track, never a guessed bar.
pub fn meter(ui: &mut Ui, fraction: Option<f32>, label: &str) -> Response {
    let t = theme::tokens(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 5.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, label));
    let corner = CornerRadius::same(3);
    ui.painter().rect_filled(rect, corner, t.chip);
    let target = fraction.unwrap_or(0.0).clamp(0.0, 1.0);
    let time = if theme::reduced_motion(ui.ctx()) {
        0.0
    } else {
        0.4
    };
    let k = ui.ctx().animate_value_with_time(response.id, target, time);
    if k > 0.0 {
        let fill = Rect::from_min_size(rect.min, vec2(rect.width() * k, rect.height()));
        theme::gradient(
            ui.ctx(),
            ui.painter(),
            fill,
            3,
            accent::GREEN_HI,
            accent::GREEN_LO,
            false,
        );
    }
    response
}

/// A status dot, with an optional halo; `pulse` breathes it (`np-pulse`) unless motion is reduced.
pub fn dot(ui: &Ui, center: egui::Pos2, diameter: f32, color: Color32, halo: bool, pulse: bool) {
    let painter = ui.painter();
    let mut alpha = 1.0;
    let mut scale = 1.0;
    if pulse && !theme::reduced_motion(ui.ctx()) {
        let phase = (ui.input(|i| i.time) % 2.0) as f32 / 2.0;
        let k = (phase * std::f32::consts::TAU).cos() * 0.5 + 0.5; // 1 → 0 → 1 over 2s
        alpha = 0.3 + 0.7 * k;
        scale = 0.75 + 0.25 * k;
        ui.ctx().request_repaint();
    }
    if halo {
        painter.circle_filled(center, diameter * 1.4, color.gamma_multiply(0.18 * alpha));
    }
    painter.circle_filled(center, diameter / 2.0 * scale, color.gamma_multiply(alpha));
}

/// A small count capsule (the sidebar's `nav-count`).
pub fn count_pill(ui: &mut Ui, text: &str, t: &Tokens) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), mono(10.0, Weight::Regular), t.muted);
    let (rect, response) = ui.allocate_exact_size(
        vec2(galley.size().x + 12.0, galley.size().y + 2.0),
        Sense::hover(),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius::PILL), t.chip);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, t.muted);
    response
}

/// Text centred in `rect`.
pub fn centered_text(ui: &Ui, rect: Rect, text: &str, font: FontId, color: Color32) {
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, color);
}

/// The field surface (spec §3.2, §3.6): radius 10, hairline, `field` fill and its soft inner top
/// shadow. `add` returns whether something inside has keyboard focus; if so the border turns green
/// and the 3.5pt focus ring is drawn (spec §1.6).
pub fn field_frame<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> (R, bool)) -> R {
    let t = theme::tokens(ui.ctx());
    let corner = CornerRadius::same(radius::FIELD);
    let inner = Frame::new()
        .fill(t.field)
        .corner_radius(corner)
        .show(ui, add);
    let rect = inner.response.rect;
    let (value, focused) = inner.inner;
    let painter = ui.painter();
    // The inset: a 2pt band of `field_inset` under the top edge.
    painter.rect_filled(
        Rect::from_min_size(
            rect.min + vec2(f32::from(radius::FIELD) / 2.0, 0.5),
            vec2(rect.width() - f32::from(radius::FIELD), 2.0),
        ),
        CornerRadius::same(1),
        t.field_inset,
    );
    let border = if focused { accent::GREEN } else { t.hair };
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(HAIRLINE, border),
        StrokeKind::Inside,
    );
    if focused {
        painter.rect_stroke(
            rect,
            corner,
            Stroke::new(3.5, theme::FOCUS_RING),
            StrokeKind::Outside,
        );
    }
    value
}

/// A borderless single-line input for use inside [`field_frame`], tagged `id` for the tests (spec
/// §6.2: `port`, `subdomain`, `backend`, `registry`). `width` of `None` fills the row.
pub fn input(
    ui: &mut Ui,
    text: &mut String,
    id: &str,
    hint: &str,
    font: FontId,
    padding: Vec2,
    width: Option<f32>,
) -> Response {
    let t = theme::tokens(ui.ctx());
    let edit = egui::TextEdit::singleline(text)
        .id_salt(id)
        .frame(Frame::NONE.inner_margin(Margin::symmetric(padding.x as i8, padding.y as i8)))
        .hint_text(RichText::new(hint).font(font.clone()).color(t.placeholder))
        .font(font)
        .text_color(t.text)
        .desired_width(width.unwrap_or(f32::INFINITY));
    let response = ui.add(edit);
    tag(&response, id);
    response
}
