//! ∫₀¹ sec³(x) dx — derivation video with graphs, area, Riemann rectangles
//! and the exact value, rendered by rnim to `/tmp/opencode/integration/`.

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::constants::{DOWN, RIGHT};
use rnim_core::error::Result;
use rnim_encode::{MovieWriter, OutputFormat, OutputLayout, WriterConfig};
use std::path::PathBuf;

// Graph geometry (frame is 14.2 x 8 units): x ∈ [-0.4, 1.4] -> [-6.8, 6.8],
// y ∈ [0, 7] -> [-2.4, 3.4].
const X0: f64 = -6.8;
const MX: f64 = 13.6 / 1.8;
const Y0: f64 = -2.4;
const MY: f64 = 5.8 / 7.0;

fn px(u: f64) -> f64 {
    X0 + (u + 0.4) * MX
}
fn py(v: f64) -> f64 {
    Y0 + v * MY
}

fn sec3(x: f64) -> f64 {
    let c = x.cos();
    1.0 / (c * c * c)
}

fn curve_points() -> Vec<Vec3> {
    (0..220)
        .map(|i| {
            let u = -0.4 + i as f64 * 1.8 / 219.0;
            Vec3::new(px(u), py(sec3(u)), 0.0)
        })
        .collect()
}

fn axes(scene: &mut Scene) -> Vec<MobjectId> {
    let mut ids = Vec::new();
    let xaxis = scene.insert(Line::new(Vec3::new(-6.9, Y0, 0.0), Vec3::new(6.9, Y0, 0.0)));
    let yaxis = scene.insert(Line::new(Vec3::new(X0, -3.2, 0.0), Vec3::new(X0, 3.8, 0.0)));
    ids.push(xaxis);
    ids.push(yaxis);
    for i in 0..=6 {
        let u = i as f64 * 0.25;
        let t = scene.insert(Line::new(Vec3::new(px(u), Y0 - 0.12, 0.0), Vec3::new(px(u), Y0 + 0.12, 0.0)));
        let l = scene.insert(Text::new(&format!("{u}"), &TextOptions { font_size: 14.0, ..Default::default() })
            .next_to_point(Vec3::new(px(u), Y0 - 0.22, 0.0), DOWN, 0.0));
        ids.push(t);
        ids.push(l);
    }
    for i in 1..=6 {
        let v = i as f64;
        let t = scene.insert(Line::new(Vec3::new(X0 - 0.1, py(v), 0.0), Vec3::new(X0 + 0.1, py(v), 0.0)));
        let l = scene.insert(Text::new(&format!("{i}"), &TextOptions { font_size: 14.0, ..Default::default() })
            .next_to_point(Vec3::new(X0 - 0.35, py(v), 0.0), RIGHT, 0.0));
        ids.push(t);
        ids.push(l);
    }
    ids
}

fn area_polygon() -> Mobject {
    let mut pts = vec![Vec3::new(px(0.0), Y0, 0.0)];
    for i in 0..=140 {
        let u = i as f64 / 140.0;
        pts.push(Vec3::new(px(u), py(sec3(u)), 0.0));
    }
    pts.push(Vec3::new(px(1.0), Y0, 0.0));
    Polygon::new(&pts)
}

fn riemann_rect(scene: &mut Scene, k: usize, n: usize) -> MobjectId {
    let w = 1.0 / n as f64;
    let mid = (k as f64 + 0.5) * w;
    let r = Rectangle::new(w * MX, sec3(mid) * MY)
        .set_fill(GREEN, 0.55)
        .set_stroke(WHITE, 0.6)
        .move_to(Vec3::new(px(mid), Y0 + sec3(mid) * MY / 2.0, 0.0));
    scene.insert(r)
}

fn eq(src: &str, size: f64) -> Mobject {
    MathTex::new(&[src], &MathTexOptions { tex: TexOptions { font_size: size, ..Default::default() } }).unwrap()
}

