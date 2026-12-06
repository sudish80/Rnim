//! The generic animation engine: [`Anim`] implements Manim's `Animation` lifecycle and
//! delegates the class-specific parts to a [`Behavior`].

use rnim_core::error::Result;
use rnim_core::rate_functions::{self, RateFunc};
use rnim_mobject::{MobjectId, MobjectTree};
use rnim_scene::{Animation, Scene};

/// Options shared by every animation (Manim's `Animation.__init__` keyword arguments).
#[derive(Clone, Debug)]
pub struct Options {
    /// Duration in seconds (default 1).
    pub run_time: f64,
    /// Rate function (default `smooth`).
    pub rate_func: RateFunc,
    /// Lag between submobjects (default 0).
    pub lag_ratio: f64,
    /// Play the rate function backwards.
    pub reverse_rate_function: bool,
    /// Display name override.
    pub name: Option<String>,
    /// Remove the mobject from the scene when finished.
    pub remover: bool,
    /// Add the mobject to the scene when starting.
    pub introducer: bool,
    /// Accepted for API parity; updaters arrive in Phase 7.
    pub suspend_mobject_updating: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            run_time: 1.0,
            rate_func: RateFunc::new(rate_functions::smooth),
            lag_ratio: 0.0,
            reverse_rate_function: false,
            name: None,
            remover: false,
            introducer: false,
            suspend_mobject_updating: true,
        }
    }
}

impl Options {
    /// `Animation.get_sub_alpha`: the progress of submobject `index` out of `n`, with lag.
    ///
    /// ```
    /// use rnim_anim::Options;
    /// let o = Options { lag_ratio: 1.0, rate_func: rnim_core::rate_functions::RateFunc::new(rnim_core::rate_functions::linear), ..Default::default() };
    /// // two submobjects, full lag: the second starts at alpha = 0.5
    /// assert_eq!(o.sub_alpha(0.25, 1, 2), 0.0);
    /// assert!((o.sub_alpha(0.75, 1, 2) - 0.5).abs() < 1e-12);
    /// ```
    pub fn sub_alpha(&self, alpha: f64, index: usize, n: usize) -> f64 {
        let full_length = (n as f64 - 1.0) * self.lag_ratio + 1.0;
        let value = alpha * full_length;
        let lower = index as f64 * self.lag_ratio;
        if self.reverse_rate_function {
            self.rate_func.call(1.0 - (value - lower))
        } else {
            self.rate_func.call(value - lower)
        }
    }
}

/// What a behavior can see of the running animation.
pub struct Ctx<'a> {
    /// The animated mobject.
    pub mobject: MobjectId,
    /// Copy of the mobject made at `begin` (valid after `create_starting`).
    pub starting: MobjectId,
    /// The animation options.
    pub opts: &'a Options,
}

