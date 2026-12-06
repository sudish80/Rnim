//! Demo video: a short rnim scene exercising math, transforms, a number line
//! and a moving dot, rendered to `/tmp/opencode/demo.mp4` (720p30) and a
//! transparent WebM.

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};

use rnim_core::error::Result;
use rnim_encode::{MovieWriter, OutputFormat, OutputLayout, WriterConfig};
use std::path::PathBuf;

fn build(scene: &mut Scene) -> Result<()> {
    scene.wait(0.3)?;

    let eq = scene.insert(MathTex::new(&[r"E = mc^2"], &MathTexOptions::default()).unwrap().set_color(YELLOW));
    scene.play(FadeIn::new(eq).run_time(1.0))?;

    let c = scene.insert(Circle::new().set_fill(BLUE, 0.6));
    scene.play(Transform::new(eq, c).run_time(1.0))?;

    let sq = scene.insert(Square::new().set_fill_gradient(&[RED, ORANGE, YELLOW]));
    scene.play(ReplacementTransform::new(c, sq).run_time(1.0))?;

    // Number line with ticks/labels growing in, then a dot travelling along it.
    let axis = scene.insert(Line::new(Vec3::new(-4.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0)));
    scene.play(Create::new(axis).run_time(0.8))?;
    let mut ticks = Vec::new();
    for i in -4..=4 {
        let x = i as f64;
        let t = scene.insert(Line::new(Vec3::new(x, -0.12, 0.0), Vec3::new(x, 0.12, 0.0)));
        let l = scene.insert(Text::new(&format!("{i}"), &TextOptions { font_size: 18.0, ..Default::default() })
            .next_to_point(Vec3::new(x, -0.3, 0.0), rnim_core::constants::DOWN, 0.0));
        ticks.push(Box::new(FadeIn::new(t).run_time(0.2)) as Box<dyn Animation>);
        ticks.push(Box::new(FadeIn::new(l).run_time(0.2)) as Box<dyn Animation>);
    }
    scene.play(LaggedStart::new(ticks).run_time(1.5))?;

    let dot = scene.insert(Dot::new().set_fill(RED, 1.0));
    scene.play(MoveAlongPath::new(dot, axis).rate_func(rnim_core::rate_functions::ease_in_out_sine).run_time(1.6))?;

    scene.play(FadeOut::new(sq).run_time(0.6))?;
    let thanks = scene.insert(Text::new("Thanks for watching!", &TextOptions { font_size: 48.0, ..Default::default() }));
    scene.play(FadeIn::new(thanks).run_time(0.8))?;
    scene.wait(0.5)
}

fn main() -> Result<()> {
    let layout = OutputLayout {
        media_dir: PathBuf::from("/tmp/opencode"),
        module: "demo".into(),
        quality_dir: "720p30".into(),
        scene: "demo".into(),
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
        Some(path) => println!("demo video written to {}", path.display()),
        None => println!("no video produced"),
    }
    // WebM transparent variant.
    let layout = OutputLayout {
        media_dir: PathBuf::from("/tmp/opencode"),
        module: "demo".into(),
        quality_dir: "720p30".into(),
        scene: "demo_transparent".into(),
    };
    let cfg = WriterConfig {
        layout,
        format: OutputFormat::WebM,
        fps: 30,
        width: 1280,
        height: 720,
        transparent: true,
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
    if let Some(path) = w.finish(scene.timeline())? {
        println!("transparent demo written to {}", path.display());
    }
    Ok(())
}
