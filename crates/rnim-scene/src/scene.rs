//! [`Scene`] and the [`Construct`] trait.

use crate::animation::{Animation, FrameSink, SegmentAction, SegmentInfo};
use crate::sound::{Sound, SoundCue};
use crate::timeline::{time_progression, Section, Segment, SegmentKind, Timeline};
use rnim_camera::{Camera, CameraOrientation, PerspectiveCamera};
use rnim_core::config::RenderConfig;
use rnim_core::error::{Result, RnimError};
use rnim_mobject::{Mobject, MobjectId, MobjectTree};
use rnim_render::{CpuRenderer, Frame, Renderer, Simple3DRenderer};
use sha2::{Digest, Sha256};
use std::path::Path;

/// A scene definition: implement `construct` to populate and animate a [`Scene`].
pub trait Construct {
    /// Build the scene (Manim's `Scene.construct`). Use `?` on `scene.play(...)`.
    ///
    /// # Errors
    /// Any [`RnimError`] raised while building or animating the scene.
    fn construct(&self, scene: &mut Scene) -> Result<()>;

    /// The scene object the CLI renders into. Override to install a different
    /// renderer (e.g. [`ThreeDScene::new`] for 3D scenes).
    fn scene(&self, config: RenderConfig) -> Scene {
        Scene::new(config)
    }
}

/// An updater: runs against the scene's mobject tree once per frame with the
/// frame duration (Manim `Mobject.add_updater`).
pub type Updater = Box<dyn FnMut(&mut MobjectTree, f64)>;

/// A scene: mobjects + camera + renderer + timeline.
pub struct Scene {
    /// Arena of all mobjects in the scene.
    pub tree: MobjectTree,
    /// Top-level mobjects in insertion order.
    pub mobjects: Vec<MobjectId>,
    /// The camera.
    pub camera: Camera,
    /// Optional perspective camera for 3D rendering.
    pub camera_3d: Option<PerspectiveCamera>,
    /// The orientation `camera_3d` was built from (kept so ambient rotation and
    /// camera-move animations can interpolate it).
    pub camera_orientation: Option<CameraOrientation>,
    /// Mobjects drawn as a 2D overlay on top of the 3D scene
    /// (`ThreeDScene.add_fixed_in_frame_mobjects`).
    pub fixed_in_frame: Vec<MobjectId>,
    /// Ambient camera rotation rate in radians per second (0 = off).
    pub ambient_rotation_rate: f64,
    /// Render configuration.
    pub config: RenderConfig,
    /// When true, animations run without rendering any frames (`--from_animation_number`,
    /// skipped sections).
    pub skip_animations: bool,
    /// Skip rendering animations with ordinal < this value (`--from_animation_number`).
    pub skip_before: Option<usize>,
    /// Running ordinal of the next `play` (used by `skip_before`).
    pub animation_number: usize,
    renderer: Box<dyn Renderer>,
    sink: Option<Box<dyn FrameSink>>,
    timeline: Timeline,
    time: f64,
    frames_rendered: usize,
    updaters: Vec<(MobjectId, Updater)>,
    /// Sounds scheduled to play during the scene.
    pub sounds: Vec<SoundCue>,
}

impl Scene {
    /// New empty scene using the CPU renderer.
    pub fn new(config: RenderConfig) -> Self {
        let supersample = config.supersample;
        Scene {
            tree: MobjectTree::new(),
            mobjects: Vec::new(),
            camera: Camera::from_config(&config),
            camera_3d: None,
            camera_orientation: None,
            fixed_in_frame: Vec::new(),
            ambient_rotation_rate: 0.0,
            timeline: Timeline::new(config.frame_rate),
            config,
            skip_animations: false,
            skip_before: None,
            animation_number: 0,
            renderer: Box::new(CpuRenderer::new(supersample)),
            sink: None,
            time: 0.0,
            frames_rendered: 0,
            updaters: Vec::new(),
            sounds: Vec::new(),
        }
    }

