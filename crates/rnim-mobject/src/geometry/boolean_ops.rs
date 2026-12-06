//! Boolean operations on closed shapes (`manim.mobject.geometry.boolean_ops`), implemented
//! with `flo_curves` path arithmetic on cubic Beziers.

use super::vmobject;
use crate::builder::Mobject;
use flo_curves::bezier::path::{path_add, path_intersect, path_sub, SimpleBezierPath};
use flo_curves::{Coord2, Coordinate2D};
use rnim_core::bezier::interpolate;
use rnim_core::color::manim_colors::WHITE;
use rnim_core::error::{Result, RnimError};
use rnim_core::Vec3;

/// Accuracy for `flo_curves`, scaled to the size of the shapes (tiny values make it keep
/// spurious near-coincident loops).
fn accuracy(shapes: &[&Mobject]) -> f64 {
    let extent = shapes
        .iter()
        .map(|m| m.get_width().max(m.get_height()))
        .fold(0.0, f64::max);
    (0.002 * extent).max(1e-4)
}

fn to_paths(m: &Mobject) -> Vec<SimpleBezierPath> {
    let mut out = Vec::new();
    for sp in m.tree.subpaths(m.root) {
        let c = |p: Vec3| Coord2(p.x, p.y);
        let segs: Vec<_> = sp
            .chunks_exact(4)
            .map(|q| (c(q[1]), c(q[2]), c(q[3])))
            .collect();
        if !segs.is_empty() {
            out.push((c(sp[0]), segs));
        }
    }
    out
}

fn flatten(sp: &[Vec3]) -> Vec<(f64, f64)> {
    let mut poly = Vec::new();
    for c in sp.chunks_exact(4) {
        for i in 0..16 {
            let p = rnim_core::bezier::bezier(c, i as f64 / 16.0);
            poly.push((p.x, p.y));
        }
    }
    poly
}

fn signed_area(poly: &[(f64, f64)]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| poly[i].0 * poly[(i + 1) % n].1 - poly[(i + 1) % n].0 * poly[i].1)
        .sum::<f64>()
        / 2.0
}

fn contains(poly: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
    let n = poly.len();
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// `flo_curves` results use even-odd semantics (holes may share the outer orientation). Skia's
/// (and Manim's) results use non-zero winding, so make nesting depth decide orientation:
/// even depth counter-clockwise, odd depth clockwise.
fn from_paths(name: &'static str, paths: &[SimpleBezierPath]) -> Mobject {
    let v = |c: Coord2| Vec3::new(c.x(), c.y(), 0.0);
    let mut subs: Vec<Vec<Vec3>> = Vec::new();
    for (start, segs) in paths {
        let s = v(*start);
        let mut pts: Vec<Vec3> = Vec::with_capacity(segs.len() * 4 + 4);
        let mut last = s;
        for (c1, c2, e) in segs {
            pts.extend([last, v(*c1), v(*c2), v(*e)]);
            last = v(*e);
        }
        // Close with a straight segment (Manim: `CLOSE` becomes `add_line_to(start)`).
        pts.extend([
            last,
            interpolate(last, s, 1.0 / 3.0),
            interpolate(last, s, 2.0 / 3.0),
            s,
        ]);
        subs.push(pts);
    }
    let polys: Vec<Vec<(f64, f64)>> = subs.iter().map(|s| flatten(s)).collect();
    let mut m = vmobject(name, WHITE);
    for (i, sp) in subs.iter().enumerate() {
        let probe = polys[i][polys[i].len() / 3];
        let depth = (0..subs.len())
            .filter(|&j| j != i && polys[j].len() > 2 && contains(&polys[j], probe))
            .count();
        let want_ccw = depth % 2 == 0;
        let is_ccw = signed_area(&polys[i]) > 0.0;
        let mut pts = sp.clone();
        if want_ccw != is_ccw {
            pts.reverse();
        }
        m.tree.append_points(m.root, &pts);
    }
    m
}

fn need_two(n: usize, what: &str) -> Result<()> {
    if n < 2 {
        Err(RnimError::InvalidArgument(format!(
            "At least 2 mobjects needed for {what}."
        )))
    } else {
        Ok(())
    }
}

/// `Union` of two or more shapes.
pub struct Union;

impl Union {
    /// Union of `shapes`.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if fewer than two shapes are given.
    pub fn new(shapes: &[&Mobject]) -> Result<Mobject> {
        need_two(shapes.len(), "Union")?;
        let mut acc = to_paths(shapes[0]);
        for s in &shapes[1..] {
            acc = path_add(&acc, &to_paths(s), accuracy(shapes));
        }
        Ok(from_paths("Union", &acc))
    }
}

/// `Intersection` of two or more shapes.
pub struct Intersection;

impl Intersection {
    /// Intersection of `shapes`.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if fewer than two shapes are given.
    pub fn new(shapes: &[&Mobject]) -> Result<Mobject> {
        need_two(shapes.len(), "Intersection")?;
        let mut acc = to_paths(shapes[0]);
        for s in &shapes[1..] {
            acc = path_intersect(&acc, &to_paths(s), accuracy(shapes));
        }
        Ok(from_paths("Intersection", &acc))
    }
}

/// `Difference`: `subject` minus `clip`.
pub struct Difference;

impl Difference {
    /// `subject - clip`.
    pub fn new(subject: &Mobject, clip: &Mobject) -> Mobject {
        from_paths(
            "Difference",
            &path_sub(
                &to_paths(subject),
                &to_paths(clip),
                accuracy(&[subject, clip]),
            ),
        )
    }
}

/// `Exclusion`: the symmetric difference (XOR).
pub struct Exclusion;

impl Exclusion {
    /// Parts covered by exactly one of the shapes.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if fewer than two shapes are given.
    pub fn new(shapes: &[&Mobject]) -> Result<Mobject> {
        need_two(shapes.len(), "Exclusion")?;
        let mut acc = to_paths(shapes[0]);
        for s in &shapes[1..] {
            let b = to_paths(s);
            let a_minus_b: Vec<SimpleBezierPath> = path_sub(&acc, &b, accuracy(shapes));
            let b_minus_a: Vec<SimpleBezierPath> = path_sub(&b, &acc, accuracy(shapes));
            acc = path_add(&a_minus_b, &b_minus_a, accuracy(shapes));
        }
        Ok(from_paths("Exclusion", &acc))
    }
}
