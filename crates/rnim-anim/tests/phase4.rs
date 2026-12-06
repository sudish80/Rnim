//! Scene-level behavior of the Phase 4 animations. Expected values (run times, what the scene
//! contains afterwards) were taken from a real Manim CE 0.19.1 run.

use rnim_anim::rate_functions::{self, RateFunc};
use rnim_anim::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_mobject::prelude::*;
use rnim_scene::Scene;

fn scene() -> Scene {
    Scene::new(RenderConfig::from_quality(Quality::Low))
}

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-9
}

fn rt(a: &dyn Animation) -> f64 {
    a.run_time()
}

#[test]
fn run_times_match_manim() {
    let mut s = scene();
    let m = s.insert(Square::new());
    let c = s.insert(Circle::new());
    assert!((rt(&Flash::new(&mut s, ORIGIN)) - 1.0).abs() < 1e-12);
    assert!((rt(&Broadcast::new(&mut s, c)) - 3.0).abs() < 1e-12);
    assert!((rt(&Circumscribe::new(&mut s, m)) - 1.0).abs() < 1e-12);
    assert!((rt(&Blink::new(m)) - 1.5).abs() < 1e-12);
    assert!((rt(&Wiggle::new(m)) - 2.0).abs() < 1e-12);
    assert!((rt(&FocusOn::new(&mut s, ORIGIN)) - 2.0).abs() < 1e-12);
    assert!((rt(&ApplyWave::new(&s, m)) - 2.0).abs() < 1e-12);
    assert!((rt(&Indicate::new(m)) - 1.0).abs() < 1e-12);
    assert!((rt(&ApplyPointwiseFunction::new(m, |p| p)) - 3.0).abs() < 1e-12);
    assert!((rt(&ApplyMatrix::new2(m, [[1.0, 0.0], [0.0, 1.0]], ORIGIN)) - 3.0).abs() < 1e-12);
    assert!((rt(&CyclicReplace::new(&mut s, &[m, c])) - 1.0).abs() < 1e-12);
    let cs = ChangeSpeed::new(
        Create::new(c),
        &[(0.3, 1.0), (0.4, 0.1), (0.6, 0.1), (1.0, 1.0)],
        Some(RateFunc::new(rate_functions::linear)),
    )
    .unwrap();
    assert!((rt(&cs) - 3.209090909090909).abs() < 1e-9, "{}", rt(&cs));
    let cs2 = ChangeSpeed::new(Create::new(c), &[(0.5, 2.0)], None).unwrap();
    assert!((rt(&cs2) - 0.5833333333333333).abs() < 1e-9);
}

#[test]
fn animating_a_mobject_outside_the_scene_adds_it() {
    // Manim: `Scene.add_mobjects_from_animations` shows every non-introducer's mobject.
    let mut s = scene();
    let a = s.insert(Square::new());
    assert!(!s.mobjects.contains(&a));
    s.play(a.animate().shift(UP).run_time(0.2).build()).unwrap();
    assert_eq!(s.mobjects, vec![a]);
    let b = s.insert(Circle::new());
    s.play(Transform::new(a, b).run_time(0.2)).unwrap();
    assert_eq!(s.mobjects, vec![a], "the target is not added");
}

#[test]
fn fade_transform_leaves_only_the_target() {
    let mut s = scene();
    let a = s.add(Square::new());
    let b = s.insert(Circle::new().shift(RIGHT * 3.0));
    let anim = FadeTransform::new(&mut s, a, b);
    s.play(anim.run_time(0.2)).unwrap();
    assert_eq!(s.mobjects, vec![b]);
    // the source is restored (not left ghosted), the target untouched
    assert!((s.tree.get_stroke_opacity(a) - 1.0).abs() < 1e-12);
    assert!(close(s.tree.get_center(b), RIGHT * 3.0));
}

#[test]
fn transform_matching_shapes_swaps_in_the_target() {
    let mut s = scene();
    let a = s.add(Mobject::vgroup(vec![
        Square::new(),
        Circle::new().shift(RIGHT * 2.0),
    ]));
    let b = s.insert(Mobject::vgroup(vec![
        Circle::new().shift(LEFT * 2.0),
        Star::new(5).unwrap().shift(RIGHT),
    ]));
    let anim = TransformMatchingShapes::new(&mut s, a, b).unwrap();
    assert!((rt(&anim) - 1.0).abs() < 1e-12);
    s.play(anim).unwrap();
    assert_eq!(s.mobjects, vec![b]);
}

