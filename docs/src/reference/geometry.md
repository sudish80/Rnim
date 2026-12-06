# mobject.geometry

Every class below has a rendered thumbnail (320x180, produced by the CPU renderer) and a golden-image test. Constructors return a chainable `Mobject` builder. Regenerate with `cargo run -p rnim --example geometry_gallery`.

## Arc

Circular arc.

```rust,ignore
scene.add(Arc::new(1.5, 0.0, TAU * 0.6).set_color(TEAL));
```

![Arc](images/geometry/Arc.png)

## ArcBetweenPoints

Arc through two points.

```rust,ignore
scene.add(ArcBetweenPoints::new(LEFT * 2.0, RIGHT * 2.0, TAU / 3.0).set_color(TEAL));
```

![ArcBetweenPoints](images/geometry/ArcBetweenPoints.png)

## CurvedArrow

Arc with a tip.

```rust,ignore
scene.add(CurvedArrow::new(LEFT * 2.0, RIGHT * 2.0));
```

![CurvedArrow](images/geometry/CurvedArrow.png)

## CurvedDoubleArrow

Arc with tips at both ends.

```rust,ignore
scene.add(CurvedDoubleArrow::new(LEFT * 2.0, RIGHT * 2.0));
```

![CurvedDoubleArrow](images/geometry/CurvedDoubleArrow.png)

## Circle

Circle, red by default.

```rust,ignore
scene.add(Circle::new().set_fill(PINK, 0.5));
```

![Circle](images/geometry/Circle.png)

## Dot

Small filled circle.

```rust,ignore
scene.add(Dot::at(ORIGIN));
```

![Dot](images/geometry/Dot.png)

## SmallDot

Dot with radius 0.04.

```rust,ignore
scene.add(SmallDot::new());
```

![SmallDot](images/geometry/SmallDot.png)

## LargeDot

Dot with radius 0.16.

```rust,ignore
scene.add(LargeDot::new());
```

![LargeDot](images/geometry/LargeDot.png)

## AnnotationDot

Blue dot with white outline.

```rust,ignore
scene.add(AnnotationDot::new());
```

![AnnotationDot](images/geometry/AnnotationDot.png)

## Ellipse

Stretched circle.

```rust,ignore
scene.add(Ellipse::new(4.0, 2.0).set_color(ORANGE));
```

![Ellipse](images/geometry/Ellipse.png)

## AnnularSector

Ring segment.

```rust,ignore
scene.add(AnnularSector::new(1.0, 2.0, TAU / 4.0, 0.0).set_color(GOLD));
```

![AnnularSector](images/geometry/AnnularSector.png)

## Sector

Pie slice.

```rust,ignore
scene.add(Sector::new(2.0, TAU / 3.0, 0.0).set_color(MAROON));
```

![Sector](images/geometry/Sector.png)

## Annulus

Ring.

```rust,ignore
scene.add(Annulus::new(1.0, 2.0).set_color(PURPLE));
```

![Annulus](images/geometry/Annulus.png)

## CubicBezier

Single cubic curve.

```rust,ignore
scene.add(CubicBezier::new(LEFT * 2.0, LEFT + UP * 3.0, RIGHT + DOWN * 3.0, RIGHT * 2.0).set_color(GREEN));
```

![CubicBezier](images/geometry/CubicBezier.png)

## ArcPolygon

Vertices joined by arcs.

```rust,ignore
scene.add(ArcPolygon::new(&[UP * 1.5, DL * 1.5, DR * 1.5], PI / 4.0).set_color(TEAL));
```

![ArcPolygon](images/geometry/ArcPolygon.png)

## ArcPolygonFromArcs

Arcs joined by connecting lines.

```rust,ignore
scene.add(ArcPolygonFromArcs::new(vec![ArcBetweenPoints::new(LEFT * 2.0, RIGHT * 2.0, PI / 4.0), ArcBetweenPoints::new(RIGHT * 2.0 + UP, LEFT * 2.0 + UP, PI / 4.0)]));
```

![ArcPolygonFromArcs](images/geometry/ArcPolygonFromArcs.png)

## Line

Straight line.

```rust,ignore
scene.add(Line::new(LEFT * 3.0 + DOWN, RIGHT * 3.0 + UP));
```

![Line](images/geometry/Line.png)

## DashedLine

Dashed line.

```rust,ignore
scene.add(DashedLine::new(LEFT * 3.0, RIGHT * 3.0));
```

![DashedLine](images/geometry/DashedLine.png)

## TangentLine

Tangent to a curve.

```rust,ignore
scene.add(TangentLine::new(&circle, 0.125, 3.0, 1e-6).unwrap().set_color(YELLOW));
```

![TangentLine](images/geometry/TangentLine.png)

