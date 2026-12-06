//! Golden-frame regression suite for the TeX engine.
//!
//! Golden references are generated for the default DejaVu bundle; with
//! `bundled-cm` the text faces differ by design, so the whole suite is
//! compiled out under that feature.
//!
//! Renders a representative set of formulas at 480x270 through the native
//! `MathTex` pipeline and compares each frame against a committed reference
//! PNG (`tests/golden/*.png`). Any change in glyph selection, orientation,
//! positioning or styling shows up as a diff.
//!
//! Regenerating goldens (after an intentional change):
//!
//! ```text
//! RNIM_UPDATE_TEX_GOLDEN=1 cargo test -p rnim-tex --test golden
//! ```

#![cfg(not(feature = "bundled-cm"))]

use rnim_camera::Camera;
use rnim_mobject::{MobjectTree};
use rnim_render::{CpuRenderer, Frame, Renderer};
use rnim_tex::mobject::{MathTex, MathTexOptions};
use std::path::PathBuf;

const W: u32 = 480;
const H: u32 = 270;
const MEAN_TOL: f64 = 0.35;
const MIN_CHANGED: usize = 10;

const FORMULAS: &[(&str, &str)] = &[
    ("01_x", "x"),
    ("02_x_sq", "x^2"),
    ("03_x_i_n", "x_i^n"),
    ("04_sum_i_n", r"\sum_i^n"),
    ("05_display_sum", r"\displaystyle\sum_i^n"),
    ("06_frac", r"\frac{a}{b}"),
    ("07_frac_ddx", r"\frac{d}{dx}\left(x^2\right)"),
    ("08_sqrt", r"\sqrt{x}"),
    ("09_sqrt3", r"\sqrt[3]{x}"),
    ("10_hat", r"\hat{x}"),
    ("11_overline", r"\overline{x}"),
    ("12_matrix", r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}"),
    ("13_cases", r"\begin{cases} x & x > 0 \\ -x & x \le 0 \end{cases}"),
    ("14_lim", r"\lim_{x \to 0} \frac{\sin x}{x}"),
    ("15_int", r"\int_0^\infty e^{-x}\,dx"),
    ("16_greek", r"\alpha + \beta = \gamma"),
    ("17_bbR", r"\mathbb{R}^n"),
    ("18_primes", "a' + b''"),
    ("19_overbrace", r"\overbrace{x+y}^{n}"),
    ("20_vec_dot", r"\mathbf{v} \cdot \mathbf{w}"),
    ("21_aligned", r"\begin{aligned} a &= b \\ c &= d \end{aligned}"),
    ("22_log", r"\log_2 x"),
    ("23_frac_sum", r"\sum_{i=1}^{N} \frac{1}{i}"),
    ("24_text", r"\text{Hello } x^2"),
];

fn render(expr: &str) -> Frame {
    let opts = MathTexOptions::default();
    let m = MathTex::new(&[expr], &opts).expect("math renders");
    let mut tree = MobjectTree::new();
    let id = tree.graft(&m.tree, m.root).expect("graft");
    CpuRenderer::new(1)
        .render_frame(&tree, &[id], &Camera::with_pixels(W, H))
        .expect("render")
}

fn golden_path(slug: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!("{slug}.png"))
}

// Golden references are generated for the default DejaVu bundle; with
// `bundled-cm` the text faces differ by design.
#[test]
fn golden_frames() {
    let update = std::env::var("RNIM_UPDATE_TEX_GOLDEN").is_ok();
    let mut failures = Vec::new();
    for (slug, expr) in FORMULAS {
        let frame = render(expr);
        // A blank golden is a failure on its own (never a valid reference).
        let changed = frame
            .rgba
            .chunks_exact(4)
            .filter(|p| p[0] as i32 + p[1] as i32 + p[2] as i32 > 24)
            .count();
        if changed < MIN_CHANGED {
            failures.push(format!("{slug}: blank frame ({changed} lit px)"));
            continue;
        }
        let path = golden_path(slug);
        if update {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            frame.write_png(&path).unwrap();
            continue;
        }
        if !path.exists() {
            failures.push(format!(
                "{slug}: missing golden {} (run RNIM_UPDATE_TEX_GOLDEN=1 cargo test -p rnim-tex --test golden)",
                path.display()
            ));
            continue;
        }
        let reference = Frame::read_png(&path).expect("read golden");
        match reference.mean_abs_diff(&frame) {
            Some(diff) if diff > MEAN_TOL => {
                failures.push(format!("{slug}: mean abs diff {diff:.3} > {MEAN_TOL}"));
            }
            None => failures.push(format!("{slug}: size mismatch")),
            _ => {}
        }
    }
    assert!(failures.is_empty(), "golden failures:\n{}", failures.join("\n"));
}
