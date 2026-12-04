//! Fonts (spec §1.4, §1.9).
//!
//! The old app shipped no UI webfont: macOS rendered SF Pro, which *is* the design. So on macOS the
//! app reads the system's SF Pro and SF Mono variable fonts; everywhere else, and in tests, it uses
//! the bundled Geist and Geist Mono — the next entry in the old CSS stacks. Both are variable fonts,
//! so the design's optical weights (510, 590) are set exactly through the `wght` axis rather than
//! rounded to a static face. Cookie is its own family and only ever labels Buy Me a Coffee.

use std::borrow::Cow;
use std::sync::Arc;

use egui::epaint::text::{FontTweak, VariationCoords};
use egui::{FontData, FontDefinitions, FontFamily, FontId};

const GEIST: &[u8] = include_bytes!("../../assets/fonts/Geist-Variable.ttf");
const GEIST_MONO: &[u8] = include_bytes!("../../assets/fonts/GeistMono-Variable.ttf");
const COOKIE: &[u8] = include_bytes!("../../assets/fonts/Cookie-Regular.ttf");

/// The weights the design uses. Not a free scale: each one is a decision in the old tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    Regular,
    /// Links.
    Link,
    /// Mono counts.
    Numeric,
    /// SF Pro's optical "Medium".
    Medium,
    /// SF Pro's optical "Semibold".
    Semibold,
    Title,
    /// The coffee call to action, nothing else.
    Bold,
}

impl Weight {
    pub const ALL: [Weight; 7] = [
        Weight::Regular,
        Weight::Link,
        Weight::Numeric,
        Weight::Medium,
        Weight::Semibold,
        Weight::Title,
        Weight::Bold,
    ];

    pub const fn value(self) -> f32 {
        match self {
            Weight::Regular => 400.0,
            Weight::Link => 450.0,
            Weight::Numeric => 500.0,
            Weight::Medium => 510.0,
            Weight::Semibold => 590.0,
            Weight::Title => 600.0,
            Weight::Bold => 700.0,
        }
    }

    fn ui_family(self) -> FontFamily {
        match self {
            Weight::Regular => FontFamily::Proportional,
            other => FontFamily::Name(format!("ui-{}", other.value()).into()),
        }
    }

    fn mono_family(self) -> FontFamily {
        match self {
            Weight::Regular => FontFamily::Monospace,
            other => FontFamily::Name(format!("mono-{}", other.value()).into()),
        }
    }
}

/// The UI face at `size` and `weight`.
pub fn ui(size: f32, weight: Weight) -> FontId {
    FontId::new(size, weight.ui_family())
}

/// The mono face — every technical value (URLs, ports, counts, timers, headers).
pub fn mono(size: f32, weight: Weight) -> FontId {
    FontId::new(size, weight.mono_family())
}

/// Cookie, for Buy Me a Coffee labels only.
pub fn coffee(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("coffee".into()))
}

/// Where the UI and mono faces come from.
#[derive(Clone)]
pub struct FontSource {
    pub ui: Cow<'static, [u8]>,
    pub mono: Cow<'static, [u8]>,
}

impl std::fmt::Debug for FontSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FontSource")
            .field("ui", &self.ui.len())
            .field("mono", &self.mono.len())
            .finish()
    }
}

impl FontSource {
    /// Geist and Geist Mono. Deterministic, so tests use this.
    pub fn bundled() -> Self {
        Self {
            ui: Cow::Borrowed(GEIST),
            mono: Cow::Borrowed(GEIST_MONO),
        }
    }

    /// The platform's own faces where the design names them, else the bundled ones.
    pub fn system_or_bundled() -> Self {
        let bundled = Self::bundled();
        if cfg!(target_os = "macos") {
            let read = |path: &str| std::fs::read(path).ok().map(Cow::Owned);
            Self {
                ui: read("/System/Library/Fonts/SFNS.ttf").unwrap_or(bundled.ui),
                mono: read("/System/Library/Fonts/SFNSMono.ttf").unwrap_or(bundled.mono),
            }
        } else {
            bundled
        }
    }
}

#[expect(
    clippy::ptr_arg,
    reason = "the match keeps a static font borrowed instead of copying it"
)]
fn data(bytes: &Cow<'static, [u8]>, weight: Weight) -> FontData {
    let data = match bytes {
        Cow::Borrowed(b) => FontData::from_static(b),
        Cow::Owned(v) => FontData::from_owned(v.clone()),
    };
    data.tweak(FontTweak {
        coords: VariationCoords::new([(b"wght", weight.value())]),
        ..FontTweak::default()
    })
}

/// The font definitions for `source`: one family per weight for each of UI and mono, plus Cookie.
/// Each family falls back to the bundled face, so a glyph SF Pro lacks still renders.
pub fn definitions(source: &FontSource) -> FontDefinitions {
    let mut defs = FontDefinitions::empty();
    let fallback = FontSource::bundled();
    for weight in Weight::ALL {
        for (prefix, bytes, fallback_bytes, family) in [
            ("ui", &source.ui, &fallback.ui, weight.ui_family()),
            ("mono", &source.mono, &fallback.mono, weight.mono_family()),
        ] {
            let name = format!("{prefix}-{}", weight.value());
            let fallback_name = format!("{name}-fallback");
            defs.font_data
                .insert(name.clone(), Arc::new(data(bytes, weight)));
            defs.font_data.insert(
                fallback_name.clone(),
                Arc::new(data(fallback_bytes, weight)),
            );
            defs.families.insert(family, vec![name, fallback_name]);
        }
    }
    defs.font_data
        .insert("coffee".into(), Arc::new(FontData::from_static(COOKIE)));
    // Cookie is Latin only; vi's "Mời tôi ly cà phê" falls back to the bundled UI face, as the
    // browser's `cursive` fallback did, instead of tofu.
    defs.families.insert(
        FontFamily::Name("coffee".into()),
        vec![
            "coffee".into(),
            format!("ui-{}-fallback", Weight::Regular.value()),
        ],
    );
    defs
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod fonts_tests;
