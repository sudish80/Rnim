//! Operations needed by tipable mobjects (lines, arcs, arrows) and a few path utilities that
//! Manim defines on `Mobject`/`VMobject` (`put_start_and_end_on`, `reverse_points`,
//! `get_direction`, arc centers).

use crate::geometry::tips::{make_tip, TipShape};
use crate::spatial::About;
use crate::tree::{MobjectId, MobjectTree};
use rnim_core::constants::*;
use rnim_core::error::{Result, RnimError};
use rnim_core::space_ops::*;
use rnim_core::Vec3;

/// Source of a tip for [`MobjectTree::add_tip`].
#[derive(Clone, Copy, Debug)]
pub enum TipSpec {
    /// A tip already in this tree (e.g. one returned by `pop_tips`).
    Existing(MobjectId),
    /// Create a new tip of this shape.
    Shape(TipShape),
}

/// Direction of a closed path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Clockwise.
    Cw,
    /// Counterclockwise.
    Ccw,
}

impl MobjectTree {
    /// Reverse the point order (and color lists) of every family member (`reverse_points`).
    pub fn reverse_points(&mut self, id: MobjectId) {
        for m in self.family_members_with_points(id) {
            if let Some(n) = self.node_mut_opt(m) {
                n.points.reverse();
                n.style.fill.reverse();
                n.style.stroke.reverse();
                n.style.background_stroke.reverse();
            }
        }
    }

    /// Reverse only the points of `id` (`reverse_direction`).
    pub fn reverse_direction(&mut self, id: MobjectId) {
        if let Some(n) = self.node_mut_opt(id) {
            n.points.reverse();
        }
    }

    /// Direction of the path through the start anchors (`get_direction`).
    pub fn get_direction(&self, id: MobjectId) -> Direction {
        let xy: Vec<(f64, f64)> = self.start_anchors(id).iter().map(|p| (p.x, p.y)).collect();
        if shoelace(&xy) > 0.0 {
            Direction::Cw
        } else {
            Direction::Ccw
        }
    }

    /// Reverse the path if it does not already run in `target` direction (`force_direction`).
    pub fn force_direction(&mut self, id: MobjectId, target: Direction) {
        if self.get_direction(id) != target {
            self.reverse_direction(id);
        }
    }

    /// Distance between start and end (tip aware, `get_length`).
    pub fn get_length(&self, id: MobjectId) -> f64 {
        match (self.get_start(id), self.get_end(id)) {
            (Ok(a), Ok(b)) => (a - b).length(),
            _ => 0.0,
        }
    }

    /// Center of the circle an arc lies on, computed from its first curve (`get_arc_center`).
    /// The flag is `true` when the center could not be determined (parallel normals).
    pub fn get_arc_center(&self, id: MobjectId) -> (Vec3, bool) {
        let p = self.points(id);
        if p.len() < 4 {
            return (ORIGIN, true);
        }
        let (a1, h1, h2, a2) = (p[0], p[1], p[2], p[3]);
        if a1 == a2 {
            return (a1, false);
        }
        let n1 = rotate_vector(h1 - a1, TAU / 4.0, OUT);
        let n2 = rotate_vector(h2 - a2, TAU / 4.0, OUT);
        match line_intersection([a1, a1 + n1], [a2, a2 + n2]) {
            Ok(c) => (c, false),
            Err(_) => (ORIGIN, true),
        }
    }

    /// Scale, rotate and shift so the mobject runs from `start` to `end`
    /// (`put_start_and_end_on`).
    pub fn put_start_and_end_on(&mut self, id: MobjectId, start: Vec3, end: Vec3) {
        let (Ok(cs), Ok(ce)) = (self.get_start(id), self.get_end(id)) else {
            return;
        };
        // `Line.put_start_and_end_on`: regenerate a degenerate line before aligning.
        if cs == ce && self.node(id).tipable.as_ref().is_some_and(|t| t.is_line) {
            self.set_points_as_corners(id, &[start, end]);
        }
        let (cs, ce) = (
            self.get_start(id).unwrap_or(cs),
            self.get_end(id).unwrap_or(ce),
        );
        let curr = ce - cs;
        if curr == Vec3::ZERO {
            self.set_points(id, vec![start]);
            return;
        }
        let target = end - start;
        let cr = cross(curr, target);
        let axis = if cr.length() != 0.0 {
            normalize(cr)
        } else {
            OUT
        };
        self.scale(id, target.length() / curr.length(), About::Point(cs));
        self.rotate(
            id,
            angle_between_vectors(curr, target),
            axis,
            About::Point(cs),
        );
        self.shift(id, start - cs);
    }