    /// Replace the renderer (e.g. a GPU backend).
    pub fn set_renderer(&mut self, r: Box<dyn Renderer>) {
        self.renderer = r;
    }

    /// Set the perspective camera for 3D rendering.
    pub fn set_camera_3d(&mut self, cam: PerspectiveCamera) {
        self.camera_3d = Some(cam);
        self.camera_orientation = None;
    }

    /// Set the 3D camera from a Manim-style [`CameraOrientation`]
    /// (`ThreeDScene.set_camera_orientation`).
    pub fn set_camera_orientation(&mut self, o: &CameraOrientation) {
        self.camera_orientation = Some(o.clone());
        self.camera_3d = Some(o.to_camera(self.config.pixel_width, self.config.pixel_height));
    }

    /// Rotate the camera about the y axis at `rate` radians per second on every
    /// rendered frame (`ThreeDScene.begin_ambient_camera_rotation`).
    pub fn begin_ambient_camera_rotation(&mut self, rate: f64) {
        self.ambient_rotation_rate = rate;
    }

    /// Stop an ambient camera rotation (`ThreeDScene.stop_ambient_camera_rotation`).
    pub fn stop_ambient_camera_rotation(&mut self) {
        self.ambient_rotation_rate = 0.0;
    }

    /// Draw `ids` as a 2D overlay on top of the 3D scene, using the regular 2D
    /// camera (`ThreeDScene.add_fixed_in_frame_mobjects`).
    pub fn add_fixed_in_frame_mobjects(&mut self, ids: impl IntoIterator<Item = MobjectId>) {
        self.fixed_in_frame.extend(ids);
    }

    /// Register an updater for `id`: called every animated frame with the frame
    /// duration (Manim `Mobject.add_updater`).
    pub fn add_updater(
        &mut self,
        id: MobjectId,
        f: impl FnMut(&mut MobjectTree, f64) + 'static,
    ) {
        self.updaters.push((id, Box::new(f)));
    }

    /// Remove all updaters of a mobject.
    pub fn remove_updaters(&mut self, id: MobjectId) {
        self.updaters.retain(|(i, _)| *i != id);
    }

    /// Remove every updater.
    pub fn clear_updaters(&mut self) {
        self.updaters.clear();
    }

    /// Schedule a sound to play at `start_time` seconds into the scene
    /// (`Scene.add_sound`).
    pub fn add_sound(&mut self, sound: Sound, start_time: f64) {
        self.sounds.push(SoundCue { sound, start_time });
    }

    /// Run all updaters once with `dt`.
    ///
    /// Called automatically around each animated frame in [`Scene::play`]
    /// (skipped while the animation has `suspend_mobject_updating` set).
    pub fn update_updaters(&mut self, dt: f64) {
        for (_, f) in &mut self.updaters {
            f(&mut self.tree, dt);
        }
    }

    /// Install a frame sink; frames produced by `play`/`wait`/`pause` are sent to it.
    pub fn set_sink(&mut self, sink: Box<dyn FrameSink>) {
        self.sink = Some(sink);
    }

    /// Remove and return the frame sink.
    pub fn take_sink(&mut self) -> Option<Box<dyn FrameSink>> {
        self.sink.take()
    }

    /// The timeline so far.
    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    /// Current scene time in seconds.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// How many frames have actually been rasterized (static waits render once).
    pub fn frames_rendered(&self) -> usize {
        self.frames_rendered
    }

    // ---- mobject management ------------------------------------------------------------

    /// Add a mobject to the scene, returning its id (`Scene.add`).
    pub fn add(&mut self, m: Mobject) -> MobjectId {
        // A builder's root always exists in its own tree.
        let id = self.tree.graft(&m.tree, m.root).unwrap_or_default();
        self.mobjects.push(id);
        id
    }