## Elbow

L-shaped marker.

```rust,ignore
scene.add(Elbow::new(1.0, 0.0));
```

![Elbow](images/geometry/Elbow.png)

## Arrow

Line with a triangle tip.

```rust,ignore
scene.add(Arrow::new(LEFT * 3.0, RIGHT * 3.0));
```

![Arrow](images/geometry/Arrow.png)

## Vector

Arrow from the origin.

```rust,ignore
scene.add(Vector::new(RIGHT * 2.0 + UP * 2.0));
```

![Vector](images/geometry/Vector.png)

## DoubleArrow

Tips at both ends.

```rust,ignore
scene.add(DoubleArrow::new(LEFT * 3.0, RIGHT * 3.0));
```

![DoubleArrow](images/geometry/DoubleArrow.png)

## Angle

Angle between two lines.

```rust,ignore
scene.add(Angle::new(&l1, &l2, AngleOptions { radius: Some(0.8), ..Default::default() }).unwrap());
```

![Angle](images/geometry/Angle.png)

## RightAngle

Right-angle marker.

```rust,ignore
scene.add(RightAngle::new(&l1, &l2, Some(0.6)).unwrap());
```

![RightAngle](images/geometry/RightAngle.png)

## Polygon

Closed polygon.

```rust,ignore
scene.add(Polygon::new(&[ORIGIN, RIGHT * 2.0, UP * 2.0, LEFT]).set_fill(GREEN, 0.7));
```

![Polygon](images/geometry/Polygon.png)

## RegularPolygon

Regular n-gon.

```rust,ignore
scene.add(RegularPolygon::new(6).set_fill(BLUE, 0.5));
```

![RegularPolygon](images/geometry/RegularPolygon.png)

## Triangle

Equilateral triangle.

```rust,ignore
scene.add(Triangle::new().set_fill(RED, 0.5));
```

![Triangle](images/geometry/Triangle.png)

## Star

n-pointed star.

```rust,ignore
scene.add(Star::new(5).unwrap().set_fill(YELLOW, 0.8));
```

![Star](images/geometry/Star.png)

## Polygram

Several closed loops.

```rust,ignore
scene.add(Polygram::new(&[vec![UL, UR, DR], vec![DL * 0.5, UR * 0.5, UL * 0.5]]));
```

![Polygram](images/geometry/Polygram.png)

## RegularPolygram

Star polygon {6/2}.

```rust,ignore
scene.add(RegularPolygram::new(6, 2));
```

![RegularPolygram](images/geometry/RegularPolygram.png)

## Rectangle

Rectangle.

```rust,ignore
scene.add(Rectangle::with(RectangleOptions { grid_xstep: Some(1.0), grid_ystep: Some(1.0), ..Default::default() }));
```

![Rectangle](images/geometry/Rectangle.png)

## Square

Square.

```rust,ignore
scene.add(Square::new().set_fill(BLUE, 0.5));
```

![Square](images/geometry/Square.png)

## RoundedRectangle

Rectangle with rounded corners.

```rust,ignore
scene.add(RoundedRectangle::new(4.0, 2.0, 0.5).set_fill(PURPLE, 0.5));
```

![RoundedRectangle](images/geometry/RoundedRectangle.png)

## Cutout

Shape with holes.

```rust,ignore
scene.add(Cutout::new(&Square::with_side(4.0), &[Circle::new()]).set_fill(BLUE, 0.8));
```

![Cutout](images/geometry/Cutout.png)

## ArrowTriangleFilledTip

Default tip.

```rust,ignore
scene.add(Arrow::with(LEFT * 2.0, RIGHT * 2.0, ArrowOptions { tip_shape: TipShape::TriangleFilled, ..Default::default() }));
```

![ArrowTriangleFilledTip](images/geometry/ArrowTriangleFilledTip.png)

## ArrowTriangleTip

Outlined triangle tip.

```rust,ignore
scene.add(Arrow::with(LEFT * 2.0, RIGHT * 2.0, ArrowOptions { tip_shape: TipShape::Triangle, ..Default::default() }));
```

![ArrowTriangleTip](images/geometry/ArrowTriangleTip.png)

## ArrowCircleFilledTip

Filled circle tip.

```rust,ignore
scene.add(Arrow::with(LEFT * 2.0, RIGHT * 2.0, ArrowOptions { tip_shape: TipShape::CircleFilled, ..Default::default() }));
```

![ArrowCircleFilledTip](images/geometry/ArrowCircleFilledTip.png)

## ArrowCircleTip

Circle tip.

```rust,ignore
scene.add(Arrow::with(LEFT * 2.0, RIGHT * 2.0, ArrowOptions { tip_shape: TipShape::Circle, ..Default::default() }));
```

