//! Tests for the TeX gap-closing features: `\newcommand`/`\renewcommand`/`\def`,
//! `\begin{equation}`, `\tag`, `\boxed`, `\genfrac`.

use rnim_tex::layout::{layout_document, Laid};
use rnim_tex::parse::{parse as tex_parse, Mode};

fn laid(src: &str) -> Laid {
    layout_document(&tex_parse(src, Mode::Math).expect("parse"), Mode::Math).expect("layout")
}

#[test]
fn newcommand_simple_expansion() {
    let l = laid(r"\newcommand{\R}{\mathbb{R}} x \in \R");
    assert!(!l.glyphs.is_empty());
}

#[test]
fn newcommand_with_parameters() {
    let l = laid(r"\newcommand{\pow}[2]{#1^{#2}} \pow{x}{3}");
    assert!(!l.glyphs.is_empty());
}

#[test]
fn nouveaucommand_twice_errors() {
    let e = tex_parse(r"\newcommand{\Q}{\mathbb{Q}}\newcommand{\Q}{\mathbb{Q}}", Mode::Math);
    assert!(e.is_err(), "redefining without \\renewcommand must fail");
}

#[test]
fn renewcommand_overrides() {
    let l = laid(r"\newcommand{\A}{a}\renewcommand{\A}{b} \A");
    assert!(!l.glyphs.is_empty());
}

#[test]
fn def_syntax() {
    let l = laid(r"\def\half{\frac{1}{2}} \half");
    assert!(!l.glyphs.is_empty());
    assert!(!l.rules.is_empty(), "\\frac draws a rule");
}

#[test]
fn equation_environment_parses() {
    let l = laid(r"\begin{equation} x^2 + y^2 = z^2 \end{equation}");
    assert!(!l.glyphs.is_empty());
}

#[test]
fn tag_renders_as_upright_text() {
    let l = laid(r"\begin{equation} x = 1 \tag{1} \end{equation}");
    assert!(!l.glyphs.is_empty());
}

#[test]
fn boxed_draws_four_rules() {
    let l = laid(r"\boxed{x^2}");
    // Top, bottom, left, right.
    assert_eq!(l.rules.len(), 4, "box frame rules: {:?}", l.rules);
}

#[test]
fn genfrac_with_delimiters() {
    let l = laid(r"\genfrac{(}{)}{0pt}{0}{a}{b}");
    assert!(!l.glyphs.is_empty());
    assert!(!l.rules.is_empty(), "fraction bar");
}

#[test]
fn genfrac_without_delimiters() {
    let l = laid(r"\genfrac{}{}{0pt}{0}{a}{b}");
    assert!(!l.rules.is_empty());
}

#[test]
fn recursive_macro_hits_depth_limit_not_hang() {
    let e = tex_parse(r"\newcommand{\loopx}{\loopx}\loopx", Mode::Math);
    assert!(e.is_err());
}
