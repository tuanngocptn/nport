//! Tunnels (spec §3.1): the error banner, one card per row, the dashed slot and the three stats.
//! The rows live in the shell; this screen only remembers which Copy pills say "Copied" and which
//! Stop buttons are waiting for their `Stopped` event.

use std::collections::{HashMap, HashSet};

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{
    Align, Color32, CornerRadius, Frame, Label, Layout, Margin, Pos2, Rect, Role, Sense, Shape,
    Stroke, Ui, WidgetInfo, pos2, vec2,
};

use crate::backend::{Msg, TunnelEvent};
use crate::format::{group, local_zone, now_ms};
use crate::i18n::Key;
use crate::shell::open;
use crate::state::new_tunnel::forward_target;
use crate::state::stats::{
    edge_regions, free_slots, lease_fraction, median_latency, requests_today, shows_slot, time_left,
};
use crate::state::tunnels::{CONNECTIONS, Row, Status};
use crate::theme::fonts::{Weight, mono, ui as ui_font};
use crate::theme::{self, HAIRLINE, Tokens, accent, radius};
use crate::widgets::art::{self, Glyph};
use crate::widgets::{Button, Look, card, dot, ease, mix, rich, spec_edge, tag};
use crate::{Cx, Screen};

/// How long a Copy pill says "Copied" (spec §3.1).
const COPIED_FOR: f64 = 1.4;

#[derive(Debug, Default)]
pub struct State {
    /// Subdomain → when its URL was copied (egui time, seconds).
    copied: HashMap<String, f64>,
    /// Stop was clicked; the row stays until its `Stopped` event.
    stopping: HashSet<String>,
    /// Each card body's height last frame, to centre the dot and buttons on it.
    heights: HashMap<String, f32>,
}

impl State {
    pub fn open(_cx: &mut Cx<'_>) -> State {
        State::default()
    }

