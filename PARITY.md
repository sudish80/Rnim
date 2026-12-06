# Parity with Manim CE 0.19.1

Status: `done` = implemented, tested, documented. `partial` = subset. `todo` = scheduled phase.

## Phase 1

| Manim | rnim | Status | Tests | Docs |
|-------|------|--------|-------|------|
| `Mobject` arena, family, `copy` | `MobjectTree`, `Mobject` | done | `mobjects.rs` | coordinate-system |
| `VMobject` points, `start_new_path`, `add_line_to`, `add_cubic_bezier_curve_to`, `set_points_as_corners`, `set_points_smoothly`, `make_smooth/jagged`, `get_subpaths`, `close_path` | `MobjectTree::*` | done | `mobjects.rs` | coordinate-system |
| `pointwise_become_partial`, `insert_n_curves`, `align_points`, `get_subcurve`, `point_from_proportion`, `proportion_from_point` | `MobjectTree::*` | done | `mobjects.rs` (proptest) | decisions |
| `shift move_to next_to align_to to_edge to_corner scale stretch rotate rotate_about_origin flip apply_function apply_matrix center replace surround` | same names | done | `mobjects.rs` | |
| `scale_to_fit_*`, `stretch_to_fit_*`, `set_width/height` | same | done | proptest | |
| `get_center/top/bottom/left/right/corner/edge_center/boundary_point/critical_point`, `get_width/height/depth`, `get_x/y/z`, `get_start/end` | same | done | `mobjects.rs` | |
| `arrange`, `arrange_in_grid`, `sort`, `shuffle`, `invert`, `add_to_back` | `arrange`, `arrange_in_grid`, `*_submobjects` | done | `mobjects.rs` | |
| `set_color set_fill set_stroke set_opacity fade fade_to set_sheen set_sheen_direction set_background_stroke set_style set_z_index set_color_by_gradient match_color match_style match_width/height/x/y` | same | done | `mobjects.rs` | |
| `Group`, `VGroup`, `VDict`, `VectorizedPoint` | `Mobject::group/vgroup/vdict/vectorized_point` | done | `mobjects.rs` | |
| `Arc`, `Circle`, `Dot`, `Line`, `Polygon`, `RegularPolygon`, `Triangle`, `Rectangle`, `Square` | same | done (full family: Phase 2) | point counts, goldens | |
| `bezier`, `partial_bezier_points`, `split_bezier`, `subdivide_bezier`, `bezier_remap`, `interpolate`, `integer_interpolate`, `inverse_interpolate`, `match_interpolate`, `mid`, `is_closed`, `get_smooth_cubic_bezier_handle_points`, `get_quadratic_approximation_of_cubic` | `rnim_core::bezier` | done | `reference.rs` | |
| `rotation_matrix`, `rotate_vector`, `angle_of_vector`, `angle_between_vectors`, `normalize`, `cross`, `line_intersection`, `find_intersection`, `get_winding_number`, `midpoint`, `compass_directions`, `regular_vertices`, `perpendicular_bisector`, `get_unit_normal`, `z_to_vector`, `complex_to_R3`, `R3_to_complex`, quaternion ops, `shoelace` | `rnim_core::space_ops` | done | `reference.rs` | |
| `ManimColor`, palettes (Manim, XKCD, X11, BS381, AS2700, DVIPSNAMES, SVGNAMES), `interpolate_color`, `color_gradient`, `average_color`, `random_color`, `invert_color`, `contrasting`, `darker/lighter` | `rnim_core::color` | done | `reference.rs` | |
| Constants and directions | `rnim_core::constants` | done | | |
| Quality presets, frame config | `Quality`, `RenderConfig` | done | `reference.rs` | quickstart |
| iterables | `rnim_core::iterables` | partial (needed subset) | doctests | |
| `Camera` frame/pixel mapping | `rnim_camera::Camera` | partial (2D) | doctest | coordinate-system |
| Cairo-style rendering (fill, stroke, caps/joins, gradients, sheen, opacity, z-order, background stroke) | `CpuRenderer` | done | goldens | |
| `-s`, `-q`, `-r`, `-o`, `--media_dir`, `-c`, `-t` | `rnim_cli::Args` | partial (rest in Phase 3, 11) | doctest | quickstart |

