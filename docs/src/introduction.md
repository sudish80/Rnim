# rnim

<p align="center">
  <img src="../logo.svg" alt="rnim logo" width="400"/>
</p>

rnim is a Rust re-implementation of [Manim Community Edition](https://www.manim.community/):
the same mobjects, defaults and mental model, with no Python, Cairo, Pango or LaTeX.
FFmpeg is the only external binary (needed from Phase 3, when video output lands).

Status: **Phase 1**: core math, the mobject tree, basic shapes, the CPU renderer and
single-frame PNG output. See [`PARITY.md`](../PARITY.md) for exact coverage.
