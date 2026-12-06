//! # rnim-scene
//!
//! [`Scene`] owns a [`rnim_mobject::MobjectTree`], the top-level mobject list, a [`rnim_camera::Camera`], a renderer and
//! a [`Timeline`]. It implements Manim's scene loop: `add`/`remove`/`clear`, `play`, `wait`,
//! `wait_until`, `pause`, `next_section`, with deterministic frame stepping.
//!
//! ```
//! use rnim_scene::{Construct, Scene};
//! use rnim_mobject::prelude::*;
//!
//! struct Demo;
//! impl Construct for Demo {
//!     fn construct(&self, scene: &mut Scene) -> rnim_core::error::Result<()> {
//!         scene.add(Circle::new().set_fill(PINK, 0.5));
//!         scene.wait(1.0)
//!     }
//! }
//! let mut scene = Scene::new(rnim_core::config::RenderConfig::from_quality(rnim_core::config::Quality::Low));
//! Demo.construct(&mut scene).unwrap();
//! assert_eq!(scene.timeline().total_frames(), 15);
//! ```

mod animation;
mod sound;
mod scene;
mod timeline;

pub use animation::{Animation, FrameSink, MemorySink, SegmentAction, SegmentInfo};
pub use scene::scene_hash;
pub use scene::{Construct, Scene, ThreeDScene};
pub use sound::{Sound, SoundCue};
pub use timeline::{time_progression, Section, Segment, SegmentKind, Timeline};
