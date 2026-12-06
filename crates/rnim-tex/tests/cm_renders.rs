//! End-to-end `MathTex` rendering with the `bundled-cm` feature: the Latin
//! Modern text faces are used for letters while symbols fall back to DejaVu,
//! and formulas still render.

#![cfg(feature = "bundled-cm")]

use rnim_render::{CpuRenderer, Frame, Renderer};
use rnim_tex::mobject::{MathTex, MathTexOptions};

#[test]
fn cm_renders_formula_with_symbol_fallback() {
    let opts = MathTexOptions::default();
    for expr in [
        r"x^2 + y^2 = r^2",
        r"\sum_{i=1}^{n} \frac{1}{i}",
        r"\int_0^1 \sec^3 x\,dx",
        r"\alpha + \beta",
        r"f(x) = \sqrt{x^2+1}",
    ] {
        let m = MathTex::new(&[expr], &opts).expect("renders under bundled-cm");
        let mut tree = rnim_mobject::MobjectTree::new();
        let id = tree.graft(&m.tree, m.root).expect("graft");
        let frame: Frame = CpuRenderer::new(1)
            .render_frame(&tree, &[id], &rnim_camera::Camera::with_pixels(320, 180))
            .expect("render");
        let lit = frame
            .rgba
            .chunks_exact(4)
            .filter(|p| p[0] as i32 + p[1] as i32 + p[2] as i32 > 24)
            .count();
        assert!(lit > 50, "{expr}: too few lit pixels ({lit})");
    }
}

#[test]
fn cm_font_is_latin_modern() {
    assert_eq!(rnim_tex::font::serif_family(), "Latin Modern Roman");
    assert_eq!(rnim_tex::font::sans_family(), "Latin Modern Sans");
}
