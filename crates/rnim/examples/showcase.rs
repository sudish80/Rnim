//! rnim showcase video: colors, alphabet, numbers, greek, chemistry ring,
//! shapes, graphs, charts, and animations. Rendered to /tmp/opencode/showcase.mp4.

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::constants::{ORIGIN, TAU};
use rnim_core::error::Result;
use rnim_encode::{MovieWriter, OutputFormat, OutputLayout, WriterConfig};
use std::path::PathBuf;
use std::time::Instant;

fn section_title(scene: &mut Scene, text: &str) -> Result<MobjectId> {
    let t = scene.insert(
        Text::new(text, &TextOptions { font_size: 56.0, ..Default::default() })
            .set_color(YELLOW),
    );
    scene.play(FadeIn::new(t).run_time(0.6))?;
    scene.wait(0.7)?;
    scene.play(FadeOut::new(t).run_time(0.5))?;
    Ok(t)
}

fn swatch_row(scene: &mut Scene, colors: &[ManimColor], names: &[&str], y: f64) -> Result<Vec<MobjectId>> {
    let n = colors.len() as f64;
    let mut ids: Vec<MobjectId> = Vec::new();
    for (i, (c, name)) in colors.iter().zip(names.iter()).enumerate() {
        let x = (i as f64 - (n - 1.0) / 2.0) * 1.15;
        let box_ = scene.insert(
            Square::with_side(0.7)
                .set_fill(*c, 0.9)
                .set_stroke(WHITE, 2.0)
                .move_to(Vec3::new(x, y, 0.0)),
        );
        let label = scene.insert(
            Text::new(name, &TextOptions { font_size: 16.0, ..Default::default() })
                .move_to(Vec3::new(x, y - 0.55, 0.0)),
        );
        ids.push(box_);
        ids.push(label);
        scene.play(AnimationGroup::new(vec![
            Box::new(FadeIn::new(box_).run_time(0.25)),
            Box::new(FadeIn::new(label).run_time(0.25)),
        ]))?;
    }
    Ok(ids)
}

