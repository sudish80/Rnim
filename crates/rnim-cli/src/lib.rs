//! # rnim-cli
//!
//! Command line handling for scenes built with `rnim::main!`. Flags follow Manim CE:
//! `-p/--preview`, `-q l|m|h|p|k`, `-s/--save_last_frame`, `-t/--transparent`,
//! `-i/--save_as_gif`, `-r W,H`, `--fps`, `-o`, `--format`, `--disable_caching`,
//! `--flush_cache`, `--save_sections`, `--media_dir`, `-c`, `-a/--all`,
//! `-n/--from_animation_number`, `--renderer`, `--config_file`, `--checkhealth`.
//!
//! ```
//! use clap::Parser;
//! let a = rnim_cli::Args::parse_from(["x", "-s", "-ql", "--fps", "24"]);
//! assert!(a.save_last_frame);
//! assert_eq!(a.config().unwrap().frame_rate, 24);
//! ```

use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use rnim_core::color::ManimColor;
use rnim_core::config::{Quality, RenderConfig};
use rnim_core::error::{Result, RnimError};
use rnim_encode::{MovieWriter, OutputFormat, OutputLayout, Progress, WriterConfig};
use rnim_scene::{Construct, FrameSink, SegmentAction, SegmentInfo};
use std::cell::RefCell;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::rc::Rc;

/// Arguments accepted by a scene binary (subset of `manim render`).
#[derive(Parser, Debug, Clone)]
#[command(name = "rnim", about = "Render a rnim scene", version)]
pub struct Args {
    /// Open the result afterwards (`xdg-open` / `open` / `start`).
    #[arg(short = 'p', long = "preview")]
    pub preview: bool,
    /// Save only the last frame as a PNG.
    #[arg(short = 's', long = "save_last_frame")]
    pub save_last_frame: bool,
    /// Quality: l (480p15), m (720p30), h (1080p60), p (1440p60) or k (2160p60).
    #[arg(short = 'q', long = "quality", default_value = "h")]
    pub quality: String,
    /// Transparent background (MOV with alpha unless `--format` says otherwise).
    #[arg(short = 't', long = "transparent")]
    pub transparent: bool,
    /// Write a GIF.
    #[arg(short = 'i', long = "save_as_gif")]
    pub save_as_gif: bool,
    /// Output format: mp4, gif, webm, mov or png.
    #[arg(long = "format")]
    pub format: Option<String>,
    /// Resolution as `W,H` (overrides quality).
    #[arg(short = 'r', long = "resolution")]
    pub resolution: Option<String>,
    /// Frames per second (overrides quality).
    #[arg(long = "fps")]
    pub fps: Option<u32>,
    /// Output file name (without directory or extension).
    #[arg(short = 'o', long = "output_file")]
    pub output_file: Option<String>,
    /// Media directory.
    #[arg(long = "media_dir", default_value = "media")]
    pub media_dir: PathBuf,
    /// Background color (hex or Manim name).
    #[arg(short = 'c', long = "background_color")]
    pub background_color: Option<String>,
    /// Do not reuse cached partial movie files.
    #[arg(long = "disable_caching")]
    pub disable_caching: bool,
    /// Delete cached partial movie files before rendering.
    #[arg(long = "flush_cache")]
    pub flush_cache: bool,
    /// Write one video per section and a JSON index.
    #[arg(long = "save_sections")]
    pub save_sections: bool,
    /// Progress bar: `display` (default) or `none`.
    #[arg(long = "progress_bar", default_value = "display")]
    pub progress_bar: String,
    /// Supersampling factor for anti-aliasing (1 = none, 2 = 2x, 4 = 4x).
    #[arg(long = "supersample", default_value = "0")] // 0 = use quality default
    pub supersample: u32,
    /// Encoding quality: low, medium, high, lossless (affects CRF and preset).
    #[arg(long = "encoding_quality", default_value = "high")]
    pub encoding_quality: String,
    /// Render all scenes (this module has one; accepted for Manim parity).
    #[arg(short = 'a', long = "all")]
    pub all: bool,
    /// Skip rendering animations before this ordinal (they still run).
    #[arg(short = 'n', long = "from_animation_number")]
    pub from_animation_number: Option<usize>,
    /// Renderer: `cpu` (default) or `simple3d` (validated; scenes may override
    /// via `Construct::scene`).
    #[arg(long = "renderer", default_value = "cpu")]
    pub renderer: String,
    /// Read config overrides from a file (`key = value` lines; CLI flags win).
    #[arg(long = "config_file")]
    pub config_file: Option<PathBuf>,
    /// Run environment diagnostics and exit.
    #[arg(long = "checkhealth")]
    pub checkhealth: bool,
}

