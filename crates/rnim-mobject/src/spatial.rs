//! Spatial API: bounding boxes, critical points, shift/scale/rotate/stretch, alignment.
//!
//! Semantics follow `manim.mobject.mobject.Mobject` (Manim CE 0.19.1).

use crate::tree::{MobjectId, MobjectTree};
use rnim_core::constants::*;
use rnim_core::error::{Result, RnimError};
use rnim_core::space_ops::rotation_matrix;
use rnim_core::{Mat3, Vec3};

/// Where a transformation is applied around: an explicit point, or the critical point of the
/// mobject in a direction (`about_point` / `about_edge`). `Edge(ORIGIN)` is the center.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum About {
    /// Fixed point in space.
    Point(Vec3),
    /// Critical point of the mobject in the given direction.
    Edge(Vec3),
}

impl Default for About {
    fn default() -> Self {
        About::Edge(ORIGIN)
    }
}

fn comp(v: Vec3, dim: usize) -> f64 {
    match dim {
        0 => v.x,
        1 => v.y,
        _ => v.z,
    }
}

fn set_comp(v: &mut Vec3, dim: usize, x: f64) {
    match dim {
        0 => v.x = x,
        1 => v.y = x,
        _ => v.z = x,
    }
}

impl MobjectTree {
    /// Points of `id` and all its descendants (`get_all_points`).
    pub fn get_all_points(&self, id: MobjectId) -> Vec<Vec3> {
        self.family(id)
            .into_iter()
            .flat_map(|m| self.node(m).points.iter().copied())
            .collect()
    }

    /// Number of points of `id` itself.
    pub fn num_points(&self, id: MobjectId) -> usize {
        self.node(id).points.len()
    }

    /// Points that define the visual boundary: anchors of the family for vectorized mobjects,
    /// all points otherwise (`get_points_defining_boundary`).
    pub fn points_defining_boundary(&self, id: MobjectId) -> Vec<Vec3> {
        if self.node(id).kind.is_vectorized() {
            self.family(id)
                .into_iter()
                .flat_map(|m| self.anchors(m))
                .collect()
        } else {
            self.get_all_points(id)
        }
    }

    fn extremum(points: &[Vec3], dim: usize, key: f64) -> f64 {
        let vals = points.iter().map(|p| comp(*p, dim));
        let mn = vals.clone().fold(f64::INFINITY, f64::min);
        let mx = vals.fold(f64::NEG_INFINITY, f64::max);
        if key < 0.0 {
            mn
        } else if key == 0.0 {
            (mn + mx) / 2.0
        } else {
            mx
        }
    }

    /// Point on the bounding box in `direction` (`get_critical_point`): per axis, the min
    /// (`< 0`), middle (`== 0`) or max (`> 0`). Returns the origin when there are no points.
    ///
    /// ```
    /// use rnim_mobject::prelude::*;
    /// let sq = Square::new();
    /// let c = sq.get_critical_point(UR);
    /// assert!((c - Vec3::new(1.0, 1.0, 0.0)).length() < 1e-9);
    /// ```
    pub fn get_critical_point(&self, id: MobjectId, direction: Vec3) -> Vec3 {
        let pts = self.points_defining_boundary(id);
        if pts.is_empty() {
            return Vec3::ZERO;
        }
        Vec3::new(
            Self::extremum(&pts, 0, direction.x),
            Self::extremum(&pts, 1, direction.y),
            Self::extremum(&pts, 2, direction.z),
        )
    }

    /// Center of the bounding box.
    pub fn get_center(&self, id: MobjectId) -> Vec3 {
        self.get_critical_point(id, ORIGIN)
    }
    /// Top edge center.
    pub fn get_top(&self, id: MobjectId) -> Vec3 {
        self.get_critical_point(id, UP)
    }
    /// Bottom edge center.
    pub fn get_bottom(&self, id: MobjectId) -> Vec3 {
        self.get_critical_point(id, DOWN)
    }
    /// Left edge center.
    pub fn get_left(&self, id: MobjectId) -> Vec3 {
        self.get_critical_point(id, LEFT)
    }
    /// Right edge center.
    pub fn get_right(&self, id: MobjectId) -> Vec3 {
        self.get_critical_point(id, RIGHT)
    }
    /// Edge center in a direction (alias of `get_critical_point`).
    pub fn get_edge_center(&self, id: MobjectId, direction: Vec3) -> Vec3 {
        self.get_critical_point(id, direction)
    }
    /// Corner in a direction (alias of `get_critical_point`).
    pub fn get_corner(&self, id: MobjectId, direction: Vec3) -> Vec3 {
        self.get_critical_point(id, direction)
    }

