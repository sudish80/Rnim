//! `Transform` and the animations built on it (`manim.animation.transform`).

use crate::anim::{Anim, Behavior, Ctx, Options};
use rnim_core::error::{Result, RnimError};
use rnim_core::paths::{straight_path, PathFunc};
use rnim_mobject::{MobjectId, MobjectTree};
use rnim_scene::Scene;

pub(crate) type TargetFn = Box<dyn FnMut(&mut Scene, MobjectId) -> Result<(MobjectId, bool)>>;
pub(crate) type StartFn = Box<dyn FnMut(&mut Scene, MobjectId) -> Result<MobjectId>>;
pub(crate) type PathLate = Box<dyn Fn(&Scene, MobjectId) -> PathFunc>;
pub(crate) type FinishFn = Box<dyn FnMut(&mut Scene, MobjectId)>;
pub(crate) type ValidateFn = Box<dyn Fn(&MobjectTree, MobjectId) -> Result<()>>;

/// Behavior of every `Transform`-derived animation: interpolate the mobject between its
/// starting copy and an aligned copy of the target.
pub(crate) struct TransformB {
    pub class: &'static str,
    pub desc: Option<String>,
    pub target_fn: TargetFn,
    pub start_fn: Option<StartFn>,
    pub path: PathFunc,
    pub path_late: Option<PathLate>,
    pub replace: bool,
    pub reverse_alpha: bool,
    pub extra: Vec<MobjectId>,
    pub before_finish_fn: Option<FinishFn>,
    pub validate_fn: Option<ValidateFn>,
    target: Option<MobjectId>,
    target_owned: bool,
    target_copy: Option<MobjectId>,
}

impl TransformB {
    pub fn new(class: &'static str, desc: Option<String>, target_fn: TargetFn) -> Self {
        TransformB {
            class,
            desc,
            target_fn,
            start_fn: None,
            path: straight_path(),
            path_late: None,
            replace: false,
            reverse_alpha: false,
            extra: Vec::new(),
            before_finish_fn: None,
            validate_fn: None,
            target: None,
            target_owned: false,
            target_copy: None,
        }
    }
}

impl Behavior for TransformB {
    fn class(&self) -> &'static str {
        self.class
    }

    fn describe(&self) -> Option<String> {
        let d = self.desc.as_ref()?;
        Some(format!(
            "{d}|{:?}|{}|{}",
            self.path.fingerprint(),
            self.replace,
            self.reverse_alpha
        ))
    }

    fn validate(&self, tree: &MobjectTree, mobject: MobjectId) -> Result<()> {
        match &self.validate_fn {
            Some(f) => f(tree, mobject),
            None => Ok(()),
        }
    }

    fn pre_begin(&mut self, scene: &mut Scene, mobject: MobjectId, _opts: &Options) -> Result<()> {
        let (target, owned) = (self.target_fn)(scene, mobject)?;
        let tc = scene.tree.copy(target)?;
        scene.tree.align_data(mobject, tc)?;
        if let Some(late) = &self.path_late {
            self.path = late(scene, mobject);
        }
        self.target = Some(target);
        self.target_owned = owned;
        self.target_copy = Some(tc);
        Ok(())
    }

    fn create_starting(&mut self, scene: &mut Scene, mobject: MobjectId) -> Result<MobjectId> {
        match self.start_fn.as_mut() {
            Some(f) => f(scene, mobject),
            None => Ok(scene.tree.copy(mobject)?),
        }
    }

    fn all_mobjects(&self, ctx: &Ctx<'_>) -> Vec<MobjectId> {
        vec![
            ctx.mobject,
            ctx.starting,
            self.target_copy.unwrap_or_default(),
        ]
    }

    fn interpolate_mobject(&mut self, scene: &mut Scene, ctx: &Ctx<'_>, alpha: f64) -> Result<()> {
        let alpha = if self.reverse_alpha {
            1.0 - alpha
        } else {
            alpha
        };
        let families: Vec<Vec<MobjectId>> = self
            .all_mobjects(ctx)
            .iter()
            .map(|&m| scene.tree.family_members_with_points(m))
            .collect();
        let n = families.iter().map(Vec::len).min().unwrap_or(0);
        for (i, ((&m, &st), &tc)) in families[0]
            .iter()
            .zip(&families[1])
            .zip(&families[2])
            .enumerate()
        {
            let sub = ctx.opts.sub_alpha(alpha, i, n);
            scene.tree.interpolate(m, st, tc, sub, &self.path);
        }
        Ok(())
    }

    fn before_finish(&mut self, scene: &mut Scene, mobject: MobjectId) {
        if let Some(f) = self.before_finish_fn.as_mut() {
            f(scene, mobject);
        }
    }

    fn set_path(&mut self, path: PathFunc) {
        self.path = path;
        self.path_late = None;
    }

    fn clean_up(&mut self, scene: &mut Scene, ctx: &Ctx<'_>) {
        if self.replace {
            if let Some(t) = self.target {
                scene.replace(ctx.mobject, t);
            }
        }
    }

    fn extra_ids(&self) -> Vec<MobjectId> {
        self.extra.clone()
    }

    fn temporaries(&self) -> Vec<MobjectId> {
        let mut v = Vec::new();
        if let Some(c) = self.target_copy {
            v.push(c);
        }
        if self.target_owned {
            if let Some(t) = self.target {
                v.push(t);
            }
        }
        v
    }
}

