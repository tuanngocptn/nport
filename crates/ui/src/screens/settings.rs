//! Settings (spec §3.6): the two addresses, the inert preferences, support, and the language.
//!
//! `~/.nport/config.toml` is shared with the CLI, so every write is the whole [`Config`] this screen
//! read, with one field changed — and only ever a validated value (D9): an address the field rejects
//! stays in the field and never reaches the file, even when the language is saved after it.

use std::time::Duration;

use web_time::Instant;

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Color32, CornerRadius, FontId, Label, Layout, Margin, Rect, Response, Role, Sense,
    Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::Cx;
use crate::backend::{Config, Msg, Request};
use crate::i18n::{self, Key, Lang, Piece};
use crate::shell::{COFFEE_URL, ISSUES_URL, NPM_URL, REPO_URL, format_stars, open};
use crate::state::settings::check_backend;
use crate::theme::fonts::{Weight, coffee, mono, ui as ui_font};
use crate::theme::{self, HAIRLINE, Tokens, accent, radius};
use crate::widgets::art::{self, Mark, Picture};
use crate::widgets::{
    card, ease, eyebrow, field_frame, input, mix, rich, segmented, spec_edge, switch,
};

const SAVED_FOR: Duration = Duration::from_millis(1400);
const CONFIG_PATH: &str = "~/.nport/config.toml";
const PLACEHOLDER: &str = crate::backend::DEFAULT_BACKEND;
/// Each language in its own words, never translated.
/// Labels for [`Lang::ALL`], in its order.
const LANGUAGES: [&str; 4] = ["English", "VN Viber", "Tiếng Việt", "Español"];

#[derive(Debug, Default)]
enum Status {
    #[default]
    Idle,
    Saved(Instant),
    Failed(crate::backend::ErrorCode),
}

#[derive(Debug, Default)]
pub struct State {
    /// The config as written, as far as this screen knows. `None` until the first read answers.
    saved: Option<Config>,
    load_error: Option<crate::backend::ErrorCode>,
    backend: String,
    registry: String,
    status: Status,
    /// Whether the next `SettingsWritten` answers this screen (Nodes writes the same file).
    writing: bool,
    /// `None` until answered, and for a build that cannot launch at login: the row stays inert.
    launch_at_login: Option<bool>,
}

#[derive(Clone, Copy)]
enum Address {
    Backend,
    Registry,
}

impl State {
    pub fn open(cx: &mut Cx<'_>) -> State {
        cx.send(Request::ReadSettings);
        cx.send(Request::LaunchAtLogin);
        State::default()
    }

    pub fn on_msg(&mut self, msg: &Msg, _cx: &mut Cx<'_>) {
        match msg {
            Msg::Settings(Ok(config)) if self.saved.is_none() => {
                self.backend = config.backend.clone().unwrap_or_default();
                self.registry = config.registry.clone().unwrap_or_default();
                self.saved = Some(config.clone());
            }
            Msg::Settings(Err(code)) if self.saved.is_none() => {
                self.load_error = Some(*code);
            }
            Msg::LaunchAtLogin(on) => self.launch_at_login = *on,
            Msg::SettingsWritten(result) if self.writing => {
                self.writing = false;
                self.status = match result {
                    Ok(()) => Status::Saved(Instant::now()),
                    Err(code) => Status::Failed(*code),
                };
            }
            _ => {}
        }
    }