    /// Put a mobject into the scene's arena *without* displaying it (for animation targets and
    /// mobjects introduced later by `Create`/`FadeIn`).
    pub fn insert(&mut self, m: Mobject) -> MobjectId {
        self.tree.graft(&m.tree, m.root).unwrap_or_default()
    }

    /// Add a mobject already in the scene's tree (`Scene.add`). Like Manim, any of its family
    /// members that are currently top-level are first extracted from the draw list, and the
    /// mobject is appended at the end (drawn on top).
    pub fn add_id(&mut self, id: MobjectId) {
        if !self.tree.contains(id) {
            return;
        }
        let family = self.tree.family(id);
        self.restructure(&family);
        self.mobjects.push(id);
    }

    /// Remove a mobject (`Scene.remove`). If it is nested inside a top-level group, that group is
    /// dissolved into its remaining members, as in Manim.
    pub fn remove(&mut self, id: MobjectId) {
        self.restructure(&[id]);
    }

    /// `restructure_mobjects` / `get_restructured_mobject_list`: drop `to_remove` from the draw
    /// list, replacing any container of a removed mobject by its other members.
    fn restructure(&mut self, to_remove: &[MobjectId]) {
        fn safe(
            tree: &rnim_mobject::MobjectTree,
            list: &[MobjectId],
            set: &[MobjectId],
            out: &mut Vec<MobjectId>,
        ) {
            for &m in list {
                if set.contains(&m) {
                    continue;
                }
                let fam = tree.family(m);
                let inter: Vec<MobjectId> =
                    set.iter().copied().filter(|s| fam.contains(s)).collect();
                if inter.is_empty() {
                    out.push(m);
                } else {
                    safe(tree, tree.children(m), &inter, out);
                }
            }
        }
        let mut out = Vec::new();
        safe(&self.tree, &self.mobjects, to_remove, &mut out);
        self.mobjects = out;
    }

    /// Replace `old` by `new` at the same position in the draw list (`Scene.replace`).
    pub fn replace(&mut self, old: MobjectId, new: MobjectId) {
        if let Some(i) = self.mobjects.iter().position(|&m| m == old) {
            self.mobjects[i] = new;
        } else {
            self.mobjects.push(new);
        }
    }

    /// Move `id` to the end of the draw list so it is drawn on top (`bring_to_front`).
    pub fn bring_to_front(&mut self, id: MobjectId) {
        self.mobjects.retain(|&m| m != id);
        self.mobjects.push(id);
    }

    /// Move `id` to the start of the draw list (`bring_to_back`).
    pub fn bring_to_back(&mut self, id: MobjectId) {
        self.mobjects.retain(|&m| m != id);
        self.mobjects.insert(0, id);
    }

    /// Remove everything (`Scene.clear`).
    pub fn clear(&mut self) {
        self.mobjects.clear();
    }

    /// Top-level mobjects (`get_mobjects`).
    pub fn get_mobjects(&self) -> &[MobjectId] {
        &self.mobjects
    }

    /// Every family member of every top-level mobject (`get_mobject_family_members`).
    pub fn get_mobject_family_members(&self) -> Vec<MobjectId> {
        self.mobjects
            .iter()
            .flat_map(|&m| self.tree.family(m))
            .collect()
    }

    // ---- rendering ------------------------------------------------------------------------

    /// Render the current state to a frame.
    ///
    /// # Errors
    /// Renderer errors (e.g. zero-sized pixel dimensions).
    pub fn render_frame(&mut self) -> Result<Frame> {
        self.frames_rendered += 1;
        if self.ambient_rotation_rate != 0.0 {
            if let Some(o) = self.camera_orientation.as_mut() {
                o.theta += self.ambient_rotation_rate / self.config.frame_rate as f64;
                self.camera_3d = Some(o.to_camera(self.config.pixel_width, self.config.pixel_height));
            }
        }
        if let Some(ref cam3d) = self.camera_3d {
            let mut frame =
                self.renderer.render_frame_3d(&self.tree, &self.mobjects, cam3d)?;
            if !self.fixed_in_frame.is_empty() {
                // Fixed-in-frame content is 2D; always draw it with the CPU renderer.
                let mut overlay_renderer = CpuRenderer::new(self.config.supersample);
                let overlay = overlay_renderer.render_overlay(
                    &self.tree,
                    &self.fixed_in_frame,
                    &self.camera,
                )?;
                frame.overlay(&overlay);
            }
            Ok(frame)
        } else {
            self.renderer
                .render_frame(&self.tree, &self.mobjects, &self.camera)
        }
    }

