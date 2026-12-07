//! The whole app on the **real** backend against a deployed control plane (staging by default) — run
//! by `pnpm desktop:e2e`, which sets the environment below. Ignored otherwise: it needs the network,
//! because only Cloudflare's real edge carries a tunnel's traffic.
//!
//! The old app's `nport/main:apps/desktop/e2e/smoke.e2e.ts` and `nport/main:apps/desktop/e2e/tunnels.e2e.ts` in one scenario (spec §6.2): first run, every
//! screen renders, start a tunnel from the New Tunnel form, send a visitor through it and see the
//! exchange in the Inspector, stop it, find it in History, read the node directory, quit.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use egui_kittest::kittest::{By, NodeT, Queryable, by};
use egui_kittest::{Harness, Node};
use nport_ui::backend::{Options, Real};
use nport_ui::theme::{self, fonts::FontSource};
use nport_ui::{App, Screen};

struct Env {
    backend: String,
    domain: String,
    subdomain: String,
}

fn env() -> Env {
    let var = |k: &str| {
        std::env::var(k)
            .unwrap_or_else(|_| panic!("{k} is unset: run this through `pnpm desktop:e2e`"))
    };
    Env {
        backend: var("NPORT_E2E_BACKEND"),
        domain: var("NPORT_E2E_DOMAIN"),
        subdomain: var("NPORT_E2E_SUBDOMAIN"),
    }
}

fn id(hook: &str) -> By<'_> {
    by().predicate(move |node| node.author_id() == Some(hook))
}

