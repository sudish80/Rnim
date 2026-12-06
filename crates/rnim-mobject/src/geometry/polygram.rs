//! Polygons and rectangles (`manim.mobject.geometry.polygram`).

use super::arc::ArcBetweenPoints;
use super::line::Line;
use super::{named, vmobject};
use crate::builder::Mobject;
use crate::tipable::Direction;
use rnim_core::color::{manim_colors::*, ManimColor};
use rnim_core::constants::*;
use rnim_core::error::{Result, RnimError};
use rnim_core::iterables::{adjacent_n_tuples, adjacent_pairs};
use rnim_core::space_ops::*;
use rnim_core::Vec3;

/// `Polygram`: several closed vertex loops in one mobject.
pub struct Polygram;

impl Polygram {
    /// Polygram from vertex groups (blue).
    pub fn new(groups: &[Vec<Vec3>]) -> Mobject {
        Self::with_color(groups, BLUE)
    }

    /// Polygram with an explicit color.
    pub fn with_color(groups: &[Vec<Vec3>], color: ManimColor) -> Mobject {
        let mut m = vmobject("Polygram", color);
        for g in groups {
            if let Some((&first, rest)) = g.split_first() {
                m.tree.start_new_path(m.root, first);
                let mut pts = rest.to_vec();
                pts.push(first);
                let _ = m.tree.add_points_as_corners(m.root, &pts);
            }
        }
        m
    }

    /// Start anchors of the path (`get_vertices`).
    pub fn vertices(m: &Mobject) -> Vec<Vec3> {
        m.tree.start_anchors(m.root)
    }

    /// Vertices grouped per closed loop (`get_vertex_groups`).
    pub fn vertex_groups(m: &Mobject) -> Vec<Vec<Vec3>> {
        let tol = m.tree.node(m.root).tolerance;
        let mut groups = Vec::new();
        let mut group: Vec<Vec3> = Vec::new();
        for (s, e) in m
            .tree
            .start_anchors(m.root)
            .into_iter()
            .zip(m.tree.end_anchors(m.root))
        {
            group.push(s);
            if (e - group[0]).abs().max_element() <= tol + 1e-5 * group[0].abs().max_element() {
                groups.push(std::mem::take(&mut group));
            }
        }
        groups
    }

    /// Round the corners of a polygram (`round_corners`). `radii` is repeated cyclically per
    /// vertex; `evenly_distribute_anchors` adds curves along the straight parts.
    pub fn round_corners(
        m: &Mobject,
        radii: &[f64],
        evenly_distribute_anchors: bool,
        components_per_rounded_corner: usize,
    ) -> Mobject {
        if radii.is_empty() || radii.iter().all(|r| *r == 0.0) && radii.len() == 1 {
            return m.clone();
        }
        let mut new_points: Vec<Vec3> = Vec::new();
        for group in Self::vertex_groups(m) {
            let n = group.len();
            let mut arcs: Vec<Mobject> = Vec::new();
            for (i, w) in adjacent_n_tuples(&group, 3).into_iter().enumerate() {
                let r = radii[i % radii.len()];
                let (v1, v2, v3) = (w[0], w[1], w[2]);
                let (vect1, vect2) = (v2 - v1, v3 - v2);
                let (u1, u2) = (normalize(vect1), normalize(vect2));
                let mut angle = angle_between_vectors(vect1, vect2);
                angle *= if r == 0.0 { 0.0 } else { r.signum() };
                let cut = r * (angle / 2.0).tan();
                let sign = {
                    let z = cross(vect1, vect2).z;
                    if z == 0.0 {
                        0.0
                    } else {
                        z.signum()
                    }
                };
                let arc = ArcBetweenPoints::build(
                    v2 - u1 * cut,
                    v2 + u2 * cut,
                    sign * angle,
                    None,
                    components_per_rounded_corner,
                    WHITE,
                )
                .unwrap_or_else(|_| ArcBetweenPoints::new(v2, v2, 0.0));
                arcs.push(arc);
            }
            let avg = if evenly_distribute_anchors {
                let nz: Vec<&Mobject> = arcs.iter().filter(|a| a.points().len() > 4).collect();
                if nz.is_empty() {
                    1.0
                } else {
                    let total: f64 = nz.iter().map(|a| a.get_arc_length()).sum();
                    let curves: f64 = nz.iter().map(|a| a.points().len() as f64).sum::<f64>() / 4.0;
                    total / curves
                }
            } else {
                1.0
            };
            if n > 0 {
                let last = arcs.pop();
                if let Some(l) = last {
                    arcs.insert(0, l);
                }
            }
            for (a1, a2) in adjacent_pairs(&arcs) {
                new_points.extend_from_slice(a1.points());
                let (Ok(e), Ok(s)) = (a1.get_end(), a2.get_start()) else {
                    continue;
                };
                let mut line = Line::new(e, s);
                if evenly_distribute_anchors {
                    let k = (line.get_length() / avg).ceil() as usize;
                    line.tree.insert_n_curves(line.root, k);
                }
                new_points.extend_from_slice(line.points());
            }
        }
        let mut out = m.clone();
        out.tree.set_points(out.root, new_points);
        out
    }
}