impl Args {
    /// Build the [`RenderConfig`] these arguments describe.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] for bad quality/resolution; [`RnimError::InvalidColor`].
    pub fn config(&self) -> Result<RenderConfig> {
        self.validate_renderer()?;
        let q = Quality::parse(&self.quality).ok_or_else(|| {
            RnimError::InvalidArgument(format!(
                "unknown quality `{}`; use l, m, h, p or k",
                self.quality
            ))
        })?;
        let mut c = RenderConfig::from_quality(q);
        if let Some(path) = &self.config_file {
            apply_config_file(&mut c, path)?;
        }
        if let Some(r) = &self.resolution {
            let bad = || {
                RnimError::InvalidArgument(format!("resolution `{r}` must look like `1280,720`"))
            };
            let (w, h) = r.split_once(',').ok_or_else(bad)?;
            c.pixel_width = w.trim().parse().map_err(|_| bad())?;
            c.pixel_height = h.trim().parse().map_err(|_| bad())?;
            if c.pixel_width == 0 || c.pixel_height == 0 {
                return Err(bad());
            }
        }
        if let Some(fps) = self.fps {
            if fps == 0 {
                return Err(RnimError::InvalidArgument("--fps must be positive".into()));
            }
            c.frame_rate = fps;
        }
        if let Some(bg) = &self.background_color {
            c.background_color = ManimColor::parse(bg)?;
        }
        if self.transparent {
            c.background_color = c.background_color.opacity(0.0);
        }
        if self.supersample > 0 {
            c.supersample = self.supersample;
        }
        Ok(c)
    }

    /// Validate `--renderer` (accepted values; scenes may override the renderer
    /// via [`Construct::scene`]).
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] for an unknown renderer.
    pub fn validate_renderer(&self) -> Result<()> {
        match self.renderer.as_str() {
            "cpu" | "simple3d" => Ok(()),
            other => Err(RnimError::InvalidArgument(format!(
                "unknown renderer `{other}`; use `cpu` or `simple3d`"
            ))),
        }
    }

    /// The output format: `--format`, else GIF for `-i`, MOV for `-t`, else MP4.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] for an unknown format.
    pub fn output_format(&self) -> Result<OutputFormat> {
        if let Some(f) = &self.format {
            return OutputFormat::parse(f);
        }
        Ok(if self.save_as_gif {
            OutputFormat::Gif
        } else if self.transparent {
            OutputFormat::Mov
        } else {
            OutputFormat::Mp4
        })
    }

    /// The encoding quality for video output.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] for an unknown quality.
    pub fn encoding_quality(&self) -> Result<rnim_encode::EncodingQuality> {
        rnim_encode::EncodingQuality::parse(&self.encoding_quality).ok_or_else(|| {
            rnim_core::error::RnimError::InvalidArgument(format!(
                "unknown encoding quality `{}`, use low, medium, high, or lossless",
                self.encoding_quality
            ))
        })
    }
}