fn window_text(h: &Harness<'_, App>) -> String {
    fn walk(node: Node<'_>, out: &mut String) {
        let n = node.accesskit_node();
        for text in [n.label(), n.value()].into_iter().flatten() {
            out.push_str(&text);
            out.push(' ');
        }
        for child in node.children() {
            walk(child, out);
        }
    }
    let mut out = String::new();
    walk(h.root(), &mut out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Runs frames in real time until `ok` holds, or fails after `secs` with `what` and the window text.
fn wait(h: &mut Harness<'_, App>, secs: u64, what: &str, ok: impl Fn(&Harness<'_, App>) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        h.run_steps(2);
        if ok(h) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "timed out after {secs}s waiting for {what}\nwindow: {}",
            window_text(h)
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Clicks `hook` once it exists: a new area spends its first frame measuring, invisible.
fn click(h: &mut Harness<'_, App>, hook: &str) {
    wait(h, 10, hook, |h| h.query(id(hook)).is_some());
    h.get(id(hook)).click();
    h.run_steps(3);
}

/// Replaces a field's text: focus, select all, type.
fn fill(h: &mut Harness<'_, App>, hook: &str, text: &str) {
    wait(h, 10, hook, |h| h.query(id(hook)).is_some());
    h.get(id(hook)).focus();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run_steps(1);
    h.get(id(hook)).type_text(text);
    h.run_steps(3);
}

/// A local origin answering every request with `body`, on a thread that lives as long as the test.
fn origin(body: String) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buf = [0u8; 8192];
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let _ = stream.read(&mut buf);
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    port
}

/// A real HTTPS GET to the tunnel's public URL, through Cloudflare's edge.
fn visit(url: &str) -> Option<(u16, String)> {
    let out = Command::new("curl")
        .args([
            "-s",
            "-m",
            "15",
            "-A",
            "nport-desktop-e2e",
            "-w",
            "\n%{http_code}",
        ])
        .arg(format!("{url}/e2e?from=desktop"))
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (body, status) = text.rsplit_once('\n')?;
    Some((status.parse().ok()?, body.to_owned()))
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nport-desktop-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn write_config(path: &Path, backend: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        path,
        format!("backend = \"{backend}\"\nregistry = \"{backend}\"\nlang = \"en\"\n"),
    )
    .unwrap();
}

#[test]
#[ignore = "needs the local stack: pnpm desktop:e2e"]
fn a_tunnel_started_from_the_window_serves_a_visitor_and_is_drained_on_quit() {
    let env = env();
    let dir = scratch();
    let config = dir.join("home/.nport/config.toml");
    let data = dir.join("data");
    write_config(&config, &env.backend);

    let body = format!("nport desktop e2e {}\n", env.subdomain);
    let port = origin(body.clone());

    let real = Real::spawn(
        egui::Context::default(),
        Options {
            config_path: Some(config.clone()),
            data_dir: Some(data.clone()),
            update: None,
            login: None,
            moving: None,
        },
    )
    .unwrap();
    let mut h = Harness::builder()
        .with_size([1200.0, 756.0])
        .with_context_setup(|ctx| {
            theme::install(ctx, &FontSource::bundled());
            theme::set_reduced_motion(ctx, true);
        })
        .build_ui_state(|ui, app: &mut App| app.ui(ui), App::new(Box::new(real)));

    // First run: a fresh data dir has no marker, so the overlay shows; Skip writes it.
    wait(&mut h, 10, "the onboarding overlay", |h| {
        h.query(id("onboarding:overlay")).is_some()
    });
    click(&mut h, "onboarding:skip");
    wait(&mut h, 10, "the overlay to go", |h| {
        h.query(id("onboarding:overlay")).is_none()
    });
    let marker = data.join("onboarded");
    let deadline = Instant::now() + Duration::from_secs(5);
    while !marker.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(marker.exists(), "Skip did not write {}", marker.display());

    // Every screen renders (the old smoke test's > 200 characters).
    for screen in Screen::NAV {
        click(&mut h, &format!("screen:{}", screen.id()));
        wait(&mut h, 30, screen.id(), |h| window_text(h).len() > 200);
    }

    // Start from the form, with a subdomain of our own.
    h.get_by_label("New Tunnel").click();
    h.run_steps(3);
    fill(&mut h, "port", &port.to_string());
    fill(&mut h, "subdomain", &env.subdomain);
    click(&mut h, "action:start-tunnel");
    let url = format!("https://{}.", env.subdomain);
    wait(&mut h, 60, "the tunnel card", |h| {
        h.state().screen == Screen::Tunnels && window_text(h).contains(&url)
    });
    wait(&mut h, 60, "a live connection", |h| {
        window_text(h).contains("1 live")
    });

    // A visitor through Cloudflare reaches the origin. A new hostname can take a few seconds to route.
    let public = format!("https://{}.{}", env.subdomain, env.domain);
    let mut served = None;
    for _ in 0..60 {
        if let Some((200, got)) = visit(&public) {
            served = Some(got);
            break;
        }
        std::thread::sleep(Duration::from_secs(1));
        h.run_steps(2);
    }
    assert_eq!(
        served.as_deref(),
        Some(body.as_str()),
        "the visitor did not get the origin's body"
    );

    // The exchange reaches the Inspector through the core's observer.
    wait(&mut h, 15, "the exchange in the inspector count", |h| {
        h.query(id("nav-count:inspector"))
            .and_then(|n| n.value())
            .is_some_and(|v| v != "0")
    });
    click(&mut h, "screen:inspector");
    wait(&mut h, 10, "the exchange row", |h| {
        window_text(h).contains("/e2e")
    });

    // Stop removes the card once the tunnel has drained.
    click(&mut h, "screen:tunnels");
    click(&mut h, &format!("action:stop-{}", env.subdomain));
    wait(&mut h, 30, "the card to go", |h| {
        !window_text(h).contains(&url)
    });

    // History has it, with its request count settled.
    click(&mut h, "screen:history");
    wait(&mut h, 10, "the history row", |h| {
        window_text(h).contains(&env.subdomain)
    });
    let history = std::fs::read_to_string(data.join("history.json")).unwrap();
    let sessions: serde_json::Value = serde_json::from_str(&history).unwrap();
    let requests = sessions[0]["requests"].as_u64();
    assert!(
        requests.is_some_and(|n| n >= 1),
        "requests not settled: {history}"
    );

    // The directory answered (listed or empty; unreachable is a failure).
    click(&mut h, "screen:nodes");
    wait(&mut h, 30, "the directory", |h| {
        h.query(id("directory-state:loading")).is_none()
    });
    assert!(
        h.query(id("directory-state:unreachable")).is_none(),
        "the registry did not answer: {}",
        window_text(&h)
    );
    h.get_all_by_label("Network capacity").next().unwrap();

    // Quit drains whatever is left and returns.
    let mut app = h.into_state();
    app.shutdown();
}
