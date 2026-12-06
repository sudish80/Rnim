//! The `Text` mobject (Manim CE 0.19.1 `manim.mobject.text.text_mobject.Text`).
//!
//! rnim renders text with the bundled fonts, HarfBuzz shaping and raw glyph outlines, so the
//! resulting points match Manim's Pango/Cairo pipeline (which Manim then post-processes the
//! same way: mirror vertically, close open contours, center, scale by
//! `TEXT_MOB_SCALE_FACTOR`).

use crate::font::{resolve, FaceData, Slant, Weight};
use crate::outline::glyph_outline;
use crate::shape::shape;
use rnim_core::color::{manim_colors::WHITE, ManimColor};
use rnim_core::Vec3;
use rnim_mobject::{Mobject, MobjectId, MobjectKind, Node};

/// Manim `DEFAULT_FONT_SIZE`.
pub const DEFAULT_FONT_SIZE: f64 = 48.0;
/// Manim `TEXT_MOB_SCALE_FACTOR`.
pub const TEXT_MOB_SCALE_FACTOR: f64 = 0.05;
/// Manim `DEFAULT_LINE_SPACING_SCALE`.
pub const DEFAULT_LINE_SPACING_SCALE: f64 = 0.3;
/// Manim `TEXT2SVG_ADJUSTMENT_FACTOR`.
pub const TEXT2SVG_ADJUSTMENT_FACTOR: f64 = 4.8;
/// Manim `START_X` (SVG canvas origin, in px at 96 dpi).
pub const START_X: f64 = 30.0;
/// Manim `START_Y` (SVG canvas origin, in px at 96 dpi).
pub const START_Y: f64 = 20.0;

/// Options for [`Text::new`] mirroring Manim's `Text.__init__` parameters.
#[derive(Clone, Debug)]
pub struct TextOptions {
    /// Font size in Manim units (default 48; the Pango size is `font_size / 4.8` pt).
    pub font_size: f64,
    /// Line spacing multiplier (default -1 = auto: `1.3 * font_size`).
    pub line_spacing: f64,
    /// Font family name (empty = default `DejaVu Sans`).
    pub font: String,
    /// Font slant.
    pub slant: Slant,
    /// Font weight.
    pub weight: Weight,
    /// Tab width in spaces (default 4).
    pub tab_width: usize,
    /// Center the resulting mobject at the origin (Manim default).
    pub should_center: bool,
    /// Target height (disables the default 0.05 scale).
    pub height: Option<f64>,
    /// Target width (disables the default 0.05 scale).
    pub width: Option<f64>,
    /// Disable ligatures (Manim `disable_ligatures`).
    pub disable_ligatures: bool,
    /// Whole-text color (default white).
    pub color: ManimColor,
    /// Whole-text gradient (overrides `color`).
    pub gradient: Option<Vec<ManimColor>>,
    /// Per-range color overrides: `(start, end)` byte ranges to color.
    pub t2c: Vec<(Range, ManimColor)>,
    /// Per-range font overrides.
    pub t2f: Vec<(Range, String)>,
    /// Per-range slant overrides.
    pub t2s: Vec<(Range, Slant)>,
    /// Per-range weight overrides.
    pub t2w: Vec<(Range, Weight)>,
}

impl Default for TextOptions {
    fn default() -> Self {
        TextOptions {
            font_size: DEFAULT_FONT_SIZE,

            line_spacing: -1.0,
            font: String::new(),
            slant: Slant::Normal,
            weight: Weight::Normal,
            tab_width: 4,
            should_center: true,
            height: None,
            width: None,
            disable_ligatures: false,
            color: WHITE,
            gradient: None,
            t2c: Vec::new(),
            t2f: Vec::new(),
            t2s: Vec::new(),
            t2w: Vec::new(),
        }
    }
}

/// A half-open `[start, end)` byte range into the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    /// Inclusive start byte offset.
    pub start: usize,
    /// Exclusive end byte offset.
    pub end: usize,
}

/// The `Text` mobject builder.
///
/// ```
/// use rnim_text::prelude::*;
/// let t = Text::new("Hello", &TextOptions::default());
/// assert!(t.get_width() > 1.0);
/// assert!(t.get_height() > 0.4);
/// ```
pub struct Text;

