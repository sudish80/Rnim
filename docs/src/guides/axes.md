# Axes and plots

`Axes` (and `NumberPlane`) draw coordinate axes; `FunctionGraph` plots
functions. Both map coordinates to points with `coords_to_point` (alias
`c2p`) and back with `point_to_coords` (alias `p2c`).

```rust
use rnim::prelude::*;

let axes = Axes::new((-4.0, 4.0), (-3.0, 3.0), &AxesOptions::default());
let p = axes.c2p(1.0, 2.0);          // scene point for (1, 2)
let (x, y) = axes.p2c(p);            // back to coordinates
let g = axes.plot(|x| x.sin(), None, 200, YELLOW, 3.0); // FunctionGraph
```

`AxesOptions`:

| field | default | meaning |
|---|---|---|
| `axis_color`, `stroke_width` | white, 2 | axis styling |
| `include_ticks`, `tick_size` | true, 0.12 | tick marks |
| `step` | 1.0 | tick spacing in coordinate units |
| `include_tips` | false | arrow tips at the positive ends |
| `x_length`, `y_length` | `None` | rendered axis lengths (default scales ranges to 8 × 6) |
| `major_step`, `minor_steps` | 1, 4 | `NumberPlane` grid |

## Numeric tick labels

The geometry crate draws no text; the text engine supplies the numbers via
`AxisLabels` (same split as `Label::with_text`):

```rust
let axes = Axes::new((-4.0, 4.0), (-3.0, 3.0), &AxesOptions::default());
let labelled = AxisLabels::with_axes(&axes, &TextOptions { font_size: 18.0, ..Default::default() }, 0.1);
scene.add(labelled);
```

`AxisLabels::number_labels(&axes, &opts, buff)` returns just the labels (zero
is skipped, as in Manim); `with_axes` groups them with the axes lines and
ticks.
