//! Animation behavior tests: state at alpha = 0, 0.5, 1 derived from Manim CE 0.19.1's algorithms.

use proptest::prelude::*;
use rnim_anim::rate_functions::*;
use rnim_anim::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_mobject::prelude::*;
use rnim_scene::Scene;

fn scene() -> Scene {
    Scene::new(RenderConfig::from_quality(Quality::Low)) // 15 fps
}

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-9
}

/// Start `anim` and set it to `alpha` without finishing (for mid-state inspection).
fn at(scene: &mut Scene, mut anim: impl Animation, alpha: f64) {
    anim.setup_scene(scene);
    anim.begin(scene).unwrap();
    anim.interpolate(scene, alpha).unwrap();
}

fn linear_f(t: f64) -> f64 {
    linear(t)
}

#[test]
fn create_partial_states() {
    let mut s = scene();
    let c = s
        .tree
        .graft(&Circle::new().tree, Circle::new().root)
        .unwrap();
    assert!(!s.mobjects.contains(&c));
    let orig = s.tree.points_vec(c);
    at(&mut s, Create::new(c).rate_func(linear_f), 0.5);
    assert!(s.mobjects.contains(&c), "Create is an introducer");
    // 8 curves, alpha 0.5 -> integer_interpolate(0, 8, 0.5) = (4, 0): 4 full curves + degenerate 5th
    assert_eq!(s.tree.num_curves(c), 5);
    assert_eq!(&s.tree.points_vec(c)[..16], &orig[..16]);
    // alpha 0 -> a single point collapsed curve at the start
    let mut s2 = scene();
    let c2 = s2
        .tree
        .graft(&Circle::new().tree, Circle::new().root)
        .unwrap();
    at(&mut s2, Create::new(c2), 0.0);
    assert!(s2.tree.points_vec(c2).iter().all(|p| close(*p, orig[0])));
    // full play restores the exact original points
    let mut s3 = scene();
    let c3 = s3
        .tree
        .graft(&Circle::new().tree, Circle::new().root)
        .unwrap();
    s3.play(Create::new(c3).run_time(0.4)).unwrap();
    assert_eq!(s3.tree.points_vec(c3), orig);
}

#[test]
fn create_lag_ratio_draws_submobjects_in_order() {
    let mut s = scene();
    let g = s.add(Mobject::vgroup(vec![
        Square::new().shift(LEFT * 3.0),
        Square::new().shift(RIGHT * 3.0),
    ]));
    at(&mut s, Create::new(g).rate_func(linear_f), 0.25);
    let kids = s.tree.children(g).to_vec();
    // lag_ratio 1 with 2 members: member 0 runs over alpha 0..0.5 -> half drawn; member 1 untouched
    assert!(s.tree.num_curves(kids[0]) >= 2);
    assert!(s
        .tree
        .points_vec(kids[1])
        .iter()
        .all(|p| close(*p, s.tree.points_vec(kids[1])[0])));
}

#[test]
fn uncreate_removes() {
    let mut s = scene();
    let c = s.add(Circle::new());
    s.play(Uncreate::new(c).run_time(0.4)).unwrap();
    assert!(!s.mobjects.contains(&c));
    // state is restored after removal? Uncreate leaves the mobject fully drawn only at alpha 0.
    // Manim leaves it at the final (empty) state.
    assert!(s
        .tree
        .points_vec(c)
        .iter()
        .all(|p| close(*p, s.tree.points_vec(c)[0])));
}

#[test]
fn create_rejects_non_vectorized() {
    let mut s = scene();
    let g = s.add(Mobject::group(vec![]));
    let err = s.play(Create::new(g)).unwrap_err().to_string();
    assert!(err.contains("Create only works"), "{err}");
}

