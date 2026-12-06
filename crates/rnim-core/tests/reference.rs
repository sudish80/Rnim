//! Reference-value tests. Values derived from Manim CE 0.19.1 source formulas
//! (`manim/utils/bezier.py`, `space_ops.py`, `color/core.py`) evaluated analytically.

use proptest::prelude::*;
use rnim_core::bezier::*;
use rnim_core::color::*;
use rnim_core::prelude::*;

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-9
}

#[test]
fn cubic_bezier_midpoint() {
    // B(0.5) = (P0 + 3P1 + 3P2 + P3) / 8
    let p = [
        Vec3::ZERO,
        Vec3::new(0.0, 4.0, 0.0),
        Vec3::new(4.0, 4.0, 0.0),
        Vec3::new(4.0, 0.0, 0.0),
    ];
    assert!(close(bezier(&p, 0.5), Vec3::new(2.0, 3.0, 0.0)));
}

#[test]
fn partial_bezier_full_range_is_identity() {
    let p = [
        Vec3::ZERO,
        Vec3::X,
        Vec3::new(2.0, 1.0, 0.0),
        Vec3::new(3.0, 0.0, 0.0),
    ];
    let q = partial_bezier_points(&p, 0.0, 1.0);
    assert!(p.iter().zip(&q).all(|(a, b)| close(*a, *b)));
}

#[test]
fn integer_interpolate_semantics() {
    assert_eq!(integer_interpolate(0.0, 8.0, 0.0), (0, 0.0));
    assert_eq!(integer_interpolate(0.0, 8.0, 1.0), (7, 1.0));
    let (i, r) = integer_interpolate(0.0, 8.0, 0.3);
    assert_eq!(i, 2);
    assert!((r - 0.4).abs() < 1e-12);
}

#[test]
fn smooth_handles_of_two_anchors_are_thirds() {
    let (h1, h2) = get_smooth_cubic_bezier_handle_points(&[Vec3::ZERO, Vec3::new(3.0, 0.0, 0.0)]);
    assert!(close(h1[0], Vec3::X) && close(h2[0], Vec3::new(2.0, 0.0, 0.0)));
}

#[test]
fn smooth_open_collinear_anchors_stay_on_line() {
    let a: Vec<Vec3> = (0..5).map(|i| Vec3::new(i as f64, 0.0, 0.0)).collect();
    let (h1, h2) = get_smooth_cubic_bezier_handle_points(&a);
    for (i, (x, y)) in h1.iter().zip(&h2).enumerate() {
        assert!(
            close(*x, Vec3::new(i as f64 + 1.0 / 3.0, 0.0, 0.0)),
            "h1[{i}] = {x:?}"
        );
        assert!(
            close(*y, Vec3::new(i as f64 + 2.0 / 3.0, 0.0, 0.0)),
            "h2[{i}] = {y:?}"
        );
    }
}

#[test]
fn rotation_and_angles() {
    assert!(close(rotate_vector(RIGHT, PI / 2.0, OUT), UP));
    assert!((angle_of_vector(UL) - 3.0 * PI / 4.0).abs() < 1e-12);
    assert!((angle_between_vectors(RIGHT, LEFT) - PI).abs() < 1e-12);
}

#[test]
fn regular_vertices_defaults() {
    let (v, a) = regular_vertices(3, 1.0, None);
    assert!((a - TAU / 4.0).abs() < 1e-12);
    assert!(close(v[0], UP));
    let (v, a) = regular_vertices(4, 1.0, None);
    assert_eq!(a, 0.0);
    assert!(close(v[0], RIGHT) && close(v[1], UP));
}

#[test]
fn intersection_and_winding() {
    assert!(close(
        line_intersection([UL, DR], [DL, UR]).unwrap(),
        ORIGIN
    ));
    assert!(line_intersection([ORIGIN, RIGHT], [UP, UP + RIGHT]).is_err());
    assert!((get_winding_number(&[RIGHT, UP, LEFT, DOWN]) - 1.0).abs() < 1e-12);
}

#[test]
fn quaternion_round_trip() {
    let q = quaternion_from_angle_axis(1.1, Vec3::new(1.0, 2.0, 3.0));
    let (ang, axis) = angle_axis_from_quaternion(q);
    assert!((ang - 1.1).abs() < 1e-12);
    assert!(close(axis, normalize(Vec3::new(1.0, 2.0, 3.0))));
    let m = rotation_matrix_from_quaternion(q);
    let r = rotation_matrix(1.1, Vec3::new(1.0, 2.0, 3.0));
    assert!((m.x_axis - r.x_axis).length() < 1e-12 && (m.z_axis - r.z_axis).length() < 1e-12);
}

#[test]
fn colors_match_manim_palette() {
    assert_eq!(BLUE_C.to_hex(), "#58C4DD");
    assert_eq!(RED.to_hex(), "#FC6255");
    assert_eq!(ManimColor::parse("pink").unwrap(), PINK);
    assert!(ManimColor::parse("#12").is_err());
    assert_eq!(xkcd::MANGO.to_hex(), "#FFA62B");
    assert_eq!(dvipsnames::DARKORCHID.to_hex(), "#A4538A");
    assert_eq!(WHITE.contrasting(0.5, None, None), BLACK);
    assert_eq!(BLACK.contrasting(0.5, None, None), WHITE);
    assert_eq!(interpolate_color(BLACK, WHITE, 0.5).to_hex(), "#808080");
    assert_eq!(BLUE.darker(0.0), BLUE);
}

#[test]
fn palette_sizes() {
    assert_eq!(xkcd::ALL.len(), 922);
    assert_eq!(x11::ALL.len(), 504);
    assert_eq!(svgnames::ALL.len(), 151);
}

#[test]
fn quality_presets() {
    assert_eq!(Quality::High.pixel_size(), (1920, 1080));
    assert_eq!(Quality::FourK.pixel_size(), (3840, 2160));
    let c = RenderConfig::from_quality(Quality::Medium);
    assert!((c.frame_width() - 14.222222222222221).abs() < 1e-12);
}

proptest! {
    #[test]
    fn rotation_matrices_are_orthonormal(angle in -10.0f64..10.0, x in -1.0f64..1.0, y in -1.0f64..1.0, z in 0.1f64..1.0) {
        let r = rotation_matrix(angle, Vec3::new(x, y, z));
        prop_assert!((r * r.transpose() - Mat3::IDENTITY).abs_diff_eq(Mat3::ZERO, 1e-9));
        prop_assert!((r.determinant() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn partial_endpoints_lie_on_curve(a in 0.0f64..0.5, b in 0.5f64..1.0) {
        let p = [Vec3::ZERO, Vec3::new(1.0, 2.0, 0.0), Vec3::new(3.0, -1.0, 0.0), Vec3::new(4.0, 0.0, 1.0)];
        let q = partial_bezier_points(&p, a, b);
        prop_assert!((q[0] - bezier(&p, a)).length() < 1e-9);
        prop_assert!((q[3] - bezier(&p, b)).length() < 1e-9);
    }

    #[test]
    fn subdivide_preserves_curve(n in 1usize..6, t in 0.0f64..1.0) {
        let p = [Vec3::ZERO, Vec3::new(1.0, 2.0, 0.0), Vec3::new(3.0, -1.0, 0.0), Vec3::new(4.0, 0.0, 1.0)];
        let s = subdivide_bezier(&p, n);
        let k = ((t * n as f64) as usize).min(n - 1);
        let local = t * n as f64 - k as f64;
        prop_assert!((bezier(&s[4 * k..4 * k + 4], local) - bezier(&p, t)).length() < 1e-9);
    }
}
