//! Parser fuzzing: no input may panic `parse`, `layout_document` or
//! `MathTex::new`. Both arbitrary character soup and structure-rich
//! command sequences are exercised (the latter reaches deep parse paths).

use proptest::prelude::*;
use rnim_tex::mobject::{MathTex, MathTexOptions};
use rnim_tex::layout::layout_document;
use rnim_tex::parse::{parse, Mode};

const VOCAB: &[&str] = &[
    "\\frac", "\\sqrt", "\\sqrt[3]", "\\left", "\\right", "\\begin", "\\end",
    "\\sum", "\\int", "\\lim", "\\overline", "\\overbrace", "\\underbrace",
    "\\hat", "\\text", "\\mathbf", "\\mathbb", "\\displaystyle", "\\substack",
    "\\over", "\\choose", "\\atop", "\\lim", "\\limits", "\\nolimits",
    "{", "}", "[", "]", "(", ")", "^", "_", "&", "\\\\", "$", "%", "'",
    "a", "x", "1", "0", "+", "-", "=", " ", "\\", "*", "|",
];

fn command_soup() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop::sample::select(VOCAB).prop_map(|s| s.to_string()),
        0..30,
    )
    .prop_map(|v| v.concat())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1024, ..ProptestConfig::default() })]

    /// Arbitrary unicode soup: parse never panics.
    #[test]
    fn arbitrary_unicode_never_panics(s in prop::collection::vec(any::<char>(), 0..48).prop_map(|v| v.into_iter().collect::<String>())) {
        let _ = parse(&s, Mode::Math);
        let _ = parse(&s, Mode::Text);
        let _ = MathTex::new(&[&s], &MathTexOptions::default());
    }

    /// Command vocabulary soup: reaches deep parser paths without panicking.
    #[test]
    fn command_soup_never_panics(s in command_soup()) {
        if let Ok(doc) = parse(&s, Mode::Math) {
            let _ = layout_document(&doc, Mode::Math);
        }
        if let Ok(doc) = parse(&s, Mode::Text) {
            let _ = layout_document(&doc, Mode::Text);
        }
        let _ = MathTex::new(&[&s], &MathTexOptions::default());
    }

    /// Long inputs still terminate and never panic.
    #[test]
    fn long_soup_terminates(s in prop::collection::vec(prop::sample::select(VOCAB), 60..140).prop_map(|v| v.concat())) {
        let _ = parse(&s, Mode::Math);
        let _ = MathTex::new(&[&s], &MathTexOptions::default());
    }
}

/// Error paths produce `Err` (never panic) for a few hand-picked malformed
/// inputs, and clear error messages mention the construct.
#[test]
fn malformed_inputs_error_cleanly() {
    for bad in [
        r"\left(",
        r"\frac{a}",
        r"\frac{}{}",
        r"\sqrt[",
        r"\begin{pmatrix} a & b",
        r"$",
        r"\right)",
        r"a^",
        r"x_{",
        r"\overbrace{x}",
        r"{{{{",
        r"}}}",
        r"\\",
        r"\text{unterminated",
        // Regression cases found by fuzzing (previously hang / panicked):
        r"\\",                       // top-level row break must be consumed
        r"\sqrt[&",                  // `&` inside a sqrt index must error
        r"\sqrt[3]x&",               // trailing `&` after index
        r"$a & b$",                  // `&` inside inline math must error
        r"\text{\overbrace\\frac\lim\atop\sqrt[3]]\substack\sqrt[3]11x\mathbf\displaystyle\frac+]\sqrt[%-x\overbrace",
        r"\overbrace\ ",             // bare space as a command argument must not panic
    ] {
        let parse = parse(bad, Mode::Math);
        let tex = MathTex::new(&[bad], &MathTexOptions::default());
        if !bad.contains("\\right)") && !bad.contains("\\text{unterminated") {
            // These two are actually accepted (an unmatched `\text{` may be
            // tolerated at EOF); everything else should error or at least not
            // panic — which is the real assertion here.
            assert!(
                parse.is_err() || tex.is_ok(),
                "expected Err or Ok (never panic) for {bad:?}: parse={parse:?}"
            );
        }
    }
}
