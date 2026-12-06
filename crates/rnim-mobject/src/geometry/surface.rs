//! 3D surface mobjects (`manim.mobject.three_dimensions`).
//!
//! A [`Surface`] is a parametric mesh: a function `(u, v) -> Vec3` sampled on a
//! grid and rendered as filled triangles. Basic solids (sphere, cube, cylinder,
//! cone, torus) are built from surfaces.

use crate::builder::Mobject;
use crate::geometry::vmobject;
use rnim_core::color::{manim_colors::WHITE, ManimColor};
use rnim_core::Vec3;

/// A parametric surface mesh: `func(u, v) -> Vec3` sampled on `resolution x resolution`
/// grid and rendered as filled triangles.
pub struct Surface;

impl Surface {
    /// Parametric surface: `func(u, v)` over `[0, 1] x [0, 1]` with `resolution`
    /// samples per axis.
    pub fn new(
        func: impl Fn(f64, f64) -> Vec3 + Copy,
        resolution: usize,
        color: ManimColor,
    ) -> Mobject {
        let mut m = vmobject("Surface", color);
        m.tree.set_fill(m.root, None, Some(0.5), false);
        m.tree
            .set_stroke(m.root, Some(color), Some(1.0), None, false, false);

        let n = resolution.max(2);
        let mut rows: Vec<Vec<Vec3>> = Vec::with_capacity(n);
        for i in 0..n {
            let u = i as f64 / (n - 1) as f64;
            let mut row = Vec::with_capacity(n);
            for j in 0..n {
                let v = j as f64 / (n - 1) as f64;
                row.push(func(u, v));
            }
            rows.push(row);
        }

        // Emit two triangles per grid cell (triangle strip per row pair).
        for i in 0..n - 1 {
            for j in 0..n - 1 {
                let p00 = rows[i][j];
                let p10 = rows[i + 1][j];
                let p01 = rows[i][j + 1];
                let p11 = rows[i + 1][j + 1];

                // Triangle 1: p00, p10, p11
                m.tree.append_points(m.root, &[p00, p10, p11]);
                // Triangle 2: p00, p11, p01
                m.tree.append_points(m.root, &[p00, p11, p01]);
            }
        }
        m.shade_in_3d()
    }
}

/// Unit sphere centered at the origin.
pub struct Sphere;

impl Sphere {
    /// Sphere of `radius` centered at `center`.
    pub fn new(radius: f64, center: Vec3) -> Mobject {
        Surface::new(
            move |u, v| {
                let theta = 2.0 * std::f64::consts::PI * u;
                let phi = std::f64::consts::PI * v;
                let x = radius * phi.sin() * theta.cos();
                let y = radius * phi.sin() * theta.sin();
                let z = radius * phi.cos();
                center + Vec3::new(x, y, z)
            },
            32,
            WHITE,
        )
    }
}

/// Cube centered at the origin.
pub struct Cube;

impl Cube {
    /// Cube of `side_length` centered at `center`.
    pub fn new(side_length: f64, center: Vec3) -> Mobject {
        let h = side_length / 2.0;
        // 6 faces, each a 2x2 grid of triangles.
        let faces: [([Vec3; 4], Vec3); 6] = [
            // Front (+Z)
            (
                [
                    center + Vec3::new(-h, -h, h),
                    center + Vec3::new(h, -h, h),
                    center + Vec3::new(h, h, h),
                    center + Vec3::new(-h, h, h),
                ],
                Vec3::Z,
            ),
            // Back (-Z)
            (
                [
                    center + Vec3::new(h, -h, -h),
                    center + Vec3::new(-h, -h, -h),
                    center + Vec3::new(-h, h, -h),
                    center + Vec3::new(h, h, -h),
                ],
                -Vec3::Z,
            ),
            // Right (+X)
            (
                [
                    center + Vec3::new(h, -h, -h),
                    center + Vec3::new(h, -h, h),
                    center + Vec3::new(h, h, h),
                    center + Vec3::new(h, h, -h),
                ],
                Vec3::X,
            ),
            // Left (-X)
            (
                [
                    center + Vec3::new(-h, -h, h),
                    center + Vec3::new(-h, -h, -h),
                    center + Vec3::new(-h, h, -h),
                    center + Vec3::new(-h, h, h),
                ],
                -Vec3::X,
            ),
            // Top (+Y)
            (
                [
                    center + Vec3::new(-h, h, -h),
                    center + Vec3::new(h, h, -h),
                    center + Vec3::new(h, h, h),
                    center + Vec3::new(-h, h, h),
                ],
                Vec3::Y,
            ),
            // Bottom (-Y)
            (
                [
                    center + Vec3::new(-h, -h, h),
                    center + Vec3::new(h, -h, h),
                    center + Vec3::new(h, -h, -h),
                    center + Vec3::new(-h, -h, -h),
                ],
                -Vec3::Y,
            ),
        ];

        let mut m = vmobject("Cube", WHITE);
        m.tree.set_fill(m.root, None, Some(0.5), false);
        m.tree
            .set_stroke(m.root, Some(WHITE), Some(1.0), None, false, false);

        for (corners, _normal) in faces {
            // Two triangles per face (quad split).
            m.tree.append_points(
                m.root,
                &[corners[0], corners[1], corners[2], corners[0], corners[2], corners[3]],
            );
        }
        m.shade_in_3d()
    }
}

