//! Structure alignment and interpolation between mobjects (`align_data`, `interpolate`,
//! `become`, `generate_target`, `save_state`), mirroring Manim's `Mobject` methods.

use crate::node::{MobjectKind, Node};
use crate::tree::{MobjectId, MobjectTree};
use rnim_core::bezier::interpolate;
use rnim_core::error::{Result, RnimError};
use rnim_core::paths::{straight_path, PathFunc};
use rnim_core::Vec3;

impl MobjectTree {
    /// `Mobject.get_point_mobject`: a `VectorizedPoint` at the center with the style of `id`.
    fn point_mobject(&mut self, id: MobjectId) -> MobjectId {
        let c = self.get_center(id);
        let mut n = Node::new(MobjectKind::VectorizedPoint, "VectorizedPoint");
        n.points = vec![c];
        n.style = self.node(id).style.clone();
        self.insert(n)
    }

    /// Move the points of `id` into a copy that becomes its only submobject
    /// (`push_self_into_submobjects`).
    pub fn push_self_into_submobjects(&mut self, id: MobjectId) {
        let mut copy = self.node(id).clone();
        copy.children.clear();
        let c = self.insert(copy);
        if let Some(n) = self.node_mut_opt(id) {
            n.points.clear();
            n.children.push(c);
        }
    }

    /// Make `id` have `n` more submobjects by splitting existing ones into faded copies
    /// (`add_n_more_submobjects`).
    pub fn add_n_more_submobjects(&mut self, id: MobjectId, n: usize) -> Result<()> {
        if n == 0 {
            return Ok(());
        }
        let kids = self.children(id).to_vec();
        let curr = kids.len();
        if curr == 0 {
            let pts: Vec<MobjectId> = (0..n).map(|_| self.point_mobject(id)).collect();
            if let Some(nd) = self.node_mut_opt(id) {
                nd.children = pts;
            }
            return Ok(());
        }
        let target = curr + n;
        let mut split = vec![0usize; curr];
        for i in 0..target {
            split[i * curr / target] += 1;
        }
        let mut out = Vec::with_capacity(target);
        for (sub, sf) in kids.into_iter().zip(split) {
            out.push(sub);
            for _ in 1..sf {
                let c = self.copy(sub)?;
                self.fade(c, 1.0, true);
                out.push(c);
            }
        }
        if let Some(nd) = self.node_mut_opt(id) {
            nd.children = out;
        }
        Ok(())
    }

    /// Give the shorter child list extra submobjects so both have the same count
    /// (`align_submobjects`).
    pub fn align_submobjects(&mut self, a: MobjectId, b: MobjectId) -> Result<()> {
        let (n1, n2) = (self.children(a).len(), self.children(b).len());
        self.add_n_more_submobjects(a, n2.saturating_sub(n1))?;
        self.add_n_more_submobjects(b, n1.saturating_sub(n2))
    }

    fn null_point_align(&mut self, a: MobjectId, b: MobjectId) {
        for (m1, m2) in [(a, b), (b, a)] {
            if self.node(m1).points.is_empty() && !self.node(m2).points.is_empty() {
                self.push_self_into_submobjects(m2);
            }
        }
    }

