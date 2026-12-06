//! Text shaping via HarfBuzz (rustybuzz).
//!
//! Pango shapes text with HarfBuzz using the default OpenType features; rnim enables the same
//! feature set so glyph ids and advances match Manim's Pango output exactly.

use rustybuzz::{Face, Feature, GlyphBuffer, UnicodeBuffer};

/// One positioned glyph of a shaped run.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    /// Glyph id in the font.
    pub id: u16,
    /// Cluster (byte index in the source string).
    pub cluster: usize,
    /// Advance in font units (horizontal).
    pub advance: f64,
    /// Vertical offset in font units.
    pub y_offset: f64,
}

/// HarfBuzz's default OpenType features (what Pango effectively enables).
fn default_features() -> Vec<Feature> {
    [
        b"ccmp", b"locl", b"rlig", b"liga", b"clig", b"calt", b"kern", b"mark", b"mkmk",
    ]
    .into_iter()
    .map(|t| Feature::new(ttf_parser::Tag::from_bytes(t), 1, ..))
    .collect()
}

/// Shape `text` with `face` and return the positioned glyphs in reading order.
pub fn shape(face: &Face, text: &str) -> Vec<Glyph> {
    let mut buffer = UnicodeBuffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let glyphs: GlyphBuffer = rustybuzz::shape(face, &default_features(), buffer);
    glyphs
        .glyph_infos()
        .iter()
        .zip(glyphs.glyph_positions().iter())
        .map(|(i, p)| Glyph {
            id: i.glyph_id as u16,
            cluster: i.cluster as usize,
            advance: f64::from(p.x_advance),
            y_offset: f64::from(p.y_offset),
        })
        .collect()
}
