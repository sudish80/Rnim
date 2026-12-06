//! 70 math-notation slides rendered with rnim's own text and geometry primitives.
//!
//! rnim has no TeX engine yet (that is Phase 6), so this example ships a tiny layout
//! toolkit (`frac`, `radical`, sub/superscripts, `bigop`, matrices, cases, ...) built on
//! `Text` and the geometry family. Each of the 70 topics becomes one slide in a single MP4.

use rnim::prelude::*;
use rnim_text::{Text, TextOptions};

// ---------------------------------------------------------------- layout helpers

fn txt(s: &str) -> Mobject {
    Text::new(s, &TextOptions::default()).scale(0.95)
}

fn place(m: Mobject, x: f64, y: f64) -> Mobject {
    m.move_to(Vec3::new(x, y, 0.0))
}

fn group(items: Vec<Mobject>) -> Mobject {
    let mut g = Mobject::vgroup(vec![]);
    for it in items {
        g = g.add(it);
    }
    g
}

/// Lay `items` left-to-right, bottom edges on the baseline `y = 0`.
fn hstack(items: Vec<Mobject>, buff: f64) -> Mobject {
    if items.is_empty() {
        return Mobject::vgroup(vec![]);
    }
    let total: f64 = items.iter().map(|m| m.get_width()).sum::<f64>() + buff * (items.len() as f64 - 1.0);
    let mut x = -total / 2.0;
    let mut g = Mobject::vgroup(vec![]);
    for m in items {
        let w = m.get_width();
        let h = m.get_height();
        g = g.add(place(m, x + w / 2.0, -h / 2.0));
        x += w + buff;
    }
    g
}

/// Stack `items` top-to-bottom, horizontally centered, edges `buff` apart.
fn vstack(items: Vec<Mobject>, buff: f64) -> Mobject {
    if items.is_empty() {
        return Mobject::vgroup(vec![]);
    }
    let mut g = Mobject::vgroup(vec![]);
    let mut y = 0.0f64;
    for m in items {
        let h = m.get_height();
        g = g.add(place(m, 0.0, y - h / 2.0));
        y -= h + buff;
    }
    g
}

fn rule(w: f64, y: f64, thickness: f64) -> Mobject {
    Line::new(
        Vec3::new(-w / 2.0, y, 0.0),
        Vec3::new(w / 2.0, y, 0.0),
    )
    .set_stroke(WHITE, thickness)
}

fn frac(a: Mobject, b: Mobject) -> Mobject {
    let a = a.scale(0.8);
    let b = b.scale(0.8);
    let ha = a.get_height();
    let hb = b.get_height();
    let lw = a.get_width().max(b.get_width()).max(0.3);
    group(vec![
        place(a, 0.0, ha / 2.0 + 0.10),
        place(b, 0.0, -hb / 2.0 - 0.10),
        rule(lw, 0.0, 1.6),
    ])
}

fn superscript(inner: Mobject) -> Mobject {
    let w = inner.get_width();
    let h = inner.get_height();
    inner.scale(0.55).move_to(Vec3::new(
        w / 2.0 + 0.02,
        h / 2.0 + 0.04,
        0.0,
    ))
}

fn subscript(inner: Mobject) -> Mobject {
    let w = inner.get_width();
    let h = inner.get_height();
    inner.scale(0.55).move_to(Vec3::new(
        w / 2.0 + 0.02,
        -h / 2.0 - 0.02,
        0.0,
    ))
}

/// `√body` with an overline and optional degree root.
fn radical(body: Mobject, deg: Option<&str>) -> Mobject {
    let body = place(body, 0.14, 0.0);
    let w = body.get_width();
    let top = body.get_top().y;
    let over = rule(w + 0.08, top + 0.04, 1.6);
    let root = place(txt("√").scale(1.2), -w / 2.0 - 0.10, 0.0);
    let root_top = root.get_top().y;
    let mut g = group(vec![body, over, root]);
    if let Some(d) = deg {
        g = g.add(place(txt(d).scale(0.55), -w / 2.0 - 0.30, root_top + 0.08));
    }
    g
}

fn overline(body: Mobject) -> Mobject {
    let body = place(body, 0.0, 0.0);
    let w = body.get_width();
    let top = body.get_top().y;
    group(vec![body, rule(w + 0.06, top + 0.04, 1.6)])
}

