//! Quality presets and frame configuration (Manim `config` subset).

use crate::color::{manim_colors::BLACK, ManimColor};
use crate::constants::FRAME_HEIGHT;

/// Manim quality presets (`-ql`, `-qm`, `-qh`, `-qp`, `-qk`).
///
/// ```
/// use rnim_core::config::Quality;
/// assert_eq!(Quality::Low.pixel_size(), (854, 480));
/// assert_eq!(Quality::Medium.fps(), 30);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Quality {
    /// `l`: 854x480 @ 15 fps.
    Low,
    /// `m`: 1280x720 @ 30 fps.
    Medium,
    /// `h`: 1920x1080 @ 60 fps (Manim's default).
    #[default]
    High,
    /// `p`: 2560x1440 @ 60 fps.
    Production,
    /// `k`: 3840x2160 @ 60 fps.
    FourK,
}

impl Quality {
    /// `(pixel_width, pixel_height)`.
    pub fn pixel_size(self) -> (u32, u32) {
        match self {
            Quality::Low => (854, 480),
            Quality::Medium => (1280, 720),
            Quality::High => (1920, 1080),
            Quality::Production => (2560, 1440),
            Quality::FourK => (3840, 2160),
        }
    }

    /// Frames per second.
    pub fn fps(self) -> u32 {
        match self {
            Quality::Low => 15,
            Quality::Medium => 30,
            _ => 60,
        }
    }

    /// Default supersampling factor for this quality preset.
    pub fn default_supersample(self) -> u32 {
        match self {
            Quality::Low => 2,
            Quality::Medium => 2,
            Quality::High => 2,
            Quality::Production => 2,
            Quality::FourK => 1, // 4K is already high-res, 1x is fine
        }
    }

    /// Parse the CLI letter (`l m h p k`) or the long config name (`low_quality`, ...).
    pub fn parse(s: &str) -> Option<Quality> {
        Some(match s {
            "l" | "low_quality" => Quality::Low,
            "m" | "medium_quality" => Quality::Medium,
            "h" | "high_quality" => Quality::High,
            "p" | "production_quality" => Quality::Production,
            "k" | "fourk_quality" => Quality::FourK,
            _ => return None,
        })
    }

    /// Directory-name suffix used in Manim's output layout (e.g. `480p15`).
    pub fn dir_name(self) -> String {
        let (_, h) = self.pixel_size();
        format!("{}p{}", h, self.fps())
    }
}

/// Frame and pixel configuration shared by cameras and renderers.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderConfig {
    /// Output width in pixels.
    pub pixel_width: u32,
    /// Output height in pixels.
    pub pixel_height: u32,
    /// Frame rate.
    pub frame_rate: u32,
    /// Height of the visible frame in scene units.
    pub frame_height: f64,
    /// Background color (with alpha).
    pub background_color: ManimColor,
    /// RNG seed (`config.seed`).
    pub seed: u64,
    /// Supersampling factor for anti-aliasing (1 = none, 2 = 2x, 4 = 4x).
    /// Renders at `supersample * pixel_width x supersample * pixel_height` then downscales.
    pub supersample: u32,
}

impl RenderConfig {
    /// Config for a quality preset with Manim defaults.
    pub fn from_quality(q: Quality) -> Self {
        let (w, h) = q.pixel_size();
        RenderConfig {
            pixel_width: w,
            pixel_height: h,
            frame_rate: q.fps(),
            frame_height: FRAME_HEIGHT,
            background_color: BLACK,
            seed: 0,
            supersample: q.default_supersample(),
        }
    }

    /// Visible frame width in scene units: `frame_height * pixel_width / pixel_height`.
    pub fn frame_width(&self) -> f64 {
        self.frame_height * self.pixel_width as f64 / self.pixel_height as f64
    }

    /// Effective render width with supersampling applied.
    pub fn render_width(&self) -> u32 {
        self.pixel_width * self.supersample.max(1)
    }

    /// Effective render height with supersampling applied.
    pub fn render_height(&self) -> u32 {
        self.pixel_height * self.supersample.max(1)
    }
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self::from_quality(Quality::default())
    }
}
