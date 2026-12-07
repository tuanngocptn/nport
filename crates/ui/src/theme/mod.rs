//! The design system (spec §1): tokens, fonts, and the paint recipes every surface shares.
//!
//! Widgets read [`Tokens`] through [`tokens`] and never hard-code a colour, a radius or a size — the
//! photocraft rule, and the one that let the old app's token sheet be the single source of truth.

pub mod fonts;
mod paint;

pub use paint::{drop_shadow, glass, gradient, hairline_bottom, hairline_right, hairline_top};

use egui::{Color32, Context, Id, Theme};

/// `rgba()` as CSS writes it: 0–255 channels, 0–1 alpha.
const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, (a * 255.0 + 0.5) as u8)
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// Theme-independent accents (spec §1.1).
pub mod accent {
    use super::{Color32, hex};

    pub const GREEN: Color32 = hex(0x30D158);
    pub const GREEN_HI: Color32 = hex(0x3ADB63);
    pub const GREEN_LO: Color32 = hex(0x28B84C);
    /// Ink on any filled green button and the switch knob. Never flips with the theme.
    pub const ON_ACCENT: Color32 = Color32::WHITE;
    pub const BLUE: Color32 = hex(0x0A84FF);
    pub const ORANGE: Color32 = hex(0xFF9F0A);
    pub const RED: Color32 = hex(0xFF453A);
    pub const PURPLE: Color32 = hex(0xBF5AF2);
    /// Buy Me a Coffee fill, and the tunnel card's `degraded` dot (spec §9 item 11).
    pub const YELLOW: Color32 = hex(0xFFDD00);
    pub const STAR: Color32 = hex(0xFFD60A);
    pub const CLOUDFLARE: Color32 = hex(0xF6821F);
    pub const COFFEE_INK: Color32 = hex(0x0B0C0A);
}

/// Radii in points (spec §1.3). Concentric: a child inside a 14 card gets 9 or 11, never 14.
pub mod radius {
    pub const WINDOW: u8 = 26;
    pub const XL: u8 = 18;
    pub const CTA: u8 = 24;
    pub const SHEET: u8 = 20;
    pub const PANEL: u8 = 16;
    pub const LG: u8 = 14;
    pub const MD: u8 = 11;
    pub const FIELD: u8 = 10;
    pub const SM: u8 = 9;
    pub const XS: u8 = 7;
    pub const PILL: u8 = u8::MAX;
}

/// Every border is a 0.5pt hairline, never 1px (spec §1.6).
pub const HAIRLINE: f32 = 0.5;

/// Theme-dependent surfaces and text (spec §1.2). All alpha colours composited over `page`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub dark: bool,
    pub page: Color32,
    pub window: Color32,
    pub sidebar: Color32,
    pub content: Color32,
    pub detail: Color32,
    pub toolbar: Color32,
    pub card: Color32,
    pub field: Color32,
    pub chip: Color32,
    pub seg: Color32,
    pub seg_on: Color32,
    pub hair: Color32,
    pub rim: Color32,
    pub spec: Color32,
    pub dash: Color32,
    pub sheet: Color32,
    /// A menu or list floating over the window: opaque, and lifted off the page in dark.
    pub popover: Color32,
    pub popover_edge: Color32,
    pub idle: Color32,
    pub text: Color32,
    pub muted: Color32,
    /// An empty field's hint. The only grey text in light; everything else reads near black.
    pub placeholder: Color32,
    pub track: Color32,
    pub rail: Color32,
    pub selected: Color32,
    /// The selected recipe's inset ring.
    pub selected_ring: Color32,
    /// The selected recipe's top edge.
    pub selected_spec: Color32,
    pub radio_bd: Color32,
    pub hover_fill: Color32,
    pub hover_strong: Color32,
    pub hover_row: Color32,
    pub hover_spec: Color32,
    /// `None` in light: the light theme has no row specular edge.
    pub hover_row_spec: Option<Color32>,
    pub hover_text: Color32,
    pub hover_dash: Color32,
    pub hover_dash_fill: Color32,
    pub hover_danger: Color32,
    pub hover_danger_text: Color32,
    /// The field's soft inner top shadow.
    pub field_inset: Color32,
}