/// Apply `key = value` overrides from a config file (lines starting with `#`
/// and blank lines are ignored). Supported keys: `frame_height`,
/// `pixel_width`, `pixel_height`, `frame_rate`/`fps`, `background_color`,
/// `transparent`, `supersample`. Command-line flags are applied afterwards and win.
///
/// # Errors
/// [`RnimError::Io`] on read failure; [`RnimError::InvalidArgument`] for
/// unknown keys or unparsable values.
fn apply_config_file(c: &mut RenderConfig, path: &std::path::Path) -> Result<()> {
    let text = std::fs::read_to_string(path).map_err(RnimError::Io)?;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (k, v) = line.split_once('=').ok_or_else(|| {
            RnimError::InvalidArgument(format!(
                "config line {}: expected `key = value`",
                i + 1
            ))
        })?;
        let bad = |k: &str| {
            RnimError::InvalidArgument(format!(
                "config line {}: bad value for `{k}`",
                i + 1
            ))
        };
        match k.trim() {
            "frame_height" => c.frame_height = v.trim().parse().map_err(|_| bad("frame_height"))?,
            "pixel_width" => c.pixel_width = v.trim().parse().map_err(|_| bad("pixel_width"))?,
            "pixel_height" => c.pixel_height = v.trim().parse().map_err(|_| bad("pixel_height"))?,
            "frame_rate" | "fps" => {
                c.frame_rate = v.trim().parse().map_err(|_| bad("frame_rate"))?
            }
            "background_color" => c.background_color = ManimColor::parse(v.trim())?,
            "transparent" => {
                let b = v.trim().parse::<bool>().map_err(|_| bad("transparent"))?;
                if b {
                    c.background_color = c.background_color.opacity(0.0);
                }
            }
            "supersample" => c.supersample = v.trim().parse().map_err(|_| bad("supersample"))?,
            other => {
                return Err(RnimError::InvalidArgument(format!(
                    "config line {}: unknown key `{other}`",
                    i + 1
                )))
            }
        }
    }
    Ok(())
}

