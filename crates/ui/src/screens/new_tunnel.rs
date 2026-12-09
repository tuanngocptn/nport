//! New Tunnel (spec §3.2): the form on the left, the "mirror" — the equivalent command and the
//! connection steps — on the right. The form resets every time the screen opens (spec §2.5).

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, CentralPanel, Color32, CornerRadius, FontId, Frame, Label, Layout, Margin, Panel, Rect,
    Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use crate::backend::{Msg, Node, NodeStatus, Request, StartPhase};
use crate::i18n::Key;
use crate::state::new_tunnel::{
    PortCheck, SubdomainCheck, can_start, check_port, check_requested_subdomain,
    equivalent_command, limits_summary, reject_key, requested_host, suggested_subdomain,
};
use crate::state::nodes::{busy, matches_query};
use crate::theme::fonts::{Weight, mono, ui as ui_font};
use crate::theme::{self, HAIRLINE, Tokens, accent, radius};
use crate::widgets::{
    Button, card, ease, eyebrow, field_frame, input, mix, rich, spec_edge, switch, tag,
};
use crate::{Cx, Screen, Shell};

/// The quick targets: label, host, port, tooltip.
const TARGETS: [(&str, &str, u16, Key); 4] = [
    ("localhost:3000", "", 3000, Key::TargetThisMachine),
    ("localhost:5173", "", 5173, Key::TargetThisMachine),
    ("127.0.0.1:8080", "127.0.0.1", 8080, Key::TargetLoopback),
    ("192.168.1.42:80", "192.168.1.42", 80, Key::TargetLan),
];

const INERT: f32 = 0.45;

/// How long the finished steps stay up before leaving: registering often finishes inside the 300ms
/// ease, and without this the last steps never visibly complete.
const HOLD: f64 = 2.2;
/// Step 4 completes this long after step 3, so the two read as a sequence rather than one flash.
const STAGGER: f64 = 0.45;

/// Which deployment the domain dropdown points at.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pick {
    /// The configured backend, whose domain is not in the directory (self-hosted).
    Backend,
    /// A directory node, by id.
    Node(String),
}

#[derive(Debug, Default)]
pub struct State {
    /// The directory's nodes that are not down, for the domain dropdown.
    nodes: Vec<Node>,
    /// The user's choice in it; `None` until they make one.
    picked: Option<Pick>,
    /// The dropdown's search box; cleared when the list closes.
    domain_query: String,
    /// The node `config.toml` prefers, which the dropdown starts on.
    preferred: Option<String>,
    port: String,
    /// Empty is this machine, as is `localhost`.
    host: String,
    subdomain: String,
    copy_url: bool,
    starting: bool,
    /// How far the running start has got; `None` until the backend says.
    phase: Option<StartPhase>,
    /// When the tunnel came up (egui time): the steps show done until [`HOLD`] has passed.
    established: Option<f64>,
    /// Why the last start failed; drawn as a sentence in the window's language (D18).
    error: Option<crate::backend::ErrorCode>,
    /// Kept from the frame Start was clicked in, to copy the URL when the answer arrives.
    ctx: Option<egui::Context>,
}

impl State {
    /// A fresh form, prefilled from a History "Reopen" once: the prefill is consumed here, so
    /// leaving and coming back starts blank (spec §9 item 5).
    pub fn open(cx: &mut Cx<'_>) -> State {
        cx.send(Request::ListNodes);
        cx.send(Request::ReadSettings);
        let (port, host, subdomain) = match cx.shell.reopening.take() {
            Some(prefill) => (prefill.port, prefill.host, prefill.subdomain),
            None => (
                "3000".to_owned(),
                String::new(),
                suggested_subdomain().unwrap_or_default(),
            ),
        };
        State {
            port,
            host,
            subdomain,
            copy_url: true,
            ..State::default()
        }
    }