    pub fn on_msg(&mut self, msg: &Msg, _cx: &mut Cx<'_>) {
        match msg {
            Msg::Event {
                subdomain,
                event: TunnelEvent::Stopped { .. },
            } => {
                self.stopping.remove(subdomain);
            }
            // The failure names no tunnel; every waiting Stop becomes clickable again.
            Msg::StopFailed(_) => self.stopping.clear(),
            _ => {}
        }
    }

    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx<'_>) {
        let t = theme::tokens(ui.ctx());
        let now = now_ms();
        super::scroll_body(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 16.0;
            if let Some(code) = cx.shell.tunnels_error {
                super::error_card(ui, cx.shell.lang, code);
            }
            let rows = cx.shell.rows.clone();
            if !rows.is_empty() {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 12.0;
                    for row in &rows {
                        self.card(ui, cx, row, now, &t);
                    }
                });
            }
            let total = cx
                .shell
                .limits
                .as_ref()
                .map(|l| l.max_concurrent_per_source);
            let free = free_slots(total, rows.len());
            if shows_slot(free) {
                dashed_slot(ui, cx, rows.is_empty(), free.zip(total), &t);
            }
            stats(ui, cx, now, &t);
        });
    }

    fn card(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, row: &Row, now: i64, t: &Tokens) {
        let inner = Frame::new()
            .fill(t.card)
            .stroke(Stroke::new(HAIRLINE, t.hair))
            .corner_radius(CornerRadius::same(radius::PANEL))
            .shadow(egui::Shadow {
                offset: [0, 1],
                blur: 3,
                spread: 0,
                color: Color32::from_black_alpha(36),
            })
            .inner_margin(Margin::symmetric(18, 17))
            .show(ui, |ui| {
                // Centring needs a bounded height: the body's, as last measured (it wraps).
                let height = self.heights.get(&row.subdomain).copied().unwrap_or(42.0);
                let size = vec2(ui.available_width(), height);
                ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    self.actions(ui, cx, row, t);
                    ui.add_space(8.0);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 16.0;
                        status_dot(ui, cx, row.status);
                        let body = ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 7.0;
                            self.url_row(ui, cx, row, t);
                            meta_row(ui, cx, row, now, t);
                            if let Some(message) = &row.message {
                                operator_message(ui, message, t);
                            }
                        });
                        let measured = body.response.rect.height();
                        if (measured - height).abs() > 0.5 {
                            self.heights.insert(row.subdomain.clone(), measured);
                            ui.ctx().request_discard("tunnel card height");
                        }
                    });
                });
            });
        let rect = inner.response.rect;
        spec_edge(ui, rect, radius::PANEL, t.spec);
        let duration = cx.shell.limits.as_ref().map(|l| l.tunnel_duration_ms);
        if let Some(fraction) = lease_fraction(row.expires_at, now, duration) {
            let time = if theme::reduced_motion(ui.ctx()) {
                0.0
            } else {
                1.0
            };
            let id = egui::Id::unique(("lease", &row.subdomain));
            let k = ui.ctx().animate_value_with_time(id, fraction, time);
            lease_bar(ui, rect, k, t);
        }
    }

    fn url_row(&mut self, ui: &mut Ui, cx: &Cx<'_>, row: &Row, t: &Tokens) {
        let elapsed = self
            .copied
            .get(&row.subdomain)
            .map(|at| ui.input(|i| i.time) - at);
        let copied = elapsed.is_some_and(|e| e < COPIED_FOR);
        if let Some(e) = elapsed.filter(|_| copied) {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(COPIED_FOR - e));
        }
        // egui's clipboard has no failure signal, so `selectIt` is never needed here.
        let pill = cx.shell.t(if copied { Key::Copied } else { Key::Copy });
        let pill_font = ui_font(10.5, Weight::Medium);
        let pill_width = ui
            .painter()
            .layout_no_wrap(pill.clone(), pill_font.clone(), t.muted)
            .size()
            .x
            + 20.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let max = (ui.available_width() - pill_width - 10.0).max(40.0);
            let link = ui
                .scope(|ui| {
                    ui.set_max_width(max);
                    ui.add(
                        Label::new(
                            rich(&row.url, mono(15.0, Weight::Numeric), t.text)
                                .extra_letter_spacing(-0.3),
                        )
                        .truncate()
                        .sense(Sense::click()),
                    )
                })
                .inner;
            link.widget_info(|| WidgetInfo::labeled(Role::Link, true, &row.url));
            if link.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                let r = link.rect;
                ui.painter().line_segment(
                    [r.left_bottom(), r.right_bottom()],
                    Stroke::new(1.0, t.text),
                );
            }
            if link.clicked() {
                open(ui, &row.url);
            }
            let copy = Button {
                font: pill_font,
                padding: vec2(10.0, 4.0),
                corner: radius::PILL,
                ..Button::chip(&pill)
            }
            .show(ui);
            if copy.clicked() {
                ui.ctx().copy_text(row.url.clone());
                self.copied
                    .insert(row.subdomain.clone(), ui.input(|i| i.time));
            }
        });
    }

    fn actions(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, row: &Row, t: &Tokens) {
        let stopping = row.status == Status::Stopping || self.stopping.contains(&row.subdomain);
        let label = cx.shell.t(if stopping { Key::Stopping } else { Key::Stop });
        let stop = Button {
            look: Look::Chip { danger: true },
            ink: Some(t.text),
            enabled: !stopping,
            ..Button::chip(&label)
        }
        .show(ui);
        tag(&stop, &format!("action:stop-{}", row.subdomain));
        if stop.clicked() {
            self.stopping.insert(row.subdomain.clone());
            cx.send(crate::backend::Request::StopTunnel {
                subdomain: row.subdomain.clone(),
            });
        }
        let inspect_label = cx.shell.t(Key::Inspect);
        if Button::chip(&inspect_label).show(ui).clicked() {
            cx.go(Screen::Inspector);
        }
    }
}

/// Starting and stopping are `idle`; live is green with its halo; degraded is the old app's yellow
/// with the orange warn halo (spec §9 item 11).
fn status_dot(ui: &mut Ui, cx: &Cx<'_>, status: Status) {
    let t = theme::tokens(ui.ctx());
    let key = match status {
        Status::Starting => Key::StatusStarting,
        Status::Live => Key::StatusLive,
        Status::Degraded => Key::StatusDegraded,
        Status::Stopping => Key::StatusStopping,
    };
    let (rect, response) = ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
    let label = cx.shell.t(key);
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &label));
    let c = rect.center();
    match status {
        Status::Live => dot(ui, c, 9.0, accent::GREEN, true, true),
        Status::Degraded => {
            ui.painter()
                .circle_filled(c, 9.0 * 1.4, accent::ORANGE.gamma_multiply(0.18));
            dot(ui, c, 9.0, accent::YELLOW, false, false);
        }
        Status::Starting | Status::Stopping => dot(ui, c, 9.0, t.idle, false, false),
    }
}