/// `Polygon`: a closed polygon, blue by default.
pub struct Polygon;

impl Polygon {
    /// Closed polygon through the vertices.
    ///
    /// ```
    /// use rnim_mobject::prelude::*;
    /// let tri = Polygon::new(&[ORIGIN, RIGHT, UP]);
    /// assert_eq!(tri.points().len(), 12);
    /// ```
    pub fn new(vertices: &[Vec3]) -> Mobject {
        named(Polygram::new(&[vertices.to_vec()]), "Polygon")
    }

    /// Polygram from several vertex groups (each closed separately).
    pub fn from_groups(groups: &[Vec<Vec3>], color: ManimColor) -> Mobject {
        named(Polygram::with_color(groups, color), "Polygon")
    }

    /// Vertices (anchors, one per corner).
    pub fn vertices(m: &Mobject) -> Vec<Vec3> {
        m.tree
            .subpaths(m.root)
            .first()
            .map(|sp| sp.iter().step_by(4).copied().collect())
            .unwrap_or_default()
    }
}

/// `RegularPolygram` (star polygons such as `{5/2}`).
pub struct RegularPolygram;

impl RegularPolygram {
    /// Regular polygram with `num_vertices` and `density` (default 2).
    pub fn new(num_vertices: usize, density: usize) -> Mobject {
        Self::with(num_vertices, density, 1.0, None)
    }

    /// Full constructor.
    pub fn with(
        num_vertices: usize,
        density: usize,
        radius: f64,
        start_angle: Option<f64>,
    ) -> Mobject {
        fn gcd(a: usize, b: usize) -> usize {
            if b == 0 {
                a
            } else {
                gcd(b, a % b)
            }
        }
        let num_gons = gcd(num_vertices, density).max(1);
        let nv = num_vertices / num_gons;
        let dens = density / num_gons;
        let gen = |sa: Option<f64>| -> (Vec<Vec3>, f64) {
            let (reg, sa) = regular_vertices(nv, radius, sa);
            let mut out = Vec::new();
            let mut i = 0;
            loop {
                out.push(reg[i]);
                i = (i + dens) % nv;
                if i == 0 {
                    break;
                }
            }
            (out, sa)
        };
        let (first, sa) = gen(start_angle);
        let mut groups = vec![first];
        for i in 1..num_gons {
            let s = sa + i as f64 / num_gons as f64 * TAU / nv as f64;
            groups.push(gen(Some(s)).0);
        }
        named(Polygram::new(&groups), "RegularPolygram")
    }
}

/// `RegularPolygon`.
pub struct RegularPolygon;

impl RegularPolygon {
    /// Regular `n`-gon, radius 1, blue.
    pub fn new(n: usize) -> Mobject {
        Self::with(n, 1.0, None)
    }

    /// Regular `n`-gon with radius and optional start angle.
    pub fn with(n: usize, radius: f64, start_angle: Option<f64>) -> Mobject {
        named(
            RegularPolygram::with(n, 1, radius, start_angle),
            "RegularPolygon",
        )
    }
}

/// `Triangle`: equilateral, circumradius 1, pointing up.
pub struct Triangle;

impl Triangle {
    /// Triangle.
    pub fn new() -> Mobject {
        named(RegularPolygon::new(3), "Triangle")
    }
}

/// `Star`.
pub struct Star;

impl Star {
    /// Five-pointed star.
    ///
    /// ```
    /// use rnim_mobject::prelude::*;
    /// assert_eq!(Star::new(5).unwrap().points().len(), 40);
    /// ```
    ///
    /// # Errors
    /// See [`Star::with`].
    pub fn new(n: usize) -> Result<Mobject> {
        Self::with(n, 1.0, None, 2, Some(TAU / 4.0))
    }

