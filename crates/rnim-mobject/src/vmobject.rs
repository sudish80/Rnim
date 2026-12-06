//! Vectorized-mobject point operations: paths, curves, partials, point alignment.
//!
//! Follows `manim.mobject.types.vectorized_mobject.VMobject` (cubic convention, 4 points
//! per curve).

use crate::tree::{MobjectId, MobjectTree};
use rnim_core::bezier::*;
use rnim_core::constants::N_POINTS_PER_CUBIC_CURVE as NPPCC;
use rnim_core::error::{Result, RnimError};
use rnim_core::iterables::stretch_array_to_length;
use rnim_core::Vec3;

fn allclose(a: Vec3, b: Vec3, atol: f64) -> bool {
    let ok = |x: f64, y: f64| (x - y).abs() <= atol + 1e-5 * y.abs();
    ok(a.x, b.x) && ok(a.y, b.y) && ok(a.z, b.z)
}

fn tuples(points: &[Vec3]) -> Vec<Vec<Vec3>> {
    points.chunks_exact(NPPCC).map(|c| c.to_vec()).collect()
}

/// Insert `n` extra curves into a point list by subdividing (`insert_n_curves_to_point_list`).
pub fn insert_n_curves_to_point_list(n: usize, points: &[Vec3]) -> Vec<Vec3> {
    if points.len() == 1 {
        return vec![points[0]; NPPCC * n];
    }
    let t = tuples(points);
    let new_total = t.len() + n;
    bezier_remap(&t, new_total).into_iter().flatten().collect()
}

impl MobjectTree {
    /// Replace the points of `id`.
    pub fn set_points(&mut self, id: MobjectId, points: Vec<Vec3>) {
        if let Some(n) = self.node_mut_opt(id) {
            n.points = points;
        }
    }

    /// Append points.
    pub fn append_points(&mut self, id: MobjectId, points: &[Vec3]) {
        if let Some(n) = self.node_mut_opt(id) {
            n.points.extend_from_slice(points);
        }
    }

    /// Remove all points.
    pub fn clear_points(&mut self, id: MobjectId) {
        self.set_points(id, Vec::new());
    }

    /// Borrow the points of `id`.
    pub fn points(&self, id: MobjectId) -> &[Vec3] {
        &self.node(id).points
    }

    /// Number of cubic curves (`get_num_curves`).
    pub fn num_curves(&self, id: MobjectId) -> usize {
        self.node(id).points.len() / NPPCC
    }

    /// Control points of curve `n`.
    pub fn nth_curve_points(&self, id: MobjectId, n: usize) -> &[Vec3] {
        &self.node(id).points[NPPCC * n..NPPCC * (n + 1)]
    }

    /// Evaluate curve `n` at `t`.
    pub fn nth_curve_point(&self, id: MobjectId, n: usize, t: f64) -> Vec3 {
        bezier(self.nth_curve_points(id, n), t)
    }

    /// Scale the distance from each handle to its anchor by `factor` for the whole family
    /// (`scale_handle_to_anchor_distances`).
    pub fn scale_handle_to_anchor_distances(&mut self, id: MobjectId, factor: f64) {
        for m in self.family_members_with_points(id) {
            let Some(n) = self.node_mut_opt(m) else {
                continue;
            };
            if n.points.len() < NPPCC {
                continue;
            }
            for c in n.points.chunks_exact_mut(NPPCC) {
                let (a1, h1, h2, a2) = (c[0], c[1], c[2], c[3]);
                c[1] = a1 + factor * (h1 - a1);
                c[2] = a2 + factor * (h2 - a2);
            }
        }
    }

    /// Start anchors (`points[::4]`).
    pub fn start_anchors(&self, id: MobjectId) -> Vec<Vec3> {
        self.node(id)
            .points
            .iter()
            .step_by(NPPCC)
            .copied()
            .collect()
    }