    // ---- arrow tips ---------------------------------------------------------------------

    pub(crate) fn is_arrow(&self, id: MobjectId) -> bool {
        self.node(id)
            .tipable
            .as_ref()
            .is_some_and(|t| t.arrow.is_some())
    }

    fn live_tip(&self, id: MobjectId, start: bool) -> Option<MobjectId> {
        let n = self.node(id);
        let t = n.tipable.as_ref()?;
        let tip = if start { t.start_tip } else { t.tip }?;
        n.children.contains(&tip).then_some(tip)
    }

    /// Whether an end tip is attached (`has_tip`).
    pub fn has_tip(&self, id: MobjectId) -> bool {
        self.live_tip(id, false).is_some()
    }

    /// Whether a start tip is attached (`has_start_tip`).
    pub fn has_start_tip(&self, id: MobjectId) -> bool {
        self.live_tip(id, true).is_some()
    }

    /// Attached tips `[end_tip, start_tip]` (`get_tips`).
    pub fn get_tips(&self, id: MobjectId) -> Vec<MobjectId> {
        [self.live_tip(id, false), self.live_tip(id, true)]
            .into_iter()
            .flatten()
            .collect()
    }

    /// `tip.base`: the point halfway along the tip outline.
    pub fn tip_base(&self, tip: MobjectId) -> Vec3 {
        self.point_from_proportion(tip, 0.5).unwrap_or(Vec3::ZERO)
    }

    /// `tip.tip_point`: first point of the tip.
    pub fn tip_point(&self, tip: MobjectId) -> Vec3 {
        self.points(tip).first().copied().unwrap_or(Vec3::ZERO)
    }

    /// `tip.tip_angle`.
    pub fn tip_angle(&self, tip: MobjectId) -> f64 {
        angle_of_vector(self.tip_point(tip) - self.tip_base(tip))
    }

    /// Default tip length (`get_default_tip_length`); capped by the line length for arrows.
    pub fn get_default_tip_length(&self, id: MobjectId) -> f64 {
        match self.node(id).tipable.as_ref() {
            Some(t) => match t.arrow {
                Some(a) => t
                    .tip_length
                    .min(a.max_tip_length_to_length_ratio * self.get_length(id)),
                None => t.tip_length,
            },
            None => DEFAULT_ARROW_TIP_LENGTH,
        }
    }

    /// Add an arrow tip at the end (or start) of the path (`add_tip`).
    ///
    /// # Errors
    /// [`RnimError::NoPoints`] if the mobject has no points; [`RnimError::UnknownMobject`] for a
    /// dead existing tip.
    pub fn add_tip(
        &mut self,
        id: MobjectId,
        spec: TipSpec,
        length: Option<f64>,
        width: Option<f64>,
        at_start: bool,
    ) -> Result<MobjectId> {
        if self.points(id).is_empty() {
            return Err(self.no_points(id));
        }
        let tip = match spec {
            TipSpec::Existing(t) => {
                if !self.contains(t) {
                    return Err(RnimError::UnknownMobject);
                }
                t
            }
            TipSpec::Shape(shape) => {
                let len = length.unwrap_or_else(|| self.get_default_tip_length(id));
                let w = if shape == TipShape::TriangleFilled {
                    Some(width.unwrap_or_else(|| self.get_default_tip_length(id)))
                } else {
                    None
                };
                let m = make_tip(shape, len, w, self.get_color(id));
                self.graft(&m.tree, m.root)?
            }
        };
        self.position_tip(id, tip, at_start);
        self.reset_endpoints_based_on_tip(id, tip, at_start);
        if let Some(n) = self.node_mut_opt(id) {
            let t = n.tipable.get_or_insert_with(Default::default);
            if at_start {
                t.start_tip = Some(tip);
            } else {
                t.tip = Some(tip);
            }
        }
        self.add(id, tip)?;
        Ok(tip)
    }