fn vec_arrow(body: Mobject) -> Mobject {
    let body = place(body, 0.0, 0.0);
    let w = body.get_width();
    let top = body.get_top().y;
    let mut a = Arrow::new(
        Vec3::new(-w / 2.0, top + 0.10, 0.0),
        Vec3::new(w / 2.0, top + 0.10, 0.0),
    );
    a.tree.set_stroke(a.root, None, Some(2.0), None, false, true);
    group(vec![body, a])
}

/// `op` with optional `low` below and `high` above.
fn bigop(op: &str, low: Option<Mobject>, high: Option<Mobject>) -> Mobject {
    let o = txt(op).scale(1.4);
    let mut g = o.clone();
    if let Some(l) = low {
        let l = place(l.scale(0.6), 0.0, -o.get_height() / 2.0 - 0.10);
        g = g.add(l);
    }
    if let Some(h) = high {
        let h = place(h.scale(0.6), 0.0, o.get_height() / 2.0 + 0.10);
        g = g.add(h);
    }
    g
}

fn matrix(grid: Vec<Vec<String>>, left: &str, right: &str) -> Mobject {
    let cells: Vec<Vec<Mobject>> = grid.iter().map(|row| row.iter().map(|s| txt(s)).collect()).collect();
    let rows = cells.len() as f64;
    let cols = if rows > 0.0 { cells[0].len() as f64 } else { 0.0 };
    let mut maxw = 0.0f64;
    let mut maxh = 0.0f64;
    for row in &cells {
        for c in row {
            maxw = maxw.max(c.get_width());
            maxh = maxh.max(c.get_height());
        }
    }
    let cellw = maxw + 0.14;
    let cellh = maxh + 0.10;
    let totalw = cellw * cols;
    let totalh = cellh * rows;
    let mut g = Mobject::vgroup(vec![]);
    for (r, row) in cells.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            let x = -totalw / 2.0 + cellw * (c as f64 + 0.5);
            let y = totalh / 2.0 - cellh * (r as f64 + 0.5);
            g = g.add(place(cell.clone(), x, y));
        }
    }
    if !left.is_empty() {
        let l = txt(left).set_height(totalh - 0.12);
        let lw = l.get_width();
        g = g.add(place(l, -totalw / 2.0 - lw / 2.0 - 0.06, 0.0));
    }
    if !right.is_empty() {
        let r = txt(right).set_height(totalh - 0.12);
        let rw = r.get_width();
        g = g.add(place(r, totalw / 2.0 + rw / 2.0 + 0.06, 0.0));
    }
    g
}

fn cases_bracket(height: f64) -> Mobject {
    txt("{").set_height(height)
}

fn cases(rows: Vec<Mobject>) -> Mobject {
    let body = vstack(rows, 0.10);
    let h = body.get_height();
    let br = cases_bracket(h);
    let bw = body.get_width();
    let brw = br.get_width();
    let br = place(br, -bw / 2.0 - brw / 2.0 - 0.08, 0.0);
    group(vec![body, br])
}

fn eqn(body: Mobject) -> Mobject {
    let n = txt("(1)").scale(0.6);
    hstack(vec![body, n], 0.25)
}

fn annotate(target: Mobject, label: &str) -> Mobject {
    let top = target.get_top().y;
    let mut a = Arrow::new(
        Vec3::new(0.0, top + 0.35, 0.0),
        Vec3::new(0.0, top + 0.06, 0.0),
    );
    a.tree.set_stroke(a.root, None, Some(2.0), None, false, true);
    let l = place(txt(label).scale(0.5), 0.0, top + 0.48);
    group(vec![target, a, l])
}

// ------------------------------------------------------------------ slides

fn slide(title: &str, formula: Mobject, n: usize) -> Mobject {
    let head = place(txt(title).scale(0.8), 0.0, 2.2);
    let body = place(formula, 0.0, 0.2);
    let tag = place(txt(&format!("{n}")).scale(0.5), -4.9, 2.65);
    group(vec![head, body, tag])
}

fn s_fraction() -> Mobject {
    frac(txt("1"), txt("2"))
}

fn s_mixed() -> Mobject {
    hstack(vec![txt("1"), frac(txt("1"), txt("2"))], 0.08)
}

fn s_sqrt() -> Mobject {
    radical(txt("2"), None)
}

fn s_cbrt() -> Mobject {
    radical(txt("x"), Some("3"))
}

fn s_power() -> Mobject {
    hstack(vec![txt("x"), superscript(txt("2"))], 0.02)
}

fn s_subsup() -> Mobject {
    let base = txt("x");
    group(vec![base.clone(), superscript(txt("2")), subscript(txt("i"))])
}