    /// End anchors (`points[3::4]`).
    pub fn end_anchors(&self, id: MobjectId) -> Vec<Vec3> {
        self.node(id)
            .points
            .iter()
            .skip(NPPCC - 1)
            .step_by(NPPCC)
            .copied()
            .collect()
    }

    /// All anchors in path order: `s0, e0, s1, e1, ...` (`get_anchors`).
    pub fn anchors(&self, id: MobjectId) -> Vec<Vec3> {
        let p = &self.node(id).points;
        if p.len() == 1 {
            return p.clone();
        }
        self.start_anchors(id)
            .into_iter()
            .zip(self.end_anchors(id))
            .flat_map(|(s, e)| [s, e])
            .collect()
    }

    /// True when the point count is `1 mod 4`, i.e. a new subpath was started
    /// (`has_new_path_started`).
    pub fn has_new_path_started(&self, id: MobjectId) -> bool {
        self.node(id).points.len() % NPPCC == 1
    }

    /// Whether the first and last point coincide (`is_closed`).
    pub fn is_closed(&self, id: MobjectId) -> bool {
        let n = self.node(id);
        match (n.points.first(), n.points.last()) {
            (Some(a), Some(b)) => allclose(*a, *b, n.tolerance),
            _ => false,
        }
    }

    /// Start a new subpath at `point` (`start_new_path`).
    pub fn start_new_path(&mut self, id: MobjectId, point: Vec3) {
        let n = self.node(id).points.len();
        if n % NPPCC != 0 {
            let last_anchor = self.start_anchors(id).last().copied().unwrap_or(point);
            let mut add = vec![last_anchor; NPPCC - n % NPPCC];
            add.push(point);
            self.append_points(id, &add);
        } else {
            self.append_points(id, &[point]);
        }
    }

    /// Add a cubic curve to the current path.
    ///
    /// # Errors
    /// [`RnimError::NoPoints`] if the path is empty.
    pub fn add_cubic_bezier_curve_to(
        &mut self,
        id: MobjectId,
        h1: Vec3,
        h2: Vec3,
        anchor: Vec3,
    ) -> Result<()> {
        let last = self.get_end(id)?;
        if self.has_new_path_started(id) {
            self.append_points(id, &[h1, h2, anchor]);
        } else {
            self.append_points(id, &[last, h1, h2, anchor]);
        }
        Ok(())
    }

    /// Add a quadratic curve (converted to cubic).
    ///
    /// # Errors
    /// [`RnimError::NoPoints`] if the path is empty.
    pub fn add_quadratic_bezier_curve_to(
        &mut self,
        id: MobjectId,
        handle: Vec3,
        anchor: Vec3,
    ) -> Result<()> {
        let last = self.get_end(id)?;
        self.add_cubic_bezier_curve_to(
            id,
            last + 2.0 / 3.0 * (handle - last),
            anchor + 2.0 / 3.0 * (handle - anchor),
            anchor,
        )
    }

    /// Add a straight line segment (`add_line_to`).
    ///
    /// # Errors
    /// [`RnimError::NoPoints`] if the path is empty.
    pub fn add_line_to(&mut self, id: MobjectId, point: Vec3) -> Result<()> {
        let start = self.get_end(id)?;
        self.add_cubic_bezier_curve_to(
            id,
            interpolate(start, point, 1.0 / 3.0),
            interpolate(start, point, 2.0 / 3.0),
            point,
        )
    }

    /// Add straight segments through `points` (`add_points_as_corners`).
    ///
    /// # Errors
    /// [`RnimError::NoPoints`] if the path is empty.
    pub fn add_points_as_corners(&mut self, id: MobjectId, points: &[Vec3]) -> Result<()> {
        for &p in points {
            let start = self.get_end(id)?;
            let new_path = self.has_new_path_started(id);
            if new_path {
                if let Some(n) = self.node_mut_opt(id) {
                    n.points.pop();
                }
            }
            let t = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
            let seg: Vec<Vec3> = t.iter().map(|&t| interpolate(start, p, t)).collect();
            self.append_points(id, &seg);
        }
        Ok(())
    }

