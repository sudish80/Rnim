//! `TransformAnimations`: morph between the states two animations reach.

use crate::anim::{Anim, Behavior, Ctx, Options};
use crate::transform::TransformB;
use rnim_core::error::Result;
use rnim_core::rate_functions::{self, squish_rate_func, RateFunc};
use rnim_mobject::MobjectId;
use rnim_scene::{Animation, Scene};

struct TransformAnimationsB {
    tb: TransformB,
    start: Anim,
    end: Anim,
}

impl Behavior for TransformAnimationsB {
    fn class(&self) -> &'static str {
        "TransformAnimations"
    }
    fn describe(&self) -> Option<String> {
        Some(format!(
            "{}|{}",
            self.start.cache_description()?,
            self.end.cache_description()?
        ))
    }
    fn pre_begin(&mut self, scene: &mut Scene, mobject: MobjectId, opts: &Options) -> Result<()> {
        self.tb.pre_begin(scene, mobject, opts)?;
        // The end animation drives the (aligned) target copy.
        if let Some(tc) = self
            .tb
            .all_mobjects(&Ctx {
                mobject,
                starting: MobjectId::default(),
                opts,
            })
            .get(2)
            .copied()
        {
            self.end.mobject = tc;
            self.end.begin(scene)?;
        }
        Ok(())
    }
    fn create_starting(&mut self, scene: &mut Scene, mobject: MobjectId) -> Result<MobjectId> {
        let s = scene.tree.copy(mobject)?;
        // The start animation drives the starting copy.
        self.start.mobject = s;
        self.start.begin(scene)?;
        Ok(s)
    }
    fn all_mobjects(&self, ctx: &Ctx<'_>) -> Vec<MobjectId> {
        self.tb.all_mobjects(ctx)
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        self.start.interpolate(scene, alpha)?;
        self.end.interpolate(scene, alpha)?;
        self.tb.interpolate_mobject(scene, ctx, alpha)
    }
    fn clean_up(&mut self, scene: &mut Scene, ctx: &Ctx<'_>) {
        self.tb.clean_up(scene, ctx);
        let _ = self.start.clean_up(scene);
        let _ = self.end.clean_up(scene);
    }
    fn extra_ids(&self) -> Vec<MobjectId> {
        let mut v = self.start.mobject_ids();
        v.extend(self.end.mobject_ids());
        v
    }
    fn temporaries(&self) -> Vec<MobjectId> {
        self.tb.temporaries()
    }
}

/// `TransformAnimations(start_anim, end_anim)`: transform the mobject of `start` into the
/// mobject of `end` while both animations play on copies, so the morph runs between the state
/// `start` has reached and the state `end` has reached.
///
/// Manim's own implementation rebinds the sub-animations to objects created too early, so its
/// result is not usable; rnim implements the documented intent (see `docs/decisions.md`).
pub struct TransformAnimations;

impl TransformAnimations {
    /// Both animations get the longer of their run times.
    pub fn new(mut start: Anim, mut end: Anim) -> Anim {
        let run_time = start.opts.run_time.max(end.opts.run_time);
        start.opts.run_time = run_time;
        end.opts.run_time = run_time;
        let (m, target) = (start.mobject, end.mobject);
        let mut tb = TransformB::new(
            "TransformAnimations",
            None,
            Box::new(move |_, _| Ok((target, false))),
        );
        tb.extra = vec![target];
        Anim::new(
            m,
            Options {
                run_time,
                rate_func: squish_rate_func(RateFunc::new(rate_functions::smooth), 0.4, 0.6),
                ..Default::default()
            },
            TransformAnimationsB { tb, start, end },
        )
    }
}
