//! The real backend: `nport_core` on a tokio runtime (spec §4, `docs/DESKTOP_PORT.md` phase 4).
//!
//! [`Real::send`] only pushes onto a channel. One dispatcher thread answers in order whatever is
//! local (files, the tunnel list) and spawns whatever touches the network onto the runtime, so a
//! slow start never holds up a settings read. Every answer goes back over a channel and wakes the
//! window with `request_repaint`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Duration;

use nport_contract::ClientKind;
use nport_core::api::Api;
use nport_core::config::{self, Config};
use nport_core::manager::TunnelConfig;
use nport_core::tunnel::Tunnel;
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

use super::history::{self, Counters};
use super::stars;
use super::{Backend, ErrorCode, Msg, Request, Session, TunnelEvent};
use crate::update::{self, Status, install, manifest};
use login::LoginItem;
use registry::{Registry, TunnelId};
use sink::Sink;

mod login;
mod registry;
mod sink;

/// How long a tunnel gets to drain on stop or quit. The old desktop app's value.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);

/// The old Tauri app's identifier: its data dir is where history, `onboarded` and `<data dir>/nodes.json` live.
const APP_ID: &str = "link.nport.desktop";

/// Where the backend reads and writes. Injected, so tests never touch the real home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `~/.nport/config.toml`, shared with the CLI. `None`: reads are defaults, writes fail.
    pub config_path: Option<PathBuf>,
    /// The app data dir. `None`: no history, no onboarding marker, no node cache.
    pub data_dir: Option<PathBuf>,
    /// What to update, and from which channel. `None`: this build never updates itself.
    pub update: Option<crate::update::Target>,
    /// This app's launch-at-login entry. `None`: this build cannot launch at login.
    pub login: Option<LoginItem>,
    /// The bundle, when it runs from its disk image or translocated: moving it is offered.
    pub moving: Option<PathBuf>,
}

impl Options {
    /// The real paths, from the process environment.
    pub fn from_env() -> Options {
        let env = |key: &str| std::env::var(key).ok();
        let mut options = Options::resolve(&env, std::env::consts::OS);
        // Not in `resolve`, which tests call: this one reads the running executable.
        let app = std::env::current_exe()
            .ok()
            .and_then(|exe| install::installed(&exe, install::OS));
        match app {
            // A login item would name a path that is gone once the disk image is ejected, so the
            // switch is unavailable until the app is moved.
            Some(app) if install::OS == install::Os::Mac && install::needs_move(&app) => {
                options.moving = Some(app);
            }
            Some(app) => options.login = LoginItem::resolve(&env, install::OS, &app),
            None => {}
        }
        options
    }

    fn resolve(env: &dyn Fn(&str) -> Option<String>, os: &str) -> Options {
        Options {
            config_path: config::path(env),
            data_dir: data_dir(env, os),
            update: crate::update::Target::from_env(),
            login: None,
            moving: None,
        }
    }
}

/// Tauri's `app_data_dir` for [`APP_ID`], so the old app's files carry over.
fn data_dir(env: &dyn Fn(&str) -> Option<String>, os: &str) -> Option<PathBuf> {
    let var = |key: &str| {
        env(key)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let base = match os {
        "macos" => var("HOME")?.join("Library/Application Support"),
        "windows" => var("APPDATA")?,
        _ => var("XDG_DATA_HOME")
            .filter(|dir| dir.is_absolute())
            .or_else(|| Some(var("HOME")?.join(".local/share")))?,
    };
    Some(base.join(APP_ID))
}

/// Where answers go: a channel the window drains, and a nudge so it drains now.
#[derive(Clone)]
struct Outbox {
    tx: mpsc::Sender<Msg>,
    ctx: egui::Context,
}

impl Outbox {
    fn send(&self, msg: Msg) {
        // A closed channel means the window is gone; nothing is left to tell.
        if self.tx.send(msg).is_ok() {
            self.ctx.request_repaint();
        }
    }
}

pub struct Real {
    /// Taken by `shutdown`, which ends the dispatcher thread; `None` after that.
    requests: Option<mpsc::Sender<Request>>,
    /// Joined by `shutdown`, so every request sent before it has registered its work.
    dispatcher: Option<std::thread::JoinHandle<()>>,
    inbox: mpsc::Receiver<Msg>,
    shared: Arc<Shared>,
    runtime: tokio::runtime::Runtime,
}

impl Real {
    /// Starts the runtime and the dispatcher thread.
    ///
    /// # Errors
    ///
    /// When the OS will not give the runtime or the dispatcher a thread.
    pub fn spawn(ctx: egui::Context, options: Options) -> std::io::Result<Real> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("nport-core")
            .build()?;
        let (tx, inbox) = mpsc::channel();
        let shared = Arc::new(Shared {
            options,
            tunnels: Registry::default(),
            counters: Counters::default(),
            history: Mutex::new(()),
            pending: Mutex::new(Vec::new()),
            outbox: Outbox { tx, ctx },
            staged: Mutex::new(None),
            checking: AtomicBool::new(false),
        });
        // What the last update left: the app it replaced, and any staging a crash abandoned.
        if let Some(target) = &shared.options.update {
            install::clean(&target.installed);
        }
        let (requests, received) = mpsc::channel::<Request>();
        let worker = Arc::clone(&shared);
        let handle = runtime.handle().clone();
        let dispatcher = std::thread::Builder::new()
            .name("nport-backend".to_owned())
            .spawn(move || {
                for request in received {
                    worker.handle(&handle, request);
                }
            })?;
        Ok(Real {
            requests: Some(requests),
            dispatcher: Some(dispatcher),
            inbox,
            shared,
            runtime,
        })
    }
}

