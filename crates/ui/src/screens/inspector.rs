//! Inspector (spec §3.3): every exchange through every tunnel, newest first, with a detail pane.
//! Captured traffic is drawn here and goes nowhere else (spec §7 rule 1).

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align, Color32, CornerRadius, EventFilter, FontId, Frame, Galley, Id, Label, Layout, Margin,
    Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use crate::backend::{Exchange, Msg};
use crate::format;
use crate::i18n::Key;
use crate::state::exchanges::{
    Filter, ROW_HEIGHT, anchored_scroll_top, body_text, duration_ms, epoch_ms, failure_text,
    inserted_height, method_color, path, select, status_color, status_fact, status_label,
};
use crate::theme::fonts::{Weight, mono, ui as ui_font};
use crate::theme::{self, HAIRLINE, Tokens, accent, hairline_bottom, hairline_right, radius};
use crate::widgets::{dot, ease, mix, rich, spec_edge, tag};
use crate::{Cx, Shell};

/// Request / Response / Timing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Request,
    Response,
    Timing,
}

impl Tab {
    const ALL: [Tab; 3] = [Tab::Request, Tab::Response, Tab::Timing];

    const fn key(self) -> Key {
        match self {
            Tab::Request => Key::TabRequest,
            Tab::Response => Key::TabResponse,
            Tab::Timing => Key::TabTiming,
        }
    }
}

/// Resets every time the screen opens (spec §2.5): filter, selection, tab and scroll.
#[derive(Debug, Default)]
pub struct State {
    filter: Filter,
    /// The clicked row's id; `None` follows the newest.
    selected: Option<u64>,
    tab: Tab,
    /// The filtered list's newest id last frame, to see rows arrive.
    newest: Option<u64>,
    /// The list's scroll offset last frame.
    top: f32,
    /// An offset to apply on the next draw.
    scroll_to: Option<f32>,
}

impl State {
    pub fn open(cx: &mut Cx<'_>) -> State {
        State {
            newest: newest(&filtered(cx.shell, Filter::default())),
            scroll_to: Some(0.0),
            ..State::default()
        }
    }

    pub fn on_msg(&mut self, _msg: &Msg, _cx: &mut Cx<'_>) {}

    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx<'_>) {
        let t = theme::tokens(ui.ctx());
        self.bar(ui, cx, &t);
        if cx.shell.exchanges.is_empty() {
            // The whole ring is empty, not just the filter (spec §9 item 15).
            empty(ui, cx, &t);
            return;
        }

        let filtered = filtered(cx.shell, self.filter);
        let now = newest(&filtered);
        if now != self.newest {
            // A filter change already asked for the top; otherwise rows arrived under this filter.
            if let (Some(previous), None) = (self.newest, self.scroll_to) {
                let moved = filtered.iter().position(|e| e.id == previous);
                self.scroll_to = Some(anchored_scroll_top(
                    self.top,
                    inserted_height(moved, ROW_HEIGHT),
                ));
            }
            self.newest = now;
        }
        let current = select(&filtered, self.selected);
        if current.is_none() {
            // The pane closed, so its tab goes with it.
            self.tab = Tab::default();
        }

        let whole = ui.available_rect_before_wrap();
        ui.allocate_rect(whole, Sense::hover());
        let split = whole.left() + (whole.width() * 0.46).round();
        let list_rect = Rect::from_min_max(whole.min, pos2(split, whole.bottom()));
        let detail_rect = Rect::from_min_max(pos2(split, whole.top()), whole.max);

        let mut list_ui = ui.new_child(UiBuilder::new().max_rect(list_rect));
        list_ui.set_clip_rect(list_rect.intersect(ui.clip_rect()));
        self.list(&mut list_ui, cx, &t, &filtered, current.map(|e| e.id));
        hairline_right(ui.painter(), list_rect, t.hair);

        if let Some(exchange) = current {
            ui.painter().rect_filled(detail_rect, 0.0, t.detail);
            let mut detail_ui = ui.new_child(UiBuilder::new().max_rect(detail_rect));
            detail_ui.set_clip_rect(detail_rect.intersect(ui.clip_rect()));
            self.detail(&mut detail_ui, cx.shell, &t, exchange);
        }
    }