    pub fn on_msg(&mut self, msg: &Msg, cx: &mut Cx<'_>) {
        if let Msg::Nodes(Ok(directory)) = msg {
            self.nodes = directory
                .nodes
                .iter()
                .filter(|n| n.status != NodeStatus::Down)
                .cloned()
                .collect();
            return;
        }
        if let Msg::Settings(Ok(config)) = msg {
            self.preferred.clone_from(&config.node);
            return;
        }
        let result = match msg {
            Msg::Starting(phase) if self.starting => {
                self.phase = Some(*phase);
                return;
            }
            Msg::Started(result) if self.starting => result,
            _ => return,
        };
        self.starting = false;
        self.phase = None;
        match result {
            Ok(summary) => {
                if self.copy_url
                    && let Some(ctx) = &self.ctx
                {
                    ctx.copy_text(summary.url.clone());
                }
                cx.shell.reopening = None;
                match &self.ctx {
                    Some(ctx) if !theme::reduced_motion(ctx) => {
                        self.established = Some(ctx.input(|i| i.time));
                    }
                    _ => cx.go(Screen::Tunnels),
                }
            }
            Err(code) => self.error = Some(*code),
        }
    }

    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx<'_>) {
        if let Some(at) = self.established {
            let left = HOLD - (ui.input(|i| i.time) - at);
            if left <= 0.0 {
                cx.go(Screen::Tunnels);
            } else {
                // Every frame, not just at the end: the stagger lands in the middle.
                ui.ctx().request_repaint();
            }
        }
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
        let hint = cx.shell.t(Key::ForwardHostHint);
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
                let host = input(
                    ui,
                    &mut self.host,
                    "host",
                    "localhost",
                    font.clone(),
                    vec2(12.0, 8.0),
                    Some(total - 78.0 - colon - 24.0),
                );
                label_input(&host, &cx.shell.t(Key::ForwardHost));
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
                ((), host.has_focus() || port.has_focus())
            })
            .inner
        });
        ui.label(rich(&hint, ui_font(11.0, Weight::Regular), t.muted));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            let current = (requested_host(&self.host), check_port(&self.port));
            for (label, host, port, tip) in TARGETS {
                let active = current == (requested_host(host), PortCheck::Ok(port));
                if target_chip(ui, label, active, &cx.shell.t(tip), t).clicked() {
                    host.clone_into(&mut self.host);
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
                t.ink(accent::RED),
            ));
        }
    }

    fn public_subdomain(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens) {
        field_label(ui, &cx.shell.t(Key::PublicSubdomain), t);
        let own = cx.shell.limits.as_ref().and_then(|l| l.domain.clone());
        let options = self.domains(own.as_deref());
        let chosen = self.domain(cx.shell);
        let domain = chosen.as_ref().map(|(d, _)| d.clone());
        let suffix = domain
            .as_ref()
            .map_or_else(|| "—".to_owned(), |d| format!(".{d}"));
        let font = mono(15.0, Weight::Medium);
        // The dropdown's arrow and gap, when there is a list to drop.
        let arrow = if options.is_empty() { 0.0 } else { 22.0 };
        let suffix_width = ui
            .painter()
            .layout_no_wrap(suffix.clone(), font.clone(), t.muted)
            .size()
            .x
            + 26.0
            + arrow;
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
                // The whole segment is the dropdown: no button inside a field.
                let size = vec2(ui.available_width(), field.rect.height());
                let sense = if options.is_empty() {
                    Sense::hover()
                } else {
                    Sense::click()
                };
                let (rect, segment) = ui.allocate_exact_size(size, sense);
                segment.widget_info(|| {
                    let mut info = WidgetInfo::labeled(Role::ComboBox, true, &suffix);
                    info.current_text_value = Some(suffix.clone());
                    info
                });
                tag(&segment, "subdomain-suffix");
                let open = if options.is_empty() {
                    false
                } else {
                    let limits: Vec<Option<String>> = options
                        .iter()
                        .map(|(_, pick)| self.limits(pick, cx))
                        .collect();
                    let picked = domain_menu(
                        &segment,
                        rect.width(),
                        &options,
                        &limits,
                        chosen.as_ref(),
                        &mut self.domain_query,
                        cx,
                        t,
                    );
                    if let Some(pick) = &picked {
                        self.picked = Some(pick.clone());
                    }
                    egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&segment))
                };
                if !open {
                    self.domain_query.clear();
                }
                domain_segment(ui, &segment, &suffix, &font, !options.is_empty(), open, t);
                if domain.is_none() {
                    segment.on_hover_text(cx.shell.t(Key::DomainUnpublished));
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
            SubdomainCheck::Ok(_) => t.ink(accent::GREEN),
            SubdomainCheck::Rejected(_) => t.ink(accent::RED),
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

    /// Every domain on offer: the configured backend's first when the directory lacks it, then
    /// each node's.
    fn domains(&self, own: Option<&str>) -> Vec<(String, Pick)> {
        let mut out = Vec::new();
        if let Some(own) = own
            && !self.nodes.iter().any(|n| n.domain == own)
        {
            out.push((own.to_owned(), Pick::Backend));
        }
        // One row per domain: the list says where the name lives, and two nodes on one domain
        // issue the same URLs. The first listed serves it.
        for node in &self.nodes {
            if !out.iter().any(|(d, _)| *d == node.domain) {
                out.push((node.domain.clone(), Pick::Node(node.id.clone())));
            }
        }
        out
    }

    /// The user's pick, else the node `config.toml` prefers, else a self-hosted backend (one the
    /// directory does not list), else the node with the lowest ping, else the configured backend's
    /// domain, else the first.
    fn domain(&self, shell: &Shell) -> Option<(String, Pick)> {
        let own = shell.limits.as_ref().and_then(|l| l.domain.as_deref());
        let options = self.domains(own);
        // By domain, because `domains` keeps one row per domain and it may name another node's id.
        let domain_of = |id: &str| self.nodes.iter().find(|n| n.id == id).map(|n| &n.domain);
        // The fastest node with room; the fastest of all only when every one is busy.
        let fastest_of = |skip_busy: bool| {
            self.nodes
                .iter()
                .filter(|n| !(skip_busy && busy(n)))
                .filter_map(|n| shell.pings.get(&n.url).map(|ms| (ms, &n.domain)))
                .min_by_key(|(ms, _)| **ms)
                .map(|(_, d)| d)
        };
        let fastest = fastest_of(true).or_else(|| fastest_of(false));
        self.picked
            .as_ref()
            .and_then(|p| options.iter().find(|(_, q)| q == p))
            .or_else(|| {
                let preferred = domain_of(self.preferred.as_deref()?)?;
                options.iter().find(|(d, _)| d == preferred)
            })
            .or_else(|| options.iter().find(|(_, q)| *q == Pick::Backend))
            .or_else(|| options.iter().find(|(d, _)| Some(d) == fastest))
            .or_else(|| options.iter().find(|(d, _)| Some(d.as_str()) == own))
            .or(options.first())
            .cloned()
    }

    /// What a dropdown row says about its server's limits: the directory's numbers for a node, the
    /// configured backend's own `/v1/meta` for it.
    fn limits(&self, pick: &Pick, cx: &Cx<'_>) -> Option<String> {
        let lang = cx.shell.lang;
        match pick {
            Pick::Node(id) => {
                let node = self.nodes.iter().find(|n| &n.id == id)?;
                limits_summary(
                    lang,
                    node.tunnel_duration_ms,
                    node.max_concurrent_per_source,
                    node.max_creates_per_hour_per_source,
                )
            }
            Pick::Backend => {
                let meta = cx.shell.limits.as_ref()?;
                limits_summary(
                    lang,
                    Some(meta.tunnel_duration_ms),
                    Some(meta.max_concurrent_per_source),
                    Some(meta.max_creates_per_hour_per_source),
                )
            }
        }
    }

    /// The node to provision through, when one was picked from the directory.
    fn node(&self, shell: &Shell) -> Option<&Node> {
        match self.domain(shell)? {
            (_, Pick::Node(id)) => self.nodes.iter().find(|n| n.id == id),
            (_, Pick::Backend) => None,
        }
    }

    fn buttons(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens) {
        let label = cx.shell.t(if self.starting {
            Key::Starting
        } else {
            Key::StartTunnel
        });
        let start = Button {
            enabled: can_start(&self.port, &self.subdomain)
                && !self.starting
                && self.established.is_none(),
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
                local_host: requested_host(&self.host),
                backend: self.node(cx.shell).map(|n| n.url.clone()),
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
        let mut command = equivalent_command(&self.port, &self.host, &self.subdomain, None, None);
        if let Some(node) = self.node(cx.shell) {
            command.push_str(&format!(" --node {}", node.id));
        }
        Frame::new()
            .fill(t.field)
            .stroke(Stroke::new(HAIRLINE, t.hair))
            .corner_radius(CornerRadius::same(radius::MD))
            .inner_margin(Margin::symmetric(15, 13))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let font = mono(12.5, Weight::Regular);
                let mut job = LayoutJob::default();
                job.append("$ ", 0.0, format(&font, t.ink(accent::GREEN)));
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
                Key::StepLocating,
                Key::StepRegistering,
                Key::StepEstablished,
            ];
            // The last step is never active: reaching it is `Started`, after which all four are done.
            let now = ui.input(|i| i.time);
            let at = match self.phase {
                _ if let Some(t0) = self.established => {
                    if now - t0 < STAGGER {
                        3
                    } else {
                        steps.len()
                    }
                }
                None | Some(StartPhase::Claiming) => 0,
                Some(StartPhase::Locating) => 1,
                Some(StartPhase::Registering) => 2,
            };
            let lit = self.starting || self.established.is_some();
            for (i, key) in steps.into_iter().enumerate() {
                let (active, done) = (lit && i == at, lit && i < at);
                step(ui, &cx.shell.t(key), active, done, t);
            }
        });
    }
}

