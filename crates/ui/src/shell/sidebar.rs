//! The sidebar (spec §2.3): New Tunnel, five nav rows, then the coffee card, the network meter and
//! the version row pushed to the bottom.

use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Panel, Rect, Role, Sense, Ui, Vec2,
    WidgetInfo, vec2,
};

use super::{COFFEE_URL, open};
use crate::i18n::Key;
use crate::theme::fonts::{Weight, coffee, mono, ui as ui_font};
use crate::theme::{self, HAIRLINE, accent, radius};
use crate::widgets::art::{self, Glyph, Picture};
use crate::widgets::{Button, card, count_pill, ease, meter, mix, rich, spec_edge, tag};
use crate::{Cx, Screen};

pub fn show(ui: &mut Ui, screen: Screen, cx: &mut Cx<'_>) {
    Panel::bottom("sidebar-foot")
        .frame(Frame::NONE)
        .show_separator_line(false)
        .resizable(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 16.0;
            if !cx.shell.embed {
                coffee_card(ui, cx);
            }
            capacity(ui, cx);
            version(ui, cx);
        });

    ui.spacing_mut().item_spacing.y = 16.0;
    let new_tunnel = cx.shell.t(Key::NewTunnel);
    let button = Button {
        width: Some(ui.available_width()),
        padding: vec2(9.0, 9.0),
        font: ui_font(13.0, Weight::Semibold),
        plus: true,
        ..Button::green(&new_tunnel)
    }
    .show(ui);
    if button.clicked() {
        cx.go(Screen::NewTunnel);
    }

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for row in Screen::NAV {
            nav_row(ui, row, row == screen, cx);
        }
    });
}

fn nav_row(ui: &mut Ui, row: Screen, active: bool, cx: &mut Cx<'_>) {
    let t = theme::tokens(ui.ctx());
    let (key, glyph) = match row {
        Screen::Tunnels => (Key::NavTunnels, Glyph::Tunnels),
        Screen::Inspector => (Key::NavInspector, Glyph::Inspector),
        Screen::Nodes => (Key::NavNodes, Glyph::Nodes),
        Screen::History => (Key::NavHistory, Glyph::History),
        Screen::Settings | Screen::NewTunnel => (Key::NavSettings, Glyph::Settings),
    };
    let label = cx.shell.t(key);
    // Exactly three rows carry a count (spec §2.3).
    let count = match row {
        Screen::Tunnels => Some(cx.shell.rows.len().to_string()),
        Screen::Inspector => Some(cx.shell.exchanges.len().to_string()),
        Screen::Nodes => Some(
            cx.shell
                .capacity
                .as_ref()
                .map_or_else(|| "—".to_owned(), |c| c.nodes_online.to_string()),
        ),
        _ => None,
    };

    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 29.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, active, &label));
    tag(&response, &format!("screen:{}", row.id()));
    let hover = ease(ui, response.id, response.hovered(), 0.2);
    let corner = CornerRadius::same(radius::SM);
    if active {
        ui.painter().rect_filled(rect, corner, t.selected);
        ui.painter().rect_stroke(
            rect,
            corner,
            egui::Stroke::new(HAIRLINE, t.selected_ring),
            egui::StrokeKind::Inside,
        );
        spec_edge(ui, rect, radius::SM, t.selected_spec);
    }
    let ink = if active {
        t.text
    } else {
        mix(t.muted, t.hover_text, hover)
    };
    let glyph_center = rect.left_center() + vec2(10.0 + 8.0, 0.0);
    art::glyph(
        ui.painter(),
        glyph_center,
        12.0,
        glyph,
        ink.gamma_multiply(0.85),
    );
    let galley = ui
        .painter()
        .layout_no_wrap(label, ui_font(13.0, Weight::Medium), ink);
    ui.painter().galley(
        rect.left_center() + vec2(10.0 + 16.0 + 10.0, -galley.size().y / 2.0),
        galley,
        ink,
    );

    if let Some(count) = count {
        let pill = Rect::from_min_max(rect.center_top(), rect.right_bottom() - vec2(10.0, 0.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(pill)
                .layout(Layout::right_to_left(Align::Center)),
        );
        let response = count_pill(&mut child, &count, &t);
        tag(&response, &format!("nav-count:{}", row.id()));
    }
    if response.clicked() {
        cx.go(row);
    }
}