    /// The filter and the Live toggle, padding 12×24, a hairline below.
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens) {
        let inner = Frame::new()
            .inner_margin(Margin::symmetric(24, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let labels: Vec<String> =
                        Filter::ALL.iter().map(|f| cx.shell.t(f.key())).collect();
                    let at = Filter::ALL
                        .iter()
                        .position(|f| *f == self.filter)
                        .unwrap_or(0);
                    let picked = pills(
                        ui,
                        "inspector-filter",
                        &labels,
                        at,
                        Pills {
                            font: ui_font(11.5, Weight::Medium),
                            padding: vec2(13.0, 5.0),
                            bordered: true,
                            role: Role::RadioButton,
                        },
                    );
                    if let Some(filter) = picked.and_then(|i| Filter::ALL.get(i))
                        && *filter != self.filter
                    {
                        self.filter = *filter;
                        self.scroll_to = Some(0.0);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if live_toggle(ui, cx.shell, t).clicked() {
                            cx.shell.live = !cx.shell.live;
                        }
                    });
                });
            });
        hairline_bottom(ui.painter(), inner.response.rect, t.hair);
    }

    fn list(
        &mut self,
        ui: &mut Ui,
        cx: &Cx<'_>,
        t: &Tokens,
        filtered: &[&Exchange],
        current: Option<u64>,
    ) {
        if filtered.is_empty() {
            let filter = cx.shell.t(self.filter.key());
            Frame::new()
                .inner_margin(Margin::symmetric(16, 24))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(rich(
                            cx.shell.text(Key::NothingMatches, &[("filter", filter)]),
                            ui_font(12.0, Weight::Regular),
                            t.muted,
                        ));
                    });
                });
            return;
        }
        // Rows are keyed by exchange id, so the rect under a row changes id as rows arrive: on purpose.
        ui.ctx().allow_widget_id_changes_in(ui.max_rect());
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut area = ScrollArea::vertical()
            .id_salt("inspector-list")
            .auto_shrink([false, false]);
        if let Some(y) = self.scroll_to.take() {
            area = area.vertical_scroll_offset(y);
        }
        let output = area.show_rows(ui, ROW_HEIGHT, filtered.len(), |ui, range| {
            for exchange in filtered.get(range).unwrap_or_default() {
                if row(ui, cx.shell, t, exchange, current == Some(exchange.id)).clicked() {
                    self.selected = Some(exchange.id);
                }
            }
        });
        self.top = output.state.clamped_offset().y;
    }

    fn detail(&mut self, ui: &mut Ui, shell: &Shell, t: &Tokens, exchange: &Exchange) {
        let lang = shell.lang;
        let zone = format::local_zone();
        let method = exchange.method.to_ascii_uppercase();
        let tint = t.ink(method_color(&method, t.muted));
        let ms = duration_ms(exchange);

        Frame::new()
            .inner_margin(Margin {
                left: 20,
                right: 20,
                top: 16,
                bottom: 0,
            })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 13.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    Frame::new()
                        .fill(t.chip)
                        .corner_radius(CornerRadius::same(radius::XS))
                        .inner_margin(Margin::symmetric(9, 5))
                        .show(ui, |ui| {
                            ui.label(rich(&method, mono(11.0, Weight::Semibold), tint));
                        });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        replay(ui, shell);
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(
                                Label::new(rich(
                                    path(&exchange.url),
                                    mono(12.5, Weight::Regular),
                                    t.text,
                                ))
                                .truncate(),
                            );
                        });
                    });
                });

                // Exactly five facts, one colour (spec §3.3).
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(18.0, 4.0);
                    let font = mono(11.0, Weight::Regular);
                    let at = epoch_ms(exchange.at)
                        .map_or_else(|| "—".to_owned(), |ms| format::time(ms, lang, &zone));
                    let facts = [
                        (
                            "meta:status",
                            status_fact(exchange, lang),
                            exchange.failure.as_ref().map(|f| failure_text(f, lang)),
                        ),
                        ("meta:duration", format!("{ms} ms"), None),
                        (
                            "meta:size",
                            format::bytes(exchange.response_body.total),
                            None,
                        ),
                        (
                            "meta:visitor",
                            "—".to_owned(),
                            Some(shell.t(Key::VisitorIpUncaptured)),
                        ),
                        ("meta:time", at, None),
                    ];
                    for (hook, text, tip) in facts {
                        let response = ui.add(
                            Label::new(rich(text, font.clone(), t.muted)).sense(Sense::hover()),
                        );
                        tag(&response, hook);
                        if let Some(tip) = tip {
                            response.on_hover_text(tip);
                        }
                    }
                });

                let labels: Vec<String> = Tab::ALL.iter().map(|tab| shell.t(tab.key())).collect();
                let at = Tab::ALL
                    .iter()
                    .position(|tab| *tab == self.tab)
                    .unwrap_or(0);
                let picked = pills(
                    ui,
                    "inspector-tabs",
                    &labels,
                    at,
                    Pills {
                        font: ui_font(11.0, Weight::Regular),
                        padding: vec2(10.0, 4.0),
                        bordered: false,
                        role: Role::Tab,
                    },
                );
                if let Some(tab) = picked.and_then(|i| Tab::ALL.get(i)) {
                    self.tab = *tab;
                }
            });

        ScrollArea::vertical()
            .id_salt("inspector-detail")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let (rows, body) = match self.tab {
                        Tab::Request => (
                            exchange.request_headers.clone(),
                            Some(&exchange.request_body),
                        ),
                        Tab::Response => (
                            exchange.response_headers.clone(),
                            Some(&exchange.response_body),
                        ),
                        Tab::Timing => {
                            let started = epoch_ms(exchange.at).map_or_else(
                                || "—".to_owned(),
                                |ms| format::date_time(ms, lang, &zone),
                            );
                            let rows = vec![
                                (shell.t(Key::TimingTotal), format!("{ms} ms")),
                                (
                                    shell.t(Key::TimingRequestBody),
                                    format::bytes(exchange.request_body.total),
                                ),
                                (
                                    shell.t(Key::TimingResponseBody),
                                    format::bytes(exchange.response_body.total),
                                ),
                                (shell.t(Key::TimingStarted), started),
                            ];
                            (rows, None)
                        }
                    };
                    if rows.is_empty() {
                        ui.label(rich(
                            shell.t(Key::NoHeaders),
                            mono(11.5, Weight::Regular),
                            t.muted,
                        ));
                    }
                    for (key, value) in &rows {
                        key_value(ui, t, key, value);
                    }
                    if let Some(body) = body.filter(|b| b.total > 0) {
                        ui.add_space(16.0 - 4.0);
                        let (text, note) = body_text(body, lang);
                        body_block(ui, t, &text, note.as_deref());
                    }
                });
            });
    }
}

