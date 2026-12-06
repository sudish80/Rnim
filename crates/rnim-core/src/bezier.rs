//! Bezier utilities mirroring `manim.utils.bezier` (Manim CE 0.19.1).
//!
//! Curves are slices of control points of any degree; Manim's VMobjects use
//! cubic curves (4 points each).

use crate::Vec3;
use std::ops::{Add, Mul};

/// Linear interpolation `(1 - alpha) * start + alpha * end` for scalars or vectors.
///
/// ```
/// use rnim_core::bezier::interpolate;
/// assert_eq!(interpolate(0.0, 10.0, 0.25), 2.5);
/// ```
pub fn interpolate<T>(start: T, end: T, alpha: f64) -> T
where
    T: Copy + Add<Output = T> + Mul<f64, Output = T>,
{
    start * (1.0 - alpha) + end * alpha
}

/// Interpolate between integers `start..end`: returns `(index, residue)`.
///
/// Matches `integer_interpolate`: `alpha >= 1` gives `(end - 1, 1.0)`,
/// `alpha <= 0` gives `(start, 0.0)`.
///
/// ```
/// use rnim_core::bezier::integer_interpolate;
/// assert_eq!(integer_interpolate(0.0, 4.0, 0.5), (2, 0.0));
/// assert_eq!(integer_interpolate(0.0, 4.0, 1.0), (3, 1.0));
/// ```
pub fn integer_interpolate(start: f64, end: f64, alpha: f64) -> (i64, f64) {
    if alpha >= 1.0 {
        return ((end - 1.0) as i64, 1.0);
    }
    if alpha <= 0.0 {
        return (start as i64, 0.0);
    }
    let value = interpolate(start, end, alpha) as i64;
    let residue = ((end - start) * alpha).rem_euclid(1.0);
    (value, residue)
}

/// Midpoint of two values.
pub fn mid<T>(start: T, end: T) -> T
where
    T: Copy + Add<Output = T> + Mul<f64, Output = T>,
{
    (start + end) * 0.5
}

/// Inverse of [`interpolate`]: the `alpha` such that `interpolate(start, end, alpha) == value`.
pub fn inverse_interpolate(start: f64, end: f64, value: f64) -> f64 {
    (value - start) / (end - start)
}

/// Map `old_value` from `[old_start, old_end]` to `[new_start, new_end]`.
pub fn match_interpolate(
    new_start: f64,
    new_end: f64,
    old_start: f64,
    old_end: f64,
    old_value: f64,
) -> f64 {
    interpolate(
        new_start,
        new_end,
        inverse_interpolate(old_start, old_end, old_value),
    )
}

/// Evaluate a Bezier curve of any degree at parameter `t` (the `bezier()` factory).
///
/// ```
/// use rnim_core::{bezier::bezier, Vec3};
/// let p = [Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0)];
/// assert_eq!(bezier(&p, 0.5), Vec3::new(0.5, 0.0, 0.0));
/// ```
pub fn bezier(points: &[Vec3], t: f64) -> Vec3 {
    let n = points.len();
    match n {
        0 => Vec3::ZERO,
        1 => points[0],
        2 => points[0] + t * (points[1] - points[0]),
        3 => {
            let mt = 1.0 - t;
            points[0] * (mt * mt) + points[1] * (2.0 * t * mt) + points[2] * (t * t)
        }
        4 => {
            let (t2, mt) = (t * t, 1.0 - t);
            let (t3, mt2) = (t2 * t, mt * mt);
            let mt3 = mt2 * mt;
            points[0] * mt3
                + points[1] * (3.0 * t * mt2)
                + points[2] * (3.0 * t2 * mt)
                + points[3] * t3
        }
        _ => {
            let degree = n - 1;
            let mut b = points.to_vec();
            for i in 0..degree {
                for j in 0..degree - i {
                    b[j] = b[j] + t * (b[j + 1] - b[j]);
                }
            }
            b[0]
        }
    }
}