## Phase 2

All rows: tests in `crates/rnim-mobject/tests/geometry.rs`, golden in `tests/golden/geometry/<Name>.png`, doc in `docs/src/reference/geometry.md`.

| Manim | rnim | Status |
|-------|------|--------|
| `Arc`, `ArcBetweenPoints`, `CurvedArrow`, `CurvedDoubleArrow` | same | done |
| `Circle` (+ `from_three_points`, `point_at_angle`), `Dot`, `SmallDot`, `LargeDot`, `AnnotationDot`, `Ellipse` | same | done |
| `AnnularSector`, `Sector`, `Annulus`, `CubicBezier` | same | done |
| `ArcPolygon`, `ArcPolygonFromArcs` | same | done |
| `Line` (buff, path_arc, mobject endpoints, `get_vector/angle/projection/slope/set_angle/set_length`), `DashedLine`, `DashedVMobject`, `TangentLine`, `Elbow` | same | done |
| `Arrow`, `Vector`, `DoubleArrow`, `Angle`, `RightAngle` | same | done |
| Tips: `ArrowTriangleTip`, `ArrowTriangleFilledTip`, `ArrowCircleTip`, `ArrowCircleFilledTip`, `ArrowSquareTip`, `ArrowSquareFilledTip`, `StealthTip` | `TipShape` | done |
| `Polygon`, `Polygram`, `RegularPolygon`, `RegularPolygram`, `Triangle`, `Star`, `Rectangle` (grid lines), `Square`, `RoundedRectangle`, `Cutout` | same | done |
| `Brace`, `BraceBetweenPoints`, `ArcBrace` | same | done |
| `BraceLabel` | `BraceLabel::new(obj, label_mobject, ..)`; `BraceText` in `rnim-text` | done (string labels: Phase 5) |
| `BraceText` | `BraceText` | done (Phase 5) |
| `Brace.get_text`, `Brace.get_tex` | n/a | `get_tex` waits for Tex (Phase 6) |
| `SurroundingRectangle`, `BackgroundRectangle`, `Cross`, `Underline` | same | done |
| `Label`, `LabeledDot`, `LabeledLine`, `LabeledArrow` | same; string constructors in `rnim-text` | done |
| `LabeledPolygram` | `LabeledPolygram::new` / `::with_text` | done (polylabel port) |
| `Union`, `Intersection`, `Difference`, `Exclusion` | same | done |
| `Mobject.reverse_points`, `put_start_and_end_on`, `force_direction`, `get_direction`, `get_arc_center`, `add_tip`, `pop_tips`, `get_tips` | `MobjectTree::*` | done |
| `Scene.add/remove/clear/replace/bring_to_front/back/play/wait/wait_until/pause/next_section`, sections, frame stepping | `Scene` | done (animations: Phase 3) |

## Phase 3

