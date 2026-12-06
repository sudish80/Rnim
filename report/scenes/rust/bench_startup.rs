//! Startup benchmark: construct a scene, insert one mobject, render one frame
//! to memory, exit. `cargo run -p rnim --release --example bench_startup`

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::error::Result;

fn main() -> Result<()> {
    let scene_cfg = RenderConfig::from_quality(Quality::Medium);
    let mut scene = Scene::new(scene_cfg);
    let _id = scene.insert(Circle::new());
    let _frame = scene.render_frame()?;
    Ok(())
}
