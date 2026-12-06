//! CPU renderer on `tiny-skia`.

use crate::{Frame, Renderer};
use rnim_camera::Camera;
use rnim_core::color::ManimColor;
use rnim_core::error::{Result, RnimError};
use rnim_core::Vec3;
use rnim_mobject::{CapStyle, JointType, MobjectId, MobjectTree};
use tiny_skia as sk;

/// Software renderer (the default backend).
#[derive(Debug, Clone, Copy)]
pub struct CpuRenderer {
    /// Supersampling factor (1 = none, 2 = 2x, 4 = 4x).
    supersample: u32,
}

impl CpuRenderer {
    /// Create a CPU renderer with the given supersampling factor.
    pub fn new(supersample: u32) -> Self {
        CpuRenderer {
            supersample: supersample.max(1),
        }
    }

    /// Create a CPU renderer with default settings (no supersampling).
    pub fn default() -> Self {
        CpuRenderer { supersample: 1 }
    }
}

impl Default for CpuRenderer {
    fn default() -> Self {
        CpuRenderer::default()
    }
}

fn color(c: &ManimColor) -> sk::Color {
    sk::Color::from_rgba(
        c.r.clamp(0.0, 1.0) as f32,
        c.g.clamp(0.0, 1.0) as f32,
        c.b.clamp(0.0, 1.0) as f32,
        c.a.clamp(0.0, 1.0) as f32,
    )
    .unwrap_or(sk::Color::TRANSPARENT)
}

fn build_path(tree: &MobjectTree, id: MobjectId, cam: &Camera) -> Option<sk::Path> {
    let mut pb = sk::PathBuilder::new();
    let pt = |p: Vec3| {
        let (x, y) = cam.point_to_pixel(p);
        (x as f32, y as f32)
    };
    let mut any = false;
    for sp in tree.subpaths(id) {
        let (x, y) = pt(sp[0]);
        pb.move_to(x, y);
        for c in sp.chunks_exact(4) {
            let (x1, y1) = pt(c[1]);
            let (x2, y2) = pt(c[2]);
            let (x3, y3) = pt(c[3]);
            pb.cubic_to(x1, y1, x2, y2, x3, y3);
            any = true;
        }
        let tol = tree.get(id).map(|n| n.tolerance).unwrap_or(1e-6);
        let (a, b) = (sp[0], sp[sp.len() - 1]);
        if (a - b).abs().max_element() <= tol + 1e-5 * b.abs().max_element() {
            pb.close();
        }
    }
    if any {
        pb.finish()
    } else {
        None
    }
}

/// Gradient endpoints: `(c - offset, c + offset)` with `offset = bases * sheen_direction`
/// (`get_gradient_start_and_end_points`).
fn gradient_points(tree: &MobjectTree, id: MobjectId) -> (Vec3, Vec3) {
    let dir = tree
        .get(id)
        .map(|n| n.style.sheen_direction)
        .unwrap_or(Vec3::ZERO);
    let c = tree.get_center(id);
    let bx = tree.get_edge_center(id, Vec3::X) - c;
    let by = tree.get_edge_center(id, Vec3::Y) - c;
    let bz = tree.get_edge_center(id, Vec3::Z) - c;
    let offset = bx * dir.x + by * dir.y + bz * dir.z;
    (c - offset, c + offset)
}

fn paint_for<'a>(
    tree: &MobjectTree,
    id: MobjectId,
    cols: &[ManimColor],
    cam: &Camera,
) -> Option<sk::Paint<'a>> {
    let mut paint = sk::Paint {
        anti_alias: true,
        ..Default::default()
    };
    match cols.len() {
        0 => return None,
        1 => {
            if cols[0].a <= 0.0 {
                return None;
            }
            paint.set_color(color(&cols[0]));
        }
        n => {
            if cols.iter().all(|c| c.a <= 0.0) {
                return None;
            }
            let (s, e) = gradient_points(tree, id);
            let (sx, sy) = cam.point_to_pixel(s);
            let (ex, ey) = cam.point_to_pixel(e);
            let stops: Vec<sk::GradientStop> = cols
                .iter()
                .enumerate()
                .map(|(i, c)| sk::GradientStop::new(i as f32 / (n - 1) as f32, color(c)))
                .collect();
            let shader = if (sx - ex).abs() < 1e-6 && (sy - ey).abs() < 1e-6 {
                None
            } else {
                sk::LinearGradient::new(
                    sk::Point::from_xy(sx as f32, sy as f32),
                    sk::Point::from_xy(ex as f32, ey as f32),
                    stops,
                    sk::SpreadMode::Pad,
                    sk::Transform::identity(),
                )
            };
            match shader {
                Some(sh) => paint.shader = sh,
                None => paint.set_color(color(&cols[0])),
            }
        }
    }
    Some(paint)
}