Fixtures from real Manim CE 0.19.1: `tests/parity/fixtures/*.json` (see decisions #22). Tests:
`rnim-core/tests/parity.rs`, `rnim-mobject/tests/parity.rs`, `rnim-anim/tests/parity.rs`,
`rnim-anim/tests/animations.rs`, `rnim-encode/tests/encode.rs`.

| Manim | rnim | Status |
|-------|------|--------|
| all 45 rate functions in `utils.rate_functions` (+ parameterized `*_with`, `not_quite_there`, `squish_rate_func`) | `rnim_core::rate_functions` | done, matches Manim to 1e-12 |
| `utils.paths`: `straight_path`, `path_along_arc`, `path_along_circles`, `clockwise_path`, `counterclockwise_path`, `spiral_path` | `rnim_core::paths` | done |
| `Animation` options `run_time rate_func lag_ratio reverse_rate_function name remover introducer` | `Anim` / `Options` | done |
| `suspend_mobject_updating` | `Options::suspend_mobject_updating` | done: updaters are suspended while the animation runs (default true, like Manim); `Scene::play` runs scene updaters per frame otherwise |
| `Create`, `Uncreate`, `DrawBorderThenFill` | same | done, matches Manim |
| `FadeIn`, `FadeOut` (`shift`, `target_position`, `scale`) | same | done, matches Manim |
| `GrowFromPoint`, `GrowFromCenter`, `GrowFromEdge`, `GrowArrow`, `SpinInFromNothing` | same | done, matches Manim |
| `Rotating`, `Rotate` | same | done, matches Manim |
| `Homotopy`, `ComplexHomotopy`, `MoveAlongPath` | same | done, matches Manim |
| `Transform`, `ReplacementTransform`, `TransformFromCopy`, `MoveToTarget`, `Restore` | same | done (rest of the family: Phase 4) |
| `AnimationGroup`, `Succession`, `LaggedStart`, `LaggedStartMap` | same | done, matches Manim |
| `.animate` | `id.animate()` | partial: shift, move_to, scale, stretch, rotate, flip, next_to, align_to, to_edge/corner, center, set_width/height, stretch_to_fit_*, apply_matrix, apply_function, arrange(_in_grid), set_color/fill/stroke/opacity, fade, gradient, match_color, set_z_index, apply(closure); lazy (decisions #23) |
| `generate_target`, `save_state`, `restore`, `become` | `MobjectTree::*` | done |
| `align_data`, `align_submobjects`, `add_n_more_submobjects`, `interpolate`, `interpolate_color` | `MobjectTree::*` | done |
| `VMobject.apply_function` handle scaling, `scale_handle_to_anchor_distances` | `MobjectTree::*` | done |
| partial movie files + concat, caching by hash, `--disable_caching`, `--flush_cache` | `rnim-encode::MovieWriter` | done |
| MP4, GIF, WebM, transparent MOV (ProRes 4444), PNG sequence, last-frame PNG | `OutputFormat` | done |
| sections (`next_section`, `--save_sections`, JSON index) | `Timeline`, `MovieWriter` | done |
| progress bar | `rnim-cli` (indicatif) | done (display/none) |
| CLI `-p -q -s -t -i -r --fps -o --format --media_dir -c --disable_caching --flush_cache --save_sections --progress_bar` | `rnim_cli::Args` | done |
| `SmallDot`, `LargeDot` | same | rnim extensions, not in Manim CE 0.19.1 (decisions #21) |

## Phase 4

Fixtures: 60 cases x 5 alphas from real Manim CE 0.19.1 (`rnim-anim/tests/parity.rs`), scene-level behavior in `rnim-anim/tests/phase4.rs`.

| Manim | rnim | Status |
|-------|------|--------|
| `ClockwiseTransform`, `CounterclockwiseTransform` | same | done, matches Manim |
| `FadeTransform`, `FadeTransformPieces` | same | done, matches Manim |
| `ApplyMethod`, `ApplyFunction`, `ApplyPointwiseFunction`, `ApplyMatrix`, `ApplyComplexFunction` | same (closures instead of bound methods) | done, matches Manim |
| `ApplyPointwiseFunctionToCenter` | same | done (Manim's class raises `TypeError` in 0.19.1, decisions #34) |
| `ScaleInPlace`, `ShrinkToCenter`, `FadeToColor` | same | done, matches Manim |
| `CyclicReplace`, `Swap` | same | done, matches Manim |
| `TransformAnimations` | same | done with the documented intent (decisions #36); no fixture |
| `ShowIncreasingSubsets`, `ShowSubmobjectsOneByOne`, `SpiralIn` | same | done, matches Manim |
| `ShowPassingFlash`, `ShowPassingFlashWithThinningStrokeWidth` | same | done, matches Manim |
| `Indicate`, `Flash`, `FocusOn`, `Circumscribe`, `Wiggle`, `ApplyWave`, `Blink`, `Broadcast` | same | done, matches Manim |
| `ShowCreationThenDestruction`, `ShowCreationThenFadeOut` | same | rnim extensions, not in Manim CE 0.19.1 (decisions #33) |
| `ChangeSpeed` | same | done, matches Manim (`affects_speed_updaters`: Phase 7) |
| `UpdateFromFunc`, `UpdateFromAlphaFunc`, `MaintainPositionRelativeTo` | same | done, matches Manim |
| `TransformMatchingShapes` (`transform_mismatches`, `fade_transform_mismatches`, `key_map`) | same | done, matches Manim |
| `TransformMatchingTex` | `TransformMatching::from_parts` | base done; Tex keys: Phase 6 |
| `Scene.add_mobjects_from_animations`, `Scene.add/remove` restructuring | `Scene::play`, `add_id`, `remove` | done, verified against Manim |

## Phase 5

Text and fonts. Fixtures from real Manim CE 0.19.1: `rnim-text/tests/data/*.json`
(11 cases), tests in `rnim-text/tests/parity.rs` (worst deviation < 3e-3).

| Manim | rnim | Status |
|-------|------|--------|
| `Text` (`font_size`, `line_spacing`, `font`, `slant`, `weight`, `tab_width`, `should_center`, `height`/`width`, `disable_ligatures`, `color`, `gradient`, `t2c`, `t2f`, `t2s`, `t2w`) | `rnim_text::Text` | done, matches Manim |
| `Text.chars`, per-glyph submobjects | same | done |
| `TEXT_MOB_SCALE_FACTOR`, flip/closure/centering post-processing | same | done |
| `register_font` | n/a | bundled fonts; `system-fonts` feature planned |
| `MarkupText` | `MarkupText` (subset: `<b>`, `<i>`, `<span foreground=...>`) | done, documented subset |
| `Paragraph` | `Paragraph` (`Alignment`, `line_spacing`) | done |
| `CairoText` | n/a | rnim renders outlines, not Cairo text |
| word wrapping at canvas width | `Paragraph::wrap_text`/`wrapped` | done (opt-in; Text itself does not wrap) |
| `Label`, `LabeledDot`, `LabeledLine`, `LabeledArrow` string constructors | `Label::with_text` etc. | done |
| `BraceText`, `Brace.get_text` | `BraceText` | done (`get_text`: later) |
| `Brace.get_tex` | n/a | waits on Tex (Phase 6) |
| `LabeledPolygram` | `LabeledPolygram::with_text` | done |

## Later phases

Tex (6) complete (native engine; see Phase 6 above), **updaters (7) minimal done** (`Scene::add_updater`/`remove_updaters`/`clear_updaters`, `ValueTracker`), **graphing (8) done** (`Axes` with `x_length`/`y_length`/`step`/ticks, `c2p`/`p2c` aliases, `NumberPlane`, `FunctionGraph`, `AxisLabels` numeric tick labels from the text engine), **SVG/scenes (9) done** (`SVGMobject` with path + basic shapes, `transform` (translate/scale/rotate/matrix), group inheritance of fill/stroke/opacity, viewBox offsets; `ImageMobject`, `BarChart`), **3D (10) lite done** (see below), **full CLI (11) with audio done** (`Scene::add_sound` schedules sounds; the movie writer muxes them via FFmpeg `adelay`+`amix` into the output; `sound_demo` example renders an MP4 with a synthesized tone), GPU/window (12), sweep (13+).

### 3D (10) — lite

Software perspective renderer (`Simple3DRenderer`, z-buffer, no OpenGL), `PerspectiveCamera`, and a Manim-style camera API on `Scene`:

| Manim | rnim | Status |
|-------|------|--------|
| `ThreeDScene.set_camera_orientation(phi, theta, distance, gamma, frame_center)` | `Scene::set_camera_orientation(&CameraOrientation)` | done |
| `ThreeDScene.move_camera` | `MoveCamera` (rnim-anim) | done |
| `begin/stop_ambient_camera_rotation` | `Scene::begin/stop_ambient_camera_rotation` | done |
| `add_fixed_in_frame_mobjects` | `Scene::add_fixed_in_frame_mobjects` | done |
| `Surface`, `Sphere`, `Cube`, `Cylinder`, `Cone`, `Torus` | same | done |
| `ThreeDAxes`, `Axes3D` | `ThreeDAxes` (thin box axes + tick dots) | partial (no labels) |
| `ThreeDVMobject`, rotation matrices (`rotation_about` etc.) | n/a | todo |
| `shade_in_3d` | per-face ambient+diffuse lighting in `Simple3DRenderer` | done |
| `ThreeDScene.set_camera_orientation` keyboard/zoom, `camera.frame_center` tracking | n/a | todo |

## Phase 6: Tex / MathTex

Layout rules (TeX's `tex.web` math rules, σ tables, limits, fractions,
radicals, accents, over/underline, `\left/\right`, hpack) are implemented and
verified against real TeX `\showbox` ground truth; glyphs and metrics use the
bundled DejaVu faces, so a formula's measurements differ from Computer Modern
(the spacing constants themselves are the CM TFMs).

| Manim | rnim | Status |
|-------|------|--------|
| `Tex(*strings, tex_template=... , font_size=48, ...)` | `rnim_tex::Tex::new` | done (native engine; no `tex_template`) |
| `MathTex(*strings, arg_separator=" ", ...)` | `rnim_tex::MathTex::new` | done (join with space; display `align*` semantics) |
| per-glyph submobjects, `chars`-style structure | same | done |
| `tex_to_color_map`, `substrings_to_isolate` | same | done |
| `\frac`, `\sqrt[n]`, `\left/\right`, accents, `\overline`/`\underline`, environments (matrix/cases/aligned/array), scripts, word ops, `\text`, `\mathbb` etc. | same | done |
| `\overbrace`/`\underbrace` | rotated `{` approximation | done (approximation, no extensible brace glyphs) |
| `TEX_MOB_SCALE_FACTOR`, centering | same | done |
| `tex_template`/packages/`\newcommand`/`\begin{equation}` | n/a | not implemented |
| Computer Modern appearance | DejaVu substitution | deviation (metrics differ; rules match) |
| `TransformMatchingTex` | `TransformMatching::from_parts` | base done; Tex-key glue (Phase 6 anim) |

## Quality Enhancements (Post-Phase 5)

| Feature | Manim | rnim | Status |
|---------|-------|------|--------|
| Supersampling Anti-Aliasing | Cairo (no SSAA) | `CpuRenderer` with 2x/4x SSAA + Mitchell-Netravali downsample | done |
| Computer Modern Fonts | Computer Modern (via LaTeX/dvisvgm) | Latin Modern (bundled, `bundled-cm` feature) | done |
| Configurable Video Encoding | `-q` presets only | `--encoding_quality` (low/medium/high/lossless) + CRF/preset control | done |
| Subpixel Positioning | Cairo (subpixel) | `tiny-skia` with f32 coordinates, f64 camera | done |
| Visual Regression Tests | Manual | Golden-image tests (CI-compatible) | done |

### CLI Flags Added

| Flag | Description | Default |
|------|-------------|---------|
| `--supersample N` | SSAA factor (0=quality default, 1=none, 2=2x, 4=4x) | 0 |
| `--encoding_quality Q` | Video encoding preset (low/medium/high/lossless) | high |

### RenderConfig Extensions

| Field | Type | Description |
|-------|------|-------------|
| `supersample` | `u32` | SSAA multiplier for render resolution |
| `render_width()` | `u32` | `pixel_width * supersample` |
| `render_height()` | `u32` | `pixel_height * supersample` |

### Quality Presets Default Supersampling

| Quality | Pixel Size | FPS | Default SSAA |
|---------|------------|-----|--------------|
| Low (`-ql`) | 854×480 | 15 | 2x |
| Medium (`-qm`) | 1280×720 | 30 | 2x |
| High (`-qh`) | 1920×1080 | 60 | 2x |
| Production (`-qp`) | 2560×1440 | 60 | 2x |
| 4K (`-qk`) | 3840×2160 | 60 | 1x |

### Encoding Quality Presets

| Preset | H.264 CRF | H.264 Preset | VP9 CRF |
|--------|-----------|--------------|---------|
| Low | 28 | medium | 40 |
| Medium | 23 | slow | 35 |
| **High** | **18** | **slow** | **30** |
| Lossless | 10 | veryslow | 20 |