    /// Boundary point furthest along `direction` (`get_boundary_point`).
    pub fn get_boundary_point(&self, id: MobjectId, direction: Vec3) -> Vec3 {
        self.points_defining_boundary(id)
            .into_iter()
            .max_by(|a, b| a.dot(direction).total_cmp(&b.dot(direction)))
            .unwrap_or(Vec3::ZERO)
    }

    /// Extent along `dim` (0, 1, 2) over all points of the family (`length_over_dim`).
    pub fn length_over_dim(&self, id: MobjectId, dim: usize) -> f64 {
        let pts = self.get_all_points(id);
        if pts.is_empty() {
            return 0.0;
        }
        let vals = pts.iter().map(|p| comp(*p, dim));
        vals.clone().fold(f64::NEG_INFINITY, f64::max) - vals.fold(f64::INFINITY, f64::min)
    }

    /// Width (x extent).
    pub fn get_width(&self, id: MobjectId) -> f64 {
        self.length_over_dim(id, 0)
    }
    /// Height (y extent).
    pub fn get_height(&self, id: MobjectId) -> f64 {
        self.length_over_dim(id, 1)
    }
    /// Depth (z extent).
    pub fn get_depth(&self, id: MobjectId) -> f64 {
        self.length_over_dim(id, 2)
    }

    /// Coordinate along `dim` at the critical point for `direction[dim]` (`get_coord`).
    pub fn get_coord(&self, id: MobjectId, dim: usize, direction: Vec3) -> f64 {
        comp(self.get_critical_point(id, direction * unit(dim)), dim)
    }
    /// `get_x`.
    pub fn get_x(&self, id: MobjectId, direction: Vec3) -> f64 {
        self.get_coord(id, 0, direction)
    }
    /// `get_y`.
    pub fn get_y(&self, id: MobjectId, direction: Vec3) -> f64 {
        self.get_coord(id, 1, direction)
    }
    /// `get_z`.
    pub fn get_z(&self, id: MobjectId, direction: Vec3) -> f64 {
        self.get_coord(id, 2, direction)
    }

    /// First point of the mobject.
    ///
    /// # Errors
    /// [`RnimError::NoPoints`] if empty.
    pub fn get_start(&self, id: MobjectId) -> Result<Vec3> {
        let n = self.node(id);
        if let Some(t) = &n.tipable {
            if t.delegate_endpoints {
                if let Some(&c) = n.children.first() {
                    return self.get_start(c);
                }
            }
            if let Some(tp) = t.start_tip.filter(|tp| n.children.contains(tp)) {
                return self.get_start(tp);
            }
        }
        n.points.first().copied().ok_or_else(|| self.no_points(id))
    }
    /// Last point of the mobject.
    ///
    /// # Errors
    /// [`RnimError::NoPoints`] if empty.
    pub fn get_end(&self, id: MobjectId) -> Result<Vec3> {
        let n = self.node(id);
        if let Some(t) = &n.tipable {
            if t.delegate_endpoints {
                if let Some(&c) = n.children.last() {
                    return self.get_end(c);
                }
            }
            if let Some(tp) = t.tip.filter(|tp| n.children.contains(tp)) {
                return self.get_start(tp);
            }
        }
        n.points.last().copied().ok_or_else(|| self.no_points(id))
    }

    pub(crate) fn no_points(&self, id: MobjectId) -> RnimError {
        RnimError::NoPoints {
            what: self.node(id).name.to_string(),
            hint: "add points first (e.g. start_new_path / set_points_as_corners) or query a family member that has points".into(),
        }
    }

    // ---- transformations ----------------------------------------------------------------

    /// Apply `f` to every point of the family around `about` (`apply_points_function_about_point`).
    pub fn apply_points_function_about(
        &mut self,
        id: MobjectId,
        mut f: impl FnMut(Vec3) -> Vec3,
        about: About,
    ) {
        let origin = match about {
            About::Point(p) => p,
            About::Edge(e) => self.get_critical_point(id, e),
        };
        for m in self.family_members_with_points(id) {
            if let Some(n) = self.node_mut_opt(m) {
                for p in &mut n.points {
                    *p = f(*p - origin) + origin;
                }
            }
        }
    }