#[test]
fn matching_pairs_equal_shapes_regardless_of_position_and_scale() {
    // circle (scaled, moved) matches circle; the square and the star are mismatches
    let mut s = scene();
    let a = s.insert(Mobject::vgroup(vec![Square::new(), Circle::new()]));
    let b = s.insert(Mobject::vgroup(vec![
        Circle::with_radius(0.3).shift(UP * 2.0),
        Star::new(5).unwrap(),
    ]));
    let anim = TransformMatchingShapes::with(
        &mut s,
        a,
        b,
        &MatchingOptions {
            transform_mismatches: true,
            ..Default::default()
        },
    )
    .unwrap();
    s.play(anim).unwrap();
    assert_eq!(s.mobjects, vec![b]);
}

#[test]
fn indication_animations_clean_up_after_themselves() {
    let mut s = scene();
    let m = s.add(Square::new());
    s.play(Indicate::new(m).run_time(0.2)).unwrap();
    assert!(close(s.tree.get_center(m), ORIGIN));
    assert!(
        (s.tree.get_width(m) - 2.0).abs() < 1e-9,
        "there_and_back returns to the original size"
    );
    assert_eq!(s.tree.get_color(m).to_hex(), WHITE.to_hex());

    let f = Flash::new(&mut s, ORIGIN);
    s.play(f.run_time(0.2)).unwrap();
    assert_eq!(s.mobjects, vec![m], "flash lines are removed");

    let focus = FocusOn::new(&mut s, RIGHT);
    s.play(focus.run_time(0.2)).unwrap();
    assert_eq!(s.mobjects, vec![m], "the spotlight is removed");

    let c = Circumscribe::new(&mut s, m);
    s.play(c.run_time(0.2)).unwrap();
    assert!(s.mobjects.contains(&m));

    let br = Broadcast::new(&mut s, m);
    s.play(br.run_time(0.4)).unwrap();
    assert!(s.mobjects.contains(&m));
    assert_eq!(s.mobjects.len(), 1, "broadcast copies are removed");
}

#[test]
fn blink_ends_visible_unless_hidden() {
    let mut s = scene();
    let m = s.add(Square::new().set_fill(BLUE, 0.5));
    s.play(Blink::with(m, 0.2, 0.2, 1, false)).unwrap();
    assert_eq!(s.tree.get_stroke_opacity(m), 1.0);
    s.play(Blink::with(m, 0.2, 0.2, 2, true)).unwrap();
    assert_eq!(s.tree.get_stroke_opacity(m), 0.0);
    assert_eq!(s.tree.get_fill_opacity(m), 0.0);
}

#[test]
fn cyclic_replace_and_swap_exchange_positions() {
    let mut s = scene();
    let a = s.add(Square::new().shift(LEFT * 3.0));
    let b = s.add(Circle::new());
    let c = s.add(Triangle::new().shift(RIGHT * 3.0));
    let anim = CyclicReplace::new(&mut s, &[a, b, c]);
    s.play(anim.run_time(0.2)).unwrap();
    // each mobject moves to the position of the next one, the last wraps to the first
    assert!(
        close(s.tree.get_center(c), LEFT * 3.0)
            || (s.tree.get_center(c) - LEFT * 3.0).length() < 1e-6
    );
    let mut s = scene();
    let a = s.add(Square::new().shift(LEFT * 2.0));
    let b = s.add(Circle::new().shift(RIGHT * 2.0));
    let swap = Swap::new(&mut s, a, b);
    s.play(swap.run_time(0.2)).unwrap();
    assert!(
        (s.tree.get_center(a).x - 2.0).abs() < 1e-6 && (s.tree.get_center(b).x + 2.0).abs() < 1e-6
    );
}

#[test]
fn increasing_subsets_end_fully_visible() {
    let mut s = scene();
    let ds: Vec<MobjectId> = (0..4)
        .map(|i| s.insert(Dot::at(RIGHT * i as f64)))
        .collect();
    let g = s.add(Mobject::vgroup(vec![]));
    for d in &ds {
        let _ = s.tree.add(g, *d);
    }
    s.play(ShowIncreasingSubsets::new(g).run_time(0.4)).unwrap();
    assert!(ds.iter().all(|d| s.tree.get_fill_opacity(*d) == 1.0));
    let a = ShowSubmobjectsOneByOne::new(&mut s, &ds);
    s.play(a.run_time(0.4)).unwrap();
    // one-by-one ends with only the last submobject visible
    let vis: Vec<bool> = ds
        .iter()
        .map(|d| s.tree.get_fill_opacity(*d) == 1.0)
        .collect();
    assert_eq!(vis, vec![false, false, false, true]);
}

