//! Animation states at alpha = 0, 0.1, 0.5, 0.9, 1 against Manim CE 0.19.1
//! (`tools/gen_parity_fixtures.py` -> `tests/parity/fixtures/animations.json`).

use rnim_anim::rate_functions::{self, RateFunc};
use rnim_anim::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_mobject::prelude::*;
use rnim_scene::Scene;
use serde_json::Value;

type Built = (Box<dyn Animation>, Vec<MobjectId>);

fn b(a: impl Animation + 'static, m: Vec<MobjectId>) -> Built {
    (Box::new(a), m)
}

fn build(case: &str, s: &mut Scene) -> Built {
    match case {
        "create_circle" => {
            let m = s.insert(Circle::new());
            b(Create::new(m), vec![m])
        }
        "create_vgroup" => {
            let g = s.insert(Mobject::vgroup(vec![
                Square::new().shift(LEFT * 2.0),
                Circle::new().shift(RIGHT * 2.0),
            ]));
            b(Create::new(g), vec![g])
        }
        "uncreate_square" => {
            let m = s.insert(Square::new());
            b(Uncreate::new(m), vec![m])
        }
        "draw_border_square" => {
            let m = s.insert(Square::new().set_fill(BLUE, 0.8));
            b(DrawBorderThenFill::new(m), vec![m])
        }
        "fadein_square" => {
            let m = s.insert(Square::new().set_fill(PINK, 0.5));
            b(FadeIn::new(m), vec![m])
        }
        "fadein_shift_scale" => {
            let m = s.insert(Circle::new());
            b(
                FadeIn::with(
                    m,
                    FadeOptions {
                        shift: Some(UP),
                        scale: 0.5,
                        ..Default::default()
                    },
                ),
                vec![m],
            )
        }
        "fadeout_star" => {
            let m = s.insert(Star::new(5).unwrap().set_fill(YELLOW, 1.0));
            b(FadeOut::new(m), vec![m])
        }
        "grow_center" => {
            let m = s.insert(Square::new());
            b(GrowFromCenter::new(m), vec![m])
        }
        "grow_point" => {
            let m = s.insert(Circle::new());
            b(GrowFromPoint::new(m, RIGHT * 2.0), vec![m])
        }
        "grow_edge" => {
            let m = s.insert(Square::new());
            b(GrowFromEdge::new(m, DOWN), vec![m])
        }
        "grow_arrow" => {
            let m = s.insert(Arrow::new(LEFT, RIGHT));
            b(GrowArrow::new(m), vec![m])
        }
        "spin_in" => {
            let m = s.insert(Square::new());
            b(SpinInFromNothing::new(m), vec![m])
        }
        "rotating_square" => {
            let m = s.insert(Square::new());
            b(Rotating::new(m), vec![m])
        }
        "rotate_triangle" => {
            let m = s.insert(Triangle::new());
            b(Rotate::with(m, PI / 2.0, OUT, None), vec![m])
        }
        "rotate_about" => {
            let m = s.insert(Square::new());
            b(Rotate::with(m, PI, OUT, Some(RIGHT * 2.0)), vec![m])
        }
        "transform_square_circle" => {
            let a = s.insert(Square::new());
            let t = s.insert(Circle::new());
            b(Transform::new(a, t), vec![a])
        }
        "transform_circle_star" => {
            let a = s.insert(Circle::new());
            let t = s.insert(Star::new(5).unwrap());
            b(Transform::new(a, t), vec![a])
        }
        "transform_line_square" => {
            let a = s.insert(Line::default_line());
            let t = s.insert(Square::new());
            b(Transform::new(a, t), vec![a])
        }
        "animate_shift_scale" => {
            let m = s.insert(Square::new());
            b(m.animate().shift(RIGHT * 2.0).scale(0.5), vec![m])
        }
        "animate_style" => {
            let m = s.insert(Square::new());
            b(
                m.animate().set_fill(PINK, 0.5).set_stroke(BLUE, 8.0),
                vec![m],
            )
        }
        "animate_arrow_scale" => {
            let m = s.insert(Arrow::new(LEFT, RIGHT));
            b(m.animate().scale(2.0), vec![m])
        }
        "move_along_path" => {
            let d = s.insert(Dot::new());
            let p = s.insert(Circle::with_radius(2.0));
            b(MoveAlongPath::new(d, p), vec![d])
        }
        "homotopy" => {
            let m = s.insert(Square::new());
            b(
                Homotopy::new(m, |x, y, z, t| (x + t, y + 0.5 * t * x, z)),
                vec![m],
            )
        }
        "move_to_target" => {
            let m = s.insert(Square::new());
            let t = s.tree.generate_target(m).unwrap();
            s.tree.shift(t, UP * 2.0);
            s.tree.set_color(t, GREEN, true);
            b(MoveToTarget::new(m), vec![m])
        }
        "restore" => {
            let m = s.insert(Square::new());
            s.tree.save_state(m).unwrap();
            s.tree.shift(m, RIGHT * 3.0);
            s.tree.set_color(m, RED, true);
            b(Restore::new(m), vec![m])
        }
        "group_parallel" => {
            let a = s.insert(Square::new());
            let c = s.insert(Circle::new().shift(DOWN * 3.0));
            b(
                AnimationGroup::new(anims![
                    a.animate().shift(RIGHT),
                    c.animate().run_time(2.0).shift(RIGHT)
                ]),
                vec![a, c],
            )
        }
        "succession" => {
            let a = s.insert(Square::new());
            let c = s.insert(Circle::new().shift(DOWN * 3.0));
            b(
                Succession::new(anims![a.animate().shift(RIGHT), c.animate().shift(UP)]),
                vec![a, c],
            )
        }
        "lagged_start" => {
            let ds: Vec<MobjectId> = (0..3)
                .map(|i| s.insert(Dot::at(RIGHT * i as f64)))
                .collect();
            b(
                LaggedStart::new(
                    ds.iter()
                        .map(|&d| Box::new(FadeIn::new(d)) as Box<dyn Animation>)
                        .collect(),
                ),
                ds,
            )
        }
        "clockwise_transform" => {
            let a = s.insert(Square::new());
            let t = s.insert(Circle::new().shift(RIGHT * 2.0));
            b(ClockwiseTransform::new(a, t), vec![a])
        }
        "counterclockwise_transform" => {
            let a = s.insert(Square::new());
            let t = s.insert(Triangle::new().shift(RIGHT * 2.0));
            b(CounterclockwiseTransform::new(a, t), vec![a])
        }
        "apply_pointwise_function" => {
            let m = s.insert(Square::new());
            b(
                ApplyPointwiseFunction::new(m, |p| {
                    Vec3::new(p.x + 0.3 * p.y * p.y, p.y.sin(), p.z)
                }),
                vec![m],
            )
        }
        "apply_matrix" => {
            let m = s.insert(Square::new());
            b(
                ApplyMatrix::new2(m, [[1.0, 0.5], [0.0, 1.0]], ORIGIN),
                vec![m],
            )
        }
        "apply_complex_function" => {
            let m = s.insert(Square::new().scale(0.5));
            b(
                ApplyComplexFunction::new(m, |(x, y)| (x * x - y * y, 2.0 * x * y)),
                vec![m],
            )
        }
        "apply_function" => {
            let m = s.insert(Square::new());
            b(
                ApplyFunction::new(m, |t, c| {
                    t.shift(c, UP);
                    t.scale(c, 0.5, About::default());
                    c
                }),
                vec![m],
            )
        }
        "fade_to_color" => {
            let m = s.insert(Square::new());
            b(FadeToColor::new(m, GREEN), vec![m])
        }
        "scale_in_place" => {
            let m = s.insert(Square::new());
            b(ScaleInPlace::new(m, 2.0), vec![m])
        }
        "shrink_to_center" => {
            let m = s.insert(Triangle::new());
            b(ShrinkToCenter::new(m), vec![m])
        }
        "cyclic_replace" => {
            let a = s.insert(Square::new().shift(LEFT * 3.0));
            let c = s.insert(Circle::new());
            let t = s.insert(Triangle::new().shift(RIGHT * 3.0));
            b(CyclicReplace::new(s, &[a, c, t]), vec![a, c, t])
        }
        "swap" => {
            let a = s.insert(Square::new().shift(LEFT * 2.0));
            let c = s.insert(Circle::new().shift(RIGHT * 2.0));
            b(Swap::new(s, a, c), vec![a, c])
        }
        "fade_transform" => {
            let a = s.insert(Square::new());
            let t = s.insert(Circle::new().shift(RIGHT * 3.0).scale(0.5));
            let anim = FadeTransform::new(s, a, t);
            let g = anim.mobject();
            b(anim, vec![g])
        }
        "fade_transform_pieces" => {
            let a = s.insert(Mobject::vgroup(vec![
                Square::new(),
                Circle::new().shift(RIGHT * 2.0),
            ]));
            let t = s.insert(Mobject::vgroup(vec![
                Triangle::new().shift(UP * 2.0),
                Square::new().shift(DOWN * 2.0),
                Dot::new(),
            ]));
            let anim = FadeTransformPieces::new(s, a, t);
            let g = anim.mobject();
            b(anim, vec![g])
        }
        "indicate" => {
            let m = s.insert(Square::new());
            b(Indicate::new(m), vec![m])
        }
        "focus_on" => {
            let anim = FocusOn::new(s, RIGHT * 2.0 + UP);
            let m = anim.mobject();
            b(anim, vec![m])
        }
        "flash" => {
            let anim = Flash::new(s, ORIGIN);
            let lines = anim.owned_mobjects().to_vec();
            let g = group_of(s, &lines);
            b(anim, vec![g])
        }
        "show_passing_flash" => {
            let m = s.insert(Circle::new());
            b(ShowPassingFlash::new(m), vec![m])
        }
        "passing_flash_thinning" => {
            let m = s.insert(Circle::new());
            let anim = ShowPassingFlashWithThinningStrokeWidth::new(s, m);
            let owned = anim.owned_mobjects().to_vec();
            b(anim, owned)
        }
        "apply_wave" => {
            let m = s.insert(Square::new());
            b(ApplyWave::new(s, m), vec![m])
        }
        "wiggle" => {
            let m = s.insert(Square::new());
            b(Wiggle::new(m), vec![m])
        }
        "circumscribe" => {
            let m = s.insert(Square::new());
            let anim = Circumscribe::new(s, m);
            let f = anim.owned_mobjects()[0];
            b(anim, vec![f])
        }
        "circumscribe_circle_fade" => {
            let m = s.insert(Square::new());
            let anim = Circumscribe::with(
                s,
                m,
                CircumscribeOptions {
                    shape: CircumscribeShape::Circle,
                    fade_in: true,
                    fade_out: true,
                    ..Default::default()
                },
            );
            let f = anim.owned_mobjects()[0];
            b(anim, vec![f])
        }
        "blink" => {
            let m = s.insert(Square::new().set_fill(BLUE, 0.5));
            b(Blink::new(m), vec![m])
        }
        "broadcast" => {
            let m = s.insert(Circle::new());
            let anim = Broadcast::new(s, m);
            let owned = anim.owned_mobjects().to_vec();
            b(anim, owned)
        }
        "show_increasing_subsets" => {
            let g = s.insert(Mobject::vgroup(
                (0..4).map(|i| Dot::at(RIGHT * i as f64)).collect(),
            ));
            b(ShowIncreasingSubsets::new(g), vec![g])
        }
        "show_submobjects_one_by_one" => {
            let ds: Vec<MobjectId> = (0..4)
                .map(|i| s.insert(Dot::at(RIGHT * i as f64)))
                .collect();
            let anim = ShowSubmobjectsOneByOne::new(s, &ds);
            let g = anim.mobject();
            b(anim, vec![g])
        }
        "spiral_in" => {
            let g = s.insert(Mobject::vgroup(vec![
                Square::new(),
                Circle::new().shift(RIGHT * 2.0),
                Triangle::new().shift(LEFT * 2.0),
            ]));
            b(SpiralIn::new(g), vec![g])
        }
        "update_from_func" => {
            let m = s.insert(Square::new());
            b(UpdateFromFunc::new(m, |t, m| t.shift(m, UP * 0.1)), vec![m])
        }
        "update_from_alpha_func" => {
            let m = s.insert(Square::new().set_fill(BLUE, 1.0));
            b(
                UpdateFromAlphaFunc::new(m, |t, m, a| t.set_opacity(m, a, true)),
                vec![m],
            )
        }
        "maintain_position" => {
            let m = s.insert(Square::new());
            let t = s.insert(Dot::at(LEFT * 3.0));
            let anim = MaintainPositionRelativeTo::new(s, m, t);
            s.tree.shift(t, UP * 2.0);
            b(anim, vec![m])
        }
        "change_speed" => {
            let m = s.insert(Circle::new());
            let anim = ChangeSpeed::new(
                Create::new(m),
                &[(0.3, 1.0), (0.4, 0.1), (0.6, 0.1), (1.0, 1.0)],
                Some(RateFunc::new(rate_functions::linear)),
            )
            .unwrap();
            b(anim, vec![m])
        }
        "transform_matching_shapes" => {
            let a = s.insert(Mobject::vgroup(vec![
                Square::new(),
                Circle::new().shift(RIGHT * 2.0),
            ]));
            let t = s.insert(Mobject::vgroup(vec![
                Circle::new().shift(LEFT * 2.0),
                Star::new(5).unwrap().shift(RIGHT),
            ]));
            b(TransformMatchingShapes::new(s, a, t).unwrap(), vec![a, t])
        }
        other => panic!("no rnim builder for fixture case `{other}`"),
    }
}

