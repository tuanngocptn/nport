//! The menu bar icon (ADR-0090): an icon in the macOS menu bar, the Windows notification area or a
//! Linux panel that hosts StatusNotifierItems, with a dot in its corner for the worst tunnel's
//! health and none when nothing runs. Its menu has Buy me a coffee and Star on GitHub on top, then
//! the running tunnels, each behind its own dot (click one to open it in the browser) with a Copy
//! item under it, then "Open NPort" and "Quit NPort". While Settings' "Keep the menu bar icon" is on — the default — closing the window only
//! hides it and tunnels keep serving; Quit here is the way out.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32};
use nport_ui::i18n::Lang;
use nport_ui::state::tunnels::{self, Health, Row, Status};
use nport_ui::widgets::art;
use tray_icon::menu::{
    Icon as MenuIcon, IconMenuItem, IsMenuItem, Menu, MenuEvent, MenuId, MenuItem,
    PredefinedMenuItem,
};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Whether anything shows the icon. Always on macOS and Windows; on Linux only while a panel has
/// registered as a StatusNotifier host — GNOME without the AppIndicator extension has none, and
/// hiding the window there would leave no way back to it.
#[cfg(target_os = "linux")]
fn tray_shows() -> bool {
    let host = || -> zbus::Result<bool> {
        let bus = zbus::blocking::Connection::session()?;
        zbus::blocking::Proxy::new(
            &bus,
            "org.kde.StatusNotifierWatcher",
            "/StatusNotifierWatcher",
            "org.kde.StatusNotifierWatcher",
        )?
        .get_property("IsStatusNotifierHostRegistered")
    };
    host().unwrap_or(false)
}

#[cfg(not(target_os = "linux"))]
fn tray_shows() -> bool {
    true
}

/// The language, each tunnel's (url, port, status) and the URL just copied, as the rows were last
/// built from.
type Shown = (Lang, Vec<(String, u16, Status)>, Option<String>);

const COFFEE: &str = "coffee";
const STAR: &str = "star";
const OPEN: &str = "open";
const QUIT: &str = "quit";
/// The app menu's Quit (Cmd-Q): closes the window as its red button does, so it hides to the menu
/// bar while the icon is kept. Only the icon's Quit ends the app.
#[cfg(target_os = "macos")]
const CLOSE: &str = "close";
/// A tunnel's copy item: this, then its URL. A tunnel row's id is the bare URL.
const COPY: &str = "copy:";
/// How long "Copied" shows, beside the icon and on the item.
const COPIED_FOR: Duration = Duration::from_secs(2);
/// Items above the tunnel rows: Buy me a coffee, Star on GitHub and their separator.
const HEAD: usize = 3;

/// The app, plus the icon. Everything else is the app's.
pub struct Desktop {
    app: nport_ui::App,
    tray: TrayIcon,
    menu: Menu,
    coffee: MenuItem,
    star: MenuItem,
    open: MenuItem,
    quit: MenuItem,
    clicks: mpsc::Receiver<MenuId>,
    /// The coloured app icon, which Windows shows; macOS draws the logo mark.
    base: Option<egui::IconData>,
    /// The dot and the bar's theme the icon was last drawn for.
    badge: Option<(Option<Health>, bool)>,
    /// The language the items are labelled in; the config is read after the icon is made.
    lang: Option<Lang>,
    /// What the tunnel rows at the top of the menu were built from, and how many items they are.
    shown: Option<Shown>,
    rows: usize,
    /// The URL last copied and when, while "Copied" shows.
    copied: Option<(String, Instant)>,
    /// Closed to the menu bar, so out of the Dock until opened again.
    hidden: bool,
    /// The app has gone inactive since it was hidden. Until then it is still active from the click
    /// that closed it, which is not a launch.
    armed: bool,
    /// The menu bar's app menu, kept for its Quit item's label.
    #[cfg(target_os = "macos")]
    app_menu: (Menu, MenuItem),
}

