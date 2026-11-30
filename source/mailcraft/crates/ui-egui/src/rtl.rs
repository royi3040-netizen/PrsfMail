// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Right to left (PrsfMail): what a hand-painted part of the window (a folder row, a message row,
//! a card) drew from the left is mirrored to the right.
//!
//! [`Mirror::begin`] notes where the painter is, the part paints itself as it always has, and
//! [`Mirror::end`] mirrors what it painted around its own rectangle: shapes, lines and icons are
//! reflected, and each text keeps its letters and moves as a whole to the other side. Pictures
//! (a sender's photo, an image) move without being reflected. Where the part has a click target of
//! its own inside it, [`rect`] mirrors that rectangle the same way.

use egui::epaint::{ClippedShape, Shape};
use egui::{LayerId, Pos2, Rect, Ui};

/// Whether the window is laid out right to left (`ui.direction`, through `Style::right_to_left`).
pub(crate) fn is_rtl(ui: &Ui) -> bool {
    ui.style().right_to_left
}

/// `r` mirrored inside `around` when right to left.
pub(crate) fn rect(ui: &Ui, r: Rect, around: Rect) -> Rect {
    if is_rtl(ui) { flip_rect(r, around.center().x) } else { r }
}

/// `x` mirrored inside `around` when right to left.
pub(crate) fn x(ui: &Ui, x: f32, around: Rect) -> f32 {
    if is_rtl(ui) { 2.0 * around.center().x - x } else { x }
}

/// Lay out `add` from the right when right to left: what it stacks starts at the right edge, and
/// the rows it makes with `ui.horizontal` run right to left (egui follows a column that is aligned
/// to the right).
pub(crate) fn page<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    if is_rtl(ui) { ui.with_layout(egui::Layout::top_down(egui::Align::Max), add).inner } else { add(ui) }
}

/// A row that runs from the far end: right to left in a left-to-right window (what was
/// `Layout::right_to_left`), and left to right in a right-to-left one.
pub(crate) fn far(ui: &Ui, align: egui::Align) -> egui::Layout {
    if is_rtl(ui) { egui::Layout::left_to_right(align) } else { egui::Layout::right_to_left(align) }
}

/// A row that runs from the reading start: left to right in a left-to-right window (what was
/// `Layout::left_to_right`), and right to left in a right-to-left one.
pub(crate) fn near(ui: &Ui, align: egui::Align) -> egui::Layout {
    if is_rtl(ui) { egui::Layout::right_to_left(align) } else { egui::Layout::left_to_right(align) }
}

/// Mirrors what is painted between [`Mirror::begin`] and [`Mirror::end`].
pub(crate) struct Mirror {
    layer: LayerId,
    start: usize,
    around: Rect,
}

impl Mirror {
    /// Start painting a part that fills `around`; `None` when left to right (nothing to do).
    pub(crate) fn begin(ui: &Ui, around: Rect) -> Option<Mirror> {
        if !is_rtl(ui) {
            return None;
        }
        let layer = ui.layer_id();
        let start = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx().0);
        Some(Mirror { layer, start, around })
    }

    /// Mirror what was painted since [`Mirror::begin`].
    pub(crate) fn end(self, ui: &Ui) {
        let axis = self.around.center().x;
        ui.ctx().graphics_mut(|g| {
            let list = g.entry(self.layer);
            let end = list.next_idx().0;
            for i in self.start..end {
                list.mutate_shape(egui::layers::ShapeIdx(i), |c: &mut ClippedShape| {
                    flip_shape(&mut c.shape, axis);
                    // A clip of the part's own (inside it) moves with it; the pane's clip stays.
                    if self.around.contains_rect(c.clip_rect) {
                        c.clip_rect = flip_rect(c.clip_rect, axis);
                    }
                });
            }
        });
    }
}

/// Paint with `paint` and mirror it around `around` when right to left.
pub(crate) fn mirrored<R>(ui: &mut Ui, around: Rect, paint: impl FnOnce(&mut Ui) -> R) -> R {
    let m = Mirror::begin(ui, around);
    let r = paint(ui);
    if let Some(m) = m {
        m.end(ui);
    }
    r
}

fn fx(x: f32, axis: f32) -> f32 {
    2.0 * axis - x
}

fn fp(p: &mut Pos2, axis: f32) {
    p.x = fx(p.x, axis);
}

fn flip_rect(r: Rect, axis: f32) -> Rect {
    Rect::from_x_y_ranges(fx(r.max.x, axis)..=fx(r.min.x, axis), r.y_range())
}

fn flip_shape(shape: &mut Shape, axis: f32) {
    match shape {
        Shape::Noop | Shape::Band(_) => {}
        Shape::Vec(shapes) => shapes.iter_mut().for_each(|s| flip_shape(s, axis)),
        Shape::Circle(c) => fp(&mut c.center, axis),
        Shape::Ellipse(e) => fp(&mut e.center, axis),
        Shape::LineSegment { points, .. } => points.iter_mut().for_each(|p| fp(p, axis)),
        Shape::Path(p) => p.points.iter_mut().for_each(|p| fp(p, axis)),
        Shape::Rect(r) => {
            r.rect = flip_rect(r.rect, axis);
            let c = &mut r.corner_radius;
            (c.nw, c.ne, c.sw, c.se) = (c.ne, c.nw, c.se, c.sw);
        }
        Shape::Text(t) => {
            // The text itself reads as it did; only where it sits changes.
            let (min, max) = (t.galley.rect.min.x, t.galley.rect.max.x);
            t.pos.x = fx(t.pos.x + max, axis) - min;
        }
        Shape::Mesh(mesh) => {
            let m = std::sync::Arc::make_mut(mesh);
            if m.texture_id == egui::TextureId::default() {
                // Drawn shapes (icons, rounded fills): reflected.
                m.vertices.iter_mut().for_each(|v| fp(&mut v.pos, axis));
            } else {
                // A picture: moved, not reflected.
                let b = m.calc_bounds();
                let dx = fx(b.max.x, axis) - b.min.x;
                m.vertices.iter_mut().for_each(|v| v.pos.x += dx);
            }
        }
        Shape::QuadraticBezier(b) => b.points.iter_mut().for_each(|p| fp(p, axis)),
        Shape::CubicBezier(b) => b.points.iter_mut().for_each(|p| fp(p, axis)),
        Shape::Callback(c) => c.rect = flip_rect(c.rect, axis),
    }
}

#[cfg(test)]
#[path = "rtl_tests.rs"]
mod rtl_tests;
