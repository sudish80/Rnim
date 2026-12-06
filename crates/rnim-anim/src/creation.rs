//! Creation animations (`manim.animation.creation`): [`Create`], [`Uncreate`],
//! [`DrawBorderThenFill`].

use crate::anim::{Anim, Behavior, Ctx, Options};
use rnim_core::bezier::integer_interpolate;
use rnim_core::color::ManimColor;
use rnim_core::constants::{OUT, TAU};
use rnim_core::error::{Result, RnimError};
use rnim_core::rate_functions::{self, RateFunc};
use rnim_core::Vec3;
use rnim_mobject::About;
use rnim_mobject::{MobjectId, MobjectTree};
use rnim_scene::Scene;

pub(crate) fn require_vectorized(class: &str, tree: &MobjectTree, m: MobjectId) -> Result<()> {
    let n = tree.get(m)?;
    if tree
        .family(m)
        .iter()
        .any(|&f| tree.node(f).kind.is_vectorized())
        || n.kind.is_vectorized()
    {
        Ok(())
    } else {
        Err(RnimError::InvalidArgument(format!(
            "{class} only works for vectorized mobjects; `{}` has none in its family",
            n.name
        )))
    }
}

struct PartialB {
    class: &'static str,
}

impl Behavior for PartialB {
    fn class(&self) -> &'static str {
        self.class
    }
    fn describe(&self) -> Option<String> {
        Some(String::new())
    }
    fn validate(&self, tree: &MobjectTree, m: MobjectId) -> Result<()> {
        require_vectorized(self.class, tree, m)
    }
    fn interpolate_submobject(&mut self, scene: &mut Scene, mobs: &[MobjectId], alpha: f64) {
        scene
            .tree
            .pointwise_become_partial(mobs[0], mobs[1], 0.0, alpha);
    }
}

/// `Create`: draw a vectorized mobject by progressively revealing its path.
pub struct Create;

impl Create {
    /// `Create(mobject)`: `lag_ratio = 1`, introducer.
    pub fn new(mobject: MobjectId) -> Anim {
        Anim::new(
            mobject,
            Options {
                lag_ratio: 1.0,
                introducer: true,
                ..Default::default()
            },
            PartialB { class: "Create" },
        )
    }
}

/// `Uncreate`: the reverse of [`Create`], removing the mobject at the end.
pub struct Uncreate;

impl Uncreate {
    /// `Uncreate(mobject)`.
    pub fn new(mobject: MobjectId) -> Anim {
        Anim::new(
            mobject,
            Options {
                lag_ratio: 1.0,
                introducer: false,
                reverse_rate_function: true,
                remover: true,
                ..Default::default()
            },
            PartialB { class: "Uncreate" },
        )
    }
}

struct DrawBorderB {
    stroke_width: f64,
    stroke_color: Option<ManimColor>,
    outline: Option<MobjectId>,
}

impl Behavior for DrawBorderB {
    fn class(&self) -> &'static str {
        "DrawBorderThenFill"
    }
    fn describe(&self) -> Option<String> {
        Some(format!(
            "{}|{:?}",
            self.stroke_width,
            self.stroke_color.map(|c| c.to_rgba())
        ))
    }
    fn validate(&self, tree: &MobjectTree, m: MobjectId) -> Result<()> {
        require_vectorized("DrawBorderThenFill", tree, m)
    }
    fn pre_begin(&mut self, scene: &mut Scene, mobject: MobjectId, _opts: &Options) -> Result<()> {
        let outline = scene.tree.copy(mobject)?;
        scene.tree.set_fill(outline, None, Some(0.0), true);
        for sm in scene.tree.family_members_with_points(outline) {
            let color = match self.stroke_color {
                Some(c) => c,
                None if scene.tree.get_stroke_width(sm) > 0.0 => scene.tree.get_stroke_color(sm),
                None => scene.tree.get_color(sm),
            };
            scene
                .tree
                .set_stroke(sm, Some(color), Some(self.stroke_width), None, false, false);
        }
        self.outline = Some(outline);
        Ok(())
    }
    fn all_mobjects(&self, ctx: &Ctx<'_>) -> Vec<MobjectId> {
        vec![ctx.mobject, ctx.starting, self.outline.unwrap_or_default()]
    }
    fn interpolate_submobject(&mut self, scene: &mut Scene, mobs: &[MobjectId], alpha: f64) {
        let (sub, start, outline) = (mobs[0], mobs[1], mobs[2]);
        let (index, subalpha) = integer_interpolate(0.0, 2.0, alpha);
        if index == 0 {
            scene
                .tree
                .pointwise_become_partial(sub, outline, 0.0, subalpha);
            scene.tree.match_style(sub, outline, true);
        } else {
            scene
                .tree
                .interpolate_straight(sub, outline, start, subalpha);
        }
    }
    fn temporaries(&self) -> Vec<MobjectId> {
        self.outline.into_iter().collect()
    }
}

