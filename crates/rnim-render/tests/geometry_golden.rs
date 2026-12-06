//! One golden image per geometry class (`rnim_mobject::geometry::catalog`).
//! Set `UPDATE_GOLDEN=1` to regenerate. Missing goldens are created on first run.

use rnim_camera::Camera;
use rnim_mobject::geometry::catalog::catalog;
use rnim_mobject::MobjectTree;
use rnim_render::{CpuRenderer, Frame, Renderer};
use std::path::PathBuf;

const TOLERANCE: f64 = 0.5;

fn render(m: &rnim_mobject::Mobject) -> Frame {
    let mut tree = MobjectTree::new();
    let id = tree.graft(&m.tree, m.root).unwrap();
    CpuRenderer::new(1)
        .render_frame(&tree, &[id], &Camera::with_pixels(320, 180))
        .unwrap()
}

fn load(path: &std::path::Path) -> Frame {
    let mut reader = png::Decoder::new(std::fs::File::open(path).unwrap())
        .read_info()
        .unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    Frame {
        width: info.width,
        height: info.height,
        rgba: buf,
    }
}

#[test]
fn every_geometry_class_matches_its_golden() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden/geometry");
    let update = std::env::var("UPDATE_GOLDEN").is_ok();
    let mut failures = Vec::new();
    let entries = catalog();
    assert!(entries.len() >= 55, "catalog shrank to {}", entries.len());
    for e in &entries {
        let frame = render(&e.mobject);
        // every example must actually draw something
        assert!(
            frame.rgba.chunks(4).any(|p| p[..3] != [0, 0, 0]),
            "{} rendered an empty frame",
            e.name
        );
        let path = dir.join(format!("{}.png", e.name));
        if update || !path.exists() {
            frame.write_png(&path).unwrap();
            continue;
        }
        let golden = load(&path);
        match frame.mean_abs_diff(&golden) {
            Some(d) if d <= TOLERANCE => {}
            other => failures.push(format!("{}: {:?}", e.name, other)),
        }
    }
    assert!(failures.is_empty(), "golden mismatches: {failures:?}");
}
