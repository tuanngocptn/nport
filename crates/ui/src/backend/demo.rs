//! The site's live demo (ADR-0084): the [`Fake`] backend, seeded so the window is never empty.
//!
//! Two tunnels are already up when it opens, the Inspector holds the last half hour of their traffic,
//! History lists a few past sessions, and a new request arrives every few seconds on whatever is
//! running — including a tunnel the visitor starts. An empty window demonstrated nothing (owner,
//! 2026-12-04). Everything here is invented: the demo talks to no network.

use std::time::{Duration, UNIX_EPOCH};

use nport_core::inspector::{BodyPreview, Kind};

use super::fake::now_ms;
use super::{Backend, Exchange, Fake, Msg, Request, Session, TunnelSummary};

/// Ms between live requests: the gaps cycle through these, so the traffic looks irregular.
const GAPS_MS: [i64; 5] = [2_600, 4_100, 3_200, 5_500, 2_900];

/// The tunnels the demo opens with: subdomain, local port, ms of lease left, edge colo.
const SEED_TUNNELS: [(&str, u16, i64, &str); 2] = [
    ("myapp", 3000, 11_520_000, "SIN"),
    ("stripe-hooks", 8080, 6_000_000, "HKG"),
];

/// The [`Fake`] backend plus seeded state and a trickle of traffic.
pub struct Demo {
    fake: Fake,
    /// The next exchange's id, and the count of live ones sent.
    next_id: u64,
    /// When the next live exchange is due, epoch ms.
    due: i64,
}

impl Default for Demo {
    fn default() -> Self {
        Demo::new()
    }
}

impl Demo {
    pub fn new() -> Demo {
        Demo::at(now_ms())
    }

    /// Seeded as of `now` (epoch ms), so a test can pin the clock.
    pub fn at(now: i64) -> Demo {
        let fake = Fake::new();
        let mut next_id = 1;
        {
            let mut s = fake.state();
            s.tunnels = SEED_TUNNELS
                .iter()
                .map(|(subdomain, port, left, _)| summary(subdomain, *port, now + left))
                .collect();
            // Ahead of their connection events, which name a tunnel the window must already have.
            let list = s.tunnels.clone();
            s.inbox.push(Msg::Tunnels(Ok(list)));
            s.history = history(now);
            // The last half hour, oldest first: the window puts each new one on top.
            for minutes_ago in (1..=30).rev() {
                // Two in three to the web app, the rest to the webhooks.
                let (subdomain, port, ..) = SEED_TUNNELS[usize::from(next_id % 3 == 0)];
                let at = now - minutes_ago * 60_000 + (next_id as i64 * 7_919) % 50_000;
                s.inbox.push(exchange(next_id, subdomain, port, at));
                next_id += 1;
            }
        }
        for (subdomain, _, _, colo) in SEED_TUNNELS {
            fake.connect_all(subdomain, colo);
        }
        Demo {
            fake,
            next_id,
            due: now + 1_500,
        }
    }

    /// The underlying fake, to inspect in a test.
    pub fn fake(&self) -> &Fake {
        &self.fake
    }

    /// Sends the live exchange due by `now`, if any, on one of the running tunnels.
    fn tick(&mut self, now: i64) {
        if now < self.due {
            return;
        }
        let running: Vec<(String, u16)> = self
            .fake
            .state()
            .tunnels
            .iter()
            .map(|t| (t.subdomain.clone(), t.local_port))
            .collect();
        let gap = GAPS_MS[self.next_id as usize % GAPS_MS.len()];
        self.due = now + gap;
        let Some((subdomain, port)) = running.get(self.next_id as usize % running.len().max(1))
        else {
            return;
        };
        self.fake
            .push(exchange(self.next_id, subdomain, *port, now));
        self.next_id += 1;
    }
}

impl Backend for Demo {
    fn send(&mut self, request: Request) {
        self.fake.send(request);
        // What the real edge does a moment after a start: four connections up. Without it a tunnel
        // the visitor starts would sit at "connecting" forever.
        let started = match self.fake.state().inbox.last() {
            Some(Msg::Started(Ok(t))) => Some(t.subdomain.clone()),
            _ => None,
        };
        if let Some(subdomain) = started {
            self.fake.connect_all(&subdomain, "SIN");
        }
    }

