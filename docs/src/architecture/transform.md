# How Transform works

`Transform(a, b)` morphs mobject `a` into the look of `b`. Everything happens by interpolating
control points and colors, so the first job is making `a` and `b` *comparable*.

```mermaid
flowchart TD
    A[begin] --> B[target = create_target]
    B --> C[target_copy = copy of target]
    C --> D[align_data a, target_copy]
    D --> E[starting = copy of aligned a]
    E --> F{each frame}
    F --> G[for each family member with points:<br/>points = path_func starting, target_copy, alpha<br/>style = lerp]
    G --> F
    F --> H[finish: interpolate 1]
    H --> I[clean_up: remover / replace]
```

## The point model

A vectorized mobject is a list of cubic Bezier curves, four points each (anchor, handle,
handle, anchor). Two mobjects can be interpolated point by point only if they have the same
number of points in the same structure.

## `align_data`

`MobjectTree::align_data(a, b)` (Manim's `Mobject.align_data`) makes both sides match:

1. **`null_point_align`**: if one mobject has no points but the other has, the other pushes its
   points into a submobject copy of itself so both are groups.
2. **`align_submobjects`**: the shorter list of submobjects is extended
   (`add_n_more_submobjects`): existing submobjects are split into invisible copies
   (`fade(1)`), or, for an empty mobject, replaced by `VectorizedPoint`s at its center.
3. **`align_points`** (vectorized mobjects): colors are stretched to equal length, then each
   subpath is padded with extra curves with `insert_n_curves`, which subdivides existing
   curves with `bezier_remap` so the shape does not change.
4. Recurse into corresponding submobjects.

Because padding only subdivides, `a` looks exactly the same after alignment, which is why a
`Transform` begins without a visible jump.

## Interpolation and lag

For the aligned families `[mobject, starting, target_copy]` (zipped over members with
points), member `i` of `n` uses the sub-alpha

```text
full_length = (n - 1) * lag_ratio + 1
sub_alpha   = rate_func(alpha * full_length - i * lag_ratio)        # or 1 - ... if reversed
```

and `points = path_func(start.points, target.points, sub_alpha)`; colors, stroke widths and
sheen are linearly interpolated. `path_func` is `straight_path` unless you pass `path_arc`
(arcs), use `ClockwiseTransform`/`CounterclockwiseTransform`, or give your own `PathFunc`.

## Subclasses

| Animation | What changes |
|-----------|--------------|
| `ReplacementTransform` | after finishing, the target replaces the mobject in the scene |
| `TransformFromCopy` | `Transform(target, mobject)` played backwards |
| `ApplyMethod` family (`ScaleInPlace`, `FadeToColor`, `ApplyMatrix`, ...) | the target is a copy with an operation applied |
| `FadeIn` / `FadeOut` / `Grow*` | the *starting* state is a faded or shrunken copy |
| `Rotate` | path along circles around the pivot |
| `.animate` | the target is a copy with the recorded operations applied |
| `FadeTransform` | no alignment: the two mobjects are ghosted onto each other and cross-faded |
| `TransformMatchingShapes` | parts with equal shape keys transform into each other |

## Why shapes may twist

Alignment decides *which* curve of `a` goes to which curve of `b`; it does not search for the
best pairing. Shapes with different starting points or orientation therefore twist during the
morph. Rotate or reorder the target (`reverse_direction`, `rotate`), or use
`ClockwiseTransform` / `path_arc` to control how the points travel.
