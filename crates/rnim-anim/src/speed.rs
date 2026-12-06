//! `ChangeSpeed` (`manim.animation.speedmodifier`): play an animation with a piecewise speed
//! profile.

use rnim_core::error::Result;
use rnim_core::rate_functions::RateFunc;
use rnim_mobject::MobjectId;
use rnim_scene::{Animation, Scene};
use std::sync::Arc;

fn speed_modifier(x: f64, init: f64, fin: f64) -> f64 {
    (fin * fin - init * init) * x * x / 4.0 + init * x
}

fn f_inv_1(init: f64, fin: f64) -> f64 {
    2.0 / (init + fin)
}

/// One segment of the speed profile.
#[derive(Clone, Copy)]
struct Segment {
    curr_time: f64,
    init: f64,
    fin: f64,
    dur: f64,
    prevnode: f64,
}

/// `ChangeSpeed(anim, speedinfo)`: `speedinfo` maps animation-progress nodes in `[0, 1]` to the
/// playback speed reached at that node (speed changes linearly between nodes). The run time is
/// scaled accordingly. Wraps any [`Animation`], including groups.
///
/// Manim's `affects_speed_updaters` coupling (updaters reading the changed `dt`) needs updaters
/// and arrives with Phase 7.
pub struct ChangeSpeed {
    anim: Box<dyn Animation>,
    run_time: f64,
    description: Option<String>,
}

impl ChangeSpeed {
    /// Wrap `anim`. `speedinfo` pairs are `(node, speed)`; node 0 defaults to speed 1 and node 1
    /// to the last given speed. `rate_func` overrides the animation's own rate function.
    ///
    /// # Errors
    /// [`rnim_core::error::RnimError::InvalidArgument`] for a non-positive speed or a node
    /// outside `[0, 1]`.
    pub fn new(
        mut anim: impl Animation + 'static,
        speedinfo: &[(f64, f64)],
        rate_func: Option<RateFunc>,
    ) -> Result<Self> {
        use rnim_core::error::RnimError;
        if speedinfo
            .iter()
            .any(|(n, s)| !(0.0..=1.0).contains(n) || *s <= 0.0 || !s.is_finite())
        {
            return Err(RnimError::InvalidArgument(
                "ChangeSpeed nodes must be in [0, 1] and speeds positive".into(),
            ));
        }
        let mut info: Vec<(f64, f64)> = speedinfo.to_vec();
        info.sort_by(|a, b| a.0.total_cmp(&b.0));
        if !info.iter().any(|(n, _)| *n == 0.0) {
            info.insert(0, (0.0, 1.0));
        }
        if !info.iter().any(|(n, _)| *n == 1.0) {
            let last = info.last().map_or(1.0, |x| x.1);
            info.push((1.0, last));
        }
        let rate = rate_func
            .or_else(|| anim.rate_func_handle())
            .unwrap_or_else(|| RateFunc::new(rnim_core::rate_functions::smooth));

        let mut segments = Vec::new();
        let (mut prevnode, mut init, mut curr_time) = (0.0, info[0].1, 0.0);
        for &(node, fin) in &info[1..] {
            let dur = node - prevnode;
            segments.push(Segment {
                curr_time,
                init,
                fin,
                dur,
                prevnode,
            });
            curr_time += f_inv_1(init, fin) * dur;
            prevnode = node;
            init = fin;
        }
        let scaled_total = curr_time;
        let segments = Arc::new(segments);
        let seg2 = segments.clone();
        let rate2 = rate.clone();
        let func = RateFunc::new(move |t| {
            let x = rate2.call(t);
            // np.piecewise: later true conditions override earlier ones; none true gives 0.
            let mut out = 0.0;
            for s in seg2.iter() {
                let lower = s.curr_time / scaled_total;
                let upper = (s.curr_time + f_inv_1(s.init, s.fin) * s.dur) / scaled_total;
                if lower <= x && x <= upper {
                    out = speed_modifier((scaled_total * x - s.curr_time) / s.dur, s.init, s.fin)
                        * s.dur
                        + s.prevnode;
                }
            }
            out
        });
        let inner_run_time = anim.run_time();
        let description = anim
            .cache_description()
            .map(|d| format!("ChangeSpeed|{info:?}|{:?}|{d}", rate.fingerprint()));
        anim.set_rate_func_handle(func);
        Ok(ChangeSpeed {
            anim: Box::new(anim),
            run_time: scaled_total * inner_run_time,
            description,
        })
    }
}

impl Animation for ChangeSpeed {
    fn name(&self) -> String {
        format!("ChangeSpeed({})", self.anim.name())
    }
    fn run_time(&self) -> f64 {
        self.run_time
    }
    fn setup_scene(&mut self, scene: &mut Scene) {
        self.anim.setup_scene(scene)
    }
    fn begin(&mut self, scene: &mut Scene) -> Result<()> {
        self.anim.begin(scene)
    }
    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> Result<()> {
        self.anim.interpolate(scene, alpha)
    }
    fn finish(&mut self, scene: &mut Scene) -> Result<()> {
        self.anim.finish(scene)
    }
    fn clean_up(&mut self, scene: &mut Scene) -> Result<()> {
        self.anim.clean_up(scene)
    }
    fn auto_add(&self) -> Vec<MobjectId> {
        self.anim.auto_add()
    }
    fn is_introducer(&self) -> bool {
        self.anim.is_introducer()
    }
    fn set_remover(&mut self, remover: bool) {
        self.anim.set_remover(remover)
    }
    fn mobject_ids(&self) -> Vec<MobjectId> {
        self.anim.mobject_ids()
    }
    fn cache_description(&self) -> Option<String> {
        self.description.clone()
    }
}