#[test]
fn spiral_in_and_wiggle_end_in_place() {
    let mut s = scene();
    let g = s.insert(Mobject::vgroup(vec![
        Square::new(),
        Circle::new().shift(RIGHT * 3.0),
    ]));
    s.play(SpiralIn::new(g).run_time(0.4)).unwrap();
    assert!(s.mobjects.contains(&g));
    let kids = s.tree.children(g).to_vec();
    assert!(
        close(s.tree.get_center(kids[1]), RIGHT * 3.0)
            || (s.tree.get_center(kids[1]) - RIGHT * 3.0).length() < 1e-6
    );
    let m = s.add(Square::new());
    s.play(Wiggle::new(m).run_time(0.4)).unwrap();
    assert!((s.tree.get_width(m) - 2.0).abs() < 1e-6);
}

#[test]
fn passing_flash_removes_and_restores_geometry() {
    let mut s = scene();
    let c = s.insert(Circle::new());
    let before = s.tree.points_vec(c);
    s.play(ShowPassingFlash::new(c).run_time(0.4)).unwrap();
    assert!(!s.mobjects.contains(&c));
    assert_eq!(
        s.tree.points_vec(c),
        before,
        "clean_up restores the full path"
    );
    let g = s.insert(Mobject::group(vec![]));
    assert!(s.play(ShowPassingFlash::new(g)).is_err());
}

#[test]
fn apply_animations_reach_their_targets() {
    let mut s = scene();
    let m = s.add(Square::new());
    s.play(ScaleInPlace::new(m, 2.0).run_time(0.2)).unwrap();
    assert!((s.tree.get_width(m) - 4.0).abs() < 1e-9);
    s.play(ShrinkToCenter::new(m).run_time(0.2)).unwrap();
    assert!(s.tree.get_width(m) < 1e-9);
    let n = s.add(Circle::new());
    s.play(FadeToColor::new(n, GREEN).run_time(0.2)).unwrap();
    assert_eq!(s.tree.get_color(n).to_hex(), GREEN.to_hex());
    let p = s.add(Square::new());
    s.play(ApplyMatrix::new2(p, [[2.0, 0.0], [0.0, 1.0]], ORIGIN).run_time(0.2))
        .unwrap();
    assert!((s.tree.get_width(p) - 4.0).abs() < 1e-9 && (s.tree.get_height(p) - 2.0).abs() < 1e-9);
    let q = s.add(Square::new());
    s.play(ApplyPointwiseFunctionToCenter::new(q, |c| c + UP * 2.0).run_time(0.2))
        .unwrap();
    assert!(close(s.tree.get_center(q), UP * 2.0));
    let r = s.add(Square::new());
    s.play(ApplyMethod::new(r, |t, m| t.shift(m, RIGHT)).run_time(0.2))
        .unwrap();
    assert!(close(s.tree.get_center(r), RIGHT));
    let u = s.add(Square::new());
    s.play(UpdateFromFunc::new(u, |t, m| t.shift(m, UP * 0.01)).run_time(0.2))
        .unwrap();
    assert!(s.tree.get_center(u).y > 0.0);
}

#[test]
fn clockwise_and_counterclockwise_arcs_go_opposite_ways() {
    let mid = |cw: bool| {
        let mut s = scene();
        let a = s.insert(Dot::at(LEFT));
        let t = s.insert(Dot::at(RIGHT));
        let anim = if cw {
            ClockwiseTransform::new(a, t)
        } else {
            CounterclockwiseTransform::new(a, t)
        };
        let mut anim = anim.rate_func(rate_functions::linear);
        anim.setup_scene(&mut s);
        anim.begin(&mut s).unwrap();
        anim.interpolate(&mut s, 0.5).unwrap();
        s.tree.get_center(a)
    };
    assert!(
        (mid(true).y - 1.0).abs() < 1e-6,
        "clockwise from left to right passes over the top: {:?}",
        mid(true)
    );
    assert!((mid(false).y + 1.0).abs() < 1e-6);
}

#[test]
fn transform_animations_runs() {
    let mut s = scene();
    let a = s.add(Square::new());
    let b = s.insert(Circle::new().shift(RIGHT * 2.0));
    let anim = TransformAnimations::new(
        a.animate().shift(UP).run_time(0.2).build(),
        b.animate().shift(UP).run_time(0.4).build(),
    );
    s.play(anim).unwrap();
    assert!(
        s.tree.get_center(a).x > 1.0,
        "ends as the end animation's state"
    );
}