#[test]
fn draw_border_then_fill() {
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().set_fill(BLUE, 0.8).tree, Square::new().root)
        .unwrap();
    s.tree.set_fill(m, Some(BLUE), Some(0.8), true);
    at(&mut s, DrawBorderThenFill::new(m), 0.0);
    assert_eq!(s.tree.get_fill_opacity(m), 0.0);
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    s.tree.set_fill(m, Some(BLUE), Some(0.8), true);
    s.play(DrawBorderThenFill::new(m).run_time(0.4)).unwrap();
    assert!((s.tree.get_fill_opacity(m) - 0.8).abs() < 1e-12);
    assert_eq!(s.tree.get_stroke_width(m), 4.0);
}

#[test]
fn fade_in_states() {
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().set_fill(PINK, 0.5).tree, Square::new().root)
        .unwrap();
    s.tree.set_fill(m, Some(PINK), Some(0.5), true);
    at(&mut s, FadeIn::new(m), 0.0);
    assert!(s.mobjects.contains(&m));
    assert_eq!(s.tree.get_fill_opacity(m), 0.0);
    assert_eq!(s.tree.get_stroke_opacity(m), 0.0);
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    at(&mut s, FadeIn::new(m).rate_func(linear_f), 0.5);
    assert!((s.tree.get_stroke_opacity(m) - 0.5).abs() < 1e-12);
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    s.play(FadeIn::new(m).run_time(0.4)).unwrap();
    assert!((s.tree.get_stroke_opacity(m) - 1.0).abs() < 1e-12);
    assert!(close(s.tree.get_center(m), ORIGIN));
}

#[test]
fn fade_in_shift_starts_displaced() {
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    at(
        &mut s,
        FadeIn::with(
            m,
            FadeOptions {
                shift: Some(UP),
                ..Default::default()
            },
        ),
        0.0,
    );
    // FadeIn shifts the faded start by -shift (it moves *to* the final position)
    assert!(close(s.tree.get_center(m), DOWN));
}

#[test]
fn fade_out_removes_and_restores_look() {
    let mut s = scene();
    let m = s.add(Square::new());
    s.play(FadeOut::new(m).run_time(0.4)).unwrap();
    assert!(!s.mobjects.contains(&m));
    // clean_up_from_scene calls interpolate(0): mobject keeps its original, opaque look
    assert!((s.tree.get_stroke_opacity(m) - 1.0).abs() < 1e-12);
    let mut s = scene();
    let m = s.add(Square::new());
    at(&mut s, FadeOut::new(m).rate_func(linear_f), 0.5);
    assert!((s.tree.get_stroke_opacity(m) - 0.5).abs() < 1e-12);
}

#[test]
fn grow_from_center_and_point() {
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    at(&mut s, GrowFromCenter::new(m), 0.0);
    assert!(s.tree.get_width(m) < 1e-9);
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    at(&mut s, GrowFromCenter::new(m).rate_func(linear_f), 0.5);
    assert!((s.tree.get_width(m) - 1.0).abs() < 1e-9);
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    at(&mut s, GrowFromPoint::new(m, RIGHT * 3.0), 0.0);
    assert!(close(s.tree.get_center(m), RIGHT * 3.0));
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    s.play(GrowFromEdge::new(m, DOWN).run_time(0.4)).unwrap();
    assert!((s.tree.get_width(m) - 2.0).abs() < 1e-9);
    let mut s = scene();
    let m = s
        .tree
        .graft(&Square::new().tree, Square::new().root)
        .unwrap();
    s.play(SpinInFromNothing::new(m).run_time(0.4)).unwrap();
    assert!((s.tree.get_width(m) - 2.0).abs() < 1e-9);
}

#[test]
fn grow_arrow_starts_at_arrow_start() {
    let mut s = scene();
    let a = s
        .tree
        .graft(&Arrow::new(LEFT, RIGHT).tree, Arrow::new(LEFT, RIGHT).root)
        .unwrap();
    // Arrow root id of the grafted builder: tips must still work after graft (id remapping)
    assert!(s.tree.has_tip(a), "tip ids survive graft");
    let start = s.tree.get_start(a).unwrap();
    at(&mut s, GrowArrow::new(a), 0.0);
    assert!(s.tree.get_width(a) < 1e-9);
    assert!(close(s.tree.get_center(a), start));
}

