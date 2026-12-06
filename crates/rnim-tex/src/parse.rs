//! TeX parser: the subset of math- and text-mode TeX that Manim users reach for,
//! parsed into an AST with source spans. Handles groups, scripts, fractions,
//! radicals, `\left...\right`/sized delimiters, accents, big operators, environments
//! (matrix family, cases, aligned, array, substack), style and font switches, inline
//! `$...$` math inside [`Mode::Text`], and the `\over`/`\choose` infix forms.

use crate::font::{bare_char, lookup, lookup_word_op, LetterStyle, Symbol};
use crate::token::{Span, TexError, Tok, Tokenizer};

/// Parse mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Math mode (`MathTex`, `align*`).
    Math,
    /// Text mode (`Tex`, `center`).
    Text,
}

/// Fraction / binomial variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FracKind {
    /// `\frac`: bar, styles follow the current style.
    Frac,
    /// `\dfrac`: bar, display style.
    Dfrac,
    /// `\tfrac`: bar, text style.
    Tfrac,
    /// `\binom`: no bar, parentheses.
    Binom,
    /// `\dbinom`: no bar, parentheses, display style.
    Dbinom,
    /// `\tbinom`: no bar, parentheses, text style.
    Tbinom,
    /// `\atop`: no bar, no delimiters.
    Atop,
    /// `\over` infix: like `\frac`.
    Over,
}

/// Accent kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccentKind {
    /// `\hat`.
    Hat,
    /// `\widehat`.
    WideHat,
    /// `\tilde`.
    Tilde,
    /// `\widetilde`.
    WideTilde,
    /// `\dot`.
    Dot,
    /// `\bar`.
    Bar,
    /// `\vec`.
    Vec,
    /// `\mathring`.
    Ring,
    /// `\breve`.
    Breve,
    /// `\check`.
    Check,
    /// `\acute`.
    Acute,
    /// `\grave`.
    Grave,
    /// `\ddot`.
    Ddot,
}

/// Column alignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// Centered (matrix default).
    C,
    /// Left-aligned.
    L,
    /// Right-aligned.
    R,
}

/// Environments.
#[derive(Clone, Debug, PartialEq)]
pub enum EnvKind {
    /// `matrix`: centered columns.
    Matrix,
    /// `pmatrix`: centered columns in parentheses.
    PMatrix,
    /// `bmatrix`: centered columns in square brackets.
    BMatrix,
    /// `Bmatrix`: centered columns in braces.
    BraceMatrix,
    /// `cases`: left-aligned columns behind a left brace.
    Cases,
    /// `aligned`/`align*`: alternating right/left aligned column pairs.
    Aligned,
    /// `array` with an explicit column spec.
    Array(Vec<Align>),
    /// `\substack`: stacked script rows.
    Stack,
    /// Top-level text mode: left-aligned rows at `baselineskip`.
    Text,
}

/// One AST node.
#[derive(Clone, Debug)]
pub enum Node {
    /// A symbol from the table.
    Sym(Symbol, Span),
    /// A single letter or digit.
    Letter {
        /// The character.
        ch: char,
        /// Which face renders it.
        style: LetterStyle,
        /// Source span.
        span: Span,
    },
    /// A shaped text run (spaces significant), from `\text{}` or text mode.
    TextRun {
        /// The raw text (shaped as one run).
        text: String,
        /// Font style.
        style: LetterStyle,
        /// Source span.
        span: Span,
    },
    /// Inline `$...$` math inside a text run.
    MathRow(Vec<Node>, Span),
    /// Explicit glue in mu units (18 mu = 1 em).
    Space(f64),
    /// Base with optional superscript and/or subscript.
    Scripts {
        /// The base atom.
        base: Box<Node>,
        /// Superscript content.
        sup: Option<Box<Node>>,
        /// Subscript content.
        sub: Option<Box<Node>>,
        /// Source span.
        span: Span,
    },
    /// Fraction-like construction.
    Frac {
        /// Numerator.
        num: Box<Node>,
        /// Denominator.
        den: Box<Node>,
        /// Which variant.
        kind: FracKind,
        /// Source span.
        span: Span,
    },
    /// `\sqrt` (optionally with a root index).
    Radical {
        /// The content.
        body: Box<Node>,
        /// Optional root index.
        index: Option<Box<Node>>,
        /// Source span.
        span: Span,
    },
    /// `\left X body \right Y`.
    Delim {
        /// Left delimiter (`None` for `\left.`).
        left: Option<char>,
        /// Right delimiter (`None` for `\right.`).
        right: Option<char>,
        /// The body atoms.
        body: Vec<Node>,
        /// Source span.
        span: Span,
    },
    /// `\big`-family delimiter of size 1..=4.
    SizedDelim {
        /// The delimiter character.
        ch: char,
        /// Size index 1..=4.
        size: usize,
        /// Source span.
        span: Span,
    },
    /// Accent over `body`.
    Accent {
        /// Which accent.
        kind: AccentKind,
        /// The accented content.
        body: Box<Node>,
        /// Source span.
        span: Span,
    },
    /// `\overline{body}`.
    Overline {
        /// The content.
        body: Box<Node>,
        /// Source span.
        span: Span,
    },
    /// `\underline{body}`.
    Underline {
        /// The content.
        body: Box<Node>,
        /// Source span.
        span: Span,
    },
    /// A `\begin{...}...\end{...}` environment or `\substack`.
    Env {
        /// Which environment.
        kind: EnvKind,
        /// Rows of cells of atom rows.
        rows: Vec<Vec<Vec<Node>>>,
        /// Source span.
        span: Span,
    },
    /// `\displaystyle`/`\textstyle`/`\scriptstyle`/`\scriptscriptstyle` around `body`.
    StyleCmd {
        /// Style level 0..=3.
        level: usize,
        /// The content.
        body: Box<Node>,
        /// Source span.
        span: Span,
    },
    /// `\mathbf`/`\boldsymbol`/... font switch around `body`.
    FontWrap {
        /// Which font.
        style: LetterStyle,
        /// The content.
        body: Box<Node>,
        /// Source span.
        span: Span,
    },
    /// A text operator word (`\lim`, `\log`, ...).
    Op {
        /// The word (without backslash).
        word: String,
        /// Whether display-style scripts become limits.
        limits: bool,
        /// Source span.
        span: Span,
    },
    /// `\overbrace{body}^{label}` / `\underbrace{body}_{label}`
    /// (approximated with a stretched rotated brace glyph).
    OverBrace {
        /// The braced content.
        body: Box<Node>,
        /// The label above (`^`) or below (`_`).
        label: Option<Box<Node>>,
        /// True for `\underbrace`.
        under: bool,
        /// Source span.
        span: Span,
    },
    /// `\boxed{body}`: a rectangular frame around `body`.
    Boxed {
        /// The framed content.
        body: Box<Node>,
        /// Source span.
        span: Span,
    },
}

