//! Arcs, circles, dots, ellipses, sectors and related shapes (`manim.mobject.geometry.arc`).

use super::tips::TipShape;
use super::{named, vmobject};
use crate::builder::Mobject;
use crate::node::{ArcInfo, TipInfo};
use crate::tipable::TipSpec;
use rnim_core::color::{manim_colors::*, ManimColor};
use rnim_core::constants::*;
use rnim_core::error::{Result, RnimError};
use rnim_core::space_ops::*;
use rnim_core::Vec3;

fn arc_points(radius: f64, start_angle: f64, angle: f64, n: usize, center: Vec3) -> Vec<Vec3> {
    let n = n.max(2);
    let anchors: Vec<Vec3> = (0..n)
        .map(|i| {
            let a = start_angle + angle * i as f64 / (n - 1) as f64;
            Vec3::new(a.cos(), a.sin(), 0.0)
        })
        .collect();
    let d_theta = angle / (n as f64 - 1.0);
    let factor = 4.0 / 3.0 * (d_theta / 4.0).tan();
    let tangent = |a: Vec3| Vec3::new(-a.y, a.x, 0.0);
    let mut pts = Vec::with_capacity((n - 1) * 4);
    for i in 0..n - 1 {
        pts.push(anchors[i]);
        pts.push(anchors[i] + factor * tangent(anchors[i]));
        pts.push(anchors[i + 1] - factor * tangent(anchors[i + 1]));
        pts.push(anchors[i + 1]);
    }
    pts.into_iter().map(|p| p * radius + center).collect()
}

/// Circular arc (`Arc`).
pub struct Arc;

impl Arc {
    /// `Arc(radius, start_angle, angle)` centered at the origin, white, 9 anchors.
    ///
    /// ```
    /// use rnim_mobject::prelude::*;
    /// assert_eq!(Arc::new(1.0, 0.0, TAU).points().len(), 32);
    /// ```
    pub fn new(radius: f64, start_angle: f64, angle: f64) -> Mobject {
        Self::with(radius, start_angle, angle, 9, ORIGIN, WHITE)
    }

    /// Full-control constructor: `num_components` anchors, `arc_center`, `color`.
    pub fn with(
        radius: f64,
        start_angle: f64,
        angle: f64,
        num_components: usize,
        arc_center: Vec3,
        color: ManimColor,
    ) -> Mobject {
        let mut m = vmobject("Arc", color);
        m.tree.set_points(
            m.root,
            arc_points(radius, start_angle, angle, num_components, arc_center),
        );
        if let Ok(n) = m.tree.get_mut(m.root) {
            n.arc = Some(ArcInfo {
                start_angle,
                angle,
                radius,
            });
            n.tipable = Some(TipInfo::new());
        }
        m
    }
}

/// `ArcBetweenPoints`.
pub struct ArcBetweenPoints;

impl ArcBetweenPoints {
    /// Arc from `start` to `end` subtending `angle` (Manim's default is `TAU / 4`).
    pub fn new(start: Vec3, end: Vec3, angle: f64) -> Mobject {
        // An angle-based arc cannot fail.
        Self::build(start, end, angle, None, 9, WHITE)
            .expect("angle-based ArcBetweenPoints cannot fail")
    }

    /// Arc with a fixed `radius` (negative radius flips the side).
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if `radius` is smaller than half the distance between the points.
    pub fn with_radius(start: Vec3, end: Vec3, radius: f64) -> Result<Mobject> {
        Self::build(start, end, TAU / 4.0, Some(radius), 9, WHITE)
    }