    fn save(&mut self, next: Config, cx: &mut Cx<'_>) {
        self.saved = Some(next.clone());
        self.status = Status::Idle;
        self.writing = true;
        cx.send(Request::WriteSettings(next));
    }

    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx<'_>) {
        let t = theme::tokens(ui.ctx());
        let Some(saved) = self.saved.clone() else {
            let lang = cx.shell.lang;
            let reading = cx.shell.t(Key::ReadingSettings);
            super::scroll_body(ui, |ui| match self.load_error {
                Some(code) => super::error_card(ui, lang, code),
                None => {
                    ui.label(rich(reading, ui_font(12.0, Weight::Regular), t.muted));
                }
            });
            return;
        };
        super::scroll_body(ui, |ui| {
            let width = ui.available_width().min(576.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - width) / 2.0);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 24.0;
                    // Where a self-hoster looks first: what the two fields below are for.
                    card(ui, Margin::same(16), true, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 7.0;
                        ui.label(rich(
                            cx.shell.t(Key::PrivateServer),
                            ui_font(12.5, Weight::Medium),
                            t.text,
                        ));
                        ui.label(rich(
                            cx.shell.t(Key::PrivateServerBody),
                            ui_font(11.5, Weight::Regular),
                            t.muted,
                        ));
                    });
                    self.address(ui, Address::Backend, &saved, cx, &t);
                    self.address(ui, Address::Registry, &saved, cx, &t);
                    preferences(ui, cx, &t, self.launch_at_login);
                    if !cx.shell.embed {
                        support(ui, cx, &t);
                    }
                    appearance(ui, cx);
                    self.language(ui, &saved, cx, &t);
                    self.status_line(ui, cx.shell.lang, &t);
                });
            });
        });
    }

    fn address(
        &mut self,
        ui: &mut Ui,
        which: Address,
        saved: &Config,
        cx: &mut Cx<'_>,
        t: &Tokens,
    ) {
        let (id, title, text, stored) = match which {
            Address::Backend => ("backend", Key::Backend, &mut self.backend, &saved.backend),
            Address::Registry => (
                "registry",
                Key::Registry,
                &mut self.registry,
                &saved.registry,
            ),
        };
        let mut blurred = false;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            eyebrow(ui, &cx.shell.t(title));
            field_frame(ui, |ui| {
                let response = input(
                    ui,
                    text,
                    id,
                    PLACEHOLDER,
                    mono(13.0, Weight::Regular),
                    vec2(14.0, 10.0),
                    None,
                );
                blurred = response.lost_focus();
                ((), response.has_focus())
            });
            match check_backend(text) {
                Err(rejection) => {
                    let line = format!("{} — {}", rejection.reason(), cx.shell.t(Key::NotSaved));
                    ui.add(
                        Label::new(rich(
                            line,
                            ui_font(11.5, Weight::Regular),
                            t.ink(accent::RED),
                        ))
                        .wrap(),
                    );
                }
                Ok(_) => {
                    let pieces = match which {
                        Address::Backend => {
                            i18n::parts(cx.shell.lang, Key::BackendHint, &["file", "cmd"], &[])
                        }
                        Address::Registry => vec![Piece::Text(cx.shell.t(Key::RegistryHint))],
                    };
                    hint(ui, &pieces, t);
                }
            }
        });
        // Save on blur, and only a value the CLI's parser would accept (blank → the built-in default).
        if let (true, Ok(value)) = (blurred, check_backend(text))
            && value != *stored
        {
            let next = match which {
                Address::Backend => Config {
                    backend: value,
                    ..saved.clone()
                },
                Address::Registry => Config {
                    registry: value,
                    ..saved.clone()
                },
            };
            self.save(next, cx);
        }
    }

    fn language(&mut self, ui: &mut Ui, saved: &Config, cx: &mut Cx<'_>, t: &Tokens) {
        // Through `Lang::parse`, so `vi-VN` highlights Tiếng Việt (D9).
        let current = saved
            .lang
            .as_deref()
            .and_then(Lang::parse)
            .unwrap_or(cx.shell.lang);
        let selected = Lang::ALL.iter().position(|l| *l == current).unwrap_or(0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            eyebrow(ui, &cx.shell.t(Key::Language));
            ui.horizontal(|ui| {
                let clicked = segmented(
                    ui,
                    &LANGUAGES,
                    selected,
                    ui_font(11.5, Weight::Regular),
                    vec2(12.0, 4.0),
                    false,
                );
                if let Some(lang) = clicked.and_then(|i| Lang::ALL.get(i).copied()) {
                    cx.shell.lang = lang;
                    self.save(
                        Config {
                            lang: Some(lang.tag().to_owned()),
                            ..saved.clone()
                        },
                        cx,
                    );
                }
            });
            let pieces = i18n::parts(cx.shell.lang, Key::LanguageHint, &["cmd", "cmd2"], &[]);
            hint(ui, &pieces, t);
        });
    }

    fn status_line(&self, ui: &mut Ui, lang: Lang, t: &Tokens) {
        let (text, color) = match &self.status {
            Status::Saved(at) if at.elapsed() < SAVED_FOR => {
                ui.ctx().request_repaint_after(SAVED_FOR - at.elapsed());
                (i18n::t(lang, Key::Saved), t.muted)
            }
            Status::Failed(code) => (
                i18n::errors::describe(lang, *code).to_owned(),
                t.ink(accent::RED),
            ),
            _ => (String::new(), t.muted),
        };
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 16.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_height(16.0);
                ui.label(rich(text, ui_font(11.5, Weight::Regular), color));
            },
        );
    }
}

