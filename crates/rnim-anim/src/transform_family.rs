//! The rest of `manim.animation.transform`: directional transforms and `ApplyMethod`-style
//! animations, `CyclicReplace`/`Swap`.

use crate::anim::{Anim, Options};
use crate::fading::group_of;
use crate::transform::TransformB;
use rnim_core::color::ManimColor;
use rnim_core::constants::{DEGREES, OUT, PI};
use rnim_core::paths::{clockwise_path, counterclockwise_path, path_along_arc};
use rnim_core::{Mat3, Vec3};
use rnim_mobject::{About, MobjectId, MobjectTree};
use rnim_scene::Scene;

/// Default run time of the pointwise function animations (`DEFAULT_POINTWISE_FUNCTION_RUN_TIME`).
pub const DEFAULT_POINTWISE_FUNCTION_RUN_TIME: f64 = 3.0;

fn fixed_target(class: &'static str, target: MobjectId) -> TransformB {
    let mut b = TransformB::new(
        class,
        Some(format!("{target:?}")),
        Box::new(move |_, _| Ok((target, false))),
    );
    b.extra = vec![target];
    b
}

/// A `Transform` whose target is a copy of the mobject with `f` applied (`ApplyMethod`).
fn apply_method(
    class: &'static str,
    desc: Option<String>,
    f: impl Fn(&mut MobjectTree, MobjectId) + 'static,
) -> TransformB {
    TransformB::new(
        class,
        desc,
        Box::new(move |scene: &mut Scene, m| {
            let t = scene.tree.copy(m)?;
            f(&mut scene.tree, t);
            Ok((t, true))
        }),
    )
}

/// `ClockwiseTransform`: `Transform` along clockwise half-turn arcs (`path_arc = -PI`).
pub struct ClockwiseTransform;

impl ClockwiseTransform {
    /// Morph `mobject` into `target`, each point travelling clockwise.
    pub fn new(mobject: MobjectId, target: MobjectId) -> Anim {
        let mut b = fixed_target("ClockwiseTransform", target);
        b.path = clockwise_path();
        Anim::new(mobject, Options::default(), b)
    }
}

/// `CounterclockwiseTransform`: `Transform` along counterclockwise half-turn arcs.
pub struct CounterclockwiseTransform;

impl CounterclockwiseTransform {
    /// Morph `mobject` into `target`, each point travelling counterclockwise.
    pub fn new(mobject: MobjectId, target: MobjectId) -> Anim {
        let mut b = fixed_target("CounterclockwiseTransform", target);
        b.path = counterclockwise_path();
        Anim::new(mobject, Options::default(), b)
    }
}

/// `ApplyMethod`: animate the effect of an arbitrary mobject operation.
pub struct ApplyMethod;

impl ApplyMethod {
    /// Apply `f` to a copy of `mobject` and animate to it (e.g. `|t, m| t.shift(m, UP)`). Such
    /// animations are never cached (a closure cannot be hashed).
    pub fn new(mobject: MobjectId, f: impl Fn(&mut MobjectTree, MobjectId) + 'static) -> Anim {
        Anim::new(
            mobject,
            Options::default(),
            apply_method("ApplyMethod", None, f),
        )
    }
}

/// `ApplyFunction`: animate to the mobject returned by a function applied to a copy.
pub struct ApplyFunction;

impl ApplyFunction {
    /// `f` receives a copy of `mobject` and returns the target mobject (possibly the same id).
    pub fn new(
        mobject: MobjectId,
        f: impl Fn(&mut MobjectTree, MobjectId) -> MobjectId + 'static,
    ) -> Anim {
        let b = TransformB::new(
            "ApplyFunction",
            None,
            Box::new(move |scene: &mut Scene, m| {
                let c = scene.tree.copy(m)?;
                let t = f(&mut scene.tree, c);
                Ok((t, true))
            }),
        );
        Anim::new(mobject, Options::default(), b)
    }
}

/// `ApplyPointwiseFunction`: animate `mobject.apply_function(f)` (3 seconds by default).
pub struct ApplyPointwiseFunction;

impl ApplyPointwiseFunction {
    /// Map every point through `f` (about the origin).
    pub fn new(mobject: MobjectId, f: impl Fn(Vec3) -> Vec3 + 'static) -> Anim {
        let b = apply_method("ApplyPointwiseFunction", None, move |t, m| {
            t.apply_function(m, &f, About::default())
        });
        Anim::new(
            mobject,
            Options {
                run_time: DEFAULT_POINTWISE_FUNCTION_RUN_TIME,
                ..Default::default()
            },
            b,
        )
    }
}

/// `ApplyPointwiseFunctionToCenter`: move the center through `f`.
pub struct ApplyPointwiseFunctionToCenter;

impl ApplyPointwiseFunctionToCenter {
    /// Move `mobject` so its center lands on `f(center)`.
    pub fn new(mobject: MobjectId, f: impl Fn(Vec3) -> Vec3 + 'static) -> Anim {
        let b = TransformB::new(
            "ApplyPointwiseFunctionToCenter",
            None,
            Box::new(move |scene: &mut Scene, m| {
                let target_point = f(scene.tree.get_center(m));
                let t = scene.tree.copy(m)?;
                scene.tree.move_to(t, target_point, Vec3::ZERO, Vec3::ONE);
                Ok((t, true))
            }),
        );
        Anim::new(
            mobject,
            Options {
                run_time: DEFAULT_POINTWISE_FUNCTION_RUN_TIME,
                ..Default::default()
            },
            b,
        )
    }
}

