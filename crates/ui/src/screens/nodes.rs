//! Nodes (spec §3.5): the network's three numbers, the directory's rows, and preferring one.
//!
//! A preference is written to `node` in `~/.nport/config.toml`, the key the CLI reads — merged into
//! a fresh read of the whole file, never written alone (spec §7 rule 5).

use egui::{Align, Layout, Margin, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use crate::Cx;
use crate::backend::{Config, Msg, Node, NodeListResponse, NodeStatus, Request};
use crate::i18n::Key;
use crate::shell::{docs_url, open};
use crate::state::nodes::{
    NodeAction, directory_state, matches_query, node_action, slots_available,
};
use crate::theme::fonts::{Weight, mono, ui as ui_font};
use crate::theme::{self, Tokens, accent, radius};
use crate::widgets::{Button, card, dot, eyebrow, field_frame, input, meter, rich, tag};

#[derive(Debug, Default)]
pub struct State {
    directory: Option<NodeListResponse>,
    unreachable: bool,
    fetching: bool,
    /// The node `config.toml` prefers, as last read or chosen here.
    preferred: Option<String>,
    /// A choice waiting for a fresh read of the config, to merge into before writing.
    pending: Option<Option<String>>,
    /// The search box over the list.
    query: String,
}

impl State {
    pub fn open(cx: &mut Cx<'_>) -> State {
        cx.send(Request::ListNodes);
        cx.send(Request::ReadSettings);
        State {
            fetching: true,
            ..State::default()
        }
    }

    pub fn on_msg(&mut self, msg: &Msg, cx: &mut Cx<'_>) {
        match msg {
            Msg::Nodes(Ok(directory)) => {
                self.unreachable = false;
                self.directory = Some(directory.clone());
                self.fetching = false;
            }
            Msg::Nodes(Err(_)) => {
                self.unreachable = true;
                self.directory = Some(NodeListResponse {
                    network: None,
                    nodes: Vec::new(),
                    refresh_after_ms: 0,
                });
                self.fetching = false;
            }
            Msg::Settings(Ok(config)) => match self.pending.take() {
                Some(node) => cx.send(Request::WriteSettings(Config {
                    node,
                    ..config.clone()
                })),
                None => self.preferred.clone_from(&config.node),
            },
            // A failed read drops the choice silently, as the old app did.
            Msg::Settings(Err(_)) => self.pending = None,
            _ => {}
        }
    }

    fn refresh(&mut self, cx: &mut Cx<'_>) {
        self.fetching = true;
        cx.send(Request::ListNodes);
    }

    /// Optimistic: the badge moves now; the file is read, merged and written after.
    fn prefer(&mut self, node: Option<String>, cx: &mut Cx<'_>) {
        self.preferred.clone_from(&node);
        self.pending = Some(node);
        cx.send(Request::ReadSettings);
    }

    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx<'_>) {
        let t = theme::tokens(ui.ctx());
        let state = directory_state(self.directory.as_ref(), self.unreachable);
        super::scroll_body(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 16.0;

            // First on the screen so people see it. Running a node is a terminal job, so the app
            // only points at the guide on the site.
            card(ui, Margin::same(16), true, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 7.0;
                ui.label(rich(
                    cx.shell.t(Key::RunNode),
                    ui_font(12.5, Weight::Medium),
                    t.text,
                ));
                ui.label(rich(
                    cx.shell.t(Key::RunNodeBody),
                    ui_font(11.5, Weight::Regular),
                    t.muted,
                ));
                ui.add_space(3.0);
                let label = cx.shell.t(Key::RunNodeGuide);
                let button = Button {
                    font: ui_font(11.5, Weight::Medium),
                    padding: vec2(14.0, 6.0),
                    corner: radius::PILL,
                    ink: Some(t.text),
                    ..Button::chip(&label)
                }
                .show(ui);
                tag(&button, "action:run-node-guide");
                if button.clicked() {
                    open(ui, &docs_url(cx.shell.lang, "operator"));
                }
            });

            self.stats(ui, cx, &t);
            self.head(ui, cx, &t);

            // The state as a handle, because the screen's own words are translated (spec §6.2).
            let (_, marker) = ui.allocate_exact_size(vec2(0.0, 0.0), Sense::hover());
            marker.widget_info(|| WidgetInfo::labeled(Role::Group, true, state.id()));
            tag(&marker, &format!("directory-state:{}", state.id()));
            // Zero-sized, so it takes back the gap it was given.
            ui.add_space(-ui.spacing().item_spacing.y);

            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                match (state.message(), &self.directory) {
                    (None, Some(directory)) => {
                        let mut choice = None;
                        let shown: Vec<&Node> = directory
                            .nodes
                            .iter()
                            .filter(|n| matches_query(&self.query, &[&n.domain, &n.url, &n.id]))
                            .collect();
                        if shown.is_empty() {
                            card(ui, Margin::same(16), true, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(rich(
                                    cx.shell.t(Key::NoServerMatches),
                                    ui_font(11.5, Weight::Regular),
                                    t.muted,
                                ));
                            });
                        }
                        // Its own scroll, so a long directory does not push the rest off the page.
                        egui::ScrollArea::vertical()
                            .id_salt("node-list")
                            .max_height(420.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for node in shown {
                                    let preferred =
                                        self.preferred.as_deref() == Some(node.id.as_str());
                                    let ping = cx.shell.pings.get(&node.url).copied();
                                    if node_row(ui, node, ping, preferred, cx, &t) {
                                        choice = Some(if preferred {
                                            None
                                        } else {
                                            Some(node.id.clone())
                                        });
                                    }
                                }
                            });
                        if let Some(choice) = choice {
                            self.prefer(choice, cx);
                        }
                    }
                    (message, _) => {
                        let text = message.map_or_else(String::new, |key| cx.shell.t(key));
                        card(ui, Margin::same(16), true, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(rich(text, ui_font(11.5, Weight::Regular), t.muted));
                        });
                    }
                }
            });

            card(ui, Margin::same(16), true, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 7.0;
                ui.label(rich(
                    cx.shell.t(Key::HowNodesWork),
                    ui_font(12.5, Weight::Medium),
                    t.text,
                ));
                ui.label(rich(
                    cx.shell.t(Key::HowNodesWorkBody),
                    ui_font(11.5, Weight::Regular),
                    t.muted,
                ));
            });
        });
    }

    fn stats(&self, ui: &mut Ui, cx: &Cx<'_>, t: &Tokens) {
        let network = self.directory.as_ref().and_then(|d| d.network.as_ref());
        let stats = [
            (
                Key::NodesOnline,
                network.map(|n| n.nodes_online.to_string()),
            ),
            (
                Key::SlotsAvailable,
                slots_available(network).map(|n| n.to_string()),
            ),
            (
                Key::BestLatency,
                cx.shell.pings.values().min().map(|ms| format!("{ms} ms")),
            ),
        ];
        let width = (ui.available_width() - 2.0 * 12.0) / 3.0;
        // Top-aligned: a centred row re-centres each card on the height the previous one grew it to.
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for (key, value) in stats {
                // Top-down, or the card inherits the row's layout and its value sits beside its label.
                ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                    card(ui, Margin::same(16), true, |ui| {
                        ui.set_width(width - 32.0);
                        ui.spacing_mut().item_spacing.y = 6.0;
                        ui.label(rich(
                            cx.shell.t(key),
                            ui_font(11.0, Weight::Regular),
                            t.muted,
                        ));
                        let value = value.unwrap_or_else(|| "—".to_owned());
                        ui.label(
                            rich(value, mono(21.0, Weight::Semibold), t.text)
                                .extra_letter_spacing(-0.42),
                        );
                    });
                });
            }
        });
    }

    fn head(&mut self, ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            eyebrow(ui, &cx.shell.t(Key::RelayNodes));
            let host = self
                .directory
                .as_ref()
                .and_then(|d| d.nodes.first())
                .map_or("—", |n| strip_scheme(&n.url));
            ui.label(rich(host, ui_font(11.0, Weight::Regular), t.muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = cx.shell.t(if self.fetching {
                    Key::Rechecking
                } else {
                    Key::RecheckAll
                });
                let button = Button {
                    font: ui_font(11.5, Weight::Medium),
                    padding: vec2(14.0, 6.0),
                    corner: radius::PILL,
                    enabled: !self.fetching,
                    ink: Some(t.text),
                    ..Button::chip(&label)
                }
                .show(ui);
                tag(&button, "action:recheck-nodes");
                if button.clicked() {
                    self.refresh(cx);
                }
                field_frame(ui, |ui| {
                    let hint = cx.shell.t(Key::SearchServers);
                    let font = ui_font(11.5, Weight::Regular);
                    let r = input(
                        ui,
                        &mut self.query,
                        "node-search",
                        &hint,
                        font,
                        vec2(10.0, 5.0),
                        Some(180.0),
                    );
                    let focused = r.has_focus();
                    ((), focused)
                });
            });
        });
    }
}

