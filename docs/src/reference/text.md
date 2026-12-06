# Text

`rnim_text::Text` renders non-LaTeX text, mirroring Manim CE's
`manim.mobject.text.text_mobject.Text`. It uses the bundled fonts (DejaVu Sans/Serif/Sans
Mono, Noto Sans Devanagari, Noto Naskh Arabic), HarfBuzz shaping (via `rustybuzz`) and raw
glyph outlines — no Pango, Cairo or system fonts are involved.

```rust
use rnim::prelude::*;

let hello = Text::new("Hello, world!", &TextOptions::default());
let title = Text::new("Title", &TextOptions { font_size: 64.0, ..Default::default() });
let bold = Text::new("Bold", &TextOptions { weight: Weight::Bold, ..Default::default() });
let deva = Text::new("नमस्ते", &TextOptions { font: "Noto Sans Devanagari".into(), ..Default::default() });
```

## Options

| Manim parameter | rnim field | Default | Notes |
|-----------------|------------|---------|-------|
| `font_size` | `font_size` | `48` | Pango size is `font_size / 4.8` pt |
| `line_spacing` | `line_spacing` | `-1` (auto) | multiplier on `font_size` |
| `font` | `font` | `""` | default is `DejaVu Sans`; `sans-serif` maps to it |
| `slant` | `slant` | `Slant::Normal` | `Italic`/`Oblique` pick oblique faces |
| `weight` | `weight` | `Weight::Normal` | `Bold` picks bold faces |
| `tab_width` | `tab_width` | `4` | tabs expand to spaces |
| `should_center` | `should_center` | `true` | center at origin |
| `height`/`width` | `height`/`width` | `None` | disable the 0.05 scale |
| `disable_ligatures` | `disable_ligatures` | `false` | |
| `color` | `color` | `WHITE` | |
| `gradient` | `gradient` | `None` | whole-text gradient |
| `t2c` | `t2c` | — | per-range colors (byte ranges) |
| `t2f`/`t2s`/`t2w` | same | — | per-range font/slant/weight |

## Behavior

- **Geometry parity.** The point layout matches Manim CE 0.19.1 to sub-pixel accuracy
  (worst deviation < 3e-3 Manim units across the fixture suite, see
  `rnim-text/tests/parity.rs`). This includes the vertical mirror, the per-submobject
  contour closing, centering and the `TEXT_MOB_SCALE_FACTOR` (0.05) scale.
- **Submobjects.** One submobject per visible glyph (spaces produce none), in reading order,
  like Manim's `Text`.
- **Fonts.** Families resolve to bundled faces; unknown families fall back to the default,
  as Pango does. Weight/slant pick the closest bundled face.
- **Scripts.** Latin, Devanagari and Arabic shape with HarfBuzz exactly like Pango's
  default features; ligatures (`fi`, `fl`, `ffi`, ...) match Manim's output.

## MarkupText

`MarkupText::new(markup, opts)` accepts a subset of Pango markup and translates
it to `TextOptions` style ranges: `<b>`, `<i>`, `<span foreground="#rrggbb">`
(and closing forms). Unknown tags are skipped; unclosed tags apply to the end of
the text.

## Paragraph

`Paragraph::new(lines, opts)` stacks `Text` lines vertically with `Alignment`
(`Left`/`Right`/`Center`) and a `line_spacing` gap (fraction of the previous
line's height; `-1` = auto). `Paragraph::wrap_text(text, width, opts)` wraps
text to a width in scene units using the shaped metrics, and
`Paragraph::wrapped(text, width, opts)` builds the paragraph from it.

## Limitations (tracked)

- `CairoText` is not implemented (rnim renders outlines, not Cairo text).
- `MarkupText` supports the tag subset above, not Pango's full markup.
- Word wrapping is opt-in (`Paragraph::wrap_text`); `Text` itself does not wrap
  at the canvas width.
- Exact glyph positioning for fonts not in the bundle uses the bundle's fallback metrics.
- System fonts are not consulted (`system-fonts` feature planned).
- `t2c`/gradients color glyphs by cluster; with ligatures this can differ from Manim's
  character-based mapping.

## String label constructors

`rnim_text` also provides the string-taking label constructors that are blocked on the text
engine in the geometry crate:

- `Label::with_text(text, background, opts)`
- `LabeledDot::with_text(text, radius, buff, opts)` and `LabeledDot::with_label_text`
- `LabeledLine::with_text(start, end, text, label_position, background, opts)`
- `LabeledArrow::with_text(...)`
- `BraceText::new(text, direction, buff, opts)` and `BraceText::with_text`