/// `ApplyMatrix`: animate a linear map.
pub struct ApplyMatrix;

impl ApplyMatrix {
    /// Apply the 3x3 `matrix` about `about_point` (3 seconds by default).
    pub fn new(mobject: MobjectId, matrix: Mat3, about_point: Vec3) -> Anim {
        let desc = format!("{matrix:?}|{about_point:?}");
        let b = apply_method("ApplyMatrix", Some(desc), move |t, m| {
            t.apply_function(
                m,
                |p| matrix * (p - about_point) + about_point,
                About::default(),
            )
        });
        Anim::new(
            mobject,
            Options {
                run_time: DEFAULT_POINTWISE_FUNCTION_RUN_TIME,
                ..Default::default()
            },
            b,
        )
    }

    /// Apply a 2x2 matrix (row-major `[[a, b], [c, d]]`) to the xy-plane, embedded in 3x3.
    pub fn new2(mobject: MobjectId, m: [[f64; 2]; 2], about_point: Vec3) -> Anim {
        let mat = Mat3::from_cols(
            Vec3::new(m[0][0], m[1][0], 0.0),
            Vec3::new(m[0][1], m[1][1], 0.0),
            Vec3::Z,
        );
        Self::new(mobject, mat, about_point)
    }
}

/// `ApplyComplexFunction`: animate `apply_complex_function`.
pub struct ApplyComplexFunction;

impl ApplyComplexFunction {
    /// Map the xy-plane through the complex function `f` (`z = (re, im)`).
    pub fn new(mobject: MobjectId, f: impl Fn((f64, f64)) -> (f64, f64) + 'static) -> Anim {
        Anim::new(
            mobject,
            Options::default(),
            apply_method("ApplyComplexFunction", None, move |t, m| {
                t.apply_complex_function(m, &f, About::default())
            }),
        )
    }
}

/// `FadeToColor`: animate `set_color`.
pub struct FadeToColor;

impl FadeToColor {
    /// Recolor `mobject` to `color`.
    pub fn new(mobject: MobjectId, color: ManimColor) -> Anim {
        let desc = format!("{:?}", color.to_rgba());
        Anim::new(
            mobject,
            Options::default(),
            apply_method("FadeToColor", Some(desc), move |t, m| {
                t.set_color(m, color, true)
            }),
        )
    }
}

/// `ScaleInPlace`: animate `scale`.
pub struct ScaleInPlace;

impl ScaleInPlace {
    /// Scale `mobject` by `factor` about its center.
    pub fn new(mobject: MobjectId, factor: f64) -> Anim {
        Anim::new(
            mobject,
            Options::default(),
            apply_method("ScaleInPlace", Some(format!("{factor}")), move |t, m| {
                t.scale(m, factor, About::default())
            }),
        )
    }
}

/// `ShrinkToCenter`: [`ScaleInPlace`] by 0.
pub struct ShrinkToCenter;

impl ShrinkToCenter {
    /// Shrink `mobject` to a point at its center.
    pub fn new(mobject: MobjectId) -> Anim {
        Anim::new(
            mobject,
            Options::default(),
            apply_method("ShrinkToCenter", Some("0".into()), |t, m| {
                t.scale(m, 0.0, About::default())
            }),
        )
    }
}

/// `CyclicReplace`: each mobject moves to the position of the next one (the last wraps around).
pub struct CyclicReplace;

impl CyclicReplace {
    /// Cycle `mobjects` with a 90 degree arc.
    pub fn new(scene: &mut Scene, mobjects: &[MobjectId]) -> Anim {
        Self::with_arc(scene, mobjects, 90.0 * DEGREES)
    }

    /// Cycle `mobjects` with the given `path_arc`.
    pub fn with_arc(scene: &mut Scene, mobjects: &[MobjectId], path_arc: f64) -> Anim {
        cyclic("CyclicReplace", scene, mobjects, path_arc)
    }
}

/// `Swap`: [`CyclicReplace`] of two mobjects.
pub struct Swap;

impl Swap {
    /// Exchange the positions of `a` and `b`.
    pub fn new(scene: &mut Scene, a: MobjectId, b: MobjectId) -> Anim {
        cyclic("Swap", scene, &[a, b], PI / 2.0)
    }
}

fn cyclic(class: &'static str, scene: &mut Scene, mobjects: &[MobjectId], path_arc: f64) -> Anim {
    let group = group_of(scene, mobjects);
    let mut b = TransformB::new(
        class,
        Some(format!("{path_arc}")),
        Box::new(|scene: &mut Scene, g| {
            let target = scene.tree.copy(g)?;
            let kids = scene.tree.children(target).to_vec();
            let originals = scene.tree.children(g).to_vec();
            if let Some((&last, rest)) = kids.split_last() {
                let cycled: Vec<MobjectId> =
                    std::iter::once(last).chain(rest.iter().copied()).collect();
                for (m1, m2) in cycled.into_iter().zip(originals) {
                    let c = scene.tree.get_center(m2);
                    scene.tree.move_to(m1, c, Vec3::ZERO, Vec3::ONE);
                }
            }
            Ok((target, true))
        }),
    );
    b.path = path_along_arc(path_arc, OUT);
    Anim::new(group, Options::default(), b)
}
