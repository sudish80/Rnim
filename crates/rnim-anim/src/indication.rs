//! Indication animations (`manim.animation.indication`, `specialized`).

use crate::anim::{Anim, Behavior, Ctx, Options};
use crate::anims;
use crate::composition::{AnimationGroup, LaggedStart, Succession};
use crate::creation::{require_vectorized, Create, Uncreate};
use crate::fading::{FadeIn, FadeOut};
use crate::movement::HomotopyB;
use crate::transform::{Restore, TransformB};
use crate::update::UpdateFromFunc;
use rnim_core::bezier::{interpolate, inverse_interpolate};
use rnim_core::color::{manim_colors::*, ManimColor};
use rnim_core::constants::*;
use rnim_core::error::Result;
use rnim_core::rate_functions::{self, RateFunc};
use rnim_core::space_ops::normalize;
use rnim_core::Vec3;
use rnim_mobject::prelude::{Circle, Dot, Line, Rectangle};
use rnim_mobject::{About, MobjectId, MobjectTree};
use rnim_scene::{Animation, Scene};

// ------------------------------------------------------------------------------------------
// ShowPassingFlash

struct PassingFlashB {
    time_width: f64,
}

impl Behavior for PassingFlashB {
    fn class(&self) -> &'static str {
        "ShowPassingFlash"
    }
    fn describe(&self) -> Option<String> {
        Some(format!("{}", self.time_width))
    }
    fn validate(&self, tree: &MobjectTree, m: MobjectId) -> Result<()> {
        require_vectorized("ShowPassingFlash", tree, m)
    }
    fn interpolate_submobject(&mut self, scene: &mut Scene, mobs: &[MobjectId], alpha: f64) {
        let tw = self.time_width;
        let upper = interpolate(0.0, 1.0 + tw, alpha);
        let lower = upper - tw;
        scene
            .tree
            .pointwise_become_partial(mobs[0], mobs[1], lower.max(0.0), upper.min(1.0));
    }
    fn clean_up(&mut self, scene: &mut Scene, ctx: &Ctx<'_>) {
        let a = scene.tree.family_members_with_points(ctx.mobject);
        let b = scene.tree.family_members_with_points(ctx.starting);
        for (m, s) in a.into_iter().zip(b) {
            scene.tree.pointwise_become_partial(m, s, 0.0, 1.0);
        }
    }
}

/// `ShowPassingFlash`: a window of the path travels along it, then the mobject is removed.
pub struct ShowPassingFlash;

impl ShowPassingFlash {
    /// `time_width = 0.1`.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, 0.1)
    }
    /// With an explicit `time_width` (fraction of the path visible at once).
    pub fn with(mobject: MobjectId, time_width: f64) -> Anim {
        Anim::new(
            mobject,
            Options {
                remover: true,
                introducer: true,
                ..Default::default()
            },
            PassingFlashB { time_width },
        )
    }
}

/// `ShowCreationThenDestruction`: [`ShowPassingFlash`] with `time_width = 2` (draws the whole
/// path, then erases it). Not part of Manim CE 0.19.1 (it comes from ManimGL); kept as an
/// extension.
pub struct ShowCreationThenDestruction;

impl ShowCreationThenDestruction {
    /// Draw then erase `mobject`.
    pub fn new(mobject: MobjectId) -> Anim {
        ShowPassingFlash::with(mobject, 2.0).name("ShowCreationThenDestruction")
    }
}

/// `ShowCreationThenFadeOut`: [`Create`] then [`FadeOut`]. A ManimGL animation kept as an
/// extension.
pub struct ShowCreationThenFadeOut;

impl ShowCreationThenFadeOut {
    /// Draw `mobject`, then fade it out.
    pub fn new(mobject: MobjectId) -> AnimationGroup {
        Succession::new(anims![Create::new(mobject), FadeOut::new(mobject)])
    }
}

