//! The math layout engine: TeX-style boxes and spacing with the exact TeX rules
//! (spacing matrix, script styles, Rule 13 operator limits, Rule 15 fractions,
//! Rule 18 scripts, Rule 11 radicals, `\left...\right` sizing), using the bundled
//! DejaVu glyph metrics. Layout happens in TeX point units (1 em = 10 pt), matching
//! dvisvgm's SVG user space, so the final manim scale is `font_size / 960`.
//!
//! The rules here were verified against TeX itself (`tex.web` rule 13/18/15/11/12
//! plus CM TFM probes): the script/fraction/limits constants are the cmsy10/7
//! fontdimens, and the big-operator spacing is cmex10/7. Glyph metrics come from the
//! bundled DejaVu faces (substituting Computer Modern), so positions are
//! TeX-equivalent for the metrics, not pixel-identical to LaTeX.

use crate::font::{Class, FaceSel, FontFace, LetterStyle, Symbol};
use crate::font::{bare_char, fonts};
use crate::parse::{AccentKind, Align, Document, EnvKind, FracKind, Mode, Node};
use crate::token::TexError;
use rnim_text::shape::shape as hb_shape;

/// The em size of the layout coordinate system in pt (dvisvgm SVG user space).
pub const EM: f64 = 10.0;

/// Final scale from layout pt units to manim units (Manim `SCALE_FACTOR_PER_FONT_POINT`
/// times `font_size`).
pub fn scale_for_font_size(font_size: f64) -> f64 {
    font_size / 960.0
}

/// TeX math styles (4 sizes, cramped and uncramped).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    /// Style level: 0 display, 1 text, 2 script, 3 scriptscript.
    pub level: u8,
    /// Cramped flag.
    pub cramped: bool,
}

impl Style {
    /// Display style.
    pub const DISPLAY: Style = Style { level: 0, cramped: false };
    /// Text style.
    pub const TEXT: Style = Style { level: 1, cramped: false };

    /// Font size multiplier for this style (1, 1, 0.7, 0.5).
    fn multiplier(self) -> f64 {
        [1.0, 1.0, 0.7, 0.5][self.level as usize]
    }

    /// Index into the per-size sigma tables (0 text, 1 script, 2 scriptscript).
    fn size_index(self) -> usize {
        match self.level {
            0 | 1 => 0,
            2 => 1,
            _ => 2,
        }
    }

    /// Tight (script/scriptscript) styles use the tight spacing table.
    fn is_tight(self) -> bool {
        self.level >= 2
    }

    /// Superscript style: uncramped, one level up.
    fn sup(self) -> Style {
        let level = match self.level {
            0 | 1 => 2,
            _ => 3,
        };
        Style { level, cramped: self.cramped }
    }

    /// Subscript style (TeX `sub_style`): cramped, script size (or scriptscript
    /// below that).
    fn sub(self) -> Style {
        let level = match self.level {
            0..=2 => 2,
            _ => 3,
        };
        Style { level, cramped: true }
    }

    /// Numerator style of a fraction (TeX `num_style`).
    fn frac_num(self) -> Style {
        let level = match self.level {
            0 | 1 => 1,
            2 | 3 => 2,
            _ => 3,
        };
        Style { level, cramped: self.cramped }
    }

    /// Denominator style of a fraction.
    fn frac_den(self) -> Style {
        Style { level: (self.level + 1).min(3), cramped: true }
    }

    /// The style at text level (for `\dfrac`/`\tfrac` overrides).
    fn text(self) -> Style {
        Style { level: self.level.min(1), cramped: self.cramped }
    }
}

/// TeX sigma font parameters per size index (text, script, scriptscript), in em
/// units of the size's own font (cmsy10/7/5). Verified against the CM TFMs:
/// cmsy10: sup1=0.412892, sup2=0.362892, sup3=0.288889, sub1=0.15, sub2=0.247217,
/// supdrop=0.386108, subdrop=0.05, axis=0.25, num1=0.676508, num2=0.393732,
/// num3=0.443731, denom1=0.685951, denom2=0.344841, delim1=2.39, delim2=1.01.
/// cmsy7: sup1=0.502543, sup2=0.431115, sup3=0.285714, sub1=0.142858, sub2=0.285714,
/// supdrop=0.353171, subdrop=0.071428, num1=0.732313, num2=0.383903, num3=0.471205,
/// denom1=0.75215, denom2=0.344214, delim1=1.7, delim2=1.157144.
/// Rule thickness and big-op spacing come from cmex10/7.
struct Sigmas {
    num1: f64,
    num2: f64,
    num3: f64,
    denom1: f64,
    denom2: f64,
    sup1: f64,
    sup2: f64,
    sup3: f64,
    sub1: f64,
    sub2: f64,
    sup_drop: f64,
    sub_drop: f64,
    delim1: f64,
    delim2: f64,
    axis: f64,
    rule: f64,
    big_op1: f64,
    big_op2: f64,
    big_op3: f64,
    big_op4: f64,
    big_op5: f64,
}

fn sigmas(index: usize) -> Sigmas {
    let (num1, num2, num3) = (
        [0.676508, 0.732313, 0.925][index],
        [0.393732, 0.383903, 0.387][index],
        [0.443731, 0.471205, 0.504][index],
    );
    let (denom1, denom2) = (
        [0.685951, 0.75215, 1.025][index],
        [0.344841, 0.344214, 0.532][index],
    );
    let (sup1, sup2, sup3) = (
        [0.412892, 0.502543, 0.504][index],
        [0.362892, 0.431115, 0.404][index],
        [0.288889, 0.285714, 0.294][index],
    );
    let (sub1, sub2) = (
        [0.15, 0.142858, 0.2][index],
        [0.247217, 0.285714, 0.4][index],
    );
    let (sup_drop, sub_drop) = (
        [0.386108, 0.353171, 0.494][index],
        [0.05, 0.071428, 0.1][index],
    );
    let (delim1, delim2) = ([2.39, 1.7, 1.98][index], [1.01, 1.157144, 1.42][index]);
    let (big_op1, big_op2, big_op3, big_op4, big_op5) = (
        [0.111112, 0.11111, 0.11111][index],
        [0.166667, 0.166667, 0.166667][index],
        [0.2, 0.199999, 0.199999][index],
        [0.6, 0.61111, 0.61111][index],
        [0.1, 0.142858, 0.142858][index],
    );
    Sigmas {
        num1, num2, num3, denom1, denom2, sup1, sup2, sup3, sub1, sub2, sup_drop, sub_drop,
        delim1, delim2,
        axis: 0.25,
        rule: [0.04, 0.048571, 0.048571][index],
        big_op1, big_op2, big_op3, big_op4, big_op5,
    }
}

/// Metric value in pt at `style`: `sigma` em-relative at the style's own size.
fn at(style: Style, sigma: f64) -> f64 {
    sigma * EM * style.multiplier()
}

/// Mu unit in pt at `style`.
fn mu(style: Style) -> f64 {
    EM * style.multiplier() / 18.0
}

/// A glyph reference: which face, glyph id, and em size in pt.
#[derive(Clone, Copy)]
pub struct GlyphRef {
    /// The character (for debugging/grouping).
    pub ch: char,
    /// The face rendering it.
    pub face: &'static FontFace,
    /// Glyph id in the face.
    pub gid: u16,
    /// Em size in pt.
    pub size: f64,
    /// Rotation about the glyph's ink center in radians (CCW positive; 0 for
    /// unrotated). Used by `\overbrace`/`\underbrace`.
    pub rot: f64,
}

impl GlyphRef {
    /// An unrotated glyph reference.
    pub fn new(ch: char, face: &'static FontFace, gid: u16, size: f64) -> Self {
        GlyphRef { ch, face, gid, size, rot: 0.0 }
    }
}

impl std::fmt::Debug for GlyphRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlyphRef")
            .field("ch", &self.ch)
            .field("gid", &self.gid)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// A laid-out box: width/height/depth in pt plus absolutely placed items.
#[derive(Clone, Debug, Default)]
pub struct Boxed {
    /// Advance width in pt.
    pub width: f64,
    /// Extent above the baseline in pt.
    pub height: f64,
    /// Extent below the baseline in pt.
    pub depth: f64,
    /// Items: glyphs, rules and sub-boxes with their baseline positions.
    pub items: Vec<Item>,
}

/// One item inside a [`Boxed`].
#[derive(Clone, Debug)]
pub struct Item {
    /// Left edge x (pt, from box left).
    pub x: f64,
    /// Baseline y (pt, up-positive, from box baseline).
    pub y: f64,
    /// What it is.
    pub kind: ItemKind,
}

/// Kind of a laid-out item.
#[derive(Clone, Debug)]
pub enum ItemKind {
    /// A single glyph.
    Glyph(GlyphRef),
    /// A filled rule (fraction bar, overline, ...).
    Rule {
        /// Rule thickness (the vertical extent).
        height: f64,
        /// Rule width (the horizontal extent).
        width: f64,
    },
    /// A nested box.
    Box(Boxed),
}

/// A flattened glyph placement.
#[derive(Clone, Copy)]
pub struct PlacedGlyph {
    /// The character.
    pub ch: char,
    /// The face.
    pub face: &'static FontFace,
    /// Glyph id.
    pub gid: u16,
    /// Baseline x in pt.
    pub x: f64,
    /// Baseline y in pt (up-positive).
    pub y: f64,
    /// Em size in pt.
    pub size: f64,
    /// Rotation about the glyph's ink center in radians (CCW positive).
    pub rot: f64,
}

