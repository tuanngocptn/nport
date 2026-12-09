//! The NPort desktop app's UI (`docs/DESKTOP_PORT.md`, spec in `docs/DESKTOP_SPEC.md`).
//!
//! [`App`] owns the shell state that survives navigation (spec §2.5) and a [`backend::Backend`]; each
//! screen owns state that resets every time it opens. `apps/desktop` is the thin binary around it.

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::print_stderr
)]

pub mod backend;
pub mod format;
pub mod i18n;
pub mod screens;
pub mod shell;
pub mod state;
pub mod theme;
pub mod update;
pub mod widgets;

use std::collections::{HashMap, VecDeque};

use backend::{Backend, Exchange, MetaResponse, Msg, NetworkCapacity, Request};
use i18n::{Key, Lang};
use state::tunnels::{self, Row};

/// The app's own version, shown in the sidebar.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Exchanges the window keeps, newest first — the same bound as core's inspector (spec §3.3).
pub const KEEP: usize = nport_core::inspector::DEFAULT_CAPACITY;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Screen {
    #[default]
    Tunnels,
    NewTunnel,
    Inspector,
    Nodes,
    History,
    Settings,
}

impl Screen {
    /// The five nav rows, in sidebar order. New Tunnel is reached by its button, not a row.
    pub const NAV: [Screen; 5] = [
        Screen::Tunnels,
        Screen::Inspector,
        Screen::Nodes,
        Screen::History,
        Screen::Settings,
    ];

    /// The test hook id (`screen:<id>`), as the old app spelled it.
    pub const fn id(self) -> &'static str {
        match self {
            Screen::Tunnels => "tunnels",
            Screen::NewTunnel => "new",
            Screen::Inspector => "inspector",
            Screen::Nodes => "nodes",
            Screen::History => "history",
            Screen::Settings => "settings",
        }
    }

    pub const fn title(self) -> Key {
        match self {
            Screen::Tunnels => Key::TitleTunnels,
            Screen::NewTunnel => Key::TitleNew,
            Screen::Inspector => Key::TitleInspector,
            Screen::Nodes => Key::TitleNodes,
            Screen::History => Key::TitleHistory,
            Screen::Settings => Key::TitleSettings,
        }
    }
}

/// One captured exchange and the tunnel it went through.
#[derive(Debug, Clone, PartialEq)]
pub struct Captured {
    pub subdomain: String,
    pub exchange: Exchange,
}

/// A History "Reopen": New Tunnel's form, prefilled, not started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefill {
    pub port: String,
    pub host: String,
    pub subdomain: String,
}

/// State that survives navigation (spec §2.5).
#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    pub lang: Lang,
    pub onboarding: bool,
    pub rows: Vec<Row>,
    /// Shown in the Tunnels error banner as a sentence in [`Self::lang`], code beneath (D18).
    pub tunnels_error: Option<backend::ErrorCode>,
    /// Newest first, at most [`KEEP`].
    pub exchanges: VecDeque<Captured>,
    /// Paused drops incoming exchanges: no buffer, no replay.
    pub live: bool,
    pub limits: Option<MetaResponse>,
    pub capacity: Option<NetworkCapacity>,
    /// Round trip in ms by node URL, for the directory last fetched. Nodes and New Tunnel share it.
    pub pings: HashMap<String, u64>,
    pub reopening: Option<Prefill>,
    /// GitHub stars; `None` is unknown and renders `—`.
    pub stars: Option<u64>,
    /// The updater, as the sidebar's version row shows it (ADR-0082).
    pub update: update::Status,
    /// Framed on the site (ADR-0084): no coffee card, star pill or Support section, since the page
    /// around it already asks once (`.claude/DESIGN.md` §9).
    pub embed: bool,
    /// The binary put an icon in the menu bar (macOS) or notification area (Windows).
    pub menu_bar: bool,
    /// Settings' "Keep the menu bar icon": closing the window hides it and tunnels keep serving.
    /// On unless turned off.
    pub keep_menu_bar: bool,
    /// Settings' Appearance. `System` follows the OS, falling back to dark (ADR-0106).
    pub theme: egui::ThemePreference,
    /// The "Move to Applications" panel, offered when the app runs from its disk image (macOS).
    pub moving: Moving,
}

