//! One documented example per geometry class. Used by the golden-image tests and by the
//! reference documentation generator (`cargo run -p rnim --example geometry_gallery`).

use super::*;
use crate::builder::Mobject;
use rnim_core::color::manim_colors::*;
use rnim_core::constants::*;

/// A documented example of one geometry class.
pub struct CatalogEntry {
    /// rnim name (Manim's class name).
    pub name: &'static str,
    /// One-line description.
    pub summary: &'static str,
    /// Source of the example expression (as written in the catalog).
    pub code: &'static str,
    /// The built mobject.
    pub mobject: Mobject,
}

macro_rules! entry {
    ($name:expr, $summary:expr, $e:expr) => {
        CatalogEntry {
            name: $name,
            summary: $summary,
            code: stringify!($e),
            mobject: $e,
        }
    };
}

fn label() -> Mobject {
    // Stand-in for a `MathTex`/`Text` label (those engines arrive in Phases 5-6).
    Mobject::vgroup(vec![Square::with_side(0.4).set_color(GREEN)])
}

/// Every geometry class with an example, in documentation order.
pub fn catalog() -> Vec<CatalogEntry> {
    let sq = || Square::new().set_color(BLUE);
    let l1 = Line::new(ORIGIN, RIGHT * 2.0);
    let l2 = Line::new(ORIGIN, UP * 2.0);
    let circle = Circle::new().set_color(RED);
    let a = || Circle::new().shift(LEFT * 0.5).set_fill(BLUE, 0.5);
    let b = || Circle::new().shift(RIGHT * 0.5).set_fill(YELLOW, 0.5);
    vec![
        entry!(
            "Arc",
            "Circular arc.",
            Arc::new(1.5, 0.0, TAU * 0.6).set_color(TEAL)
        ),
        entry!(
            "ArcBetweenPoints",
            "Arc through two points.",
            ArcBetweenPoints::new(LEFT * 2.0, RIGHT * 2.0, TAU / 3.0).set_color(TEAL)
        ),
        entry!(
            "CurvedArrow",
            "Arc with a tip.",
            CurvedArrow::new(LEFT * 2.0, RIGHT * 2.0)
        ),
        entry!(
            "CurvedDoubleArrow",
            "Arc with tips at both ends.",
            CurvedDoubleArrow::new(LEFT * 2.0, RIGHT * 2.0)
        ),
        entry!(
            "Circle",
            "Circle, red by default.",
            Circle::new().set_fill(PINK, 0.5)
        ),
        entry!("Dot", "Small filled circle.", Dot::at(ORIGIN)),
        entry!("SmallDot", "Dot with radius 0.04.", SmallDot::new()),
        entry!("LargeDot", "Dot with radius 0.16.", LargeDot::new()),
        entry!(
            "AnnotationDot",
            "Blue dot with white outline.",
            AnnotationDot::new()
        ),
        entry!(
            "Ellipse",
            "Stretched circle.",
            Ellipse::new(4.0, 2.0).set_color(ORANGE)
        ),
        entry!(
            "AnnularSector",
            "Ring segment.",
            AnnularSector::new(1.0, 2.0, TAU / 4.0, 0.0).set_color(GOLD)
        ),
        entry!(
            "Sector",
            "Pie slice.",
            Sector::new(2.0, TAU / 3.0, 0.0).set_color(MAROON)
        ),
        entry!("Annulus", "Ring.", Annulus::new(1.0, 2.0).set_color(PURPLE)),
        entry!(
            "CubicBezier",
            "Single cubic curve.",
            CubicBezier::new(LEFT * 2.0, LEFT + UP * 3.0, RIGHT + DOWN * 3.0, RIGHT * 2.0)
                .set_color(GREEN)
        ),
        entry!(
            "ArcPolygon",
            "Vertices joined by arcs.",
            ArcPolygon::new(&[UP * 1.5, DL * 1.5, DR * 1.5], PI / 4.0).set_color(TEAL)
        ),
        entry!(
            "ArcPolygonFromArcs",
            "Arcs joined by connecting lines.",
            ArcPolygonFromArcs::new(vec![
                ArcBetweenPoints::new(LEFT * 2.0, RIGHT * 2.0, PI / 4.0),
                ArcBetweenPoints::new(RIGHT * 2.0 + UP, LEFT * 2.0 + UP, PI / 4.0)
            ])
        ),
        entry!(
            "Line",
            "Straight line.",
            Line::new(LEFT * 3.0 + DOWN, RIGHT * 3.0 + UP)
        ),
        entry!(
            "DashedLine",
            "Dashed line.",
            DashedLine::new(LEFT * 3.0, RIGHT * 3.0)
        ),
        entry!(
            "TangentLine",
            "Tangent to a curve.",
            TangentLine::new(&circle, 0.125, 3.0, 1e-6)
                .unwrap()
                .set_color(YELLOW)
        ),
        entry!("Elbow", "L-shaped marker.", Elbow::new(1.0, 0.0)),
        entry!(
            "Arrow",
            "Line with a triangle tip.",
            Arrow::new(LEFT * 3.0, RIGHT * 3.0)
        ),
        entry!(
            "Vector",
            "Arrow from the origin.",
            Vector::new(RIGHT * 2.0 + UP * 2.0)
        ),
        entry!(
            "DoubleArrow",
            "Tips at both ends.",
            DoubleArrow::new(LEFT * 3.0, RIGHT * 3.0)
        ),
        entry!(
            "Angle",
            "Angle between two lines.",
            Angle::new(
                &l1,
                &l2,
                AngleOptions {
                    radius: Some(0.8),
                    ..Default::default()
                }
            )
            .unwrap()
        ),
        entry!(
            "RightAngle",
            "Right-angle marker.",
            RightAngle::new(&l1, &l2, Some(0.6)).unwrap()
        ),
        entry!(
            "Polygon",
            "Closed polygon.",
            Polygon::new(&[ORIGIN, RIGHT * 2.0, UP * 2.0, LEFT]).set_fill(GREEN, 0.7)
        ),
        entry!(
            "RegularPolygon",
            "Regular n-gon.",
            RegularPolygon::new(6).set_fill(BLUE, 0.5)
        ),
        entry!(
            "Triangle",
            "Equilateral triangle.",
            Triangle::new().set_fill(RED, 0.5)
        ),
        entry!(
            "Star",
            "n-pointed star.",
            Star::new(5).unwrap().set_fill(YELLOW, 0.8)
        ),
        entry!(
            "Polygram",
            "Several closed loops.",
            Polygram::new(&[vec![UL, UR, DR], vec![DL * 0.5, UR * 0.5, UL * 0.5]])
        ),
        entry!(
            "RegularPolygram",
            "Star polygon {6/2}.",
            RegularPolygram::new(6, 2)
        ),
        entry!(
            "Rectangle",
            "Rectangle.",
            Rectangle::with(RectangleOptions {
                grid_xstep: Some(1.0),
                grid_ystep: Some(1.0),
                ..Default::default()
            })
        ),
        entry!("Square", "Square.", Square::new().set_fill(BLUE, 0.5)),
        entry!(
            "RoundedRectangle",
            "Rectangle with rounded corners.",
            RoundedRectangle::new(4.0, 2.0, 0.5).set_fill(PURPLE, 0.5)
        ),
        entry!(
            "Cutout",
            "Shape with holes.",
            Cutout::new(&Square::with_side(4.0), &[Circle::new()]).set_fill(BLUE, 0.8)
        ),
        entry!(
            "ArrowTriangleFilledTip",
            "Default tip.",
            Arrow::with(
                LEFT * 2.0,
                RIGHT * 2.0,
                ArrowOptions {
                    tip_shape: TipShape::TriangleFilled,
                    ..Default::default()
                }
            )
        ),
        entry!(
            "ArrowTriangleTip",
            "Outlined triangle tip.",
            Arrow::with(
                LEFT * 2.0,
                RIGHT * 2.0,
                ArrowOptions {
                    tip_shape: TipShape::Triangle,
                    ..Default::default()
                }
            )
        ),
        entry!(
            "ArrowCircleFilledTip",
            "Filled circle tip.",
            Arrow::with(
                LEFT * 2.0,
                RIGHT * 2.0,
                ArrowOptions {
                    tip_shape: TipShape::CircleFilled,
                    ..Default::default()
                }
            )
        ),
        entry!(
            "ArrowCircleTip",
            "Circle tip.",
            Arrow::with(
                LEFT * 2.0,
                RIGHT * 2.0,
                ArrowOptions {
                    tip_shape: TipShape::Circle,
                    ..Default::default()
                }
            )
        ),
        entry!(
            "ArrowSquareFilledTip",
            "Filled square tip.",
            Arrow::with(
                LEFT * 2.0,
                RIGHT * 2.0,
                ArrowOptions {
                    tip_shape: TipShape::SquareFilled,
                    ..Default::default()
                }
            )
        ),
        entry!(
            "ArrowSquareTip",
            "Square tip.",
            Arrow::with(
                LEFT * 2.0,
                RIGHT * 2.0,
                ArrowOptions {
                    tip_shape: TipShape::Square,
                    ..Default::default()
                }
            )
        ),
        entry!(
            "StealthTip",
            "Stealth tip.",
            Arrow::with(
                LEFT * 2.0,
                RIGHT * 2.0,
                ArrowOptions {
                    tip_shape: TipShape::Stealth,
                    ..Default::default()
                }
            )
        ),
        entry!(
            "Brace",
            "Curly brace under a mobject.",
            Mobject::vgroup(vec![sq(), Brace::new(&sq())])
        ),
        entry!(
            "BraceBetweenPoints",
            "Brace between two points.",
            BraceBetweenPoints::new(LEFT * 2.0 + DOWN, RIGHT * 2.0 + UP, None)
        ),
        entry!(
            "BraceLabel",
            "Brace with a label.",
            Mobject::vgroup(vec![sq(), BraceLabel::new(&sq(), label(), DOWN, 0.2)])
        ),
        entry!(
            "ArcBrace",
            "Brace around an arc.",
            Mobject::vgroup(vec![
                Arc::new(2.0, 0.0, PI / 2.0).set_color(TEAL),
                ArcBrace::new(&Arc::new(2.0, 0.0, PI / 2.0), RIGHT)
            ])
        ),
        entry!(
            "SurroundingRectangle",
            "Frame around a mobject.",
            Mobject::vgroup(vec![circle.clone(), SurroundingRectangle::new(&circle)])
        ),
        entry!(
            "BackgroundRectangle",
            "Translucent box behind a mobject.",
            Mobject::vgroup(vec![
                BackgroundRectangle::new(&circle, BLUE_E),
                circle.clone()
            ])
        ),
        entry!("Cross", "X over a mobject.", Cross::over(&sq())),
        entry!(
            "Underline",
            "Line under a mobject.",
            Mobject::vgroup(vec![circle.clone(), Underline::new(&circle)])
        ),
        entry!("Label", "Boxed label.", Label::new(&label(), BLACK)),
        entry!(
            "LabeledDot",
            "Dot containing a label.",
            LabeledDot::with_label(label())
        ),
        entry!(
            "LabeledLine",
            "Line with a label.",
            LabeledLine::new(LEFT * 3.0, RIGHT * 3.0, &label(), 0.5, BLACK)
        ),
        entry!(
            "LabeledArrow",
            "Arrow with a label.",
            LabeledArrow::new(LEFT * 3.0, RIGHT * 3.0, &label(), 0.5, BLACK)
        ),
        entry!(
            "Union",
            "Union of shapes.",
            Union::new(&[&a(), &b()]).unwrap().set_fill(GREEN, 0.7)
        ),
        entry!(
            "Intersection",
            "Intersection of shapes.",
            Intersection::new(&[&a(), &b()])
                .unwrap()
                .set_fill(GREEN, 0.7)
        ),
        entry!(
            "Difference",
            "First shape minus the second.",
            Difference::new(&a(), &b()).set_fill(GREEN, 0.7)
        ),
        entry!(
            "Exclusion",
            "Symmetric difference.",
            Exclusion::new(&[&a(), &b()]).unwrap().set_fill(GREEN, 0.7)
        ),
    ]
}