/// 11.5/1.625 muted prose with the `{file}`/`{cmd}` slots set in mono `text` (spec §3.6).
fn hint(ui: &mut Ui, pieces: &[Piece], t: &Tokens) {
    let line_height = Some(11.5 * 1.625);
    let prose = TextFormat {
        font_id: ui_font(11.5, Weight::Regular),
        color: t.muted,
        line_height,
        ..TextFormat::default()
    };
    let code = TextFormat {
        font_id: mono(11.5, Weight::Regular),
        color: t.text,
        line_height,
        ..TextFormat::default()
    };
    let mut job = LayoutJob::default();
    for piece in pieces {
        match piece {
            Piece::Text(text) => job.append(text, 0.0, prose.clone()),
            Piece::Slot(name) => {
                let value = if name == "file" { CONFIG_PATH } else { "nport" };
                job.append(value, 0.0, code.clone());
            }
        }
    }
    ui.add(Label::new(job).wrap());
}

/// `launch_at_login` is the first row's switch when this build can launch at login.
/// System, Light, Dark (ADR-0106). Applies at once and saves beside the menu-bar choice, not in
/// the config file the CLI shares: the CLI has no window.
fn appearance(ui: &mut Ui, cx: &mut Cx<'_>) {
    use egui::ThemePreference;
    const CHOICES: [ThemePreference; 3] = [
        ThemePreference::System,
        ThemePreference::Light,
        ThemePreference::Dark,
    ];
    let labels = [Key::ThemeSystem, Key::ThemeLight, Key::ThemeDark].map(|k| cx.shell.t(k));
    let labels = labels.each_ref().map(String::as_str);
    let selected = CHOICES
        .iter()
        .position(|c| *c == cx.shell.theme)
        .unwrap_or(0);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        eyebrow(ui, &cx.shell.t(Key::Theme));
        ui.horizontal(|ui| {
            let clicked = segmented(
                ui,
                &labels,
                selected,
                ui_font(11.5, Weight::Regular),
                vec2(12.0, 4.0),
                false,
            );
            if let Some(choice) = clicked.and_then(|i| CHOICES.get(i).copied()) {
                cx.shell.theme = choice;
                cx.send(Request::SetTheme(choice));
            }
        });
    });
}

