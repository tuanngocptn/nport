//! The NPort desktop app. Opens the window and hands everything else to `nport_ui`.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// No console window behind the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let icon = nport_ui::widgets::art::icon(include_bytes!("../icon.png"));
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
            Ok(Box::new(nport_ui::App::boot(cc, Box::new(backend))))
        }),
    )
}