/// `Transform`: morph `mobject` into `target`.
pub struct Transform;

impl Transform {
    /// Morph `mobject` into the shape and style of `target` (`Transform(mobject, target)`).
    /// `target` is left untouched; `mobject` ends up looking like it.
    pub fn new(mobject: MobjectId, target: MobjectId) -> Anim {
        let mut b = TransformB::new(
            "Transform",
            Some(format!("{target:?}")),
            Box::new(move |_, _| Ok((target, false))),
        );
        b.extra = vec![target];
        Anim::new(mobject, Options::default(), b)
    }
}

/// `ReplacementTransform`: like [`Transform`], but afterwards `target` replaces `mobject` in
/// the scene.
pub struct ReplacementTransform;

impl ReplacementTransform {
    /// Morph `mobject` into `target` and put `target` in its place.
    pub fn new(mobject: MobjectId, target: MobjectId) -> Anim {
        let mut b = TransformB::new(
            "ReplacementTransform",
            Some(format!("{target:?}")),
            Box::new(move |_, _| Ok((target, false))),
        );
        b.extra = vec![target];
        b.replace = true;
        Anim::new(mobject, Options::default(), b)
    }
}

/// `TransformFromCopy`: transform a copy of `mobject` into `target`'s place, i.e. `target`
/// morphs *from* `mobject` (`Transform(target, mobject)` played backwards).
pub struct TransformFromCopy;

impl TransformFromCopy {
    /// `target` animates from the look of `mobject` to its own look.
    pub fn new(mobject: MobjectId, target: MobjectId) -> Anim {
        let mut b = TransformB::new(
            "TransformFromCopy",
            Some(format!("{mobject:?}")),
            Box::new(move |_, _| Ok((mobject, false))),
        );
        b.extra = vec![mobject];
        b.reverse_alpha = true;
        Anim::new(target, Options::default(), b)
    }
}

/// `MoveToTarget`: animate `mobject` to the `target` created with `generate_target`.
pub struct MoveToTarget;

impl MoveToTarget {
    /// Animate to `mobject`'s generated target; fails at `begin` if there is none.
    pub fn new(mobject: MobjectId) -> Anim {
        let mut b = TransformB::new(
            "MoveToTarget",
            Some("target".into()),
            Box::new(|scene, m| {
                let t = scene.tree.get(m)?.target.ok_or_else(|| {
                    RnimError::InvalidArgument("MoveToTarget called on a mobject without a target: call generate_target first".into())
                })?;
                Ok((t, false))
            }),
        );
        b.validate_fn = Some(Box::new(|tree, m| {
            tree.get(m)?.target.map(|_| ()).ok_or_else(|| {
                RnimError::InvalidArgument(
                    "MoveToTarget called on a mobject without a target: call generate_target first"
                        .into(),
                )
            })
        }));
        Anim::new(mobject, Options::default(), b)
    }
}

/// `Restore`: animate back to the state stored by `save_state`.
pub struct Restore;

impl Restore {
    /// Animate `mobject` back to its saved state; fails at `begin` if none was saved.
    pub fn new(mobject: MobjectId) -> Anim {
        let mut b = TransformB::new(
            "Restore",
            Some("restore".into()),
            Box::new(|scene, m| {
                let t = scene.tree.copy(m)?;
                scene.tree.restore(t)?;
                Ok((t, true))
            }),
        );
        b.validate_fn = Some(Box::new(|tree, m| {
            tree.get(m)?.saved_state.map(|_| ()).ok_or_else(|| {
                RnimError::InvalidArgument(
                    "Trying to restore without having saved: call save_state first".into(),
                )
            })
        }));
        Anim::new(mobject, Options::default(), b)
    }
}