impl Desktop {
    /// The app with its icon, or the bare app when the OS refused one: it then runs as the old one
    /// did, close quits. Call on the main thread once the event loop runs, which eframe's creator
    /// closure is.
    pub fn wrap(
        ctx: &egui::Context,
        mut app: nport_ui::App,
        app_icon: Option<&egui::IconData>,
    ) -> Box<dyn eframe::App> {
        let words = app.shell.menu_bar_items();
        // On top, as the sidebar's card is: the one ask the app makes (`.claude/DESIGN.md` §9).
        let coffee = MenuItem::with_id(COFFEE, format!("☕  {}", words.coffee), true, None);
        let star = MenuItem::with_id(STAR, format!("⭐  {}", words.star), true, None);
        let open = MenuItem::with_id(OPEN, words.open, true, None);
        let quit = MenuItem::with_id(QUIT, &words.quit, true, None);
        let menu = Menu::new();
        if menu
            .append_items(&[
                &coffee,
                &star,
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::separator(),
                &open,
                &quit,
            ])
            .is_err()
        {
            return Box::new(app);
        }
        // No picture yet: the first frame draws one, dot and all.
        let Ok(tray) = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_tooltip("NPort")
            .build()
        else {
            return Box::new(app);
        };
        // The OS delivers clicks outside any frame: queue them and wake the loop, hidden or not.
        let (tx, clicks) = mpsc::channel();
        let waker = ctx.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
            let _ = tx.send(event.id);
            waker.request_repaint();
        })));
        app.shell.menu_bar = tray_shows();
        Box::new(Desktop {
            app,
            tray,
            menu,
            coffee,
            star,
            open,
            quit,
            clicks,
            base: app_icon.cloned(),
            badge: None,
            lang: None,
            shown: None,
            rows: 0,
            copied: None,
            hidden: false,
            armed: false,
            #[cfg(target_os = "macos")]
            app_menu: app_menu(&words.quit),
        })
    }

    fn show(&mut self, ctx: &egui::Context) {
        self.hidden = false;
        crate::dock::show();
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    /// Redraws the icon when the worst tunnel's health or the bar's theme changes.
    fn sync_badge(&mut self, ctx: &egui::Context) {
        let now = (
            tunnels::overall(&self.app.shell.rows),
            ctx.theme() == egui::Theme::Dark,
        );
        if self.badge == Some(now) {
            return;
        }
        self.badge = Some(now);
        let _ = match picture(self.base.as_ref(), now.0, now.1) {
            #[cfg(target_os = "macos")]
            Some((icon, true)) => self.tray.set_icon_templated(Some(icon)),
            Some((icon, _)) => self.tray.set_icon(Some(icon)),
            None => {
                self.tray.set_title(Some("NPort"));
                Ok(())
            }
        };
    }

    /// Rebuilds the tunnel rows when a tunnel starts, stops or changes state.
    fn sync_rows(&mut self) {
        let shell = &self.app.shell;
        let now = (
            shell.lang,
            shell
                .rows
                .iter()
                .map(|r| (r.url.clone(), r.local_port, r.status))
                .collect::<Vec<_>>(),
            self.copied.as_ref().map(|(url, _)| url.clone()),
        );
        if self.shown.as_ref() == Some(&now) {
            return;
        }
        for _ in 0..self.rows {
            self.menu.remove_at(HEAD);
        }
        let words = shell.menu_bar_items();
        let items: Vec<Box<dyn IsMenuItem>> = if shell.rows.is_empty() {
            vec![Box::new(MenuItem::new(words.none, false, None))]
        } else {
            shell
                .rows
                .iter()
                .flat_map(|row| {
                    let done = now.2.as_deref() == Some(row.url.as_str());
                    // Indented under its row: no menu API here sets an indentation level.
                    let label = if done {
                        format!("        ✓ {}", words.copied)
                    } else {
                        format!("        {}", words.copy)
                    };
                    let copy: Box<dyn IsMenuItem> = Box::new(MenuItem::with_id(
                        format!("{COPY}{}", row.url),
                        label,
                        true,
                        None,
                    ));
                    [row_item(row), copy]
                })
                .collect()
        };
        let refs: Vec<&dyn IsMenuItem> = items.iter().map(AsRef::as_ref).collect();
        self.rows = if self.menu.insert_items(&refs, HEAD).is_ok() {
            refs.len()
        } else {
            0
        };
        self.shown = Some(now);
    }
}

