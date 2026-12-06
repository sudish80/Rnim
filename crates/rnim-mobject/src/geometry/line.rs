//! Lines, arrows, angles and dashed shapes (`manim.mobject.geometry.line`).

use super::arc::{ArcBetweenPoints, Dot};
use super::tips::TipShape;
use super::{named, vmobject};
use crate::builder::Mobject;
use crate::node::{ArrowInfo, MobjectKind, Node, TipInfo};
use crate::spatial::About;
use crate::tipable::TipSpec;
use rnim_core::color::{manim_colors::*, ManimColor};
use rnim_core::constants::*;
use rnim_core::error::Result;
use rnim_core::space_ops::*;
use rnim_core::Vec3;

/// A line end: a fixed point or the boundary of a mobject.
#[derive(Clone, Copy)]
pub enum Endpoint<'a> {
    /// A point in space.
    Point(Vec3),
    /// A mobject: the center, or the boundary point facing the other end.
    Mobject(&'a Mobject),
}

impl Endpoint<'_> {
    fn pointify(&self, direction: Option<Vec3>) -> Vec3 {
        match self {
            Endpoint::Point(p) => *p,
            Endpoint::Mobject(m) => match direction {
                None => m.get_center(),
                Some(d) => m.tree.get_boundary_point(m.root, d),
            },
        }
    }
}

/// Straight line (`Line`).
pub struct Line;

impl Line {
    /// Line from `LEFT` to `RIGHT`.
    pub fn default_line() -> Mobject {
        Self::new(LEFT, RIGHT)
    }

    /// Line between two points.
    pub fn new(start: Vec3, end: Vec3) -> Mobject {
        Self::with(start, end, 0.0, 0.0)
    }

    /// Line with a `buff` trimmed from both ends and an optional `path_arc` (radians).
    pub fn with(start: Vec3, end: Vec3, buff: f64, path_arc: f64) -> Mobject {
        Self::between(Endpoint::Point(start), Endpoint::Point(end), buff, path_arc)
    }

    /// Line between points or mobject boundaries.
    pub fn between(start: Endpoint<'_>, end: Endpoint<'_>, buff: f64, path_arc: f64) -> Mobject {
        let rough_s = start.pointify(None);
        let rough_e = end.pointify(None);
        let vect = normalize(rough_e - rough_s);
        let (s, e) = (start.pointify(Some(vect)), end.pointify(Some(-vect)));
        let mut m = vmobject("Line", WHITE);
        if path_arc != 0.0 {
            let arc = ArcBetweenPoints::new(s, e, path_arc);
            m.tree.set_points(m.root, arc.points().to_vec());
        } else {
            m.tree.set_points_as_corners(m.root, &[s, e]);
        }
        if let Ok(n) = m.tree.get_mut(m.root) {
            n.tipable = Some(TipInfo {
                is_line: true,
                ..TipInfo::new()
            });
        }
        if buff > 0.0 {
            let length = if path_arc == 0.0 {
                m.tree.get_length(m.root)
            } else {
                m.tree.arc_length(m.root)
            };
            if length >= 2.0 * buff {
                let bp = buff / length;
                m.tree
                    .pointwise_become_partial(m.root, m.root, bp, 1.0 - bp);
            }
        }
        m
    }
}