fn s_algebraic() -> Mobject {
    hstack(
        vec![txt("3"), txt("x"), superscript(txt("2")), txt("+ 2x + 1")],
        0.02,
    )
}

fn s_linear() -> Mobject {
    hstack(vec![txt("2x + 3 = 7")], 0.0)
}

fn s_quadratic() -> Mobject {
    hstack(vec![txt("x"), superscript(txt("2")), txt("− 5x + 6 = 0")], 0.02)
}

fn s_polynomial() -> Mobject {
    hstack(
        vec![txt("x"), superscript(txt("3")), txt("− 2x"), superscript(txt("2")), txt("+ x − 1")],
        0.02,
    )
}

fn s_inequality() -> Mobject {
    hstack(vec![txt("2x + 3 ≤ 7")], 0.0)
}

fn s_abs() -> Mobject {
    txt("| x − 2 |")
}

fn s_summation() -> Mobject {
    bigop(
        "Σ",
        Some(hstack(vec![txt("i = 1")], 0.03)),
        Some(txt("n")),
    )
}

fn s_product() -> Mobject {
    bigop(
        "Π",
        Some(hstack(vec![txt("i = 1")], 0.03)),
        Some(txt("n")),
    )
}

fn s_limit() -> Mobject {
    let lim = txt("lim").scale(1.1);
    let low = hstack(vec![txt("x → 0")], 0.03).scale(0.6);
    let body = hstack(vec![txt("f(x)")], 0.0);
    group(vec![place(lim, -0.3, 0.0), place(low, -0.3, -0.35), place(body, 0.6, 0.0)])
}

fn s_derivative() -> Mobject {
    hstack(
        vec![frac(txt("d"), txt("dx")), txt("f(x)")],
        0.06,
    )
}

fn s_partial() -> Mobject {
    hstack(
        vec![frac(txt("∂"), txt("∂x")), txt("f(x,y)")],
        0.06,
    )
}

fn s_integral() -> Mobject {
    hstack(vec![txt("∫ f(x) dx")], 0.0)
}

fn s_double() -> Mobject {
    hstack(vec![txt("∫∫ f(x,y) dx dy")], 0.0)
}

fn s_triple() -> Mobject {
    hstack(vec![txt("∫∫∫ f(x,y,z) dx dy dz")], 0.0)
}

fn s_definite() -> Mobject {
    hstack(
        vec![bigop("∫", Some(txt("a")), Some(txt("b"))), txt("f(x) dx")],
        0.05,
    )
}

fn s_indefinite() -> Mobject {
    hstack(vec![txt("∫ f(x) dx = F(x) + C")], 0.0)
}

fn s_matrix() -> Mobject {
    matrix(
        vec![vec!["a".into(), "b".into()], vec!["c".into(), "d".into()]],
        "[",
        "]",
    )
}

fn s_determinant() -> Mobject {
    matrix(
        vec![vec!["a".into(), "b".into()], vec!["c".into(), "d".into()]],
        "|",
        "|",
    )
}

fn s_vector() -> Mobject {
    vec_arrow(txt("v"))
}

fn s_vector_ops() -> Mobject {
    hstack(vec![vec_arrow(txt("u")), txt("+"), vec_arrow(txt("v"))], 0.08)
}

fn s_dot() -> Mobject {
    hstack(vec![vec_arrow(txt("u")), txt("·"), vec_arrow(txt("v"))], 0.08)
}

fn s_cross() -> Mobject {
    hstack(vec![vec_arrow(txt("u")), txt("×"), vec_arrow(txt("v"))], 0.08)
}

fn s_complex() -> Mobject {
    hstack(vec![txt("z = a + bi")], 0.0)
}

fn s_trig() -> Mobject {
    hstack(vec![txt("sin θ, cos θ, tan θ")], 0.0)
}

fn s_inv_trig() -> Mobject {
    hstack(
        vec![txt("sin"), superscript(txt("−1")), txt("x")],
        0.02,
    )
}

fn s_log() -> Mobject {
    hstack(vec![txt("log"), subscript(txt("2")), txt("x")], 0.02)
}

fn s_exp() -> Mobject {
    hstack(vec![txt("e"), superscript(txt("x"))], 0.02)
}

fn s_set() -> Mobject {
    txt("{ 1, 2, 3 }")
}

fn s_set_ops() -> Mobject {
    txt("A ∪ B ∩ C")
}

fn s_prob() -> Mobject {
    txt("P(A | B)")
}