/// A run of text with one resolved font face.
struct Run<'a> {
    start: usize,
    text: &'a str,
    face: FaceData,
    #[allow(dead_code)]
    weight: Weight,
    #[allow(dead_code)]
    slant: Slant,
}

/// One placed glyph in the SVG user space.
struct PlacedGlyph {
    id: u16,
    x: f64,
    y: f64,
    scale: f64,
    /// Byte offset of the source cluster.
    cluster: usize,
    /// Face (for outline lookup).
    data: &'static [u8],
}

impl Text {
    /// Build a `Text` mobject.
    pub fn new(text: &str, opts: &TextOptions) -> Mobject {
        let text = text.replace('\t', &" ".repeat(opts.tab_width));
        let font_size = opts.font_size;
        // Pango size in points -> px at 96 dpi.
        let em_px = font_size / (TEXT2SVG_ADJUSTMENT_FACTOR * 72.0 / 96.0);
        // Manim divides the line spacing by TEXT2SVG_ADJUSTMENT_FACTOR and passes the result
        // straight into the SVG user space (no point-to-pixel conversion).
        let line_spacing = if opts.line_spacing < 0.0 {
            font_size * (1.0 + DEFAULT_LINE_SPACING_SCALE)
        } else {
            font_size * (1.0 + opts.line_spacing)
        } / TEXT2SVG_ADJUSTMENT_FACTOR;

        let runs = split_runs(&text, opts);

        // Group runs into lines and place glyphs.
        let mut placed: Vec<PlacedGlyph> = Vec::new();
        let mut line_idx = 0usize;
        let mut pen_x = START_X;
        let mut baseline_y = 0.0f64;
        let mut first_run = true;
        for run in &runs {
            if run.text.contains('\n') {
                unreachable!("runs are split at newlines");
            }
            // New line when the run starts after a newline relative to the previous run.
            if !first_run && run.start > 0 && text.as_bytes()[run.start - 1] == b'\n' {
                line_idx += 1;
                pen_x = START_X;
            }
            if first_run {
                baseline_y = START_Y + run.face.ascender() as f64 * em_px / run.face.units_per_em() as f64;
                first_run = false;
            } else if run.start > 0 && text.as_bytes()[run.start - 1] == b'\n' {
                baseline_y = START_Y
                    + run.face.ascender() as f64 * em_px / run.face.units_per_em() as f64
                    + line_idx as f64 * line_spacing;
            }
            let face = rustybuzz::Face::from_slice(run.face.data(), 0).expect("valid TTF");
            let shaped = shape(&face, run.text);
            let scale = em_px / run.face.units_per_em() as f64;
            for g in shaped {
                placed.push(PlacedGlyph {
                    id: g.id,
                    x: pen_x,
                    y: baseline_y,
                    scale,
                    cluster: run.start + g.cluster,
                    data: run.face.data(),
                });
                pen_x += g.advance * scale;
            }
        }

        // Build raw glyph point arrays.
        let mut raw: Vec<Vec<Vec3>> = Vec::new();
        for g in &placed {
            let face = FaceData::parse(g.data);
            let outline = glyph_outline(&ttf_face(&face), g.id);
            let contours = outline.to_cubic_points(g.scale);
            let mut glyph_pts = Vec::new();
            for c in contours {
                for p in c {
                    glyph_pts.push(Vec3::new(p.x + g.x, p.y + g.y, 0.0));
                }
            }
            if !glyph_pts.is_empty() {
                raw.push(glyph_pts);
            }
        }

        let mut mob = assemble(raw, opts);
        apply_colors(&mut mob, &text, &placed, opts);
        mob
    }
}

fn ttf_face(data: &FaceData) -> rustybuzz::Face<'static> {
    rustybuzz::Face::from_slice(data.data(), 0).expect("valid TTF face")
}

/// A per-range style override (font family, weight, slant).
type RunStyle = Option<(String, Weight, Slant)>;