/// Class-specific behavior plugged into [`Anim`] (the overridable methods of Manim's
/// `Animation` subclasses).
pub trait Behavior {
    /// Class name, e.g. `"Create"`.
    fn class(&self) -> &'static str;
    /// Parameters for the cache key; `None` when the behavior contains closures.
    fn describe(&self) -> Option<String>;
    /// Reject invalid input before anything happens (e.g. `Create` on a non-vectorized mobject).
    ///
    /// # Errors
    /// A descriptive [`rnim_core::error::RnimError`].
    fn validate(&self, _tree: &MobjectTree, _mobject: MobjectId) -> Result<()> {
        Ok(())
    }
    /// Runs first in `begin` (`Transform.begin` creates and aligns its target here).
    ///
    /// # Errors
    /// Errors from target creation.
    fn pre_begin(
        &mut self,
        _scene: &mut Scene,
        _mobject: MobjectId,
        _opts: &Options,
    ) -> Result<()> {
        Ok(())
    }
    /// `create_starting_mobject`; default is a copy of the mobject.
    ///
    /// # Errors
    /// Dead mobject ids.
    fn create_starting(&mut self, scene: &mut Scene, mobject: MobjectId) -> Result<MobjectId> {
        scene.tree.copy(mobject)
    }
    /// `get_all_mobjects`: the mobjects whose families are zipped together.
    fn all_mobjects(&self, ctx: &Ctx<'_>) -> Vec<MobjectId> {
        vec![ctx.mobject, ctx.starting]
    }
    /// `interpolate_mobject`; the default calls [`Behavior::interpolate_submobject`] for each
    /// zipped family member with its lagged sub-alpha.
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        let families: Vec<Vec<MobjectId>> = self
            .all_mobjects(ctx)
            .iter()
            .map(|&m| scene.tree.family_members_with_points(m))
            .collect();
        let n = families.iter().map(Vec::len).min().unwrap_or(0);
        for i in 0..n {
            let mobs: Vec<MobjectId> = families.iter().map(|f| f[i]).collect();
            let sub = ctx.opts.sub_alpha(alpha, i, n);
            self.interpolate_submobject(scene, &mobs, sub);
        }
        Ok(())
    }
    /// `interpolate_submobject(submobject, starting_submobject, ..., alpha)`.
    fn interpolate_submobject(&mut self, _scene: &mut Scene, _mobs: &[MobjectId], _alpha: f64) {}
    /// Runs at the end of `begin`, after the first `interpolate(0)` (`FadeTransform` ghosts here).
    fn after_begin(&mut self, _scene: &mut Scene, _ctx: &Ctx<'_>) {}
    /// Runs just before the final `interpolate(1)` in `finish` (`_MethodAnimation.finish`).
    fn before_finish(&mut self, _scene: &mut Scene, _mobject: MobjectId) {}
    /// Replace the interpolation path (only meaningful for transforms).
    fn set_path(&mut self, _path: rnim_core::paths::PathFunc) {}
    /// Runs at the end of `clean_up_from_scene`, after the remover step.
    fn clean_up(&mut self, _scene: &mut Scene, _ctx: &Ctx<'_>) {}
    /// Extra mobjects whose content affects the output (e.g. a Transform target).
    fn extra_ids(&self) -> Vec<MobjectId> {
        Vec::new()
    }
    /// Scratch mobjects to delete after the animation (never the user's mobjects).
    fn temporaries(&self) -> Vec<MobjectId> {
        Vec::new()
    }
}

/// An animation: options + animated mobject + a behavior.
pub struct Anim {
    pub(crate) opts: Options,
    pub(crate) mobject: MobjectId,
    pub(crate) starting: Option<MobjectId>,
    pub(crate) behavior: Box<dyn Behavior>,
    pub(crate) label: String,
}

impl std::fmt::Debug for Anim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Anim")
            .field("opts", &self.opts)
            .field("mobject", &self.mobject)
            .field("starting", &self.starting)
            .field("label", &self.label)
            .field("behavior", &"<Behavior>")
            .finish()
    }
}

impl Anim {
    pub(crate) fn new(
        mobject: MobjectId,
        opts: Options,
        behavior: impl Behavior + 'static,
    ) -> Self {
        Anim {
            opts,
            mobject,
            starting: None,
            behavior: Box::new(behavior),
            label: String::new(),
        }
    }

    /// The animated mobject.
    pub fn mobject(&self) -> MobjectId {
        self.mobject
    }
    /// Options (read access).
    pub fn options(&self) -> &Options {
        &self.opts
    }

    /// Set `run_time` in seconds.
    pub fn run_time(mut self, run_time: f64) -> Self {
        self.opts.run_time = run_time;
        self
    }
    /// Set the rate function: any `Fn(f64) -> f64`, e.g. `rate_functions::linear`.
    pub fn rate_func(mut self, f: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Self {
        self.opts.rate_func = RateFunc::new(f);
        self
    }
    /// Set the rate function from a [`RateFunc`] handle.
    pub fn rate_func_handle(mut self, f: RateFunc) -> Self {
        self.opts.rate_func = f;
        self
    }
    /// Set `lag_ratio`.
    pub fn lag_ratio(mut self, lag_ratio: f64) -> Self {
        self.opts.lag_ratio = lag_ratio;
        self
    }
    /// Reverse the rate function.
    pub fn reverse_rate_function(mut self, reverse: bool) -> Self {
        self.opts.reverse_rate_function = reverse;
        self
    }
    /// Override the display name.
    pub fn name(mut self, name: &str) -> Self {
        self.opts.name = Some(name.to_string());
        self
    }
    /// Remove the mobject from the scene when done.
    pub fn remover(mut self, remover: bool) -> Self {
        self.opts.remover = remover;
        self
    }
    /// Add the mobject to the scene when starting.
    pub fn introducer(mut self, introducer: bool) -> Self {
        self.opts.introducer = introducer;
        self
    }
    /// Replace the interpolation path (transform-like animations only).
    pub fn path_func(mut self, path: rnim_core::paths::PathFunc) -> Self {
        self.behavior.set_path(path);
        self
    }
    /// Move points along arcs subtending `angle` (`path_arc`) about the OUT axis.
    pub fn path_arc(self, angle: f64) -> Self {
        self.path_func(rnim_core::paths::path_along_arc(
            angle,
            rnim_core::constants::OUT,
        ))
    }
    /// Set `suspend_mobject_updating` (no effect before Phase 7).
    pub fn suspend_mobject_updating(mut self, suspend: bool) -> Self {
        self.opts.suspend_mobject_updating = suspend;
        self
    }
}

impl Animation for Anim {
    fn name(&self) -> String {
        self.opts
            .name
            .clone()
            .unwrap_or_else(|| format!("{}({})", self.behavior.class(), self.label))
    }