impl Backend for Real {
    fn send(&mut self, request: Request) {
        if let Some(requests) = &self.requests {
            let _ = requests.send(request);
        }
    }

    fn poll(&mut self) -> Vec<Msg> {
        self.inbox.try_iter().collect()
    }

    /// Waits for starts and stops in flight, then drains every running tunnel, settling each one's
    /// count first. A second call finds nothing left and returns.
    ///
    /// **The dispatcher is joined first.** A `StopTunnel` sent just before this was still queued on
    /// it: the tunnel left the registry, its stop was not yet tracked, so nothing here waited for it
    /// and dropping the runtime cancelled the DELETE — the lease stayed held for the server's grace,
    /// one of the source's three slots (found on staging, 2026-12-03).
    fn shutdown(&mut self) {
        drop(self.requests.take());
        if let Some(dispatcher) = self.dispatcher.take() {
            let _ = dispatcher.join();
        }
        let pending = std::mem::take(&mut *self.shared.pending());
        self.runtime.block_on(async {
            for task in pending {
                let _ = task.await;
            }
        });
        let drained = self.shared.tunnels.drain();
        for tunnel in &drained {
            self.shared.settle(tunnel.subdomain());
        }
        let stops: Vec<_> = drained
            .into_iter()
            .map(|tunnel| self.runtime.spawn(tunnel.shutdown()))
            .collect();
        self.runtime.block_on(async {
            for stop in stops {
                let _ = stop.await;
            }
        });
        // Quitting with an update staged installs it, so the next launch is the new build.
        let staged = self.shared.staged().take();
        if let (Some(target), Some(staged)) = (&self.shared.options.update, staged) {
            let _ = install::swap(&target.installed, &staged.new);
        }
    }
}

struct Shared {
    options: Options,
    tunnels: Registry<Tunnel>,
    counters: Counters,
    /// Serialises history's read-modify-write between the dispatcher and the runtime's tasks.
    history: Mutex<()>,
    /// Starts and stops still running, so quitting can wait for them rather than leak a lease.
    pending: Mutex<Vec<JoinHandle<()>>>,
    outbox: Outbox,
    /// A verified build unpacked beside the installed app, waiting for no tunnel to be running.
    staged: Mutex<Option<Staged>>,
    /// One check at a time: the six-hourly timer must not start a second download.
    checking: AtomicBool,
}

/// A build ready to swap in.
#[derive(Debug, Clone)]
struct Staged {
    version: String,
    new: PathBuf,
}