fn s_stats() -> Mobject {
    hstack(vec![overline(txt("x")), txt("= (Σ xᵢ) / n")], 0.06)
}

fn s_perm() -> Mobject {
    hstack(
        vec![txt("P(n,r) = n! / (n − r) !")],
        0.0,
    )
}

fn s_comb() -> Mobject {
    hstack(vec![txt("C(n,r) ="), frac(txt("n!"), txt("r! (n − r) !"))], 0.06)
}

fn s_binomial() -> Mobject {
    hstack(
        vec![txt("(a + b)"), superscript(txt("n")), txt("= Σ C(n,k) a"), superscript(txt("n−k")), txt("b"), superscript(txt("k"))],
        0.02,
    )
}

fn s_sequence() -> Mobject {
    hstack(vec![txt("a"), subscript(txt("n")), txt("= n"), superscript(txt("2"))], 0.02)
}

fn s_series() -> Mobject {
    hstack(vec![txt("a₁ + a₂ + a₃ + ⋯")], 0.0)
}

fn s_infinite() -> Mobject {
    bigop(
        "Σ",
        Some(hstack(vec![txt("n = 1")], 0.03)),
        Some(txt("∞")),
    )
}

fn s_diffeq() -> Mobject {
    hstack(vec![txt("y′ + p(x) y = q(x)")], 0.0)
}

fn s_system() -> Mobject {
    cases(vec![
        hstack(vec![txt("2x + y = 5")], 0.0),
        hstack(vec![txt("x − y = 1")], 0.0),
    ])
}

fn s_coord_geom() -> Mobject {
    hstack(vec![txt("(x, y)")], 0.0)
}

fn s_cartesian() -> Mobject {
    let axis = |s: Vec3, e: Vec3| Line::new(s, e).set_stroke(WHITE, 1.5);
    let x = axis(Vec3::new(-2.2, 0.0, 0.0), Vec3::new(2.2, 0.0, 0.0));
    let y = axis(Vec3::new(0.0, -1.8, 0.0), Vec3::new(0.0, 1.8, 0.0));
    let px = Dot::new().move_to(Vec3::new(1.1, 0.7, 0.0)).scale(0.08);
    let l = place(txt("(x, y)").scale(0.55), 1.55, 1.0);
    group(vec![x, y, px, l])
}

fn s_polar() -> Mobject {
    hstack(vec![txt("(r, θ)")], 0.0)
}

fn s_geom_diagram() -> Mobject {
    let tri = Polygon::new(&[
        Vec3::new(-1.2, -0.7, 0.0),
        Vec3::new(1.2, -0.7, 0.0),
        Vec3::new(0.0, 1.2, 0.0),
    ]);
    let a = place(txt("A").scale(0.55), -1.35, -1.0);
    let b = place(txt("B").scale(0.55), 1.35, -1.0);
    let c = place(txt("C").scale(0.55), 0.0, 1.5);
    group(vec![tri, a, b, c])
}

fn s_angle() -> Mobject {
    let a = place(txt("A").scale(0.6), -1.5, -0.6);
    let b = place(txt("B").scale(0.6), 1.5, -0.6);
    let c = place(txt("C").scale(0.6), 0.0, 1.4);
    let arc = Arc::new(0.45, 0.0, 0.9).set_stroke(WHITE, 2.0).move_to(Vec3::new(0.0, -0.3, 0.0));
    group(vec![Line::new(Vec3::new(-1.2, -0.6, 0.0), Vec3::new(1.2, -0.6, 0.0)).set_stroke(WHITE, 2.0), Line::new(Vec3::new(1.2, -0.6, 0.0), Vec3::new(0.0, 1.2, 0.0)).set_stroke(WHITE, 2.0), arc, a, b, c])
}

fn s_triangle() -> Mobject {
    let tri = Polygon::new(&[
        Vec3::new(-1.3, -0.8, 0.0),
        Vec3::new(1.3, -0.8, 0.0),
        Vec3::new(0.0, 1.1, 0.0),
    ]);
    let a = place(txt("A").scale(0.6), -1.5, -1.1);
    let b = place(txt("B").scale(0.6), 1.5, -1.1);
    let c = place(txt("C").scale(0.6), 0.0, 1.4);
    group(vec![tri, a, b, c])
}

fn s_circle() -> Mobject {
    let c = Circle::new().set_stroke(WHITE, 2.0);
    let o = place(txt("O").scale(0.55), 0.0, -1.25);
    let r = Arrow::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.85, 0.6, 0.0)).set_stroke(WHITE, 2.0);
    let rl = place(txt("r").scale(0.55), 0.55, 0.35);
    group(vec![c, o, r, rl])
}

