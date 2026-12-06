//! Phase 2 geometry tests. Counts and positions follow Manim CE 0.19.1 constructors
//! (derived by hand from the source: see comments).

use proptest::prelude::*;
use rnim_mobject::prelude::*;

fn close(a: Vec3, b: Vec3, tol: f64) -> bool {
    (a - b).length() < tol
}

/// Polygon area of a mobject's subpaths by flattening each curve (sum of |shoelace| with
/// orientation, so holes subtract).
fn area(m: &Mobject) -> f64 {
    let mut total = 0.0;
    for sp in m.tree.subpaths(m.root) {
        let mut poly = Vec::new();
        for c in sp.chunks_exact(4) {
            for i in 0..40 {
                poly.push(rnim_core::bezier::bezier(c, i as f64 / 40.0));
            }
        }
        let mut a = 0.0;
        for i in 0..poly.len() {
            let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
            a += p.x * q.y - q.x * p.y;
        }
        total += a / 2.0;
    }
    total.abs()
}

#[test]
fn arc_family_point_counts() {
    assert_eq!(Arc::new(1.0, 0.0, TAU / 4.0).points().len(), 32);
    assert_eq!(Annulus::new(1.0, 2.0).points().len(), 64);
    assert_eq!(
        AnnularSector::new(1.0, 2.0, TAU / 4.0, 0.0).points().len(),
        72
    );
    assert_eq!(Sector::new(1.0, TAU / 4.0, 0.0).points().len(), 72);
    assert_eq!(
        CubicBezier::new(ORIGIN, UP, RIGHT + UP, RIGHT)
            .points()
            .len(),
        4
    );
    assert_eq!(
        ArcBetweenPoints::new(LEFT, RIGHT, PI / 2.0).points().len(),
        32
    );
}

#[test]
fn ellipse_and_dots() {
    let e = Ellipse::new(4.0, 1.0);
    assert!((e.get_width() - 4.0).abs() < 1e-9 && (e.get_height() - 1.0).abs() < 1e-9);
    assert!((SmallDot::new().get_width() - 0.08).abs() < 1e-3);
    assert!((LargeDot::new().get_width() - 0.32).abs() < 1e-3);
    let a = AnnotationDot::new();
    assert_eq!(a.get_stroke_width(), 5.0);
    assert_eq!(a.get_color().to_hex(), BLUE.to_hex());
}

#[test]
fn arc_between_points_geometry() {
    let a = ArcBetweenPoints::new(LEFT, RIGHT, PI / 2.0);
    assert!(close(a.get_start().unwrap(), LEFT, 1e-9) && close(a.get_end().unwrap(), RIGHT, 1e-9));
    let r = a.tree.node(a.root).arc.unwrap().radius;
    assert!((r - 2f64.sqrt()).abs() < 1e-9, "radius {r}");
    assert!(ArcBetweenPoints::with_radius(LEFT, RIGHT, 0.5).is_err());
    let b = ArcBetweenPoints::with_radius(LEFT, RIGHT, 2.0).unwrap();
    assert!(close(b.get_start().unwrap(), LEFT, 1e-9));
}

#[test]
fn circle_from_three_points() {
    let c = Circle::from_three_points(RIGHT, UP, LEFT).unwrap();
    assert!((c.get_width() - 2.0).abs() < 1e-3 && close(c.get_center(), ORIGIN, 1e-9));
    assert!(Circle::from_three_points(LEFT, ORIGIN, RIGHT).is_err());
}

#[test]
fn line_buff_and_helpers() {
    let l = Line::with(LEFT, RIGHT, 0.5, 0.0);
    assert!(close(
        l.get_start().unwrap(),
        Vec3::new(-0.5, 0.0, 0.0),
        1e-9
    ));
    assert!((l.get_length() - 1.0).abs() < 1e-9);
    let l = Line::new(ORIGIN, RIGHT * 2.0 + UP * 2.0);
    assert!((l.get_angle() - PI / 4.0).abs() < 1e-12);
    assert!(close(
        l.get_projection(RIGHT * 2.0),
        Vec3::new(1.0, 1.0, 0.0),
        1e-9
    ));
    assert!((l.clone().set_length(1.0).get_length() - 1.0).abs() < 1e-9);
}

#[test]
fn line_between_mobjects_uses_boundaries() {
    let a = Square::new().shift(LEFT * 3.0);
    let b = Square::new().shift(RIGHT * 3.0);
    let l = Line::between(Endpoint::Mobject(&a), Endpoint::Mobject(&b), 0.0, 0.0);
    assert!(
        (l.get_start().unwrap().x + 2.0).abs() < 1e-9
            && (l.get_end().unwrap().x - 2.0).abs() < 1e-9
    );
}