/// The held exchanges `filter` shows, newest first.
fn filtered(shell: &Shell, filter: Filter) -> Vec<&Exchange> {
    shell
        .exchanges
        .iter()
        .map(|c| &c.exchange)
        .filter(|e| filter.matches(e))
        .collect()
}

fn newest(filtered: &[&Exchange]) -> Option<u64> {
    filtered.first().map(|e| e.id)
}

/// No exchanges at all: centred, padding 24, at most 320 wide.
fn empty(ui: &mut Ui, cx: &Cx<'_>, t: &Tokens) {
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            let room = ui.available_height();
            ui.add_space((room / 2.0 - 60.0).max(24.0));
            ui.set_max_width(320.0);
            ui.label(rich(
                cx.shell.t(Key::NoTrafficYet),
                ui_font(13.0, Weight::Regular),
                t.text,
            ));
            ui.add_space(6.0);
            ui.label(
                rich(
                    cx.shell.t(Key::NoTrafficBody),
                    ui_font(12.0, Weight::Regular),
                    t.muted,
                )
                .line_height(Some(12.0 * 1.625)),
            );
        });
    });
}

/// One list row: method · path · status · duration, padding 8×16, a hairline below.
fn row(
    ui: &mut Ui,
    shell: &Shell,
    t: &Tokens,
    exchange: &Exchange,
    selected: bool,
) -> egui::Response {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), ROW_HEIGHT));
    let response = ui.interact(rect, Id::unique(("exchange", exchange.id)), Sense::click());
    let method = exchange.method.to_ascii_uppercase();
    let route = path(&exchange.url);
    let status = status_label(exchange.status, shell.lang);
    let duration = format!("{} ms", duration_ms(exchange));
    let label = format!("{method} {route} {status} {duration}");
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, &label));
    tag(&response, &format!("exchange:{}", exchange.id));
    if !ui.is_rect_visible(rect) {
        return response;
    }

    let painter = ui.painter();
    let hover = ease(ui, response.id, response.hovered() && !selected, 0.16);
    if selected {
        let corner = CornerRadius::ZERO;
        painter.rect_filled(rect, corner, t.selected);
        painter.rect_stroke(
            rect,
            corner,
            Stroke::new(HAIRLINE, t.selected_ring),
            StrokeKind::Inside,
        );
        spec_edge(ui, rect, 0, t.selected_spec);
    } else if hover > 0.0 {
        painter.rect_filled(rect, 0.0, t.hover_row.gamma_multiply(hover));
        if let Some(edge) = t.hover_row_spec {
            spec_edge(ui, rect, 0, edge.gamma_multiply(hover));
        }
    }
    hairline_bottom(painter, rect, t.hair);

    let inner = rect.shrink2(vec2(16.0, 8.0));
    let small = mono(10.5, Weight::Regular);
    let duration = single_line(ui, duration, small.clone(), t.muted, f32::INFINITY);
    let status = single_line(
        ui,
        status,
        small,
        t.ink(status_color(exchange.status)),
        f32::INFINITY,
    );
    let method_galley = single_line(
        ui,
        method.clone(),
        mono(10.5, Weight::Semibold),
        t.ink(method_color(&method, t.muted)),
        48.0,
    );
    let gap = 10.0;
    let path_left = inner.left() + 48.0 + gap;
    let path_right = inner.right() - duration.size().x - gap - status.size().x - gap;
    let route = single_line(
        ui,
        route.to_owned(),
        mono(11.5, Weight::Regular),
        t.text,
        (path_right - path_left).max(0.0),
    );
    let y = |g: &Arc<Galley>| inner.center().y - g.size().y / 2.0;
    let painter = ui.painter();
    painter.galley(pos2(inner.left(), y(&method_galley)), method_galley, t.text);
    painter.galley(pos2(path_left, y(&route)), route, t.text);
    let status_x = inner.right() - duration.size().x - gap - status.size().x;
    painter.galley(pos2(status_x, y(&status)), status, t.text);
    painter.galley(
        pos2(inner.right() - duration.size().x, y(&duration)),
        duration,
        t.text,
    );
    response
}

