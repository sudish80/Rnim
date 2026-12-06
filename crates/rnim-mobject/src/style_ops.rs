//! Color and style operations (`set_color`, `set_fill`, `set_stroke`, `fade`, `match_style`, ...).

use crate::node::{CapStyle, JointType, Style};
use crate::tree::{MobjectId, MobjectTree};
use rnim_core::color::{color_gradient, interpolate_color, ManimColor};
use rnim_core::iterables::{make_even, stretch_array_to_length};
use rnim_core::Vec3;

/// `update_rgbas_array`: replace RGB and/or alpha of a color list, stretching lists to match.
fn update_colors(cur: &mut Vec<ManimColor>, color: Option<&[ManimColor]>, opacity: Option<f64>) {
    let n = cur.len().max(color.map_or(0, |c| c.len())).max(1);
    *cur = stretch_array_to_length(cur, n);
    if let Some(cols) = color {
        let cols = stretch_array_to_length(cols, n);
        for (c, new) in cur.iter_mut().zip(cols) {
            c.r = new.r;
            c.g = new.g;
            c.b = new.b;
        }
    }
    if let Some(o) = opacity {
        for c in cur.iter_mut() {
            c.a = o;
        }
    }
}

impl MobjectTree {
    fn style_members(&self, id: MobjectId, family: bool) -> Vec<MobjectId> {
        let v = if family { self.family(id) } else { vec![id] };
        v.into_iter()
            .filter(|&m| self.node(m).kind.is_vectorized())
            .collect()
    }

    /// Style of `id` (cloned).
    pub fn style(&self, id: MobjectId) -> Style {
        self.node(id).style.clone()
    }

    /// Replace the style of `id` (and optionally its family).
    pub fn set_style_value(&mut self, id: MobjectId, style: &Style, family: bool) {
        for m in self.style_members(id, family) {
            if let Some(n) = self.node_mut_opt(m) {
                n.style = style.clone();
            }
        }
    }

    /// Set fill color and/or opacity (`set_fill`).
    pub fn set_fill(
        &mut self,
        id: MobjectId,
        color: Option<ManimColor>,
        opacity: Option<f64>,
        family: bool,
    ) {
        self.set_fill_colors(id, color.as_slice(), opacity, family);
    }

    /// Set a list of fill colors (gradient when more than one).
    pub fn set_fill_colors(
        &mut self,
        id: MobjectId,
        colors: &[ManimColor],
        opacity: Option<f64>,
        family: bool,
    ) {
        for m in self.style_members(id, family) {
            if let Some(n) = self.node_mut_opt(m) {
                update_colors(
                    &mut n.style.fill,
                    if colors.is_empty() {
                        None
                    } else {
                        Some(colors)
                    },
                    opacity,
                );
            }
        }
    }

    /// Set stroke color, width and/or opacity (`set_stroke`); `background` targets the
    /// background stroke.
    pub fn set_stroke(
        &mut self,
        id: MobjectId,
        color: Option<ManimColor>,
        width: Option<f64>,
        opacity: Option<f64>,
        background: bool,
        family: bool,
    ) {
        for m in self.style_members(id, family) {
            if let Some(n) = self.node_mut_opt(m) {
                let (list, w) = if background {
                    (
                        &mut n.style.background_stroke,
                        &mut n.style.background_stroke_width,
                    )
                } else {
                    (&mut n.style.stroke, &mut n.style.stroke_width)
                };
                update_colors(list, color.as_ref().map(std::slice::from_ref), opacity);
                if let Some(width) = width {
                    *w = width;
                }
            }
        }
    }

    /// Set both fill and stroke color (`set_color`).
    pub fn set_color(&mut self, id: MobjectId, color: ManimColor, family: bool) {
        self.set_fill(id, Some(color), None, family);
        self.set_stroke(id, Some(color), None, None, false, family);
    }

    /// Set fill, stroke and background-stroke opacity (`set_opacity`).
    pub fn set_opacity(&mut self, id: MobjectId, opacity: f64, family: bool) {
        self.set_fill(id, None, Some(opacity), family);
        self.set_stroke(id, None, None, Some(opacity), false, family);
        self.set_stroke(id, None, None, Some(opacity), true, family);
    }

    /// Fade by multiplying opacities with `1 - darkness` (`fade`).
    pub fn fade(&mut self, id: MobjectId, darkness: f64, family: bool) {
        let factor = 1.0 - darkness;
        for m in self.style_members(id, family) {
            if let Some(n) = self.node_mut_opt(m) {
                for c in n
                    .style
                    .fill
                    .iter_mut()
                    .chain(n.style.stroke.iter_mut())
                    .chain(n.style.background_stroke.iter_mut())
                {
                    c.a *= factor;
                }
            }
        }
    }

