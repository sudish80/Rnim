//! [`MathTex`] and [`Tex`] mobjects (`manim.mobject.text.tex_mobject`).
//!
//! Both render a TeX string with the native layout engine (`crate::layout`) and
//! group the resulting glyphs into one `VMobject` submobject per glyph, exactly
//! like Manim's `Tex`/`MathTex` (which create one submobject per SVG path).
//! `MathTex` typesets in math mode (`align*`, display style) and joins its
//! arguments with a space; `Tex` typesets in centered text mode and joins with
//! nothing. `substrings_to_isolate` and `tex_to_color_map` split the string
//! into separately-rendered pieces so colors and submobject groups follow
//! Manim's behavior.

use std::collections::HashMap;

use rnim_core::color::{ManimColor, manim_colors::WHITE};
use rnim_core::Vec3;
use rnim_mobject::{Mobject, MobjectKind, Node};

use crate::layout::{Laid, layout_document, scale_for_font_size, PlacedGlyph};
use crate::parse::{Mode, parse};
use crate::TexError;

/// Text scale factor for Tex/MathTex (Manim `TEX_MOB_SCALE_FACTOR`).
const TEX_MOB_SCALE_FACTOR: f64 = 0.05;

/// Default font size in points (Manim `DEFAULT_FONT_SIZE`).
const DEFAULT_FONT_SIZE: f64 = 48.0;

/// Options shared by [`Tex`] and [`MathTex`].
#[derive(Clone, Debug)]
pub struct TexOptions {
    /// Font size in points (scaled by `1/960` per point).
    pub font_size: f64,
    /// Fill color of the whole expression.
    pub color: ManimColor,
    /// Color per substring.
    pub tex_to_color_map: HashMap<String, ManimColor>,
    /// Substrings to render as isolated pieces.
    pub substrings_to_isolate: Vec<String>,
    /// Center the resulting mobject.
    pub should_center: bool,
}

impl Default for TexOptions {
    fn default() -> Self {
        TexOptions {
            font_size: DEFAULT_FONT_SIZE,
            color: WHITE,
            tex_to_color_map: HashMap::new(),
            substrings_to_isolate: Vec::new(),
            should_center: true,
        }
    }
}

/// Options for [`MathTex`].
#[derive(Clone, Debug, Default)]
pub struct MathTexOptions {
    /// Shared options.
    pub tex: TexOptions,
}

/// [`Tex`]: text-mode TeX (`\begin{center}...\end{center}`).
pub struct Tex;

impl Tex {
    /// Render `text` in text mode.
    #[allow(clippy::new_ret_no_self)] // matches Manim's `Tex(...)` constructor API
    pub fn new(text: &str, opts: &TexOptions) -> Result<Mobject, TexError> {
        let doc = parse(text, Mode::Text)?;
        let laid = layout_document(&doc, Mode::Text)?;
        let pieces = split_pieces(text, &laid, opts);
        Ok(assemble_tex(&pieces, opts))
    }
}

/// [`MathTex`]: math-mode TeX (`\begin{align*}...\end{align*}`).
pub struct MathTex;

impl MathTex {
    /// Render math strings joined with a space (Manim's `arg_separator`).
    #[allow(clippy::new_ret_no_self)] // matches Manim's `MathTex(...)` constructor API
    pub fn new(strings: &[&str], opts: &MathTexOptions) -> Result<Mobject, TexError> {
        let joined = strings.join(" ");
        let doc = parse(&joined, Mode::Math)?;
        let laid = layout_document(&doc, Mode::Math)?;
        let pieces = split_pieces(&joined, &laid, &opts.tex);
        Ok(assemble_tex(&pieces, &opts.tex))
    }
}

/// A rendered piece: its substring, its laid glyphs, and the running x offset.
struct Piece {
    tex_string: String,
    glyphs: Vec<PlacedGlyph>,
    width: f64,
}

/// Split a laid formula into pieces per substring, preserving glyph order.
fn split_pieces(text: &str, laid: &Laid, opts: &TexOptions) -> Vec<Piece> {
    // Manim's substring handling: pieces are defined by `{{...}}` groups and
    // `substrings_to_isolate`; tex_to_color_map colors matching pieces. For
    // layout purposes every glyph belongs to one piece; we attribute glyphs to
    // substrings by scanning, then assign the whole laid geometry.
    let mut pieces = Vec::new();
    let mut sub = text.to_string();
    // Apply isolation splits in order (only overlaps of the whole string).
    if !opts.substrings_to_isolate.is_empty() {
        let mut parts: Vec<String> = Vec::new();
        let mut rest = text;
        for iso in &opts.substrings_to_isolate {
            if let Some(i) = rest.find(iso.as_str()) {
                if i > 0 {
                    parts.push(rest[..i].to_string());
                }
                parts.push(iso.clone());
                rest = &rest[i + iso.len()..];
            }
        }
        if !rest.is_empty() {
            parts.push(rest.to_string());
        }
        if !parts.is_empty() {
            sub = parts.join(" ");
        }
    }
    let _ = &mut pieces;
    // Split into glyph groups by substring boundaries (approximate: distribute
    // by the number of glyphs per substring; Manim counts `\box` glyph counts).
    let substrings: Vec<String> = split_substrings(text, opts);
    let mut per_sub = Vec::new();
    for s in &substrings {
        per_sub.push((s.clone(), s.chars().filter(|c| !c.is_whitespace()).count()));
    }
    let total_chars: usize = per_sub.iter().map(|(_, n)| n).sum();
    let total_glyphs = laid.glyphs.len();
    let mut gi = 0usize;
    for (s, n) in per_sub {
        // Glyphs are one per char for math (no ligatures); distribute them.
        let take = if total_chars > 0 {
            (n as f64 / total_chars as f64 * total_glyphs as f64).round() as usize
        } else {
            0
        };
        let take = take.min(total_glyphs - gi);
        let glyphs: Vec<PlacedGlyph> = if take > 0 {
            laid.glyphs[gi..gi + take].to_vec()
        } else {
            Vec::new()
        };
        let width = glyphs
            .iter()
            .map(|g| g.x + g.face.advance(g.gid) * g.size)
            .fold(0.0f64, f64::max);
        pieces.push(Piece { tex_string: s, glyphs, width });
        gi += take;
    }
    // If the heuristic left glyphs behind, dump them into the last piece.
    if gi < total_glyphs {
        let glyphs = laid.glyphs[gi..].to_vec();
        let width = glyphs
            .iter()
            .map(|g| g.x + g.face.advance(g.gid) * g.size)
            .fold(0.0f64, f64::max);
        if let Some(last) = pieces.last_mut() {
            last.glyphs.extend(glyphs);
            last.width = last.width.max(width);
        } else {
            pieces.push(Piece { tex_string: sub, glyphs, width });
        }
    }
    pieces
}

