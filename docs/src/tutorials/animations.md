# Animations

This tutorial follows Manim's quickstart. Every example is a complete scene; render with
`cargo run -p rnim --example square_to_circle -- -pql` (`-p` previews, `-ql` is 480p15).

## Your first animation

```rust,ignore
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

Differences from Python Manim you will notice:

* Mobjects are created as *builders* (`Square::new().rotate(..)`) and moved into the scene's
  arena with `scene.add(m)` (shown immediately) or `scene.insert(m)` (not shown until an
  animation such as `Create` introduces it). Both return a `Copy` handle, `MobjectId`.
* Animations are constructed with `Create::new(id)` and options chain as methods:
  `Create::new(id).run_time(2.0).rate_func(rate_functions::linear)`.
* `scene.play(...)` returns a `Result`; use `?`.

## Animations that need the scene

Constructors that create mobjects of their own (`Flash`, `Circumscribe`, `Broadcast`, `FocusOn`,
`Swap`, `FadeTransform`, `TransformMatchingShapes`, ...) take `&mut Scene`. Inside `play` that
would borrow the scene twice, so use `play_with` / `try_play_with`:

```rust,ignore
scene.play_with(|s| Flash::new(s, point))?;
scene.try_play_with(|s| TransformMatchingShapes::new(s, a, b))?;
```

Like Manim, `play` shows the mobject of every animation that is not an introducer if it is not
already in the scene (`Scene.add_mobjects_from_animations`), and removing a mobject nested in a
group dissolves the group into its remaining members.

## Options on every animation

| Method | Manim argument | Default |
|--------|----------------|---------|
| `.run_time(secs)` | `run_time` | 1 (`Rotating` 5, `DrawBorderThenFill` 2, `Homotopy` 3) |
| `.rate_func(f)` | `rate_func` | `smooth` |
| `.lag_ratio(r)` | `lag_ratio` | 0 (`Create` 1) |
| `.reverse_rate_function(b)` | `reverse_rate_function` | false |
| `.name(s)` | `name` | `Class(mobject)` |
| `.remover(b)` / `.introducer(b)` | `remover` / `introducer` | per class |

See the [rate function gallery](../reference/rate_functions.md) for all curves.

## `.animate`

`id.animate()` records mobject operations and plays them as an animation from the current
state to the resulting state:

```rust,ignore
scene.play(square.animate().shift(RIGHT * 2.0).scale(0.5).set_color(RED).run_time(2.0))?;
scene.play(a.animate().next_to(b, RIGHT, 0.25).to_edge(UP))?;
```

Operations are applied when the animation *begins*, so sequential `animate()` calls on the same
mobject compose naturally. (Python Manim evaluates `.animate` eagerly, so two animations of the
same mobject built up front both start from the original state. See `docs/decisions.md`.)

`.apply(|tree, id| ...)` and `.apply_function(..)` accept arbitrary code; such animations are
not cached.

## Targets and saved states

```rust,ignore
let target = scene.tree.generate_target(square)?;   // a copy stored as square's target
scene.tree.shift(target, UP * 2.0);
scene.tree.set_color(target, GREEN, true);
scene.play(MoveToTarget::new(square))?;

scene.tree.save_state(square)?;
scene.tree.shift(square, RIGHT * 4.0);
scene.play(Restore::new(square))?;
```

## Composition

```rust,ignore
scene.play(AnimationGroup::new(anims![FadeIn::new(a), Create::new(b)]).lag_ratio(0.5))?;
scene.play(Succession::new(anims![FadeIn::new(a), FadeOut::new(a)]))?;
scene.play(LaggedStart::new(anims![FadeIn::new(a), FadeIn::new(b), FadeIn::new(c)]))?;
scene.play(LaggedStartMap::new(&dots, |id| Box::new(FadeIn::new(id))))?;
```

`AnimationGroup` runs animations together (offset by `lag_ratio` of each duration), `Succession`
one after another, `LaggedStart` with `lag_ratio = 0.05`.

## What happens each frame

1. `setup_scene` (introducers add their mobject), `begin` (copies the starting state,
   aligns structure for transforms), `interpolate(0)`.
2. For `t` in `0, 1/fps, ...` (fewer than `run_time * fps`): `interpolate(t / run_time)`, render.
3. `finish` (`interpolate(1)`), `clean_up` (removers remove; `FadeOut` restores its look).

## Caching

Each `play`/`wait` is hashed from the whole scene state, the animation parameters and the
camera/config. A repeated render reuses the encoded partial movie files, so only changed
animations are re-rendered. `--disable_caching` ignores the cache, `--flush_cache` deletes it.
Animations containing closures (`Homotopy`, `.apply`) are never cached.
