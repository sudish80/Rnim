//! Space operations mirroring `manim.utils.space_ops` (Manim CE 0.19.1).

use crate::constants::*;
use crate::error::{Result, RnimError};
use crate::{Mat3, Vec3};

/// Cross product of two vectors.
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    a.cross(b)
}

/// Squared norm.
pub fn norm_squared(v: Vec3) -> f64 {
    v.length_squared()
}

/// Normalize, returning `fall_back` (default zero vector) when the norm is 0.
///
/// ```
/// use rnim_core::{space_ops::normalize, Vec3};
/// assert_eq!(normalize(Vec3::ZERO), Vec3::ZERO);
/// ```
pub fn normalize(v: Vec3) -> Vec3 {
    normalize_or(v, Vec3::ZERO)
}

/// [`normalize`] with an explicit fallback.
pub fn normalize_or(v: Vec3, fall_back: Vec3) -> Vec3 {
    let n = v.length();
    if n > 0.0 {
        v / n
    } else {
        fall_back
    }
}

/// Rotation matrix about `axis` by `angle` (Rodrigues; the matrix is applied as `R * p`).
///
/// A zero axis gives the identity, like SciPy's `from_rotvec(angle * normalize(axis))`.
///
/// ```
/// use rnim_core::prelude::*;
/// let r = rotation_matrix(PI / 2.0, OUT);
/// assert!((r * RIGHT - UP).length() < 1e-12);
/// ```
pub fn rotation_matrix(angle: f64, axis: Vec3) -> Mat3 {
    let k = normalize(axis);
    if k == Vec3::ZERO {
        return Mat3::IDENTITY;
    }
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    Mat3::from_cols(
        Vec3::new(
            t * k.x * k.x + c,
            t * k.x * k.y + s * k.z,
            t * k.x * k.z - s * k.y,
        ),
        Vec3::new(
            t * k.x * k.y - s * k.z,
            t * k.y * k.y + c,
            t * k.y * k.z + s * k.x,
        ),
        Vec3::new(
            t * k.x * k.z + s * k.y,
            t * k.y * k.z - s * k.x,
            t * k.z * k.z + c,
        ),
    )
}

/// Rotation about the z axis.
pub fn rotation_about_z(angle: f64) -> Mat3 {
    let (s, c) = angle.sin_cos();
    Mat3::from_cols(Vec3::new(c, s, 0.0), Vec3::new(-s, c, 0.0), Vec3::Z)
}

/// Transpose of [`rotation_matrix`] with Manim's z-axis special case.
pub fn rotation_matrix_transpose(angle: f64, axis: Vec3) -> Mat3 {
    if axis.x == 0.0 && axis.y == 0.0 {
        return rotation_about_z(angle * axis.z.signum() * if axis.z == 0.0 { 0.0 } else { 1.0 })
            .transpose();
    }
    rotation_matrix(angle, axis).transpose()
}

/// Rotate a vector about an axis (default `OUT`).
pub fn rotate_vector(v: Vec3, angle: f64, axis: Vec3) -> Vec3 {
    rotation_matrix(angle, axis) * v
}

/// Matrix whose third column is `normalize(v)`; maps the z axis onto `v` (`z_to_vector`).
pub fn z_to_vector(v: Vec3) -> Mat3 {
    let axis_z = normalize(v);
    let mut axis_y = normalize(cross(axis_z, RIGHT));
    let mut axis_x = cross(axis_y, axis_z);
    if axis_y.length() == 0.0 {
        axis_x = normalize(cross(UP, axis_z));
        axis_y = -cross(axis_x, axis_z);
    }
    Mat3::from_cols(axis_x, axis_y, axis_z)
}

/// Angle of the vector in the xy-plane, `atan2(y, x)`.
pub fn angle_of_vector(v: Vec3) -> f64 {
    v.y.atan2(v.x)
}

