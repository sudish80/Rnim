//! Structural layout tests against TeX ground truth (verified in this project
//! with `\showbox`, `tftopl`, and dvisvgm probes; see docs/PARITY.md).
//!
//! The engine uses bundled DejaVu faces rather than Computer Modern, so glyph
//! metrics differ; the rules themselves (sigma table, axis centering, limits
//! structure, radical/overline geometry, scripts) match TeX's `tex.web`
//! formulas. Where a value is exactly sigma-derived (e.g. fraction shifts),
//! we assert the exact TeX number; elsewhere we assert structure.

use rnim_tex::layout::{layout_document, Laid};
use rnim_tex::parse::{parse, Mode};
use rnim_core::Vec3;

const EPS: f64 = 0.03;

fn laid(src: &str) -> Laid {
    layout_document(&parse(src, Mode::Math).unwrap(), Mode::Math).unwrap()
}

#[test]
fn fraction_uses_tex_sigmas() {
    // TeX rule 15: display numerator baseline = num1, denominator = denom1,
    // bar thickness = rule, bar centered on the axis.
    let l = laid(r"\frac{a}{b}");
    let num = l.glyphs.iter().find(|g| g.ch == 'a').unwrap();
    let den = l.glyphs.iter().find(|g| g.ch == 'b').unwrap();
    let bar = &l.rules[0];
    // num1 = 0.676508em, denom1 = 0.685951em at 10pt EM.
    assert!((num.y - 6.76508).abs() < EPS, "num baseline {0} != num1", num.y);
    assert!((-den.y - 6.85951).abs() < EPS, "den baseline {0} != denom1", den.y);
    // bar thickness = cmex RULE 0.039999em * 10 = 0.4pt, centered on axis 2.5.
    assert!((bar.y1 - bar.y0 - 0.39999).abs() < EPS, "bar thickness");
    assert!(((bar.y0 + bar.y1) / 2.0 - 2.5).abs() < EPS, "bar on axis");
}

#[test]
fn scripts_place_sup_and_sub_relative_to_base() {
    // x_i^n: both scripts sit at the base's right edge (advance), sup up at
    // +sup_shift, sub down at -sub_shift. With an italic base the sup may
    // shift right by the italic correction (TeX make_scripts delta), so it
    // can never be to the left of the sub.
    let l = laid(r"x_i^n");
    let x = l.glyphs.iter().find(|g| g.ch == 'x').unwrap();
    let sup = l.glyphs.iter().find(|g| g.ch == 'n').unwrap();
    let sub = l.glyphs.iter().find(|g| g.ch == 'i').unwrap();
    assert!(sup.x > x.x - EPS && sup.x + EPS > sub.x, "scripts share x (sup={} sub={})", sup.x, sub.x);
    assert!(sup.y > 0.0 && sub.y < 0.0, "sup up, sub down");
    assert!(l.height > x.y + 4.0 && l.depth > 2.0, "box grows past base");
}

#[test]
fn display_limits_stack_above_and_below_operator() {
    // \sum_i^n in a MathTex document is display style: the large variant
    // (1.6x), centered on the axis, with the superscript above and the
    // subscript below (not side scripts).
    let l = laid(r"\sum_i^n");
    let op = l.glyphs.iter().find(|g| g.ch == '∑').unwrap();
    let sup = l.glyphs.iter().find(|g| g.ch == 'n').unwrap();
    let sub = l.glyphs.iter().find(|g| g.ch == 'i').unwrap();
    // Large op: size 16pt, centered (up-shifted) on the axis.
    assert!((op.size - 16.0).abs() < EPS, "large op size {}", op.size);
    assert!(op.y > 0.5, "op shifted up onto axis");
    assert!(sup.y > op.y + 4.0, "sup above op");
    assert!(sub.y < -op.y - 4.0, "sub below op");
    // The limits are centered over/under the operator: their ink centers
    // coincide (each box is reboxed to the vlist width).
    let sup_c = sup.x + sup.face.advance(sup.gid) * sup.size / 2.0;
    let sub_c = sub.x + sub.face.advance(sub.gid) * sub.size / 2.0;
    assert!((sup_c - sub_c).abs() < EPS, "limits share center {sup_c} vs {sub_c}");
    assert!(l.height > 10.0 && l.depth > 10.0);
}

#[test]
fn radical_surd_starts_at_body_top_plus_clearance() {
    // TeX rule 11: surd baseline = h(body) + clr, with the rule sitting on it
    // (height = rule thickness). clr = rule + xh/4 in display, using the
    // bundled faces' own x-height.
    let l = laid(r"\sqrt{x}");
    let surd = l.glyphs.iter().find(|g| g.ch == '√').unwrap();
    let body = l.glyphs.iter().find(|g| g.ch == 'x').unwrap();
    let bar = &l.rules[0];
    let rule = 0.39999;
    let xh = rnim_tex::font::fonts().x_height * 10.0;
    let clr = rule + xh / 4.0;
    // surd baseline = body top + clr.
    let body_top = body.y + body.face.height(body.gid) * body.size;
    assert!((surd.y - (body_top + clr)).abs() < EPS,
        "surd baseline {0} vs {1}", surd.y, body_top + clr);
    // rule sits right on the surd baseline, thickness = rule.
    assert!((bar.y0 - surd.y).abs() < EPS, "rule on surd baseline");
    assert!((bar.y1 - bar.y0 - rule).abs() < EPS, "rule thickness");
    assert!(surd.y > body.y, "surd above body");
}

