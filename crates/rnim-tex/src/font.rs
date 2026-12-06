//! Math fonts (bundled DejaVu faces standing in for Computer Modern) and the TeX symbol
//! table: control sequences to glyphs with their math classes and limit behavior.
//!
//! rnim lays TeX out with the same rules as TeX/KaTeX (muskips, script styles, Rule 13/15/18)
//! but renders with the bundled DejaVu faces, since it must not depend on LaTeX. Letters use
//! `DejaVu Serif Italic` (cmmi), upright text `DejaVu Serif` (cmr), and symbols fall back
//! from Serif to Sans where the Serif face lacks the glyph.

use std::sync::LazyLock;

use rnim_text::outline::{glyph_outline, RawOutline};
use rnim_text::font::{resolve, Slant, Weight};
use ttf_parser::Face;

/// One DejaVu face plus its parsed metrics.
pub struct FontFace {
    data: &'static [u8],
    face: Face<'static>,
    upem: f64,
}

impl FontFace {
    fn parse(data: &'static [u8]) -> Self {
        let face = Face::parse(data, 0).expect("bundled font is a valid TTF");
        let upem = f64::from(face.units_per_em());
        FontFace { data, face, upem }
    }

    /// Glyph id for a character, if the face has one.
    pub fn glyph_id(&self, c: char) -> Option<u16> {
        self.face.glyph_index(c).map(|g| g.0)
    }

    /// Units per em of the face.
    pub fn upem(&self) -> f64 {
        self.upem
    }

    /// Advance width of a glyph in em units.
    pub fn advance(&self, gid: u16) -> f64 {
        f64::from(self.face.glyph_hor_advance(ttf_parser::GlyphId(gid)).unwrap_or(0)) / self.upem
    }

    /// Height (above baseline) of a glyph in em units.
    pub fn height(&self, gid: u16) -> f64 {
        self.face
            .glyph_bounding_box(ttf_parser::GlyphId(gid))
            .map(|b| f64::from(b.y_max) / self.upem)
            .unwrap_or(0.0)
    }

    /// Depth (below baseline) of a glyph in em units.
    pub fn depth(&self, gid: u16) -> f64 {
        self.face
            .glyph_bounding_box(ttf_parser::GlyphId(gid))
            .map(|b| f64::from(-b.y_min) / self.upem)
            .unwrap_or(0.0)
    }

    /// Ink overhang past the advance width, in em units (an approximation of
    /// TeX's italic correction: how far a subscript may tuck under the slant).
    pub fn ink_right(&self, gid: u16) -> f64 {
        self.face
            .glyph_bounding_box(ttf_parser::GlyphId(gid))
            .map(|b| (f64::from(b.x_max) / self.upem - self.advance(gid)).max(0.0))
            .unwrap_or(0.0)
    }

    /// Horizontal ink extent `(x_min, x_max)` of a glyph in em units.
    pub fn ink_x_range(&self, gid: u16) -> (f64, f64) {
        self.face
            .glyph_bounding_box(ttf_parser::GlyphId(gid))
            .map(|b| (f64::from(b.x_min) / self.upem, f64::from(b.x_max) / self.upem))
            .unwrap_or((0.0, 0.0))
    }

    /// Outline of a glyph as raw contours.
    pub fn outline(&self, gid: u16) -> RawOutline {
        glyph_outline(&self.face, gid)
    }

    /// Raw font bytes (for shaping in text mode).
    pub fn data(&self) -> &'static [u8] {
        self.data
    }
}

/// The bundled math faces.
pub struct Fonts {
    /// Upright serif (cmr): digits, punctuation, upright text and operators.
    pub serif: FontFace,
    /// Italic serif (cmmi): math letters and Greek.
    pub serif_it: FontFace,
    /// Bold serif: `\mathbf`.
    pub serif_bold: FontFace,
    /// Bold italic serif: `\boldsymbol` letters.
    pub serif_bold_it: FontFace,
    /// Sans: `\mathsf` and the symbol fallback face.
    pub sans: FontFace,
    /// Bold sans.
    pub sans_bold: FontFace,
    /// x-height of the italic serif face in em units (x-height of the math font).
    pub x_height: f64,
    /// DejaVu text faces, always bundled: used as a per-glyph fallback when a
    /// substitutable face (e.g. Latin Modern) lacks a glyph.
    pub dejavu_serif: FontFace,
    /// DejaVu italic serif fallback.
    pub dejavu_serif_it: FontFace,
    /// DejaVu bold serif fallback.
    pub dejavu_serif_bold: FontFace,
    /// DejaVu bold-italic serif fallback.
    pub dejavu_serif_bold_it: FontFace,
    /// DejaVu sans fallback.
    pub dejavu_sans: FontFace,
    /// DejaVu bold sans fallback.
    pub dejavu_sans_bold: FontFace,
}