/// A parsed document: rows of cells of atoms.
#[derive(Clone, Debug)]
pub struct Document {
    /// Rows of cells; each cell is a row of atoms.
    pub rows: Vec<Vec<Vec<Node>>>,
}

/// Why an atom row stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    /// End of input.
    End,
    /// `}`.
    CloseBrace,
    /// `&`.
    Amp,
    /// `\\`.
    RowBreak,
    /// `\right`.
    Right,
    /// `$`.
    Dollar,
    /// `\newline` or `\cr`.
    Break,
    /// `]` (the `\sqrt[...]` index delimiter; not consumed).
    CloseBracket,
}

/// Which tokens stop [`Parser::parse_atoms`].
#[derive(Clone, Copy, Debug)]
struct Stops {
    amp: bool,
    rowbreak: bool,
    close: bool,
    right: bool,
    end: bool,
    dollar: bool,
    bracket: bool,
}

impl Stops {
    const CELLS: Stops = Stops {
        amp: true,
        rowbreak: true,
        close: true,
        right: false,
        end: false,
        dollar: false,
        bracket: false,
    };
    const ENV_CELLS: Stops = Stops { end: true, ..Stops::CELLS };
    const LEFT_BODY: Stops = Stops {
        amp: false,
        rowbreak: false,
        close: true,
        right: true,
        end: false,
        dollar: false,
        bracket: false,
    };
    const SQRT_INDEX: Stops = Stops {
        amp: false,
        rowbreak: false,
        close: false,
        right: false,
        end: false,
        dollar: false,
        bracket: true,
    };
    const INLINE_MATH: Stops = Stops {
        amp: false,
        rowbreak: false,
        close: false,
        right: false,
        end: false,
        dollar: true,
        bracket: false,
    };
}

/// Parse a full document in `mode`.
pub fn parse(src: &str, mode: Mode) -> Result<Document, TexError> {
    let mut p = Parser::new(src, mode);
    let mut rows = Vec::new();
    loop {
        let (row, stopped) = p.parse_row(Stops::CELLS)?;
        rows.push(row);
        match stopped {
            Stopped::RowBreak | Stopped::Break => {
                // Consume the row break so the next row starts fresh.
                p.bump()?.expect("row break token");
            }
            Stopped::End => break,
            _ => {
                p.bump()?.expect("stopped token");
                return Err(TexError::Custom(format!("unexpected {stopped:?} at top level")));
            }
        }
    }
    Ok(Document { rows })
}

/// One token with its span.
type TokSpan = (Tok, Span);

/// A user-defined macro (`\newcommand`/`\renewcommand`/`\def`).
#[derive(Clone, Debug)]
struct MacroDef {
    /// Number of parameters (`#1`..`#n`).
    nargs: usize,
    /// The replacement body (raw source).
    body: String,
}

/// Maximum macro expansion depth (guards recursive definitions).
const MAX_MACRO_DEPTH: usize = 64;