/// The suffix half of the subdomain field: the domain, and a chevron when it opens a list.
fn domain_segment(
    ui: &Ui,
    response: &Response,
    suffix: &str,
    font: &FontId,
    drops: bool,
    open: bool,
    t: &Tokens,
) {
    let k = ease(ui, response.id, drops && (open || response.hovered()), 0.16);
    let (painter, rect) = (ui.painter(), response.rect);
    let r = radius::FIELD;
    let corner = CornerRadius {
        nw: 0,
        sw: 0,
        ne: r,
        se: r,
    };
    painter.rect_filled(
        rect.shrink(HAIRLINE),
        corner,
        t.hover_fill.gamma_multiply(k),
    );
    painter.line_segment(
        [rect.left_top(), rect.left_bottom()],
        Stroke::new(HAIRLINE, t.hair),
    );
    let ink = mix(t.muted, t.text, k);
    let galley = painter.layout_no_wrap(suffix.to_owned(), font.clone(), ink);
    let text_at = pos2(rect.left() + 13.0, rect.center().y - galley.size().y / 2.0);
    painter.galley(text_at, galley, ink);
    if drops {
        // A thin chevron, flipped while the list is open.
        let c = pos2(rect.right() - 17.0, rect.center().y);
        let dy = if open { -2.2 } else { 2.2 };
        painter.line(
            vec![c + vec2(-4.0, -dy), c + vec2(0.0, dy), c + vec2(4.0, -dy)],
            Stroke::new(1.5, ink),
        );
    }
}

