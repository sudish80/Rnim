//! [`Mobject`]: the chainable builder used to construct and style mobjects before adding
//! them to a scene.

use crate::group_ops::GridOptions;
use crate::node::{MobjectKind, Node};
use crate::spatial::About;
use crate::tree::{MobjectId, MobjectTree};
use rnim_core::color::ManimColor;
use rnim_core::constants::*;
use rnim_core::error::Result;
use rnim_core::{Mat3, Vec3};

/// A mobject under construction: a private [`MobjectTree`] plus its root id.
///
/// Every method consumes and returns `self`, so calls chain like Manim's fluent API:
///
/// ```
/// use rnim_mobject::prelude::*;
/// let s = Square::new().scale(0.5).rotate(PI / 4.0).set_color(RED).shift(UP);
/// assert!((s.get_center().y - 1.0).abs() < 1e-9);
/// ```
#[derive(Clone, Debug)]
pub struct Mobject {
    /// Private arena containing the mobject family.
    pub tree: MobjectTree,
    /// Root of the family.
    pub root: MobjectId,
}

impl Mobject {
    /// Build from a single node.
    pub fn from_node(node: Node) -> Self {
        let mut tree = MobjectTree::new();
        let root = tree.insert(node);
        Mobject { tree, root }
    }

    /// Empty plain `Mobject`.
    pub fn empty() -> Self {
        Self::from_node(Node::new(MobjectKind::Mobject, "Mobject"))
    }

    /// Empty `VMobject` ready for path building.
    pub fn vmobject() -> Self {
        Self::from_node(Node::new(MobjectKind::VMobject, "VMobject"))
    }

    /// `Group` of mobjects (any kinds).
    pub fn group(items: Vec<Mobject>) -> Self {
        Self::grouped(MobjectKind::Group, "Group", items)
    }

    /// `VGroup` of vectorized mobjects.
    pub fn vgroup(items: Vec<Mobject>) -> Self {
        Self::grouped(MobjectKind::VGroup, "VGroup", items)
    }

    /// `VDict` from `(key, mobject)` pairs.
    pub fn vdict(items: Vec<(String, Mobject)>) -> Self {
        let (keys, mobs): (Vec<_>, Vec<_>) = items.into_iter().unzip();
        let mut g = Self::grouped(MobjectKind::VDict, "VDict", mobs);
        if let Some(n) = g.tree.node_mut_opt(g.root) {
            n.keys = keys;
        }
        g
    }

    /// `VectorizedPoint` at `location` (invisible).
    pub fn vectorized_point(location: Vec3) -> Self {
        let mut n = Node::new(MobjectKind::VectorizedPoint, "VectorizedPoint");
        n.points = vec![location];
        n.style.stroke_width = 0.0;
        n.style.stroke = vec![rnim_core::color::manim_colors::BLACK];
        n.style.fill = vec![rnim_core::color::manim_colors::BLACK.opacity(0.0)];
        Self::from_node(n)
    }

    fn grouped(kind: MobjectKind, name: &'static str, items: Vec<Mobject>) -> Self {
        let mut m = Self::from_node(Node::new(kind, name));
        for it in items {
            m = m.add(it);
        }
        m
    }

    /// Add `child` as a submobject (copying its family into this builder).
    pub fn add(mut self, child: Mobject) -> Self {
        if let Ok(id) = self.tree.graft(&child.tree, child.root) {
            let _ = self.tree.add(self.root, id);
        }
        self
    }

    /// Submobject `i` as a standalone builder (copy).
    pub fn submobject(&self, i: usize) -> Option<Mobject> {
        let id = *self.tree.children(self.root).get(i)?;
        let mut tree = MobjectTree::new();
        let root = tree.graft(&self.tree, id).ok()?;
        Some(Mobject { tree, root })
    }

    /// Number of direct submobjects.
    pub fn len(&self) -> usize {
        self.tree.children(self.root).len()
    }

    /// True if there are no submobjects.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Kind of the root node.
    pub fn kind(&self) -> MobjectKind {
        self.tree.node(self.root).kind
    }