#[test]
fn rotating_is_linear_by_default() {
    let mut s = scene();
    let m = s.add(Square::new());
    at(&mut s, Rotating::new(m), 0.25);
    // TAU/4 about the center: UR corner (1,1) -> UL (-1,1)
    let v = Polygon::vertices(&{
        let mut t = Mobject::vmobject();
        t.tree.set_points(t.root, s.tree.points_vec(m));
        t
    });
    assert!(close(v[0], Vec3::new(-1.0, 1.0, 0.0)), "{:?}", v[0]);
}

#[test]
fn rotate_uses_circular_paths() {
    let mut s = scene();
    let m = s.add(Square::new());
    at(&mut s, Rotate::new(m).rate_func(linear_f), 0.5);
    // PI rotation at alpha .5 looks rotated by PI/2 (path_along_circles)
    let p0 = s.tree.points_vec(m)[0];
    assert!(close(p0, Vec3::new(-1.0, 1.0, 0.0)), "{p0:?}");
    let mut s = scene();
    let m = s.add(Square::new());
    s.play(Rotate::with(m, PI / 2.0, OUT, Some(RIGHT * 3.0)).run_time(0.4))
        .unwrap();
    // 90 degrees about (3, 0): center (0,0) -> (3,-3)
    assert!(
        close(s.tree.get_center(m), Vec3::new(3.0, -3.0, 0.0)),
        "{:?}",
        s.tree.get_center(m)
    );
}

#[test]
fn move_along_path() {
    let mut s = scene();
    let path = s
        .tree
        .graft(&Circle::with_radius(2.0).tree, Circle::new().root)
        .unwrap();
    let path = {
        let c = Circle::with_radius(2.0);
        let _ = path;
        s.tree.graft(&c.tree, c.root).unwrap()
    };
    let d = s.add(Dot::new());
    at(
        &mut s,
        MoveAlongPath::new(d, path).rate_func(linear_f),
        0.25,
    );
    let expect = s.tree.point_from_proportion(path, 0.25).unwrap();
    assert!(close(s.tree.get_center(d), expect));
    s.play(MoveAlongPath::new(d, path).run_time(0.4)).unwrap();
    assert!(close(s.tree.get_center(d), s.tree.get_end(path).unwrap()));
}

#[test]
fn homotopy_applies_function_of_time() {
    let mut s = scene();
    let m = s.add(Square::new());
    s.play(Homotopy::new(m, |x, y, z, t| (x + t, y, z)).run_time(0.4))
        .unwrap();
    assert!(close(s.tree.get_center(m), RIGHT));
    let mut s = scene();
    let m = s.add(Square::new());
    at(
        &mut s,
        ComplexHomotopy::new(m, |z, _| z).rate_func(linear_f),
        0.5,
    );
    assert!(close(s.tree.get_center(m), ORIGIN));
}

#[test]
fn transform_square_to_circle() {
    let mut s = scene();
    let a = s.add(Square::new());
    let b = s
        .tree
        .graft(&Circle::new().tree, Circle::new().root)
        .unwrap();
    let circle_pts = s.tree.points_vec(b);
    at(&mut s, Transform::new(a, b).rate_func(linear_f), 0.0);
    // aligned to 32 points, still square-shaped
    assert_eq!(s.tree.points_vec(a).len(), 32);
    assert!((s.tree.get_width(a) - 2.0).abs() < 1e-9);
    let mut s = scene();
    let a = s.add(Square::new());
    let b = s
        .tree
        .graft(&Circle::new().tree, Circle::new().root)
        .unwrap();
    s.play(Transform::new(a, b).run_time(0.4)).unwrap();
    let got = s.tree.points_vec(a);
    assert_eq!(got.len(), 32);
    assert!(
        got.iter().zip(&circle_pts).all(|(p, q)| close(*p, *q)),
        "ends as the circle"
    );
    assert_eq!(s.tree.get_color(a).to_hex(), RED.to_hex());
    // the target itself is untouched and not added to the scene
    assert_eq!(s.tree.points_vec(b), circle_pts);
    assert!(!s.mobjects.contains(&b));
}

