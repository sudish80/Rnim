//! Step-by-step solution video for I = ∫₀^{π/2} x³ sin x/(1+cos²x) dx.
//! The exact value is non-elementary: I = 1.27567813…, expressed as a
//! fast-convergent Fourier series with ratio ρ = 3−2√2 (verified against
//! high-precision quadrature). Render: `cargo run -p rnim --release
//! --example integral_solution -- -qh`

use rnim::prelude::*;
use rnim_core::constants::{DOWN, UP};
use rnim_core::error::Result;
use std::f64::consts::PI;

const X0: f64 = -6.7;
const SX: f64 = 7.7748;
const Y0: f64 = -2.5;
const SY: f64 = 1.4359;
const X2: f64 = -6.9;
const SX2: f64 = 4.3294;
const Y2: f64 = -2.4;
const SY2: f64 = 1.2308;

fn eq(src: &str, size: f64) -> Mobject {
    MathTex::new(&[src], &MathTexOptions { tex: TexOptions { font_size: size, ..Default::default() } }).unwrap()
}

fn txt(s: &str, size: f64) -> Mobject {
    Text::new(s, &TextOptions { font_size: size, ..Default::default() })
}

fn v(x: f64, y: f64) -> Vec3 {
    Vec3::new(x, y, 0.0)
}

fn integrand(x: f64) -> f64 {
    let c = x.cos();
    x.powi(3) * x.sin() / (1.0 + c * c)
}

fn px(u: f64) -> f64 {
    X0 + u * SX
}
fn py(w: f64) -> f64 {
    Y0 + w * SY
}
fn qx(u: f64) -> f64 {
    X2 + u * SX2
}
fn qy(w: f64) -> f64 {
    Y2 + w * SY2
}

fn curve_points(map_x: fn(f64) -> f64, map_y: fn(f64) -> f64, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let u = i as f64 * (PI / 2.0) / n as f64;
            v(map_x(u), map_y(integrand(u)))
        })
        .collect()
}

fn area_polygon(map_x: fn(f64) -> f64, map_y: fn(f64) -> f64, axis_y: f64, n: usize) -> Mobject {
    let mut pts = vec![v(map_x(0.0), axis_y)];
    pts.extend(curve_points(map_x, map_y, n));
    pts.push(v(map_x(PI / 2.0), axis_y));
    Polygon::new(&pts)
}

fn reveal(scene: &mut Scene, items: Vec<Mobject>) -> Result<Vec<MobjectId>> {
    let mut anims: Vec<Box<dyn Animation>> = Vec::new();
    let mut ids = Vec::new();
    let count = items.len();
    for m in items {
        let id = scene.insert(m);
        ids.push(id);
        anims.push(Box::new(FadeIn::new(id).run_time(0.5)) as Box<dyn Animation>);
    }
    let total = 0.6 + 0.22 * count as f64;
    scene.play(LaggedStart::new(anims).run_time(total))?;
    Ok(ids)
}

fn clear(scene: &mut Scene, ids: &[MobjectId]) -> Result<()> {
    let anims: Vec<Box<dyn Animation>> = ids
        .iter()
        .map(|id| Box::new(FadeOut::new(*id).run_time(0.35)) as Box<dyn Animation>)
        .collect();
    scene.play(AnimationGroup::new(anims))
}

fn ch1_title(scene: &mut Scene) -> Result<()> {
    scene.wait(0.3)?;
    let ids = reveal(
        scene,
        vec![
            txt("Evaluating a Definite Integral", 44.0).set_color(WHITE).move_to(v(0.0, 1.35)),
            eq(r"I=\int_0^{\pi/2}\frac{x^3\sin x}{1+\cos^2 x}\,dx", 40.0).set_color(BLUE).move_to(v(0.0, -0.35)),
        ],
    )?;
    scene.wait(1.4)?;
    clear(scene, &ids)
}