impl std::fmt::Debug for PlacedGlyph {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlacedGlyph")
            .field("ch", &self.ch)
            .field("gid", &self.gid)
            .field("x", &self.x)
            .field("y", &self.y)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// A flattened rule rectangle.
#[derive(Clone, Copy, Debug)]
pub struct RuleRect {
    /// Left edge in pt.
    pub x0: f64,
    /// Bottom edge in pt.
    pub y0: f64,
    /// Right edge in pt.
    pub x1: f64,
    /// Top edge in pt.
    pub y1: f64,
}

/// A fully laid-out document.
#[derive(Clone, Debug, Default)]
pub struct Laid {
    /// Glyph placements in reading order.
    pub glyphs: Vec<PlacedGlyph>,
    /// Rule rectangles.
    pub rules: Vec<RuleRect>,
    /// Overall width in pt.
    pub width: f64,
    /// Height above baseline in pt.
    pub height: f64,
    /// Depth below baseline in pt.
    pub depth: f64,
}

/// One atom of an assembled row, with its math class.
struct Atom {
    class: Class,
    box_: Boxed,
    /// Explicit glue directly attached before/after (mu).
    is_space: bool,
}

/// Inter-atom spacing in mu (KaTeX `spacings` / `tightSpacings`).
///
/// Values confirmed against KaTeX `spacingData.ts` (3 = thin, 4 = medium,
/// 5 = thick). In tight styles (script/scriptscript) only `mop`-related
/// pairs keep a thin space; all other spaces vanish.
fn spacing_value(prev: Class, cur: Class, tight: bool) -> Option<f64> {
    // TeX rule 18: in script styles (tight) only the unconditional-thin
    // cells (digit 2: ord-op, op-ord, op-op, close-op, inner-op) survive.
    if tight {
        return match (prev, cur) {
            (Class::Ord | Class::Op | Class::Close | Class::Inner, Class::Op)
            | (Class::Op, Class::Ord) => Some(3.0),
            _ => None,
        };
    }
    let v: Option<f64> = match prev {
        Class::Ord => match cur {
            Class::Op => Some(3.0),
            Class::Bin => Some(4.0),
            Class::Rel => Some(5.0),
            Class::Inner => Some(3.0),
            _ => None,
        },
        Class::Op => match cur {
            Class::Ord | Class::Op | Class::Inner => Some(3.0),
            Class::Rel => Some(5.0),
            _ => None,
        },
        Class::Bin => match cur {
            Class::Ord | Class::Op | Class::Open | Class::Inner => Some(4.0),
            _ => None,
        },
        Class::Rel => match cur {
            Class::Ord | Class::Op | Class::Open | Class::Inner => Some(5.0),
            _ => None,
        },
        Class::Open => None,
        Class::Close => match cur {
            Class::Op => Some(3.0),
            Class::Bin => Some(4.0),
            Class::Rel => Some(5.0),
            Class::Inner => Some(3.0),
            _ => None,
        },
        Class::Punct => match cur {
            Class::Ord | Class::Op | Class::Rel | Class::Open | Class::Close | Class::Punct
            | Class::Inner => Some(3.0),
            _ => None,
        },
        Class::Inner => match cur {
            Class::Ord | Class::Op => Some(3.0),
            Class::Bin => Some(4.0),
            Class::Rel => Some(5.0),
            Class::Open => Some(3.0),
            Class::Punct => Some(3.0),
            Class::Inner => Some(3.0),
            _ => None,
        },
    };
    v
}

/// Assemble a horizontal list of laid atoms with muskip insertion.
fn hbox(atoms: Vec<Atom>, style: Style) -> Boxed {
    // Bin cancellation: bins at edges or after "left-cancellers" (bin/open/rel/op/
    // punct) or before "right-cancellers" (rel/close/punct) become ord.
    let mut classes: Vec<Class> = atoms.iter().filter(|a| !a.is_space).map(|a| a.class).collect();
    for i in 0..classes.len() {
        if classes[i] != Class::Bin {
            continue;
        }
        let prev = if i == 0 { None } else { Some(classes[i - 1]) };
        let next = classes.get(i + 1).copied();
        let prev_cancels = prev.is_none_or(|c| {
            matches!(c, Class::Bin | Class::Open | Class::Rel | Class::Op | Class::Punct)
        });
        let next_cancels =
            next.is_none_or(|c| matches!(c, Class::Rel | Class::Close | Class::Punct));
        if prev_cancels || next_cancels {
            classes[i] = Class::Ord;
        }
    }

    let tight = style.is_tight();
    let mut items: Vec<Item> = Vec::new();
    let mut x = 0.0;
    let mut height = 0.0f64;
    let mut depth = 0.0f64;
    let mut class_i = 0usize;
    let mut prev_class: Option<Class> = None;
    for atom in &atoms {
        if atom.is_space {
            if let Some(Item { x: k, .. }) = atom.box_.items.first() {
                x += k;
            }
            continue;
        }
        let class = classes[class_i];
        class_i += 1;
        if let Some(prev) = prev_class {
            if let Some(v) = spacing_value(prev, class, tight) {
                x += v * mu(style);
            }
        }
        prev_class = Some(class);
        for item in &atom.box_.items {
            items.push(Item {
                x: x + item.x,
                y: item.y,
                kind: item.kind.clone(),
            });
        }
        height = height.max(atom.box_.height);
        depth = depth.max(atom.box_.depth);
        x += atom.box_.width;
    }
    Boxed { width: x, height, depth, items }
}

/// Lay out a document in `mode` at text style.
pub fn layout_document(doc: &Document, mode: Mode) -> Result<Laid, TexError> {
    let (style, kind) = match mode {
        Mode::Math => (Style::DISPLAY, EnvKind::Aligned),
        Mode::Text => (Style::TEXT, EnvKind::Text),
    };
    let mut l = Lay::default();
    let rows: Vec<Vec<Vec<Node>>> = doc.rows.clone();
    let box_ = l.env(&kind, &rows, style)?;
    let mut laid = Laid::default();
    flatten(&box_, 0.0, 0.0, &mut laid);
    laid.width = box_.width;
    laid.height = box_.height;
    laid.depth = box_.depth;
    Ok(laid)
}

fn flatten(b: &Boxed, ox: f64, oy: f64, out: &mut Laid) {
    for item in &b.items {
        let x = ox + item.x;
        let y = oy + item.y;
        match &item.kind {
            ItemKind::Glyph(g) => out.glyphs.push(PlacedGlyph {
                ch: g.ch,
                face: g.face,
                gid: g.gid,
                x,
                y,
                size: g.size,
                rot: g.rot,
            }),
            ItemKind::Rule { width, height } => out.rules.push(RuleRect {
                x0: x,
                y0: y,
                x1: x + width,
                y1: y + height,
            }),
            ItemKind::Box(inner) => flatten(inner, x, y, out),
        }
    }
}

#[derive(Default)]
struct Lay {
    font_style: Option<LetterStyle>,
}

impl Lay {
    /// Resolve a letter face; when the substitutable text face lacks `ch`
    /// (e.g. Latin Modern without a glyph), fall back to the always-bundled
    /// DejaVu face of the same style.
    fn letter_face(&self, style: LetterStyle, ch: char) -> Result<&'static FontFace, TexError> {
        let st = self.font_style.unwrap_or(style);
        let face = LetterStyle::face_for(st, ch)
            .ok_or_else(|| TexError::MissingGlyph("letter".into(), ch))?;
        if face.glyph_id(ch).is_none() && cfg!(feature = "bundled-cm") {
            let fonts = fonts();
            let fb = match st {
                LetterStyle::Italic => &fonts.dejavu_serif_it,
                LetterStyle::Bold => &fonts.dejavu_serif_bold,
                LetterStyle::BoldItalic => &fonts.dejavu_serif_bold_it,
                LetterStyle::Sans => &fonts.dejavu_sans,
                LetterStyle::Upright | LetterStyle::Bb | LetterStyle::Cal => {
                    &fonts.dejavu_serif
                }
            };
            if fb.glyph_id(ch).is_some() {
                return Ok(fb);
            }
        }
        Ok(face)
    }

