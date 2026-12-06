//! # rnim-encode
//!
//! Video output for rnim: a [`MovieWriter`] frame sink that pipes frames to FFmpeg, one partial
//! movie file per animation (cached by content hash), concatenated into MP4, WebM, MOV (ProRes
//! 4444, transparent), GIF, or written as a PNG sequence. Optional per-section videos with a
//! JSON index. FFmpeg is the only external binary.
//!
//! The output layout matches Manim's: `media/videos/<module>/<quality>/<Scene>.mp4` with
//! partial files in `partial_movie_files/<Scene>/<hash>.mp4`.
//!
//! ```
//! use rnim_encode::{OutputFormat, OutputLayout};
//! let layout = OutputLayout { media_dir: "media".into(), module: "demo".into(), quality_dir: "480p15".into(), scene: "Intro".into() };
//! assert!(layout.partial_dir().ends_with("videos/demo/480p15/partial_movie_files/Intro"));
//! assert_eq!(OutputFormat::parse("gif").unwrap().extension(), "gif");
//! ```

mod ffmpeg;
mod format;
mod writer;

pub use ffmpeg::{find_ffmpeg, find_ffmpeg_at, run_ffmpeg, FfmpegWriter};
pub use format::{OutputFormat, EncodingQuality};
pub use writer::{MovieWriter, OutputLayout, Progress, WriterConfig, MAX_FILES_CACHED};
