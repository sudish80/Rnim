# Coordinate system and frame

rnim uses Manim's conventions.

- Right-handed axes: `RIGHT = +x`, `UP = +y`, `OUT = +z` (toward the viewer).
- Frame height is **8 units**; frame width is `8 * pixel_width / pixel_height`
  (14.222 for 16:9). The origin is the frame center.
- `to_edge` / `to_corner` default to a 0.5 unit buffer from the frame edge. The builder's `next_to(other, direction, buff)` takes the buffer explicitly (Manim default: 0.25).
- Pixels: `px = (x - (cx - fw/2)) / fw * pixel_width`, `py = pixel_height - (y - (cy - fh/2)) / fh * pixel_height`.
- Stroke width is in Manim units: `stroke_width * 0.01` scene units wide (default 4).

## Critical points

`get_critical_point(direction)` returns, per axis, the min (component `< 0`), middle (`= 0`)
or max (`> 0`) of the bounding box. `get_center`, `get_top`, `get_corner(UR)` all derive from it.
For vectorized mobjects the bounding box uses anchor points; `width`/`height` use all
control points, as in Manim.

## Bezier point model

A vectorized mobject stores `points`: four per cubic curve (anchor, handle, handle, anchor).
A `Circle` has 8 curves (32 points); a `Square` has 4 curves (16 points).
