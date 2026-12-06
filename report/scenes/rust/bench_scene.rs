//! Benchmark scene: `cargo run -p rnim --release --example bench_scene -- <quality> <n_dots> <seconds>`
//! Renders a fixed scene (title text + n dots + one transform) at the given
//! quality: low|medium|high|vertical.

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::error::Result;
use rnim_encode::{MovieWriter, OutputFormat, OutputLayout, WriterConfig};
use rnim_text::text::{Text, TextOptions};
use std::path::PathBuf;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let q = args.next().unwrap_or_else(|| "medium".into());
    let n: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(100);
    let secs: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(3.0);

    let (quality, w, h, fps, tag) = match q.as_str() {
        "low" => (Quality::Low, 854, 480, 15, "480p15"),
        "medium" => (Quality::Medium, 1280, 720, 30, "720p30"),
        "high" => (Quality::High, 1920, 1080, 60, "1080p60"),
        "vertical" => (Quality::Low, 480, 854, 15, "480p15v"),
        _ => panic!("unknown quality {q}"),
    };
    let mut config = RenderConfig::from_quality(quality);
    if q == "vertical" {
        config.pixel_width = w;
        config.pixel_height = h;
    }
    let _ = fps;

    let layout = OutputLayout {
        media_dir: PathBuf::from("report/bench"),
        module: "rust".into(),
        quality_dir: tag.into(),
        scene: format!("bench_{n}"),
    };
    let cfg = WriterConfig {
        layout,
        format: OutputFormat::Mp4,
        fps,
        width: w,
        height: h,
        transparent: false,
        caching: false,
        save_sections: false,
        output_name: None,
        encoding_quality: rnim_encode::EncodingQuality::High,
    };
    let writer = MovieWriter::new(cfg)?;
    let mut scene = Scene::new(config);
    scene.set_sink(Box::new(writer));

    let title = scene.insert(Text::new("Benchmark", &TextOptions::default()).to_edge_buff(UP, 0.5));
    scene.play(FadeIn::new(title).run_time(0.5))?;
    let dots: Vec<Mobject> = (0..n)
        .map(|i| {
            let a = i as f64 / n.max(1) as f64 * 2.0 * PI;
            Dot::new()
                .set_fill(WHITE, 1.0)
                .scale(0.3)
                .move_to(Vec3::new(3.0 * a.cos(), 3.0 * a.sin(), 0.0))
        })
        .collect();
    let ring = scene.insert(Mobject::group(dots));
    scene.play(Create::new(ring).run_time(secs * 0.6))?;
    let sq = scene.insert(Square::new().set_stroke(RED, 2.0).scale(1.5));
    scene.play(Transform::new(ring, sq).run_time(secs * 0.4))?;

    let mut sink = scene.take_sink().expect("sink");
    let w = sink.as_any_mut().and_then(|a| a.downcast_mut::<MovieWriter>()).expect("writer");
    match w.finish(scene.timeline())? {
        Some(p) => println!("{}", p.display()),
        None => println!("no output"),
    }
    Ok(())
}