    /// Resolve a symbol face with the same DejaVu per-glyph fallback.
    fn sym_face(&self, sel: FaceSel, ch: char) -> Result<&'static FontFace, TexError> {
        let fonts = fonts();
        let face = match sel {
            FaceSel::Serif => &fonts.serif,
            FaceSel::SerifIt => &fonts.serif_it,
            FaceSel::SerifBold => &fonts.serif_bold,
            FaceSel::SerifBoldIt => &fonts.serif_bold_it,
            FaceSel::Sans => &fonts.sans,
            FaceSel::SansBold => &fonts.sans_bold,
            FaceSel::Auto => {
                if fonts.serif.glyph_id(ch).is_some() {
                    &fonts.serif
                } else if fonts.sans.glyph_id(ch).is_some() {
                    &fonts.sans
                } else if fonts.dejavu_serif.glyph_id(ch).is_some() {
                    &fonts.dejavu_serif
                } else if fonts.dejavu_sans.glyph_id(ch).is_some() {
                    &fonts.dejavu_sans
                } else {
                    return Err(TexError::MissingGlyph("symbol".into(), ch));
                }
            }
        };
        if face.glyph_id(ch).is_none() && cfg!(feature = "bundled-cm") {
            let fb = match sel {
                FaceSel::Serif | FaceSel::Auto => &fonts.dejavu_serif,
                FaceSel::SerifIt => &fonts.dejavu_serif_it,
                FaceSel::SerifBold => &fonts.dejavu_serif_bold,
                FaceSel::SerifBoldIt => &fonts.dejavu_serif_bold_it,
                FaceSel::Sans => &fonts.dejavu_sans,
                FaceSel::SansBold => &fonts.dejavu_sans_bold,
            };
            if fb.glyph_id(ch).is_some() {
                return Ok(fb);
            }
        }
        Ok(face)
    }

    /// Build a single-glyph box at `style`, with the glyph at the box baseline.
    fn glyph(&self, ch: char, face: &'static FontFace, style: Style) -> Result<(GlyphRef, Boxed), TexError> {
        let gid = face
            .glyph_id(ch)
            .ok_or_else(|| TexError::MissingGlyph("glyph".into(), ch))?;
        let size = EM * style.multiplier();
        let b = Boxed {
            width: face.advance(gid) * size,
            height: face.height(gid) * size,
            depth: face.depth(gid) * size,
            items: vec![Item {
                x: 0.0,
                y: 0.0,
                kind: ItemKind::Glyph(GlyphRef::new(ch, face, gid, size)),
            }],
        };
        Ok((GlyphRef::new(ch, face, gid, size), b))
    }

    /// Layout an atom row: spacing applied, returns box.
    fn row(&mut self, atoms: &[Node], style: Style) -> Result<Boxed, TexError> {
        let mut laid_atoms = Vec::new();
        let font_style_prev = self.font_style;
        let mut prev_style = self.font_style;
        let mut i = 0usize;
        while i < atoms.len() {
            if let Node::Space(mu_v) = &atoms[i] {
                laid_atoms.push(Atom {
                    class: Class::Ord,
                    box_: Boxed {
                        width: 0.0,
                        height: 0.0,
                        depth: 0.0,
                        items: vec![Item {
                            x: *mu_v * mu(style),
                            y: 0.0,
                            kind: ItemKind::Box(Boxed::default()),
                        }],
                    },
                    is_space: true,
                });
                i += 1;
                continue;
            }
            self.font_style = prev_style;
            let (b, class) = self.atom(&atoms[i], style)?;
            laid_atoms.push(Atom { class, box_: b, is_space: false });
            prev_style = self.font_style;
            i += 1;
        }
        self.font_style = font_style_prev;
        Ok(hbox(laid_atoms, style))
    }

    /// Layout one atom; returns its box and math class.
    fn atom(&mut self, node: &Node, style: Style) -> Result<(Boxed, Class), TexError> {
        match node {
            Node::Sym(sym, _) => {
                let face = self.sym_face(sym.face, sym.ch)?;
                let (_, b) = self.glyph(sym.ch, face, style)?;
                Ok((b, sym.class))
            }
            Node::Letter { ch, style: lst, .. } => {
                let face = self.letter_face(*lst, *ch)?;
                let (_, b) = self.glyph(*ch, face, style)?;
                Ok((b, Class::Ord))
            }
            Node::Space(_) => {
                // A bare space can appear as an argument (e.g. after a command
                // that consumes the next token); it contributes nothing.
                Ok((Boxed::default(), Class::Ord))
            }
            Node::MathRow(inner, _) => {
                let b = self.row(inner, style)?;
                Ok((b, Class::Ord))
            }
            Node::TextRun { text, style: lst, .. } => {
                let b = self.text_run(text, *lst, style)?;
                Ok((b, Class::Ord))
            }
            Node::Op { word, limits, .. } => {
                let b = self.word_op(word, *limits, style)?;
                Ok((b, Class::Op))
            }
            Node::Scripts { base, sup, sub, .. } => {
                // Unwrap style wrappers (`\displaystyle\sum_i^n` etc.), so the
                // base still routes through op_limits at the wrapped style.
                let mut eff_base = base.as_ref();
                let mut eff_style = style;
                while let Node::StyleCmd { level, body, .. } = eff_base {
                    eff_base = body.as_ref();
                    eff_style = Style { level: *level as u8, cramped: eff_style.cramped };
                }
                let class = self.base_class(eff_base);
                if let Node::Sym(s, _) = eff_base {
                    if s.class == Class::Op {
                        let b = self.op_limits(
                            Some(*s),
                            None,
                            s.limits,
                            sup.as_deref(),
                            sub.as_deref(),
                            eff_style,
                        )?;
                        return Ok((b, class));
                    }
                }
                if let Node::Op { word, limits, .. } = eff_base {
                    let b = self.op_limits(
                        None,
                        Some(word),
                        *limits,
                        sup.as_deref(),
                        sub.as_deref(),
                        eff_style,
                    )?;
                    return Ok((b, class));
                }
                let b = self.scripts(eff_base, sup.as_deref(), sub.as_deref(), eff_style)?;
                Ok((b, class))
            }
            Node::Frac { num, den, kind, .. } => {
                let b = self.frac(num, den, *kind, style)?;
                Ok((b, Class::Inner))
            }
            Node::Radical { body, index, .. } => {
                let b = self.radical(body, index.as_deref(), style)?;
                Ok((b, Class::Ord))
            }
            Node::Delim { left, right, body, .. } => {
                let b = self.delim(*left, *right, body, style)?;
                Ok((b, Class::Inner))
            }
            Node::SizedDelim { ch, size, .. } => {
                let b = self.sized_delim(*ch, *size, style)?;
                let class = bare_char(*ch).map(|s| s.class).unwrap_or(Class::Ord);
                Ok((b, class))
            }
            Node::Accent { kind, body, .. } => {
                let b = self.accent(*kind, body, style)?;
                Ok((b, Class::Ord))
            }
            Node::Overline { body, .. } => {
                let b = self.overline(body, style, true)?;
                Ok((b, Class::Ord))
            }
            Node::OverBrace { body, label, under, .. } => {
                let b = self.over_brace(body, label.as_deref(), *under, style)?;
                Ok((b, Class::Op))
            }
            Node::Underline { body, .. } => {
                let b = self.overline(body, style, false)?;
                Ok((b, Class::Ord))
            }
            Node::Env { kind, rows, .. } => {
                let b = self.env(kind, rows, style)?;
                Ok((b, Class::Inner))
            }
            Node::Boxed { body, .. } => {
                let b = self.boxed(body, style)?;
                Ok((b, Class::Ord))
            }
            Node::StyleCmd { level, body, .. } => {
                let st = match level {
                    0 => Style { level: 0, cramped: style.cramped },
                    1 => Style { level: 1, cramped: style.cramped },
                    2 => Style { level: 2, cramped: style.cramped },
                    _ => Style { level: 3, cramped: style.cramped },
                };
                let b = self.atom(body, st)?.0;
                Ok((b, Class::Ord))
            }
            Node::FontWrap { style: lst, body, .. } => {
                let prev = self.font_style;
                self.font_style = Some(*lst);
                let r = self.atom(body, style);
                self.font_style = prev;
                r
            }
        }
    }

    fn base_class(&self, base: &Node) -> Class {
        match base {
            Node::Sym(s, _) => s.class,
            Node::Op { .. } => Class::Op,
            Node::Frac { .. } | Node::Delim { .. } | Node::Env { .. } => Class::Inner,
            Node::Radical { .. } | Node::Overline { .. } | Node::Underline { .. }
            | Node::Boxed { .. } => Class::Ord,
            Node::Accent { body, .. } => self.base_class(body),
            Node::Scripts { base, .. } => self.base_class(base),
            _ => Class::Ord,
        }
    }

    /// Shaped text run (letters + spaces via HarfBuzz).
    fn text_run(&mut self, text: &str, lst: LetterStyle, style: Style) -> Result<Boxed, TexError> {
        if text.is_empty() {
            return Ok(Boxed::default());
        }
        let st = self.font_style.unwrap_or(lst);
        let face = match st {
            LetterStyle::Bold | LetterStyle::Sans => LetterStyle::face_for(st, 'a')
                .unwrap_or(&fonts().serif),
            LetterStyle::Italic => &fonts().serif_it,
            _ => &fonts().serif,
        };
        let hb = rustybuzz::Face::from_slice(face.data(), 0).expect("valid TTF");
        let glyphs = hb_shape(&hb, text);
        let size = EM * style.multiplier();
        let scale = size / face.upem();
        let mut b = Boxed::default();
        let mut x = 0.0;
        for g in glyphs {
            let gid = g.id;
            b.items.push(Item {
                x,
                y: g.y_offset * scale,
                kind: ItemKind::Glyph(GlyphRef::new(
                    text
                        .get(g.cluster..)
                        .and_then(|s| s.chars().next())
                        .unwrap_or(' '),
                    face,
                    gid,
                    size,
                )),
            });
            x += g.advance * scale;
            b.height = b.height.max(face.height(gid) * size + g.y_offset * scale);
            b.depth = b.depth.max(face.depth(gid) * size - g.y_offset * scale);
        }
        b.width = x;
        Ok(b)
    }

    /// A text operator word (`\lim`) as an upright shaped run.
    fn word_op(&mut self, word: &str, _limits: bool, style: Style) -> Result<Boxed, TexError> {
        let b = self.text_run(word, LetterStyle::Upright, style)?;
        Ok(b)
    }

    /// Rule 18/13: attach sub/superscripts to `base` (TeX `make_scripts`).
    ///
    /// Verified against TeX: char bases start with shift 0; non-char bases start
    /// at `height(base) − sup_drop(script)` / `depth(base) + sub_drop(script)`
    /// where the drops are read from the script-size font. Script boxes get the
    /// script space added to their width and are placed at `x = base.width`.
    /// When both scripts are present they stack into a vlist with the subscript
    /// on the baseline and a kern computed by rule 18e.
    fn scripts(
        &mut self,
        base: &Node,
        sup: Option<&Node>,
        sub: Option<&Node>,
        style: Style,
    ) -> Result<Boxed, TexError> {
        let (mut base_box, _) = self.atom(base, style)?;
        let char_base = matches!(base, Node::Letter { .. } | Node::Sym(..));
        let sig = sigmas(style.size_index());
        // The x-height used in the clamps is the text-size math font's.
        let xh = fonts().x_height * EM;

        // TeX's italic correction (approximated by ink overhang): when there
        // is no subscript, a kern of `ic` follows the base; when both scripts
        // are present, the superscript is shifted right by `ic`.
        let mut ic = 0.0f64;
        if char_base {
            if let Some(g) = base_box
                .items
                .iter()
                .find_map(|it| match &it.kind {
                    ItemKind::Glyph(g) => Some(g),
                    _ => None,
                })
            {
                ic = g.face.ink_right(g.gid) * g.size;
            }
        }
        if sub.is_none() {
            base_box.width += ic;
            ic = 0.0;
        }

        let sup_box = match sup {
            Some(s) => Some(self.atom(s, style.sup())?.0),
            None => None,
        };
        let sub_box = match sub {
            Some(s) => Some(self.atom(s, style.sub())?.0),
            None => None,
        };

        let scriptspace = 0.5; // TeX \scriptspace: 0.5pt absolute.
        let mut sup_shift = 0.0f64;
        let mut sub_shift = 0.0f64;
        if sup_box.is_some() && !char_base {
            // sup_drop is read from the script-size font's sigma table.
            sup_shift = base_box.height - at(style.sup(), sig.sup_drop);
        }
        if sub_box.is_some() && !char_base {
            sub_shift = base_box.depth + at(style.sub(), sig.sub_drop);
        }

        let min_sup_shift = if style.level == 0 {
            at(style, sig.sup1)
        } else if style.cramped {
            at(style, sig.sup3)
        } else {
            at(style, sig.sup2)
        };

        // Width of the result: base plus the widest script box (script space is
        // baked into each script box width).
        let sup_w = sup_box.as_ref().map_or(0.0, |b| b.width + scriptspace);
        let sub_w = sub_box.as_ref().map_or(0.0, |b| b.width + scriptspace);
        let width = base_box.width + sup_w.max(sub_w);

        let mut items = Vec::new();
        for item in &base_box.items {
            items.push(Item { x: item.x, y: item.y, kind: item.kind.clone() });
        }
        let x0 = base_box.width;

        if let (Some(supb), Some(subb)) = (&sup_box, &sub_box) {
            // Both scripts: rule 18c/18e.
            sup_shift = sup_shift.max(min_sup_shift).max(supb.depth + 0.25 * xh);
            sub_shift = sub_shift.max(at(style, sig.sub2));
            // Rule 18e: keep sub separated from sup by >= 4*rule thickness.
            let rule = at(style, sig.rule);
            let gap = (sup_shift - supb.depth) - (subb.height - sub_shift);
            if gap < 4.0 * rule {
                sub_shift += 4.0 * rule - gap;
                let psi = 0.8 * xh - (sup_shift - supb.depth);
                if psi > 0.0 {
                    sup_shift += psi;
                    sub_shift -= psi;
                }
            }
            // Flat placement: sup baseline at +sup_shift, sub baseline at
            // -sub_shift (both relative to the main baseline). The superscript
            // sits `ic` to the right of the subscript (TeX: shift_amount(x)
            // := delta, the base's italic correction).
            for item in &supb.items {
                items.push(Item {
                    x: x0 + ic + item.x,
                    y: sup_shift + item.y,
                    kind: item.kind.clone(),
                });
            }
            for item in &subb.items {
                items.push(Item {
                    x: x0 + item.x,
                    y: -sub_shift + item.y,
                    kind: item.kind.clone(),
                });
            }
            let height = base_box.height.max(sup_shift + supb.height);
            let depth = base_box.depth.max(sub_shift + subb.depth);
            return Ok(Boxed { width, height, depth, items });
        }
        if let Some(subb) = &sub_box {
            // Subscript only: max(s, sub1, height(sub) − 4/5·xh).
            sub_shift = sub_shift.max(at(style, sig.sub1)).max(subb.height - 0.8 * xh);
            let mut sub_items = Vec::new();
            for item in &subb.items {
                sub_items.push(Item {
                    x: item.x,
                    y: -sub_shift + item.y,
                    kind: item.kind.clone(),
                });
            }
            let b = Boxed { width: sub_w, height: subb.height, depth: subb.depth, items: sub_items };
            items.push(Item { x: x0, y: 0.0, kind: ItemKind::Box(b) });
            let depth = base_box.depth.max(sub_shift + subb.depth);
            return Ok(Boxed { width, height: base_box.height, depth, items });
        }
        if let Some(supb) = &sup_box {
            // Superscript only: max(s, minSupShift, depth(sup) + xh/4).
            sup_shift = sup_shift.max(min_sup_shift).max(supb.depth + 0.25 * xh);
            let mut sup_items = Vec::new();
            for item in &supb.items {
                sup_items.push(Item {
                    x: item.x,
                    y: sup_shift + item.y,
                    kind: item.kind.clone(),
                });
            }
            let b = Boxed { width: sup_w, height: supb.height, depth: supb.depth, items: sup_items };
            items.push(Item { x: x0, y: 0.0, kind: ItemKind::Box(b) });
            let height = base_box.height.max(sup_shift + supb.height);
            return Ok(Boxed { width, height, depth: base_box.depth, items });
        }
        Ok(base_box)
    }

    /// Rule 13: operators (`\sum`, `\int`) and their limits.
    ///
    /// A single-character op nucleus is centered on the axis (shift
    /// `(h−d)/2 − axis`); in display style the large variant is used and limits
    /// stack above/below with the cmex big-op spacings. Text operators
    /// (`\lim`) do not move. This returns the box plus whether it was centered
    /// (a symbol op), which the script code uses for rule 18.
    fn op_limits(
        &mut self,
        sym: Option<Symbol>,
        word: Option<&str>,
        limits: bool,
        sup: Option<&Node>,
        sub: Option<&Node>,
        style: Style,
    ) -> Result<Boxed, TexError> {
        // The op nucleus box.
        let (mut nucleus, centered) = if let Some(s) = sym {
            let face = self.sym_face(s.face, s.ch)?;
            let (_, b) = self.glyph(s.ch, face, style)?;
            (b, true)
        } else if let Some(w) = word {
            (self.word_op(w, limits, style)?, false)
        } else {
            return Err(TexError::MissingGlyph("operator".into(), ' '));
        };

        // Display style uses the large variant (cmex NEXTLARGER: ∑ small is
        // 1.0em total, large is 1.6em total). Scale the DejaVu glyph likewise.
        let large_k = if style.level == 0 && centered {
            Some(1.6)
        } else {
            None
        };
        if let Some(k) = large_k {
            nucleus.width *= k;
            nucleus.height *= k;
            nucleus.depth *= k;
            for item in &mut nucleus.items {
                item.x *= k;
                item.y *= k;
                if let ItemKind::Glyph(g) = &mut item.kind {
                    g.size *= k;
                }
            }
        }

        // Symbol ops are centered on the axis (TeX rule 13a): the glyph baseline
        // moves up by `(d−h)/2 + axis` (cmex glyph ink hangs below the baseline).
        let shift = if centered {
            let sig = sigmas(style.size_index());
            let axis = at(style, sig.axis);
            (nucleus.height - nucleus.depth) / 2.0 - axis
        } else {
            0.0
        };
        if shift != 0.0 {
            for item in &mut nucleus.items {
                item.y += shift;
            }
            nucleus.height = (nucleus.height - shift).max(0.0);
            nucleus.depth = (nucleus.depth + shift).max(0.0);
        }

        if sup.is_none() && sub.is_none() {
            return Ok(nucleus);
        }

        // Limits in display style when the operator has the limits subtype.
        let display_limits = style.level == 0 && limits;
        if display_limits {
            // TeX skews the limits by half the operator's italic correction
            // (sup right, sub left); word operators have no skew.
            let skew = if centered {
                nucleus
                    .items
                    .iter()
                    .find_map(|it| match &it.kind {
                        ItemKind::Glyph(g) => Some(g.face.ink_right(g.gid) * g.size),
                        _ => None,
                    })
                    .unwrap_or(0.0)
            } else {
                0.0
            };
            return self.limits(nucleus, sup, sub, style, skew);
        }

        // Side scripts (rule 18): the op box acts as a non-char base. The
        // nucleus box (already centered on the axis) is the base box.
        let sig = sigmas(style.size_index());
        let xh = fonts().x_height * EM;
        let scriptspace = 0.5;

        // Italic correction of the op glyph (approximated), used exactly as in
        // `scripts`: a kern after the base when there is no subscript, a right
        // shift of the superscript when both are present.
        let mut ic = 0.0f64;
        if let Some(g) = nucleus.items.iter().find_map(|it| match &it.kind {
            ItemKind::Glyph(g) => Some(g),
            _ => None,
        }) {
            ic = g.face.ink_right(g.gid) * g.size;
        }
        if sub.is_none() {
            nucleus.width += ic;
            ic = 0.0;
        }

        let sup_box = match sup {
            Some(s) => Some(self.atom(s, style.sup())?.0),
            None => None,
        };
        let sub_box = match sub {
            Some(s) => Some(self.atom(s, style.sub())?.0),
            None => None,
        };

        let mut sup_shift = 0.0f64;
        let mut sub_shift = 0.0f64;
        if sup_box.is_some() {
            sup_shift = nucleus.height - at(style.sup(), sig.sup_drop);
        }
        if sub_box.is_some() {
            sub_shift = nucleus.depth + at(style.sub(), sig.sub_drop);
        }
        let min_sup_shift = if style.level == 0 {
            at(style, sig.sup1)
        } else if style.cramped {
            at(style, sig.sup3)
        } else {
            at(style, sig.sup2)
        };

        let sup_w = sup_box.as_ref().map_or(0.0, |b| b.width + scriptspace);
        let sub_w = sub_box.as_ref().map_or(0.0, |b| b.width + scriptspace);
        let width = nucleus.width + sup_w.max(sub_w);

        let mut items = Vec::new();
        for item in &nucleus.items {
            items.push(Item { x: item.x, y: item.y, kind: item.kind.clone() });
        }
        let x0 = nucleus.width;

        if let (Some(supb), Some(subb)) = (&sup_box, &sub_box) {
            sup_shift = sup_shift.max(min_sup_shift).max(supb.depth + 0.25 * xh);
            sub_shift = sub_shift.max(at(style, sig.sub2));
            let rule = at(style, sig.rule);
            let gap = (sup_shift - supb.depth) - (subb.height - sub_shift);
            if gap < 4.0 * rule {
                sub_shift += 4.0 * rule - gap;
                let psi = 0.8 * xh - (sup_shift - supb.depth);
                if psi > 0.0 {
                    sup_shift += psi;
                    sub_shift -= psi;
                }
            }
            // Flat placement (see `scripts`): sup at +sup_shift (+ic right),
            // sub at -sub_shift.
            for item in &supb.items {
                items.push(Item {
                    x: x0 + ic + item.x,
                    y: sup_shift + item.y,
                    kind: item.kind.clone(),
                });
            }
            for item in &subb.items {
                items.push(Item { x: x0 + item.x, y: -sub_shift + item.y, kind: item.kind.clone() });
            }
            let height = nucleus.height.max(sup_shift + supb.height);
            let depth = nucleus.depth.max(sub_shift + subb.depth);
            return Ok(Boxed { width, height, depth, items });
        }
        if let Some(subb) = &sub_box {
            sub_shift = sub_shift.max(at(style, sig.sub1)).max(subb.height - 0.8 * xh);
            let mut sub_items = Vec::new();
            for item in &subb.items {
                sub_items.push(Item { x: item.x, y: -sub_shift + item.y, kind: item.kind.clone() });
            }
            let b = Boxed { width: sub_w, height: subb.height, depth: subb.depth, items: sub_items };
            items.push(Item { x: x0, y: 0.0, kind: ItemKind::Box(b) });
            let depth = nucleus.depth.max(sub_shift + subb.depth);
            return Ok(Boxed { width, height: nucleus.height, depth, items });
        }
        if let Some(supb) = &sup_box {
            sup_shift = sup_shift.max(min_sup_shift).max(supb.depth + 0.25 * xh);
            let mut sup_items = Vec::new();
            for item in &supb.items {
                sup_items.push(Item { x: item.x, y: sup_shift + item.y, kind: item.kind.clone() });
            }
            let b = Boxed { width: sup_w, height: supb.height, depth: supb.depth, items: sup_items };
            items.push(Item { x: x0, y: 0.0, kind: ItemKind::Box(b) });
            let height = nucleus.height.max(sup_shift + supb.height);
            return Ok(Boxed { width, height, depth: nucleus.depth, items });
        }
        Ok(nucleus)
    }

    /// Display-style limits above/below an operator (TeX `make_op` limits
    /// construction with the cmex big-op spacings).
    fn limits(
        &mut self,
        nucleus: Boxed,
        sup: Option<&Node>,
        sub: Option<&Node>,
        style: Style,
        skew: f64,
    ) -> Result<Boxed, TexError> {
        let sig = sigmas(style.size_index());
        let big1 = at(style, sig.big_op1);
        let big2 = at(style, sig.big_op2);
        let big3 = at(style, sig.big_op3);
        let big4 = at(style, sig.big_op4);
        let big5 = at(style, sig.big_op5);

        let sup_box = match sup {
            Some(s) => Some(self.atom(s, style.sup())?.0),
            None => None,
        };
        let sub_box = match sub {
            Some(s) => Some(self.atom(s, style.sub())?.0),
            None => None,
        };

        let mut height = nucleus.height;
        let mut depth = nucleus.depth;

        // Sup.
        let sup_part = if let Some(sb) = &sup_box {
            let shift_up = (big3 - sb.depth).max(big1);
            height += big5 + sb.height + sb.depth + shift_up;
            Some((sb.clone(), shift_up))
        } else {
            None
        };
        // Sub.
        let sub_part = if let Some(zb) = &sub_box {
            let shift_down = (big4 - zb.height).max(big2);
            depth += big5 + zb.height + zb.depth + shift_down;
            Some((zb.clone(), shift_down))
        } else {
            None
        };

        // The vlist width is the widest of nucleus/sup/sub; everything is
        // centered (rebox to width).
        let mut width = nucleus.width;
        if let Some((sb, _)) = &sup_part {
            width = width.max(sb.width);
        }
        if let Some((zb, _)) = &sub_part {
            width = width.max(zb.width);
        }

        let mut items = Vec::new();
        // Nucleus centered in the vlist width.
        let nx = (width - nucleus.width) / 2.0;
        for item in &nucleus.items {
            items.push(Item { x: nx + item.x, y: item.y, kind: item.kind.clone() });
        }
        // Sup above: its baseline is at top − big5 − (height − depth)...
        // The vlist items from the top: kern big5, sup box, kern shift_up, nucleus,
        // kern shift_down, sub box, kern big5. The vlist baseline is the nucleus
        // baseline, so relative to the nucleus baseline:
        //   sup top = nucleus.height + big5 + shift_up + sup.height + sup.depth
        //   sup baseline = sup top − sup.height.
        if let Some((sb, shift_up)) = &sup_part {
            // Sup baseline (up-positive, rel. the nucleus baseline):
            // kern shift_up sits between the sup box bottom and the nucleus
            // top, so sup_y = op_h + shift_up + sup_d (no big5; big5 only
            // pads the top). Verified: display ∑ sup at 12.50006 above main.
            let sup_y = nucleus.height + shift_up + sb.depth;
            let sx = (width - sb.width) / 2.0 + skew / 2.0;
            for item in &sb.items {
                items.push(Item { x: sx + item.x, y: sup_y + item.y, kind: item.kind.clone() });
            }
        }
        if let Some((zb, shift_down)) = &sub_part {
            // Sub baseline: kern shift_down sits between the nucleus bottom
            // and the sub box top, so sub_y = −(op_d + shift_down + sub_h).
            // Verified: display ∑ sub at 11.79865 below main.
            let sub_y = -(nucleus.depth + shift_down + zb.height);
            let zx = (width - zb.width) / 2.0 - skew / 2.0;
            for item in &zb.items {
                items.push(Item { x: zx + item.x, y: sub_y + item.y, kind: item.kind.clone() });
            }
        }
        Ok(Boxed { width, height, depth, items })
    }

    /// Rules 15b-e: fractions and binomials.
    fn frac(
        &mut self,
        num: &Node,
        den: &Node,
        kind: FracKind,
        style: Style,
    ) -> Result<Boxed, TexError> {
        let style = match kind {
            FracKind::Dfrac | FracKind::Dbinom => {
                if style.level >= 2 { style.text() } else { Style::DISPLAY }
            }
            FracKind::Tfrac | FracKind::Tbinom => {
                if style.level == 0 { Style::TEXT } else { style }
            }
            _ => style,
        };
        let has_bar = !matches!(kind, FracKind::Binom | FracKind::Dbinom | FracKind::Tbinom | FracKind::Atop);
        let num_style = style.frac_num();
        let den_style = style.frac_den();
        let num_box = self.atom(num, num_style)?.0;
        let den_box = self.atom(den, den_style)?.0;
        let sig = sigmas(style.size_index());
        let axis = at(style, sig.axis);
        let rule_w = if has_bar { at(style, sig.rule) } else { 0.0 };
        // TeX: no-line clearance uses the rule thickness; with a line it uses the
        // actual line thickness.
        let thickness = if has_bar { rule_w } else { at(style, sig.rule) };
        let (num_shift, denom_shift, clearance) = if style.level == 0 {
            let c = if has_bar { 3.0 * thickness } else { 7.0 * thickness };
            (at(style, sig.num1), at(style, sig.denom1), c)
        } else if has_bar {
            (at(style, sig.num2), at(style, sig.denom2), thickness)
        } else {
            (at(style, sig.num3), at(style, sig.denom2), 3.0 * thickness)
        };

        let mut num_shift = num_shift;
        let mut denom_shift = denom_shift;
        if has_bar {
            // Rule 15d.
            let delta = 0.5 * rule_w;
            let d1 = clearance - ((num_shift - num_box.depth) - (axis + delta));
            if d1 > 0.0 {
                num_shift += d1;
            }
            let d2 = clearance - ((axis - delta) - (den_box.height - denom_shift));
            if d2 > 0.0 {
                denom_shift += d2;
            }
        } else {
            // Rule 15c.
            let candidate = (num_shift - num_box.depth) - (den_box.height - denom_shift);
            if candidate < clearance {
                let d = 0.5 * (clearance - candidate);
                num_shift += d;
                denom_shift += d;
            }
        }

        let width = num_box.width.max(den_box.width);
        let height = num_shift + num_box.height;
        let depth = denom_shift + den_box.depth;

        let mut items = Vec::new();
        let num_x = (width - num_box.width) / 2.0;
        let den_x = (width - den_box.width) / 2.0;
        for item in &num_box.items {
            items.push(Item { x: num_x + item.x, y: num_shift + item.y, kind: item.kind.clone() });
        }
        for item in &den_box.items {
            items.push(Item {
                x: den_x + item.x,
                y: -denom_shift + item.y,
                kind: item.kind.clone(),
            });
        }
        if has_bar {
            items.push(Item {
                x: 0.0,
                y: axis - 0.5 * rule_w,
                kind: ItemKind::Rule { width, height: rule_w },
            });
        }
        let mut b = Boxed { width, height, depth, items };

        // Rule 15e: binomial delimiters.
        if matches!(kind, FracKind::Binom | FracKind::Dbinom | FracKind::Tbinom) {
            let delim_size = if style.level == 0 {
                at(style, sig.delim1)
            } else {
                at(style, sig.delim2)
            };
            let left = self.stretched_delim('(', delim_size, style)?;
            let right = self.stretched_delim(')', delim_size, style)?;
            let mut all = Vec::new();
            let dl = left.width;
            for item in &left.items {
                all.push(Item { x: item.x, y: item.y, kind: item.kind.clone() });
            }
            for item in &b.items {
                all.push(Item { x: dl + item.x, y: item.y, kind: item.kind.clone() });
            }
            for item in &right.items {
                all.push(Item {
                    x: dl + b.width + item.x,
                    y: item.y,
                    kind: item.kind.clone(),
                });
            }
            let height = height.max(left.height).max(right.height);
            let depth = depth.max(left.depth).max(right.depth);
            b = Boxed { width: dl + b.width + right.width, height, depth, items: all };
        }
        Ok(b)
    }

    /// Rule 11: radicals.
    ///
    /// TeX: the square-root symbol's baseline is at the bottom of the rule, its
    /// height equals the rule thickness, and its depth covers the radicand's
    /// height plus depth plus the clearance `clr`. For text style:
    /// `clr = rule + rule/4`; display: `clr = rule + xh/4`. If the surd is
    /// deeper than needed, half the excess is added to the clearance.
    fn radical(
        &mut self,
        body: &Node,
        index: Option<&Node>,
        style: Style,
    ) -> Result<Boxed, TexError> {
        let inner_style = Style { level: style.level, cramped: true };
        let inner = self.atom(body, inner_style)?.0;
        let sig = sigmas(style.size_index());
        let xh = fonts().x_height * EM;
        let theta = at(style, sig.rule);
        let clr0 = if style.level == 0 { theta + xh / 4.0 } else { theta + theta / 4.0 };

        // The surd glyph (DejaVu radical sign stretches to the target size).
        let fonts = fonts();
        let surd_face = if fonts.serif.glyph_id('√').is_some() { &fonts.serif } else { &fonts.sans };
        let gid = surd_face
            .glyph_id('√')
            .ok_or_else(|| TexError::MissingGlyph("\\sqrt".into(), '√'))?;
        let nat_h = surd_face.height(gid).max(0.05);
        let nat_d = surd_face.depth(gid).max(0.05);
        let nat_w = surd_face.advance(gid);
        let size = EM * style.multiplier();
        let target = inner.height + inner.depth + clr0 + theta;
        let nat_total = nat_h + nat_d;
        let k = (target / (nat_total * size)).max(1.0);
        let surd_h = nat_h * size * k;
        let surd_d = nat_d * size * k;
        let surd_w = nat_w * size * k;

        // If the surd is deeper than the radicand + clearance, add half the excess
        // to the clearance (TeX: delta = depth(y) − (h+d+clr)).
        let mut clr = clr0;
        let excess = surd_d - (inner.height + inner.depth + clr0);
        if excess > 0.0 {
            clr += excess / 2.0;
        }

        // The surd baseline sits at the bottom of the rule: `inner.height + clr`.
        let surd_baseline_y = inner.height + clr;
        // The rule: from the surd baseline up by the rule thickness.
        let rule_bottom = surd_baseline_y;
        // The rule spans from just inside the surd to past the content.
        let rule_left = surd_w * 0.25;
        let rule_right = surd_w * 0.7 + inner.width + 0.1 * size;
        let rule_w = rule_right - rule_left;

        let mut items = vec![
            Item {
                x: 0.0,
                y: surd_baseline_y,
                kind: ItemKind::Glyph(GlyphRef::new('√', surd_face, gid, size * k)),
            },
            Item {
                x: rule_left,
                y: rule_bottom,
                kind: ItemKind::Rule { width: rule_w, height: theta },
            },
        ];
        let inner_x = surd_w * 0.7;
        for item in &inner.items {
            items.push(Item { x: inner_x + item.x, y: item.y, kind: item.kind.clone() });
        }
        // Box extents: the vbox of bar+body plus the surd's extent. The surd
        // baseline sits at `inner.height + clr`; its ink hangs down by `surd_d`.
        let height = (inner.height + clr + 2.0 * theta).max(surd_baseline_y + surd_h);
        let depth = inner.depth.max((surd_baseline_y - surd_d).abs().max(0.0));
        let width = inner_x + inner.width + 0.1 * size;
        let mut b = Boxed { width, height, depth, items };

        if let Some(index) = index {
            let idx_box = self.atom(index, Style { level: 3, cramped: false })?.0;
            // TeX: the index is placed above-left, roughly at 60% of the total.
            let shift = 0.6 * (b.height - b.depth);
            let mut all = Vec::new();
            for item in &idx_box.items {
                all.push(Item { x: item.x, y: shift + item.y, kind: item.kind.clone() });
            }
            for item in &b.items {
                all.push(Item {
                    x: idx_box.width + item.x,
                    y: item.y,
                    kind: item.kind.clone(),
                });
            }
            let height = (shift + idx_box.height).max(b.height);
            let depth = (-shift + idx_box.depth).max(b.depth);
            b = Boxed { width: idx_box.width + b.width, height, depth, items: all };
        }
        Ok(b)
    }

    /// `\left X body \right Y` (TeX make_left_right sizing, single-glyph stretch).
    fn delim(
        &mut self,
        left: Option<char>,
        right: Option<char>,
        body: &[Node],
        style: Style,
    ) -> Result<Boxed, TexError> {
        let inner = self.row(body, style)?;
        let sig = sigmas(style.size_index());
        let axis = at(style, sig.axis);
        let max_dist = (inner.height - axis).max(inner.depth + axis).max(0.0);
        // TeX: delta = floor(max_dist/500)*901 vs 2*max_dist − 500.
        let total = ((max_dist / 500.0).floor() * 901.0)
            .max(2.0 * max_dist - 500.0)
            .max(0.0);
        let mut items = Vec::new();
        let mut x = 0.0;
        if let Some(ch) = left {
            let d = self.stretched_delim(ch, total, style)?;
            for item in &d.items {
                items.push(Item { x: x + item.x, y: item.y, kind: item.kind.clone() });
            }
            x += d.width;
        }
        for item in &inner.items {
            items.push(Item { x: x + item.x, y: item.y, kind: item.kind.clone() });
        }
        x += inner.width;
        if let Some(ch) = right {
            let d = self.stretched_delim(ch, total, style)?;
            for item in &d.items {
                items.push(Item { x: x + item.x, y: item.y, kind: item.kind.clone() });
            }
            x += d.width;
        }
        let height = inner.height.max(axis + total / 2.0);
        let depth = inner.depth.max(total / 2.0 - axis);
        Ok(Boxed { width: x, height, depth, items })
    }

    /// A delimiter glyph stretched to `total` height, centered on the axis.
    fn stretched_delim(&mut self, ch: char, total: f64, style: Style) -> Result<Boxed, TexError> {
        let face = self.delim_face(ch)?;
        let gid = face
            .glyph_id(ch)
            .ok_or_else(|| TexError::MissingGlyph("delimiter".into(), ch))?;
        let nat_h = face.height(gid).max(0.05);
        let nat_d = face.depth(gid).max(0.05);
        let nat_w = face.advance(gid);
        let size = EM * style.multiplier();
        let k = total / ((nat_h + nat_d) * size);
        let h = nat_h * size * k;
        let d = nat_d * size * k;
        let axis = at(style, sigmas(style.size_index()).axis);
        // Center on the axis: the midpoint of the stretched glyph sits at `axis`.
        let y = axis + (total / 2.0 - d);
        let width = nat_w * size * k;
        Ok(Boxed {
            width,
            height: y + h,
            depth: -y + d,
            items: vec![Item {
                x: 0.0,
                y,
                kind: ItemKind::Glyph(GlyphRef::new(ch, face, gid, size * k)),
            }],
        })
    }

    fn delim_face(&self, ch: char) -> Result<&'static FontFace, TexError> {
        let fonts = fonts();
        if fonts.serif.glyph_id(ch).is_some() {
            Ok(&fonts.serif)
        } else if fonts.sans.glyph_id(ch).is_some() {
            Ok(&fonts.sans)
        } else {
            Err(TexError::MissingGlyph("delimiter".into(), ch))
        }
    }

    /// `\big`-family delimiter of size 1..=4 (KaTeX `sizeToMaxHeight`).
    fn sized_delim(&mut self, ch: char, size: usize, style: Style) -> Result<Boxed, TexError> {
        let total = [1.2, 1.8, 2.4, 3.0][(size - 1).min(3)] * EM * style.multiplier();
        let face = self.delim_face(ch)?;
        let gid = face
            .glyph_id(ch)
            .ok_or_else(|| TexError::MissingGlyph("delimiter".into(), ch))?;
        let nat_h = face.height(gid).max(0.05);
        let nat_d = face.depth(gid).max(0.05);
        let nat_w = face.advance(gid);
        let s = EM * style.multiplier();
        let k = total / ((nat_h + nat_d) * s);
        let h = nat_h * s * k;
        let d = nat_d * s * k;
        Ok(Boxed {
            width: nat_w * s * k,
            height: h,
            depth: d,
            items: vec![Item {
                x: 0.0,
                y: -d,
                kind: ItemKind::Glyph(GlyphRef::new(ch, face, gid, s * k)),
            }],
        })
    }

    /// Rule 12: accents.
    ///
    /// TeX places the accent so its baseline is `h − min(h, xh)` above the body
    /// baseline (for CM accents with zero depth); the accent's ink then starts at
    /// the body's x-height. DejaVu accent glyphs have their ink lower, so we add
    /// an offset of `(CM ink height − DejaVu ink height)`.
    fn accent(&mut self, kind: AccentKind, body: &Node, style: Style) -> Result<Boxed, TexError> {
        let cramped = Style { level: style.level, cramped: true };
        let body_box = self.atom(body, cramped)?.0;
        let xh = fonts().x_height * EM;
        let accent_ch = accent_char(kind);
        let face = self.delim_face(accent_ch)?;
        let gid = face
            .glyph_id(accent_ch)
            .ok_or_else(|| TexError::MissingGlyph("accent".into(), accent_ch))?;
        let size = EM * style.multiplier();
        let nat_w = face.advance(gid) * size;
        let nat_h = face.height(gid) * size;
        let wide = matches!(kind, AccentKind::WideHat | AccentKind::WideTilde);
        let (scale, accent_w) = if wide {
            let target = (body_box.width + 0.2 * size).max(nat_w);
            (target / nat_w, target)
        } else {
            (1.0, nat_w)
        };
        let accent_h = nat_h * scale;
        let accent_size = size * scale;
        let ax = if wide { 0.0 } else { (body_box.width - accent_w) / 2.0 };
        // TeX rule 12: delta = min(h, xh); accent baseline = h − delta above the
        // body baseline. Then shift by the ink-height difference so DejaVu's
        // accent ink lands like Computer Modern's (which starts at x-height above
        // its own baseline).
        let delta = body_box.height.min(xh);
        let ink_above = (-face.depth(gid)).max(0.0) * size; // DejaVu ink above baseline
        let cm_ink_above = 0.430555 * size; // cmr accent ink starts at x-height
        let ay = body_box.height - delta + (cm_ink_above - ink_above);
        let width = if wide { accent_w.max(body_box.width) } else { body_box.width };
        let height = (ay + accent_h).max(body_box.height);
        let mut items = Vec::new();
        for item in &body_box.items {
            items.push(Item { x: item.x, y: item.y, kind: item.kind.clone() });
        }
        items.push(Item {
            x: ax,
            y: ay,
            kind: ItemKind::Glyph(GlyphRef::new(accent_ch, face, gid, accent_size)),
        });
        Ok(Boxed { width, height, depth: body_box.depth, items })
    }

    /// Rules 9: overline / underline (TeX `make_over`/`make_under`).
    fn overline(&mut self, body: &Node, style: Style, over: bool) -> Result<Boxed, TexError> {
        let cramped = Style { level: style.level, cramped: true };
        let inner = self.atom(body, cramped)?.0;
        let sig = sigmas(style.size_index());
        let rule_w = at(style, sig.rule);
        let width = inner.width;
        let mut items = Vec::new();
        for item in &inner.items {
            items.push(Item { x: item.x, y: item.y, kind: item.kind.clone() });
        }
        let (height, depth) = if over {
            // overbar(x, 3*rule, rule): [kern rule][rule][kern 3*rule][body].
            let bar_bottom = inner.height + 3.0 * rule_w;
            items.push(Item {
                x: 0.0,
                y: bar_bottom,
                kind: ItemKind::Rule { width, height: rule_w },
            });
            (bar_bottom + rule_w, inner.depth)
        } else {
            // make_under: [body][kern 3*rule][rule].
            let bar_top = -inner.depth - 3.0 * rule_w;
            items.push(Item {
                x: 0.0,
                y: bar_top - rule_w,
                kind: ItemKind::Rule { width, height: rule_w },
            });
            (inner.height, inner.depth + 3.0 * rule_w + rule_w)
        };
        Ok(Boxed { width, height, depth, items })
    }

    /// `\boxed{body}`: a rectangular frame (TeX `\fbox` style) around `body`.
    fn boxed(&mut self, body: &Node, style: Style) -> Result<Boxed, TexError> {
        let inner = self.atom(body, style)?.0;
        let sig = sigmas(style.size_index());
        let rule_w = at(style, sig.rule);
        let margin = 3.0 * rule_w;
        let width = inner.width + 2.0 * margin;
        let height = inner.height + margin;
        let depth = inner.depth + margin;
        let mut items = Vec::new();
        // Top and bottom rules.
        items.push(Item {
            x: 0.0,
            y: height,
            kind: ItemKind::Rule { width, height: rule_w },
        });
        items.push(Item {
            x: 0.0,
            y: -depth - rule_w,
            kind: ItemKind::Rule { width, height: rule_w },
        });
        // Left and right rules.
        let side_height = height + depth + rule_w;
        items.push(Item {
            x: 0.0,
            y: -depth,
            kind: ItemKind::Rule { width: rule_w, height: side_height },
        });
        items.push(Item {
            x: width - rule_w,
            y: -depth,
            kind: ItemKind::Rule { width: rule_w, height: side_height },
        });
        for item in &inner.items {
            items.push(Item { x: item.x + margin, y: item.y, kind: item.kind.clone() });
        }
        Ok(Boxed { width, height, depth, items })
    }

    /// `\overbrace`/`\underbrace`: the body, a 3pt kern, a brace, another 3pt
    /// kern, and the label placed with big-op spacings (`\limits` semantics).
    ///
    /// DejaVu has no brace glyphs, so the brace is the serif `{` rotated ±90°
    /// about its ink center and scaled to the body width.
    fn over_brace(
        &mut self,
        body: &Node,
        label: Option<&Node>,
        under: bool,
        style: Style,
    ) -> Result<Boxed, TexError> {
        let (body_box, _) = self.atom(body, style)?;
        let face: &FontFace = &fonts().serif;
        let gid =
            face.glyph_id('{').ok_or_else(|| TexError::MissingGlyph("brace".into(), '{'))?;
        let h = face.height(gid);
        let d = face.depth(gid);
        let (x0e, x1e) = face.ink_x_range(gid);
        let w_ink = (x1e - x0e).max(1e-6);
        let s = body_box.width / (h + d).max(1e-6);
        let brace_thick = w_ink * s;
        let kern = 3.0; // TeX \kern3\p@ on both sides of the brace.
        let sig = sigmas(style.size_index());
        let big1 = at(style, sig.big_op1);
        let big2 = at(style, sig.big_op2);
        let big3 = at(style, sig.big_op3);
        let big4 = at(style, sig.big_op4);
        let big5 = at(style, sig.big_op5);

        let mut items = Vec::new();
        for item in &body_box.items {
            items.push(Item { x: item.x, y: item.y, kind: item.kind.clone() });
        }

        // Rotated ink: horizontal extent (h+d)*s centered at cx, vertical
        // extent w_ink*s centered at cy. The serif '{' cusp points right at
        // mid-height; rotating -90° points it down (top brace), +90° up
        // (bottom brace).
        let rot = if under { std::f64::consts::FRAC_PI_2 } else { -std::f64::consts::FRAC_PI_2 };
        let (cx, cy) = if under {
            let top = -body_box.depth - kern;
            (body_box.width / 2.0, top - brace_thick / 2.0)
        } else {
            let bot = body_box.height + kern;
            (body_box.width / 2.0, bot + brace_thick / 2.0)
        };
        let gx = cx - (x0e + x1e) / 2.0 * s;
        let gy = cy - (h - d) / 2.0 * s;
        let mut g = GlyphRef::new('{', face, gid, s);
        g.rot = rot;
        items.push(Item { x: gx, y: gy, kind: ItemKind::Glyph(g) });

        let (mut height, mut depth) = (body_box.height, body_box.depth);
        let width = body_box.width;
        let half = (body_box.width) / 2.0;
        match (label, under) {
            (Some(lb), false) => {
                let supb = self.atom(lb, style.sup())?.0;
                let shift_up = (big3 - supb.depth).max(big1);
                let nucleus_h = body_box.height + kern + brace_thick + kern;
                let label_y = nucleus_h + big5 + shift_up + supb.depth;
                for item in &supb.items {
                    items.push(Item {
                        x: half - supb.width / 2.0 + item.x,
                        y: label_y + item.y,
                        kind: item.kind.clone(),
                    });
                }
                height = height.max(label_y + supb.height);
            }
            (Some(lb), true) => {
                let subb = self.atom(lb, style.sub())?.0;
                let shift_down = (big4 - subb.height).max(big2);
                let nucleus_d = body_box.depth + kern + brace_thick + kern;
                let label_y = -(nucleus_d + big5 + shift_down + subb.height);
                for item in &subb.items {
                    items.push(Item {
                        x: half - subb.width / 2.0 + item.x,
                        y: label_y + item.y,
                        kind: item.kind.clone(),
                    });
                }
                depth = depth.max(-label_y + subb.depth);
            }
            (None, false) => height = height.max(body_box.height + kern + brace_thick + kern),
            (None, true) => depth = depth.max(body_box.depth + kern + brace_thick + kern),
        }
        Ok(Boxed { width, height, depth, items })
    }

    /// Environments: matrix family, cases, aligned, array, substack.
    fn env(
        &mut self,
        kind: &EnvKind,
        rows: &[Vec<Vec<Node>>],
        style: Style,
    ) -> Result<Boxed, TexError> {
        // KaTeX `substack` (`\substack` → subarray c): cells in scriptscript
        // style, not cramped.
        let cell_style = if matches!(kind, EnvKind::Stack) {
            Style { level: 2, cramped: false }
        } else {
            style
        };
        let mut cell_boxes: Vec<Vec<(Boxed, Class)>> = Vec::new();
        for row in rows {
            let mut boxes_row = Vec::new();
            for cell in row {
                let (b, c) = self.atom(
                    &Node::MathRow(cell.clone(), crate::token::Span::at(0)),
                    cell_style,
                )?;
                boxes_row.push((b, c));
            }
            cell_boxes.push(boxes_row);
        }
        let n_cols = cell_boxes.iter().map(|r| r.len()).max().unwrap_or(1);

        let mut col_widths = vec![0.0f64; n_cols];
        for row in &cell_boxes {
            for (i, (b, _)) in row.iter().enumerate() {
                col_widths[i] = col_widths[i].max(b.width);
            }
        }

        let aligns: Vec<Align> = match kind {
            EnvKind::Array(spec) => {
                let mut a = spec.clone();
                while a.len() < n_cols {
                    a.push(Align::C);
                }
                a
            }
            EnvKind::Aligned => (0..n_cols)
                .map(|i| if i % 2 == 0 { Align::R } else { Align::L })
                .collect(),
            EnvKind::Cases | EnvKind::Text => vec![Align::L; n_cols],
            _ => vec![Align::C; n_cols],
        };

        let gap = match kind {
            EnvKind::Stack | EnvKind::Text => 0.0,
            EnvKind::Cases => 1.0 * EM,
            EnvKind::Aligned => {
                // aligned: 1em before even columns (i > 0), none between 0 and 1.
                let mut g = vec![0.0f64; n_cols];
                for (i, gi) in g.iter_mut().enumerate() {
                    if i > 0 && i % 2 == 0 {
                        *gi = 1.0 * EM;
                    }
                }
                return self.env_aligned_rows(&cell_boxes, &col_widths, &g, style);
            }
            _ => 1.0 * EM,
        };

        let mut items = Vec::new();
        let mut y = 0.0f64;
        let mut width = 0.0f64;
        let baselineskip = 1.2 * EM * style.multiplier();
        let mut first = true;
        for row in &cell_boxes {
            if !first {
                // TeX array: successive baselines are at least `baselineskip`
                // apart (arstrut heights/depths are baked into cell boxes).
                y -= baselineskip;
            }
            first = false;
            let mut x = 0.0f64;
            for (i, (b, _)) in row.iter().enumerate() {
                let cx = match aligns[i] {
                    Align::C => x + (col_widths[i] - b.width) / 2.0,
                    Align::L => x,
                    Align::R => x + col_widths[i] - b.width,
                };
                for item in &b.items {
                    items.push(Item { x: cx + item.x, y: y + item.y, kind: item.kind.clone() });
                }
                width = width.max(cx + b.width);
                x += col_widths[i] + gap;
            }
            y -= row_depth(row) + 0.0;
        }

        let mut height = 0.0f64;
        let mut depth = 0.0f64;
        for item in &items {
            let (h, d) = item_box_extent(item);
            height = height.max(item.y + h);
            depth = depth.max(-(item.y) + d);
        }
        let content = Boxed { width, height, depth, items };

        let wrapper = match kind {
            EnvKind::PMatrix => Some(('(', ')')),
            EnvKind::BMatrix => Some(('[', ']')),
            EnvKind::BraceMatrix => Some(('{', '}')),
            EnvKind::Cases => Some(('{', ' ')),
            _ => None,
        };
        if let Some((l, r)) = wrapper {
            let total = content.height + content.depth;
            let axis = at(style, sigmas(style.size_index()).axis);
            let dl = if l == ' ' {
                Boxed::default()
            } else {
                self.stretched_delim(l, total, style)?
            };
            let dr = if r == ' ' {
                Boxed::default()
            } else {
                self.stretched_delim(r, total, style)?
            };
            let mut items = Vec::new();
            for item in &dl.items {
                items.push(Item { x: item.x, y: item.y, kind: item.kind.clone() });
            }
            let shift_x = dl.width.max(0.0);
            let align_shift = if l != ' ' { 0.2 * EM * style.multiplier() } else { 0.0 };
            let mid = (content.height - content.depth) / 2.0;
            for item in &content.items {
                items.push(Item {
                    x: shift_x + align_shift + item.x,
                    y: item.y - mid,
                    kind: item.kind.clone(),
                });
            }
            let dr_x = shift_x + align_shift + content.width;
            for item in &dr.items {
                items.push(Item { x: dr_x + item.x, y: item.y, kind: item.kind.clone() });
            }
            let width = shift_x + align_shift + content.width + dr.width;
            let height = (axis + total / 2.0).max(content.height - mid);
            let depth = (total / 2.0 - axis).max(content.depth + mid);
            return Ok(Boxed { width, height, depth, items });
        }
        Ok(content)
    }

    /// `aligned`/`align*` row layout: pregap 1em before even columns (i > 0),
    /// 0 gap between column 0 and 1; rows at `baselineskip`.
    fn env_aligned_rows(
        &mut self,
        cell_boxes: &[Vec<(Boxed, Class)>],
        col_widths: &[f64],
        gaps: &[f64],
        style: Style,
    ) -> Result<Boxed, TexError> {
        let mut items = Vec::new();
        let mut y = 0.0f64;
        let mut width = 0.0f64;
        let baselineskip = 1.2 * EM * style.multiplier();
        for row in cell_boxes {
            if !items.is_empty() {
                y -= baselineskip;
            }
            let mut x = 0.0f64;
            for (i, (b, _)) in row.iter().enumerate() {
                let g = gaps.get(i).copied().unwrap_or(0.0);
                x += g;
                let cx = x;
                for item in &b.items {
                    items.push(Item { x: cx + item.x, y: y + item.y, kind: item.kind.clone() });
                }
                width = width.max(cx + b.width);
                x += col_widths.get(i).copied().unwrap_or(0.0);
            }
            let d = row.iter().map(|(b, _)| b.depth).fold(0.0, f64::max);
            y -= d;
        }
        let mut height = 0.0f64;
        let mut depth = 0.0f64;
        for item in &items {
            let (h, d) = item_box_extent(item);
            height = height.max(item.y + h);
            depth = depth.max(-(item.y) + d);
        }
        Ok(Boxed { width, height, depth, items })
    }
}

