//! String-taking label constructors (`manim.mobject.geometry.labeled` and `BraceText`).
//!
//! Manim builds these with `Text`/`MathTex`; the geometry crate takes a label [`Mobject`]
//! (see `rnim_mobject::geometry`). These constructors supply the `Text` half.

use crate::text::{Text, TextOptions};
use rnim_core::color::ManimColor;
use rnim_core::constants::{DOWN, SMALL_BUFF};
use rnim_core::Vec3;
use rnim_mobject::geometry::{Brace, Label as GeomLabel, LabeledArrow as GeomLabeledArrow, LabeledDot as GeomLabeledDot, LabeledLine as GeomLabeledLine, LabeledPolygram as GeomLabeledPolygram};
use rnim_mobject::Mobject;

fn text_mobject(label: &str, opts: &TextOptions) -> Mobject {
    Text::new(label, opts)
}

/// `Label` with a string label.
pub struct Label;

impl Label {
    /// `Label(Text(text), background)`.
    pub fn with_text(text: &str, background: ManimColor, opts: &TextOptions) -> Mobject {
        let label = text_mobject(text, opts);
        GeomLabel::new(&label, background)
    }
}

/// `LabeledDot` with a string label.
pub struct LabeledDot;

impl LabeledDot {
    /// `LabeledDot(Text(text), radius, buff)`.
    pub fn with_text(text: &str, radius: Option<f64>, buff: f64, opts: &TextOptions) -> Mobject {
        let label = text_mobject(text, opts);
        GeomLabeledDot::new(label, radius, buff)
    }

    /// [`LabeledDot::with_text`] with Manim's defaults (`buff = SMALL_BUFF`).
    pub fn with_label_text(text: &str, opts: &TextOptions) -> Mobject {
        Self::with_text(text, None, SMALL_BUFF, opts)
    }
}

/// `LabeledLine` with a string label.
pub struct LabeledLine;

impl LabeledLine {
    /// `LabeledLine(start, end, Text(text), label_position, background)`.
    pub fn with_text(
        start: Vec3,
        end: Vec3,
        text: &str,
        label_position: f64,
        background: ManimColor,
        opts: &TextOptions,
    ) -> Mobject {
        let label = text_mobject(text, opts);
        GeomLabeledLine::new(start, end, &label, label_position, background)
    }
}

/// `LabeledArrow` with a string label.
pub struct LabeledArrow;

impl LabeledArrow {
    /// `LabeledArrow(start, end, Text(text), label_position, background)`.
    pub fn with_text(
        start: Vec3,
        end: Vec3,
        text: &str,
        label_position: f64,
        background: ManimColor,
        opts: &TextOptions,
    ) -> Mobject {
        let label = text_mobject(text, opts);
        GeomLabeledArrow::new(start, end, &label, label_position, background)
    }
}

/// `LabeledPolygram` with a string label.
pub struct LabeledPolygram;

impl LabeledPolygram {
    /// `LabeledPolygram(polygram, Text(text), background)` — the label sits at
    /// the pole of inaccessibility.
    pub fn with_text(
        polygram: &Mobject,
        text: &str,
        background: ManimColor,
        opts: &TextOptions,
    ) -> Mobject {
        let label = text_mobject(text, opts);
        GeomLabeledPolygram::new(polygram, &label, background)
    }
}

/// `BraceText`: a brace with a `Text` label at its tip.
pub struct BraceText;

impl BraceText {
    /// `BraceText(text, direction, buff)` (default `direction = DOWN`, `buff = 0.2`).
    pub fn new(text: &str, direction: Vec3, buff: f64, opts: &TextOptions) -> Mobject {
        let label = text_mobject(text, opts);
        Brace::with(&label, direction, buff, 2.0)
    }

    /// [`BraceText::new`] with Manim's defaults.
    pub fn with_text(text: &str, opts: &TextOptions) -> Mobject {
        let label = text_mobject(text, opts);
        Brace::with(&label, DOWN, 0.2, 2.0)
    }
}
