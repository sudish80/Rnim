//! Generates the geometry reference page and thumbnails:
//! `cargo run -p rnim --example geometry_gallery`.

use rnim::camera::Camera;
use rnim::mobject::geometry::catalog::catalog;
use rnim::mobject::MobjectTree;
use rnim::render::{CpuRenderer, Renderer};
use std::fmt::Write as _;
use std::path::Path;

fn main() -> std::process::ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/src/reference");
    let img_dir = root.join("images/geometry");
    let mut md = String::from(
        "# mobject.geometry\n\n\
         Every class below has a rendered thumbnail (320x180, produced by the CPU renderer) and a \
         golden-image test. Constructors return a chainable `Mobject` builder. Regenerate with \
         `cargo run -p rnim --example geometry_gallery`.\n\n",
    );
    for e in catalog() {
        let mut tree = MobjectTree::new();
        let Ok(id) = tree.graft(&e.mobject.tree, e.mobject.root) else {
            return std::process::ExitCode::FAILURE;
        };
        let frame =
            match CpuRenderer::new(1).render_frame(&tree, &[id], &Camera::with_pixels(320, 180)) {
                Ok(f) => f,
                Err(err) => {
                    eprintln!("{}: {err}", e.name);
                    return std::process::ExitCode::FAILURE;
                }
            };
        if let Err(err) = frame.write_png(&img_dir.join(format!("{}.png", e.name))) {
            eprintln!("{}: {err}", e.name);
            return std::process::ExitCode::FAILURE;
        }
        let code = e.code.split_whitespace().collect::<Vec<_>>().join(" ");
        let _ = write!(md, "## {}\n\n{}\n\n```rust,ignore\nscene.add({});\n```\n\n![{}](images/geometry/{}.png)\n\n", e.name, e.summary, code, e.name, e.name);
    }
    if let Err(err) = std::fs::write(root.join("geometry.md"), md) {
        eprintln!("{err}");
        return std::process::ExitCode::FAILURE;
    }
    println!("wrote reference page and thumbnails");
    std::process::ExitCode::SUCCESS
}
