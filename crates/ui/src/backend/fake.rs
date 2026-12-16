//! A backend that answers from the old app's `nport/main:apps/desktop/scripts/stub.mjs` fixtures (spec §6.3), synchronously.
//!
//! Cloneable: a test keeps one handle to inject events and read what the window asked for, and the
//! app owns the other.

use std::sync::{Arc, Mutex, MutexGuard};

use nport_contract::NodeStatus;

use super::{
    Backend, Config, ErrorCode, MetaResponse, Msg, NetworkCapacity, Node, NodeListResponse,
    Request, Session, TunnelEvent, TunnelSummary,
};

#[derive(Debug, Clone)]
pub struct FakeState {
    pub limits: Option<MetaResponse>,
    pub capacity: Option<NetworkCapacity>,
    /// `Err` makes the directory unreachable.
    pub nodes: Result<NodeListResponse, ErrorCode>,
    /// Every `Ping` that follows `Nodes`; `None` is a node that did not answer.
    pub ping: Option<u64>,
    pub onboarding: bool,
    pub keep_menu_bar: bool,
    pub theme: egui::ThemePreference,
    pub settings: Config,
    pub history: Vec<Session>,
    /// `None` answers nothing, as an unreachable GitHub does.
    pub stars: Option<u64>,
    /// What `CheckUpdate` answers. `Ready` makes `InstallUpdate` answer `Installing`.
    pub update: crate::update::Status,
    /// What `LaunchAtLogin` answers; `SetLaunchAtLogin` changes it unless it is `None`.
    pub launch_at_login: Option<bool>,
    /// What `OfferMove` answers.
    pub offer_move: bool,
    /// What `MoveToApplications` answers.
    pub moves: bool,
    pub tunnels: Vec<TunnelSummary>,
    /// Ports that fail to start with this code, as a closed local port would.
    pub refuse: Vec<(u16, ErrorCode)>,
    /// Every request the window sent, in order.
    pub sent: Vec<Request>,
    pub inbox: Vec<Msg>,
    pub shut_down: bool,
}

#[derive(Debug, Clone)]
pub struct Fake(Arc<Mutex<FakeState>>);

pub const DOMAIN: &str = "nport.link";
/// The line the fake node's operator left (ADR-0114).
pub const MESSAGE: &str = "Chúc anh em code vui, deploy không lỗi!";

impl Default for Fake {
    fn default() -> Self {
        Fake::new()
    }
}

impl Fake {
    /// The stub fixtures: three slots, four-hour leases, two nodes online out of three listed.
    pub fn new() -> Fake {
        Fake(Arc::new(Mutex::new(FakeState {
            limits: Some(limits()),
            capacity: Some(NetworkCapacity {
                nodes_online: 2,
                active_tunnels: 47,
                max_active_tunnels: 380,
            }),
            nodes: Ok(nodes()),
            ping: Some(42),
            onboarding: false,
            keep_menu_bar: true,
            theme: egui::ThemePreference::System,
            settings: Config::default(),
            history: Vec::new(),
            stars: None,
            update: crate::update::Status::Off,
            launch_at_login: Some(false),
            offer_move: false,
            moves: true,
            tunnels: Vec::new(),
            refuse: Vec::new(),
            sent: Vec::new(),
            inbox: Vec::new(),
            shut_down: false,
        })))
    }

    /// The shared state, to arrange a test or inspect what happened.
    pub fn state(&self) -> MutexGuard<'_, FakeState> {
        // A poisoned lock means a test already panicked; recovering keeps its message the one shown.
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Delivers `msg` on the window's next poll.
    pub fn push(&self, msg: Msg) {
        self.state().inbox.push(msg);
    }

    /// Brings `subdomain` to four connections at `colo`, as the stub's `__seed` did.
    pub fn connect_all(&self, subdomain: &str, colo: &str) {
        for index in 0..4 {
            self.push(Msg::Event {
                subdomain: subdomain.to_owned(),
                event: TunnelEvent::ConnectionUp {
                    index,
                    colo: colo.to_owned(),
                },
            });
        }
    }
}

