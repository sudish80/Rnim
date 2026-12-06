//! Fading animations (`manim.animation.fading`): [`FadeIn`], [`FadeOut`].

use crate::anim::{Anim, Options};
use crate::transform::TransformB;
use rnim_core::constants::ORIGIN;
use rnim_core::Vec3;
use rnim_mobject::{MobjectId, MobjectKind, Node};
use rnim_scene::Scene;

/// Options shared by [`FadeIn`] and [`FadeOut`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FadeOptions {
    /// Shift applied to the faded state (`shift`).
    pub shift: Option<Vec3>,
    /// Fade towards/from this point instead (`target_position`).
    pub target_position: Option<Vec3>,
    /// Scale of the faded state (`scale`, default 1).
    pub scale: f64,
}

impl Default for FadeOptions {
    fn default() -> Self {
        FadeOptions {
            shift: None,
            target_position: None,
            scale: 1.0,
        }
    }
}

/// Wrap several mobjects in a `Group` so one animation can drive all of them.
pub fn group_of(scene: &mut Scene, ids: &[MobjectId]) -> MobjectId {
    let mut n = Node::new(MobjectKind::Group, "Group");
    n.children = ids.to_vec();
    scene.tree.insert(n)
}

fn faded(
    scene: &mut Scene,
    mobject: MobjectId,
    o: FadeOptions,
    fade_in: bool,
) -> rnim_core::error::Result<MobjectId> {
    let point_target = o.shift.is_none() && o.target_position.is_some();
    let shift = match (o.shift, o.target_position) {
        (Some(s), _) => s,
        (None, Some(p)) => p - scene.tree.get_center(mobject),
        (None, None) => ORIGIN,
    };
    let c = scene.tree.copy(mobject)?;
    scene.tree.fade(c, 1.0, true);
    let dir = if fade_in && !point_target { -1.0 } else { 1.0 };
    scene.tree.shift(c, shift * dir);
    scene.tree.scale(c, o.scale, Default::default());
    Ok(c)
}

fn desc(o: FadeOptions) -> String {
    format!("{:?}|{:?}|{}", o.shift, o.target_position, o.scale)
}

/// `FadeIn`: fade a mobject in (from fully transparent), optionally shifting or scaling.
pub struct FadeIn;

impl FadeIn {
    /// `FadeIn(mobject)`.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, FadeOptions::default())
    }

    /// `FadeIn(mobject, shift=..., target_position=..., scale=...)`.
    pub fn with(mobject: MobjectId, o: FadeOptions) -> Anim {
        let mut b = TransformB::new(
            "FadeIn",
            Some(desc(o)),
            Box::new(move |_, m| Ok((m, false))),
        );
        b.start_fn = Some(Box::new(move |scene, m| faded(scene, m, o, true)));
        Anim::new(
            mobject,
            Options {
                introducer: true,
                ..Default::default()
            },
            b,
        )
    }
}

/// `FadeOut`: fade a mobject out and remove it.
pub struct FadeOut;

impl FadeOut {
    /// `FadeOut(mobject)`.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with(mobject, FadeOptions::default())
    }

    /// `FadeOut(mobject, shift=..., target_position=..., scale=...)`.
    pub fn with(mobject: MobjectId, o: FadeOptions) -> Anim {
        let mut b = TransformB::new(
            "FadeOut",
            Some(desc(o)),
            Box::new(move |scene, m| Ok((faded(scene, m, o, false)?, true))),
        );
        // Manim: after removal, FadeOut restores the original look (`interpolate(0)`).
        b.before_finish_fn = None;
        Anim::new(
            mobject,
            Options {
                remover: true,
                ..Default::default()
            },
            FadeOutB(b),
        )
    }
}

/// `FadeOut` additionally calls `interpolate(0)` in `clean_up_from_scene`.
struct FadeOutB(TransformB);

impl crate::anim::Behavior for FadeOutB {
    fn class(&self) -> &'static str {
        self.0.class()
    }
    fn describe(&self) -> Option<String> {
        self.0.describe()
    }
    fn pre_begin(
        &mut self,
        s: &mut Scene,
        m: MobjectId,
        o: &Options,
    ) -> rnim_core::error::Result<()> {
        self.0.pre_begin(s, m, o)
    }
    fn create_starting(
        &mut self,
        s: &mut Scene,
        m: MobjectId,
    ) -> rnim_core::error::Result<MobjectId> {
        self.0.create_starting(s, m)
    }
    fn all_mobjects(&self, c: &crate::anim::Ctx<'_>) -> Vec<MobjectId> {
        self.0.all_mobjects(c)
    }
    fn interpolate_mobject(
        &mut self,
        s: &mut Scene,
        c: &crate::anim::Ctx<'_>,
        a: f64,
    ) -> rnim_core::error::Result<()> {
        self.0.interpolate_mobject(s, c, a)
    }
    fn clean_up(&mut self, s: &mut Scene, c: &crate::anim::Ctx<'_>) {
        self.0.clean_up(s, c);
        let _ = self.0.interpolate_mobject(s, c, 0.0);
    }
    fn extra_ids(&self) -> Vec<MobjectId> {
        self.0.extra_ids()
    }
    fn temporaries(&self) -> Vec<MobjectId> {
        self.0.temporaries()
    }
}
