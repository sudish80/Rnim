# Downloads

Rendered rnim output you can watch or grab. All files below were produced
entirely by the native renderer (`cargo run --example demo_video`) — no
LaTeX, no Cairo, no Python.

## Demo video

A ~9 s scene exercising the math engine, transforms, a number line and a
moving dot (1280x720, 30 fps):

- [demo.mp4](media/demo.mp4) — H.264 video (168 KB)
- [demo_transparent.webm](media/demo_transparent.webm) — VP9 video with an
  alpha channel, for overlays (179 KB)

Stills (every 1.5 s):

- [f_01.png](media/f_01.png) — `E = mc^2` fades in
- [f_02.png](media/f_02.png) — morphing into a circle
- [f_03.png](media/f_03.png) — gradient square
- [f_04.png](media/f_04.png) — number line builds
- [f_05.png](media/f_05.png) — dot travelling along the line
- [f_06.png](media/f_06.png) — closing text

## ∫₀¹ sec³(x) dx — derivation video

A ~13 s lesson-solving `∫₀¹ sec³x dx`: the graph of `y = sec³x`, the area
under the curve between 0 and 1, Riemann rectangles converging to ≈ 2.05,
and the step-by-step integration-by-parts derivation down to the exact value
`½(sec 1·tan 1 + ln(sec 1 + tan 1)) ≈ 2.05433` (1280x720, 30 fps):

- [integration_sec_cubed.mp4](media/integration_sec_cubed.mp4) — H.264 (363 KB)

Stills every 2 s:

- [f01](media/integration_sec_cubed_f01.png) — problem statement
- [f02](media/integration_sec_cubed_f02.png) — axes appear
- [f03](media/integration_sec_cubed_f03.png) — curve + `sec³(1)` point
- [f04](media/integration_sec_cubed_f04.png) — area under the curve
- [f05](media/integration_sec_cubed_f05.png) — Riemann rectangles
- [f06](media/integration_sec_cubed_f06.png) — derivation rows
- [f07](media/integration_sec_cubed_f07.png) — exact value highlighted

## Showcase video

A ~63 s tour of everything rnim can render: the 12 Manim brand colors, the
full Latin alphabet (upper and lower case), digits 0–9 plus π/e/√2, the Greek
alphabet (α–ω and Α–Ω), a chemistry ring (benzene hexagon with H₂O and CO₂),
the shape family (circle, square, triangle, star, ellipse, hexagon, annulus,
sector), graphs (axes with `sin(x)` and `x²/4` plus a tracker-driven moving
dot), a manually drawn bar chart, and the core animations (fade, transform,
grow arrow) (1280x720, 30 fps):

- [showcase.mp4](media/showcase.mp4) — H.264 video (1.2 MB), rendered by
  `cargo run --example showcase --release` — no LaTeX, no Cairo, no Python.

## Feature checklist

Run `cargo run --example feature_checklist` to reproduce the full 55-item
test matrix (text, math, shapes, colors, positioning, transforms, animations,
plots, objects, output formats, error handling). It prints a PASS/FAIL table
and writes output clips to `/tmp/opencode/check_out`.