/// Angle between two vectors using Manim's numerically stable formula.
///
/// ```
/// use rnim_core::prelude::*;
/// assert!((angle_between_vectors(RIGHT, UP) - PI / 2.0).abs() < 1e-12);
/// ```
pub fn angle_between_vectors(v1: Vec3, v2: Vec3) -> f64 {
    let (n1, n2) = (normalize(v1), normalize(v2));
    2.0 * (n1 - n2).length().atan2((n1 + n2).length())
}

/// Unit normal of the plane spanned by two vectors (`get_unit_normal`).
pub fn get_unit_normal(v1: Vec3, v2: Vec3, tol: f64) -> Vec3 {
    let div1 = v1.abs().max_element();
    let div2 = v2.abs().max_element();
    let u = if div1 == 0.0 {
        if div2 == 0.0 {
            return DOWN;
        }
        v2 / div2
    } else if div2 == 0.0 {
        v1 / div1
    } else {
        let (u1, u2) = (v1 / div1, v2 / div2);
        let cp = cross(u1, u2);
        let n = cp.length();
        if n > tol {
            return cp / n;
        }
        u1
    };
    if u.x.abs() < tol && u.y.abs() < tol {
        return DOWN;
    }
    let cp = Vec3::new(-u.x * u.z, -u.y * u.z, u.x * u.x + u.y * u.y);
    cp / cp.length()
}

/// Mean of a list of points (`center_of_mass`).
pub fn center_of_mass(points: &[Vec3]) -> Vec3 {
    if points.is_empty() {
        return Vec3::ZERO;
    }
    points.iter().copied().sum::<Vec3>() / points.len() as f64
}

/// Midpoint of two points.
pub fn midpoint(a: Vec3, b: Vec3) -> Vec3 {
    center_of_mass(&[a, b])
}

/// Intersection of two infinite lines (each given by two points) in the xy-plane.
///
/// # Errors
/// [`RnimError::NotInXyPlane`] if any z is non-zero, [`RnimError::ParallelLines`] if parallel.
///
/// ```
/// use rnim_core::prelude::*;
/// let p = line_intersection([UL, DR], [DL, UR]).unwrap();
/// assert!(p.length() < 1e-12);
/// ```
pub fn line_intersection(line1: [Vec3; 2], line2: [Vec3; 2]) -> Result<Vec3> {
    if line1.iter().chain(line2.iter()).any(|p| p.z != 0.0) {
        return Err(RnimError::NotInXyPlane);
    }
    let h = |l: [Vec3; 2]| {
        cross(
            Vec3::new(l[0].x, l[0].y, 1.0),
            Vec3::new(l[1].x, l[1].y, 1.0),
        )
    };
    let p = cross(h(line1), h(line2));
    if p.z == 0.0 {
        return Err(RnimError::ParallelLines);
    }
    Ok(Vec3::new(p.x / p.z, p.y / p.z, 0.0))
}

/// Closest-approach intersections of rays `p0 + s*v0` with planes through `p1` spanned by `v1`
/// (`find_intersection`).
pub fn find_intersection(
    p0s: &[Vec3],
    v0s: &[Vec3],
    p1s: &[Vec3],
    v1s: &[Vec3],
    threshold: f64,
) -> Vec<Vec3> {
    p0s.iter()
        .zip(v0s)
        .zip(p1s.iter().zip(v1s))
        .map(|((&p0, &v0), (&p1, &v1))| {
            let normal = cross(v1, cross(v0, v1));
            let denom = v0.dot(normal).max(threshold);
            p0 + (p1 - p0).dot(normal) / denom * v0
        })
        .collect()
}

/// Winding number of a closed polygon around the origin (`get_winding_number`).
pub fn get_winding_number(points: &[Vec3]) -> f64 {
    let n = points.len();
    let mut total = 0.0;
    for i in 0..n {
        let (p1, p2) = (points[i], points[(i + 1) % n]);
        let mut d = angle_of_vector(p2) - angle_of_vector(p1);
        d = (d + PI).rem_euclid(TAU) - PI;
        total += d;
    }
    total / TAU
}

/// `n` unit vectors evenly spaced around the circle, starting at `start_vect`.
pub fn compass_directions(n: usize, start_vect: Vec3) -> Vec<Vec3> {
    let angle = TAU / n as f64;
    (0..n)
        .map(|k| rotate_vector(start_vect, k as f64 * angle, OUT))
        .collect()
}

