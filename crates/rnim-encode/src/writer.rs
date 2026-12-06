//! [`MovieWriter`]: a [`FrameSink`] that encodes each animation to a partial movie file
//! (cached by content hash), then concatenates them into the final output.

use crate::ffmpeg::{find_ffmpeg, run_ffmpeg, FfmpegWriter};
use crate::format::OutputFormat;
use rnim_core::error::{Result, RnimError};
use rnim_render::Frame;
use rnim_scene::{FrameSink, SegmentAction, SegmentInfo, Timeline};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Maximum number of partial movie files kept per scene (Manim's `max_files_cached`).
pub const MAX_FILES_CACHED: usize = 100;

/// Where outputs go, following Manim's layout:
/// `media/videos/<module>/<480p15>/<Scene>.mp4`, partials in
/// `.../partial_movie_files/<Scene>/<hash>.mp4`.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputLayout {
    /// Root media directory (`--media_dir`).
    pub media_dir: PathBuf,
    /// Module name (the example/source file stem).
    pub module: String,
    /// Quality directory name such as `480p15`.
    pub quality_dir: String,
    /// Scene name.
    pub scene: String,
}

impl OutputLayout {
    /// `media/videos/<module>/<quality>`.
    pub fn video_dir(&self) -> PathBuf {
        self.media_dir
            .join("videos")
            .join(&self.module)
            .join(&self.quality_dir)
    }
    /// Directory of cached partial movie files for this scene.
    pub fn partial_dir(&self) -> PathBuf {
        self.video_dir()
            .join("partial_movie_files")
            .join(&self.scene)
    }
    /// `media/images/<module>`.
    pub fn images_dir(&self) -> PathBuf {
        self.media_dir.join("images").join(&self.module)
    }
    /// Directory holding per-section videos and the JSON index.
    pub fn sections_dir(&self) -> PathBuf {
        self.video_dir().join("sections")
    }
}

/// Writer configuration.
#[derive(Clone, Debug)]
pub struct WriterConfig {
    /// Output paths.
    pub layout: OutputLayout,
    /// Output format.
    pub format: OutputFormat,
    /// Frames per second.
    pub fps: u32,
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Keep alpha (MOV/WebM/GIF).
    pub transparent: bool,
    /// Reuse partial movie files with matching hashes.
    pub caching: bool,
    /// Also write one video per section plus a JSON index.
    pub save_sections: bool,
    /// Output file stem override (`-o`).
    pub output_name: Option<String>,
    /// Video encoding quality preset.
    pub encoding_quality: crate::format::EncodingQuality,
}

/// Progress notifications for UIs (see `rnim-cli`).
#[derive(Clone, Debug, PartialEq)]
pub enum Progress {
    /// A segment starts. `cached` segments produce no frames.
    SegmentStart {
        /// Segment index.
        index: usize,
        /// Display name.
        name: String,
        /// Frames in the segment.
        frames: usize,
        /// True on a cache hit.
        cached: bool,
    },
    /// One frame was written.
    Frame,
    /// A segment finished.
    SegmentEnd,
}

type ProgressFn = Box<dyn FnMut(&Progress)>;

struct Active {
    writer: FfmpegWriter,
    tmp: PathBuf,
    dest: PathBuf,
    index: usize,
}

/// Frame sink that writes movies with FFmpeg.
pub struct MovieWriter {
    cfg: WriterConfig,
    ffmpeg: Option<PathBuf>,
    active: Option<Active>,
    partials: Vec<(usize, PathBuf)>,
    png_counter: usize,
    progress: Option<ProgressFn>,
/// Segments encoded in this run.
pub segments_encoded: usize,
/// Segments reused from the cache.
pub segments_cached: usize,
/// Sounds scheduled during the scene, mixed into the output audio.
pub sounds: Vec<rnim_scene::SoundCue>,
}

fn valid_file(p: &Path) -> bool {
    std::fs::metadata(p).map(|m| m.len() > 0).unwrap_or(false)
}