/// The list under the domain segment: a search box over a scrolling list. Returns what was clicked.
#[allow(clippy::too_many_arguments)] // shortcut: one call site; bundle into a struct if a second appears.
fn domain_menu(
    anchor: &Response,
    width: f32,
    options: &[(String, Pick)],
    limits: &[Option<String>],
    chosen: Option<&(String, Pick)>,
    query: &mut String,
    cx: &Cx<'_>,
    t: &Tokens,
) -> Option<Pick> {
    let frame = Frame::new()
        .fill(t.popover)
        .stroke(Stroke::new(HAIRLINE, t.popover_edge))
        .corner_radius(CornerRadius::same(radius::MD))
        .inner_margin(Margin::same(5))
        .shadow(egui::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(if t.dark { 110 } else { 40 }),
        });
    let mut picked = None;
    egui::Popup::menu(anchor)
        .align(egui::RectAlign::BOTTOM_END)
        .gap(6.0)
        .width(width.max(220.0))
        .frame(frame)
        // The search box takes clicks, so only a click outside (or a pick) closes the list.
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            // Wide enough for the longest domain or limits line: check 28, text, 16.
            let width = |text: &str, font: FontId| {
                ui.painter()
                    .layout_no_wrap(text.to_owned(), font, t.text)
                    .size()
                    .x
            };
            let needed = options
                .iter()
                .zip(limits)
                .map(|((domain, _), limits)| {
                    let name = width(&format!(".{domain}"), mono(13.0, Weight::Medium));
                    let line = limits
                        .as_deref()
                        .map_or(0.0, |l| width(l, ui_font(11.0, Weight::Regular)));
                    28.0 + name.max(line) + 16.0
                })
                .fold(0.0, f32::max);
            ui.set_min_width(needed);
            let search = field_frame(ui, |ui| {
                let hint = cx.shell.t(Key::SearchServers);
                let font = ui_font(12.0, Weight::Regular);
                let r = input(ui, query, "domain-search", &hint, font, vec2(10.0, 6.0), None);
                let focused = r.has_focus();
                (r, focused)
            });
            // Opening the list puts the cursor in the box, so typing filters at once.
            if anchor.clicked() {
                search.request_focus();
            }
            ui.add_space(3.0);
            let shown: Vec<_> = options
                .iter()
                .zip(limits)
                .filter(|((domain, _), _)| matches_query(query, &[domain]))
                .collect();
            if shown.is_empty() {
                ui.label(rich(
                    cx.shell.t(Key::NoServerMatches),
                    ui_font(11.5, Weight::Regular),
                    t.muted,
                ));
            }
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
            for ((domain, pick), limits) in shown {
                let label = format!(".{domain}");
                let on = chosen.is_some_and(|(_, p)| p == pick);
                let height = if limits.is_some() { 48.0 } else { 34.0 };
                let (rect, row) =
                    ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
                row.widget_info(|| WidgetInfo::selected(Role::MenuItem, true, on, &label));
                if let Some(limits) = limits {
                    row.ctx.accesskit_node_builder(row.id, |node| {
                        node.set_description(limits.clone());
                    });
                }
                let hover = ease(ui, row.id, row.hovered(), 0.12);
                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    CornerRadius::same(radius::XS),
                    // The chosen row keeps a wash, so it reads as selected without the pointer.
                    t.hover_row.gamma_multiply(if on { 1.0 } else { hover }),
                );
                if on {
                    let c = pos2(rect.left() + 14.0, rect.center().y);
                    painter.line(
                        vec![
                            c + vec2(-4.0, 0.0),
                            c + vec2(-1.2, 2.8),
                            c + vec2(4.0, -3.0),
                        ],
                        Stroke::new(1.6, accent::GREEN),
                    );
                }
                let name = painter.layout_no_wrap(
                    label.clone(),
                    mono(13.0, Weight::Medium),
                    if on { t.ink(accent::GREEN) } else { t.text },
                );
                let line = limits.as_deref().map(|l| {
                    painter.layout_no_wrap(l.to_owned(), ui_font(11.0, Weight::Regular), t.muted)
                });
                let block = name.size().y + line.as_ref().map_or(0.0, |l| 3.0 + l.size().y);
                let y = rect.center().y - block / 2.0;
                let below = y + name.size().y + 3.0;
                painter.galley(pos2(rect.left() + 28.0, y), name, t.text);
                if let Some(line) = line {
                    painter.galley(pos2(rect.left() + 28.0, below), line, t.muted);
                }
                if row.clicked() {
                    picked = Some(pick.clone());
                    ui.close();
                }
            }
                });
        });
    picked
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

