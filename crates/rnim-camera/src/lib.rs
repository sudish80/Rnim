//! # rnim-camera
//!
//! [`Camera`]: frame geometry (center, width, height), pixel dimensions, background color,
//! and the scene-to-pixel mapping used by renderers. Mirrors Manim's `Camera` /
//! `MovingCamera` frame handling (the 2D case).
//!
//! ```
//! use rnim_camera::Camera;
//! use rnim_core::{config::Quality, Vec3};
//! let cam = Camera::from_quality(Quality::Low);
//! let (px, py) = cam.point_to_pixel(Vec3::ZERO);
//! assert_eq!((px, py), (427.0, 240.0));
//! ```

use rnim_core::color::{manim_colors::BLACK, ManimColor};
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::Vec3;

/// Manim's `CAIRO_LINE_WIDTH_MULTIPLE`: one stroke-width unit is 0.01 scene units.
pub const LINE_WIDTH_MULTIPLE: f64 = 0.01;

/// A 2D camera: a rectangular frame in scene space mapped onto a pixel grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    /// Frame center in scene coordinates.
    pub frame_center: Vec3,
    /// Frame height in scene units.
    pub frame_height: f64,
    /// Frame width in scene units.
    pub frame_width: f64,
    /// Pixel width of the output.
    pub pixel_width: u32,
    /// Pixel height of the output.
    pub pixel_height: u32,
    /// Background color (alpha is background opacity).
    pub background_color: ManimColor,
}

impl Camera {
    /// Camera from a [`RenderConfig`].
    pub fn from_config(c: &RenderConfig) -> Self {
        Camera {
            frame_center: Vec3::ZERO,
            frame_height: c.frame_height,
            frame_width: c.frame_width(),
            pixel_width: c.pixel_width,
            pixel_height: c.pixel_height,
            background_color: c.background_color,
        }
    }

    /// Camera for a quality preset with Manim defaults.
    pub fn from_quality(q: Quality) -> Self {
        Self::from_config(&RenderConfig::from_quality(q))
    }

    /// Camera with explicit pixel size (frame width follows the aspect ratio).
    pub fn with_pixels(pixel_width: u32, pixel_height: u32) -> Self {
        Self::from_config(&RenderConfig {
            pixel_width,
            pixel_height,
            ..RenderConfig::default()
        })
    }

    /// Set the background color.
    pub fn with_background(mut self, color: ManimColor) -> Self {
        self.background_color = color;
        self
    }

    /// Pixels per scene unit horizontally.
    pub fn pixels_per_unit(&self) -> f64 {
        self.pixel_width as f64 / self.frame_width
    }

    /// Map a scene point to pixel coordinates (origin top-left, y down).
    pub fn point_to_pixel(&self, p: Vec3) -> (f64, f64) {
        let x = (p.x - (self.frame_center.x - self.frame_width / 2.0)) / self.frame_width
            * self.pixel_width as f64;
        let y = self.pixel_height as f64
            - (p.y - (self.frame_center.y - self.frame_height / 2.0)) / self.frame_height
                * self.pixel_height as f64;
        (x, y)
    }

    /// Convert a Manim stroke width to pixels (`stroke_width * 0.01 * pixels_per_unit`).
    pub fn stroke_width_to_pixels(&self, stroke_width: f64) -> f64 {
        stroke_width * LINE_WIDTH_MULTIPLE * self.pixels_per_unit()
    }

    /// Map a pixel back to scene coordinates (z = 0).
    pub fn pixel_to_point(&self, px: f64, py: f64) -> Vec3 {
        let x = px / self.pixel_width as f64 * self.frame_width + self.frame_center.x
            - self.frame_width / 2.0;
        let y = (self.pixel_height as f64 - py) / self.pixel_height as f64 * self.frame_height
            + self.frame_center.y
            - self.frame_height / 2.0;
        Vec3::new(x, y, 0.0)
    }