impl Shared {
    /// One request, on the dispatcher thread: local work inline and in order, network work spawned.
    fn handle(self: &Arc<Self>, rt: &tokio::runtime::Handle, request: Request) {
        let out = self.outbox.clone();
        match request {
            Request::ListTunnels => out.send(Msg::Tunnels(Ok(self.tunnels.list()))),
            Request::StartTunnel {
                local_port,
                local_host,
                subdomain,
                backend,
            } => {
                let mut config = self.tunnel_config(local_port, local_host, subdomain);
                // A node picked by its domain is used directly: discovery could land elsewhere, and
                // the domain on screen would then be wrong.
                if let Some(url) = backend {
                    config.backend = url;
                    config.registry = None;
                    config.node = None;
                }
                let task = rt.spawn(Arc::clone(self).start(config));
                self.track(task);
            }
            Request::StopTunnel { subdomain } => match self.tunnels.remove(&subdomain) {
                None => out.send(Msg::StopFailed(ErrorCode::TunnelNotFound)),
                // Success is the tunnel's own `Stopped`, forwarded by its pump.
                Some(tunnel) => {
                    self.settle(&subdomain);
                    self.track(rt.spawn(tunnel.shutdown()));
                }
            },
            Request::CheckUpdate => match self.options.update.clone() {
                None => out.send(Msg::Update(Status::Off)),
                Some(target) => {
                    if self.checking.swap(true, Ordering::AcqRel) {
                        return;
                    }
                    let shared = Arc::clone(self);
                    rt.spawn(async move {
                        let status = shared.check(&target).await;
                        shared.checking.store(false, Ordering::Release);
                        shared.outbox.send(Msg::Update(status));
                    });
                }
            },
            Request::InstallUpdate => {
                let Some(target) = &self.options.update else {
                    return;
                };
                // Always answered, so the window never waits on "installing" for nothing.
                let staged = {
                    let mut slot = self.staged();
                    match slot.as_ref() {
                        None => None,
                        // The window asks only when its own rows are empty; this is the backend's
                        // own word on it, and a refusal puts the window back to waiting.
                        Some(waiting) if !self.tunnels.list().is_empty() => {
                            out.send(Msg::Update(Status::Ready {
                                version: waiting.version.clone(),
                            }));
                            return;
                        }
                        Some(_) => slot.take(),
                    }
                };
                let Some(staged) = staged else {
                    out.send(Msg::Update(Status::Failed));
                    return;
                };
                let installed = install::swap(&target.installed, &staged.new)
                    .and_then(|()| install::relaunch(&target.installed, install::OS));
                out.send(Msg::Update(match installed {
                    Ok(()) => Status::Installing {
                        version: staged.version,
                    },
                    Err(_) => Status::Failed,
                }));
            }
            Request::Stars => {
                let path = data_file(self.data_dir(), "stars.json");
                let cached = path.as_deref().and_then(stars::read);
                if let Some(cached) = cached {
                    out.send(Msg::Stars(cached.count));
                }
                let now = i64::try_from(now_ms()).unwrap_or(i64::MAX);
                if !cached.is_some_and(|c| c.fresh(now)) {
                    rt.spawn(async move {
                        let Ok(api) = Api::new(stars::REPO_API) else {
                            return;
                        };
                        // Stale stays on screen when the fetch fails (spec §2.4).
                        let Ok(repo) = api.get::<stars::Repo>("").await else {
                            return;
                        };
                        out.send(Msg::Stars(repo.stargazers_count));
                        if let Some(path) = path {
                            let cached = stars::Cached {
                                count: repo.stargazers_count,
                                at: now,
                            };
                            let _ =
                                tokio::task::spawn_blocking(move || stars::write(&path, cached))
                                    .await;
                        }
                    });
                }
            }
            Request::ServerLimits => {
                let api = Api::new(&effective_backend(&self.saved()));
                rt.spawn(async move {
                    let meta = match api {
                        Ok(api) => api.meta().await.ok(),
                        Err(_) => None,
                    };
                    out.send(Msg::Limits(meta));
                });
            }
            Request::NetworkCapacity => {
                let api = Api::new(&resolve_registry(&self.saved()));
                rt.spawn(async move {
                    let network = match api {
                        Ok(api) => api.nodes().await.ok().and_then(|list| list.network),
                        Err(_) => None,
                    };
                    out.send(Msg::Capacity(network));
                });
            }
            Request::ListNodes => {
                let api = Api::new(&resolve_registry(&self.saved()));
                rt.spawn(async move {
                    let nodes = match api {
                        Ok(api) => api.nodes().await.map_err(|error| error.code()),
                        Err(error) => Err(error.code()),
                    };
                    let urls: Vec<String> = nodes
                        .iter()
                        .flat_map(|d| &d.nodes)
                        .filter(|n| n.status != nport_contract::NodeStatus::Down)
                        .map(|n| n.url.clone())
                        .collect();
                    out.send(Msg::Nodes(nodes));
                    for listed_node_url in urls {
                        let out = out.clone();
                        tokio::spawn(async move {
                            let ms = ping(Api::new(&listed_node_url)).await;
                            out.send(Msg::Ping {
                                url: listed_node_url,
                                ms,
                            });
                        });
                    }
                });
            }
            Request::NeedsOnboarding => {
                out.send(Msg::Onboarding(needs_onboarding(self.data_dir())));
            }
            Request::FinishOnboarding => finish_onboarding(self.data_dir()),
            Request::ReadKeepMenuBar => out.send(Msg::KeepMenuBar(keeps_menu_bar(self.data_dir()))),
            Request::KeepMenuBar(on) => keep_menu_bar(self.data_dir(), on),
            Request::ReadTheme => out.send(Msg::Theme(theme(self.data_dir()))),
            Request::SetTheme(choice) => set_theme(self.data_dir(), choice),
            Request::ReadSettings => out.send(Msg::Settings(read_settings(self.config_path()))),
            Request::WriteSettings(config) => out.send(Msg::SettingsWritten(write_settings(
                self.config_path(),
                &config,
            ))),
            Request::LaunchAtLogin => out.send(Msg::LaunchAtLogin(self.launch_at_login())),
            Request::SetLaunchAtLogin(on) => {
                if let Some(item) = &self.options.login {
                    // A failure answers with what is really there, so the switch flips back.
                    let _ = item.set(on);
                }
                out.send(Msg::LaunchAtLogin(self.launch_at_login()));
            }
            Request::OfferMove => out.send(Msg::OfferMove(self.options.moving.is_some())),
            Request::MoveToApplications => {
                let Some(app) = self.options.moving.clone() else {
                    out.send(Msg::Moved(false));
                    return;
                };
                let home = std::env::var_os("HOME").map(PathBuf::from);
                let task = rt.spawn(async move {
                    let moved = tokio::task::spawn_blocking(move || {
                        install::move_to_applications(&app, home.as_deref())
                    })
                    .await;
                    out.send(Msg::Moved(matches!(moved, Ok(Ok(_)))));
                });
                self.track(task);
            }
            Request::ListHistory => {
                let sessions = data_file(self.data_dir(), "history.json")
                    .map(|path| history::load(&path))
                    .unwrap_or_default();
                out.send(Msg::History(sessions));
            }
        }
    }

