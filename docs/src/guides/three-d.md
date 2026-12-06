# 3D scenes

rnim ships a software 3D renderer: perspective projection with a z-buffer,
no OpenGL. Solids (`Sphere`, `Cube`, `Cylinder`, `Cone`, `Torus`) and
parametric `Surface` meshes are mobjects like any other.

## A basic 3D scene

Use `ThreeDScene::new` instead of `Scene::new` so the 3D renderer is
installed, and set the camera with `set_camera_orientation`:

```rust
use rnim::prelude::*;
use rnim_core::Vec3;

struct Orbit;

impl Construct for Orbit {
    fn construct(&self, scene: &mut Scene) -> rnim::core::error::Result<()> {
        scene.set_camera_orientation(&CameraOrientation::default());
        let s = scene.insert(Sphere::new(1.0, Vec3::ZERO));
        scene.play(Create::new(s))?;
        scene.wait(1.0)
    }

    fn scene(&self, config: rnim_core::config::RenderConfig) -> Scene {
        ThreeDScene::new(config)
    }
}

rnim::main!(Orbit);
```

`CameraOrientation` mirrors Manim's spherical camera:

| field | default | meaning |
|---|---|---|
| `phi` | 75° (`5π/12`) | elevation above the x-y plane |
| `theta` | -45° (`-π/4`) | azimuth around the y axis |
| `distance` | 10 | camera distance from `frame_center` |
| `gamma` | 0 | roll about the view axis |
| `frame_center` | origin | the point the camera looks at |
| `focal_length` | `None` (derived = `pixel_width / 2`) | lens in pixels |

## Camera motion

`MoveCamera` animates between orientations:

```rust
scene.play(MoveCamera::new(CameraOrientation {
    phi: 1.1,
    theta: 0.6,
    distance: 9.0,
    ..Default::default()
}).run_time(2.0))?;
```

Ambient rotation (the whole scene turns) is `begin_ambient_camera_rotation`
(radians per second) / `stop_ambient_camera_rotation`:

```rust
scene.begin_ambient_camera_rotation(0.25);
scene.wait(2.0)?;
scene.stop_ambient_camera_rotation();
```

## Fixed-in-frame content

`add_fixed_in_frame_mobjects` pins 2D mobjects (e.g. text) to the screen,
drawn on top of the 3D scene with the regular 2D camera:

```rust
let title = scene.add(Text::new("Title", &TextOptions::default()));
scene.add_fixed_in_frame_mobjects([title]);
```

Run the demo with `cargo run -p rnim --example three_d_scene -- -pql`.
