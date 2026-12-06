//! Cinematic Rnim Showcase — Demonstrates the engine's mathematical animation capabilities.
//! Run: `cargo run --example cinematic_showcase -- -pqh --supersample 2`
//! For 4K: `cargo run --example cinematic_showcase -- -pqk --supersample 1`

use rnim::prelude::*;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::constants::{DEGREES, OUT, PI, TAU};
use rnim_core::error::Result;
use rnim_text::TextOptions;

fn opening_sequence(scene: &mut Scene) -> Result<()> {
    // RNIM logo reveal
    let title = Text::new(
        "RNIM",
        &TextOptions {
            font_size: 120.0,
            color: WHITE,
            ..Default::default()
        },
    );
    let subtitle = Text::new(
        "Mathematics in Motion",
        &TextOptions {
            font_size: 48.0,
            color: BLUE_C,
            ..Default::default()
        },
    ).next_to_point(Vec3::ZERO, DOWN, 1.0);

    let title_id = scene.add(title);
    let sub_id = scene.add(subtitle);

    scene.play(FadeIn::new(title_id).run_time(2.0).rate_func(rate_functions::smooth))?;
    scene.play(FadeIn::new(sub_id).run_time(1.5).rate_func(rate_functions::smooth))?;
    scene.wait(1.5)?;

    // Fade out to transition
    scene.play(FadeOut::new(title_id).run_time(1.0))?;
    scene.play(FadeOut::new(sub_id).run_time(1.0))?;

    Ok(())
}

