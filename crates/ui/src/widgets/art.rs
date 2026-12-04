//! Pictures: the brand marks (vector, spec §8), the nav glyphs, and the three PNGs.
//!
//! Nothing here is a font glyph. A primary affordance drawn from a font shows a box wherever the
//! font lacks the glyph — U+FF0B did exactly that on Linux (defect 211).

use egui::{
    Color32, ColorImage, Context, Id, Painter, Pos2, Rect, Stroke, TextureHandle, TextureOptions,
    Vec2, pos2, vec2,
};
use vello_cpu::kurbo::{Affine, BezPath};

/// A vector mark from the old `nport/main:apps/desktop/src/components/marks.tsx`, filled in one colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mark {
    GitHub,
    Npm,
    Cloudflare,
    /// `★` in the star pills — no bundled font has it.
    Star,
    /// The attribution row's `❤️`, which needs an emoji font otherwise.
    Heart,
}

impl Mark {
    /// (viewBox width, viewBox height, path).
    fn svg(self) -> (f64, f64, &'static str) {
        match self {
            Mark::GitHub => (16.0, 16.0, GITHUB),
            Mark::Npm => (27.23, 27.23, NPM),
            Mark::Cloudflare => (256.0, 116.0, CLOUDFLARE),
            Mark::Star => (16.0, 16.0, STAR),
            Mark::Heart => (16.0, 16.0, HEART),
        }
    }

    /// The size at `height` points, keeping the viewBox's aspect.
    pub fn size(self, height: f32) -> Vec2 {
        let (w, h, _) = self.svg();
        vec2(height * (w / h) as f32, height)
    }
}

const GITHUB: &str = "M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8Z";
const NPM: &str = "M0 0v27.23h27.23V0H0zm21.78 21.78h-2.72V8.16h-5.45v13.62H5.45V5.45h16.33v16.33z";
const CLOUDFLARE: &str = "M202.36 49.31c-.86 0-1.72.02-2.57.07C198.24 21.7 175.36 0 147.4 0c-22.9 0-42.5 14.55-49.94 34.9a28.1 28.1 0 0 0-17.5-6.06c-15.2 0-27.6 12-28.3 27.03A34.3 34.3 0 0 0 0 89.05c0 3.2.44 6.3 1.26 9.24.3 1.08 1.3 1.82 2.42 1.82h195.4c.13 0 .25 0 .38-.02 16-1.36 28.54-14.9 28.54-31.24 0-11.06-5.74-20.78-14.4-26.36a31.9 31.9 0 0 0-11.24-3.18Zm38.8 12.34a29 29 0 0 0-3.32.2c-.55.06-1 .45-1.2.98l-3.13 10.82c-1.34 4.65-.85 8.94 1.4 12.1 2.07 2.94 5.5 4.66 9.66 4.86l11.6.7c.34.02.65.19.84.46.2.28.24.63.14.95a3.7 3.7 0 0 1-3.2 2.57l-12.05.7c-6.55.3-13.6 5.6-16.07 12.05l-.87 2.27c-.17.45.15.9.63.9h41.45a2.2 2.2 0 0 0 2.12-1.6 30.6 30.6 0 0 0 1.15-8.3c0-16.9-13.7-30.6-30.6-30.6h-.05Z";
const STAR: &str =
    "M8 .6l2.27 4.6 5.08.74-3.68 3.58.87 5.06L8 12.2l-4.54 2.38.87-5.06L.65 5.94l5.08-.74z";
const HEART: &str = "M8 14.5S1 10.2 1 5.6C1 3.3 2.8 1.5 5 1.5c1.3 0 2.4.6 3 1.6.6-1 1.7-1.6 3-1.6 2.2 0 4 1.8 4 4.1 0 4.6-7 8.9-7 8.9z";

/// Paints `mark` into `rect` in `color`. Rasterized once per pixel size, then a cached texture.
pub fn mark(ctx: &Context, painter: &Painter, rect: Rect, mark: Mark, color: Color32) {
    let px = (rect.height() * ctx.pixels_per_point()).round().max(1.0) as u16;
    let id = Id::unique(("nport-mark", mark, px));
    let texture = ctx
        .data(|d| d.get_temp::<Option<TextureHandle>>(id))
        .unwrap_or_else(|| {
            let handle = rasterize(mark, px).map(|image| {
                ctx.load_texture(format!("mark-{mark:?}-{px}"), image, TextureOptions::LINEAR)
            });
            ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
            handle
        });
    if let Some(texture) = texture {
        painter.image(
            texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            color,
        );
    }
}

