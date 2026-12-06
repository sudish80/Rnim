//! Interpolation paths mirroring `manim.utils.paths`: functions that move points from
//! `start` to `end` as `alpha` goes from 0 to 1.

use crate::constants::{OUT, PI};
use crate::space_ops::{cross, normalize_or, rotation_matrix};
use crate::Vec3;
use std::sync::Arc;

/// Below this arc angle a path is treated as straight (`STRAIGHT_PATH_THRESHOLD`).
pub const STRAIGHT_PATH_THRESHOLD: f64 = 0.01;

type PathFn = dyn Fn(&[Vec3], &[Vec3], f64) -> Vec<Vec3> + Send + Sync;

/// A path function: maps `(start_points, end_points, alpha)` to the interpolated points.
#[derive(Clone)]
pub struct PathFunc(Arc<PathFn>);

impl PathFunc {
    /// Wrap a closure.
    pub fn new(f: impl Fn(&[Vec3], &[Vec3], f64) -> Vec<Vec3> + Send + Sync + 'static) -> Self {
        PathFunc(Arc::new(f))
    }

    /// Evaluate.
    pub fn call(&self, start: &[Vec3], end: &[Vec3], alpha: f64) -> Vec<Vec3> {
        (self.0)(start, end, alpha)
    }

    /// Output on a fixed probe pair at a few alphas; identifies the path for cache keys.
    pub fn fingerprint(&self) -> Vec<u64> {
        let (a, b) = (
            [Vec3::new(1.0, 0.5, 0.0), Vec3::new(-2.0, 1.0, 0.5)],
            [Vec3::new(3.0, -1.0, 0.0), Vec3::new(0.5, 2.0, -1.0)],
        );
        [0.0, 0.25, 0.5, 1.0]
            .iter()
            .flat_map(|&t| self.call(&a, &b, t))
            .flat_map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
            .collect()
    }
}

impl std::fmt::Debug for PathFunc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PathFunc(..)")
    }
}

/// `straight_path`: linear interpolation.
///
/// ```
/// use rnim_core::{paths::straight_path, Vec3};
/// let p = straight_path().call(&[Vec3::ZERO], &[Vec3::X], 0.5);
/// assert_eq!(p[0], Vec3::new(0.5, 0.0, 0.0));
/// ```
pub fn straight_path() -> PathFunc {
    PathFunc::new(|s, e, a| {
        s.iter()
            .zip(e)
            .map(|(p, q)| *p * (1.0 - a) + *q * a)
            .collect()
    })
}

/// `path_along_arc`: points move along circular arcs subtending `arc_angle`.
pub fn path_along_arc(arc_angle: f64, axis: Vec3) -> PathFunc {
    if arc_angle.abs() < STRAIGHT_PATH_THRESHOLD {
        return straight_path();
    }
    let unit_axis = normalize_or(axis, OUT);
    PathFunc::new(move |s, e, alpha| {
        let rot = rotation_matrix(alpha * arc_angle, unit_axis);
        s.iter()
            .zip(e)
            .map(|(&sp, &ep)| {
                let vects = ep - sp;
                let mut center = sp + 0.5 * vects;
                if arc_angle != PI {
                    center += cross(unit_axis, vects / 2.0) / (arc_angle / 2.0).tan();
                }
                center + rot * (sp - center)
            })
            .collect()
    })
}

/// `path_along_circles`: points rotate about fixed `center` while interpolating.
pub fn path_along_circles(arc_angle: f64, center: Vec3, axis: Vec3) -> PathFunc {
    let unit_axis = normalize_or(axis, OUT);
    PathFunc::new(move |s, e, alpha| {
        let back = rotation_matrix(-arc_angle, unit_axis);
        let rot = rotation_matrix(alpha * arc_angle, unit_axis);
        s.iter()
            .zip(e)
            .map(|(&sp, &ep)| {
                let detransformed = center + back * (ep - center);
                let lerp = sp * (1.0 - alpha) + detransformed * alpha;
                center + rot * (lerp - center)
            })
            .collect()
    })
}

/// `clockwise_path`: half-turn arc, clockwise.
pub fn clockwise_path() -> PathFunc {
    path_along_arc(-PI, OUT)
}

/// `counterclockwise_path`: half-turn arc, counterclockwise.
pub fn counterclockwise_path() -> PathFunc {
    path_along_arc(PI, OUT)
}

/// `spiral_path`: points spiral out from `start` while growing.
pub fn spiral_path(angle: f64, axis: Vec3) -> PathFunc {
    if angle.abs() < STRAIGHT_PATH_THRESHOLD {
        return straight_path();
    }
    let unit_axis = normalize_or(axis, OUT);
    PathFunc::new(move |s, e, alpha| {
        let rot = rotation_matrix((alpha - 1.0) * angle, unit_axis);
        s.iter()
            .zip(e)
            .map(|(&sp, &ep)| sp + alpha * (rot * (ep - sp)))
            .collect()
    })
}