    /// Render and save the current frame as PNG.
    ///
    /// # Errors
    /// Render or I/O errors.
    pub fn save_last_frame(&mut self, path: &Path) -> Result<()> {
        self.render_frame()?.write_png(path)
    }

    fn emit(&mut self, frame: &Frame) -> Result<()> {
        if let Some(s) = self.sink.as_mut() {
            s.write_frame(frame)?;
        }
        Ok(())
    }

    // ---- timeline ----------------------------------------------------------------------

    fn push_segment(
        &mut self,
        kind: SegmentKind,
        run_time: f64,
        frame_count: usize,
        static_frame: bool,
        hash: Option<String>,
    ) {
        let section = self.timeline.sections.len() - 1;
        let skipped = self.skip_animations || self.timeline.sections[section].skip_animations;
        self.timeline.segments.push(Segment {
            kind,
            start_time: self.time,
            run_time,
            frame_count,
            static_frame,
            skipped,
            cached: false,
            hash,
            section,
        });
        self.time += run_time;
    }

    /// Ask the sink about the segment just pushed. Returns whether frames should be rendered.
    fn open_segment(&mut self, skip: bool) -> Result<bool> {
        if skip {
            return Ok(false);
        }
        let idx = self.timeline.segments.len() - 1;
        let seg = &self.timeline.segments[idx];
        let info = SegmentInfo {
            index: idx,
            name: match &seg.kind {
                SegmentKind::Play(n) => n.clone(),
                SegmentKind::Wait => "Wait".into(),
                SegmentKind::Pause => "Pause".into(),
            },
            run_time: seg.run_time,
            frame_count: seg.frame_count,
            static_frame: seg.static_frame,
            hash: seg.hash.clone(),
        };
        let action = match self.sink.as_mut() {
            Some(s) => s.begin_segment(&info)?,
            None => SegmentAction::Render,
        };
        if action == SegmentAction::Skip {
            self.timeline.segments[idx].cached = true;
            return Ok(false);
        }
        Ok(true)
    }

    fn close_segment(&mut self, opened: bool) -> Result<()> {
        if opened {
            if let Some(s) = self.sink.as_mut() {
                s.end_segment()?;
            }
        }
        Ok(())
    }

    fn hashing_enabled(&self) -> bool {
        self.sink.is_some() && !self.effective_skip()
    }

    /// Hash of the full scene state (config, camera, every mobject in draw order) plus
    /// `extra` text and the content of `extra_ids`. Used as the animation-cache key.
    pub fn state_hash(&self, extra: &str, extra_ids: &[MobjectId]) -> String {
        scene_hash(self, extra, extra_ids)
    }

    fn effective_skip(&self) -> bool {
        self.skip_animations
            || self
                .timeline
                .sections
                .last()
                .is_some_and(|s| s.skip_animations)
    }

    /// Skip rendering animations numbered `< n` (`--from_animation_number`). The
    /// animations still run (their end state is kept) but produce no frames.
    pub fn set_from_animation_number(&mut self, n: usize) {
        self.skip_before = Some(n);
    }

    /// Start a new section (`Scene.next_section`). Sections with `skip_animations` are not
    /// rendered.
    pub fn next_section(&mut self, name: &str, skip_animations: bool) {
        let first_segment = self.timeline.segments.len();
        // An empty trailing section is replaced rather than left dangling.
        if self
            .timeline
            .sections
            .last()
            .is_some_and(|s| s.first_segment == first_segment)
        {
            self.timeline.sections.pop();
        }
        self.timeline.sections.push(Section {
            name: name.to_string(),
            skip_animations,
            first_segment,
        });
    }

