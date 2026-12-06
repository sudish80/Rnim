//! Output formats and their FFmpeg settings.

use rnim_core::error::{Result, RnimError};

/// Encoding quality presets for video output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum EncodingQuality {
    /// Low quality, fast encoding (CRF 28).
    Low,
    /// Medium quality, balanced (CRF 23).
    Medium,
    /// High quality, default (CRF 18).
    #[default]
    High,
    /// Near-lossless quality (CRF 10).
    Lossless,
}

impl EncodingQuality {
    /// CRF value for H.264/HEVC encoding.
    pub fn h264_crf(self) -> u32 {
        match self {
            EncodingQuality::Low => 28,
            EncodingQuality::Medium => 23,
            EncodingQuality::High => 18,
            EncodingQuality::Lossless => 10,
        }
    }

    /// CRF value for VP9 encoding.
    pub fn vp9_crf(self) -> u32 {
        match self {
            EncodingQuality::Low => 40,
            EncodingQuality::Medium => 35,
            EncodingQuality::High => 30,
            EncodingQuality::Lossless => 20,
        }
    }

    /// FFmpeg preset for H.264 encoding.
    pub fn h264_preset(self) -> &'static str {
        match self {
            EncodingQuality::Low => "medium",
            EncodingQuality::Medium => "slow",
            EncodingQuality::High => "slow",
            EncodingQuality::Lossless => "veryslow",
        }
    }

    /// Parse CLI string.
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.to_ascii_lowercase().as_str() {
            "low" => EncodingQuality::Low,
            "medium" => EncodingQuality::Medium,
            "high" => EncodingQuality::High,
            "lossless" => EncodingQuality::Lossless,
            _ => return None,
        })
    }
}

/// Output container/format (`--format`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OutputFormat {
    /// H.264 in MP4 (default).
    Mp4,
    /// Animated GIF.
    Gif,
    /// VP9 in WebM.
    WebM,
    /// ProRes 4444 in MOV (transparent video).
    Mov,
    /// PNG image sequence (one file per frame).
    Png,
}

impl OutputFormat {
    /// Parse `mp4`, `gif`, `webm`, `mov`, `png`.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] for anything else.
    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s.to_ascii_lowercase().as_str() {
            "mp4" => OutputFormat::Mp4,
            "gif" => OutputFormat::Gif,
            "webm" => OutputFormat::WebM,
            "mov" => OutputFormat::Mov,
            "png" => OutputFormat::Png,
            other => {
                return Err(RnimError::InvalidArgument(format!(
                    "unknown format `{other}`; use mp4, gif, webm, mov or png"
                )))
            }
        })
    }

    /// File extension of the final output.
    pub fn extension(self) -> &'static str {
        match self {
            OutputFormat::Mp4 => "mp4",
            OutputFormat::Gif => "gif",
            OutputFormat::WebM => "webm",
            OutputFormat::Mov => "mov",
            OutputFormat::Png => "png",
        }
    }

    /// Extension of the per-animation partial files. GIFs are assembled from MP4 partials
    /// (or MOV when transparent, so alpha survives).
    pub fn partial_extension(self, transparent: bool) -> &'static str {
        match self {
            OutputFormat::Gif if transparent => "mov",
            OutputFormat::Gif => "mp4",
            f => f.extension(),
        }
    }

    /// FFmpeg encoder arguments for a partial file.
    pub fn encoder_args(self, transparent: bool, quality: EncodingQuality) -> Vec<String> {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        match (self, transparent) {
            (OutputFormat::Mov, _) | (OutputFormat::Gif, true) => a(&[
                "-vcodec",
                "prores_ks",
                "-profile:v",
                "4444",
                "-pix_fmt",
                "yuva444p10le",
            ]),
            (OutputFormat::WebM, true) => a(&[
                "-vcodec",
                "libvpx-vp9",
                "-pix_fmt",
                "yuva420p",
                "-b:v",
                "0",
                "-crf",
                &quality.vp9_crf().to_string(),
            ]),
            (OutputFormat::WebM, false) => a(&[
                "-vcodec",
                "libvpx-vp9",
                "-pix_fmt",
                "yuv420p",
                "-b:v",
                "0",
                "-crf",
                &quality.vp9_crf().to_string(),
            ]),
            _ => a(&[
                "-vcodec",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-crf",
                &quality.h264_crf().to_string(),
                "-preset",
                quality.h264_preset(),
                "-movflags",
                "+faststart",
                "-vf",
                "pad=ceil(iw/2)*2:ceil(ih/2)*2",
            ]),
        }
    }
}
