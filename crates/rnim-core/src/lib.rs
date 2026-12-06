//! # rnim-core
//!
//! Foundation crate of **rnim**, a Rust re-implementation of Manim Community Edition.
//!
//! It provides the math and utility layer every other crate builds on:
//!
//! * [`constants`]: directions (`UP`, `DL`, ...), `PI`/`TAU`/`DEGREES`, frame sizes and buffers.
//! * [`color`]: [`color::ManimColor`] and every Manim palette (`BLUE_C`, `XKCD::MANGO`, ...).
//! * [`bezier`]: Bezier evaluation, splitting, subdividing and smooth-handle solving.
//! * [`space_ops`]: rotations, quaternions, intersections, regular polygons, ...
//! * [`rate_functions`] and [`paths`]: animation timing and interpolation paths.
//! * [`iterables`]: list helpers used when aligning mobjects.
//! * [`config`]: quality presets and frame/pixel configuration.
//! * [`rng`]: a seeded deterministic RNG (`config.seed` in Manim).
//! * [`error`]: the crate-wide [`error::RnimError`].
//!
//! All vectors are [`Vec3`] (`glam::DVec3`, `f64`), matching NumPy's default precision.
//!
//! ```
//! use rnim_core::prelude::*;
//! let p = rotate_vector(RIGHT, PI / 2.0, OUT);
//! assert!((p - UP).length() < 1e-12);
//! ```

pub mod bezier;
pub mod color;
pub mod config;
pub mod constants;
pub mod error;
pub mod iterables;
pub mod paths;
pub mod rate_functions;
pub mod rng;
pub mod space_ops;

/// 3D vector/point type used throughout rnim (double precision, like NumPy).
pub type Vec3 = glam::DVec3;
/// 3x3 matrix type (column-major, as `glam`).
pub type Mat3 = glam::DMat3;

/// Commonly used items re-exported for convenience.
pub mod prelude {
    pub use crate::bezier::{bezier, integer_interpolate, interpolate, partial_bezier_points};
    pub use crate::color::manim_colors::*;
    pub use crate::color::{
        average_color, color_gradient, interpolate_color, invert_color, ManimColor,
    };
    pub use crate::config::{Quality, RenderConfig};
    pub use crate::constants::*;
    pub use crate::error::{Result, RnimError};
    pub use crate::space_ops::*;
    pub use crate::{Mat3, Vec3};
}