/// `ShowPassingFlashWithThinningStrokeWidth`: a flash whose tail thins out.
pub struct ShowPassingFlashWithThinningStrokeWidth;

impl ShowPassingFlashWithThinningStrokeWidth {
    /// `n_segments = 10`, `time_width = 0.1`.
    pub fn new(scene: &mut Scene, vmobject: MobjectId) -> AnimationGroup {
        Self::with(scene, vmobject, 10, 0.1)
    }
    /// With explicit segment count and maximum time width.
    pub fn with(
        scene: &mut Scene,
        vmobject: MobjectId,
        n_segments: usize,
        time_width: f64,
    ) -> AnimationGroup {
        let max_stroke = scene.tree.get_stroke_width(vmobject);
        let lin = |a: f64, b: f64, i: usize| {
            if n_segments > 1 {
                a + (b - a) * i as f64 / (n_segments - 1) as f64
            } else {
                a
            }
        };
        let mut anims: Vec<Box<dyn Animation>> = Vec::new();
        let mut owned = Vec::new();
        for i in 0..n_segments {
            let (sw, tw) = (lin(0.0, max_stroke, i), lin(time_width, 0.0, i));
            let Ok(c) = scene.tree.copy(vmobject) else {
                continue;
            };
            scene.tree.set_stroke(c, None, Some(sw), None, false, true);
            owned.push(c);
            anims.push(Box::new(ShowPassingFlash::with(c, tw)));
        }
        AnimationGroup::new(anims).remover(true).with_owned(owned)
    }
}

// ------------------------------------------------------------------------------------------
// Flash

/// Options for [`Flash`].
#[derive(Clone, Copy, Debug)]
pub struct FlashOptions {
    /// Length of each ray (default 0.2).
    pub line_length: f64,
    /// Number of rays (default 12).
    pub num_lines: usize,
    /// Distance of the rays from the point (default 0.1).
    pub flash_radius: f64,
    /// Ray stroke width (default 3).
    pub line_stroke_width: f64,
    /// Ray color (default yellow).
    pub color: ManimColor,
    /// Passing-flash time width (default 1).
    pub time_width: f64,
    /// Run time of each ray (default 1).
    pub run_time: f64,
}

impl Default for FlashOptions {
    fn default() -> Self {
        FlashOptions {
            line_length: 0.2,
            num_lines: 12,
            flash_radius: 0.1,
            line_stroke_width: 3.0,
            color: YELLOW,
            time_width: 1.0,
            run_time: 1.0,
        }
    }
}

/// `Flash`: rays shoot out of a point.
pub struct Flash;

impl Flash {
    /// A yellow flash at `point`.
    pub fn new(scene: &mut Scene, point: Vec3) -> AnimationGroup {
        Self::with(scene, point, FlashOptions::default())
    }
    /// A flash with explicit options.
    pub fn with(scene: &mut Scene, point: Vec3, o: FlashOptions) -> AnimationGroup {
        let n_angles = (TAU / (TAU / o.num_lines as f64)).ceil() as usize;
        let mut ids = Vec::new();
        let mut anims: Vec<Box<dyn Animation>> = Vec::new();
        for i in 0..n_angles {
            let angle = i as f64 * (TAU / o.num_lines as f64);
            let mut line = Line::new(point, point + o.line_length * RIGHT)
                .shift(o.flash_radius * RIGHT)
                .set_color(o.color)
                .set_stroke_width(o.line_stroke_width);
            line.tree.rotate(line.root, angle, OUT, About::Point(point));
            let id = scene.insert(line);
            ids.push(id);
            anims.push(Box::new(
                ShowPassingFlash::with(id, o.time_width).run_time(o.run_time),
            ));
        }
        AnimationGroup::new(anims).with_owned(ids)
    }
}

// ------------------------------------------------------------------------------------------
// FocusOn, Indicate

/// `FocusOn`: a translucent spotlight shrinks onto a point.
pub struct FocusOn;

