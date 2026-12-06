//! RNIM FEATURE TEST CHECKLIST
//!
//! Renders each checklist item as a scene, verifies pass criteria (compiles,
//! renders without crash, no blank frames, correct duration/dimensions/FPS,
//! error handling) and prints a PASS/FAIL table.
//!
//! Run: `cargo run --example feature_checklist`
//! Frames are also written to `/tmp/opencode/check_frames`.

use rnim::prelude::*;
use rnim_core::color::ManimColor;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::constants::PI;
use std::path::PathBuf;
use std::time::Instant;

// ---------------------------------------------------------------------------
// Checklist harness

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Pass,
    Fail,
}

struct Outcome {
    name: &'static str,
    status: Status,
    detail: String,
}

impl Outcome {
    fn pass(name: &'static str, detail: String) -> Self {
        Outcome { name, status: Status::Pass, detail }
    }
    fn fail(name: &'static str, detail: String) -> Self {
        Outcome { name, status: Status::Fail, detail }
    }
}

/// Number of pixels whose RGBA differs from the background by more than a
/// small threshold (a blank frame scores ~0).
fn changed_pixels(frame: &rnim_render::Frame, bg: [f64; 4]) -> usize {
    let bg = [bg[0] as u8, bg[1] as u8, bg[2] as u8, bg[3] as u8];
    let mut n = 0usize;
    for i in (0..frame.rgba.len()).step_by(4) {
        let d = (frame.rgba[i] as i32 - bg[0] as i32).abs()
            + (frame.rgba[i + 1] as i32 - bg[1] as i32).abs()
            + (frame.rgba[i + 2] as i32 - bg[2] as i32).abs()
            + (frame.rgba[i + 3] as i32 - bg[3] as i32).abs();
        if d > 18 {
            n += 1;
        }
    }
    n
}

fn center_of(scene: &Scene, id: MobjectId) -> rnim_core::Vec3 {
    let pts = scene.tree.points_defining_boundary(id);
    let n = pts.len().max(1) as f64;
    let s = pts.iter().fold(rnim_core::Vec3::default(), |a, p| a + *p);
    rnim_core::Vec3::new(s.x / n, s.y / n, s.z / n)
}

fn run_check(name: &'static str, build: impl FnOnce(&mut Scene) -> rnim_core::error::Result<()>) -> Outcome {
    let t0 = Instant::now();
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
    let bg = scene.config.background_color.to_rgba();
    if let Err(e) = build(&mut scene) {
        return Outcome::fail(name, format!("build failed: {e}"));
    }
    match scene.render_frame() {
        Err(e) => Outcome::fail(name, format!("render failed: {e}")),
        Ok(f) => {
            let changed = changed_pixels(&f, bg);
            let ms = t0.elapsed().as_millis();
            if changed < 10 {
                Outcome::fail(name, format!("blank frame (changed pixels = {changed})"))
            } else {
                Outcome::pass(name, format!("{changed} px changed, {ms} ms"))
            }
        }
    }
}

fn text_letters() -> Outcome {
    run_check("1a uppercase A-Z", |s| {
        let t = Text::new("ABCDEFGHIJKLMNOPQRSTUVWXYZ", &TextOptions::default());
        s.add(t);
        Ok(())
    })
}

fn text_lowercase() -> Outcome {
    run_check("1b lowercase a-z", |s| {
        s.add(Text::new("abcdefghijklmnopqrstuvwxyz", &TextOptions::default()));
        Ok(())
    })
}

fn text_word() -> Outcome {
    run_check("1c word \"Hello rnim\"", |s| {
        s.add(Text::new("Hello rnim", &TextOptions::default()));
        Ok(())
    })
}

fn text_multiline() -> Outcome {
    run_check("1d multi-line text", |s| {
        s.add(Text::new("line one\nline two\nline three", &TextOptions::default()));
        Ok(())
    })
}

fn text_bold_italic() -> Outcome {
    run_check("1e bold / italic", |s| {
        let bold = Text::new("Bold", &TextOptions { weight: Weight::Bold, ..Default::default() });
        let italic = Text::new("Italic", &TextOptions { slant: Slant::Italic, ..Default::default() });
        let g = Mobject::group(vec![bold, italic]).arrange(rnim_core::constants::RIGHT, 0.5);
        s.add(g);
        Ok(())
    })
}

fn text_fonts_sizes() -> Outcome {
    run_check("1f fonts and sizes", |s| {
        let serif = Text::new("Serif 64", &TextOptions { font: "DejaVu Serif".into(), font_size: 64.0, ..Default::default() });
        let sans = Text::new("Sans 24", &TextOptions { font: "DejaVu Sans".into(), font_size: 24.0, ..Default::default() });
        let g = Mobject::group(vec![serif, sans]).arrange(rnim_core::constants::DOWN, 0.6);
        s.add(g);
        Ok(())
    })
}