    /// Full constructor.
    ///
    /// # Errors
    /// See [`ArcBetweenPoints::with_radius`].
    pub fn build(
        start: Vec3,
        end: Vec3,
        angle: f64,
        radius: Option<f64>,
        num_components: usize,
        color: ManimColor,
    ) -> Result<Mobject> {
        let mut angle = angle;
        let mut r_abs = radius;
        if let Some(r) = radius {
            let sign = if r < 0.0 { -2.0 } else { 2.0 };
            let r2 = r.abs();
            let halfdist = (start - end).length() / 2.0;
            if r2 < halfdist {
                return Err(RnimError::InvalidArgument(
                    "ArcBetweenPoints called with a radius that is smaller than half the distance between the points.".into(),
                ));
            }
            let arc_height = r2 - (r2 * r2 - halfdist * halfdist).sqrt();
            angle = ((r2 - arc_height) / r2).acos() * sign;
            r_abs = Some(r2);
        }
        let mut m = Arc::with(
            r_abs.unwrap_or(1.0),
            0.0,
            angle,
            num_components,
            ORIGIN,
            color,
        );
        m = named(m, "ArcBetweenPoints");
        if angle == 0.0 {
            m.tree.set_points_as_corners(m.root, &[LEFT, RIGHT]);
        }
        m.tree.put_start_and_end_on(m.root, start, end);
        let final_radius = match radius {
            Some(r) => r,
            None => {
                let (c, failed) = m.tree.get_arc_center(m.root);
                if failed {
                    f64::INFINITY
                } else {
                    (start - c).length()
                }
            }
        };
        if let Ok(n) = m.tree.get_mut(m.root) {
            if let Some(a) = n.arc.as_mut() {
                a.radius = final_radius;
                a.angle = angle;
            }
        }
        Ok(m)
    }
}

/// Center of an arc-like mobject (`get_arc_center`); `ORIGIN` when it cannot be determined.
pub fn arc_center(m: &Mobject) -> Vec3 {
    m.tree.get_arc_center(m.root).0
}

/// `CurvedArrow`: an `ArcBetweenPoints` with a filled triangle tip at the end.
pub struct CurvedArrow;

impl CurvedArrow {
    /// Curved arrow with `ArcBetweenPoints`' default angle (`TAU / 4`).
    pub fn new(start: Vec3, end: Vec3) -> Mobject {
        Self::with_angle(start, end, TAU / 4.0, TipShape::TriangleFilled)
    }

    /// Curved arrow with an explicit angle and tip shape.
    pub fn with_angle(start: Vec3, end: Vec3, angle: f64, tip: TipShape) -> Mobject {
        let mut m = named(ArcBetweenPoints::new(start, end, angle), "CurvedArrow");
        let _ = m
            .tree
            .add_tip(m.root, TipSpec::Shape(tip), None, None, false);
        m
    }
}

/// `CurvedDoubleArrow`: tips at both ends.
pub struct CurvedDoubleArrow;

impl CurvedDoubleArrow {
    /// Double-tipped curved arrow.
    pub fn new(start: Vec3, end: Vec3) -> Mobject {
        let mut m = CurvedArrow::new(start, end);
        let _ = m.tree.add_tip(
            m.root,
            TipSpec::Shape(TipShape::TriangleFilled),
            None,
            None,
            true,
        );
        named(m, "CurvedDoubleArrow")
    }
}

/// Circle (`Circle`): a full `Arc`, red by default, radius 1.
pub struct Circle;

impl Circle {
    /// Unit circle, red stroke, no fill.
    pub fn new() -> Mobject {
        Self::with_radius(1.0)
    }

    /// Circle of the given radius.
    pub fn with_radius(radius: f64) -> Mobject {
        named(Arc::with(radius, 0.0, TAU, 9, ORIGIN, RED), "Circle")
    }

    /// Circle through three points (`Circle.from_three_points`).
    ///
    /// # Errors
    /// [`RnimError::ParallelLines`] if the points are collinear; [`RnimError::NotInXyPlane`]
    /// if they are not in the xy-plane.
    pub fn from_three_points(p1: Vec3, p2: Vec3, p3: Vec3) -> Result<Mobject> {
        let center = line_intersection(
            perpendicular_bisector([p1, p2], OUT),
            perpendicular_bisector([p2, p3], OUT),
        )?;
        Ok(Self::with_radius((p1 - center).length()).shift(center))
    }

    /// Point on the circle at `angle` (`point_at_angle`).
    pub fn point_at_angle(circle: &Mobject, angle: f64) -> Vec3 {
        let start_angle = angle_of_vector(circle.points()[0] - circle.get_center());
        let proportion = ((angle - start_angle) / TAU).rem_euclid(1.0);
        circle
            .point_from_proportion(proportion)
            .unwrap_or(Vec3::ZERO)
    }
}

/// `Dot`: a small filled circle.
pub struct Dot;

impl Dot {
    /// Dot at the origin (radius 0.08, white, filled, no stroke).
    pub fn new() -> Mobject {
        Self::at(ORIGIN)
    }