fn face(family: &str, weight: Weight, slant: Slant) -> FontFace {
    let resolved = resolve(family, weight, slant);
    FontFace::parse(resolved.data())
}

/// Family names used for letters/text. With the `bundled-cm` feature these are
/// Latin Modern (Computer Modern-style); otherwise DejaVu.
pub fn serif_family() -> &'static str {
    if cfg!(feature = "bundled-cm") {
        "Latin Modern Roman"
    } else {
        "DejaVu Serif"
    }
}

/// The sans family for `\mathsf`.
pub fn sans_family() -> &'static str {
    if cfg!(feature = "bundled-cm") {
        "Latin Modern Sans"
    } else {
        "DejaVu Sans"
    }
}

static FONTS: LazyLock<Fonts> = LazyLock::new(|| {
    let serif_it = face(serif_family(), Weight::Normal, Slant::Italic);
    let x_height = serif_it
        .glyph_id('x')
        .map(|g| serif_it.height(g))
        .unwrap_or(0.431);
    Fonts {
        serif: face(serif_family(), Weight::Normal, Slant::Normal),
        serif_it,
        serif_bold: face(serif_family(), Weight::Bold, Slant::Normal),
        serif_bold_it: face(serif_family(), Weight::Bold, Slant::Italic),
        sans: face(sans_family(), Weight::Normal, Slant::Normal),
        sans_bold: face(sans_family(), Weight::Bold, Slant::Normal),
        x_height,
        dejavu_serif: face("DejaVu Serif", Weight::Normal, Slant::Normal),
        dejavu_serif_it: face("DejaVu Serif", Weight::Normal, Slant::Italic),
        dejavu_serif_bold: face("DejaVu Serif", Weight::Bold, Slant::Normal),
        dejavu_serif_bold_it: face("DejaVu Serif", Weight::Bold, Slant::Italic),
        dejavu_sans: face("DejaVu Sans", Weight::Normal, Slant::Normal),
        dejavu_sans_bold: face("DejaVu Sans", Weight::Bold, Slant::Normal),
    }
});

/// The bundled math faces (parsed once).
pub fn fonts() -> &'static Fonts {
    &FONTS
}

/// Math class of an atom (`Ord`, `Op`, `Bin`, `Rel`, `Open`, `Close`, `Punct`, `Inner`),
/// mirroring TeX's classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Ordinary symbol.
    Ord,
    /// Operator (`\sum`, `\lim`, ...).
    Op,
    /// Binary operator (`+`, `\times`, ...).
    Bin,
    /// Relation (`=`, `<`, `\leq`, ...).
    Rel,
    /// Opening delimiter.
    Open,
    /// Closing delimiter.
    Close,
    /// Punctuation.
    Punct,
    /// Inner box (`\left...\right`, fractions).
    Inner,
}

/// Which face renders a symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceSel {
    /// Upright serif.
    Serif,
    /// Italic serif (math letters).
    SerifIt,
    /// Bold serif.
    SerifBold,
    /// Bold italic serif.
    SerifBoldIt,
    /// Sans.
    Sans,
    /// Bold sans.
    SansBold,
    /// Serif if it has the glyph, else Sans.
    Auto,
}

/// One entry of the symbol table.
#[derive(Clone, Copy, Debug)]
pub struct Symbol {
    /// The character (first glyph if several).
    pub ch: char,
    /// Math class.
    pub class: Class,
    /// Whether display-style sub/superscripts become limits above/below.
    pub limits: bool,
    /// Which face renders it.
    pub face: FaceSel,
}

const fn op_l(ch: char) -> Symbol {
    Symbol { ch, class: Class::Op, limits: true, face: FaceSel::Auto }
}

const fn op_s(ch: char) -> Symbol {
    Symbol { ch, class: Class::Op, limits: false, face: FaceSel::Auto }
}

const fn ital(ch: char) -> Symbol {
    Symbol { ch, class: Class::Ord, limits: false, face: FaceSel::SerifIt }
}