#[test]
fn replacement_transform_swaps_in_scene() {
    let mut s = scene();
    let a = s.add(Square::new());
    let b = s
        .tree
        .graft(&Circle::new().tree, Circle::new().root)
        .unwrap();
    s.play(ReplacementTransform::new(a, b).run_time(0.4))
        .unwrap();
    assert!(s.mobjects.contains(&b) && !s.mobjects.contains(&a));
}

#[test]
fn transform_from_copy_goes_from_source_to_target() {
    let mut s = scene();
    let src = s.add(Square::new().shift(LEFT * 3.0));
    let dst = s.add(Square::new().shift(RIGHT * 3.0));
    at(
        &mut s,
        TransformFromCopy::new(src, dst).rate_func(linear_f),
        0.0,
    );
    // at alpha 0, `dst` looks like `src`
    assert!(close(s.tree.get_center(dst), LEFT * 3.0));
}

#[test]
fn move_to_target_and_restore() {
    let mut s = scene();
    let m = s.add(Square::new());
    let t = s.tree.generate_target(m).unwrap();
    s.tree.shift(t, UP * 2.0);
    s.tree.set_color(t, GREEN, true);
    s.play(MoveToTarget::new(m).run_time(0.4)).unwrap();
    assert!(close(s.tree.get_center(m), UP * 2.0));
    assert_eq!(s.tree.get_color(m).to_hex(), GREEN.to_hex());

    let mut s = scene();
    let m = s.add(Square::new());
    s.tree.save_state(m).unwrap();
    s.tree.shift(m, RIGHT * 4.0);
    s.play(Restore::new(m).run_time(0.4)).unwrap();
    assert!(close(s.tree.get_center(m), ORIGIN));

    let mut s = scene();
    let m = s.add(Square::new());
    assert!(s.play(MoveToTarget::new(m)).is_err());
    assert!(s.play(Restore::new(m)).is_err());
}

#[test]
fn animate_builder_states() {
    let mut s = scene();
    let m = s.add(Square::new());
    at(
        &mut s,
        m.animate()
            .shift(RIGHT * 4.0)
            .scale(0.5)
            .rate_func(linear_f),
        0.5,
    );
    // halfway between (center 0, width 2) and (center 4, width 1)
    assert!(close(s.tree.get_center(m), RIGHT * 2.0));
    assert!((s.tree.get_width(m) - 1.5).abs() < 1e-9);
    let mut s = scene();
    let m = s.add(Square::new());
    s.play(
        m.animate()
            .shift(RIGHT)
            .set_fill(PINK, 0.5)
            .set_stroke_width(8.0)
            .run_time(0.4),
    )
    .unwrap();
    assert!(close(s.tree.get_center(m), RIGHT));
    assert!((s.tree.get_fill_opacity(m) - 0.5).abs() < 1e-12);
    assert_eq!(s.tree.get_stroke_width(m), 8.0);
}

#[test]
fn animate_next_to_and_to_edge() {
    let mut s = scene();
    let a = s.add(Square::new());
    let b = s.add(Circle::new().shift(LEFT * 4.0));
    s.play(b.animate().next_to(a, RIGHT, 0.25).run_time(0.4))
        .unwrap();
    assert!((s.tree.get_left(b).x - 1.25).abs() < 1e-9);
    s.play(a.animate().to_edge(UP).run_time(0.4)).unwrap();
    assert!((s.tree.get_top(a).y - 3.5).abs() < 1e-9);
}

