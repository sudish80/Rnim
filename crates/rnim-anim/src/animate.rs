//! The `.animate` builder (`Mobject.animate`): chain mobject operations and play them as an
//! animation from the current state to the resulting state.
//!
//! ```ignore
//! scene.play(square.animate().shift(RIGHT * 2.0).set_color(RED).run_time(2.0))?;
//! ```

use crate::anim::{Anim, Options};
use crate::transform::TransformB;
use rnim_core::color::ManimColor;
use rnim_core::constants::*;
use rnim_core::error::Result;
use rnim_core::paths::PathFunc;
use rnim_core::rate_functions::RateFunc;
use rnim_core::{Mat3, Vec3};
use rnim_mobject::{About, GridOptions, MobjectId, MobjectTree};
use rnim_scene::{Animation, Scene};
use std::sync::Arc;

type OpFn = Arc<dyn Fn(&mut MobjectTree, MobjectId)>;

/// Adds `.animate()` to mobject ids.
pub trait AnimateExt {
    /// Start an animation builder for this mobject.
    fn animate(self) -> Animate;
}

impl AnimateExt for MobjectId {
    fn animate(self) -> Animate {
        Animate {
            id: self,
            ops: Vec::new(),
            descs: Vec::new(),
            cacheable: true,
            opts: Options::default(),
            path: None,
            inner: None,
        }
    }
}

/// Builder returned by [`AnimateExt::animate`]; implements [`Animation`].
pub struct Animate {
    id: MobjectId,
    ops: Vec<OpFn>,
    descs: Vec<String>,
    cacheable: bool,
    opts: Options,
    path: Option<PathFunc>,
    inner: Option<Anim>,
}

impl Animate {
    fn op(mut self, desc: String, f: impl Fn(&mut MobjectTree, MobjectId) + 'static) -> Self {
        self.ops.push(Arc::new(f));
        self.descs.push(desc);
        self
    }

    /// Apply a custom operation to the target (disables caching of this animation).
    pub fn apply(mut self, f: impl Fn(&mut MobjectTree, MobjectId) + 'static) -> Self {
        self.cacheable = false;
        self.op("apply".into(), f)
    }

