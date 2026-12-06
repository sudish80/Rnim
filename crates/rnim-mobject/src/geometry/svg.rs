//! SVG import (`manim.mobject.svg.SVGMobject`).
//!
//! Parses an SVG file or string into a [`Mobject`] tree of vectorized paths.
//! Each SVG `<path>` (and basic shapes converted to paths) becomes one
//! [`VMobject`] node; everything is wrapped in a [`MobjectKind::Group`] so the
//! result can be scaled, shifted and styled as a unit.
//!
//! The SVG viewport is mapped onto scene units using `viewBox` (or `width`/`height`)
//! and the result is scaled to the requested `height` in Manim units, centered on
//! the origin, with the Y axis flipped (SVG Y-down → Manim Y-up).

use std::collections::HashMap;
use std::fs;
use std::io::BufRead;
use std::io::Cursor;

use crate::builder::Mobject;
use crate::geometry::svg_path::parse_to_points;
use crate::geometry::vmobject;
use crate::node::{MobjectKind, Node};
use quick_xml::events::{Event, BytesStart};
use quick_xml::Reader;
use rnim_core::color::{manim_colors::WHITE, ManimColor};
use rnim_core::error::{Result, RnimError};
use rnim_core::Vec3;

/// A parsed, style-annotated SVG path ready to become a [`Mobject`].
#[derive(Clone, Debug)]
struct SvgPath {
    /// Cubic-Bezier points in SVG units (Y-down).
    points: Vec<Vec3>,
    /// Fill color (`none` means transparent).
    fill: Option<ManimColor>,
    /// Fill opacity.
    fill_opacity: f64,
    /// Stroke color.
    stroke: Option<ManimColor>,
    /// Stroke width in SVG user units.
    stroke_width: f64,
    /// Stroke opacity.
    stroke_opacity: f64,
}

/// A fully parsed SVG document.
#[derive(Clone, Debug)]
struct SvgDoc {
    /// One entry per rendered path-like element.
    paths: Vec<SvgPath>,
    /// Viewport width / height in SVG user units.
    width: f64,
    height: f64,
}

fn parse_color(s: &str) -> Option<ManimColor> {
    let s = s.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("none") || s.eq_ignore_ascii_case("transparent") {
        return None;
    }
    ManimColor::parse(s).ok()
}

fn parse_opacity(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(1.0).clamp(0.0, 1.0)
}

fn parse_stroke_width(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(1.0).max(0.0)
}

fn read_attr(elem: &BytesStart, name: &str) -> Option<String> {
    for attr in elem.attributes().flatten() {
        if attr.key.local_name().as_ref() == name {
            return Some(attr.value.into_owned());
        }
    }
    None
}