impl Tokens {
    pub const DARK: Tokens = Tokens {
        dark: true,
        page: hex(0x07070A),
        window: rgba(30, 30, 34, 0.62),
        sidebar: rgba(255, 255, 255, 0.045),
        content: rgba(20, 20, 24, 0.40),
        detail: rgba(255, 255, 255, 0.035),
        toolbar: rgba(255, 255, 255, 0.05),
        card: rgba(255, 255, 255, 0.07),
        field: rgba(0, 0, 0, 0.26),
        chip: rgba(120, 120, 128, 0.22),
        seg: rgba(0, 0, 0, 0.24),
        seg_on: rgba(255, 255, 255, 0.22),
        hair: rgba(255, 255, 255, 0.11),
        rim: rgba(255, 255, 255, 0.18),
        spec: rgba(255, 255, 255, 0.22),
        dash: rgba(255, 255, 255, 0.18),
        sheet: rgba(24, 24, 28, 0.88),
        popover: hex(0x2C2C31),
        popover_edge: rgba(255, 255, 255, 0.16),
        idle: rgba(255, 255, 255, 0.12),
        text: rgba(255, 255, 255, 0.94),
        muted: rgba(235, 235, 245, 0.54),
        placeholder: rgba(235, 235, 245, 0.54),
        track: rgba(120, 120, 128, 0.34),
        rail: rgba(120, 120, 128, 0.20),
        selected: rgba(48, 209, 88, 0.26),
        selected_ring: rgba(48, 209, 88, 0.40),
        selected_spec: rgba(255, 255, 255, 0.32),
        radio_bd: rgba(255, 255, 255, 0.26),
        hover_fill: rgba(255, 255, 255, 0.18),
        hover_strong: rgba(255, 255, 255, 0.20),
        hover_row: rgba(255, 255, 255, 0.08),
        hover_spec: rgba(255, 255, 255, 0.32),
        hover_row_spec: Some(rgba(255, 255, 255, 0.20)),
        hover_text: rgba(255, 255, 255, 0.98),
        hover_dash: rgba(255, 255, 255, 0.36),
        hover_dash_fill: rgba(255, 255, 255, 0.08),
        hover_danger: rgba(255, 69, 58, 0.24),
        hover_danger_text: hex(0xFF9A90),
        field_inset: rgba(0, 0, 0, 0.10),
    };

    pub const LIGHT: Tokens = Tokens {
        dark: false,
        page: hex(0xE9E9EE),
        window: rgba(250, 250, 252, 0.70),
        sidebar: rgba(255, 255, 255, 0.34),
        content: rgba(255, 255, 255, 0.55),
        detail: rgba(255, 255, 255, 0.42),
        toolbar: rgba(255, 255, 255, 0.50),
        card: rgba(255, 255, 255, 0.92),
        field: rgba(255, 255, 255, 0.90),
        chip: rgba(120, 120, 128, 0.20),
        seg: rgba(120, 120, 128, 0.20),
        seg_on: Color32::WHITE,
        hair: rgba(0, 0, 0, 0.16),
        rim: rgba(255, 255, 255, 0.65),
        spec: rgba(255, 255, 255, 0.85),
        dash: rgba(0, 0, 0, 0.28),
        sheet: rgba(248, 248, 250, 0.92),
        popover: Color32::WHITE,
        popover_edge: rgba(0, 0, 0, 0.18),
        idle: rgba(0, 0, 0, 0.22),
        text: rgba(0, 0, 0, 0.92),
        muted: rgba(0, 0, 0, 0.80),
        placeholder: rgba(60, 60, 67, 0.58),
        track: rgba(120, 120, 128, 0.32),
        rail: rgba(120, 120, 128, 0.28),
        selected: rgba(48, 209, 88, 0.26),
        selected_ring: rgba(48, 209, 88, 0.60),
        selected_spec: rgba(255, 255, 255, 0.80),
        radio_bd: rgba(0, 0, 0, 0.36),
        hover_fill: rgba(120, 120, 128, 0.26),
        hover_strong: rgba(120, 120, 128, 0.32),
        hover_row: rgba(0, 0, 0, 0.07),
        hover_spec: rgba(255, 255, 255, 0.60),
        hover_row_spec: None,
        hover_text: rgba(0, 0, 0, 0.96),
        hover_dash: rgba(0, 0, 0, 0.44),
        hover_dash_fill: rgba(0, 0, 0, 0.04),
        hover_danger: rgba(255, 69, 58, 0.16),
        hover_danger_text: hex(0xC8281C),
        field_inset: rgba(0, 0, 0, 0.06),
    };

