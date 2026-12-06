//! Image mobjects and charts.
//!
//! [`ImageMobject`] loads a raster image and renders it as a grid of tiny
//! colored squares (one per pixel). [`BarChart`] draws a simple bar chart
//! from numeric data.

use crate::builder::Mobject;
use crate::geometry::polygram::{Rectangle, Square};
use crate::node::{MobjectKind, Node};
use rnim_core::color::{manim_colors::WHITE, ManimColor};
use rnim_core::Vec3;
use std::fs;
use std::path::Path;

/// An image loaded from a file, rendered as a grid of pixel squares.
///
/// Each pixel becomes a tiny [`Square`] mobject filled with the pixel's
/// color. Works best for small images and icons.
pub struct ImageMobject;

impl ImageMobject {
    /// Load an image from `path` and scale it so its height is `height`
    /// Manim units.
    ///
    /// # Errors
    /// [`RnimError::Io`] if the file cannot be read; [`RnimError::InvalidArgument`]
    /// if the image cannot be decoded.
    pub fn new<P: AsRef<Path>>(path: P, height: f64) -> Result<Mobject, rnim_core::error::RnimError> {
        let data = fs::read(path.as_ref()).map_err(rnim_core::error::RnimError::Io)?;
        let img = image::load_from_memory(&data)
            .map_err(|e| rnim_core::error::RnimError::InvalidArgument(format!("image decode: {e}")))?;
        Self::from_image(&img, height)
    }

    /// Build from an `image::DynamicImage`.
    pub fn from_image(img: &image::DynamicImage, height: f64) -> Result<Mobject, rnim_core::error::RnimError> {
        if height <= 0.0 {
            return Err(rnim_core::error::RnimError::InvalidArgument(
                "ImageMobject height must be positive".into(),
            ));
        }
        let img = img.to_rgba8();
        let (w, h) = img.dimensions();
        if w == 0 || h == 0 {
            return Err(rnim_core::error::RnimError::InvalidArgument(
                "image has zero size".into(),
            ));
        }

        let scale = height / h as f64;
        let cell_w = scale * w as f64 / w as f64; // = scale
        let cell_h = scale;

        let mut root = Mobject::from_node(Node::new(MobjectKind::Group, "ImageMobject"));

        for y in 0..h {
            for x in 0..w {
                let p = img.get_pixel(x, y);
                let a = p[3] as f64 / 255.0;
                if a < 0.01 {
                    continue; // skip fully transparent pixels
                }
                let cx = (x as f64 - w as f64 / 2.0) * cell_w;
                let cy = (h as f64 / 2.0 - y as f64 - 1.0) * cell_h;
                let sq = Square::with_side(cell_w * 0.95)
                    .set_fill(
                        ManimColor::from_rgba(
                            p[0] as f64 / 255.0,
                            p[1] as f64 / 255.0,
                            p[2] as f64 / 255.0,
                            a,
                        ),
                        a,
                    )
                    .move_to(Vec3::new(cx, cy, 0.0));
                root = root.add(sq);
            }
        }

        Ok(root)
    }
}

/// A simple vertical bar chart.
pub struct BarChart;

impl BarChart {
    /// Create a bar chart from `(label, value)` pairs.
    ///
    /// Bars grow from `y = 0` up to `value * value_scale`. The chart is
    /// centered on the origin with `width` total width.
    pub fn new(
        values: &[(&str, f64)],
        width: f64,
        height: f64,
        colors: &[ManimColor],
    ) -> Mobject {
        let n = values.len();
        if n == 0 {
            return Mobject::from_node(Node::new(MobjectKind::Group, "BarChart"));
        }

        let max_val = values.iter().map(|(_, v)| v.abs()).fold(0.0f64, f64::max).max(0.01);
        let bar_w = width / n as f64 * 0.6;
        let gap = width / n as f64 * 0.4;

        let mut root = Mobject::from_node(Node::new(MobjectKind::Group, "BarChart"));
        root.tree.set_fill(root.root, Some(WHITE), Some(0.0), false);
        root.tree.set_stroke(root.root, None, Some(0.0), None, false, false);

        for (i, (label, value)) in values.iter().enumerate() {
            let _ = label;
            let x = (i as f64 - (n - 1) as f64 / 2.0) * (bar_w + gap);
            let h = (*value / max_val) * height;
            let color = colors[i % colors.len()];

            let bar = Rectangle::new(bar_w, h.abs())
                .set_fill(color, 0.85)
                .set_stroke(WHITE, 0.5)
                .move_to(Vec3::new(x, if *value >= 0.0 { h / 2.0 } else { -h / 2.0 }, 0.0));
            root = root.add(bar);
        }

        // Axis lines
        let y_axis = crate::geometry::line::Line::new(
            Vec3::new(-width / 2.0, -height / 2.0, 0.0),
            Vec3::new(-width / 2.0, height / 2.0, 0.0),
        )
        .set_stroke(WHITE, 1.0);
        let x_axis = crate::geometry::line::Line::new(
            Vec3::new(-width / 2.0, -height / 2.0, 0.0),
            Vec3::new(width / 2.0, -height / 2.0, 0.0),
        )
        .set_stroke(WHITE, 1.0);
        root = root.add(y_axis);
        root = root.add(x_axis);

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_from_pixels() {
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]));
        let dyn_img = image::DynamicImage::ImageRgba8(img);
        let m = ImageMobject::from_image(&dyn_img, 1.0).unwrap();
        assert!(!m.tree.family_members_with_points(m.root).is_empty());
    }

    #[test]
    fn bar_chart_has_bars() {
        let data = [("A", 1.0), ("B", 2.0), ("C", 1.5)];
        let colors = [WHITE, WHITE, WHITE];
        let m = BarChart::new(&data, 4.0, 2.0, &colors);
        assert!(!m.tree.family_members_with_points(m.root).is_empty());
    }

    #[test]
    fn empty_bar_chart() {
        let m = BarChart::new(&[], 4.0, 2.0, &[]);
        assert!(m.tree.family_members_with_points(m.root).is_empty());
    }
}