const fn upright(ch: char) -> Symbol {
    Symbol { ch, class: Class::Ord, limits: false, face: FaceSel::Serif }
}

/// An ordinary symbol in either text face (Auto resolves to serif, else
/// sans — for characters missing from the serif subset).
const fn ord_auto(ch: char) -> Symbol {
    Symbol { ch, class: Class::Ord, limits: false, face: FaceSel::Auto }
}

const fn rel(ch: char) -> Symbol {
    Symbol { ch, class: Class::Rel, limits: false, face: FaceSel::Auto }
}

const fn bin(ch: char) -> Symbol {
    Symbol { ch, class: Class::Bin, limits: false, face: FaceSel::Auto }
}

const fn open(ch: char) -> Symbol {
    Symbol { ch, class: Class::Open, limits: false, face: FaceSel::Auto }
}

const fn close(ch: char) -> Symbol {
    Symbol { ch, class: Class::Close, limits: false, face: FaceSel::Auto }
}

static TABLE: LazyLock<Vec<(&'static str, Symbol)>> = LazyLock::new(|| {
    vec![
        // Greek lowercase: italic like cmmi.
        ("\\alpha", ital('α')), ("\\beta", ital('β')), ("\\gamma", ital('γ')),
        ("\\delta", ital('δ')), ("\\epsilon", ital('ε')), ("\\varepsilon", ital('ϵ')),
        ("\\zeta", ital('ζ')), ("\\eta", ital('η')), ("\\theta", ital('θ')),
        ("\\vartheta", ital('ϑ')), ("\\iota", ital('ι')), ("\\kappa", ital('κ')),
        ("\\lambda", ital('λ')), ("\\mu", ital('μ')), ("\\nu", ital('ν')),
        ("\\xi", ital('ξ')), ("\\pi", ital('π')), ("\\varpi", ital('ϖ')),
        ("\\rho", ital('ρ')), ("\\varrho", ital('ϱ')), ("\\sigma", ital('σ')),
        ("\\varsigma", ital('ς')), ("\\tau", ital('τ')), ("\\upsilon", ital('υ')),
        ("\\phi", ital('φ')), ("\\varphi", ital('ϕ')), ("\\chi", ital('χ')),
        ("\\psi", ital('ψ')), ("\\omega", ital('ω')),
        // Greek uppercase: upright.
        ("\\Gamma", upright('Γ')), ("\\Delta", upright('Δ')), ("\\Theta", upright('Θ')),
        ("\\Lambda", upright('Λ')), ("\\Xi", upright('Ξ')), ("\\Pi", upright('Π')),
        ("\\Sigma", upright('Σ')), ("\\Upsilon", upright('Υ')), ("\\Phi", upright('Φ')),
        ("\\Psi", upright('Ψ')), ("\\Omega", upright('Ω')),
        // Relations.
        ("\\neq", rel('≠')), ("\\ne", rel('≠')), ("\\leq", rel('≤')), ("\\le", rel('≤')),
        ("\\geq", rel('≥')), ("\\ge", rel('≥')), ("\\equiv", rel('≡')), ("\\sim", rel('∼')),
        ("\\simeq", rel('≃')), ("\\approx", rel('≈')), ("\\cong", rel('≅')),
        ("\\propto", rel('∝')), ("\\in", rel('∈')), ("\\notin", rel('∉')),
        ("\\subset", rel('⊂')), ("\\subseteq", rel('⊆')), ("\\supset", rel('⊃')),
        ("\\supseteq", rel('⊇')),         ("\\perp", rel('⊥')), ("\\parallel", rel('∥')),
        ("\\mid", rel('∣')), ("\\doteq", rel('≐')), ("\\ll", rel('≪')), ("\\gg", rel('≫')),
        ("\\neg", rel('¬')), ("\\dashv", rel('⊣')), ("\\vdash", rel('⊢')),
        // Binary operators.
        ("\\times", bin('×')), ("\\div", bin('÷')), ("\\pm", bin('±')), ("\\mp", bin('∓')),
        ("\\cdot", bin('⋅')), ("\\circ", bin('∘')), ("\\odot", bin('⊙')),
        ("\\oplus", bin('⊕')), ("\\ominus", bin('⊖')), ("\\otimes", bin('⊗')),
        ("\\cup", bin('∪')), ("\\cap", bin('∩')), ("\\sqcup", bin('⊔')),
        ("\\wedge", bin('∧')), ("\\vee", bin('∨')), ("\\setminus", bin('∖')),
        ("\\star", bin('⋆')), ("\\diamond", bin('◇')), ("\\bullet", bin('•')),
        ("\\dagger", bin('†')), ("\\ddagger", bin('‡')), ("\\uplus", bin('⊎')),
        ("\\bigtriangleup", bin('△')), ("\\bigtriangledown", bin('▽')),
        ("\\triangleleft", bin('◁')), ("\\triangleright", bin('▷')),
        ("\\ast", bin('∗')),
        // Big operators with limits in display style.
        ("\\sum", op_l('∑')), ("\\prod", op_l('∏')), ("\\coprod", op_l('∐')),
        ("\\bigwedge", op_l('⋀')), ("\\bigvee", op_l('⋁')), ("\\bigcap", op_l('⋂')),
        ("\\bigcup", op_l('⋃')), ("\\bigodot", op_l('⨀')), ("\\bigoplus", op_l('⨁')),
        ("\\bigotimes", op_l('⨂')), ("\\biguplus", op_l('\u{228E}')), ("\\bigsqcup", op_l('\u{2294}')),
        // Symbol operators without limits.
        ("\\int", op_s('∫')), ("\\iint", op_s('∬')), ("\\iiint", op_s('∭')),
        ("\\oint", op_s('∮')), ("\\smallint", op_s('∫')),
        // Arrows.
        ("\\to", rel('→')), ("\\rightarrow", rel('→')), ("\\leftarrow", rel('←')),
        ("\\Rightarrow", rel('⇒')), ("\\Leftarrow", rel('⇐')), ("\\leftrightarrow", rel('↔')),
        ("\\Leftrightarrow", rel('⇔')), ("\\uparrow", rel('↑')), ("\\downarrow", rel('↓')),
        ("\\Uparrow", rel('⇑')), ("\\Downarrow", rel('⇓')), ("\\updownarrow", rel('↕')),
        ("\\Updownarrow", rel('⇕')), ("\\mapsto", rel('↦')), ("\\nearrow", rel('↗')),
        ("\\searrow", rel('↘')), ("\\swarrow", rel('↙')), ("\\nwarrow", rel('↖')),
        ("\\hookrightarrow", rel('↪')), ("\\hookleftarrow", rel('↩')),
        ("\\rightharpoonup", rel('⇀')), ("\\rightharpoondown", rel('⇁')),
        ("\\leftharpoonup", rel('↼')), ("\\leftharpoondown", rel('↽')),
        ("\\rightleftharpoons", rel('⇌')),
        // Dots.
        ("\\dots", upright('…')), ("\\ldots", upright('…')), ("\\cdots", ord_auto('⋯')),
        ("\\vdots", ord_auto('⋮')), ("\\ddots", ord_auto('⋱')),
        // Delimiters (also matched bare as \left/\right arguments).
        ("\\{", open('{')), ("\\}", close('}')), ("\\langle", open('⟨')),
        ("\\rangle", close('⟩')), ("\\lfloor", open('⌊')), ("\\lceil", open('⌈')),
        ("\\rfloor", close('⌋')), ("\\rceil", close('⌉')),
        ("\\backslash", bin('\\')), ("\\lbrace", open('{')), ("\\rbrace", close('}')),
        // Plain TeX \mathchardef\vert="007C (class 0): upright ordinary bars.
        ("\\vert", upright('|')), ("\\Vert", upright('‖')), ("\\|", upright('‖')),
        ("\\lvert", open('|')), ("\\rvert", close('|')),
        ("\\lVert", open('‖')), ("\\rVert", close('‖')),
        ("\\lbrack", open('[')), ("\\rbrack", close(']')),
        // Ordinary symbols.
        ("\\infty", upright('∞')), ("\\nabla", upright('∇')), ("\\partial", ital('∂')),
        ("\\hbar", upright('ℏ')), ("\\ell", ord_auto('ℓ')), ("\\Im", ord_auto('ℑ')),
        ("\\Re", ord_auto('ℜ')), ("\\emptyset", ord_auto('∅')), ("\\varnothing", ord_auto('∅')),
        ("\\forall", upright('∀')), ("\\exists", upright('∃')),
        ("\\top", upright('⊤')), ("\\bot", rel('⊥')),
        ("\\prime", upright('′')), ("\\surd", upright('√')), ("\\angle", upright('∠')),
        ("\\therefore", ord_auto('∴')), ("\\because", ord_auto('∵')),
        ("\\aleph", ord_auto('ℵ')), ("\\wp", ord_auto('℘')), ("\\Finv", upright('Ϝ')),
        ("\\Game", upright('⅁')),
        // Escaped punctuation.
        ("\\#", upright('#')), ("\\$", upright('$')), ("\\%", upright('%')),
        ("\\&", upright('&')), ("\\_", upright('_')),
        ("\\!", Symbol { ch: '!', class: Class::Close, limits: false, face: FaceSel::Auto }),
        ("\\colon", rel(':')),
    ]
});

