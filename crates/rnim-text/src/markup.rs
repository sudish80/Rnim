//! `MarkupText`: a subset of Pango markup translated to `TextOptions` ranges
//! (`manim.mobject.text.MarkupText`).
//!
//! Supported tags: `<b>`, `<i>`, `<span foreground="#rrggbb">` (and their
//! closing forms). Unknown tags are skipped; unclosed tags apply to the rest of
//! the text.

use crate::font::{Slant, Weight};
use crate::text::{Range, Text, TextOptions};
use rnim_core::color::ManimColor;
use rnim_mobject::Mobject;

/// Active style during markup parsing.
#[derive(Clone, Debug, Default)]
struct Style {
    bold: bool,
    italic: bool,
    color: Option<ManimColor>,
}

/// Parse `markup` into plain text and style runs over byte ranges of it.
fn parse_markup(markup: &str) -> (String, Vec<(Range, Style)>) {
    let mut plain = String::new();
    let mut runs: Vec<(Range, Style)> = Vec::new();
    let mut style = Style::default();
    let mut stack: Vec<Style> = Vec::new();
    let mut buf = String::new();

    let mut i = 0usize;
    let bytes = markup.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(rel) = markup[i..].find('>') {
                if !buf.is_empty() {
                    let start = plain.len();
                    plain.push_str(&buf);
                    runs.push((Range { start, end: plain.len() }, style.clone()));
                    buf.clear();
                }
                let tag = &markup[i + 1..i + rel];
                let closing = tag.starts_with('/');
                let name = if closing { &tag[1..] } else { tag };
                let name = name.split_whitespace().next().unwrap_or("");
                match (closing, name) {
                    (false, "b") => {
                        stack.push(style.clone());
                        style.bold = true;
                    }
                    (true, "b") => {
                        style = stack.pop().unwrap_or(style);
                    }
                    (false, "i") => {
                        stack.push(style.clone());
                        style.italic = true;
                    }
                    (true, "i") => {
                        style = stack.pop().unwrap_or(style);
                    }
                    (false, "span") => {
                        stack.push(style.clone());
                        style.color = parse_foreground(tag);
                    }
                    (true, "span") => {
                        style = stack.pop().unwrap_or(style);
                    }
                    _ => {}
                }
                i += rel + 1;
            } else {
                buf.push('<');
                i += 1;
            }
        } else {
            let ch = markup[i..].chars().next().unwrap();
            buf.push(ch);
            i += ch.len_utf8();
        }
    }
    if !buf.is_empty() {
        let start = plain.len();
        plain.push_str(&buf);
        runs.push((Range { start, end: plain.len() }, style));
    }
    (plain, runs)
}

/// Extract `foreground="#rrggbb"` from a `<span ...>` tag.
fn parse_foreground(tag: &str) -> Option<ManimColor> {
    for part in tag.split_whitespace() {
        if let Some(rest) = part.strip_prefix("foreground=") {
            let v = rest.trim_matches('"').trim_matches('\'');
            let v = v.strip_prefix('#').unwrap_or(v);
            if let Ok(c) = ManimColor::from_hex(v) {
                return Some(c);
            }
        }
    }
    None
}

/// `MarkupText`: like [`Text`], with `<b>`/`<i>`/`<span foreground=...>`
/// markup (Manim's `MarkupText`, subset).
pub struct MarkupText;

impl MarkupText {
    /// Build a text mobject from `markup`.
    pub fn new(markup: &str, opts: &TextOptions) -> Mobject {
        let (plain, runs) = parse_markup(markup);
        let mut o = opts.clone();
        for (r, st) in runs {
            if st.bold {
                o.t2w.push((r, Weight::Bold));
            }
            if st.italic {
                o.t2s.push((r, Slant::Italic));
            }
            if let Some(c) = st.color {
                o.t2c.push((r, c));
            }
        }
        Text::new(&plain, &o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_and_runs() {
        let (plain, runs) = parse_markup("<b>Hello</b> <span foreground=\"#ff0000\">red</span>");
        assert_eq!(plain, "Hello red");
        let bold = runs.iter().find(|(r, s)| s.bold && r.start == 0).expect("bold run");
        assert_eq!(bold.0.end, 5, "bold covers Hello");
        let red = runs.iter().find(|(_, s)| s.color.is_some()).expect("color run");
        assert_eq!(&plain[red.0.start..red.0.end], "red");
        assert_eq!(red.1.color, Some(ManimColor::from_hex("ff0000").unwrap()));
    }

    #[test]
    fn nested_and_unclosed_tags() {
        let (plain, runs) = parse_markup("<b><i>both</i></b>tail");
        assert_eq!(plain, "bothtail");
        let both = runs.iter().find(|(_, s)| s.bold && s.italic).expect("nested run");
        assert_eq!(&plain[both.0.start..both.0.end], "both");
        assert!(runs.iter().any(|(_, s)| !s.bold && !s.italic), "tail is plain");
        let (plain2, runs2) = parse_markup("<b>unclosed");
        assert_eq!(plain2, "unclosed");
        assert!(runs2.iter().all(|(_, s)| s.bold), "unclosed bold applies to end");
    }

    #[test]
    fn unknown_tags_are_skipped() {
        let (plain, _) = parse_markup("<u>under</u> plain");
        assert_eq!(plain, "under plain");
        let (plain2, _) = parse_markup("</span> stray </b> close");
        assert_eq!(plain2, " stray  close");
    }

    #[test]
    fn builds_text_with_styles() {
        let t = MarkupText::new(
            "<span foreground=\"#ff0000\">red</span> plain",
            &TextOptions::default(),
        );
        let children = t.tree.children(t.root);
        assert!(!children.is_empty(), "glyphs exist");
        let has_red = t.tree.family(t.root).iter().any(|&id| {
            let c = t.tree.node(id).style.fill[0];
            (c.r - 1.0).abs() < 1e-6 && (c.g - 0.0).abs() < 1e-6
        });
        assert!(has_red, "some glyph is red");
    }
}
