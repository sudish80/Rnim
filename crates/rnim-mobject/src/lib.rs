//! # rnim-mobject
//!
//! The mobject tree of rnim, following Manim CE's `Mobject`/`VMobject` model.
//!
//! * Mobjects live in a [`MobjectTree`] arena addressed by the `Copy` handle [`MobjectId`].
//! * Every node stores Manim-style `points` (for vectorized mobjects: cubic Beziers, four
//!   points per curve), a [`Style`], children (the *family*), and a z-index.
//! * [`Mobject`] is a lightweight, chainable *builder* that owns a tiny private tree. Builders
//!   are moved into a scene's tree with [`MobjectTree::graft`] (done by `Scene::add`).
//!
//! ```
//! use rnim_mobject::prelude::*;
//! let m = Circle::new().set_fill(BLUE, 0.5).shift(RIGHT * 2.0);
//! assert!((m.get_center().x - 2.0).abs() < 1e-9);
//! ```

// Manim-style constructors such as `Circle::new()` intentionally return a `Mobject` builder,
// and `Mobject::add` is the Manim method name.
#![allow(clippy::new_ret_no_self, clippy::should_implement_trait)]

mod align;
mod builder;
pub mod geometry;
mod group_ops;
mod node;
mod spatial;
mod style_ops;
mod tipable;
mod tracker;
mod tree;
mod vmobject;

pub use builder::Mobject;
pub use group_ops::GridOptions;
pub use node::{ArcInfo, ArrowInfo, CapStyle, JointType, MobjectKind, Node, Style, TipInfo};
pub use spatial::About;
pub use tracker::ValueTracker;
pub use tree::{MobjectId, MobjectTree};

/// Convenient glob import: core prelude plus mobject types and geometry.
pub mod prelude {
    pub use crate::geometry::*;
    pub use crate::{
        About, CapStyle, GridOptions, JointType, Mobject, MobjectId, MobjectKind, MobjectTree,
        Style, ValueTracker,
    };
    pub use rnim_core::prelude::*;
}