// Helpers -------------------------------------------------------------------

fn accent_char(kind: AccentKind) -> char {
    match kind {
        AccentKind::Hat | AccentKind::WideHat => '\u{02C6}',
        AccentKind::Tilde | AccentKind::WideTilde => '\u{02DC}',
        AccentKind::Dot => '\u{02D9}',
        AccentKind::Ddot => '\u{00A8}',
        AccentKind::Bar => '\u{00AF}',
        AccentKind::Vec => '→',
        AccentKind::Ring => '\u{02DA}',
        AccentKind::Breve => '\u{02D8}',
        AccentKind::Check => '\u{02C7}',
        AccentKind::Acute => '\u{02CA}',
        AccentKind::Grave => '\u{02CB}',
    }
}

fn row_depth(row: &[(Boxed, Class)]) -> f64 {
    row.iter().map(|(b, _)| b.depth).fold(0.0, f64::max)
}

fn item_box_extent(item: &Item) -> (f64, f64) {
    match &item.kind {
        ItemKind::Glyph(g) => (g.face.height(g.gid) * g.size, g.face.depth(g.gid) * g.size),
        ItemKind::Rule { height, .. } => (*height, 0.0),
        ItemKind::Box(b) => (b.height, b.depth),
    }
}

#[cfg(test)]
mod tests {
    use super::{Class, spacing_value};

