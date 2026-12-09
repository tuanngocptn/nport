//! The screenshot pass (spec §6.2 shots, seeded like `nport/main:apps/desktop/scripts/screens.mjs`):
//! every screen in dark and light, then Settings, Tunnels, Inspector and History in vi and es.
//! Ignored by default — it renders through wgpu and writes PNGs to look at, not to compare:
//!
//! ```text
//! cargo test -p nport-ui --test it shots -- --ignored
//! ```
//!
//! Files land in `target/tmp/desktop-shots/`.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use egui::Theme;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use nport_core::inspector::{BodyPreview, Exchange};
use nport_ui::backend::{Config, Fake, Msg, Session, TunnelSummary};
use nport_ui::format::now_ms;
use nport_ui::i18n::Lang;
use nport_ui::theme::{self, fonts::FontSource};
use nport_ui::{App, Screen};

const HOUR: i64 = 3_600_000;

fn seeded() -> Fake {
    let fake = Fake::new();
    let now = now_ms();
    {
        let mut s = fake.state();
        s.settings = Config {
            backend: Some("https://gw.nport.link".into()),
            lang: Some("en".into()),
            ..Config::default()
        };
        let session = |sub: &str, port, requests, ago: i64| Session {
            url: format!("https://{sub}.nport.link"),
            subdomain: sub.into(),
            local_port: port,
            local_host: None,
            requests,
            at: u64::try_from(now - ago).unwrap_or(0),
        };
        s.stars = Some(777);
        s.history = vec![
            session("northloop", 3000, None, 2_000),
            session("webhooks-dev", 5173, None, 9_000),
            session("ui-lab", 3000, Some(1_204), 26 * HOUR),
            session("admin-preview", 8000, Some(63), 11 * 24 * HOUR),
            session("demo-acme", 3000, Some(2_881), 14 * 24 * HOUR),
            session("user-4471", 8080, Some(12), 15 * 24 * HOUR),
        ];
    }
    for (sub, port, left) in [("northloop", 3000, 3.2), ("webhooks-dev", 5173, 1.1)] {
        let summary = TunnelSummary {
            url: format!("https://{sub}.nport.link"),
            subdomain: sub.into(),
            expires_at: now + (left * HOUR as f64) as i64,
            local_port: port,
            local_host: None,
        };
        fake.state().tunnels.push(summary.clone());
        fake.push(Msg::Started(Ok(summary)));
        fake.connect_all(sub, "fra05");
    }
    let json = |s: &str| BodyPreview {
        bytes: s.as_bytes().to_vec(),
        total: s.len() as u64,
    };
    let header = |n: &str, v: &str| (n.to_owned(), v.to_owned());
    let exchange = |id, method: &str, path: &str, status, ms, body: BodyPreview| Exchange {
        id,
        at: SystemTime::now(),
        duration: Duration::from_millis(ms),
        method: method.into(),
        url: format!("https://northloop.nport.link{path}"),
        status: Some(status),
        response_body: body,
        ..Exchange::default()
    };
    let mut stripe = exchange(
        9,
        "POST",
        "/api/webhooks/stripe",
        200,
        38,
        json(r#"{"received":true}"#),
    );
    stripe.request_body = json(r#"{"id":"evt_1","type":"invoice.paid","livemode":0}"#);
    stripe.request_headers = vec![
        header("content-type", "application/json"),
        header("stripe-signature", "t=1,v1=…"),
    ];
    stripe.response_headers = vec![
        header("content-type", "application/json"),
        header("x-powered-by", "Express"),
    ];
    let mut users = exchange(
        8,
        "GET",
        "/api/users?page=2",
        200,
        12,
        BodyPreview {
            bytes: Vec::new(),
            total: 1_204,
        },
    );
    users.response_headers = vec![header("content-type", "application/json")];
    for e in [
        exchange(6, "GET", "/assets/app.css", 304, 3, BodyPreview::default()),
        exchange(
            7,
            "DELETE",
            "/api/sessions/abc",
            500,
            512,
            BodyPreview::default(),
        ),
        users,
        stripe,
    ] {
        fake.push(Msg::Exchange {
            subdomain: "northloop".into(),
            exchange: e,
        });
    }
    fake
}

fn out_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("desktop-shots");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save(h: &mut Harness<'_, App>, name: &str) {
    let image = h.render().unwrap();
    let path = out_dir().join(format!("{name}.png"));
    let file = std::fs::File::create(&path).unwrap();
    let mut encoder =
        png::Encoder::new(std::io::BufWriter::new(file), image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(image.as_raw())
        .unwrap();
}

fn harness(theme: Theme, fake: &Fake) -> Harness<'static, App> {
    let mut h = Harness::builder()
        .with_size([1200.0, 756.0])
        .with_pixels_per_point(2.0)
        .with_theme(theme)
        .wgpu()
        .with_context_setup(|ctx| {
            theme::install(ctx, &FontSource::bundled());
            theme::set_reduced_motion(ctx, true);
        })
        .build_ui_state(
            |ui, app: &mut App| app.ui(ui),
            App::new(Box::new(fake.clone())),
        );
    h.run_steps(6);
    h
}

fn open(h: &mut Harness<'_, App>, screen: Screen) {
    h.state_mut().navigate(screen);
    h.run_steps(6);
}

#[test]
#[ignore = "renders through wgpu and writes PNGs; run on demand"]
fn shots() {
    let all = [
        Screen::Tunnels,
        Screen::NewTunnel,
        Screen::Inspector,
        Screen::Nodes,
        Screen::History,
        Screen::Settings,
    ];
    for (theme, name) in [(Theme::Dark, "dark"), (Theme::Light, "light")] {
        let mut h = harness(theme, &seeded());
        for screen in all {
            open(&mut h, screen);
            save(&mut h, &format!("{}-{name}", screen.id()));
        }
    }
    let fake = seeded();
    let mut h = harness(Theme::Dark, &fake);
    for lang in [Lang::Vibe, Lang::Vi, Lang::Es] {
        // The language is the config's (D10): Settings re-reads it on open.
        fake.state().settings.lang = Some(lang.tag().into());
        h.state_mut().shell.lang = lang;
        for screen in [
            Screen::Settings,
            Screen::Tunnels,
            Screen::Inspector,
            Screen::History,
        ] {
            open(&mut h, screen);
            save(&mut h, &format!("{}-dark-{}", screen.id(), lang.tag()));
        }
    }
    // A refused start, so the error card's sentence is looked at in every language (D18).
    for lang in Lang::ALL {
        let fake = Fake::new();
        fake.state()
            .refuse
            .push((3000, nport_ui::backend::ErrorCode::LocalPortClosed));
        let mut h = harness(Theme::Dark, &fake);
        h.state_mut().shell.lang = lang;
        open(&mut h, Screen::NewTunnel);
        crate::click(&mut h, "action:start-tunnel");
        save(&mut h, &format!("new-tunnel-error-dark-{}", lang.tag()));
    }
    // Settings where the binary put a menu bar icon: "Keep the menu bar icon" live and on (ADR-0090).
    for (theme, name) in [(Theme::Dark, "dark"), (Theme::Light, "light")] {
        let fake = seeded();
        let mut h = harness(theme, &fake);
        h.state_mut().shell.menu_bar = true;
        open(&mut h, Screen::Settings);
        save(&mut h, &format!("settings-menu-bar-{name}"));
    }
    menu_bar_icons();
    // The domain dropdown, open, in both themes.
    for (theme, name) in [(Theme::Dark, "dark"), (Theme::Light, "light")] {
        let fake = Fake::new();
        // Two domains, so the list has more than the chosen row.
        if let Ok(directory) = fake.state().nodes.as_mut()
            && let Some(node) = directory.nodes.get_mut(1)
        {
            node.domain = "nport.online".into();
        }
        let mut h = harness(theme, &fake);
        open(&mut h, Screen::NewTunnel);
        crate::click(&mut h, "subdomain-suffix");
        save(&mut h, &format!("new-tunnel-domains-{name}"));
    }
    // A long directory: the dropdown scrolls under its search box, and the Servers list scrolls too.
    let fake = Fake::new();
    if let Ok(directory) = fake.state().nodes.as_mut() {
        let first = directory.nodes[0].clone();
        for (i, domain) in [
            "nport.online",
            "heyboss.wtf",
            "percylab.space",
            "yumoo.co",
            "a.dev",
            "b.dev",
            "c.dev",
        ]
        .into_iter()
        .enumerate()
        {
            directory.nodes.push(nport_ui::backend::Node {
                id: format!("x{i}"),
                domain: domain.into(),
                url: format!("https://gw.{domain}"),
                ..first.clone()
            });
        }
    }
    let mut h = harness(Theme::Dark, &fake);
    open(&mut h, Screen::NewTunnel);
    crate::click(&mut h, "subdomain-suffix");
    save(&mut h, "new-tunnel-domains-long-dark");
    h.get(crate::id("domain-search")).type_text("dev");
    h.run_steps(6);
    save(&mut h, "new-tunnel-domains-search-dark");
    open(&mut h, Screen::Nodes);
    save(&mut h, "nodes-long-dark");
    h.get(crate::id("node-search")).focus();
    h.run_steps(2);
    h.get(crate::id("node-search")).type_text("percy");
    h.run_steps(6);
    save(&mut h, "nodes-search-dark");
    for (theme, name) in [(Theme::Dark, "dark"), (Theme::Light, "light")] {
        let fake = Fake::new();
        fake.state().onboarding = true;
        let mut h = Harness::builder()
            .with_size([1200.0, 756.0])
            .with_pixels_per_point(2.0)
            .with_theme(theme)
            .wgpu()
            .with_context_setup(|ctx| {
                theme::install(ctx, &FontSource::bundled());
                theme::set_reduced_motion(ctx, true);
            })
            .build_ui_state(|ui, app: &mut App| app.ui(ui), App::new(Box::new(fake)));
        h.run_steps(6);
        save(&mut h, &format!("onboarding-{name}"));
    }
    // "Move to Applications?", offered and after a failed move, in each theme and language.
    for (theme, name) in [(Theme::Dark, "dark"), (Theme::Light, "light")] {
        for lang in Lang::ALL {
            let fake = Fake::new();
            fake.state().offer_move = true;
            fake.state().moves = false;
            let mut h = harness(theme, &fake);
            h.state_mut().shell.lang = lang;
            h.run_steps(6);
            save(&mut h, &format!("move-offer-{name}-{}", lang.tag()));
            crate::click(&mut h, "move:go");
            h.run_steps(6);
            save(&mut h, &format!("move-failed-{name}-{}", lang.tag()));
        }
    }
    // The sidebar of a copy apt owns, with a newer version out.
    for lang in Lang::ALL {
        let fake = seeded();
        fake.state().update = nport_ui::update::Status::Managed {
            version: "3.1.0".into(),
        };
        let mut h = harness(Theme::Dark, &fake);
        h.state_mut().shell.lang = lang;
        open(&mut h, Screen::Tunnels);
        save(&mut h, &format!("update-managed-dark-{}", lang.tag()));
    }
}

/// The menu bar icon in each state, on a dark and a light bar, 4× so the dot can be judged.
fn menu_bar_icons() {
    use nport_ui::state::tunnels::Health;
    use nport_ui::widgets::art;
    const SCALE: usize = 4;
    let states = [
        None,
        Some(Health::Serving),
        Some(Health::Partial),
        Some(Health::Down),
    ];
    let (cell, pad) = (44 * SCALE, 12 * SCALE);
    let width = states.len() * (cell + pad) + pad;
    let height = 2 * (cell + pad) + pad;
    let mut rgba = vec![0u8; width * height * 4];
    for (row, (bar, ink)) in [
        ([38u8, 38, 42], egui::Color32::WHITE),
        ([236, 236, 240], egui::Color32::BLACK),
    ]
    .into_iter()
    .enumerate()
    {
        for y in row * (cell + pad)..(row + 1) * (cell + pad) + pad {
            for x in 0..width {
                rgba[(y * width + x) * 4..][..4].copy_from_slice(&[bar[0], bar[1], bar[2], 255]);
            }
        }
        for (col, state) in states.iter().enumerate() {
            let mut icon = art::menu_bar_mark(44, ink).unwrap();
            if let Some(health) = state {
                art::with_dot(&mut icon, health.color());
            }
            let (ox, oy) = (pad + col * (cell + pad), pad + row * (cell + pad));
            for y in 0..cell {
                for x in 0..cell {
                    let src = &icon.rgba[((y / SCALE) * 44 + x / SCALE) * 4..][..4];
                    let dst = &mut rgba[((oy + y) * width + ox + x) * 4..][..4];
                    let a = u16::from(src[3]);
                    for c in 0..3 {
                        dst[c] =
                            ((u16::from(src[c]) * a + u16::from(dst[c]) * (255 - a)) / 255) as u8;
                    }
                }
            }
        }
    }
    let file = std::fs::File::create(out_dir().join("menu-bar-icons.png")).unwrap();
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&rgba)
        .unwrap();
}