#[test]
fn change_speed_validates_input() {
    let mut s = scene();
    let c = s.insert(Circle::new());
    assert!(ChangeSpeed::new(Create::new(c), &[(0.5, 0.0)], None).is_err());
    assert!(ChangeSpeed::new(Create::new(c), &[(1.5, 1.0)], None).is_err());
}

#[test]
fn scene_remove_dissolves_groups_like_manim() {
    let mut s = scene();
    let a = s.insert(Square::new());
    let b = s.insert(Circle::new());
    let g = s.add(Mobject::group(vec![]));
    s.tree.add(g, a).unwrap();
    s.tree.add(g, b).unwrap();
    s.remove(a);
    assert_eq!(
        s.mobjects,
        vec![b],
        "removing a member dissolves its group into the others"
    );
    // add() extracts the member from the top level first
    let c = s.add(Dot::new());
    let grp = s.insert(Mobject::group(vec![]));
    s.tree.add(grp, c).unwrap();
    s.add_id(grp);
    assert_eq!(s.mobjects, vec![b, grp]);
}

#[test]
fn phase4_cache_descriptions() {
    let mut s = scene();
    let m = s.insert(Square::new());
    let c = s.insert(Circle::new());
    assert!(Indicate::new(m).cache_description().is_some());
    assert!(Transform::new(m, c).cache_description().is_some());
    assert!(ApplyMethod::new(m, |_, _| {}).cache_description().is_none());
    assert!(UpdateFromFunc::new(m, |_, _| {})
        .cache_description()
        .is_none());
    assert!(Wiggle::new(m).cache_description().is_some());
    assert_ne!(
        Indicate::new(m).cache_description(),
        Indicate::with(m, 1.5, RED).cache_description()
    );
}

/// Frame sink collecting frames in a shared vector.
struct Collect(std::rc::Rc<std::cell::RefCell<Vec<rnim_render::Frame>>>);

impl rnim_scene::FrameSink for Collect {
    fn write_frame(&mut self, f: &rnim_render::Frame) -> rnim_core::error::Result<()> {
        self.0.borrow_mut().push(f.clone());
        Ok(())
    }
}

fn frame_diff(a: &rnim_render::Frame, b: &rnim_render::Frame) -> f64 {
    a.mean_abs_diff(b).unwrap_or(f64::INFINITY)
}

#[test]
fn consecutive_transforms_do_not_pop() {
    // Acceptance for Phase 4: Circle -> Square -> Star -> Circle morphs are continuous at the
    // seams between animations.
    let frames = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut cfg = RenderConfig::from_quality(Quality::Low);
    cfg.pixel_width = 320;
    cfg.pixel_height = 180;
    let mut s = Scene::new(cfg);
    s.set_sink(Box::new(Collect(frames.clone())));
    let circle = s.add(Circle::new().set_color(BLUE).set_fill(BLUE, 0.4));
    let square = s.insert(Square::new().set_color(GREEN).set_fill(GREEN, 0.4));
    let star = s.insert(
        Star::new(5)
            .unwrap()
            .set_color(YELLOW)
            .set_fill(YELLOW, 0.4)
            .scale(1.4),
    );
    let back = s.insert(Circle::new().set_color(BLUE).set_fill(BLUE, 0.4));
    s.play(Transform::new(circle, square)).unwrap();
    s.play(Transform::new(circle, star)).unwrap();
    s.play(Indicate::new(circle)).unwrap();
    s.play(ClockwiseTransform::new(circle, back)).unwrap();
    let f = frames.borrow();
    assert_eq!(f.len(), 60);
    let diffs: Vec<f64> = f.windows(2).map(|w| frame_diff(&w[0], &w[1])).collect();
    let interior_max = diffs
        .iter()
        .enumerate()
        .filter(|(i, _)| (i + 1) % 15 != 0)
        .map(|(_, d)| *d)
        .fold(0.0, f64::max);
    for seam in [14, 29, 44] {
        assert!(
            diffs[seam] <= interior_max,
            "seam after frame {seam} pops: {} > {interior_max}",
            diffs[seam]
        );
    }
    // and smooth start/end: the first frame of each animation is (almost) the last of the previous
    assert!(
        diffs[14] < 0.5 && diffs[29] < 0.5 && diffs[44] < 0.5,
        "{diffs:?}"
    );
}