fn meta_row(ui: &mut Ui, cx: &Cx<'_>, row: &Row, now: i64, t: &Tokens) {
    let font = mono(11.5, Weight::Regular);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(14.0, 4.0);
        ui.label(rich(
            forward_target(row.local_host.as_deref(), row.local_port),
            font.clone(),
            t.muted,
        ));
        if let Some(colo) = &row.colo {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let (rect, _) = ui.allocate_exact_size(vec2(11.0, 11.0), Sense::hover());
                art::glyph(ui.painter(), rect.center(), 11.0, Glyph::Nodes, t.muted);
                ui.label(rich(colo, font.clone(), t.muted))
            })
            .response
            .on_hover_text(cx.shell.t(Key::EdgeLocation));
        }
        ui.label(rich(
            cx.shell.text(
                Key::Connections,
                &[
                    ("up", row.connections_up.to_string()),
                    ("total", CONNECTIONS.to_string()),
                ],
            ),
            font.clone(),
            t.muted,
        ));
        // `0` is a node with no time limit (ADR-0110).
        let left = match time_left(row.expires_at, now) {
            _ if row.expires_at == 0 => cx.shell.t(Key::NoTimeLimit),
            Some(time) => cx.shell.text(Key::TimeLeft, &[("time", time)]),
            None => cx.shell.t(Key::Expired),
        };
        ui.label(rich(left, font, t.muted));
    });
}

/// The node operator's line for its users (ADR-0114), wrapped, in quotes so it reads as theirs.
pub(super) fn operator_message(ui: &mut Ui, message: &str, t: &Tokens) {
    let label = ui.add(Label::new(rich(
        format!("“{message}”"),
        ui_font(11.5, Weight::Regular),
        t.muted,
    )));
    tag(&label, "operator-message");
}

/// The 3pt rail along the card's bottom edge, following its rounded corners, filled `fraction` of
/// the way with the `rail-fill` gradient.
fn lease_bar(ui: &Ui, card: Rect, fraction: f32, t: &Tokens) {
    let band = Rect::from_min_max(pos2(card.left(), card.bottom() - 3.0), card.right_bottom());
    let end = band.left() + band.width() * fraction;
    let painter = ui.painter();
    painter.add(band_mesh(
        band,
        f32::from(radius::PANEL),
        band.right(),
        |_| t.rail,
    ));
    if fraction > 0.0 {
        let from = Color32::from_rgba_unmultiplied(48, 209, 88, 102);
        painter.add(band_mesh(band, f32::from(radius::PANEL), end, |x| {
            mix(
                from,
                accent::GREEN,
                (x - band.left()) / (end - band.left()).max(1.0),
            )
        }));
    }
}

/// A horizontal band at the bottom of a card with corner radius `r`, cut at `end`, as a mesh whose
/// colour is a function of x. The band is convex, so a fan of quads row by row covers it.
fn band_mesh(band: Rect, r: f32, end: f32, color: impl Fn(f32) -> Color32) -> Shape {
    const ROWS: usize = 4;
    let inset = |y: f32| {
        let dy = y - (band.bottom() - r);
        if dy <= 0.0 {
            0.0
        } else {
            r - (r * r - dy * dy).max(0.0).sqrt()
        }
    };
    let mut mesh = Mesh::default();
    for i in 0..=ROWS {
        let y = band.top() + band.height() * i as f32 / ROWS as f32;
        let left = band.left() + inset(y);
        let right = (band.right() - inset(y)).min(end).max(left);
        for x in [left, right] {
            mesh.vertices.push(Vertex {
                pos: Pos2::new(x, y),
                uv: WHITE_UV,
                color: color(x),
            });
        }
        if i > 0 {
            let b = (i * 2) as u32;
            mesh.add_triangle(b - 2, b - 1, b);
            mesh.add_triangle(b - 1, b + 1, b);
        }
    }
    Shape::mesh(mesh)
}

