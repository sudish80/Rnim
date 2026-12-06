//! Parity with real Manim CE 0.19.1 `Text` output.
//!
//! Fixtures in `tests/data/*.json` were generated with Manim CE 0.19.1 (`tools/...`, see
//! `docs/decisions.md`): each stores the final point arrays of every submobject plus the
//! mobject width/height. rnim must reproduce them.

use rnim_core::color::manim_colors::{BLUE, WHITE};
use rnim_text::{Range, Slant, Text, TextOptions, Weight};

struct Case {
    name: &'static str,
    text: &'static str,
    opts: TextOptions,
}

fn cases() -> Vec<Case> {
    let base = TextOptions { font: "DejaVu Sans".into(), ..Default::default() };
    vec![
        Case { name: "ab", text: "AB", opts: base.clone() },
        Case {
            name: "a96",
            text: "A",
            opts: TextOptions { font_size: 96.0, ..base.clone() },
        },
        Case {
            name: "multi1",
            text: "Hello world\nSecond  line",
            opts: TextOptions { line_spacing: 0.5, ..base.clone() },
        },
        Case {
            name: "deva",
            text: "नमस्ते",
            opts: TextOptions { font: "Noto Sans Devanagari".into(), ..base.clone() },
        },
        Case {
            name: "liga",
            text: "office fluff",
            opts: base.clone(),
        },
        Case {
            name: "it_bold",
            text: "Bold italic",
            opts: TextOptions {
                weight: Weight::Bold,
                slant: Slant::Italic,
                ..base.clone()
            },
        },
        Case { name: "serif", text: "Serif", opts: TextOptions { font: "DejaVu Serif".into(), ..base.clone() } },
        Case { name: "mono", text: "Mono", opts: TextOptions { font: "DejaVu Sans Mono".into(), ..base.clone() } },
        Case {
            name: "two_lines_default",
            text: "line one\nline two",
            opts: base.clone(),
        },
        Case {
            name: "hset",
            text: "AB",
            opts: TextOptions { height: Some(1.0), ..base.clone() },
        },
        Case {
            name: "center_false",
            text: "AB",
            opts: TextOptions { should_center: false, ..base.clone() },
        },
    ]
}

fn load_fixture(name: &str) -> serde_json::Value {
    let path = format!("{}/tests/data/{}.json", env!("CARGO_MANIFEST_DIR"), name);
    let s = std::fs::read_to_string(path).expect("fixture exists");
    serde_json::from_str(&s).expect("valid json")
}

#[test]
fn text_parity_with_manim() {
    for case in cases() {
        let fx = load_fixture(case.name);
        let expected: Vec<Vec<Vec<f64>>> =
            serde_json::from_value(fx["submobjects"].clone()).unwrap();
        let mob = Text::new(case.text, &case.opts);
        let n = mob.len();
        assert_eq!(n, expected.len(), "{}: submobject count", case.name);
        let mut worst = 0.0f64;
        for (i, exp) in expected.iter().enumerate() {
            let sub = mob.submobject(i).expect("submobject");
            let pts = sub.points();
            assert_eq!(pts.len(), exp.len(), "{}: sub {} point count", case.name, i);
            for (p, e) in pts.iter().zip(exp.iter()) {
                worst = worst.max((p.x - e[0]).abs());
                worst = worst.max((p.y - e[1]).abs());
                worst = worst.max((p.z - e[2]).abs());
            }
        }
        // Exact to sub-pixel outline rounding (worst ~1e-3 for default-scale cases; the
        // height/width-fit and uncentered paths compound the same rounding).
        assert!(
            worst < 3e-3,
            "{}: worst point deviation {} (expect < 3e-3)",
            case.name,
            worst
        );
    }
}

#[test]
fn text_options_affect_geometry() {
    let a = Text::new("T", &TextOptions { font_size: 96.0, ..Default::default() });
    let b = Text::new("T", &TextOptions::default());
    assert!((a.get_height() - 2.0 * b.get_height()).abs() < 1e-9, "font_size doubles height");
}

#[test]
fn text_t2c_colors_ranges() {
    let opts = TextOptions {
        t2c: vec![(Range { start: 0, end: 1 }, BLUE)],
        ..Default::default()
    };
    let mob = Text::new("TeX", &opts);
    let first = mob.submobject(0).unwrap();
    assert_eq!(first.get_color(), BLUE);
}

#[test]
fn string_label_constructors_build() {
    let opts = TextOptions::default();
    let l = rnim_text::Label::with_text("A", BLUE, &opts);
    assert!(l.get_width() > 0.0);
    let d = rnim_text::LabeledDot::with_label_text("12", &opts);
    assert!(d.get_height() > 0.0);
    let line = rnim_text::LabeledLine::with_text(
        rnim_core::Vec3::new(-1.0, 0.0, 0.0),
        rnim_core::Vec3::new(1.0, 0.0, 0.0),
        "x",
        0.5,
        WHITE,
        &opts,
    );
    assert!(line.get_width() > 0.0);
    let b = rnim_text::BraceText::with_text("label", &opts);
    assert!(b.get_width() > 0.0);
}