    /// Translate the family by `v`.
    pub fn shift(&mut self, id: MobjectId, v: Vec3) {
        for m in self.family_members_with_points(id) {
            if let Some(n) = self.node_mut_opt(m) {
                for p in &mut n.points {
                    *p += v;
                }
            }
        }
    }

    /// Scale uniformly about `about` (default: center). For `Arrow`s, tips keep their size
    /// (`Arrow.scale` with `scale_tips = false`).
    pub fn scale(&mut self, id: MobjectId, factor: f64, about: About) {
        if self.is_arrow(id) {
            self.scale_arrow(id, factor, about);
        } else {
            self.scale_plain(id, factor, about);
        }
    }

    /// Plain family scaling, ignoring any arrow-tip handling.
    pub fn scale_plain(&mut self, id: MobjectId, factor: f64, about: About) {
        self.apply_points_function_about(id, |p| p * factor, about);
    }

    /// Stretch by `factor` along `dim` about `about`.
    pub fn stretch(&mut self, id: MobjectId, factor: f64, dim: usize, about: About) {
        self.apply_points_function_about(
            id,
            |mut p| {
                let c = comp(p, dim);
                set_comp(&mut p, dim, c * factor);
                p
            },
            about,
        );
    }

    /// Rotate by `angle` about `axis` around `about` (default: center).
    pub fn rotate(&mut self, id: MobjectId, angle: f64, axis: Vec3, about: About) {
        let r = rotation_matrix(angle, axis);
        self.apply_points_function_about(id, |p| r * p, about);
    }

    /// Rotate about the origin.
    pub fn rotate_about_origin(&mut self, id: MobjectId, angle: f64, axis: Vec3) {
        self.rotate(id, angle, axis, About::Point(ORIGIN));
    }

    /// Flip about `axis` (a rotation by `PI`).
    pub fn flip(&mut self, id: MobjectId, axis: Vec3, about: About) {
        self.rotate(id, TAU / 2.0, axis, about);
    }

    /// Apply a point function (`apply_function`); default about the origin.
    ///
    /// For vectorized mobjects this follows `VMobject.apply_function`: handle-to-anchor
    /// distances are shrunk by `pre_function_handle_to_anchor_scale_factor` (0.01) before the
    /// function runs and restored afterwards, so that curves map accurately; `about` is
    /// ignored (the function is always applied about the origin), as in Manim.
    pub fn apply_function(&mut self, id: MobjectId, f: impl Fn(Vec3) -> Vec3, about: About) {
        if self.node(id).kind.is_vectorized() {
            const FACTOR: f64 = 0.01;
            self.scale_handle_to_anchor_distances(id, FACTOR);
            self.apply_points_function_about(id, f, About::Point(ORIGIN));
            self.scale_handle_to_anchor_distances(id, 1.0 / FACTOR);
        } else {
            self.apply_points_function_about(id, f, About::Point(ORIGIN).or(about));
        }
    }

    /// Apply a 3x3 matrix to all points about the origin by default (`apply_matrix`).
    pub fn apply_matrix(&mut self, id: MobjectId, m: Mat3, about: Option<About>) {
        self.apply_points_function_about(id, |p| m * p, about.unwrap_or(About::Point(ORIGIN)));
    }

    /// Move to `point` so that the critical point in `aligned_edge` lands on it; `coor_mask`
    /// selects which axes move (`move_to`).
    pub fn move_to(&mut self, id: MobjectId, point: Vec3, aligned_edge: Vec3, coor_mask: Vec3) {
        let cur = self.get_critical_point(id, aligned_edge);
        self.shift(id, (point - cur) * coor_mask);
    }

    /// Move onto the critical point of another mobject of the same tree.
    pub fn move_to_mobject(&mut self, id: MobjectId, other: MobjectId, aligned_edge: Vec3) {
        let target = self.get_critical_point(other, aligned_edge);
        self.move_to(id, target, aligned_edge, Vec3::ONE);
    }

    /// Center at the origin.
    pub fn center(&mut self, id: MobjectId) {
        let c = self.get_center(id);
        self.shift(id, -c);
    }

