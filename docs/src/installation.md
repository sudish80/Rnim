# Installation

1. **Rust** (1.85 or newer): <https://rustup.rs>.
2. **FFmpeg**, only needed once video output is available (Phase 3):
   - Linux: `sudo apt install ffmpeg`
   - macOS: `brew install ffmpeg`
   - Windows: `winget install Gyan.FFmpeg` (or `scoop install ffmpeg`)
3. Check out the repository and verify:

```sh
cargo test --workspace
cargo run -p rnim --example square_to_circle -- -s -ql
```

The second command writes `media/images/square_to_circle/SquareToCircle.png`.

`rnim checkhealth` arrives with the CLI work in Phase 11.