    /// Replace all points with straight segments between `points` (`set_points_as_corners`).
    pub fn set_points_as_corners(&mut self, id: MobjectId, points: &[Vec3]) {
        let mut out = Vec::with_capacity(points.len().saturating_sub(1) * NPPCC);
        for w in points.windows(2) {
            for t in [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0] {
                out.push(interpolate(w[0], w[1], t));
            }
        }
        self.set_points(id, out);
    }

    /// Set points to a smooth curve through `points` (`set_points_smoothly`).
    pub fn set_points_smoothly(&mut self, id: MobjectId, points: &[Vec3]) {
        self.set_points_as_corners(id, points);
        self.make_smooth(id);
    }

    /// Set explicit anchors/handles (`set_anchors_and_handles`).
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if the four lists differ in length.
    pub fn set_anchors_and_handles(
        &mut self,
        id: MobjectId,
        a1: &[Vec3],
        h1: &[Vec3],
        h2: &[Vec3],
        a2: &[Vec3],
    ) -> Result<()> {
        if a1.len() != h1.len() || a1.len() != h2.len() || a1.len() != a2.len() {
            return Err(RnimError::InvalidArgument(
                "anchors and handles must have equal lengths".into(),
            ));
        }
        let mut out = Vec::with_capacity(a1.len() * NPPCC);
        for i in 0..a1.len() {
            out.extend([a1[i], h1[i], h2[i], a2[i]]);
        }
        self.set_points(id, out);
        Ok(())
    }

    /// Subpaths: runs of curves split where consecutive curves are not connected
    /// (`get_subpaths`).
    pub fn subpaths(&self, id: MobjectId) -> Vec<Vec<Vec3>> {
        let n = self.node(id);
        let p = &n.points;
        let mut idx = vec![0usize];
        let mut i = NPPCC;
        while i < p.len() {
            if !allclose(p[i - 1], p[i], n.tolerance) {
                idx.push(i);
            }
            i += NPPCC;
        }
        idx.push(p.len());
        idx.windows(2)
            .filter(|w| w[1] - w[0] >= NPPCC)
            .map(|w| p[w[0]..w[1]].to_vec())
            .collect()
    }

    /// Smooth (`smooth = true`) or jagged anchor mode for the whole family
    /// (`change_anchor_mode`).
    pub fn change_anchor_mode(&mut self, id: MobjectId, smooth: bool) {
        for m in self.family_members_with_points(id) {
            let subpaths = self.subpaths(m);
            self.clear_points(m);
            for sp in subpaths {
                let mut anchors: Vec<Vec3> = sp.iter().step_by(NPPCC).copied().collect();
                anchors.push(*sp.last().unwrap_or(&Vec3::ZERO));
                let (h1, h2) = if smooth {
                    get_smooth_cubic_bezier_handle_points(&anchors)
                } else {
                    let a1 = &anchors[..anchors.len() - 1];
                    let a2 = &anchors[1..];
                    (
                        a1.iter()
                            .zip(a2)
                            .map(|(a, b)| interpolate(*a, *b, 1.0 / 3.0))
                            .collect(),
                        a1.iter()
                            .zip(a2)
                            .map(|(a, b)| interpolate(*a, *b, 2.0 / 3.0))
                            .collect(),
                    )
                };
                let mut new_sp = sp.clone();
                for (k, (a, b)) in h1.iter().zip(h2.iter()).enumerate() {
                    new_sp[k * NPPCC + 1] = *a;
                    new_sp[k * NPPCC + 2] = *b;
                }
                self.append_points(m, &new_sp);
            }
        }
    }

    /// Make the family smooth.
    pub fn make_smooth(&mut self, id: MobjectId) {
        self.change_anchor_mode(id, true);
    }

    /// Make the family jagged (straight handles).
    pub fn make_jagged(&mut self, id: MobjectId) {
        self.change_anchor_mode(id, false);
    }