impl FocusOn {
    /// Spotlight (opacity 0.2, grey) onto `point`, 2 seconds.
    pub fn new(scene: &mut Scene, point: Vec3) -> Anim {
        Self::with(scene, point, 0.2, GREY)
    }
    /// With explicit `opacity` and `color`.
    pub fn with(scene: &mut Scene, point: Vec3, opacity: f64, color: ManimColor) -> Anim {
        let radius = scene.camera.frame_x_radius() + scene.camera.frame_y_radius();
        let mut dot = Dot::with(ORIGIN, radius, WHITE);
        dot.tree
            .set_stroke(dot.root, None, Some(0.0), None, false, true);
        dot.tree.set_fill(dot.root, Some(color), Some(0.0), true);
        let start = scene.insert(dot);
        let mut b = TransformB::new(
            "FocusOn",
            Some(format!("{point:?}|{opacity}|{:?}", color.to_rgba())),
            Box::new(move |scene: &mut Scene, _| {
                let mut little = Dot::with(ORIGIN, 0.0, WHITE);
                little
                    .tree
                    .set_fill(little.root, Some(color), Some(opacity), true);
                little
                    .tree
                    .move_to(little.root, point, Vec3::ZERO, Vec3::ONE);
                Ok((scene.insert(little), true))
            }),
        );
        b.extra = vec![];
        Anim::new(
            start,
            Options {
                run_time: 2.0,
                remover: true,
                ..Default::default()
            },
            b,
        )
    }
}

/// `Indicate`: briefly scale up and recolor.
pub struct Indicate;

impl Indicate {
    /// `scale_factor = 1.2`, yellow.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, 1.2, YELLOW)
    }
    /// With explicit scale and color.
    pub fn with(mobject: MobjectId, scale_factor: f64, color: ManimColor) -> Anim {
        let b = TransformB::new(
            "Indicate",
            Some(format!("{scale_factor}|{:?}", color.to_rgba())),
            Box::new(move |scene: &mut Scene, m| {
                let t = scene.tree.copy(m)?;
                scene.tree.scale(t, scale_factor, About::default());
                scene.tree.set_color(t, color, true);
                Ok((t, true))
            }),
        );
        Anim::new(
            mobject,
            Options {
                rate_func: RateFunc::new(rate_functions::there_and_back),
                ..Default::default()
            },
            b,
        )
    }
}

// ------------------------------------------------------------------------------------------
// ApplyWave, Wiggle

/// Options for [`ApplyWave`].
#[derive(Clone)]
pub struct WaveOptions {
    /// Direction of the nudge (default `UP`).
    pub direction: Vec3,
    /// Height of the wave (default 0.2).
    pub amplitude: f64,
    /// Wave profile (default `smooth`).
    pub wave_func: RateFunc,
    /// Width of the wave front relative to the mobject (default 1).
    pub time_width: f64,
    /// Number of ripples (default 1).
    pub ripples: usize,
}

impl Default for WaveOptions {
    fn default() -> Self {
        WaveOptions {
            direction: UP,
            amplitude: 0.2,
            wave_func: RateFunc::new(rate_functions::smooth),
            time_width: 1.0,
            ripples: 1,
        }
    }
}

/// `ApplyWave`: a wave passes through the mobject.
pub struct ApplyWave;

