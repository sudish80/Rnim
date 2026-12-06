//! ThreeDScene-lite demo: solids, camera orientation, camera moves, ambient
//! rotation and a fixed-in-frame 2D overlay. Run:
//! `cargo run -p rnim --example three_d_scene -- -pql`

use rnim::prelude::*;
use rnim_core::config::RenderConfig;
use rnim_core::constants::{OUT, RIGHT};
use rnim_core::error::Result;
use rnim_core::Vec3;

fn build(scene: &mut Scene) -> Result<()> {
    scene.set_camera_orientation(&CameraOrientation::default());

    let sphere = scene.insert(Sphere::new(1.0, Vec3::new(-2.0, 0.0, 0.0)));
    let cube = scene.insert(Cube::new(1.4, Vec3::new(0.2, -0.8, 0.0)));
    let torus = scene.insert(Torus::new(1.2, 0.45, Vec3::new(2.4, 0.0, 0.0)));

    scene.play(AnimationGroup::new(vec![
        Box::new(Create::new(sphere).run_time(1.0)),
        Box::new(Create::new(cube).run_time(1.0)),
        Box::new(Create::new(torus).run_time(1.0)),
    ]))?;

    // Orbit the camera to a lower angle.
    let low = CameraOrientation {
        phi: 1.1,
        theta: 0.6,
        distance: 9.0,
        ..Default::default()
    };
    scene.play(MoveCamera::new(low).run_time(2.0))?;

    // Ambient rotation: the whole scene turns slowly.
    scene.begin_ambient_camera_rotation(0.25);
    scene.wait(2.0)?;
    scene.stop_ambient_camera_rotation();

    // A 2D label pinned to the frame.
    let title = Text::new(
        "ThreeDScene-lite",
        &TextOptions { font_size: 36.0, ..Default::default() },
    )
    .to_edge(OUT)
    .set_fill(YELLOW, 1.0);
    let tid = scene.add(title);
    scene.add_fixed_in_frame_mobjects([tid]);

    let tip = Text::new("camera orbit", &TextOptions { font_size: 24.0, ..Default::default() })
        .next_to_point(Vec3::ZERO, RIGHT, 2.5);
    let t2 = scene.add(tip);
    scene.add_fixed_in_frame_mobjects([t2]);

    scene.wait(1.0)?;
    Ok(())
}

struct ThreeDDemo;

impl Construct for ThreeDDemo {
    fn construct(&self, scene: &mut Scene) -> Result<()> {
        build(scene)
    }

    fn scene(&self, config: RenderConfig) -> Scene {
        ThreeDScene::new(config)
    }
}

rnim::main!(ThreeDDemo);
