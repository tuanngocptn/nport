//! The desktop's data path against a **deployed** backend, with the inspector attached — the one
//! the CLI never takes, since the CLI attaches none. Ignored: it claims a real lease.
//!
//! **Every request must be served — a 522 is a failure.** It used to be tolerated as Cloudflare's
//! (`docs/ROADMAP.md` defect 205) until it turned out to be ours: a URL requested before all four
//! connections registered left edge machines refusing it for minutes. `Tunnel::start` now returns
//! only once they have, and this test polls the instant `Started` arrives, which is the case it
//! used to lose.
//!
//! ```text
//! NPORT_STAGING_BACKEND=https://api.nport.online cargo test -p nport-ui --test staging -- --ignored --nocapture
//! ```

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::time::{Duration, Instant};

use nport_ui::backend::{Backend, Msg, Options, Real, Request};

/// Three bursts of this many, a few seconds apart: one burst can be lucky.
const REQUESTS: usize = 20;
const BURSTS: usize = 3;

/// A local origin that answers every request with `body`.
fn origin(body: &'static str) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let mut stream = stream;
                let mut buf = [0u8; 8192];
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = stream.read(&mut buf);
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            });
        }
    });
    port
}

/// Polls until `pick` returns something, or panics after `secs`.
fn until<T>(real: &mut Real, secs: u64, what: &str, mut pick: impl FnMut(&Msg) -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        for msg in real.poll() {
            if let Some(found) = pick(&msg) {
                return found;
            }
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// `curl`'s status for one GET, or 0 when it got no answer.
fn status(url: &str) -> (u16, String) {
    let out = Command::new("curl")
        .args(["-s", "-m", "20", "-w", "\n%{http_code}", url])
        .output()
        .expect("curl runs");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (body, code) = text.rsplit_once('\n').unwrap_or(("", "0"));
    (code.trim().parse().unwrap_or(0), body.to_owned())
}

#[test]
#[ignore = "claims a real lease on a deployed backend"]
fn a_desktop_tunnel_serves_every_request_with_the_inspector_attached() {
    let backend = std::env::var("NPORT_STAGING_BACKEND")
        .unwrap_or_else(|_| "https://api.nport.online".to_owned());
    let dir = std::env::temp_dir().join(format!("nport-desktop-staging-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let config = dir.join("home/.nport/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(
        &config,
        // No `registry`: like `pnpm staging:cli`, no discovery, so the backend provisions directly.
        format!("backend = \"{backend}\"\n"),
    )
    .unwrap();

    const BODY: &str = "nport desktop staging\n";
    let port = origin(BODY);
    let mut real = Real::spawn(
        egui::Context::default(),
        Options {
            config_path: Some(config),
            data_dir: Some(dir.join("data")),
            update: None,
            login: None,
            moving: None,
        },
    )
    .unwrap();

    real.send(Request::StartTunnel {
        local_port: port,
        local_host: None,
        backend: None,
        subdomain: None,
    });
    // One pass for `Started` and the four `ConnectionUp`s: they can share a poll, and `until` drops
    // the rest of a batch. The four reach the window from the first receiver's backlog, because
    // `start` waited for them — without it the card reads 0 of 4 on a tunnel that is serving.
    let mut summary = None;
    let mut up = 0;
    until(
        &mut real,
        90,
        "the tunnel to start with four connections",
        |msg| {
            match msg {
                Msg::Started(result) => summary = Some(result.clone().expect("the tunnel starts")),
                Msg::Event {
                    event: nport_core::event::TunnelEvent::ConnectionUp { .. },
                    ..
                } => up += 1,
                _ => {}
            }
            (summary.is_some() && up == 4).then_some(())
        },
    );
    let summary = summary.expect("started");
    println!("tunnel {} → localhost:{port}", summary.url);

    // Routable once DNS and the edge agree; the first answers may be a 530/1033 while it settles.
    let deadline = Instant::now() + Duration::from_secs(60);
    while status(&summary.url).0 != 200 {
        assert!(
            Instant::now() < deadline,
            "the tunnel never became routable"
        );
        let _ = real.poll();
        std::thread::sleep(Duration::from_secs(1));
    }

    let mut counts = BTreeMap::new();
    for round in 0..BURSTS {
        let burst: Vec<_> = (0..REQUESTS)
            .map(|i| {
                let url = format!("{}/burst/{round}/{i}", summary.url);
                std::thread::spawn(move || status(&url))
            })
            .collect();
        for answer in burst {
            let (code, body) = answer.join().unwrap();
            if code == 200 {
                assert_eq!(body, BODY, "a 200 with someone else's body");
            }
            *counts.entry(code).or_insert(0) += 1;
        }
        std::thread::sleep(Duration::from_secs(3));
    }
    println!("{BURSTS} bursts of {REQUESTS}: {counts:?}");

    // The inspector saw the burst: one exchange per request that reached the origin.
    let served = counts.get(&200).copied().unwrap_or(0);
    let mut seen = 0;
    let deadline = Instant::now() + Duration::from_secs(10);
    while seen < served && Instant::now() < deadline {
        seen += real
            .poll()
            .iter()
            .filter(
                |m| matches!(m, Msg::Exchange { exchange, .. } if exchange.url.contains("/burst/")),
            )
            .count();
        std::thread::sleep(Duration::from_millis(100));
    }
    println!("inspector saw {seen} burst exchanges");

    real.send(Request::StopTunnel {
        subdomain: summary.subdomain.clone(),
    });
    real.shutdown();
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(
        served,
        REQUESTS * BURSTS,
        "every request must reach the origin: {counts:?}"
    );
    assert_eq!(
        seen, served,
        "the inspector missed an exchange that reached the origin"
    );
}