    /// Close the last subpath with a line if it is open (`close_path`).
    pub fn close_path(&mut self, id: MobjectId) {
        if !self.is_closed(id) {
            if let Some(first) = self.subpaths(id).last().and_then(|s| s.first().copied()) {
                let _ = self.add_line_to(id, first);
            }
        }
    }

    /// Approximate length of each curve (10-sample polyline, like Manim's default).
    pub fn curve_lengths(&self, id: MobjectId) -> Vec<f64> {
        (0..self.num_curves(id))
            .map(|n| {
                let pts: Vec<Vec3> = (0..10)
                    .map(|i| self.nth_curve_point(id, n, i as f64 / 9.0))
                    .collect();
                pts.windows(2).map(|w| (w[1] - w[0]).length()).sum()
            })
            .collect()
    }

    /// Approximate arc length of the path (`get_arc_length`).
    pub fn arc_length(&self, id: MobjectId) -> f64 {
        self.curve_lengths(id).iter().sum()
    }

    /// Point at a given proportion of the arc length (`point_from_proportion`).
    ///
    /// # Errors
    /// [`RnimError::OutOfRange`] unless `0 <= alpha <= 1`; [`RnimError::NoPoints`] if empty.
    pub fn point_from_proportion(&self, id: MobjectId, alpha: f64) -> Result<Vec3> {
        if !(0.0..=1.0).contains(&alpha) {
            return Err(RnimError::OutOfRange {
                name: "alpha",
                value: alpha,
                expected: "between 0 and 1",
            });
        }
        let end = self.get_end(id)?;
        if alpha == 1.0 {
            return Ok(end);
        }
        let lengths = self.curve_lengths(id);
        let target = alpha * lengths.iter().sum::<f64>();
        let mut current = 0.0;
        for (n, &len) in lengths.iter().enumerate() {
            if current + len >= target {
                let residue = if len != 0.0 {
                    (target - current) / len
                } else {
                    0.0
                };
                return Ok(self.nth_curve_point(id, n, residue));
            }
            current += len;
        }
        Ok(end)
    }

    /// Proportion of arc length of the point on the path closest to `point`
    /// (`proportion_from_point`).
    pub fn proportion_from_point(&self, id: MobjectId, point: Vec3) -> f64 {
        let lengths = self.curve_lengths(id);
        let total: f64 = lengths.iter().sum();
        if total == 0.0 {
            return 0.0;
        }
        let mut best = (f64::INFINITY, 0.0);
        let mut acc = 0.0;
        for (n, &len) in lengths.iter().enumerate() {
            for i in 0..=100 {
                let t = i as f64 / 100.0;
                let d = (self.nth_curve_point(id, n, t) - point).length();
                if d < best.0 {
                    best = (d, (acc + t * len) / total);
                }
            }
            acc += len;
        }
        best.1
    }

    /// Make `id`'s points the portion `[a, b]` (by curve index, not arc length) of `src`'s
    /// (`pointwise_become_partial`). `id` may equal `src`.
    pub fn pointwise_become_partial(&mut self, id: MobjectId, src: MobjectId, a: f64, b: f64) {
        let sp = self.node(src).points.clone();
        if a <= 0.0 && b >= 1.0 {
            self.set_points(id, sp);
            return;
        }
        let nc = sp.len() / NPPCC;
        if nc == 0 {
            return;
        }
        let (li, lr) = integer_interpolate(0.0, nc as f64, a);
        let (ui, ur) = integer_interpolate(0.0, nc as f64, b);
        let (li, ui) = (li as usize, ui as usize);
        let curve = |i: usize| &sp[NPPCC * i..NPPCC * (i + 1)];
        let pts = if li == ui {
            partial_bezier_points(curve(li), lr, ur)
        } else {
            let mut v = partial_bezier_points(curve(li), lr, 1.0);
            v.extend_from_slice(&sp[NPPCC * (li + 1)..NPPCC * ui]);
            v.extend(partial_bezier_points(curve(ui), 0.0, ur));
            v
        };
        self.set_points(id, pts);
    }