fn s_proof() -> Mobject {
    matrix(
        vec![
            vec!["Statements".into(), "Reasons".into()],
            vec!["AB = CD".into(), "Given".into()],
            vec!["∠A = ∠C".into(), "Vert. ∠s".into()],
        ],
        "",
        "",
    )
}

fn s_greek() -> Mobject {
    hstack(
        vec![txt("α β γ δ ε ζ η θ ι κ λ μ ν ξ ο π ρ σ τ υ φ χ ψ ω")],
        0.0,
    )
}

fn s_logic() -> Mobject {
    hstack(vec![txt("∧ ∨ ¬ ⇒ ⇔ ∀ ∃")], 0.0)
}

fn s_piecewise() -> Mobject {
    cases(vec![
        hstack(vec![txt("x²,  x ≥ 0")], 0.0),
        hstack(vec![txt("−x,  x < 0")], 0.0),
    ])
}

fn s_number_theory() -> Mobject {
    hstack(vec![txt("gcd(a, b),  a ≡ b (mod n)")], 0.0)
}

fn s_physics() -> Mobject {
    hstack(
        vec![txt("F = ma,  E = mc"), superscript(txt("2"))],
        0.03,
    )
}

fn s_chemical() -> Mobject {
    hstack(vec![txt("H"), subscript(txt("2")), txt("O")], 0.02)
}

fn s_reaction() -> Mobject {
    hstack(
        vec![txt("2H"), subscript(txt("2")), txt("+ O"), subscript(txt("2")), txt("→ 2H"), subscript(txt("2")), txt("O")],
        0.02,
    )
}

fn s_units() -> Mobject {
    hstack(
        vec![txt("m, kg, s, m · s"), superscript(txt("−2"))],
        0.03,
    )
}

fn s_sci() -> Mobject {
    hstack(
        vec![txt("6.02 × 10"), superscript(txt("23"))],
        0.03,
    )
}

fn s_table() -> Mobject {
    matrix(
        vec![
            vec!["x".into(), "1".into(), "2".into(), "3".into()],
            vec!["f(x)".into(), "4".into(), "5".into(), "6".into()],
        ],
        "",
        "",
    )
}

fn s_aligned() -> Mobject {
    vstack(
        vec![
            hstack(vec![txt("2x + y = 5")], 0.0),
            hstack(vec![txt("x − y = 1")], 0.0),
            hstack(vec![txt("3x = 6")], 0.0),
        ],
        0.12,
    )
}

fn s_cases_env() -> Mobject {
    cases(vec![
        hstack(vec![txt("x² + 1,  x > 0")], 0.0),
        hstack(vec![txt("0,  x = 0")], 0.0),
        hstack(vec![txt("−x² − 1,  x < 0")], 0.0),
    ])
}

fn s_annotation() -> Mobject {
    let body = hstack(vec![txt("3x"), superscript(txt("2")), txt("+ 2x + 1")], 0.02);
    annotate(body, "quadratic term")
}

fn s_numbering() -> Mobject {
    eqn(hstack(vec![txt("a + b = c")], 0.0))
}

fn s_nested_frac() -> Mobject {
    frac(txt("1"), hstack(vec![txt("1 +"), frac(txt("1"), txt("2"))], 0.05))
}

fn s_long_division() -> Mobject {
    let divisor = txt("x + 1");
    let dividend = txt("x² + x + 1");
    let bb = txt(")").set_height(1.0);
    let row1 = hstack(vec![divisor, bb, dividend], 0.06);
    let quotient = txt("x").scale(0.8);
    let q = place(quotient, -1.1, 0.62);
    let line = rule(2.6, 0.42, 1.6);
    let ql = place(txt("quotient").scale(0.5), 0.0, 0.95);
    group(vec![row1, q, line, ql])
}

fn s_laplace() -> Mobject {
    hstack(vec![txt("L { f(t) } = F(s)")], 0.0)
}

struct Topic {
    title: &'static str,
    build: fn() -> Mobject,
}