/// White coverage of `mark` at `height` pixels; tinted at draw time. `None` for a path that does
/// not parse, which a test rules out for the three shipped.
fn rasterize(mark: Mark, height: u16) -> Option<ColorImage> {
    let (vw, vh, svg) = mark.svg();
    let path = BezPath::from_svg(svg).ok()?;
    let scale = f64::from(height) / vh;
    let width = (vw * scale).ceil() as u16;
    let mut ctx = vello_cpu::RenderContext::new(width, height);
    ctx.set_transform(Affine::scale(scale));
    ctx.set_paint(vello_cpu::color::OpaqueColor::<vello_cpu::color::Srgb>::WHITE);
    ctx.fill_path(&path);
    let mut pixmap = vello_cpu::Pixmap::new(width, height);
    ctx.flush();
    ctx.render(&mut pixmap, &mut vello_cpu::Resources::new());
    Some(to_image(&pixmap))
}

fn to_image(pixmap: &vello_cpu::Pixmap) -> ColorImage {
    let pixels = pixmap
        .data()
        .iter()
        .map(|p| Color32::from_rgba_premultiplied(p.r, p.g, p.b, p.a))
        .collect();
    ColorImage::new(
        [usize::from(pixmap.width()), usize::from(pixmap.height())],
        pixels,
    )
}

/// The bundled pictures (spec §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Picture {
    /// The white mark, for the dark theme.
    LogoDark,
    /// The black mark, for the light theme.
    LogoLight,
    Coffee,
}

impl Picture {
    fn bytes(self) -> &'static [u8] {
        match self {
            Picture::LogoDark => include_bytes!("../../assets/images/nport-logo-dark.png"),
            Picture::LogoLight => include_bytes!("../../assets/images/nport-logo-light.png"),
            Picture::Coffee => include_bytes!("../../assets/images/buy-me-a-coffee.png"),
        }
    }

    /// The logo for the current theme.
    pub fn logo(dark: bool) -> Picture {
        if dark {
            Picture::LogoDark
        } else {
            Picture::LogoLight
        }
    }
}