/// Look up a control sequence in the symbol table.
/// Look up a symbol by control-sequence name (with or without the leading
/// backslash; the table stores backslashed keys).
pub fn lookup(name: &str) -> Option<Symbol> {
    let bare = name.strip_prefix('\\').unwrap_or(name);
    TABLE.iter().find(|(n, _)| n.strip_prefix('\\') == Some(bare)).map(|(_, s)| *s)
}

/// Text operators (`\lim`, `\log`, ...) rendered as upright words.
#[derive(Clone, Copy, Debug)]
pub struct WordOp {
    /// The word (letters rendered upright).
    pub text: &'static str,
    /// Whether display-style scripts become limits.
    pub limits: bool,
}

static WORD_OPS: LazyLock<Vec<(&'static str, WordOp)>> = LazyLock::new(|| {
    let mk = |t: &'static str, limits: bool| WordOp { text: t, limits };
    vec![
        ("\\lim", mk("lim", true)), ("\\max", mk("max", true)), ("\\min", mk("min", true)),
        ("\\sup", mk("sup", true)), ("\\inf", mk("inf", true)), ("\\det", mk("det", true)),
        ("\\gcd", mk("gcd", true)), ("\\Pr", mk("Pr", true)),
        ("\\log", mk("log", false)), ("\\ln", mk("ln", false)), ("\\lg", mk("lg", false)),
        ("\\sin", mk("sin", false)), ("\\cos", mk("cos", false)), ("\\tan", mk("tan", false)),
        ("\\cot", mk("cot", false)), ("\\sec", mk("sec", false)), ("\\csc", mk("csc", false)),
        ("\\sinh", mk("sinh", false)), ("\\cosh", mk("cosh", false)),
        ("\\tanh", mk("tanh", false)), ("\\coth", mk("coth", false)),
        ("\\arcsin", mk("arcsin", false)), ("\\arccos", mk("arccos", false)),
        ("\\arctan", mk("arctan", false)), ("\\arg", mk("arg", false)),
        ("\\deg", mk("deg", false)), ("\\dim", mk("dim", false)), ("\\exp", mk("exp", false)),
        ("\\hom", mk("hom", false)), ("\\ker", mk("ker", false)),
    ]
});