    /// Spec §4.2 step 1, with the preferred node passed through (D9; spec §9 item 6).
    fn tunnel_config(
        &self,
        local_port: u16,
        local_host: Option<String>,
        subdomain: Option<String>,
    ) -> TunnelConfig {
        let saved = self.saved();
        TunnelConfig {
            local_port,
            local_host,
            subdomain,
            backend: effective_backend(&saved),
            registry: effective_registry(&saved),
            nodes_cache: data_file(self.data_dir(), "nodes.json"),
            node: saved.node,
            shutdown_grace: SHUTDOWN_GRACE,
        }
    }

    /// Spec §4.2 steps 2–7.
    async fn start(self: Arc<Self>, config: TunnelConfig) {
        let (local_port, local_host) = (config.local_port, config.local_host.clone());
        let (sink, name, served) = Sink::spawn(self.outbox.clone());
        let out = self.outbox.clone();
        let progress = move |phase| out.send(Msg::Starting(phase));
        let started =
            Tunnel::start_reporting(config, ClientKind::Desktop, Some(Arc::new(sink)), progress);
        let tunnel = match started.await {
            Ok(tunnel) => tunnel,
            Err(error) => return self.outbox.send(Msg::Started(Err(error.code()))),
        };
        let subdomain = tunnel.subdomain().to_owned();
        let _ = name.send(subdomain.clone());
        self.counters.insert(subdomain.clone(), served);
        let session = Session {
            url: tunnel.url().to_owned(),
            subdomain: subdomain.clone(),
            local_port,
            local_host: local_host.clone(),
            requests: None,
            at: now_ms(),
        };
        let shared = Arc::clone(&self);
        let _ = tokio::task::spawn_blocking(move || shared.remember(session)).await;

        // The first receiver: `Provisioned` and the `ConnectionUp`s `start` waited for are in it.
        let events = tunnel.events();
        let (summary, id, displaced) = self.tunnels.insert(tunnel, local_port, local_host);
        if let Some(old) = displaced {
            old.shutdown().await;
        }
        self.outbox.send(Msg::Started(Ok(summary)));
        // After `Started`, so the window has the row before its connections report.
        tokio::spawn(self.pump(subdomain, id, events));
    }