/// `text` on one line, ellipsized past `width`.
fn single_line(ui: &Ui, text: String, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text, font, color);
    job.wrap = TextWrapping::truncate_at_width(width);
    ui.painter().layout_job(job)
}

/// The pill toggle: a green breathing dot when live, a still muted one when paused, no halo.
fn live_toggle(ui: &mut Ui, shell: &Shell, t: &Tokens) -> egui::Response {
    let label = shell.t(if shell.live {
        Key::LiveToggle
    } else {
        Key::PausedToggle
    });
    let font = ui_font(11.5, Weight::Medium);
    let galley = ui
        .painter()
        .layout_no_wrap(label.clone(), font, Color32::PLACEHOLDER);
    let padding = vec2(13.0, 6.0);
    let size = vec2(6.0 + 7.0 + galley.size().x, galley.size().y) + padding * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, shell.live, &label));
    tag(&response, "inspector:live");
    let hover = ease(ui, response.id, response.hovered(), 0.18);
    let corner = CornerRadius::same(radius::PILL);
    let painter = ui.painter();
    painter.rect_filled(rect, corner, mix(t.chip, t.hover_fill, hover));
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(HAIRLINE, t.hair),
        StrokeKind::Inside,
    );
    if hover > 0.0 {
        spec_edge(ui, rect, 9, t.hover_spec.gamma_multiply(hover));
    }
    let left = rect.left() + padding.x;
    let colour = if shell.live { accent::GREEN } else { t.muted };
    dot(
        ui,
        pos2(left + 3.0, rect.center().y),
        6.0,
        colour,
        false,
        shell.live,
    );
    ui.painter().galley(
        pos2(left + 6.0 + 7.0, rect.center().y - galley.size().y / 2.0),
        galley,
        t.text,
    );
    response
}

/// Replay is drawn, not wired: 45% with the reason as its tooltip (spec §7 rule 13).
fn replay(ui: &mut Ui, shell: &Shell) {
    let label = shell.t(Key::Replay);
    let galley = ui.painter().layout_no_wrap(
        label.clone(),
        ui_font(11.5, Weight::Medium),
        Color32::PLACEHOLDER,
    );
    let (rect, response) =
        ui.allocate_exact_size(galley.size() + vec2(13.0, 6.0) * 2.0, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, false, &label));
    tag(&response, "inspector:replay");
    response.on_hover_text(shell.t(Key::ReplayDeferred));
    let mut painter = ui.painter().clone();
    painter.multiply_opacity(0.45);
    let corner = CornerRadius::same(radius::PILL);
    painter.rect_filled(rect, corner, accent::GREEN.gamma_multiply(0.14));
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(HAIRLINE, accent::GREEN.gamma_multiply(0.45)),
        StrokeKind::Inside,
    );
    let ink = crate::theme::tokens(ui.ctx()).ink(accent::GREEN);
    painter.galley(rect.center() - galley.size() / 2.0, galley, ink);
}