/// Split text into styled runs, splitting at newlines.
fn split_runs<'a>(text: &'a str, opts: &TextOptions) -> Vec<Run<'a>> {
    let mut styles: Vec<(Range, RunStyle)> = Vec::new();
    for (r, f) in &opts.t2f {
        styles.push((*r, Some((f.clone(), opts.weight, opts.slant))));
    }
    for (r, w) in &opts.t2w {
        styles.push((*r, Some((opts.font.clone(), *w, opts.slant))));
    }
    for (r, s) in &opts.t2s {
        styles.push((*r, Some((opts.font.clone(), opts.weight, *s))));
    }
    styles.sort_by_key(|(r, _)| r.start);

    // Merge into non-overlapping segments covering [0, len).
    let mut segments: Vec<(Range, RunStyle)> = Vec::new();
    let mut cursor = 0usize;
    for (r, st) in styles {
        if r.start > cursor {
            segments.push((Range { start: cursor, end: r.start }, None));
        }
        if r.end > cursor {
            let start = cursor.max(r.start);
            segments.push((Range { start, end: r.end }, st));
            cursor = r.end;
        }
    }
    if cursor < text.len() {
        segments.push((Range { start: cursor, end: text.len() }, None));
    }

    let mut runs = Vec::new();
    for (r, st) in segments {
        let (family, weight, slant) = match st {
            Some((f, w, s)) => (f, w, s),
            None => (opts.font.clone(), opts.weight, opts.slant),
        };
        // Split at newlines.
        let mut start = r.start;
        for (i, ch) in text[r.start..r.end].char_indices() {
            if ch == '\n' {
                if start < r.start + i {
                    runs.push(make_run(text, start, r.start + i, &family, weight, slant));
                }
                start = r.start + i + 1;
            }
        }
        if start < r.end {
            runs.push(make_run(text, start, r.end, &family, weight, slant));
        }
    }
    runs
}

fn make_run<'a>(
    text: &'a str,
    start: usize,
    end: usize,
    family: &str,
    weight: Weight,
    slant: Slant,
) -> Run<'a> {
    let face = resolve(family, weight, slant);
    Run { start, text: &text[start..end], face, weight, slant }
}

/// Assemble the final `Mobject` from raw glyph point arrays.
fn assemble(raw: Vec<Vec<Vec3>>, opts: &TextOptions) -> Mobject {
    let mut root = Mobject::from_node(Node::new(MobjectKind::VMobject, "Text"));
    root.tree.set_fill(root.root, Some(opts.color), Some(1.0), false);
    root.tree.set_stroke(root.root, None, Some(0.0), None, false, false);

    for glyph_pts in raw {
        let mut n = Mobject::from_node(Node::new(MobjectKind::VMobject, "Text"));
        n.tree.set_points(n.root, glyph_pts);
        n.tree.set_fill(n.root, Some(opts.color), Some(1.0), false);
        n.tree.set_stroke(n.root, None, Some(0.0), None, false, false);
        root = root.add(n);
    }

    // Manim's flip(RIGHT): mirror vertically through the bounding-box center.
    let stack = root.tree.points_defining_boundary(root.root);
    if !stack.is_empty() {
        let ymin = stack.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let ymax = stack.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        let cy = (ymin + ymax) / 2.0;
        for id in root.tree.family(root.root) {
            let pts = root.tree.points(id).to_vec();
            root.tree.set_points(
                id,
                pts.into_iter().map(|p| Vec3::new(p.x, 2.0 * cy - p.y, p.z)).collect(),
            );
        }
    }

    // Manim's Text __init__ closes open curve sequences per submobject.
    for id in root.tree.family(root.root) {
        let pts = root.tree.points(id).to_vec();
        let closed = close_contours(&pts);
        root.tree.set_points(id, closed);
    }

    if opts.should_center {
        root = root.center();
    }
    // Manim's SVGMobject measures extents over anchor points (`get_points_defining_boundary`)
    // and rescales about the center; rnim's generic setters use all points, so implement the
    // same measurement here for exact parity.
    if let Some(h) = opts.height {
        root = scale_to_fit(root, h, 1);
    } else if let Some(w) = opts.width {
        root = scale_to_fit(root, w, 0);
    } else {
        root = root.scale(TEXT_MOB_SCALE_FACTOR);
    }
    root
}

