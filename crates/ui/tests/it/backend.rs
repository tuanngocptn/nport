//! The real backend, spawned on temp dirs against a backend nothing listens on. No network leaves
//! the machine: the config written first points every call at `127.0.0.1:1`.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use nport_ui::backend::{Backend, Config, ErrorCode, Msg, Options, Real, Request};

const UNREACHABLE: &str = "http://127.0.0.1:1";

/// Sends `request` and waits for the first message `pick` accepts, up to ten seconds.
fn ask<T>(real: &mut Real, request: Request, pick: impl Fn(Msg) -> Option<T>) -> T {
    real.send(request.clone());
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if let Some(found) = real.poll().into_iter().find_map(&pick) {
            return found;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("no answer to {request:?}");
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nport-ui-it-backend-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_real_backend_answers_every_local_request_and_shuts_down_twice() {
    let dir = scratch();
    let mut real = Real::spawn(
        egui::Context::default(),
        Options {
            config_path: Some(dir.join("home/.nport/config.toml")),
            data_dir: Some(dir.join("data")),
            update: None,
            login: None,
            moving: None,
        },
    )
    .unwrap();

    let settings = |msg| match msg {
        Msg::Settings(result) => Some(result),
        _ => None,
    };
    assert_eq!(
        ask(&mut real, Request::ReadSettings, settings),
        Ok(Config::default())
    );

    let config = Config {
        backend: Some(UNREACHABLE.to_owned()),
        registry: None,
        lang: Some("es".to_owned()),
        ..Config::default()
    };
    let written = ask(
        &mut real,
        Request::WriteSettings(config.clone()),
        |msg| match msg {
            Msg::SettingsWritten(result) => Some(result),
            _ => None,
        },
    );
    assert_eq!(written, Ok(()));
    assert_eq!(ask(&mut real, Request::ReadSettings, settings), Ok(config));

    let onboarding = |msg| match msg {
        Msg::Onboarding(show) => Some(show),
        _ => None,
    };
    assert!(ask(&mut real, Request::NeedsOnboarding, onboarding));
    real.send(Request::FinishOnboarding);
    // Requests are answered in order, so this one sees the marker.
    assert!(!ask(&mut real, Request::NeedsOnboarding, onboarding));

    let tunnels = ask(&mut real, Request::ListTunnels, |msg| match msg {
        Msg::Tunnels(result) => Some(result),
        _ => None,
    });
    assert_eq!(tunnels, Ok(Vec::new()));

    let limits = ask(&mut real, Request::ServerLimits, |msg| match msg {
        Msg::Limits(limits) => Some(limits),
        _ => None,
    });
    assert_eq!(
        limits, None,
        "an unreachable control plane is unknown, not a guess"
    );

    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let started = ask(
        &mut real,
        Request::StartTunnel {
            local_port: closed,
            local_host: None,
            backend: None,
            subdomain: Some("myapp".to_owned()),
        },
        |msg| match msg {
            Msg::Started(result) => Some(result),
            _ => None,
        },
    );
    assert_eq!(started, Err(ErrorCode::LocalPortClosed));

    let stop = ask(
        &mut real,
        Request::StopTunnel {
            subdomain: "myapp".to_owned(),
        },
        |msg| match msg {
            Msg::StopFailed(code) => Some(code),
            _ => None,
        },
    );
    assert_eq!(stop, ErrorCode::TunnelNotFound);

    let history = ask(&mut real, Request::ListHistory, |msg| match msg {
        Msg::History(sessions) => Some(sessions),
        _ => None,
    });
    assert!(
        history.is_empty(),
        "a tunnel that never started is not history"
    );

    real.shutdown();
    real.shutdown();
    drop(real);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn shutdown_finishes_every_request_sent_before_it() {
    // A StopTunnel sent just before shutdown used to be dropped mid-DELETE, leaving the lease held
    // on the server. The marker stands in for the DELETE: the last of a long queue, then shutdown at
    // once, and it must be on disk when shutdown returns.
    let dir = std::env::temp_dir().join(format!("nport-ui-it-queue-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut real = Real::spawn(
        egui::Context::default(),
        Options {
            config_path: Some(dir.join("home/.nport/config.toml")),
            data_dir: Some(dir.join("data")),
            update: None,
            login: None,
            moving: None,
        },
    )
    .unwrap();
    for _ in 0..500 {
        real.send(Request::ReadSettings);
    }
    real.send(Request::FinishOnboarding);
    real.shutdown();
    assert!(
        dir.join("data/onboarded").exists(),
        "a request sent before shutdown was still queued when it returned"
    );
    real.send(Request::ReadSettings); // after shutdown: ignored, not a panic
    drop(real);
    std::fs::remove_dir_all(&dir).unwrap();
}