    /// TeX's rule-18 `math_spacing` table, decoded from `tex.web`
    /// (`"0234000122*4000133**3**344*0400400*000000234000111*1111112341011"`).
    /// Digits: 0 = 0, 1 = thin (script: 0), 2 = thin always, 3 = medium
    /// (script: 0), 4 = thick (script: 0), `*` = impossible.
    const TEX_TABLE: &str = "0234000122*4000133**3**344*0400400*000000234000111*1111112341011";

    fn tex_expected() -> [[Option<(f64, bool)>; 8]; 8] {
        // (mu, unconditional) per digit; unconditional survives script styles.
        let digit = |c: char| match c {
            '0' => Some((0.0, true)),
            '1' => Some((3.0, false)),
            '2' => Some((3.0, true)),
            '3' => Some((4.0, false)),
            '4' => Some((5.0, false)),
            '*' => None,
            _ => panic!("bad digit"),
        };
        let mut t = [[None; 8]; 8];
        for (i, c) in TEX_TABLE.chars().enumerate() {
            t[i / 8][i % 8] = digit(c);
        }
        t
    }


    const CLASSES: [Class; 8] = [
        Class::Ord,
        Class::Op,
        Class::Bin,
        Class::Rel,
        Class::Open,
        Class::Close,
        Class::Punct,
        Class::Inner,
    ];

    #[test]
    fn te_x_spacing_table_matches() {
        let expected = tex_expected();
        for (r, prev) in CLASSES.iter().enumerate() {
            for (c, cur) in CLASSES.iter().enumerate() {
                // A 0-mu entry means "no glue", identical to our `None`.
                let want = match expected[r][c] {
                    Some((0.0, _)) => None,
                    other => other,
                };
                let got = spacing_value(*prev, *cur, false);
                match (want, got) {
                    (None, None) => {}
                    (Some((mu, _)), Some(g)) => assert!(
                        (g - mu).abs() < 1e-9,
                        "{prev:?}→{cur:?}: expected {mu} mu, got {g}"
                    ),
                    (want, got) => panic!(
                        "{prev:?}→{cur:?}: expected {want:?}, got {got:?}"
                    ),
                }
                // Tight styles: conditional spaces (1/3/4) vanish, 2 stays.
                let want_tight = match want {
                    Some((mu, unconditional)) if unconditional => Some(mu),
                    _ => None,
                };
                let got_tight = spacing_value(*prev, *cur, true);
                assert_eq!(
                    got_tight, want_tight,
                    "{prev:?}→{cur:?} tight: expected {want_tight:?}, got {got_tight:?}"
                );
            }
        }
    }
}