impl MovieWriter {
    /// Create a writer; checks that FFmpeg is available for video formats.
    ///
    /// # Errors
    /// [`RnimError::Encode`] if FFmpeg is needed but missing.
    pub fn new(cfg: WriterConfig) -> Result<Self> {
        let ffmpeg = if cfg.format == OutputFormat::Png {
            None
        } else {
            Some(find_ffmpeg()?)
        };
        Ok(MovieWriter {
            cfg,
            ffmpeg,
            active: None,
            partials: Vec::new(),
            png_counter: 0,
            progress: None,
            segments_encoded: 0,
            segments_cached: 0,
            sounds: Vec::new(),
        })
    }

    /// Install a progress callback.
    pub fn on_progress(&mut self, f: impl FnMut(&Progress) + 'static) {
        self.progress = Some(Box::new(f));
    }

    /// Schedule sounds to be mixed into the output audio.
    pub fn set_sounds(&mut self, sounds: Vec<rnim_scene::SoundCue>) {
        self.sounds = sounds;
    }

    /// Delete this scene's cached partial movie files (`--flush_cache`).
    ///
    /// # Errors
    /// I/O errors other than "not found".
    pub fn flush_cache(layout: &OutputLayout) -> Result<()> {
        match std::fs::remove_dir_all(layout.partial_dir()) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    fn notify(&mut self, p: Progress) {
        if let Some(f) = self.progress.as_mut() {
            f(&p);
        }
    }

    fn ffmpeg(&self) -> Result<&Path> {
        self.ffmpeg
            .as_deref()
            .ok_or_else(|| RnimError::Encode("this output format does not use FFmpeg".into()))
    }

    fn final_stem(&self) -> String {
        self.cfg
            .output_name
            .clone()
            .unwrap_or_else(|| self.cfg.layout.scene.clone())
    }

    /// Path of the final output file for the configured format.
    pub fn final_path(&self) -> PathBuf {
        match self.cfg.format {
            OutputFormat::Png => self.cfg.layout.images_dir(),
            f => {
                self.cfg
                    .layout
                    .video_dir()
                    .join(format!("{}.{}", self.final_stem(), f.extension()))
            }
        }
    }

    fn concat(&self, parts: &[PathBuf], out: &Path, list_name: &str) -> Result<()> {
        let list = self.cfg.layout.partial_dir().join(list_name);
        std::fs::create_dir_all(self.cfg.layout.partial_dir())?;
        let mut text = String::new();
        for p in parts {
            let abs = std::fs::canonicalize(p)?;
            text.push_str(&format!(
                "file '{}'\n",
                abs.display().to_string().replace('\'', "'\\''")
            ));
        }
        std::fs::write(&list, text)?;
        if let Some(dir) = out.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let args: [&OsStr; 8] = [
            OsStr::new("-f"),
            OsStr::new("concat"),
            OsStr::new("-safe"),
            OsStr::new("0"),
            OsStr::new("-i"),
            list.as_os_str(),
            OsStr::new("-c"),
            OsStr::new("copy"),
        ];
        let mut all: Vec<&OsStr> = args.to_vec();
        all.push(out.as_os_str());
        run_ffmpeg(self.ffmpeg()?, &all)
    }

    fn to_gif(&self, input: &Path, out: &Path) -> Result<()> {
        let filter = if self.cfg.transparent {
            "split[s0][s1];[s0]palettegen=reserve_transparent=1[p];[s1][p]paletteuse=alpha_threshold=128"
        } else {
            "split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse"
        };
        run_ffmpeg(
            self.ffmpeg()?,
            &[
                OsStr::new("-i"),
                input.as_os_str(),
                OsStr::new("-vf"),
                OsStr::new(filter),
                OsStr::new("-loop"),
                OsStr::new("0"),
                out.as_os_str(),
            ],
        )
    }

    /// Concatenate the partial files into the final output (and sections, if enabled).
    /// Returns the final path, or `None` if nothing was rendered.
    ///
    /// # Errors
    /// FFmpeg or I/O failures.
    pub fn finish(&mut self, timeline: &Timeline) -> Result<Option<PathBuf>> {
        if self.cfg.format == OutputFormat::Png {
            return Ok(Some(self.cfg.layout.images_dir()));
        }
        if self.partials.is_empty() {
            return Ok(None);
        }
        let ext = self.cfg.format.partial_extension(self.cfg.transparent);
        let parts: Vec<PathBuf> = self.partials.iter().map(|(_, p)| p.clone()).collect();
        let out = self.final_path();
        if self.cfg.format == OutputFormat::Gif {
            let tmp = self.cfg.layout.partial_dir().join(format!("_concat.{ext}"));
            self.concat(&parts, &tmp, "partial_movie_file_list.txt")?;
            self.to_gif(&tmp, &out)?;
            let _ = std::fs::remove_file(&tmp);
        } else {
            self.concat(&parts, &out, "partial_movie_file_list.txt")?;
        }

        // Mix scheduled sounds into the output audio via FFmpeg amix/adelay.
        if !self.sounds.is_empty() && self.cfg.format != OutputFormat::Gif {
            self.mux_audio(&out)?;
        }

        if self.cfg.save_sections {
            self.write_sections(timeline, ext)?;
        }
        self.prune_cache();
        Ok(Some(out))
    }

    /// Mix `self.sounds` into `out` using FFmpeg's adelay + amix filters.
    fn mux_audio(&self, out: &Path) -> Result<()> {
        let ffmpeg = self.ffmpeg()?;
        let tmp = self
            .cfg
            .layout
            .partial_dir()
            .join(format!("_audio_{}.mp4", self.final_stem()));
        let mut args: Vec<&std::ffi::OsStr> = Vec::new();
        args.push(std::ffi::OsStr::new("-i"));
        args.push(out.as_os_str());

        let mut filter_parts: Vec<String> = Vec::new();
        for (i, cue) in self.sounds.iter().enumerate() {
            args.push(std::ffi::OsStr::new("-i"));
            args.push(cue.sound.path.as_os_str());
            let delay_ms = (cue.start_time * 1000.0) as i64;
            let vol = cue.sound.volume;
            filter_parts.push(format!(
                "[{}:a]adelay={}|{},volume={}[a{}]",
                i + 1,
                delay_ms,
                delay_ms,
                vol,
                i
            ));
        }
        let mix_inputs = (0..self.sounds.len())
            .map(|i| format!("[a{}]", i))
            .collect::<Vec<_>>()
            .join("");
        filter_parts.push(format!(
            "{}amix=inputs={}:duration=longest[a]",
            mix_inputs,
            self.sounds.len()
        ));

        args.push(std::ffi::OsStr::new("-filter_complex"));
        let filter_str = filter_parts.join(";");
        args.push(std::ffi::OsStr::new(filter_str.as_str()));
        args.push(std::ffi::OsStr::new("-map"));
        args.push(std::ffi::OsStr::new("0:v"));
        args.push(std::ffi::OsStr::new("-map"));
        args.push(std::ffi::OsStr::new("[a]"));
        args.push(std::ffi::OsStr::new("-c:v"));
        args.push(std::ffi::OsStr::new("copy"));
        args.push(std::ffi::OsStr::new("-c:a"));
        args.push(std::ffi::OsStr::new("aac"));
        args.push(std::ffi::OsStr::new("-shortest"));
        args.push(tmp.as_os_str());

        run_ffmpeg(ffmpeg, &args)?;
        std::fs::rename(&tmp, out)?;
        Ok(())
    }

    fn write_sections(&self, timeline: &Timeline, ext: &str) -> Result<()> {
        let dir = self.cfg.layout.sections_dir();
        std::fs::create_dir_all(&dir)?;
        let mut entries = Vec::new();
        for (i, sec) in timeline.sections.iter().enumerate() {
            let segs = timeline.section_segments(i);
            let first = sec.first_segment;
            let parts: Vec<PathBuf> = self
                .partials
                .iter()
                .filter(|(idx, _)| *idx >= first && *idx < first + segs.len())
                .map(|(_, p)| p.clone())
                .collect();
            if parts.is_empty() {
                continue;
            }
            let file = format!("{}_{:04}.{}", self.cfg.layout.scene, i, ext);
            self.concat(
                &parts,
                &dir.join(&file),
                &format!("section_{i:04}_list.txt"),
            )?;
            let duration: f64 = segs.iter().map(|s| s.run_time).sum();
            entries.push(format!(
                "  {{\"name\": {:?}, \"type\": \"default.normal\", \"video\": {:?}, \"first_animation_index\": {}, \"num_animations\": {}, \"width\": {}, \"height\": {}, \"avg_frame_rate\": \"{}/1\", \"duration\": \"{:.6}\"}}",
                sec.name,
                file,
                first,
                segs.len(),
                self.cfg.width,
                self.cfg.height,
                self.cfg.fps,
                duration
            ));
        }
        std::fs::write(
            dir.join(format!("{}.json", self.cfg.layout.scene)),
            format!("[\n{}\n]\n", entries.join(",\n")),
        )?;
        Ok(())
    }

    /// Keep only the newest [`MAX_FILES_CACHED`] partial files (never deleting ones in use).
    fn prune_cache(&self) {
        let dir = self.cfg.layout.partial_dir();
        let Ok(rd) = std::fs::read_dir(&dir) else {
            return;
        };
        let ext = self.cfg.format.partial_extension(self.cfg.transparent);
        let mut files: Vec<(std::time::SystemTime, PathBuf)> = rd
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.extension().and_then(|e| e.to_str()) == Some(ext)
                    && !p
                        .file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with('_'))
            })
            .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
            .collect();
        if files.len() <= MAX_FILES_CACHED {
            return;
        }
        files.sort();
        let excess = files.len() - MAX_FILES_CACHED;
        for (_, p) in files.into_iter().take(excess) {
            if !self.partials.iter().any(|(_, used)| *used == p) {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

impl FrameSink for MovieWriter {
    fn begin_segment(&mut self, info: &SegmentInfo) -> Result<SegmentAction> {
        if self.cfg.format == OutputFormat::Png {
            self.notify(Progress::SegmentStart {
                index: info.index,
                name: info.name.clone(),
                frames: info.frame_count,
                cached: false,
            });
            return Ok(SegmentAction::Render);
        }
        let ext = self.cfg.format.partial_extension(self.cfg.transparent);
        let stem = info
            .hash
            .clone()
            .unwrap_or_else(|| format!("uncached_{}", info.index));
        let dest = self.cfg.layout.partial_dir().join(format!("{stem}.{ext}"));
        if self.cfg.caching && info.hash.is_some() && valid_file(&dest) {
            self.partials.push((info.index, dest));
            self.segments_cached += 1;
            self.notify(Progress::SegmentStart {
                index: info.index,
                name: info.name.clone(),
                frames: info.frame_count,
                cached: true,
            });
            self.notify(Progress::SegmentEnd);
            return Ok(SegmentAction::Skip);
        }
        let tmp = self
            .cfg
            .layout
            .partial_dir()
            .join(format!("{stem}.tmp.{ext}"));
        let args = self.cfg.format.encoder_args(self.cfg.transparent, self.cfg.encoding_quality);
        let writer = FfmpegWriter::spawn(
            self.ffmpeg()?,
            self.cfg.width,
            self.cfg.height,
            self.cfg.fps,
            &args,
            &tmp,
        )?;
        self.active = Some(Active {
            writer,
            tmp,
            dest,
            index: info.index,
        });
        self.notify(Progress::SegmentStart {
            index: info.index,
            name: info.name.clone(),
            frames: info.frame_count,
            cached: false,
        });
        Ok(SegmentAction::Render)
    }

    fn write_frame(&mut self, frame: &Frame) -> Result<()> {
        if frame.width != self.cfg.width || frame.height != self.cfg.height {
            return Err(RnimError::Encode(format!(
                "frame is {}x{} but the writer was configured for {}x{}",
                frame.width, frame.height, self.cfg.width, self.cfg.height
            )));
        }
        if self.cfg.format == OutputFormat::Png {
            self.png_counter += 1;
            let path = self.cfg.layout.images_dir().join(format!(
                "{}_{:04}.png",
                self.final_stem(),
                self.png_counter
            ));
            frame.write_png(&path)?;
        } else if let Some(a) = self.active.as_mut() {
            a.writer.write(&frame.rgba)?;
        }
        self.notify(Progress::Frame);
        Ok(())
    }

    fn end_segment(&mut self) -> Result<()> {
        if let Some(a) = self.active.take() {
            a.writer.finish()?;
            std::fs::rename(&a.tmp, &a.dest)?;
            self.partials.push((a.index, a.dest));
            self.segments_encoded += 1;
        }
        self.notify(Progress::SegmentEnd);
        Ok(())
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }
}
