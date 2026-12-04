//! New Tunnel (spec §3.2): the form on the left, the "mirror" — the equivalent command and the
//! connection steps — on the right. The form resets every time the screen opens (spec §2.5).

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, CentralPanel, Color32, CornerRadius, FontId, Frame, Label, Layout, Margin, Panel, Rect,
    Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use crate::backend::{Msg, Request};
use crate::i18n::Key;
use crate::state::new_tunnel::{
    PortCheck, SubdomainCheck, can_start, check_port, check_requested_subdomain,
    equivalent_command, reject_key,
};
use crate::theme::fonts::{Weight, mono, ui as ui_font};
use crate::theme::{self, HAIRLINE, Tokens, accent, radius};
use crate::widgets::{
    Button, card, ease, eyebrow, field_frame, input, mix, rich, spec_edge, switch, tag,
};
use crate::{Cx, Screen};

/// The quick targets: label, port, tooltip, and whether it can be used yet (host forwarding is not
/// built, so the two other-host chips are drawn inert).
const TARGETS: [(&str, u16, Key, bool); 4] = [
    ("localhost:3000", 3000, Key::TargetThisMachine, true),
    ("localhost:5173", 5173, Key::TargetThisMachine, true),
    ("127.0.0.1:8080", 8080, Key::ForwardHostFixed, false),
    ("192.168.1.42:80", 80, Key::ForwardHostFixed, false),
];

const INERT: f32 = 0.45;

#[derive(Debug, Default)]
pub struct State {
    port: String,
    subdomain: String,
    copy_url: bool,
    starting: bool,
    /// Why the last start failed; drawn as a sentence in the window's language (D18).
    error: Option<crate::backend::ErrorCode>,
    /// Kept from the frame Start was clicked in, to copy the URL when the answer arrives.
    ctx: Option<egui::Context>,
}

impl State {
    /// A fresh form, prefilled from a History "Reopen" once: the prefill is consumed here, so
    /// leaving and coming back starts blank (spec §9 item 5).
    pub fn open(cx: &mut Cx<'_>) -> State {
        let (port, subdomain) = match cx.shell.reopening.take() {
            Some(prefill) => (prefill.port, prefill.subdomain),
            None => ("3000".to_owned(), String::new()),
        };
        State {
            port,
            subdomain,
            copy_url: true,
            ..State::default()
        }
    }