    /// Full constructor.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if `density` is incompatible with `n`.
    pub fn with(
        n: usize,
        outer_radius: f64,
        inner_radius: Option<f64>,
        density: usize,
        start_angle: Option<f64>,
    ) -> Result<Mobject> {
        let inner_angle = TAU / (2.0 * n as f64);
        let inner_radius = match inner_radius {
            Some(r) => r,
            None => {
                if density == 0 || density as f64 >= n as f64 / 2.0 {
                    return Err(RnimError::InvalidArgument(format!(
                        "Incompatible density {density} for number of points {n}"
                    )));
                }
                let outer_angle = TAU * density as f64 / n as f64;
                let inverse_x =
                    1.0 - inner_angle.tan() * ((outer_angle.cos() - 1.0) / outer_angle.sin());
                outer_radius / (inner_angle.cos() * inverse_x)
            }
        };
        let (outer, sa) = regular_vertices(n, outer_radius, start_angle);
        let (inner, _) = regular_vertices(n, inner_radius, Some(sa + inner_angle));
        let verts: Vec<Vec3> = outer
            .into_iter()
            .zip(inner)
            .flat_map(|(a, b)| [a, b])
            .collect();
        Ok(named(Polygram::new(&[verts]), "Star"))
    }
}

/// Options for [`Rectangle::with`].
#[derive(Clone, Copy, Debug)]
pub struct RectangleOptions {
    /// Width (default 4).
    pub width: f64,
    /// Height (default 2).
    pub height: f64,
    /// Spacing of vertical grid lines.
    pub grid_xstep: Option<f64>,
    /// Spacing of horizontal grid lines.
    pub grid_ystep: Option<f64>,
    /// Color (default white).
    pub color: ManimColor,
}

impl Default for RectangleOptions {
    fn default() -> Self {
        RectangleOptions {
            width: 4.0,
            height: 2.0,
            grid_xstep: None,
            grid_ystep: None,
            color: WHITE,
        }
    }
}

/// `Rectangle`, white by default.
pub struct Rectangle;

impl Rectangle {
    /// Rectangle of `width` x `height` centered at the origin.
    pub fn new(width: f64, height: f64) -> Mobject {
        Self::with(RectangleOptions {
            width,
            height,
            ..Default::default()
        })
    }

    /// Default rectangle (4 x 2).
    pub fn default_rect() -> Mobject {
        Self::new(4.0, 2.0)
    }

    /// Rectangle with options (including grid lines).
    pub fn with(o: RectangleOptions) -> Mobject {
        let mut m = Polygon::from_groups(&[vec![UR, UL, DL, DR]], o.color);
        m.tree.stretch_to_fit_width(m.root, o.width);
        m.tree.stretch_to_fit_height(m.root, o.height);
        let v = Polygram::vertices(&m);
        let mut grid = Mobject::vgroup(vec![]);
        if let Some(step) = o.grid_xstep.map(f64::abs).filter(|s| *s > 0.0) {
            let count = (o.width / step) as usize;
            let lines: Vec<Mobject> = (1..count)
                .map(|i| {
                    let a = v[1] + i as f64 * step * RIGHT;
                    Line::new(a, a + o.height * DOWN).set_color(o.color)
                })
                .collect();
            grid = grid.add(Mobject::vgroup(lines));
        }
        if let Some(step) = o.grid_ystep.map(f64::abs).filter(|s| *s > 0.0) {
            let count = (o.height / step) as usize;
            let lines: Vec<Mobject> = (1..count)
                .map(|i| {
                    let a = v[1] + i as f64 * step * DOWN;
                    Line::new(a, a + o.width * RIGHT).set_color(o.color)
                })
                .collect();
            grid = grid.add(Mobject::vgroup(lines));
        }
        if !grid.is_empty() {
            m = m.add(grid);
        }
        named(m, "Rectangle")
    }
}

/// `Square`, white, side 2 by default.
pub struct Square;

impl Square {
    /// Square with side length 2.
    pub fn new() -> Mobject {
        Self::with_side(2.0)
    }

    /// Square with the given side length.
    pub fn with_side(side: f64) -> Mobject {
        named(Rectangle::new(side, side), "Square")
    }
}

/// `RoundedRectangle`.
pub struct RoundedRectangle;

impl RoundedRectangle {
    /// Rounded rectangle with `corner_radius` (default 0.5 in Manim).
    pub fn new(width: f64, height: f64, corner_radius: f64) -> Mobject {
        let r = Rectangle::new(width, height);
        named(
            Polygram::round_corners(&r, &[corner_radius], false, 2),
            "RoundedRectangle",
        )
    }
}

/// `Cutout`: a main shape with holes.
pub struct Cutout;

impl Cutout {
    /// Main shape with the other shapes cut out (their direction is forced opposite).
    pub fn new(main_shape: &Mobject, cutouts: &[Mobject]) -> Mobject {
        let mut m = vmobject("Cutout", WHITE);
        m.tree.append_points(m.root, main_shape.points());
        let sub = if main_shape.tree.get_direction(main_shape.root) == Direction::Cw {
            Direction::Ccw
        } else {
            Direction::Cw
        };
        for c in cutouts {
            let mut c = c.clone();
            c.tree.force_direction(c.root, sub);
            m.tree.append_points(m.root, c.points());
        }
        m
    }
}