fn limits() -> MetaResponse {
    MetaResponse {
        active_tunnels: None,
        domain: Some(DOMAIN.to_owned()),
        message: Some(MESSAGE.to_owned()),
        heartbeat_interval_ms: 30_000,
        max_active_tunnels: None,
        max_concurrent_per_source: 3,
        max_creates_per_hour_per_source: 30,
        min_client_version: "3.0.0-dev".to_owned(),
        pow_difficulty: 0,
        tunnel_duration_ms: 14_400_000,
    }
}

fn node(
    id: &str,
    url: &str,
    status: NodeStatus,
    counts: Option<(u64, u64)>,
    version: &str,
) -> Node {
    Node {
        active_tunnels: counts.map(|c| c.0),
        domain: DOMAIN.to_owned(),
        id: id.to_owned(),
        last_seen_at: 0,
        max_active_tunnels: counts.map(|c| c.1),
        max_concurrent_per_source: Some(3),
        max_creates_per_hour_per_source: Some(20),
        abuse_contact: None,
        // The public node's operator left a line; the others did not.
        message: (id == "hk1").then(|| MESSAGE.to_owned()),
        status,
        tunnel_duration_ms: Some(14_400_000),
        url: url.to_owned(),
        version: version.to_owned(),
    }
}

fn nodes() -> NodeListResponse {
    NodeListResponse {
        network: Some(NetworkCapacity {
            nodes_online: 2,
            active_tunnels: 47,
            max_active_tunnels: 380,
        }),
        nodes: vec![
            node(
                "hk1",
                "https://gw.nport.link",
                NodeStatus::Up,
                Some((41, 190)),
                "3.0.0",
            ),
            node(
                "fra1",
                "https://api.fra.nport.link",
                NodeStatus::Degraded,
                Some((6, 190)),
                "3.0.0",
            ),
            node(
                "syd1",
                "https://api.syd.nport.link",
                NodeStatus::Down,
                None,
                "2.9.0",
            ),
        ],
        refresh_after_ms: 300_000,
    }
}