/// Look up a text operator.
pub fn lookup_word_op(name: &str) -> Option<WordOp> {
    let bare = name.strip_prefix('\\').unwrap_or(name);
    WORD_OPS.iter().find(|(n, _)| n.strip_prefix('\\') == Some(bare)).map(|(_, s)| *s)
}

/// Symbol table entry for a bare character in math mode (letters and digits are handled
/// separately by the parser).
pub fn bare_char(c: char) -> Option<Symbol> {
    let sym = match c {
        '+' | '-' | '*' => bin(c),
        '=' | '<' | '>' | ':' => rel(c),
        '|' => upright(c),
        '(' | '[' => open(c),
        ')' | ']' => close(c),
        ',' | ';' => {
            let mut s = upright(c);
            s.class = Class::Punct;
            s
        }
        '.' | '/' => upright(c),
        '±' => bin('±'),
        _ => return None,
    };
    Some(sym)
}

/// Double-struck (\mathbb) letters that the bundled faces cover.
static BB: LazyLock<Vec<(char, char)>> = LazyLock::new(|| {
    vec![
        ('C', 'ℂ'), ('H', 'ℍ'), ('N', 'ℕ'), ('P', 'ℙ'), ('Q', 'ℚ'), ('R', 'ℝ'), ('Z', 'ℤ'),
        ('F', '𝔽'), ('S', '𝕊'),
    ]
});