pub fn picture(ctx: &Context, painter: &Painter, rect: Rect, picture: Picture) {
    let id = Id::unique(("nport-picture", picture));
    let texture = ctx
        .data(|d| d.get_temp::<Option<TextureHandle>>(id))
        .unwrap_or_else(|| {
            let handle = decode(picture).map(|image| {
                ctx.load_texture(format!("{picture:?}"), image, TextureOptions::LINEAR)
            });
            ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
            handle
        });
    if let Some(texture) = texture {
        painter.image(
            texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

/// A PNG as an OS window icon (straight alpha), or `None` if it does not decode.
pub fn icon(png: &[u8]) -> Option<egui::IconData> {
    let pixmap = vello_cpu::Pixmap::from_png(std::io::Cursor::new(png)).ok()?;
    let rgba = pixmap
        .data()
        .iter()
        .flat_map(|p| Color32::from_rgba_premultiplied(p.r, p.g, p.b, p.a).to_srgba_unmultiplied())
        .collect();
    Some(egui::IconData {
        rgba,
        width: u32::from(pixmap.width()),
        height: u32::from(pixmap.height()),
    })
}

/// The logo mark in `ink`, `size` px square and edge to edge, for the macOS menu bar. Each pixel
/// is the mean coverage of the source pixels under it, so the downscale stays smooth.
pub fn menu_bar_mark(size: u16, ink: Color32) -> Option<egui::IconData> {
    let logo =
        vello_cpu::Pixmap::from_png(std::io::Cursor::new(Picture::LogoLight.bytes())).ok()?;
    let (w, h, n) = (
        usize::from(logo.width()),
        usize::from(logo.height()),
        usize::from(size).max(1),
    );
    let span =
        |i: usize, total: usize| (i * total / n, ((i + 1) * total / n).max(i * total / n + 1));
    let data = logo.data();
    let mut rgba = Vec::with_capacity(n * n * 4);
    for oy in 0..n {
        let (y0, y1) = span(oy, h);
        for ox in 0..n {
            let (x0, x1) = span(ox, w);
            let sum: usize = (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| y * w + x))
                .filter_map(|i| data.get(i))
                .map(|p| usize::from(p.a))
                .sum();
            let alpha = sum / ((x1 - x0) * (y1 - y0));
            rgba.extend([
                ink.r(),
                ink.g(),
                ink.b(),
                u8::try_from(alpha).unwrap_or(u8::MAX),
            ]);
        }
    }
    Some(egui::IconData {
        rgba,
        width: u32::from(size),
        height: u32::from(size),
    })
}

/// Cuts a status dot into `icon`'s bottom-right corner: a disc 40% of its width in `color`, with
/// a clear ring around it so it reads apart from the picture beneath.
pub fn with_dot(icon: &mut egui::IconData, color: Color32) {
    let width = icon.width as f32;
    let (radius, ring) = (width * 0.2, (width * 0.07).max(1.5));
    let center = pos2(width - radius, icon.height as f32 - radius);
    for (i, px) in icon.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = (
            (i as u32 % icon.width) as f32,
            (i as u32 / icon.width) as f32,
        );
        let distance = pos2(x + 0.5, y + 0.5).distance(center);
        // The ring keeps a pixel of falloff on its outer edge; the disc is drawn inside it.
        let clear = (radius + ring + 0.5 - distance).clamp(0.0, 1.0);
        let disc = (radius + 0.5 - distance).clamp(0.0, 1.0);
        let below = f32::from(px[3]) * (1.0 - clear);
        if disc > 0.0 {
            px.copy_from_slice(&[color.r(), color.g(), color.b(), (disc * 255.0) as u8]);
        } else {
            px[3] = below as u8;
        }
    }
}

fn decode(picture: Picture) -> Option<ColorImage> {
    let pixmap = vello_cpu::Pixmap::from_png(std::io::Cursor::new(picture.bytes())).ok()?;
    Some(to_image(&pixmap))
}

/// The New Tunnel plus: 15×15 viewBox, stroke 1.6, `M7.5 3.75v7.5M3.75 7.5h7.5` (spec §2.3).
pub fn plus(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width() / 15.0;
    let at = |x: f32, y: f32| rect.min + vec2(x * s, y * s);
    let stroke = Stroke::new(1.6 * s, color);
    painter.line_segment([at(7.5, 3.75), at(7.5, 11.25)], stroke);
    painter.line_segment([at(3.75, 7.5), at(11.25, 7.5)], stroke);
}

/// The five nav glyphs, drawn rather than typeset (`◉ ◫ ⬡ ◷ ⚙`, spec §2.3 and §9 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    Tunnels,
    Inspector,
    Nodes,
    History,
    Settings,
}

/// Paints `glyph` centred in a `size`-point square at `center`.
pub fn glyph(painter: &Painter, center: Pos2, size: f32, glyph: Glyph, color: Color32) {
    let r = size * 0.42;
    let stroke = Stroke::new(size / 12.0 * 1.1, color);
    match glyph {
        Glyph::Tunnels => {
            painter.circle_stroke(center, r, stroke);
            painter.circle_filled(center, r * 0.45, color);
        }
        Glyph::Inspector => {
            let rect = Rect::from_center_size(center, Vec2::splat(r * 2.0));
            painter.rect_stroke(rect, 1.0, stroke, egui::StrokeKind::Middle);
            painter.line_segment(
                [pos2(center.x, rect.top()), pos2(center.x, rect.bottom())],
                stroke,
            );
        }
        Glyph::Nodes => {
            let points = (0..6)
                .map(|i| {
                    let a = std::f32::consts::FRAC_PI_3 * i as f32 + std::f32::consts::FRAC_PI_6;
                    center + vec2(a.cos(), a.sin()) * r
                })
                .collect();
            painter.add(egui::Shape::closed_line(points, stroke));
        }
        Glyph::History => {
            painter.circle_stroke(center, r, stroke);
            painter.line_segment([center, center + vec2(0.0, -r * 0.6)], stroke);
            painter.line_segment([center, center + vec2(-r * 0.45, 0.0)], stroke);
        }
        Glyph::Settings => {
            painter.circle_stroke(center, r * 0.62, stroke);
            painter.circle_filled(center, r * 0.22, color);
            for i in 0..8 {
                let a = std::f32::consts::FRAC_PI_4 * i as f32;
                let dir = vec2(a.cos(), a.sin());
                painter.line_segment(
                    [center + dir * r * 0.62, center + dir * r],
                    Stroke::new(stroke.width * 1.6, color),
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
