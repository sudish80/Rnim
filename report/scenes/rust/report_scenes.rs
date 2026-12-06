//! rnim comparison scenes — the exact counterparts of
//! `report/scenes/python/all_scenes.py` (Manim CE 0.18). Run:
//! `cargo run -p rnim --release --example report_scenes -- <GroupName>`
//! Renders 720p30 MP4 into `report/videos/rust/`.

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::constants::{DOWN, LEFT, ORIGIN, PI, RIGHT, SMALL_BUFF, UP};
use rnim_core::error::Result;
use rnim_encode::{MovieWriter, OutputFormat, OutputLayout, WriterConfig};
use rnim_tex::mobject::{MathTex, MathTexOptions};
use rnim_text::text::{Text, TextOptions};
use std::collections::HashMap;
use std::path::PathBuf;

fn run(name: &str, build: fn(&mut Scene) -> Result<()>) -> Result<()> {
    std::fs::create_dir_all("report/videos/rust").ok();
    let layout = OutputLayout {
        media_dir: PathBuf::from("report"),
        module: "rust".into(),
        quality_dir: "720p30".into(),
        scene: name.into(),
    };
    let cfg = WriterConfig {
        layout,
        format: OutputFormat::Mp4,
        fps: 30,
        width: 1280,
        height: 720,
        transparent: false,
        caching: false,
        save_sections: false,
        output_name: None,
        encoding_quality: rnim_encode::EncodingQuality::High,
    };
    let writer = MovieWriter::new(cfg)?;
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Medium));
    scene.set_sink(Box::new(writer));
    build(&mut scene)?;
    let mut sink = scene.take_sink().expect("sink");
    let w = sink.as_any_mut().and_then(|a| a.downcast_mut::<MovieWriter>()).expect("writer");
    match w.finish(scene.timeline())? {
        Some(path) => println!("rendered {name} -> {}", path.display()),
        None => println!("rendered {name} (no output)"),
    }
    Ok(())
}

// 1. LETTERS
fn letters(s: &mut Scene) -> Result<()> {
    let bold = TextOptions { font: "DejaVu Serif".into(), weight: Weight::Bold, ..Default::default() };
    let it = TextOptions { font: "DejaVu Sans".into(), slant: Slant::Italic, ..Default::default() };
    let t1 = Text::new("Rust", &bold).set_color(BLUE);
    let t2 = Text::new("Manim", &it).set_color(RED);
    let t3 = Text::new("graphics", &TextOptions::default()).set_color(GREEN);
    let g = Mobject::group(vec![t1, t2, t3]).arrange(DOWN, 0.5);
    let id = s.insert(g);
    s.play(FadeIn::new(id).run_time(0.8))?;
    s.play(Indicate::new(id).run_time(0.8))?;
    s.wait(0.4)
}

// 2. NUMBERS (counter, as in rnim checklist 2i: no DecimalNumber yet)
fn numbers(s: &mut Scene) -> Result<()> {
    let opts = MathTexOptions::default();
    let digits: Vec<Mobject> = (0..=10)
        .map(|i| MathTex::new(&[&format!("{i}")], &opts).unwrap())
        .collect();
    let mut anims: Vec<Box<dyn Animation>> = Vec::new();
    for d in &digits {
        let id = s.insert(d.clone());
        anims.push(Box::new(FadeIn::new(id).run_time(0.2)));
    }
    s.play(Succession::new(anims).run_time(2.0))?;
    s.wait(0.5)
}

// 3. MATH / LATEX
fn math(s: &mut Scene) -> Result<()> {
    let mut opts = MathTexOptions::default();
    opts.tex.tex_to_color_map = HashMap::from([
        ("x".to_string(), RED),
        ("y".to_string(), GREEN),
        ("r".to_string(), BLUE),
    ]);
    opts.tex.substrings_to_isolate = vec!["x".into(), "y".into(), "r".into()];
    let eq = MathTex::new(&[r"x^2 + y^2 = r^2"], &opts).map_err(|e| rnim_core::error::RnimError::InvalidArgument(e.to_string()))?;
    let id = s.insert(eq);
    s.play(FadeIn::new(id).run_time(0.6))?;
    s.play(Indicate::new(id).run_time(1.0))?;
    s.wait(0.4)
}