impl Mobject {
    /// `end - start` (`get_vector`).
    pub fn get_vector(&self) -> Vec3 {
        self.get_end().unwrap_or(Vec3::ZERO) - self.get_start().unwrap_or(Vec3::ZERO)
    }
    /// Normalized [`Mobject::get_vector`].
    pub fn get_unit_vector(&self) -> Vec3 {
        normalize(self.get_vector())
    }
    /// Angle of the line (`get_angle`).
    pub fn get_angle(&self) -> f64 {
        angle_of_vector(self.get_vector())
    }
    /// Distance between start and end (`get_length`).
    pub fn get_length(&self) -> f64 {
        self.tree.get_length(self.root)
    }
    /// Orthogonal projection of `point` onto the line (`get_projection`).
    pub fn get_projection(&self, point: Vec3) -> Vec3 {
        let (s, e) = (
            self.get_start().unwrap_or(Vec3::ZERO),
            self.get_end().unwrap_or(Vec3::ZERO),
        );
        let u = normalize(e - s);
        s + (point - s).dot(u) * u
    }
    /// Slope `tan(angle)`.
    pub fn get_slope(&self) -> f64 {
        self.get_angle().tan()
    }
    /// Rotate about the start so the line has `angle` (`set_angle`).
    pub fn set_angle(mut self, angle: f64) -> Self {
        let a = self.get_angle();
        let s = self.get_start().unwrap_or(Vec3::ZERO);
        self.tree.rotate(self.root, angle - a, OUT, About::Point(s));
        self
    }
    /// Scale to the given length (`set_length`).
    pub fn set_length(self, length: f64) -> Self {
        let f = length / self.get_length();
        self.scale(f)
    }
    /// Move so the line runs from `start` to `end` (`put_start_and_end_on`).
    pub fn put_start_and_end_on(mut self, start: Vec3, end: Vec3) -> Self {
        self.tree.put_start_and_end_on(self.root, start, end);
        self
    }
    /// Attach a tip (`add_tip`).
    ///
    /// # Errors
    /// [`rnim_core::error::RnimError::NoPoints`] if empty.
    pub fn add_tip(mut self, shape: TipShape, at_start: bool) -> Result<Self> {
        self.tree
            .add_tip(self.root, TipSpec::Shape(shape), None, None, at_start)?;
        Ok(self)
    }
    /// Whether an end tip is attached.
    pub fn has_tip(&self) -> bool {
        self.tree.has_tip(self.root)
    }
    /// Whether a start tip is attached.
    pub fn has_start_tip(&self) -> bool {
        self.tree.has_start_tip(self.root)
    }
    /// Center of an arc-like mobject.
    pub fn get_arc_center(&self) -> Vec3 {
        self.tree.get_arc_center(self.root).0
    }
    /// Approximate arc length of the path.
    pub fn get_arc_length(&self) -> f64 {
        self.tree.arc_length(self.root)
    }
}

/// Split `vm` into `num_dashes` dashes (`DashedVMobject`). Returns a `VMobject` whose
/// submobjects are the dashes; arrow tips of `vm` are kept.
pub fn dashed_vmobject(
    vm: &Mobject,
    num_dashes: usize,
    dashed_ratio: f64,
    dash_offset: f64,
    equal_lengths: bool,
) -> Mobject {
    let mut out = vmobject("DashedVMobject", WHITE);
    let mut base = vm.clone(); // scratch copy (tips are popped from it)
    let tips: Vec<Mobject> = base
        .tree
        .pop_tips(base.root)
        .into_iter()
        .filter_map(|t| {
            let mut tree = crate::MobjectTree::new();
            let r = tree.graft(&base.tree, t).ok()?;
            Some(Mobject { tree, root: r })
        })
        .collect();
    let (r, n) = (dashed_ratio, num_dashes);
    if n > 0 {
        let closed = base.tree.is_closed(base.root);
        let nf = n as f64;
        let dash_len = r / nf;
        let void_len = if closed {
            (1.0 - r) / nf
        } else if n == 1 {
            1.0 - r
        } else {
            (1.0 - r) / (nf - 1.0)
        };
        let period = dash_len + void_len;
        let phase_shift = dash_offset.rem_euclid(1.0) * period;
        let pattern_len = if closed { 1.0 } else { 1.0 + void_len };
        let mut starts: Vec<f64> = (0..n)
            .map(|i| (i as f64 * period + phase_shift).rem_euclid(pattern_len))
            .collect();
        let mut ends: Vec<f64> = (0..n)
            .map(|i| (i as f64 * period + dash_len + phase_shift).rem_euclid(pattern_len))
            .collect();
        if !closed {
            let (ls, le) = (starts[n - 1], ends[n - 1]);
            if le > 1.0 && ls > 1.0 {
                ends.pop();
                starts.pop();
            } else if le < dash_len {
                if ls < 1.0 {
                    starts.push(0.0);
                    ends.push(le);
                    let k = ends.len();
                    ends[k - 2] = 1.0;
                } else {
                    let k = starts.len();
                    starts[k - 1] = 0.0;
                }
            } else if ls > 1.0 - dash_len {
                let k = ends.len();
                ends[k - 1] = 1.0;
            }
        }
        let remap: Box<dyn Fn(f64) -> f64> = if equal_lengths {
            let mut vals = vec![0.0];
            for k in 0..base.tree.num_curves(base.root) {
                let pts: Vec<Vec3> = (0..10)
                    .map(|i| base.tree.nth_curve_point(base.root, k, i as f64 / 9.0))
                    .collect();
                for w in pts.windows(2) {
                    let last = *vals.last().unwrap_or(&0.0);
                    vals.push(last + (w[1] - w[0]).length());
                }
            }
            let total = *vals.last().unwrap_or(&0.0);
            let m = vals.len();
            Box::new(move |x: f64| {
                // np.interp(x * total, length_vals, linspace(0, 1, m))
                let target = x * total;
                if m < 2 {
                    return 0.0;
                }
                if target <= vals[0] {
                    return 0.0;
                }
                if target >= vals[m - 1] {
                    return 1.0;
                }
                let j = vals
                    .partition_point(|v| *v <= target)
                    .saturating_sub(1)
                    .min(m - 2);
                let (x0, x1) = (vals[j], vals[j + 1]);
                let (y0, y1) = (j as f64 / (m - 1) as f64, (j + 1) as f64 / (m - 1) as f64);
                if x1 == x0 {
                    y0
                } else {
                    y0 + (y1 - y0) * (target - x0) / (x1 - x0)
                }
            })
        } else {
            Box::new(|x| x)
        };
        for (s, e) in starts.iter().zip(&ends) {
            let (a, b) = (remap(*s), remap(*e));
            let dash = subcurve(&base, a, b);
            out = out.add(dash);
        }
    }
    let st = vm.tree.style(vm.root);
    out.tree.set_style_value(out.root, &st, false);
    for t in tips {
        out = out.add(t);
    }
    out
}

