//! Thin wrapper around the `ffmpeg` binary.

use rnim_core::error::{Result, RnimError};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};

const INSTALL_HINT: &str = "install it (Linux: `sudo apt install ffmpeg`, macOS: `brew install ffmpeg`, Windows: `winget install Gyan.FFmpeg`) \
or point rnim at it with the RNIM_FFMPEG environment variable";

/// Locate `ffmpeg`: `$RNIM_FFMPEG` if set, otherwise `ffmpeg` on the `PATH`.
///
/// # Errors
/// [`RnimError::Encode`] with install instructions when FFmpeg cannot be run.
pub fn find_ffmpeg() -> Result<PathBuf> {
    find_ffmpeg_at(
        std::env::var_os("RNIM_FFMPEG")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("ffmpeg")),
    )
}

/// Check that `candidate` runs as FFmpeg and return it.
///
/// # Errors
/// [`RnimError::Encode`] with install instructions when it cannot be run.
pub fn find_ffmpeg_at(candidate: PathBuf) -> Result<PathBuf> {
    match Command::new(&candidate)
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
    {
        Ok(s) if s.success() => Ok(candidate),
        Ok(s) => Err(RnimError::Encode(format!(
            "`{} -version` failed with {s}",
            candidate.display()
        ))),
        Err(e) => Err(RnimError::Encode(format!(
            "FFmpeg not found ({}: {e}); {INSTALL_HINT}",
            candidate.display()
        ))),
    }
}

/// A running FFmpeg process reading raw RGBA frames from stdin.
pub struct FfmpegWriter {
    child: Child,
    stdin: Option<ChildStdin>,
    stderr: Option<std::thread::JoinHandle<String>>,
}

impl FfmpegWriter {
    /// Start encoding `width x height` RGBA frames at `fps` into `out` with `encoder_args`.
    ///
    /// # Errors
    /// [`RnimError::Encode`] if the process cannot be started.
    pub fn spawn(
        ffmpeg: &Path,
        width: u32,
        height: u32,
        fps: u32,
        encoder_args: &[String],
        out: &Path,
    ) -> Result<Self> {
        if let Some(dir) = out.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut child = Command::new(ffmpeg)
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-s"])
            .arg(format!("{width}x{height}"))
            .args(["-pix_fmt", "rgba", "-r"])
            .arg(fps.to_string())
            .args(["-i", "-", "-an"])
            .args(encoder_args)
            .arg(out)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                RnimError::Encode(format!(
                    "could not start FFmpeg ({}): {e}",
                    ffmpeg.display()
                ))
            })?;
        let stdin = child.stdin.take();
        let mut err = child.stderr.take();
        let stderr = std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(e) = err.as_mut() {
                let _ = e.read_to_string(&mut s);
            }
            s
        });
        Ok(FfmpegWriter {
            child,
            stdin,
            stderr: Some(stderr),
        })
    }

    /// Send one RGBA frame.
    ///
    /// # Errors
    /// [`RnimError::Encode`] if FFmpeg closed its input (usually an encoder error).
    pub fn write(&mut self, rgba: &[u8]) -> Result<()> {
        let Some(stdin) = self.stdin.as_mut() else {
            return Err(RnimError::Encode("FFmpeg input already closed".into()));
        };
        stdin.write_all(rgba).map_err(|e| {
            let msg = self
                .finish_inner()
                .err()
                .map(|x| x.to_string())
                .unwrap_or_default();
            RnimError::Encode(format!("writing a frame to FFmpeg failed: {e}. {msg}"))
        })
    }

    fn finish_inner(&mut self) -> Result<()> {
        drop(self.stdin.take());
        let status = self.child.wait()?;
        let err = self
            .stderr
            .take()
            .and_then(|h| h.join().ok())
            .unwrap_or_default();
        if status.success() {
            Ok(())
        } else {
            Err(RnimError::Encode(format!(
                "FFmpeg exited with {status}: {}",
                err.trim()
            )))
        }
    }

    /// Close the input and wait for FFmpeg to finish.
    ///
    /// # Errors
    /// [`RnimError::Encode`] with FFmpeg's error output on failure.
    pub fn finish(mut self) -> Result<()> {
        self.finish_inner()
    }
}

/// Run `ffmpeg` with the given arguments (`-y -loglevel error` are added).
///
/// # Errors
/// [`RnimError::Encode`] with FFmpeg's error output on failure.
pub fn run_ffmpeg(ffmpeg: &Path, args: &[&std::ffi::OsStr]) -> Result<()> {
    let out = Command::new(ffmpeg)
        .args(["-y", "-loglevel", "error"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| RnimError::Encode(format!("could not start FFmpeg: {e}")))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(RnimError::Encode(format!(
            "FFmpeg failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }
}