/// The dashed "start a tunnel" button (spec §3.1); `slots` is `(free, total)` when known.
fn dashed_slot(ui: &mut Ui, cx: &mut Cx<'_>, first: bool, slots: Option<(u64, u64)>, t: &Tokens) {
    let title = cx.shell.t(if first {
        Key::StartFirstTunnel
    } else {
        Key::StartAnotherTunnel
    });
    let sub = match slots {
        Some((free, total)) => cx.shell.text(
            Key::SlotsRemaining,
            &[("free", free.to_string()), ("total", total.to_string())],
        ),
        None => cx.shell.t(Key::PortNameGo),
    };
    let title_galley =
        ui.painter()
            .layout_no_wrap(title.clone(), ui_font(13.0, Weight::Medium), t.text);
    let sub_galley = ui
        .painter()
        .layout_no_wrap(sub.clone(), mono(11.5, Weight::Regular), t.muted);
    let height = 24.0 * 2.0 + title_galley.size().y + 5.0 + sub_galley.size().y;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{title} {sub}")));
    // Both lines also reach the tree as text, so a reader (and the tests) find either one alone.
    let mut text = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(24.0)));
    text.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.add(Label::new(rich(&title, ui_font(13.0, Weight::Medium), t.text)).selectable(false));
        ui.add(Label::new(rich(&sub, mono(11.5, Weight::Regular), t.muted)).selectable(false));
    });
    let hover = ease(ui, response.id, response.hovered(), 0.22);
    let r = f32::from(radius::PANEL);
    if hover > 0.0 {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(radius::PANEL),
            t.hover_dash_fill.gamma_multiply(hover),
        );
        if let Some(spec) = t.hover_row_spec {
            spec_edge(ui, rect, radius::PANEL, spec.gamma_multiply(hover));
        }
    }
    let border = mix(t.dash, t.hover_dash, hover);
    ui.painter().extend(Shape::dashed_line(
        &rounded_outline(rect.shrink(HAIRLINE / 2.0), r),
        Stroke::new(HAIRLINE, border),
        4.0,
        3.0,
    ));
    if response.clicked() {
        cx.go(Screen::NewTunnel);
    }
}

/// A closed rounded-rect outline as points, for dashing.
fn rounded_outline(rect: Rect, r: f32) -> Vec<Pos2> {
    use std::f32::consts::FRAC_PI_2;
    let centers = [
        (rect.right_top() + vec2(-r, r), -FRAC_PI_2),
        (rect.right_bottom() + vec2(-r, -r), 0.0),
        (rect.left_bottom() + vec2(r, -r), FRAC_PI_2),
        (rect.left_top() + vec2(r, r), 2.0 * FRAC_PI_2),
    ];
    let mut points = Vec::with_capacity(4 * 9 + 1);
    for (center, start) in centers {
        for i in 0..=8 {
            let a = start + FRAC_PI_2 * i as f32 / 8.0;
            points.push(center + vec2(a.cos(), a.sin()) * r);
        }
    }
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    points
}

/// The three stats (spec §3.1). Every unknown, and a zero request count, is `—`.
fn stats(ui: &mut Ui, cx: &Cx<'_>, now: i64, t: &Tokens) {
    let shell = &cx.shell;
    let today = requests_today(
        shell.exchanges.iter().map(|c| c.exchange.at),
        now,
        &local_zone(),
    );
    let requests = match today {
        0 => "—".to_owned(),
        n => group(n as u64, shell.lang),
    };
    let latency = median_latency(shell.exchanges.iter().map(|c| c.exchange.duration))
        .map_or_else(|| "—".to_owned(), |ms| format!("{ms} ms"));
    let region = edge_regions(&shell.rows).unwrap_or_else(|| "—".to_owned());
    let cells = [
        (
            "stat:requests-today",
            Key::RequestsToday,
            Key::RequestsTodayHint,
            requests,
        ),
        (
            "stat:median-latency",
            Key::MedianLatency,
            Key::MedianLatencyHint,
            latency,
        ),
        (
            "stat:edge-region",
            Key::EdgeRegion,
            Key::EdgeRegionHint,
            region,
        ),
    ];
    ui.spacing_mut().item_spacing.x = 12.0;
    ui.columns(3, |columns| {
        for (ui, (hook, label, hint, value)) in columns.iter_mut().zip(cells) {
            card(ui, Margin::symmetric(16, 14), false, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.label(rich(
                    shell.t(label),
                    ui_font(11.0, Weight::Regular),
                    t.muted,
                ));
                let value = ui.add(
                    Label::new(
                        rich(value, mono(21.0, Weight::Semibold), t.text)
                            .extra_letter_spacing(-0.42),
                    )
                    .truncate(),
                );
                tag(&value, hook);
            })
            .response
            .on_hover_text(shell.t(hint));
        }
    });
}
