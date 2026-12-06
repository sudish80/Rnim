//! Labeled shapes (`manim.mobject.geometry.labeled`, `LabeledDot`).
//!
//! Manim builds labels from strings with `MathTex`/`Text`; those engines arrive in Phases 5
//! and 6, so these constructors take any label [`Mobject`]. String-taking convenience
//! constructors will be added then.

use super::arc::Dot;
use super::line::{Arrow, Line};
use super::named;
use super::shape_matchers::{BackgroundRectangle, SurroundingRectangle};
use crate::builder::Mobject;
use rnim_core::color::{manim_colors::*, ManimColor};
use rnim_core::constants::SMALL_BUFF;
use rnim_core::Vec3;

/// `Label`: a label with a background box and a thin frame.
pub struct Label;

impl Label {
    /// Label with Manim's defaults (box in `background` color, fill opacity 1, buff 0.05,
    /// white frame with stroke width 0.5).
    pub fn new(label: &Mobject, background: ManimColor) -> Mobject {
        let mut bg = BackgroundRectangle::with(&[label], background, 1.0, (0.05, 0.05));
        bg.tree
            .set_stroke(bg.root, None, Some(0.5), None, false, false);
        let frame = {
            let mut f = SurroundingRectangle::with(&[label], WHITE, (0.05, 0.05), 0.0);
            f.tree
                .set_stroke(f.root, None, Some(0.5), None, false, false);
            f
        };
        let g = Mobject::vgroup(vec![bg, label.clone(), frame]);
        named(g, "Label")
    }
}

/// `LabeledDot`: a dot sized to contain its label.
pub struct LabeledDot;

impl LabeledDot {
    /// Dot with `label` centered in it; radius = `buff + |(w, h)| / 2` unless given.
    pub fn new(label: Mobject, radius: Option<f64>, buff: f64) -> Mobject {
        let r = radius.unwrap_or_else(|| {
            buff + Vec3::new(label.get_width(), label.get_height(), 0.0).length() / 2.0
        });
        let dot = Dot::with(Vec3::ZERO, r, WHITE);
        let c = dot.get_center();
        named(dot.add(label.move_to(c)), "LabeledDot")
    }

    /// [`LabeledDot::new`] with `buff = SMALL_BUFF`.
    pub fn with_label(label: Mobject) -> Mobject {
        Self::new(label, None, SMALL_BUFF)
    }
}