/// `VMobject.get_subcurve`, including the wrapped case for closed paths when `a > b`.
pub fn subcurve(vm: &Mobject, a: f64, b: f64) -> Mobject {
    let mut node = vm.tree.node(vm.root).clone();
    node.children.clear();
    node.tipable = node.tipable.map(|t| TipInfo {
        tip: None,
        start_tip: None,
        ..t
    });
    let mut m = Mobject::from_node(node);
    if vm.tree.is_closed(vm.root) && a > b {
        let mut t = vm.tree.clone();
        let p1 = t.get_subcurve(vm.root, a, 1.0).unwrap_or(vm.root);
        let p2 = t.get_subcurve(vm.root, 0.0, b).unwrap_or(vm.root);
        let mut pts = t.points(p1).to_vec();
        pts.extend_from_slice(t.points(p2));
        m.tree.set_points(m.root, pts);
    } else {
        let mut t = vm.tree.clone();
        let tmp = t.insert(Node::new(MobjectKind::VMobject, "tmp"));
        t.pointwise_become_partial(tmp, vm.root, a, b);
        m.tree.set_points(m.root, t.points(tmp).to_vec());
    }
    m
}

/// `DashedLine`.
pub struct DashedLine;

impl DashedLine {
    /// Dashed line with default `dash_length = 0.05`, `dashed_ratio = 0.5`.
    pub fn new(start: Vec3, end: Vec3) -> Mobject {
        Self::with(start, end, DEFAULT_DASH_LENGTH, 0.5)
    }

    /// Dashed line with explicit dash length and ratio.
    pub fn with(start: Vec3, end: Vec3, dash_length: f64, dashed_ratio: f64) -> Mobject {
        let line = Line::new(start, end);
        let n = ((line.get_length() / dash_length * dashed_ratio).ceil() as usize).max(2);
        let dashes = dashed_vmobject(&line, n, dashed_ratio, 0.0, true);
        let mut m = named(line, "DashedLine");
        m.tree.clear_points(m.root);
        if let Ok(nd) = m.tree.get_mut(m.root) {
            if let Some(t) = nd.tipable.as_mut() {
                t.delegate_endpoints = true;
            }
        }
        for i in 0..dashes.len() {
            if let Some(d) = dashes.submobject(i) {
                m = m.add(d);
            }
        }
        m
    }
}

/// `TangentLine`.
pub struct TangentLine;

impl TangentLine {
    /// Tangent of `vmob` at proportion `alpha`, scaled to `length`.
    ///
    /// # Errors
    /// [`rnim_core::error::RnimError::NoPoints`] if `vmob` is empty.
    pub fn new(vmob: &Mobject, alpha: f64, length: f64, d_alpha: f64) -> Result<Mobject> {
        let a1 = (alpha - d_alpha).clamp(0.0, 1.0);
        let a2 = (alpha + d_alpha).clamp(0.0, 1.0);
        let mut m = Line::new(
            vmob.point_from_proportion(a1)?,
            vmob.point_from_proportion(a2)?,
        );
        let f = length / m.get_length();
        m.tree.scale(m.root, f, About::default());
        Ok(named(m, "TangentLine"))
    }
}

/// `Elbow`: an L-shaped corner marker.
pub struct Elbow;

impl Elbow {
    /// Elbow of the given `width` rotated by `angle`.
    pub fn new(width: f64, angle: f64) -> Mobject {
        let mut m = vmobject("Elbow", WHITE);
        m.tree
            .set_points_as_corners(m.root, &[UP, UP + RIGHT, RIGHT]);
        m.tree
            .rescale_to_fit(m.root, width, 0, false, About::Point(ORIGIN));
        m.tree.rotate(m.root, angle, OUT, About::Point(ORIGIN));
        m
    }
}