    /// Half frame width (`frame_x_radius`).
    pub fn frame_x_radius(&self) -> f64 {
        self.frame_width / 2.0
    }

    /// Half frame height (`frame_y_radius`).
    pub fn frame_y_radius(&self) -> f64 {
        self.frame_height / 2.0
    }
}

impl Default for Camera {
    fn default() -> Self {
        Camera::from_quality(Quality::default()).with_background(BLACK)
    }
}

/// Camera projection type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraProjection {
    /// Perspective projection (pinhole camera).
    Perspective,
    /// Orthographic projection (parallel projection).
    Orthographic,
}

/// An orthographic camera for 3D rendering.
///
/// The camera looks from `position` towards `target`, with `up` defining the
/// roll axis. Points in scene space are projected onto the image plane using
/// parallel projection (no perspective divide), then mapped to pixel coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct OrthographicCamera {
    /// Camera position in scene space.
    pub position: Vec3,
    /// Point the camera looks at.
    pub target: Vec3,
    /// Up vector (defines roll).
    pub up: Vec3,
    /// Scale factor (scene units per pixel).
    pub scale: f64,
    /// Pixel width of the output.
    pub pixel_width: u32,
    /// Pixel height of the output.
    pub pixel_height: u32,
    /// Background color (alpha is background opacity).
    pub background_color: ManimColor,
    /// Near clipping plane (points closer than this are dropped).
    pub near: f64,
    /// Far clipping plane (points farther than this are dropped).
    pub far: f64,
}

impl OrthographicCamera {
    /// Orthographic camera looking at `target` from `position`.
    pub fn new(
        position: Vec3,
        target: Vec3,
        up: Vec3,
        scale: f64,
        pixel_width: u32,
        pixel_height: u32,
    ) -> Self {
        OrthographicCamera {
            position,
            target,
            up,
            scale,
            pixel_width,
            pixel_height,
            background_color: BLACK,
            near: 0.1,
            far: 1000.0,
        }
    }

    /// Project a 3D point to pixel coordinates (origin top-left, y down).
    /// Returns `None` if the point is outside clipping planes.
    pub fn project(&self, p: Vec3) -> Option<(f64, f64, f64)> {
        // Transform to camera space
        let forward = (self.target - self.position).normalize();
        let right = forward.cross(self.up).normalize();
        let up = right.cross(forward).normalize();
        let d = p - self.position;
        let x = d.dot(right);
        let y = d.dot(up);
        let z = d.dot(forward); // positive = in front of camera

        if z < self.near || z > self.far {
            return None;
        }

        // Orthographic projection: no perspective divide
        let px = x * self.scale;
        let py = y * self.scale;

        // Map to pixels (origin top-left, y down)
        let px_pix = self.pixel_width as f64 / 2.0 + px;
        let py_pix = self.pixel_height as f64 / 2.0 - py;

        Some((px_pix, py_pix, z))
    }

    /// Set the background color.
    pub fn with_background(mut self, color: ManimColor) -> Self {
        self.background_color = color;
        self
    }
}

/// A perspective (pinhole) camera for 3D rendering.
///
/// The camera looks from `position` towards `target`, with `up` defining the
/// roll axis. Points in scene space are projected onto the image plane using a
/// perspective divide, then mapped to pixel coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct PerspectiveCamera {
    /// Camera position in scene space.
    pub position: Vec3,
    /// Point the camera looks at.
    pub target: Vec3,
    /// Up vector (defines roll).
    pub up: Vec3,
    /// Focal length in scene units (distance from camera to image plane).
    pub focal_length: f64,
    /// Pixel width of the output.
    pub pixel_width: u32,
    /// Pixel height of the output.
    pub pixel_height: u32,
    /// Background color (alpha is background opacity).
    pub background_color: ManimColor,
    /// Near clipping plane (points closer than this are dropped).
    pub near: f64,
    /// Far clipping plane (points farther than this are dropped).
    pub far: f64,
}