/// The sub-curve of a Bezier between parameters `a` and `b`, same degree as input
/// (`partial_bezier_points`).
///
/// ```
/// use rnim_core::{bezier::partial_bezier_points, Vec3};
/// let line = [Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0)];
/// let part = partial_bezier_points(&line, 0.25, 0.5);
/// assert_eq!(part, vec![Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0)]);
/// ```
pub fn partial_bezier_points(points: &[Vec3], a: f64, b: f64) -> Vec<Vec3> {
    if a == 1.0 {
        return vec![*points.last().unwrap_or(&Vec3::ZERO); points.len()];
    }
    if b == 0.0 {
        return vec![*points.first().unwrap_or(&Vec3::ZERO); points.len()];
    }
    let degree = points.len().saturating_sub(1);
    match degree {
        3 => {
            let (ma, mb) = (1.0 - a, 1.0 - b);
            let (a2, b2, ma2, mb2) = (a * a, b * b, ma * ma, mb * mb);
            let (a3, b3, ma3, mb3) = (a2 * a, b2 * b, ma2 * ma, mb2 * mb);
            let m = [
                [ma3, 3.0 * ma2 * a, 3.0 * ma * a2, a3],
                [
                    ma2 * mb,
                    2.0 * ma * a * mb + ma2 * b,
                    a2 * mb + 2.0 * ma * a * b,
                    a2 * b,
                ],
                [
                    ma * mb2,
                    a * mb2 + 2.0 * ma * mb * b,
                    2.0 * a * mb * b + ma * b2,
                    a * b2,
                ],
                [mb3, 3.0 * mb2 * b, 3.0 * mb * b2, b3],
            ];
            m.iter().map(|r| apply_row(r, points)).collect()
        }
        2 => {
            let (ma, mb) = (1.0 - a, 1.0 - b);
            let m = [
                [ma * ma, 2.0 * a * ma, a * a],
                [ma * mb, a * mb + ma * b, a * b],
                [mb * mb, 2.0 * b * mb, b * b],
            ];
            m.iter().map(|r| apply_row(r, points)).collect()
        }
        1 => {
            let d = points[1] - points[0];
            vec![points[0] + a * d, points[0] + b * d]
        }
        0 => points.to_vec(),
        _ => {
            let mut arr = points.to_vec();
            let n = arr.len();
            if a != 0.0 {
                for i in 1..n {
                    for j in 0..n - i {
                        arr[j] = arr[j] + a * (arr[j + 1] - arr[j]);
                    }
                }
            }
            if b != 1.0 {
                let mu = (1.0 - b) / (1.0 - a);
                for i in 1..n {
                    for j in (i..n).rev() {
                        arr[j] = arr[j] + mu * (arr[j - 1] - arr[j]);
                    }
                }
            }
            arr
        }
    }
}

fn apply_row(row: &[f64], pts: &[Vec3]) -> Vec3 {
    row.iter()
        .zip(pts)
        .fold(Vec3::ZERO, |acc, (w, p)| acc + *p * *w)
}

/// Split a Bezier at `t` into two curves of the same degree, returned concatenated
/// (`split_bezier`; `2 * N` points).
///
/// ```
/// use rnim_core::{bezier::split_bezier, Vec3};
/// let c = [Vec3::ZERO, Vec3::X, Vec3::new(2.0, 0.0, 0.0), Vec3::new(3.0, 0.0, 0.0)];
/// assert_eq!(split_bezier(&c, 0.5).len(), 8);
/// ```
pub fn split_bezier(points: &[Vec3], t: f64) -> Vec<Vec3> {
    let mut out = partial_bezier_points(points, 0.0, t);
    out.extend(partial_bezier_points(points, t, 1.0));
    out
}

/// Subdivide a Bezier into `n_divisions` curves of equal parameter length
/// (`subdivide_bezier`).
pub fn subdivide_bezier(points: &[Vec3], n_divisions: usize) -> Vec<Vec3> {
    if n_divisions <= 1 {
        return points.to_vec();
    }
    let n = n_divisions as f64;
    let mut out = Vec::with_capacity(points.len() * n_divisions);
    for i in 0..n_divisions {
        out.extend(partial_bezier_points(
            points,
            i as f64 / n,
            (i + 1) as f64 / n,
        ));
    }
    out
}

/// Re-express a list of Bezier curves with exactly `new_number_of_curves` curves by
/// subdividing (`bezier_remap`); curve `i` of the output belongs to input curve
/// `i * old / new`.
pub fn bezier_remap(tuples: &[Vec<Vec3>], new_number_of_curves: usize) -> Vec<Vec<Vec3>> {
    let current = tuples.len();
    if current == 0 {
        return Vec::new();
    }
    let mut split_factors = vec![0usize; current];
    for i in 0..new_number_of_curves {
        split_factors[i * current / new_number_of_curves] += 1;
    }
    let mut out = Vec::with_capacity(new_number_of_curves);
    for (curve, sf) in tuples.iter().zip(split_factors) {
        if sf == 0 {
            continue;
        }
        let sub = subdivide_bezier(curve, sf);
        out.extend(sub.chunks(curve.len()).map(|c| c.to_vec()));
    }
    out
}

/// True if the first and last point coincide within `atol = 1e-8`, `rtol = 1e-5`
/// (`is_closed`).
pub fn is_closed(points: &[Vec3]) -> bool {
    let (Some(&s), Some(&e)) = (points.first(), points.last()) else {
        return false;
    };
    let tol = |v: f64| 1e-8 + 1e-5 * v;
    (e.x - s.x).abs() <= tol(s.x) && (e.y - s.y).abs() <= tol(s.y) && (e.z - s.z).abs() <= tol(s.z)
}