struct Parser<'a> {
    toks: Tokenizer<'a>,
    lookahead: Option<TokSpan>,
    src: &'a str,
    /// User-defined macros by name (without the backslash).
    macros: std::collections::HashMap<String, MacroDef>,
    /// Current expansion depth.
    macro_depth: usize,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str, mode: Mode) -> Self {
        Parser {
            toks: Tokenizer::new(src, 0, mode == Mode::Text),
            lookahead: None,
            src,
            macros: std::collections::HashMap::new(),
            macro_depth: 0,
        }
    }

    fn peek(&mut self) -> Result<Option<TokSpan>, TexError> {
        if self.lookahead.is_none() {
            self.lookahead = self.toks.next();
        }
        Ok(self.lookahead.clone())
    }

    fn bump(&mut self) -> Result<Option<TokSpan>, TexError> {
        if let Some(t) = self.lookahead.take() {
            return Ok(Some(t));
        }
        Ok(self.toks.next())
    }

    fn span_end(&mut self) -> usize {
        self.toks.pos()
    }

    fn word_node(&self, c: char, span: Span) -> Result<Node, TexError> {
        if c.is_ascii_alphabetic() {
            Ok(Node::Letter { ch: c, style: LetterStyle::Italic, span })
        } else if c.is_ascii_digit() {
            Ok(Node::Letter { ch: c, style: LetterStyle::Upright, span })
        } else {
            match bare_char(c) {
                Some(sym) => Ok(Node::Sym(sym, span)),
                None => Err(TexError::UnexpectedChar(c)),
            }
        }
    }

    /// Parse atoms until one of the stop conditions; the stop token stays in the lookahead.
    fn parse_atoms(&mut self, stops: Stops) -> Result<(Vec<Node>, Stopped), TexError> {
        let mut atoms: Vec<Node> = Vec::new();
        let mut infix: Option<(FracKind, Span, Vec<Node>)> = None;
        loop {
            let Some((tok, span)) = self.peek()? else {
                self.finish_infix(&mut atoms, infix.take())?;
                return Ok((atoms, Stopped::End));
            };
            match tok {
                Tok::CloseBrace if stops.close => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::CloseBrace));
                }
                Tok::Word(']') if stops.bracket => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::CloseBracket));
                }
                Tok::Amp if stops.amp => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::Amp));
                }
                Tok::RowBreak if stops.rowbreak => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::RowBreak));
                }
                Tok::Cmd(ref name) if stops.right && name == "right" => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::Right));
                }
                Tok::Cmd(ref name) if stops.end && name == "end" => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::End));
                }
                Tok::Dollar if stops.dollar => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::Dollar));
                }
                Tok::Caret | Tok::Underscore => {
                    return Err(
                        TexError::Custom("script (^ or _) with no base".into()).with_span(span)
                    );
                }
                Tok::OpenBrace => {
                    self.bump()?;
                    let body = self.parse_group_body(span)?;
                    atoms.push(body);
                }
                Tok::Word(c) => {
                    self.bump()?;
                    let end = self.span_end();
                    let node = self.word_node(c, Span { start: span.start, end })?;
                    self.attach(&mut atoms, node)?;
                }
                Tok::Space => {
                    self.bump()?;
                    if self.toks.text_mode {
                        Self::append_space(&mut atoms);
                    } else {
                        atoms.push(Node::Space(3.0));
                    }
                }
                Tok::Quote => {
                    self.bump()?;
                    self.attach_primes(&mut atoms, 1)?;
                }
                Tok::Dollar => {
                    self.bump()?;
                    if self.toks.text_mode {
                        let body = self.parse_inline_math()?;
                        self.attach(&mut atoms, body)?;
                    } else {
                        return Err(
                            TexError::Custom("'$' outside of text mode".into()).with_span(span)
                        );
                    }
                }
                Tok::CloseBrace => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::CloseBrace));
                }
                Tok::Amp => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::Amp));
                }
                Tok::RowBreak => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::RowBreak));
                }
                Tok::Cmd(name) => {
                    self.bump()?;
                    let end = self.span_end();
                    let full = Span { start: span.start, end };
                    match name.as_str() {
                        "over" => {
                            self.finish_infix(&mut atoms, infix.take())?;
                            infix = Some((FracKind::Over, full, core::mem::take(&mut atoms)));
                        }
                        "choose" => {
                            self.finish_infix(&mut atoms, infix.take())?;
                            infix = Some((FracKind::Binom, full, core::mem::take(&mut atoms)));
                        }
                        "atop" => {
                            self.finish_infix(&mut atoms, infix.take())?;
                            infix = Some((FracKind::Atop, full, core::mem::take(&mut atoms)));
                        }
                        "limits" => Self::apply_limits(&mut atoms, true)?,
                        "nolimits" => Self::apply_limits(&mut atoms, false)?,
                        "newline" | "cr" => {
                            self.finish_infix(&mut atoms, infix.take())?;
                            return Ok((atoms, Stopped::Break));
                        }
                        _ => {
                            if let Some(m) = self.macros.get(name.as_str()).cloned() {
                                if self.macro_depth >= MAX_MACRO_DEPTH {
                                    return Err(TexError::Custom(format!(
                                        "macro \\{name} exceeds the expansion depth limit"
                                    )));
                                }
                                let node = self.expand_macro(&m, full)?;
                                self.attach(&mut atoms, node)?;
                            } else {
                                let node = self.command(name.as_str(), full)?;
                                self.attach(&mut atoms, node)?;
                            }
                        }
                    }
                }
                Tok::End => {
                    self.finish_infix(&mut atoms, infix.take())?;
                    return Ok((atoms, Stopped::End));
                }
            }
        }
    }

    fn finish_infix(
        &mut self,
        atoms: &mut Vec<Node>,
        infix: Option<(FracKind, Span, Vec<Node>)>,
    ) -> Result<(), TexError> {
        // The infix's numerator was captured when `\over`/`\choose`/`\atop`
        // was seen; everything parsed since is the denominator.
        if let Some((kind, span, num)) = infix {
            let den = Box::new(Node::MathRow(core::mem::take(atoms), span));
            atoms.push(Node::Frac {
                num: Box::new(Node::MathRow(num, span)),
                den,
                kind,
                span,
            });
        }
        Ok(())
    }

    fn append_space(atoms: &mut Vec<Node>) {
        match atoms.last_mut() {
            Some(Node::TextRun { text, .. }) => text.push(' '),
            _ => atoms.push(Node::TextRun {
                text: " ".into(),
                style: LetterStyle::Upright,
                span: Span::at(0),
            }),
        }
    }

    fn attach_primes(&mut self, atoms: &mut Vec<Node>, n: usize) -> Result<(), TexError> {
        let extra = self.count_quotes();
        let primes: Vec<Node> = (0..n + extra)
            .map(|_| Node::Sym(lookup("\\prime").unwrap(), Span::at(0)))
            .collect();
        let sup = Some(Box::new(Node::MathRow(primes, Span::at(0))));
        self.attach_scripts_raw(atoms, sup, None)
    }

    fn count_quotes(&mut self) -> usize {
        let mut n = 0;
        while matches!(self.peek(), Ok(Some((Tok::Quote, _)))) {
            if self.bump().is_err() {
                break;
            }
            n += 1;
        }
        n
    }

    /// Group body until the matching `}` (the `{` was consumed). Returns a single node.
    fn parse_group_body(&mut self, span: Span) -> Result<Node, TexError> {
        let mut all: Vec<Node> = Vec::new();
        loop {
            let (atoms, stopped) = self.parse_atoms(Stops::CELLS)?;
            all.extend(atoms);
            match stopped {
                Stopped::CloseBrace => {
                    self.bump()?;
                    break;
                }
                Stopped::RowBreak | Stopped::Break | Stopped::Amp => {
                    self.bump()?;
                    continue;
                }
                _ => return Err(TexError::Unmatched('{')),
            }
        }
        Ok(Node::MathRow(all, span))
    }

    /// Parse a `{...}` group as a single node (the `{` is consumed here).
    fn parse_group_node(&mut self) -> Result<Node, TexError> {
        match self.peek()? {
            Some((Tok::OpenBrace, span)) => {
                self.bump()?;
                self.parse_group_body(span)
            }
            _ => Err(TexError::Custom("expected {".into())),
        }
    }

    /// TeX argument: a `{...}` group or a single atom.
    fn parse_arg_node(&mut self) -> Result<Node, TexError> {
        match self.peek()? {
            Some((Tok::OpenBrace, _)) => self.parse_group_node(),
            Some((Tok::Cmd(name), span)) => {
                self.bump()?;
                let end = self.span_end();
                let full = Span { start: span.start, end };
                self.command(name.as_str(), full)
            }
            Some((Tok::Word(c), span)) => {
                self.bump()?;
                let end = self.span_end();
                self.word_node(c, Span { start: span.start, end })
            }
            Some((tok, _)) => Err(TexError::Custom(format!("expected an argument, found {tok:?}"))),
            None => Err(TexError::Custom("expected an argument at end of input".into())),
        }
    }

    /// Consume a balanced `{...}` group, returning its inner source text and
    /// the full span.
    fn read_balanced_group_slice(&mut self) -> Result<(String, Span), TexError> {
        let (tok, open) = self.bump()?.ok_or_else(|| TexError::Custom("expected {".into()))?;
        if tok != Tok::OpenBrace {
            return Err(TexError::Custom("expected {".into()));
        }
        let mut depth = 1usize;
        let mut close = None;
        while let Some((tok, sp)) = self.bump()? {
            match tok {
                Tok::OpenBrace => depth += 1,
                Tok::CloseBrace => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(sp);
                        break;
                    }
                }
                Tok::End => break,
                _ => {}
            }
        }
        let close = close.ok_or(TexError::Unmatched('{'))?;
        Ok((
            self.src[open.end..close.start].to_string(),
            Span { start: open.start, end: close.end },
        ))
    }

    /// Read one macro argument as a raw source slice: a `{...}` group or a
    /// single token. Returns `(start, end)` byte offsets.
    fn read_macro_arg_slice(&mut self) -> Result<Option<(usize, usize)>, TexError> {
        match self.peek()? {
            Some((Tok::OpenBrace, _)) => {
                let (_, span) = self.read_balanced_group_slice()?;
                Ok(Some((span.start + 1, span.end - 1)))
            }
            Some((tok, span)) => {
                self.bump()?;
                match tok {
                    Tok::End => Ok(None),
                    _ => Ok(Some((span.start, span.end))),
                }
            }
            None => Ok(None),
        }
    }

    /// Expand a user macro: substitute `#1`..`#n` with the parsed argument
    /// slices and parse the substituted body as atoms.
    fn expand_macro(&mut self, m: &MacroDef, span: Span) -> Result<Node, TexError> {
        let mut args: Vec<String> = Vec::with_capacity(m.nargs);
        for _ in 0..m.nargs {
            match self.read_macro_arg_slice()? {
                Some((s, e)) => args.push(self.src[s..e].to_string()),
                None => {
                    return Err(TexError::Custom(
                        "macro called with too few arguments".into(),
                    ))
                }
            }
        }
        let mut expanded = m.body.clone();
        for (i, a) in args.iter().enumerate() {
            expanded = expanded.replace(&format!("#{}", i + 1), a);
        }
        let mode = if self.toks.text_mode { Mode::Text } else { Mode::Math };
        let mut inner = Parser::new(&expanded, mode);
        inner.macros = self.macros.clone();
        inner.macro_depth = self.macro_depth + 1;
        let (atoms, stopped) = inner.parse_atoms(Stops {
            amp: false,
            rowbreak: false,
            close: false,
            right: false,
            end: true,
            dollar: false,
            bracket: false,
        })?;
        match stopped {
            Stopped::End => {}
            _ => {
                return Err(TexError::Custom(format!(
                    "macro body ended with {stopped:?}"
                )))
            }
        }
        Ok(Node::MathRow(atoms, span))
    }

    /// Parse `\newcommand`/`\renewcommand`/`\def` and register the macro.
    fn define_macro(&mut self, renew: bool) -> Result<(), TexError> {
        let name = match self.peek()? {
            Some((Tok::OpenBrace, _)) => {
                let (n, _) = self.read_balanced_group_slice()?;
                n.trim_start_matches('\\').to_string()
            }
            Some((Tok::Cmd(n), _)) => {
                self.bump()?;
                n
            }
            _ => return Err(TexError::Custom("expected a macro name".into())),
        };
        if name.is_empty() {
            return Err(TexError::Custom("empty macro name".into()));
        }
        let nargs = if matches!(self.peek()?, Some((Tok::Word('['), _))) {
            self.bump()?;
            let mut s = String::new();
            while let Some((Tok::Word(c), _)) = self.peek()? {
                if c == ']' {
                    self.bump()?;
                    break;
                }
                s.push(c);
                self.bump()?;
            }
            s.parse::<usize>().unwrap_or(0).min(9)
        } else {
            0
        };
        let (body, _) = self.read_balanced_group_slice()?;
        if !renew && self.macros.contains_key(&name) {
            return Err(TexError::Custom(format!(
                "command \\{name} already defined; use \\renewcommand to redefine"
            )));
        }
        self.macros.insert(name, MacroDef { nargs, body });
        Ok(())
    }

    /// A delimiter argument given as a group, e.g. the first two arguments of
    /// `\genfrac{(}{)}{...}` (an empty group means `.`). Returns `None` for a
    /// group with no delimiter.
    fn parse_delim_group(&mut self) -> Result<Option<char>, TexError> {
        if !matches!(self.peek()?, Some((Tok::OpenBrace, _))) {
            return Err(TexError::Custom("expected { delimiter".into()));
        }
        self.bump()?;
        let ch = match self.peek()? {
            Some((Tok::CloseBrace, _)) => None,
            Some((Tok::Word(c), _)) => {
                self.bump()?;
                Some(c)
            }
            Some((Tok::Cmd(n), _)) => {
                self.bump()?;
                lookup(&n).map(|s| s.ch)
            }
            _ => return Err(TexError::Custom("expected a delimiter".into())),
        };
        match self.peek()? {
            Some((Tok::CloseBrace, _)) => {
                self.bump()?;
            }
            _ => return Err(TexError::Custom("expected } after delimiter".into())),
        }
        Ok(ch)
    }

    /// Delimiter argument of `\left`, `\right` and the `\big` family.
    fn parse_delim_char(&mut self) -> Result<Option<char>, TexError> {
        match self.peek()? {
            Some((Tok::Word(c), _)) => {
                self.bump()?;
                Ok(Some(c))
            }
            Some((Tok::Cmd(name), _)) => {
                self.bump()?;
                let sym = lookup(&name)
                    .ok_or_else(|| TexError::Custom(format!("unknown delimiter \\{name}")))?;
                Ok(Some(sym.ch))
            }
            _ => Err(TexError::Custom("expected a delimiter".into())),
        }
    }

    /// Append `node`, attaching following scripts if present.
    fn attach(&mut self, atoms: &mut Vec<Node>, node: Node) -> Result<(), TexError> {
        atoms.push(node);
        let has_scripts = matches!(
            self.peek()?,
            Some((Tok::Caret, _)) | Some((Tok::Underscore, _)) | Some((Tok::Quote, _))
        );
        if has_scripts {
            self.attach_scripts_raw(atoms, None, None)?;
        }
        Ok(())
    }

    /// `\limits` / `\nolimits`: set the limits flag on the last operator atom.
    fn apply_limits(atoms: &mut [Node], limits: bool) -> Result<(), TexError> {
        let idx = atoms
            .iter()
            .rposition(|n| matches!(n, Node::Sym(..) | Node::Op { .. }));
        match idx {
            Some(i) => match &atoms[i] {
                Node::Sym(s, span) => {
                    let mut s = *s;
                    s.limits = limits;
                    atoms[i] = Node::Sym(s, *span);
                }
                Node::Op { word, span, .. } => {
                    atoms[i] = Node::Op { word: word.clone(), limits, span: *span };
                }
                _ => {}
            },
            None => return Err(TexError::Custom("\\limits without an operator".into())),
        }
        Ok(())
    }

    /// Attach already-parsed or to-be-parsed scripts to the last atom.
    fn attach_scripts_raw(
        &mut self,
        atoms: &mut Vec<Node>,
        sup: Option<Box<Node>>,
        sub: Option<Box<Node>>,
    ) -> Result<(), TexError> {
        let base = match atoms.pop() {
            Some(b) => b,
            None => return Err(TexError::Custom("script with no base".into())),
        };
        let mut sup = sup;
        let mut sub = sub;
        loop {
            match self.peek()? {
                Some((Tok::Caret, _)) => {
                    self.bump()?;
                    if sup.is_some() {
                        return Err(TexError::Custom("double superscript".into()));
                    }
                    sup = Some(Box::new(self.parse_arg_node()?));
                }
                Some((Tok::Underscore, _)) => {
                    self.bump()?;
                    if sub.is_some() {
                        return Err(TexError::Custom("double subscript".into()));
                    }
                    sub = Some(Box::new(self.parse_arg_node()?));
                }
                Some((Tok::Quote, _)) => {
                    self.bump()?;
                    if sup.is_some() {
                        return Err(TexError::Custom("double superscript".into()));
                    }
                    let n = 1 + self.count_quotes();
                    let primes: Vec<Node> = (0..n)
                        .map(|_| Node::Sym(lookup("\\prime").unwrap(), Span::at(0)))
                        .collect();
                    sup = Some(Box::new(Node::MathRow(primes, Span::at(0))));
                }
                _ => break,
            }
        }
        atoms.push(Node::Scripts { base: Box::new(base), sup, sub, span: Span::at(0) });
        Ok(())
    }

    /// Inline `$...$` math in text mode.
    fn parse_inline_math(&mut self) -> Result<Node, TexError> {
        let mut atoms: Vec<Node> = Vec::new();
        let infix: Option<(FracKind, Span, Vec<Node>)> = None;
        self.toks.text_mode = false;
        // One `parse_atoms` run covers the whole inline group: `$` ends it,
        // EOF is an error, and any other stop is malformed.
        let (cell, stopped) = self.parse_atoms(Stops::INLINE_MATH)?;
        atoms.extend(cell);
        match stopped {
            Stopped::Dollar => {
                self.bump()?;
            }
            Stopped::End => {
                return Err(TexError::Custom("unterminated $...$ math".into()));
            }
            other => {
                return Err(TexError::Custom(format!(
                    "unexpected {other:?} inside $...$"
                )));
            }
        }
        self.toks.text_mode = true;
        self.finish_infix(&mut atoms, infix)?;
        Ok(Node::MathRow(atoms, Span::at(0)))
    }

    /// Handle a structural or symbol command.
    fn command(&mut self, name: &str, span: Span) -> Result<Node, TexError> {
        match name {
            "frac" => {
                let num = self.parse_arg_node()?;
                let den = self.parse_arg_node()?;
                Ok(Node::Frac { num: Box::new(num), den: Box::new(den), kind: FracKind::Frac, span })
            }
            "dfrac" => self.frac_like(FracKind::Dfrac),
            "tfrac" => self.frac_like(FracKind::Tfrac),
            "binom" => self.frac_like(FracKind::Binom),
            "dbinom" => self.frac_like(FracKind::Dbinom),
            "tbinom" => self.frac_like(FracKind::Tbinom),
            "sqrt" => {
                let index = if let Some((Tok::Word('['), _)) = self.peek()? {
                    self.bump()?;
                    let mut idx_atoms = Vec::new();
                    loop {
                        match self.peek()? {
                            Some((Tok::Word(']'), _)) => {
                                self.bump()?;
                                break;
                            }
                            None => {
                                return Err(TexError::Custom("unterminated sqrt index".into()))
                            }
                            _ => {
                                let (a, stopped) = self.parse_atoms(Stops::SQRT_INDEX)?;
                                idx_atoms.extend(a);
                                match stopped {
                                    Stopped::RowBreak => {
                                        self.bump()?;
                                    }
                                    // The `]` itself is the normal exit: the
                                    // outer loop peeks it and bumps it.
                                    Stopped::CloseBracket => {}
                                    // Anything else is malformed and would
                                    // otherwise loop forever.
                                    Stopped::CloseBrace | Stopped::Amp | Stopped::Right
                                    | Stopped::Break => {
                                        return Err(TexError::Custom(
                                            "unterminated sqrt index".into(),
                                        ))
                                    }
                                    Stopped::End | Stopped::Dollar => {
                                        return Err(TexError::Custom(
                                            "unterminated sqrt index".into(),
                                        ))
                                    }
                                }
                            }
                        }
                    }
                    Some(Box::new(Node::MathRow(idx_atoms, span)))
                } else {
                    None
                };
                let body = self.parse_arg_node()?;
                Ok(Node::Radical { body: Box::new(body), index, span })
            }
            "left" => {
                let left = self.parse_delim_char()?;
                let (body, stopped) = self.parse_atoms(Stops::LEFT_BODY)?;
                match stopped {
                    Stopped::Right => {
                        // The `\right` token is still in the lookahead; consume
                        // it before reading the right delimiter.
                        self.bump()?;
                        let right = self.parse_delim_char()?;
                        Ok(Node::Delim { left, right, body, span })
                    }
                    _ => Err(TexError::Custom("\\left without \\right".into())),
                }
            }
            "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "bigm" | "Bigl" | "Bigr"
            | "Bigm" | "biggl" | "biggr" | "biggm" | "Biggl" | "Biggr" | "Biggm" => {
                let size = match name.trim_end_matches(['l', 'r', 'm']) {
                    "big" => 1,
                    "Big" => 2,
                    "bigg" => 3,
                    "Bigg" => 4,
                    _ => 1,
                };
                let ch = self.parse_delim_char()?.unwrap_or('.');
                Ok(Node::SizedDelim { ch, size, span })
            }
            "hat" => self.accent(AccentKind::Hat),
            "widehat" => self.accent(AccentKind::WideHat),
            "tilde" => self.accent(AccentKind::Tilde),
            "widetilde" => self.accent(AccentKind::WideTilde),
            "dot" => self.accent(AccentKind::Dot),
            "ddot" => self.accent(AccentKind::Ddot),
            "bar" => self.accent(AccentKind::Bar),
            "vec" => self.accent(AccentKind::Vec),
            "mathring" => self.accent(AccentKind::Ring),
            "breve" => self.accent(AccentKind::Breve),
            "check" => self.accent(AccentKind::Check),
            "acute" => self.accent(AccentKind::Acute),
            "grave" => self.accent(AccentKind::Grave),
            "overline" => {
                let body = self.parse_arg_node()?;
                Ok(Node::Overline { body: Box::new(body), span })
            }
            "overbrace" | "underbrace" => {
                let under = name == "underbrace";
                let body = self.parse_arg_node()?;
                // The label is the following ^ or _ script (TeX: \limits).
                let label = match self.peek()? {
                    Some((Tok::Caret, _)) | Some((Tok::Underscore, _)) => {
                        self.bump()?;
                        Some(Box::new(self.parse_arg_node()?))
                    }
                    _ => None,
                };
                Ok(Node::OverBrace { body: Box::new(body), label, under, span })
            }
            "underline" => {
                let body = self.parse_arg_node()?;
                Ok(Node::Underline { body: Box::new(body), span })
            }
            "substack" => {
                match self.peek()? {
                    Some((Tok::OpenBrace, _)) => {
                        self.bump()?;
                    }
                    _ => return Err(TexError::Custom("expected { after \\substack".into())),
                }
                let mut rows = Vec::new();
                loop {
                    let (row, stopped) =
                        self.parse_row(Stops { close: true, ..Stops::ENV_CELLS })?;
                    rows.push(row);
                    match stopped {
                        Stopped::RowBreak | Stopped::Break => {
                            self.bump()?;
                            continue;
                        }
                        Stopped::CloseBrace => {
                            self.bump()?;
                            break;
                        }
                        _ => break,
                    }
                }
                Ok(Node::Env { kind: EnvKind::Stack, rows, span })
            }
            "begin" => {
                let env_name = self.read_env_name()?;
                let kind = match env_name.as_str() {
                    "matrix" => EnvKind::Matrix,
                    "pmatrix" => EnvKind::PMatrix,
                    "bmatrix" => EnvKind::BMatrix,
                    "Bmatrix" => EnvKind::BraceMatrix,
                    "cases" => EnvKind::Cases,
                    "aligned" | "align" | "align*" | "gathered" | "equation" | "equation*" => {
                        EnvKind::Aligned
                    }
                    "array" => {
                        let spec = self.read_array_spec()?;
                        EnvKind::Array(spec)
                    }
                    other => {
                        return Err(TexError::Custom(format!(
                            "environment '{other}' is not supported"
                        )))
                    }
                };
                let rows = self.parse_env_rows()?;
                self.expect_env_end(&env_name)?;
                Ok(Node::Env { kind, rows, span })
            }
            "newcommand" => {
                self.define_macro(false)?;
                Ok(Node::Space(0.0))
            }
            "renewcommand" | "providecommand" => {
                self.define_macro(true)?;
                Ok(Node::Space(0.0))
            }
            "def" => {
                let name = match self.peek()? {
                    Some((Tok::Cmd(n), _)) => {
                        self.bump()?;
                        n
                    }
                    _ => return Err(TexError::Custom("expected \\name after \\def".into())),
                };
                let mut nargs = 0usize;
                while matches!(self.peek()?, Some((Tok::Word('#'), _))) {
                    self.bump()?;
                    match self.peek()? {
                        Some((Tok::Word(c), _)) if c.is_ascii_digit() => {
                            self.bump()?;
                            nargs += 1;
                        }
                        _ => break,
                    }
                }
                let (body, _) = self.read_balanced_group_slice()?;
                self.macros.insert(name, MacroDef { nargs, body });
                Ok(Node::Space(0.0))
            }
            "tag" => {
                let content = self.parse_arg_node()?;
                Ok(Node::FontWrap { style: LetterStyle::Upright, body: Box::new(content), span })
            }
            "boxed" => {
                let body = self.parse_arg_node()?;
                Ok(Node::Boxed { body: Box::new(body), span })
            }
            "genfrac" => {
                let ld = self.parse_delim_group()?;
                let rd = self.parse_delim_group()?;
                let _thickness = self.parse_arg_node()?;
                let _style = self.parse_arg_node()?;
                let num = self.parse_arg_node()?;
                let den = self.parse_arg_node()?;
                let frac = Node::Frac {
                    num: Box::new(num),
                    den: Box::new(den),
                    kind: FracKind::Frac,
                    span,
                };
                if ld.is_some() || rd.is_some() {
                    Ok(Node::Delim { left: ld, right: rd, body: vec![frac], span })
                } else {
                    Ok(frac)
                }
            }
            "displaystyle" => self.style_cmd(0),
            "textstyle" => self.style_cmd(1),
            "scriptstyle" => self.style_cmd(2),
            "scriptscriptstyle" => self.style_cmd(3),
            "mathbf" => self.font_wrap(LetterStyle::Bold),
            "boldsymbol" => self.font_wrap(LetterStyle::BoldItalic),
            "mathit" => self.font_wrap(LetterStyle::Italic),
            "mathrm" => self.font_wrap(LetterStyle::Upright),
            "mathsf" => self.font_wrap(LetterStyle::Sans),
            "mathbb" => self.font_wrap(LetterStyle::Bb),
            "mathcal" => self.font_wrap(LetterStyle::Cal),
            "text" => self.text_run(LetterStyle::Upright),
            "textbf" => self.text_run(LetterStyle::Bold),
            "textit" => self.text_run(LetterStyle::Italic),
            "quad" => Ok(Node::Space(18.0)),
            "qquad" => Ok(Node::Space(36.0)),
            "," => Ok(Node::Space(3.0)),
            ":" => Ok(Node::Space(4.0)),
            ";" => Ok(Node::Space(5.0)),
            "!" => Ok(Node::Space(-3.0)),
            "\\" | " " => Ok(Node::Space(6.0)),
            _ => {
                if let Some(sym) = lookup(name) {
                    Ok(Node::Sym(sym, span))
                } else if let Some(op) = lookup_word_op(name) {
                    Ok(Node::Op { word: op.text.to_string(), limits: op.limits, span })
                } else {
                    Err(TexError::UnknownCommand(name.to_string()))
                }
            }
        }
    }

    fn frac_like(&mut self, kind: FracKind) -> Result<Node, TexError> {
        let num = self.parse_arg_node()?;
        let den = self.parse_arg_node()?;
        Ok(Node::Frac { num: Box::new(num), den: Box::new(den), kind, span: Span::at(0) })
    }

    fn accent(&mut self, kind: AccentKind) -> Result<Node, TexError> {
        let body = self.parse_arg_node()?;
        Ok(Node::Accent { kind, body: Box::new(body), span: Span::at(0) })
    }

    fn style_cmd(&mut self, level: usize) -> Result<Node, TexError> {
        let body = self.parse_arg_node()?;
        Ok(Node::StyleCmd { level, body: Box::new(body), span: Span::at(0) })
    }

    fn font_wrap(&mut self, style: LetterStyle) -> Result<Node, TexError> {
        let body = self.parse_arg_node()?;
        Ok(Node::FontWrap { style, body: Box::new(body), span: Span::at(0) })
    }

    /// Capture raw text (with spaces) up to the matching `}` for `\text{}`-like args.
    fn capture_raw(&mut self) -> Result<String, TexError> {
        match self.peek()? {
            Some((Tok::OpenBrace, _)) => {
                self.bump()?;
            }
            _ => return Err(TexError::Custom("expected { after text command".into())),
        }
        let mut depth = 1usize;
        let mut out = String::new();
        loop {
            let rest = self.src.get(self.toks.pos()..).ok_or(TexError::Unmatched('{'))?;
            if rest.is_empty() {
                return Err(TexError::Unmatched('{'));
            }
            let c = rest.chars().next().unwrap();
            match c {
            '\\' => {
                let mut it = rest.char_indices();
                it.next();
                    if let Some((i1, c1)) = it.next() {
                        out.push(c1);
                        self.toks.set_pos(self.toks.pos() + i1 + c1.len_utf8());
                    } else {
                        return Err(TexError::Unmatched('{'));
                    }
                }
                '{' => {
                    depth += 1;
                    self.toks.set_pos(self.toks.pos() + 1);
                    out.push(c);
                }
                '}' => {
                    depth -= 1;
                    self.toks.set_pos(self.toks.pos() + 1);
                    if depth == 0 {
                        break;
                    }
                    out.push(c);
                }
                _ => {
                    self.toks.set_pos(self.toks.pos() + c.len_utf8());
                    out.push(c);
                }
            }
        }
        Ok(out)
    }

    fn text_run(&mut self, style: LetterStyle) -> Result<Node, TexError> {
        let text = self.capture_raw()?;
        Ok(Node::TextRun { text, style, span: Span::at(0) })
    }

    fn read_env_name(&mut self) -> Result<String, TexError> {
        match self.peek()? {
            Some((Tok::OpenBrace, _)) => {
                self.bump()?;
            }
            _ => return Err(TexError::Custom("expected { after \\begin".into())),
        }
        let mut name = String::new();
        loop {
            match self.peek()? {
                Some((Tok::Word(c), _)) => {
                    self.bump()?;
                    name.push(c);
                }
                Some((Tok::CloseBrace, _)) => {
                    self.bump()?;
                    break;
                }
                _ => return Err(TexError::Custom("unterminated environment name".into())),
            }
        }
        Ok(name)
    }

    fn read_array_spec(&mut self) -> Result<Vec<Align>, TexError> {
        match self.peek()? {
            Some((Tok::OpenBrace, _)) => {
                self.bump()?;
            }
            _ => return Err(TexError::Custom("expected column spec for array".into())),
        }
        let mut cols = Vec::new();
        loop {
            match self.peek()? {
                Some((Tok::Word(c), _)) => {
                    self.bump()?;
                    match c {
                        'c' => cols.push(Align::C),
                        'l' => cols.push(Align::L),
                        'r' => cols.push(Align::R),
                        _ => {}
                    }
                }
                Some((Tok::CloseBrace, _)) => {
                    self.bump()?;
                    break;
                }
                _ => break,
            }
        }
        if cols.is_empty() {
            cols.push(Align::C);
        }
        Ok(cols)
    }

    /// One row: cells separated by `&`.
    fn parse_row(&mut self, stops: Stops) -> Result<(Vec<Vec<Node>>, Stopped), TexError> {
        let mut cells = Vec::new();
        let stopped = loop {
            let (cell, stopped) = self.parse_atoms(stops)?;
            cells.push(cell);
            match stopped {
                Stopped::Amp => {
                    self.bump()?;
                }
                _ => break stopped,
            }
        };
        Ok((cells, stopped))
    }

    /// Environment rows until `\end` (the `\end` token stays in the lookahead).
    fn parse_env_rows(&mut self) -> Result<Vec<Vec<Vec<Node>>>, TexError> {
        let mut rows = Vec::new();
        loop {
            let (row, stopped) = self.parse_row(Stops::ENV_CELLS)?;
            rows.push(row);
            match stopped {
                Stopped::RowBreak | Stopped::Break => {
                    self.bump()?;
                    continue;
                }
                Stopped::End => break,
                _ => break,
            }
        }
        Ok(rows)
    }

    fn expect_env_end(&mut self, env_name: &str) -> Result<(), TexError> {
        match self.bump()? {
            Some((Tok::Cmd(name), _)) if name == "end" => {
                let got = self.read_env_name()?;
                if got != env_name {
                    return Err(TexError::Custom(format!(
                        "\\begin{{{env_name}}} closed by \\end{{{got}}}"
                    )));
                }
                Ok(())
            }
            _ => Err(TexError::Custom(format!(
                "environment {env_name} is not closed with \\end"
            ))),
        }
    }
}