/// `DrawBorderThenFill`: draw the outline, then fade in the fill.
pub struct DrawBorderThenFill;

impl DrawBorderThenFill {
    /// Defaults: `run_time = 2`, `rate_func = double_smooth`, `stroke_width = 2`.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, 2.0, None)
    }

    /// With explicit outline `stroke_width` and optional `stroke_color`.
    pub fn with(mobject: MobjectId, stroke_width: f64, stroke_color: Option<ManimColor>) -> Anim {
        Anim::new(
            mobject,
            Options {
                run_time: 2.0,
                rate_func: RateFunc::new(rate_functions::double_smooth),
                introducer: true,
                ..Default::default()
            },
            DrawBorderB {
                stroke_width,
                stroke_color,
                outline: None,
            },
        )
    }
}

// ------------------------------------------------------------------------------------------

struct IncreasingSubsetsB {
    int_func: fn(f64) -> f64,
    one_by_one: bool,
    subs: Vec<MobjectId>,
}

impl IncreasingSubsetsB {
    fn update(&self, scene: &mut Scene, index: usize) {
        let index = index.min(self.subs.len());
        if self.one_by_one {
            let current = &self.subs[..index];
            if let Some((last, rest)) = current.split_last() {
                for &m in rest {
                    scene.tree.set_opacity(m, 0.0, true);
                }
                scene.tree.set_opacity(*last, 1.0, true);
            }
        } else {
            for &m in &self.subs[..index] {
                scene.tree.set_opacity(m, 1.0, true);
            }
            for &m in &self.subs[index..] {
                scene.tree.set_opacity(m, 0.0, true);
            }
        }
    }
}

impl Behavior for IncreasingSubsetsB {
    fn class(&self) -> &'static str {
        if self.one_by_one {
            "ShowSubmobjectsOneByOne"
        } else {
            "ShowIncreasingSubsets"
        }
    }
    fn describe(&self) -> Option<String> {
        Some(format!(
            "{}|{}|{}",
            self.one_by_one,
            (self.int_func)(0.5),
            (self.int_func)(0.4)
        ))
    }
    fn pre_begin(&mut self, scene: &mut Scene, mobject: MobjectId, _opts: &Options) -> Result<()> {
        self.subs = scene.tree.children(mobject).to_vec();
        for &m in &self.subs {
            scene.tree.set_opacity(m, 0.0, true);
        }
        Ok(())
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        let r = ctx.opts.rate_func.call(alpha);
        let value = if ctx.opts.reverse_rate_function {
            1.0 - r
        } else {
            r
        };
        let index = (self.int_func)(value * self.subs.len() as f64) as i64;
        self.update(scene, index.max(0) as usize);
        Ok(())
    }
}

/// `ShowIncreasingSubsets`: reveal the submobjects of a group one more at a time.
pub struct ShowIncreasingSubsets;

impl ShowIncreasingSubsets {
    /// Reveal `group`'s submobjects (`int_func = floor`). All submobjects start hidden.
    pub fn new(group: MobjectId) -> Anim {
        Self::with(group, f64::floor)
    }
    /// With a custom rounding function (`floor`, `ceil`, ...).
    pub fn with(group: MobjectId, int_func: fn(f64) -> f64) -> Anim {
        Anim::new(
            group,
            Options {
                suspend_mobject_updating: false,
                ..Default::default()
            },
            IncreasingSubsetsB {
                int_func,
                one_by_one: false,
                subs: Vec::new(),
            },
        )
    }
}

