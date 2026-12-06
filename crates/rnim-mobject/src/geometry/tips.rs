//! Arrow tips (`manim.mobject.geometry.tips`).

use super::{named, vmobject};
use crate::builder::Mobject;
use rnim_core::color::{manim_colors::WHITE, ManimColor};
use rnim_core::constants::*;
use rnim_core::Vec3;

/// Shapes of arrow tips.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TipShape {
    /// `ArrowTriangleFilledTip` (the default).
    TriangleFilled,
    /// `ArrowTriangleTip`.
    Triangle,
    /// `ArrowCircleFilledTip`.
    CircleFilled,
    /// `ArrowCircleTip`.
    Circle,
    /// `ArrowSquareFilledTip`.
    SquareFilled,
    /// `ArrowSquareTip`.
    Square,
    /// `StealthTip`.
    Stealth,
}

/// All tip shapes.
pub const TIP_SHAPES: [TipShape; 7] = [
    TipShape::TriangleFilled,
    TipShape::Triangle,
    TipShape::CircleFilled,
    TipShape::Circle,
    TipShape::SquareFilled,
    TipShape::Square,
    TipShape::Stealth,
];

fn style(mut m: Mobject, color: ManimColor, fill_opacity: f64, stroke_width: f64) -> Mobject {
    m.tree
        .set_fill(m.root, Some(color), Some(fill_opacity), false);
    m.tree
        .set_stroke(m.root, Some(color), Some(stroke_width), None, false, false);
    m
}

/// Build an unpositioned tip. `length` is the tip length; `width` only matters for
/// triangles (default [`DEFAULT_ARROW_TIP_LENGTH`]). Mirrors the `Arrow*Tip` constructors.
///
/// ```
/// use rnim_mobject::prelude::*;
/// use rnim_mobject::geometry::tips::make_tip;
/// let t = make_tip(TipShape::TriangleFilled, 0.35, Some(0.35), WHITE);
/// assert!((t.get_width() - 0.35).abs() < 1e-9);
/// ```
pub fn make_tip(shape: TipShape, length: f64, width: Option<f64>, color: ManimColor) -> Mobject {
    use TipShape::*;
    match shape {
        TriangleFilled | Triangle => {
            let filled = shape == TriangleFilled;
            let mut m = super::polygram::RegularPolygon::with(3, 1.0, Some(PI));
            m = style(
                m,
                color,
                if filled { 1.0 } else { 0.0 },
                if filled { 0.0 } else { 3.0 },
            );
            let w = width.unwrap_or(DEFAULT_ARROW_TIP_LENGTH);
            m.tree.scale_to_fit_width(m.root, w);
            m.tree.stretch_to_fit_width(m.root, length);
            m.tree.stretch_to_fit_height(m.root, w);
            named(
                m,
                if filled {
                    "ArrowTriangleFilledTip"
                } else {
                    "ArrowTriangleTip"
                },
            )
        }
        CircleFilled | Circle => {
            let filled = shape == CircleFilled;
            let mut m = super::arc::Circle::new();
            m = style(
                m,
                color,
                if filled { 1.0 } else { 0.0 },
                if filled { 0.0 } else { 3.0 },
            );
            m.tree.scale_to_fit_width(m.root, length);
            m.tree.stretch_to_fit_height(m.root, length);
            named(
                m,
                if filled {
                    "ArrowCircleFilledTip"
                } else {
                    "ArrowCircleTip"
                },
            )
        }
        SquareFilled | Square => {
            let filled = shape == SquareFilled;
            let mut m = super::polygram::Square::with_side(length);
            m = style(
                m,
                color,
                if filled { 1.0 } else { 0.0 },
                if filled { 0.0 } else { 3.0 },
            );
            m.tree.stretch_to_fit_height(m.root, length);
            named(
                m,
                if filled {
                    "ArrowSquareFilledTip"
                } else {
                    "ArrowSquareTip"
                },
            )
        }
        Stealth => {
            let mut m = vmobject("StealthTip", color);
            m = style(m, color, 1.0, 3.0);
            m.tree.set_points_as_corners(
                m.root,
                &[
                    Vec3::new(2.0, 0.0, 0.0),
                    Vec3::new(-1.2, 1.6, 0.0),
                    Vec3::ZERO,
                    Vec3::new(-1.2, -1.6, 0.0),
                    Vec3::new(2.0, 0.0, 0.0),
                ],
            );
            // `length` property of StealthTip is |vector| * 1.6.
            let vector = m.tree.tip_point(m.root) - m.tree.tip_base(m.root);
            let cur = vector.length() * 1.6;
            m.tree.scale(m.root, length / cur, crate::About::default());
            m
        }
    }
}

/// Default tip color used when none is specified.
pub const DEFAULT_TIP_COLOR: ManimColor = WHITE;
