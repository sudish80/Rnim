//! TeX tokenizer: byte spans and the token stream the parser consumes.

/// Errors raised while parsing TeX.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum TexError {
    /// A control sequence that the engine does not know.
    #[error("unknown control sequence: \\{0}")]
    UnknownCommand(String),
    /// The bundled faces have no glyph for a character.
    #[error("missing glyph '{1}' (for \\{0})")]
    MissingGlyph(String, char),
    /// A character that cannot appear in this position.
    #[error("unexpected character '{0}'")]
    UnexpectedChar(char),
    /// An unmatched `{`, `}` or `\left`/`\right`.
    #[error("unmatched '{0}'")]
    Unmatched(char),
    /// Anything else.
    #[error("{0}")]
    Custom(String),
}

/// Source span (byte offsets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// First byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
}

impl Span {
    /// The empty span at `start`.
    pub fn at(start: usize) -> Self {
        Span { start, end: start }
    }
}

/// A token of the TeX stream (math or text mode).
#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    /// A plain character.
    Word(char),
    /// A control sequence (`\alpha`, `\,`, `\left`, ...) with its name.
    Cmd(String),
    /// `{`.
    OpenBrace,
    /// `}`.
    CloseBrace,
    /// `^`.
    Caret,
    /// `_`.
    Underscore,
    /// `&` (cell break).
    Amp,
    /// `\\` (row break).
    RowBreak,
    /// A significant space (text mode, or `~` in math mode).
    Space,
    /// `'` or `` ` `` (primes in math mode).
    Quote,
    /// `$` (text-mode math switch).
    Dollar,
    /// End of input.
    End,
}

/// Tokenizer over a string.
pub struct Tokenizer<'a> {
    src: &'a str,
    /// Byte offset into `src`.
    pos: usize,
    /// Whether spaces produce [`Tok::Space`] tokens (text mode).
    pub text_mode: bool,
}

impl<'a> Tokenizer<'a> {
    /// Start tokenizing at `pos` (byte offset).
    pub fn new(src: &'a str, pos: usize, text_mode: bool) -> Self {
        Tokenizer { src, pos, text_mode }
    }

    /// Current byte offset.
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// Set the byte offset (used by the parser's text-command scanner).
    pub(crate) fn set_pos(&mut self, pos: usize) {
        self.pos = pos;
    }

    /// Skip `%` comments and, in math mode, spaces.
    fn skip_trivia(&mut self) {
        while let Some(rest) = self.src.get(self.pos..) {
            if rest.starts_with('%') {
                match rest.find('\n') {
                    Some(i) => self.pos += i + 1,
                    None => self.pos = self.src.len(),
                }
            } else if !self.text_mode && rest.starts_with(' ') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    /// Next token, or `None` at end of input.
    #[allow(clippy::should_implement_trait)] // inherent tokenizer iterator
    pub fn next(&mut self) -> Option<(Tok, Span)> {
        self.skip_trivia();
        let start = self.pos;
        let rest = self.src.get(start..)?;
        let mut chars = rest.char_indices();
        let (_, c) = chars.next()?;
        match c {
            '\\' => {
                self.pos += c.len_utf8();
                let rest = self.src.get(self.pos..)?;
                match rest.chars().next() {
                    // `\\` row break.
                    Some('\\') => {
                        self.pos += 1;
                        Some((Tok::RowBreak, Span { start, end: self.pos }))
                    }
                    None => None,
                    _ => {
                        let mut name = String::new();
                        match rest.chars().next() {
                            // Single non-letter command: \, \: \; \! \{ \% ...
                            Some(nc) if !nc.is_ascii_alphabetic() => {
                                name.push(nc);
                                self.pos += nc.len_utf8();
                            }
                            Some(_) => {
                                for nc in rest.chars() {
                                    if nc.is_ascii_alphabetic() {
                                        name.push(nc);
                                        self.pos += nc.len_utf8();
                                    } else {
                                        break;
                                    }
                                }
                            }
                            None => return None,
                        }
                        Some((Tok::Cmd(name), Span { start, end: self.pos }))
                    }
                }
            }
            '{' => {
                self.pos += 1;
                Some((Tok::OpenBrace, Span { start, end: self.pos }))
            }
            '}' => {
                self.pos += 1;
                Some((Tok::CloseBrace, Span { start, end: self.pos }))
            }
            '^' => {
                self.pos += 1;
                Some((Tok::Caret, Span { start, end: self.pos }))
            }
            '_' => {
                self.pos += 1;
                Some((Tok::Underscore, Span { start, end: self.pos }))
            }
            '&' => {
                self.pos += 1;
                Some((Tok::Amp, Span { start, end: self.pos }))
            }
            '~' => {
                self.pos += 1;
                Some((Tok::Space, Span { start, end: self.pos }))
            }
            '\'' | '`' => {
                self.pos += 1;
                Some((Tok::Quote, Span { start, end: self.pos }))
            }
            '$' => {
                self.pos += 1;
                Some((Tok::Dollar, Span { start, end: self.pos }))
            }
            ' ' if self.text_mode => {
                self.pos += 1;
                Some((Tok::Space, Span { start, end: self.pos }))
            }
            _ => {
                self.pos += c.len_utf8();
                Some((Tok::Word(c), Span { start, end: self.pos }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Tok> {
        let mut t = Tokenizer::new(src, 0, false);
        let mut out = Vec::new();
        while let Some((tok, _)) = t.next() {
            out.push(tok);
        }
        out
    }

    #[test]
    fn tokenizes_control_sequences_and_structure() {
        assert_eq!(
            toks(r"\alpha + 1"),
            vec![
                Tok::Cmd("alpha".into()),
                Tok::Word('+'),
                Tok::Word('1'),
            ]
        );
        assert_eq!(
            toks("x^{2}"),
            vec![Tok::Word('x'), Tok::Caret, Tok::OpenBrace, Tok::Word('2'), Tok::CloseBrace]
        );
        assert_eq!(toks(r"a\\b"), vec![Tok::Word('a'), Tok::RowBreak, Tok::Word('b')]);
    }

    #[test]
    fn math_mode_skips_spaces_and_comments() {
        assert_eq!(toks("a  % note\nb"), vec![Tok::Word('a'), Tok::Word('b')]);
        assert_eq!(toks("a ~ b"), vec![Tok::Word('a'), Tok::Space, Tok::Word('b')]);
    }

    #[test]
    fn text_mode_keeps_spaces() {
        let mut t = Tokenizer::new("a b", 0, true);
        assert_eq!(t.next().map(|(t, _)| t), Some(Tok::Word('a')));
        assert_eq!(t.next().map(|(t, _)| t), Some(Tok::Space));
        assert_eq!(t.next().map(|(t, _)| t), Some(Tok::Word('b')));
    }

    #[test]
    fn single_char_commands() {
        assert_eq!(toks(r"\,x\{"), vec![
            Tok::Cmd(",".into()),
            Tok::Word('x'),
            Tok::Cmd("{".into()),
        ]);
    }
}
