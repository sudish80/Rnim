#!/usr/bin/env python3
"""Generate Manim CE 0.19.1 text parity fixtures for rnim-text.

Run with Python 3.10+ and `manim==0.19.1` installed (e.g. in the scratch venv used by
`gen_parity_fixtures.py`). Output: `crates/rnim-text/tests/data/<name>.json` containing the
final submobject point arrays plus width/height, exactly like the committed fixtures.

    python3 tools/gen_text_fixtures.py
"""

import json
import pathlib

from manim import config

OUT = pathlib.Path(__file__).resolve().parent.parent / "crates/rnim-text/tests/data"
config.media_dir = "/tmp/rnim-text-fixtures"

from manim import Text

CASES = {
    "ab": dict(text="AB", font="DejaVu Sans"),
    "a96": dict(text="A", font="DejaVu Sans", font_size=96),
    "center_false": dict(text="AB", font="DejaVu Sans", should_center=False),
    "deva": dict(text="नमस्ते", font="Noto Sans Devanagari"),
    "liga": dict(text="office fluff", font="DejaVu Sans"),
    "multi1": dict(text="Hello world\nSecond  line", font="DejaVu Sans", line_spacing=0.5),
    "hset": dict(text="AB", font="DejaVu Sans", height=1.0),
    "it_bold": dict(text="Bold italic", font="DejaVu Sans", weight="BOLD", slant="ITALIC"),
    "serif": dict(text="Serif", font="DejaVu Serif"),
    "mono": dict(text="Mono", font="DejaVu Sans Mono"),
    "two_lines_default": dict(text="line one\nline two", font="DejaVu Sans"),
}


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for name, kw in CASES.items():
        t = Text(**kw)
        data = {
            "meta": kw,
            "submobjects": [m.points.tolist() for m in t.submobjects],
            "centers": [[round(v, 8) for v in m.get_center().tolist()] for m in t.submobjects],
            "width": t.width,
            "height": t.height,
            "initial_height": t.initial_height,
        }
        (OUT / f"{name}.json").write_text(json.dumps(data, indent=1))
        print(f"{name}: {len(t.submobjects)} submobjects")


if __name__ == "__main__":
    main()