/// Options for [`Arrow::with`].
#[derive(Clone, Copy, Debug)]
pub struct ArrowOptions {
    /// Gap trimmed from both ends (`buff`, default `MED_SMALL_BUFF`).
    pub buff: f64,
    /// Stroke width (default 6).
    pub stroke_width: f64,
    /// Tip shape.
    pub tip_shape: TipShape,
    /// Maximum `tip_length / length`.
    pub max_tip_length_to_length_ratio: f64,
    /// Maximum `stroke_width / length`.
    pub max_stroke_width_to_length_ratio: f64,
    /// Default tip length.
    pub tip_length: f64,
    /// Curvature (`path_arc`).
    pub path_arc: f64,
    /// Color.
    pub color: ManimColor,
}

impl Default for ArrowOptions {
    fn default() -> Self {
        ArrowOptions {
            buff: MED_SMALL_BUFF,
            stroke_width: 6.0,
            tip_shape: TipShape::TriangleFilled,
            max_tip_length_to_length_ratio: 0.25,
            max_stroke_width_to_length_ratio: 5.0,
            tip_length: DEFAULT_ARROW_TIP_LENGTH,
            path_arc: 0.0,
            color: WHITE,
        }
    }
}

/// `Arrow`.
pub struct Arrow;

impl Arrow {
    /// Arrow with Manim defaults.
    pub fn new(start: Vec3, end: Vec3) -> Mobject {
        Self::with(start, end, ArrowOptions::default())
    }

    /// Arrow with explicit options.
    pub fn with(start: Vec3, end: Vec3, o: ArrowOptions) -> Mobject {
        let mut m = Line::with(start, end, o.buff, o.path_arc);
        m.tree.set_color(m.root, o.color, false);
        m.tree
            .set_stroke(m.root, None, Some(o.stroke_width), None, false, false);
        if let Ok(n) = m.tree.get_mut(m.root) {
            n.tipable = Some(TipInfo {
                tip_length: o.tip_length,
                is_line: true,
                arrow: Some(ArrowInfo {
                    max_tip_length_to_length_ratio: o.max_tip_length_to_length_ratio,
                    max_stroke_width_to_length_ratio: o.max_stroke_width_to_length_ratio,
                    initial_stroke_width: o.stroke_width,
                }),
                ..TipInfo::new()
            });
        }
        let _ = m
            .tree
            .add_tip(m.root, TipSpec::Shape(o.tip_shape), None, None, false);
        m.tree.set_stroke_width_from_length(m.root);
        named(m, "Arrow")
    }

    /// Scale including the tips (`scale_tips = true`).
    pub fn scale_with_tips(mut arrow: Mobject, factor: f64) -> Mobject {
        if arrow.get_length() == 0.0 {
            return arrow;
        }
        arrow.tree.scale_plain(arrow.root, factor, About::default());
        arrow.tree.set_stroke_width_from_length(arrow.root);
        arrow
    }

    /// Unit normal of the arrow plane, from the tip (`get_normal_vector`).
    pub fn get_normal_vector(arrow: &Mobject) -> Vec3 {
        let Some(&tip) = arrow.tree.get_tips(arrow.root).first() else {
            return OUT;
        };
        let a = arrow.tree.start_anchors(tip);
        if a.len() < 3 {
            return OUT;
        }
        normalize(cross(a[2] - a[1], a[1] - a[0]))
    }
}

/// `Vector`: an arrow from the origin with `buff = 0`.
pub struct Vector;

impl Vector {
    /// Vector pointing `direction`.
    pub fn new(direction: Vec3) -> Mobject {
        named(
            Arrow::with(
                ORIGIN,
                direction,
                ArrowOptions {
                    buff: 0.0,
                    ..Default::default()
                },
            ),
            "Vector",
        )
    }
}

/// `DoubleArrow`.
pub struct DoubleArrow;

impl DoubleArrow {
    /// Arrow with tips at both ends.
    pub fn new(start: Vec3, end: Vec3) -> Mobject {
        let mut m = Arrow::new(start, end);
        let _ = m.tree.add_tip(
            m.root,
            TipSpec::Shape(TipShape::TriangleFilled),
            None,
            None,
            true,
        );
        named(m, "DoubleArrow")
    }
}

