//! The NPort desktop app. Opens the window and hands everything else to `nport_ui`.
//!
//! Built for `wasm32` it is instead the demo the site embeds at `/embed/` (ADR-0084): the same UI on
//! the `Demo` backend, drawing into a `<canvas id="nport">`, with no updater. Its servers and capacity
//! are the real directory, read from the site's `/api/nodes` (ADR-0121); everything else is invented.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// No console window behind the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod dock;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod menu_bar;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let icon = nport_ui::widgets::art::icon(include_bytes!("../icon.png"));
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    let tray_icon = icon.clone();
    let options = eframe::NativeOptions {
        viewport: nport_ui::viewport(icon),
        ..Default::default()
    };
    eframe::run_native(
        "NPort",
        options,
        Box::new(|cc| {
            // Here rather than first thing: macOS lets an app pass activation on only once it has
            // finished launching, and the window is not shown yet. The updater starts the new
            // version while this one is still closing, and says so.
            #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
            if !std::env::args().any(|arg| arg == nport_ui::update::install::RELAUNCHED)
                && dock::hand_off()
            {
                std::process::exit(0);
            }
            let backend = nport_ui::backend::Real::spawn(
                cc.egui_ctx.clone(),
                nport_ui::backend::Options::from_env(),
            )?;
            let mut app = nport_ui::App::boot(cc, Box::new(backend));
            // Until the config names a language, the machine's (ADR-0103).
            if let Some(lang) = sys_locale::get_locale()
                .as_deref()
                .and_then(nport_ui::i18n::Lang::from_locale)
            {
                app.shell.lang = lang;
            }
            #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
            return Ok(menu_bar::Desktop::wrap(
                &cc.egui_ctx,
                app,
                tray_icon.as_ref(),
            ));
            #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
            Ok(Box::new(app))
        }),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    let window = web_sys::window();
    // The site's language, from the iframe's `?lang=` (ADR-0107); English when absent.
    let lang = window
        .as_ref()
        .and_then(|w| w.location().search().ok())
        .and_then(|query| {
            query.trim_start_matches('?').split('&').find_map(|pair| {
                pair.strip_prefix("lang=")
                    .and_then(nport_ui::i18n::Lang::parse)
            })
        });
    let Some(canvas) = window
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("nport"))
        .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
    else {
        return;
    };
    wasm_bindgen_futures::spawn_local(async move {
        // An error here is a browser without WebGL 2, and the frame stays blank: nothing to recover.
        let _ = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |cc| {
                    let backend = nport_ui::backend::Demo::new();
                    wasm_bindgen_futures::spawn_local(live::load(
                        backend.live(),
                        cc.egui_ctx.clone(),
                    ));
                    let mut app = nport_ui::App::boot(cc, Box::new(backend));
                    app.shell.embed = true;
                    if let Some(lang) = lang {
                        app.shell.lang = lang;
                    }
                    Ok(Box::new(app))
                }),
            )
            .await;
    });
}

/// The real directory, for the demo (ADR-0121). Any failure leaves the sample servers showing.
#[cfg(target_arch = "wasm32")]
mod live {
    use eframe::wasm_bindgen::{JsCast as _, JsValue};
    use nport_ui::backend::{Live, NodeListResponse, NodeStatus};
    use wasm_bindgen_futures::JsFuture;

    /// Same origin: the gateway sends no CORS header, and the site caches it for every visitor.
    const DIRECTORY: &str = "/api/nodes";

    pub async fn load(live: Live, ctx: eframe::egui::Context) {
        let Some(list) = directory().await else {
            return;
        };
        let urls: Vec<String> = list
            .nodes
            .iter()
            .filter(|n| n.status != NodeStatus::Down)
            .map(|n| n.url.clone())
            .collect();
        live.directory(list);
        ctx.request_repaint();
        for url in urls {
            let (live, ctx) = (live.clone(), ctx.clone());
            wasm_bindgen_futures::spawn_local(async move {
                live.ping(&url, ping(&url).await);
                ctx.request_repaint();
            });
        }
    }

    async fn directory() -> Option<NodeListResponse> {
        let window = web_sys::window()?;
        let response: web_sys::Response = JsFuture::from(window.fetch_with_str(DIRECTORY))
            .await
            .ok()?
            .dyn_into()
            .ok()?;
        if !response.ok() {
            return None;
        }
        let text = JsFuture::from(response.text().ok()?)
            .await
            .ok()?
            .as_string()?;
        serde_json::from_str(&text).ok()
    }

    /// One timed `GET /v1/health` from this browser, as the app times it from the machine: a
    /// fresh visitor's first request carries the connection setup too. `no-cors`, because only
    /// the time is wanted and the gateway sends no CORS header.
    async fn ping(url: &str) -> Option<u64> {
        let window = web_sys::window()?;
        let performance = window.performance()?;
        let init = web_sys::RequestInit::new();
        init.set_mode(web_sys::RequestMode::NoCors);
        init.set_cache(web_sys::RequestCache::NoStore);
        let start = performance.now();
        let request = window.fetch_with_str_and_init(&format!("{url}/v1/health"), &init);
        JsFuture::from(request)
            .await
            .map_err(|_: JsValue| ())
            .ok()?;
        // A float of milliseconds, never negative, far below `u64::MAX`.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        Some((performance.now() - start).round() as u64)
    }
}