#[test]
fn overbrace_uses_rotated_brace_and_label() {
    let l = laid(r"\overbrace{x+y}^{n}");
    let brace = l.glyphs.iter().find(|g| g.ch == '{').unwrap();
    let label = l.glyphs.iter().find(|g| g.ch == 'n').unwrap();
    // The brace glyph is rotated -90deg (cusp down, top brace).
    assert!((brace.rot + std::f64::consts::FRAC_PI_2).abs() < 1e-9, "top brace rotation");
    // Its ink sits above the body and below the label.
    let body_top = l.glyphs.iter().filter(|g| g.ch != '{' && g.ch != 'n').map(|g| g.y + g.face.height(g.gid) * g.size).fold(0.0f64, f64::max);
    assert!(brace.y > body_top - 0.5, "brace above body");
    assert!(label.y > brace.y + 3.0, "label above brace");
}

#[test]
fn hat_accent_floats_above_body() {
    // The accent's ink bottom is pinned to Computer Modern's x-height line
    // (0.430555em), so it floats just above the body's x-height zone.
    let l = laid(r"\hat{x}");
    let accent = l.glyphs.iter().find(|g| g.ch == 'ˆ').unwrap();
    let ink_above = (-accent.face.depth(accent.gid)) * accent.size;
    assert!((accent.y + ink_above - 0.430555 * accent.size).abs() < 0.15,
        "accent ink bottom {0} vs x-height line", accent.y + ink_above);
    assert!(accent.y + ink_above > 0.0, "accent above baseline");
}

#[test]
fn sqrt_index_parses() {
    // \sqrt[3]{x}: index is a separate glyph placed before the radical.
    let l = laid(r"\sqrt[3]{x}");
    assert!(l.glyphs.iter().any(|g| g.ch == '3'), "root index present");
}

#[test]
fn glyphs_are_upright_not_flipped() {
    // to_cubic_points yields SVG y-down outlines; the assembler must mirror
    // them back so ascenders sit above the baseline and descenders below.
    let l = laid(r"\text{bdpq}");
    let em = 10.0;
    for (ch, expect_desc) in [('b', false), ('d', false), ('p', true), ('q', true)] {
        let g = l.glyphs.iter().find(|g| g.ch == ch).expect("glyph");
        let scale = g.size / g.face.upem();
        let pts: Vec<Vec3> = g.face.outline(g.gid).to_cubic_points(scale)
            .into_iter().flatten()
            .map(|p| Vec3::new(p.x, -p.y, p.z))
            .collect();
        let ymin = pts.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let ymax = pts.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        if expect_desc {
            assert!(ymin < -0.1 * em, "{ch} should descend, got ymin {ymin}");
        } else {
            assert!(ymin > -0.1 * em, "{ch} should not descend, got ymin {ymin}");
        }
        assert!(ymax > 0.35 * em, "{ch} should ascend, got ymax {ymax}");
        // The baseline itself is at y = 0, so ascent/descent straddle it.
        assert!(ymin < 0.0 && ymax > 0.0, "{ch} must straddle baseline");
    }
}

#[cfg(feature = "bundled-cm")]
#[test]
fn cm_faces_are_used_when_enabled() {
    use rnim_tex::font::fonts;
    assert_eq!(rnim_tex::font::serif_family(), "Latin Modern Roman");
    let f = fonts();
    let gid = f.serif.glyph_id('x').expect("x in Latin Modern Roman");
    // Latin Modern's x-height is close to Computer Modern's 0.431em.
    let xh = f.serif.height(gid);
    assert!((xh - 0.431).abs() < 0.02, "LM x-height {xh}");
    // Letters are present; DejaVu-only symbols are not (fallback stays).
    assert!(f.serif.glyph_id('∑').is_none());
    let gid_a = f.serif.glyph_id('A').expect("A present");
    assert!(f.serif.height(gid_a) > 0.6);
}

#[test]
fn isolated_substrings_keep_layout_positions() {
    // Regression: with substrings_to_isolate the glyphs must stay at their
    // absolute layout positions (a per-piece advance used to double-count and
    // spread the pieces apart).
    use rnim_tex::mobject::{MathTex, MathTexOptions};
    let mut opts = MathTexOptions::default();
    opts.tex.substrings_to_isolate = vec!["x".into(), "y".into(), "r".into()];
    let width = |mo: &rnim_mobject::Mobject| {
        let pts = mo.tree.points_defining_boundary(mo.root);
        let (mn, mx) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.x), b.max(p.x)));
        mx - mn
    };
    let iso = MathTex::new(&[r"x^2 + y^2 = r^2"], &opts).unwrap();
    let plain = MathTex::new(&[r"x^2 + y^2 = r^2"], &MathTexOptions::default()).unwrap();
    let (w_iso, w_plain) = (width(&iso), width(&plain));
    assert!(w_iso < w_plain * 1.25, "isolated width {w_iso} vs plain {w_plain}");
}
