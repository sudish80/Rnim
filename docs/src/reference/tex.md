# Tex / MathTex

`rnim::prelude` re-exports `MathTex`, `Tex`, `MathTexOptions` and `TexOptions`.
Both types render TeX markup with a native engine (no LaTeX, no external
process, no Cairo) and return an `Mobject` whose submobjects are one
`VMobject` per glyph, like Manim's `MathTex`/`Tex`.

```rust
use rnim::prelude::*;

let e = MathTex::new(&[r"e^{i\pi} + 1 = 0"], &MathTexOptions::default())?;
let word = Tex::new("hello", &TexOptions::default())?;
```

## Differences from Manim

- **Fonts**: bundled DejaVu Serif/Sans (upright, italic, bold, bold-italic)
  substitute for Computer Modern. Glyph metrics come from the fonts, so a
  formula measures slightly differently than under LaTeX, but spacing rules
  (σ tables, axis centering, script shifts, fraction shifts, limits, radical
  and accent geometry) follow TeX's `tex.web` formulas exactly and were
  verified against real TeX (`\showbox`).
- **Display math**: `MathTex` typesets in `align*` (display style), as Manim
  does: `\sum`, `\int`, … render large and place `_`/`^` above/below.
- **No LaTeX macro system**: `\newcommand`, `\begin{equation}`, packages, and
  full `amsmath` are not implemented. `\text`, `\mathbf`, `\mathbb`,
  `\mathcal`, `\mathrm`, `\mathsf`, `\boldsymbol`, `\mathit` are.
- **`\overbrace`/`\underbrace`** approximate TeX's extensible braces with a
  rotated, stretched `{` glyph.

## Supported

- Characters: letters (italic), digits (upright), punctuation, Greek
  (`\alpha` … `\omega`, caps upright), `\mathbb{R}`-style letters, `\ell`,
  `\Im`, `\Re`, `\aleph`, `\wp`, `\hbar`, `\partial`, `\nabla`, `\sum`,
  `\prod`, `\int` family, `\big` operators, arrows, relations, delimiters,
  `\vert`/`\Vert`/`\|`, dots (`\ldots`, `\cdots`, `\vdots`, `\ddots`).
- Scripts: `^`, `_`, primes (`'`), both at once, script/scriptscript sizes,
  tight spacing, `\limits`/`\nolimits`, rule-18e separation clamps.
- Fractions: `\frac`, `\dfrac`, `\tfrac`, `\binom` family, `\over`,
  `\choose`, `\atop`.
- Radicals: `\sqrt`, `\sqrt[n]`.
- Accents: `\hat`, `\widehat`, `\tilde`, `\widetilde`, `\bar`, `\vec`,
  `\dot`, `\ddot`, `\mathring`, `\breve`, `\check`, `\acute`, `\grave`.
- `\overline`, `\underline`, `\overbrace`, `\underbrace`.
- `\left … \right` with all delimiters, `\left.` / `\right.`,
  `\big`/`\Big`/`\bigg`/`\Bigg` (+ `l`/`r`/`m` variants).
- Environments: `matrix`, `pmatrix`, `bmatrix`, `Bmatrix`, `cases`,
  `aligned`, `align*`, `gathered`, `array`, `\substack`.
- Style: `\displaystyle`, `\textstyle`, `\scriptstyle`, `\scriptscriptstyle`.
- Text: `Tex` (centered text mode, multi-line), `\text{}` in math,
  inline `$...$` in text mode.
- Word operators: `\lim`, `\max`, `\min`, `\sup`, `\inf`, `\det`, `\gcd`,
  `\Pr`, `\log`, `\ln`, `\lg`, `\sin` family, `\arg`, `\deg`, `\dim`,
  `\exp`, `\hom`, `\ker`.

## Options

`TexOptions { font_size, color, tex_to_color_map, substrings_to_isolate,
should_center }` mirrors Manim's `Tex` kwargs (`tex_to_color_map` colors the
submobjects of matching substrings; `substrings_to_isolate` splits rendering
pieces). `MathTexOptions` wraps `TexOptions`; `MathTex::new` joins its
arguments with a space.

## Bundled fonts and the `bundled-cm` feature

By default letters and text use the bundled DejaVu faces. Building with
`--features bundled-cm` (available on `rnim`, `rnim-tex`, and
`rnim-text`) swaps them for Latin Modern (Computer Modern–style) Roman and
Sans faces; Greek and symbols, which Latin Modern lacks, fall back to
DejaVu automatically. Golden references are generated for the default
bundle.

```text
cargo run -p rnim --example demo_video --features bundled-cm
```

## Errors

`Tex::new`/`MathTex::new` return `Result<Mobject, TexError>`; parse and
layout errors (unknown command, missing glyph, unbalanced braces, `\left`
without `\right`, unterminated `$...$`, …) are reported as `Err`.