/// Collect inline `style="..."` declarations into a map.
fn style_map(s: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for decl in s.split(';') {
        let mut parts = decl.splitn(2, ':');
        if let (Some(k), Some(v)) = (parts.next(), parts.next()) {
            m.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    m
}

/// Resolve an attribute, falling back to the inline `style` map.
fn attr_or_style<'a>(
    elem: &'a BytesStart<'a>,
    styles: &HashMap<String, String>,
    attr: &str,
    style: &str,
) -> Option<String> {
    read_attr(elem, attr).or_else(|| styles.get(style).cloned())
}

/// Linear interpolation between two points.
fn lerp(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    a + (b - a) * t
}

/// Line as two cubic curves (start → mid → end).
fn line_points(x1: f64, y1: f64, x2: f64, y2: f64) -> Vec<Vec3> {
    let p1 = Vec3::new(x1, -y1, 0.0);
    let p2 = Vec3::new(x2, -y2, 0.0);
    let mid = lerp(p1, p2, 0.5);
    vec![
        p1,
        lerp(p1, mid, 1.0 / 3.0),
        lerp(mid, p2, 1.0 / 3.0),
        p2,
        p2,
        lerp(p2, p2, 1.0 / 3.0),
        lerp(p2, p2, 2.0 / 3.0),
        p2,
    ]
}

/// Circle approximated by `n` cubic curves.
fn circle_points(cx: f64, cy: f64, r: f64, n: usize) -> Vec<Vec3> {
    let n = n.max(2);
    let mut pts = Vec::with_capacity((n - 1) * 4);
    for i in 0..n - 1 {
        let angle1 = 2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64;
        let angle2 = 2.0 * std::f64::consts::PI * (i + 1) as f64 / (n - 1) as f64;
        let d_theta = angle2 - angle1;
        let factor = 4.0 / 3.0 * (d_theta / 4.0).tan();
        let p1 = Vec3::new(cx + angle1.cos() * r, -(cy + angle1.sin() * r), 0.0);
        let p2 = Vec3::new(cx + angle2.cos() * r, -(cy + angle2.sin() * r), 0.0);
        let t1 = Vec3::new(-angle1.sin() * r, angle1.cos() * r, 0.0) * factor;
        let t2 = Vec3::new(-angle2.sin() * r, angle2.cos() * r, 0.0) * factor;
        pts.push(p1);
        pts.push(p1 + t1);
        pts.push(p2 - t2);
        pts.push(p2);
    }
    pts
}

/// Ellipse approximated by `n` cubic curves.
fn ellipse_points(cx: f64, cy: f64, rx: f64, ry: f64, n: usize) -> Vec<Vec3> {
    let n = n.max(2);
    let mut pts = Vec::with_capacity((n - 1) * 4);
    for i in 0..n - 1 {
        let angle1 = 2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64;
        let angle2 = 2.0 * std::f64::consts::PI * (i + 1) as f64 / (n - 1) as f64;
        let d_theta = angle2 - angle1;
        let factor = 4.0 / 3.0 * (d_theta / 4.0).tan();
        let p1 = Vec3::new(cx + angle1.cos() * rx, -(cy + angle1.sin() * ry), 0.0);
        let p2 = Vec3::new(cx + angle2.cos() * rx, -(cy + angle2.sin() * ry), 0.0);
        let t1 = Vec3::new(-angle1.sin() * rx, angle1.cos() * ry, 0.0) * factor;
        let t2 = Vec3::new(-angle2.sin() * rx, angle2.cos() * ry, 0.0) * factor;
        pts.push(p1);
        pts.push(p1 + t1);
        pts.push(p2 - t2);
        pts.push(p2);
    }
    pts
}

/// Rounded rectangle as cubic beziers.
fn rect_points(x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64) -> Vec<Vec3> {
    if rx == 0.0 && ry == 0.0 {
        return vec![
            Vec3::new(x, -y, 0.0),
            Vec3::new(x + w, -y, 0.0),
            Vec3::new(x + w, -(y + h), 0.0),
            Vec3::new(x, -(y + h), 0.0),
        ];
    }

    let rx = rx.min(w / 2.0);
    let ry = ry.min(h / 2.0);

    // Corner centers: top-left, top-right, bottom-right, bottom-left (Y flipped)
    let corners: [(Vec3, f64, f64); 4] = [
        (
            Vec3::new(x + rx, y + ry, 0.0),
            std::f64::consts::PI,
            3.0 * std::f64::consts::PI / 2.0,
        ),
        (
            Vec3::new(x + w - rx, y + ry, 0.0),
            3.0 * std::f64::consts::PI / 2.0,
            2.0 * std::f64::consts::PI,
        ),
        (
            Vec3::new(x + w - rx, y + h - ry, 0.0),
            0.0,
            std::f64::consts::PI / 2.0,
        ),
        (
            Vec3::new(x + rx, y + h - ry, 0.0),
            std::f64::consts::PI / 2.0,
            std::f64::consts::PI,
        ),
    ];

    let mut anchors: Vec<Vec3> = Vec::new();

    // Start at top-left corner start
    anchors.push(Vec3::new(x + rx, -y, 0.0));
    // top edge
    anchors.push(Vec3::new(x + w - rx, -y, 0.0));
    // top-right corner
    add_corner_arc(&mut anchors, corners[1].0, corners[1].1, corners[1].2, rx, ry);
    // right edge
    anchors.push(Vec3::new(x + w, -(y + ry), 0.0));
    anchors.push(Vec3::new(x + w, -(y + h - ry), 0.0));
    // bottom-right corner
    add_corner_arc(&mut anchors, corners[2].0, corners[2].1, corners[2].2, rx, ry);
    // bottom edge
    anchors.push(Vec3::new(x + rx, -(y + h), 0.0));
    anchors.push(Vec3::new(x, -(y + h), 0.0));
    // bottom-left corner
    add_corner_arc(&mut anchors, corners[3].0, corners[3].1, corners[3].2, rx, ry);
    // left edge
    anchors.push(Vec3::new(x, -(y + ry), 0.0));
    anchors.push(Vec3::new(x, -y, 0.0));
    // top-left corner
    add_corner_arc(&mut anchors, corners[0].0, corners[0].1, corners[0].2, rx, ry);

    // Convert anchor chain to cubic beziers
    let mut bez: Vec<Vec3> = Vec::new();
    for w in anchors.windows(2) {
        let t: [f64; 4] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
        for &tt in t.iter() {
            bez.push(lerp(w[0], w[1], tt));
        }
    }
    bez
}

fn add_corner_arc(
    pts: &mut Vec<Vec3>,
    center: Vec3,
    start_angle: f64,
    end_angle: f64,
    rx: f64,
    ry: f64,
) {
    let n = 8;
    let d_theta = (end_angle - start_angle) / (n - 1) as f64;
    for i in 0..n {
        let a = start_angle + d_theta * i as f64;
        let p = Vec3::new(center.x + a.cos() * rx, center.y + a.sin() * ry, 0.0);
        pts.push(p);
    }
}

/// Convert basic SVG shapes to cubic-Bezier points (Y already flipped).
fn shape_to_points(tag: &str, elem: &BytesStart) -> Option<Vec<Vec3>> {
    let num = |name: &str| -> Option<f64> {
        read_attr(elem, name).and_then(|s| s.parse().ok())
    };
    match tag {
        "circle" => {
            let cx = num("cx")?;
            let cy = num("cy")?;
            let r = num("r")?;
            Some(circle_points(cx, cy, r, 32))
        }
        "ellipse" => {
            let cx = num("cx")?;
            let cy = num("cy")?;
            let rx = num("rx")?;
            let ry = num("ry")?;
            Some(ellipse_points(cx, cy, rx, ry, 32))
        }
        "rect" => {
            let x = num("x").unwrap_or(0.0);
            let y = num("y").unwrap_or(0.0);
            let w = num("width")?;
            let h = num("height")?;
            let rx = num("rx").unwrap_or(0.0);
            let ry = num("ry").unwrap_or(rx);
            Some(rect_points(x, y, w, h, rx, ry))
        }
        "line" => {
            let x1 = num("x1")?;
            let y1 = num("y1")?;
            let x2 = num("x2")?;
            let y2 = num("y2")?;
            Some(line_points(x1, y1, x2, y2))
        }
        "polyline" | "polygon" => {
            let points = read_attr(elem, "points")?;
            let mut coords: Vec<f64> = Vec::new();
            for tok in points.split_whitespace() {
                let pair: Vec<&str> = tok.split(',').collect();
                if pair.len() == 2 {
                    if let (Ok(x), Ok(y)) = (pair[0].parse::<f64>(), pair[1].parse::<f64>()) {
                        coords.push(x);
                        coords.push(y);
                    }
                } else if let Ok(v) = tok.parse::<f64>() {
                    coords.push(v);
                }
            }
            if coords.is_empty() {
                return None;
            }
            let mut pts: Vec<Vec3> = Vec::new();
            let mut i = 0;
            while i + 1 < coords.len() {
                pts.push(Vec3::new(coords[i], -coords[i + 1], 0.0));
                i += 2;
            }
            if tag == "polygon" && pts.first() != pts.last() {
                pts.push(*pts.first().unwrap());
            }
            // Convert corners to cubic beziers
            let mut bez: Vec<Vec3> = Vec::new();
            for w in pts.windows(2) {
                let t: [f64; 4] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
                for &tt in t.iter() {
                    bez.push(lerp(w[0], w[1], tt));
                }
            }
            Some(bez)
        }
        _ => None,
    }
}

/// Convert SVG path data to cubic-Bezier points, flipping Y (SVG Y-down → Manim Y-up).
fn svg_points(d: &str) -> Vec<Vec3> {
    let pts = parse_to_points(d);
    pts.into_iter().map(|p| Vec3::new(p.x, -p.y, 0.0)).collect()
}

/// Identity affine matrix (row-major 3x3, column-vector convention).
const IDENTITY: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Multiply two affine matrices: `a` applied after `b` (`a * b`).
fn mat_mul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

/// Parse an SVG `transform="..."` attribute (translate/scale/rotate/matrix,
/// including `rotate(a cx cy)`).
fn parse_transform(s: &str) -> [[f64; 3]; 3] {
    let mut out = IDENTITY;
    let mut rest = s.trim();
    while !rest.is_empty() {
        let open = match rest.find('(') {
            Some(i) => i,
            None => break,
        };
        let close = match rest[open..].find(')') {
            Some(i) => open + i,
            None => break,
        };
        let name = rest[..open].trim().trim_end_matches(',');
        let args: Vec<f64> = rest[open + 1..close]
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|a| a.parse().ok())
            .collect();
        let local = match name {
            "translate" => match args.as_slice() {
                [tx] => [[1.0, 0.0, *tx], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                [tx, ty] => [[1.0, 0.0, *tx], [0.0, 1.0, *ty], [0.0, 0.0, 1.0]],
                _ => IDENTITY,
            },
            "scale" => match args.as_slice() {
                [sx] => [[*sx, 0.0, 0.0], [0.0, *sx, 0.0], [0.0, 0.0, 1.0]],
                [sx, sy] => [[*sx, 0.0, 0.0], [0.0, *sy, 0.0], [0.0, 0.0, 1.0]],
                _ => IDENTITY,
            },
            "rotate" => match args.as_slice() {
                [a] => {
                    let (sin, cos) = a.to_radians().sin_cos();
                    [[cos, -sin, 0.0], [sin, cos, 0.0], [0.0, 0.0, 1.0]]
                }
                [a, cx, cy] => {
                    let (sin, cos) = a.to_radians().sin_cos();
                    let r = [[cos, -sin, 0.0], [sin, cos, 0.0], [0.0, 0.0, 1.0]];
                    let t = [[1.0, 0.0, *cx], [0.0, 1.0, *cy], [0.0, 0.0, 1.0]];
                    let ti = [[1.0, 0.0, -*cx], [0.0, 1.0, -*cy], [0.0, 0.0, 1.0]];
                    mat_mul(&mat_mul(&t, &r), &ti)
                }
                _ => IDENTITY,
            },
            "matrix" => match args.as_slice() {
                [a, b, c, d, e, f] => {
                    [[*a, *c, *e], [*b, *d, *f], [0.0, 0.0, 1.0]]
                }
                _ => IDENTITY,
            },
            _ => IDENTITY,
        };
        out = mat_mul(&out, &local);
        rest = rest[close + 1..].trim_start();
    }
    out
}

/// Apply an affine matrix to an already-Y-flipped point. The matrix is defined
/// in SVG user space (Y-down); flipping the output Y transposes the rows.
fn apply_flip_matrix(m: &[[f64; 3]; 3], p: Vec3) -> Vec3 {
    let (a, c, e) = (m[0][0], m[0][1], m[0][2]);
    let (b, d, f) = (m[1][0], m[1][1], m[1][2]);
    Vec3::new(
        a * p.x - c * p.y + e,
        -b * p.x + d * p.y - f,
        0.0,
    )
}

/// Scale factor of an affine matrix (geometric mean of the axis scales).
fn mat_scale(m: &[[f64; 3]; 3]) -> f64 {
    let sx = (m[0][0] * m[0][0] + m[1][0] * m[1][0]).sqrt();
    let sy = (m[0][1] * m[0][1] + m[1][1] * m[1][1]).sqrt();
    if sx > 0.0 && sy > 0.0 {
        (sx * sy).sqrt()
    } else {
        1.0
    }
}

/// Inherited presentation context while walking the tree.
#[derive(Clone, Debug, Default)]
struct CtxStyle {
    fill: Option<ManimColor>,
    fill_opacity: Option<f64>,
    stroke: Option<ManimColor>,
    stroke_width: Option<f64>,
    stroke_opacity: Option<f64>,
    opacity: Option<f64>,
}

/// The resolved style of an element: attribute > inline style > inherited context.
fn push_ctx(elem: &BytesStart, ctx: &CtxStyle) -> CtxStyle {
    let styles = style_map(&read_attr(elem, "style").unwrap_or_default());
    let color_attr = |name: &str| {
        attr_or_style(elem, &styles, name, name).and_then(|s| parse_color(&s))
    };
    let num_attr = |name: &str| {
        attr_or_style(elem, &styles, name, name).map(|s| match name {
            "stroke-width" => parse_stroke_width(&s),
            _ => parse_opacity(&s),
        })
    };
    let mut out = ctx.clone();
    if let Some(c) = color_attr("fill") {
        out.fill = Some(c);
    }
    if let Some(v) = num_attr("fill-opacity") {
        out.fill_opacity = Some(v);
    }
    if let Some(c) = color_attr("stroke") {
        out.stroke = Some(c);
    }
    if let Some(v) = num_attr("stroke-width") {
        out.stroke_width = Some(v);
    }
    if let Some(v) = num_attr("stroke-opacity") {
        out.stroke_opacity = Some(v);
    }
    if let Some(v) = num_attr("opacity") {
        out.opacity = Some(v);
    }
    out
}

/// Style a path-like element: the resolved context folded into an [`SvgPath`].
fn style_path(elem: &BytesStart, ctx: &CtxStyle) -> SvgPath {
    let c = push_ctx(elem, ctx);
    let opacity = c.opacity.unwrap_or(1.0);
    SvgPath {
        points: Vec::new(),
        fill: c
            .fill
            .map(|col| col.opacity(col.a * c.fill_opacity.unwrap_or(1.0) * opacity)),
        fill_opacity: 1.0,
        stroke: c
            .stroke
            .map(|col| col.opacity(col.a * c.stroke_opacity.unwrap_or(1.0) * opacity)),
        stroke_width: c.stroke_width.unwrap_or(0.0),
        stroke_opacity: 1.0,
    }
}

/// Parse an SVG document from a reader.
fn parse_svg<R: std::io::Read + BufRead>(mut reader: Reader<R>) -> Result<SvgDoc> {
    let mut paths: Vec<SvgPath> = Vec::new();
    let mut width = 0.0_f64;
    let mut height = 0.0_f64;
    let mut view_box: Option<(f64, f64, f64, f64)> = None;

    // (combined matrix, inherited style) stack.
    let mut stack: Vec<([[f64; 3]; 3], CtxStyle)> = Vec::new();
    let mut matrix = IDENTITY;
    let mut ctx = CtxStyle::default();

    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(event) => match event {
                Event::Start(ref e) => {
                    let tag = e.local_name().as_ref().to_string();
                    stack.push((matrix, ctx.clone()));
                    let local = parse_transform(&read_attr(e, "transform").unwrap_or_default());
                    if tag == "svg" {
                        width = read_attr(e, "width")
                            .and_then(|s| s.trim_end_matches("px").parse::<f64>().ok())
                            .unwrap_or(0.0);
                        height = read_attr(e, "height")
                            .and_then(|s| s.trim_end_matches("px").parse::<f64>().ok())
                            .unwrap_or(0.0);
                        if let Some(vb) = read_attr(e, "viewBox") {
                            let vals: Vec<f64> = vb
                                .split_whitespace()
                                .filter_map(|s| s.parse().ok())
                                .collect();
                            if vals.len() == 4 {
                                view_box = Some((vals[0], vals[1], vals[2], vals[3]));
                                // viewBox minimums translate the user space.
                                let t = [[1.0, 0.0, -vals[0]], [0.0, 1.0, -vals[1]], [0.0, 0.0, 1.0]];
                                matrix = mat_mul(&matrix, &t);
                            }
                        }
                        matrix = mat_mul(&matrix, &local);
                        continue;
                    }
                    matrix = mat_mul(&matrix, &local);
                    if tag == "g" || tag == "a" {
                        ctx = push_ctx(e, &ctx);
                    } else if matches!(
                        tag.as_str(),
                        "path" | "rect" | "circle" | "ellipse" | "line" | "polygon"
                            | "polyline"
                    ) {
                        let mut p = style_path(e, &ctx);
                        let points = if tag == "path" {
                            read_attr(e, "d").map(|d| svg_points(&d)).unwrap_or_default()
                        } else {
                            shape_to_points(&tag, e).unwrap_or_default()
                        };
                        p.points = points
                            .into_iter()
                            .map(|pt| apply_flip_matrix(&matrix, pt))
                            .collect();
                        p.stroke_width *= mat_scale(&matrix);
                        if !p.points.is_empty() {
                            paths.push(p);
                        }
                    }
                }
                Event::Empty(ref e) => {
                    let tag = e.local_name().as_ref().to_string();
                    let local = parse_transform(&read_attr(e, "transform").unwrap_or_default());
                    let m = mat_mul(&matrix, &local);
                    if tag == "path" {
                        if let Some(d) = read_attr(e, "d") {
                            let mut p = style_path(e, &ctx);
                            p.points = svg_points(&d)
                                .into_iter()
                                .map(|pt| apply_flip_matrix(&m, pt))
                                .collect();
                            p.stroke_width *= mat_scale(&m);
                            if !p.points.is_empty() {
                                paths.push(p);
                            }
                        }
                    } else if matches!(
                        tag.as_str(),
                        "rect" | "circle" | "ellipse" | "line" | "polygon" | "polyline"
                    ) {
                        if let Some(points) = shape_to_points(&tag, e) {
                            let mut p = style_path(e, &ctx);
                            p.points = points
                                .into_iter()
                                .map(|pt| apply_flip_matrix(&m, pt))
                                .collect();
                            p.stroke_width *= mat_scale(&m);
                            if !p.points.is_empty() {
                                paths.push(p);
                            }
                        }
                    }
                }
                Event::End(ref e) => {
                    let tag = e.local_name().as_ref().to_string();
                    if tag == "svg" || tag == "g" || tag == "a" || tag == "path" {
                        if let Some((m, c)) = stack.pop() {
                            matrix = m;
                            ctx = c;
                        }
                    }
                }
                Event::Eof => break,
                _ => {}
            },
            Err(e) => {
                return Err(RnimError::InvalidArgument(format!(
                    "XML parse error: {e}"
                )));
            }
        }
    }

    // Determine the effective viewport: viewBox wins; otherwise width/height.
    let (vw, vh) = match view_box {
        Some((_, _, w, h)) => (w, h),
        None => (width.max(1.0), height.max(1.0)),
    };

    Ok(SvgDoc {
        paths,
        width: vw,
        height: vh,
    })
}

