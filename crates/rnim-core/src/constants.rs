//! Constants mirroring `manim.constants`.
//!
//! Source: Manim CE 0.19.1 `manim/constants.py`.

use crate::Vec3;

/// Origin `(0, 0, 0)`.
pub const ORIGIN: Vec3 = Vec3::new(0.0, 0.0, 0.0);
/// `(0, 1, 0)`.
pub const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);
/// `(0, -1, 0)`.
pub const DOWN: Vec3 = Vec3::new(0.0, -1.0, 0.0);
/// `(1, 0, 0)`.
pub const RIGHT: Vec3 = Vec3::new(1.0, 0.0, 0.0);
/// `(-1, 0, 0)`.
pub const LEFT: Vec3 = Vec3::new(-1.0, 0.0, 0.0);
/// `(0, 0, -1)`, into the screen.
pub const IN: Vec3 = Vec3::new(0.0, 0.0, -1.0);
/// `(0, 0, 1)`, out of the screen.
pub const OUT: Vec3 = Vec3::new(0.0, 0.0, 1.0);
/// X axis unit vector.
pub const X_AXIS: Vec3 = Vec3::new(1.0, 0.0, 0.0);
/// Y axis unit vector.
pub const Y_AXIS: Vec3 = Vec3::new(0.0, 1.0, 0.0);
/// Z axis unit vector.
pub const Z_AXIS: Vec3 = Vec3::new(0.0, 0.0, 1.0);
/// Up-left corner `(-1, 1, 0)`.
pub const UL: Vec3 = Vec3::new(-1.0, 1.0, 0.0);
/// Up-right corner `(1, 1, 0)`.
pub const UR: Vec3 = Vec3::new(1.0, 1.0, 0.0);
/// Down-left corner `(-1, -1, 0)`.
pub const DL: Vec3 = Vec3::new(-1.0, -1.0, 0.0);
/// Down-right corner `(1, -1, 0)`.
pub const DR: Vec3 = Vec3::new(1.0, -1.0, 0.0);

/// Pi.
pub const PI: f64 = std::f64::consts::PI;
/// Tau = 2 pi.
pub const TAU: f64 = std::f64::consts::TAU;
/// One degree in radians (`TAU / 360`).
pub const DEGREES: f64 = TAU / 360.0;

/// Number of points per cubic Bezier curve (anchor, handle, handle, anchor).
pub const N_POINTS_PER_CUBIC_CURVE: usize = 4;

/// Small buffer, `0.1`.
pub const SMALL_BUFF: f64 = 0.1;
/// Medium-small buffer, `0.25`.
pub const MED_SMALL_BUFF: f64 = 0.25;
/// Medium-large buffer, `0.5`.
pub const MED_LARGE_BUFF: f64 = 0.5;
/// Large buffer, `1.0`.
pub const LARGE_BUFF: f64 = 1.0;
/// Default buffer between a mobject and the frame edge (`to_edge`).
pub const DEFAULT_MOBJECT_TO_EDGE_BUFFER: f64 = MED_LARGE_BUFF;
/// Default buffer between two mobjects (`next_to`).
pub const DEFAULT_MOBJECT_TO_MOBJECT_BUFFER: f64 = MED_SMALL_BUFF;

/// Default frame height in scene units.
pub const FRAME_HEIGHT: f64 = 8.0;
/// Default frame width in scene units (`8 * 16 / 9`).
pub const FRAME_WIDTH: f64 = FRAME_HEIGHT * 16.0 / 9.0;
/// Half of [`FRAME_HEIGHT`].
pub const FRAME_Y_RADIUS: f64 = FRAME_HEIGHT / 2.0;
/// Half of [`FRAME_WIDTH`].
pub const FRAME_X_RADIUS: f64 = FRAME_WIDTH / 2.0;

/// Default stroke width.
pub const DEFAULT_STROKE_WIDTH: f64 = 4.0;
/// Default `Dot` radius.
pub const DEFAULT_DOT_RADIUS: f64 = 0.08;
/// Default `SmallDot` radius.
pub const DEFAULT_SMALL_DOT_RADIUS: f64 = 0.04;
/// Default dash length of `DashedLine`.
pub const DEFAULT_DASH_LENGTH: f64 = 0.05;
/// Default arrow tip length.
pub const DEFAULT_ARROW_TIP_LENGTH: f64 = 0.35;
/// Default run time of an animation, in seconds.
pub const DEFAULT_ANIMATION_RUN_TIME: f64 = 1.0;
/// Default `wait` duration, in seconds.
pub const DEFAULT_WAIT_TIME: f64 = 1.0;
/// Default animation lag ratio.
pub const DEFAULT_ANIMATION_LAG_RATIO: f64 = 0.0;
