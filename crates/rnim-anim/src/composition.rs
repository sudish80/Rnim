//! Animation composition (`manim.animation.composition`): [`AnimationGroup`], [`Succession`],
//! [`LaggedStart`], [`LaggedStartMap`].

use rnim_core::error::{Result, RnimError};
use rnim_core::rate_functions::{self, RateFunc};
use rnim_mobject::MobjectId;
use rnim_scene::{Animation, Scene};

/// `DEFAULT_LAGGED_START_LAG_RATIO`.
pub const DEFAULT_LAGGED_START_LAG_RATIO: f64 = 0.05;

/// Build a `Vec<Box<dyn Animation>>` from animations of different types:
/// `AnimationGroup::new(anims![FadeIn::new(a), Create::new(b)])`.
#[macro_export]
macro_rules! anims {
    ($($a:expr),* $(,)?) => {
        vec![$(Box::new($a) as Box<dyn $crate::Animation>),*]
    };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Group,
    Succession,
}

/// Play several animations together, offset by `lag_ratio` of each one's duration.
pub struct AnimationGroup {
    animations: Vec<Box<dyn Animation>>,
    mode: Mode,
    class: &'static str,
    rate_func: RateFunc,
    lag_ratio: f64,
    explicit_run_time: Option<f64>,
    remover: bool,
    owned: Vec<MobjectId>,
    // timings
    starts: Vec<f64>,
    ends: Vec<f64>,
    max_end: f64,
    // AnimationGroup state
    begun: Vec<bool>,
    finished: Vec<bool>,
    group_time: f64,
    // Succession state
    active_index: usize,
}

impl AnimationGroup {
    fn build(
        animations: Vec<Box<dyn Animation>>,
        mode: Mode,
        class: &'static str,
        lag_ratio: f64,
    ) -> Self {
        let mut g = AnimationGroup {
            animations,
            mode,
            class,
            rate_func: RateFunc::new(rate_functions::linear),
            lag_ratio,
            explicit_run_time: None,
            remover: false,
            owned: Vec::new(),
            starts: Vec::new(),
            ends: Vec::new(),
            max_end: 0.0,
            begun: Vec::new(),
            finished: Vec::new(),
            group_time: 0.0,
            active_index: 0,
        };
        g.build_timings();
        g
    }

    /// Group with `lag_ratio = 0` (all animations start together).
    pub fn new(animations: Vec<Box<dyn Animation>>) -> Self {
        Self::build(animations, Mode::Group, "AnimationGroup", 0.0)
    }

    fn build_timings(&mut self) {
        let n = self.animations.len();
        let run_times: Vec<f64> = self.animations.iter().map(|a| a.run_time()).collect();
        self.starts = vec![0.0; n];
        for i in 1..n {
            self.starts[i] = self.starts[i - 1] + run_times[i - 1] * self.lag_ratio;
        }
        self.ends = (0..n).map(|i| self.starts[i] + run_times[i]).collect();
        self.max_end = self.ends.iter().copied().fold(0.0, f64::max);
        self.begun = vec![false; n];
        self.finished = vec![false; n];
    }

    /// Set `lag_ratio` and recompute the timings.
    pub fn lag_ratio(mut self, lag_ratio: f64) -> Self {
        self.lag_ratio = lag_ratio;
        self.build_timings();
        self
    }
    /// Override the total `run_time` (default: the end of the last animation).
    pub fn run_time(mut self, run_time: f64) -> Self {
        self.explicit_run_time = Some(run_time);
        self
    }
    /// Set the group's own rate function (default `linear`), applied to the group time.
    pub fn rate_func(mut self, f: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Self {
        self.rate_func = RateFunc::new(f);
        self
    }
    /// Remove all animated mobjects when the group finishes.
    pub fn remover(mut self, remover: bool) -> Self {
        self.remover = remover;
        self
    }
    /// Mobjects created by this animation's constructor (e.g. the lines of `Flash`, the frame
    /// of `Circumscribe`); they live in the scene's arena.
    pub fn owned_mobjects(&self) -> &[MobjectId] {
        &self.owned
    }
    pub(crate) fn with_owned(mut self, owned: Vec<MobjectId>) -> Self {
        self.owned = owned;
        self
    }
    pub(crate) fn interpolate_children(&mut self, scene: &mut Scene, alpha: f64) -> Result<()> {
        for a in &mut self.animations {
            a.interpolate(scene, alpha)?;
        }
        Ok(())
    }
    /// Number of sub-animations.
    pub fn len(&self) -> usize {
        self.animations.len()
    }
    /// True if there are no sub-animations.
    pub fn is_empty(&self) -> bool {
        self.animations.is_empty()
    }

    fn update_active(&mut self, index: usize, scene: &mut Scene) -> Result<()> {
        self.active_index = index;
        if let Some(a) = self.animations.get_mut(index) {
            a.setup_scene(scene);
            a.begin(scene)?;
        }
        Ok(())
    }

    fn next_animation(&mut self, scene: &mut Scene) -> Result<()> {
        if let Some(a) = self.animations.get_mut(self.active_index) {
            a.finish(scene)?;
        }
        self.update_active(self.active_index + 1, scene)
    }
}

/// `Succession`: play animations one after another.
pub struct Succession;

impl Succession {
    /// Play `animations` in order (`lag_ratio = 1`).
    pub fn new(animations: Vec<Box<dyn Animation>>) -> AnimationGroup {
        AnimationGroup::build(animations, Mode::Succession, "Succession", 1.0)
    }
}

/// `LaggedStart`: start each animation a fraction of a duration after the previous one.
pub struct LaggedStart;

impl LaggedStart {
    /// `lag_ratio = 0.05` (`DEFAULT_LAGGED_START_LAG_RATIO`).
    pub fn new(animations: Vec<Box<dyn Animation>>) -> AnimationGroup {
        AnimationGroup::build(
            animations,
            Mode::Group,
            "LaggedStart",
            DEFAULT_LAGGED_START_LAG_RATIO,
        )
    }
}

/// `LaggedStartMap`: apply one animation constructor to each mobject with a lag.
pub struct LaggedStartMap;

impl LaggedStartMap {
    /// Build `factory(id)` for every id and play them with `lag_ratio = 0.05` over 2 seconds.
    pub fn new(
        ids: &[MobjectId],
        mut factory: impl FnMut(MobjectId) -> Box<dyn Animation>,
    ) -> AnimationGroup {
        let anims: Vec<Box<dyn Animation>> = ids.iter().map(|&i| factory(i)).collect();
        LaggedStart::new(anims).run_time(2.0)
    }
}

impl Animation for AnimationGroup {
    fn name(&self) -> String {
        format!("{}({} animations)", self.class, self.animations.len())
    }