/// Scale SVG user units → Manim scene units so the document fits `height`
/// (width scales proportionally), centering on the origin with Y flipped.
fn scale_factor(doc: &SvgDoc, height: f64) -> f64 {
    if doc.height > 0.0 {
        height / doc.height
    } else if doc.width > 0.0 {
        height / doc.width
    } else {
        1.0
    }
}

/// Build the [`Mobject`] tree from a parsed SVG document, scaled to `height`.
fn build_mobject(doc: &SvgDoc, height: f64) -> Result<Mobject> {
    let scale = scale_factor(doc, height);

    let mut root = Mobject::from_node(Node::new(MobjectKind::Group, "SVGMobject"));

    for path in &doc.paths {
        let mut m = vmobject("SVGPath", WHITE);
        let pts: Vec<Vec3> = path
            .points
            .iter()
            .map(|p| Vec3::new(p.x * scale, p.y * scale, 0.0))
            .collect();
        m.tree.set_points(m.root, pts);

        // Fill.
        match path.fill {
            Some(c) => {
                m.tree.set_fill(m.root, Some(c), Some(path.fill_opacity), true);
            }
            None => {
                m.tree.set_fill(m.root, None, Some(0.0), true);
            }
        }

        // Stroke.
        if path.stroke_width > 0.0 {
            if let Some(c) = path.stroke {
                m.tree.set_stroke(
                    m.root,
                    Some(c),
                    Some(path.stroke_width * scale),
                    Some(path.stroke_opacity),
                    false,
                    true,
                );
            }
        }

        root = root.add(m);
    }

    Ok(root)
}