    // ---- animation options ---------------------------------------------------------------
    /// Set `run_time`.
    pub fn run_time(mut self, t: f64) -> Self {
        self.opts.run_time = t;
        self
    }
    /// Set the rate function.
    pub fn rate_func(mut self, f: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Self {
        self.opts.rate_func = RateFunc::new(f);
        self
    }
    /// Set `lag_ratio`.
    pub fn lag_ratio(mut self, l: f64) -> Self {
        self.opts.lag_ratio = l;
        self
    }
    /// Override the display name.
    pub fn name(mut self, n: &str) -> Self {
        self.opts.name = Some(n.to_string());
        self
    }
    /// Move points along arcs of `angle` (`path_arc`).
    pub fn path_arc(mut self, angle: f64) -> Self {
        self.path = Some(rnim_core::paths::path_along_arc(angle, OUT));
        self
    }
    /// Use a custom interpolation path.
    pub fn path_func(mut self, p: PathFunc) -> Self {
        self.path = Some(p);
        self
    }

    // ---- spatial ---------------------------------------------------------------------------
    /// `shift`.
    pub fn shift(self, v: Vec3) -> Self {
        self.op(format!("shift{v:?}"), move |t, m| t.shift(m, v))
    }
    /// `move_to(point)`.
    pub fn move_to(self, p: Vec3) -> Self {
        self.op(format!("move_to{p:?}"), move |t, m| {
            t.move_to(m, p, ORIGIN, Vec3::ONE)
        })
    }
    /// `move_to(other)`: center on another mobject (position read when the animation begins).
    pub fn move_to_mobject(self, other: MobjectId) -> Self {
        self.op(format!("move_to_mobject{other:?}"), move |t, m| {
            t.move_to_mobject(m, other, ORIGIN)
        })
    }
    /// `scale`.
    pub fn scale(self, f: f64) -> Self {
        self.op(format!("scale{f}"), move |t, m| {
            t.scale(m, f, About::default())
        })
    }
    /// `scale` about a point or edge.
    pub fn scale_about(self, f: f64, about: About) -> Self {
        self.op(format!("scale{f}{about:?}"), move |t, m| {
            t.scale(m, f, about)
        })
    }
    /// `stretch(factor, dim)`.
    pub fn stretch(self, f: f64, dim: usize) -> Self {
        self.op(format!("stretch{f},{dim}"), move |t, m| {
            t.stretch(m, f, dim, About::default())
        })
    }
    /// `rotate(angle)` about `OUT` through the center.
    pub fn rotate(self, angle: f64) -> Self {
        self.rotate_about(angle, OUT, About::default())
    }
    /// `rotate(angle, axis, about)`.
    pub fn rotate_about(self, angle: f64, axis: Vec3, about: About) -> Self {
        self.op(format!("rotate{angle},{axis:?},{about:?}"), move |t, m| {
            t.rotate(m, angle, axis, about)
        })
    }
    /// `flip(axis)`.
    pub fn flip(self, axis: Vec3) -> Self {
        self.op(format!("flip{axis:?}"), move |t, m| {
            t.flip(m, axis, About::default())
        })
    }
    /// `next_to(other, direction, buff)`.
    pub fn next_to(self, other: MobjectId, direction: Vec3, buff: f64) -> Self {
        self.op(
            format!("next_to{other:?},{direction:?},{buff}"),
            move |t, m| t.next_to(m, other, direction, buff, ORIGIN),
        )
    }
    /// `next_to(point, direction, buff)`.
    pub fn next_to_point(self, p: Vec3, direction: Vec3, buff: f64) -> Self {
        self.op(
            format!("next_to_point{p:?},{direction:?},{buff}"),
            move |t, m| t.next_to_point(m, p, direction, buff, ORIGIN, Vec3::ONE),
        )
    }
    /// `align_to(other, direction)`.
    pub fn align_to(self, other: MobjectId, direction: Vec3) -> Self {
        self.op(format!("align_to{other:?},{direction:?}"), move |t, m| {
            t.align_to(m, other, direction)
        })
    }
    /// `to_edge(edge)` with the default buffer.
    pub fn to_edge(self, edge: Vec3) -> Self {
        self.to_edge_buff(edge, DEFAULT_MOBJECT_TO_EDGE_BUFFER)
    }
    /// `to_edge(edge, buff)`.
    pub fn to_edge_buff(self, edge: Vec3, buff: f64) -> Self {
        self.op(format!("to_edge{edge:?},{buff}"), move |t, m| {
            t.to_edge(m, edge, buff)
        })
    }
    /// `to_corner(corner)` with the default buffer.
    pub fn to_corner(self, corner: Vec3) -> Self {
        self.to_edge_buff(corner, DEFAULT_MOBJECT_TO_EDGE_BUFFER)
    }
    /// `center()`.
    pub fn center(self) -> Self {
        self.op("center".into(), |t, m| t.center(m))
    }
    /// `set_width`.
    pub fn set_width(self, w: f64) -> Self {
        self.op(format!("set_width{w}"), move |t, m| {
            t.scale_to_fit_width(m, w)
        })
    }
    /// `set_height`.
    pub fn set_height(self, h: f64) -> Self {
        self.op(format!("set_height{h}"), move |t, m| {
            t.scale_to_fit_height(m, h)
        })
    }
    /// `stretch_to_fit_width`.
    pub fn stretch_to_fit_width(self, w: f64) -> Self {
        self.op(format!("stretch_to_fit_width{w}"), move |t, m| {
            t.stretch_to_fit_width(m, w)
        })
    }
    /// `stretch_to_fit_height`.
    pub fn stretch_to_fit_height(self, h: f64) -> Self {
        self.op(format!("stretch_to_fit_height{h}"), move |t, m| {
            t.stretch_to_fit_height(m, h)
        })
    }
    /// `apply_matrix` about the origin.
    pub fn apply_matrix(self, mat: Mat3) -> Self {
        self.op(format!("apply_matrix{mat:?}"), move |t, m| {
            t.apply_matrix(m, mat, None)
        })
    }
    /// `apply_function` about the origin (disables caching of this animation).
    pub fn apply_function(mut self, f: impl Fn(Vec3) -> Vec3 + 'static) -> Self {
        self.cacheable = false;
        self.op("apply_function".into(), move |t, m| {
            t.apply_function(m, &f, About::default())
        })
    }
    /// `arrange(direction, buff)`.
    pub fn arrange(self, direction: Vec3, buff: f64) -> Self {
        self.op(format!("arrange{direction:?},{buff}"), move |t, m| {
            t.arrange(m, direction, buff, true, ORIGIN)
        })
    }
    /// `arrange_in_grid(...)`.
    pub fn arrange_in_grid(self, opts: GridOptions) -> Self {
        self.op(format!("arrange_in_grid{opts:?}"), move |t, m| {
            let _ = t.arrange_in_grid(m, &opts);
        })
    }

    // ---- style -----------------------------------------------------------------------------
    /// `set_color`.
    pub fn set_color(self, c: ManimColor) -> Self {
        self.op(format!("set_color{:?}", c.to_rgba()), move |t, m| {
            t.set_color(m, c, true)
        })
    }
    /// `set_fill(color, opacity)`.
    pub fn set_fill(self, c: ManimColor, opacity: f64) -> Self {
        self.op(
            format!("set_fill{:?},{opacity}", c.to_rgba()),
            move |t, m| t.set_fill(m, Some(c), Some(opacity), true),
        )
    }
    /// `set_fill(color=...)` keeping opacity.
    pub fn set_fill_color(self, c: ManimColor) -> Self {
        self.op(format!("set_fill_color{:?}", c.to_rgba()), move |t, m| {
            t.set_fill(m, Some(c), None, true)
        })
    }
    /// `set_fill(opacity=...)`.
    pub fn set_fill_opacity(self, o: f64) -> Self {
        self.op(format!("set_fill_opacity{o}"), move |t, m| {
            t.set_fill(m, None, Some(o), true)
        })
    }
    /// `set_stroke(color, width)`.
    pub fn set_stroke(self, c: ManimColor, w: f64) -> Self {
        self.op(format!("set_stroke{:?},{w}", c.to_rgba()), move |t, m| {
            t.set_stroke(m, Some(c), Some(w), None, false, true)
        })
    }
    /// `set_stroke(width=...)`.
    pub fn set_stroke_width(self, w: f64) -> Self {
        self.op(format!("set_stroke_width{w}"), move |t, m| {
            t.set_stroke(m, None, Some(w), None, false, true)
        })
    }
    /// `set_stroke(opacity=...)`.
    pub fn set_stroke_opacity(self, o: f64) -> Self {
        self.op(format!("set_stroke_opacity{o}"), move |t, m| {
            t.set_stroke(m, None, None, Some(o), false, true)
        })
    }
    /// `set_opacity`.
    pub fn set_opacity(self, o: f64) -> Self {
        self.op(format!("set_opacity{o}"), move |t, m| {
            t.set_opacity(m, o, true)
        })
    }
    /// `fade(darkness)`.
    pub fn fade(self, d: f64) -> Self {
        self.op(format!("fade{d}"), move |t, m| t.fade(m, d, true))
    }
    /// `set_color_by_gradient`.
    pub fn set_color_by_gradient(self, colors: Vec<ManimColor>) -> Self {
        self.op(
            format!(
                "gradient{:?}",
                colors.iter().map(|c| c.to_rgba()).collect::<Vec<_>>()
            ),
            move |t, m| t.set_color_by_gradient(m, &colors),
        )
    }
    /// `match_color(other)`.
    pub fn match_color(self, other: MobjectId) -> Self {
        self.op(format!("match_color{other:?}"), move |t, m| {
            t.match_color(m, other)
        })
    }
    /// `set_z_index`.
    pub fn set_z_index(self, z: i32) -> Self {
        self.op(format!("set_z_index{z}"), move |t, m| {
            t.set_z_index(m, z, true)
        })
    }

    /// Finish building: the equivalent [`Anim`].
    pub fn build(&self) -> Anim {
        let ops = self.ops.clone();
        let ops_finish = self.ops.clone();
        let desc = self.cacheable.then(|| self.descs.join(";"));
        let mut b = TransformB::new(
            "Animate",
            desc,
            Box::new(move |scene: &mut Scene, m| {
                let t = scene.tree.copy(m)?;
                for op in &ops {
                    op(&mut scene.tree, t);
                }
                Ok((t, true))
            }),
        );
        // `_MethodAnimation.finish`: re-apply the methods to the real mobject.
        b.before_finish_fn = Some(Box::new(move |scene, m| {
            for op in &ops_finish {
                op(&mut scene.tree, m);
            }
        }));
        if let Some(p) = &self.path {
            b.path = p.clone();
        }
        Anim::new(self.id, self.opts.clone(), b)
    }

    fn inner(&mut self) -> &mut Anim {
        if self.inner.is_none() {
            self.inner = Some(self.build());
        }
        match self.inner.as_mut() {
            Some(a) => a,
            None => unreachable!("inner was just initialized"),
        }
    }
}

impl Animation for Animate {
    fn name(&self) -> String {
        self.opts.name.clone().unwrap_or_else(|| "Animate".into())
    }
    fn run_time(&self) -> f64 {
        self.opts.run_time
    }
    fn setup_scene(&mut self, scene: &mut Scene) {
        self.inner().setup_scene(scene)
    }
    fn begin(&mut self, scene: &mut Scene) -> Result<()> {
        self.inner().begin(scene)
    }
    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> Result<()> {
        self.inner().interpolate(scene, alpha)
    }
    fn finish(&mut self, scene: &mut Scene) -> Result<()> {
        self.inner().finish(scene)
    }
    fn clean_up(&mut self, scene: &mut Scene) -> Result<()> {
        self.inner().clean_up(scene)
    }
    fn mobject_ids(&self) -> Vec<MobjectId> {
        vec![self.id]
    }
    fn cache_description(&self) -> Option<String> {
        self.build().cache_description()
    }
}
