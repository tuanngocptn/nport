use egui::accesskit::Toggled;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use nport_ui::App;
use nport_ui::backend::{Config, Fake, Request};
use nport_ui::i18n::Lang;
use nport_ui::state::settings::Rejection;

use crate::{click, harness, id, settle, window_text};

fn opened(fake: &Fake) -> Harness<'static, App> {
    let mut h = harness(fake);
    click(&mut h, "screen:settings");
    h
}

/// Types `text` at the end of `field`, then tabs out of it (the blur that saves).
fn type_then_blur(h: &mut Harness<'static, App>, field: &str, text: &str) {
    h.get(id(field)).focus();
    settle(h);
    h.get(id(field)).type_text(text);
    settle(h);
    h.key_press(egui::Key::Tab);
    settle(h);
}

fn writes(fake: &Fake) -> usize {
    fake.state()
        .sent
        .iter()
        .filter(|r| matches!(r, Request::WriteSettings(_)))
        .count()
}

fn choose(h: &mut Harness<'static, App>, label: &str) {
    h.get_by_label(label).scroll_to_me();
    settle(h);
    h.get_by_label(label).click();
    settle(h);
}

#[test]
fn the_fields_show_the_saved_addresses() {
    let fake = Fake::new();
    fake.state().settings = Config {
        backend: Some("http://localhost:8787".into()),
        registry: Some("https://registry.example.test".into()),
        ..Config::default()
    };
    let h = opened(&fake);
    assert_eq!(
        h.get(id("backend")).value().as_deref(),
        Some("http://localhost:8787")
    );
    assert_eq!(
        h.get(id("registry")).value().as_deref(),
        Some("https://registry.example.test")
    );
    assert!(window_text(&h).len() > 200, "{}", window_text(&h));
    // Inert, not deleted: the menu-bar and notification switches are drawn and cannot be used.
    for title in ["Keep the menu bar icon", "Notify before auto-cleanup"] {
        let switch = h
            .get_all_by_label_contains(title)
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Switch);
        assert!(
            switch.is_some_and(|n| n.accesskit_node().is_disabled()),
            "{title}"
        );
    }
}

fn launch_switch(h: &Harness<'static, App>) -> (bool, Option<Toggled>) {
    let node = h
        .get_all_by_label_contains("Launch at login")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Switch)
        .expect("the launch-at-login switch");
    let node = node.accesskit_node();
    (node.is_disabled(), node.toggled())
}

#[test]
fn launch_at_login_turns_on_and_off_through_the_backend() {
    let fake = Fake::new();
    let mut h = opened(&fake);
    assert_eq!(launch_switch(&h), (false, Some(Toggled::False)));
    h.get_all_by_label_contains("Launch at login")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Switch)
        .expect("switch")
        .click();
    settle(&mut h);
    assert_eq!(fake.state().launch_at_login, Some(true));
    assert_eq!(launch_switch(&h), (false, Some(Toggled::True)));
}

#[test]
fn launch_at_login_is_inert_where_the_build_cannot_do_it() {
    let fake = Fake::new();
    fake.state().launch_at_login = None;
    let h = opened(&fake);
    assert!(launch_switch(&h).0);
}

#[test]
fn a_valid_backend_is_saved_trimmed_on_blur_keeping_every_other_key() {
    let fake = Fake::new();
    fake.state().settings = Config {
        node: Some("hk1".into()),
        lang: Some("en".into()),
        ..Config::default()
    };
    let mut h = opened(&fake);
    assert_eq!(writes(&fake), 0);
    type_then_blur(&mut h, "backend", " http://localhost:8787 ");
    let saved = fake.state().settings.clone();
    assert_eq!(saved.backend.as_deref(), Some("http://localhost:8787"));
    assert_eq!(saved.node.as_deref(), Some("hk1"));
    assert_eq!(saved.lang.as_deref(), Some("en"));
    h.get_by_label("Saved");
}

#[test]
fn an_invalid_backend_shows_why_and_is_never_written_even_by_a_language_change() {
    let fake = Fake::new();
    let mut h = opened(&fake);
    type_then_blur(&mut h, "backend", "localhost:8787");
    h.get_by_label(&format!("{} — not saved", Rejection::NoScheme.reason()));
    assert_eq!(writes(&fake), 0);

    choose(&mut h, "Español");
    assert_eq!(writes(&fake), 1);
    let saved = fake.state().settings.clone();
    assert_eq!(saved.lang.as_deref(), Some("es"));
    assert_eq!(saved.backend, None, "D9: only validated values are written");
}

#[test]
fn the_language_switch_rerenders_the_window_and_saves_lang() {
    let fake = Fake::new();
    fake.state().settings.backend = Some("http://localhost:8787".into());
    let mut h = opened(&fake);
    choose(&mut h, "Tiếng Việt");
    assert_eq!(h.state().shell.lang, Lang::Vi);
    // A support pill and the save status, both in Vietnamese now.
    h.get_by_label("Báo lỗi");
    h.get_by_label("Đã lưu");
    let saved = fake.state().settings.clone();
    assert_eq!(saved.lang.as_deref(), Some("vi"));
    assert_eq!(saved.backend.as_deref(), Some("http://localhost:8787"));
}

