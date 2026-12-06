//! The graph of `y = x² + 2x + 55` in 3D (no real roots). The curve is a
//! thin ribbon mesh on a ground plane, with ambient camera rotation.
//! Run: `cargo run -p rnim --example quadratic_3d_demo -- -pql`

use rnim::prelude::*;
use rnim_core::error::Result;
use rnim_core::Vec3;
use rnim_mobject::{MobjectKind, Node};

const SX: f64 = 0.5;
const SY: f64 = 0.05;

fn f(x: f64) -> f64 {
    x * x + 2.0 * x + 55.0
}

/// A thin ribbon along a polyline (the 3D renderer draws triangles, not strokes).
fn ribbon(pts: &[Vec3], width: f64, color: ManimColor) -> Mobject {
    let mut m = Mobject::from_node(Node::new(MobjectKind::VMobject, "Ribbon"));
    m.tree.set_fill(m.root, Some(color), Some(1.0), false);
    m.tree.set_stroke(m.root, None, Some(0.0), None, false, false);
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let dir = (b - a).normalize();
        let n = Vec3::new(-dir.y, dir.x, 0.0) * (width / 2.0);
        let (q0, q1, q2, q3) = (a + n, a - n, b - n, b + n);
        m.tree.append_points(m.root, &[q0, q1, q2, q0, q2, q3]);
    }
    m
}

struct Quadratic3DDemo;

impl Construct for Quadratic3DDemo {
    fn construct(&self, scene: &mut Scene) -> Result<()> {
        scene.set_camera_orientation(&CameraOrientation::default());

        // Ground plane.
        let ground = Surface::new(
            |u, v| Vec3::new(-6.0 + 12.0 * u, 2.5 * v, 0.0),
            2,
            GREY_D,
        );
        scene.add(ground.set_fill(GREY_D, 0.35));

        // 3D axes (thin shaded boxes + tick dots).
        scene.add(ThreeDAxes::new(
            (-8.0, 6.0),
            (40.0, 112.0),
            (-2.0, 2.0),
            &AxesOptions {
                x_length: Some(7.0),
                y_length: Some(4.0),
                step: 2.0,
                ..Default::default()
            },
        ));

        // The parabola as a ribbon.
        let n = 160;
        let pts: Vec<Vec3> = (0..n)
            .map(|i| {
                let x = -8.0 + 14.0 * i as f64 / (n - 1) as f64;
                Vec3::new(x * SX, f(x) * SY, 0.0)
            })
            .collect();
        let curve = scene.insert(ribbon(&pts, 0.08, YELLOW));
        scene.play(Create::new(curve).run_time(1.8))?;

        // Vertex (-1, 54) as a small sphere.
        let vertex = scene.insert(
            Sphere::new(0.14, Vec3::new(-SX, 54.0 * SY, 0.0))
                .set_fill(RED, 1.0),
        );
        scene.play(GrowFromCenter::new(vertex).run_time(0.6))?;

        let title = Text::new(
            "y = x² + 2x + 55  (3D)",
            &TextOptions { font_size: 30.0, ..Default::default() },
        )
        .set_fill(YELLOW, 1.0);
        let tid = scene.add(title);
        scene.add_fixed_in_frame_mobjects([tid]);

        // Look from a lower angle, then spin slowly.
        scene.play(MoveCamera::new(CameraOrientation {
            phi: 0.7,
            theta: 0.8,
            distance: 13.0,
            ..Default::default()
        }).run_time(1.4))?;
        scene.begin_ambient_camera_rotation(0.35);
        scene.wait(2.5)?;
        scene.stop_ambient_camera_rotation();
        Ok(())
    }

    fn scene(&self, config: rnim_core::config::RenderConfig) -> Scene {
        ThreeDScene::new(config)
    }
}

rnim::main!(Quadratic3DDemo);
