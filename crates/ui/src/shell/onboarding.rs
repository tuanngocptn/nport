//! The first-run overlay (spec §2.8). It covers the whole window and blocks everything behind it;
//! the card and Skip both dismiss it at once and write the marker in the background.

use egui::{
    Align, Color32, Context, CornerRadius, Frame, Id, Layout, Margin, Modal, Sense, Stroke, Vec2,
};

use crate::Cx;
use crate::backend::Request;
use crate::i18n::Key;
use crate::theme::fonts::{Weight, ui as ui_font};
use crate::theme::{self, accent, radius};
use crate::widgets::art::{self, Picture};
use crate::widgets::{Button, ease, rich, tag};

pub fn show(ctx: &Context, cx: &mut Cx<'_>) {
    let t = theme::tokens(ctx);
    let mut dismiss = false;
    let modal = Modal::new(Id::unique("nport-onboarding"))
        .backdrop_color(t.sheet)
        .frame(Frame::NONE)
        .show(ctx, |ui| {
            ui.set_max_width(520.0);
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = 14.0;
                let (logo, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                ring(ui, logo);
                art::picture(ui.ctx(), ui.painter(), logo, Picture::logo(t.dark));
                ui.label(
                    rich(
                        cx.shell.t(Key::OnboardHeadline),
                        ui_font(30.0, Weight::Semibold),
                        t.text,
                    )
                    .extra_letter_spacing(-0.9),
                );
                ui.label(rich(
                    cx.shell.t(Key::OnboardBody),
                    ui_font(14.0, Weight::Regular),
                    t.muted,
                ));
                ui.add_space(18.0);

                let title = cx.shell.t(Key::OnboardCard);
                let id = ui.make_persistent_id("onboard-card");
                let hovered = ui.ctx().read_response(id).is_some_and(|r| r.hovered());
                let k = ease(ui, id, hovered, 0.22);
                let inner = Frame::new()
                    .fill(accent::GREEN.gamma_multiply(0.12 + 0.08 * k))
                    .stroke(Stroke::new(0.5, accent::GREEN.gamma_multiply(0.5)))
                    .corner_radius(CornerRadius::same(radius::PANEL))
                    .inner_margin(Margin::same(20))
                    .show(ui, |ui| {
                        ui.set_width(303.0 - 40.0);
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.spacing_mut().item_spacing.y = 7.0;
                            ui.label(rich(&title, ui_font(14.0, Weight::Semibold), t.text));
                            ui.label(rich(
                                cx.shell.t(Key::OnboardCardNote),
                                ui_font(12.0, Weight::Regular),
                                t.muted,
                            ));
                        });
                    });
                let card = ui.interact(inner.response.rect, id, Sense::click());
                card.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &title));
                if card.clicked() {
                    dismiss = true;
                }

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

/// `np-ring`: a green ring growing 0 → 16pt and fading out, every 2.4s.
fn ring(ui: &egui::Ui, logo: egui::Rect) {
    if theme::reduced_motion(ui.ctx()) {
        return;
    }
    let phase = (ui.input(|i| i.time) % 2.4) as f32 / 2.4;
    let grow = 16.0 * (1.0 - (1.0 - phase).powi(2));
    let color = Color32::from_rgba_unmultiplied(48, 209, 88, ((1.0 - phase) * 128.0) as u8);
    ui.painter().rect_stroke(
        logo.expand(grow / 2.0),
        CornerRadius::same(radius::LG),
        Stroke::new(grow, color),
        egui::StrokeKind::Outside,
    );
    ui.ctx().request_repaint();
}