/// `ShowSubmobjectsOneByOne`: show exactly one submobject at a time.
pub struct ShowSubmobjectsOneByOne;

impl ShowSubmobjectsOneByOne {
    /// Show `mobjects` one by one (`int_func = ceil`); they are wrapped in a new group.
    pub fn new(scene: &mut Scene, mobjects: &[MobjectId]) -> Anim {
        let group = crate::fading::group_of(scene, mobjects);
        Anim::new(
            group,
            Options {
                suspend_mobject_updating: false,
                ..Default::default()
            },
            IncreasingSubsetsB {
                int_func: f64::ceil,
                one_by_one: true,
                subs: Vec::new(),
            },
        )
    }
}

struct SpiralInB {
    scale_factor: f64,
    fade_in_fraction: f64,
    shape_center: Vec3,
    shapes: Option<MobjectId>,
    finals: Vec<Vec3>,
    initials: Vec<Vec3>,
}

impl Behavior for SpiralInB {
    fn class(&self) -> &'static str {
        "SpiralIn"
    }
    fn describe(&self) -> Option<String> {
        Some(format!("{}|{}", self.scale_factor, self.fade_in_fraction))
    }
    fn pre_begin(&mut self, scene: &mut Scene, mobject: MobjectId, _opts: &Options) -> Result<()> {
        self.shapes = Some(scene.tree.copy(mobject)?);
        self.shape_center = scene.tree.get_center(mobject);
        self.finals.clear();
        self.initials.clear();
        for shape in scene.tree.children(mobject).to_vec() {
            let fin = scene.tree.get_center(shape);
            let init = fin + (fin - self.shape_center) * self.scale_factor;
            scene.tree.move_to(shape, init, Vec3::ZERO, Vec3::ONE);
            scene.tree.save_state(shape)?;
            self.finals.push(fin);
            self.initials.push(init);
        }
        Ok(())
    }
    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        let alpha = ctx.opts.rate_func.call(alpha);
        let originals = scene
            .tree
            .children(self.shapes.unwrap_or_default())
            .to_vec();
        let shapes = scene.tree.children(ctx.mobject).to_vec();
        for (i, (orig, shape)) in originals.into_iter().zip(shapes).enumerate() {
            scene.tree.restore(shape)?;
            let (fo, so) = (
                scene.tree.get_fill_opacity(orig),
                scene.tree.get_stroke_opacity(orig),
            );
            let nf = fo.min(alpha * fo / self.fade_in_fraction);
            let ns = so.min(alpha * so / self.fade_in_fraction);
            scene
                .tree
                .shift(shape, (self.finals[i] - self.initials[i]) * alpha);
            scene
                .tree
                .rotate(shape, TAU * alpha, OUT, About::Point(self.shape_center));
            let com = scene.tree.get_center_of_mass(shape);
            scene
                .tree
                .rotate(shape, -TAU * alpha, OUT, About::Point(com));
            scene.tree.set_fill(shape, None, Some(nf), true);
            scene
                .tree
                .set_stroke(shape, None, None, Some(ns), false, true);
        }
        Ok(())
    }
    fn temporaries(&self) -> Vec<MobjectId> {
        self.shapes.into_iter().collect()
    }
}

/// `SpiralIn`: submobjects spiral in from far away while fading in.
pub struct SpiralIn;

impl SpiralIn {
    /// `scale_factor = 8`, `fade_in_fraction = 0.3`.
    pub fn new(group: MobjectId) -> Anim {
        Self::with(group, 8.0, 0.3)
    }
    /// With explicit parameters.
    pub fn with(group: MobjectId, scale_factor: f64, fade_in_fraction: f64) -> Anim {
        Anim::new(
            group,
            Options {
                introducer: true,
                ..Default::default()
            },
            SpiralInB {
                scale_factor,
                fade_in_fraction,
                shape_center: Vec3::ZERO,
                shapes: None,
                finals: Vec::new(),
                initials: Vec::new(),
            },
        )
    }
}