/// Resolve a math letter (or `\mathbb` etc.) to a character for the target face style.
/// Returns `None` when the face does not cover the letter.
pub fn bb_char(c: char) -> Option<char> {
    BB.iter().find(|(from, _)| *from == c).map(|(_, to)| *to)
}

/// Math style of a letter context (`\mathit`, `\mathbf`, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LetterStyle {
    /// Italic serif (the default for letters).
    Italic,
    /// Upright serif (`\mathrm`, digits, text mode).
    Upright,
    /// Bold serif (`\mathbf`).
    Bold,
    /// Bold italic serif (`\boldsymbol`).
    BoldItalic,
    /// Sans (`\mathsf`).
    Sans,
    /// Double-struck (`\mathbb`, limited coverage).
    Bb,
    /// Script/calligraphic (`\mathcal`, approximated with italic serif).
    Cal,
}

impl LetterStyle {
    /// Resolve to the face that has the glyph, preferring the style's own face.
    pub(crate) fn face_for(self, c: char) -> Option<&'static FontFace> {
        let fonts = fonts();
        let preferred: &[&FontFace] = match self {
            LetterStyle::Italic => &[&fonts.serif_it, &fonts.serif, &fonts.sans],
            LetterStyle::Upright => &[&fonts.serif, &fonts.sans],
            LetterStyle::Bold => &[&fonts.serif_bold, &fonts.sans_bold],
            LetterStyle::BoldItalic => &[&fonts.serif_bold_it, &fonts.serif_bold],
            LetterStyle::Sans => &[&fonts.sans],
            LetterStyle::Bb => {
                // Double-struck: swap in the covered letters, then fall back like Upright.
                if let Some(bb) = bb_char(c) {
                    if fonts.sans.glyph_id(bb).is_some() {
                        return Some(&fonts.sans);
                    }
                    if fonts.serif.glyph_id(bb).is_some() {
                        return Some(&fonts.serif);
                    }
                }
                &[&fonts.sans, &fonts.serif]
            }
            LetterStyle::Cal => &[&fonts.serif_it, &fonts.serif],
        };
        preferred.iter().find(|f| f.glyph_id(c).is_some()).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // With `bundled-cm` the text faces are Latin Modern, which lacks most math
    // symbols; the per-glyph DejaVu fallback is covered by the `cm_` test in
    // tests/layout_structural.rs instead.
    #[cfg(not(feature = "bundled-cm"))]
    #[test]
    fn table_glyphs_resolve_in_bundled_faces() {
        let fonts = fonts();
        let mut missing = Vec::new();
        for (name, sym) in TABLE.iter() {
            let (face, ch) = match sym.face {
                FaceSel::Serif => (&fonts.serif, sym.ch),
                FaceSel::SerifIt => (&fonts.serif_it, sym.ch),
                FaceSel::SerifBold => (&fonts.serif_bold, sym.ch),
                FaceSel::SerifBoldIt => (&fonts.serif_bold_it, sym.ch),
                FaceSel::Sans => (&fonts.sans, sym.ch),
                FaceSel::SansBold => (&fonts.sans_bold, sym.ch),
                FaceSel::Auto => {
                    // Auto resolves to Serif or Sans; both must at least parse.
                    if fonts.serif.glyph_id(sym.ch).is_none()
                        && fonts.sans.glyph_id(sym.ch).is_none()
                    {
                        missing.push(*name);
                    }
                    continue;
                }
            };
            if face.glyph_id(ch).is_none() {
                missing.push(name);
            }
        }
        assert!(missing.is_empty(), "glyphs missing from bundled faces: {missing:?}");
    }

    #[test]
    fn word_ops_cover_the_common_names() {
        for name in ["\\lim", "\\log", "\\sin", "\\max", "\\exp", "\\Pr"] {
            assert!(lookup_word_op(name).is_some(), "{name} should resolve");
        }
    }

    #[test]
    fn greek_letters_are_italic_serif() {
        let a = lookup("\\alpha").unwrap();
        assert_eq!(a.face, FaceSel::SerifIt);
        let g = lookup("\\Gamma").unwrap();
        assert_eq!(g.face, FaceSel::Serif);
    }

    #[test]
    fn math_axis_and_x_height_are_sane() {
        let f = fonts();
        assert!(f.x_height > 0.3 && f.x_height < 0.6, "x-height {}", f.x_height);
    }
}
