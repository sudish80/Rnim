# Scenes, timeline and frames

`Scene` owns the mobject arena, the camera, a renderer, an optional frame sink and a
`Timeline`. Everything the scene does is recorded as a *segment*.

| Call | Segment | Frames |
|------|---------|--------|
| `scene.play(anim)` | `Play(name)` | `ceil(run_time * fps)`, one rendered frame each |
| `scene.wait(d)` | `Wait` | `ceil(d * fps)`, **one** rendered frame repeated |
| `scene.pause(d)` | `Pause` | same as `wait`, updaters frozen |
| `scene.wait_until(cond, max)` | `Wait` | one frame per tick until `cond` is true |
| `scene.next_section(name, skip)` | starts a section | none |

Frame times follow NumPy's `arange(0, run_time, 1/fps)`, so a 0.5 s animation at 15 fps has
8 frames, and the last frame has `alpha = 7/8`, never 1. `finish()` then sets the final state.

## The animation contract

`Scene::play` takes any `Animation` (trait in `rnim-scene`; the concrete animations live in
`rnim-anim`):

```text
setup_scene -> begin -> interpolate(alpha)* -> finish -> clean_up
```

`begin`, `interpolate`, `finish` and `clean_up` return `Result`, so invalid input (e.g. `Create`
on a mobject without a vectorized family) is reported before any frame is written.

With `skip_animations` (or inside a section started with `skip = true`) the loop skips
rendering but still runs `begin` and `finish`, so state advances exactly as if rendered.

## Frame sinks

Install a `FrameSink` to receive every output frame in order. `rnim-encode`'s `MovieWriter`
is the sink the CLI uses; `MemorySink` keeps frames in memory for tests. A sink is also told
when each segment starts (`begin_segment`, with the segment's content hash) and can answer
`Skip` on a cache hit; the animation then runs without rendering.

## Determinism

No wall clock, no unseeded randomness: running the same scene twice yields byte-identical
frames (tested).
