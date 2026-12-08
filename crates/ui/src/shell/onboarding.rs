//! The first-run overlay (spec §2.8). It covers the whole window and blocks everything behind it;
//! Start and Skip both dismiss it at once and write the marker in the background.

use egui::{
    Align, Color32, Context, CornerRadius, Frame, Id, Layout, Margin, Modal, Sense, Stroke, Vec2,
};

use crate::Cx;
use crate::backend::Request;
use crate::i18n::Key;
use crate::theme::fonts::{Weight, ui as ui_font};
use crate::theme::{self, HAIRLINE, accent, radius};
use crate::widgets::art::{self, Picture};
use crate::widgets::{Button, rich, tag};

const PANEL_WIDTH: f32 = 420.0;
const PADDING: i8 = 36;

/// The floating panel both overlays draw in: onboarding and the "Move to Applications" offer.
pub(super) fn panel(t: &theme::Tokens) -> Frame {
    Frame::new()
        .fill(t.popover)
        .stroke(Stroke::new(HAIRLINE, t.popover_edge))
        .corner_radius(CornerRadius::same(radius::SHEET))
        .inner_margin(Margin::same(PADDING))
        .shadow(egui::Shadow {
            offset: [0, 24],
            blur: 64,
            spread: 0,
            color: Color32::from_black_alpha(if t.dark { 140 } else { 40 }),
        })
}

/// The panel's width inside its padding.
pub(super) const INNER_WIDTH: f32 = PANEL_WIDTH - 2.0 * PADDING as f32;

pub fn show(ctx: &Context, cx: &mut Cx<'_>) {
    let t = theme::tokens(ctx);
    let mut dismiss = false;
    let modal = Modal::new(Id::unique("nport-onboarding"))
        .backdrop_color(t.sheet)
        .frame(panel(&t))
        .show(ctx, |ui| {
            let inner = INNER_WIDTH;
            ui.set_width(inner);
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(4.0);
                logo(ui, t.dark, t.popover, t.card, t.rim);
                ui.add_space(24.0);
                ui.label(
                    rich(
                        cx.shell.t(Key::OnboardHeadline),
                        ui_font(24.0, Weight::Semibold),
                        t.text,
                    )
                    .extra_letter_spacing(-0.6),
                );
                ui.add_space(10.0);
                ui.label(rich(
                    cx.shell.t(Key::OnboardBody),
                    ui_font(13.5, Weight::Regular),
                    t.muted,
                ));
                ui.add_space(28.0);

                let start_label = cx.shell.t(Key::OnboardCard);
                let start = Button {
                    width: Some(inner),
                    padding: egui::vec2(16.0, 11.0),
                    ..Button::green(&start_label)
                }
                .show(ui);
                tag(&start, "onboarding:start");
                if start.clicked() {
                    dismiss = true;
                }
                ui.add_space(10.0);
                ui.label(rich(
                    cx.shell.t(Key::OnboardCardNote),
                    ui_font(11.5, Weight::Regular),
                    t.muted,
                ));
                ui.add_space(14.0);

                let skip_label = cx.shell.t(Key::OnboardSkip);
                let skip = Button {
                    font: ui_font(12.0, Weight::Medium),
                    ..Button::text(&skip_label, t.muted)
                }
                .show(ui);
                tag(&skip, "onboarding:skip");
                if skip.clicked() {
                    dismiss = true;
                }
            });
        });
    tag(&modal.response, "onboarding:overlay");
    if dismiss {
        cx.shell.onboarding = false;
        cx.send(Request::FinishOnboarding);
    }
}

/// The mark on a 64pt glass tile with a soft green glow and the `np-ring` pulse.
pub(super) fn logo(ui: &mut egui::Ui, dark: bool, base: Color32, fill: Color32, rim: Color32) {
    let (tile, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
    let painter = ui.painter();
    let glow = if dark { 70 } else { 50 };
    theme::drop_shadow(
        painter,
        tile,
        radius::XL,
        6.0,
        36.0,
        0.0,
        Color32::from_rgba_unmultiplied(48, 209, 88, glow),
    );
    ring(ui, tile);
    let corner = CornerRadius::same(radius::XL);
    // `card` is translucent; the opaque base keeps the glow from showing through the tile.
    painter.rect_filled(tile, corner, base);
    painter.rect_filled(tile, corner, fill);
    painter.rect_stroke(
        tile,
        corner,
        Stroke::new(HAIRLINE, rim),
        egui::StrokeKind::Inside,
    );
    let mark = egui::Rect::from_center_size(tile.center(), Vec2::splat(38.0));
    art::picture(ui.ctx(), painter, mark, Picture::logo(dark));
}

/// `np-ring`: a hairline green ring drifting 0 → 14pt out and fading, every 2.4s.
fn ring(ui: &egui::Ui, tile: egui::Rect) {
    if theme::reduced_motion(ui.ctx()) {
        return;
    }
    let phase = (ui.input(|i| i.time) % 2.4) as f32 / 2.4;
    let grow = 14.0 * (1.0 - (1.0 - phase).powi(2));
    let color = accent::GREEN.gamma_multiply((1.0 - phase) * 0.6);
    ui.painter().rect_stroke(
        tile.expand(grow),
        CornerRadius::same(radius::XL + grow as u8),
        Stroke::new(1.5, color),
        egui::StrokeKind::Outside,
    );
    ui.ctx().request_repaint();
}
