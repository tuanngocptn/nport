//! History (spec §3.4): pinned presets (never populated) and the recent sessions, each reopenable.

use egui::{Align, Label, Layout, Margin, Shape, Ui, vec2};

use crate::backend::{Msg, Request, Session};
use crate::i18n::Key;
use crate::state::history_rows::{requests_label, when_label};
use crate::theme::fonts::{Weight, mono, ui as ui_font};
use crate::theme::{self, accent, hairline_bottom};
use crate::widgets::{Button, card, ease, eyebrow, rich, spec_edge, tag};
use crate::{Cx, Prefill, Screen, format};

#[derive(Debug, Default)]
pub struct State {
    /// `None` until `list_history` answers.
    sessions: Option<Vec<Session>>,
}

impl State {
    pub fn open(cx: &mut Cx<'_>) -> State {
        cx.send(Request::ListHistory);
        State::default()
    }

    pub fn on_msg(&mut self, msg: &Msg, _cx: &mut Cx<'_>) {
        if let Msg::History(list) = msg {
            self.sessions = Some(list.clone());
        }
    }

    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx<'_>) {
        let t = theme::tokens(ui.ctx());
        super::scroll_body(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 22.0;
            section(ui, &cx.shell.t(Key::PinnedPresets), |ui| {
                note(ui, &cx.shell.t(Key::NothingPinned));
            });
            section(ui, &cx.shell.t(Key::Recent), |ui| {
                let sessions = self.sessions.as_deref().unwrap_or_default();
                if sessions.is_empty() {
                    note(ui, &cx.shell.t(Key::NoTunnelsYet));
                    return;
                }
                let now = format::now_ms();
                let tz = format::local_zone();
                card(ui, Margin::ZERO, false, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for session in sessions {
                        row(ui, session, now, &tz, cx, &t);
                    }
                });
            });
        });
    }
}

fn section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        eyebrow(ui, title);
        add(ui);
    });
}

fn note(ui: &mut Ui, text: &str) {
    let t = theme::tokens(ui.ctx());
    card(ui, Margin::same(16), false, |ui| {
        ui.set_width(ui.available_width());
        ui.label(rich(text, ui_font(12.0, Weight::Regular), t.muted));
    });
}

fn row(
    ui: &mut Ui,
    session: &Session,
    now: i64,
    tz: &jiff::tz::TimeZone,
    cx: &mut Cx<'_>,
    t: &theme::Tokens,
) {
    let lang = cx.shell.lang;
    let running = cx
        .shell
        .rows
        .iter()
        .any(|r| r.subdomain == session.subdomain);
    let at = i64::try_from(session.at).unwrap_or(i64::MAX);
    let reopen = cx.shell.t(Key::Reopen);
    // The hover fill goes under the row, so reserve its slot before drawing the content.
    let background = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::new()
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let reopen_w = ui
                    .painter()
                    .layout_no_wrap(reopen.clone(), ui_font(11.5, Weight::Medium), t.text)
                    .size()
                    .x
                    + 8.0;
                let url_w =
                    (ui.available_width() - 70.0 - 92.0 - 104.0 - reopen_w - 16.0 * 4.0).max(60.0);
                let url = session
                    .url
                    .trim_start_matches("https://")
                    .trim_start_matches("http://");
                cell(ui, url_w, rich(url, mono(12.5, Weight::Regular), t.text));
                // `:3000` for this machine as before; a named host is worth the width.
                let host = session.local_host.as_deref().unwrap_or("");
                let port = format!("{host}:{}", session.local_port);
                cell(ui, 70.0, rich(port, mono(11.5, Weight::Regular), t.muted));
                let reqs = requests_label(session.requests, lang);
                cell(ui, 92.0, rich(reqs, mono(11.5, Weight::Regular), t.muted));
                let when = when_label(at, now, running, lang, tz);
                cell(
                    ui,
                    104.0,
                    rich(when, ui_font(11.5, Weight::Regular), t.muted),
                );
                let button = Button {
                    font: ui_font(11.5, Weight::Medium),
                    ..Button::text(&reopen, t.ink(accent::GREEN))
                }
                .show(ui);
                tag(&button, &format!("action:reopen-{}", session.subdomain));
                if button.clicked() {
                    cx.shell.reopening = Some(Prefill {
                        port: session.local_port.to_string(),
                        host: session.local_host.clone().unwrap_or_default(),
                        subdomain: session.subdomain.clone(),
                    });
                    cx.go(Screen::NewTunnel);
                }
            });
        });
    let rect = inner.response.rect;
    let hovered = ui.rect_contains_pointer(rect);
    let k = ease(ui, inner.response.id, hovered, 0.16);
    if k > 0.0 {
        ui.painter().set(
            background,
            Shape::rect_filled(rect, 0.0, t.hover_row.gamma_multiply(k)),
        );
        if let Some(spec) = t.hover_row_spec {
            spec_edge(ui, rect, 0, spec.gamma_multiply(k));
        }
    }
    hairline_bottom(ui.painter(), rect, t.hair);
}

/// A fixed-width, single-line, truncating cell.
fn cell(ui: &mut Ui, width: f32, text: egui::RichText) {
    ui.allocate_ui_with_layout(
        vec2(width, 18.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_width(width);
            ui.add(Label::new(text).truncate());
        },
    );
}