// 4. SHAPES (BASIC)
fn shapes_basic(s: &mut Scene) -> Result<()> {
    let s1 = Circle::with_radius(0.5).set_stroke(RED, 2.0);
    let s2 = Square::with_side(1.0).set_stroke(BLUE, 2.0);
    let s3 = Rectangle::new(1.4, 0.8).set_stroke(GREEN, 2.0);
    let s4 = Triangle::new().scale(0.5).set_stroke(YELLOW, 2.0);
    let s5 = Ellipse::new(1.2, 0.7).set_stroke(PURPLE, 2.0);
    let s6 = RegularPolygon::with(6, 0.55, None).set_stroke(ORANGE, 2.0);
    let s7 = Star::with(5, 0.5, None, 2, None)
        .map_err(|e| rnim_core::error::RnimError::InvalidArgument(e.to_string()))?
        .set_stroke(TEAL, 2.0);
    let g = Mobject::group(vec![s1, s2, s3, s4, s5, s6, s7]).arrange(RIGHT, 0.35).scale(0.9);
    let id = s.insert(g);
    s.play(Create::new(id).run_time(2.0))?;
    s.wait(0.6)
}

// 5. SHAPES (ARROWS / ADVANCED)
fn shapes_arrows(s: &mut Scene) -> Result<()> {
    let a1 = Arc::new(0.8, 0.0, PI / 2.0).set_stroke(RED, 2.0);
    let a2 = Annulus::new(0.3, 0.6).set_fill(BLUE, 0.5).set_stroke(BLUE, 0.0);
    let a3 = Sector::new(0.7, PI / 2.0, 0.0).set_stroke(GREEN, 2.0).set_fill(GREEN, 0.5);
    let a4 = Arrow::new(LEFT * 0.6, RIGHT * 0.6).set_stroke(YELLOW, 2.0);
    let a5 = DoubleArrow::new(UP * 0.4, DOWN * 0.4).set_stroke(PURPLE, 2.0);
    let a6 = DashedLine::new(LEFT * 0.4 + DOWN * 1.2, RIGHT * 0.4 + DOWN * 1.2).set_stroke(ORANGE, 2.0);
    let a7 = Brace::new(&Line::new(LEFT * 0.3 + DOWN * 2.0, RIGHT * 0.3 + DOWN * 2.0));
    let g = Mobject::group(vec![a1, a2, a3, a4, a5, a6, a7]).arrange(RIGHT, 0.4).scale(0.85);
    let id = s.insert(g);
    s.play(Create::new(id).run_time(2.0))?;
    s.wait(0.6)
}

// 6. COLORS / STYLING
fn colors(s: &mut Scene) -> Result<()> {
    let c1 = Circle::with_radius(0.5).set_fill(RED, 1.0).set_stroke(WHITE, 3.0);
    let c2 = Circle::with_radius(0.5).set_fill(BLUE, 0.4);
    let c3 = Circle::with_radius(0.5).set_fill_gradient(&[RED, BLUE]).set_opacity(1.0);
    let c4 = Square::with_side(1.0).set_stroke(GREEN, 6.0).set_fill(GREEN, 0.0);
    let c5 = Circle::with_radius(0.5).set_fill(YELLOW, 0.8).set_stroke(PURPLE, 2.0);
    let g = Mobject::group(vec![c1, c2, c3, c4, c5]).arrange(RIGHT, 0.5);
    let id = s.insert(g);
    s.play(FadeIn::new(id).run_time(1.0))?;
    // Color only the first circle (family id [1] = first child), as Manim's
    // FadeToColor(c1) does.
    let c1_id = s.tree.family(id)[1];
    s.play(FadeToColor::new(c1_id, ORANGE).run_time(0.8))?;
    s.wait(0.4)
}