impl ApplyWave {
    /// Default wave, 2 seconds.
    pub fn new(scene: &Scene, mobject: MobjectId) -> Anim {
        Self::with(scene, mobject, WaveOptions::default())
    }
    /// A wave with explicit options. The mobject's horizontal extent is measured now.
    pub fn with(scene: &Scene, mobject: MobjectId, o: WaveOptions) -> Anim {
        let x_min = scene.tree.get_left(mobject).x;
        let x_max = scene.tree.get_right(mobject).x;
        let vect = o.amplitude * normalize(o.direction);
        let ripples = o.ripples as f64;
        let wave_func = o.wave_func.clone();
        let wave = move |t: f64| -> f64 {
            let t = 1.0 - t;
            if t >= 1.0 || t <= 0.0 {
                return 0.0;
            }
            let phases = ripples * 2.0;
            let phase = (t * phases) as i64;
            if phase == 0 {
                wave_func.call(t * phases)
            } else if phase as f64 == phases - 1.0 {
                let t = t - phase as f64 / phases;
                (1.0 - wave_func.call(t * phases)) * (2.0 * (ripples % 2.0) - 1.0)
            } else {
                let phase = ((phase - 1) as f64 / 2.0) as i64;
                let t = t - (2 * phase + 1) as f64 / phases;
                (1.0 - 2.0 * wave_func.call(t * ripples)) * (1.0 - 2.0 * (phase % 2) as f64)
            }
        };
        let time_width = o.time_width;
        let homotopy = move |x: f64, y: f64, z: f64, t: f64| {
            let upper = interpolate(0.0, 1.0 + time_width, t);
            let lower = upper - time_width;
            let relative_x = inverse_interpolate(x_min, x_max, x);
            let wave_phase = inverse_interpolate(lower, upper, relative_x);
            let nudge = wave(wave_phase) * vect;
            (x + nudge.x, y + nudge.y, z + nudge.z)
        };
        Anim::new(
            mobject,
            Options {
                run_time: 2.0,
                ..Default::default()
            },
            HomotopyB {
                f: Box::new(homotopy),
                class: "ApplyWave",
            },
        )
    }
}

struct WiggleB {
    scale_value: f64,
    rotation_angle: f64,
    n_wiggles: f64,
    scale_about: Option<Vec3>,
    rotate_about: Option<Vec3>,
}

impl Behavior for WiggleB {
    fn class(&self) -> &'static str {
        "Wiggle"
    }
    fn describe(&self) -> Option<String> {
        Some(format!(
            "{}|{}|{}|{:?}|{:?}",
            self.scale_value,
            self.rotation_angle,
            self.n_wiggles,
            self.scale_about,
            self.rotate_about
        ))
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        let families: Vec<Vec<MobjectId>> = [ctx.mobject, ctx.starting]
            .iter()
            .map(|&m| scene.tree.family_members_with_points(m))
            .collect();
        let n = families[0].len().min(families[1].len());
        for (i, (&m, &s)) in families[0].iter().zip(&families[1]).enumerate() {
            let sub = ctx.opts.sub_alpha(alpha, i, n);
            let pts = scene.tree.points_vec(s);
            scene.tree.set_points(m, pts);
            let center = |scene: &Scene| scene.tree.get_center(ctx.mobject);
            let sc = self.scale_about.unwrap_or_else(|| center(scene));
            scene.tree.scale(
                m,
                interpolate(1.0, self.scale_value, rate_functions::there_and_back(sub)),
                About::Point(sc),
            );
            let rc = self.rotate_about.unwrap_or_else(|| center(scene));
            scene.tree.rotate(
                m,
                rate_functions::wiggle_with(sub, self.n_wiggles) * self.rotation_angle,
                OUT,
                About::Point(rc),
            );
        }
        Ok(())
    }
}

/// `Wiggle`: scale and rotate back and forth.
pub struct Wiggle;

impl Wiggle {
    /// `scale_value = 1.1`, `rotation_angle = 0.01 * TAU`, 6 wiggles, 2 seconds.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, 1.1, 0.01 * TAU, 6, None, None)
    }
    /// With explicit parameters; pivots default to the mobject's center.
    pub fn with(
        mobject: MobjectId,
        scale_value: f64,
        rotation_angle: f64,
        n_wiggles: usize,
        scale_about_point: Option<Vec3>,
        rotate_about_point: Option<Vec3>,
    ) -> Anim {
        Anim::new(
            mobject,
            Options {
                run_time: 2.0,
                ..Default::default()
            },
            WiggleB {
                scale_value,
                rotation_angle,
                n_wiggles: n_wiggles as f64,
                scale_about: scale_about_point,
                rotate_about: rotate_about_point,
            },
        )
    }
}