fn algebraic_equations(scene: &mut Scene) -> Result<()> {
    // Section title
    let section = Text::new(
        "Algebraic Transformations",
        &TextOptions { font_size: 48.0, color: YELLOW, ..Default::default() }
    ).to_edge(UP);
    let sec_id = scene.add(section);
    scene.play(FadeIn::new(sec_id).run_time(1.0))?;

    // Equation 1: (x + y)² = x² + 2xy + y²
    let eq1 = MathTex::new(&[
        r"(x + y)^2 = x^2 + 2xy + y^2"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let eq1_id = scene.insert(eq1);
    scene.play(Write::new(eq1_id).run_time(3.0))?;
    scene.wait(1.0)?;

    // Transform to step-by-step expansion
    let eq1a = MathTex::new(&[
        r"(x + y)^2 = (x + y)(x + y)"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let eq1a_id = scene.insert(eq1a);
    scene.play(Transform::new(eq1_id, eq1a_id).run_time(2.0))?;
    scene.wait(0.5)?;

    let eq1b = MathTex::new(&[
        r"= x(x + y) + y(x + y)"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let eq1b_id = scene.insert(eq1b);
    scene.play(Transform::new(eq1a_id, eq1b_id).run_time(2.0))?;
    scene.wait(0.5)?;

    let eq1c = MathTex::new(&[
        r"= x^2 + xy + xy + y^2"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let eq1c_id = scene.insert(eq1c);
    scene.play(Transform::new(eq1b_id, eq1c_id).run_time(2.0))?;
    scene.wait(0.5)?;

    let eq1d = MathTex::new(&[
        r"= x^2 + 2xy + y^2"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let eq1d_id = scene.insert(eq1d);
    scene.play(Transform::new(eq1c_id, eq1d_id).run_time(2.0))?;
    scene.wait(1.5)?;

    // Fade out
    scene.play(FadeOut::new(eq1d_id).run_time(1.0))?;
    scene.play(FadeOut::new(sec_id).run_time(1.0))?;

    Ok(())
}

fn calculus_animations(scene: &mut Scene) -> Result<()> {
    let section = Text::new(
        "Calculus — Derivatives & Integrals",
        &TextOptions { font_size: 48.0, color: YELLOW, ..Default::default() }
    ).to_edge(UP);
    let sec_id = scene.add(section);
    scene.play(FadeIn::new(sec_id).run_time(1.0))?;

    // Derivative of sin(x)
    let deriv = MathTex::new(&[
        r"\frac{d}{dx} \sin(x) = \cos(x)"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let deriv_id = scene.insert(deriv);
    scene.play(Write::new(deriv_id).run_time(2.0))?;
    scene.wait(1.0)?;

    // Chain rule example
    let chain = MathTex::new(&[
        r"\frac{d}{dx} \sin(x^2) = 2x \cos(x^2)"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let chain_id = scene.insert(chain);
    scene.play(Transform::new(deriv_id, chain_id).run_time(2.5))?;
    scene.wait(1.0)?;

    // Integral
    let integral = MathTex::new(&[
        r"\int_0^\infty e^{-x^2} dx = \frac{\sqrt{\pi}}{2}"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let int_id = scene.insert(integral);
    scene.play(Transform::new(chain_id, int_id).run_time(2.5))?;
    scene.wait(1.5)?;

    // Area under curve visualization
    scene.play(FadeOut::new(int_id).run_time(1.0))?;
    scene.play(FadeOut::new(sec_id).run_time(1.0))?;

    Ok(())
}

fn graph_visualizations(scene: &mut Scene) -> Result<()> {
    let section = Text::new(
        "Graph Visualizations",
        &TextOptions { font_size: 48.0, color: YELLOW, ..Default::default() }
    ).to_edge(UP);
    let sec_id = scene.add(section);
    scene.play(FadeIn::new(sec_id).run_time(1.0))?;

    // Create axes
    let axes = Axes::new(
        (-5.0, 5.0),
        (-3.0, 3.0),
        &AxesOptions {
            x_length: Some(10.0),
            y_length: Some(6.0),
            include_tips: true,
            include_ticks: true,
            step: 1.0,
            ..Default::default()
        },
    );
    let axes_id = scene.insert(axes.mo.clone());
    scene.play(Create::new(axes_id).run_time(2.0))?;

    // Plot sin(x)
    let sin_graph = axes.plot(|x| x.sin(), None, 200, BLUE, 3.0);
    let sin_id = scene.insert(sin_graph.mo.clone());
    scene.play(Create::new(sin_id).run_time(3.0))?;

    // Add label
    let sin_label = MathTex::new(&[r"y = \sin(x)"], &MathTexOptions::default())
        .map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let label_id = scene.add(sin_label.next_to_point(Vec3::new(3.0, 1.5, 0.0), RIGHT, 0.3));
    scene.play(FadeIn::new(label_id).run_time(1.0))?;
    scene.wait(1.0)?;

    // Add cos(x)
    let cos_graph = axes.plot(|x| x.cos(), None, 200, RED, 3.0);
    let cos_id = scene.insert(cos_graph.mo.clone());
    scene.play(Create::new(cos_id).run_time(2.5))?;

    let cos_label = MathTex::new(&[r"y = \cos(x)"], &MathTexOptions::default())
        .map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let clabel_id = scene.add(cos_label.next_to_point(Vec3::new(-3.0, 1.5, 0.0), LEFT, 0.3));
    scene.play(FadeIn::new(clabel_id).run_time(1.0))?;
    scene.wait(1.0)?;

    // Transform sin to sin(2x)
    let sin2_graph = axes.plot(|x| (2.0 * x).sin(), None, 200, GREEN, 3.0);
    let sin2_id = scene.insert(sin2_graph.mo.clone());
    scene.play(Transform::new(sin_id, sin2_id).run_time(2.5))?;
    scene.wait(1.0)?;

    // Add x²
    let quad_graph = axes.plot(|x| x * x / 3.0, None, 200, YELLOW, 3.0);
    let quad_id = scene.insert(quad_graph.mo.clone());
    scene.play(Create::new(quad_id).run_time(2.5))?;

    let quad_label = MathTex::new(&[r"y = \frac{x^2}{3}"], &MathTexOptions::default())
        .map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let qlabel_id = scene.add(quad_label.next_to_point(Vec3::new(-3.0, -2.0, 0.0), LEFT, 0.3));
    scene.play(FadeIn::new(qlabel_id).run_time(1.0))?;
    scene.wait(1.5)?;

    // Fade out
    scene.play(FadeOut::new(axes_id).run_time(1.0))?;
    scene.play(FadeOut::new(sin_id).run_time(1.0))?;
    scene.play(FadeOut::new(cos_id).run_time(1.0))?;
    scene.play(FadeOut::new(sin2_id).run_time(1.0))?;
    scene.play(FadeOut::new(quad_id).run_time(1.0))?;
    scene.play(FadeOut::new(label_id).run_time(1.0))?;
    scene.play(FadeOut::new(clabel_id).run_time(1.0))?;
    scene.play(FadeOut::new(qlabel_id).run_time(1.0))?;
    scene.play(FadeOut::new(sec_id).run_time(1.0))?;

    Ok(())
}

fn area_under_curve_demo(scene: &mut Scene) -> Result<()> {
    let section = Text::new(
        "Area Under Curve — Integration Visualization",
        &TextOptions { font_size: 48.0, color: YELLOW, ..Default::default() }
    ).to_edge(UP);
    let sec_id = scene.add(section);
    scene.play(FadeIn::new(sec_id).run_time(1.0))?;

    let axes = Axes::new(
        (0.0, 4.0),
        (0.0, 5.0),
        &AxesOptions {
            x_length: Some(10.0),
            y_length: Some(6.0),
            include_tips: true,
            include_ticks: true,
            step: 1.0,
            ..Default::default()
        },
    );
    let axes_id = scene.insert(axes.mo.clone());
    scene.play(Create::new(axes_id).run_time(2.0))?;

    // f(x) = x²
    let graph = axes.plot(|x| x * x, None, 200, BLUE, 4.0);
    let graph_id = scene.insert(graph.mo.clone());
    scene.play(Create::new(graph_id).run_time(2.0))?;

    let label = MathTex::new(&[r"f(x) = x^2"], &MathTexOptions::default())
        .map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let label_id = scene.add(label.next_to_point(Vec3::new(3.5, 4.0, 0.0), RIGHT, 0.3));
    scene.play(FadeIn::new(label_id).run_time(1.0))?;

    // Riemann rectangles (left)
    let rects_left = axes.riemann_rectangles(
        |x| x * x, (0.0, 2.0), 8,
        RiemannSampleType::Left,
        BLUE, 0.3, Some(WHITE), 1.0
    );
    let rects_left_id = scene.insert(rects_left);
    scene.play(FadeIn::new(rects_left_id).run_time(2.0))?;

    let rlabel = Text::new("Left Riemann Sum (n=8)", &TextOptions { font_size: 28.0, color: BLUE, ..Default::default() })
        .next_to_point(Vec3::ZERO, DOWN, 2.5);
    let rlabel_id = scene.add(rlabel);
    scene.play(FadeIn::new(rlabel_id).run_time(1.0))?;
    scene.wait(1.0)?;

    // Transform to right Riemann sum
    let rects_right = axes.riemann_rectangles(
        |x| x * x, (0.0, 2.0), 8,
        RiemannSampleType::Right,
        RED, 0.3, Some(WHITE), 1.0
    );
    let rects_right_id = scene.insert(rects_right);
    scene.play(Transform::new(rects_left_id, rects_right_id).run_time(2.0))?;
    let rlabel2 = Text::new("Right Riemann Sum (n=8)", &TextOptions { font_size: 28.0, color: RED, ..Default::default() })
        .next_to_point(Vec3::ZERO, DOWN, 2.5);
    let rlabel2_id = scene.add(rlabel2);
    scene.play(Transform::new(rlabel_id, rlabel2_id).run_time(1.0))?;
    scene.wait(1.0)?;

    // Transform to midpoint
    let rects_mid = axes.riemann_rectangles(
        |x| x * x, (0.0, 2.0), 8,
        RiemannSampleType::Midpoint,
        GREEN, 0.3, Some(WHITE), 1.0
    );
    let rects_mid_id = scene.insert(rects_mid);
    scene.play(Transform::new(rects_right_id, rects_mid_id).run_time(2.0))?;
    let rlabel3 = Text::new("Midpoint Rule (n=8)", &TextOptions { font_size: 28.0, color: GREEN, ..Default::default() })
        .next_to_point(Vec3::ZERO, DOWN, 2.5);
    let rlabel3_id = scene.add(rlabel3);
    scene.play(Transform::new(rlabel2_id, rlabel3_id).run_time(1.0))?;
    scene.wait(1.0)?;

    // Increase n to show convergence
    let rects_fine = axes.riemann_rectangles(
        |x| x * x, (0.0, 2.0), 40,
        RiemannSampleType::Midpoint,
        GREEN, 0.3, Some(WHITE), 1.0
    );
    let rects_fine_id = scene.insert(rects_fine);
    scene.play(Transform::new(rects_mid_id, rects_fine_id).run_time(3.0))?;
    let rlabel4 = Text::new("Midpoint Rule (n=40) → Convergence", &TextOptions { font_size: 28.0, color: GREEN, ..Default::default() })
        .next_to_point(Vec3::ZERO, DOWN, 2.5);
    let rlabel4_id = scene.add(rlabel4);
    scene.play(Transform::new(rlabel3_id, rlabel4_id).run_time(1.0))?;
    scene.wait(1.5)?;

    // Show exact integral
    let exact = MathTex::new(&[r"\int_0^2 x^2 dx = \frac{8}{3} \approx 2.667"], &MathTexOptions::default())
        .map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let exact_id = scene.add(exact.next_to_point(Vec3::ZERO, DOWN, 2.5));
    scene.play(FadeOut::new(rlabel4_id).run_time(1.0))?;
    scene.play(FadeIn::new(exact_id).run_time(1.5))?;
    scene.wait(1.5)?;

    // Fade out
    scene.play(FadeOut::new(axes_id).run_time(1.0))?;
    scene.play(FadeOut::new(graph_id).run_time(1.0))?;
    scene.play(FadeOut::new(label_id).run_time(1.0))?;
    scene.play(FadeOut::new(rects_fine_id).run_time(1.0))?;
    scene.play(FadeOut::new(exact_id).run_time(1.0))?;
    scene.play(FadeOut::new(sec_id).run_time(1.0))?;

    Ok(())
}

fn physics_animations(scene: &mut Scene) -> Result<()> {
    let section = Text::new(
        "Physics — Motion & Waves",
        &TextOptions { font_size: 48.0, color: YELLOW, ..Default::default() }
    ).to_edge(UP);
    let sec_id = scene.add(section);
    scene.play(FadeIn::new(sec_id).run_time(1.0))?;

    // Projectile motion
    let axes = Axes::new(
        (0.0, 10.0),
        (0.0, 8.0),
        &AxesOptions {
            x_length: Some(10.0),
            y_length: Some(6.0),
            include_tips: true,
            include_ticks: true,
            step: 1.0,
            axis_color: GREY_B,
            ..Default::default()
        },
    );
    let axes_id = scene.insert(axes.mo.clone());
    scene.play(Create::new(axes_id).run_time(2.0))?;

    let title = Text::new("Projectile Motion: v₀=20 m/s, θ=45°", &TextOptions { font_size: 28.0, color: WHITE, ..Default::default() })
        .next_to_point(Vec3::ZERO, UP, 3.5);
    let title_id = scene.add(title);
    scene.play(FadeIn::new(title_id).run_time(1.0))?;

    // Parabolic trajectory
    let v0 = 20.0;
    let theta = PI / 4.0;
    let g = 9.81;
    let t_max = 2.0 * v0 * theta.sin() / g;
    let x_max = v0 * theta.cos() * t_max;

    let traj = axes.plot(
        |x| x * theta.tan() - (g * x * x) / (2.0 * v0 * v0 * theta.cos() * theta.cos()),
        Some((0.0, x_max * 0.95)),
        200, BLUE, 4.0
    );
    let traj_id = scene.insert(traj.mo.clone());
    scene.play(Create::new(traj_id).run_time(2.0))?;

    // Animate ball along trajectory
    let ball = Dot::with(Vec3::new(0.0, 0.0, 0.0), 0.15, RED);
    let ball_id = scene.insert(ball);
    scene.play(FadeIn::new(ball_id).run_time(0.5))?;

    let steps = 60;
    for i in 1..=steps {
        let t = t_max * i as f64 / steps as f64;
        let x = v0 * theta.cos() * t;
        let y = v0 * theta.sin() * t - 0.5 * g * t * t;
        scene.play(
            ball_id.animate().move_to(Vec3::new(x, y, 0.0)).run_time(t_max / steps as f64).rate_func(rate_functions::linear)
        )?;
    }
    scene.wait(0.5)?;

    // Equation
    let eq = MathTex::new(&[
        r"y = x \tan\theta - \frac{gx^2}{2v_0^2\cos^2\theta}"
    ], &MathTexOptions::default()).map_err(|e| RnimError::InvalidArgument(e.to_string()))?;
    let eq_id = scene.add(eq.next_to_point(Vec3::ZERO, DOWN, 3.5));
    scene.play(Write::new(eq_id).run_time(2.0))?;
    scene.wait(1.5)?;

    // Fade out
    scene.play(FadeOut::new(axes_id).run_time(1.0))?;
    scene.play(FadeOut::new(traj_id).run_time(1.0))?;
    scene.play(FadeOut::new(ball_id).run_time(1.0))?;
    scene.play(FadeOut::new(title_id).run_time(1.0))?;
    scene.play(FadeOut::new(eq_id).run_time(1.0))?;
    scene.play(FadeOut::new(sec_id).run_time(1.0))?;

    Ok(())
}

fn three_d_visualizations(scene: &mut Scene) -> Result<()> {
    // Use 3D scene
    let config = RenderConfig::from_quality(Quality::High);
    let mut scene3d = ThreeDScene::new(config);

    let section = Text::new(
        "3D Mathematical Visualizations",
        &TextOptions { font_size: 48.0, color: YELLOW, ..Default::default() }
    ).to_edge(UP);
    let sec_id = scene3d.add(section);
    scene3d.play(FadeIn::new(sec_id).run_time(1.0))?;

    // Set up 3D camera
    scene3d.set_camera_orientation(&CameraOrientation {
        phi: 5.0 * PI / 12.0,
        theta: -PI / 4.0,
        distance: 10.0,
        ..Default::default()
    });

    // Create 3D objects
    let sphere = Sphere::new(1.5, Vec3::new(-3.0, 0.0, 0.0))
        .set_fill(BLUE, 0.7).shade_in_3d();
    let cube = Cube::new(2.0, Vec3::new(0.0, 0.0, 0.0))
        .set_fill(GREEN, 0.7).shade_in_3d();
    let cylinder = Cylinder::new(1.0, 3.0, Vec3::new(3.0, 0.0, 0.0))
        .set_fill(RED, 0.7).shade_in_3d();

    let sphere_id = scene3d.add(sphere);
    let cube_id = scene3d.add(cube);
    let cyl_id = scene3d.add(cylinder);

    scene3d.play(AnimationGroup::new(vec![
        Box::new(Create::new(sphere_id).run_time(1.5)),
        Box::new(Create::new(cube_id).run_time(1.5)),
        Box::new(Create::new(cyl_id).run_time(1.5)),
    ]))?;

    // Labels
    let sphere_label = Text::new("Sphere", &TextOptions { font_size: 24.0, color: BLUE, ..Default::default() })
        .next_to_point(Vec3::new(-3.0, -2.5, 0.0), DOWN, 0.3);
    let cube_label = Text::new("Cube", &TextOptions { font_size: 24.0, color: GREEN, ..Default::default() })
        .next_to_point(Vec3::new(0.0, -2.5, 0.0), DOWN, 0.3);
    let cyl_label = Text::new("Cylinder", &TextOptions { font_size: 24.0, color: RED, ..Default::default() })
        .next_to_point(Vec3::new(3.0, -2.5, 0.0), DOWN, 0.3);

    let sl_id = scene3d.add(sphere_label);
    let cl_id = scene3d.add(cube_label);
    let cyl_l_id = scene3d.add(cyl_label);

    scene3d.play(FadeIn::new(sl_id).run_time(1.0))?;
    scene3d.play(FadeIn::new(cl_id).run_time(1.0))?;
    scene3d.play(FadeIn::new(cyl_l_id).run_time(1.0))?;

    // Ambient rotation
    scene3d.begin_ambient_camera_rotation(0.3);
    scene3d.wait(4.0)?;
    scene3d.stop_ambient_camera_rotation();

    // Camera move
    let new_orient = CameraOrientation {
        phi: 1.0,
        theta: 1.2,
        distance: 8.0,
        ..Default::default()
    };
    scene3d.play(MoveCamera::new(new_orient).run_time(3.0))?;
    scene3d.wait(2.0)?;

    // Move camera back
    scene3d.play(MoveCamera::new(CameraOrientation::default()).run_time(3.0))?;
    scene3d.wait(1.0)?;

    // Parametric surface
    let surface = Surface::new(
        |u, v| {
            let x = (2.0 + v) * (TAU * u).cos();
            let y = (TAU * u).sin();
            let z = (TAU * v).sin();
            Vec3::new(x, y, z)
        },
        40, BLUE_C
    ).set_fill(BLUE_C, 0.6).shade_in_3d();
    let surface_id = scene3d.add(surface);

    scene3d.play(FadeOut::new(sphere_id).run_time(1.0))?;
    scene3d.play(FadeOut::new(cube_id).run_time(1.0))?;
    scene3d.play(FadeOut::new(cyl_id).run_time(1.0))?;
    scene3d.play(FadeOut::new(sl_id).run_time(1.0))?;
    scene3d.play(FadeOut::new(cl_id).run_time(1.0))?;
    scene3d.play(FadeOut::new(cyl_l_id).run_time(1.0))?;

    scene3d.play(Create::new(surface_id).run_time(3.0))?;

    let surf_label = Text::new("Torus Surface", &TextOptions { font_size: 32.0, color: BLUE_C, ..Default::default() })
        .next_to_point(Vec3::ZERO, DOWN, 3.0);
    let surf_l_id = scene3d.add(surf_label);
    scene3d.play(FadeIn::new(surf_l_id).run_time(1.0))?;

    scene3d.begin_ambient_camera_rotation(0.2);
    scene3d.wait(6.0)?;
    scene3d.stop_ambient_camera_rotation();

    // 3D function plot: z = sin(sqrt(x² + y²))
    let func3d = Surface::new(
        |u, v| {
            let x = (u - 0.5) * 4.0;
            let y = (v - 0.5) * 4.0;
            let r = (x * x + y * y).sqrt();
            let z = r.sin() / (r + 0.1);
            Vec3::new(x, y, z)
        },
        50, GREEN
    ).set_fill(GREEN, 0.6).shade_in_3d();
    let func_id = scene3d.add(func3d);

    scene3d.play(FadeOut::new(surface_id).run_time(1.0))?;
    scene3d.play(FadeOut::new(surf_l_id).run_time(1.0))?;
    scene3d.play(Create::new(func_id).run_time(3.0))?;

    let func_label = Text::new("z = sin(r)/r", &TextOptions { font_size: 32.0, color: GREEN, ..Default::default() })
        .next_to_point(Vec3::ZERO, DOWN, 3.0);
    let fl_id = scene3d.add(func_label);
    scene3d.play(FadeIn::new(fl_id).run_time(1.0))?;

    scene3d.wait(3.0)?;

    // Fade out
    scene3d.play(FadeOut::new(sec_id).run_time(1.0))?;
    scene3d.play(FadeOut::new(func_id).run_time(1.0))?;
    scene3d.play(FadeOut::new(fl_id).run_time(1.0))?;

    // Transfer back to main scene
    Ok(())
}

fn animation_quality_showcase(scene: &mut Scene) -> Result<()> {
    let section = Text::new(
        "Animation Quality Showcase",
        &TextOptions { font_size: 48.0, color: YELLOW, ..Default::default() }
    ).to_edge(UP);
    let sec_id = scene.add(section);
    scene.play(FadeIn::new(sec_id).run_time(1.0))?;

    // Smooth morphing
    let square = Square::with_side(2.0).set_fill(BLUE, 0.7);
    let circle = Circle::new().scale(1.0).set_fill(RED, 0.7);
    let triangle = Triangle::new().scale(1.15).set_fill(GREEN, 0.7); // circumradius ~1.15 gives side ~2

    let sq_id = scene.add(square);
    scene.play(Create::new(sq_id).run_time(1.0))?;
    scene.wait(0.5)?;

    // Square to circle
    let circ = Circle::new().scale(1.0).set_fill(RED, 0.7);
    let circ_id = scene.insert(circ);
    scene.play(Transform::new(sq_id, circ_id).run_time(2.0))?;
    scene.wait(0.5)?;

    // Circle to triangle
    let triangle = Triangle::new().scale(1.15).set_fill(GREEN, 0.7);
    let tri_id = scene.insert(triangle);
    scene.play(Transform::new(circ_id, tri_id).run_time(2.0))?;
    scene.wait(0.5)?;

    // Triangle to square
    let square2 = Square::with_side(2.0).set_fill(BLUE, 0.7);
    let sq2_id = scene.insert(square2);
    scene.play(Transform::new(tri_id, sq2_id).run_time(2.0))?;
    scene.wait(1.0)?;

    // Scale and rotate
    scene.play(sq2_id.animate().scale(1.5).rotate(PI/4.0).run_time(2.0))?;
    scene.wait(0.5)?;

    // Color shift
    scene.play(sq2_id.animate().set_fill(YELLOW, 0.8).run_time(1.5))?;
    scene.wait(0.5)?;

    // Path following
    let path = Arc::new(PI, 0.0, PI).set_stroke(YELLOW, 2.0);
    let path_id = scene.insert(path);
    scene.play(Create::new(path_id).run_time(1.0))?;

    let dot = Dot::with(Vec3::new(-PI, 0.0, 0.0), 0.15, RED);
    let dot_id = scene.insert(dot);
    scene.play(FadeIn::new(dot_id).run_time(0.5))?;

    scene.play(MoveAlongPath::new(dot_id, path_id).run_time(4.0))?;
    scene.wait(1.0)?;

    // Fade out
    scene.play(FadeOut::new(sec_id).run_time(1.0))?;
    scene.play(FadeOut::new(sq2_id).run_time(1.0))?;
    scene.play(FadeOut::new(path_id).run_time(1.0))?;
    scene.play(FadeOut::new(dot_id).run_time(1.0))?;

    Ok(())
}

fn final_montage(scene: &mut Scene) -> Result<()> {
    // Title
    let title = Text::new(
        "RNIM",
        &TextOptions { font_size: 140.0, color: WHITE, ..Default::default() }
    );
    let subtitle = Text::new(
        "Making Mathematics Visible",
        &TextOptions { font_size: 56.0, color: BLUE_C, ..Default::default() }
    ).next_to_point(Vec3::ZERO, DOWN, 1.5);

    let title_id = scene.add(title);
    let sub_id = scene.add(subtitle);

    scene.play(FadeIn::new(title_id).run_time(2.0).rate_func(rate_functions::smooth))?;
    scene.play(FadeIn::new(sub_id).run_time(2.0).rate_func(rate_functions::smooth))?;
    scene.wait(3.0)?;

    // Fade to black
    scene.play(FadeOut::new(title_id).run_time(2.0))?;
    scene.play(FadeOut::new(sub_id).run_time(2.0))?;

    Ok(())
}

fn build(scene: &mut Scene) -> Result<()> {
    // Set supersampling for quality
    // scene.config.supersample = 2;

    opening_sequence(scene)?;
    algebraic_equations(scene)?;
    calculus_animations(scene)?;
    graph_visualizations(scene)?;
    area_under_curve_demo(scene)?;
    physics_animations(scene)?;

    // 3D scenes need separate handling
    // three_d_visualizations is separate

    animation_quality_showcase(scene)?;
    final_montage(scene)?;

    Ok(())
}

struct CinematicShowcase;

impl Construct for CinematicShowcase {
    fn construct(&self, scene: &mut Scene) -> Result<()> {
        build(scene)
    }
}

rnim::main!(CinematicShowcase);