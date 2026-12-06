//! Golden-image tests. Goldens live in `tests/golden/`; set `UPDATE_GOLDEN=1` to regenerate.

use rnim_camera::Camera;
use rnim_mobject::prelude::*;
use rnim_render::{CpuRenderer, Frame, Renderer};
use std::path::PathBuf;

const TOLERANCE: f64 = 0.5; // mean abs per-channel diff (0..255)

fn render(m: &Mobject) -> Frame {
    let mut tree = MobjectTree::new();
    let id = tree.graft(&m.tree, m.root).unwrap();
    CpuRenderer::new(1) // No supersampling for golden tests to match existing references
        .render_frame(&tree, &[id], &Camera::with_pixels(320, 180))
        .unwrap()
}

fn check(name: &str, m: Mobject) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden");
    let path = dir.join(format!("{name}.png"));
    let frame = render(&m);
    if std::env::var("UPDATE_GOLDEN").is_ok() || !path.exists() {
        frame.write_png(&path).unwrap();
        return;
    }
    let decoder = png::Decoder::new(std::fs::File::open(&path).unwrap());
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    let golden = Frame {
        width: info.width,
        height: info.height,
        rgba: buf,
    };
    let diff = frame.mean_abs_diff(&golden).expect("golden size mismatch");
    assert!(
        diff <= TOLERANCE,
        "{name}: mean diff {diff} exceeds {TOLERANCE}"
    );
}

#[test]
fn golden_circle() {
    check("circle", Circle::new().set_fill(PINK, 0.5));
}
#[test]
fn golden_square() {
    check("square", Square::new().rotate(PI / 4.0));
}
#[test]
fn golden_line() {
    check("line", Line::new(LEFT * 3.0, RIGHT * 3.0 + UP));
}
#[test]
fn golden_polygon() {
    check(
        "polygon",
        Polygon::new(&[ORIGIN, RIGHT * 2.0, UP * 2.0, LEFT]).set_fill(GREEN, 0.7),
    );
}
#[test]
fn golden_dot() {
    check("dot", Dot::at(UP));
}

#[test]
fn circle_pixels_are_sensible() {
    let f = render(&Circle::new().set_fill(BLUE, 1.0));
    // Center is filled with the fill color; far corner is background (opaque black).
    let c = f.pixel(160, 90);
    assert!(c[3] == 255 && c[2] > 150, "center pixel {c:?}");
    assert_eq!(f.pixel(2, 2), [0, 0, 0, 255]);
}

#[test]
fn transparent_background_has_zero_alpha() {
    let mut tree = MobjectTree::new();
    let id = tree.graft(&Dot::new().tree, Dot::new().root).unwrap();
    let cam = Camera::with_pixels(64, 36).with_background(BLACK.opacity(0.0));
    let f = CpuRenderer::new(1).render_frame(&tree, &[id], &cam).unwrap();
    assert_eq!(f.pixel(0, 0)[3], 0);
}
