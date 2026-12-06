//! The graph of `y = x² + 2x + 55` (no real roots: discriminant 4 - 220 < 0).
//! Run: `cargo run -p rnim --example quadratic_demo -- -pql`

use rnim::prelude::*;
use rnim_core::constants::UP;
use rnim_core::error::Result;

struct QuadraticDemo;

impl Construct for QuadraticDemo {
    fn construct(&self, scene: &mut Scene) -> Result<()> {
        let axes = Axes::new(
            (-8.0, 6.0),
            (40.0, 112.0),
            &AxesOptions {
                x_length: Some(12.0),
                y_length: Some(5.5),
                step: 2.0,
                ..Default::default()
            },
        );
        let ax_id = scene.insert(AxisLabels::with_axes(
            &axes,
            &TextOptions { font_size: 14.0, ..Default::default() },
            0.1,
        ));
        scene.play(Create::new(ax_id).run_time(0.8))?;

        let f = |x: f64| x * x + 2.0 * x + 55.0;
        let graph = scene.insert(axes.plot(f, None, 200, YELLOW, 3.0).mo);
        scene.play(Create::new(graph).run_time(1.6))?;

        // The vertex at (-1, 54).
        let vertex = scene.insert(Dot::new()
            .set_fill(RED, 1.0)
            .move_to(axes.c2p(-1.0, 54.0)));
        scene.play(GrowFromCenter::new(vertex).run_time(0.5))?;

        let title = Text::new(
            "y = x² + 2x + 55",
            &TextOptions { font_size: 34.0, ..Default::default() },
        )
        .next_to_point(axes.c2p(1.0, 100.0), UP, 0.3);
        scene.add(title);
        scene.wait(1.5)?;
        Ok(())
    }
}

rnim::main!(QuadraticDemo);