/// Compute smooth cubic Bezier handles `(H1, H2)` through the given anchors
/// (`get_smooth_cubic_bezier_handle_points`). Open and closed (first == last) paths
/// are both supported.
pub fn get_smooth_cubic_bezier_handle_points(anchors: &[Vec3]) -> (Vec<Vec3>, Vec<Vec3>) {
    match anchors.len() {
        0 | 1 => (Vec::new(), Vec::new()),
        2 => (
            vec![interpolate(anchors[0], anchors[1], 1.0 / 3.0)],
            vec![interpolate(anchors[0], anchors[1], 2.0 / 3.0)],
        ),
        _ if is_closed(anchors) => smooth_closed(anchors),
        _ => smooth_open(anchors),
    }
}

fn smooth_open(a: &[Vec3]) -> (Vec<Vec3>, Vec<Vec3>) {
    let n = a.len() - 1;
    let mut cp = vec![0.0; n - 1];
    cp[0] = 1.0 / 2.0;
    for i in 1..n - 1 {
        cp[i] = 1.0 / (4.0 - cp[i - 1]);
    }
    let mut dp = vec![Vec3::ZERO; n];
    dp[0] = 0.5 * a[0] + a[1];
    for i in 1..n - 1 {
        let aux = 4.0 * a[i] + 2.0 * a[i + 1];
        dp[i] = cp[i] * (aux - dp[i - 1]);
    }
    dp[n - 1] = 1.0 / (7.0 - 2.0 * cp[n - 2]) * (8.0 * a[n - 1] + a[n] - 2.0 * dp[n - 2]);
    let mut h1 = dp.clone();
    for i in (0..n - 1).rev() {
        h1[i] = dp[i] - cp[i] * h1[i + 1];
    }
    let mut h2 = vec![Vec3::ZERO; n];
    for i in 0..n - 1 {
        h2[i] = 2.0 * a[i + 1] - h1[i + 1];
    }
    h2[n - 1] = 0.5 * (a[n] + h1[n - 1]);
    (h1, h2)
}

fn smooth_closed(a: &[Vec3]) -> (Vec<Vec3>, Vec<Vec3>) {
    let n = a.len() - 1;
    let mut cp = vec![0.0; n - 1];
    let mut up = vec![0.0; n - 1];
    cp[0] = 1.0 / 3.0;
    up[0] = 1.0 / 3.0;
    for i in 1..n - 1 {
        cp[i] = 1.0 / (4.0 - cp[i - 1]);
        up[i] = -cp[i] * up[i - 1];
    }
    let cp_last_division = 1.0 / (3.0 - cp[n - 2]);
    let up_last = cp_last_division * (1.0 - up[n - 2]);
    let mut q = vec![0.0; n];
    q[n - 1] = up_last;
    for i in (0..n - 1).rev() {
        q[i] = up[i] - cp[i] * q[i + 1];
    }
    let aux: Vec<Vec3> = (0..n).map(|i| 4.0 * a[i] + 2.0 * a[i + 1]).collect();
    let mut dp = vec![Vec3::ZERO; n];
    dp[0] = aux[0] / 3.0;
    for i in 1..n - 1 {
        dp[i] = cp[i] * (aux[i] - dp[i - 1]);
    }
    dp[n - 1] = cp_last_division * (aux[n - 1] - dp[n - 2]);
    let mut y = dp.clone();
    for i in (0..n - 1).rev() {
        y[i] = dp[i] - cp[i] * y[i + 1];
    }
    let k = 1.0 / (1.0 + q[0] + q[n - 1]);
    let ysum = y[0] + y[n - 1];
    let h1: Vec<Vec3> = (0..n).map(|i| y[i] - k * q[i] * ysum).collect();
    let mut h2 = vec![Vec3::ZERO; n];
    for i in 0..n - 1 {
        h2[i] = 2.0 * a[i + 1] - h1[i + 1];
    }
    h2[n - 1] = 2.0 * a[n] - h1[0];
    (h1, h2)
}

/// Quadratic approximation of a cubic: 6 points forming two quadratic curves
/// (`get_quadratic_approximation_of_cubic`).
pub fn get_quadratic_approximation_of_cubic(a0: Vec3, h0: Vec3, h1: Vec3, a1: Vec3) -> [Vec3; 6] {
    let m0 = 0.25 * (3.0 * h0 + a0);
    let m1 = 0.25 * (3.0 * h1 + a1);
    let k = 0.5 * (m0 + m1);
    [a0, m0, k, k, m1, a1]
}
