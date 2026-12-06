//! # rnim-tex
//!
//! The TeX typesetting engine of rnim, mirroring `manim.mobject.text.tex_mobject`
//! (Manim CE 0.19.1): [`MathTex`] for math mode (`align*`) and [`Tex`] for text mode
//! (`center`), both laid out by a native TeX-like math layout engine — no LaTeX, no
//! dvisvgm. Glyphs come from the same bundled DejaVu faces as `rnim-text` and become one
//! VMobject submobject per glyph, like Manim's per-SVG-path submobjects.
//!
//! ```
//! use rnim_tex::prelude::*;
//! let eq = MathTex::new(&["e^{i\\pi} + 1 = 0"], &MathTexOptions::default()).unwrap();
//! assert!(eq.get_width() > 1.0);
//! ```

pub mod font;
pub mod layout;
pub mod mobject;
pub mod parse;
pub mod token;

pub use mobject::{MathTex, MathTexOptions, Tex, TexOptions};
pub use token::TexError;

/// Convenient glob import.
pub mod prelude {
    pub use crate::{MathTex, MathTexOptions, Tex, TexOptions, TexError};
}
