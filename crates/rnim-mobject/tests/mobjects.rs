//! Mobject behavior tests (point counts and positions follow Manim CE 0.19.1 constructors).

use proptest::prelude::*;
use rnim_mobject::prelude::*;

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-9
}

#[test]
fn point_counts() {
    assert_eq!(Circle::new().points().len(), 32); // 8 cubic curves
    assert_eq!(Square::new().points().len(), 16);
    assert_eq!(Line::default_line().points().len(), 4);
    assert_eq!(Triangle::new().points().len(), 12);
    assert_eq!(RegularPolygon::new(6).points().len(), 24);
}

#[test]
fn square_vertices_and_size() {
    let s = Square::new();
    let v = Polygon::vertices(&s);
    assert!(close(v[0], UR) && close(v[1], UL) && close(v[2], DL) && close(v[3], DR));
    assert!((s.get_width() - 2.0).abs() < 1e-12 && (s.get_height() - 2.0).abs() < 1e-12);
}

#[test]
fn circle_geometry() {
    let c = Circle::with_radius(2.0);
    assert!((c.get_width() - 4.0).abs() < 1e-3);
    assert!(close(c.get_center(), ORIGIN));
    assert!(close(c.get_start().unwrap(), RIGHT * 2.0));
    let p = c.point_from_proportion(0.25).unwrap();
    assert!(close(p, UP * 2.0) || (p - UP * 2.0).length() < 1e-3);
}

#[test]
fn critical_points_and_edges() {
    let r = Rectangle::new(4.0, 2.0).shift(RIGHT);
    assert!(close(r.get_right(), Vec3::new(3.0, 0.0, 0.0)));
    assert!(close(r.get_corner(UL), Vec3::new(-1.0, 1.0, 0.0)));
    let mut sq = Square::new();
    sq = sq.to_edge(UP);
    assert!((sq.get_top().y - (4.0 - 0.5)).abs() < 1e-9);
    sq = sq.to_corner(DL);
    assert!((sq.get_left().x + (rnim_core::constants::FRAME_X_RADIUS - 0.5)).abs() < 1e-9);
}

#[test]
fn scale_rotate_flip() {
    let t = Triangle::new().scale(2.0);
    assert!((t.get_height() - 3.0).abs() < 1e-9);
    let l = Line::new(ORIGIN, RIGHT).rotate_about(PI / 2.0, OUT, About::Point(ORIGIN));
    assert!(close(l.get_end().unwrap(), UP));
    let f = Line::new(RIGHT, RIGHT * 2.0).flip(UP);
    assert!(f.get_center().x < 0.0 || (f.get_center().x - 1.5).abs() < 1e-9);
}

#[test]
fn next_to_and_align() {
    let a = Square::new();
    let b = Circle::new().next_to(&a, RIGHT, 0.25);
    assert!((b.get_left().x - 1.25).abs() < 1e-9);
    let c = Dot::new().align_to(&a, UP);
    assert!((c.get_top().y - 1.0).abs() < 1e-9);
}

#[test]
fn arrange_centers_group() {
    let g = Mobject::vgroup(vec![Square::new(), Square::new(), Square::new()]).arrange(RIGHT, 0.5);
    assert!(close(g.get_center(), ORIGIN));
    assert!((g.get_width() - (6.0 + 1.0)).abs() < 1e-9);
}

#[test]
fn arrange_in_grid_two_by_two() {
    let kids: Vec<Mobject> = (0..4).map(|_| Square::with_side(1.0)).collect();
    let g = Mobject::vgroup(kids)
        .arrange_in_grid(&GridOptions {
            cols: Some(2),
            buff: (0.0, 0.0),
            ..Default::default()
        })
        .unwrap();
    assert!((g.get_width() - 2.0).abs() < 1e-9 && (g.get_height() - 2.0).abs() < 1e-9);
    // Default flow "rd": first child top-left.
    let first = g.submobject(0).unwrap();
    assert!(close(first.get_center(), Vec3::new(-0.5, 0.5, 0.0)));
}

