//! # rnim-render
//!
//! The [`Renderer`] trait and the default CPU backend ([`CpuRenderer`], built on
//! `tiny-skia`). Drawing order and style handling follow Manim's Cairo camera:
//! for each vectorized mobject (sorted by z-index): background stroke, then fill, then stroke.
//!
//! ```
//! use rnim_camera::Camera;
//! use rnim_mobject::prelude::*;
//! use rnim_render::{CpuRenderer, Renderer};
//!
//! let mut tree = MobjectTree::new();
//! let id = tree.graft(&Circle::new().tree, Circle::new().root).unwrap();
//! let frame = CpuRenderer::new(1).render_frame(&tree, &[id], &Camera::with_pixels(160, 90)).unwrap();
//! assert_eq!(frame.width, 160);
//! ```

mod cpu;
mod frame;
mod simple_3d;
mod light;

pub use cpu::CpuRenderer;
pub use frame::Frame;
pub use simple_3d::Simple3DRenderer;
pub use light::{Light, Lighting, Material};

use rnim_camera::{Camera, PerspectiveCamera};
use rnim_core::error::{Result, RnimError};
use rnim_mobject::{MobjectId, MobjectTree};

/// Something that can turn a mobject tree into pixels.
pub trait Renderer {
    /// Render the families of `roots` as seen by `camera`.
    ///
    /// # Errors
    /// Backend-specific failures (e.g. invalid pixel dimensions).
    fn render_frame(
        &mut self,
        tree: &MobjectTree,
        roots: &[MobjectId],
        camera: &Camera,
    ) -> Result<Frame>;

    /// Render the families of `roots` as seen by a perspective `camera`.
    /// Default implementation returns an error; 3D-capable renderers override.
    fn render_frame_3d(
        &mut self,
        _tree: &MobjectTree,
        _roots: &[MobjectId],
        _camera: &PerspectiveCamera,
    ) -> Result<Frame> {
        Err(RnimError::InvalidArgument(
            "3D rendering not supported by this renderer".into(),
        ))
    }

    /// Render the families of `roots` as seen by the 2D `camera` onto a
    /// transparent background (no background fill), for overlaying 2D content
    /// on top of a 3D frame (`ThreeDScene.add_fixed_in_frame_mobjects`).
    ///
    /// The default implementation returns a transparent frame of the camera's
    /// pixel size; renderers that fill a background override this.
    fn render_overlay(
        &mut self,
        tree: &MobjectTree,
        roots: &[MobjectId],
        camera: &Camera,
    ) -> Result<Frame> {
        let _ = (tree, roots, camera);
        Ok(Frame {
            width: camera.pixel_width,
            height: camera.pixel_height,
            rgba: vec![0; (camera.pixel_width * camera.pixel_height * 4) as usize],
        })
    }
}
