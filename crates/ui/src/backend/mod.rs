//! The window's only way to reach the world (spec §4): it sends a [`Request`] and drains [`Msg`]s
//! once a frame. The UI never blocks on network or tunnel work, and never talks to the API itself.
//!
//! Two implementations: [`real::Real`] runs `nport_core` on a tokio runtime thread, and [`Fake`]
//! answers from the old app's stub fixtures, synchronously, so a kittest frame sees the answer.

mod demo;
mod fake;
#[cfg(feature = "native")]
mod history;
#[cfg(feature = "native")]
pub mod real;
pub mod stars;

pub use demo::{Demo, Live};
pub use fake::{Fake, MESSAGE};
pub use nport_contract::{
    ErrorCode, MetaResponse, NetworkCapacity, Node, NodeListResponse, NodeStatus,
};
pub use nport_core::config::Config;
pub use nport_core::event::{ShutdownReason, StartPhase, TunnelEvent};
pub use nport_core::inspector::Exchange;
#[cfg(feature = "native")]
pub use real::{Options, Real};

/// A running tunnel as the window sees it. Never a token (spec §7 rule 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TunnelSummary {
    pub url: String,
    pub subdomain: String,
    /// Epoch ms, server-authoritative: displayed, never enforced.
    pub expires_at: i64,
    pub local_port: u16,
    /// What `--host` would say; `None` is this machine.
    pub local_host: Option<String>,
}

/// One History row (spec §4.4). camelCase on disk, so the old app's `<data dir>/history.json` still reads.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub url: String,
    pub subdomain: String,
    pub local_port: u16,
    /// Absent from files written before hosts could be chosen, which all forwarded to this machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_host: Option<String>,
    pub requests: Option<u64>,
    /// Epoch ms.
    pub at: u64,
}

/// What the window asks for. Each has exactly one answering [`Msg`], except `FinishOnboarding` and
/// `KeepMenuBar` and `SetTheme` (fire-and-forget) and `StartTunnel`, which also produces the tunnel's events.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    ListTunnels,
    StartTunnel {
        local_port: u16,
        local_host: Option<String>,
        subdomain: Option<String>,
        /// A node's URL from the directory to provision through, or `None` for the configured one.
        backend: Option<String>,
    },
    StopTunnel {
        subdomain: String,
    },
    ServerLimits,
    NetworkCapacity,
    /// Answered by `Nodes`, then one `Ping` per listed node that is not down.
    ListNodes,
    NeedsOnboarding,
    FinishOnboarding,
    /// Settings' "Keep the menu bar icon", which lives in the data dir: the CLI has no window.
    ReadKeepMenuBar,
    KeepMenuBar(bool),
    /// Settings' Appearance, in the data dir beside it (ADR-0106). Answered by `Theme`.
    ReadTheme,
    /// Fire-and-forget, like `KeepMenuBar`.
    SetTheme(egui::ThemePreference),
    ReadSettings,
    WriteSettings(Config),
    ListHistory,
    /// The GitHub star count: the cached one now if any, a fresh one when it is stale.
    Stars,
    /// Looks for a newer build and stages it (ADR-0082). Answered by one or more `Update`s.
    CheckUpdate,
    /// Swaps the staged build in and starts it. Refused while a tunnel runs.
    InstallUpdate,
    /// Whether the OS starts this app at login. Answered by `LaunchAtLogin`.
    LaunchAtLogin,
    /// Turns it on or off. Answered by `LaunchAtLogin` with what is there afterwards.
    SetLaunchAtLogin(bool),
    /// Whether the app runs from its disk image or translocated, so moving it to Applications is
    /// offered. Answered by `OfferMove`.
    OfferMove,
    /// Copies the app to Applications and starts the copy. Answered by `Moved`.
    MoveToApplications,
}

/// What comes back. Errors are registry codes, never prose (spec §4.1).
#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Tunnels(Result<Vec<TunnelSummary>, ErrorCode>),
    /// `StartTunnel` reached this step; `Started` still ends it.
    Starting(StartPhase),
    Started(Result<TunnelSummary, ErrorCode>),
    /// `stop_tunnel` failed; success is the tunnel's own `Stopped` event.
    StopFailed(ErrorCode),
    Event {
        subdomain: String,
        event: TunnelEvent,
    },
    Exchange {
        subdomain: String,
        exchange: Exchange,
    },
    /// `None` when the control plane did not answer: nothing is shown, never a guess.
    Limits(Option<MetaResponse>),
    Capacity(Option<NetworkCapacity>),
    Nodes(Result<NodeListResponse, ErrorCode>),
    /// Round trip in ms to the node at `url`, or `None` when it did not answer.
    Ping {
        url: String,
        ms: Option<u64>,
    },
    Onboarding(bool),
    KeepMenuBar(bool),
    /// `System` unless a choice was saved.
    Theme(egui::ThemePreference),
    Settings(Result<Config, ErrorCode>),
    SettingsWritten(Result<(), ErrorCode>),
    History(Vec<Session>),
    /// Only ever a real count; unknown sends nothing, so a shown count is never replaced by `—`.
    Stars(u64),
    /// Where the updater is. `Installing` means the new build has been started: close the window.
    Update(crate::update::Status),
    /// `None`: this build cannot launch at login — not an installed app, or the web demo.
    LaunchAtLogin(Option<bool>),
    OfferMove(bool),
    /// `true`: the copy in Applications has been started, so this window closes. `false`: it could
    /// not be moved, and this copy keeps running.
    Moved(bool),
}

/// The control plane when the config names none. **Chosen at build time**: `NPORT_DESKTOP_BACKEND`
/// set while compiling makes a build for another deployment — `pnpm desktop:package:staging` sets it
/// to staging — and unset it is production's, the same default as the CLI. A URL, not a secret.
pub const DEFAULT_BACKEND: &str = match option_env!("NPORT_DESKTOP_BACKEND") {
    Some(url) => url,
    None => nport_core::config::DEFAULT_BACKEND,
};

/// The directory the Nodes screen and the meter read when the config names none: the same
/// deployment as [`DEFAULT_BACKEND`] in a build that overrides it, production's otherwise.
pub const DEFAULT_DIRECTORY: &str = match option_env!("NPORT_DESKTOP_BACKEND") {
    Some(url) => url,
    None => nport_core::config::DEFAULT_REGISTRY,
};

pub trait Backend {
    fn send(&mut self, request: Request);
    /// Everything that arrived since the last call, in arrival order.
    fn poll(&mut self) -> Vec<Msg>;
    /// Drains every tunnel and releases its lease. Blocks; called once, on exit (spec §2.7).
    fn shutdown(&mut self) {}
}