    /// Play an animation (`Scene.play`): `begin`, one interpolated frame per tick of
    /// [`time_progression`], then `finish` and `clean_up`.
    ///
    /// # Errors
    /// [`RnimError::OutOfRange`] for a non-positive run time; render and sink errors.
    pub fn play<A: Animation>(&mut self, mut anim: A) -> Result<()> {
        let run_time = anim.run_time();
        if run_time <= 0.0 || !run_time.is_finite() {
            return Err(RnimError::OutOfRange {
                name: "run_time",
                value: run_time,
                expected: "a positive, finite number of seconds",
            });
        }
        let times = time_progression(run_time, self.config.frame_rate);
        let anim_number = self.animation_number;
        self.animation_number += 1;
        let skip = self.effective_skip()
            || self.skip_before.is_some_and(|n| anim_number < n);
        let hash = if self.hashing_enabled() {
            anim.cache_description()
                .map(|d| self.state_hash(&format!("play|{d}|{run_time}"), &anim.mobject_ids()))
        } else {
            None
        };
        for id in anim.auto_add() {
            if !self.get_mobject_family_members().contains(&id) {
                self.add_id(id);
            }
        }
        anim.setup_scene(self);
        anim.begin(self)?;
        self.push_segment(
            SegmentKind::Play(anim.name()),
            run_time,
            times.len(),
            false,
            hash,
        );
        let render = self.open_segment(skip)?;
        if render {
            let dt = 1.0 / self.config.frame_rate as f64;
            let suspend = anim.suspend_mobject_updating();
            for t in &times {
                if !suspend {
                    self.update_updaters(dt);
                }
                anim.interpolate(self, t / run_time)?;
                let frame = self.render_frame()?;
                self.emit(&frame)?;
            }
        }
        anim.finish(self)?;
        anim.clean_up(self)?;
        self.close_segment(render)?;
        Ok(())
    }

    /// Build an animation that needs the scene (`Flash::new(scene, ..)`, `Circumscribe`, ...) and
    /// play it. A constructor taking `&mut Scene` cannot be written inline inside
    /// `scene.play(..)` (two mutable borrows), so pass a closure instead:
    /// `scene.play_with(|s| Flash::new(s, point))?`.
    ///
    /// # Errors
    /// See [`Scene::play`].
    pub fn play_with<A: Animation>(&mut self, build: impl FnOnce(&mut Scene) -> A) -> Result<()> {
        let anim = build(self);
        self.play(anim)
    }

    /// Like [`Scene::play_with`] for constructors that can fail
    /// (`TransformMatchingShapes::new`).
    ///
    /// # Errors
    /// The constructor's error, or see [`Scene::play`].
    pub fn try_play_with<A: Animation>(
        &mut self,
        build: impl FnOnce(&mut Scene) -> Result<A>,
    ) -> Result<()> {
        let anim = build(self)?;
        self.play(anim)
    }

    /// Hold the current frame for `duration` seconds (`Scene.wait`). Without updaters this
    /// renders a single frame and repeats it.
    ///
    /// # Errors
    /// [`RnimError::OutOfRange`] for a negative duration; render and sink errors.
    pub fn wait(&mut self, duration: f64) -> Result<()> {
        self.hold(SegmentKind::Wait, duration)
    }

    /// Like [`Scene::wait`] but updaters stay frozen (`Scene.pause`).
    ///
    /// # Errors
    /// See [`Scene::wait`].
    pub fn pause(&mut self, duration: f64) -> Result<()> {
        self.hold(SegmentKind::Pause, duration)
    }

