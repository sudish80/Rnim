//! Update-style animations (`manim.animation.updaters.update`).

use crate::anim::{Anim, Behavior, Ctx, Options};
use rnim_core::error::Result;
use rnim_core::Vec3;
use rnim_mobject::{MobjectId, MobjectTree};
use rnim_scene::Scene;

type UpdateFn = Box<dyn Fn(&mut MobjectTree, MobjectId)>;
type UpdateAlphaFn = Box<dyn Fn(&mut MobjectTree, MobjectId, f64)>;

struct FromFuncB(UpdateFn);

impl Behavior for FromFuncB {
    fn class(&self) -> &'static str {
        "UpdateFromFunc"
    }
    fn describe(&self) -> Option<String> {
        None
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, _alpha: f64) -> Result<()> {
        (self.0)(&mut scene.tree, ctx.mobject);
        Ok(())
    }
}

struct FromAlphaFuncB(UpdateAlphaFn);

impl Behavior for FromAlphaFuncB {
    fn class(&self) -> &'static str {
        "UpdateFromAlphaFunc"
    }
    fn describe(&self) -> Option<String> {
        None
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        (self.0)(&mut scene.tree, ctx.mobject, ctx.opts.rate_func.call(alpha));
        Ok(())
    }
}

/// `UpdateFromFunc`: call a function on the mobject every frame.
pub struct UpdateFromFunc;

impl UpdateFromFunc {
    /// Call `f(tree, mobject)` each frame (`suspend_mobject_updating = false`). Never cached.
    pub fn new(mobject: MobjectId, f: impl Fn(&mut MobjectTree, MobjectId) + 'static) -> Anim {
        Anim::new(
            mobject,
            Options {
                suspend_mobject_updating: false,
                ..Default::default()
            },
            FromFuncB(Box::new(f)),
        )
    }
}

/// `UpdateFromAlphaFunc`: like [`UpdateFromFunc`], also receiving the rate-adjusted alpha.
pub struct UpdateFromAlphaFunc;

impl UpdateFromAlphaFunc {
    /// Call `f(tree, mobject, rate_func(alpha))` each frame. Never cached.
    pub fn new(mobject: MobjectId, f: impl Fn(&mut MobjectTree, MobjectId, f64) + 'static) -> Anim {
        Anim::new(
            mobject,
            Options {
                suspend_mobject_updating: false,
                ..Default::default()
            },
            FromAlphaFuncB(Box::new(f)),
        )
    }
}

struct MaintainB {
    tracked: MobjectId,
    diff: Vec3,
}

impl Behavior for MaintainB {
    fn class(&self) -> &'static str {
        "MaintainPositionRelativeTo"
    }
    fn describe(&self) -> Option<String> {
        Some(format!("{:?}|{:?}", self.tracked, self.diff))
    }
    fn extra_ids(&self) -> Vec<MobjectId> {
        vec![self.tracked]
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, _alpha: f64) -> Result<()> {
        let target = scene.tree.get_center(self.tracked);
        let location = scene.tree.get_center(ctx.mobject);
        scene.tree.shift(ctx.mobject, target - location + self.diff);
        Ok(())
    }
}

/// `MaintainPositionRelativeTo`: keep `mobject` at its current offset from `tracked`.
pub struct MaintainPositionRelativeTo;

impl MaintainPositionRelativeTo {
    /// The offset is measured now, as Manim does at construction.
    pub fn new(scene: &Scene, mobject: MobjectId, tracked: MobjectId) -> Anim {
        let diff = scene.tree.get_center(mobject) - scene.tree.get_center(tracked);
        Anim::new(mobject, Options::default(), MaintainB { tracked, diff })
    }
}