    fn run_time(&self) -> f64 {
        self.explicit_run_time.unwrap_or(self.max_end)
    }

    fn setup_scene(&mut self, scene: &mut Scene) {
        if self.mode == Mode::Group {
            for a in &mut self.animations {
                a.setup_scene(scene);
            }
        }
    }

    fn begin(&mut self, scene: &mut Scene) -> Result<()> {
        if self.animations.is_empty() {
            return Err(RnimError::InvalidArgument(format!("Trying to play {} without animations, this is not supported. Please add at least one subanimation.", self.class)));
        }
        self.group_time = 0.0;
        self.begun = vec![false; self.animations.len()];
        self.finished = vec![false; self.animations.len()];
        match self.mode {
            Mode::Group => {
                for a in &mut self.animations {
                    a.begin(scene)?;
                }
                Ok(())
            }
            Mode::Succession => self.update_active(0, scene),
        }
    }

    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> Result<()> {
        let time = self.rate_func.call(alpha) * self.max_end;
        if self.mode == Mode::Succession {
            while self.active_index < self.animations.len() && time >= self.ends[self.active_index]
            {
                self.next_animation(scene)?;
            }
            let i = self.active_index;
            if let Some(a) = self.animations.get_mut(i) {
                let elapsed = time - self.starts[i];
                let rt = a.run_time();
                let sub = if rt != 0.0 { elapsed / rt } else { 1.0 };
                a.interpolate(scene, sub)?;
            }
            return Ok(());
        }
        let back = time < self.group_time;
        let n = self.animations.len();
        let new_begun: Vec<bool> = (0..n).map(|i| time >= self.starts[i]).collect();
        let new_finished: Vec<bool> = (0..n).map(|i| time > self.ends[i]).collect();
        for i in 0..n {
            if (self.begun[i] || new_begun[i]) && (!self.finished[i] || !new_finished[i]) {
                let mut rt = self.ends[i] - self.starts[i];
                let zero = rt == 0.0;
                if zero {
                    rt = 1.0;
                }
                let mut sub = (time - self.starts[i]) / rt;
                if back {
                    if sub < 0.0 || zero {
                        sub = 0.0;
                    }
                } else if sub > 1.0 || zero {
                    sub = 1.0;
                }
                self.animations[i].interpolate(scene, sub)?;
            }
        }
        self.group_time = time;
        self.begun = new_begun;
        self.finished = new_finished;
        Ok(())
    }

    fn finish(&mut self, scene: &mut Scene) -> Result<()> {
        match self.mode {
            Mode::Group => {
                for a in &mut self.animations {
                    a.finish(scene)?;
                }
                self.begun = vec![true; self.animations.len()];
                self.finished = vec![true; self.animations.len()];
                Ok(())
            }
            Mode::Succession => {
                while self.active_index < self.animations.len() {
                    self.next_animation(scene)?;
                }
                Ok(())
            }
        }
    }

    fn clean_up(&mut self, scene: &mut Scene) -> Result<()> {
        for a in &mut self.animations {
            if self.remover {
                a.set_remover(true);
            }
            a.clean_up(scene)?;
        }
        Ok(())
    }

    fn set_remover(&mut self, remover: bool) {
        self.remover = remover;
    }

    fn mobject_ids(&self) -> Vec<MobjectId> {
        self.animations
            .iter()
            .flat_map(|a| a.mobject_ids())
            .collect()
    }

    fn cache_description(&self) -> Option<String> {
        let subs: Option<Vec<String>> = self
            .animations
            .iter()
            .map(|a| a.cache_description())
            .collect();
        Some(format!(
            "{}|{}|{:?}|{}|{:?}|[{}]",
            self.class,
            self.lag_ratio,
            self.rate_func.fingerprint(),
            self.run_time(),
            self.remover,
            subs?.join(";")
        ))
    }
}
