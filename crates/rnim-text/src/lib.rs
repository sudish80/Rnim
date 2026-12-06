//! # rnim-text
//!
//! The text engine of rnim, mirroring `manim.mobject.text` (Manim CE 0.19.1): the [`Text`]
//! mobject built from bundled fonts (feature `bundled-fonts`, default), HarfBuzz shaping and
//! raw glyph outlines, plus the string-taking label constructors that Manim's `Text` enables
//! (`Label`, `LabeledDot`, `LabeledLine`, `LabeledArrow`, `BraceText`).
//!
//! ```
//! use rnim_text::prelude::*;
//! let hello = Text::new("Hello, world!", &TextOptions::default());
//! assert!(hello.get_width() > 0.0);
//! ```

// Constructors follow Manim: `Circle::new()` returns a builder, `Text::new()` a mobject.
#![allow(clippy::new_ret_no_self)]

pub mod axes;
pub mod font;
pub mod labeled;
pub mod markup;
pub mod outline;
pub mod paragraph;
pub mod shape;
pub mod text;

pub use axes::AxisLabels;
pub use font::{resolve, Slant, Weight};
pub use labeled::{BraceText, Label, LabeledArrow, LabeledDot, LabeledLine, LabeledPolygram};
pub use markup::MarkupText;
pub use paragraph::{Alignment, Paragraph, ParagraphOptions};
pub use text::{Range, Text, TextOptions};

/// Convenient glob import.
pub mod prelude {
    pub use crate::{
        resolve, Alignment, AxisLabels, BraceText, Label, LabeledArrow, LabeledDot, LabeledLine, LabeledPolygram,
        MarkupText, Paragraph, ParagraphOptions, Range, Slant, Text, TextOptions, Weight,
    };
}