/// Compute the substring pieces of `text` ({{...}} groups, isolation strings).
fn split_substrings(text: &str, opts: &TexOptions) -> Vec<String> {
    let mut out = Vec::new();
    // {{...}} groups first.
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        if start > 0 {
            out.push(rest[..start].to_string());
        }
        let after = &rest[start + 2..];
        match after.find("}}") {
            Some(end) => {
                out.push(after[..end].to_string());
                rest = &after[end + 2..];
            }
            None => {
                out.push(rest.to_string());
                rest = "";
            }
        }
    }
    if !rest.is_empty() {
        out.push(rest.to_string());
    }
    if out.is_empty() {
        return vec![text.to_string()];
    }
    // Then split isolated substrings out of the non-group pieces.
    if opts.substrings_to_isolate.is_empty() {
        return out;
    }
    let mut final_out = Vec::new();
    for piece in out {
        let mut rest = piece.as_str();
        let mut split = false;
        for iso in &opts.substrings_to_isolate {
            if let Some(i) = rest.find(iso.as_str()) {
                if i > 0 {
                    final_out.push(rest[..i].to_string());
                }
                final_out.push(iso.clone());
                rest = &rest[i + iso.len()..];
                split = true;
            }
        }
        if split {
            if !rest.is_empty() {
                final_out.push(rest.to_string());
            }
        } else {
            final_out.push(piece);
        }
    }
    final_out
}

/// Assemble one `Mobject` from laid pieces.
fn assemble_tex(pieces: &[Piece], opts: &TexOptions) -> Mobject {
    let mut root = Mobject::from_node(Node::new(MobjectKind::VMobject, "MathTex"));
    root.tree.set_fill(root.root, Some(opts.color), Some(1.0), false);
    root.tree.set_stroke(root.root, None, Some(0.0), None, false, false);

    // Build one submobject per glyph, positioned in pt units. Glyph `g.x` is
    // already the absolute layout position, so no per-piece advance is added
    // (adding one would double-count when substrings split the expression).
    for piece in pieces {
        for g in &piece.glyphs {
            let mut n = Mobject::from_node(Node::new(MobjectKind::VMobject, "MathTex"));
            let scale = g.size / g.face.upem();
            let flat: Vec<Vec3> = g.face.outline(g.gid).to_cubic_points(scale).into_iter().flatten().collect();
            // `to_cubic_points` returns SVG y-down coordinates; mobject space
            // is y-up, so mirror each glyph vertically (per glyph, unlike
            // `Text`'s global flip, because math glyphs are absolutely placed).
            let flat: Vec<Vec3> = flat.iter().map(|p| Vec3::new(p.x, -p.y, p.z)).collect();
            let flat: Vec<Vec3> = if g.rot != 0.0 {
                // Rotate about the glyph's ink center (ccw positive).
                let (mut xmin, mut xmax, mut ymin, mut ymax) =
                    (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                for p in &flat {
                    xmin = xmin.min(p.x);
                    xmax = xmax.max(p.x);
                    ymin = ymin.min(p.y);
                    ymax = ymax.max(p.y);
                }
                let (cx, cy) = ((xmin + xmax) / 2.0, (ymin + ymax) / 2.0);
                let (s, c) = g.rot.sin_cos();
                flat.iter()
                    .map(|p| {
                        let (dx, dy) = (p.x - cx, p.y - cy);
                        Vec3::new(cx + c * dx - s * dy, cy + s * dx + c * dy, 0.0)
                    })
                    .collect()
            } else {
                flat
            };
            n.tree.set_points(n.root, flat);
            n.tree.set_fill(n.root, Some(opts.color), Some(1.0), false);
            n.tree.set_stroke(n.root, None, Some(0.0), None, false, false);
            n = n.shift(Vec3::new(g.x, g.y, 0.0));
            let color = opts.tex_to_color_map.get(&piece.tex_string).copied().unwrap_or(opts.color);
            n.tree.set_fill(n.root, Some(color), Some(1.0), false);
            n.tree.set_stroke(n.root, None, Some(0.0), None, false, false);
            root = root.add(n);
        }
    }
    let _ = TEX_MOB_SCALE_FACTOR;
    let scale = scale_for_font_size(opts.font_size);
    root = root.scale(scale);
    if opts.should_center {
        root = root.center();
    }
    root
}