#[test]
fn style_defaults_and_setters() {
    let c = Circle::new();
    assert_eq!(c.get_color().to_hex(), RED.to_hex());
    assert_eq!(c.get_fill_opacity(), 0.0);
    assert_eq!(c.get_stroke_width(), 4.0);
    let d = Dot::new();
    assert_eq!(d.get_fill_opacity(), 1.0);
    assert_eq!(d.get_stroke_width(), 0.0);
    let s = Square::new()
        .set_fill(PINK, 0.5)
        .set_stroke(BLUE, 8.0)
        .fade(0.5);
    assert!((s.get_fill_opacity() - 0.25).abs() < 1e-12);
    assert_eq!(s.get_stroke_width(), 8.0);
}

#[test]
fn family_and_errors() {
    let g = Mobject::group(vec![Square::new(), Circle::new()]);
    assert_eq!(g.tree.family(g.root).len(), 3);
    assert!(Mobject::empty().get_start().is_err());
    assert!(Mobject::empty().point_from_proportion(2.0).is_err());
}

#[test]
fn tree_prevents_cycles() {
    let mut t = MobjectTree::new();
    let a = t.graft(&Square::new().tree, Square::new().root).unwrap();
    assert!(t.add(a, a).is_err());
}

#[test]
fn partial_and_align_points() {
    let c = Circle::new();
    let mut t = c.tree.clone();
    let half = t.get_subcurve(c.root, 0.0, 0.5).unwrap();
    // Manim: integer_interpolate(0, 8, 0.5) = (4, 0.0) -> 5 curves, the last one degenerate.
    assert_eq!(t.num_curves(half), 5);
    let last = t.nth_curve_points(half, 4);
    assert!(last.iter().all(|p| (*p - last[0]).length() < 1e-12));
    let mut sq = Square::new();
    let mut cc = Circle::new();
    let (a, b) = (sq.root, cc.root);
    // align across trees by grafting into one
    let mut tree = MobjectTree::new();
    let ia = tree.graft(&sq.tree, a).unwrap();
    let ib = tree.graft(&cc.tree, b).unwrap();
    tree.align_points(ia, ib);
    assert_eq!(tree.points(ia).len(), tree.points(ib).len());
    assert_eq!(tree.points(ia).len(), 32);
    sq = Square::new();
    cc = Circle::new();
    let _ = (sq, cc);
}

#[test]
fn smooth_makes_closed_curve_continuous() {
    let mut m = Polygon::new(&[ORIGIN, RIGHT * 2.0, UP * 2.0]);
    m.tree.make_smooth(m.root);
    assert_eq!(m.points().len(), 12);
    assert!(m.tree.is_closed(m.root));
}

proptest! {
    #[test]
    fn shift_then_back_is_identity(x in -5.0f64..5.0, y in -5.0f64..5.0) {
        let s = Square::new();
        let t = s.clone().shift(Vec3::new(x, y, 0.0)).shift(Vec3::new(-x, -y, 0.0));
        prop_assert!(s.points().iter().zip(t.points()).all(|(a, b)| (*a - *b).length() < 1e-9));
    }

    #[test]
    fn scale_sets_width(w in 0.1f64..10.0) {
        let s = Circle::new().set_width(w);
        prop_assert!((s.get_width() - w).abs() < 1e-9);
    }

    #[test]
    fn insert_n_curves_preserves_shape(n in 0usize..6) {
        let mut c = Circle::new();
        let before = c.points().to_vec();
        c.tree.insert_n_curves(c.root, n);
        prop_assert_eq!(c.points().len(), 32 + 4 * n);
        prop_assert!((c.points()[0] - before[0]).length() < 1e-9);
        prop_assert!((c.points()[c.points().len() - 1] - before[31]).length() < 1e-9);
    }
}