    fn poll(&mut self) -> Vec<Msg> {
        self.tick(now_ms());
        self.fake.poll()
    }

    fn shutdown(&mut self) {
        self.fake.shutdown();
    }
}

fn summary(subdomain: &str, local_port: u16, expires_at: i64) -> TunnelSummary {
    TunnelSummary {
        url: format!("https://{subdomain}.{}", super::fake::DOMAIN),
        subdomain: subdomain.to_owned(),
        expires_at,
        local_port,
        local_host: None,
    }
}

fn history(now: i64) -> Vec<Session> {
    const HOUR: i64 = 3_600_000;
    [
        ("myapp", 3000, Some(1_284), 3 * HOUR),
        ("stripe-hooks", 8080, Some(57), 20 * HOUR),
        ("demo-for-lan", 5173, Some(342), 28 * HOUR),
        ("api-staging", 4000, Some(2_016), 52 * HOUR),
        ("design-review", 3000, None, 75 * HOUR),
    ]
    .into_iter()
    .map(|(subdomain, local_port, requests, ago)| Session {
        url: format!("https://{subdomain}.{}", super::fake::DOMAIN),
        subdomain: subdomain.to_owned(),
        local_port,
        local_host: None,
        requests,
        at: u64::try_from(now - ago).unwrap_or(0),
    })
    .collect()
}

/// One invented request: a web app's traffic on 3000, webhook deliveries on 8080.
fn exchange(id: u64, subdomain: &str, port: u16, at: i64) -> Msg {
    const APP: [(&str, &str, u16, u64, &str); 9] = [
        ("GET", "/", 200, 38, "text/html; charset=utf-8"),
        ("GET", "/api/products?page=2", 200, 64, "application/json"),
        (
            "GET",
            "/_next/static/chunks/app.js",
            200,
            12,
            "application/javascript",
        ),
        ("POST", "/api/cart", 201, 92, "application/json"),
        ("GET", "/api/user", 200, 41, "application/json"),
        ("PATCH", "/api/cart/42", 200, 77, "application/json"),
        ("GET", "/favicon.ico", 404, 6, "text/plain"),
        ("POST", "/api/checkout", 500, 231, "application/json"),
        ("DELETE", "/api/session", 204, 29, "text/plain"),
    ];
    const HOOKS: [(&str, &str, u16, u64, &str); 3] = [
        ("POST", "/stripe/webhook", 200, 54, "application/json"),
        ("POST", "/stripe/webhook", 200, 47, "application/json"),
        ("POST", "/github/webhook", 202, 33, "application/json"),
    ];
    let table: &[_] = if port == 8080 { &HOOKS } else { &APP };
    let (method, path, status, ms, content_type) = table[id as usize % table.len()];
    let host = format!("{subdomain}.{}", super::fake::DOMAIN);
    let request_body = match (method, path) {
        ("POST", "/stripe/webhook") => {
            r#"{"type":"payment_intent.succeeded","data":{"object":{"amount":4900,"currency":"usd"}}}"#
        }
        ("POST", "/github/webhook") => {
            r#"{"ref":"refs/heads/main","commits":[{"message":"fix: tidy the header"}]}"#
        }
        ("POST", "/api/cart") => r#"{"productId":42,"quantity":1}"#,
        ("PATCH", _) => r#"{"quantity":2}"#,
        ("POST", "/api/checkout") => r#"{"cartId":"c_8f2a","method":"card"}"#,
        _ => "",
    };
    let response_body = match status {
        500 => r#"{"error":"payment provider timed out"}"#,
        404 => "Not Found",
        204 => "",
        _ if content_type.starts_with("application/json") => r#"{"ok":true}"#,
        _ if content_type.starts_with("text/html") => {
            "<!doctype html><html><head><title>My App</title>"
        }
        _ => "",
    };
    let mut request_headers = vec![
        ("host".to_owned(), host),
        ("user-agent".to_owned(), user_agent(path).to_owned()),
        ("accept".to_owned(), "*/*".to_owned()),
    ];
    if !request_body.is_empty() {
        request_headers.push(("content-type".to_owned(), "application/json".to_owned()));
    }
    Msg::Exchange {
        subdomain: subdomain.to_owned(),
        exchange: Exchange {
            id,
            at: UNIX_EPOCH + Duration::from_millis(u64::try_from(at).unwrap_or(0)),
            // A little jitter per id, so the median moves as requests arrive.
            duration: Duration::from_millis(ms + id % 17),
            kind: Kind::Http,
            method: method.to_owned(),
            url: format!("https://{subdomain}.{}{path}", super::fake::DOMAIN),
            request_headers,
            request_body: preview(request_body),
            status: Some(status),
            response_headers: vec![
                ("content-type".to_owned(), content_type.to_owned()),
                ("content-length".to_owned(), response_body.len().to_string()),
            ],
            response_body: preview(response_body),
            failure: None,
        },
    }
}