    fn hold(&mut self, kind: SegmentKind, duration: f64) -> Result<()> {
        if duration < 0.0 || !duration.is_finite() {
            return Err(RnimError::OutOfRange {
                name: "duration",
                value: duration,
                expected: "a non-negative, finite number of seconds",
            });
        }
        let n = time_progression(duration, self.config.frame_rate).len();
        let skip = self.effective_skip();
        let hash = if self.hashing_enabled() {
            Some(self.state_hash(&format!("hold|{kind:?}|{duration}"), &[]))
        } else {
            None
        };
        // `Wait` re-renders per frame (updaters may move things); `Pause`
        // repeats a single static frame.
        let static_frame = kind == SegmentKind::Pause;
        self.push_segment(kind.clone(), duration, n, static_frame, hash);
        let render = self.open_segment(skip || n == 0)?;
        if render {
            match kind {
                // Manim `Scene.wait` advances updaters every frame (the frame
                // is re-rendered); `Pause` (frozen wait) repeats one frame.
                SegmentKind::Wait => {
                    let dt = 1.0 / self.config.frame_rate as f64;
                    for _ in 0..n {
                        self.update_updaters(dt);
                        let frame = self.render_frame()?;
                        self.emit(&frame)?;
                    }
                }
                _ => {
                    let frame = self.render_frame()?;
                    for _ in 0..n {
                        self.emit(&frame)?;
                    }
                }
            }
        }
        self.close_segment(render)
    }

    /// Wait until `stop` returns true, checked after every frame, for at most `max_time`
    /// seconds (`Scene.wait_until`). Returns the time actually waited.
    ///
    /// # Errors
    /// Render and sink errors.
    pub fn wait_until(
        &mut self,
        mut stop: impl FnMut(&Scene) -> bool,
        max_time: f64,
    ) -> Result<f64> {
        let times = time_progression(max_time, self.config.frame_rate);
        let skip = self.effective_skip();
        let start = self.time;
        // The duration is only known at the end, so the segment is registered afterwards and
        // the sink sees it as an uncached, hashless segment.
        let mut frames_out: Vec<Frame> = Vec::new();
        let mut frames = 0;
        for _ in &times {
            frames += 1;
            if !skip {
                frames_out.push(self.render_frame()?);
            }
            if stop(self) {
                break;
            }
        }
        let waited = frames as f64 / self.config.frame_rate as f64;
        self.push_segment(SegmentKind::Wait, waited, frames, false, None);
        let render = self.open_segment(skip)?;
        if render {
            for f in &frames_out {
                self.emit(f)?;
            }
        }
        self.close_segment(render)?;
        Ok(self.time - start)
    }
}

/// A scene wired for 3D rendering: a [`Scene`] with the software 3D renderer
/// (`Simple3DRenderer`) already installed. User scenes written against the
/// [`Construct`] trait still receive a `&mut Scene`; the 3D camera API
/// (`set_camera_orientation`, ambient rotation, fixed-in-frame overlays) lives
/// on [`Scene`] itself.
pub struct ThreeDScene;

impl ThreeDScene {
    /// A new 3D-capable scene with the CPU renderer.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(config: RenderConfig) -> Scene {
        let mut scene = Scene::new(config);
        scene.set_renderer(Box::new(Simple3DRenderer::new()));
        scene
    }
}

fn hash_f64s(h: &mut Sha256, v: impl IntoIterator<Item = f64>) {
    for x in v {
        h.update(x.to_bits().to_le_bytes());
    }
}