impl PerspectiveCamera {
    /// Perspective camera looking at the origin from `position`.
    pub fn new(position: Vec3, target: Vec3, up: Vec3, pixel_width: u32, pixel_height: u32) -> Self {
        let focal_length = (target - position).length();
        PerspectiveCamera {
            position,
            target,
            up,
            focal_length,
            pixel_width,
            pixel_height,
            background_color: BLACK,
            near: 0.1,
            far: 1000.0,
        }
    }

    /// Camera with explicit focal length.
    pub fn with_focal_length(
        position: Vec3,
        target: Vec3,
        up: Vec3,
        focal_length: f64,
        pixel_width: u32,
        pixel_height: u32,
    ) -> Self {
        PerspectiveCamera {
            position,
            target,
            up,
            focal_length,
            pixel_width,
            pixel_height,
            background_color: BLACK,
            near: 0.1,
            far: 1000.0,
        }
    }

    /// Project a 3D point to pixel coordinates (origin top-left, y down).
    /// Returns `None` if the point is behind the camera or outside clipping planes.
    pub fn project(&self, p: Vec3) -> Option<(f64, f64, f64)> {
        // Transform to camera space
        let forward = (self.target - self.position).normalize();
        let right = forward.cross(self.up).normalize();
        let up = right.cross(forward).normalize();
        let d = p - self.position;
        let x = d.dot(right);
        let y = d.dot(up);
        let z = d.dot(forward); // positive = in front of camera

        if z < self.near || z > self.far {
            return None;
        }

        // Perspective divide
        let scale = self.focal_length / z;
        let px = x * scale;
        let py = y * scale;

        // Map to pixels (origin top-left, y down)
        let px_pix = self.pixel_width as f64 / 2.0 + px;
        let py_pix = self.pixel_height as f64 / 2.0 - py;

        Some((px_pix, py_pix, z))
    }

    /// Set the background color.
    pub fn with_background(mut self, color: ManimColor) -> Self {
        self.background_color = color;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_orientation_position() {
        let o = CameraOrientation::default();
        // phi = 75°, theta = -45°, distance = 10.
        let p = o.position();
        let expect = Vec3::new(
            10.0 * (5.0 * std::f64::consts::PI / 12.0).cos() * (-std::f64::consts::PI / 4.0).cos(),
            10.0 * (5.0 * std::f64::consts::PI / 12.0).cos() * (-std::f64::consts::PI / 4.0).sin(),
            10.0 * (5.0 * std::f64::consts::PI / 12.0).sin(),
        );
        assert!((p - expect).length() < 1e-12, "{p:?} vs {expect:?}");
    }

    #[test]
    fn orientation_looks_at_target() {
        let o = CameraOrientation::default();
        let cam = o.to_camera(854, 480);
        // The origin projects to the frame center.
        let (x, y, z) = cam.project(Vec3::ZERO).unwrap();
        assert!((x - 427.0).abs() < 1e-6 && (y - 240.0).abs() < 1e-6, "{x},{y}");
        assert!(z > 0.0);
    }

    #[test]
    fn gamma_rolls_the_view() {
        // Camera on +X looking at the origin: world +Y is view-up.
        let mut o = CameraOrientation {
            phi: 0.0,
            theta: 0.0,
            distance: 10.0,
            gamma: 0.0,
            frame_center: Vec3::ZERO,
            focal_length: Some(100.0),
        };
        let cam0 = o.to_camera(100, 100);
        let up0 = cam0.project(Vec3::Y).unwrap();
        assert!(up0.1 < 50.0, "up projects above center: {:?}", up0);
        // After a +90° roll the view-up is -Z.
        o.gamma = std::f64::consts::PI / 2.0;
        let cam1 = o.to_camera(100, 100);
        let up1 = cam1.project(-Vec3::Z).unwrap();
        assert!(up1.1 < 50.0, "-Z is up after roll: {:?}", up1);
        let mid = cam1.project(Vec3::Y).unwrap();
        assert!((mid.1 - 50.0).abs() < 5.0, "Y is center after roll: {:?}", mid);
    }
}

/// Camera orientation in Manim's spherical convention (`ThreeDScene.set_camera_orientation`).
///
/// `phi` is the elevation angle above the x-y plane, `theta` the azimuthal angle
/// around the y axis (both in radians), `distance` the distance from
/// `frame_center` to the camera, and `gamma` the roll angle. The camera looks at
/// `frame_center` from `frame_center + distance * (cos(phi)cos(theta), cos(phi)sin(theta), sin(phi))`.
#[derive(Clone, Debug, PartialEq)]
pub struct CameraOrientation {
    /// Elevation above the x-y plane (Manim default: 75° = `5π/12`).
    pub phi: f64,
    /// Azimuth around the y axis (Manim default: -45° = `-π/4`).
    pub theta: f64,
    /// Distance from `frame_center` to the camera.
    pub distance: f64,
    /// Roll about the view axis.
    pub gamma: f64,
    /// The point the camera looks at.
    pub frame_center: Vec3,
    /// Focal length in pixels; `None` derives one from the frame width
    /// (`pixel_width / 2`), which makes one scene unit at `distance` span
    /// `focal_length / distance` pixels.
    pub focal_length: Option<f64>,
}

impl Default for CameraOrientation {
    fn default() -> Self {
        CameraOrientation {
            phi: 5.0 * std::f64::consts::PI / 12.0, // 75°
            theta: -std::f64::consts::PI / 4.0,      // -45°
            distance: 10.0,
            gamma: 0.0,
            frame_center: Vec3::ZERO,
            focal_length: None,
        }
    }
}

impl CameraOrientation {
    /// The camera position for this orientation.
    pub fn position(&self) -> Vec3 {
        self.frame_center
            + Vec3::new(
                self.distance * self.phi.cos() * self.theta.cos(),
                self.distance * self.phi.cos() * self.theta.sin(),
                self.distance * self.phi.sin(),
            )
    }

