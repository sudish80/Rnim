# Dependencies

| Crate | Why |
|-------|-----|
| `glam` | `f64` vectors/matrices (`DVec3`, `DMat3`); small, no unsafe in our usage |
| `slotmap` | arena with `Copy` generational ids for `MobjectId` |
| `thiserror` | `RnimError` derive |
| `tiny-skia` | CPU rasterizer (fills, strokes, gradients, anti-aliasing) |
| `png` | PNG encoding of frames with straight alpha |
| `flo_curves` | Bezier path arithmetic (add/subtract/intersect) for boolean ops; pure Rust, Apache-2.0 |
| `sha2` | stable content hash for the animation cache (std's hasher is not stable across releases) |
| `indicatif` | per-animation progress bars in the CLI |
| `serde_json` (dev) | read the Manim parity fixtures in tests |
| `clap` | CLI parsing |
| `proptest` (dev) | property tests |

No unsafe code is used; every crate sets `unsafe_code = "forbid"` through workspace lints.
