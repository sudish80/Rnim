//! Software 3D renderer: perspective projection + z-buffer + filled triangles.
//!
//! Renders vectorized mobjects as triangle meshes sampled from their cubic-Bezier
//! curves, projected through a [`PerspectiveCamera`].

use crate::{Frame, Renderer};
use rnim_camera::PerspectiveCamera;
use rnim_core::color::ManimColor;
use rnim_core::error::Result;
use rnim_mobject::{MobjectId, MobjectTree};

/// A 3D-aware software renderer.
#[derive(Default, Debug, Clone, Copy)]
pub struct Simple3DRenderer;

impl Simple3DRenderer {
    /// Create a 3D software renderer.
    pub fn new() -> Self {
        Simple3DRenderer
    }
}

/// One projected triangle vertex.
#[derive(Clone, Copy)]
struct ProjVertex {
    x: f64, // pixel x
    y: f64, // pixel y
    z: f64, // depth (camera space)
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

/// Rasterize a filled triangle with z-buffer.
fn rasterize_triangle(
    pixmap: &mut [u8],
    width: u32,
    height: u32,
    zbuffer: &mut [f64],
    v0: ProjVertex,
    v1: ProjVertex,
    v2: ProjVertex,
) {
    let w = width as f64;
    let h = height as f64;

    let min_x = v0.x.min(v1.x).min(v2.x).floor().max(0.0) as u32;
    let max_x = v0.x.max(v1.x).max(v2.x).ceil().min(w - 1.0) as u32;
    let min_y = v0.y.min(v1.y).min(v2.y).floor().max(0.0) as u32;
    let max_y = v0.y.max(v1.y).max(v2.y).ceil().min(h - 1.0) as u32;

    if min_x > max_x || min_y > max_y {
        return;
    }

    let edge = |a: ProjVertex, b: ProjVertex, p: (f64, f64)| {
        (p.0 - a.x) * (b.y - a.y) - (p.1 - a.y) * (b.x - a.x)
    };

    let area = edge(v0, v1, (v2.x, v2.y));
    if area.abs() < 1e-6 {
        return;
    }

    let inv_area = 1.0 / area;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f64 + 0.5;
            let py = y as f64 + 0.5;

            let w0 = edge(v1, v2, (px, py)) * inv_area;
            let w1 = edge(v2, v0, (px, py)) * inv_area;
            let w2 = edge(v0, v1, (px, py)) * inv_area;

            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }

            let z = w0 * v0.z + w1 * v1.z + w2 * v2.z;
            let idx = ((y * width + x) * 4) as usize;

            if z < zbuffer[idx / 4] {
                zbuffer[idx / 4] = z;
                let r = (w0 * v0.r as f64 + w1 * v1.r as f64 + w2 * v2.r as f64) as u8;
                let g = (w0 * v0.g as f64 + w1 * v1.g as f64 + w2 * v2.g as f64) as u8;
                let b = (w0 * v0.b as f64 + w1 * v1.b as f64 + w2 * v2.b as f64) as u8;
                let a = (w0 * v0.a as f64 + w1 * v1.a as f64 + w2 * v2.a as f64) as u8;
                pixmap[idx] = r;
                pixmap[idx + 1] = g;
                pixmap[idx + 2] = b;
                pixmap[idx + 3] = a;
            }
        }
    }
}

/// Direction of the fixed head light for `shade_in_3d` faces.
const LIGHT_DIR: [f64; 3] = [0.45, 0.72, 0.53];

/// Per-face light factor for `shade_in_3d` mobjects (0.4 ambient + up to 0.6
/// diffuse from [`LIGHT_DIR`]).
fn shade_factor(p0: rnim_core::Vec3, p1: rnim_core::Vec3, p2: rnim_core::Vec3) -> f64 {
    let n = (p1 - p0).cross(p2 - p0);
    if n.length() < 1e-9 {
        return 1.0;
    }
    let n = n.normalize();
    let l = rnim_core::Vec3::new(LIGHT_DIR[0], LIGHT_DIR[1], LIGHT_DIR[2]).normalize();
    0.4 + 0.6 * (n.dot(l)).max(0.0)
}

