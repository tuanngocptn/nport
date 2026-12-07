//! The six screens (spec §3). Each owns state that resets every time it opens (spec §2.5):
//! `open` builds it fresh and asks the backend for what it shows, `on_msg` sees every message after
//! the shell has, and `show` draws it below the toolbar.

pub mod history;
pub mod inspector;
pub mod new_tunnel;
pub mod nodes;
pub mod settings;
pub mod tunnels;

use egui::Ui;

use crate::backend::Msg;
use crate::{Cx, Screen};

#[derive(Debug, Default)]
pub struct States {
    pub tunnels: tunnels::State,
    pub new_tunnel: new_tunnel::State,
    pub inspector: inspector::State,
    pub nodes: nodes::State,
    pub history: history::State,
    pub settings: settings::State,
}

impl States {
    pub fn open(&mut self, screen: Screen, cx: &mut Cx<'_>) {
        match screen {
            Screen::Tunnels => self.tunnels = tunnels::State::open(cx),
            Screen::NewTunnel => self.new_tunnel = new_tunnel::State::open(cx),
            Screen::Inspector => self.inspector = inspector::State::open(cx),
            Screen::Nodes => self.nodes = nodes::State::open(cx),
            Screen::History => self.history = history::State::open(cx),
            Screen::Settings => self.settings = settings::State::open(cx),
        }
    }

    /// Every screen sees every message: a start that finishes after its form closed still lands.
    pub fn on_msg(&mut self, msg: &Msg, cx: &mut Cx<'_>) {
        self.tunnels.on_msg(msg, cx);
        self.new_tunnel.on_msg(msg, cx);
        self.inspector.on_msg(msg, cx);
        self.nodes.on_msg(msg, cx);
        self.history.on_msg(msg, cx);
        self.settings.on_msg(msg, cx);
    }

    pub fn show(&mut self, screen: Screen, ui: &mut Ui, cx: &mut Cx<'_>) {
        match screen {
            Screen::Tunnels => self.tunnels.show(ui, cx),
            Screen::NewTunnel => self.new_tunnel.show(ui, cx),
            Screen::Inspector => self.inspector.show(ui, cx),
            Screen::Nodes => self.nodes.show(ui, cx),
            Screen::History => self.history.show(ui, cx),
            Screen::Settings => self.settings.show(ui, cx),
        }
    }
}

/// The common scrolling body: padding 24, the only scroll area in the window (spec §2.1).
pub fn scroll_body<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin::same(24))
                .show(ui, add)
                .inner
        })
        .inner
}

/// An error as a person reads it: the sentence in their language, then the registry code small and
/// muted beneath it, for a bug report (D18). Full width, so a long sentence wraps instead of
/// stretching the column.
pub fn error_card(ui: &mut Ui, lang: crate::i18n::Lang, code: crate::backend::ErrorCode) {
    use crate::theme::fonts::{Weight, mono, ui as ui_font};
    use crate::theme::{self, HAIRLINE, accent, radius};
    use crate::widgets::rich;
    let t = theme::tokens(ui.ctx());
    egui::Frame::new()
        .fill(t.card)
        .stroke(egui::Stroke::new(HAIRLINE, t.hair))
        .corner_radius(egui::CornerRadius::same(radius::MD))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add(
                egui::Label::new(rich(
                    crate::i18n::errors::describe(lang, code),
                    ui_font(12.5, Weight::Medium),
                    t.ink(accent::RED),
                ))
                .wrap(),
            );
            ui.label(rich(code.as_str(), mono(10.5, Weight::Regular), t.muted));
        });
}
