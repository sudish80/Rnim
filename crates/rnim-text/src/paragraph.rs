//! `Paragraph`: multiple lines with alignment, and word wrapping
//! (`manim.mobject.text.Paragraph` subset; Manim's `Paragraph` takes one string
//! per line, so wrapping is an rnim convenience on top).

use crate::text::{Text, TextOptions};
use rnim_core::constants::UP;
use rnim_core::Vec3;
use rnim_mobject::Mobject;

/// Horizontal alignment of [`Paragraph`] lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    /// Align all lines at their left edges.
    Left,
    /// Align all lines at their right edges.
    Right,
    /// Center every line.
    Center,
}

/// Options for [`Paragraph`].
#[derive(Clone, Debug)]
pub struct ParagraphOptions {
    /// Base text options for every line.
    pub text: TextOptions,
    /// Line alignment (default `Left`).
    pub alignment: Alignment,
    /// Extra vertical gap as a fraction of the previous line's height
    /// (`-1` = auto: `DEFAULT_LINE_SPACING_SCALE`).
    pub line_spacing: f64,
}

impl Default for ParagraphOptions {
    fn default() -> Self {
        ParagraphOptions {
            text: TextOptions::default(),
            alignment: Alignment::Left,
            line_spacing: -1.0,
        }
    }
}

/// `Paragraph`: `Text` lines stacked vertically with alignment.
pub struct Paragraph;

impl Paragraph {
    /// Build a paragraph from `lines` (each a full line).
    pub fn new(lines: &[&str], opts: &ParagraphOptions) -> Mobject {
        let mut mobs: Vec<Mobject> = lines
            .iter()
            .map(|l| Text::new(l, &opts.text))
            .collect();
        if mobs.is_empty() {
            return Mobject::group(Vec::new());
        }
        let spacing = if opts.line_spacing < 0.0 {
            crate::text::DEFAULT_LINE_SPACING_SCALE
        } else {
            opts.line_spacing
        };
        let mut y = 0.0f64;
        for m in &mut mobs {
            *m = std::mem::replace(m, Mobject::empty()).move_to_aligned(Vec3::new(0.0, y, 0.0), UP);
            y -= m.get_height() * (1.0 + spacing);
        }
        let width = mobs.iter().map(|m| m.get_width()).fold(0.0, f64::max);
        if width > 0.0 {
            for m in &mut mobs {
                let dx = match opts.alignment {
                    Alignment::Left => -width / 2.0 - m.get_left().x,
                    Alignment::Right => width / 2.0 - m.get_right().x,
                    Alignment::Center => 0.0,
                };
                *m = std::mem::replace(m, Mobject::empty()).shift(Vec3::new(dx, 0.0, 0.0));
            }
        }
        Mobject::group(mobs)
    }

    /// Wrap `text` to `width` scene units (measured with the shaped `Text`
    /// metrics) and return the lines.
    pub fn wrap_text(text: &str, width: f64, opts: &TextOptions) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current = String::new();
        for word in text.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if current.is_empty() || Text::new(&candidate, opts).get_width() <= width {
                current = candidate;
            } else {
                lines.push(std::mem::take(&mut current));
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        lines
    }

    /// Wrap `text` to `width` and build a [`Paragraph`] from the result.
    pub fn wrapped(text: &str, width: f64, opts: &ParagraphOptions) -> Mobject {
        let lines = Self::wrap_text(text, width, &opts.text);
        let refs: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
        Self::new(&refs, opts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_stack_downward() {
        let p = Paragraph::new(&["one", "two"], &ParagraphOptions::default());
        let children = p.tree.children(p.root);
        assert_eq!(children.len(), 2);
        let y0 = p.tree.get_center(children[0]).y;
        let y1 = p.tree.get_center(children[1]).y;
        assert!(y0 > y1, "second line below first: {y0} vs {y1}");
    }

    #[test]
    fn alignment_left_shares_edge() {
        let opts = ParagraphOptions { alignment: Alignment::Left, ..Default::default() };
        let p = Paragraph::new(&["short", "a much longer line here"], &opts);
        let children = p.tree.children(p.root);
        let left0 = p.tree.get_edge_center(children[0], Vec3::new(-1.0, 0.0, 0.0)).x;
        let left1 = p.tree.get_edge_center(children[1], Vec3::new(-1.0, 0.0, 0.0)).x;
        assert!((left0 - left1).abs() < 1e-6, "left edges align: {left0} vs {left1}");
    }

    #[test]
    fn wrap_produces_fitting_lines() {
        let text = "the quick brown fox jumps over the lazy dog";
        let opts = TextOptions::default();
        let lines = Paragraph::wrap_text(text, 3.0, &opts);
        assert!(lines.len() >= 3, "long text wraps: {}", lines.len());
        for l in &lines {
            assert!(
                Text::new(l, &opts).get_width() <= 3.0 + 1e-6,
                "line fits: {l:?}"
            );
        }
        let joined = lines.join(" ");
        assert_eq!(joined.split_whitespace().count(), text.split_whitespace().count(), "no words lost");
    }

    #[test]
    fn wrapped_builds_paragraph() {
        let p = Paragraph::wrapped("aa bb cc dd ee ff", 1.5, &ParagraphOptions::default());
        assert!(p.tree.children(p.root).len() >= 2);
    }
}