fn build(scene: &mut Scene) -> Result<()> {
    scene.wait(0.3)?;

    // ---------------- Title ----------------
    let title = scene.insert(
        Text::new("rnim Showcase", &TextOptions { font_size: 72.0, ..Default::default() })
            .set_color(BLUE),
    );
    scene.play(FadeIn::new(title).run_time(1.0))?;
    scene.wait(0.8)?;
    scene.play(FadeOut::new(title).run_time(0.6))?;

    // ---------------- Colors ----------------
    section_title(scene, "Colors")?;
    let swatch_ids = swatch_row(
        scene,
        &[
            RED, BLUE, GREEN, YELLOW, ORANGE, PURPLE, PINK, TEAL, GOLD, MAROON, GRAY, WHITE,
        ],
        &[
            "RED", "BLUE", "GREEN", "YELLOW", "ORANGE", "PURPLE", "PINK", "TEAL", "GOLD",
            "MAROON", "GRAY", "WHITE",
        ],
        1.2,
    )?;
    scene.wait(0.5)?;
    for id in swatch_ids {
        scene.play(FadeOut::new(id).run_time(0.1))?;
    }
    scene.wait(0.2)?;

    // ---------------- Alphabet ----------------
    section_title(scene, "Alphabet")?;
    let caps: Vec<String> = (b'A'..=b'Z').map(|b| b as char).map(|c| c.to_string()).collect();
    let lows: Vec<String> = (b'a'..=b'z').map(|b| b as char).map(|c| c.to_string()).collect();
    let caps_text = caps.join(" ");
    let lows_text = lows.join(" ");
    let t1 = scene.insert(
        Text::new(&caps_text, &TextOptions { font_size: 40.0, ..Default::default() })
            .set_color(GREEN),
    );
    scene.play(FadeIn::new(t1).run_time(0.8))?;
    scene.wait(0.6)?;
    scene.play(FadeOut::new(t1).run_time(0.5))?;
    let t2 = scene.insert(
        Text::new(&lows_text, &TextOptions { font_size: 40.0, ..Default::default() })
            .set_color(GREEN),
    );
    scene.play(FadeIn::new(t2).run_time(0.8))?;
    scene.wait(0.6)?;
    scene.play(FadeOut::new(t2).run_time(0.5))?;

    // ---------------- Numbers ----------------
    section_title(scene, "Numbers")?;
    let nums: Vec<String> = (0..=9).map(|i| i.to_string()).collect();
    let t3 = scene.insert(
        Text::new(&nums.join("  "), &TextOptions { font_size: 50.0, ..Default::default() })
            .set_color(ORANGE),
    );
    scene.play(FadeIn::new(t3).run_time(0.8))?;
    scene.wait(0.6)?;
    scene.play(FadeOut::new(t3).run_time(0.5))?;
    let t4 = scene.insert(
        MathTex::new(
            &[
                r"\pi \approx 3.14159",
                r"e \approx 2.71828",
                r"\sqrt{2} \approx 1.41421",
            ],
            &MathTexOptions::default(),
        )
        .unwrap()
        .set_color(ORANGE),
    );
    scene.play(FadeIn::new(t4).run_time(0.8))?;
    scene.wait(0.8)?;
    scene.play(FadeOut::new(t4).run_time(0.5))?;

    // ---------------- Greek alphabet ----------------
    section_title(scene, "Greek Alphabet")?;
    let greek = "α β γ δ ε ζ η θ ι κ λ μ ν ξ ο π ρ σ τ υ φ χ ψ ω";
    let t5 = scene.insert(
        Text::new(greek, &TextOptions { font_size: 44.0, ..Default::default() })
            .set_color(PURPLE),
    );
    scene.play(FadeIn::new(t5).run_time(0.8))?;
    scene.wait(0.8)?;
    scene.play(FadeOut::new(t5).run_time(0.5))?;
    let caps_greek = "Α Β Γ Δ Ε Ζ Η Θ Ι Κ Λ Μ Ν Ξ Ο Ρ Σ Τ Υ Φ Χ Ψ Ω";
    let t6 = scene.insert(
        Text::new(caps_greek, &TextOptions { font_size: 44.0, ..Default::default() })
            .set_color(PURPLE),
    );
    scene.play(FadeIn::new(t6).run_time(0.8))?;
    scene.wait(0.8)?;
    scene.play(FadeOut::new(t6).run_time(0.5))?;

    // ---------------- Chemistry ring (benzene) ----------------
    section_title(scene, "Chemistry Ring")?;
    let ring = scene.insert(
        RegularPolygon::new(6)
            .set_fill(YELLOW, 0.15)
            .set_stroke(YELLOW, 3.0)
            .scale(1.6),
    );
    let center = scene.insert(Circle::new().set_fill(ORANGE, 0.35).set_stroke(ORANGE, 2.0).scale(0.5));
    // alternating double bonds as chords
    let bond1 = scene.insert(Line::new(Vec3::new(-1.38, 0.8, 0.0), Vec3::new(-0.69, 0.4, 0.0)).set_stroke(YELLOW, 4.0));
    let bond2 = scene.insert(Line::new(Vec3::new(0.69, 0.4, 0.0), Vec3::new(1.38, 0.8, 0.0)).set_stroke(YELLOW, 4.0));
    let bond3 = scene.insert(Line::new(Vec3::new(0.0, -1.6, 0.0), Vec3::new(0.69, -0.4, 0.0)).set_stroke(YELLOW, 4.0));
    scene.play(AnimationGroup::new(vec![
        Box::new(Create::new(ring).run_time(0.8)),
        Box::new(Create::new(center).run_time(0.8)),
        Box::new(Create::new(bond1).run_time(0.8)),
        Box::new(Create::new(bond2).run_time(0.8)),
        Box::new(Create::new(bond3).run_time(0.8)),
    ]))?;
    let h2o = scene.insert(
        MathTex::new(&["H_2O"], &MathTexOptions::default()).unwrap().set_color(TEAL).move_to(Vec3::new(0.0, -2.2, 0.0)),
    );
    let co2 = scene.insert(
        MathTex::new(&["CO_2"], &MathTexOptions::default()).unwrap().set_color(TEAL).move_to(Vec3::new(0.0, -2.9, 0.0)),
    );
    scene.play(FadeIn::new(h2o).run_time(0.5))?;
    scene.play(FadeIn::new(co2).run_time(0.5))?;
    scene.wait(0.8)?;
    scene.play(AnimationGroup::new(vec![
        Box::new(FadeOut::new(ring).run_time(0.5)),
        Box::new(FadeOut::new(center).run_time(0.5)),
        Box::new(FadeOut::new(bond1).run_time(0.5)),
        Box::new(FadeOut::new(bond2).run_time(0.5)),
        Box::new(FadeOut::new(bond3).run_time(0.5)),
        Box::new(FadeOut::new(h2o).run_time(0.5)),
        Box::new(FadeOut::new(co2).run_time(0.5)),
    ]))?;

    // ---------------- Shapes ----------------
    section_title(scene, "Shapes")?;
    let shapes: Vec<(MobjectId, MobjectId)> = vec![
        (
            scene.insert(Circle::new().set_fill(RED, 0.7).move_to(Vec3::new(-3.0, 1.0, 0.0))),
            scene.insert(Text::new("Circle", &TextOptions { font_size: 14.0, ..Default::default() }).move_to(Vec3::new(-3.0, 0.2, 0.0))),
        ),
        (
            scene.insert(Square::new().set_fill(BLUE, 0.7).move_to(Vec3::new(-1.0, 1.0, 0.0))),
            scene.insert(Text::new("Square", &TextOptions { font_size: 14.0, ..Default::default() }).move_to(Vec3::new(-1.0, 0.2, 0.0))),
        ),
        (
            scene.insert(Triangle::new().set_fill(GREEN, 0.7).move_to(Vec3::new(1.0, 1.0, 0.0))),
            scene.insert(Text::new("Triangle", &TextOptions { font_size: 14.0, ..Default::default() }).move_to(Vec3::new(1.0, 0.2, 0.0))),
        ),
        (
            scene.insert(Star::new(5).unwrap().set_fill(YELLOW, 0.8).move_to(Vec3::new(3.0, 1.0, 0.0))),
            scene.insert(Text::new("Star", &TextOptions { font_size: 14.0, ..Default::default() }).move_to(Vec3::new(3.0, 0.2, 0.0))),
        ),
        (
            scene.insert(Ellipse::new(1.2, 0.6).set_fill(ORANGE, 0.7).move_to(Vec3::new(-3.0, -1.0, 0.0))),
            scene.insert(Text::new("Ellipse", &TextOptions { font_size: 14.0, ..Default::default() }).move_to(Vec3::new(-3.0, -1.75, 0.0))),
        ),
        (
            scene.insert(RegularPolygon::new(6).set_fill(PURPLE, 0.7).move_to(Vec3::new(-1.0, -1.0, 0.0))),
            scene.insert(Text::new("Hexagon", &TextOptions { font_size: 14.0, ..Default::default() }).move_to(Vec3::new(-1.0, -1.75, 0.0))),
        ),
        (
            scene.insert(Annulus::new(0.3, 0.7).set_fill(PINK, 0.7).move_to(Vec3::new(1.0, -1.0, 0.0))),
            scene.insert(Text::new("Annulus", &TextOptions { font_size: 14.0, ..Default::default() }).move_to(Vec3::new(1.0, -1.75, 0.0))),
        ),
        (
            scene.insert(Sector::new(1.0, TAU / 3.0, 0.0).set_fill(TEAL, 0.8).move_to(Vec3::new(3.0, -1.0, 0.0))),
            scene.insert(Text::new("Sector", &TextOptions { font_size: 14.0, ..Default::default() }).move_to(Vec3::new(3.0, -1.75, 0.0))),
        ),
    ];
    for (id, label) in &shapes {
        scene.play(AnimationGroup::new(vec![
            Box::new(Create::new(*id).run_time(0.35)),
            Box::new(FadeIn::new(*label).run_time(0.35)),
        ]))?;
    }
    scene.wait(0.8)?;
    for (id, label) in shapes {
        scene.play(AnimationGroup::new(vec![
            Box::new(FadeOut::new(id).run_time(0.2)),
            Box::new(FadeOut::new(label).run_time(0.2)),
        ]))?;
    }
    scene.wait(0.3)?;

    // ---------------- Graphs ----------------
    section_title(scene, "Graphs")?;
    let axes = Axes::new((-4.0, 4.0), (-3.0, 3.0), &AxesOptions::default());
    let axes_id = scene.insert(axes.mo.clone());
    scene.play(Create::new(axes_id).run_time(1.0))?;
    let sin = axes.plot(|x| x.sin(), None, 200, YELLOW, 3.0);
    let quad = axes.plot(|x| x * x / 4.0, None, 200, PINK, 2.0);
    let sin_id = scene.insert(sin.mo.clone());
    let quad_id = scene.insert(quad.mo.clone());
    scene.play(AnimationGroup::new(vec![
        Box::new(Create::new(sin_id).run_time(1.2)),
        Box::new(Create::new(quad_id).run_time(1.2)),
    ]))?;
    let dot = scene.insert(Dot::new().set_fill(RED, 1.0));
    scene.add_updater(dot, {
        let axes = axes.clone();
        let t0 = Instant::now();
        move |tree, _dt| {
            let now = t0.elapsed().as_nanos();
            let t = now as f64 / 1e9;
            let x = -3.5 + (t * 0.9) % 7.0;
            let p = axes.coords_to_point(x, x.sin());
            let id = tree.family(dot)[0];
            tree.move_to(id, p, ORIGIN, Vec3::new(1.0, 1.0, 0.0));
        }
    });
    scene.wait(3.0)?;
    scene.play(AnimationGroup::new(vec![
        Box::new(FadeOut::new(axes_id).run_time(0.5)),
        Box::new(FadeOut::new(sin_id).run_time(0.5)),
        Box::new(FadeOut::new(quad_id).run_time(0.5)),
        Box::new(FadeOut::new(dot).run_time(0.5)),
    ]))?;

    // ---------------- Charts ----------------
    section_title(scene, "Charts")?;
    // Bar chart drawn manually with Rectangles.
    let values: Vec<f64> = vec![1.2, 2.5, 1.8, 3.1, 2.2, 2.9, 1.6];
    let labels = ["A", "B", "C", "D", "E", "F", "G"];
    let bar_colors = [RED, ORANGE, YELLOW, GREEN, TEAL, BLUE, PURPLE];
    let max_val = values.iter().copied().fold(0.0f64, f64::max);
    let mut chart_ids: Vec<MobjectId> = Vec::new();
    for (i, (&v, &l)) in values.iter().zip(labels.iter()).enumerate() {
        let x = (i as f64 - 3.0) * 0.85;
        let h = v / max_val * 2.2;
        let bar = scene.insert(
            Rectangle::new(0.6, h)
                .set_fill(bar_colors[i], 0.85)
                .set_stroke(WHITE, 1.0)
                .move_to(Vec3::new(x, -1.1 + h / 2.0, 0.0)),
        );
        let lab = scene.insert(
            Text::new(l, &TextOptions { font_size: 16.0, ..Default::default() })
                .move_to(Vec3::new(x, -1.35, 0.0)),
        );
        chart_ids.push(bar);
        chart_ids.push(lab);
        scene.play(AnimationGroup::new(vec![
            Box::new(GrowFromCenter::new(bar).run_time(0.3)),
            Box::new(FadeIn::new(lab).run_time(0.3)),
        ]))?;
    }
    let yaxis = scene.insert(Line::new(Vec3::new(-3.6, -1.1, 0.0), Vec3::new(-3.6, 1.3, 0.0)).set_stroke(WHITE, 2.0));
    let xaxis = scene.insert(Line::new(Vec3::new(-3.6, -1.1, 0.0), Vec3::new(2.4, -1.1, 0.0)).set_stroke(WHITE, 2.0));
    chart_ids.push(yaxis);
    chart_ids.push(xaxis);
    scene.play(AnimationGroup::new(vec![
        Box::new(Create::new(yaxis).run_time(0.4)),
        Box::new(Create::new(xaxis).run_time(0.4)),
    ]))?;
    scene.wait(1.0)?;
    for id in chart_ids {
        scene.play(FadeOut::new(id).run_time(0.15))?;
    }

    // ---------------- Animations ----------------
    section_title(scene, "Animations")?;
    let sq = scene.insert(Square::new().set_fill(BLUE, 0.6).move_to(Vec3::new(-2.5, 0.0, 0.0)));
    let circ = scene.insert(Circle::new().set_fill(RED, 0.6).move_to(Vec3::new(2.5, 0.0, 0.0)));
    scene.play(AnimationGroup::new(vec![
        Box::new(FadeIn::new(sq).run_time(0.5)),
        Box::new(FadeIn::new(circ).run_time(0.5)),
    ]))?;
    scene.play(Transform::new(sq, circ).run_time(1.0))?;
    scene.play(FadeOut::new(circ).run_time(0.5))?;
    let arrow = scene.insert(Arrow::new(Vec3::new(-2.0, -1.0, 0.0), Vec3::new(2.0, -1.0, 0.0)).set_fill(GREEN, 1.0));
    scene.play(GrowArrow::new(arrow).run_time(0.8))?;
    scene.wait(0.4)?;
    scene.play(FadeOut::new(arrow).run_time(0.5))?;

    // ---------------- Outro ----------------
    let thanks = scene.insert(
        Text::new("The End", &TextOptions { font_size: 64.0, ..Default::default() })
            .set_color(YELLOW),
    );
    scene.play(FadeIn::new(thanks).run_time(0.8))?;
    scene.wait(1.0)?;
    Ok(())
}

fn main() -> Result<()> {
    let layout = OutputLayout {
        media_dir: PathBuf::from("/tmp/opencode"),
        module: "showcase".into(),
        quality_dir: "720p30".into(),
        scene: "showcase".into(),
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
    let w = sink
        .as_any_mut()
        .and_then(|a| a.downcast_mut::<MovieWriter>())
        .expect("writer");
    match w.finish(scene.timeline())? {
        Some(path) => println!("showcase video written to {}", path.display()),
        None => println!("no video produced"),
    }
    Ok(())
}