/// The icon with `badge`'s dot in its corner, or bare when nothing runs, and whether it is a
/// template. macOS: the logo mark, as a template the system tints for the bar while bare; a dot
/// needs colour, so then the mark is inked for the bar's theme itself. Windows: the app icon.
fn picture(
    base: Option<&egui::IconData>,
    badge: Option<Health>,
    dark: bool,
) -> Option<(Icon, bool)> {
    let (mut image, template) = if cfg!(target_os = "macos") {
        let ink = if dark { Color32::WHITE } else { Color32::BLACK };
        // 22 pt, the menu bar's full height, at 2×.
        (art::menu_bar_mark(44, ink)?, badge.is_none())
    } else {
        (base?.clone(), false)
    };
    if let Some(health) = badge {
        art::with_dot(&mut image, health.color());
    }
    let icon = Icon::from_rgba(image.rgba, image.width, image.height).ok()?;
    Some((icon, template))
}

/// `🟢  northloop.nport.link  :3000`. The id is the URL, which a click opens.
fn row_item(row: &Row) -> Box<dyn IsMenuItem> {
    let host = row.url.split_once("://").map_or(&*row.url, |(_, h)| h);
    let label = format!("{host}  :{}", row.local_port);
    let health = tunnels::health(row);
    // macOS drew no image on these rows when tried (macOS 27), but always draws emoji in colour;
    // Win32 menus are the reverse, drawing emoji in one colour and images as given.
    if cfg!(target_os = "macos") {
        let dot = match health {
            Health::Serving => "🟢",
            Health::Partial => "🟡",
            Health::Down => "🔴",
        };
        Box::new(MenuItem::with_id(
            row.url.clone(),
            format!("{dot}  {label}"),
            true,
            None,
        ))
    } else {
        Box::new(IconMenuItem::with_id(
            row.url.clone(),
            label,
            true,
            dot(health.color()),
            None,
        ))
    }
}

