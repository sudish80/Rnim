//! Braces (`manim.mobject.svg.brace`). Label constructors that need text (`BraceText`,
//! `get_text`, `get_tex`) arrive with the text engines (Phases 5 and 6); here a brace can be
//! labeled with any mobject via [`BraceLabel`] and [`Brace::put_at_tip`].

use super::line::Line;
use super::svg_path::parse_to_points;
use crate::builder::Mobject;
use crate::geometry::vmobject;
use crate::spatial::About;
use rnim_core::color::manim_colors::*;
use rnim_core::constants::*;
use rnim_core::Vec3;

const TEMPLATE: &str = "m0.01216 0c-0.01152 0-0.01216 6.103e-4 -0.01216 0.01311v0.007762c0.06776 0.122 0.1799 0.1455 0.2307 0.1455h{0}c0.03046 3.899e-4 0.07964 0.00449 0.1246 0.02636 0.0537 0.02695 0.07418 0.05816 0.08648 0.07769 0.001562 0.002538 0.004539 0.002563 0.01098 0.002563 0.006444-2e-8 0.009421-2.47e-5 0.01098-0.002563 0.0123-0.01953 0.03278-0.05074 0.08648-0.07769 0.04491-0.02187 0.09409-0.02597 0.1246-0.02636h{0}c0.05077 0 0.1629-0.02346 0.2307-0.1455v-0.007762c-1.78e-6 -0.0125-6.365e-4 -0.01311-0.01216-0.01311-0.006444-3.919e-8 -0.009348 2.448e-5 -0.01091 0.002563-0.0123 0.01953-0.03278 0.05074-0.08648 0.07769-0.04491 0.02187-0.09416 0.02597-0.1246 0.02636h{1}c-0.04786 0-0.1502 0.02094-0.2185 0.1256-0.06833-0.1046-0.1706-0.1256-0.2185-0.1256h{1}c-0.03046-3.899e-4 -0.07972-0.004491-0.1246-0.02636-0.0537-0.02695-0.07418-0.05816-0.08648-0.07769-0.001562-0.002538-0.004467-0.002563-0.01091-0.002563z";

/// `Brace`: a curly brace spanning a mobject.
pub struct Brace;

impl Brace {
    /// Brace under `m` (`direction = DOWN`, `buff = 0.2`, `sharpness = 2`).
    pub fn new(m: &Mobject) -> Mobject {
        Self::with(m, DOWN, 0.2, 2.0)
    }

    /// Brace on the side of `direction`.
    ///
    /// ```
    /// use rnim_mobject::prelude::*;
    /// let sq = Square::new();
    /// let b = Brace::with(&sq, UP, 0.2, 2.0);
    /// assert!(Brace::get_direction(&b).y > 0.9);
    /// ```
    pub fn with(m: &Mobject, direction: Vec3, buff: f64, sharpness: f64) -> Mobject {
        let default_min_width = 0.90552;
        let angle = -direction.x.atan2(direction.y) + PI;
        let mut probe = m.clone();
        probe
            .tree
            .rotate(probe.root, -angle, OUT, About::Point(ORIGIN));
        let left = probe.get_corner(DOWN + LEFT);
        let right = probe.get_corner(DOWN + RIGHT);
        let target_width = right.x - left.x;
        let linear = ((target_width * sharpness - default_min_width) / 2.0).max(0.0);
        let d = TEMPLATE
            .replace("{0}", &format!("{linear}"))
            .replace("{1}", &format!("{}", -linear));
        let mut b = vmobject("Brace", WHITE);
        b.tree.set_points(b.root, parse_to_points(&d));
        b.tree.set_fill(b.root, None, Some(1.0), false);
        b.tree
            .set_stroke(b.root, None, Some(0.0), None, false, false);
        b.tree
            .set_stroke(b.root, Some(BLACK), Some(0.0), None, true, false);
        b.tree.flip(b.root, RIGHT, About::default());
        b.tree.stretch_to_fit_width(b.root, target_width);
        let corner = b.get_corner(UP + LEFT);
        b.tree.shift(b.root, left - corner + buff * DOWN);
        b.tree.rotate(b.root, angle, OUT, About::Point(ORIGIN));
        b
    }