/// Cylinder centered at the origin, axis along Y.
pub struct Cylinder;

impl Cylinder {
    /// Cylinder of `radius` and `height` centered at `center`.
    pub fn new(radius: f64, height: f64, center: Vec3) -> Mobject {
        let h = height / 2.0;
        let mut m = vmobject("Cylinder", WHITE);
        m.tree.set_fill(m.root, None, Some(0.5), false);
        m.tree
            .set_stroke(m.root, Some(WHITE), Some(1.0), None, false, false);

        let n = 32;
        // Side surface
        for i in 0..n {
            let a1 = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            let a2 = 2.0 * std::f64::consts::PI * (i + 1) as f64 / n as f64;
            let p00 = center + Vec3::new(radius * a1.cos(), -h, radius * a1.sin());
            let p10 = center + Vec3::new(radius * a2.cos(), -h, radius * a2.sin());
            let p01 = center + Vec3::new(radius * a1.cos(), h, radius * a1.sin());
            let p11 = center + Vec3::new(radius * a2.cos(), h, radius * a2.sin());
            m.tree.append_points(m.root, &[p00, p10, p11]);
            m.tree.append_points(m.root, &[p00, p11, p01]);
        }
        // Top cap
        for i in 0..n {
            let a1 = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            let a2 = 2.0 * std::f64::consts::PI * (i + 1) as f64 / n as f64;
            let c = center + Vec3::new(0.0, h, 0.0);
            let p1 = center + Vec3::new(radius * a1.cos(), h, radius * a1.sin());
            let p2 = center + Vec3::new(radius * a2.cos(), h, radius * a2.sin());
            m.tree.append_points(m.root, &[c, p1, p2]);
        }
        // Bottom cap
        for i in 0..n {
            let a1 = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            let a2 = 2.0 * std::f64::consts::PI * (i + 1) as f64 / n as f64;
            let c = center + Vec3::new(0.0, -h, 0.0);
            let p1 = center + Vec3::new(radius * a1.cos(), -h, radius * a1.sin());
            let p2 = center + Vec3::new(radius * a2.cos(), -h, radius * a2.sin());
            m.tree.append_points(m.root, &[c, p2, p1]);
        }
        m.shade_in_3d()
    }
}

/// Cone centered at the origin, axis along Y, point at top.
pub struct Cone;

impl Cone {
    /// Cone of `radius` and `height` centered at `center`.
    pub fn new(radius: f64, height: f64, center: Vec3) -> Mobject {
        let h = height / 2.0;
        let mut m = vmobject("Cone", WHITE);
        m.tree.set_fill(m.root, None, Some(0.5), false);
        m.tree
            .set_stroke(m.root, Some(WHITE), Some(1.0), None, false, false);

        let n = 32;
        let apex = center + Vec3::new(0.0, h, 0.0);
        let base_center = center + Vec3::new(0.0, -h, 0.0);
        // Side surface
        for i in 0..n {
            let a1 = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            let a2 = 2.0 * std::f64::consts::PI * (i + 1) as f64 / n as f64;
            let p1 = center + Vec3::new(radius * a1.cos(), -h, radius * a1.sin());
            let p2 = center + Vec3::new(radius * a2.cos(), -h, radius * a2.sin());
            m.tree.append_points(m.root, &[apex, p1, p2]);
        }
        // Base cap
        for i in 0..n {
            let a1 = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            let a2 = 2.0 * std::f64::consts::PI * (i + 1) as f64 / n as f64;
            let p1 = center + Vec3::new(radius * a1.cos(), -h, radius * a1.sin());
            let p2 = center + Vec3::new(radius * a2.cos(), -h, radius * a2.sin());
            m.tree.append_points(m.root, &[base_center, p2, p1]);
        }
        m.shade_in_3d()
    }
}

/// Torus centered at the origin, axis along Y.
pub struct Torus;

impl Torus {
    /// Torus with `major_radius` and `minor_radius` centered at `center`.
    pub fn new(major_radius: f64, minor_radius: f64, center: Vec3) -> Mobject {
        Surface::new(
            move |u, v| {
                let theta = 2.0 * std::f64::consts::PI * u;
                let phi = 2.0 * std::f64::consts::PI * v;
                let r = major_radius + minor_radius * phi.cos();
                let x = r * theta.cos();
                let y = minor_radius * phi.sin();
                let z = r * theta.sin();
                center + Vec3::new(x, y, z)
            },
            32,
            WHITE,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_has_points() {
        let s = Sphere::new(1.0, Vec3::ZERO);
        assert!(!s.points().is_empty());
    }

    #[test]
    fn cube_has_points() {
        let c = Cube::new(2.0, Vec3::ZERO);
        assert!(!c.points().is_empty());
    }

    #[test]
    fn cylinder_has_points() {
        let c = Cylinder::new(1.0, 2.0, Vec3::ZERO);
        assert!(!c.points().is_empty());
    }

    #[test]
    fn cone_has_points() {
        let c = Cone::new(1.0, 2.0, Vec3::ZERO);
        assert!(!c.points().is_empty());
    }

    #[test]
    fn torus_has_points() {
        let t = Torus::new(2.0, 1.0, Vec3::ZERO);
        assert!(!t.points().is_empty());
    }

    #[test]
    fn surface_has_points() {
        let s = Surface::new(|u, v| Vec3::new(u, v, 0.0), 10, WHITE);
        assert!(!s.points().is_empty());
    }
}