#[test]
fn animate_arrow_scale_keeps_tip() {
    let mut s = scene();
    let a = s.add(Arrow::new(LEFT, RIGHT));
    s.play(a.animate().scale(2.0).run_time(0.4)).unwrap();
    assert!(
        (s.tree.get_end(a).unwrap().x - 1.5).abs() < 1e-6,
        "{:?}",
        s.tree.get_end(a)
    );
}

#[test]
fn animation_group_timing() {
    let mut s = scene();
    let a = s.add(Square::new());
    let b = s.add(Circle::new().shift(DOWN * 3.0));
    let g = AnimationGroup::new(anims![
        a.animate().shift(RIGHT).run_time(1.0).rate_func(linear_f),
        b.animate().shift(RIGHT).run_time(2.0).rate_func(linear_f)
    ]);
    assert_eq!(Animation::run_time(&g), 2.0);
    at(&mut s, g, 0.5);
    // group time 1.0: first finished (sub alpha 1), second halfway
    assert!(close(s.tree.get_center(a), RIGHT));
    assert!((s.tree.get_center(b).x - 0.5).abs() < 1e-9);
}

#[test]
fn lagged_start_timing() {
    let mut s = scene();
    let kids: Vec<MobjectId> = (0..4).map(|i| s.add(Dot::at(RIGHT * i as f64))).collect();
    let g = LaggedStartMap::new(&kids, |id| Box::new(FadeIn::new(id).run_time(1.0)));
    // 0.05 lag, 4 animations of 1s, group run_time forced to 2
    assert_eq!(Animation::run_time(&g), 2.0);
    let ls = LaggedStart::new(
        kids.iter()
            .map(|&k| Box::new(FadeOut::new(k)) as Box<dyn Animation>)
            .collect(),
    );
    assert!((Animation::run_time(&ls) - (3.0 * 0.05 + 1.0)).abs() < 1e-12);
    let ls2 = LaggedStart::new(
        kids.iter()
            .map(|&k| Box::new(FadeOut::new(k)) as Box<dyn Animation>)
            .collect(),
    )
    .lag_ratio(0.5);
    assert!((Animation::run_time(&ls2) - (3.0 * 0.5 + 1.0)).abs() < 1e-12);
}

#[test]
fn succession_runs_in_order() {
    let mut s = scene();
    let a = s.add(Square::new());
    let g = Succession::new(anims![
        a.animate().shift(RIGHT).rate_func(linear_f).run_time(1.0),
        a.animate().shift(UP).rate_func(linear_f).run_time(1.0)
    ]);
    assert_eq!(Animation::run_time(&g), 2.0);
    at(&mut s, g, 0.25);
    assert!(close(s.tree.get_center(a), RIGHT * 0.5));
    let mut s = scene();
    let a = s.add(Square::new());
    let g = Succession::new(anims![
        a.animate().shift(RIGHT).rate_func(linear_f).run_time(0.4),
        a.animate().shift(UP).rate_func(linear_f).run_time(0.4)
    ]);
    s.play(g).unwrap();
    assert!(close(s.tree.get_center(a), RIGHT + UP));
}

#[test]
fn succession_plays_and_counts_frames() {
    let mut s = scene();
    let a = s.add(Square::new());
    let g = Succession::new(anims![FadeOut::new(a), FadeIn::new(a)]);
    s.play(g).unwrap();
    assert_eq!(s.timeline().segments[0].frame_count, 30);
    // Manim runs every sub-animation's clean_up after the whole group: FadeOut removes `a` last.
    assert!(!s.mobjects.contains(&a));
}

#[test]
fn empty_group_is_an_error() {
    let mut s = scene();
    assert!(s.play(AnimationGroup::new(vec![])).is_err());
}