    /// Dot at `point`.
    pub fn at(point: Vec3) -> Mobject {
        Self::with(point, DEFAULT_DOT_RADIUS, WHITE)
    }

    /// Dot with radius and color.
    pub fn with(point: Vec3, radius: f64, color: ManimColor) -> Mobject {
        let mut m = Arc::with(radius, 0.0, TAU, 9, point, color);
        m.tree.set_fill(m.root, None, Some(1.0), false);
        m.tree
            .set_stroke(m.root, None, Some(0.0), None, false, false);
        named(m, "Dot")
    }
}

/// `SmallDot` (radius 0.04).
pub struct SmallDot;

impl SmallDot {
    /// Small dot at the origin.
    pub fn new() -> Mobject {
        Self::at(ORIGIN)
    }
    /// Small dot at `point`.
    pub fn at(point: Vec3) -> Mobject {
        named(
            Dot::with(point, DEFAULT_SMALL_DOT_RADIUS, WHITE),
            "SmallDot",
        )
    }
}

/// `LargeDot` (radius 0.16).
pub struct LargeDot;

impl LargeDot {
    /// Large dot at the origin.
    pub fn new() -> Mobject {
        Self::at(ORIGIN)
    }
    /// Large dot at `point`.
    pub fn at(point: Vec3) -> Mobject {
        named(
            Dot::with(point, DEFAULT_DOT_RADIUS * 2.0, WHITE),
            "LargeDot",
        )
    }
}

/// `AnnotationDot`: a blue dot with a white outline.
pub struct AnnotationDot;

impl AnnotationDot {
    /// Annotation dot at the origin.
    pub fn new() -> Mobject {
        Self::at(ORIGIN)
    }
    /// Annotation dot at `point`.
    pub fn at(point: Vec3) -> Mobject {
        let mut m = Dot::with(point, DEFAULT_DOT_RADIUS * 1.3, WHITE);
        m.tree.set_fill(m.root, Some(BLUE), None, false);
        m.tree
            .set_stroke(m.root, Some(WHITE), Some(5.0), None, false, false);
        named(m, "AnnotationDot")
    }
}

/// `Ellipse`.
pub struct Ellipse;

impl Ellipse {
    /// Ellipse of `width` x `height`.
    pub fn new(width: f64, height: f64) -> Mobject {
        let mut m = Circle::new();
        m.tree.stretch_to_fit_width(m.root, width);
        m.tree.stretch_to_fit_height(m.root, height);
        named(m, "Ellipse")
    }
}

/// `AnnularSector`: a ring segment.
pub struct AnnularSector;

impl AnnularSector {
    /// Defaults: `inner_radius = 1`, `outer_radius = 2`, `angle = TAU/4`, `start_angle = 0`.
    pub fn new(inner_radius: f64, outer_radius: f64, angle: f64, start_angle: f64) -> Mobject {
        Self::with(
            inner_radius,
            outer_radius,
            angle,
            start_angle,
            ORIGIN,
            WHITE,
        )
    }

    /// Full constructor (filled, no stroke).
    pub fn with(
        inner_radius: f64,
        outer_radius: f64,
        angle: f64,
        start_angle: f64,
        center: Vec3,
        color: ManimColor,
    ) -> Mobject {
        let mut m = vmobject("AnnularSector", color);
        m.tree.set_fill(m.root, None, Some(1.0), false);
        m.tree
            .set_stroke(m.root, None, Some(0.0), None, false, false);
        let inner = arc_points(inner_radius, start_angle, angle, 9, center);
        let mut outer = arc_points(outer_radius, start_angle, angle, 9, center);
        outer.reverse();
        let root = m.root;
        m.tree.append_points(root, &inner);
        let _ = m.tree.add_line_to(root, outer[0]);
        m.tree.append_points(root, &outer);
        let _ = m.tree.add_line_to(root, inner[0]);
        if let Ok(n) = m.tree.get_mut(root) {
            n.arc = Some(ArcInfo {
                start_angle,
                angle,
                radius: outer_radius,
            });
        }
        m
    }
}

/// `Sector`: a pie slice (annular sector with inner radius 0).
pub struct Sector;

