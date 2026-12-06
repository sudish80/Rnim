//! Rate functions against values recorded from Manim CE 0.19.1
//! (`tools/gen_parity_fixtures.py` -> `tests/parity/fixtures/rate_functions.json`).

use rnim_core::rate_functions::ALL;
use serde_json::Value;

#[test]
fn rate_functions_match_manim() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/parity/fixtures/rate_functions.json"
    );
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let ts: Vec<f64> = v["_t"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect();
    let mut checked = 0;
    let mut bad = Vec::new();
    for (name, vals) in v.as_object().unwrap() {
        if name == "_t" {
            continue;
        }
        let Some((_, f)) = ALL.iter().find(|(n, _)| n == name) else {
            bad.push(format!("{name}: missing in rnim"));
            continue;
        };
        for (t, want) in ts.iter().zip(vals.as_array().unwrap()) {
            let want = want.as_f64().unwrap();
            let got = f(*t);
            checked += 1;
            if (got - want).abs() > 1e-12 {
                bad.push(format!("{name}({t}) = {got}, Manim {want}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {checked} rate-function samples differ:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(checked > 500, "only {checked} samples");
}

#[test]
fn every_manim_rate_function_is_implemented() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/parity/fixtures/rate_functions.json"
    );
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for name in v.as_object().unwrap().keys().filter(|k| *k != "_t") {
        assert!(
            ALL.iter().any(|(n, _)| n == name),
            "rate function {name} missing"
        );
    }
}