fn ch2_graph(scene: &mut Scene) -> Result<()> {
    let mut ids = Vec::new();
    let axes = [
        scene.insert(Line::new(v(-7.1, Y0), v(6.85, Y0)).set_stroke(WHITE, 2.0)),
        scene.insert(Line::new(v(X0, -2.95), v(X0, 3.45)).set_stroke(WHITE, 2.0)),
    ];
    ids.extend(axes.iter().copied());
    let mut tick_anims: Vec<Box<dyn Animation>> = axes
        .iter()
        .map(|id| Box::new(Create::new(*id).run_time(0.25)) as Box<dyn Animation>)
        .collect();
    for (u, src) in [(0.0, r"0"), (PI / 8.0, r"\pi/8"), (PI / 4.0, r"\pi/4"), (3.0 * PI / 8.0, r"\tfrac{3\pi}{8}"), (PI / 2.0, r"\tfrac{\pi}{2}")] {
        let t = scene.insert(Line::new(v(px(u) - 0.09, Y0 - 0.09), v(px(u) + 0.09, Y0 + 0.09)).set_stroke(WHITE, 1.5));
        let l = scene.insert(eq(src, 16.0).next_to_point(v(px(u), Y0 - 0.18), DOWN, 0.0));
        ids.push(t);
        ids.push(l);
        tick_anims.push(Box::new(FadeIn::new(t).run_time(0.2)) as Box<dyn Animation>);
        tick_anims.push(Box::new(FadeIn::new(l).run_time(0.2)) as Box<dyn Animation>);
    }
    for w in [1.0, 2.0, 3.0] {
        let t = scene.insert(Line::new(v(X0 - 0.09, py(w)), v(X0 + 0.09, py(w))).set_stroke(WHITE, 1.5));
        let l = scene.insert(eq(&format!("{w}"), 16.0).move_to(v(X0 - 0.30, py(w))));
        ids.push(t);
        ids.push(l);
        tick_anims.push(Box::new(FadeIn::new(t).run_time(0.2)) as Box<dyn Animation>);
        tick_anims.push(Box::new(FadeIn::new(l).run_time(0.2)) as Box<dyn Animation>);
    }
    scene.play(LaggedStart::new(tick_anims).run_time(1.5))?;

    let curve = scene.insert(Polygon::new(&curve_points(px, py, 240)).set_stroke(GREEN, 3.5));
    ids.push(curve);
    scene.play(Create::new(curve).run_time(1.4))?;

    let area = scene.insert(area_polygon(px, py, Y0, 200).set_fill(BLUE, 0.45).set_stroke(WHITE, 0.0));
    let dash = scene.insert(DashedLine::new(v(px(PI / 2.0), Y0), v(px(PI / 2.0), py(integrand(PI / 2.0)))).set_stroke(GREY_B, 1.0));
    let dot = scene.insert(Dot::new().set_fill(RED, 1.0).move_to(v(px(PI / 2.0), py(integrand(PI / 2.0)))));
    let dlab = scene.insert(txt("f(π/2) ≈ 3.88", 14.0).next_to_point(v(px(PI / 2.0), py(integrand(PI / 2.0))), UP, 0.12));
    ids.extend([area, dash, dot, dlab]);
    scene.play(AnimationGroup::new(vec![
        Box::new(FadeIn::new(area).run_time(0.8)),
        Box::new(Create::new(dash).run_time(0.8)),
        Box::new(GrowFromCenter::new(dot).run_time(0.8)),
        Box::new(FadeIn::new(dlab).run_time(0.8)),
    ]))?;

    let title = scene.insert(txt("f(x) = x³ sin x /(1 + cos²x)", 20.0).set_color(WHITE).move_to(v(-3.1, 3.55)));
    let note = scene.insert(txt("I = area under the curve", 20.0).set_color(BLUE).move_to(v(3.1, -3.35)));
    ids.extend([title, note]);
    scene.play(AnimationGroup::new(vec![
        Box::new(FadeIn::new(title).run_time(0.5)),
        Box::new(FadeIn::new(note).run_time(0.5)),
    ]))?;
    scene.wait(1.6)?;
    clear(scene, &ids)
}

fn ch3_strategy(scene: &mut Scene) -> Result<()> {
    scene.wait(0.2)?;
    let ids = reveal(
        scene,
        vec![
            txt("Strategy", 30.0).set_color(WHITE).move_to(v(0.0, 3.30)),
            txt("The integrand mixes algebraic x³ with the trig factor sin x /(1 + cos²x).", 21.0).set_color(WHITE).move_to(v(0.0, 2.25)),
            txt("Tool 1 — integration by parts with v = −arctan(cos x).", 21.0).set_color(BLUE).move_to(v(0.0, 1.10)),
            txt("Tool 2 — King's rule (reflection symmetry of definite integrals).", 21.0).set_color(BLUE).move_to(v(0.0, -0.05)),
            eq(r"\int_a^b f(x)\,dx=\int_a^b f(a+b-x)\,dx", 22.0).set_color(WHITE).move_to(v(0.0, -1.35)),
            txt("Both tools need the antiderivative of sin x /(1+cos²x) — that is Step 1.", 17.0).set_color(WHITE).move_to(v(0.0, -2.55)),
        ],
    )?;
    scene.wait(1.5)?;
    clear(scene, &ids)
}