    /// Insert `n` extra curves (`insert_n_curves`).
    pub fn insert_n_curves(&mut self, id: MobjectId, n: usize) {
        let pts = self.node(id).points.clone();
        let tail = if self.has_new_path_started(id) {
            pts.last().copied()
        } else {
            None
        };
        let mut new = insert_n_curves_to_point_list(n, &pts);
        if let Some(t) = tail {
            new.push(t);
        }
        self.set_points(id, new);
    }

    /// Make `id` and `other` have the same number of curves per subpath so they can be
    /// interpolated (`VMobject.align_points`).
    pub fn align_points(&mut self, id: MobjectId, other: MobjectId) {
        self.align_rgbas(id, other);
        if self.node(id).points.len() == self.node(other).points.len() {
            return;
        }
        for m in [id, other] {
            if self.node(m).points.is_empty() {
                let c = self.get_center(m);
                self.start_new_path(m, c);
            }
            if self.has_new_path_started(m) {
                if let Some(last) = self.node(m).points.last().copied() {
                    let _ = self.add_line_to(m, last);
                }
            }
        }
        let (s1, s2) = (self.subpaths(id), self.subpaths(other));
        let n_sub = s1.len().max(s2.len());
        let tol = self.node(id).tolerance;
        let nth = |list: &Vec<Vec<Vec3>>, n: usize| -> Vec<Vec3> {
            if n >= list.len() {
                let last = *list.last().and_then(|p| p.last()).unwrap_or(&Vec3::ZERO);
                return vec![last; NPPCC];
            }
            let mut path = list[n].clone();
            while path.len() > NPPCC {
                let tail = &path[path.len() - NPPCC..];
                let prev = path[path.len() - NPPCC - 1];
                if tail.iter().all(|p| allclose(*p, prev, tol)) {
                    path.truncate(path.len() - NPPCC);
                } else {
                    break;
                }
            }
            path
        };
        let (mut p1, mut p2) = (Vec::new(), Vec::new());
        for n in 0..n_sub {
            let (a, b) = (nth(&s1, n), nth(&s2, n));
            let d1 = b.len().saturating_sub(a.len()) / NPPCC;
            let d2 = a.len().saturating_sub(b.len()) / NPPCC;
            p1.extend(insert_n_curves_to_point_list(d1, &a));
            p2.extend(insert_n_curves_to_point_list(d2, &b));
        }
        self.set_points(id, p1);
        self.set_points(other, p2);
    }

    /// Stretch color lists of `id` and `other` to equal length (`align_rgbas`).
    pub fn align_rgbas(&mut self, id: MobjectId, other: MobjectId) {
        let (mut a, mut b) = (self.node(id).style.clone(), self.node(other).style.clone());
        macro_rules! eq {
            ($f:ident) => {
                let n = a.$f.len().max(b.$f.len());
                a.$f = stretch_array_to_length(&a.$f, n);
                b.$f = stretch_array_to_length(&b.$f, n);
            };
        }
        eq!(fill);
        eq!(stroke);
        eq!(background_stroke);
        if let Some(n) = self.node_mut_opt(id) {
            n.style = a;
        }
        if let Some(n) = self.node_mut_opt(other) {
            n.style = b;
        }
    }

    /// New VMobject (copy of `id` without children) holding the `[a, b]` part
    /// (`get_subcurve`, open-path case).
    ///
    /// # Errors
    /// [`RnimError::UnknownMobject`] for dead ids.
    pub fn get_subcurve(&mut self, id: MobjectId, a: f64, b: f64) -> Result<MobjectId> {
        let mut node = self.get(id)?.clone();
        node.children.clear();
        let new = self.insert(node);
        self.pointwise_become_partial(new, id, a, b);
        Ok(new)
    }
}
