//! The toolbar (spec §2.4): title, the subtitle that truncates, the star pill and the live pill.

use egui::{
    Align, CornerRadius, Label, Layout, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
    pos2, vec2,
};

use super::{REPO_URL, format_stars, open};
use crate::i18n::{Key, Lang};
use crate::state::tunnels::live_count;
use crate::theme::fonts::{Weight, mono, ui as ui_font};
use crate::theme::{self, HAIRLINE, accent, radius};
use crate::widgets::art::{self, Mark};
use crate::widgets::{dot, ease, mix, rich, spec_edge};
use crate::{Cx, Screen};

pub fn show(ui: &mut Ui, screen: Screen, cx: &mut Cx<'_>) {
    let t = theme::tokens(ui.ctx());
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        live_pill(ui, cx);
        if !cx.shell.embed {
            star_pill(ui, cx);
        }
        ui.add_space(4.0);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.label(
                rich(
                    cx.shell.t(screen.title()),
                    ui_font(14.0, Weight::Semibold),
                    t.text,
                )
                .extra_letter_spacing(-0.21),
            );
            let subtitle = subtitle(
                cx.shell.lang,
                screen,
                cx.shell.limits.as_ref().map(|l| l.tunnel_duration_ms),
            );
            ui.add(Label::new(rich(subtitle, mono(12.0, Weight::Regular), t.muted)).truncate());
        });
    });
}

/// The subtitle for `screen` (spec §2.4). Settings shows the config path, the same in every language.
pub fn subtitle(lang: Lang, screen: Screen, tunnel_duration_ms: Option<u64>) -> String {
    let key = match screen {
        Screen::Tunnels => {
            let cleanup = match tunnel_duration_ms {
                // `0` is a node with no time limit (ADR-0110).
                Some(0) => crate::i18n::t(lang, Key::NoTimeLimit),
                Some(ms) => {
                    let hours = ((ms as f64) / 3_600_000.0).round() as u64;
                    crate::i18n::text(
                        lang,
                        Key::AutoCleanup,
                        &[("count", hours.to_string()), ("hours", hours.to_string())],
                    )
                }
                None => crate::i18n::t(lang, Key::SubtitleTunnelsUnknown),
            };
            return format!("{} · {cleanup}", crate::i18n::t(lang, Key::SubtitlePooled));
        }
        Screen::Settings => return "~/.nport/config.toml".to_owned(),
        Screen::NewTunnel => Key::SubtitleNew,
        Screen::Inspector => Key::SubtitleInspector,
        Screen::Nodes => Key::SubtitleNodes,
        Screen::History => Key::SubtitleHistory,
    };
    crate::i18n::t(lang, key)
}

fn star_pill(ui: &mut Ui, cx: &Cx<'_>) {
    let t = theme::tokens(ui.ctx());
    let star = cx.shell.t(Key::Star);
    let count = format_stars(cx.shell.stars);
    let left_font = ui_font(11.5, Weight::Medium);
    let star_galley = ui
        .painter()
        .layout_no_wrap(star.clone(), left_font.clone(), t.text);
    let count_galley =
        ui.painter()
            .layout_no_wrap(count.clone(), mono(11.5, Weight::Semibold), t.text);
    let left_w = 10.0 + 12.0 + 6.0 + 11.0 + 6.0 + star_galley.size().x + 10.0;
    let right_w = 10.0 + count_galley.size().x + 10.0;
    let h = 10.0 + star_galley.size().y;
    let (rect, response) = ui.allocate_exact_size(vec2(left_w + right_w, h), Sense::click());
    let title = cx.shell.t(Key::StarOnGithubTitle);
    // The count is drawn, so it is announced too — the Settings pill's label carries it the same way.
    response.widget_info(|| WidgetInfo::labeled(Role::Link, true, format!("{title} {count}")));
    let response = response.on_hover_text(&title);
    let hover = ease(ui, response.id, response.hovered(), 0.18);
    let corner = CornerRadius::same(radius::PILL);
    let painter = ui.painter();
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
    let cy = rect.center().y;
    let mut x = rect.left() + 10.0;
    art::mark(
        ui.ctx(),
        painter,
        Rect::from_center_size(pos2(x + 6.0, cy), Mark::GitHub.size(12.0)),
        Mark::GitHub,
        t.text,
    );
    x += 12.0 + 6.0;
    art::mark(
        ui.ctx(),
        painter,
        Rect::from_center_size(pos2(x + 5.5, cy), Mark::Star.size(11.0)),
        Mark::Star,
        accent::STAR,
    );
    x += 11.0 + 6.0;
    painter.galley(
        pos2(x, cy - star_galley.size().y / 2.0),
        star_galley,
        t.text,
    );
    let split = rect.left() + left_w;
    painter.line_segment(
        [pos2(split, rect.top()), pos2(split, rect.bottom())],
        Stroke::new(HAIRLINE, t.hair),
    );
    painter.galley(
        pos2(split + 10.0, cy - count_galley.size().y / 2.0),
        count_galley,
        t.text,
    );
    if response.clicked() {
        open(ui, REPO_URL);
    }
}

fn live_pill(ui: &mut Ui, cx: &Cx<'_>) {
    let t = theme::tokens(ui.ctx());
    let n = live_count(&cx.shell.rows);
    let text = format!("{n} {}", cx.shell.t(Key::Live));
    let galley = ui
        .painter()
        .layout_no_wrap(text.clone(), mono(11.0, Weight::Numeric), t.text);
    let (rect, response) = ui.allocate_exact_size(
        vec2(
            11.0 + 6.0 + 6.0 + galley.size().x + 11.0,
            galley.size().y + 10.0,
        ),
        Sense::hover(),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
    let corner = CornerRadius::same(radius::PILL);
    ui.painter().rect_filled(rect, corner, t.chip);
    ui.painter().rect_stroke(
        rect,
        corner,
        Stroke::new(HAIRLINE, t.hair),
        StrokeKind::Inside,
    );
    let color = if n > 0 { accent::GREEN } else { t.idle };
    dot(
        ui,
        pos2(rect.left() + 11.0 + 3.0, rect.center().y),
        6.0,
        color,
        false,
        n > 0,
    );
    ui.painter().galley(
        pos2(
            rect.left() + 11.0 + 6.0 + 6.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        t.text,
    );
}
