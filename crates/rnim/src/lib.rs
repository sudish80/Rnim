#![doc(html_logo_url = "../logo.svg")]
#![doc(html_favicon_url = "../logo.svg")]
//! # rnim
//!
//! A Rust re-implementation of Manim Community Edition. `use rnim::prelude::*;` brings the
//! Manim-style API into scope.
//!
//! ```
//! use rnim::prelude::*;
//! let sq = Square::new().rotate(PI / 4.0).set_fill(PINK, 0.5);
//! assert!(sq.get_width() > 2.0);
//! ```

pub use rnim_anim as anim;
pub use rnim_camera as camera;
pub use rnim_cli as cli;
pub use rnim_core as core;
pub use rnim_encode as encode;
pub use rnim_mobject as mobject;
pub use rnim_render as render;
pub use rnim_scene as scene;
pub use rnim_text as text;
pub use rnim_tex as tex;

/// Everything needed to write a scene.
pub mod prelude {
    pub use rnim_anim::*;
    pub use rnim_camera::CameraOrientation;
    pub use rnim_mobject::prelude::*;
    pub use rnim_scene::{Construct, Scene, Sound, SoundCue, ThreeDScene};
    pub use rnim_text::{Alignment, AxisLabels, BraceText, Label, LabeledArrow, LabeledDot, LabeledLine, LabeledPolygram, MarkupText, Paragraph, ParagraphOptions, Range, Slant, Text, TextOptions, Weight};
    pub use rnim_tex::{MathTex, MathTexOptions, Tex, TexOptions};
}

/// Define the `main` function of a scene binary or example:
/// `rnim::main!(MyScene);` where `MyScene: Construct`.
#[macro_export]
macro_rules! main {
    ($scene:ident) => {
        fn main() -> ::std::process::ExitCode {
            $crate::cli::main_for(&$scene, module_path!(), stringify!($scene))
        }
    };
}