fn coffee_card(ui: &mut Ui, cx: &Cx<'_>) {
    let title = cx.shell.t(Key::CoffeeTitle);
    let ink = accent::COFFEE_INK;
    let id = ui.make_persistent_id("coffee");
    let lift = ease(
        ui,
        id,
        ui.ctx().read_response(id).is_some_and(|r| r.hovered()),
        0.2,
    );
    let inner = Frame::new()
        .fill(accent::YELLOW)
        .corner_radius(CornerRadius::same(radius::LG))
        .inner_margin(Margin::same(13))
        .shadow(egui::Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(255, 221, 0, 128),
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 9.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 9.0;
                let (cup, _) = ui.allocate_exact_size(vec2(14.0, 20.0), Sense::hover());
                art::picture(ui.ctx(), ui.painter(), cup, Picture::Coffee);
                ui.label(rich(&title, coffee(21.0), ink));
            });
            ui.label(rich(
                cx.shell.t(Key::CoffeeBody),
                ui_font(10.5, Weight::Regular),
                ink.gamma_multiply(0.7),
            ));
            ui.label(rich(
                cx.shell.t(Key::CoffeeCta),
                ui_font(10.5, Weight::Bold),
                ink.gamma_multiply(0.85),
            ));
        });
    let rect = inner.response.rect.translate(vec2(0.0, -2.0 * lift));
    spec_edge(ui, rect, radius::LG, Color32::from_white_alpha(128));
    let response = ui.interact(inner.response.rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Link, true, &title));
    if response.clicked() {
        open(ui, COFFEE_URL);
    }
}

fn capacity(ui: &mut Ui, cx: &Cx<'_>) {
    let t = theme::tokens(ui.ctx());
    let label = cx.shell.t(Key::NetworkCapacity);
    // Known iff both numbers are present and the total is above zero (spec §2.3).
    let known = cx
        .shell
        .capacity
        .as_ref()
        .filter(|c| c.max_active_tunnels > 0);
    card(ui, Margin::same(12), false, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 9.0;
        // The count first, from the right, so a long title (vi) wraps in what is left.
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                let value = known.map_or_else(
                    || "—".to_owned(),
                    |c| {
                        cx.shell.text(
                            Key::SlotsCount,
                            &[
                                ("used", c.active_tunnels.to_string()),
                                ("total", c.max_active_tunnels.to_string()),
                            ],
                        )
                    },
                );
                ui.label(rich(value, mono(11.0, Weight::Semibold), t.text));
                ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                    ui.add(
                        egui::Label::new(rich(&label, ui_font(11.0, Weight::Medium), t.muted))
                            .wrap(),
                    );
                });
            });
        });
        meter(
            ui,
            known.map(|c| c.active_tunnels as f32 / c.max_active_tunnels as f32),
            &label,
        );
        ui.label(rich(
            cx.shell.t(Key::NetworkNote),
            ui_font(10.5, Weight::Regular),
            t.muted,
        ));
    });
}

fn version(ui: &mut Ui, cx: &Cx<'_>) {
    let t = theme::tokens(ui.ctx());
    ui.horizontal(|ui| {
        ui.add_space(2.0);
        ui.spacing_mut().item_spacing.x = 9.0;
        let (logo, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
        art::picture(ui.ctx(), ui.painter(), logo, Picture::logo(t.dark));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(rich(
                format!("{} {}", cx.shell.t(Key::Version), crate::VERSION),
                ui_font(11.5, Weight::Medium),
                t.text,
            ));
            update_status(ui, cx, t.muted);
        });
    });
}

/// The line under the version: what the updater is doing (ADR-0082).
fn update_status(ui: &mut Ui, cx: &Cx<'_>, muted: Color32) {
    use crate::update::Status;
    let font = ui_font(10.5, Weight::Regular);
    let said = |key, version: &str| cx.shell.text(key, &[("version", version.to_owned())]);
    match &cx.shell.update {
        Status::Off => {
            ui.label(rich("—", font, muted))
                .on_hover_text(cx.shell.t(Key::UpdateStatusUnknown));
        }
        Status::Failed => {
            ui.label(rich("—", font, muted))
                .on_hover_text(cx.shell.t(Key::UpdateFailed));
        }
        Status::UpToDate => {
            ui.label(rich(cx.shell.t(Key::UpdateUpToDate), font, muted));
        }
        Status::Downloading { version } => {
            ui.label(rich(said(Key::UpdateDownloading, version), font, muted));
        }
        Status::Ready { version } => {
            ui.label(rich(said(Key::UpdateWaiting, version), font, muted));
        }
        Status::Installing { version } => {
            ui.label(rich(said(Key::UpdateInstalling, version), font, muted));
        }
        Status::Managed { version } => {
            ui.label(rich(said(Key::UpdateManaged, version), font, muted))
                .on_hover_text(cx.shell.t(Key::UpdateManagedHow));
        }
        Status::Manual { version, page } => {
            let link = ui.add(
                egui::Label::new(rich(
                    said(Key::UpdateManual, version),
                    font,
                    crate::theme::tokens(ui.ctx()).ink(accent::BLUE),
                ))
                .sense(Sense::click()),
            );
            if link
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                open(ui, page);
            }
        }
    }
}