    pub fn on_msg(&mut self, msg: &Msg, cx: &mut Cx<'_>) {
        let Msg::Started(result) = msg else { return };
        if !self.starting {
            return;
        }
        self.starting = false;
        match result {
            Ok(summary) => {
                if self.copy_url
                    && let Some(ctx) = &self.ctx
                {
                    ctx.copy_text(summary.url.clone());
                }
                cx.shell.reopening = None;
                cx.go(Screen::Tunnels);
            }
            Err(code) => self.error = Some(*code),
        }
    }

    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx<'_>) {
        let t = theme::tokens(ui.ctx());
        let width = 326.0_f32.min(ui.available_width() * 0.45);
        let mirror = Panel::right("new-tunnel-mirror")
            .exact_size(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(t.sidebar)
                    .inner_margin(Margin::symmetric(22, 26)),
            )
            .show(ui, |ui| self.mirror(ui, cx, &t));
        let edge = mirror.response.rect;
        ui.painter().line_segment(
            [edge.left_top(), edge.left_bottom()],
            Stroke::new(HAIRLINE, t.hair),
        );
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| super::scroll_body(ui, |ui| self.form(ui, cx, &t)));
    }

    fn form(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens) {
        ui.spacing_mut().item_spacing.y = 20.0;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            self.forward_to(ui, cx, t);
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            self.public_subdomain(ui, cx, t);
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            self.options(ui, cx, t);
        });
        if let Some(code) = self.error {
            super::error_card(ui, cx.shell.lang, code);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            self.buttons(ui, cx, t);
        });
    }

    fn forward_to(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens) {
        field_label(ui, &cx.shell.t(Key::ForwardTo), t);
        let fixed = cx.shell.t(Key::ForwardHostFixed);
        let total = 400.0_f32.min(ui.available_width());
        let font = mono(15.0, Weight::Regular);
        let colon = ui
            .painter()
            .layout_no_wrap(":".to_owned(), font.clone(), t.muted)
            .size()
            .x;
        field_frame(ui, |ui| {
            ui.set_width(total);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let host_label = cx.shell.t(Key::ForwardHost);
                host(ui, &host_label, total - 78.0 - colon, t).on_hover_text(&fixed);
                ui.label(rich(":", font.clone(), t.muted));
                let port = input(
                    ui,
                    &mut self.port,
                    "port",
                    "",
                    font.clone(),
                    vec2(4.0, 8.0),
                    Some(78.0 - 8.0),
                );
                label_input(&port, &cx.shell.t(Key::ForwardTo));
                ((), port.has_focus())
            })
            .inner
        });
        ui.label(rich(&fixed, ui_font(11.0, Weight::Regular), t.muted));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            let current = check_port(&self.port);
            for (label, port, tip, enabled) in TARGETS {
                let active = enabled && current == PortCheck::Ok(port);
                if target_chip(ui, label, active, enabled, &cx.shell.t(tip), t).clicked() {
                    self.port = port.to_string();
                }
            }
        });
        let error = match check_port(&self.port) {
            PortCheck::OutOfRange => Some(Key::PortOutOfRange),
            PortCheck::NotANumber => Some(Key::PortNotANumber),
            PortCheck::Empty | PortCheck::Ok(_) => None,
        };
        if let Some(key) = error {
            ui.label(rich(
                cx.shell.t(key),
                ui_font(12.0, Weight::Regular),
                accent::RED,
            ));
        }
    }

    fn public_subdomain(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens) {
        field_label(ui, &cx.shell.t(Key::PublicSubdomain), t);
        let domain = cx.shell.limits.as_ref().and_then(|l| l.domain.clone());
        let suffix = domain
            .as_ref()
            .map_or_else(|| "—".to_owned(), |d| format!(".{d}"));
        let font = mono(15.0, Weight::Medium);
        let suffix_width = ui
            .painter()
            .layout_no_wrap(suffix.clone(), font.clone(), t.muted)
            .size()
            .x
            + 26.0;
        let total = 470.0_f32.min(ui.available_width());
        field_frame(ui, |ui| {
            ui.set_width(total);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let field = input(
                    ui,
                    &mut self.subdomain,
                    "subdomain",
                    &cx.shell.t(Key::AutoGenerated),
                    font.clone(),
                    vec2(13.0, 9.0),
                    Some((total - suffix_width - 26.0).max(40.0)),
                );
                label_input(&field, &cx.shell.t(Key::PublicSubdomain));
                let segment = Frame::new()
                    .inner_margin(Margin::symmetric(13, 9))
                    .show(ui, |ui| {
                        let label =
                            ui.add(Label::new(rich(&suffix, font.clone(), t.muted)).extend());
                        tag(&label, "subdomain-suffix");
                    });
                let r = segment.response.rect;
                ui.painter().line_segment(
                    [r.left_top(), r.left_bottom()],
                    Stroke::new(HAIRLINE, t.hair),
                );
                if domain.is_none() {
                    segment
                        .response
                        .on_hover_text(cx.shell.t(Key::DomainUnpublished));
                }
                ((), field.has_focus())
            })
            .inner
        });
        self.hint(ui, cx, domain.as_deref(), t);
    }

    fn hint(&self, ui: &mut Ui, cx: &Cx<'_>, domain: Option<&str>, t: &Tokens) {
        let check = check_requested_subdomain(&self.subdomain);
        let color = match check {
            SubdomainCheck::Generated => t.muted,
            SubdomainCheck::Ok(_) => accent::GREEN,
            SubdomainCheck::Rejected(_) => accent::RED,
        };
        let font = ui_font(11.5, Weight::Regular);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 7.0;
            let (rect, _) = ui.allocate_exact_size(vec2(5.0, 11.5), Sense::hover());
            ui.painter().circle_filled(rect.center(), 2.5, color);
            match &check {
                SubdomainCheck::Generated => {
                    ui.label(rich(cx.shell.t(Key::NameWillBeGenerated), font, color));
                }
                SubdomainCheck::Rejected(reason) => {
                    ui.label(rich(cx.shell.t(reject_key(*reason)), font, color));
                }
                SubdomainCheck::Ok(name) => {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(rich(cx.shell.t(Key::WillBeClaimedAs), font.clone(), color));
                    let full = domain.map_or_else(|| name.clone(), |d| format!("{name}.{d}"));
                    ui.label(rich(full, mono(11.5, Weight::Medium), color));
                    ui.label(rich(cx.shell.t(Key::ServerDecidesIfFree), font, color));
                }
            }
        });
    }

    fn options(&mut self, ui: &mut Ui, cx: &Cx<'_>, t: &Tokens) {
        field_label(ui, &cx.shell.t(Key::Options), t);
        let rows = [
            (Key::OptCopyUrl, Key::OptCopyUrlBody, None),
            (
                Key::OptOpenInspector,
                Key::OptOpenInspectorBody,
                Some(Key::OptOpenInspectorSoon),
            ),
            (
                Key::OptBasicAuth,
                Key::OptBasicAuthBody,
                Some(Key::OptBasicAuthSoon),
            ),
        ];
        let width = 470.0_f32.min(ui.available_width());
        card(ui, Margin::ZERO, false, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, (title, body, inert)) in rows.into_iter().enumerate() {
                if i > 0 {
                    let y = ui.cursor().top();
                    let x = ui.max_rect().x_range();
                    ui.painter().hline(x, y, Stroke::new(HAIRLINE, t.hair));
                }
                let on = inert.is_none() && self.copy_url;
                let second = cx.shell.t(inert.unwrap_or(body));
                if option_row(ui, &cx.shell.t(title), &second, on, inert.is_some(), t) {
                    self.copy_url = !self.copy_url;
                }
            }
        });
    }

    fn buttons(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens) {
        let label = cx.shell.t(if self.starting {
            Key::Starting
        } else {
            Key::StartTunnel
        });
        let start = Button {
            enabled: can_start(&self.port, &self.subdomain) && !self.starting,
            ..Button::green(&label)
        }
        .show(ui);
        tag(&start, "action:start-tunnel");
        if start.clicked()
            && let PortCheck::Ok(local_port) = check_port(&self.port)
        {
            let requested = self.subdomain.trim();
            self.starting = true;
            self.error = None;
            self.ctx = Some(ui.ctx().clone());
            cx.send(Request::StartTunnel {
                local_port,
                subdomain: (!requested.is_empty()).then(|| requested.to_owned()),
            });
        }
        let cancel = cx.shell.t(Key::Cancel);
        let cancel = Button {
            font: ui_font(14.0, Weight::Regular),
            padding: vec2(16.0, 8.0),
            corner: radius::MD,
            ink: Some(t.text),
            ..Button::chip(&cancel)
        }
        .show(ui);
        if cancel.clicked() {
            cx.shell.reopening = None;
            cx.go(Screen::Tunnels);
        }
    }

    fn mirror(&self, ui: &mut Ui, cx: &Cx<'_>, t: &Tokens) {
        ui.spacing_mut().item_spacing.y = 16.0;
        eyebrow(ui, &cx.shell.t(Key::EquivalentCommand));
        let command = equivalent_command(&self.port, &self.subdomain, None, None);
        Frame::new()
            .fill(t.field)
            .stroke(Stroke::new(HAIRLINE, t.hair))
            .corner_radius(CornerRadius::same(radius::MD))
            .inner_margin(Margin::symmetric(15, 13))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let font = mono(12.5, Weight::Regular);
                let mut job = LayoutJob::default();
                job.append("$ ", 0.0, format(&font, accent::GREEN));
                job.append(&command, 0.0, format(&font, t.text));
                job.wrap.break_anywhere = true;
                ui.add(Label::new(job).wrap());
            });
        ui.label(rich(
            cx.shell.t(Key::EquivalentCommandBody),
            ui_font(12.0, Weight::Regular),
            t.muted,
        ));
        let y = ui.cursor().top();
        ui.painter()
            .hline(ui.max_rect().x_range(), y, Stroke::new(HAIRLINE, t.hair));
        ui.add_space(HAIRLINE);
        eyebrow(ui, &cx.shell.t(Key::Connection));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            let steps = [
                Key::StepClaiming,
                Key::StepCreating,
                Key::StepPublishing,
                Key::StepEstablished,
            ];
            for (i, key) in steps.into_iter().enumerate() {
                // Start is one opaque call: only the first step is ever shown active.
                step(ui, &cx.shell.t(key), i == 0 && self.starting, t);
            }
        });
    }
}

