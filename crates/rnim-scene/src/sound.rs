//! Sound support (`manim.mobject.Sound`).
//!
//! [`Sound`] loads an audio file and [`Scene::add_sound`] schedules it at a
//! given time. During encoding, sounds are mixed with FFmpeg's `amix`/`adelay`
//! filters and muxed into the output video.

use rnim_core::error::{Result, RnimError};
use std::path::PathBuf;

/// A sound loaded from a file.
#[derive(Clone, Debug)]
pub struct Sound {
    /// Path to the audio file.
    pub path: PathBuf,
    /// Volume multiplier (1.0 = normal).
    pub volume: f64,
}

impl Sound {
    /// Load an audio file from `path`.
    ///
    /// # Errors
    /// [`RnimError::Io`] if the file cannot be read.
    pub fn new(path: &str) -> Result<Self> {
        let p = PathBuf::from(path);
        if !p.is_file() {
            return Err(RnimError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("sound file not found: {path}"),
            )));
        }
        Ok(Sound { path: p, volume: 1.0 })
    }

    /// Set the volume multiplier.
    pub fn with_volume(mut self, volume: f64) -> Self {
        self.volume = volume;
        self
    }
}

/// A scheduled sound: when it starts relative to the scene clock.
#[derive(Clone, Debug)]
pub struct SoundCue {
    /// The sound to play.
    pub sound: Sound,
    /// Seconds into the scene when the sound starts.
    pub start_time: f64,
}