/// Run environment diagnostics (`rnim --checkhealth`) and return the exit code.
pub fn checkhealth(args: &Args) -> std::process::ExitCode {
    let mut ok = true;
    let mut report = |status: bool, label: &str, detail: String| {
        println!("[{}] {label}: {detail}", if status { "ok" } else { "warn" });
        ok &= status;
    };

    match rnim_encode::find_ffmpeg() {
        Ok(p) => report(true, "ffmpeg", format!("found at {}", p.display())),
        Err(e) => report(false, "ffmpeg", e.to_string()),
    }

    let face = rnim_text::resolve("", rnim_text::Weight::Normal, rnim_text::Slant::Normal);
    report(
        !face.data().is_empty(),
        "bundled fonts",
        format!("default face loads ({} bytes)", face.data().len()),
    );

    match std::fs::create_dir_all(&args.media_dir) {
        Ok(()) => {
            let probe = args.media_dir.join(".checkhealth_probe");
            match std::fs::write(&probe, b"") {
                Ok(()) => {
                    let _ = std::fs::remove_file(&probe);
                    report(true, "media dir", format!("{} is writable", args.media_dir.display()));
                }
                Err(e) => report(false, "media dir", e.to_string()),
            }
        }
        Err(e) => report(false, "media dir", e.to_string()),
    }

    match args.config() {
        Ok(_) => report(true, "config", "arguments parse".into()),
        Err(e) => report(false, "config", e.to_string()),
    }

    if ok {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

/// What a run produced.
#[derive(Debug, Clone, PartialEq)]
pub struct RunOutput {
    /// Main output (video file, PNG, or the PNG sequence directory).
    pub path: PathBuf,
    /// Partial movie files encoded in this run.
    pub segments_encoded: usize,
    /// Partial movie files reused from the cache.
    pub segments_cached: usize,
}

/// Lets the scene own a sink while the caller keeps the writer for `finish`.
struct SharedWriter(Rc<RefCell<MovieWriter>>);

impl FrameSink for SharedWriter {
    fn begin_segment(&mut self, i: &SegmentInfo) -> Result<SegmentAction> {
        self.0.borrow_mut().begin_segment(i)
    }
    fn write_frame(&mut self, f: &rnim_render::Frame) -> Result<()> {
        self.0.borrow_mut().write_frame(f)
    }
    fn end_segment(&mut self) -> Result<()> {
        self.0.borrow_mut().end_segment()
    }
}

fn progress_bar_callback() -> impl FnMut(&Progress) + 'static {
    let bar: RefCell<Option<ProgressBar>> = RefCell::new(None);
    move |p| match p {
        Progress::SegmentStart {
            index,
            name,
            frames,
            cached,
        } => {
            let b = ProgressBar::new(*frames as u64);
            b.set_style(
                ProgressStyle::with_template("{msg:40} {bar:30} {pos}/{len} frames")
                    .unwrap_or_else(|_| ProgressStyle::default_bar())
                    .progress_chars("=> "),
            );
            b.set_message(format!(
                "Animation {index}: {name}{}",
                if *cached { " (cached)" } else { "" }
            ));
            if *cached {
                b.set_position(*frames as u64);
            }
            *bar.borrow_mut() = Some(b);
        }
        Progress::Frame => {
            if let Some(b) = bar.borrow().as_ref() {
                b.inc(1);
            }
        }
        Progress::SegmentEnd => {
            if let Some(b) = bar.borrow_mut().take() {
                b.finish();
            }
        }
    }
}

/// Run a scene according to `args`. `module` and `name` form the output paths
/// (`<media_dir>/videos/<module>/<quality>/<name>.mp4`, `<media_dir>/images/<module>/<name>.png`).
///
/// # Errors
/// Configuration, rendering, FFmpeg or I/O errors.
pub fn run_scene(
    scene_def: &dyn Construct,
    module: &str,
    name: &str,
    args: &Args,
) -> Result<RunOutput> {
    let config = args.config()?;
    let mut scene = scene_def.scene(config.clone());
    if let Some(n) = args.from_animation_number {
        scene.set_from_animation_number(n);
    }
    let format = args.output_format()?;
    if args.save_last_frame {
        scene.skip_animations = true;
        scene_def.construct(&mut scene)?;
        let file = args.output_file.clone().unwrap_or_else(|| name.to_string());
        let file = if file.ends_with(".png") {
            file
        } else {
            format!("{file}.png")
        };
        let path = args.media_dir.join("images").join(module).join(file);
        scene.save_last_frame(&path)?;
        return Ok(RunOutput {
            path,
            segments_encoded: 0,
            segments_cached: 0,
        });
    }
    let layout = OutputLayout {
        media_dir: args.media_dir.clone(),
        module: module.to_string(),
        quality_dir: format!("{}p{}", config.pixel_height, config.frame_rate),
        scene: name.to_string(),
    };
    if args.flush_cache {
        MovieWriter::flush_cache(&layout)?;
    }
    let encoding_quality = args.encoding_quality()?;
    let mut writer = MovieWriter::new(WriterConfig {
        layout,
        format,
        fps: config.frame_rate,
        width: config.pixel_width,
        height: config.pixel_height,
        transparent: args.transparent,
        caching: !args.disable_caching,
        save_sections: args.save_sections,
        output_name: args.output_file.clone(),
        encoding_quality,
    })?;
    if args.progress_bar != "none" && std::io::stderr().is_terminal() {
        writer.on_progress(progress_bar_callback());
    }
    let writer = Rc::new(RefCell::new(writer));
    scene.set_sink(Box::new(SharedWriter(writer.clone())));
    scene_def.construct(&mut scene)?;
    writer.borrow_mut().set_sounds(scene.sounds.clone());
    let mut w = writer.borrow_mut();
    let path = w.finish(scene.timeline())?.ok_or_else(|| {
        RnimError::InvalidArgument("the scene produced no animations or waits, so there is no video to write; add `scene.wait(1.0)` or use -s".into())
    })?;
    Ok(RunOutput {
        path,
        segments_encoded: w.segments_encoded,
        segments_cached: w.segments_cached,
    })
}

fn open_preview(path: &std::path::Path) {
    let (cmd, args): (&str, Vec<&std::ffi::OsStr>) = if cfg!(target_os = "macos") {
        ("open", vec![path.as_os_str()])
    } else if cfg!(target_os = "windows") {
        (
            "cmd",
            vec![
                std::ffi::OsStr::new("/C"),
                std::ffi::OsStr::new("start"),
                std::ffi::OsStr::new(""),
                path.as_os_str(),
            ],
        )
    } else {
        ("xdg-open", vec![path.as_os_str()])
    };
    if std::process::Command::new(cmd).args(args).spawn().is_err() {
        eprintln!("rnim: could not open a viewer for {}", path.display());
    }
}

/// Entry point used by `rnim::main!`: parse `std::env::args`, render, report.
pub fn main_for(scene_def: &dyn Construct, module: &str, name: &str) -> std::process::ExitCode {
    let args = Args::parse();
    if args.checkhealth {
        return checkhealth(&args);
    }
    match run_scene(scene_def, module, name, &args) {
        Ok(out) => {
            println!("File ready at '{}'", out.path.display());
            if out.segments_cached > 0 {
                println!(
                    "({} of {} animations came from the cache)",
                    out.segments_cached,
                    out.segments_cached + out.segments_encoded
                );
            }
            if args.preview {
                open_preview(&out.path);
            }
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