// 7. POSITIONING
fn positioning(s: &mut Scene) -> Result<()> {
    let red = Square::new().set_stroke(RED, 2.0).to_edge_buff(UP, 0.3);
    let blue = Square::new().set_stroke(BLUE, 2.0).to_edge_buff(LEFT, 0.3);
    let blue_ref = blue.clone();
    let green = Square::new().set_stroke(GREEN, 2.0).next_to(&blue_ref, RIGHT, 0.4);
    let row = Mobject::group(vec![Dot::new().set_fill(YELLOW, 1.0), Dot::new().set_fill(ORANGE, 1.0)])
        .arrange(RIGHT, 0.4)
        .to_edge_buff(DOWN, 0.4);
    let r = s.insert(red);
    let b = s.insert(blue);
    let gr = s.insert(green);
    let rowid = s.insert(row);
    s.play(FadeIn::new(r).run_time(0.4))?;
    s.play(FadeIn::new(b).run_time(0.2))?;
    s.play(FadeIn::new(gr).run_time(0.2))?;
    s.play(FadeIn::new(rowid).run_time(0.2))?;
    let target = s.insert(Square::new().set_stroke(RED, 2.0).move_to(ORIGIN));
    s.play(Transform::new(r, target).run_time(0.8))?;
    s.wait(0.4)
}

// 8. TRANSFORMS
fn transforms(s: &mut Scene) -> Result<()> {
    let c = s.insert(Circle::new().set_stroke(RED, 2.0).set_fill(RED, 0.3));
    s.play(FadeIn::new(c).run_time(0.4))?;
    let sq = s.insert(Square::new().set_stroke(BLUE, 2.0).set_fill(BLUE, 0.3).scale(1.5));
    s.play(Transform::new(c, sq).run_time(0.9))?;
    let tri = s.insert(Triangle::new().set_stroke(GREEN, 2.0).scale(0.7));
    s.play(ReplacementTransform::new(c, tri).run_time(0.9))?;
    let star = s.insert(Star::new(5).map_err(|e| rnim_core::error::RnimError::InvalidArgument(e.to_string()))?.set_stroke(ORANGE, 2.0).scale(0.8));
    let anim = FadeTransform::new(s, c, star).run_time(0.9);
    s.play(anim)?;
    s.wait(0.4)
}

// 9. CREATION ANIMATIONS
fn creation(s: &mut Scene) -> Result<()> {
    let c = s.insert(Circle::new().set_stroke(RED, 2.0).scale(0.7));
    s.play(Create::new(c).run_time(0.9))?;
    let sq = s.insert(Square::new().set_stroke(BLUE, 2.0).scale(1.2).shift(RIGHT * 2.2));
    s.play(DrawBorderThenFill::new(sq).run_time(0.9))?;
    let pts: Vec<Vec3> = (0..5)
        .map(|i| {
            let t = i as f64 / 5.0 * 2.0 * PI;
            Vec3::new(t.cos(), t.sin(), 0.0) + LEFT * 2.2
        })
        .collect();
    let p = s.insert(Polygon::new(&pts).set_stroke(GREEN, 2.0));
    s.play(Uncreate::new(p).run_time(0.9))?;
    s.play(Uncreate::new(sq).run_time(0.7))?;
    s.play(Uncreate::new(c).run_time(0.7))?;
    s.wait(0.3)
}

// 10. FADE / GROW / SPIN
fn fade_grow(s: &mut Scene) -> Result<()> {
    let d = s.insert(Dot::new().set_fill(YELLOW, 1.0).shift(LEFT * 2.0));
    s.play(GrowFromCenter::new(d).run_time(0.7))?;
    let a = s.insert(Arrow::new(ORIGIN, RIGHT * 2.0).set_stroke(BLUE, 2.0));
    s.play(GrowArrow::new(a).run_time(0.7))?;
    let t = s.insert(Text::new("spin", &TextOptions { font_size: 36.0, ..Default::default() }).set_color(RED).shift(RIGHT * 2.0 + DOWN));
    s.play(SpinInFromNothing::new(t).run_time(0.8))?;
    s.play(FadeOut::new(d).run_time(0.7))?;
    s.play(FadeOut::new(a).run_time(0.4))?;
    s.play(FadeOut::new(t).run_time(0.4))?;
    s.wait(0.3)
}

