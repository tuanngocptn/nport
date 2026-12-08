//! The window chrome (spec §2): sidebar | (toolbar / content), and the first-run overlay above all.

mod move_offer;
mod onboarding;
mod sidebar;
mod toolbar;

use egui::{CentralPanel, Frame, Margin, Panel, Ui};

use crate::theme::{self, hairline_bottom, hairline_right};
use crate::{Cx, Screen};

pub const SIDEBAR_WIDTH: f32 = 224.0;
pub const TOOLBAR_HEIGHT: f32 = 52.0;

pub const REPO_URL: &str = "https://github.com/tuanngocptn/nport";
pub const ISSUES_URL: &str = "https://github.com/tuanngocptn/nport/issues";
pub const NPM_URL: &str = "https://www.npmjs.com/package/nport";
pub const COFFEE_URL: &str = "https://buymeacoffee.com/tuanngocptn";
pub const SITE_URL: &str = "https://nport.link";

/// Draws the chrome around `content`, which draws the open screen below the toolbar.
pub fn frame(
    ui: &mut Ui,
    screen: Screen,
    cx: &mut Cx<'_>,
    content: impl FnOnce(&mut Ui, &mut Cx<'_>),
) {
    let t = theme::tokens(ui.ctx());
    let whole = ui.max_rect();
    ui.painter().rect_filled(whole, 0.0, t.page);
    ui.painter().rect_filled(whole, 0.0, t.window);

    let side = Panel::left("sidebar")
        .exact_size(SIDEBAR_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(t.sidebar).inner_margin(Margin {
            left: 12,
            right: 12,
            top: 40,
            bottom: 12,
        }))
        .show(ui, |ui| sidebar::show(ui, screen, cx));
    hairline_right(ui.painter(), side.response.rect, t.hair);

    CentralPanel::default()
        .frame(Frame::new().fill(t.content))
        .show(ui, |ui| {
            let bar = Panel::top("toolbar")
                .exact_size(TOOLBAR_HEIGHT)
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    Frame::new()
                        .fill(t.toolbar)
                        .inner_margin(Margin::symmetric(20, 0)),
                )
                .show(ui, |ui| toolbar::show(ui, screen, cx));
            hairline_bottom(ui.painter(), bar.response.rect, t.hair);
            CentralPanel::default()
                .frame(Frame::NONE)
                .show(ui, |ui| content(ui, cx));
        });

    // One panel at a time, the move first: a moved copy restarts and shows onboarding itself.
    if cx.shell.moving != crate::Moving::No {
        move_offer::show(ui.ctx(), cx);
    } else if cx.shell.onboarding {
        onboarding::show(ui.ctx(), cx);
    }
}

/// A page of the site's docs in `lang`: English at `/docs/…`, every other language under its tag,
/// the same URLs the site serves (ADR-0107).
pub fn docs_url(lang: crate::i18n::Lang, page: &str) -> String {
    match lang {
        crate::i18n::Lang::En => format!("{SITE_URL}/docs/{page}"),
        other => format!("{SITE_URL}/{}/docs/{page}", other.tag()),
    }
}

/// Opens `url` in the default browser.
pub fn open(ui: &Ui, url: &str) {
    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
}

/// A star count, grouped the en-US way in every language (spec §2.4), or `—`.
pub fn format_stars(count: Option<u64>) -> String {
    let Some(n) = count else {
        return "—".to_owned();
    };
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