/// Where the "Move to Applications" panel is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Moving {
    /// Not shown: the app is where it can stay, or the user said "Not now".
    #[default]
    No,
    Offered,
    /// Copying; the copy starts and this window closes on success.
    Working,
    Failed,
}

impl Default for Shell {
    fn default() -> Self {
        Shell {
            lang: Lang::En,
            onboarding: false,
            rows: Vec::new(),
            tunnels_error: None,
            exchanges: VecDeque::new(),
            live: true,
            limits: None,
            capacity: None,
            pings: HashMap::new(),
            reopening: None,
            stars: None,
            update: update::Status::Off,
            embed: false,
            menu_bar: false,
            keep_menu_bar: true,
            theme: egui::ThemePreference::System,
            moving: Moving::No,
        }
    }
}

impl Shell {
    pub fn t(&self, key: Key) -> String {
        i18n::t(self.lang, key)
    }

    pub fn text(&self, key: Key, vars: &[i18n::Var<'_>]) -> String {
        i18n::text(self.lang, key, vars)
    }

    /// The menu bar icon's words, in the window's language.
    pub fn menu_bar_items(&self) -> MenuBarItems {
        MenuBarItems {
            coffee: self.t(Key::CoffeeTitle),
            star: self.t(Key::StarOnGithub),
            open: self.t(Key::MenuBarOpen),
            quit: self.t(Key::MenuBarQuit),
            none: self.t(Key::MenuBarNone),
            copy: self.t(Key::Copy),
            copied: self.t(Key::Copied),
        }
    }

    /// The shell's share of a message. Screens see every message after this.
    fn apply(&mut self, msg: &Msg) {
        match msg {
            Msg::Tunnels(Ok(list)) => {
                self.tunnels_error = None;
                for summary in list {
                    tunnels::upsert_summary(&mut self.rows, summary);
                }
            }
            Msg::Tunnels(Err(code)) | Msg::StopFailed(code) => self.tunnels_error = Some(*code),
            Msg::Started(Ok(summary)) => {
                tunnels::upsert_summary(&mut self.rows, summary);
                self.reopening = None;
            }
            Msg::Event { subdomain, event } => {
                tunnels::apply_event(&mut self.rows, subdomain, event)
            }
            Msg::Exchange {
                subdomain,
                exchange,
            } => {
                if self.live {
                    self.exchanges.push_front(Captured {
                        subdomain: subdomain.clone(),
                        exchange: exchange.clone(),
                    });
                    self.exchanges.truncate(KEEP);
                }
            }
            Msg::Limits(limits) => self.limits.clone_from(limits),
            Msg::Capacity(capacity) => self.capacity.clone_from(capacity),
            // Same directory the startup capacity came from, so the sidebar follows every refetch.
            Msg::Nodes(Ok(list)) => {
                self.pings.clear();
                self.capacity.clone_from(&list.network);
            }
            Msg::Ping { url, ms: Some(ms) } => {
                self.pings.insert(url.clone(), *ms);
            }
            Msg::Ping { url, ms: None } => {
                self.pings.remove(url);
            }
            Msg::Stars(count) => self.stars = Some(*count),
            Msg::Update(status) => self.update = status.clone(),
            Msg::Onboarding(show) => self.onboarding = *show,
            Msg::KeepMenuBar(on) => self.keep_menu_bar = *on,
            Msg::Theme(choice) => self.theme = *choice,
            Msg::OfferMove(true) => self.moving = Moving::Offered,
            Msg::Moved(false) => self.moving = Moving::Failed,
            // A language in the config wins. Without one, the window keeps what it started with: the
            // OS locale the binary set, or English (ADR-0103).
            Msg::Settings(Ok(config)) => {
                if let Some(lang) = config.lang.as_deref().and_then(Lang::parse) {
                    self.lang = lang;
                }
            }
            _ => {}
        }
    }
}

/// The menu bar icon's words (ADR-0090): its fixed items, the row shown when no tunnel runs, and
/// each tunnel's copy item before and after a click.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuBarItems {
    pub coffee: String,
    pub star: String,
    pub open: String,
    pub quit: String,
    pub none: String,
    pub copy: String,
    pub copied: String,
}