    fn suspend_mobject_updating(&self) -> bool {
        self.opts.suspend_mobject_updating
    }

    fn run_time(&self) -> f64 {
        self.opts.run_time
    }

    fn setup_scene(&mut self, scene: &mut Scene) {
        self.label = scene.tree.node(self.mobject).name.to_string();
        if self.opts.introducer && !scene.get_mobject_family_members().contains(&self.mobject) {
            scene.add_id(self.mobject);
        }
    }

    fn begin(&mut self, scene: &mut Scene) -> Result<()> {
        scene.tree.get(self.mobject)?;
        self.behavior.validate(&scene.tree, self.mobject)?;
        self.behavior.pre_begin(scene, self.mobject, &self.opts)?;
        self.starting = Some(self.behavior.create_starting(scene, self.mobject)?);
        self.interpolate(scene, 0.0)?;
        let ctx = Ctx {
            mobject: self.mobject,
            starting: self.starting.unwrap_or_default(),
            opts: &self.opts,
        };
        self.behavior.after_begin(scene, &ctx);
        Ok(())
    }

    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> Result<()> {
        let ctx = Ctx {
            mobject: self.mobject,
            starting: self.starting.unwrap_or_default(),
            opts: &self.opts,
        };
        self.behavior.interpolate_mobject(scene, &ctx, alpha)
    }

    fn finish(&mut self, scene: &mut Scene) -> Result<()> {
        self.behavior.before_finish(scene, self.mobject);
        self.interpolate(scene, 1.0)
    }

    fn clean_up(&mut self, scene: &mut Scene) -> Result<()> {
        if self.opts.remover {
            scene.remove(self.mobject);
        }
        let ctx = Ctx {
            mobject: self.mobject,
            starting: self.starting.unwrap_or_default(),
            opts: &self.opts,
        };
        self.behavior.clean_up(scene, &ctx);
        let mut temps = self.behavior.temporaries();
        if let Some(s) = self.starting.take() {
            temps.push(s);
        }
        for t in temps {
            if t != self.mobject {
                scene.tree.delete_family(t);
            }
        }
        Ok(())
    }

    fn is_introducer(&self) -> bool {
        self.opts.introducer
    }

    fn auto_add(&self) -> Vec<MobjectId> {
        if self.opts.introducer {
            Vec::new()
        } else {
            vec![self.mobject]
        }
    }

    fn rate_func_handle(&self) -> Option<RateFunc> {
        Some(self.opts.rate_func.clone())
    }

    fn set_rate_func_handle(&mut self, f: RateFunc) {
        self.opts.rate_func = f;
    }

    fn set_remover(&mut self, remover: bool) {
        self.opts.remover = remover;
    }

    fn mobject_ids(&self) -> Vec<MobjectId> {
        let mut v = vec![self.mobject];
        v.extend(self.behavior.extra_ids());
        v
    }

    fn cache_description(&self) -> Option<String> {
        let b = self.behavior.describe()?;
        let o = &self.opts;
        Some(format!(
            "{}|{:?}|{}|{:?}|{}|{}|{}|{}|{:?}|{b}",
            self.behavior.class(),
            self.mobject,
            o.run_time,
            o.rate_func.fingerprint(),
            o.lag_ratio,
            o.reverse_rate_function,
            o.remover,
            o.introducer,
            o.name
        ))
    }
}
