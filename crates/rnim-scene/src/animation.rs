//! The scene-facing animation interface and frame sinks.

use crate::Scene;
use rnim_core::error::Result;
use rnim_render::Frame;

/// An animation driven by [`Scene::play`]. The concrete animations (`Create`, `Transform`, ...)
/// live in `rnim-anim`; this trait is the contract the scene loop relies on, mirroring
/// Manim's lifecycle `setup_scene -> begin -> interpolate(alpha)* -> finish -> clean_up`.
pub trait Animation {
    /// Human-readable name (used in the timeline and progress output).
    fn name(&self) -> String {
        "Animation".into()
    }
    /// Duration in seconds (`run_time`).
    fn run_time(&self) -> f64;
    /// Whether this animation suspends mobject updaters while it plays
    /// (Phase 7: `Options::suspend_mobject_updating`).
    fn suspend_mobject_updating(&self) -> bool {
        true
    }
    /// Called before `begin`; introducers add their mobjects to the scene here
    /// (`Animation._setup_scene`).
    fn setup_scene(&mut self, _scene: &mut Scene) {}
    /// Prepare the animation; called once before the first frame.
    ///
    /// # Errors
    /// Invalid input, e.g. `Create` on a mobject without vectorized points.
    fn begin(&mut self, scene: &mut Scene) -> Result<()>;
    /// Set the state for `alpha = t / run_time` in `[0, 1)`; the implementation applies its own
    /// rate function.
    ///
    /// # Errors
    /// Errors raised by nested animations that begin lazily (`Succession`).
    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> Result<()>;
    /// Called after the last frame; must leave the final state (`alpha = 1`).
    ///
    /// # Errors
    /// See [`Animation::interpolate`].
    fn finish(&mut self, scene: &mut Scene) -> Result<()>;
    /// Remove or add mobjects after finishing (`clean_up_from_scene`).
    ///
    /// # Errors
    /// Implementation-specific.
    fn clean_up(&mut self, _scene: &mut Scene) -> Result<()> {
        Ok(())
    }
    /// Mobjects that must be in the scene while this animation runs: Manim adds the mobject of
    /// every non-introducer animation if it is not already shown
    /// (`Scene.add_mobjects_from_animations`).
    fn auto_add(&self) -> Vec<rnim_mobject::MobjectId> {
        Vec::new()
    }
    /// The rate function (used by `ChangeSpeed`, which wraps it).
    fn rate_func_handle(&self) -> Option<rnim_core::rate_functions::RateFunc> {
        None
    }
    /// Replace the rate function (used by `ChangeSpeed`).
    fn set_rate_func_handle(&mut self, _f: rnim_core::rate_functions::RateFunc) {}
    /// Whether this animation adds its mobject to the scene when it starts.
    fn is_introducer(&self) -> bool {
        false
    }
    /// Make the animation remove its mobject when it finishes (used by groups).
    fn set_remover(&mut self, _remover: bool) {}
    /// Mobjects this animation reads or modifies; their content is part of the cache hash
    /// (needed for introducers, whose mobjects are not yet in the scene).
    fn mobject_ids(&self) -> Vec<rnim_mobject::MobjectId> {
        Vec::new()
    }
    /// A string describing every parameter that affects the output, used for the animation
    /// cache. `None` (the default) means the animation cannot be cached, e.g. because it
    /// contains a closure.
    fn cache_description(&self) -> Option<String> {
        None
    }
}

impl<A: Animation + ?Sized> Animation for Box<A> {
    fn name(&self) -> String {
        (**self).name()
    }
    fn run_time(&self) -> f64 {
        (**self).run_time()
    }
    fn setup_scene(&mut self, scene: &mut Scene) {
        (**self).setup_scene(scene)
    }
    fn begin(&mut self, scene: &mut Scene) -> Result<()> {
        (**self).begin(scene)
    }
    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> Result<()> {
        (**self).interpolate(scene, alpha)
    }
    fn finish(&mut self, scene: &mut Scene) -> Result<()> {
        (**self).finish(scene)
    }
    fn clean_up(&mut self, scene: &mut Scene) -> Result<()> {
        (**self).clean_up(scene)
    }
    fn auto_add(&self) -> Vec<rnim_mobject::MobjectId> {
        (**self).auto_add()
    }
    fn rate_func_handle(&self) -> Option<rnim_core::rate_functions::RateFunc> {
        (**self).rate_func_handle()
    }
    fn set_rate_func_handle(&mut self, f: rnim_core::rate_functions::RateFunc) {
        (**self).set_rate_func_handle(f)
    }
    fn is_introducer(&self) -> bool {
        (**self).is_introducer()
    }
    fn set_remover(&mut self, remover: bool) {
        (**self).set_remover(remover)
    }
    fn cache_description(&self) -> Option<String> {
        (**self).cache_description()
    }
    fn mobject_ids(&self) -> Vec<rnim_mobject::MobjectId> {
        (**self).mobject_ids()
    }
}

/// What a sink wants done with a segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentAction {
    /// Render and send every frame.
    Render,
    /// The sink already has this segment (cache hit): run the animation without rendering.
    Skip,
}

/// Description of a segment, passed to [`FrameSink::begin_segment`].
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentInfo {
    /// Index into the timeline.
    pub index: usize,
    /// Display name (animation name, `Wait`, `Pause`).
    pub name: String,
    /// Duration in seconds.
    pub run_time: f64,
    /// Number of frames that will be written if rendered.
    pub frame_count: usize,
    /// True when a single frame is repeated.
    pub static_frame: bool,
    /// Content hash identifying the segment (scene state + animation + camera), if cacheable.
    pub hash: Option<String>,
}

/// Receiver of rendered frames (a movie writer, PNG sequence writer, test collector, ...).
pub trait FrameSink {
    /// Called before the frames of a segment. Return [`SegmentAction::Skip`] on a cache hit.
    ///
    /// # Errors
    /// Sink-specific I/O errors.
    fn begin_segment(&mut self, _info: &SegmentInfo) -> Result<SegmentAction> {
        Ok(SegmentAction::Render)
    }
    /// Called once per output frame, in order.
    ///
    /// # Errors
    /// Sink-specific I/O or encoding errors.
    fn write_frame(&mut self, frame: &Frame) -> Result<()>;
    /// Called after the last frame of a segment (also for skipped segments).
    ///
    /// # Errors
    /// Sink-specific I/O or encoding errors.
    fn end_segment(&mut self) -> Result<()> {
        Ok(())
    }
    /// Downcast for sinks that need to finish themselves (e.g. a movie writer
    /// after the scene has streamed frames into it).
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        None
    }
}

/// Sink that keeps every frame in memory (useful for tests).
#[derive(Default)]
pub struct MemorySink {
    /// Frames received so far.
    pub frames: Vec<Frame>,
}

impl FrameSink for MemorySink {
    fn write_frame(&mut self, frame: &Frame) -> Result<()> {
        self.frames.push(frame.clone());
        Ok(())
    }
}