    /// Current color: the stroke color if fully unfilled, else the fill color (`get_color`).
    pub fn get_color(&self, id: MobjectId) -> ManimColor {
        let s = &self.node(id).style;
        if s.fill.iter().all(|c| c.a == 0.0) {
            s.stroke.first().copied().unwrap_or_default()
        } else {
            s.fill.first().copied().unwrap_or_default()
        }
    }

    /// Fill color (first of the list).
    pub fn get_fill_color(&self, id: MobjectId) -> ManimColor {
        self.node(id)
            .style
            .fill
            .first()
            .copied()
            .unwrap_or_default()
    }
    /// Stroke color (first of the list).
    pub fn get_stroke_color(&self, id: MobjectId) -> ManimColor {
        self.node(id)
            .style
            .stroke
            .first()
            .copied()
            .unwrap_or_default()
    }
    /// Fill opacity.
    pub fn get_fill_opacity(&self, id: MobjectId) -> f64 {
        self.node(id).style.fill_opacity()
    }
    /// Stroke opacity.
    pub fn get_stroke_opacity(&self, id: MobjectId) -> f64 {
        self.node(id).style.stroke_opacity()
    }
    /// Stroke width.
    pub fn get_stroke_width(&self, id: MobjectId) -> f64 {
        self.node(id).style.stroke_width.max(0.0)
    }

    /// Interpolate the color of each family member that has points towards `color` (`fade_to`).
    pub fn fade_to(&mut self, id: MobjectId, color: ManimColor, alpha: f64, family: bool) {
        let members = if family { self.family(id) } else { vec![id] };
        for m in members {
            if !self.node(m).points.is_empty() {
                let c = interpolate_color(self.get_color(m), color, alpha);
                self.set_color(m, c, false);
            }
        }
    }

    /// Color the members with points by a gradient through `colors`
    /// (`set_submobject_colors_by_gradient` / `set_color_by_gradient`).
    pub fn set_color_by_gradient(&mut self, id: MobjectId, colors: &[ManimColor]) {
        match colors.len() {
            0 => {}
            1 => self.set_color(id, colors[0], true),
            _ => {
                let mobs = self.family_members_with_points(id);
                for (m, c) in mobs.iter().zip(color_gradient(colors, mobs.len())) {
                    self.set_color(*m, c, false);
                }
            }
        }
    }

    /// Set the sheen factor, and optionally direction (`set_sheen`).
    pub fn set_sheen(&mut self, id: MobjectId, factor: f64, direction: Option<Vec3>, family: bool) {
        for m in self.style_members(id, family) {
            if let Some(n) = self.node_mut_opt(m) {
                n.style.sheen_factor = factor;
                if let Some(d) = direction {
                    n.style.sheen_direction = d;
                }
            }
        }
    }

    /// Set the sheen direction (`set_sheen_direction`).
    pub fn set_sheen_direction(&mut self, id: MobjectId, direction: Vec3, family: bool) {
        for m in self.style_members(id, family) {
            if let Some(n) = self.node_mut_opt(m) {
                n.style.sheen_direction = direction;
            }
        }
    }

    /// Set cap and joint styles.
    pub fn set_cap_and_joint(
        &mut self,
        id: MobjectId,
        cap: Option<CapStyle>,
        joint: Option<JointType>,
        family: bool,
    ) {
        for m in self.style_members(id, family) {
            if let Some(n) = self.node_mut_opt(m) {
                if let Some(c) = cap {
                    n.style.cap_style = c;
                }
                if let Some(j) = joint {
                    n.style.joint_type = j;
                }
            }
        }
    }

    /// Set the z index (`set_z_index`).
    pub fn set_z_index(&mut self, id: MobjectId, z: i32, family: bool) {
        let members = if family { self.family(id) } else { vec![id] };
        for m in members {
            if let Some(n) = self.node_mut_opt(m) {
                n.z_index = z;
            }
        }
    }

    /// Copy the style of `src` onto `id`, pairing up submobjects (`match_style`).
    pub fn match_style(&mut self, id: MobjectId, src: MobjectId, family: bool) {
        let s = self.style(src);
        self.set_style_value(id, &s, false);
        if !family {
            return;
        }
        let a: Vec<MobjectId> = self.children(id).to_vec();
        let mut b: Vec<MobjectId> = self.children(src).to_vec();
        if a.is_empty() {
            return;
        }
        if b.is_empty() {
            b = vec![src];
        }
        let (a, b) = make_even(&a, &b);
        for (x, y) in a.into_iter().zip(b) {
            if x != y {
                self.match_style(x, y, true);
            }
        }
    }

    /// Match the color of `src` (`match_color`).
    pub fn match_color(&mut self, id: MobjectId, src: MobjectId) {
        let c = self.get_color(src);
        self.set_color(id, c, true);
    }
}