// ------------------------------------------------------------------------------------------
// Circumscribe, Blink, Broadcast

/// Shape drawn by [`Circumscribe`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CircumscribeShape {
    /// A surrounding rectangle.
    Rectangle,
    /// A surrounding circle.
    Circle,
}

/// Options for [`Circumscribe`].
#[derive(Clone, Copy, Debug)]
pub struct CircumscribeOptions {
    /// Frame shape (default rectangle).
    pub shape: CircumscribeShape,
    /// Fade the frame in instead of drawing it.
    pub fade_in: bool,
    /// Fade the frame out instead of erasing it.
    pub fade_out: bool,
    /// Passing-flash time width (default 0.3).
    pub time_width: f64,
    /// Gap between mobject and frame (default `SMALL_BUFF`).
    pub buff: f64,
    /// Frame color (default yellow).
    pub color: ManimColor,
    /// Total run time (default 1).
    pub run_time: f64,
    /// Frame stroke width (default 4).
    pub stroke_width: f64,
}

impl Default for CircumscribeOptions {
    fn default() -> Self {
        CircumscribeOptions {
            shape: CircumscribeShape::Rectangle,
            fade_in: false,
            fade_out: false,
            time_width: 0.3,
            buff: SMALL_BUFF,
            color: YELLOW,
            run_time: 1.0,
            stroke_width: DEFAULT_STROKE_WIDTH,
        }
    }
}

/// `Circumscribe`: draw a frame around a mobject.
pub struct Circumscribe;

impl Circumscribe {
    /// A yellow rectangle flashing around `mobject`.
    pub fn new(scene: &mut Scene, mobject: MobjectId) -> AnimationGroup {
        Self::with(scene, mobject, CircumscribeOptions::default())
    }
    /// With explicit options.
    pub fn with(scene: &mut Scene, mobject: MobjectId, o: CircumscribeOptions) -> AnimationGroup {
        let frame = match o.shape {
            CircumscribeShape::Rectangle => {
                let (w, h) = (
                    scene.tree.get_width(mobject) + 2.0 * o.buff,
                    scene.tree.get_height(mobject) + 2.0 * o.buff,
                );
                let c = scene.tree.get_center(mobject);
                scene.insert(
                    Rectangle::new(w, h)
                        .set_color(o.color)
                        .set_stroke_width(o.stroke_width)
                        .move_to(c),
                )
            }
            CircumscribeShape::Circle => {
                // `Circle(...).surround(mobject, buffer_factor=1)`, then grow by `buff`.
                let (w, h) = (
                    scene.tree.get_width(mobject),
                    scene.tree.get_height(mobject),
                );
                let c = scene.insert(
                    Circle::new()
                        .set_color(o.color)
                        .set_stroke_width(o.stroke_width),
                );
                let _ = scene.tree.replace(c, mobject, 0, false);
                scene.tree.scale_to_fit_width(c, (w * w + h * h).sqrt());
                let radius = scene.tree.get_width(c) / 2.0;
                scene
                    .tree
                    .scale(c, (radius + o.buff) / radius, About::default());
                c
            }
        };
        let half = o.run_time / 2.0;
        let anims: Vec<Box<dyn Animation>> = match (o.fade_in, o.fade_out) {
            (true, true) => anims![
                FadeIn::new(frame).run_time(half),
                FadeOut::new(frame).run_time(half)
            ],
            (true, false) => {
                scene.tree.reverse_direction(frame);
                anims![
                    FadeIn::new(frame).run_time(half),
                    Uncreate::new(frame).run_time(half)
                ]
            }
            (false, true) => anims![
                Create::new(frame).run_time(half),
                FadeOut::new(frame).run_time(half)
            ],
            (false, false) => {
                anims![ShowPassingFlash::with(frame, o.time_width).run_time(o.run_time)]
            }
        };
        Succession::new(anims).with_owned(vec![frame])
    }
}