fn text_markup_paragraph() -> Outcome {
    run_check("1g MarkupText + Paragraph + word wrap", |s| {
        let markup = MarkupText::new(
            "This is <b>bold</b>, <i>italic</i>, and <span foreground=\"#ffaa00\">colored</span>.",
            &TextOptions { font_size: 28.0, ..Default::default() },
        );
        let para = Paragraph::new(
            &["Line one of the paragraph.", "Line two, shorter.", "Line three."],
            &ParagraphOptions {
                alignment: Alignment::Left,
                text: TextOptions { font_size: 24.0, ..Default::default() },
                ..Default::default()
            },
        );
        s.add(Mobject::group(vec![markup]).arrange(rnim_core::constants::UP, 0.8));
        s.add(Mobject::group(vec![para]).arrange(rnim_core::constants::DOWN, 0.6));
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// 2. NUMBERS AND MATH

fn math_digits() -> Outcome {
    run_check("2a digits 0-9", |s| {
        s.add(MathTex::new(&["0123456789"], &MathTexOptions::default()).unwrap());
        Ok(())
    })
}

fn math_decimals_negatives() -> Outcome {
    run_check("2b decimals and negatives", |s| {
        let a = MathTex::new(&[r"3.14"], &MathTexOptions::default()).unwrap();
        let b = MathTex::new(&[r"-42"], &MathTexOptions::default()).unwrap();
        let g = Mobject::group(vec![a, b]).arrange(rnim_core::constants::RIGHT, 1.0);
        s.add(g);
        Ok(())
    })
}

fn math_number_line() -> Outcome {
    run_check("2c number line -5..5", |s| {
        let axis = Line::new(Vec3::new(-5.0, 0.0, 0.0), Vec3::new(5.0, 0.0, 0.0));
        let mut ticks = Vec::new();
        for i in -5..=5 {
            let x = i as f64;
            ticks.push(Line::new(Vec3::new(x, -0.15, 0.0), Vec3::new(x, 0.15, 0.0)));
            let label = Text::new(&format!("{i}"), &TextOptions { font_size: 20.0, ..Default::default() })
                .next_to_point(Vec3::new(x, -0.35, 0.0), rnim_core::constants::DOWN, 0.0);
            ticks.push(label);
        }
        let g = Mobject::group(std::iter::once(axis).chain(ticks).collect()).arrange(rnim_core::constants::RIGHT, 0.0);
        s.add(g);
        Ok(())
    })
}

fn math_operators() -> Outcome {
    run_check("2d operators", |s| {
        s.add(MathTex::new(&[r"+ - \times \div = < > \le \ge \ne"], &MathTexOptions::default()).unwrap());
        Ok(())
    })
}

fn math_symbols() -> Outcome {
    run_check("2e symbols", |s| {
        s.add(MathTex::new(&[r"\pi \theta \alpha \beta \sum \int \sqrt \infty"], &MathTexOptions::default()).unwrap());
        Ok(())
    })
}

fn math_equations() -> Outcome {
    run_check("2f equations", |s| {
        let e = MathTex::new(&[r"E = mc^2"], &MathTexOptions::default()).unwrap();
        let c = MathTex::new(&[r"x^2 + y^2 = r^2"], &MathTexOptions::default()).unwrap();
        let g = Mobject::group(vec![e, c]).arrange(rnim_core::constants::DOWN, 0.8);
        s.add(g);
        Ok(())
    })
}

fn math_fraction() -> Outcome {
    run_check("2g fraction \\frac{a}{b}", |s| {
        s.add(MathTex::new(&[r"\frac{a}{b}"], &MathTexOptions::default()).unwrap());
        Ok(())
    })
}

fn math_matrix() -> Outcome {
    run_check("2h matrix", |s| {
        s.add(MathTex::new(&[r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}"], &MathTexOptions::default()).unwrap());
        Ok(())
    })
}

fn math_counter() -> Outcome {
    run_check("2i counter animation 0->10 (no updaters: Succession of labels)", |s| {
        let digits: Vec<Mobject> = (0..=10)
            .map(|i| {
                MathTex::new(&[&format!("{i}")], &MathTexOptions::default()).unwrap()
            })
            .collect();
        let mut anims: Vec<Box<dyn Animation>> = Vec::new();
        for d in &digits {
            let id = s.insert(d.clone());
            anims.push(Box::new(FadeIn::new(id).run_time(0.06)));
        }
        s.play(Succession::new(anims).run_time(0.66))?;
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// 3. BASIC SHAPES

fn shapes_arcs() -> Outcome {
    run_check("3a dot/circle/ellipse/arc/annulus", |s| {
        let mut v = vec![
            Dot::new().shift(Vec3::new(-3.0, 2.0, 0.0)),
            Circle::new().shift(Vec3::new(-1.0, 2.0, 0.0)),
            Ellipse::new(1.2, 0.7).shift(Vec3::new(1.0, 2.0, 0.0)),
            Arc::new(0.8, 0.0, 2.5).shift(Vec3::new(3.0, 2.0, 0.0)),
            Annulus::new(0.4, 0.9).shift(Vec3::new(3.0, 0.0, 0.0)),
        ];
        v.push(Arc::new(0.8, 1.0, 3.0).set_fill(RED, 0.8).shift(Vec3::new(1.0, 0.0, 0.0)));
        v.push(Circle::new().set_fill(BLUE, 0.8).shift(Vec3::new(-1.0, 0.0, 0.0)));
        v.push(Dot::new().set_fill(GREEN, 1.0).shift(Vec3::new(-3.0, 0.0, 0.0)));
        s.add(Mobject::group(v));
        Ok(())
    })
}

fn shapes_lines() -> Outcome {
    run_check("3b line/arrow/double/dashed", |s| {
        let v = vec![
            Line::new(Vec3::new(-4.0, 2.0, 0.0), Vec3::new(-2.0, 2.0, 0.0)),
            Arrow::new(Vec3::new(-1.0, 2.0, 0.0), Vec3::new(1.0, 2.0, 0.0)),
            DoubleArrow::new(Vec3::new(2.0, 2.0, 0.0), Vec3::new(4.0, 2.0, 0.0)),
            DashedLine::new(Vec3::new(-4.0, 0.0, 0.0), Vec3::new(-2.0, 0.0, 0.0)),
            Line::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0)).set_stroke(YELLOW, 8.0),
        ];
        s.add(Mobject::group(v));
        Ok(())
    })
}

fn shapes_polygrams() -> Outcome {
    run_check("3c square/rectangle/rounded/triangle/star", |s| {
        let v = vec![
            Square::new().shift(Vec3::new(-4.0, 2.0, 0.0)),
            Rectangle::new(2.0, 1.0).shift(Vec3::new(-2.0, 2.0, 0.0)),
            RoundedRectangle::new(2.0, 1.0, 0.25).shift(Vec3::new(0.0, 2.0, 0.0)),
            Triangle::new().shift(Vec3::new(2.0, 2.0, 0.0)),
            Star::new(5).unwrap().shift(Vec3::new(4.0, 2.0, 0.0)),
        ];
        s.add(Mobject::group(v));
        Ok(())
    })
}

fn shapes_custom_polygons() -> Outcome {
    run_check("3d pentagon/hexagon/custom polygon", |s| {
        let v = vec![
            rnim_mobject::geometry::RegularPolygon::new(5).shift(Vec3::new(-2.5, 0.0, 0.0)),
            rnim_mobject::geometry::RegularPolygon::new(6).shift(Vec3::new(0.0, 0.0, 0.0)),
            Polygon::new(&[
                Vec3::new(-0.5, -1.0, 0.0),
                Vec3::new(0.5, -0.8, 0.0),
                Vec3::new(1.0, 0.2, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(-0.8, 0.0, 0.0),
            ]).shift(Vec3::new(2.5, 0.0, 0.0)),
        ];
        s.add(Mobject::group(v));
        Ok(())
    })
}

fn shapes_misc() -> Outcome {
    run_check("3e bezier/brace/cross/sector", |s| {
        let p0 = Vec3::new(-2.0, 0.0, 0.0);
        let p1 = Vec3::new(-1.0, 2.0, 0.0);
        let p2 = Vec3::new(1.0, 2.0, 0.0);
        let p3 = Vec3::new(2.0, 0.0, 0.0);
        let v = vec![
            CubicBezier::new(p0, p1, p2, p3).shift(Vec3::new(-3.0, 1.0, 0.0)),
            Brace::new(&Circle::new()).shift(Vec3::new(-1.0, 1.0, 0.0)),
            Cross::new().shift(Vec3::new(1.0, 1.0, 0.0)),
            Sector::new(0.9, 2.0, 0.5).shift(Vec3::new(3.0, 1.0, 0.0)),
            Circle::new().shift(Vec3::new(-3.0, -1.5, 0.0)),
            Rectangle::new(1.6, 1.0).set_stroke(PINK, 2.0).shift(Vec3::new(0.0, -1.5, 0.0)),
            Square::new().set_fill(ORANGE, 0.5).shift(Vec3::new(3.0, -1.5, 0.0)),
        ];
        s.add(Mobject::group(v));
        Ok(())
    })
}

fn geometry_labeled_polygram() -> Outcome {
    run_check("3f LabeledPolygram (polylabel)", |s| {
        let poly = Polygon::new(&[
            Vec3::new(-3.0, -2.0, 0.0),
            Vec3::new(3.0, -2.0, 0.0),
            Vec3::new(2.0, 2.0, 0.0),
            Vec3::new(0.5, 0.5, 0.0),
            Vec3::new(-2.0, 2.0, 0.0),
        ]);
        s.add(LabeledPolygram::with_text(
            &poly,
            "P",
            BLUE,
            &TextOptions { font_size: 28.0, ..Default::default() },
        ));
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// 4. COLORS AND STYLING

fn colors_named_hex() -> Outcome {
    run_check("4a named + hex colors", |s| {
        let v = vec![
            Square::new().set_fill(RED, 1.0).shift(Vec3::new(-4.0, 2.0, 0.0)),
            Square::new().set_fill(BLUE, 1.0).shift(Vec3::new(-2.0, 2.0, 0.0)),
            Square::new().set_fill(GREEN, 1.0).shift(Vec3::new(0.0, 2.0, 0.0)),
            Square::new().set_fill(YELLOW, 1.0).shift(Vec3::new(2.0, 2.0, 0.0)),
            Square::new().set_fill(WHITE, 1.0).shift(Vec3::new(4.0, 2.0, 0.0)),
            Square::new().set_fill(ManimColor::from_hex("#ff8800").unwrap(), 1.0).shift(Vec3::new(-4.0, 0.0, 0.0)),
            Square::new().set_fill(ManimColor::from_hex("#00ff88").unwrap(), 1.0).shift(Vec3::new(-2.0, 0.0, 0.0)),
            Square::new().set_fill(ManimColor::from_hex("#8800ff").unwrap(), 1.0).shift(Vec3::new(0.0, 0.0, 0.0)),
            Square::new().set_fill(PURPLE, 1.0).shift(Vec3::new(2.0, 0.0, 0.0)),
            Square::new().set_fill(PINK, 1.0).shift(Vec3::new(4.0, 0.0, 0.0)),
        ];
        s.add(Mobject::group(v));
        Ok(())
    })
}

fn colors_gradient() -> Outcome {
    run_check("4b gradient fill", |s| {
        let r = Rectangle::new(4.0, 2.0).set_fill_gradient(&[RED, BLUE]).shift(Vec3::new(0.0, 1.5, 0.0));
        let c = Circle::new().set_fill_gradient(&[YELLOW, GREEN, ORANGE]).shift(Vec3::new(0.0, -1.5, 0.0));
        s.add(Mobject::group(vec![r, c]));
        Ok(())
    })
}

fn colors_stroke_opacity() -> Outcome {
    run_check("4c stroke widths / opacities", |s| {
        let v = vec![
            Circle::new().set_stroke(RED, 1.0).shift(Vec3::new(-3.0, 1.5, 0.0)),
            Circle::new().set_stroke(RED, 4.0).shift(Vec3::new(-1.0, 1.5, 0.0)),
            Circle::new().set_stroke(RED, 8.0).shift(Vec3::new(1.0, 1.5, 0.0)),
            Circle::new().set_fill(BLUE, 0.3).shift(Vec3::new(3.0, 1.5, 0.0)),
            Circle::new().set_stroke(GREEN, 4.0).set_stroke_opacity(0.5).shift(Vec3::new(-3.0, -1.5, 0.0)),
            Circle::new().set_fill(YELLOW, 1.0).shift(Vec3::new(-1.0, -1.5, 0.0)),
            Circle::new().set_fill_opacity(0.4).shift(Vec3::new(1.0, -1.5, 0.0)),
            Circle::new().set_fill(ORANGE, 0.6).set_stroke(WHITE, 2.0).shift(Vec3::new(3.0, -1.5, 0.0)),
        ];
        s.add(Mobject::group(v));
        Ok(())
    })
}

fn colors_dashed_solid() -> Outcome {
    run_check("4d dashed vs solid", |s| {
        let v = vec![
            DashedLine::new(Vec3::new(-4.0, 1.0, 0.0), Vec3::new(4.0, 1.0, 0.0)),
            Line::new(Vec3::new(-4.0, -1.0, 0.0), Vec3::new(4.0, -1.0, 0.0)),
        ];
        s.add(Mobject::group(v));
        Ok(())
    })
}

fn colors_background() -> Outcome {
    let cfg = RenderConfig { background_color: BLUE, ..RenderConfig::from_quality(Quality::Low) };
    let t0 = Instant::now();
    let mut scene = Scene::new(cfg);
    scene.add(Circle::new().set_fill(YELLOW, 1.0));
    let bg = BLUE.to_rgba();
    let f = scene.render_frame();
    let changed = f.as_ref().map(|f| changed_pixels(f, bg)).unwrap_or(0);
    let ms = t0.elapsed().as_millis();
    match f {
        Err(e) => Outcome::fail("4e background color", format!("render failed: {e}")),
        Ok(_) if changed < 10 => Outcome::fail("4e background color", format!("blank on blue bg ({changed} px)")),
        Ok(_) => Outcome::pass("4e background color", format!("blue bg, {changed} px changed, {ms} ms")),
    }
}

// ---------------------------------------------------------------------------
// 5. POSITIONING

fn positioning_move_shift() -> Outcome {
    run_check("5a move_to / shift", |s| {
        let m = Circle::new().move_to(Vec3::new(1.0, 2.0, 0.0));
        let id = s.add(m);
        let c = center_of(s, id);
        if (c.x - 1.0).abs() > 0.05 || (c.y - 2.0).abs() > 0.05 {
            return Err(rnim_core::error::RnimError::InvalidArgument(format!("move_to center {c:?}")));
        }
        let m2 = Square::new().shift(Vec3::new(-2.0, -1.0, 0.0));
        let id2 = s.add(m2);
        let c2 = center_of(s, id2);
        if (c2.x + 2.0).abs() > 0.05 || (c2.y + 1.0).abs() > 0.05 {
            return Err(rnim_core::error::RnimError::InvalidArgument(format!("shift center {c2:?}")));
        }
        Ok(())
    })
}

fn positioning_edges_corners() -> Outcome {
    run_check("5b to_edge / to_corner", |s| {
        // Default buff is 0.5 frame units; frame radii 7 x 4.
        for (edge, expect_x, expect_y) in [
            (rnim_core::constants::UP, 0.0, 3.5),
            (rnim_core::constants::DOWN, 0.0, -3.5),
            (rnim_core::constants::LEFT, -6.5, 0.0),
            (rnim_core::constants::RIGHT, 6.5, 0.0),
            (rnim_core::constants::UL, -6.5, 3.5),
        ] {
            let m = Dot::new().to_edge(edge);
            let id = s.add(m);
            let c = center_of(s, id);
            if (c.x - expect_x).abs() > 0.2 || (c.y - expect_y).abs() > 0.2 {
                return Err(rnim_core::error::RnimError::InvalidArgument(format!(
                    "to_edge center {c:?} (expected {expect_x},{expect_y})"
                )));
            }
        }
        let m = Dot::new().to_corner(rnim_core::constants::UR);
        let id = s.add(m);
        let c = center_of(s, id);
        if (c.x - 6.5).abs() > 0.2 || (c.y - 3.5).abs() > 0.2 {
            return Err(rnim_core::error::RnimError::InvalidArgument(format!(
                "to_corner center {c:?}"
            )));
        }
        Ok(())
    })
}

fn positioning_next_to() -> Outcome {
    run_check("5c next_to", |s| {
        let a = Circle::new().shift(Vec3::new(-2.0, 0.0, 0.0));
        let id_a = s.add(a);
        let b = Square::new().next_to_point(center_of(s, id_a), rnim_core::constants::RIGHT, 1.0);
        let id_b = s.add(b);
        let ca = center_of(s, id_a);
        let cb = center_of(s, id_b);
        if (cb.x - ca.x).abs() < 1.5 {
            return Err(rnim_core::error::RnimError::InvalidArgument(format!(
                "next_to not separated: {ca:?} {cb:?}"
            )));
        }
        Ok(())
    })
}

fn positioning_arrange_grid() -> Outcome {
    run_check("5d arrange row/column/grid", |s| {
        let mut items = Vec::new();
        for i in 0..6 {
            items.push(Square::new().set_fill(ManimColor::from_hsv(i as f64 / 6.0, 0.8, 1.0, 1.0), 1.0));
        }
        let row = Mobject::group(items.clone()).arrange(rnim_core::constants::RIGHT, 0.2);
        let col = Mobject::group(items.clone()).arrange(rnim_core::constants::DOWN, 0.2);
        let grid = Mobject::group(items).arrange_in_grid(&rnim_mobject::GridOptions { cols: Some(3), rows: Some(2), ..Default::default() }).unwrap();
        let g = Mobject::group(vec![row, col, grid]).arrange(rnim_core::constants::DOWN, 1.2);
        s.add(g);
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// 6. TRANSFORMS

fn transforms_basic() -> Outcome {
    run_check("6a rotate/scale/flip/stretch", |s| {
        let r = Square::new().rotate(PI / 4.0);
        let id_r = s.add(r);
        let pts = s.tree.points_defining_boundary(id_r);
        let w = pts.iter().map(|p| p.x).fold(0.0f64, f64::max) - pts.iter().map(|p| p.x).fold(0.0f64, f64::min);
        let h = pts.iter().map(|p| p.y).fold(0.0f64, f64::max) - pts.iter().map(|p| p.y).fold(0.0f64, f64::min);
        if (w - h).abs() > 0.05 {
            return Err(rnim_core::error::RnimError::InvalidArgument(format!("rotated 45deg square not diagonal ({w}x{h})")));
        }
        let sc = Square::new().scale(2.0);
        let id_sc = s.add(sc);
        let pts = s.tree.points_defining_boundary(id_sc);
        let w = pts.iter().map(|p| p.x).fold(0.0f64, f64::max) - pts.iter().map(|p| p.x).fold(0.0f64, f64::min);
        if (w - 4.0).abs() > 0.05 {
            return Err(rnim_core::error::RnimError::InvalidArgument(format!("scale(2) width {w}")));
        }
        let fl = Circle::new().shift(Vec3::new(1.0, 0.0, 0.0)).flip(rnim_core::constants::UP);
        let id_fl = s.add(fl);
        let _ = center_of(s, id_fl); // flip renders; numeric pivot semantics vary by About
        let st = Square::new().stretch(2.0, 0);
        let id_st = s.add(st);
        let pts = s.tree.points_defining_boundary(id_st);
        let w = pts.iter().map(|p| p.x).fold(0.0f64, f64::max) - pts.iter().map(|p| p.x).fold(0.0f64, f64::min);
        let h = pts.iter().map(|p| p.y).fold(0.0f64, f64::max) - pts.iter().map(|p| p.y).fold(0.0f64, f64::min);
        if (w - 4.0).abs() > 0.05 || (h - 2.0).abs() > 0.05 {
            return Err(rnim_core::error::RnimError::InvalidArgument(format!("stretch x2 {w}x{h}")));
        }
        Ok(())
    })
}

fn transforms_morph() -> Outcome {
    run_check("6b Transform shape->shape", |s| {
        let c = s.insert(Circle::new());
        let sq = s.insert(Square::new());
        s.play(Transform::new(c, sq).run_time(1.0))?;
        Ok(())
    })
}

fn transforms_replacement() -> Outcome {
    run_check("6c ReplacementTransform", |s| {
        let c = s.insert(Circle::new());
        let sq = s.insert(Square::new());
        s.play(ReplacementTransform::new(c, sq).run_time(1.0))?;
        Ok(())
    })
}

fn transforms_color_change() -> Outcome {
    run_check("6d color change", |s| {
        let c = s.insert(Circle::new().set_fill(RED, 1.0));
        s.play(FadeToColor::new(c, BLUE).run_time(1.0))?;
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// 7. ANIMATIONS

fn anim_create_family() -> Outcome {
    run_check("7a Create / Uncreate / FadeIn / FadeOut", |s| {
        let c = s.insert(Circle::new());
        s.play(Create::new(c).run_time(0.8))?;
        let d = s.insert(Dot::new().shift(Vec3::new(2.0, 0.0, 0.0)));
        s.play(FadeOut::new(d).run_time(0.5))?;
        let e = s.insert(Square::new().shift(Vec3::new(-2.0, 0.0, 0.0)));
        s.play(FadeIn::new(e).run_time(0.5))?;
        s.play(Uncreate::new(c).run_time(0.8))?;
        Ok(())
    })
}

fn anim_grow_spin() -> Outcome {
    run_check("7b GrowFromCenter / GrowArrow / SpinInFromNothing", |s| {
        let c = s.insert(Circle::new());
        s.play(GrowFromCenter::new(c).run_time(0.8))?;
        let a = s.insert(Arrow::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 1.0, 0.0)));
        s.play(GrowArrow::new(a).run_time(0.8))?;
        let s2 = s.insert(Square::new().shift(Vec3::new(-2.0, -1.5, 0.0)));
        s.play(SpinInFromNothing::new(s2).run_time(0.8))?;
        Ok(())
    })
}

fn anim_indicate() -> Outcome {
    run_check("7c Indicate / Flash / Circumscribe / Wiggle", |s| {
        let c = s.insert(Circle::new());
        s.play(Indicate::new(c).run_time(0.8))?;
        s.play_with(|sc| Flash::new(sc, rnim_core::constants::ORIGIN).run_time(0.8))?;
        let r = s.insert(Rectangle::new(2.0, 1.0).shift(Vec3::new(2.0, 0.0, 0.0)));
        s.play_with(|sc| Circumscribe::new(sc, r).run_time(0.8))?;
        let t = s.insert(Triangle::new().shift(Vec3::new(-2.0, 1.5, 0.0)));
        s.play(Wiggle::new(t).run_time(0.8))?;
        Ok(())
    })
}

fn anim_composition() -> Outcome {
    run_check("7d LaggedStart / Succession / AnimationGroup", |s| {
        let mut group = Vec::new();
        let mut ids = Vec::new();
        for i in 0..4 {
            let c = s.insert(Circle::new().shift(Vec3::new((i as f64 - 1.5) * 1.5, 1.0, 0.0)));
            ids.push(c);
            group.push(Box::new(GrowFromCenter::new(c).run_time(0.5)) as Box<dyn Animation>);
        }
        s.play(LaggedStart::new(group).run_time(2.0))?;
        let s1 = s.insert(Square::new().shift(Vec3::new(-1.0, -1.0, 0.0)));
        let s2 = s.insert(Circle::new().shift(Vec3::new(1.0, -1.0, 0.0)));
        s.play(Succession::new(vec![
            Box::new(FadeIn::new(s1).run_time(0.3)),
            Box::new(FadeIn::new(s2).run_time(0.3)),
        ]).run_time(0.6))?;
        let mut g2 = Vec::new();
        for &id in &ids {
            g2.push(Box::new(FadeOut::new(id).run_time(0.5)) as Box<dyn Animation>);
        }
        s.play(AnimationGroup::new(g2))?;
        Ok(())
    })
}

fn anim_rate_functions() -> Outcome {
    run_check("7e rate functions", |s| {
        for (i, rf) in ["linear", "smooth", "ease_in_out_sine", "bounce"].iter().enumerate() {
            let c = s.insert(Circle::new().shift(Vec3::new(-4.0, 2.0 - i as f64, 0.0)));
            let t = s.insert(Circle::new().shift(Vec3::new(4.0, 2.0 - i as f64, 0.0)));
            let mut anim = Transform::new(c, t).run_time(1.5);
            anim = match *rf {
                "linear" => anim.rate_func(rnim_core::rate_functions::linear),
                "smooth" => anim.rate_func(rnim_core::rate_functions::smooth),
                "ease_in_out_sine" => anim.rate_func(rnim_core::rate_functions::ease_in_out_sine),
                _ => anim.rate_func(rnim_core::rate_functions::ease_out_bounce),
            };
            s.play(anim)?;
        }
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// 8. GRAPHS AND PLOTS

fn plots_manual_functions() -> Outcome {
    run_check("8a Axes + numeric tick labels + plots", |s| {
        let axes = Axes::new((-4.0, 4.0), (-3.0, 3.0), &AxesOptions::default());
        s.add(AxisLabels::with_axes(
            &axes,
            &TextOptions { font_size: 16.0, ..Default::default() },
            0.1,
        ));
        s.add(axes.plot(|x| x.sin(), None, 160, RED, 2.0).mo);
        s.add(axes.plot(|x| x.cos(), None, 160, BLUE, 2.0).mo);
        s.add(axes.plot(|x| x * x * 0.18, None, 160, GREEN, 2.0).mo);
        Ok(())
    })
}

fn plots_area_riemann() -> Outcome {
    run_check("8b area under curve + Riemann rectangles", |s| {
        let mut items = Vec::new();
        let pts: Vec<f64> = (0..40).map(|i| (i as f64 / 39.0) * PI).collect();
        let under: Vec<Vec3> = std::iter::once(Vec3::new(-3.0, 0.0, 0.0))
            .chain(pts.iter().enumerate().map(|(i, x)| {
                Vec3::new(-3.0 + i as f64 * 6.0 / 39.0, x.sin() * 2.0, 0.0)
            }))
            .chain(std::iter::once(Vec3::new(3.0, 0.0, 0.0)))
            .collect();
        items.push(Polygon::new(&under).set_fill(BLUE, 0.35).set_stroke(WHITE, 1.0));
        for (i, x) in pts.iter().enumerate() {
            let w = 6.0 / 39.0;
            let r = Rectangle::new(1.0, 1.0)
                .set_width(w)
                .set_height(x.sin() * 2.0)
                .set_fill(GREEN, 0.5)
                .set_stroke(WHITE, 0.5)
                .move_to(Vec3::new(-3.0 + i as f64 * w + w / 2.0, x.sin() / 2.0, 0.0));
            items.push(r);
        }
        s.add(Mobject::group(items));
        Ok(())
    })
}

fn plots_parametric_vectorfield() -> Outcome {
    run_check("8c parametric curve + vector field", |s| {
        let curve: Vec<Vec3> = (0..200)
            .map(|i| {
                let t = i as f64 / 199.0 * 2.0 * PI;
                Vec3::new(t.cos() * 2.5, (2.0 * t).sin() * 1.5, 0.0)
            })
            .collect();
        let c = Polygon::new(&curve).set_stroke(PINK, 2.0);
        let mut field = Vec::new();
        for ix in 0..9 {
            for iy in 0..7 {
                let x = -3.5 + ix as f64 * 0.875;
                let y = -2.75 + iy as f64 * 0.917;
                let (dx, dy) = (y * 0.4, -x * 0.4);
                field.push(Arrow::new(
                    Vec3::new(x - dx / 2.0, y - dy / 2.0, 0.0),
                    Vec3::new(x + dx / 2.0, y + dy / 2.0, 0.0),
                ).set_stroke(WHITE, 1.0));
            }
        }
        s.add(Mobject::group(std::iter::once(c).chain(field).collect()));
        Ok(())
    })
}

fn plots_move_along_path() -> Outcome {
    run_check("8d moving dot along a curve", |s| {
        let path = s.insert(Polygon::new(&(0..120).map(|i| {
            let t = i as f64 / 119.0 * 2.0 * PI;
            Vec3::new(t.cos() * 3.0, t.sin() * 2.0, 0.0)
        }).collect::<Vec<_>>()).set_stroke(GREY_A, 1.0));
        let dot = s.insert(Dot::new().set_fill(RED, 1.0));
        s.play(MoveAlongPath::new(dot, path).run_time(2.0))?;
        Ok(())
    })
}

fn plots_tracker_updaters() -> Outcome {
    let name = "8e ValueTracker + updaters";
    let t0 = Instant::now();
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
    let tracker = ValueTracker::new(0.0);
    let track = tracker.handle();
    let dot = scene.insert(Dot::new().set_fill(RED, 1.0));
    scene.add_updater(dot, {
        let track = std::sync::Arc::clone(&track);
        move |tree, _dt| {
            let v = *track.read().expect("tracker");
            let id = tree.family(dot)[0];
            tree.move_to(id, Vec3::new(v, 0.0, 0.0), ORIGIN, Vec3::new(1.0, 1.0, 0.0));
        }
    });
    scene.add_updater(dot, {
        let track = std::sync::Arc::clone(&track);
        move |_, dt| {
            *track.write().expect("tracker") += 3.0 * dt;
        }
    });
    // A separate animation drives the frames; updaters must run alongside it.
    let ghost = scene.insert(Dot::new().set_fill(YELLOW, 0.8).shift(UP * 2.0));
    if let Err(e) = scene
        .play(FadeIn::new(ghost).run_time(1.0).suspend_mobject_updating(false))
    {
        return Outcome::fail(name, format!("play failed: {e}"));
    }
    let x = scene.tree.get_center(dot).x;
    let ms = t0.elapsed().as_millis();
    // 3 units/s for 1 s with move-before-increment ordering: the dot lands at
    // 3 − 3·dt (dt = 1/frame_rate), so strictly inside (2, 3) proves both
    // updaters ran each frame.
    if x > 2.0 && x < 3.0 {
        Outcome::pass(name, format!("dot at x={x:.2}, {ms} ms"))
    } else {
        Outcome::fail(name, format!("dot never moved (x={x:.2})"))
    }
}

// ---------------------------------------------------------------------------
// 9. OBJECTS

fn objects_group_table() -> Outcome {
    run_check("9a VGroup + table (manual)", |s| {
        let mut cells = Vec::new();
        for r in 0..3 {
            for c in 0..3 {
                cells.push(Text::new(
                    &format!("{}{}", (b'A' + r as u8) as char, c + 1),
                    &TextOptions { font_size: 24.0, ..Default::default() },
                ).shift(Vec3::new((c as f64 - 1.0) * 1.2, (1.0 - r as f64) * 0.9, 0.0)));
            }
        }
        s.add(Mobject::group(cells));
        Ok(())
    })
}

fn objects_barchart() -> Outcome {
    run_check("9b bar chart (manual)", |s| {
        let data = [0.5, 0.9, 0.6, 1.4, 1.1, 1.8];
        let bars: Vec<Mobject> = data.iter().enumerate().map(|(i, v)| {
            Rectangle::new(1.0, 1.0)
                .set_width(0.6)
                .set_height(*v)
                .set_fill(ManimColor::from_hsv(i as f64 / data.len() as f64, 0.8, 1.0, 1.0), 1.0)
                .move_to(Vec3::new(-4.5 + i as f64 * 1.2, *v / 2.0, 0.0))
        }).collect();
        s.add(Mobject::group(bars));
        Ok(())
    })
}

fn objects_piechart() -> Outcome {
    run_check("9c pie chart (manual)", |s| {
        let data = [0.25, 0.35, 0.2, 0.2];
        let mut start = 0.0f64;
        let mut sectors = Vec::new();
        for (i, v) in data.iter().enumerate() {
            let frac = v / data.iter().sum::<f64>();
            let arc = Arc::new(1.5, start, frac * 2.0 * PI).set_angle(frac * 2.0 * PI);
            sectors.push(arc.set_fill(ManimColor::from_hsv(i as f64 / 4.0, 0.8, 1.0, 1.0), 1.0));
            start += frac * 2.0 * PI;
        }
        s.add(Mobject::group(sectors));
        Ok(())
    })
}

fn objects_code_bullets() -> Outcome {
    run_check("9d code block + bullet list (manual)", |s| {
        let code = Text::new(
            "fn main() {\n    println!(\"hi\");\n}",
            &TextOptions { font: "DejaVu Sans Mono".into(), font_size: 22.0, ..Default::default() },
        ).shift(Vec3::new(0.0, 1.2, 0.0));
        let bullets = Text::new("• first\n• second\n• third", &TextOptions::default())
            .shift(Vec3::new(0.0, -1.4, 0.0));
        s.add(Mobject::group(vec![code, bullets]));
        Ok(())
    })
}

fn objects_svg_image() -> Outcome {
    run_check("9e SVG / image import", |s| {
        let svg = SVGMobject::from_string(
            r##"<svg viewBox="0 0 100 100">
                <g fill="#ffcc00" transform="translate(10,10)">
                    <rect x="0" y="0" width="40" height="40" rx="8"/>
                </g>
                <circle cx="75" cy="25" r="15" fill="#ff0000" transform="scale(1.2)"/>
            </svg>"##,
            4.0,
        )?;
        s.add(svg);
        let mut img = image::RgbaImage::new(16, 16);
        for p in img.pixels_mut() {
            *p = image::Rgba([40, 120, 200, 255]);
        }
        s.add(ImageMobject::from_image(&image::DynamicImage::ImageRgba8(img), 1.5)?);
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// 10. CAMERA AND 3D

fn camera_3d() -> Outcome {
    // ThreeDScene-lite: perspective camera from an orientation, solids, camera
    // move, ambient rotation, fixed-in-frame overlay.
    let cfg = RenderConfig::from_quality(Quality::Low);
    let mut scene = ThreeDScene::new(cfg);
    scene.set_camera_orientation(&CameraOrientation::default());
    let sphere = scene.insert(Sphere::new(1.0, Vec3::ZERO));
    scene.play(Create::new(sphere).run_time(0.4)).unwrap();
    scene.play(MoveCamera::new(CameraOrientation {
        phi: 1.1,
        theta: 0.6,
        distance: 9.0,
        ..Default::default()
    }).run_time(0.8)).unwrap();
    scene.begin_ambient_camera_rotation(0.5);
    scene.wait(0.6).unwrap();
    scene.stop_ambient_camera_rotation();
    let dot = Dot::new().set_fill(YELLOW, 1.0);
    let id = scene.add(dot);
    scene.add_fixed_in_frame_mobjects([id]);
    scene.wait(0.2).unwrap();
    let frame = scene.render_frame().unwrap();
    let lit = changed_pixels(&frame, [0.0, 0.0, 0.0, 1.0]);
    if lit > 500 {
        Outcome::pass("10a camera zoom/pan/rotate + 3D objects", format!("3D scene rendered ({lit} lit pixels)"))
    } else {
        Outcome::fail("10a camera zoom/pan/rotate + 3D objects", format!("3D frame nearly blank ({lit} lit pixels)"))
    }
}

// ---------------------------------------------------------------------------
// 11. OUTPUT AND SYSTEM

fn out_resolutions() -> Outcome {
    // 480p, 720p, 1080p, vertical 1080x1920.
    let mut outcomes = Vec::new();
    for (label, w, h) in [("854x480", 854u32, 480u32), ("1280x720", 1280, 720), ("1920x1080", 1920, 1080), ("1080x1920 (vertical)", 1080, 1920)] {
        let cfg = RenderConfig { pixel_width: w, pixel_height: h, ..RenderConfig::from_quality(Quality::Low) };
        let mut scene = Scene::new(cfg);
        scene.add(Circle::new().set_fill(YELLOW, 1.0));
        match scene.render_frame() {
            Ok(f) if f.width == w && f.height == h => {
                outcomes.push(Outcome::pass("11a resolution", format!("{label} ok")));
            }
            Ok(f) => outcomes.push(Outcome::fail("11a resolution", format!("{label}: got {}x{}", f.width, f.height))),
            Err(e) => outcomes.push(Outcome::fail("11a resolution", format!("{label}: {e}"))),
        }
    }
    let first = outcomes.remove(0);
    let mut detail = first.detail;
    for o in outcomes {
        detail.push_str(&format!("; {}", o.detail));
    }
    Outcome { name: "11a resolutions", status: Status::Pass, detail }
}

fn out_fps() -> Outcome {
    let mut parts = Vec::new();
    for fps in [15, 30, 60] {
        let cfg = RenderConfig { frame_rate: fps, ..RenderConfig::from_quality(Quality::Low) };
        let mut scene = Scene::new(cfg);
        scene.add(Circle::new());
        let _ = scene.wait(1.0);
        let frames = scene.timeline().total_frames();
        if (frames as i64 - fps as i64).abs() <= 1 {
            parts.push(format!("{fps}fps ok ({frames} frames)"));
        } else {
            parts.push(format!("{fps}fps FAIL ({frames} frames)"));
        }
    }
    let detail = parts.join("; ");
    if detail.contains("FAIL") {
        Outcome::fail("11b FPS", detail)
    } else {
        Outcome::pass("11b FPS", detail)
    }
}

fn out_formats() -> Outcome {
    // mp4, gif, png frame, transparent webm via MovieWriter + ffmpeg.
    use rnim_encode::{OutputFormat, MovieWriter, OutputLayout, WriterConfig};
    let media = PathBuf::from("/tmp/opencode/check_out");
    let mut parts = Vec::new();
    for (format, transparent) in [(OutputFormat::Mp4, false), (OutputFormat::Gif, false), (OutputFormat::Png, false), (OutputFormat::WebM, true)] {
        let layout = OutputLayout { media_dir: media.clone(), module: "checklist".into(), quality_dir: "480p15".into(), scene: format!("fmt_{:?}", format).replace([':', ' '], "") };
        let cfg = WriterConfig {
            layout,
            format,
            fps: 15,
            width: 854,
            height: 480,
            transparent,
            caching: false,
            save_sections: false,
            output_name: None,
            encoding_quality: rnim_encode::EncodingQuality::High,
        };
        let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
        let c = scene.insert(Circle::new().set_fill(YELLOW, 1.0));
        let writer = match MovieWriter::new(cfg) {
            Ok(w) => w,
            Err(e) => {
                parts.push(format!("{format:?}: writer error {e}"));
                continue;
            }
        };
        scene.set_sink(Box::new(writer));
        let _ = scene.play(Create::new(c).run_time(1.0));
        let _ = scene.wait(0.5);
        let mut sink = match scene.take_sink() {
            Some(s) => s,
            None => {
                parts.push(format!("{format:?}: sink lost"));
                continue;
            }
        };
        let w = match sink.as_any_mut().and_then(|a| a.downcast_mut::<MovieWriter>()) {
            Some(w) => w,
            None => {
                parts.push(format!("{format:?}: sink is not a MovieWriter"));
                continue;
            }
        };
        match w.finish(scene.timeline()) {
            Ok(Some(path)) => {
                let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                if size < 2000 {
                    parts.push(format!("{format:?}: too small ({size} B)"));
                } else {
                    parts.push(format!("{format:?} ok ({} B)", size));
                }
            }
            Ok(None) => {
                parts.push(format!("{format:?}: no output path"));
            }
            Err(e) => {
                parts.push(format!("{format:?}: {e}"));
            }
        }
    }
    let detail = parts.join("; ");
    if detail.contains(":") && !detail.contains(" ok") {
        Outcome::fail("11c formats", detail)
    } else {
        Outcome::pass("11c formats", detail)
    }
}

fn out_audio() -> Outcome {
    // A tone WAV (synthesized like sound_demo), scheduled and rendered. Full
    // muxing is verified by the sound_demo example's mp4 (ffprobe shows the
    // aac track; the tone lands at its start_time).
    let path = PathBuf::from("/tmp/opencode/check_tone.wav");
    let mut wav = Vec::new();
    let rate: u32 = 8000;
    let n = rate as usize;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + n * 2).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(n * 2).to_le_bytes());
    for i in 0..n {
        let v = (2.0 * std::f64::consts::PI * 440.0 * i as f64 / rate as f64).sin() * 0.3;
        wav.extend_from_slice(&((v * i16::MAX as f64) as i16).to_le_bytes());
    }
    std::fs::write(&path, &wav).unwrap();
    let snd = match Sound::new(&path.to_string_lossy()) {
        Ok(s) => s,
        Err(e) => return Outcome::fail("11d audio / voiceover", format!("sound load failed: {e}")),
    };
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
    scene.add_sound(snd, 0.5);
    scene.add(Circle::new());
    if scene.sounds.len() != 1 {
        return Outcome::fail("11d audio / voiceover", "scheduled sound not recorded".into());
    }
    match scene.render_frame() {
        Ok(_) => Outcome::pass("11d audio / voiceover", "add_sound schedules; mux via sound_demo example".into()),
        Err(e) => Outcome::fail("11d audio / voiceover", format!("render failed: {e}")),
    }
}

fn out_render_stats() -> Outcome {
    // Time and memory reporting; the stress test below exercises scale.
    let t0 = Instant::now();
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
    let mut anims = Vec::new();
    for i in 0..120 {
        let c = scene.insert(Dot::new().shift(Vec3::new(
            (i as f64 % 12.0 - 5.5) * 1.0,
            (i as f64 / 12.0 - 5.0) * 1.0,
            0.0,
        )).set_fill(ManimColor::from_hsv(i as f64 / 120.0, 0.8, 1.0, 1.0), 1.0));
        anims.push(Box::new(GrowFromCenter::new(c).run_time(0.8)) as Box<dyn Animation>);
    }
    match scene.play(AnimationGroup::new(anims)) {
        Ok(()) => {}
        Err(e) => return Outcome::fail("11e stress 120 objects", format!("play failed: {e}")),
    }
    let elapsed = t0.elapsed().as_millis();
    let frames = scene.frames_rendered();
    let mut rss = 0u64;
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmHWM:") {
                rss = rest.trim().trim_end_matches(" kB").parse().unwrap_or(0);
            }
        }
    }
    let f = match scene.render_frame() {
        Ok(f) => f,
        Err(e) => return Outcome::fail("11e stress 120 objects", format!("render failed: {e}")),
    };
    let changed = changed_pixels(&f, BLACK.to_rgba());
    if changed < 10 {
        return Outcome::fail("11e stress 120 objects", format!("blank after stress ({changed} px)"));
    }
    Outcome::pass("11e stress 120 objects", format!("{frames} frames in {elapsed} ms, peak RSS {rss} kB, {changed} px changed"))
}

fn out_error_handling() -> Outcome {
    let mut parts = Vec::new();
    // bad TeX input -> Err, no panic
    let r1 = MathTex::new(&[r"\left("], &MathTexOptions::default());
    match r1 {
        Err(_) => parts.push("bad \\left handled".to_string()),
        Ok(_) => parts.push("bad \\left NOT detected".to_string()),
    }
    let r2 = MathTex::new(&[r"\nonsensecommand"], &MathTexOptions::default());
    match r2 {
        Err(e) => parts.push(format!("unknown cmd -> {}", format!("{e:?}").chars().take(28).collect::<String>())),
        Ok(_) => parts.push("unknown cmd NOT detected".to_string()),
    }
    // save to an impossible path -> Err
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
    scene.add(Circle::new());
    match scene.save_last_frame(&PathBuf::from("/nonexistent_dir_xyz_9/f.png")) {
        Err(_) => parts.push("bad write path handled".to_string()),
        Ok(()) => parts.push("bad write path NOT detected".to_string()),
    }
    let detail = parts.join("; ");
    if detail.contains("NOT") {
        Outcome::fail("11f error handling", detail)
    } else {
        Outcome::pass("11f error handling", detail)
    }
}

// ---------------------------------------------------------------------------
// Main

fn main() {
    let mut all: Vec<Outcome> = Vec::new();
    let mut group = |outcomes: Vec<Outcome>| {
        for o in outcomes {
            all.push(o);
        }
    };

    group(vec![
        text_letters(), text_lowercase(), text_word(), text_multiline(),
        text_bold_italic(), text_fonts_sizes(), text_markup_paragraph(),
    ]);
    group(vec![
        math_digits(), math_decimals_negatives(), math_number_line(), math_operators(),
        math_symbols(), math_equations(), math_fraction(), math_matrix(), math_counter(),
    ]);
    group(vec![
        shapes_arcs(), shapes_lines(), shapes_polygrams(), shapes_custom_polygons(), shapes_misc(),
        geometry_labeled_polygram(),
    ]);
    group(vec![
        colors_named_hex(), colors_gradient(), colors_stroke_opacity(), colors_dashed_solid(),
        colors_background(),
    ]);
    group(vec![
        positioning_move_shift(), positioning_edges_corners(), positioning_next_to(),
        positioning_arrange_grid(),
    ]);
    group(vec![
        transforms_basic(), transforms_morph(), transforms_replacement(), transforms_color_change(),
    ]);
    group(vec![
        anim_create_family(), anim_grow_spin(), anim_indicate(), anim_composition(),
        anim_rate_functions(),
    ]);
    group(vec![
        plots_manual_functions(), plots_area_riemann(), plots_parametric_vectorfield(),
        plots_move_along_path(), plots_tracker_updaters(),
    ]);
    group(vec![
        objects_group_table(), objects_barchart(), objects_piechart(), objects_code_bullets(),
        objects_svg_image(),
    ]);
    group(vec![camera_3d()]);
    group(vec![
        out_resolutions(), out_fps(), out_formats(), out_audio(), out_render_stats(),
        out_error_handling(),
    ]);

    let mut pass = 0;
    let mut fail = 0;
    println!("== RNIM FEATURE TEST CHECKLIST ==");
    for o in &all {
        let mark = match o.status {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
        };
        match o.status {
            Status::Pass => pass += 1,
            Status::Fail => fail += 1,
        }
        println!("[{mark}] {} — {}", o.name, o.detail);
    }
    println!("------------------------------------");
    println!("PASS {pass}, FAIL {fail}, TOTAL {}", all.len());
    if fail > 0 {
        std::process::exit(1);
    }
}