/// `SVGMobject`: import an SVG file into a [`Mobject`].
///
/// Mirrors Manim's [`SVGMobject`](https://docs.manim.community/en/stable/reference/manim.mobject.svg.SVGMobject.html).
///
/// # Example
/// ```
/// use rnim_mobject::prelude::*;
/// let svg = SVGMobject::from_string(
///     r#"<svg width="100" height="100" viewBox="0 0 100 100">
///       <circle cx="50" cy="50" r="40" fill="red" stroke="black" stroke-width="2"/>
///     </svg>"#,
///     1.0,
/// );
/// assert!(svg.is_ok());
/// ```
pub struct SVGMobject;

impl SVGMobject {
    /// Load an SVG file from `path` and scale it so its height is `height`
    /// Manim units.
    ///
    /// # Errors
    /// [`RnimError::Io`] if the file cannot be read;
    /// [`RnimError::InvalidArgument`] if the SVG cannot be parsed or has no paths.
    pub fn new(path: &str, height: f64) -> Result<Mobject> {
        let data = fs::read_to_string(path).map_err(RnimError::Io)?;
        Self::from_string(&data, height)
    }

    /// Parse an SVG string and scale it so its height is `height` Manim units.
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if the SVG cannot be parsed or has no paths.
    pub fn from_string(svg: &str, height: f64) -> Result<Mobject> {
        if height <= 0.0 {
            return Err(RnimError::InvalidArgument(
                "SVGMobject height must be positive".into(),
            ));
        }
        let mut reader = Reader::from_reader(Cursor::new(svg.as_bytes()));
        reader.config_mut().trim_text(true);
        let doc = parse_svg(reader)?;
        if doc.paths.is_empty() {
            return Err(RnimError::InvalidArgument(
                "SVG contains no path/rect/circle/ellipse/line/polygon elements".into(),
            ));
        }
        build_mobject(&doc, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_svg_parses() {
        let svg = r#"<svg width="100" height="100" viewBox="0 0 100 100">
            <circle cx="50" cy="50" r="40" fill="red" stroke="black" stroke-width="2"/>
        </svg>"#;
        let m = SVGMobject::from_string(svg, 1.0).expect("circle svg");
        assert!(!m.tree.family_members_with_points(m.root).is_empty());
        assert!(m.get_width().abs() > 0.0);
    }

    #[test]
    fn path_svg_parses() {
        let svg = r#"<svg width="200" height="100" viewBox="0 0 200 100">
            <path d="M0 0 L100 100 L200 0 Z" fill="none" stroke="blue" stroke-width="3"/>
        </svg>"#;
        let m = SVGMobject::from_string(svg, 0.5).expect("path svg");
        assert!(!m.tree.family_members_with_points(m.root).is_empty());
    }

    #[test]
    fn rect_rounded_parses() {
        let svg = r#"<svg width="100" height="100" viewBox="0 0 100 100">
            <rect x="10" y="10" width="80" height="80" rx="10" ry="10" fill="green"/>
        </svg>"#;
        let m = SVGMobject::from_string(svg, 1.0).expect("rect svg");
        assert!(!m.tree.family_members_with_points(m.root).is_empty());
    }

    #[test]
    fn empty_svg_errors() {
        let svg = r#"<svg width="100" height="100"><text>hello</text></svg>"#;
        assert!(SVGMobject::from_string(svg, 1.0).is_err());
    }

    #[test]
    fn non_positive_height_errors() {
        let svg = r#"<svg><path d="M0 0 L10 10 Z"/></svg>"#;
        assert!(SVGMobject::from_string(svg, 0.0).is_err());
        assert!(SVGMobject::from_string(svg, -1.0).is_err());
    }

    fn first_path_points(m: &Mobject) -> Vec<Vec3> {
        m.tree
            .family_members_with_points(m.root)
            .first()
            .map(|&id| m.tree.points(id).to_vec())
            .unwrap_or_default()
    }

    #[test]
    fn transform_translate_shifts_points() {
        let svg = r#"<svg viewBox="0 0 100 100">
            <path d="M0 0 L10 0" transform="translate(20,10)"/>
        </svg>"#;
        let m = SVGMobject::from_string(svg, 10.0).unwrap();
        let pts = first_path_points(&m);
        assert!(pts.iter().any(|p| (p.x - 2.0).abs() < 1e-6), "x shifted by 20/100 height: {pts:?}");
        assert!(pts.iter().any(|p| (p.y + 1.0).abs() < 1e-6), "y shifted (flipped): {pts:?}");
    }

    #[test]
    fn transform_rotate_turns_points() {
        let svg = r#"<svg viewBox="0 0 100 100">
            <path d="M0 0 L10 0" transform="rotate(90)"/>
        </svg>"#;
        let m = SVGMobject::from_string(svg, 10.0).unwrap();
        let pts = first_path_points(&m);
        assert!(
            pts.iter().any(|p| (p.y + 1.0).abs() < 1e-6),
            "rotate(90) sends (10,0) to (0,-10) after flip: {pts:?}"
        );
    }

    #[test]
    fn transform_scale_grows_shapes() {
        let small = SVGMobject::from_string(
            r#"<svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="10"/></svg>"#,
            5.0,
        )
        .unwrap();
        let big = SVGMobject::from_string(
            r#"<svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="10" transform="scale(2)"/></svg>"#,
            5.0,
        )
        .unwrap();
        assert!(big.get_width() > small.get_width() * 1.8);
    }

    #[test]
    fn group_styles_inherit() {
        let svg = r#"<svg viewBox="0 0 100 100">
            <g fill="red">
                <circle cx="50" cy="50" r="10"/>
            </g>
        </svg>"#;
        let m = SVGMobject::from_string(svg, 5.0).unwrap();
        let id = m.tree.family_members_with_points(m.root)[0];
        let c = m.tree.node(id).style.fill[0];
        let red = ManimColor::parse("red").unwrap();
        assert!((c.r - red.r).abs() < 1e-6 && (c.g - red.g).abs() < 1e-6, "inherited red fill: {c:?}");
    }

    #[test]
    fn group_transform_applies_to_children() {
        let svg = r#"<svg viewBox="0 0 100 100">
            <g transform="translate(30,0)">
                <rect x="0" y="0" width="10" height="10" fill="blue"/>
            </g>
        </svg>"#;
        let m = SVGMobject::from_string(svg, 10.0).unwrap();
        let pts = first_path_points(&m);
        assert!(
            pts.iter().all(|p| p.x >= 2.9 - 1e-6),
            "group translate shifts children: {pts:?}"
        );
    }

    #[test]
    fn viewbox_offset_is_applied() {
        let svg = r#"<svg viewBox="20 10 100 100">
            <circle cx="70" cy="60" r="5"/>
        </svg>"#;
        let m = SVGMobject::from_string(svg, 10.0).unwrap();
        // T = (70-20, 60-10) = (50, 50); scaled by 10/100 = 0.1, Y flipped.
        let c = m.get_center();
        assert!((c.x - 5.0).abs() < 1e-3, "x at 50 * 0.1: {c:?}");
        assert!((c.y + 5.0).abs() < 1e-3, "y flipped: {c:?}");
    }
}