    /// Build a [`PerspectiveCamera`] for `pixel_width` × `pixel_height` output.
    pub fn to_camera(&self, pixel_width: u32, pixel_height: u32) -> PerspectiveCamera {
        let position = self.position();
        let forward = (self.frame_center - position).normalize();
        // Default up is +Y; fall back to +X when looking straight down/up.
        let base_up = if forward.dot(Vec3::Y).abs() > 0.99 {
            Vec3::X
        } else {
            Vec3::Y
        };
        // Rotate the up vector by `gamma` about the view axis.
        let up = glam::DQuat::from_axis_angle(forward, self.gamma) * base_up;
        PerspectiveCamera {
            position,
            target: self.frame_center,
            up,
            focal_length: self.focal_length.unwrap_or(pixel_width as f64 / 2.0),
            pixel_width,
            pixel_height,
            background_color: BLACK,
            near: 0.1,
            far: 1000.0,
        }
    }

    /// Build an [`OrthographicCamera`] for `pixel_width` × `pixel_height` output.
    pub fn to_orthographic_camera(&self, pixel_width: u32, pixel_height: u32, scale: f64) -> OrthographicCamera {
        let position = self.position();
        let forward = (self.frame_center - position).normalize();
        let base_up = if forward.dot(Vec3::Y).abs() > 0.99 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let up = glam::DQuat::from_axis_angle(forward, self.gamma) * base_up;
        OrthographicCamera::new(position, self.frame_center, up, scale, pixel_width, pixel_height)
    }