fn stroke_it(
    pixmap: &mut sk::Pixmap,
    path: &sk::Path,
    tree: &MobjectTree,
    id: MobjectId,
    cols: &[ManimColor],
    width: f64,
    cam: &Camera,
) {
    let w = cam.stroke_width_to_pixels(width) as f32;
    if w <= 0.0 {
        return;
    }
    let Some(paint) = paint_for(tree, id, cols, cam) else {
        return;
    };
    let style = &tree.node(id).style;
    let stroke = sk::Stroke {
        width: w,
        line_cap: match style.cap_style {
            CapStyle::Butt => sk::LineCap::Butt,
            CapStyle::Square => sk::LineCap::Square,
            _ => sk::LineCap::Round,
        },
        line_join: match style.joint_type {
            JointType::Bevel => sk::LineJoin::Bevel,
            JointType::Miter => sk::LineJoin::Miter,
            _ => sk::LineJoin::Round,
        },
        ..Default::default()
    };
    pixmap.stroke_path(path, &paint, &stroke, sk::Transform::identity(), None);
}

fn draw_roots(pixmap: &mut sk::Pixmap, tree: &MobjectTree, roots: &[MobjectId], cam: &Camera) {
    for id in tree.render_order(roots) {
        let node = tree.node(id);
        if !node.kind.is_vectorized() || node.points.len() < 4 {
            continue;
        }
        let Some(path) = build_path(tree, id, cam) else {
            continue;
        };
        let st = &node.style;
        if st.background_stroke_width > 0.0 {
            stroke_it(
                pixmap,
                &path,
                tree,
                id,
                &st.background_stroke,
                st.background_stroke_width,
                cam,
            );
        }
        if let Some(paint) = paint_for(tree, id, &st.fill_rgbas(), cam) {
            pixmap.fill_path(
                &path,
                &paint,
                sk::FillRule::Winding,
                sk::Transform::identity(),
                None,
            );
        }
        stroke_it(
            pixmap,
            &path,
            tree,
            id,
            &st.stroke_rgbas(),
            st.stroke_width,
            cam,
        );
    }
}