fn preferences(ui: &mut Ui, cx: &mut Cx<'_>, t: &Tokens, launch_at_login: Option<bool>) {
    let rows = [
        (
            Key::PrefLaunchAtLogin,
            Key::PrefLaunchAtLoginBody,
            Key::ArrivesWithMenuBar,
        ),
        (
            Key::PrefKeepMenuBar,
            Key::PrefKeepMenuBarBody,
            Key::ArrivesWithMenuBar,
        ),
        (
            Key::PrefNotify,
            Key::PrefNotifyBody,
            Key::ArrivesWithNotifications,
        ),
    ];
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        eyebrow(ui, &cx.shell.t(Key::Preferences));
        card(ui, Margin::ZERO, false, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, (title_key, body, reason)) in rows.into_iter().enumerate() {
                // `Some(on)` for a row with something behind it: launch at login where this build
                // can, the menu bar where the binary put an icon there. The rest stay inert.
                let live = match title_key {
                    Key::PrefLaunchAtLogin => launch_at_login,
                    Key::PrefKeepMenuBar => cx.shell.menu_bar.then_some(cx.shell.keep_menu_bar),
                    _ => None,
                };
                let (title, body, reason) =
                    (cx.shell.t(title_key), cx.shell.t(body), cx.shell.t(reason));
                // A live row shows what it does; an inert one (rule 13) why it cannot yet.
                let second = if live.is_some() { &body } else { &reason };
                let mut clicked = false;
                let row = ui.scope(|ui| {
                    if live.is_none() {
                        // Inert, not deleted: drawn at 45% with the reason, nothing behind it yet.
                        ui.multiply_opacity(0.45);
                    }
                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(15, 12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 14.0;
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.label(rich(&title, ui_font(12.5, Weight::Regular), t.text));
                                    ui.label(rich(second, ui_font(11.0, Weight::Regular), t.muted));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    // The description is for screen readers only.
                                    let on = live.unwrap_or(false);
                                    clicked =
                                        switch(ui, on, live.is_some(), &format!("{title}. {body}"))
                                            .clicked();
                                });
                            });
                        });
                });
                if clicked {
                    let on = !live.unwrap_or(false);
                    if title_key == Key::PrefKeepMenuBar {
                        cx.shell.keep_menu_bar = on;
                        cx.send(Request::KeepMenuBar(on));
                    } else {
                        cx.send(Request::SetLaunchAtLogin(on));
                    }
                }
                let rect = if live.is_some() {
                    row.response.rect
                } else {
                    row.response.on_hover_text(&reason).rect
                };
                if i + 1 < 3 {
                    theme::hairline_bottom(ui.painter(), rect, t.hair);
                }
            }
        });
        // The mockup also draws an "Anonymous analytics" switch. It is never drawn, and nothing
        // says why on screen: the app sends no data anywhere (ADR-0015), so there is nothing to switch.
    });
}

fn support(ui: &mut Ui, cx: &Cx<'_>, t: &Tokens) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        eyebrow(ui, &cx.shell.t(Key::Support));
        card(ui, Margin::ZERO, false, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;

            let first = egui::Frame::new()
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let title = cx.shell.t(Key::CoffeeTitle);
                    let bits = [
                        Bit::Picture(Picture::Coffee, vec2(14.0, 20.0)),
                        Bit::Text(&title, coffee(22.0), accent::COFFEE_INK),
                    ];
                    let pill_w = measure(ui, &bits, Look::Coffee).x;
                    let text_w = (ui.available_width() - pill_w - 20.0).max(260.0);
                    ui.with_layout(
                        Layout::left_to_right(Align::Center).with_main_wrap(true),
                        |ui| {
                            ui.spacing_mut().item_spacing = vec2(20.0, 20.0);
                            ui.allocate_ui_with_layout(
                                vec2(text_w, 0.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.set_width(text_w);
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                    ui.label(rich(
                                        cx.shell.t(Key::SupportTitle),
                                        ui_font(13.5, Weight::Semibold),
                                        t.text,
                                    ));
                                    ui.label(rich(
                                        cx.shell.t(Key::SupportBody),
                                        ui_font(11.5, Weight::Regular),
                                        t.muted,
                                    ));
                                },
                            );
                            if pill(ui, &bits, &title, Look::Coffee).clicked() {
                                open(ui, COFFEE_URL);
                            }
                        },
                    );
                });
            theme::hairline_bottom(ui.painter(), first.response.rect, t.hair);

            egui::Frame::new()
                .inner_margin(Margin::symmetric(18, 14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                        let font = ui_font(12.0, Weight::Medium);
                        let star = cx.shell.t(Key::StarOnGithub);
                        let count = format_stars(cx.shell.stars);
                        let github = [
                            Bit::Mark(Mark::GitHub, 14.0, t.text),
                            Bit::Mark(Mark::Star, 12.0, accent::STAR),
                            Bit::Text(&star, font.clone(), t.text),
                            Bit::Split,
                            Bit::Text(&count, mono(12.0, Weight::Semibold), t.text),
                        ];
                        if pill(ui, &github, &format!("{star} {count}"), Look::Chip).clicked() {
                            open(ui, REPO_URL);
                        }
                        let npm = [
                            Bit::Mark(Mark::Npm, 14.0, t.text),
                            Bit::Text("npm", font.clone(), t.text),
                        ];
                        if pill(ui, &npm, "npm", Look::Chip).clicked() {
                            open(ui, NPM_URL);
                        }
                        let report = cx.shell.t(Key::ReportIssue);
                        if pill(ui, &[Bit::Text(&report, font, t.text)], &report, Look::Chip)
                            .clicked()
                        {
                            open(ui, ISSUES_URL);
                        }
                    });
                });

            let third = egui::Frame::new()
                .inner_margin(Margin::symmetric(18, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    attribution(ui, t);
                });
            theme::hairline_top(ui.painter(), third.response.rect, t.hair);
        });
    });
}