/// winit's default app menu, the same items, but Quit (Cmd-Q) closes the window instead of ending
/// the app. Installed after winit's, which it replaces.
#[cfg(target_os = "macos")]
fn app_menu(quit: &str) -> (Menu, MenuItem) {
    use tray_icon::menu::Submenu;
    use tray_icon::menu::accelerator::{Accelerator, Code, Modifiers};
    let close = MenuItem::with_id(
        CLOSE,
        quit,
        true,
        Some(Accelerator::new(Modifiers::META, Code::KeyQ)),
    );
    let menu = Menu::new();
    let items = Submenu::with_items(
        "NPort",
        true,
        &[
            &PredefinedMenuItem::about(None, None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::services(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &close,
        ],
    );
    // Without it winit's menu stays, and Cmd-Q quits as before: worse, not broken.
    if let Ok(items) = items
        && menu.append(&items).is_ok()
    {
        menu.init_for_nsapp();
    }
    (menu, close)
}

/// While hidden, whether the app was launched again. `armed` turns on once the app has been seen
/// inactive: until then it is still active from the click that closed the window, and treating that
/// as a launch opened the window again at once.
fn launched_again(armed: &mut bool, active: bool) -> bool {
    if active && *armed {
        return true;
    }
    *armed |= !active;
    false
}

/// A status dot: 32 px square, so 16 pt on a 2× screen, with the disc in its middle half.
fn dot(color: Color32) -> Option<MenuIcon> {
    MenuIcon::from_rgba(dot_rgba(color), DOT, DOT).ok()
}

const DOT: u32 = 32;

fn dot_rgba(color: Color32) -> Vec<u8> {
    let (center, radius) = (DOT as f32 / 2.0, DOT as f32 / 4.0);
    (0..DOT * DOT)
        .flat_map(|i| {
            let (x, y) = ((i % DOT) as f32 + 0.5, (i / DOT) as f32 + 0.5);
            let distance = ((x - center).powi(2) + (y - center).powi(2)).sqrt();
            // One pixel of falloff at the edge, so the disc is not jagged.
            let coverage = (radius + 0.5 - distance).clamp(0.0, 1.0);
            [color.r(), color.g(), color.b(), (coverage * 255.0) as u8]
        })
        .collect()
}

impl eframe::App for Desktop {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.lang != Some(self.app.shell.lang) {
            self.lang = Some(self.app.shell.lang);
            let words = self.app.shell.menu_bar_items();
            self.coffee.set_text(format!("☕  {}", words.coffee));
            self.star.set_text(format!("⭐  {}", words.star));
            self.open.set_text(words.open);
            #[cfg(target_os = "macos")]
            self.app_menu.1.set_text(&words.quit);
            self.quit.set_text(words.quit);
        }
        while let Ok(id) = self.clicks.try_recv() {
            match id.as_ref() {
                COFFEE => ctx.open_url(egui::OpenUrl::new_tab(nport_ui::shell::COFFEE_URL)),
                STAR => ctx.open_url(egui::OpenUrl::new_tab(nport_ui::shell::REPO_URL)),
                OPEN => self.show(ctx),
                QUIT => self.app.quit(ctx),
                // A close request, so `App::logic` decides: hide while the icon is kept, else quit.
                #[cfg(target_os = "macos")]
                CLOSE => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                id => match id.strip_prefix(COPY) {
                    // The menu closes on the click, so the feedback is "Copied" beside the icon
                    // (macOS; Windows has no title there) and on the item itself for a moment.
                    Some(url) => {
                        ctx.copy_text(url.to_owned());
                        self.copied = Some((url.to_owned(), Instant::now()));
                        self.tray
                            .set_title(Some(self.app.shell.menu_bar_items().copied));
                        ctx.request_repaint_after(COPIED_FOR);
                    }
                    None => ctx.open_url(egui::OpenUrl::new_tab(id)),
                },
            }
        }
        if self
            .copied
            .as_ref()
            .is_some_and(|(_, at)| at.elapsed() >= COPIED_FOR)
        {
            self.copied = None;
            self.tray.set_title(None::<&str>);
        }
        // A Linux panel can come or go while the app runs: ask again before closing hides the window.
        let closing = ctx.input(|i| i.viewport().close_requested());
        if closing {
            self.app.shell.menu_bar = tray_shows();
        }
        // Launched again from Applications while hidden: nothing else tells a windowless app, so
        // look twice a second.
        if self.hidden {
            if launched_again(&mut self.armed, crate::dock::activated()) {
                self.show(ctx);
            } else {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
        }
        if closing && self.app.closes_to_menu_bar() {
            self.hidden = true;
            self.armed = false;
            crate::dock::hide();
        }
        self.app.logic(ctx);
        self.sync_rows();
        self.sync_badge(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.app.ui(ui);
    }

    fn on_exit(&mut self) {
        self.app.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_click_that_closed_the_window_is_not_a_launch() {
        let mut armed = false;
        assert!(
            !launched_again(&mut armed, true),
            "still active from the close"
        );
        assert!(!launched_again(&mut armed, false));
        assert!(
            launched_again(&mut armed, true),
            "active again after going inactive"
        );
    }

    #[test]
    fn a_dot_is_a_solid_disc_in_the_middle_and_clear_at_the_edges() {
        let green = Color32::from_rgb(48, 209, 88);
        let rgba = dot_rgba(green);
        let alpha = |x: u32, y: u32| rgba[((y * DOT + x) * 4 + 3) as usize];
        assert_eq!(rgba.len(), (DOT * DOT * 4) as usize);
        assert_eq!(alpha(16, 16), 255);
        assert_eq!(alpha(0, 0), 0);
        assert_eq!(alpha(16, 2), 0, "the disc fills only the middle half");
        assert_eq!(&rgba[..3], &[48, 209, 88]);
    }
}