    /// Place next to a point (`next_to` with a point target).
    pub fn next_to_point(
        &mut self,
        id: MobjectId,
        target: Vec3,
        direction: Vec3,
        buff: f64,
        aligned_edge: Vec3,
        coor_mask: Vec3,
    ) {
        let point_to_align = self.get_critical_point(id, aligned_edge - direction);
        self.shift(id, (target - point_to_align + buff * direction) * coor_mask);
    }

    /// Place next to another mobject of the same tree (`next_to`).
    ///
    /// ```
    /// use rnim_mobject::prelude::*;
    /// let a = Square::new();
    /// let b = Circle::new().next_to(&a, RIGHT, 0.25);
    /// assert!((b.get_left().x - (a.get_right().x + 0.25)).abs() < 1e-9);
    /// ```
    pub fn next_to(
        &mut self,
        id: MobjectId,
        other: MobjectId,
        direction: Vec3,
        buff: f64,
        aligned_edge: Vec3,
    ) {
        let target = self.get_critical_point(other, aligned_edge + direction);
        self.next_to_point(id, target, direction, buff, aligned_edge, Vec3::ONE);
    }

    /// Set the coordinate along `dim` of the critical point for `direction` (`set_coord`).
    pub fn set_coord(&mut self, id: MobjectId, value: f64, dim: usize, direction: Vec3) {
        let cur = self.get_coord(id, dim, direction);
        self.shift(id, unit(dim) * (value - cur));
    }

    /// Align the edge/corner in `direction` to `point` (`align_to` with a point).
    pub fn align_to_point(&mut self, id: MobjectId, point: Vec3, direction: Vec3) {
        for dim in 0..3 {
            if comp(direction, dim) != 0.0 {
                self.set_coord(id, comp(point, dim), dim, direction);
            }
        }
    }

    /// Align an edge with another mobject's edge (`align_to`).
    pub fn align_to(&mut self, id: MobjectId, other: MobjectId, direction: Vec3) {
        let p = self.get_critical_point(other, direction);
        self.align_to_point(id, p, direction);
    }

    /// Move to a frame edge/corner with a buffer, for a frame of the given half-extents
    /// (`align_on_border`).
    pub fn align_on_border(
        &mut self,
        id: MobjectId,
        direction: Vec3,
        buff: f64,
        x_radius: f64,
        y_radius: f64,
    ) {
        let target = Vec3::new(
            sign(direction.x) * x_radius,
            sign(direction.y) * y_radius,
            0.0,
        );
        let cur = self.get_critical_point(id, direction);
        let mut shift = target - cur - buff * direction;
        shift *= Vec3::new(
            sign(direction.x).abs(),
            sign(direction.y).abs(),
            sign(direction.z).abs(),
        );
        self.shift(id, shift);
    }

    /// Move to a frame edge using the default 16:9 frame (`to_edge`).
    pub fn to_edge(&mut self, id: MobjectId, edge: Vec3, buff: f64) {
        self.align_on_border(id, edge, buff, FRAME_X_RADIUS, FRAME_Y_RADIUS);
    }

    /// Move to a frame corner using the default 16:9 frame (`to_corner`).
    pub fn to_corner(&mut self, id: MobjectId, corner: Vec3, buff: f64) {
        self.align_on_border(id, corner, buff, FRAME_X_RADIUS, FRAME_Y_RADIUS);
    }

    /// Rescale so the extent along `dim` equals `length`; stretch only that axis if `stretch`
    /// (`rescale_to_fit`). Zero-size mobjects are left unchanged.
    pub fn rescale_to_fit(
        &mut self,
        id: MobjectId,
        length: f64,
        dim: usize,
        stretch: bool,
        about: About,
    ) {
        let old = self.length_over_dim(id, dim);
        if old == 0.0 {
            return;
        }
        if stretch {
            self.stretch(id, length / old, dim, about);
        } else {
            self.scale(id, length / old, about);
        }
    }