#[test]
fn dashed_line_structure() {
    let d = DashedLine::new(LEFT, RIGHT);
    // ceil(2 / 0.05 * 0.5) = 20 dashes
    assert!((19..=21).contains(&d.len()), "dashes: {}", d.len());
    assert!(close(d.get_start().unwrap(), LEFT, 1e-6));
    assert!(close(d.get_end().unwrap(), RIGHT, 1e-6));
}

#[test]
fn tangent_line_is_horizontal_at_top_of_circle() {
    let c = Circle::new();
    let t = TangentLine::new(&c, 0.25, 1.0, 1e-6).unwrap();
    assert!((t.get_length() - 1.0).abs() < 1e-9);
    assert!(t.get_unit_vector().y.abs() < 1e-3);
}

#[test]
fn elbow_shape() {
    let e = Elbow::new(0.2, 0.0);
    assert!((e.get_width() - 0.2).abs() < 1e-9 && (e.get_height() - 0.2).abs() < 1e-9);
}

#[test]
fn arrow_defaults() {
    // Manim: Arrow(LEFT, RIGHT) has buff 0.25 -> shaft from x=-0.75, tip point at x=0.75.
    let a = Arrow::new(LEFT, RIGHT);
    assert!(a.has_tip() && !a.has_start_tip());
    assert!(close(
        a.get_start().unwrap(),
        Vec3::new(-0.75, 0.0, 0.0),
        1e-9
    ));
    assert!(close(a.get_end().unwrap(), Vec3::new(0.75, 0.0, 0.0), 1e-9));
    assert_eq!(a.get_stroke_width(), 6.0);
    let tip = a.tree.get_tips(a.root)[0];
    assert!(
        (a.tree.get_width(tip) - 0.35).abs() < 1e-9 && (a.tree.get_height(tip) - 0.35).abs() < 1e-9
    );
    // the shaft stops at the tip base
    let shaft_end = a.points()[a.points().len() - 1];
    assert!(
        (shaft_end.x - (0.75 - 0.35)).abs() < 1e-9,
        "shaft end {shaft_end:?}"
    );
}

#[test]
fn arrow_scale_keeps_tip_size() {
    let a = Arrow::new(LEFT, RIGHT).scale(2.0);
    let tip = a.tree.get_tips(a.root)[0];
    assert!(
        (a.tree.get_width(tip) - 0.35).abs() < 1e-9,
        "tip width {}",
        a.tree.get_width(tip)
    );
    assert!(close(a.get_end().unwrap(), Vec3::new(1.5, 0.0, 0.0), 1e-9));
}

#[test]
fn short_arrow_limits_tip_and_stroke() {
    let a = Arrow::with(
        ORIGIN,
        RIGHT * 0.4,
        ArrowOptions {
            buff: 0.0,
            ..Default::default()
        },
    );
    let tip = a.tree.get_tips(a.root)[0];
    assert!((a.tree.get_width(tip) - 0.1).abs() < 1e-9); // 0.25 * 0.4
    assert!(a.get_stroke_width() <= 5.0 * 0.4 + 1e-9);
}

#[test]
fn vector_and_double_arrow() {
    let v = Vector::new(RIGHT * 2.0);
    assert!(
        close(v.get_start().unwrap(), ORIGIN, 1e-9)
            && close(v.get_end().unwrap(), RIGHT * 2.0, 1e-9)
    );
    let d = DoubleArrow::new(LEFT, RIGHT);
    assert!(d.has_tip() && d.has_start_tip());
    assert!(close(
        d.get_start().unwrap(),
        Vec3::new(-0.75, 0.0, 0.0),
        1e-9
    ));
    assert!(close(d.get_end().unwrap(), Vec3::new(0.75, 0.0, 0.0), 1e-9));
}

#[test]
fn arrow_tip_shapes_all_construct() {
    for shape in TIP_SHAPES {
        let a = Arrow::with(
            LEFT,
            RIGHT,
            ArrowOptions {
                tip_shape: shape,
                ..Default::default()
            },
        );
        assert!(a.has_tip(), "{shape:?}");
        assert!(
            close(a.get_end().unwrap(), Vec3::new(0.75, 0.0, 0.0), 1e-6),
            "{shape:?} end {:?}",
            a.get_end()
        );
    }
}