    /// Class name of the root node (e.g. `"Circle"`).
    pub fn name(&self) -> &'static str {
        self.tree.node(self.root).name
    }

    /// Points of the root node.
    pub fn points(&self) -> &[Vec3] {
        self.tree.points(self.root)
    }

    // ---- getters ---------------------------------------------------------------------
    /// Center of the bounding box.
    pub fn get_center(&self) -> Vec3 {
        self.tree.get_center(self.root)
    }
    /// Top edge center.
    pub fn get_top(&self) -> Vec3 {
        self.tree.get_top(self.root)
    }
    /// Bottom edge center.
    pub fn get_bottom(&self) -> Vec3 {
        self.tree.get_bottom(self.root)
    }
    /// Left edge center.
    pub fn get_left(&self) -> Vec3 {
        self.tree.get_left(self.root)
    }
    /// Right edge center.
    pub fn get_right(&self) -> Vec3 {
        self.tree.get_right(self.root)
    }
    /// Critical point in `direction`.
    pub fn get_critical_point(&self, direction: Vec3) -> Vec3 {
        self.tree.get_critical_point(self.root, direction)
    }
    /// Corner in `direction`.
    pub fn get_corner(&self, direction: Vec3) -> Vec3 {
        self.tree.get_critical_point(self.root, direction)
    }
    /// Edge center in `direction`.
    pub fn get_edge_center(&self, direction: Vec3) -> Vec3 {
        self.tree.get_critical_point(self.root, direction)
    }
    /// Width.
    pub fn get_width(&self) -> f64 {
        self.tree.get_width(self.root)
    }
    /// Height.
    pub fn get_height(&self) -> f64 {
        self.tree.get_height(self.root)
    }
    /// Depth.
    pub fn get_depth(&self) -> f64 {
        self.tree.get_depth(self.root)
    }
    /// x of the center.
    pub fn get_x(&self) -> f64 {
        self.tree.get_x(self.root, ORIGIN)
    }
    /// y of the center.
    pub fn get_y(&self) -> f64 {
        self.tree.get_y(self.root, ORIGIN)
    }
    /// z of the center.
    pub fn get_z(&self) -> f64 {
        self.tree.get_z(self.root, ORIGIN)
    }
    /// First point.
    ///
    /// # Errors
    /// [`rnim_core::error::RnimError::NoPoints`] if empty.
    pub fn get_start(&self) -> Result<Vec3> {
        self.tree.get_start(self.root)
    }
    /// Last point.
    ///
    /// # Errors
    /// [`rnim_core::error::RnimError::NoPoints`] if empty.
    pub fn get_end(&self) -> Result<Vec3> {
        self.tree.get_end(self.root)
    }
    /// Point at a proportion of the arc length.
    ///
    /// # Errors
    /// See [`MobjectTree::point_from_proportion`].
    pub fn point_from_proportion(&self, alpha: f64) -> Result<Vec3> {
        self.tree.point_from_proportion(self.root, alpha)
    }
    /// Current color (`get_color`).
    pub fn get_color(&self) -> ManimColor {
        self.tree.get_color(self.root)
    }
    /// Fill opacity.
    pub fn get_fill_opacity(&self) -> f64 {
        self.tree.get_fill_opacity(self.root)
    }
    /// Stroke width.
    pub fn get_stroke_width(&self) -> f64 {
        self.tree.get_stroke_width(self.root)
    }

    // ---- spatial ---------------------------------------------------------------------
    /// Translate by `v`.
    pub fn shift(mut self, v: Vec3) -> Self {
        self.tree.shift(self.root, v);
        self
    }
    /// Move so the center is at `p`.
    pub fn move_to(mut self, p: Vec3) -> Self {
        self.tree.move_to(self.root, p, ORIGIN, Vec3::ONE);
        self
    }
    /// Move so the critical point `aligned_edge` is at `p`.
    pub fn move_to_aligned(mut self, p: Vec3, aligned_edge: Vec3) -> Self {
        self.tree.move_to(self.root, p, aligned_edge, Vec3::ONE);
        self
    }
    /// Move to the center of `other`.
    pub fn move_to_mobject(mut self, other: &Mobject) -> Self {
        let p = other.get_center();
        self.tree.move_to(self.root, p, ORIGIN, Vec3::ONE);
        self
    }
    /// Place next to `other` in `direction` with `buff` (aligned at centers).
    pub fn next_to(self, other: &Mobject, direction: Vec3, buff: f64) -> Self {
        self.next_to_aligned(other, direction, buff, ORIGIN)
    }
    /// [`Mobject::next_to`] with `aligned_edge`.
    pub fn next_to_aligned(
        mut self,
        other: &Mobject,
        direction: Vec3,
        buff: f64,
        aligned_edge: Vec3,
    ) -> Self {
        let target = other.get_critical_point(aligned_edge + direction);
        self.tree
            .next_to_point(self.root, target, direction, buff, aligned_edge, Vec3::ONE);
        self
    }
    /// Place next to a point.
    pub fn next_to_point(mut self, p: Vec3, direction: Vec3, buff: f64) -> Self {
        self.tree
            .next_to_point(self.root, p, direction, buff, ORIGIN, Vec3::ONE);
        self
    }
    /// Align the edge in `direction` with `other`'s.
    pub fn align_to(mut self, other: &Mobject, direction: Vec3) -> Self {
        let p = other.get_critical_point(direction);
        self.tree.align_to_point(self.root, p, direction);
        self
    }
    /// Align the edge in `direction` with a point.
    pub fn align_to_point(mut self, p: Vec3, direction: Vec3) -> Self {
        self.tree.align_to_point(self.root, p, direction);
        self
    }
    /// Move to a frame edge with the default buffer.
    pub fn to_edge(self, edge: Vec3) -> Self {
        self.to_edge_buff(edge, DEFAULT_MOBJECT_TO_EDGE_BUFFER)
    }
    /// Move to a frame edge with a given buffer.
    pub fn to_edge_buff(mut self, edge: Vec3, buff: f64) -> Self {
        self.tree.to_edge(self.root, edge, buff);
        self
    }
    /// Move to a frame corner with the default buffer.
    pub fn to_corner(self, corner: Vec3) -> Self {
        self.to_edge_buff(corner, DEFAULT_MOBJECT_TO_EDGE_BUFFER)
    }
    /// Scale uniformly about the center.
    pub fn scale(mut self, factor: f64) -> Self {
        self.tree.scale(self.root, factor, About::default());
        self
    }
    /// Scale uniformly about `about`.
    pub fn scale_about(mut self, factor: f64, about: About) -> Self {
        self.tree.scale(self.root, factor, about);
        self
    }
    /// Stretch along `dim`.
    pub fn stretch(mut self, factor: f64, dim: usize) -> Self {
        self.tree.stretch(self.root, factor, dim, About::default());
        self
    }
    /// Rotate about `OUT` through the center.
    pub fn rotate(self, angle: f64) -> Self {
        self.rotate_about(angle, OUT, About::default())
    }
    /// Rotate about `axis` through `about`.
    pub fn rotate_about(mut self, angle: f64, axis: Vec3, about: About) -> Self {
        self.tree.rotate(self.root, angle, axis, about);
        self
    }
    /// Flip about `axis` (default `UP`).
    pub fn flip(mut self, axis: Vec3) -> Self {
        self.tree.flip(self.root, axis, About::default());
        self
    }
    /// Scale to the given width.
    pub fn set_width(mut self, w: f64) -> Self {
        self.tree.scale_to_fit_width(self.root, w);
        self
    }
    /// Scale to the given height.
    pub fn set_height(mut self, h: f64) -> Self {
        self.tree.scale_to_fit_height(self.root, h);
        self
    }
    /// Scale to the given depth.
    pub fn scale_to_fit_depth(mut self, d: f64) -> Self {
        self.tree.scale_to_fit_depth(self.root, d);
        self
    }
    /// Stretch to the given width.
    pub fn stretch_to_fit_width(mut self, w: f64) -> Self {
        self.tree.stretch_to_fit_width(self.root, w);
        self
    }
    /// Stretch to the given height.
    pub fn stretch_to_fit_height(mut self, h: f64) -> Self {
        self.tree.stretch_to_fit_height(self.root, h);
        self
    }
    /// Stretch to the given depth.
    pub fn stretch_to_fit_depth(mut self, d: f64) -> Self {
        self.tree.stretch_to_fit_depth(self.root, d);
        self
    }
    /// Center at the origin.
    pub fn center(mut self) -> Self {
        self.tree.center(self.root);
        self
    }
    /// Apply a point function about the origin.
    pub fn apply_function(mut self, f: impl Fn(Vec3) -> Vec3) -> Self {
        self.tree.apply_function(self.root, f, About::default());
        self
    }
    /// Apply a matrix about the origin.
    pub fn apply_matrix(mut self, m: Mat3) -> Self {
        self.tree.apply_matrix(self.root, m, None);
        self
    }
    /// Arrange submobjects in a line along `direction`.
    pub fn arrange(mut self, direction: Vec3, buff: f64) -> Self {
        self.tree.arrange(self.root, direction, buff, true, ORIGIN);
        self
    }
    /// Arrange submobjects on a grid.
    ///
    /// # Errors
    /// See [`MobjectTree::arrange_in_grid`].
    pub fn arrange_in_grid(mut self, opts: &GridOptions) -> Result<Self> {
        self.tree.arrange_in_grid(self.root, opts)?;
        Ok(self)
    }
    /// Scale and move to cover `other` (`replace`).
    ///
    /// # Errors
    /// [`rnim_core::error::RnimError::NoPoints`] if `other` is empty.
    pub fn replace(mut self, other: &Mobject, dim_to_match: usize, stretch: bool) -> Result<Self> {
        let tmp = self.tree.graft(&other.tree, other.root)?;
        let r = self.tree.replace(self.root, tmp, dim_to_match, stretch);
        self.tree.delete_family(tmp);
        r.map(|_| self)
    }

    // ---- style -----------------------------------------------------------------------
    /// Set fill color and opacity (family).
    pub fn set_fill(mut self, color: ManimColor, opacity: f64) -> Self {
        self.tree
            .set_fill(self.root, Some(color), Some(opacity), true);
        self
    }
    /// Set fill color only.
    pub fn set_fill_color(mut self, color: ManimColor) -> Self {
        self.tree.set_fill(self.root, Some(color), None, true);
        self
    }
    /// Set fill opacity only.
    pub fn set_fill_opacity(mut self, opacity: f64) -> Self {
        self.tree.set_fill(self.root, None, Some(opacity), true);
        self
    }
    /// Set stroke color and width.
    pub fn set_stroke(mut self, color: ManimColor, width: f64) -> Self {
        self.tree
            .set_stroke(self.root, Some(color), Some(width), None, false, true);
        self
    }
    /// Set stroke width only.
    pub fn set_stroke_width(mut self, width: f64) -> Self {
        self.tree
            .set_stroke(self.root, None, Some(width), None, false, true);
        self
    }
    /// Set stroke opacity only.
    pub fn set_stroke_opacity(mut self, opacity: f64) -> Self {
        self.tree
            .set_stroke(self.root, None, None, Some(opacity), false, true);
        self
    }
    /// Mark the mobject to be shaded by the 3D renderer (per-face lighting
    /// instead of a flat fill).
    pub fn shade_in_3d(mut self) -> Self {
        if let Ok(n) = self.tree.get_mut(self.root) {
            n.style.shade_in_3d = true;
        }
        self
    }
    /// Set the background stroke.
    pub fn set_background_stroke(mut self, color: ManimColor, width: f64) -> Self {
        self.tree
            .set_stroke(self.root, Some(color), Some(width), None, true, true);
        self
    }
    /// Set fill and stroke color.
    pub fn set_color(mut self, color: ManimColor) -> Self {
        self.tree.set_color(self.root, color, true);
        self
    }
    /// Set all opacities.
    pub fn set_opacity(mut self, opacity: f64) -> Self {
        self.tree.set_opacity(self.root, opacity, true);
        self
    }
    /// Fade (multiply opacities by `1 - darkness`).
    pub fn fade(mut self, darkness: f64) -> Self {
        self.tree.fade(self.root, darkness, true);
        self
    }
    /// Gradient over the members with points.
    pub fn set_color_by_gradient(mut self, colors: &[ManimColor]) -> Self {
        self.tree.set_color_by_gradient(self.root, colors);
        self
    }
    /// Gradient fill on this mobject (colors interpolated along `sheen_direction`).
    pub fn set_fill_gradient(mut self, colors: &[ManimColor]) -> Self {
        self.tree.set_fill_colors(self.root, colors, None, true);
        self
    }
    /// Sheen.
    pub fn set_sheen(mut self, factor: f64, direction: Vec3) -> Self {
        self.tree
            .set_sheen(self.root, factor, Some(direction), true);
        self
    }
    /// Z index (family).
    pub fn set_z_index(mut self, z: i32) -> Self {
        self.tree.set_z_index(self.root, z, true);
        self
    }
    /// Copy the style of `other`.
    pub fn match_style(mut self, other: &Mobject) -> Self {
        let s = other.tree.style(other.root);
        self.tree.set_style_value(self.root, &s, false);
        self
    }
    /// Match the color of `other`.
    pub fn match_color(mut self, other: &Mobject) -> Self {
        let c = other.get_color();
        self.tree.set_color(self.root, c, true);
        self
    }
    /// Match the width of `other` (scaling).
    pub fn match_width(mut self, other: &Mobject) -> Self {
        self.tree.scale_to_fit_width(self.root, other.get_width());
        self
    }
    /// Match the height of `other` (scaling).
    pub fn match_height(mut self, other: &Mobject) -> Self {
        self.tree.scale_to_fit_height(self.root, other.get_height());
        self
    }
    /// Match the x coordinate of `other`'s center.
    pub fn match_x(mut self, other: &Mobject) -> Self {
        self.tree.set_coord(self.root, other.get_x(), 0, ORIGIN);
        self
    }
    /// Match the y coordinate of `other`'s center.
    pub fn match_y(mut self, other: &Mobject) -> Self {
        self.tree.set_coord(self.root, other.get_y(), 1, ORIGIN);
        self
    }

    /// Reverse submobject order.
    pub fn invert(mut self) -> Self {
        self.tree.invert_submobjects(self.root, false);
        self
    }
}
