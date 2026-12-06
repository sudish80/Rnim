//! Geometry point arrays against Manim CE 0.19.1 (`tests/parity/fixtures/geometry.json`).

use rnim_mobject::geometry::catalog::catalog;
use rnim_mobject::prelude::*;
use serde_json::Value;

const TOL: f64 = 1e-6;

fn fixtures() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/parity/fixtures/geometry.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn area(m: &Mobject) -> f64 {
    let mut total = 0.0;
    for sp in m.tree.subpaths(m.root) {
        let mut poly = Vec::new();
        for c in sp.chunks_exact(4) {
            for i in 0..40 {
                poly.push(rnim_core::bezier::bezier(c, i as f64 / 40.0));
            }
        }
        let n = poly.len();
        total += (0..n)
            .map(|i| poly[i].x * poly[(i + 1) % n].y - poly[(i + 1) % n].x * poly[i].y)
            .sum::<f64>()
            / 2.0;
    }
    total.abs()
}

#[test]
fn geometry_points_match_manim() {
    let fx = fixtures();
    let points = fx["points"].as_object().unwrap();
    let mut failures = Vec::new();
    let mut compared = 0;
    for e in catalog() {
        let Some(want) = points.get(e.name) else {
            continue;
        };
        compared += 1;
        let m = &e.mobject;
        let members = m.tree.family_members_with_points(m.root);
        let want = want.as_array().unwrap();
        if members.len() != want.len() {
            failures.push(format!(
                "{}: {} family members with points, Manim {}",
                e.name,
                members.len(),
                want.len()
            ));
            continue;
        }
        'member: for (i, (id, w)) in members.iter().zip(want).enumerate() {
            let w: Vec<Vec3> = w
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    let p = p.as_array().unwrap();
                    Vec3::new(
                        p[0].as_f64().unwrap(),
                        p[1].as_f64().unwrap(),
                        p[2].as_f64().unwrap(),
                    )
                })
                .collect();
            let got = m.tree.points(*id);
            if got.len() != w.len() {
                failures.push(format!(
                    "{}[{i}]: {} points, Manim {}",
                    e.name,
                    got.len(),
                    w.len()
                ));
                continue;
            }
            for (k, (a, b)) in got.iter().zip(&w).enumerate() {
                if (*a - *b).length() > TOL {
                    failures.push(format!("{}[{i}] point {k}: {a:?} vs Manim {b:?}", e.name));
                    continue 'member;
                }
            }
        }
    }
    println!("compared {compared} classes against Manim");
    assert!(compared >= 45, "only {compared} compared");
    assert!(
        failures.is_empty(),
        "{} geometry mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn boolean_op_areas_match_manim() {
    let fx = fixtures();
    let areas = fx["areas"].as_object().unwrap();
    let cat = catalog();
    for (name, want) in areas {
        let e = cat.iter().find(|e| e.name == name).unwrap();
        let want = want.as_f64().unwrap();
        let got = area(&e.mobject);
        assert!(
            (got - want).abs() / want < 0.01,
            "{name}: area {got} vs Manim {want}"
        );
    }
}