fn ch4_step1(scene: &mut Scene) -> Result<()> {
    scene.wait(0.2)?;
    let ids = reveal(
        scene,
        vec![
            txt("Step 1 — the antiderivative of the trig factor", 26.0).set_color(WHITE).move_to(v(0.0, 3.30)),
            eq(r"\text{Substitute } t=\cos x\ \Rightarrow\ dt=-\sin x\,dx", 22.0).set_color(WHITE).move_to(v(0.0, 2.25)),
            eq(r"\int_0^{\pi/2}\frac{\sin x}{1+\cos^2x}\,dx=-\int_{1}^{0}\frac{dt}{1+t^2}=\int_0^1\frac{dt}{1+t^2}", 22.0).set_color(WHITE).move_to(v(0.0, 1.10)),
            eq(r"v(x)=-\arctan(\cos x)", 24.0).set_color(GREEN).move_to(v(0.0, -0.05)),
            eq(r"\text{check: }\left[-\arctan(\cos x)\right]_0^{\pi/2}=0+\frac{\pi}{4}=\frac{\pi}{4}", 20.0).set_color(WHITE).move_to(v(0.0, -1.20)),
            txt("The substitution is legal: t = cos x maps [0, π/2] onto [1, 0] monotonically.", 16.0).set_color(WHITE).move_to(v(0.0, -2.45)),
        ],
    )?;
    scene.wait(1.6)?;
    clear(scene, &ids)
}

fn ch5_step2(scene: &mut Scene) -> Result<()> {
    scene.wait(0.2)?;
    let ids = reveal(
        scene,
        vec![
            txt("Step 2 — integration by parts", 26.0).set_color(WHITE).move_to(v(0.0, 3.30)),
            eq(r"u=x^3,\quad dv=\frac{\sin x}{1+\cos^2x}\,dx\ \Rightarrow\ du=3x^2\,dx,\ \ v=-\arctan(\cos x)", 20.0).set_color(WHITE).move_to(v(0.0, 2.25)),
            eq(r"I=\left[-x^3\arctan(\cos x)\right]_0^{\pi/2}+3\int_0^{\pi/2}x^2\arctan(\cos x)\,dx", 20.0).set_color(WHITE).move_to(v(0.0, 1.10)),
            txt("Boundary terms vanish: at π/2, arctan(0) = 0; at 0, x³ = 0.", 18.0).set_color(WHITE).move_to(v(0.0, -0.05)),
            eq(r"I=3\int_0^{\pi/2}x^2\arctan(\cos x)\,dx", 26.0).set_color(RED).move_to(v(0.0, -1.20)),
            eq(r"\int u\,dv=uv-\int v\,du", 18.0).set_color(WHITE).move_to(v(0.0, -2.35)),
        ],
    )?;
    scene.wait(1.6)?;
    clear(scene, &ids)
}

fn ch6_step3(scene: &mut Scene) -> Result<()> {
    scene.wait(0.2)?;
    let ids = reveal(
        scene,
        vec![
            txt("Step 3 — symmetry: the King property", 26.0).set_color(WHITE).move_to(v(0.0, 3.30)),
            eq(r"\int_a^b f(x)\,dx=\int_a^b f(a+b-x)\,dx\qquad\text{reflect } x\mapsto\frac{\pi}{2}-x", 20.0).set_color(WHITE).move_to(v(0.0, 2.25)),
            eq(r"I=\int_0^{\pi/2}\frac{\left(\frac{\pi}{2}-x\right)^3\cos x}{1+\sin^2x}\,dx", 20.0).set_color(WHITE).move_to(v(0.0, 1.10)),
            eq(r"\text{by parts }(v=\arctan(\sin x)):\quad I=3\int_0^{\pi/2}\left(\frac{\pi}{2}-x\right)^2\arctan(\sin x)\,dx", 19.0).set_color(WHITE).move_to(v(0.0, -0.05)),
            eq(r"2I=3\int_0^{\pi/2}\left[x^2\arctan(\cos x)+\left(\frac{\pi}{2}-x\right)^2\arctan(\sin x)\right]dx", 19.0).set_color(WHITE).move_to(v(0.0, -1.20)),
            txt("The two forms do not combine: 1+cos²x vs 1+sin²x — symmetry is broken.", 18.0).set_color(RED).move_to(v(0.0, -2.45)),
        ],
    )?;
    scene.wait(1.6)?;
    clear(scene, &ids)
}