    /// An accent used as text. The accents are tuned for dark glass; on light surfaces the green
    /// reads at under 2:1, so light darkens them to about 4.5:1. Dots, fills and strokes keep the
    /// accent as is.
    pub fn ink(&self, accent: Color32) -> Color32 {
        if self.dark {
            return accent;
        }
        let k = |c: u8| (f32::from(c) * 0.62) as u8;
        Color32::from_rgba_unmultiplied(k(accent.r()), k(accent.g()), k(accent.b()), accent.a())
    }

    pub const fn for_theme(theme: Theme) -> Tokens {
        match theme {
            Theme::Dark => Tokens::DARK,
            Theme::Light => Tokens::LIGHT,
        }
    }
}

/// The tokens for the current frame's theme. The theme follows the OS only, falling back to dark
/// (spec §2.2, ADR-0061) — eframe's `ThemePreference::System` does exactly that.
pub fn tokens(ctx: &Context) -> Tokens {
    Tokens::for_theme(ctx.theme())
}

/// Installs fonts and the base style. Call once at startup, and again after a font change.
pub fn install(ctx: &Context, source: &fonts::FontSource) {
    ctx.set_fonts(fonts::definitions(source));
    ctx.set_theme(egui::ThemePreference::System);
    for theme in [Theme::Dark, Theme::Light] {
        let t = Tokens::for_theme(theme);
        ctx.style_mut_of(theme, |style| {
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
            style.spacing.button_padding = egui::vec2(10.0, 4.0);
            style.visuals.panel_fill = t.page;
            style.visuals.window_fill = t.sheet;
            style.visuals.extreme_bg_color = t.field;
            style.visuals.override_text_color = Some(t.text);
            style.visuals.selection.bg_fill = t.selected;
            style.visuals.selection.stroke = egui::Stroke::new(1.0, accent::GREEN);
            style.visuals.hyperlink_color = accent::GREEN;
            // Keyboard focus only: a 3.5pt ring at 28% green (spec §1.6).
            style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(HAIRLINE, t.hair);
            style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(HAIRLINE, t.hair);
            style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(HAIRLINE, t.hair);
            style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, t.text);
            style.interaction.selectable_labels = false;
        });
    }
    ctx.data_mut(|d| d.insert_temp(Id::unique("nport-fonts-installed"), true));
}

/// Whether the OS asked for reduced motion. egui does not expose it, so `NPORT_REDUCED_MOTION=1`
/// stands in until it does; tests set it through [`set_reduced_motion`].
pub fn reduced_motion(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::unique("nport-reduced-motion")))
        .unwrap_or(false)
}

pub fn set_reduced_motion(ctx: &Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::unique("nport-reduced-motion"), on));
}

/// The focus ring colour (spec §1.6).
pub const FOCUS_RING: Color32 = rgba(48, 209, 88, 0.28);

#[cfg(test)]
mod tests {
    use super::{Color32, Tokens, accent};

    /// WCAG relative luminance of an opaque colour.
    fn luminance(c: Color32) -> f32 {
        let ch = |v: u8| {
            let s = f32::from(v) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// Light mode was hard to read: green text on white sat under 2:1.
    #[test]
    fn accent_text_reads_on_a_white_card_in_light() {
        for c in [
            accent::GREEN,
            accent::BLUE,
            accent::ORANGE,
            accent::RED,
            accent::PURPLE,
        ] {
            let ink = Tokens::LIGHT.ink(c);
            assert!(contrast(ink, Color32::WHITE) >= 4.0, "{c:?} → {ink:?}");
            assert_eq!(Tokens::DARK.ink(c), c);
        }
    }
}