impl TexError {
    fn with_span(self, _span: Span) -> Self {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_math(src: &str) -> Document {
        parse(src, Mode::Math).unwrap_or_else(|e| panic!("parse failed: {e}"))
    }

    #[test]
    fn parses_plain_atoms() {
        let doc = parse_math("x + 1");
        assert_eq!(doc.rows.len(), 1);
        assert_eq!(doc.rows[0].len(), 1);
        let atoms = &doc.rows[0][0];
        assert_eq!(atoms.len(), 3);
        assert!(matches!(atoms[0], Node::Letter { ch: 'x', .. }));
        assert!(matches!(atoms[1], Node::Sym(s, _) if s.class == crate::font::Class::Bin));
    }

    #[test]
    fn parses_scripts() {
        let doc = parse_math("x^{2}_i + a'");
        let atoms = &doc.rows[0][0];
        assert!(matches!(&atoms[0], Node::Scripts { base, sup: Some(_), sub: Some(_), .. }
            if matches!(**base, Node::Letter { ch: 'x', .. })));
        let Node::Scripts { sup: Some(sup), .. } = &atoms[2] else {
            panic!("prime should be a superscript");
        };
        assert!(matches!(&**sup, Node::MathRow(v, _) if v.len() == 1));
    }

    #[test]
    fn parses_frac_and_radical() {
        let doc = parse_math(r"\frac{a}{b} + \sqrt{x}");
        let atoms = &doc.rows[0][0];
        assert!(matches!(&atoms[0], Node::Frac { kind: FracKind::Frac, .. }));
        assert!(matches!(&atoms[2], Node::Radical { index: None, .. }));
    }

    #[test]
    fn parses_left_right() {
        let doc = parse_math(r"\left(\frac{1}{2}\right)");
        let atoms = &doc.rows[0][0];
        let Node::Delim { left: Some('('), right: Some(')'), body, .. } = &atoms[0] else {
            panic!("expected delim");
        };
        assert_eq!(body.len(), 1);
        assert!(matches!(&body[0], Node::Frac { .. }));
    }

    #[test]
    fn parses_matrix_env() {
        let doc = parse_math(r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}");
        let atoms = &doc.rows[0][0];
        assert!(matches!(&atoms[0], Node::Env { kind: EnvKind::PMatrix, .. }));
        let Node::Env { rows, .. } = &atoms[0] else { panic!() };
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].len(), 2);
        assert_eq!(rows[1].len(), 2);
    }

    #[test]
    fn parses_infix_over() {
        let doc = parse_math("a + b \\over c");
        let atoms = &doc.rows[0][0];
        let Node::Frac { num, kind: FracKind::Over, .. } = &atoms[0] else {
            panic!("expected over fraction");
        };
        assert!(matches!(&**num, Node::MathRow(v, _) if v.len() == 3));
    }

    #[test]
    fn parses_text_mode_with_inline_math() {
        let doc = parse("Euler's $e^{i\\pi}$ id", Mode::Text).unwrap();
        let cell = &doc.rows[0][0];
        assert!(cell.iter().any(|n| matches!(n, Node::TextRun { .. })));
        assert!(cell.iter().any(|n| matches!(n, Node::MathRow(..))));
    }

    #[test]
    fn rejects_double_scripts() {
        assert!(parse("x^1^2", Mode::Math).is_err());
        assert!(parse("x_1_2", Mode::Math).is_err());
    }

    #[test]
    fn unknown_command_errors() {
        assert!(matches!(
            parse("\\nosuchthing", Mode::Math),
            Err(TexError::UnknownCommand(_))
        ));
    }

    #[test]
    fn word_ops_parse() {
        let doc = parse_math(r"\lim_{x \to 0} \frac{\sin x}{x}");
        let atoms = &doc.rows[0][0];
        let Node::Scripts { base, .. } = &atoms[0] else {
            panic!("expected scripts on the operator");
        };
        assert!(matches!(&**base, Node::Op { word, limits: true, .. } if word == "lim"));
    }

    #[test]
    fn substack_rows_parse() {
        let doc = parse_math(r"\sum\substack{a \\ b}");
        let atoms = &doc.rows[0][0];
        let Node::Env { kind: EnvKind::Stack, rows, .. } = &atoms[1] else {
            panic!("expected substack");
        };
        assert_eq!(rows.len(), 2);
    }
}
