# Transform cookbook

All snippets assume `use rnim::prelude::*;` and `scene: &mut Scene`.

## Morph one shape into another

```rust,ignore
let circle = scene.add(Circle::new());
let square = scene.insert(Square::new());           // target, not shown
scene.play(Transform::new(circle, square))?;
```

## Swap the shape for good

`ReplacementTransform` puts the target in the scene afterwards, so you can keep transforming it:

```rust,ignore
scene.play(ReplacementTransform::new(circle, square))?;
scene.play(square.animate().shift(RIGHT))?;
```

## Move along arcs

```rust,ignore
scene.play(ClockwiseTransform::new(a, b))?;
scene.play(Transform::new(a, b).path_arc(PI / 2.0))?;
```

## Exchange positions

```rust,ignore
scene.play_with(|s| Swap::new(s, a, b))?;
scene.play_with(|s| CyclicReplace::new(s, &[a, b, c]))?;
```

## Cross-fade into another mobject

```rust,ignore
scene.play_with(|s| FadeTransform::new(s, old, new))?;      // `new` ends up in the scene
```

## Morph matching parts of two figures

```rust,ignore
scene.try_play_with(|s| TransformMatchingShapes::new(s, old, new))?;
```

Equal shapes (up to translation and scale) morph into each other; the rest fade out and in.
Use `MatchingOptions { transform_mismatches: true, .. }` to morph the leftovers too.

## Apply a function to every point

```rust,ignore
scene.play(ApplyPointwiseFunction::new(m, |p| Vec3::new(p.x, p.y + 0.5 * (p.x).sin(), p.z)))?;
scene.play(ApplyComplexFunction::new(m, |(x, y)| (x * x - y * y, 2.0 * x * y)))?;   // z -> z^2
scene.play(ApplyMatrix::new2(m, [[1.0, 0.5], [0.0, 1.0]], ORIGIN))?;                 // shear
```

## Draw attention

```rust,ignore
scene.play(Indicate::new(m))?;
scene.play_with(|s| Circumscribe::new(s, m))?;
scene.play_with(|s| Flash::new(s, point))?;
scene.play_with(|s| FocusOn::new(s, point))?;
scene.play(Wiggle::new(m))?;
scene.play_with(|s| ApplyWave::new(s, m))?;
```

## Reveal pieces one at a time

```rust,ignore
scene.play(ShowIncreasingSubsets::new(group))?;
scene.play_with(|s| ShowSubmobjectsOneByOne::new(s, &ids))?;
scene.play(SpiralIn::new(group))?;
```

## Change the speed mid-animation

```rust,ignore
scene.play(ChangeSpeed::new(Create::new(m), &[(0.3, 1.0), (0.4, 0.1), (0.6, 0.1), (1.0, 1.0)], Some(RateFunc::new(rate_functions::linear)))?)?;
```

Speeds are relative playback speeds at progress nodes; the run time scales to match.

## Run arbitrary per-frame code

```rust,ignore
scene.play(UpdateFromAlphaFunc::new(m, |tree, id, alpha| tree.set_opacity(id, alpha, true)))?;
```

Animations built from closures are never cached.