fn build(scene: &mut Scene) -> Result<()> {
    scene.wait(0.3)?;

    // Title.
    let title = scene.insert(eq(r"\int_0^1 \sec^3 x\,dx", 40.0).set_color(YELLOW));
    scene.play(FadeIn::new(title).run_time(0.8))?;

    // Axes and the curve.
    let mut axis_ids = axes(scene);
    let anims: Vec<Box<dyn Animation>> = axis_ids.drain(..).map(|id| Box::new(Create::new(id).run_time(0.2)) as Box<dyn Animation>).collect();
    scene.play(LaggedStart::new(anims).run_time(1.4))?;

    let curve = scene.insert(Polygon::new(&curve_points()).set_stroke(YELLOW, 3.0));
    scene.play(Create::new(curve).run_time(1.2))?;

    // Vertical bounds x = 0 and x = 1.
    let v0 = scene.insert(DashedLine::new(Vec3::new(px(0.0), Y0, 0.0), Vec3::new(px(0.0), py(7.0), 0.0)).set_stroke(GREY_B, 1.0));
    let v1 = scene.insert(DashedLine::new(Vec3::new(px(1.0), Y0, 0.0), Vec3::new(px(1.0), py(7.0), 0.0)).set_stroke(GREY_B, 1.0));
    scene.play(AnimationGroup::new(vec![
        Box::new(Create::new(v0).run_time(0.5)),
        Box::new(Create::new(v1).run_time(0.5)),
    ]))?;

    // Point at x = 1, y = sec^3(1).
    let top = py(sec3(1.0));
    let dot = scene.insert(Dot::new().set_fill(RED, 1.0).move_to(Vec3::new(px(1.0), top, 0.0)));
    let lab = scene.insert(Text::new("sec³(1)", &TextOptions { font_size: 14.0, ..Default::default() })
        .next_to_point(Vec3::new(px(1.0), top, 0.0), rnim_core::constants::UP, 0.05));
    scene.play(AnimationGroup::new(vec![
        Box::new(GrowFromCenter::new(dot).run_time(0.5)),
        Box::new(FadeIn::new(lab).run_time(0.5)),
    ]))?;

    // Area under the curve between 0 and 1.
    let area = scene.insert(area_polygon().set_fill(BLUE, 0.45).set_stroke(WHITE, 0.0));
    scene.play(FadeIn::new(area).run_time(0.9))?;

    // Riemann rectangles.
    let mut rects: Vec<Box<dyn Animation>> = (0..8).map(|k| {
        let id = riemann_rect(scene, k, 8);
        Box::new(FadeIn::new(id).run_time(0.25)) as Box<dyn Animation>
    }).collect();
    rects.push(Box::new(FadeIn::new(scene.insert(eq(r"\sum_{i=1}^{8} \sec^3(x_i)\,\Delta x \approx 2.05", 14.0).move_to(Vec3::new(0.0, -3.6, 0.0)))).run_time(0.4)) as Box<dyn Animation>);
    scene.play(LaggedStart::new(rects).run_time(2.2))?;

    // Derivation rows appear step by step.
    let rows = [
        r"\text{by parts: } u=\sec x,\ dv=\sec^2 x\,dx \Rightarrow v=\tan x",
        r"I=\sec x\tan x-\int \sec x\tan^2 x\,dx",
        r"\tan^2 x=\sec^2 x-1 \qquad\Rightarrow\qquad 2I=\sec x\tan x+\ln|\sec x+\tan x|+C",
        r"I=\tfrac12\bigl(\sec x\tan x+\ln|\sec x+\tan x|\bigr)+C",
    ];
    // Place rows below the graph, left-aligned.
    let mut y = -1.0;
    let mut row_anims: Vec<Box<dyn Animation>> = Vec::new();
    for row in rows {
        let m = eq(row, 15.0).move_to(Vec3::new(0.2, y, 0.0));
        let id = scene.insert(m);
        row_anims.push(Box::new(FadeIn::new(id).run_time(0.5)) as Box<dyn Animation>);
        y -= 0.55;
    }
    scene.play(LaggedStart::new(row_anims).run_time(2.6))?;

    // Final exact evaluation.
    let final_txt = eq(
        r"\int_0^1 \sec^3 x\,dx=\tfrac12(\sec 1\,\tan 1+\ln(\sec 1+\tan 1))\approx 2.05433",
        17.0,
    ).set_color(GREEN).move_to(Vec3::new(0.0, -3.8, 0.0));
    let final_id = scene.insert(final_txt);
    scene.play(FadeIn::new(final_id).run_time(0.8))?;
    scene.wait(1.6)?;

    scene.play(FadeOut::new(final_id).run_time(0.4))?;
    Ok(())
}

fn main() -> Result<()> {
    let dir = PathBuf::from("/tmp/opencode/integration");
    std::fs::create_dir_all(&dir)?;
    let layout = OutputLayout { media_dir: dir.clone(), module: "integration".into(), quality_dir: "720p30".into(), scene: "sec_cubed".into() };
    let writer = MovieWriter::new(WriterConfig {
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
    })?;
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Medium));
    scene.set_sink(Box::new(writer));
    build(&mut scene)?;
    let mut sink = scene.take_sink().expect("sink");
    let w = sink.as_any_mut().and_then(|a| a.downcast_mut::<MovieWriter>()).expect("writer");
    match w.finish(scene.timeline())? {
        Some(path) => println!("video written to {}", path.display()),
        None => println!("no video produced"),
    }
    Ok(())
}
