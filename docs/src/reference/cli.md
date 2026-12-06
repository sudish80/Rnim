# CLI reference

A scene binary (built with `rnim::main!`) accepts these flags. They follow `manim render`.

```sh
cargo run -p rnim --example square_to_circle -- [FLAGS]
cargo run -p rnim-cli -- render [FLAGS] <example>      # same, via the `rnim` binary
```

| Flag | Meaning |
|------|---------|
| `-p`, `--preview` | open the result in the system viewer afterwards |
| `-q l\|m\|h\|p\|k` | quality: 854x480@15, 1280x720@30, 1920x1080@60 (default), 2560x1440@60, 3840x2160@60 |
| `-s`, `--save_last_frame` | skip animations, write only the last frame as PNG |
| `-t`, `--transparent` | transparent background; output becomes MOV (ProRes 4444) unless `--format` is given |
| `-i`, `--save_as_gif` | write a GIF |
| `--format mp4\|gif\|webm\|mov\|png` | output format (`png` writes one image per frame) |
| `-r W,H`, `--resolution` | override pixel size |
| `--fps N` | override frame rate |
| `-o NAME`, `--output_file` | output file name (no extension) |
| `--media_dir DIR` | output root, default `media` |
| `-c COLOR`, `--background_color` | hex (`#202020`) or Manim name (`BLUE_E`) |
| `--disable_caching` | do not reuse partial movie files |
| `--flush_cache` | delete this scene's partial movie files first |
| `--save_sections` | also write one video per section and `<Scene>.json` |
| `--progress_bar display\|none` | per-animation progress bars (only on a terminal) |
| `-a`, `--all` | render all scenes (accepted for Manim parity; a binary has one scene) |
| `-n N`, `--from_animation_number` | skip rendering animations before ordinal N (they still run; final state is kept) |
| `--renderer cpu\|simple3d` | renderer name (validated; a scene may override via `Construct::scene`) |
| `--config_file FILE` | config overrides from `key = value` lines (`frame_height`, `pixel_width`, `pixel_height`, `frame_rate`/`fps`, `background_color`, `transparent`); CLI flags win |
| `--checkhealth` | run environment diagnostics (ffmpeg, bundled fonts, media dir writability, argument parse) and exit |

`rnim cfg`, `rnim init`, `--log_dir`, `-v` remain planned.

## Output layout

```
media/
├─ videos/<module>/<height>p<fps>/
│  ├─ <Scene>.mp4
│  ├─ partial_movie_files/<Scene>/<hash>.mp4   one per animation or wait, cache key = hash
│  └─ sections/<Scene>_0000.mp4, <Scene>.json  with --save_sections
└─ images/<module>/<Scene>.png                  with -s
```

## FFmpeg

FFmpeg is the only external binary. rnim looks for `ffmpeg` on the `PATH`, or at `$RNIM_FFMPEG`.
Missing FFmpeg produces an error with install instructions
(`apt install ffmpeg`, `brew install ffmpeg`, `winget install Gyan.FFmpeg`).

| Format | Encoder |
|--------|---------|
| mp4 | libx264, yuv420p, crf 18 |
| webm | libvpx-vp9 (yuva420p when transparent) |
| mov | prores_ks 4444, yuva444p10le |
| gif | partial MP4/MOV files, then `palettegen`/`paletteuse` |
| png | PNG sequence, no FFmpeg |

## Sections

`scene.next_section("name", skip_animations)` starts a section. With `--save_sections`, each
section is written as `sections/<Scene>_NNNN.mp4` and described in `<Scene>.json`
(`name`, `type`, `video`, `first_animation_index`, `num_animations`, `width`, `height`,
`avg_frame_rate`, `duration`).