fn format(font: &FontId, color: Color32) -> TextFormat {
    TextFormat {
        font_id: font.clone(),
        color,
        line_height: Some(12.5 * 1.7),
        ..TextFormat::default()
    }
}

fn field_label(ui: &mut Ui, text: &str, t: &Tokens) {
    ui.label(rich(text, ui_font(12.0, Weight::Semibold), t.text));
}

/// Names a text input for AccessKit: egui labels a `TextEdit` with its hint, which is not its name.
fn label_input(response: &Response, label: &str) {
    response
        .ctx
        .accesskit_node_builder(response.id, |node| node.set_label(label.to_owned()));
}

/// The fixed `localhost` host: a disabled text input, since forwarding elsewhere is not built.
fn host(ui: &mut Ui, label: &str, width: f32, t: &Tokens) -> Response {
    let galley =
        ui.painter()
            .layout_no_wrap("localhost".to_owned(), mono(15.0, Weight::Regular), t.muted);
    let size = vec2(width.max(galley.size().x + 24.0), galley.size().y + 16.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::TextInput, false, label);
        info.current_text_value = Some("localhost".to_owned());
        info
    });
    ui.painter().galley(
        pos2(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0),
        galley,
        t.muted,
    );
    response
}

fn target_chip(
    ui: &mut Ui,
    label: &str,
    active: bool,
    enabled: bool,
    tooltip: &str,
    t: &Tokens,
) -> Response {
    let font = mono(11.5, Weight::Medium);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
    let size = galley.size() + vec2(24.0, 12.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, active, label));
    let hover = ease(ui, response.id, enabled && response.hovered(), 0.18);
    let mut painter = ui.painter().clone();
    if !enabled {
        painter.multiply_opacity(INERT);
    }
    let corner = CornerRadius::same(radius::PILL);
    painter.rect_filled(rect, corner, mix(t.chip, t.hover_strong, hover));
    let (border, ink) = if active {
        (accent::GREEN.gamma_multiply(0.5), accent::GREEN)
    } else {
        (t.hair, mix(t.muted, t.hover_text, hover))
    };
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(HAIRLINE, border),
        StrokeKind::Inside,
    );
    if hover > 0.0 {
        spec_edge(ui, rect, 12, t.hover_spec.gamma_multiply(hover));
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, ink);
    response.on_hover_text(tooltip)
}