fn ch7_step4(scene: &mut Scene) -> Result<()> {
    scene.wait(0.2)?;
    let ids = reveal(
        scene,
        vec![
            txt("Step 4 — why the elementary road ends", 26.0).set_color(WHITE).move_to(v(0.0, 3.30)),
            txt("Every reduction lands on integrals of xᵏ·arctan(cos x) or xᵏ·arctan(sin x).", 20.0).set_color(WHITE).move_to(v(0.0, 2.25)),
            eq(r"\text{classic: }\int_0^{\pi}\frac{x\sin x}{1+\cos^2x}\,dx=\frac{\pi^2}{4}", 20.0).set_color(BLUE).move_to(v(0.0, 1.10)),
            txt("With x³ on [0, π/2] that symmetry breaks — a closed form needs polylogarithms.", 19.0).set_color(RED).move_to(v(0.0, -0.05)),
            txt("Plan: expand 1/(1+cos²x) into a Fourier series and integrate term by term.", 20.0).set_color(WHITE).move_to(v(0.0, -1.20)),
        ],
    )?;
    scene.wait(1.6)?;
    clear(scene, &ids)
}

fn ch8_step5(scene: &mut Scene) -> Result<()> {
    scene.wait(0.2)?;
    let ids = reveal(
        scene,
        vec![
            txt("Step 5 — the exact value: a fast-convergent series", 26.0).set_color(WHITE).move_to(v(0.0, 3.30)),
            eq(r"\frac{1}{1+\cos^2x}=\frac{2}{3+\cos 2x}=\frac{1}{\sqrt{2}}\left[1+2\sum_{n=1}^{\infty}(-1)^n\rho^n\cos 2nx\right],\quad \rho=3-2\sqrt{2}", 20.0).set_color(WHITE).move_to(v(0.0, 2.20)),
            txt("Standard Fourier identity for 1/(a + cos θ) with a = 3; ratio ρ = 3−2√2 ≈ 0.1716.", 16.0).set_color(WHITE).move_to(v(0.0, 1.10)),
            eq(r"\int_0^{\pi/2}x^3\sin(mx)\,dx=\frac{3\pi^2}{4}\cdot\frac{\sin(m\pi/2)}{m^2}-\frac{6\sin(m\pi/2)}{m^4}\qquad(m\ \text{odd})", 19.0).set_color(WHITE).move_to(v(0.0, -0.05)),
            eq(r"I=\frac{1}{\sqrt{2}}\left[\left(\frac{3\pi^2}{4}-6\right)+\sum_{n=1}^{\infty}\rho^n\left\{\frac{3\pi^2}{4}\left(\frac{1}{(2n+1)^2}+\frac{1}{(2n-1)^2}\right)-6\left(\frac{1}{(2n+1)^4}+\frac{1}{(2n-1)^4}\right)\right\}\right]", 19.0).set_color(GREEN).move_to(v(0.0, -1.30)),
            txt("n = 0:  0.99151      n = 1:  1.25242      n = 2:  1.27396      n = 3:  1.27551", 17.0).set_color(WHITE).move_to(v(0.0, -2.35)),
            txt("n = 4:  1.27566      n = 5:  1.27568      ->   I = 1.27567813 ...", 17.0).set_color(WHITE).move_to(v(0.0, -2.80)),
        ],
    )?;
    scene.wait(2.0)?;
    clear(scene, &ids)
}