fn pixmap_to_frame(pixmap: &sk::Pixmap) -> Frame {
    // tiny-skia stores premultiplied RGBA; convert to straight alpha.
    let mut rgba = Vec::with_capacity(pixmap.data().len());
    for p in pixmap.pixels() {
        let c = p.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Frame {
        width: pixmap.width(),
        height: pixmap.height(),
        rgba,
    }
}

/// Downsample a pixmap using a high-quality Mitchell-Netravali filter.
fn downsample_frame(src: &sk::Pixmap, dst_width: u32, dst_height: u32) -> Frame {
    let src_width = src.width();
    let src_height = src.height();

    // Convert to f32 for filtering
    let mut src_rgba = vec![0.0f32; (src_width * src_height * 4) as usize];
    for (i, p) in src.pixels().into_iter().enumerate() {
        let c = p.demultiply();
        let base = i * 4;
        src_rgba[base] = c.red() as f32 / 255.0;
        src_rgba[base + 1] = c.green() as f32 / 255.0;
        src_rgba[base + 2] = c.blue() as f32 / 255.0;
        src_rgba[base + 3] = c.alpha() as f32 / 255.0;
    }

    let mut dst_rgba = vec![0u8; (dst_width * dst_height * 4) as usize];

    // Mitchell-Netravali filter (B=1/3, C=1/3) - good balance of sharpness and ringing reduction
    const B: f32 = 1.0 / 3.0;
    const C: f32 = 1.0 / 3.0;

    fn mitchell(x: f32) -> f32 {
        let ax = x.abs();
        if ax < 1.0 {
            ((12.0 - 9.0 * B - 6.0 * C) * ax * ax * ax
                + (-18.0 + 12.0 * B + 6.0 * C) * ax * ax
                + (6.0 - 2.0 * B))
                / 6.0
        } else if ax < 2.0 {
            ((-B - 6.0 * C) * ax * ax * ax
                + (6.0 * B + 30.0 * C) * ax * ax
                + (-12.0 * B - 48.0 * C) * ax
                + (8.0 * B + 24.0 * C))
                / 6.0
        } else {
            0.0
        }
    }

    let scale_x = src_width as f32 / dst_width as f32;
    let scale_y = src_height as f32 / dst_height as f32;
    let support = 2.0; // Mitchell filter support radius

    for dy in 0..dst_height {
        for dx in 0..dst_width {
            let src_x = (dx as f32 + 0.5) * scale_x - 0.5;
            let src_y = (dy as f32 + 0.5) * scale_y - 0.5;

            let x0 = (src_x - support).floor() as i32;
            let x1 = (src_x + support).ceil() as i32;
            let y0 = (src_y - support).floor() as i32;
            let y1 = (src_y + support).ceil() as i32;

            let mut acc = [0.0f32; 4];
            let mut weight_sum = 0.0f32;

            for sy in y0..=y1 {
                for sx in x0..=x1 {
                    if sx < 0 || sx >= src_width as i32 || sy < 0 || sy >= src_height as i32 {
                        continue;
                    }
                    let wx = mitchell(sx as f32 - src_x);
                    let wy = mitchell(sy as f32 - src_y);
                    let w = wx * wy;
                    if w == 0.0 {
                        continue;
                    }
                    let idx = ((sy * src_width as i32 + sx) * 4) as usize;
                    acc[0] += src_rgba[idx] * w;
                    acc[1] += src_rgba[idx + 1] * w;
                    acc[2] += src_rgba[idx + 2] * w;
                    acc[3] += src_rgba[idx + 3] * w;
                    weight_sum += w;
                }
            }

            let dst_idx = ((dy * dst_width + dx) * 4) as usize;
            if weight_sum > 0.0 {
                dst_rgba[dst_idx] = (acc[0] / weight_sum * 255.0).round().clamp(0.0, 255.0) as u8;
                dst_rgba[dst_idx + 1] = (acc[1] / weight_sum * 255.0).round().clamp(0.0, 255.0) as u8;
                dst_rgba[dst_idx + 2] = (acc[2] / weight_sum * 255.0).round().clamp(0.0, 255.0) as u8;
                dst_rgba[dst_idx + 3] = (acc[3] / weight_sum * 255.0).round().clamp(0.0, 255.0) as u8;
            } else {
                dst_rgba[dst_idx] = 0;
                dst_rgba[dst_idx + 1] = 0;
                dst_rgba[dst_idx + 2] = 0;
                dst_rgba[dst_idx + 3] = 0;
            }
        }
    }

    Frame {
        width: dst_width,
        height: dst_height,
        rgba: dst_rgba,
    }
}

impl Renderer for CpuRenderer {
    fn render_frame(
        &mut self,
        tree: &MobjectTree,
        roots: &[MobjectId],
        cam: &Camera,
    ) -> Result<Frame> {
        let ss = self.supersample;
        let render_width = cam.pixel_width * ss;
        let render_height = cam.pixel_height * ss;

        // Create a camera with supersampled pixel dimensions for rendering
        let render_cam = Camera {
            pixel_width: render_width,
            pixel_height: render_height,
            ..cam.clone()
        };

        let mut pixmap = sk::Pixmap::new(render_width, render_height).ok_or_else(|| {
            RnimError::InvalidArgument(format!(
                "invalid pixel size {}x{}",
                render_width, render_height
            ))
        })?;
        pixmap.fill(color(&cam.background_color));
        draw_roots(&mut pixmap, tree, roots, &render_cam);

        if ss > 1 {
            // Downsample with high-quality filtering
            Ok(downsample_frame(&pixmap, cam.pixel_width, cam.pixel_height))
        } else {
            Ok(pixmap_to_frame(&pixmap))
        }
    }

    fn render_overlay(
        &mut self,
        tree: &MobjectTree,
        roots: &[MobjectId],
        cam: &Camera,
    ) -> Result<Frame> {
        let ss = self.supersample;
        let render_width = cam.pixel_width * ss;
        let render_height = cam.pixel_height * ss;

        let render_cam = Camera {
            pixel_width: render_width,
            pixel_height: render_height,
            ..cam.clone()
        };

        let mut pixmap = sk::Pixmap::new(render_width, render_height).ok_or_else(|| {
            RnimError::InvalidArgument(format!(
                "invalid pixel size {}x{}",
                render_width, render_height
            ))
        })?;
        draw_roots(&mut pixmap, tree, roots, &render_cam);

        if ss > 1 {
            Ok(downsample_frame(&pixmap, cam.pixel_width, cam.pixel_height))
        } else {
            Ok(pixmap_to_frame(&pixmap))
        }
    }
}
