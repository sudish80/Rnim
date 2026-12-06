//! Shapes that frame other mobjects (`manim.mobject.geometry.shape_matchers`).

use super::line::Line;
use super::named;
use super::polygram::{Rectangle, RoundedRectangle};
use crate::builder::Mobject;
use rnim_core::color::{manim_colors::*, ManimColor};
use rnim_core::constants::*;
use rnim_core::Vec3;

fn group(ms: &[&Mobject]) -> Mobject {
    Mobject::group(ms.iter().map(|m| (*m).clone()).collect())
}

/// `SurroundingRectangle`: a (rounded) rectangle around mobjects.
pub struct SurroundingRectangle;

impl SurroundingRectangle {
    /// Yellow rectangle with `buff = SMALL_BUFF` around `m`.
    pub fn new(m: &Mobject) -> Mobject {
        Self::with(&[m], YELLOW, (SMALL_BUFF, SMALL_BUFF), 0.0)
    }

    /// Around several mobjects with color, `(buff_x, buff_y)` and `corner_radius`.
    pub fn with(
        mobjects: &[&Mobject],
        color: ManimColor,
        buff: (f64, f64),
        corner_radius: f64,
    ) -> Mobject {
        let g = group(mobjects);
        let (w, h) = (g.get_width() + 2.0 * buff.0, g.get_height() + 2.0 * buff.1);
        let mut r = if corner_radius == 0.0 {
            Rectangle::new(w, h)
        } else {
            RoundedRectangle::new(w, h, corner_radius)
        };
        r.tree.set_color(r.root, color, false);
        let c = g.get_center();
        r.tree.move_to(r.root, c, ORIGIN, Vec3::ONE);
        named(r, "SurroundingRectangle")
    }
}

/// `BackgroundRectangle`: a translucent filled rectangle behind mobjects.
pub struct BackgroundRectangle;

impl BackgroundRectangle {
    /// Rectangle in `color` (typically the scene background) with fill opacity 0.75.
    pub fn new(m: &Mobject, color: ManimColor) -> Mobject {
        Self::with(&[m], color, 0.75, (0.0, 0.0))
    }

    /// Full constructor.
    pub fn with(
        mobjects: &[&Mobject],
        color: ManimColor,
        fill_opacity: f64,
        buff: (f64, f64),
    ) -> Mobject {
        let mut r = SurroundingRectangle::with(mobjects, color, buff, 0.0);
        r.tree
            .set_fill(r.root, Some(color), Some(fill_opacity), false);
        r.tree
            .set_stroke(r.root, None, Some(0.0), Some(0.0), false, false);
        named(r, "BackgroundRectangle")
    }
}

/// `Cross`: an X over a mobject, or standalone.
pub struct Cross;

impl Cross {
    /// Standalone red cross spanning `[-1, 1]^2`.
    pub fn new() -> Mobject {
        Self::build(None, RED, 6.0, 1.0)
    }

    /// Cross stretched over `m`.
    pub fn over(m: &Mobject) -> Mobject {
        Self::build(Some(m), RED, 6.0, 1.0)
    }

    /// Full constructor.
    pub fn build(
        mobject: Option<&Mobject>,
        stroke_color: ManimColor,
        stroke_width: f64,
        scale_factor: f64,
    ) -> Mobject {
        let mut g = Mobject::vgroup(vec![
            Line::new(UP + LEFT, DOWN + RIGHT),
            Line::new(UP + RIGHT, DOWN + LEFT),
        ]);
        if let Some(m) = mobject {
            if let Ok(r) = g.clone().replace(m, 0, true) {
                g = r;
            }
        }
        g = g.scale(scale_factor);
        g.tree.set_stroke(
            g.root,
            Some(stroke_color),
            Some(stroke_width),
            None,
            false,
            true,
        );
        named(g, "Cross")
    }
}

/// `Underline`.
pub struct Underline;

impl Underline {
    /// Line under `m` with `buff = SMALL_BUFF`.
    pub fn new(m: &Mobject) -> Mobject {
        Self::with(m, SMALL_BUFF)
    }

    /// Underline with explicit buffer.
    pub fn with(m: &Mobject, buff: f64) -> Mobject {
        let l = Line::with(LEFT, RIGHT, buff, 0.0)
            .match_width(m)
            .next_to(m, DOWN, buff);
        named(l, "Underline")
    }
}
