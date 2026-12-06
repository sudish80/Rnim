//! Rendered frame container and PNG output.

use rnim_core::error::{Result, RnimError};
use std::io::BufWriter;
use std::path::Path;

/// A rendered RGBA frame (straight, non-premultiplied alpha, row-major, top row first).
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height * 4` bytes, RGBA8.
    pub rgba: Vec<u8>,
}

impl Frame {
    /// RGBA of pixel `(x, y)`.
    ///
    /// ```
    /// use rnim_render::Frame;
    /// let f = Frame { width: 1, height: 1, rgba: vec![1, 2, 3, 4] };
    /// assert_eq!(f.pixel(0, 0), [1, 2, 3, 4]);
    /// ```
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ]
    }

    /// Write the frame as an 8-bit RGBA PNG, creating parent directories.
    ///
    /// # Errors
    /// [`RnimError::Io`] / [`RnimError::Encode`] on failure.
    pub fn write_png(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = BufWriter::new(std::fs::File::create(path)?);
        let mut enc = png::Encoder::new(file, self.width, self.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc
            .write_header()
            .map_err(|e| RnimError::Encode(e.to_string()))?;
        w.write_image_data(&self.rgba)
            .map_err(|e| RnimError::Encode(e.to_string()))?;
        Ok(())
    }

    /// Composite `over` on top of this frame with source-over alpha blending.
    ///
    /// Returns `None` if the frames differ in size. Both frames use straight alpha.
    pub fn overlay(&mut self, over: &Frame) -> Option<()> {
        if self.width != over.width || self.height != over.height {
            return None;
        }
        for (dst, src) in self.rgba.chunks_exact_mut(4).zip(over.rgba.chunks_exact(4)) {
            let sa = src[3] as f64 / 255.0;
            if sa <= 0.0 {
                continue;
            }
            let da = dst[3] as f64 / 255.0;
            let out_a = sa + da * (1.0 - sa);
            if out_a <= 0.0 {
                dst.copy_from_slice(src);
                continue;
            }
            for i in 0..3 {
                let s = src[i] as f64;
                let d = dst[i] as f64;
                let c = (s * sa + d * da * (1.0 - sa)) / out_a;
                dst[i] = c.round().clamp(0.0, 255.0) as u8;
            }
            dst[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
        Some(())
    }

    /// Mean absolute per-channel difference with another frame of the same size (0..255).
    /// Returns `None` if the sizes differ. Used by golden-image tests.
    pub fn mean_abs_diff(&self, other: &Frame) -> Option<f64> {
        if self.width != other.width || self.height != other.height {
            return None;
        }
        let sum: u64 = self
            .rgba
            .iter()
            .zip(&other.rgba)
            .map(|(a, b)| a.abs_diff(*b) as u64)
            .sum();
        Some(sum as f64 / self.rgba.len() as f64)
    }

    /// Read an 8-bit RGBA PNG into a frame.
    ///
    /// # Errors
    /// [`RnimError::Io`] / [`RnimError::Encode`] on failure.
    pub fn read_png(path: &Path) -> Result<Self> {
        use png::ColorType;
        let file = std::fs::File::open(path).map_err(RnimError::Io)?;
        let mut dec = png::Decoder::new(file);
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = dec
            .read_info()
            .map_err(|e| RnimError::Encode(e.to_string()))?;
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader
            .next_frame(&mut buf)
            .map_err(|e| RnimError::Encode(e.to_string()))?;
        let rgba = match info.color_type {
            ColorType::Rgb => buf
                .chunks_exact(3)
                .flat_map(|c| [c[0], c[1], c[2], 255])
                .collect::<Vec<u8>>(),
            ColorType::Rgba => buf,
            _ => {
                return Err(RnimError::Encode(format!(
                    "unsupported PNG color type {:?}",
                    info.color_type
                )))
            }
        };
        Ok(Frame { width: info.width, height: info.height, rgba })
    }
}