/// `Blink`: toggle a mobject's opacity.
pub struct Blink;

impl Blink {
    /// One blink, 0.5 s on and 0.5 s off, visible at the end.
    pub fn new(mobject: MobjectId) -> AnimationGroup {
        Self::with(mobject, 0.5, 0.5, 1, false)
    }
    /// With explicit timing, repeat count and `hide_at_end`.
    pub fn with(
        mobject: MobjectId,
        time_on: f64,
        time_off: f64,
        blinks: usize,
        hide_at_end: bool,
    ) -> AnimationGroup {
        let on = move || -> Box<dyn Animation> {
            Box::new(
                UpdateFromFunc::new(mobject, |t, m| t.set_opacity(m, 1.0, true)).run_time(time_on),
            )
        };
        let off = move || -> Box<dyn Animation> {
            Box::new(
                UpdateFromFunc::new(mobject, |t, m| t.set_opacity(m, 0.0, true)).run_time(time_off),
            )
        };
        let mut v: Vec<Box<dyn Animation>> = Vec::new();
        for _ in 0..blinks {
            v.push(on());
            v.push(off());
        }
        if !hide_at_end {
            v.push(on());
        }
        Succession::new(v)
    }
}

/// Options for [`Broadcast`].
#[derive(Clone, Copy, Debug)]
pub struct BroadcastOptions {
    /// Where the copies emanate from (default origin).
    pub focal_point: Vec3,
    /// Number of copies (default 5).
    pub n_mobs: usize,
    /// Opacity at the start (default 1).
    pub initial_opacity: f64,
    /// Opacity at the end (default 0).
    pub final_opacity: f64,
    /// Width at the start (default 0).
    pub initial_width: f64,
    /// Remove the copies afterwards (default true).
    pub remover: bool,
    /// Lag between copies (default 0.2).
    pub lag_ratio: f64,
    /// Run time (default 3).
    pub run_time: f64,
}

impl Default for BroadcastOptions {
    fn default() -> Self {
        BroadcastOptions {
            focal_point: ORIGIN,
            n_mobs: 5,
            initial_opacity: 1.0,
            final_opacity: 0.0,
            initial_width: 0.0,
            remover: true,
            lag_ratio: 0.2,
            run_time: 3.0,
        }
    }
}

/// `Broadcast`: copies of a mobject expand outwards like ripples.
pub struct Broadcast;

impl Broadcast {
    /// Default broadcast of `mobject`.
    pub fn new(scene: &mut Scene, mobject: MobjectId) -> AnimationGroup {
        Self::with(scene, mobject, BroadcastOptions::default())
    }
    /// With explicit options.
    pub fn with(scene: &mut Scene, mobject: MobjectId, o: BroadcastOptions) -> AnimationGroup {
        let fill_o = scene.tree.get_fill_opacity(mobject) != 0.0;
        let mut anims: Vec<Box<dyn Animation>> = Vec::new();
        let mut owned = Vec::new();
        for _ in 0..o.n_mobs {
            let Ok(mob) = scene.tree.copy(mobject) else {
                continue;
            };
            let set_op = |t: &mut MobjectTree, op: f64| {
                if fill_o {
                    t.set_opacity(mob, op, true);
                } else {
                    t.set_stroke(mob, None, None, Some(op), false, true);
                }
            };
            set_op(&mut scene.tree, o.final_opacity);
            scene
                .tree
                .move_to(mob, o.focal_point, Vec3::ZERO, Vec3::ONE);
            let _ = scene.tree.save_state(mob);
            scene.tree.scale_to_fit_width(mob, o.initial_width);
            set_op(&mut scene.tree, o.initial_opacity);
            owned.push(mob);
            anims.push(Box::new(Restore::new(mob).remover(o.remover)));
        }
        LaggedStart::new(anims)
            .lag_ratio(o.lag_ratio)
            .run_time(o.run_time)
            .with_owned(owned)
    }
}
