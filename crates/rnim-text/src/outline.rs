//! Glyph outlines: from font units to cubic-Bezier point arrays in the SVG/user space that
//! Manim's `VMobjectFromSVGPath` would produce.

use rnim_core::Vec3;
use ttf_parser::OutlineBuilder;

/// Builder collecting outline segments in font units.
#[derive(Default)]
pub struct RawOutline {
    /// Completed contours.
    pub contours: Vec<Contour>,
    /// Segments of the contour being built.
    pending: Vec<Segment>,
    /// Current pen position.
    cur: Vec2,
    /// Start of the current contour.
    start: Vec2,
}

/// One contour of a glyph outline.
#[derive(Default, Clone, Debug)]
pub struct Contour {
    /// Start point of the contour.
    pub start: Vec2,
    /// Outline segments.
    pub segments: Vec<Segment>,
}

/// A segment of a glyph outline contour.
#[derive(Clone, Copy, Debug)]
pub enum Segment {
    /// Straight line to the end point.
    Line(Vec2),
    /// Quadratic Bezier via the control point.
    Quad(Vec2, Vec2),
    /// Cubic Bezier via the two control points.
    Cubic(Vec2, Vec2, Vec2),
}

/// A 2D point in font units.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Vec2 {
    /// X coordinate in font units.
    pub x: f64,
    /// Y coordinate in font units.
    pub y: f64,
}

impl RawOutline {
    /// Start with no contours.
    pub fn new() -> Self {
        Self::default()
    }

    /// Convert to cubic-only point arrays (one `Vec<Vec3>` per contour), scaled by `scale`.
    pub fn to_cubic_points(&self, scale: f64) -> Vec<Vec<Vec3>> {
        let mut out = Vec::with_capacity(self.contours.len());
        for c in &self.contours {
            if c.segments.is_empty() {
                // Cairo/FreeType treat a lone point contour as empty; so do we.
                continue;
            }
            let mut pts: Vec<Vec3> = Vec::new();
            let mut cur = c.start;
            for seg in &c.segments {
                match *seg {
                    Segment::Line(e) => add_line(&mut pts, cur, e),
                    Segment::Quad(cp, e) => {
                        add_quad(&mut pts, cur, cp, e);
                    }
                    Segment::Cubic(c1, c2, e) => {
                        pts.push(v3(cur));
                        pts.push(v3(c1));
                        pts.push(v3(c2));
                        pts.push(v3(e));
                    }
                }
                cur = match *seg {
                    Segment::Line(e) | Segment::Quad(_, e) | Segment::Cubic(_, _, e) => e,
                };
            }
            if (cur.x - c.start.x).abs() > 0.0001 || (cur.y - c.start.y).abs() > 0.0001 {
                add_line(&mut pts, cur, c.start);
            }
            if !pts.is_empty() {
                // Drop contours with no extent (lone points, phantom contours) like Cairo does.
                let (mut xmin, mut xmax, mut ymin, mut ymax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                for p in &pts {
                    xmin = xmin.min(p.x); xmax = xmax.max(p.x);
                    ymin = ymin.min(p.y); ymax = ymax.max(p.y);
                }
                if xmax - xmin < 1e-9 && ymax - ymin < 1e-9 {
                    continue;
                }
                for p in &mut pts {
                    // SVG/Cairo user space is y-down; font outlines are y-up.
                    *p = Vec3::new(p.x * scale, -p.y * scale, 0.0);
                }
                out.push(pts);
            }
        }
        out
    }
}

#[inline]
fn v3(p: Vec2) -> Vec3 {
    Vec3::new(p.x, p.y, 0.0)
}

#[inline]
fn add_line(pts: &mut Vec<Vec3>, a: Vec2, e: Vec2) {
    pts.push(v3(a));
    pts.push(Vec3::new((a.x + a.x + e.x) / 3.0, (a.y + a.y + e.y) / 3.0, 0.0));
    pts.push(Vec3::new((a.x + e.x + e.x) / 3.0, (a.y + e.y + e.y) / 3.0, 0.0));
    pts.push(v3(e));
}

#[inline]
fn add_quad(pts: &mut Vec<Vec3>, a: Vec2, cp: Vec2, e: Vec2) {
    pts.push(v3(a));
    pts.push(Vec3::new(
        (a.x + cp.x + cp.x) / 3.0,
        (a.y + cp.y + cp.y) / 3.0,
        0.0,
    ));
    pts.push(Vec3::new(
        (cp.x + cp.x + e.x) / 3.0,
        (cp.y + cp.y + e.y) / 3.0,
        0.0,
    ));
    pts.push(v3(e));
}

impl OutlineBuilder for RawOutline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.cur = Vec2 { x: f64::from(x), y: f64::from(y) };
        self.start = self.cur;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let e = Vec2 { x: f64::from(x), y: f64::from(y) };
        self.push(Segment::Line(e));
        self.cur = e;
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let cp = Vec2 { x: f64::from(x1), y: f64::from(y1) };
        let e = Vec2 { x: f64::from(x), y: f64::from(y) };
        self.push(Segment::Quad(cp, e));
        self.cur = e;
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let c1 = Vec2 { x: f64::from(x1), y: f64::from(y1) };
        let c2 = Vec2 { x: f64::from(x2), y: f64::from(y2) };
        let e = Vec2 { x: f64::from(x), y: f64::from(y) };
        self.push(Segment::Cubic(c1, c2, e));
        self.cur = e;
    }

    fn close(&mut self) {
        let c = Contour { start: self.start, segments: core::mem::take(&mut self.pending) };
        self.contours.push(c);
        self.cur = self.start;
    }
}

impl RawOutline {
    fn push(&mut self, seg: Segment) {
        self.pending.push(seg);
    }
}

/// Outline of one glyph in font units (contours of segments).
pub fn glyph_outline(face: &ttf_parser::Face, glyph_id: u16) -> RawOutline {
    let mut b = RawOutline::new();
    let _ = face.outline_glyph(ttf_parser::GlyphId(glyph_id), &mut b);
    b
}