/// What a screen gets while it draws: the shell, the backend, and a way to navigate.
pub struct Cx<'a> {
    pub shell: &'a mut Shell,
    backend: &'a mut dyn Backend,
    next: Option<Screen>,
}

impl Cx<'_> {
    pub fn send(&mut self, request: Request) {
        self.backend.send(request);
    }

    /// Opens `screen` after this frame, resetting its state.
    pub fn go(&mut self, screen: Screen) {
        self.next = Some(screen);
    }
}

/// The window (spec §2.1): 1200×756, at least 720×480, opaque everywhere (ADR-0050). On macOS the
/// traffic lights float over the sidebar's 40pt top padding, with no title text.
pub fn viewport(icon: Option<egui::IconData>) -> egui::ViewportBuilder {
    let mut builder = egui::ViewportBuilder::default()
        .with_title("NPort")
        .with_app_id("link.nport.desktop")
        .with_inner_size([1200.0, 756.0])
        .with_min_inner_size([720.0, 480.0])
        .with_resizable(true)
        .with_transparent(false);
    if cfg!(target_os = "macos") {
        builder = builder
            .with_fullsize_content_view(true)
            .with_title_shown(false)
            .with_titlebar_shown(false);
    }
    if let Some(icon) = icon {
        builder = builder.with_icon(icon);
    }
    builder
}

pub struct App {
    backend: Box<dyn Backend>,
    pub screen: Screen,
    pub shell: Shell,
    screens: screens::States,
    started: bool,
    /// When the updater last looked; it looks again after [`update::CHECK_EVERY`].
    checked: Option<web_time::Instant>,
    /// The backend has started the new build: this window closes.
    restarting: bool,
    /// Quit was chosen from the menu bar: the close goes through, never to the menu bar.
    quitting: bool,
    /// The Appearance choice last handed to egui. Starts at `System`, which [`theme::install`] set,
    /// so a host that set the theme itself (the screenshot harness) keeps it until a choice arrives.
    applied_theme: egui::ThemePreference,
}

impl App {
    /// The window, on `backend`. Fonts and theme are installed by [`App::boot`] or the caller.
    pub fn new(backend: Box<dyn Backend>) -> App {
        App {
            backend,
            screen: Screen::default(),
            shell: Shell::default(),
            screens: screens::States::default(),
            started: false,
            checked: None,
            restarting: false,
            quitting: false,
            applied_theme: egui::ThemePreference::System,
        }
    }

    /// eframe's entry: installs the theme with the platform font, then the app.
    pub fn boot(cc: &eframe::CreationContext<'_>, backend: Box<dyn Backend>) -> App {
        theme::install(&cc.egui_ctx, &theme::fonts::FontSource::system_or_bundled());
        App::new(backend)
    }

    /// The startup sequence (spec §2.5): settings, onboarding, tunnels, then the numbers fetched once: limits, capacity, stars.
    fn start(&mut self) {
        for request in [
            Request::ReadSettings,
            Request::NeedsOnboarding,
            Request::OfferMove,
            Request::ReadKeepMenuBar,
            Request::ReadTheme,
            Request::ListTunnels,
            Request::ServerLimits,
            Request::NetworkCapacity,
            Request::Stars,
        ] {
            self.backend.send(request);
        }
        let screen = self.screen;
        let mut cx = Cx {
            shell: &mut self.shell,
            backend: self.backend.as_mut(),
            next: None,
        };
        self.screens.open(screen, &mut cx);
    }

