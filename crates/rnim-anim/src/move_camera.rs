//! [`MoveCamera`]: animate the 3D camera between orientations
//! (`manim.scene.three_d_scene.ThreeDScene.move_camera`).

use rnim_camera::CameraOrientation;
use rnim_core::error::{Result, RnimError};
use rnim_core::rate_functions::{self, RateFunc};
use rnim_mobject::MobjectId;
use rnim_scene::{Animation, Scene};

/// Interpolate between two orientations (`t` in `[0, 1]`).
fn lerp_orientation(a: &CameraOrientation, b: &CameraOrientation, t: f64) -> CameraOrientation {
    CameraOrientation {
        phi: a.phi + (b.phi - a.phi) * t,
        theta: a.theta + (b.theta - a.theta) * t,
        distance: a.distance + (b.distance - a.distance) * t,
        gamma: a.gamma + (b.gamma - a.gamma) * t,
        frame_center: a.frame_center.lerp(b.frame_center, t),
        focal_length: match (a.focal_length, b.focal_length) {
            (Some(x), Some(y)) => Some(x + (y - x) * t),
            (Some(x), None) => Some(x),
            (None, Some(y)) => Some(y),
            (None, None) => None,
        },
    }
}

/// Extract the orientation that produced `cam`, when it was not set through an
/// orientation (falls back to three default).
fn orientation_from_camera(scene: &Scene) -> CameraOrientation {
    if let Some(o) = &scene.camera_orientation {
        return o.clone();
    }
    if let Some(cam) = &scene.camera_3d {
        let offset = cam.position - cam.target;
        let dist = offset.length();
        if dist > 1e-9 {
            return CameraOrientation {
                phi: (offset.z / dist).asin(),
                theta: offset.y.atan2(offset.x),
                distance: dist,
                gamma: 0.0,
                frame_center: cam.target,
                focal_length: Some(cam.focal_length),
            };
        }
    }
    CameraOrientation::default()
}

/// Animate the 3D camera from its current orientation to `target`
/// (`ThreeDScene.move_camera`).
pub struct MoveCamera {
    target: CameraOrientation,
    run_time: f64,
    rate_func: RateFunc,
    start: Option<CameraOrientation>,
}

impl MoveCamera {
    /// Move the camera to `target` (defaults: `run_time` 1 s, `smooth`).
    pub fn new(target: CameraOrientation) -> Self {
        MoveCamera {
            target,
            run_time: 1.0,
            rate_func: RateFunc::new(rate_functions::smooth),
            start: None,
        }
    }

    /// Set the duration in seconds.
    pub fn run_time(mut self, run_time: f64) -> Self {
        self.run_time = run_time;
        self
    }

    /// Set the rate function.
    pub fn rate_func(mut self, f: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Self {
        self.rate_func = RateFunc::new(f);
        self
    }
}

impl Animation for MoveCamera {
    fn name(&self) -> String {
        "MoveCamera".into()
    }

    fn run_time(&self) -> f64 {
        self.run_time
    }

    fn begin(&mut self, scene: &mut Scene) -> Result<()> {
        if self.run_time <= 0.0 || !self.run_time.is_finite() {
            return Err(RnimError::OutOfRange {
                name: "run_time",
                value: self.run_time,
                expected: "a positive, finite number of seconds",
            });
        }
        self.start = Some(orientation_from_camera(scene));
        self.interpolate(scene, 0.0)
    }

    fn interpolate(&mut self, scene: &mut Scene, alpha: f64) -> Result<()> {
        let start = self.start.clone().unwrap_or_default();
        let t = self.rate_func.call(alpha);
        let o = lerp_orientation(&start, &self.target, t);
        scene.set_camera_orientation(&o);
        Ok(())
    }

    fn finish(&mut self, scene: &mut Scene) -> Result<()> {
        // The camera must land exactly on the target orientation.
        self.interpolate(scene, 1.0)
    }

    fn mobject_ids(&self) -> Vec<MobjectId> {
        Vec::new()
    }

    fn cache_description(&self) -> Option<String> {
        Some(format!(
            "MoveCamera|{:?}|{}|{:?}",
            self.target,
            self.run_time,
            self.rate_func.fingerprint()
        ))
    }
}