fn strip_scheme(url: &str) -> &str {
    url.trim_start_matches("https://")
        .trim_start_matches("http://")
}

/// One node. Returns whether its button was clicked.
fn node_row(
    ui: &mut Ui,
    node: &Node,
    ping: Option<u64>,
    preferred: bool,
    cx: &Cx<'_>,
    t: &Tokens,
) -> bool {
    let mut clicked = false;
    card(ui, Margin::symmetric(18, 16), false, |ui| {
        ui.set_width(ui.available_width());
        let action = node_action(node.status, preferred);
        let label = cx.shell.t(action.key());
        // The widest of every label a row can show, so preferring one does not shift its columns.
        let button_w = [
            NodeAction::Offline,
            NodeAction::Preferred,
            NodeAction::Prefer,
        ]
        .into_iter()
        .map(|a| {
            ui.painter()
                .layout_no_wrap(cx.shell.t(a.key()), ui_font(12.0, Weight::Medium), t.text)
                .size()
                .x
        })
        .fold(0.0, f32::max)
            + 30.0;
        let gap = 16.0;
        let fixed = 9.0 + 92.0 + 130.0 + button_w + gap * 4.0;
        let name_w = (ui.available_width() - fixed).max(210.0);
        // Top-aligned like a table row: egui centres a child on its size before it is laid out,
        // and `with_layout` would centre in all the height left on the screen.
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 0.0),
            Layout::left_to_right(Align::Min).with_main_wrap(true),
            |ui| {
                ui.spacing_mut().item_spacing = vec2(gap, 10.0);
                // As tall as the name's line, so the dot sits on it.
                let (rect, _) = ui.allocate_exact_size(vec2(9.0, 17.0), Sense::hover());
                let color = match node.status {
                    NodeStatus::Up => accent::GREEN,
                    NodeStatus::Degraded => accent::ORANGE,
                    NodeStatus::Down => accent::RED,
                };
                dot(ui, rect.center(), 9.0, color, false, false);

                column(ui, name_w, 5.0, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        // The domain is the server's name (ADR-0111); the id is in `--node` and the tag.
                        ui.label(rich(&node.domain, ui_font(13.5, Weight::Medium), t.text));
                        if preferred {
                            badge(ui, &cx.shell.t(Key::Preferred));
                        }
                    });
                    ui.add(
                        egui::Label::new(rich(&node.url, mono(11.0, Weight::Regular), t.muted))
                            .truncate(),
                    );
                    if let Some(message) = &node.message {
                        super::tunnels::operator_message(ui, message, t);
                    }
                });
                let ping = ping.map_or_else(|| "—".to_owned(), |ms| format!("{ms} ms"));
                fact(ui, &cx.shell.t(Key::Latency), &ping, t);
                capacity(ui, node, cx, t);

                let button = Button {
                    font: ui_font(12.0, Weight::Medium),
                    padding: vec2(15.0, 8.0),
                    corner: radius::SM,
                    enabled: node.status != NodeStatus::Down,
                    width: Some(button_w),
                    ink: Some(t.text),
                    ..Button::chip(&label)
                }
                .show(ui);
                tag(&button, &format!("action:prefer-{}", node.id));
                clicked = button.clicked();
            },
        );
    });
    clicked
}