/// Vertices of a regular `n`-gon and the start angle used (`regular_vertices`).
///
/// With `start_angle = None`, even `n` starts at 0 and odd `n` at `TAU / 4`.
pub fn regular_vertices(n: usize, radius: f64, start_angle: Option<f64>) -> (Vec<Vec3>, f64) {
    let start_angle = start_angle.unwrap_or(if n % 2 == 0 { 0.0 } else { TAU / 4.0 });
    let start = rotate_vector(RIGHT * radius, start_angle, OUT);
    (compass_directions(n, start), start_angle)
}

/// Perpendicular bisector of a segment, as two points (`perpendicular_bisector`).
pub fn perpendicular_bisector(line: [Vec3; 2], norm_vector: Vec3) -> [Vec3; 2] {
    let d = cross(line[0] - line[1], norm_vector);
    let m = midpoint(line[0], line[1]);
    [m + d, m - d]
}

/// Convert a complex number `(re, im)` to a point in R^3.
pub fn complex_to_r3(c: (f64, f64)) -> Vec3 {
    Vec3::new(c.0, c.1, 0.0)
}

/// Convert a point to a complex number `(x, y)`.
pub fn r3_to_complex(p: Vec3) -> (f64, f64) {
    (p.x, p.y)
}

/// Area under the polyline by the trapezoid rule over (x, y) (`shoelace`).
pub fn shoelace(xy: &[(f64, f64)]) -> f64 {
    xy.windows(2)
        .map(|w| (w[1].0 - w[0].0) * (w[0].1 + w[1].1) / 2.0)
        .sum()
}

/// Quaternion `[w, x, y, z]`.
pub type Quaternion = [f64; 4];

/// Product of quaternions (left to right); empty product is identity.
pub fn quaternion_mult(quats: &[Quaternion]) -> Quaternion {
    let mut r = match quats.first() {
        Some(q) => *q,
        None => return [1.0, 0.0, 0.0, 0.0],
    };
    for n in &quats[1..] {
        let [w1, x1, y1, z1] = r;
        let [w2, x2, y2, z2] = *n;
        r = [
            w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2,
            w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
            w1 * y2 + y1 * w2 + z1 * x2 - x1 * z2,
            w1 * z2 + z1 * w2 + x1 * y2 - y1 * x2,
        ];
    }
    r
}

/// Quaternion for a rotation of `angle` about `axis`.
pub fn quaternion_from_angle_axis(angle: f64, axis: Vec3) -> Quaternion {
    let a = normalize(axis) * (angle / 2.0).sin();
    [(angle / 2.0).cos(), a.x, a.y, a.z]
}

/// Angle/axis of a unit quaternion (angle folded into `[0, PI]`).
pub fn angle_axis_from_quaternion(q: Quaternion) -> (f64, Vec3) {
    let axis = normalize_or(Vec3::new(q[1], q[2], q[3]), RIGHT);
    let mut angle = 2.0 * q[0].clamp(-1.0, 1.0).acos();
    if angle > TAU / 2.0 {
        angle = TAU - angle;
    }
    (angle, axis)
}

/// Quaternion conjugate.
pub fn quaternion_conjugate(q: Quaternion) -> Quaternion {
    [q[0], -q[1], -q[2], -q[3]]
}

/// Rotation matrix of a unit quaternion.
pub fn rotation_matrix_from_quaternion(q: Quaternion) -> Mat3 {
    let inv = quaternion_conjugate(q);
    let col = |b: [f64; 3]| {
        let r = quaternion_mult(&[q, [0.0, b[0], b[1], b[2]], inv]);
        Vec3::new(r[1], r[2], r[3])
    };
    // Manim builds the transpose from rotated basis vectors; the rotated basis are the matrix columns.
    Mat3::from_cols(
        col([1.0, 0.0, 0.0]),
        col([0.0, 1.0, 0.0]),
        col([0.0, 0.0, 1.0]),
    )
}