/// Options for [`Angle`].
#[derive(Clone, Copy, Debug)]
pub struct AngleOptions {
    /// Arc radius (`None`: computed from the line lengths).
    pub radius: Option<f64>,
    /// Which side of each line to use: `(±1, ±1)`.
    pub quadrant: (f64, f64),
    /// Use the reflex angle.
    pub other_angle: bool,
    /// Draw a dot inside the arc.
    pub dot: bool,
    /// Dot radius (`None`: radius / 10).
    pub dot_radius: Option<f64>,
    /// Distance of the dot from the vertex, as a fraction of the radius.
    pub dot_distance: f64,
    /// Dot color.
    pub dot_color: ManimColor,
    /// Draw an elbow instead of an arc.
    pub elbow: bool,
}

impl Default for AngleOptions {
    fn default() -> Self {
        AngleOptions {
            radius: None,
            quadrant: (1.0, 1.0),
            other_angle: false,
            dot: false,
            dot_radius: None,
            dot_distance: 0.55,
            dot_color: WHITE,
            elbow: false,
        }
    }
}

/// `Angle`: the angle between two lines.
pub struct Angle;

impl Angle {
    /// Angle between `line1` and `line2`.
    ///
    /// # Errors
    /// [`rnim_core::error::RnimError::ParallelLines`] if the lines are parallel.
    pub fn new(line1: &Mobject, line2: &Mobject, o: AngleOptions) -> Result<Mobject> {
        let (s1, e1) = (line1.get_start()?, line1.get_end()?);
        let (s2, e2) = (line2.get_start()?, line2.get_end()?);
        let inter = line_intersection([s1, e1], [s2, e2])?;
        let q = o.quadrant;
        let radius = match o.radius {
            Some(r) => r,
            None => {
                let d1 = if q.0 == 1.0 {
                    (e1 - inter).length()
                } else {
                    (s1 - inter).length()
                };
                let d2 = if q.1 == 1.0 {
                    (e2 - inter).length()
                } else {
                    (s2 - inter).length()
                };
                if d1.min(d2) < 0.6 {
                    2.0 / 3.0 * d1.min(d2)
                } else {
                    0.4
                }
            }
        };
        let a1 = inter + q.0 * radius * line1.get_unit_vector();
        let a2 = inter + q.1 * radius * line2.get_unit_vector();
        let mut m = vmobject("Angle", WHITE);
        if o.elbow {
            let mid = inter
                + q.0 * radius * line1.get_unit_vector()
                + q.1 * radius * line2.get_unit_vector();
            m.tree.set_points_as_corners(m.root, &[a1, mid, a2]);
        } else {
            let ang1 = angle_of_vector(a1 - inter);
            let ang2 = angle_of_vector(a2 - inter);
            let fin = if !o.other_angle {
                if ang2 > ang1 {
                    ang2 - ang1
                } else {
                    TAU - (ang1 - ang2)
                }
            } else if ang2 < ang1 {
                -ang1 + ang2
            } else {
                -TAU + (ang2 - ang1)
            };
            let arc = super::arc::Arc::with(radius, ang1, fin, 9, inter, WHITE);
            m.tree.set_points(m.root, arc.points().to_vec());
            if let Ok(n) = m.tree.get_mut(m.root) {
                n.arc = Some(crate::ArcInfo {
                    start_angle: ang1,
                    angle: fin,
                    radius,
                });
            }
            if o.dot {
                let dr = o.dot_radius.unwrap_or(radius / 10.0);
                let c = arc.get_center();
                let anchor = inter + (c - inter) / (c - inter).length() * radius * o.dot_distance;
                m = m.add(Dot::with(anchor, dr, o.dot_color));
            }
        }
        Ok(m)
    }

    /// Angle `ABC` at vertex `b` (`Angle.from_three_points`).
    ///
    /// # Errors
    /// See [`Angle::new`].
    pub fn from_three_points(a: Vec3, b: Vec3, c: Vec3, o: AngleOptions) -> Result<Mobject> {
        Self::new(&Line::new(b, a), &Line::new(b, c), o)
    }

    /// Value of the angle in radians (`get_value`).
    pub fn value(angle: &Mobject) -> f64 {
        angle.tree.node(angle.root).arc.map_or(0.0, |a| a.angle)
    }
}

/// `RightAngle`: an elbow marking a right angle.
pub struct RightAngle;

impl RightAngle {
    /// Right-angle marker between two lines with side `length` (default: computed).
    ///
    /// # Errors
    /// See [`Angle::new`].
    pub fn new(line1: &Mobject, line2: &Mobject, length: Option<f64>) -> Result<Mobject> {
        Ok(named(
            Angle::new(
                line1,
                line2,
                AngleOptions {
                    radius: length,
                    elbow: true,
                    ..Default::default()
                },
            )?,
            "RightAngle",
        ))
    }
}