![ArrowCircleTip](images/geometry/ArrowCircleTip.png)

## ArrowSquareFilledTip

Filled square tip.

```rust,ignore
scene.add(Arrow::with(LEFT * 2.0, RIGHT * 2.0, ArrowOptions { tip_shape: TipShape::SquareFilled, ..Default::default() }));
```

![ArrowSquareFilledTip](images/geometry/ArrowSquareFilledTip.png)

## ArrowSquareTip

Square tip.

```rust,ignore
scene.add(Arrow::with(LEFT * 2.0, RIGHT * 2.0, ArrowOptions { tip_shape: TipShape::Square, ..Default::default() }));
```

![ArrowSquareTip](images/geometry/ArrowSquareTip.png)

## StealthTip

Stealth tip.

```rust,ignore
scene.add(Arrow::with(LEFT * 2.0, RIGHT * 2.0, ArrowOptions { tip_shape: TipShape::Stealth, ..Default::default() }));
```

![StealthTip](images/geometry/StealthTip.png)

## Brace

Curly brace under a mobject.

```rust,ignore
scene.add(Mobject::vgroup(vec![sq(), Brace::new(&sq())]));
```

![Brace](images/geometry/Brace.png)

## BraceBetweenPoints

Brace between two points.

```rust,ignore
scene.add(BraceBetweenPoints::new(LEFT * 2.0 + DOWN, RIGHT * 2.0 + UP, None));
```

![BraceBetweenPoints](images/geometry/BraceBetweenPoints.png)

## BraceLabel

Brace with a label.

```rust,ignore
scene.add(Mobject::vgroup(vec![sq(), BraceLabel::new(&sq(), label(), DOWN, 0.2)]));
```

![BraceLabel](images/geometry/BraceLabel.png)

## ArcBrace

Brace around an arc.

```rust,ignore
scene.add(Mobject::vgroup(vec![Arc::new(2.0, 0.0, PI / 2.0).set_color(TEAL), ArcBrace::new(&Arc::new(2.0, 0.0, PI / 2.0), RIGHT)]));
```

![ArcBrace](images/geometry/ArcBrace.png)

## SurroundingRectangle

Frame around a mobject.

```rust,ignore
scene.add(Mobject::vgroup(vec![circle.clone(), SurroundingRectangle::new(&circle)]));
```

![SurroundingRectangle](images/geometry/SurroundingRectangle.png)

## BackgroundRectangle

Translucent box behind a mobject.

```rust,ignore
scene.add(Mobject::vgroup(vec![BackgroundRectangle::new(&circle, BLUE_E), circle.clone()]));
```

![BackgroundRectangle](images/geometry/BackgroundRectangle.png)

## Cross

X over a mobject.

```rust,ignore
scene.add(Cross::over(&sq()));
```

![Cross](images/geometry/Cross.png)

## Underline

Line under a mobject.

```rust,ignore
scene.add(Mobject::vgroup(vec![circle.clone(), Underline::new(&circle)]));
```

![Underline](images/geometry/Underline.png)

## Label

Boxed label.

```rust,ignore
scene.add(Label::new(&label(), BLACK));
```

![Label](images/geometry/Label.png)

## LabeledDot

Dot containing a label.

```rust,ignore
scene.add(LabeledDot::with_label(label()));
```

![LabeledDot](images/geometry/LabeledDot.png)

## LabeledLine

Line with a label.

```rust,ignore
scene.add(LabeledLine::new(LEFT * 3.0, RIGHT * 3.0, &label(), 0.5, BLACK));
```

![LabeledLine](images/geometry/LabeledLine.png)

## LabeledArrow

Arrow with a label.

```rust,ignore
scene.add(LabeledArrow::new(LEFT * 3.0, RIGHT * 3.0, &label(), 0.5, BLACK));
```

![LabeledArrow](images/geometry/LabeledArrow.png)

## Union

Union of shapes.

```rust,ignore
scene.add(Union::new(&[&a(), &b()]).unwrap().set_fill(GREEN, 0.7));
```

![Union](images/geometry/Union.png)

## Intersection

Intersection of shapes.

```rust,ignore
scene.add(Intersection::new(&[&a(), &b()]).unwrap().set_fill(GREEN, 0.7));
```

![Intersection](images/geometry/Intersection.png)

## Difference

First shape minus the second.

```rust,ignore
scene.add(Difference::new(&a(), &b()).set_fill(GREEN, 0.7));
```

![Difference](images/geometry/Difference.png)

## Exclusion

Symmetric difference.

```rust,ignore
scene.add(Exclusion::new(&[&a(), &b()]).unwrap().set_fill(GREEN, 0.7));
```

![Exclusion](images/geometry/Exclusion.png)