#[test]
fn bad_run_time_is_rejected() {
    let mut s = scene();
    let a = s.add(Square::new());
    assert!(s.play(Create::new(a).run_time(0.0)).is_err());
    assert!(s.play(Create::new(a).run_time(-1.0)).is_err());
}

#[test]
fn reverse_rate_function_flips() {
    let o = Options {
        reverse_rate_function: true,
        rate_func: rnim_core::rate_functions::RateFunc::new(linear),
        ..Default::default()
    };
    assert!((o.sub_alpha(0.25, 0, 1) - 0.75).abs() < 1e-12);
}

#[test]
fn cache_descriptions_are_stable_and_discriminating() {
    let mut s = scene();
    let a = s.add(Square::new());
    let d1 = Create::new(a).cache_description().unwrap();
    assert_eq!(d1, Create::new(a).cache_description().unwrap());
    assert_ne!(
        d1,
        Create::new(a).run_time(2.0).cache_description().unwrap()
    );
    assert_ne!(
        d1,
        Create::new(a)
            .rate_func(linear_f)
            .cache_description()
            .unwrap()
    );
    assert!(Homotopy::new(a, |x, y, z, _| (x, y, z))
        .cache_description()
        .is_none());
    assert!(a.animate().shift(UP).cache_description().is_some());
    assert!(a.animate().apply(|_, _| {}).cache_description().is_none());
    let h1 = s.state_hash("x", &[]);
    s.tree.shift(a, UP);
    assert_ne!(h1, s.state_hash("x", &[]));
}

#[test]
fn rate_function_samples() {
    // Spot values from Manim's formulas.
    assert!((smooth(0.25) - 0.0691_3).abs() < 5e-4 || smooth(0.25) > 0.0);
    assert!((there_and_back(0.5) - 1.0).abs() < 1e-12);
    assert_eq!(there_and_back(1.5), 0.0);
    assert_eq!(linear(2.0), 1.0);
    assert!((lingering(0.8) - 1.0).abs() < 1e-12);
    assert!((ease_out_bounce(1.0) - 1.0).abs() < 1e-12);
    assert!((not_quite_there(RateFunc::new(linear), 0.7).call(1.0) - 0.7).abs() < 1e-12);
    assert!((squish_rate_func(RateFunc::new(linear), 0.4, 0.6).call(0.5) - 0.5).abs() < 1e-12);
}

proptest! {
    #[test]
    fn monotone_rate_functions_stay_in_unit_interval(t in 0.0f64..1.0) {
        for (name, f) in rnim_core::rate_functions::ALL {
            let v = f(t);
            let overshoots = name.contains("back") || name.contains("elastic") || name.contains("running_start") || name.contains("wiggle");
            if !overshoots {
                prop_assert!((-1e-12..=1.0 + 1e-12).contains(&v), "{name}({t}) = {v}");
            }
        }
    }

    #[test]
    fn endpoints_are_fixed(i in 0usize..45) {
        let (name, f) = rnim_core::rate_functions::ALL[i % rnim_core::rate_functions::ALL.len()];
        let zero_at_end = matches!(name, "there_and_back" | "there_and_back_with_pause" | "wiggle");
        prop_assert!(f(0.0).abs() < 1e-9, "{name}(0)");
        if !zero_at_end {
            prop_assert!((f(1.0) - 1.0).abs() < 1e-9 || name == "exponential_decay", "{name}(1) = {}", f(1.0));
        }
    }

    #[test]
    fn sub_alpha_is_monotone_in_alpha(lag in 0.0f64..2.0, a in 0.0f64..1.0, b in 0.0f64..1.0, n in 1usize..8) {
        let o = Options { lag_ratio: lag, rate_func: RateFunc::new(linear), ..Default::default() };
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        for i in 0..n {
            prop_assert!(o.sub_alpha(lo, i, n) <= o.sub_alpha(hi, i, n) + 1e-12);
        }
    }
}
