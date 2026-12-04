//! The NPort desktop app. Opens the window and hands everything else to `nport_ui`.
//!
//! Built for `wasm32` it is instead the demo the site embeds at `/embed/` (ADR-0084): the same UI on
//! the `Fake` backend, drawing into a `<canvas id="nport">`, with no network and no updater.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// No console window behind the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod menu_bar;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let icon = nport_ui::widgets::art::icon(include_bytes!("../icon.png"));
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    let tray_icon = icon.clone();
    let options = eframe::NativeOptions {
        viewport: nport_ui::viewport(icon),
        ..Default::default()
    };
    eframe::run_native(
        "NPort",
        options,
        Box::new(|cc| {
            let backend = nport_ui::backend::Real::spawn(
                cc.egui_ctx.clone(),
                nport_ui::backend::Options::from_env(),
            )?;
            let app = nport_ui::App::boot(cc, Box::new(backend));
            #[cfg(any(target_os = "macos", target_os = "windows"))]
            return Ok(menu_bar::Desktop::wrap(
                &cc.egui_ctx,
                app,
                tray_icon.as_ref(),
            ));
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            Ok(Box::new(app))
        }),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    let Some(canvas) = web_sys::window()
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
                Box::new(|cc| {
                    let backend = Demo(nport_ui::backend::Fake::new());
                    let mut app = nport_ui::App::boot(cc, Box::new(backend));
                    app.shell.embed = true;
                    Ok(Box::new(app))
                }),
            )
            .await;
    });
}

/// The `Fake` backend, plus what the real edge does a moment after a start: four connections up.
/// Without it a demo tunnel would sit at "connecting" forever.
#[cfg(target_arch = "wasm32")]
struct Demo(nport_ui::backend::Fake);

#[cfg(target_arch = "wasm32")]
impl nport_ui::backend::Backend for Demo {
    fn send(&mut self, request: nport_ui::backend::Request) {
        self.0.send(request);
        let started = match self.0.state().inbox.last() {
            Some(nport_ui::backend::Msg::Started(Ok(t))) => Some(t.subdomain.clone()),
            _ => None,
        };
        if let Some(subdomain) = started {
            self.0.connect_all(&subdomain, "SIN");
        }
    }

    fn poll(&mut self) -> Vec<nport_ui::backend::Msg> {
        self.0.poll()
    }
}