    /// Tip of the brace (`get_tip`, point 28).
    pub fn get_tip(brace: &Mobject) -> Vec3 {
        brace.points().get(28).copied().unwrap_or(Vec3::ZERO)
    }

    /// Unit vector from the brace center to its tip (`get_direction`).
    pub fn get_direction(brace: &Mobject) -> Vec3 {
        let v = Self::get_tip(brace) - brace.get_center();
        v / v.length()
    }

    /// Place `mob` just beyond the tip (`put_at_tip` with `use_next_to`).
    pub fn put_at_tip(brace: &Mobject, mob: Mobject, buff: f64) -> Mobject {
        let d = Self::get_direction(brace);
        let rounded = Vec3::new(d.x.round(), d.y.round(), d.z.round());
        mob.next_to_point(Self::get_tip(brace), rounded, buff)
    }
}

/// `BraceBetweenPoints`.
pub struct BraceBetweenPoints;

impl BraceBetweenPoints {
    /// Brace between two points; `direction = None` uses the line's right-hand normal.
    pub fn new(p1: Vec3, p2: Vec3, direction: Option<Vec3>) -> Mobject {
        let dir = direction.filter(|d| *d != ORIGIN).unwrap_or_else(|| {
            let v = p2 - p1;
            Vec3::new(v.y, -v.x, 0.0)
        });
        Brace::with(&Line::new(p1, p2), dir, 0.2, 2.0)
    }
}

/// `ArcBrace`: a brace following an arc.
pub struct ArcBrace;

impl ArcBrace {
    /// Brace around `arc` (an `Arc` mobject) on the side of `direction` (default `RIGHT`).
    pub fn new(arc: &Mobject, direction: Vec3) -> Mobject {
        let info = arc.tree.node(arc.root).arc.unwrap_or(crate::ArcInfo {
            start_angle: -1.0,
            angle: 2.0,
            radius: 1.0,
        });
        let end_angle = info.start_angle + info.angle;
        let mut line = Line::new(UP * info.start_angle, UP * end_angle);
        let scale_shift = RIGHT * info.radius.ln();
        let mut b;
        if info.radius >= 1.0 {
            line.tree
                .scale(line.root, info.radius, About::Point(ORIGIN));
            b = Brace::with(&line, direction, 0.2, 2.0);
            b.tree
                .scale(b.root, 1.0 / info.radius, About::Point(ORIGIN));
        } else {
            b = Brace::with(&line, direction, 0.2, 2.0);
        }
        if info.radius >= 0.3 {
            b.tree.shift(b.root, scale_shift);
        } else {
            b.tree.shift(b.root, RIGHT * 0.3f64.ln());
        }
        b.tree.apply_function(
            b.root,
            |p| {
                let e = p.x.exp();
                Vec3::new(e * p.y.cos(), e * p.y.sin(), 0.0)
            },
            About::default(),
        );
        let c = arc.get_arc_center();
        b.tree.shift(b.root, c);
        b
    }
}

/// `BraceLabel`: a brace plus a label mobject placed at its tip.
pub struct BraceLabel;

impl BraceLabel {
    /// Brace around `obj` in `direction` with `label` placed at the tip (`buff` for the brace).
    pub fn new(obj: &Mobject, label: Mobject, direction: Vec3, buff: f64) -> Mobject {
        let brace = Brace::with(obj, direction, buff, 2.0);
        let label = Brace::put_at_tip(&brace, label, DEFAULT_MOBJECT_TO_MOBJECT_BUFFER);
        Mobject::vgroup(vec![brace, label])
    }
}