/// The app as the binary starts it on a machine whose OS locale gave `lang` (ADR-0103).
fn booted_in(fake: &Fake, lang: Lang) -> Harness<'static, App> {
    let mut app = App::new(Box::new(fake.clone()));
    app.shell.lang = lang;
    let mut h = Harness::builder()
        .with_size([1200.0, 756.0])
        .with_context_setup(|ctx| {
            nport_ui::theme::install(ctx, &nport_ui::theme::fonts::FontSource::bundled());
            nport_ui::theme::set_reduced_motion(ctx, true);
        })
        .build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    settle(&mut h);
    h
}

#[test]
fn a_first_run_keeps_the_machines_language_until_one_is_chosen() {
    // Nothing in the config: the OS locale's language stays, and Settings highlights it.
    let fake = Fake::new();
    let mut h = booted_in(&fake, Lang::Vibe);
    click(&mut h, "screen:settings");
    assert_eq!(h.state().shell.lang, Lang::Vibe);
    let on = h.get_by_label("VN Viber").accesskit_node().toggled() == Some(Toggled::True);
    assert!(on, "the picker should show the language the window is in");
}

#[test]
fn a_language_already_chosen_beats_the_machines() {
    // Someone who picked English before an update still gets English on a Vietnamese machine.
    let fake = Fake::new();
    fake.state().settings.lang = Some("en".into());
    let h = booted_in(&fake, Lang::Vibe);
    assert_eq!(h.state().shell.lang, Lang::En);
}

#[test]
fn a_regional_tag_highlights_its_language() {
    let fake = Fake::new();
    fake.state().settings.lang = Some("vi-VN".into());
    let h = opened(&fake);
    let on = |label: &str| h.get_by_label(label).accesskit_node().toggled() == Some(Toggled::True);
    assert!(on("Tiếng Việt"));
    assert!(!on("English"));
}

#[test]
fn the_attribution_names_cloudflare_and_the_author_and_never_a_licence() {
    let fake = Fake::new();
    let h = opened(&fake);
    let text = window_text(&h);
    for want in [
        "Powered by Cloudflare",
        "Free forever",
        "Created by Nick — Ngoc Pham",
        "Made with ❤️ in Vietnam",
    ] {
        assert!(text.contains(want), "{want:?} in {text}");
    }
    assert!(!text.contains("MIT licensed"));
}

fn keep_switch<'a>(h: &'a Harness<'static, App>) -> egui_kittest::Node<'a> {
    h.get_all_by_label_contains("Keep the menu bar icon")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Switch)
        .unwrap()
}

#[test]
fn with_a_menu_bar_icon_the_keep_switch_works_and_is_saved() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    h.state_mut().shell.menu_bar = true;
    click(&mut h, "screen:settings");
    assert!(!keep_switch(&h).accesskit_node().is_disabled());
    // On by default: closing the window leaves tunnels serving.
    assert_eq!(
        keep_switch(&h).accesskit_node().toggled(),
        Some(Toggled::True)
    );
    keep_switch(&h).scroll_to_me();
    settle(&mut h);
    keep_switch(&h).click();
    settle(&mut h);
    assert_eq!(
        keep_switch(&h).accesskit_node().toggled(),
        Some(Toggled::False)
    );
    assert!(!fake.state().keep_menu_bar);
    assert!(fake.state().sent.contains(&Request::KeepMenuBar(false)));
    // Notify still has nothing behind it.
    let notify = h
        .get_all_by_label_contains("Notify before auto-cleanup")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Switch);
    assert!(notify.is_some_and(|n| n.accesskit_node().is_disabled()));
}

#[test]
fn closing_goes_to_the_menu_bar_only_when_kept_and_never_after_quit() {
    let fake = Fake::new();
    fake.state().keep_menu_bar = false;
    let mut h = harness(&fake);
    assert!(!h.state().shell.keep_menu_bar, "read at startup");
    h.state_mut().shell.keep_menu_bar = true;
    assert!(
        !h.state().closes_to_menu_bar(),
        "no icon, nothing to hide behind"
    );
    h.state_mut().shell.menu_bar = true;
    assert!(h.state().closes_to_menu_bar());
    h.state_mut().shell.keep_menu_bar = false;
    assert!(!h.state().closes_to_menu_bar());
    h.state_mut().shell.keep_menu_bar = true;
    h.state_mut().quit(&egui::Context::default());
    assert!(!h.state().closes_to_menu_bar());
}

#[test]
fn appearance_follows_the_os_until_dark_is_chosen_then_saves_it() {
    let fake = Fake::new();
    let mut h = opened(&fake);
    let on = |h: &Harness<'static, App>, label: &str| {
        h.get_by_label(label).accesskit_node().toggled() == Some(Toggled::True)
    };
    assert!(on(&h, "System"), "follows the OS by default");
    choose(&mut h, "Dark");
    assert!(on(&h, "Dark"));
    assert_eq!(
        h.ctx.options(|o| o.theme_preference),
        egui::ThemePreference::Dark
    );
    assert_eq!(fake.state().theme, egui::ThemePreference::Dark);
    assert!(
        fake.state()
            .sent
            .contains(&Request::SetTheme(egui::ThemePreference::Dark))
    );
}

#[test]
fn a_saved_theme_is_applied_at_startup() {
    let fake = Fake::new();
    fake.state().theme = egui::ThemePreference::Light;
    let h = harness(&fake);
    assert_eq!(
        h.ctx.options(|o| o.theme_preference),
        egui::ThemePreference::Light
    );
}