fn scale_to_fit(mut root: Mobject, target: f64, dim: usize) -> Mobject {
    let bound = root.tree.points_defining_boundary(root.root);
    if bound.is_empty() {
        return root;
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in &bound {
        let v = if dim == 0 { p.x } else { p.y };
        lo = lo.min(v);
        hi = hi.max(v);
    }
    let old = hi - lo;
    if old > 0.0 {
        root = root.scale(target / old);
    }
    root
}

fn close_contours(pts: &[Vec3]) -> Vec<Vec3> {
    if pts.is_empty() {
        return Vec::new();
    }
    let mut closed: Vec<Vec3> = Vec::with_capacity(pts.len());
    let mut curve_start = pts[0];
    for (idx, p) in pts.iter().enumerate() {
        closed.push(*p);
        if idx + 1 < pts.len() && (idx + 1) % 4 == 0 && *p != pts[idx + 1] {
            let a = *p;
            let e = curve_start;
            closed.push(a);
            closed.push(Vec3::new((a.x + a.x + e.x) / 3.0, (a.y + a.y + e.y) / 3.0, (a.z + a.z + e.z) / 3.0));
            closed.push(Vec3::new((a.x + e.x + e.x) / 3.0, (a.y + e.y + e.y) / 3.0, (a.z + e.z + e.z) / 3.0));
            closed.push(e);
            curve_start = pts[idx + 1];
        }
    }
    let a = *closed.last().unwrap();
    let e = curve_start;
    closed.push(a);
    closed.push(Vec3::new((a.x + a.x + e.x) / 3.0, (a.y + a.y + e.y) / 3.0, (a.z + a.z + e.z) / 3.0));
    closed.push(Vec3::new((a.x + e.x + e.x) / 3.0, (a.y + e.y + e.y) / 3.0, (a.z + e.z + e.z) / 3.0));
    closed.push(e);
    closed
}

fn apply_colors(
    mob: &mut Mobject,
    text: &str,
    placed: &[PlacedGlyph],
    opts: &TextOptions,
) {
    if opts.gradient.is_none() && opts.t2c.is_empty() {
        return;
    }
    let ids: Vec<MobjectId> = mob.tree.children(mob.root).to_vec();
    let byte_to_char = |b: usize| text[..b].chars().count();
    let n = ids.len();

    if let Some(grad) = &opts.gradient {
        let colors = color_gradient(grad, byte_to_char(text.len()).max(1));
        for (i, id) in ids.iter().enumerate() {
            if i >= n {
                break;
            }
            let ch = placed.get(i).map(|g| g.cluster).unwrap_or(0);
            let ci = byte_to_char(ch);
            if ci < colors.len() {
                mob.tree.set_color(*id, colors[ci], false);
            }
        }
    }
    for (r, col) in &opts.t2c {
        let cs = byte_to_char(r.start);
        let ce = byte_to_char(r.end);
        for (i, id) in ids.iter().enumerate() {
            let ch = placed.get(i).map(|g| g.cluster).unwrap_or(0);
            let ci = byte_to_char(ch);
            if ci >= cs && ci < ce {
                mob.tree.set_color(*id, *col, false);
            }
        }
    }
}

fn color_gradient(colors: &[ManimColor], n: usize) -> Vec<ManimColor> {
    if n == 0 {
        return Vec::new();
    }
    if colors.len() == 1 {
        return vec![colors[0]; n];
    }
    (0..n)
        .map(|i| {
            let t = i as f64 / (n - 1) as f64;
            let x = t * (colors.len() - 1) as f64;
            let lo = x.floor() as usize;
            let hi = (lo + 1).min(colors.len() - 1);
            let f = x - lo as f64;
            colors[lo].interpolate(&colors[hi], f)
        })
        .collect()
}


#[cfg(test)]
mod complex_script_tests {
    use super::*;

    #[test]
    fn arabic_shaping_produces_glyphs() {
        let opts = TextOptions::default();
        let t = Text::new("اللغة العربية", &opts);
        // Arabic text should produce non-empty glyphs
        assert!(t.get_width() > 0.0);
        assert!(t.get_height() > 0.0);
    }

    #[test]
    fn devanagari_shaping_produces_glyphs() {
        let opts = TextOptions::default();
        let t = Text::new("नमस्ते", &opts);
        // Devanagari text should produce non-empty glyphs
        assert!(t.get_width() > 0.0);
        assert!(t.get_height() > 0.0);
    }

    #[test]
    fn mixed_latin_arabic_shaping() {
        let opts = TextOptions::default();
        let t = Text::new("Hello العربية world", &opts);
        assert!(t.get_width() > 0.0);
        assert!(t.get_height() > 0.0);
    }

    #[test]
    fn emoji_shaping_produces_glyphs() {
        let opts = TextOptions::default();
        // Emoji may not have glyphs in DejaVu, but should not crash
        let t = Text::new("Hello 😀", &opts);
        assert!(t.get_width() >= 0.0);
    }
}