fn target_chip(ui: &mut Ui, label: &str, active: bool, tooltip: &str, t: &Tokens) -> Response {
    let font = mono(11.5, Weight::Medium);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
    let size = galley.size() + vec2(24.0, 12.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, active, label));
    let hover = ease(ui, response.id, response.hovered(), 0.18);
    let painter = ui.painter().clone();
    let corner = CornerRadius::same(radius::PILL);
    painter.rect_filled(rect, corner, mix(t.chip, t.hover_strong, hover));
    let (border, ink) = if active {
        (accent::GREEN.gamma_multiply(0.5), t.ink(accent::GREEN))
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
fn step(ui: &mut Ui, label: &str, active: bool, done: bool, t: &Tokens) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 11.0;
        let (rect, _) = ui.allocate_exact_size(vec2(17.0, 17.0), Sense::hover());
        let k = ease(ui, ui.scope_id().with(("step", label)), active || done, 0.3);
        let solid = ease(ui, ui.scope_id().with(("step-done", label)), done, 0.3);
        let spin = active && !theme::reduced_motion(ui.ctx());
        let (c, r) = (rect.center(), 8.5 - HAIRLINE);
        let painter = ui.painter();
        // Active: a faint fill under a spinning arc (a still ring under reduced motion). Done: solid
        // green with a check.
        let fill = 0.15 * k + 0.85 * solid;
        painter.circle_filled(c, 8.5, accent::GREEN.gamma_multiply(fill));
        let ring = if spin {
            t.idle
        } else {
            mix(t.idle, accent::GREEN, k)
        };
        painter.circle_stroke(c, r, Stroke::new(1.0, ring));
        if spin {
            let start = ui.input(|i| i.time) as f32 * std::f32::consts::TAU;
            let arc = (0..=16)
                .map(|i| {
                    let a = start + i as f32 / 16.0 * std::f32::consts::FRAC_PI_2 * 1.5;
                    c + r * vec2(a.cos(), a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(arc, Stroke::new(1.8, accent::GREEN)));
            ui.ctx().request_repaint();
        }
        if solid > 0.0 {
            let tick = vec![
                c + vec2(-3.6, 0.2),
                c + vec2(-1.1, 2.8),
                c + vec2(3.8, -2.6),
            ];
            let ink = Color32::WHITE.gamma_multiply(solid);
            painter.add(egui::Shape::line(tick, Stroke::new(1.6, ink)));
        }
        let ink = if active || done { t.text } else { t.muted };
        ui.add(Label::new(rich(label, ui_font(12.0, Weight::Regular), ink)).wrap());
    });
}