fn mini_graph(scene: &mut Scene, ids: &mut Vec<MobjectId>) -> Result<()> {
    let axes = [
        scene.insert(Line::new(v(-7.3, Y2), v(0.6, Y2)).set_stroke(WHITE, 2.0)),
        scene.insert(Line::new(v(X2, -2.8), v(X2, 2.75)).set_stroke(WHITE, 2.0)),
    ];
    ids.extend(axes.iter().copied());
    let mut stage: Vec<Box<dyn Animation>> = axes
        .iter()
        .map(|id| Box::new(Create::new(*id).run_time(0.3)) as Box<dyn Animation>)
        .collect();
    for (u, src) in [(0.0, r"0"), (PI / 2.0, r"\tfrac{\pi}{2}")] {
        let t = scene.insert(Line::new(v(qx(u) - 0.08, Y2 - 0.08), v(qx(u) + 0.08, Y2 + 0.08)).set_stroke(WHITE, 1.5));
        let l = scene.insert(eq(src, 15.0).next_to_point(v(qx(u), Y2 - 0.16), DOWN, 0.0));
        ids.push(t);
        ids.push(l);
        stage.push(Box::new(FadeIn::new(t).run_time(0.2)) as Box<dyn Animation>);
        stage.push(Box::new(FadeIn::new(l).run_time(0.2)) as Box<dyn Animation>);
    }
    scene.play(LaggedStart::new(stage).run_time(1.0))?;

    let curve = scene.insert(Polygon::new(&curve_points(qx, qy, 200)).set_stroke(GREEN, 3.0));
    ids.push(curve);
    scene.play(Create::new(curve).run_time(1.0))?;

    let area = scene.insert(area_polygon(qx, qy, Y2, 160).set_fill(BLUE, 0.45).set_stroke(WHITE, 0.0));
    ids.push(area);
    scene.play(FadeIn::new(area).run_time(0.6))?;

    let note = scene.insert(txt("I = shaded area", 16.0).set_color(BLUE).move_to(v(-3.4, -3.35)));
    ids.push(note);
    scene.play(FadeIn::new(note).run_time(0.4))?;
    Ok(())
}

fn ch9_result(scene: &mut Scene) -> Result<()> {
    scene.wait(0.2)?;
    let mut ids = Vec::new();
    mini_graph(scene, &mut ids)?;

    let head = scene.insert(txt("The exact value", 28.0).set_color(WHITE).move_to(v(4.0, 3.10)));
    let r1 = scene.insert(eq(r"I=\int_0^{\pi/2}\frac{x^3\sin x}{1+\cos^2x}\,dx", 22.0).set_color(WHITE).move_to(v(4.0, 1.90)));
    let r2 = scene.insert(eq(r"I=\frac{1}{\sqrt{2}}\left[\left(\frac{3\pi^2}{4}-6\right)+\sum_{n=1}^{\infty}\rho^n(\cdots)\right]\approx 1.27567813", 20.0).set_color(GREEN).move_to(v(4.0, 0.75)));
    let r3 = scene.insert(txt("exact form: the Fourier-series evaluation (ρ = 3−2√2)", 15.0).set_color(WHITE).move_to(v(3.8, -0.50)));
    ids.extend([head, r1, r2, r3]);
    scene.play(LaggedStart::new(
        [head, r1, r2, r3]
            .iter()
            .map(|id| Box::new(FadeIn::new(*id).run_time(0.5)) as Box<dyn Animation>)
            .collect(),
    ).run_time(2.2))?;
    scene.wait(2.2)?;
    clear(scene, &ids)
}

fn ch10_close(scene: &mut Scene) -> Result<()> {
    scene.wait(0.2)?;
    let ids = reveal(
        scene,
        vec![
            txt("Techniques: substitution t = cos x, integration by parts,", 20.0).set_color(WHITE).move_to(v(0.0, 1.50)),
            txt("King's rule, and a Fourier expansion — every step justified.", 20.0).set_color(WHITE).move_to(v(0.0, 0.70)),
            txt("Exact value: fast-convergent series with ρ = 3−2√2.", 20.0).set_color(BLUE).move_to(v(0.0, -0.40)),
            eq(r"I\approx 1.27567813", 30.0).set_color(GREEN).move_to(v(0.0, -1.80)),
        ],
    )?;
    scene.wait(1.8)?;
    clear(scene, &ids)?;
    scene.wait(0.4)
}

struct IntegralSolution;

impl Construct for IntegralSolution {
    fn construct(&self, scene: &mut Scene) -> Result<()> {
        ch1_title(scene)?;
        ch2_graph(scene)?;
        ch3_strategy(scene)?;
        ch4_step1(scene)?;
        ch5_step2(scene)?;
        ch6_step3(scene)?;
        ch7_step4(scene)?;
        ch8_step5(scene)?;
        ch9_result(scene)?;
        ch10_close(scene)
    }
}

rnim::main!(IntegralSolution);
