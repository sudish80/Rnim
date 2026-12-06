//! Graphing demo: Axes + FunctionGraph + NumberPlane with a dot following the
//! graph. Run: `cargo run --example graphs_demo`

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::constants::RIGHT;
use rnim_core::error::Result;
use rnim_core::rate_functions;
use std::time::Instant;

fn build(scene: &mut Scene) -> Result<()> {
    let axes = Axes::new((-4.0, 4.0), (-3.0, 3.0), &AxesOptions::default());
    let ax_id = scene.insert(AxisLabels::with_axes(
        &axes,
        &TextOptions { font_size: 18.0, ..Default::default() },
        0.1,
    ));
    scene.play(Create::new(ax_id).run_time(1.0))?;

    // y = sin(x) and y = x^2/4.
    let sin = axes.plot(|x| x.sin(), None, 200, YELLOW, 3.0);
    let sin_id = scene.insert(sin.mo.clone());
    scene.play(Create::new(sin_id).run_time(1.2))?;
    let quad = axes.plot(|x| x * x / 4.0, None, 200, PINK, 2.0);
    let quad_id = scene.insert(quad.mo.clone());
    scene.play(Create::new(quad_id).run_time(1.2))?;

    // Axis name labels.
    let xl = Text::new("x", &TextOptions { font_size: 20.0, ..Default::default() })
        .next_to_point(axes.c2p(3.8, 0.0), RIGHT, 0.1);
    let yl = Text::new("y", &TextOptions { font_size: 20.0, ..Default::default() })
        .next_to_point(axes.c2p(0.0, 2.8), rnim_core::constants::UP, 0.1);
    scene.add(Mobject::group(vec![xl, yl]));

    // A dot riding the sine curve.
    let dot = scene.insert(Dot::new().set_fill(RED, 1.0));
    let t0 = Instant::now();
    scene.add_updater(dot, {
        let axes = axes.clone();
        let start = t0.elapsed().as_nanos() as u64;
        move |tree, dt| {
            let now = start + (dt * 1e9) as u64;
            let t = now as f64 / 1e9;
            let x = -3.0 + (t * 0.6) % 6.0;
            let p = axes.coords_to_point(x, x.sin());
            let id = tree.family(dot)[0];
            tree.move_to(id, p, rnim_core::constants::ORIGIN, rnim_core::Vec3::new(1.0, 1.0, 0.0));
        }
    });

    // NumberPlane background (second scene element).
    let plane = NumberPlane::new((-3.0, 3.0), (-2.0, 2.0), &AxesOptions { include_ticks: false, ..Default::default() });
    let plane_id = scene.insert(plane.mo.clone());
    scene.play(FadeIn::new(plane_id).rate_func(rate_functions::ease_in_out_sine).run_time(1.0))?;

    scene.play(AnimationGroup::new(vec![
        Box::new(GrowFromCenter::new(dot).run_time(0.6)),
        Box::new(FadeOut::new(sin_id).run_time(0.6)),
    ]))?;
    scene.wait(0.5)?;
    Ok(())
}

fn main() -> Result<()> {
    let mut scene = Scene::new(RenderConfig::from_quality(Quality::Low));
    build(&mut scene)?;
    let frame = scene.render_frame()?;
    let lit = frame.rgba.chunks_exact(4).filter(|p| p[0] as i32 + p[1] as i32 + p[2] as i32 > 24).count();
    println!("final frame: {lit} lit pixels");
    assert!(lit > 500, "graphs demo frame is blank");
    // Structural check: coords mapping is exact.
    let axes = Axes::new((-4.0, 4.0), (-3.0, 3.0), &AxesOptions::default());
    let p = axes.coords_to_point(1.0, 2.0);
    assert!((p.x - axes.unit_x).abs() < 1e-12 && (p.y - 2.0 * axes.unit_y).abs() < 1e-12);
    let (x, y) = axes.point_to_coords(p);
    assert!((x - 1.0).abs() < 1e-12 && (y - 2.0).abs() < 1e-12);
    println!("graphs demo ok");
    Ok(())
}
