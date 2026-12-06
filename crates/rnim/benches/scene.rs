//! Render benchmarks (criterion). Targets from the v1.0 acceptance criteria:
//! startup < 10 ms, 720p30 54-frame render <= 5 s on the reference machine.
//! Run: `cargo bench -p rnim`
#![allow(missing_docs)] // criterion_group! generates undocumented items

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};

/// 54 renders of a static 720p30 scene (acceptance target <= 5 s).
fn scene_720p30_54_frames(c: &mut Criterion) {
    c.bench_function("render_720p30_54_frames", |b| {
        b.iter(|| {
            let mut scene = Scene::new(RenderConfig {
                pixel_width: 1280,
                pixel_height: 720,
                frame_rate: 30,
                ..RenderConfig::from_quality(Quality::Medium)
            });
            scene.add(Square::new().set_fill(PINK, 0.5).shift(Vec3::new(-1.0, 0.0, 0.0)));
            scene.add(Circle::new().set_fill(BLUE, 0.5).shift(Vec3::new(1.0, 0.0, 0.0)));
            scene.add(Text::new("bench", &TextOptions::default()));
            for _ in 0..54 {
                black_box(scene.render_frame().unwrap());
            }
        })
    });
}

/// Scene construction + first 480p15 frame (acceptance target < 10 ms).
fn startup_first_frame(c: &mut Criterion) {
    c.bench_function("startup_scene_new_plus_frame", |b| {
        b.iter(|| {
            let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
            scene.add(Circle::new().set_fill(YELLOW, 1.0));
            black_box(scene.render_frame().unwrap());
        })
    });
}

criterion_group!(benches, scene_720p30_54_frames, startup_first_frame);
criterion_main!(benches);
