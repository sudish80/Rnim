//! Crate-wide error type.

use thiserror::Error;

/// Error type returned by all fallible rnim operations.
#[derive(Debug, Error)]
pub enum RnimError {
    /// A color string could not be parsed.
    #[error("invalid color `{0}`: expected `#RRGGBB`, `#RRGGBBAA`, or a known color name")]
    InvalidColor(String),
    /// An operation needed points but the mobject has none.
    #[error("{what} has no points; {hint}")]
    NoPoints {
        /// What had no points (e.g. a mobject kind).
        what: String,
        /// Suggested fix.
        hint: String,
    },
    /// Two lines were parallel where a unique intersection was required.
    #[error("the lines are parallel, there is no unique intersection point")]
    ParallelLines,
    /// Input vectors were not in the plane required by the operation.
    #[error("coordinates must be in the xy-plane (z = 0)")]
    NotInXyPlane,
    /// A numeric argument was outside its allowed range.
    #[error("{name} = {value} is out of range: {expected}")]
    OutOfRange {
        /// Argument name.
        name: &'static str,
        /// Offending value.
        value: f64,
        /// Description of valid range.
        expected: &'static str,
    },
    /// A caller-supplied argument was invalid.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    /// A mobject id did not refer to a live mobject.
    #[error("mobject id is not in this tree (was it removed?)")]
    UnknownMobject,
    /// I/O failure (file output, config reading).
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// Image/video encoding failure.
    #[error("encoding error: {0}")]
    Encode(String),
}

/// Convenience alias for `Result<T, RnimError>`.
pub type Result<T> = std::result::Result<T, RnimError>;