fn topics() -> Vec<Topic> {
    vec![
        Topic { title: "Fractions", build: s_fraction },
        Topic { title: "Mixed Fractions", build: s_mixed },
        Topic { title: "Square Roots", build: s_sqrt },
        Topic { title: "Cube Roots", build: s_cbrt },
        Topic { title: "Powers and Exponents", build: s_power },
        Topic { title: "Subscripts and Superscripts", build: s_subsup },
        Topic { title: "Algebraic Expressions", build: s_algebraic },
        Topic { title: "Linear Equations", build: s_linear },
        Topic { title: "Quadratic Equations", build: s_quadratic },
        Topic { title: "Polynomial Equations", build: s_polynomial },
        Topic { title: "Inequalities", build: s_inequality },
        Topic { title: "Absolute Values", build: s_abs },
        Topic { title: "Summations", build: s_summation },
        Topic { title: "Products", build: s_product },
        Topic { title: "Limits", build: s_limit },
        Topic { title: "Derivatives", build: s_derivative },
        Topic { title: "Partial Derivatives", build: s_partial },
        Topic { title: "Integrals", build: s_integral },
        Topic { title: "Double Integrals", build: s_double },
        Topic { title: "Triple Integrals", build: s_triple },
        Topic { title: "Definite Integrals", build: s_definite },
        Topic { title: "Indefinite Integrals", build: s_indefinite },
        Topic { title: "Matrices", build: s_matrix },
        Topic { title: "Determinants", build: s_determinant },
        Topic { title: "Vectors", build: s_vector },
        Topic { title: "Vector Operations", build: s_vector_ops },
        Topic { title: "Dot Products", build: s_dot },
        Topic { title: "Cross Products", build: s_cross },
        Topic { title: "Complex Numbers", build: s_complex },
        Topic { title: "Trigonometric Functions", build: s_trig },
        Topic { title: "Inverse Trigonometric Functions", build: s_inv_trig },
        Topic { title: "Logarithms", build: s_log },
        Topic { title: "Exponential Functions", build: s_exp },
        Topic { title: "Set Notation", build: s_set },
        Topic { title: "Set Operations", build: s_set_ops },
        Topic { title: "Probability Notation", build: s_prob },
        Topic { title: "Statistical Formulas", build: s_stats },
        Topic { title: "Permutations", build: s_perm },
        Topic { title: "Combinations", build: s_comb },
        Topic { title: "Binomial Theorem", build: s_binomial },
        Topic { title: "Sequences", build: s_sequence },
        Topic { title: "Series", build: s_series },
        Topic { title: "Infinite Series", build: s_infinite },
        Topic { title: "Differential Equations", build: s_diffeq },
        Topic { title: "Systems of Equations", build: s_system },
        Topic { title: "Coordinate Geometry", build: s_coord_geom },
        Topic { title: "Cartesian Coordinates", build: s_cartesian },
        Topic { title: "Polar Coordinates", build: s_polar },
        Topic { title: "Geometric Diagrams", build: s_geom_diagram },
        Topic { title: "Angles", build: s_angle },
        Topic { title: "Triangles", build: s_triangle },
        Topic { title: "Circles", build: s_circle },
        Topic { title: "Geometric Proofs", build: s_proof },
        Topic { title: "Greek Letters and Symbols", build: s_greek },
        Topic { title: "Logic Symbols", build: s_logic },
        Topic { title: "Piecewise Functions", build: s_piecewise },
        Topic { title: "Number Theory Notation", build: s_number_theory },
        Topic { title: "Physics Equations", build: s_physics },
        Topic { title: "Chemical Formulas", build: s_chemical },
        Topic { title: "Chemical Reaction Equations", build: s_reaction },
        Topic { title: "Units and Measurements", build: s_units },
        Topic { title: "Scientific Notation", build: s_sci },
        Topic { title: "Mathematical Tables", build: s_table },
        Topic { title: "Aligned Equations", build: s_aligned },
        Topic { title: "Cases Environments", build: s_cases_env },
        Topic { title: "Mathematical Annotations", build: s_annotation },
        Topic { title: "Equation Numbering", build: s_numbering },
        Topic { title: "Nested Fractions", build: s_nested_frac },
        Topic { title: "Long Division Notation", build: s_long_division },
        Topic { title: "Laplace Transforms", build: s_laplace },
    ]
}

struct MathNotation;

impl Construct for MathNotation {
    fn construct(&self, scene: &mut Scene) -> rnim::core::error::Result<()> {
        for (i, topic) in topics().into_iter().enumerate() {
            let s = slide(topic.title, (topic.build)(), i + 1);
            let id = scene.insert(s);
            scene.play(FadeIn::new(id))?;
            scene.wait(1.0)?;
            scene.play(FadeOut::new(id))?;
        }
        Ok(())
    }
}

rnim::main!(MathNotation);
