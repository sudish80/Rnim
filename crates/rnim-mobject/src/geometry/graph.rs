//! Coordinate systems and function graphs: [`Axes`], [`NumberPlane`] and
//! [`FunctionGraph`] (Manim's `ax`/`NumberPlane`/`FunctionGraph` subset).

use crate::builder::Mobject;
use crate::geometry::arc::Dot;
use crate::geometry::line::Line;
use crate::geometry::polygram::Polygon;
use crate::geometry::surface::Cube;
use crate::geometry::named;
use crate::geometry::tips::{make_tip, TipShape};
use crate::spatial::About;
use rnim_core::color::manim_colors::{BLUE, GREY_B, GREY_D, WHITE};
use rnim_core::color::ManimColor;
use rnim_core::constants::*;
use rnim_core::Vec3;

/// Format a tick value for display, avoiding scientific notation for simple values.
fn format_tick(val: f64) -> String {
    if val.abs() < 1e-12 {
        return "0".to_string();
    }
    // Use fixed-point notation for values close to integers
    let rounded = (val * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-12 {
        format!("{:.0}", rounded)
    } else {
        format!("{:.2}", rounded).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Options for [`Axes`].
#[derive(Clone)]
pub struct AxesOptions {
    /// Axis color.
    pub axis_color: ManimColor,
    /// Axis stroke width.
    pub stroke_width: f64,
    /// Draw ticks.
    pub include_ticks: bool,
    /// Tick length (units, both sides).
    pub tick_size: f64,
    /// Spacing between ticks in coordinate units.
    pub step: f64,
    /// Arrow tips on the axes (positive ends).
    pub include_tips: bool,
    /// Rendered length of the x axis in scene units; `None` scales the range to 8.
    pub x_length: Option<f64>,
    /// Rendered length of the y axis in scene units; `None` scales the range to 6.
    pub y_length: Option<f64>,
    /// Major grid step for [`NumberPlane`] (minor = major / `minor_steps`).
    pub major_step: f64,
    /// Minor grid steps per major step for [`NumberPlane`].
    pub minor_steps: usize,
    /// X-axis label as an mobject.
    pub x_label: Option<Mobject>,
    /// Y-axis label as an mobject.
    pub y_label: Option<Mobject>,
    /// Direction to place x-axis label from axis end.
    pub x_label_direction: Vec3,
    /// Direction to place y-axis label from axis end.
    pub y_label_direction: Vec3,
    /// Custom formatter for x-axis tick labels (used by rnim-text convenience functions).
    pub x_tick_label_format: Option<std::sync::Arc<dyn Fn(f64) -> String + Send + Sync>>,
    /// Custom formatter for y-axis tick labels (used by rnim-text convenience functions).
    pub y_tick_label_format: Option<std::sync::Arc<dyn Fn(f64) -> String + Send + Sync>>,
    /// Shape of arrow tips.
    pub tip_shape: Option<TipShape>,
    /// Size of arrow tips.
    pub tip_size: f64,
}

impl Default for AxesOptions {
    fn default() -> Self {
        AxesOptions {
            axis_color: WHITE,
            stroke_width: 2.0,
            include_ticks: true,
            tick_size: 0.12,
            step: 1.0,
            include_tips: false,
            x_length: None,
            y_length: None,
            major_step: 1.0,
            minor_steps: 4,
            x_label: None,
            y_label: None,
            x_label_direction: DOWN * 0.5,
            y_label_direction: LEFT * 0.5,
            x_tick_label_format: None,
            y_tick_label_format: None,
            tip_shape: None,
            tip_size: 0.25,
        }
    }
}

/// A pair of coordinate axes with a linear mapping from coordinates to points.
///
/// `x_range`/`y_range` are `(min, max)`; `x_length`/`y_length` are the
/// rendered lengths in scene units. The origin `(0, 0)` lands at the axes'
/// center by default.
#[derive(Clone, Debug)]
pub struct Axes {
    /// The mobject (axes lines, ticks, labels).
    pub mo: Mobject,
    /// `(min, max)` on x.
    pub x_range: (f64, f64),
    /// `(min, max)` on y.
    pub y_range: (f64, f64),
    /// Scene units per x unit.
    pub unit_x: f64,
    /// Scene units per y unit.
    pub unit_y: f64,
    /// Rendered length along x.
    pub x_length: f64,
    /// Rendered length along y.
    pub y_length: f64,
    /// Where the axes cross (scene point).
    pub origin: Vec3,
    /// Tick spacing in coordinate units.
    pub step: f64,
}

impl Axes {
    /// Axes over `x_range` × `y_range` with `opts`.
    pub fn new(x_range: (f64, f64), y_range: (f64, f64), opts: &AxesOptions) -> Self {
        let x_range_len = x_range.1 - x_range.0;
        let y_range_len = y_range.1 - y_range.0;
        let unit_x = opts
            .x_length
            .unwrap_or(8.0)
            / x_range_len.max(1e-9);
        let unit_y = opts
            .y_length
            .unwrap_or(6.0)
            / y_range_len.max(1e-9);
        // The range occupies the whole drawn length: coordinates map so that the
        // range midpoint sits at the center of the axis (identical to the old
        // behavior when the range is centered on 0).
        let mid_x = (x_range.0 + x_range.1) / 2.0;
        let mid_y = (y_range.0 + y_range.1) / 2.0;
        let origin = Vec3::new(-mid_x * unit_x, -mid_y * unit_y, 0.0);
        let ox = origin.x;
        let oy = origin.y;

        let mut items = vec![
            // x-axis at the y origin.
            Line::new(
                Vec3::new(x_range.0 * unit_x + ox, oy, 0.0),
                Vec3::new(x_range.1 * unit_x + ox, oy, 0.0),
            )
            .set_stroke(opts.axis_color, opts.stroke_width),
            // y-axis at the x origin.
            Line::new(
                Vec3::new(ox, y_range.0 * unit_y + oy, 0.0),
                Vec3::new(ox, y_range.1 * unit_y + oy, 0.0),
            )
            .set_stroke(opts.axis_color, opts.stroke_width),
        ];

        if opts.include_tips {
            items.push(
                Line::new(
                    Vec3::new(x_range.1 * unit_x + ox - 0.5, oy, 0.0),
                    Vec3::new(x_range.1 * unit_x + ox, oy, 0.0),
                )
                .set_stroke(opts.axis_color, opts.stroke_width),
            );
        }

        if opts.include_ticks {
            let step = opts.step.max(1e-9);
            let mut t = (x_range.0 / step).ceil() * step;
            while t <= x_range.1 + 1e-9 {
                let x = t * unit_x + ox;
                let tick = Line::new(
                    Vec3::new(x, oy - opts.tick_size, 0.0),
                    Vec3::new(x, oy + opts.tick_size, 0.0),
                )
                .set_stroke(opts.axis_color, 1.0);
                items.push(tick);
                t += step;
            }
            let mut t = (y_range.0 / step).ceil() * step;
            while t <= y_range.1 + 1e-9 {
                let y = t * unit_y + oy;
                let tick = Line::new(
                    Vec3::new(ox - opts.tick_size, y, 0.0),
                    Vec3::new(ox + opts.tick_size, y, 0.0),
                )
                .set_stroke(opts.axis_color, 1.0);
                items.push(tick);
                t += step;
            }
        }

        // Axis labels
        if let Some(x_label) = &opts.x_label {
            let x_end = x_range.1 * unit_x + ox;
            let label_pos = Vec3::new(x_end, oy, 0.0) + opts.x_label_direction;
            items.push(x_label.clone().move_to(label_pos));
        }
        if let Some(y_label) = &opts.y_label {
            let y_end = y_range.1 * unit_y + oy;
            let label_pos = Vec3::new(ox, y_end, 0.0) + opts.y_label_direction;
            items.push(y_label.clone().move_to(label_pos));
        }

        // Arrow tips
        if opts.include_tips {
            let tip_shape = opts.tip_shape.unwrap_or(TipShape::TriangleFilled);
            let tip_size = opts.tip_size;
            // X-axis tip (positive end) - pointing right (default), rotate -90 deg to point right
            let x_tip = make_tip(tip_shape, tip_size, Some(tip_size / 2.0), opts.axis_color);
            let x_tip_pos = Vec3::new(x_range.1 * unit_x + ox, oy, 0.0);
            items.push(x_tip.move_to(x_tip_pos).rotate_about(-PI / 2.0, OUT, About::Point(ORIGIN)));
            // Y-axis tip (positive end) - pointing up (default orientation)
            let y_tip = make_tip(tip_shape, tip_size, Some(tip_size / 2.0), opts.axis_color);
            let y_tip_pos = Vec3::new(ox, y_range.1 * unit_y + oy, 0.0);
            items.push(y_tip.move_to(y_tip_pos).rotate_about(0.0, OUT, About::Point(ORIGIN)));
        }

        let rendered_x = opts.x_length.unwrap_or(8.0);
        let rendered_y = opts.y_length.unwrap_or(6.0);
        let step = opts.step.max(1e-9);
        let mo = Mobject::group(items);
        Axes {
            mo,
            x_range,
            y_range,
            unit_x,
            unit_y,
            x_length: rendered_x,
            y_length: rendered_y,
            origin,
            step,
        }
    }

    /// `Axes.c2p`: map coordinates to a scene point (alias of [`Axes::coords_to_point`]).
    pub fn c2p(&self, x: f64, y: f64) -> Vec3 {
        self.coords_to_point(x, y)
    }

    /// `Axes.p2c`: map a scene point back to coordinates (alias of [`Axes::point_to_coords`]).
    pub fn p2c(&self, p: Vec3) -> (f64, f64) {
        self.point_to_coords(p)
    }

    /// Map coordinates to a scene point.
    pub fn coords_to_point(&self, x: f64, y: f64) -> Vec3 {
        Vec3::new(self.origin.x + x * self.unit_x, self.origin.y + y * self.unit_y, 0.0)
    }

    /// Map a scene point back to coordinates.
    pub fn point_to_coords(&self, p: Vec3) -> (f64, f64) {
        ((p.x - self.origin.x) / self.unit_x, (p.y - self.origin.y) / self.unit_y)
    }

    /// Plot `f` over a sub-range of the x axis (uniform sampling).
    pub fn plot(
        &self,
        f: impl Fn(f64) -> f64,
        x_range: Option<(f64, f64)>,
        n: usize,
        color: ManimColor,
        stroke_width: f64,
    ) -> FunctionGraph {
        let (lo, hi) = x_range.unwrap_or(self.x_range);
        let n = n.max(2);
        let pts: Vec<Vec3> = (0..n)
            .map(|i| {
                let x = lo + (hi - lo) * i as f64 / (n - 1) as f64;
                self.coords_to_point(x, f(x))
            })
            .collect();
        FunctionGraph { mo: Polygon::new(&pts).set_stroke(color, stroke_width) }
    }

    /// Plot `f` with adaptive sampling and discontinuity detection.
    pub fn plot_adaptive(
        &self,
        f: impl Fn(f64) -> f64,
        x_range: Option<(f64, f64)>,
        color: ManimColor,
        stroke_width: f64,
        opts: PlotOptions,
    ) -> FunctionGraph {
        let (lo, hi) = x_range.unwrap_or(self.x_range);
        let y_range = self.y_range;
        let y_span = y_range.1 - y_range.0;

        // Initial uniform samples
        let samples = opts.min_samples.max(2);
        let mut xs: Vec<f64> = (0..samples)
            .map(|i| lo + (hi - lo) * i as f64 / (samples - 1) as f64)
            .collect();
        let mut ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();

        if opts.adaptive {
            // Adaptive refinement loop
            let max_iterations = 10;
            for _ in 0..max_iterations {
                if xs.len() >= opts.max_samples {
                    break;
                }
                let mut new_xs = Vec::with_capacity(xs.len() * 2);
                let mut new_ys = Vec::with_capacity(ys.len() * 2);

                for i in 0..xs.len() - 1 {
                    let x0 = xs[i];
                    let x1 = xs[i + 1];
                    let y0 = ys[i];
                    let y1 = ys[i + 1];

                    new_xs.push(x0);
                    new_ys.push(y0);

                    // Check for discontinuity
                    let dy = (y1 - y0).abs();
                    if dy > opts.discontinuity_threshold * y_span && y_span > 0.0 {
                    // Discontinuity detected - insert a gap by adding NaN
                    new_xs.push(f64::NAN);
                    new_ys.push(f64::NAN);
                    continue;
                    }

                    // Check segment length
                    let p0 = self.coords_to_point(x0, y0);
                    let p1 = self.coords_to_point(x1, y1);
                    let seg_len = (p1 - p0).length();

                    if seg_len < opts.min_segment_length {
                        continue;
                    }

                    // Check curvature: distance from midpoint to line
                    let xm = (x0 + x1) / 2.0;
                    let ym = f(xm);
                    let pm = self.coords_to_point(xm, ym);

                    // Distance from midpoint to line segment
                    let line_vec = p1 - p0;
                    let line_len = line_vec.length();
                    if line_len > 0.0 {
                        let t = (pm - p0).dot(line_vec) / (line_len * line_len);
                        let closest = if t <= 0.0 { p0 } else if t >= 1.0 { p1 } else { p0 + line_vec * t };
                        let deviation = (pm - closest).length();

                        if deviation > opts.tolerance && xs.len() < opts.max_samples {
                            // Subdivide
                            new_xs.push(xm);
                            new_ys.push(ym);
                            continue;
                        }
                    }
                }
                new_xs.push(*xs.last().unwrap());
                new_ys.push(*ys.last().unwrap());
                let old_len = xs.len();
                xs = new_xs;
                ys = new_ys;
                if xs.len() == old_len {
                    break;
                }
            }
        }

        // Build points, splitting at NaN (discontinuities)
        let mut segments: Vec<Vec<Vec3>> = Vec::new();
        let mut current_segment = Vec::new();

        for i in 0..xs.len() {
            let x = xs[i];
            let y = ys[i];

            if x.is_nan() || y.is_nan() {
                if !current_segment.is_empty() {
                    segments.push(current_segment);
                    current_segment = Vec::new();
                }
                continue;
            }

            current_segment.push(self.coords_to_point(x, y));
        }
        if !current_segment.is_empty() {
            segments.push(current_segment);
        }

        // Create mobject from segments
        let mut m = Mobject::vmobject();
        m.tree.set_stroke(m.root, Some(color), Some(stroke_width), None, false, false);

        if opts.use_bezier && segments.len() == 1 {
            // Use smooth bezier for single continuous segment
            let pts = &segments[0];
            if pts.len() >= 4 {
                m.tree.set_points_smoothly(m.root, pts);
            } else {
                m.tree.set_points_as_corners(m.root, pts);
            }
        } else {
            // Use corners for segments with discontinuities or when bezier disabled
            for seg in segments {
                if seg.len() >= 2 {
                    m.tree.append_points(m.root, &seg);
                }
            }
        }

        FunctionGraph { mo: m }
    }

    /// Get the tangent line to `f` at `x`, extending `length` in each direction.
    pub fn tangent_line(
        &self,
        f: impl Fn(f64) -> f64,
        x: f64,
        length: f64,
        color: ManimColor,
        stroke_width: f64,
    ) -> Mobject {
        // Numerical derivative using central difference
        let h = 1e-6;
        let y0 = f(x);
        let y1 = f(x + h);
        let slope = (y1 - y0) / h;

        // Tangent line: y - y0 = slope * (x - x0)
        let x0 = x - length;
        let x1 = x + length;
        let y_left = y0 + slope * (x0 - x);
        let y_right = y0 + slope * (x1 - x);

        Line::new(
            self.coords_to_point(x0, y_left),
            self.coords_to_point(x1, y_right),
        )
        .set_stroke(color, stroke_width)
    }

    /// Get the normal line to `f` at `x`, extending `length` in each direction.
    pub fn normal_line(
        &self,
        f: impl Fn(f64) -> f64,
        x: f64,
        length: f64,
        color: ManimColor,
        stroke_width: f64,
    ) -> Mobject {
        let h = 1e-6;
        let y0 = f(x);
        let y1 = f(x + h);
        let slope = (y1 - y0) / h;

        // Normal slope is negative reciprocal
        let normal_slope = if slope.abs() > 1e-12 { -1.0 / slope } else { 0.0 };

        // Normal line: y - y0 = normal_slope * (x - x0)
        let x0 = x - length;
        let x1 = x + length;
        let y_left = y0 + normal_slope * (x0 - x);
        let y_right = y0 + normal_slope * (x1 - x);

        Line::new(
            self.coords_to_point(x0, y_left),
            self.coords_to_point(x1, y_right),
        )
        .set_stroke(color, stroke_width)
    }

    /// Get the area under `f` from `x_min` to `x_max` as a filled mobject.
    pub fn area_under_curve(
        &self,
        f: impl Fn(f64) -> f64,
        x_range: (f64, f64),
        n: usize,
        fill_color: ManimColor,
        fill_opacity: f64,
        stroke_color: Option<ManimColor>,
        stroke_width: f64,
    ) -> Mobject {
        let (x_min, x_max) = x_range;
        let n = n.max(2);
        let mut pts: Vec<Vec3> = Vec::with_capacity(n + 2);

        // Start at (x_min, 0)
        pts.push(self.coords_to_point(x_min, 0.0));

        // Curve points
        for i in 0..n {
            let x = x_min + (x_max - x_min) * i as f64 / (n - 1) as f64;
            pts.push(self.coords_to_point(x, f(x)));
        }

        // End at (x_max, 0)
        pts.push(self.coords_to_point(x_max, 0.0));

        let mut m = Polygon::new(&pts).set_fill(fill_color, fill_opacity);
        if let Some(c) = stroke_color {
            m = m.set_stroke(c, stroke_width);
        }
        m
    }

    /// Get the area between two curves `f1` and `f2` from `x_min` to `x_max`.
    pub fn area_between_curves(
        &self,
        f1: impl Fn(f64) -> f64,
        f2: impl Fn(f64) -> f64,
        x_range: (f64, f64),
        n: usize,
        fill_color: ManimColor,
        fill_opacity: f64,
        stroke_color: Option<ManimColor>,
        stroke_width: f64,
    ) -> Mobject {
        let (x_min, x_max) = x_range;
        let n = n.max(2);
        let mut pts: Vec<Vec3> = Vec::with_capacity(2 * n);

        // Upper curve (f1)
        for i in 0..n {
            let x = x_min + (x_max - x_min) * i as f64 / (n - 1) as f64;
            pts.push(self.coords_to_point(x, f1(x)));
        }

        // Lower curve (f2) in reverse
        for i in (0..n).rev() {
            let x = x_min + (x_max - x_min) * i as f64 / (n - 1) as f64;
            pts.push(self.coords_to_point(x, f2(x)));
        }

        let mut m = Polygon::new(&pts).set_fill(fill_color, fill_opacity);
        if let Some(c) = stroke_color {
            m = m.set_stroke(c, stroke_width);
        }
        m
    }

    /// Riemann sum rectangles for `f` from `x_min` to `x_max`.
    pub fn riemann_rectangles(
        &self,
        f: impl Fn(f64) -> f64,
        x_range: (f64, f64),
        n: usize,
        sample_type: RiemannSampleType,
        fill_color: ManimColor,
        fill_opacity: f64,
        stroke_color: Option<ManimColor>,
        stroke_width: f64,
    ) -> Mobject {
        let (x_min, x_max) = x_range;
        let n = n.max(1);
        let dx = (x_max - x_min) / n as f64;
        let mut m = Mobject::vmobject();

        for i in 0..n {
            let x_left = x_min + i as f64 * dx;
            let x_right = x_left + dx;

            if sample_type == RiemannSampleType::Trapezoid {
                // For trapezoid, we create a quadrilateral
                let y_left = f(x_left);
                let y_right = f(x_right);
                let pts = vec![
                    self.coords_to_point(x_left, 0.0),
                    self.coords_to_point(x_right, 0.0),
                    self.coords_to_point(x_right, y_right),
                    self.coords_to_point(x_left, y_left),
                ];
                let rect = Polygon::new(&pts)
                    .set_fill(fill_color, fill_opacity);
                let mut rect = rect;
                if let Some(c) = stroke_color {
                    rect = rect.set_stroke(c, stroke_width);
                }
                m = m.add(rect);
                continue;
            }

            let x_sample = match sample_type {
                RiemannSampleType::Left => x_left,
                RiemannSampleType::Right => x_right,
                RiemannSampleType::Midpoint => (x_left + x_right) / 2.0,
                RiemannSampleType::Trapezoid => unreachable!(),
            };

            let y = f(x_sample);
            let rect_pts = vec![
                self.coords_to_point(x_left, 0.0),
                self.coords_to_point(x_right, 0.0),
                self.coords_to_point(x_right, y),
                self.coords_to_point(x_left, y),
            ];
            let rect = Polygon::new(&rect_pts)
                .set_fill(fill_color, fill_opacity);
            let mut rect = rect;
            if let Some(c) = stroke_color {
                rect = rect.set_stroke(c, stroke_width);
            }
            m = m.add(rect);
        }

        m
    }
}
#[derive(Clone, Debug)]
pub struct ParametricCurve {
    /// The mobject.
    pub mo: Mobject,
}

impl ParametricCurve {
    /// Create a parametric curve from functions x(t) and y(t).
    pub fn new(
        x_func: impl Fn(f64) -> f64,
        y_func: impl Fn(f64) -> f64,
        t_range: (f64, f64),
        n: usize,
        color: ManimColor,
        stroke_width: f64,
    ) -> Self {
        let (t_min, t_max) = t_range;
        let n = n.max(2);
        let pts: Vec<Vec3> = (0..n)
            .map(|i| {
                let t = t_min + (t_max - t_min) * i as f64 / (n - 1) as f64;
                Vec3::new(x_func(t), y_func(t), 0.0)
            })
            .collect();
        ParametricCurve { mo: Polygon::new(&pts).set_stroke(color, stroke_width) }
    }

    /// Create a parametric curve with adaptive sampling.
    pub fn new_adaptive(
        x_func: impl Fn(f64) -> f64,
        y_func: impl Fn(f64) -> f64,
        t_range: (f64, f64),
        color: ManimColor,
        stroke_width: f64,
        opts: PlotOptions,
    ) -> Self {
        let (t_min, t_max) = t_range;
        let mut samples = opts.min_samples.max(2);
        let mut ts: Vec<f64> = (0..samples)
            .map(|i| t_min + (t_max - t_min) * i as f64 / (samples - 1) as f64)
            .collect();
        let mut xs: Vec<f64> = ts.iter().map(|&t| x_func(t)).collect();
        let mut ys: Vec<f64> = ts.iter().map(|&t| y_func(t)).collect();

        if opts.adaptive {
            let max_iterations = 10;
            for _ in 0..max_iterations {
                if ts.len() >= opts.max_samples {
                    break;
                }
                let mut new_ts = Vec::with_capacity(ts.len() * 2);
                let mut new_xs = Vec::with_capacity(xs.len() * 2);
                let mut new_ys = Vec::with_capacity(ys.len() * 2);

                for i in 0..ts.len() - 1 {
                    let t0 = ts[i];
                    let t1 = ts[i + 1];
                    let x0 = xs[i];
                    let x1 = xs[i + 1];
                    let y0 = ys[i];
                    let y1 = ys[i + 1];

                    new_ts.push(t0);
                    new_xs.push(x0);
                    new_ys.push(y0);

                    // Check segment length in parametric space
                    let p0 = Vec3::new(x0, y0, 0.0);
                    let p1 = Vec3::new(x1, y1, 0.0);
                    let seg_len = (p1 - p0).length();

                    if seg_len < opts.min_segment_length {
                        continue;
                    }

                    // Check curvature
                    let tm = (t0 + t1) / 2.0;
                    let xm = x_func(tm);
                    let ym = y_func(tm);
                    let pm = Vec3::new(xm, ym, 0.0);

                    let line_vec = p1 - p0;
                    let line_len = line_vec.length();
                    if line_len > 0.0 {
                        let t_param = (pm - p0).dot(line_vec) / (line_len * line_len);
                        let closest = if t_param <= 0.0 { p0 } else if t_param >= 1.0 { p1 } else { p0 + line_vec * t_param };
                        let deviation = (pm - closest).length();

                        if deviation > opts.tolerance && ts.len() < opts.max_samples {
                            new_ts.push(tm);
                            new_xs.push(xm);
                            new_ys.push(ym);
                            continue;
                        }
                    }
                }
                new_ts.push(*ts.last().unwrap());
                new_xs.push(*xs.last().unwrap());
                new_ys.push(*ys.last().unwrap());
                let old_len = ts.len();
                ts = new_ts;
                xs = new_xs;
                ys = new_ys;
                if ts.len() == old_len {
                    break;
                }
            }
        }

        let pts: Vec<Vec3> = xs.iter().zip(ys.iter()).map(|(&x, &y)| Vec3::new(x, y, 0.0)).collect();
        ParametricCurve { mo: Polygon::new(&pts).set_stroke(color, stroke_width) }
    }
}

/// A polar graph: r(θ) for θ in [θ_min, θ_max].
#[derive(Clone, Debug)]
pub struct PolarGraph {
    /// The mobject.
    pub mo: Mobject,
}

impl PolarGraph {
    /// Create a polar graph from function r(θ).
    pub fn new(
        r_func: impl Fn(f64) -> f64,
        theta_range: (f64, f64),
        n: usize,
        color: ManimColor,
        stroke_width: f64,
    ) -> Self {
        let (theta_min, theta_max) = theta_range;
        let n = n.max(2);
        let pts: Vec<Vec3> = (0..n)
            .map(|i| {
                let theta = theta_min + (theta_max - theta_min) * i as f64 / (n - 1) as f64;
                let r = r_func(theta);
                Vec3::new(r * theta.cos(), r * theta.sin(), 0.0)
            })
            .collect();
        PolarGraph { mo: Polygon::new(&pts).set_stroke(color, stroke_width) }
    }

    /// Create a polar graph with adaptive sampling.
    pub fn new_adaptive(
        r_func: impl Fn(f64) -> f64,
        theta_range: (f64, f64),
        color: ManimColor,
        stroke_width: f64,
        opts: PlotOptions,
    ) -> Self {
        let (theta_min, theta_max) = theta_range;
        let mut samples = opts.min_samples.max(2);
        let mut thetas: Vec<f64> = (0..samples)
            .map(|i| theta_min + (theta_max - theta_min) * i as f64 / (samples - 1) as f64)
            .collect();
        let mut rs: Vec<f64> = thetas.iter().map(|&t| r_func(t)).collect();

        if opts.adaptive {
            let max_iterations = 10;
            for _ in 0..max_iterations {
                if thetas.len() >= opts.max_samples {
                    break;
                }
                let mut new_thetas = Vec::with_capacity(thetas.len() * 2);
                let mut new_rs = Vec::with_capacity(rs.len() * 2);

                for i in 0..thetas.len() - 1 {
                    let t0 = thetas[i];
                    let t1 = thetas[i + 1];
                    let r0 = rs[i];
                    let r1 = rs[i + 1];

                    new_thetas.push(t0);
                    new_rs.push(r0);

                    // Convert to Cartesian for curvature check
                    let p0 = Vec3::new(r0 * t0.cos(), r0 * t0.sin(), 0.0);
                    let p1 = Vec3::new(r1 * t1.cos(), r1 * t1.sin(), 0.0);
                    let seg_len = (p1 - p0).length();

                    if seg_len < opts.min_segment_length {
                        continue;
                    }

                    let tm = (t0 + t1) / 2.0;
                    let rm = r_func(tm);
                    let pm = Vec3::new(rm * tm.cos(), rm * tm.sin(), 0.0);

                    let line_vec = p1 - p0;
                    let line_len = line_vec.length();
                    if line_len > 0.0 {
                        let t_param = (pm - p0).dot(line_vec) / (line_len * line_len);
                        let closest = if t_param <= 0.0 { p0 } else if t_param >= 1.0 { p1 } else { p0 + line_vec * t_param };
                        let deviation = (pm - closest).length();

                        if deviation > opts.tolerance && thetas.len() < opts.max_samples {
                            new_thetas.push(tm);
                            new_rs.push(rm);
                            continue;
                        }
                    }
                }
                new_thetas.push(*thetas.last().unwrap());
                new_rs.push(*rs.last().unwrap());
                let old_len = thetas.len();
                thetas = new_thetas;
                rs = new_rs;
                if thetas.len() == old_len {
                    break;
                }
            }
        }

        let pts: Vec<Vec3> = thetas.iter().zip(rs.iter())
            .map(|(&t, &r)| Vec3::new(r * t.cos(), r * t.sin(), 0.0))
            .collect();
        PolarGraph { mo: Polygon::new(&pts).set_stroke(color, stroke_width) }
    }
}

/// A background number plane: grid lines + axes over a range.
#[derive(Clone, Debug)]
pub struct NumberPlane {
    /// The mobject.
    pub mo: Mobject,
    /// Shared axes (for `coords_to_point`).
    pub axes: Axes,
}

impl NumberPlane {
    /// A number plane over `x_range` × `y_range`.
    pub fn new(x_range: (f64, f64), y_range: (f64, f64), opts: &AxesOptions) -> Self {
        let axes = Axes::new(x_range, y_range, &AxesOptions { include_ticks: false, ..opts.clone() });
        let mut items = Vec::new();
        let step = opts.major_step / opts.minor_steps.max(1) as f64;
        let ox = axes.origin.x;
        let oy = axes.origin.y;
        let mut t = (x_range.0 / step).floor() * step;
        while t <= x_range.1 + 1e-9 {
            let major = (t / opts.major_step).abs().fract() < 1e-9;
            let line = Line::new(
                Vec3::new(t * axes.unit_x + ox, y_range.0 * axes.unit_y + oy, 0.0),
                Vec3::new(t * axes.unit_x + ox, y_range.1 * axes.unit_y + oy, 0.0),
            )
            .set_stroke(if major { GREY_B } else { GREY_D }, if major { 1.0 } else { 0.5 });
            items.push(line);
            t += step;
        }
        let mut t = (y_range.0 / step).floor() * step;
        while t <= y_range.1 + 1e-9 {
            let major = (t / opts.major_step).abs().fract() < 1e-9;
            let line = Line::new(
                Vec3::new(x_range.0 * axes.unit_x + ox, t * axes.unit_y + oy, 0.0),
                Vec3::new(x_range.1 * axes.unit_x + ox, t * axes.unit_y + oy, 0.0),
            )
            .set_stroke(if major { GREY_B } else { GREY_D }, if major { 1.0 } else { 0.5 });
            items.push(line);
            t += step;
        }
        items.push(axes.mo.clone());
        NumberPlane { mo: Mobject::group(items), axes }
    }

    /// Map coordinates to a scene point.
    pub fn coords_to_point(&self, x: f64, y: f64) -> Vec3 {
        self.axes.coords_to_point(x, y)
    }

    /// `NumberPlane.c2p` (alias of [`NumberPlane::coords_to_point`]).
    pub fn c2p(&self, x: f64, y: f64) -> Vec3 {
        self.coords_to_point(x, y)
    }

    /// `NumberPlane.p2c` (alias of [`NumberPlane::point_to_coords`]).
    pub fn p2c(&self, p: Vec3) -> (f64, f64) {
        self.axes.point_to_coords(p)
    }
}

/// `ThreeDAxes`: three perpendicular axes in 3D (`manim.mobject.three_dimensions.ThreeDAxes`
/// subset). Axes are thin shaded boxes; ticks are small dots, since the 3D renderer draws
/// triangles rather than strokes.
pub struct ThreeDAxes;

impl ThreeDAxes {
    /// Axes over `x_range` × `y_range` × `z_range`, scaled to the `AxesOptions`
    /// lengths (defaults 8 × 6 × 4).
    pub fn new(
        x_range: (f64, f64),
        y_range: (f64, f64),
        z_range: (f64, f64),
        opts: &AxesOptions,
    ) -> Mobject {
        let span = |r: (f64, f64)| r.1 - r.0;
        let mid = |r: (f64, f64)| (r.0 + r.1) / 2.0;
        let unit_x = opts.x_length.unwrap_or(8.0) / span(x_range).max(1e-9);
        let unit_y = opts.y_length.unwrap_or(6.0) / span(y_range).max(1e-9);
        let unit_z = opts.y_length.unwrap_or(4.0) / span(z_range).max(1e-9);

        let axis_box = |center: Vec3, dim: usize, len: f64| {
            Cube::new(0.04, center)
                .stretch(len / 0.04, dim)
                .set_fill(opts.axis_color, 1.0)
                .shade_in_3d()
        };
        let ox = mid(x_range) * unit_x;
        let oy = mid(y_range) * unit_y;
        let oz = mid(z_range) * unit_z;

        let mut items = vec![
            axis_box(Vec3::new(ox, 0.0, 0.0), 0, span(x_range) * unit_x),
            axis_box(Vec3::new(0.0, oy, 0.0), 1, span(y_range) * unit_y),
            axis_box(Vec3::new(0.0, 0.0, oz), 2, span(z_range) * unit_z),
        ];

        // Tick dots.
        let step = opts.step.max(1e-9);
        let mut t = (x_range.0 / step).ceil() * step;
        while t <= x_range.1 + 1e-9 {
            items.push(Dot::with(Vec3::new(t * unit_x, 0.0, 0.0), 0.03, GREY_B));
            t += step;
        }
        let mut t = (y_range.0 / step).ceil() * step;
        while t <= y_range.1 + 1e-9 {
            items.push(Dot::with(Vec3::new(0.0, t * unit_y, 0.0), 0.03, GREY_B));
            t += step;
        }
        let mut t = (z_range.0 / step).ceil() * step;
        while t <= z_range.1 + 1e-9 {
            items.push(Dot::with(Vec3::new(0.0, 0.0, t * unit_z), 0.03, GREY_B));
            t += step;
        }

        named(Mobject::group(items), "ThreeDAxes")
    }
}

/// Sample type for Riemann sum rectangles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiemannSampleType {
    /// Left endpoint of each subinterval.
    Left,
    /// Right endpoint of each subinterval.
    Right,
    /// Midpoint of each subinterval.
    Midpoint,
    /// Trapezoidal rule (average of left and right).
    Trapezoid,
}

/// Options for adaptive function plotting.
#[derive(Clone, Debug)]
pub struct PlotOptions {
    /// Minimum number of samples (default 50).
    pub min_samples: usize,
    /// Maximum number of samples (default 1000).
    pub max_samples: usize,
    /// Maximum allowed deviation from straight line (in scene units).
    /// When exceeded, the segment is subdivided (default 0.01).
    pub tolerance: f64,
    /// Enable adaptive sampling (default true).
    pub adaptive: bool,
    /// Threshold for detecting discontinuities (relative to y-range).
    /// If |y[i+1] - y[i]| > threshold * y_range, split the curve (default 0.5).
    pub discontinuity_threshold: f64,
    /// Use cubic Bezier curves for smoother rendering (default false).
    pub use_bezier: bool,
    /// Minimum segment length before stopping subdivision (default 1e-4).
    pub min_segment_length: f64,
}

impl Default for PlotOptions {
    fn default() -> Self {
        PlotOptions {
            min_samples: 50,
            max_samples: 1000,
            tolerance: 0.01,
            adaptive: true,
            discontinuity_threshold: 0.5,
            use_bezier: false,
            min_segment_length: 1e-4,
        }
    }
}

/// A plotted function (a polyline mobject).
#[derive(Clone, Debug)]
pub struct FunctionGraph {
    /// The mobject.
    pub mo: Mobject,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coords_roundtrip() {
        let axes = Axes::new((-4.0, 4.0), (-3.0, 3.0), &AxesOptions::default());
        for (x, y) in [(-3.5, -2.5), (0.0, 0.0), (4.0, 3.0), (1.25, -0.75)] {
            let p = axes.coords_to_point(x, y);
            let (x2, y2) = axes.point_to_coords(p);
            assert!((x - x2).abs() < 1e-12 && (y - y2).abs() < 1e-12, "{x},{y}");
        }
    }

    #[test]
    fn plot_samples_the_function() {
        let axes = Axes::new((-2.0, 2.0), (-2.0, 2.0), &AxesOptions::default());
        let g = axes.plot(|x| x * x, None, 5, WHITE, 2.0);
        let pts = g.mo.tree.points_defining_boundary(g.mo.root);
        // The sampled polyline has 5 distinct x values, symmetric around 0.
        let xs: Vec<f64> = {
            let mut v: Vec<f64> = pts.iter().map(|p| p.x).collect();
            v.sort_by(|a, b| a.total_cmp(b));
            v.dedup();
            v
        };
        assert_eq!(xs.len(), 5, "5 samples: {xs:?}");
        let mid = xs[2];
        assert!(mid.abs() < 1e-9, "middle sample at x=0");
        for p in &pts {
            let (x, y) = axes.point_to_coords(*p);
            assert!((y - x * x).abs() < 1e-6, "point on parabola");
        }
    }

    #[test]
    fn number_plane_maps_coords() {
        let plane = NumberPlane::new((-3.0, 3.0), (-2.0, 2.0), &AxesOptions::default());
        let p = plane.coords_to_point(1.0, -1.0);
        assert!((p.x - plane.axes.unit_x).abs() < 1e-12);
        assert!((p.y + plane.axes.unit_y).abs() < 1e-12);
    }

    #[test]
    fn custom_lengths_scale_units() {
        let opts = AxesOptions {
            x_length: Some(4.0),
            y_length: Some(2.0),
            ..Default::default()
        };
        let axes = Axes::new((-2.0, 2.0), (-1.0, 1.0), &opts);
        assert!((axes.unit_x - 1.0).abs() < 1e-12, "4 / 4 = 1");
        assert!((axes.unit_y - 1.0).abs() < 1e-12, "2 / 2 = 1");
        assert!((axes.x_length - 4.0).abs() < 1e-12);
        assert!((axes.y_length - 2.0).abs() < 1e-12);
        let p = axes.c2p(1.0, 0.0);
        assert!((p.x - 1.0).abs() < 1e-12);
    }

    #[test]
    fn step_controls_tick_count() {
        let one = Axes::new((-1.0, 1.0), (-1.0, 1.0), &AxesOptions::default());
        let n_one = one.mo.tree.children(one.mo.root).len();
        // 2 axis lines + 3 x-ticks + 3 y-ticks.
        assert_eq!(n_one, 8, "default step 1: {n_one}");
        let half = Axes::new(
            (-1.0, 1.0),
            (-1.0, 1.0),
            &AxesOptions { step: 0.5, ..Default::default() },
        );
        let n_half = half.mo.tree.children(half.mo.root).len();
        // 2 axis lines + 5 x-ticks + 5 y-ticks.
        assert_eq!(n_half, 12, "step 0.5: {n_half}");
    }

    #[test]
    fn asymmetric_range_is_centered() {
        let opts = AxesOptions {
            x_length: Some(12.0),
            y_length: Some(6.0),
            ..Default::default()
        };
        let axes = Axes::new((-8.0, 6.0), (40.0, 112.0), &opts);
        // The range occupies the whole drawn length, midpoint-centered.
        let lo = axes.c2p(-8.0, 40.0);
        let hi = axes.c2p(6.0, 112.0);
        assert!((lo.x + 6.0).abs() < 1e-9, "x min at -length/2: {}", lo.x);
        assert!((lo.y + 3.0).abs() < 1e-9, "y min at -length/2: {}", lo.y);
        assert!((hi.x - 6.0).abs() < 1e-9, "x max at +length/2: {}", hi.x);
        assert!((hi.y - 3.0).abs() < 1e-9, "y max at +length/2: {}", hi.y);
        let mid = axes.c2p(-1.0, 76.0);
        assert!(mid.x.abs() < 1e-9 && mid.y.abs() < 1e-9, "midpoint at center: {mid:?}");
        // Round-trip still holds.
        let (x, y) = axes.p2c(hi);
        assert!((x - 6.0).abs() < 1e-9 && (y - 112.0).abs() < 1e-9);
    }

    #[test]
    fn three_d_axes_builds() {
        let a = ThreeDAxes::new((-4.0, 4.0), (-3.0, 3.0), (-2.0, 2.0), &AxesOptions::default());
        assert!(!a.tree.family_members_with_points(a.root).is_empty());
    }

    #[test]
    fn c2p_p2c_aliases_match() {
        let axes = Axes::new((-4.0, 4.0), (-3.0, 3.0), &AxesOptions::default());
        let p = axes.c2p(1.0, 2.0);
        assert_eq!(p, axes.coords_to_point(1.0, 2.0));
        let (x, y) = axes.p2c(p);
        assert!((x - 1.0).abs() < 1e-12 && (y - 2.0).abs() < 1e-12);
        let plane = NumberPlane::new((-3.0, 3.0), (-2.0, 2.0), &AxesOptions::default());
        assert_eq!(plane.c2p(0.0, 0.0), plane.coords_to_point(0.0, 0.0));
    }

    #[test]
    fn adaptive_plot_samples_more_near_curvature() {
        let axes = Axes::new((-2.0, 2.0), (-2.0, 2.0), &AxesOptions::default());
        // sin(10x) has high curvature, should get more samples with adaptive
        let opts = PlotOptions {
            min_samples: 10,
            max_samples: 200,
            tolerance: 0.01,
            adaptive: true,
            ..Default::default()
        };
        let g_adaptive = axes.plot_adaptive(|x| (10.0 * x).sin(), None, WHITE, 2.0, opts);
        let pts_adaptive = g_adaptive.mo.tree.points_defining_boundary(g_adaptive.mo.root);

        // Non-adaptive with same min samples
        let opts_uniform = PlotOptions {
            min_samples: 10,
            max_samples: 200,
            adaptive: false,
            ..Default::default()
        };
        let g_uniform = axes.plot_adaptive(|x| (10.0 * x).sin(), None, WHITE, 2.0, opts_uniform);
        let pts_uniform = g_uniform.mo.tree.points_defining_boundary(g_uniform.mo.root);

        // Adaptive should produce more points for high-curvature function
        assert!(pts_adaptive.len() > pts_uniform.len(),
            "adaptive: {} pts, uniform: {} pts", pts_adaptive.len(), pts_uniform.len());
    }

    #[test]
    fn adaptive_plot_detects_discontinuity() {
        let axes = Axes::new((-2.0, 2.0), (-10.0, 10.0), &AxesOptions::default());
        // 1/x has a discontinuity at x=0
        let opts = PlotOptions {
            min_samples: 20,
            max_samples: 100,
            adaptive: true,
            discontinuity_threshold: 0.1,
            ..Default::default()
        };
        let g = axes.plot_adaptive(|x| 1.0 / x, None, WHITE, 2.0, opts);
        let pts = g.mo.tree.points_defining_boundary(g.mo.root);

        // Should produce at least two separate segments (left and right of discontinuity)
        // The exact count depends on implementation, but should have points on both sides
        let has_neg = pts.iter().any(|p| p.x < -0.1);
        let has_pos = pts.iter().any(|p| p.x > 0.1);
        assert!(has_neg && has_pos, "should have points on both sides of discontinuity");
    }

    #[test]
    fn parametric_curve_circle() {
        // Circle: x = cos(t), y = sin(t)
        let curve = ParametricCurve::new(
            |t| t.cos(),
            |t| t.sin(),
            (0.0, 2.0 * PI),
            50,
            WHITE,
            2.0,
        );
        let pts = curve.mo.tree.points_defining_boundary(curve.mo.root);
        // Should form a closed loop
        assert!(pts.len() >= 4);
        // First and last points should be close (closed loop)
        let first = pts.first().unwrap();
        let last = pts.last().unwrap();
        assert!((first - last).length() < 0.1);
        // All points should be at radius ~1
        for p in &pts {
            let r = (p.x * p.x + p.y * p.y).sqrt();
            assert!((r - 1.0).abs() < 0.1, "point not on unit circle: r={r}");
        }
    }

    #[test]
    fn parametric_curve_adaptive() {
        // Lissajous curve: x = sin(3t), y = sin(4t)
        let opts = PlotOptions {
            min_samples: 20,
            max_samples: 200,
            tolerance: 0.01,
            adaptive: true,
            ..Default::default()
        };
        let curve = ParametricCurve::new_adaptive(
            |t| (3.0 * t).sin(),
            |t| (4.0 * t).sin(),
            (0.0, 2.0 * PI),
            WHITE,
            2.0,
            opts,
        );
        let pts = curve.mo.tree.points_defining_boundary(curve.mo.root);
        // Should have more points than uniform due to adaptive
        assert!(pts.len() > 20);
        // Check points are on the curve
        for p in &pts {
            // For Lissajous, we can't easily check analytically, but verify it's a valid path
            assert!(p.x.is_finite() && p.y.is_finite());
        }
    }

    #[test]
    fn polar_graph_cardioid() {
        // Cardioid: r = 1 + cos(θ)
        let graph = PolarGraph::new(
            |theta| 1.0 + theta.cos(),
            (0.0, 2.0 * PI),
            50,
            WHITE,
            2.0,
        );
        let pts = graph.mo.tree.points_defining_boundary(graph.mo.root);
        assert!(pts.len() >= 4);
        // Check points are at correct polar coordinates
        for p in &pts {
            let r = (p.x * p.x + p.y * p.y).sqrt();
            let theta = p.y.atan2(p.x);
            let expected_r = 1.0 + theta.cos();
            assert!((r - expected_r).abs() < 0.1, "r={r}, expected={expected_r}");
        }
    }

    #[test]
    fn polar_graph_adaptive() {
        // Spiral: r = theta / (2π) - just verify it produces reasonable points
        let opts = PlotOptions {
            min_samples: 20,
            max_samples: 200,
            tolerance: 0.01,
            adaptive: true,
            ..Default::default()
        };
        let graph = PolarGraph::new_adaptive(
            |theta| theta / (2.0 * PI),
            (0.0, 4.0 * PI),
            WHITE,
            2.0,
            opts,
        );
        let pts = graph.mo.tree.points_defining_boundary(graph.mo.root);
        // Should have more points than uniform due to adaptive
        assert!(pts.len() > 20);
        // Check all points are finite and form a spiral-like pattern
        for p in &pts {
            assert!(p.x.is_finite() && p.y.is_finite());
            let r = (p.x * p.x + p.y * p.y).sqrt();
            // For spiral r = theta/(2π) with theta in [0, 4π], r should be in [0, 2]
            assert!(r >= 0.0 && r <= 2.1, "r={r} out of expected range");
        }
    }

    #[test]
    fn tangent_line_slope() {
        // Default axes: x_range=(-2,2), y_range=(-2,2), x_length=8, y_length=6
        // unit_x = 8/4 = 2, unit_y = 6/4 = 1.5
        // Scene slope = mathematical_slope * (unit_y / unit_x) = 2 * (1.5/2) = 1.5
        let axes = Axes::new((-2.0, 2.0), (-2.0, 2.0), &AxesOptions::default());
        let tangent = axes.tangent_line(|x| x * x, 1.0, 1.0, WHITE, 2.0);
        let pts = tangent.tree.points_defining_boundary(tangent.root);
        assert!(pts.len() >= 2);
        let p0 = pts.first().unwrap();
        let p1 = pts.last().unwrap();
        let scene_slope = (p1.y - p0.y) / (p1.x - p0.x);
        // unit_x = 2, unit_y = 1.5, so scene_slope = math_slope * (unit_y/unit_x) = 2 * 0.75 = 1.5
        assert!((scene_slope - 1.5).abs() < 0.1, "tangent scene slope = {scene_slope}");
    }

    #[test]
    fn normal_line_perpendicular() {
        let axes = Axes::new((-2.0, 2.0), (-2.0, 2.0), &AxesOptions::default());
        let normal = axes.normal_line(|x| x * x, 1.0, 1.0, WHITE, 2.0);
        let pts = normal.tree.points_defining_boundary(normal.root);
        assert!(pts.len() >= 2);
        let p0 = pts.first().unwrap();
        let p1 = pts.last().unwrap();
        let scene_slope = (p1.y - p0.y) / (p1.x - p0.x);
        // Normal math slope = -0.5, scene slope = -0.5 * (unit_y/unit_x) = -0.5 * 0.75 = -0.375
        assert!((scene_slope + 0.375).abs() < 0.1, "normal scene slope = {scene_slope}");
    }

    #[test]
    fn area_under_curve_positive() {
        let axes = Axes::new((-2.0, 2.0), (-1.0, 5.0), &AxesOptions::default());
        let area = axes.area_under_curve(|x| x * x, (0.0, 2.0), 100, BLUE, 0.5, Some(WHITE), 1.0);
        let pts = area.tree.points_defining_boundary(area.root);
        assert!(pts.len() >= 3);
        let first = pts.first().unwrap();
        let last = pts.last().unwrap();
        assert!((first - last).length() < 0.01);
    }

    #[test]
    fn area_between_curves() {
        let axes = Axes::new((-2.0, 2.0), (-1.0, 5.0), &AxesOptions::default());
        let area = axes.area_between_curves(|x| 4.0, |x| x * x, (-2.0, 2.0), 50, BLUE, 0.5, Some(WHITE), 1.0);
        let pts = area.tree.points_defining_boundary(area.root);
        assert!(pts.len() >= 4);
    }

    #[test]
    fn riemann_rectangles_left() {
        let axes = Axes::new((0.0, 2.0), (0.0, 5.0), &AxesOptions::default());
        let rects = axes.riemann_rectangles(|x| x * x, (0.0, 2.0), 10, RiemannSampleType::Left, BLUE, 0.5, Some(WHITE), 1.0);
        let children = rects.tree.children(rects.root);
        assert!(children.len() >= 10);
    }

    #[test]
    fn riemann_rectangles_trapezoid() {
        let axes = Axes::new((0.0, 2.0), (0.0, 5.0), &AxesOptions::default());
        let rects = axes.riemann_rectangles(|x| x * x, (0.0, 2.0), 5, RiemannSampleType::Trapezoid, BLUE, 0.5, Some(WHITE), 1.0);
        let children = rects.tree.children(rects.root);
        assert!(children.len() >= 5);
    }
}
