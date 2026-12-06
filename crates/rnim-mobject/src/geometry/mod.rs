//! Geometry mobjects mirroring `manim.mobject.geometry` (Manim CE 0.19.1).
//!
//! Point layouts follow Manim exactly (cubic Beziers, 4 points per curve). Constructors return
//! a [`Mobject`] builder, e.g. `Circle::new()`, `Arrow::new(LEFT, RIGHT)`.

pub mod arc;
pub mod boolean_ops;
pub mod brace;
pub mod catalog;
pub mod graph;
pub mod image_mobject;
pub mod labeled;
pub mod line;
pub mod polygram;
pub mod shape_matchers;
pub mod svg;
mod svg_path;
pub mod surface;
pub mod tips;

pub use arc::*;
pub use boolean_ops::*;
pub use brace::*;
pub use catalog::*;
pub use graph::*;
pub use image_mobject::*;
pub use labeled::*;
pub use line::*;
pub use polygram::*;
pub use shape_matchers::*;
pub use surface::*;
pub use svg::SVGMobject;
pub use tips::{TipShape, TIP_SHAPES};

use crate::builder::Mobject;
use crate::node::{MobjectKind, Node};
use rnim_core::color::ManimColor;
use rnim_core::constants::DEFAULT_STROKE_WIDTH;

/// New empty `VMobject` of class `name` with Manim's default style for `color`
/// (fill opacity 0, stroke opacity 1, width 4).
pub(crate) fn vmobject(name: &'static str, color: ManimColor) -> Mobject {
    let mut m = Mobject::from_node(Node::new(MobjectKind::VMobject, name));
    m.tree.set_fill(m.root, Some(color), Some(0.0), false);
    m.tree.set_stroke(
        m.root,
        Some(color),
        Some(DEFAULT_STROKE_WIDTH),
        Some(1.0),
        false,
        false,
    );
    m
}

/// Rename the root node's class (used by subclass-like constructors).
pub(crate) fn named(mut m: Mobject, name: &'static str) -> Mobject {
    if let Ok(n) = m.tree.get_mut(m.root) {
        n.name = name;
    }
    m
}