fn hash_node(h: &mut Sha256, tree: &MobjectTree, id: MobjectId, order: &[MobjectId]) {
    let n = tree.node(id);
    h.update([n.kind as u8]);
    h.update(n.name.as_bytes());
    h.update(n.points.len().to_le_bytes());
    for p in &n.points {
        hash_f64s(h, [p.x, p.y, p.z]);
    }
    let st = &n.style;
    for list in [&st.fill, &st.stroke, &st.background_stroke] {
        h.update(list.len().to_le_bytes());
        for c in list.iter() {
            hash_f64s(h, c.to_rgba());
        }
    }
    hash_f64s(
        h,
        [
            st.stroke_width,
            st.background_stroke_width,
            st.sheen_factor,
            st.sheen_direction.x,
            st.sheen_direction.y,
            st.sheen_direction.z,
        ],
    );
    h.update([
        st.cap_style as u8,
        st.joint_type as u8,
        st.shade_in_3d as u8,
    ]);
    h.update(n.z_index.to_le_bytes());
    let idx = |m: &MobjectId| {
        order
            .iter()
            .position(|o| o == m)
            .map_or(u64::MAX, |i| i as u64)
    };
    h.update(n.children.len().to_le_bytes());
    for c in &n.children {
        h.update(idx(c).to_le_bytes());
    }
    if let Some(t) = &n.tipable {
        h.update(t.tip.as_ref().map_or(u64::MAX, idx).to_le_bytes());
        h.update(t.start_tip.as_ref().map_or(u64::MAX, idx).to_le_bytes());
    }
}

/// See [`Scene::state_hash`].
pub fn scene_hash(scene: &Scene, extra: &str, extra_ids: &[MobjectId]) -> String {
    let mut h = Sha256::new();
    let c = &scene.config;
    h.update(c.pixel_width.to_le_bytes());
    h.update(c.pixel_height.to_le_bytes());
    h.update(c.frame_rate.to_le_bytes());
    hash_f64s(
        &mut h,
        [
            c.frame_height,
            c.background_color.r,
            c.background_color.g,
            c.background_color.b,
            c.background_color.a,
        ],
    );
    let cam = &scene.camera;
    hash_f64s(
        &mut h,
        [
            cam.frame_center.x,
            cam.frame_center.y,
            cam.frame_center.z,
            cam.frame_width,
            cam.frame_height,
        ],
    );
    let mut order: Vec<MobjectId> = Vec::new();
    for &m in scene.mobjects.iter().chain(extra_ids.iter()) {
        for f in scene.tree.family(m) {
            if !order.contains(&f) {
                order.push(f);
            }
        }
    }
    h.update(scene.mobjects.len().to_le_bytes());
    for m in &scene.mobjects {
        h.update((order.iter().position(|o| o == m).unwrap_or(0) as u64).to_le_bytes());
    }
    for &id in &order {
        hash_node(&mut h, &scene.tree, id, &order);
    }
    h.update(extra.as_bytes());
    let digest = h.finalize();
    digest.iter().take(12).map(|b| format!("{b:02x}")).collect()
}


#[cfg(test)]
mod test_3d {
    use super::*;
    use rnim_camera::{CameraOrientation, PerspectiveCamera};
    use rnim_core::config::RenderConfig;
    use rnim_mobject::prelude::*;
    use rnim_render::Simple3DRenderer;

    #[test]
    fn sphere_renders_3d() {
        let config = RenderConfig::from_quality(rnim_core::config::Quality::Low);
        let mut scene = Scene::new(config);
        scene.set_renderer(Box::new(Simple3DRenderer::new()));
        scene.set_camera_3d(PerspectiveCamera::with_focal_length(
            Vec3::new(0.0, 0.0, -5.0),
            Vec3::ZERO,
            Vec3::Y,
            100.0,
            640,
            480,
        ));
        let sphere = Sphere::new(1.0, Vec3::ZERO);
        let _id = scene.add(sphere);
        let frame = scene.render_frame().unwrap();
        assert_eq!(frame.width, 640);
        assert_eq!(frame.height, 480);
        // Should have some non-background pixels (sphere is white on black)
        let lit = frame
            .rgba
            .chunks_exact(4)
            .filter(|p| p[0] > 10 || p[1] > 10 || p[2] > 10)
            .count();
        assert!(lit > 100, "sphere should produce visible pixels, got {}", lit);
    }