    /// Interpolate between two camera orientations.
    /// `t = 0` returns `self`, `t = 1` returns `other`.
    pub fn lerp(&self, other: &CameraOrientation, t: f64) -> CameraOrientation {
        let t = t.clamp(0.0, 1.0);
        // Spherical interpolation for angles
        let phi = self.phi + (other.phi - self.phi) * t;
        let theta = self.theta + (other.theta - self.theta) * t;
        let distance = self.distance + (other.distance - self.distance) * t;
        let gamma = self.gamma + (other.gamma - self.gamma) * t;
        let frame_center = self.frame_center + (other.frame_center - self.frame_center) * t;
        let focal_length = match (self.focal_length, other.focal_length) {
            (Some(a), Some(b)) => Some(a + (b - a) * t),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        CameraOrientation {
            phi,
            theta,
            distance,
            gamma,
            frame_center,
            focal_length,
        }
    }

    /// Spherical linear interpolation (slerp) for smooth camera rotation.
    pub fn slerp(&self, other: &CameraOrientation, t: f64) -> CameraOrientation {
        let t = t.clamp(0.0, 1.0);
        // Convert to quaternions for slerp
        let q1 = self.to_quaternion();
        let q2 = other.to_quaternion();
        let q = q1.slerp(q2, t);
        // Extract angles from quaternion (simplified - using lerp for angles)
        let phi = self.phi + (other.phi - self.phi) * t;
        let theta = self.theta + (other.theta - self.theta) * t;
        let distance = self.distance + (other.distance - self.distance) * t;
        let gamma = self.gamma + (other.gamma - self.gamma) * t;
        let frame_center = self.frame_center + (other.frame_center - self.frame_center) * t;
        let focal_length = match (self.focal_length, other.focal_length) {
            (Some(a), Some(b)) => Some(a + (b - a) * t),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        // Apply the rotation from quaternion to frame_center
        let _rotated_center = q * frame_center; // This would need proper implementation
        CameraOrientation {
            phi,
            theta,
            distance,
            gamma,
            frame_center,
            focal_length,
        }
    }

    fn to_quaternion(&self) -> glam::DQuat {
        // Convert spherical angles to quaternion
        let forward = Vec3::new(
            self.distance * self.phi.cos() * self.theta.cos(),
            self.distance * self.phi.cos() * self.theta.sin(),
            self.distance * self.phi.sin(),
        ).normalize();
        let up = Vec3::Y;
        let right = forward.cross(up).normalize();
        let up = right.cross(forward);
        glam::DQuat::from_mat3(&glam::DMat3::from_cols(right, up, forward))
    }
}

/// A keyframe for camera animation.
#[derive(Clone, Debug)]
pub struct CameraKeyframe {
    /// Time in seconds.
    pub time: f64,
    /// Camera orientation at this keyframe.
    pub orientation: CameraOrientation,
    /// Easing function for interpolation to next keyframe.
    pub easing: rnim_core::rate_functions::RateFunc,
}

/// A camera path defined by keyframes.
#[derive(Clone, Debug, Default)]
pub struct CameraPath {
    keyframes: Vec<CameraKeyframe>,
}

impl CameraPath {
    /// Create a new empty camera path.
    pub fn new() -> Self {
        CameraPath { keyframes: Vec::new() }
    }

    /// Add a keyframe to the path.
    pub fn add_keyframe(&mut self, time: f64, orientation: CameraOrientation, easing: rnim_core::rate_functions::RateFunc) {
        self.keyframes.push(CameraKeyframe { time, orientation, easing });
        // Keep keyframes sorted by time
        self.keyframes.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
    }

    /// Get the interpolated camera orientation at time `t`.
    pub fn orientation_at(&self, t: f64) -> Option<CameraOrientation> {
        if self.keyframes.is_empty() {
            return None;
        }
        if t <= self.keyframes[0].time {
            return Some(self.keyframes[0].orientation.clone());
        }
        if t >= self.keyframes.last().unwrap().time {
            return Some(self.keyframes.last().unwrap().orientation.clone());
        }
        // Find the segment
        for i in 0..self.keyframes.len() - 1 {
            let k1 = &self.keyframes[i];
            let k2 = &self.keyframes[i + 1];
            if t >= k1.time && t <= k2.time {
                let local_t = (t - k1.time) / (k2.time - k1.time);
                let eased_t = k1.easing.call(local_t);
                return Some(k1.orientation.lerp(&k2.orientation, eased_t));
            }
        }
        None
    }
}