    /// Align the point and submobject structure of `a` and `b` so that they can be
    /// interpolated (`align_data`). Both are modified.
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] for dead ids.
    pub fn align_data(&mut self, a: MobjectId, b: MobjectId) -> Result<()> {
        self.align_data_opts(a, b, false)
    }

    fn align_data_opts(&mut self, a: MobjectId, b: MobjectId, skip_points: bool) -> Result<()> {
        if !self.contains(a) || !self.contains(b) {
            return Err(RnimError::UnknownMobject);
        }
        self.null_point_align(a, b);
        self.align_submobjects(a, b)?;
        if !skip_points && self.node(a).kind.is_vectorized() && self.node(b).kind.is_vectorized() {
            self.align_points(a, b);
        }
        let (ka, kb) = (self.children(a).to_vec(), self.children(b).to_vec());
        for (x, y) in ka.into_iter().zip(kb) {
            self.align_data_opts(x, y, skip_points)?;
        }
        Ok(())
    }

    /// Blend the style of `a` and `b` into `id` (`VMobject.interpolate_color`).
    pub fn interpolate_color(&mut self, id: MobjectId, a: MobjectId, b: MobjectId, alpha: f64) {
        let (sa, sb) = (self.node(a).style.clone(), self.node(b).style.clone());
        let lerp_list = |x: &[rnim_core::color::ManimColor],
                         y: &[rnim_core::color::ManimColor]|
         -> Vec<rnim_core::color::ManimColor> {
            let n = x.len().max(y.len());
            let (x, y) = (
                rnim_core::iterables::stretch_array_to_length(x, n),
                rnim_core::iterables::stretch_array_to_length(y, n),
            );
            x.iter()
                .zip(&y)
                .map(|(p, q)| p.interpolate(q, alpha))
                .collect()
        };
        if let Some(n) = self.node_mut_opt(id) {
            if alpha == 1.0 {
                n.style = sb;
            } else {
                n.style.fill = lerp_list(&sa.fill, &sb.fill);
                n.style.stroke = lerp_list(&sa.stroke, &sb.stroke);
                n.style.background_stroke = lerp_list(&sa.background_stroke, &sb.background_stroke);
                n.style.stroke_width = interpolate(sa.stroke_width, sb.stroke_width, alpha);
                n.style.background_stroke_width = interpolate(
                    sa.background_stroke_width,
                    sb.background_stroke_width,
                    alpha,
                );
                n.style.sheen_direction =
                    interpolate(sa.sheen_direction, sb.sheen_direction, alpha);
                n.style.sheen_factor = interpolate(sa.sheen_factor, sb.sheen_factor, alpha);
            }
        }
    }

    /// Set `id` to the interpolation of `a` and `b` along `path` (`Mobject.interpolate`).
    /// `a` and `b` must have equal point counts (see [`MobjectTree::align_data`]).
    pub fn interpolate(
        &mut self,
        id: MobjectId,
        a: MobjectId,
        b: MobjectId,
        alpha: f64,
        path: &PathFunc,
    ) {
        let (pa, pb) = (self.node(a).points.clone(), self.node(b).points.clone());
        let pts = if pa.len() == pb.len() {
            path.call(&pa, &pb, alpha)
        } else {
            self.node(id).points.clone()
        };
        if let Some(n) = self.node_mut_opt(id) {
            n.points = pts;
        }
        self.interpolate_color(id, a, b, alpha);
    }

    /// [`MobjectTree::interpolate`] along a straight path.
    pub fn interpolate_straight(&mut self, id: MobjectId, a: MobjectId, b: MobjectId, alpha: f64) {
        self.interpolate(id, a, b, alpha, &straight_path());
    }

    /// Make `id` look like `src`: align structure, then copy points and style
    /// (`Mobject.become`). Both trees' nodes may gain submobjects, as in Manim.
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] for dead ids.
    pub fn become_(&mut self, id: MobjectId, src: MobjectId) -> Result<()> {
        self.align_data_opts(id, src, true)?;
        for (m1, m2) in self.family(id).into_iter().zip(self.family(src)) {
            let (pts, st) = {
                let n = self.node(m2);
                (n.points.clone(), n.style.clone())
            };
            if let Some(n) = self.node_mut_opt(m1) {
                n.points = pts;
                n.style = st;
            }
        }
        Ok(())
    }

    /// Store a copy of `id` as its target (`generate_target`) and return it.
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] for dead ids.
    pub fn generate_target(&mut self, id: MobjectId) -> Result<MobjectId> {
        let t = self.copy(id)?;
        self.get_mut(id)?.target = Some(t);
        Ok(t)
    }

    /// Store a copy of the current state (`save_state`).
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] for dead ids.
    pub fn save_state(&mut self, id: MobjectId) -> Result<()> {
        let c = self.copy(id)?;
        self.get_mut(id)?.saved_state = Some(c);
        Ok(())
    }

    /// Return to the saved state (`restore`).
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if `save_state` was never called.
    pub fn restore(&mut self, id: MobjectId) -> Result<()> {
        let saved = self.get(id)?.saved_state.ok_or_else(|| {
            RnimError::InvalidArgument(
                "Trying to restore without having saved: call save_state first".into(),
            )
        })?;
        self.become_(id, saved)
    }

    /// Points of `id` as a plain vector (helper for animations).
    pub fn points_vec(&self, id: MobjectId) -> Vec<Vec3> {
        self.node(id).points.clone()
    }
}
