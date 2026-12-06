//! Phase 7 minimal preview: updaters + ValueTracker driving a dot along a
//! number line and a spinning square. Run: `cargo run --example updaters_demo`

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::constants::{ORIGIN, UP};
use rnim_core::error::Result;
use rnim_core::rate_functions;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

fn build(scene: &mut Scene) -> Result<()> {
    let axis = scene.insert(Line::new(Vec3::new(-4.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0)));
    scene.play(Create::new(axis).run_time(0.6))?;

    let tracker = ValueTracker::new(0.0);
    let track = tracker.handle();
    let dot = scene.insert(Dot::new().set_fill(RED, 1.0));
    // The dot follows the tracker's value along the axis.
    scene.add_updater(dot, {
        let track = std::sync::Arc::clone(&track);
        move |tree, _dt| {
            let v = *track.read().expect("tracker");
            let id = tree.family(dot)[0];
            tree.move_to(id, Vec3::new(v, 0.0, 0.0), ORIGIN, Vec3::new(1.0, 1.0, 0.0));
        }
    });

    // The square spins forever.
    let t0 = Instant::now();
    let sq = scene.insert(Square::new().set_fill(BLUE, 0.6).shift(Vec3::new(0.0, 2.0, 0.0)));
    scene.add_updater(sq, {
        let t0 = AtomicU64::new(t0.elapsed().as_nanos() as u64);
        move |tree, dt| {
            let now = t0.fetch_add((dt * 1e9) as u64, Ordering::Relaxed);
            let t = now as f64 / 1e9;
            let id = tree.family(sq)[0];
            tree.rotate(id, rate_functions::linear(t % 4.0) * 0.5, UP, About::default());
        }
    });

    // Give updaters time to run: a slow fade of a companion dot.
    let ghost = scene.insert(Dot::new().set_fill(YELLOW, 1.0).move_to(Vec3::new(-4.0, -1.5, 0.0)));
    scene.play(FadeIn::new(ghost).run_time(3.0))?;
    // The tracker's value is driven by time in a separate updater.
    let t1 = Instant::now();
    scene.add_updater(dot, {
        let track = std::sync::Arc::clone(&track);
        let start = t1.elapsed().as_nanos() as u64;
        move |_, dt| {
            let now = start + (dt * 1e9) as u64;
            let t = now as f64 / 1e9;
            let mut v = track.write().expect("tracker");
            *v = (t * 0.8).sin() * 3.0;
        }
    });
    scene.play(FadeOut::new(ghost).run_time(3.0))?;
    Ok(())
}

fn main() -> Result<()> {
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
    build(&mut scene)?;
    let frame = scene.render_frame()?;
    let lit = frame.rgba.chunks_exact(4).filter(|p| p[0] as i32 + p[1] as i32 + p[2] as i32 > 24).count();
    println!("final frame: {} lit pixels (expect far from blank)", lit);
    assert!(lit > 500, "updater demo frame is blank");
    println!("updaters demo ok");
    Ok(())
}