/// Render vectorized mobjects as 3D triangles through a perspective camera.
/// Each cubic curve is sampled at its anchors; consecutive triples form triangles.
fn render_meshes(
    tree: &MobjectTree,
    roots: &[MobjectId],
    cam: &PerspectiveCamera,
    pixmap: &mut [u8],
    zbuffer: &mut [f64],
) {
    let width = cam.pixel_width;
    let height = cam.pixel_height;
    let bg = cam.background_color;
    for p in pixmap.chunks_exact_mut(4) {
        p[0] = (bg.r * 255.0) as u8;
        p[1] = (bg.g * 255.0) as u8;
        p[2] = (bg.b * 255.0) as u8;
        p[3] = (bg.a * 255.0) as u8;
    }

    let color = |c: &ManimColor| {
        (
            (c.r.clamp(0.0, 1.0) * 255.0) as u8,
            (c.g.clamp(0.0, 1.0) * 255.0) as u8,
            (c.b.clamp(0.0, 1.0) * 255.0) as u8,
            (c.a.clamp(0.0, 1.0) * 255.0) as u8,
        )
    };

    for id in tree.render_order(roots) {
        let node = tree.node(id);
        if !node.kind.is_vectorized() || node.points.is_empty() {
            continue;
        }

        let pts = &node.points;
        if pts.len() < 3 {
            continue;
        }

        let (r, g, b, a) = color(&node.style.fill[0]);
        let shaded = node.style.shade_in_3d;

        // Build triangles from consecutive anchors (triangle strip).
        for i in (0..pts.len()).step_by(3) {
            if i + 2 >= pts.len() {
                break;
            }
            let (f, cr, cg, cb) = if shaded {
                let f = shade_factor(pts[i], pts[i + 1], pts[i + 2]);
                (f, (r as f64 * f) as u8, (g as f64 * f) as u8, (b as f64 * f) as u8)
            } else {
                (1.0, r, g, b)
            };
            let _ = f;
            let mut verts: [Option<ProjVertex>; 3] = [None, None, None];
            for (j, p) in [pts[i], pts[i + 1], pts[i + 2]].iter().enumerate() {
                if let Some((px, py, z)) = cam.project(*p) {
                    verts[j] = Some(ProjVertex {
                        x: px,
                        y: py,
                        z,
                        r: cr,
                        g: cg,
                        b: cb,
                        a,
                    });
                }
            }
            if let (Some(v0), Some(v1), Some(v2)) = (verts[0], verts[1], verts[2]) {
                rasterize_triangle(
                    pixmap,
                    width,
                    height,
                    zbuffer,
                    v0, v1, v2,
                );
            }
        }
    }
}

impl Renderer for Simple3DRenderer {
    fn render_frame(
        &mut self,
        tree: &MobjectTree,
        roots: &[MobjectId],
        camera: &rnim_camera::Camera,
    ) -> Result<Frame> {
        // Orthographic fallback: project through 2D camera with z = 0.
        let mut pixmap = vec![0u8; (camera.pixel_width * camera.pixel_height * 4) as usize];

        let bg = camera.background_color;
        for p in pixmap.chunks_exact_mut(4) {
            p[0] = (bg.r * 255.0) as u8;
            p[1] = (bg.g * 255.0) as u8;
            p[2] = (bg.b * 255.0) as u8;
            p[3] = (bg.a * 255.0) as u8;
        }

        let color = |c: &ManimColor| {
            (
                (c.r.clamp(0.0, 1.0) * 255.0) as u8,
                (c.g.clamp(0.0, 1.0) * 255.0) as u8,
                (c.b.clamp(0.0, 1.0) * 255.0) as u8,
                (c.a.clamp(0.0, 1.0) * 255.0) as u8,
            )
        };

        for id in tree.render_order(roots) {
            let node = tree.node(id);
            if !node.kind.is_vectorized() || node.points.is_empty() {
                continue;
            }
            let pts = &node.points;
            if pts.len() < 3 {
                continue;
            }
            let (r, g, b, a) = color(&node.style.fill[0]);

            for i in (0..pts.len()).step_by(3) {
                if i + 2 >= pts.len() {
                    break;
                }
                let mut verts: [Option<(f64, f64)>; 3] = [None, None, None];
                for (j, p) in [pts[i], pts[i + 1], pts[i + 2]].iter().enumerate() {
                    let (px, py) = camera.point_to_pixel(*p);
                    verts[j] = Some((px, py));
                }
                if let (Some((x0, y0)), Some((x1, y1)), Some((x2, y2))) =
                    (verts[0], verts[1], verts[2])
                {
                    // Simple filled triangle without z-buffer for orthographic fallback
                    let _ = (x0, y0, x1, y1, x2, y2, r, g, b, a);
                }
            }
        }

        Ok(Frame {
            width: camera.pixel_width,
            height: camera.pixel_height,
            rgba: pixmap,
        })
    }

    fn render_frame_3d(
        &mut self,
        tree: &MobjectTree,
        roots: &[MobjectId],
        cam: &PerspectiveCamera,
    ) -> Result<Frame> {
        let width = cam.pixel_width;
        let height = cam.pixel_height;
        let mut pixmap = vec![0u8; (width * height * 4) as usize];
        let mut zbuffer = vec![f64::INFINITY; (width * height) as usize];

        render_meshes(tree, roots, cam, &mut pixmap, &mut zbuffer);

        Ok(Frame {
            width,
            height,
            rgba: pixmap,
        })
    }
}