/// Not translated (spec §3.6). Never "MIT licensed": NPort is not open source (ADR-0068).
fn attribution(ui: &mut Ui, t: &Tokens) {
    let font = ui_font(11.5, Weight::Regular);
    // Extend, not wrap: each phrase moves to the next row whole.
    let word = |ui: &mut Ui, text: &str| {
        ui.add(egui::Label::new(rich(text, font.clone(), t.muted)).extend());
    };
    let width = |ui: &Ui, text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font.clone(), t.muted)
            .size()
            .x
    };
    let dot = |ui: &mut Ui| {
        ui.label(rich("·", font.clone(), t.muted.gamma_multiply(0.5)));
    };
    // A group sized to its content, so the wrapping row can move it down when it does not fit;
    // a nested `horizontal` claims the rest of the row and overflows it instead.
    let group = |ui: &mut Ui, w: f32, add: &dyn Fn(&mut Ui)| {
        ui.allocate_ui_with_layout(vec2(w, 18.0), Layout::left_to_right(Align::Center), add);
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(16.0, 8.0);
        let powered = "Powered by Cloudflare";
        let w = Mark::Cloudflare.size(16.0).x + 6.0 + width(ui, powered);
        group(ui, w, &|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (rect, _) = ui.allocate_exact_size(Mark::Cloudflare.size(16.0), Sense::hover());
            art::mark(
                ui.ctx(),
                ui.painter(),
                rect,
                Mark::Cloudflare,
                accent::CLOUDFLARE,
            );
            word(ui, powered);
        });
        dot(ui);
        word(ui, "Free forever");
        dot(ui);
        word(ui, "Created by Nick — Ngoc Pham");
        dot(ui);
        let w = width(ui, "Made with") + 4.0 + 12.0 + 4.0 + width(ui, "in Vietnam");
        group(ui, w, &|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            word(ui, "Made with");
            let (rect, heart) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            heart.widget_info(|| WidgetInfo::labeled(Role::Image, true, "❤️"));
            art::mark(ui.ctx(), ui.painter(), rect, Mark::Heart, accent::RED);
            word(ui, "in Vietnam");
        });
    });
}

/// One piece of a pill.
enum Bit<'a> {
    Mark(Mark, f32, Color32),
    Picture(Picture, Vec2),
    Text(&'a str, FontId, Color32),
    /// The hairline before the star count: 2pt margin, the line, 9pt padding.
    Split,
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    /// The Buy Me a Coffee pill: yellow, the coffee glow, lifts on hover.
    Coffee,
    /// Hairline, `chip`, hover fill + spec.
    Chip,
}