    #[test]
    fn cube_renders_3d() {
        let config = RenderConfig::from_quality(rnim_core::config::Quality::Low);
        let mut scene = Scene::new(config);
        scene.set_renderer(Box::new(Simple3DRenderer::new()));
        scene.set_camera_3d(PerspectiveCamera::with_focal_length(
            Vec3::new(0.0, 0.0, -5.0),
            Vec3::ZERO,
            Vec3::Y,
            100.0,
            640,
            480,
        ));
        let cube = Cube::new(2.0, Vec3::ZERO);
        let _id = scene.add(cube);
        let frame = scene.render_frame().unwrap();
        let lit = frame
            .rgba
            .chunks_exact(4)
            .filter(|p| p[0] > 10 || p[1] > 10 || p[2] > 10)
            .count();
        assert!(lit > 100, "cube should produce visible pixels, got {}", lit);
    }

    #[test]
    fn orientation_sets_camera() {
        let scene = Scene::new(RenderConfig::from_quality(rnim_core::config::Quality::Low));
        let mut scene = ThreeDScene::new(scene.config.clone());
        let o = CameraOrientation::default();
        scene.set_camera_orientation(&o);
        let cam = scene.camera_3d.as_ref().unwrap();
        assert!((cam.position - o.position()).length() < 1e-9);
        assert!(scene.camera_orientation.is_some());
    }

    #[test]
    fn ambient_rotation_advances_theta() {
        let config = RenderConfig::from_quality(rnim_core::config::Quality::Low);
        let mut scene = ThreeDScene::new(config);
        scene.set_camera_orientation(&CameraOrientation::default());
        let t0 = scene.camera_orientation.as_ref().unwrap().theta;
        scene.begin_ambient_camera_rotation(std::f64::consts::TAU / 4.0);
        let _ = scene.render_frame().unwrap();
        let t1 = scene.camera_orientation.as_ref().unwrap().theta;
        let dt = std::f64::consts::TAU / 4.0 / scene.config.frame_rate as f64;
        assert!((t1 - t0 - dt).abs() < 1e-12, "{t0} -> {t1}, expected +{dt}");
        scene.stop_ambient_camera_rotation();
        let t2 = scene.camera_orientation.as_ref().unwrap().theta;
        let _ = scene.render_frame().unwrap();
        assert_eq!(scene.camera_orientation.as_ref().unwrap().theta, t2);
    }

    #[test]
    fn fixed_in_frame_overlays_on_3d() {
        let config = RenderConfig::from_quality(rnim_core::config::Quality::Low);
        let mut scene = ThreeDScene::new(config);
        scene.set_camera_orientation(&CameraOrientation::default());
        scene.add(Sphere::new(1.0, Vec3::ZERO));
        let base = scene.render_frame().unwrap();
        // A white square pinned to the 2D frame center.
        let sq = Square::new().set_fill(YELLOW, 1.0);
        let id = scene.add(sq);
        scene.add_fixed_in_frame_mobjects([id]);
        let with = scene.render_frame().unwrap();
        let changed = base
            .rgba
            .chunks_exact(4)
            .zip(with.rgba.chunks_exact(4))
            .filter(|(a, b)| a[..3] != b[..3])
            .count();
        assert!(changed > 100, "overlay should change pixels, got {changed}");
    }

    #[test]
    fn overlay_renderer_draws() {
        let config = RenderConfig::from_quality(rnim_core::config::Quality::Low);
        let scene = ThreeDScene::new(config);
        let sq = Square::new().set_fill(YELLOW, 1.0);
        let mut tree = rnim_mobject::MobjectTree::new();
        let id = tree.graft(&sq.tree, sq.root).unwrap();
        let ov = rnim_render::CpuRenderer::new(1)
            .render_overlay(&tree, &[id], &scene.camera)
            .unwrap();
        let lit = ov.rgba.chunks_exact(4).filter(|p| p[3] > 10).count();
        assert!(lit > 100, "overlay renderer drew only {lit} pixels");
    }
}

