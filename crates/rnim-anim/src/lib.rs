//! # rnim-anim
//!
//! Animations for rnim, following `manim.animation.*` (Manim CE 0.19.1).
//!
//! Every animation is an [`Anim`]: shared [`Options`] (`run_time`, `rate_func`, `lag_ratio`,
//! `reverse_rate_function`, `name`, `remover`, `introducer`) plus a class-specific behavior.
//! Constructors mirror Manim's class names (`Create::new(id)`, `FadeIn::new(id)`, ...) and
//! options chain as methods: `FadeIn::new(id).run_time(2.0).rate_func(rate_functions::linear)`.
//!
//! Composition ([`AnimationGroup`], [`Succession`], [`LaggedStart`], [`LaggedStartMap`]) works
//! on any [`Animation`]. The `.animate` builder is available through [`AnimateExt`]:
//! `scene.play(id.animate().shift(RIGHT).set_color(RED))`.
//!
//! ```
//! use rnim_anim::*;
//! use rnim_core::config::{Quality, RenderConfig};
//! use rnim_mobject::prelude::*;
//! use rnim_scene::Scene;
//!
//! let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
//! let square = scene.add(Square::new());
//! scene.play(square.animate().shift(RIGHT * 2.0).run_time(0.5)).unwrap();
//! assert!((scene.tree.get_center(square).x - 2.0).abs() < 1e-9);
//! ```

// Manim-style constructors such as `Create::new(id)` intentionally return an `Anim`.
#![allow(clippy::new_ret_no_self)]

mod anim;
mod animate;
mod composition;
mod creation;
mod text_animation;
mod fade_transform;
mod fading;
mod growing;
mod indication;
mod matching;
mod move_camera;
mod movement;
mod rotation;
mod speed;
mod transform;
mod transform_animations;
mod transform_family;
mod update;

pub use anim::{Anim, Behavior, Ctx, Options};
pub use animate::{Animate, AnimateExt};
pub use composition::{
    AnimationGroup, LaggedStart, LaggedStartMap, Succession, DEFAULT_LAGGED_START_LAG_RATIO,
};
pub use creation::{
    Create, DrawBorderThenFill, ShowIncreasingSubsets, ShowSubmobjectsOneByOne, SpiralIn, Uncreate,
};
pub use text_animation::{
    Typewriter, Unwrite, Write, WriteDirection, WriteMode, WriteOptions,
};
pub use fade_transform::{FadeTransform, FadeTransformPieces};
pub use fading::{group_of, FadeIn, FadeOptions, FadeOut};
pub use growing::{GrowArrow, GrowFromCenter, GrowFromEdge, GrowFromPoint, SpinInFromNothing};
pub use indication::{
    ApplyWave, Blink, Broadcast, BroadcastOptions, Circumscribe, CircumscribeOptions,
    CircumscribeShape, Flash, FlashOptions, FocusOn, Indicate, ShowCreationThenDestruction,
    ShowCreationThenFadeOut, ShowPassingFlash, ShowPassingFlashWithThinningStrokeWidth,
    WaveOptions, Wiggle,
};
pub use matching::{MatchingOptions, TransformMatching, TransformMatchingShapes, TransformMatchingTex};
pub use move_camera::MoveCamera;
pub use movement::{ComplexHomotopy, Homotopy, MoveAlongPath};
pub use rnim_core::paths;
pub use rnim_core::rate_functions;
pub use rnim_scene::Animation;
pub use rotation::{Rotate, Rotating};
pub use speed::ChangeSpeed;
pub use transform::{MoveToTarget, ReplacementTransform, Restore, Transform, TransformFromCopy};
pub use transform_animations::TransformAnimations;
pub use transform_family::{
    ApplyComplexFunction, ApplyFunction, ApplyMatrix, ApplyMethod, ApplyPointwiseFunction,
    ApplyPointwiseFunctionToCenter, ClockwiseTransform, CounterclockwiseTransform, CyclicReplace,
    FadeToColor, ScaleInPlace, ShrinkToCenter, Swap, DEFAULT_POINTWISE_FUNCTION_RUN_TIME,
};
pub use update::{MaintainPositionRelativeTo, UpdateFromAlphaFunc, UpdateFromFunc};
