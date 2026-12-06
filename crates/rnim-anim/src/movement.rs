//! Movement animations (`manim.animation.movement`).

use crate::anim::{Anim, Behavior, Ctx, Options};
use rnim_core::error::Result;
use rnim_core::Vec3;
use rnim_mobject::{About, MobjectId};
use rnim_scene::Scene;

/// Homotopy function `(x, y, z, t) -> (x, y, z)`.
pub type HomotopyFn = Box<dyn Fn(f64, f64, f64, f64) -> (f64, f64, f64)>;

pub(crate) struct HomotopyB {
    pub f: HomotopyFn,
    pub class: &'static str,
}

impl Behavior for HomotopyB {
    fn class(&self) -> &'static str {
        self.class
    }
    fn describe(&self) -> Option<String> {
        None // contains a closure
    }
    fn interpolate_submobject(&mut self, scene: &mut Scene, mobs: &[MobjectId], alpha: f64) {
        let start_points = scene.tree.points_vec(mobs[1]);
        scene.tree.set_points(mobs[0], start_points);
        let f = &self.f;
        scene.tree.apply_function(
            mobs[0],
            |p| {
                let (x, y, z) = f(p.x, p.y, p.z, alpha);
                Vec3::new(x, y, z)
            },
            About::default(),
        );
    }
}

/// `Homotopy`: continuously deform a mobject by `(x, y, z, t) -> (x', y', z')`.
pub struct Homotopy;

impl Homotopy {
    /// Apply the homotopy over 3 seconds (Manim default).
    pub fn new(
        mobject: MobjectId,
        f: impl Fn(f64, f64, f64, f64) -> (f64, f64, f64) + 'static,
    ) -> Anim {
        Anim::new(
            mobject,
            Options {
                run_time: 3.0,
                ..Default::default()
            },
            HomotopyB {
                f: Box::new(f),
                class: "Homotopy",
            },
        )
    }
}

/// `ComplexHomotopy`: a homotopy on the complex plane, `(z, t) -> z'` with `z = (re, im)`.
pub struct ComplexHomotopy;

impl ComplexHomotopy {
    /// Apply a complex homotopy over 3 seconds.
    pub fn new(mobject: MobjectId, f: impl Fn((f64, f64), f64) -> (f64, f64) + 'static) -> Anim {
        Anim::new(
            mobject,
            Options {
                run_time: 3.0,
                ..Default::default()
            },
            HomotopyB {
                f: Box::new(move |x, y, _z, t| {
                    let (re, im) = f((x, y), t);
                    (re, im, 0.0)
                }),
                class: "ComplexHomotopy",
            },
        )
    }
}

struct MoveAlongPathB {
    path: MobjectId,
}

impl Behavior for MoveAlongPathB {
    fn class(&self) -> &'static str {
        "MoveAlongPath"
    }
    fn describe(&self) -> Option<String> {
        Some(format!("{:?}", self.path))
    }
    fn extra_ids(&self) -> Vec<MobjectId> {
        vec![self.path]
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        let point = scene
            .tree
            .point_from_proportion(self.path, ctx.opts.rate_func.call(alpha))?;
        scene
            .tree
            .move_to(ctx.mobject, point, Vec3::ZERO, Vec3::ONE);
        Ok(())
    }
}

/// `MoveAlongPath`: move a mobject's center along another mobject's path.
pub struct MoveAlongPath;

impl MoveAlongPath {
    /// Move `mobject` along `path` (a vectorized mobject).
    pub fn new(mobject: MobjectId, path: MobjectId) -> Anim {
        Anim::new(
            mobject,
            Options {
                suspend_mobject_updating: false,
                ..Default::default()
            },
            MoveAlongPathB { path },
        )
    }
}
