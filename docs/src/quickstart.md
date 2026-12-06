# Quickstart

Create `examples/hello.rs` in a crate that depends on `rnim`:

```rust,ignore
use rnim::prelude::*;

struct Hello;

impl Construct for Hello {
    fn construct(&self, scene: &mut Scene) {
        scene.add(Circle::new().set_fill(PINK, 0.5));
        scene.add(Square::new().rotate(PI / 4.0));
    }
}

rnim::main!(Hello);
```

Render the last frame at low quality:

```sh
cargo run --example hello -- -s -ql
```

or, from the workspace, `cargo run -p rnim-cli -- render -s -ql hello`.

## Flags (Phase 1)

| Flag | Meaning |
|------|---------|
| `-s`, `--save_last_frame` | write the final frame as PNG |
| `-q l\|m\|h\|p\|k` | quality preset (480p15 ... 2160p60); default `h` |
| `-r W,H` | explicit resolution |
| `-o NAME` | output file name |
| `--media_dir DIR` | output root (default `media`) |
| `-c COLOR` | background color (hex or Manim name) |
| `-t` | transparent background |

## Builder API

Mobject constructors return a chainable `Mobject` builder:
`Circle::new().set_fill(PINK, 0.5).shift(LEFT * 2.0).scale(0.5)`.
`scene.add(...)` moves it into the scene's arena and returns a `MobjectId`.