fn user_agent(path: &str) -> &'static str {
    if path.starts_with("/stripe") {
        "Stripe/1.0 (+https://stripe.com/docs/webhooks)"
    } else if path.starts_with("/github") {
        "GitHub-Hookshot/8e5a1f2"
    } else {
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Safari/605.1.15"
    }
}

fn preview(body: &str) -> BodyPreview {
    BodyPreview {
        bytes: body.as_bytes().to_vec(),
        total: body.len() as u64,
    }
}

#[cfg(test)]
mod tests {
    use std::time::SystemTime;

    use super::*;

    const NOW: i64 = 1_790_000_000_000;

    #[test]
    fn opens_with_two_connected_tunnels_traffic_and_history() {
        let demo = Demo::at(NOW);
        let s = demo.fake().state();
        assert_eq!(s.tunnels.len(), 2);
        assert_eq!(s.history.len(), 5);
        let exchanges = s
            .inbox
            .iter()
            .filter(|m| matches!(m, Msg::Exchange { .. }))
            .count();
        let ups = s
            .inbox
            .iter()
            .filter(|m| matches!(m, Msg::Event { .. }))
            .count();
        assert_eq!(exchanges, 30);
        assert_eq!(ups, 8, "four connections per seeded tunnel");
    }

    #[test]
    fn seeded_traffic_is_in_the_past_oldest_first_with_unique_ids() {
        let demo = Demo::at(NOW);
        let s = demo.fake().state();
        let seen: Vec<(u64, SystemTime)> = s
            .inbox
            .iter()
            .filter_map(|m| match m {
                Msg::Exchange { exchange, .. } => Some((exchange.id, exchange.at)),
                _ => None,
            })
            .collect();
        let now = UNIX_EPOCH + Duration::from_millis(NOW as u64);
        assert!(seen.iter().all(|(_, at)| *at < now));
        assert!(seen.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 <= w[1].1));
    }

    #[test]
    fn traffic_includes_an_error_and_a_mutation_for_the_inspector_filters() {
        let demo = Demo::at(NOW);
        let s = demo.fake().state();
        let exchanges: Vec<&Exchange> = s
            .inbox
            .iter()
            .filter_map(|m| match m {
                Msg::Exchange { exchange, .. } => Some(exchange),
                _ => None,
            })
            .collect();
        assert!(exchanges.iter().any(|e| e.status.unwrap_or(0) >= 400));
        assert!(exchanges.iter().any(|e| e.method != "GET"));
        assert!(exchanges.iter().any(|e| e.url.contains("/api")));
    }

    #[test]
    fn a_live_request_arrives_once_due_on_a_running_tunnel_and_not_before() {
        let mut demo = Demo::at(NOW);
        demo.fake.poll();
        demo.tick(NOW + 1_000);
        assert!(demo.fake.poll().is_empty());
        demo.tick(NOW + 1_500);
        let live = demo.fake.poll();
        assert!(
            matches!(live.as_slice(), [Msg::Exchange { subdomain, exchange }]
            if exchange.id == 31 && SEED_TUNNELS.iter().any(|t| t.0 == subdomain))
        );
    }

    #[test]
    fn no_live_traffic_once_every_tunnel_is_stopped() {
        let mut demo = Demo::at(NOW);
        for (subdomain, ..) in SEED_TUNNELS {
            demo.send(Request::StopTunnel {
                subdomain: subdomain.to_owned(),
            });
        }
        demo.fake.poll();
        demo.tick(NOW + 60_000);
        assert!(demo.fake.poll().is_empty());
    }
}