    fn position_tip(&mut self, id: MobjectId, tip: MobjectId, at_start: bool) {
        let pts = self.points(id).to_vec();
        if pts.len() < 2 {
            return;
        }
        let (anchor, handle) = if at_start {
            (self.get_start(id).unwrap_or(pts[0]), pts[1])
        } else {
            (
                self.get_end(id).unwrap_or(pts[pts.len() - 1]),
                pts[pts.len() - 2],
            )
        };
        let v = handle - anchor;
        let (theta, phi) = if v.length() == 0.0 {
            (0.0, 0.0)
        } else {
            (v.y.atan2(v.x), (v.z / v.length()).acos())
        };
        let cur = self.tip_angle(tip);
        self.rotate(tip, theta - PI - cur, OUT, About::default());
        let have_axis = self.node(id).tipable.as_ref().and_then(|t| t.init_axis);
        if have_axis.is_none() {
            let axis = Vec3::new(theta.sin(), -theta.cos(), 0.0);
            self.rotate(tip, -phi + PI / 2.0, axis, About::default());
            if let Some(n) = self.node_mut_opt(id) {
                n.tipable.get_or_insert_with(Default::default).init_axis = Some(axis);
            }
        }
        let d = anchor - self.tip_point(tip);
        self.shift(tip, d);
    }

    fn reset_endpoints_based_on_tip(&mut self, id: MobjectId, tip: MobjectId, at_start: bool) {
        if self.get_length(id) == 0.0 {
            return;
        }
        let base = self.tip_base(tip);
        let (Ok(s), Ok(e)) = (self.get_start(id), self.get_end(id)) else {
            return;
        };
        if at_start {
            self.put_start_and_end_on(id, base, e);
        } else {
            self.put_start_and_end_on(id, s, base);
        }
    }

    /// Detach tips and stretch the path to where the tip points were (`pop_tips`). Returns
    /// the detached tips as `[end_tip, start_tip]` (those that existed).
    pub fn pop_tips(&mut self, id: MobjectId) -> Vec<MobjectId> {
        let (Ok(start), Ok(end)) = (self.get_start(id), self.get_end(id)) else {
            return Vec::new();
        };
        let tips = self.get_tips(id);
        for &t in &tips {
            let _ = self.remove_child(id, t);
        }
        self.put_start_and_end_on(id, start, end);
        tips
    }

    pub(crate) fn scale_arrow(&mut self, id: MobjectId, factor: f64, about: About) {
        if self.get_length(id) == 0.0 {
            return;
        }
        let (has_tip, has_start) = (self.has_tip(id), self.has_start_tip(id));
        let (end_tip, start_tip) = (self.live_tip(id, false), self.live_tip(id, true));
        if has_tip || has_start {
            self.pop_tips(id);
        }
        self.scale_plain(id, factor, about);
        self.set_stroke_width_from_length(id);
        if let (true, Some(t)) = (has_tip, end_tip) {
            let _ = self.add_tip(id, TipSpec::Existing(t), None, None, false);
        }
        if let (true, Some(t)) = (has_start, start_tip) {
            let _ = self.add_tip(id, TipSpec::Existing(t), None, None, true);
        }
    }

    /// `Arrow._set_stroke_width_from_length`.
    pub fn set_stroke_width_from_length(&mut self, id: MobjectId) {
        let Some(a) = self.node(id).tipable.as_ref().and_then(|t| t.arrow) else {
            return;
        };
        let w = a
            .initial_stroke_width
            .min(a.max_stroke_width_to_length_ratio * self.get_length(id));
        self.set_stroke(id, None, Some(w), None, false, false);
    }
}