impl Sector {
    /// Sector of `radius`, sweeping `angle` from `start_angle`.
    pub fn new(radius: f64, angle: f64, start_angle: f64) -> Mobject {
        named(
            AnnularSector::new(0.0, radius, angle, start_angle),
            "Sector",
        )
    }
}

/// `Annulus`: a ring.
pub struct Annulus;

impl Annulus {
    /// Ring with `inner_radius = 1`, `outer_radius = 2` (white, filled).
    pub fn new(inner_radius: f64, outer_radius: f64) -> Mobject {
        let mut m = vmobject("Annulus", WHITE);
        m.tree.set_fill(m.root, None, Some(1.0), false);
        m.tree
            .set_stroke(m.root, None, Some(0.0), None, false, false);
        let outer = arc_points(outer_radius, 0.0, TAU, 9, ORIGIN);
        let mut inner = arc_points(inner_radius, 0.0, TAU, 9, ORIGIN);
        inner.reverse();
        m.tree.append_points(m.root, &outer);
        m.tree.append_points(m.root, &inner);
        m
    }
}

/// `CubicBezier`: a single cubic curve.
pub struct CubicBezier;

impl CubicBezier {
    /// Curve through the four control points.
    pub fn new(
        start_anchor: Vec3,
        start_handle: Vec3,
        end_handle: Vec3,
        end_anchor: Vec3,
    ) -> Mobject {
        let mut m = vmobject("CubicBezier", WHITE);
        m.tree.append_points(
            m.root,
            &[start_anchor, start_handle, end_handle, end_anchor],
        );
        m
    }
}

/// `ArcPolygon`: vertices joined by arcs.
pub struct ArcPolygon;

impl ArcPolygon {
    /// Arcs with the same `angle` (Manim default `PI/4`).
    pub fn new(vertices: &[Vec3], angle: f64) -> Mobject {
        Self::build(vertices, &vec![(Some(angle), None); vertices.len()])
            .expect("angle-based arcs cannot fail")
    }

    /// Arcs with the same `radius`.
    ///
    /// # Errors
    /// See [`ArcBetweenPoints::with_radius`].
    pub fn with_radius(vertices: &[Vec3], radius: f64) -> Result<Mobject> {
        Self::build(vertices, &vec![(None, Some(radius)); vertices.len()])
    }

    /// Per-arc `(angle, radius)` configuration (`arc_config` list); `radius` wins when set.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if `configs.len() != vertices.len()` or a radius is too small.
    pub fn build(vertices: &[Vec3], configs: &[(Option<f64>, Option<f64>)]) -> Result<Mobject> {
        let n = vertices.len();
        if configs.len() != n {
            return Err(RnimError::InvalidArgument(
                "arc_config must have one entry per vertex".into(),
            ));
        }
        let mut m = vmobject("ArcPolygon", WHITE);
        for k in 0..n {
            let (a, r) = configs[k];
            let arc = ArcBetweenPoints::build(
                vertices[k],
                vertices[(k + 1) % n],
                a.unwrap_or(PI / 4.0),
                r,
                9,
                WHITE,
            )?;
            let pts = arc.points().to_vec();
            m = m.add(arc);
            m.tree.append_points(m.root, &pts);
        }
        Ok(m)
    }
}

/// `ArcPolygonFromArcs`: join arcs with connecting lines.
pub struct ArcPolygonFromArcs;

impl ArcPolygonFromArcs {
    /// Build from existing arcs.
    pub fn new(arcs: Vec<Mobject>) -> Mobject {
        let mut m = vmobject("ArcPolygonFromArcs", WHITE);
        let n = arcs.len();
        for i in 0..n {
            let (a1, a2) = (&arcs[i], &arcs[(i + 1) % n]);
            m.tree.append_points(m.root, a1.points());
            let (Ok(e), Ok(s)) = (a1.get_end(), a2.get_start()) else {
                continue;
            };
            let mut line = super::line::Line::new(e, s);
            let ratio = line.tree.get_length(line.root) / a1.tree.arc_length(a1.root);
            if ratio.is_nan() || ratio.is_infinite() {
                continue;
            }
            line.tree.insert_n_curves(
                line.root,
                (a1.tree.num_curves(a1.root) as f64 * ratio) as usize,
            );
            m.tree.append_points(m.root, line.points());
        }
        for a in arcs {
            m = m.add(a);
        }
        m
    }
}
