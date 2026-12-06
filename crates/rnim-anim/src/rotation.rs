//! Rotation animations (`manim.animation.rotation`): [`Rotating`], [`Rotate`].

use crate::anim::{Anim, Behavior, Ctx, Options};
use crate::transform::TransformB;
use rnim_core::constants::{OUT, PI, TAU};
use rnim_core::error::Result;
use rnim_core::paths::path_along_circles;
use rnim_core::rate_functions::{self, RateFunc};
use rnim_core::Vec3;
use rnim_mobject::{About, MobjectId};
use rnim_scene::Scene;

struct RotatingB {
    angle: f64,
    axis: Vec3,
    about: About,
}

impl Behavior for RotatingB {
    fn class(&self) -> &'static str {
        "Rotating"
    }
    fn describe(&self) -> Option<String> {
        Some(format!("{}|{:?}|{:?}", self.angle, self.axis, self.about))
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        scene.tree.become_(ctx.mobject, ctx.starting)?;
        let a = ctx.opts.rate_func.call(alpha) * self.angle;
        scene.tree.rotate(ctx.mobject, a, self.axis, self.about);
        Ok(())
    }
}

/// `Rotating`: continuous rotation (defaults: one turn in 5 s, linear).
pub struct Rotating;

impl Rotating {
    /// Rotate by `TAU` about `OUT` through the center.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, TAU, OUT, About::default())
    }
    /// Rotate by `angle` about `axis` around `about`.
    pub fn with(mobject: MobjectId, angle: f64, axis: Vec3, about: About) -> Anim {
        Anim::new(
            mobject,
            Options {
                run_time: 5.0,
                rate_func: RateFunc::new(rate_functions::linear),
                ..Default::default()
            },
            RotatingB { angle, axis, about },
        )
    }
}

/// `Rotate`: rotate a mobject with a transform whose points travel on circles around the pivot.
pub struct Rotate;

impl Rotate {
    /// Rotate by `PI` about `OUT` through the center.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, PI, OUT, None)
    }
    /// Rotate by `angle` about `axis` around `about_point` (default: the mobject's center).
    pub fn with(mobject: MobjectId, angle: f64, axis: Vec3, about_point: Option<Vec3>) -> Anim {
        let mut b = TransformB::new(
            "Rotate",
            Some(format!("{angle}|{axis:?}|{about_point:?}")),
            Box::new(move |scene: &mut Scene, m| {
                let p = about_point.unwrap_or_else(|| scene.tree.get_center(m));
                let t = scene.tree.copy(m)?;
                scene.tree.rotate(t, angle, axis, About::Point(p));
                Ok((t, true))
            }),
        );
        b.path_late = Some(Box::new(move |scene: &Scene, m| {
            let p = about_point.unwrap_or_else(|| scene.tree.get_center(m));
            path_along_circles(angle, p, axis)
        }));
        Anim::new(mobject, Options::default(), b)
    }
}
