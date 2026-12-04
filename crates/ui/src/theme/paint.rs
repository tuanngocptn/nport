//! Paint recipes shared by every surface (spec §1.6).
//!
//! CSS did these with `box-shadow` and gradients; egui has neither as a property, so each is one
//! function here and no widget reimplements it.

use egui::epaint::{CornerRadius, RectShape, Shadow};
use egui::{
    Color32, ColorImage, Context, Id, Painter, Pos2, Rect, Stroke, StrokeKind, TextureHandle,
    TextureOptions,
};

use super::HAIRLINE;

/// A raised glass surface: `fill`, an optional 0.5pt `border`, and the specular top edge — a 0.5pt
/// line in `spec` along the inside top edge, which is the identity detail of the whole design.
pub fn glass(
    painter: &Painter,
    rect: Rect,
    radius: u8,
    fill: Color32,
    border: Option<Color32>,
    spec: Option<Color32>,
) {
    let cr = CornerRadius::same(radius);
    painter.rect_filled(rect, cr, fill);
    if let Some(spec) = spec {
        let inset = f32::from(radius.min(40)).min(rect.width() / 2.0);
        let y = rect.top() + HAIRLINE / 2.0;
        painter.line_segment(
            [
                Pos2::new(rect.left() + inset, y),
                Pos2::new(rect.right() - inset, y),
            ],
            Stroke::new(HAIRLINE, spec),
        );
    }
    if let Some(border) = border {
        painter.rect_stroke(rect, cr, Stroke::new(HAIRLINE, border), StrokeKind::Inside);
    }
}

/// A soft drop shadow under `rect`, as CSS `0 {y}px {blur}px {spread}px color` draws it.
/// shortcut: epaint spread is unsigned, so a negative CSS spread draws as 0; inset the rect if one is ever needed.
pub fn drop_shadow(
    painter: &Painter,
    rect: Rect,
    radius: u8,
    y: f32,
    blur: f32,
    spread: f32,
    color: Color32,
) {
    let shadow = Shadow {
        offset: [0, y.round() as i8],
        blur: blur.round().clamp(0.0, 255.0) as u8,
        spread: spread.round().clamp(0.0, 255.0) as u8,
        color,
    };
    painter.add(shadow.as_shape(rect, CornerRadius::same(radius)));
}

/// A rounded rect filled with a two-stop gradient, `from` at the top (or left) to `to`.
pub fn gradient(
    ctx: &Context,
    painter: &Painter,
    rect: Rect,
    radius: u8,
    from: Color32,
    to: Color32,
    vertical: bool,
) {
    let texture = gradient_texture(ctx, from, to, vertical);
    // A 2-texel texture sampled from texel centre to texel centre is exactly a linear ramp.
    let uv = if vertical {
        Rect::from_min_max(Pos2::new(0.5, 0.25), Pos2::new(0.5, 0.75))
    } else {
        Rect::from_min_max(Pos2::new(0.25, 0.5), Pos2::new(0.75, 0.5))
    };
    let shape = RectShape::filled(rect, CornerRadius::same(radius), Color32::WHITE)
        .with_texture(texture.id(), uv);
    painter.add(shape);
}

fn gradient_texture(ctx: &Context, from: Color32, to: Color32, vertical: bool) -> TextureHandle {
    let id = Id::unique(("nport-gradient", from, to, vertical));
    if let Some(handle) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return handle;
    }
    let image = if vertical {
        ColorImage::new([1, 2], vec![from, to])
    } else {
        ColorImage::new([2, 1], vec![from, to])
    };
    let handle = ctx.load_texture(
        format!("gradient-{from:?}-{to:?}-{vertical}"),
        image,
        TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    handle
}

/// A 0.5pt hairline along the bottom edge of `rect`.
pub fn hairline_bottom(painter: &Painter, rect: Rect, color: Color32) {
    let y = rect.bottom() - HAIRLINE / 2.0;
    painter.line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        Stroke::new(HAIRLINE, color),
    );
}

/// A 0.5pt hairline along the top edge of `rect`.
pub fn hairline_top(painter: &Painter, rect: Rect, color: Color32) {
    let y = rect.top() + HAIRLINE / 2.0;
    painter.line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        Stroke::new(HAIRLINE, color),
    );
}

/// A 0.5pt hairline along the right edge of `rect`.
pub fn hairline_right(painter: &Painter, rect: Rect, color: Color32) {
    let x = rect.right() - HAIRLINE / 2.0;
    painter.line_segment(
        [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
        Stroke::new(HAIRLINE, color),
    );
}
