//! Renders every rate function as a curve and writes `docs/src/reference/rate_functions.md`:
//! `cargo run -p rnim --example rate_functions_gallery`.

use rnim::camera::Camera;
use rnim::core::rate_functions::ALL;
use rnim::mobject::MobjectTree;
use rnim::prelude::*;
use rnim::render::{CpuRenderer, Renderer};
use std::fmt::Write as _;
use std::path::Path;

fn plot(f: fn(f64) -> f64) -> Mobject {
    let n = 240;
    let pts: Vec<Vec3> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            Vec3::new((t - 0.5) * 3.6, (f(t) - 0.5) * 3.6, 0.0)
        })
        .collect();
    let mut curve = Mobject::vmobject();
    curve.tree.set_points_as_corners(curve.root, &pts);
    let curve = curve.set_stroke(BLUE_C, 7.0);
    let frame = Square::with_side(3.6)
        .set_color(GRAY_C)
        .set_stroke_width(2.0);
    let diag = Line::new(Vec3::new(-1.8, -1.8, 0.0), Vec3::new(1.8, 1.8, 0.0))
        .set_color(GRAY_D)
        .set_stroke_width(1.5);
    Mobject::vgroup(vec![frame, diag, curve])
}

fn main() -> std::process::ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/src/reference");
    let mut md = String::from(
        "# Rate functions (`utils.rate_functions`)\n\n\
         All rate functions of Manim CE 0.19.1, as curves of progress (vertical) over time \
         (horizontal); the grey diagonal is `linear`. Their values are tested against Manim to \
         1e-12 (`tests/parity/fixtures/rate_functions.json`). Pass any of them with \
         `.rate_func(rate_functions::NAME)`; parameterized variants are `NAME_with(t, ...)`.\n\n\
         Functions marked *overshoot* leave `[0, 1]` (`ease_*_back`, `ease_*_elastic`, `running_start`, `wiggle`).\n\n",
    );
    for (name, f) in ALL {
        let m = plot(*f);
        let mut tree = MobjectTree::new();
        let Ok(id) = tree.graft(&m.tree, m.root) else {
            return std::process::ExitCode::FAILURE;
        };
        let frame =
            match CpuRenderer::new(1).render_frame(&tree, &[id], &Camera::with_pixels(320, 320)) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("{name}: {e}");
                    return std::process::ExitCode::FAILURE;
                }
            };
        if let Err(e) = frame.write_png(&root.join(format!("images/rate_functions/{name}.png"))) {
            eprintln!("{name}: {e}");
            return std::process::ExitCode::FAILURE;
        }
        let over = name.contains("back")
            || name.contains("elastic")
            || *name == "running_start"
            || *name == "wiggle";
        let _ = write!(
            md,
            "### `{name}`{}\n\n![{name}](images/rate_functions/{name}.png)\n\n",
            if over { " *(overshoot)*" } else { "" }
        );
    }
    if let Err(e) = std::fs::write(root.join("rate_functions.md"), md) {
        eprintln!("{e}");
        return std::process::ExitCode::FAILURE;
    }
    println!("wrote {} curves", ALL.len());
    std::process::ExitCode::SUCCESS
}