impl Backend for Fake {
    fn send(&mut self, request: Request) {
        let mut s = self.state();
        s.sent.push(request.clone());
        let reply = match request {
            Request::ListTunnels => Msg::Tunnels(Ok(s.tunnels.clone())),
            Request::StartTunnel {
                local_port,
                local_host,
                subdomain,
                backend,
            } => {
                if let Some((_, code)) = s.refuse.iter().find(|(p, _)| *p == local_port) {
                    Msg::Started(Err(*code))
                } else {
                    let subdomain = subdomain.map_or_else(
                        || format!("tunnel-{}", s.sent.len()),
                        |x| x.trim().to_lowercase(),
                    );
                    // On the node the window picked, as the real backend provisions there.
                    let domain = backend
                        .and_then(|url| {
                            s.nodes
                                .as_ref()
                                .ok()?
                                .nodes
                                .iter()
                                .find(|n| n.url == url)
                                .map(|n| n.domain.clone())
                        })
                        .unwrap_or_else(|| DOMAIN.to_owned());
                    let summary = TunnelSummary {
                        url: format!("https://{subdomain}.{domain}"),
                        subdomain: subdomain.clone(),
                        expires_at: now_ms() + 14_400_000,
                        local_port,
                        local_host,
                    };
                    s.tunnels.retain(|t| t.subdomain != subdomain);
                    s.tunnels.push(summary.clone());
                    s.inbox.push(Msg::Event {
                        subdomain: subdomain.clone(),
                        event: TunnelEvent::Provisioned {
                            url: summary.url.clone(),
                            subdomain,
                            expires_at: summary.expires_at,
                            limits: None,
                            message: Some(MESSAGE.to_owned()),
                        },
                    });
                    Msg::Started(Ok(summary))
                }
            }
            Request::StopTunnel { subdomain } => {
                if s.tunnels.iter().any(|t| t.subdomain == subdomain) {
                    s.tunnels.retain(|t| t.subdomain != subdomain);
                    Msg::Event {
                        subdomain,
                        event: TunnelEvent::Stopped { drained: true },
                    }
                } else {
                    Msg::StopFailed(ErrorCode::TunnelNotFound)
                }
            }
            Request::ServerLimits => Msg::Limits(s.limits.clone()),
            Request::NetworkCapacity => Msg::Capacity(s.capacity.clone()),
            Request::ListNodes => {
                let reply = Msg::Nodes(s.nodes.clone());
                let pings: Vec<Msg> = s
                    .nodes
                    .iter()
                    .flat_map(|d| &d.nodes)
                    .filter(|n| n.status != NodeStatus::Down)
                    .map(|n| Msg::Ping {
                        url: n.url.clone(),
                        ms: s.ping,
                    })
                    .collect();
                s.inbox.push(reply);
                s.inbox.extend(pings);
                return;
            }
            Request::NeedsOnboarding => Msg::Onboarding(s.onboarding),
            Request::FinishOnboarding => {
                s.onboarding = false;
                return;
            }
            Request::ReadKeepMenuBar => Msg::KeepMenuBar(s.keep_menu_bar),
            Request::KeepMenuBar(on) => {
                s.keep_menu_bar = on;
                return;
            }
            Request::ReadTheme => Msg::Theme(s.theme),
            Request::SetTheme(theme) => {
                s.theme = theme;
                return;
            }
            Request::ReadSettings => Msg::Settings(Ok(s.settings.clone())),
            Request::WriteSettings(config) => {
                s.settings = config;
                Msg::SettingsWritten(Ok(()))
            }
            Request::LaunchAtLogin => Msg::LaunchAtLogin(s.launch_at_login),
            Request::SetLaunchAtLogin(on) => {
                s.launch_at_login = s.launch_at_login.map(|_| on);
                Msg::LaunchAtLogin(s.launch_at_login)
            }
            Request::ListHistory => Msg::History(s.history.clone()),
            Request::OfferMove => Msg::OfferMove(s.offer_move),
            Request::MoveToApplications => Msg::Moved(s.moves),
            Request::Stars => match s.stars {
                Some(count) => Msg::Stars(count),
                None => return,
            },
            Request::CheckUpdate => Msg::Update(s.update.clone()),
            // Always answered, as the real backend does, so the window never waits on it.
            Request::InstallUpdate => match s.update.clone() {
                crate::update::Status::Ready { version } if s.tunnels.is_empty() => {
                    s.update = crate::update::Status::Installing { version };
                    Msg::Update(s.update.clone())
                }
                crate::update::Status::Ready { .. } => Msg::Update(s.update.clone()),
                _ => Msg::Update(crate::update::Status::Failed),
            },
        };
        s.inbox.push(reply);
    }

    fn poll(&mut self) -> Vec<Msg> {
        std::mem::take(&mut self.state().inbox)
    }

    fn shutdown(&mut self) {
        let mut s = self.state();
        s.shut_down = true;
        s.tunnels.clear();
    }
}

pub fn now_ms() -> i64 {
    // `web_time`: std's clock panics in a browser, where this backend runs the site's demo.
    let since = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Starts a tunnel through `backend` on a fake whose second node issues on another domain.
    fn started_url(backend: Option<&str>) -> String {
        let mut fake = Fake::new();
        {
            let mut s = fake.state();
            let list = s.nodes.as_mut().unwrap();
            list.nodes[1].domain = "other.example".to_owned();
        }
        fake.send(Request::StartTunnel {
            local_port: 3000,
            local_host: None,
            subdomain: Some("app".to_owned()),
            backend: backend.map(str::to_owned),
        });
        match fake.state().inbox.last() {
            Some(Msg::Started(Ok(t))) => t.url.clone(),
            other => panic!("expected Started(Ok), got {other:?}"),
        }
    }

    #[test]
    fn start_on_a_listed_node_takes_that_nodes_domain() {
        assert_eq!(
            started_url(Some("https://api.fra.nport.link")),
            "https://app.other.example"
        );
    }

    #[test]
    fn start_with_no_backend_uses_the_fixture_domain() {
        assert_eq!(started_url(None), format!("https://app.{DOMAIN}"));
    }

    #[test]
    fn start_on_an_unlisted_backend_falls_back_to_the_fixture_domain() {
        assert_eq!(
            started_url(Some("https://unknown.example")),
            format!("https://app.{DOMAIN}")
        );
    }
}