    /// Drains the backend into the shell and the screens.
    pub fn pump(&mut self) {
        let messages = self.backend.poll();
        if messages.is_empty() {
            return;
        }
        self.restarting |= messages.iter().any(|msg| {
            matches!(
                msg,
                Msg::Update(update::Status::Installing { .. }) | Msg::Moved(true)
            )
        });
        let mut cx = Cx {
            shell: &mut self.shell,
            backend: self.backend.as_mut(),
            next: None,
        };
        for msg in &messages {
            cx.shell.apply(msg);
            self.screens.on_msg(msg, &mut cx);
        }
        if let Some(next) = cx.next {
            self.navigate(next);
        }
    }

    pub fn navigate(&mut self, screen: Screen) {
        self.screen = screen;
        let mut cx = Cx {
            shell: &mut self.shell,
            backend: self.backend.as_mut(),
            next: None,
        };
        self.screens.open(screen, &mut cx);
    }

    /// One frame of the whole window.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        if !self.started {
            self.started = true;
            self.start();
        }
        self.pump();
        self.update();
        if self.applied_theme != self.shell.theme {
            self.applied_theme = self.shell.theme;
            ui.ctx().set_theme(self.shell.theme);
        }
        if self.restarting {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let screen = self.screen;
        let next = {
            // `screens` is borrowed beside the shell and backend, not through `Cx`.
            let App {
                backend,
                shell,
                screens,
                ..
            } = self;
            let mut cx = Cx {
                shell,
                backend: backend.as_mut(),
                next: None,
            };
            shell::frame(ui, screen, &mut cx, |ui, cx| screens.show(screen, ui, cx));
            cx.next
        };
        if let Some(next) = next {
            self.navigate(next);
        }
        // Countdowns and the lease bar move with the clock (spec §9 item 3).
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(1));
    }

    /// The updater's turn each frame: look when due, and install a staged build once no tunnel is
    /// running — never cutting off a URL somebody is using (ADR-0082).
    fn update(&mut self) {
        let due = self
            .checked
            .is_none_or(|at| at.elapsed() >= update::CHECK_EVERY);
        if due {
            self.checked = Some(web_time::Instant::now());
            self.backend.send(Request::CheckUpdate);
        }
        if update::should_install(&self.shell.update, !self.shell.rows.is_empty())
            && let update::Status::Ready { version } = &self.shell.update
        {
            // Shown at once and asked once; the backend answers `Installing` or `Failed`.
            self.shell.update = update::Status::Installing {
                version: version.clone(),
            };
            self.backend.send(Request::InstallUpdate);
        }
    }

    /// Runs every frame, the window hidden or not: messages keep draining while it sits in the menu
    /// bar, and closing hides it instead of quitting while the icon is kept.
    pub fn logic(&mut self, ctx: &egui::Context) {
        self.pump();
        if ctx.input(|i| i.viewport().close_requested()) && self.closes_to_menu_bar() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }

    /// Whether closing the window now hides it rather than quitting. An update restart or a Quit
    /// from the menu bar always closes.
    pub fn closes_to_menu_bar(&self) -> bool {
        self.shell.menu_bar && self.shell.keep_menu_bar && !self.quitting && !self.restarting
    }

    /// Quits for real, from the menu bar: `on_exit` drains every tunnel as any quit does.
    pub fn quit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Drains every tunnel before the process ends (spec §2.7).
    pub fn shutdown(&mut self) {
        self.backend.shutdown();
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        App::logic(self, ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        App::ui(self, ui);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn on_exit(&mut self) {
        self.shutdown();
    }

    // The web build renders with `glow`, which adds the GL context to this hook's signature.
    #[cfg(target_arch = "wasm32")]
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.shutdown();
    }
}