fn v3(v: &Value) -> Vec3 {
    let a = v.as_array().unwrap();
    Vec3::new(
        a[0].as_f64().unwrap(),
        a[1].as_f64().unwrap(),
        a[2].as_f64().unwrap(),
    )
}

fn compare(
    s: &Scene,
    mobs: &[MobjectId],
    want: &Value,
    tol: f64,
    label: &str,
    out: &mut Vec<String>,
) {
    let want = want.as_array().unwrap();
    for (mi, (m, w)) in mobs.iter().zip(want).enumerate() {
        let members = s.tree.family_members_with_points(*m);
        let w = w.as_array().unwrap();
        if members.len() != w.len() {
            out.push(format!(
                "{label} mobject {mi}: {} family members, Manim {}",
                members.len(),
                w.len()
            ));
            continue;
        }
        for (k, (id, wm)) in members.iter().zip(w).enumerate() {
            let want_pts: Vec<Vec3> = wm["points"].as_array().unwrap().iter().map(v3).collect();
            let got = s.tree.points(*id);
            if got.len() != want_pts.len() {
                out.push(format!(
                    "{label} m{mi}[{k}]: {} points, Manim {}",
                    got.len(),
                    want_pts.len()
                ));
                continue;
            }
            if let Some((i, (a, b))) = got
                .iter()
                .zip(&want_pts)
                .enumerate()
                .find(|(_, (a, b))| (**a - **b).length() > tol)
            {
                out.push(format!(
                    "{label} m{mi}[{k}] point {i}: {a:?} vs Manim {b:?}"
                ));
                continue;
            }
            let st = &s.tree.node(*id).style;
            let cmp_rgba = |ours: &[rnim_core::color::ManimColor],
                            theirs: &Value,
                            what: &str,
                            out: &mut Vec<String>| {
                let t = theirs.as_array().unwrap();
                // compare the first row; lists may be stretched differently but rows are repeats
                if let (Some(o), Some(tw)) = (ours.first(), t.first()) {
                    let tw: Vec<f64> = tw
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| x.as_f64().unwrap())
                        .collect();
                    let o = o.to_rgba();
                    if o.iter().zip(&tw).any(|(a, b)| (a - b).abs() > 1e-6) {
                        out.push(format!("{label} m{mi}[{k}] {what}: {o:?} vs Manim {tw:?}"));
                    }
                }
            };
            cmp_rgba(&st.fill, &wm["fill"], "fill", out);
            cmp_rgba(&st.stroke, &wm["stroke"], "stroke", out);
            let sw = wm["stroke_width"].as_f64().unwrap();
            if (st.stroke_width - sw).abs() > 1e-6 {
                out.push(format!(
                    "{label} m{mi}[{k}] stroke_width {} vs Manim {sw}",
                    st.stroke_width
                ));
            }
        }
    }
}

#[test]
fn animation_states_match_manim() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/parity/fixtures/animations.json"
    );
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut failures = Vec::new();
    let mut checked = 0;
    for (case, by_alpha) in v["cases"].as_object().unwrap() {
        for (alpha_s, want) in by_alpha.as_object().unwrap() {
            let alpha: f64 = alpha_s.parse().unwrap();
            let mut s = Scene::new(RenderConfig::from_quality(Quality::High));
            let (mut anim, mobs) = build(case, &mut s);
            anim.setup_scene(&mut s);
            anim.begin(&mut s).unwrap();
            anim.interpolate(&mut s, alpha).unwrap();
            let before = failures.len();
            compare(
                &s,
                &mobs,
                want,
                1e-6,
                &format!("{case}@{alpha}"),
                &mut failures,
            );
            checked += 1;
            let _ = before;
        }
    }
    println!("checked {checked} (case, alpha) states");
    assert!(checked >= 300, "only {checked} states checked");
    assert!(
        failures.is_empty(),
        "{} of {checked} states differ from Manim:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
