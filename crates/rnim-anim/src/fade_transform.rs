//! `FadeTransform` and `FadeTransformPieces` (`manim.animation.fading`).

use crate::anim::{Anim, Behavior, Ctx, Options};
use crate::fading::group_of;
use rnim_core::error::Result;
use rnim_mobject::MobjectId;
use rnim_scene::Scene;

struct FadeTransformB {
    class: &'static str,
    pieces: bool,
    stretch: bool,
    dim_to_match: usize,
    to_add: MobjectId,
    ending: Option<MobjectId>,
}

impl FadeTransformB {
    fn ghost_single(&self, scene: &mut Scene, source: MobjectId, target: MobjectId) {
        let has_content =
            !scene.tree.points(target).is_empty() || !scene.tree.children(target).is_empty();
        if has_content {
            // An empty family is simply left alone: nothing to match.
            let _ = scene
                .tree
                .replace(source, target, self.dim_to_match, self.stretch);
        }
        scene.tree.set_opacity(source, 0.0, true);
    }

    fn ghost_to(&self, scene: &mut Scene, source: MobjectId, target: MobjectId) {
        if self.pieces {
            let (fs, ft) = (scene.tree.family(source), scene.tree.family(target));
            for (s, t) in fs.into_iter().zip(ft) {
                self.ghost_single(scene, s, t);
            }
        } else {
            self.ghost_single(scene, source, target);
        }
    }
}

impl Behavior for FadeTransformB {
    fn class(&self) -> &'static str {
        self.class
    }

    fn describe(&self) -> Option<String> {
        Some(format!(
            "{}|{}|{}|{:?}",
            self.pieces, self.stretch, self.dim_to_match, self.to_add
        ))
    }

    fn pre_begin(&mut self, scene: &mut Scene, group: MobjectId, _opts: &Options) -> Result<()> {
        if self.pieces {
            let kids = scene.tree.children(group).to_vec();
            if kids.len() == 2 {
                scene.tree.align_submobjects(kids[0], kids[1])?;
            }
        }
        self.ending = Some(scene.tree.copy(group)?);
        Ok(())
    }

    fn all_mobjects(&self, ctx: &Ctx<'_>) -> Vec<MobjectId> {
        vec![ctx.mobject, ctx.starting, self.ending.unwrap_or_default()]
    }

    fn interpolate_submobject(&mut self, scene: &mut Scene, mobs: &[MobjectId], alpha: f64) {
        scene
            .tree
            .interpolate_straight(mobs[0], mobs[1], mobs[2], alpha);
    }

    fn after_begin(&mut self, scene: &mut Scene, ctx: &Ctx<'_>) {
        let start = scene.tree.children(ctx.starting).to_vec();
        let end = scene
            .tree
            .children(self.ending.unwrap_or_default())
            .to_vec();
        if start.len() == 2 && end.len() == 2 {
            // (start[1] <- start[0]) and (end[0] <- end[1])
            self.ghost_to(scene, start[1], start[0]);
            self.ghost_to(scene, end[0], end[1]);
        }
    }

    fn clean_up(&mut self, scene: &mut Scene, ctx: &Ctx<'_>) {
        scene.remove(ctx.mobject);
        if let Some(&source) = scene.tree.children(ctx.mobject).first() {
            let _ = scene.tree.restore(source);
        }
        scene.add_id(self.to_add);
    }

    fn extra_ids(&self) -> Vec<MobjectId> {
        vec![self.to_add]
    }

    fn temporaries(&self) -> Vec<MobjectId> {
        self.ending.into_iter().collect()
    }
}

fn build(
    class: &'static str,
    scene: &mut Scene,
    mobject: MobjectId,
    target: MobjectId,
    pieces: bool,
    stretch: bool,
    dim: usize,
) -> Anim {
    let _ = scene.tree.save_state(mobject);
    let tcopy = scene.tree.copy(target).unwrap_or(target);
    let group = group_of(scene, &[mobject, tcopy]);
    Anim::new(
        group,
        Options::default(),
        FadeTransformB {
            class,
            pieces,
            stretch,
            dim_to_match: dim,
            to_add: target,
            ending: None,
        },
    )
}

/// `FadeTransform`: cross-fade `mobject` into `target`, moving and scaling the ghosts so the
/// two overlap. At the end `mobject` is removed and `target` added.
pub struct FadeTransform;

impl FadeTransform {
    /// `FadeTransform(mobject, target)` with `stretch = true` and `dim_to_match = 1`.
    pub fn new(scene: &mut Scene, mobject: MobjectId, target: MobjectId) -> Anim {
        Self::with(scene, mobject, target, true, 1)
    }

    /// With explicit `stretch` and `dim_to_match` (0 = width, 1 = height, 2 = depth).
    pub fn with(
        scene: &mut Scene,
        mobject: MobjectId,
        target: MobjectId,
        stretch: bool,
        dim_to_match: usize,
    ) -> Anim {
        build(
            "FadeTransform",
            scene,
            mobject,
            target,
            false,
            stretch,
            dim_to_match,
        )
    }
}

/// `FadeTransformPieces`: like [`FadeTransform`], but matches the families piece by piece.
pub struct FadeTransformPieces;

impl FadeTransformPieces {
    /// `FadeTransformPieces(mobject, target)`.
    pub fn new(scene: &mut Scene, mobject: MobjectId, target: MobjectId) -> Anim {
        Self::with(scene, mobject, target, true, 1)
    }

    /// With explicit `stretch` and `dim_to_match`.
    pub fn with(
        scene: &mut Scene,
        mobject: MobjectId,
        target: MobjectId,
        stretch: bool,
        dim_to_match: usize,
    ) -> Anim {
        build(
            "FadeTransformPieces",
            scene,
            mobject,
            target,
            true,
            stretch,
            dim_to_match,
        )
    }
}
