# Changelog

All notable changes follow [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

### Added
- Phase 10 (lite): 3D scenes — `ThreeDScene` (Scene with the software 3D renderer), `CameraOrientation` (Manim's spherical `phi`/`theta`/`distance`/`gamma`/`frame_center`), `Scene::set_camera_orientation`, `MoveCamera` animation, `begin/stop_ambient_camera_rotation`, `add_fixed_in_frame_mobjects` (2D overlay composited over the 3D frame), `Frame::overlay` alpha blending, `Renderer::render_overlay`; `Construct::scene` hook so the CLI renders into custom scenes; `three_d_scene` example renders an MP4 (feature checklist 10a now passes).
- Phase 8 upgrade: `AxesOptions` `step` + `x_length`/`y_length`; `Axes::c2p`/`p2c` and `NumberPlane::c2p`/`p2c` aliases; `rnim_text::AxisLabels` numeric tick labels (`number_labels`, `with_axes`); `graphs_demo` shows labelled axes (feature checklist 8a upgraded).
- Phase 5 follow-ups: `MarkupText` (Pango-markup subset `<b>`/`<i>`/`<span foreground>`), `Paragraph` (`Alignment`, `line_spacing`) and `Paragraph::wrap_text`/`wrapped` word wrapping (feature checklist 1g).
- Phase 9: `SVGMobject` transforms (translate/scale/rotate/matrix, composed across nesting), group style inheritance (`<g>` fill/stroke/opacity), viewBox offsets, transform-scaled stroke widths (feature checklist 9e passes).
- Phase 11 (audio): CLI forwards `scene.sounds` to `MovieWriter`; audio muxing fixed (`adelay`+`volume` filter syntax, temp-file output so input is never overwritten); `Sound`/`SoundCue` exported in the prelude; `sound_demo` example renders an MP4 with a synthesized tone (feature checklist 11d passes).
- Phase 13 follow-up: `LabeledPolygram` with a Mapbox `polylabel` port (`LabeledPolygram::new` in geometry, `::with_text` in text; feature checklist 3f).
- Axes: ranges are now midpoint-centered in the drawn length (previously anchored at coordinate (0,0), which misplaced plots whose ranges do not span 0); `NumberPlane` grid and `AxisLabels` follow the shifted origin.
- Example: `quadratic_demo` — animation of `y = x² + 2x + 55` (no real roots).
- CLI: `-a/--all`, `-n/--from_animation_number` (skip rendering earlier animations, still run), `--renderer` validation, `--config_file`, `--checkhealth` (ffmpeg/fonts/media-writability/args); `Scene::set_from_animation_number`.
- Feature `system-fonts` on `rnim-text`/`rnim`: scan standard host font directories once, match families by name (ttf-parser) with weight/slant scoring; bundled fonts still win for bundled families.
- 3D: `ThreeDAxes` (thin shaded box axes + tick dots) and per-face lighting for `shade_in_3d` mobjects (ambient + diffuse from a fixed light); `Surface`/`Sphere`/`Cube`/`Cylinder`/`Cone`/`Torus` are shaded by default.
- TeX: `\newcommand`/`\renewcommand`/`\providecommand`/`\def` macros (parameter substitution, recursion depth limit), `\begin{equation}`/`equation*`, `\tag`, `\boxed` (four-rule frame), `\genfrac` (with optional delimiters).
- Security: `quick-xml` upgraded 0.31 -> 0.42 (fixes RUSTSEC-2026-0194/0195 duplicate-attribute quadratic time and namespace DoS in SVG parsing).
- Benchmarks: criterion harness (`cargo bench -p rnim`: 720p30 54-frame render, startup+first frame); CI now also runs cargo-deny, bench compile and `cargo package --list` for every crate; `docs/src/guides/release.md` documents the crates.io publish order.
- Phase 5: `rnim-text` (bundled fonts, HarfBuzz shaping via `rustybuzz`, glyph outlines, `Text` with `font_size`/`line_spacing`/`font`/`slant`/`weight`/tabs/`should_center`/`height`/`width`/ligatures/gradients/`t2c`/`t2f`/`t2s`/`t2w`), string label constructors (`Label::with_text`, `LabeledDot::with_text`, `LabeledLine::with_text`, `LabeledArrow::with_text`, `BraceText`), text reference page, 11 Manim-generated text parity fixtures.
- Phase 4: transform family (`ClockwiseTransform`, `FadeTransform(Pieces)`, `Apply*`, `CyclicReplace`/`Swap`, `TransformAnimations`, `TransformMatchingShapes`), indication animations (`Indicate`, `Flash`, `FocusOn`, `Circumscribe`, `Wiggle`, `ApplyWave`, `Blink`, `Broadcast`, `ShowPassingFlash`), `ShowIncreasingSubsets`/`ShowSubmobjectsOneByOne`/`SpiralIn`, `ChangeSpeed`, `UpdateFromFunc`/`UpdateFromAlphaFunc`/`MaintainPositionRelativeTo`; `Scene::play_with`/`try_play_with`; 160 more Manim-generated parity states; transform architecture page and cookbook.
- Phase 3: `rnim-anim` (creation, fading, growing, rotation, movement, transform basics, composition, `.animate`, `MoveToTarget`/`Restore`), all rate functions and paths, `rnim-encode` (FFmpeg writer, partial-movie cache, MP4/GIF/WebM/MOV/PNG, sections), CLI video flags and progress bars, parity fixtures generated from real Manim CE 0.19.1, rate-function gallery, animations tutorial, CLI reference.
- `Construct::construct` returns `Result<()>`; `Scene::insert`; `Animation` lifecycle methods are fallible.

### Fixed
- `Scene.play` now adds the mobject of every non-introducer animation, and `Scene::add_id`/`remove` restructure groups like Manim.
- `CurvedArrow`/`ArcBetweenPoints` default angle is `TAU / 4`.
- `apply_function` on vectorized mobjects follows `VMobject.apply_function` (handle scaling, origin-only).
- Copying or moving a family into a scene no longer leaves arrow tip references pointing into the old tree.
- Phase 2: full geometry family (arcs, dots, sectors, lines, dashed lines, arrows and tips, angles, polygrams, rounded rectangles, cutouts, braces, shape matchers, labeled shapes, boolean ops), `Scene` timeline (`play`, `wait`, `pause`, `wait_until`, sections, frame sinks), geometry reference page with thumbnails, 58 golden images.
- Phase 1: workspace, `rnim-core` (math, bezier, space_ops, colors and palettes, config), `rnim-mobject` (arena, VMobject point model, spatial/style API, Group/VGroup/VDict, basic geometry), `rnim-camera`, `rnim-render` (tiny-skia CPU backend, PNG output), `rnim-scene` (minimal), `rnim-cli` (`-s -q -r -o -c -t --media_dir`), `rnim::main!`.