    /// Forwards one tunnel's events until it stops. Ends with the tunnel's event stream.
    async fn pump(
        self: Arc<Self>,
        subdomain: String,
        id: TunnelId,
        mut events: broadcast::Receiver<TunnelEvent>,
    ) {
        loop {
            let event = match events.recv().await {
                Ok(event) => event,
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return,
            };
            if !matches!(event, TunnelEvent::Stopped { .. }) {
                self.outbox.send(Msg::Event {
                    subdomain: subdomain.clone(),
                    event,
                });
                continue;
            }
            // Still registered means it ended on its own: its count is settled here (D9), before
            // the window hears it stopped. A stop or quit already took it out and settled it.
            let ended = self.tunnels.remove_if(&subdomain, id);
            if ended.is_some() {
                let (shared, name) = (Arc::clone(&self), subdomain.clone());
                let _ = tokio::task::spawn_blocking(move || shared.settle(&name)).await;
            }
            self.outbox.send(Msg::Event {
                subdomain: subdomain.clone(),
                event,
            });
            if let Some(tunnel) = ended {
                tunnel.shutdown().await;
            }
            return;
        }
    }

    fn staged(&self) -> std::sync::MutexGuard<'_, Option<Staged>> {
        self.staged.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// One look for a newer build: manifest, signature, download, hash, unpack. Answers the status
    /// to show; `Downloading` is sent on the way, because a download can take a while.
    async fn check(self: &Arc<Self>, target: &update::Target) -> Status {
        if let Some(staged) = self.staged().as_ref() {
            return Status::Ready {
                version: staged.version.clone(),
            };
        }
        let Ok(body) = nport_core::api::download(
            &manifest::Product::Desktop.manifest_url(&target.channel),
            manifest::MAX_MANIFEST,
        )
        .await
        else {
            return Status::Failed;
        };
        let Ok(found) = serde_json::from_slice::<manifest::Manifest>(&body) else {
            return Status::Failed;
        };
        if !manifest::is_newer(crate::VERSION, &found.version) {
            return Status::UpToDate;
        }
        let (Some(platform), Some(key)) = (manifest::target(), manifest::public_key()) else {
            return Status::Failed;
        };
        let Ok(artifact) = found.verified(manifest::Product::Desktop, platform, &key) else {
            return Status::Failed;
        };
        let version = found.version.clone();
        // Announced only once it is signed for this platform, and never downloaded: apt installs it.
        if install::managed(&target.installed, install::OS) {
            return Status::Managed { version };
        }
        self.outbox.send(Msg::Update(Status::Downloading {
            version: version.clone(),
        }));
        let Ok(build) =
            nport_core::api::download(&artifact.url, nport_core::api::MAX_DOWNLOAD).await
        else {
            return Status::Failed;
        };
        if manifest::check_bytes(artifact, &build).is_err() {
            return Status::Failed;
        }

        let name = artifact
            .url
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("update")
            .to_owned();
        let installed = target.installed.clone();
        let staged = tokio::task::spawn_blocking(move || {
            let archive = std::env::temp_dir().join(format!("nport-{name}"));
            std::fs::write(&archive, &build)?;
            let staged = install::stage(&archive, &installed, install::OS);
            let _ = std::fs::remove_file(&archive);
            staged
        })
        .await;
        match staged {
            Ok(Ok(new)) => {
                *self.staged() = Some(Staged {
                    version: version.clone(),
                    new,
                });
                Status::Ready { version }
            }
            Ok(Err(error)) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                Status::Manual {
                    version,
                    page: found.page,
                }
            }
            _ => Status::Failed,
        }
    }

    fn track(&self, task: JoinHandle<()>) {
        let mut pending = self.pending();
        pending.retain(|held| !held.is_finished());
        pending.push(task);
    }

    fn pending(&self) -> std::sync::MutexGuard<'_, Vec<JoinHandle<()>>> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// History is written at start (spec §4.4). Blocking I/O: call off the runtime's workers.
    fn remember(&self, session: Session) {
        let _guard = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(path) = data_file(self.data_dir(), "history.json") {
            history::save(&path, &history::upsert(history::load(&path), session));
        }
    }

    /// Records a tunnel's request count on its row, once. Blocking I/O, like [`Self::remember`].
    fn settle(&self, subdomain: &str) {
        let Some(requests) = self.counters.take(subdomain) else {
            return;
        };
        let _guard = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(path) = data_file(self.data_dir(), "history.json") {
            let mut sessions = history::load(&path);
            history::set_requests(&mut sessions, subdomain, requests);
            history::save(&path, &sessions);
        }
    }

    /// The saved config, read per call; anything wrong with it is the default.
    fn saved(&self) -> Config {
        read_settings(self.config_path()).unwrap_or_default()
    }

    fn config_path(&self) -> Option<&Path> {
        self.options.config_path.as_deref()
    }

    fn data_dir(&self) -> Option<&Path> {
        self.options.data_dir.as_deref()
    }

    fn launch_at_login(&self) -> Option<bool> {
        self.options.login.as_ref().map(LoginItem::enabled)
    }
}