/// Pole of inaccessibility (Mapbox `polylabel`): the point in `ring` farthest
/// from its boundary. `priority` is the final cell size in scene units.
fn polylabel(ring: &[(f64, f64)], precision: f64) -> (f64, f64) {
    use std::cmp::Ordering;
    use std::collections::BinaryHeap;

    #[derive(Clone, Copy)]
    struct Cell {
        x: f64,
        y: f64,
        h: f64,
        d: f64,
    }
    impl PartialEq for Cell {
        fn eq(&self, other: &Self) -> bool {
            self.d == other.d
        }
    }
    impl Eq for Cell {}
    impl PartialOrd for Cell {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Cell {
        fn cmp(&self, other: &Self) -> Ordering {
            self.d.partial_cmp(&other.d).unwrap_or(Ordering::Equal)
        }
    }

    fn seg_dist_sq(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
        let dx = bx - ax;
        let dy = by - ay;
        let len_sq = dx * dx + dy * dy;
        let t = if len_sq > 0.0 {
            (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let cx = ax + t * dx;
        let cy = ay + t * dy;
        (px - cx) * (px - cx) + (py - cy) * (py - cy)
    }

    fn point_in_ring(px: f64, py: f64, ring: &[(f64, f64)]) -> bool {
        let mut inside = false;
        let n = ring.len();
        let mut j = n - 1;
        for i in 0..n {
            let (xi, yi) = ring[i];
            let (xj, yj) = ring[j];
            if (yi > py) != (yj > py)
                && px < (xj - xi) * (py - yi) / (yj - yi + 1e-12) + xi
            {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    fn signed_dist(px: f64, py: f64, ring: &[(f64, f64)]) -> f64 {
        let mut min_sq = f64::INFINITY;
        let n = ring.len();
        for i in 0..n {
            let (ax, ay) = ring[i];
            let (bx, by) = ring[(i + 1) % n];
            min_sq = min_sq.min(seg_dist_sq(px, py, ax, ay, bx, by));
        }
        let d = min_sq.sqrt();
        if point_in_ring(px, py, ring) {
            d
        } else {
            -d
        }
    }

    if ring.is_empty() {
        return (0.0, 0.0);
    }
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &(x, y) in ring {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let width = max_x - min_x;
    let height = max_y - min_y;
    let cell_size = width.min(height);
    let h = cell_size / 2.0;
    if h <= 0.0 {
        return ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0);
    }
    let mut heap = BinaryHeap::new();
    let mut best_d = 0.0f64;
    let mut best = ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0);
    heap.push(Cell {
        x: min_x + width / 2.0,
        y: min_y + height / 2.0,
        h,
        d: 0.0,
    });
    while let Some(cell) = heap.pop() {
        if cell.d > best_d {
            best_d = cell.d;
            best = (cell.x, cell.y);
        }
        if cell.h <= precision {
            continue;
        }
        let h = cell.h / 2.0;
        // Any point in a child is at most `h * √2` from the child's center
        // (distance to the polygon is 1-Lipschitz), so children whose upper
        // bound is below the current best can be pruned.
        let slack = h * std::f64::consts::SQRT_2;
        for (dx, dy) in [(-h, -h), (h, -h), (-h, h), (h, h)] {
            let x = cell.x + dx;
            let y = cell.y + dy;
            let d = signed_dist(x, y, ring);
            if d + slack >= best_d && d >= -cell.h {
                heap.push(Cell { x, y, h, d });
            }
        }
    }
    best
}

fn place(mut m: Mobject, label: &Mobject, position: f64, background: ManimColor) -> Mobject {
    let (s, e) = (
        m.get_start().unwrap_or(Vec3::ZERO),
        m.get_end().unwrap_or(Vec3::ZERO),
    );
    let coords = s + (e - s) * position;
    let lab = Label::new(label, background).move_to(coords);
    m = m.add(lab);
    m
}

/// `LabeledLine`.
pub struct LabeledLine;

impl LabeledLine {
    /// Line with `label` at `label_position` (0 = start, 1 = end, default 0.5).
    pub fn new(
        start: Vec3,
        end: Vec3,
        label: &Mobject,
        label_position: f64,
        background: ManimColor,
    ) -> Mobject {
        named(
            place(Line::new(start, end), label, label_position, background),
            "LabeledLine",
        )
    }
}

/// `LabeledPolygram`: a polygram with its label at the pole of inaccessibility.
pub struct LabeledPolygram;

impl LabeledPolygram {
    /// `LabeledPolygram(polygram, Label(label, background))` — the label is
    /// placed at the point of the polygram farthest from its boundary
    /// (`polylabel`), like Manim.
    pub fn new(polygram: &Mobject, label: &Mobject, background: ManimColor) -> Mobject {
        let pts = polygram.tree.points_defining_boundary(polygram.root);
        let ring: Vec<(f64, f64)> = pts.iter().map(|p| (p.x, p.y)).collect();
        let (px, py) = polylabel(&ring, 0.01);
        let lab = Label::new(label, background).move_to(Vec3::new(px, py, 0.0));
        named(polygram.clone().add(lab), "LabeledPolygram")
    }
}

/// `LabeledArrow`.
pub struct LabeledArrow;

impl LabeledArrow {
    /// Arrow with `label` at `label_position`.
    pub fn new(
        start: Vec3,
        end: Vec3,
        label: &Mobject,
        label_position: f64,
        background: ManimColor,
    ) -> Mobject {
        named(
            place(Arrow::new(start, end), label, label_position, background),
            "LabeledArrow",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::polygram::Polygon;

    #[test]
    fn polylabel_square_center() {
        let ring = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
        let (x, y) = polylabel(&ring, 1e-6);
        assert!((x.abs() < 1e-6) && (y.abs() < 1e-6), "{x},{y}");
    }

    #[test]
    fn polylabel_l_shape_deep() {
        // An L-shape (wide base + tall left column): the deepest point is the
        // corner pocket equidistant to the bottom, left and inner edges,
        // (2 - √2, 2 - √2) ≈ (0.586, 0.586).
        let ring = [
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 1.0),
            (1.0, 1.0),
            (1.0, 4.0),
            (0.0, 4.0),
        ];
        let (x, y) = polylabel(&ring, 1e-3);
        let expect = 2.0 - std::f64::consts::SQRT_2;
        assert!((x - expect).abs() < 0.02, "x = {expect}: x={x}");
        assert!((y - expect).abs() < 0.02, "y = {expect}: y={y}");
    }

    #[test]
    fn labeled_polygram_places_label_inside() {
        let poly = Polygon::new(&[
            Vec3::new(-3.0, -2.0, 0.0),
            Vec3::new(3.0, -2.0, 0.0),
            Vec3::new(0.0, 3.0, 0.0),
        ]);
        let dot = Dot::new().set_fill(YELLOW, 1.0);
        let lp = LabeledPolygram::new(&poly, &dot, BLUE);
        let pts = lp.tree.points_defining_boundary(lp.root);
        // The label's center lands inside the triangle (x ≈ 0, y > -2).
        let center = lp.get_center();
        assert!(center.y > -1.9 && center.y < 3.0, "inside: {center:?}");
        assert!(!pts.is_empty());
    }
}
