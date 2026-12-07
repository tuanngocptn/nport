//! "Move NPort to Applications?" — offered at launch when the app runs from its disk image or a
//! translocated copy, where it can neither update itself nor launch at login. Drawn in onboarding's
//! floating panel. Move copies it and starts the copy, which closes this window; Not now hides it
//! until the next launch.

use egui::{Align, Context, Id, Layout, Modal};

use super::onboarding::{INNER_WIDTH, logo, panel};
use crate::backend::Request;
use crate::i18n::Key;
use crate::theme::fonts::{Weight, ui as ui_font};
use crate::theme::{self, accent};
use crate::widgets::{Button, rich, tag};
use crate::{Cx, Moving};

pub fn show(ctx: &Context, cx: &mut Cx<'_>) {
    let t = theme::tokens(ctx);
    let mut next = None;
    let modal = Modal::new(Id::unique("nport-move-offer"))
        .backdrop_color(t.sheet)
        .frame(panel(&t))
        .show(ctx, |ui| {
            ui.set_width(INNER_WIDTH);
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(4.0);
                logo(ui, t.dark, t.popover, t.card, t.rim);
                ui.add_space(24.0);
                ui.label(
                    rich(
                        cx.shell.t(Key::MoveTitle),
                        ui_font(22.0, Weight::Semibold),
                        t.text,
                    )
                    .extra_letter_spacing(-0.5),
                );
                ui.add_space(10.0);
                ui.label(rich(
                    cx.shell.t(Key::MoveBody),
                    ui_font(13.5, Weight::Regular),
                    t.muted,
                ));
                ui.add_space(28.0);

                let working = cx.shell.moving == Moving::Working;
                let label = cx.shell.t(if working {
                    Key::MoveWorking
                } else {
                    Key::MoveCta
                });
                let mv = ui
                    .add_enabled_ui(!working, |ui| {
                        Button {
                            width: Some(INNER_WIDTH),
                            padding: egui::vec2(16.0, 11.0),
                            ..Button::green(&label)
                        }
                        .show(ui)
                    })
                    .inner;
                tag(&mv, "move:go");
                if mv.clicked() && !working {
                    next = Some(Moving::Working);
                }
                if cx.shell.moving == Moving::Failed {
                    ui.add_space(10.0);
                    ui.label(rich(
                        cx.shell.t(Key::MoveFailed),
                        ui_font(11.5, Weight::Regular),
                        accent::RED,
                    ));
                }
                ui.add_space(14.0);

                let later_label = cx.shell.t(Key::MoveLater);
                let later = Button {
                    font: ui_font(12.0, Weight::Medium),
                    ..Button::text(&later_label, t.muted)
                }
                .show(ui);
                tag(&later, "move:later");
                if later.clicked() && !working {
                    next = Some(Moving::No);
                }
            });
        });
    tag(&modal.response, "move:overlay");
    if let Some(next) = next {
        cx.shell.moving = next;
        if next == Moving::Working {
            cx.send(Request::MoveToApplications);
        }
    }
}