/// The control plane: saved ‖ the default.
fn effective_backend(saved: &Config) -> String {
    saved
        .backend
        .clone()
        .unwrap_or_else(|| super::DEFAULT_BACKEND.to_owned())
}

/// The directory a tunnel discovers through. `None` is no discovery — a self-hosted backend stays
/// untouched (ADR-0031).
fn effective_registry(saved: &Config) -> Option<String> {
    saved.registry.clone()
}

/// The directory the Nodes screen and the meter read. A saved backend alone does not move it.
fn resolve_registry(saved: &Config) -> String {
    effective_registry(saved).unwrap_or_else(|| super::DEFAULT_DIRECTORY.to_owned())
}

/// Missing file → default; unreadable or unparsable → `CONFIG_UNREADABLE`.
fn read_settings(path: Option<&Path>) -> Result<Config, ErrorCode> {
    let Some(path) = path else {
        return Ok(Config::default());
    };
    match std::fs::read_to_string(path) {
        Ok(text) => config::parse(&text).map_err(|_| ErrorCode::ConfigUnreadable),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(_) => Err(ErrorCode::ConfigUnreadable),
    }
}

/// The whole config, parent dirs created; any failure → `CONFIG_UNWRITABLE`.
fn write_settings(path: Option<&Path>, settings: &Config) -> Result<(), ErrorCode> {
    let path = path.ok_or(ErrorCode::ConfigUnwritable)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| ErrorCode::ConfigUnwritable)?;
    }
    std::fs::write(path, config::to_toml(settings)).map_err(|_| ErrorCode::ConfigUnwritable)
}

/// `dir/name`, creating `dir`. `None` without a data dir.
fn data_file(dir: Option<&Path>, name: &str) -> Option<PathBuf> {
    let dir = dir?;
    let _ = std::fs::create_dir_all(dir);
    Some(dir.join(name))
}

fn needs_onboarding(dir: Option<&Path>) -> bool {
    data_file(dir, "onboarded").is_some_and(|marker| !marker.exists())
}

fn finish_onboarding(dir: Option<&Path>) {
    if let Some(marker) = data_file(dir, "onboarded") {
        let _ = std::fs::write(marker, b"");
    }
}

/// On unless the `quit-on-close` marker says otherwise: closing the window leaves tunnels serving.
fn keeps_menu_bar(dir: Option<&Path>) -> bool {
    data_file(dir, "quit-on-close").is_none_or(|marker| !marker.exists())
}

fn keep_menu_bar(dir: Option<&Path>, on: bool) {
    if let Some(marker) = data_file(dir, "quit-on-close") {
        let _ = if on {
            std::fs::remove_file(marker)
        } else {
            std::fs::write(marker, b"")
        };
    }
}

/// The `theme` file holds `light` or `dark`; anything else, or no file, follows the OS (ADR-0106).
fn theme(dir: Option<&Path>) -> egui::ThemePreference {
    let saved = data_file(dir, "theme").and_then(|f| std::fs::read_to_string(f).ok());
    match saved.as_deref().map(str::trim) {
        Some("light") => egui::ThemePreference::Light,
        Some("dark") => egui::ThemePreference::Dark,
        _ => egui::ThemePreference::System,
    }
}

fn set_theme(dir: Option<&Path>, choice: egui::ThemePreference) {
    if let Some(file) = data_file(dir, "theme") {
        let _ = match choice {
            egui::ThemePreference::System => std::fs::remove_file(file),
            egui::ThemePreference::Light => std::fs::write(file, b"light"),
            egui::ThemePreference::Dark => std::fs::write(file, b"dark"),
        };
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

/// One timed `GET /v1/health`, in ms. A fresh connection each call, so it counts the TCP and TLS
/// handshakes too: what provisioning through that node feels like, measured the same for every node.
async fn ping(api: Result<Api, nport_core::api::ApiError>) -> Option<u64> {
    let api = api.ok()?;
    let start = std::time::Instant::now();
    api.get::<serde::de::IgnoredAny>("/v1/health").await.ok()?;
    Some(u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX))
}
