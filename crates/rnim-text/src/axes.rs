//! Numeric tick labels for [`Axes`] (`manim.mobject.coordinate_systems.Axes`
//! number labels).
//!
//! The geometry crate's [`Axes`] draws the axes and ticks; the text engine
//! supplies the numbers, following the same split as the label constructors in
//! `crate::labeled` (decision #15).

use crate::text::{Text, TextOptions};
use rnim_core::constants::{DOWN, LEFT};
use rnim_core::Vec3;
use rnim_mobject::geometry::Axes;
use rnim_mobject::Mobject;

/// Format a tick value without a trailing `.0` (Manim uses `str` of the float).
fn format_tick(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v}")
    }
}

/// Axis number labels for an [`Axes`] (or the `axes` of a [`NumberPlane`]).
pub struct AxisLabels;

impl AxisLabels {
    /// `Text` labels at each non-zero tick, below the x axis and left of the
    /// y axis, offset by `buff` (`label_direction` defaults; zero is skipped,
    /// as in Manim).
    pub fn number_labels(axes: &Axes, opts: &TextOptions, buff: f64) -> Mobject {
        let mut labels = Vec::new();
        let step = axes.step.max(1e-9);
        let ox = axes.origin.x;
        let oy = axes.origin.y;
        let mut t = (axes.x_range.0 / step).ceil() * step;
        while t <= axes.x_range.1 + 1e-9 {
            if t.abs() > 1e-9 {
                let l = Text::new(&format_tick(t), opts).next_to_point(
                    Vec3::new(t * axes.unit_x + ox, oy, 0.0),
                    DOWN,
                    buff,
                );
                labels.push(l);
            }
            t += step;
        }
        let mut t = (axes.y_range.0 / step).ceil() * step;
        while t <= axes.y_range.1 + 1e-9 {
            if t.abs() > 1e-9 {
                let l = Text::new(&format_tick(t), opts).next_to_point(
                    Vec3::new(ox, t * axes.unit_y + oy, 0.0),
                    LEFT,
                    buff,
                );
                labels.push(l);
            }
            t += step;
        }
        Mobject::group(labels)
    }

    /// The axes plus their number labels, as one mobject.
    pub fn with_axes(axes: &Axes, opts: &TextOptions, buff: f64) -> Mobject {
        Mobject::group(vec![
            axes.mo.clone(),
            Self::number_labels(axes, opts, buff),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnim_mobject::geometry::{Axes, AxesOptions};

    #[test]
    fn format_ticks() {
        assert_eq!(format_tick(1.0), "1");
        assert_eq!(format_tick(-2.0), "-2");
        assert_eq!(format_tick(0.5), "0.5");
        assert_eq!(format_tick(-1.5), "-1.5");
    }

    #[test]
    fn label_count_and_position() {
        let axes = Axes::new((-2.0, 2.0), (-2.0, 2.0), &AxesOptions::default());
        let labels = AxisLabels::number_labels(&axes, &TextOptions::default(), 0.1);
        let children = labels.tree.children(labels.root);
        // Non-zero ticks at -2, -1, 1, 2 on each axis.
        assert_eq!(children.len(), 8, "8 number labels: {:?}", children.len());
        // The label for x = 1 sits below the tick point (1, 0).
        let x1 = labels.tree.family_members_with_points(labels.root);
        let centered = x1
            .iter()
            .any(|&id| {
                let c = labels.tree.get_center(id);
                (c.x - axes.unit_x).abs() < 0.2 && c.y < 0.0
            });
        assert!(centered, "a label hovers under the x = 1 tick");
        // The label for y = 1 sits left of the tick point (0, 1).
        let left = x1.iter().any(|&id| {
            let c = labels.tree.get_center(id);
            (c.y - axes.unit_y).abs() < 0.2 && c.x < 0.0
        });
        assert!(left, "a label hovers left of the y = 1 tick");
    }

    #[test]
    fn with_axes_groups_axes_and_labels() {
        let axes = Axes::new((-1.0, 1.0), (-1.0, 1.0), &AxesOptions::default());
        let combined = AxisLabels::with_axes(&axes, &TextOptions::default(), 0.1);
        let children = combined.tree.children(combined.root);
        // The axes group and the labels group.
        assert_eq!(children.len(), 2, "grouped axes + labels: {:?}", children.len());
    }
}