    /// `scale_to_fit_width` / `set_width`.
    pub fn scale_to_fit_width(&mut self, id: MobjectId, w: f64) {
        self.rescale_to_fit(id, w, 0, false, About::default());
    }
    /// `scale_to_fit_height` / `set_height`.
    pub fn scale_to_fit_height(&mut self, id: MobjectId, h: f64) {
        self.rescale_to_fit(id, h, 1, false, About::default());
    }
    /// `scale_to_fit_depth`.
    pub fn scale_to_fit_depth(&mut self, id: MobjectId, d: f64) {
        self.rescale_to_fit(id, d, 2, false, About::default());
    }
    /// `stretch_to_fit_width`.
    pub fn stretch_to_fit_width(&mut self, id: MobjectId, w: f64) {
        self.rescale_to_fit(id, w, 0, true, About::default());
    }
    /// `stretch_to_fit_height`.
    pub fn stretch_to_fit_height(&mut self, id: MobjectId, h: f64) {
        self.rescale_to_fit(id, h, 1, true, About::default());
    }
    /// `stretch_to_fit_depth`.
    pub fn stretch_to_fit_depth(&mut self, id: MobjectId, d: f64) {
        self.rescale_to_fit(id, d, 2, true, About::default());
    }

    /// Match the size of `other` along `dim` (`match_dim_size`).
    pub fn match_dim_size(&mut self, id: MobjectId, other: MobjectId, dim: usize, stretch: bool) {
        let l = self.length_over_dim(other, dim);
        self.rescale_to_fit(id, l, dim, stretch, About::default());
    }

    /// Match a coordinate of `other` (`match_coord`).
    pub fn match_coord(&mut self, id: MobjectId, other: MobjectId, dim: usize, direction: Vec3) {
        let v = self.get_coord(other, dim, direction);
        self.set_coord(id, v, dim, direction);
    }

    /// Scale and move so `id` covers `other` (`replace`).
    ///
    /// # Errors
    /// [`RnimError::NoPoints`] if `other` has no points anywhere in its family.
    pub fn replace(
        &mut self,
        id: MobjectId,
        other: MobjectId,
        dim_to_match: usize,
        stretch: bool,
    ) -> Result<()> {
        if self.get_all_points(other).is_empty() {
            return Err(self.no_points(other));
        }
        if stretch {
            let (w, h) = (self.get_width(other), self.get_height(other));
            self.stretch_to_fit_width(id, w);
            self.stretch_to_fit_height(id, h);
        } else {
            let l = self.length_over_dim(other, dim_to_match);
            self.rescale_to_fit(id, l, dim_to_match, false, About::default());
        }
        let d = self.get_center(other) - self.get_center(id);
        self.shift(id, d);
        Ok(())
    }

    /// Like [`MobjectTree::replace`] then grow by `buff` (`surround`).
    ///
    /// # Errors
    /// Same as [`MobjectTree::replace`].
    pub fn surround(
        &mut self,
        id: MobjectId,
        other: MobjectId,
        dim_to_match: usize,
        stretch: bool,
        buff: f64,
    ) -> Result<()> {
        self.replace(id, other, dim_to_match, stretch)?;
        let l = self.length_over_dim(other, dim_to_match);
        if l != 0.0 {
            self.scale(id, (l + buff) / l, About::default());
        }
        Ok(())
    }
}

impl About {
    fn or(self, other: About) -> About {
        // `apply_function`: default About::Point(ORIGIN) unless the caller passed a non-default.
        if other == About::default() {
            self
        } else {
            other
        }
    }
}

fn unit(dim: usize) -> Vec3 {
    match dim {
        0 => Vec3::X,
        1 => Vec3::Y,
        _ => Vec3::Z,
    }
}

fn sign(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x.signum()
    }
}

impl MobjectTree {
    /// Apply a complex function `z -> f(z)` to the xy-plane, keeping z
    /// (`apply_complex_function`).
    pub fn apply_complex_function(
        &mut self,
        id: MobjectId,
        f: impl Fn((f64, f64)) -> (f64, f64),
        about: About,
    ) {
        self.apply_function(
            id,
            |p| {
                let (re, im) = f((p.x, p.y));
                Vec3::new(re, im, p.z)
            },
            about,
        );
    }

    /// Mean of all points of the family (`get_center_of_mass`).
    pub fn get_center_of_mass(&self, id: MobjectId) -> Vec3 {
        let pts = self.get_all_points(id);
        if pts.is_empty() {
            return Vec3::ZERO;
        }
        pts.iter().copied().sum::<Vec3>() / pts.len() as f64
    }
}