impl Look {
    /// (left, right, vertical) padding and the gap between bits.
    const fn spacing(self) -> (f32, f32, f32, f32) {
        match self {
            Look::Coffee => (13.0, 18.0, 8.0, 9.0),
            Look::Chip => (13.0, 13.0, 7.0, 7.0),
        }
    }
}

fn bit_size(ui: &Ui, bit: &Bit<'_>, gap: f32) -> Vec2 {
    match bit {
        Bit::Mark(mark, height, _) => mark.size(*height),
        Bit::Picture(_, size) => *size,
        Bit::Text(text, font, _) => ui
            .painter()
            .layout_no_wrap((*text).to_owned(), font.clone(), Color32::PLACEHOLDER)
            .size(),
        Bit::Split => vec2(2.0 + 9.0 - gap, 0.0),
    }
}

fn measure(ui: &Ui, bits: &[Bit<'_>], look: Look) -> Vec2 {
    let (left, right, pad_y, gap) = look.spacing();
    let sizes: Vec<Vec2> = bits.iter().map(|b| bit_size(ui, b, gap)).collect();
    let width = sizes.iter().map(|s| s.x).sum::<f32>() + gap * (sizes.len().max(1) - 1) as f32;
    let height = sizes.iter().map(|s| s.y).fold(0.0, f32::max);
    vec2(left + width + right, height + pad_y * 2.0)
}

/// A link capsule drawn from `bits`, announced as `label`.
fn pill(ui: &mut Ui, bits: &[Bit<'_>], label: &str, look: Look) -> Response {
    let t = theme::tokens(ui.ctx());
    let size = measure(ui, bits, look);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Link, true, label));
    let hover = ease(ui, response.id, response.hovered(), 0.18);
    let corner = CornerRadius::same(radius::PILL);
    let painter = ui.painter();
    let rect = match look {
        Look::Coffee => {
            let rect = rect.translate(vec2(0.0, -hover));
            theme::drop_shadow(
                painter,
                rect,
                radius::PILL,
                3.0,
                12.0,
                -3.0,
                Color32::from_rgba_unmultiplied(255, 221, 0, 178),
            );
            painter.rect_filled(rect, corner, accent::YELLOW);
            spec_edge(ui, rect, 9, Color32::from_white_alpha(128));
            rect
        }
        Look::Chip => {
            painter.rect_filled(rect, corner, mix(t.chip, t.hover_fill, hover));
            painter.rect_stroke(
                rect,
                corner,
                Stroke::new(HAIRLINE, t.hair),
                StrokeKind::Inside,
            );
            if hover > 0.0 {
                spec_edge(ui, rect, 9, t.hover_spec.gamma_multiply(hover));
            }
            rect
        }
    };
    let (left, _, _, gap) = look.spacing();
    let mut x = rect.left() + left;
    let cy = rect.center().y;
    for bit in bits {
        let size = bit_size(ui, bit, gap);
        let at = Rect::from_min_size(pos2(x, cy - size.y / 2.0), size);
        match bit {
            Bit::Mark(mark, _, color) => art::mark(ui.ctx(), painter, at, *mark, *color),
            Bit::Picture(picture, _) => art::picture(ui.ctx(), painter, at, *picture),
            Bit::Text(text, font, color) => {
                painter.text(
                    at.left_center(),
                    egui::Align2::LEFT_CENTER,
                    *text,
                    font.clone(),
                    *color,
                );
            }
            Bit::Split => {
                painter.line_segment(
                    [pos2(x + 2.0, rect.top()), pos2(x + 2.0, rect.bottom())],
                    Stroke::new(HAIRLINE, t.hair),
                );
            }
        }
        x += size.x + gap;
    }
    response
}