fn column(ui: &mut Ui, width: f32, gap: f32, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = gap;
        add(ui);
    });
}

fn fact(ui: &mut Ui, label: &str, value: &str, t: &Tokens) {
    column(ui, 92.0, 5.0, |ui| {
        ui.label(rich(label, ui_font(10.0, Weight::Regular), t.muted));
        ui.label(rich(value, mono(12.0, Weight::Medium), t.text));
    });
}

fn capacity(ui: &mut Ui, node: &Node, cx: &Cx<'_>, t: &Tokens) {
    let tunnels = cx.shell.t(Key::Capacity);
    // Known iff both numbers are present and the total is above zero.
    let known = match (node.active_tunnels, node.max_active_tunnels) {
        (Some(used), Some(cap)) if cap > 0 => Some((used, cap)),
        _ => None,
    };
    column(ui, 130.0, 6.0, |ui| {
        ui.horizontal(|ui| {
            ui.label(rich(&tunnels, ui_font(10.0, Weight::Regular), t.muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let value = known.map_or_else(
                    || "—".to_owned(),
                    |(used, cap)| {
                        cx.shell.text(
                            Key::SlotsCount,
                            &[("used", used.to_string()), ("total", cap.to_string())],
                        )
                    },
                );
                ui.label(rich(value, mono(10.0, Weight::Regular), t.text));
            });
        });
        meter(
            ui,
            known.map(|(used, cap)| used as f32 / cap as f32),
            &format!("{} {tunnels}", node.id),
        );
    });
}

/// The green `PREFERRED` badge: radius 5, green at 18%, 9/590 uppercase.
fn badge(ui: &mut Ui, text: &str) {
    let galley = ui.painter().layout_no_wrap(
        text.to_uppercase(),
        ui_font(9.0, Weight::Semibold),
        theme::tokens(ui.ctx()).ink(accent::GREEN),
    );
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(12.0, 6.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter()
        .rect_filled(rect, 5.0, accent::GREEN.gamma_multiply(0.18));
    ui.painter().galley(
        pos2(rect.left() + 6.0, rect.top() + 3.0),
        galley,
        accent::GREEN,
    );
}