// 11. GRAPHS (Axes + plot; dot follows the curve with an updater)
fn graphs(s: &mut Scene) -> Result<()> {
    let axes = Axes::new((-3.0, 3.0), (-1.0, 6.0), &AxesOptions::default());
    let axes_id = s.insert(axes.mo.clone());
    s.play(Create::new(axes_id).run_time(0.8))?;
    let curve = axes.plot(|x| x * x, Some((-3.0, 3.0)), 64, RED, 2.0);
    let curve_id = s.insert(curve.mo.clone());
    s.play(Create::new(curve_id).run_time(1.0))?;
    // Dot follows the parabola (ValueTracker + updater = manim ValueTracker).
    let tracker = ValueTracker::new(-2.5);
    let track = tracker.handle();
    let dot = s.insert(Dot::new().set_fill(YELLOW, 1.0));
    s.add_updater(dot, {
        let axes = axes.clone();
        let track = std::sync::Arc::clone(&track);
        move |tree, _| {
            let v = *track.read().expect("tracker");
            let id = tree.family(dot)[0];
            tree.move_to(id, axes.coords_to_point(v, v * v), ORIGIN, Vec3::new(1.0, 1.0, 0.0));
        }
    });
    s.add_updater(dot, {
        let track = std::sync::Arc::clone(&track);
        move |_, dt| *track.write().expect("tracker") += 5.0 / 1.2 * dt
    });
    s.play(FadeIn::new(dot).run_time(0.2).suspend_mobject_updating(false))?;
    s.wait(1.2)
}

// 12. OBJECTS / GROUPS
fn objects(s: &mut Scene) -> Result<()> {
    let r1 = Text::new("first row", &TextOptions { font_size: 32.0, ..Default::default() }).set_color(BLUE);
    let r2 = Text::new("second row", &TextOptions { font_size: 32.0, ..Default::default() }).set_color(RED);
    let rows = Mobject::group(vec![r1, r2]).arrange(DOWN, 0.5);
    let rows_ref = rows.clone();
    let brace = Brace::new(&rows_ref);
    let dot = LabeledDot::with_text("L", None, SMALL_BUFF, &TextOptions::default()).shift(RIGHT * 2.0);
    let rows_id = s.insert(rows);
    let brace_id = s.insert(brace);
    let dot_id = s.insert(dot);
    s.play(FadeIn::new(rows_id).run_time(0.5))?;
    s.play(GrowFromCenter::new(brace_id).run_time(0.4))?;
    s.play(FadeIn::new(dot_id).run_time(0.3))?;
    s.wait(0.6)
}

// 13. OUTPUT (rendered separately in each format by run_format)
fn output(s: &mut Scene) -> Result<()> {
    let c = s.insert(Circle::new().set_stroke(BLUE, 2.0).scale(0.8));
    s.play(Create::new(c).run_time(1.0))?;
    s.play(FadeOut::new(c).run_time(0.5))?;
    Ok(())
}

// ---------------------------------------------------------------------------

type SceneFn = fn(&mut Scene) -> Result<()>;

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_else(|| "Letters".into());
    let table: &[(&str, SceneFn)] = &[
        ("Letters", letters),
        ("Numbers", numbers),
        ("Math", math),
        ("ShapesBasic", shapes_basic),
        ("ShapesArrows", shapes_arrows),
        ("Colors", colors),
        ("Positioning", positioning),
        ("Transforms", transforms),
        ("Creation", creation),
        ("FadeGrow", fade_grow),
        ("Graphs", graphs),
        ("Objects", objects),
        ("Output", output),
    ];
    if arg == "All" {
        for (name, f) in table {
            if let Err(e) = run(name, *f) {
                eprintln!("{name} failed: {e:?}");
                std::process::exit(1);
            }
        }
        return;
    }
    let (_, f) = table.iter().find(|(n, _)| *n == arg).unwrap_or_else(|| panic!("unknown group {arg}"));
    if let Err(e) = run(arg.trim(), *f) {
        eprintln!("{arg} failed: {e:?}");
        std::process::exit(1);
    }
}