/// One Options row; returns whether it was toggled. An inert row is drawn at 45% with its reason.
fn option_row(ui: &mut Ui, title: &str, second: &str, on: bool, inert: bool, t: &Tokens) -> bool {
    let top = ui.cursor().top();
    let inner = ui.scope(|ui| {
        if inert {
            ui.multiply_opacity(INERT);
        }
        Frame::new()
            .inner_margin(Margin::symmetric(15, 12))
            .show(ui, |ui| {
                // Two lines of text (12.5 + 2 + 11) are 30pt: bounded, so the switch centres on them.
                let size = vec2(ui.available_width(), 30.0);
                ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                    let sw = switch(ui, on, !inert, title);
                    ui.add_space(14.0);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(
                            Label::new(rich(title, ui_font(12.5, Weight::Regular), t.text))
                                .selectable(false),
                        );
                        ui.add(
                            Label::new(rich(second, ui_font(11.0, Weight::Regular), t.muted))
                                .selectable(false),
                        );
                    });
                    sw
                })
                .inner
            })
            .inner
    });
    let rect = Rect::from_min_max(pos2(ui.max_rect().left(), top), inner.response.rect.max);
    let sense = if inert {
        Sense::hover()
    } else {
        Sense::click()
    };
    // Registered after the switch, so a click anywhere on the row — the switch included — lands here once.
    let row = ui.interact(rect, ui.scope_id().with(("option", title)), sense);
    if inert {
        row.on_hover_text(second);
        return false;
    }
    let hover = ease(ui, row.id, row.hovered(), 0.18);
    if hover > 0.0 {
        ui.painter()
            .rect_filled(rect, 0.0, t.hover_row.gamma_multiply(hover));
        if let Some(spec) = t.hover_row_spec {
            spec_edge(ui, rect, 0, spec.gamma_multiply(hover));
        }
    }
    row.clicked() || inner.inner.clicked()
}

/// A connection step: the 17pt marker and its label.
fn step(ui: &mut Ui, label: &str, active: bool, t: &Tokens) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 11.0;
        let (rect, _) = ui.allocate_exact_size(vec2(17.0, 17.0), Sense::hover());
        let k = ease(ui, ui.scope_id().with(("step", label)), active, 0.3);
        let painter = ui.painter();
        painter.circle_filled(rect.center(), 8.5, accent::GREEN.gamma_multiply(0.3 * k));
        painter.circle_stroke(
            rect.center(),
            8.5 - HAIRLINE,
            Stroke::new(1.0, mix(t.idle, accent::GREEN, k)),
        );
        let ink = if active { t.text } else { t.muted };
        ui.add(Label::new(rich(label, ui_font(12.0, Weight::Regular), ink)).wrap());
    });
}
