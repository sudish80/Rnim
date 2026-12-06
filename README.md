# rnim

<p align="center">
  <img src="logo.svg" alt="rnim logo" width="400"/>
</p>

A Rust re-implementation of [Manim Community Edition](https://www.manim.community/): same mobjects, defaults and mental model; no Python, Cairo, Pango or LaTeX.

**Status: Phase 5 of 20 (Quality Enhanced).** Core math, mobject tree, the geometry family, CPU renderer with **supersampling anti-aliasing (2x/4x)**, animations (creation, fading, growing, rotation, transforms, indication, composition, `.animate`), a text engine (bundled fonts + **Computer Modern / Latin Modern** for math, HarfBuzz shaping, `Text`, string labels), native **TeX math engine** (`MathTex`, `Tex`), MP4/GIF/WebM/MOV/PNG output with configurable **encoding quality presets** (CRF 10-28) and content-hash cache. Verified against real Manim CE 0.19.1 fixtures. FFmpeg required for video. See [PARITY.md](PARITY.md).

```rust
use rnim::prelude::*;

struct SquareToCircle;

impl Construct for SquareToCircle {
    fn construct(&self, scene: &mut Scene) -> rnim::core::error::Result<()> {
        let circle = scene.insert(Circle::new().set_fill(PINK, 0.5));
        let square = scene.insert(Square::new().rotate(PI / 4.0));
        scene.play(Create::new(square))?;
        scene.play(Transform::new(square, circle))?;
        scene.play(square.animate().set_fill(PINK, 0.5))?;
        scene.play(FadeOut::new(square))?;
        scene.wait(1.0)
    }
}

rnim::main!(SquareToCircle);
```

```sh
# Render with supersampling anti-aliasing (2x default for 1080p and below)
cargo run -p rnim --example square_to_circle -- -pql --supersample 2

# Render with high-quality encoding (CRF 18, slow preset)
cargo run -p rnim --example square_to_circle -- -pqh --encoding_quality high

# Render math notation with Computer Modern fonts
cargo run -p rnim --example math_notation --features rnim-text/bundled-cm -- -s -qh --supersample 2

# Run all tests including visual regression
cargo test --workspace
```

## Quality Features

- **Supersampling Anti-Aliasing**: 2x/4x supersampling with Mitchell-Netravali downsampling filter for smooth edges
- **Computer Modern Typography**: Latin Modern fonts (Computer Modern-style) for mathematical text via `bundled-cm` feature
- **Native TeX Math Engine**: `MathTex` and `Tex` with TeX-compatible layout rules (fractions, scripts, limits, radicals, matrices)
- **Configurable Video Encoding**: Quality presets (low/medium/high/lossless) with appropriate CRF and FFmpeg presets
- **Subpixel Rendering**: Full subpixel positioning for smooth animations
- **Visual Regression Testing**: Golden-image tests with configurable tolerance

Requires Rust 1.85+. Licensed MIT OR Apache-2.0. Docs: `docs/` (mdBook). Decisions: `docs/decisions.md`.