/// One header (or timing) row: key muted at 130 wide, value `text`; stacked when too narrow.
fn key_value(ui: &mut Ui, t: &Tokens, key: &str, value: &str) {
    let font = mono(11.5, Weight::Regular);
    let line = Some(11.5 * 1.5);
    let key = Label::new(rich(key, font.clone(), t.muted).line_height(line)).wrap();
    let value = Label::new(rich(value, font, t.text).line_height(line)).wrap();
    if ui.available_width() < 130.0 + 14.0 + 150.0 {
        ui.add(key);
        ui.add(value);
        return;
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        ui.allocate_ui_with_layout(vec2(130.0, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(130.0);
            ui.add(key);
        });
        ui.add(value);
    });
}

/// The body: radius 12, hairline, `field` with its inset, scrolling sideways, mono 11.5/1.75.
fn body_block(ui: &mut Ui, t: &Tokens, text: &str, note: Option<&str>) {
    let corner = CornerRadius::same(12);
    let inner = Frame::new()
        .fill(t.field)
        .corner_radius(corner)
        .stroke(Stroke::new(HAIRLINE, t.hair))
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::horizontal()
                .id_salt("inspector-body")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let font = mono(11.5, Weight::Regular);
                    let line = Some(11.5 * 1.75);
                    ui.add(Label::new(rich(text, font.clone(), t.text).line_height(line)).extend());
                    if let Some(note) = note {
                        ui.add_space(11.5 * 1.75);
                        ui.add(Label::new(rich(note, font, t.muted).line_height(line)).extend());
                    }
                });
        });
    let rect = inner.response.rect;
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min + vec2(6.0, 0.5), vec2(rect.width() - 12.0, 2.0)),
        CornerRadius::same(1),
        t.field_inset,
    );
}

/// How a [`pills`] group looks and what it is to AccessKit.
struct Pills {
    font: FontId,
    padding: Vec2,
    bordered: bool,
    role: Role,
}

/// A capsule segmented control that also answers the arrow keys, as a radio group or tablist does:
/// with a segment focused, ←/→ select and focus its neighbour. The shared `segmented` has no
/// keyboard handling yet, hence this private copy.
fn pills(
    ui: &mut Ui,
    salt: &str,
    labels: &[String],
    selected: usize,
    look: Pills,
) -> Option<usize> {
    let t = theme::tokens(ui.ctx());
    let mut picked = None;
    let mut focused = None;
    let ids: Vec<Id> = (0..labels.len()).map(|i| Id::unique((salt, i))).collect();
    Frame::new()
        .fill(t.seg)
        .corner_radius(CornerRadius::same(radius::PILL))
        .inner_margin(Margin::same(2))
        .stroke(if look.bordered {
            Stroke::new(HAIRLINE, t.hair)
        } else {
            Stroke::NONE
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                for (i, (label, id)) in labels.iter().zip(&ids).enumerate() {
                    let galley = ui.painter().layout_no_wrap(
                        label.clone(),
                        look.font.clone(),
                        Color32::PLACEHOLDER,
                    );
                    let (_, rect) = ui.allocate_space(galley.size() + look.padding * 2.0);
                    let response = ui.interact(rect, *id, Sense::click());
                    let on = i == selected;
                    response.widget_info(|| WidgetInfo::selected(look.role, true, on, label));
                    if response.clicked() {
                        picked = Some(i);
                    }
                    if response.has_focus() {
                        focused = Some(i);
                        ui.memory_mut(|m| {
                            m.set_focus_lock_filter(
                                *id,
                                EventFilter {
                                    horizontal_arrows: true,
                                    ..EventFilter::default()
                                },
                            );
                        });
                    }
                    let k = ease(ui, response.id, on, 0.22);
                    if k > 0.0 {
                        theme::drop_shadow(
                            ui.painter(),
                            rect,
                            radius::PILL,
                            1.0,
                            3.0,
                            0.0,
                            Color32::from_black_alpha((k * 60.0) as u8),
                        );
                        ui.painter().rect_filled(
                            rect,
                            CornerRadius::same(radius::PILL),
                            t.seg_on.gamma_multiply(k),
                        );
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
                }
            });
        });
    // Once per frame, after the loop: moving focus mid-loop would hand the same key press to every
    // later segment in turn.
    let n = labels.len();
    let step = focused.and_then(|i| {
        ui.input(|input| {
            if input.key_pressed(egui::Key::ArrowRight) {
                Some((i + 1) % n)
            } else if input.key_pressed(egui::Key::ArrowLeft) {
                Some((i + n - 1) % n)
            } else {
                None
            }
        })
    });
    if let Some(next) = step {
        picked = Some(next);
        if let Some(id) = ids.get(next) {
            ui.memory_mut(|m| m.request_focus(*id));
        }
    }
    picked
}