#[test]
fn curved_arrows() {
    let c = CurvedArrow::new(LEFT, RIGHT);
    assert!(c.has_tip());
    assert!(close(c.get_end().unwrap(), RIGHT, 1e-6));
    let d = CurvedDoubleArrow::new(LEFT, RIGHT);
    assert!(d.has_tip() && d.has_start_tip());
}

#[test]
fn angle_and_right_angle() {
    let (l1, l2) = (Line::new(ORIGIN, RIGHT * 2.0), Line::new(ORIGIN, UP * 2.0));
    let a = Angle::new(&l1, &l2, AngleOptions::default()).unwrap();
    assert!((Angle::value(&a) - PI / 2.0).abs() < 1e-12);
    assert!(close(a.get_start().unwrap(), RIGHT * 0.4, 1e-9));
    let other = Angle::new(
        &l1,
        &l2,
        AngleOptions {
            other_angle: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!((Angle::value(&other) + 3.0 * PI / 2.0).abs() < 1e-12);
    let r = RightAngle::new(&l1, &l2, None).unwrap();
    let v = Polygram::vertices(&r);
    assert!(close(v[0], RIGHT * 0.4, 1e-9) && close(v[1], Vec3::new(0.4, 0.4, 0.0), 1e-9));
    let par = Line::new(UP, UP + RIGHT);
    assert!(Angle::new(&l1, &par, AngleOptions::default()).is_err());
    let t = Angle::from_three_points(
        RIGHT,
        ORIGIN,
        UP,
        AngleOptions {
            dot: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(t.len(), 1);
}

#[test]
fn polygram_family() {
    assert_eq!(Star::new(5).unwrap().points().len(), 40);
    let s = Star::new(5).unwrap();
    assert!(close(Polygram::vertices(&s)[0], UP, 1e-9));
    assert!(Star::with(4, 1.0, None, 2, None).is_err());
    let p = RegularPolygram::new(6, 2);
    assert_eq!(Polygram::vertex_groups(&p).len(), 2); // hexagram = 2 triangles
    assert_eq!(RegularPolygon::new(5).points().len(), 20);
    assert_eq!(Polygram::vertex_groups(&Square::new()).len(), 1);
}

#[test]
fn rectangle_with_grid() {
    let r = Rectangle::with(RectangleOptions {
        grid_xstep: Some(1.0),
        grid_ystep: Some(1.0),
        ..Default::default()
    });
    assert_eq!(r.len(), 1);
    let grid = r.submobject(0).unwrap();
    assert_eq!(grid.len(), 2);
    assert_eq!(grid.submobject(0).unwrap().len(), 3); // x lines at 1,2,3 of width 4
    assert_eq!(grid.submobject(1).unwrap().len(), 1); // y line at 1 of height 2
}

#[test]
fn rounded_rectangle_and_cutout() {
    let r = RoundedRectangle::new(4.0, 2.0, 0.5);
    assert_eq!(r.points().len(), 32);
    assert!((r.get_width() - 4.0).abs() < 1e-9 && (r.get_height() - 2.0).abs() < 1e-9);
    // corner is cut: top-right corner of bounding box is not on the path
    let near_corner = r
        .points()
        .iter()
        .any(|p| close(*p, Vec3::new(2.0, 1.0, 0.0), 1e-6));
    assert!(!near_corner);
    let c = Cutout::new(&Square::with_side(4.0), &[Circle::new()]);
    assert_eq!(c.points().len(), 16 + 32);
    assert!(
        (area(&c) - (16.0 - PI)).abs() < 0.05,
        "cutout area {}",
        area(&c)
    );
}

#[test]
fn shape_matchers() {
    let c = Circle::new();
    let s = SurroundingRectangle::new(&c);
    assert!((s.get_width() - (c.get_width() + 0.2)).abs() < 1e-9);
    assert_eq!(s.get_color().to_hex(), YELLOW.to_hex());
    let b = BackgroundRectangle::new(&c, BLACK);
    assert_eq!(b.get_fill_opacity(), 0.75);
    assert_eq!(b.get_stroke_width(), 0.0);
    let x = Cross::over(&Square::with_side(4.0));
    assert!((x.get_width() - 4.0).abs() < 1e-9 && (x.get_height() - 4.0).abs() < 1e-9);
    let u = Underline::new(&c);
    assert!((u.get_width() - c.get_width()).abs() < 1e-9);
    assert!((u.get_top().y - (c.get_bottom().y - 0.1)).abs() < 1e-9);
}

#[test]
fn brace_geometry() {
    let sq = Square::new();
    let b = Brace::new(&sq);
    assert!((b.get_width() - 2.0).abs() < 1e-9);
    let d = Brace::get_direction(&b);
    assert!(d.y < -0.9, "direction {d:?}");
    let tip = Brace::get_tip(&b);
    assert!(tip.x.abs() < 0.05 && tip.y < -1.2, "tip {tip:?}");
    let up = Brace::with(&sq, UP, 0.2, 2.0);
    assert!(Brace::get_direction(&up).y > 0.9);
    assert!(up.get_bottom().y >= 1.2 - 1e-9);
    // original mobject is untouched
    assert!(close(sq.get_center(), ORIGIN, 1e-12));
    let bb = BraceBetweenPoints::new(LEFT, RIGHT, None);
    assert!(Brace::get_direction(&bb).y < -0.9);
    let label = BraceLabel::new(&sq, Dot::new(), DOWN, 0.2);
    assert_eq!(label.len(), 2);
}

#[test]
fn arc_brace_builds() {
    let arc = Arc::new(2.0, 0.0, PI / 2.0);
    let b = ArcBrace::new(&arc, RIGHT);
    assert!(!b.points().is_empty());
    assert!(b.points().iter().all(|p| p.is_finite()));
}

#[test]
fn arc_polygons() {
    let tri = [UP, DL, DR];
    let p = ArcPolygon::new(&tri, PI / 4.0);
    assert_eq!(p.len(), 3);
    assert_eq!(p.points().len(), 96);
    assert!(ArcPolygon::with_radius(&tri, 0.1).is_err());
    let arcs: Vec<Mobject> = (0..3)
        .map(|i| ArcBetweenPoints::new(tri[i], tri[(i + 1) % 3], PI / 4.0))
        .collect();
    let q = ArcPolygonFromArcs::new(arcs);
    assert!(q.points().len() >= 96);
}

#[test]
fn boolean_ops_basic() {
    let a = Circle::new().shift(LEFT * 0.5);
    let b = Circle::new().shift(RIGHT * 0.5);
    let (aa, ab) = (area(&a), area(&b));
    let u = Union::new(&[&a, &b]).unwrap();
    let i = Intersection::new(&[&a, &b]).unwrap();
    let d = Difference::new(&a, &b);
    let x = Exclusion::new(&[&a, &b]).unwrap();
    let (au, ai, ad, ax) = (area(&u), area(&i), area(&d), area(&x));
    assert!(
        (au + ai - aa - ab).abs() / (aa + ab) < 0.02,
        "union {au} inter {ai}"
    );
    assert!((ad - (aa - ai)).abs() / aa < 0.02, "diff {ad}");
    assert!(
        (ax - (aa + ab - 2.0 * ai)).abs() / (aa + ab) < 0.03,
        "xor {ax}"
    );
    assert!(ai > 0.5 && ai < aa);
    assert!(Union::new(&[&a]).is_err());
}

#[test]
fn boolean_disjoint_and_nested() {
    let a = Circle::new();
    let far = Circle::new().shift(RIGHT * 5.0);
    assert!((area(&Union::new(&[&a, &far]).unwrap()) - 2.0 * PI).abs() < 0.1);
    assert!(area(&Intersection::new(&[&a, &far]).unwrap()) < 1e-6);
    let small = Circle::with_radius(0.5);
    assert!((area(&Union::new(&[&a, &small]).unwrap()) - PI).abs() < 0.05);
    assert!((area(&Difference::new(&a, &small)) - (PI - PI * 0.25)).abs() < 0.05);
}

proptest! {
    #[test]
    fn boolean_area_identity(dx in 0.3f64..1.7, r2 in 0.6f64..1.4) {
        let a = Circle::new();
        let b = Circle::with_radius(r2).shift(RIGHT * dx);
        let (aa, ab) = (area(&a), area(&b));
        let u = area(&Union::new(&[&a, &b]).unwrap());
        let i = area(&Intersection::new(&[&a, &b]).unwrap());
        prop_assert!(((u + i) - (aa + ab)).abs() / (aa + ab) < 0.03, "u={u} i={i} aa={aa} ab={ab}");
    }

    #[test]
    fn arrow_end_is_at_target(angle in 0.0f64..TAU, len in 1.0f64..5.0) {
        let end = Vec3::new(len * angle.cos(), len * angle.sin(), 0.0);
        let a = Arrow::with(ORIGIN, end, ArrowOptions { buff: 0.0, ..Default::default() });
        prop_assert!((a.get_end().unwrap() - end).length() < 1e-6);
        prop_assert!(a.get_start().unwrap().length() < 1e-6);
    }
}
