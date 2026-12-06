//! Growing animations (`manim.animation.growing`).

use crate::anim::{Anim, Options};
use crate::transform::TransformB;
use rnim_core::color::ManimColor;
use rnim_core::constants::{OUT, PI};
use rnim_core::paths::spiral_path;
use rnim_core::Vec3;
use rnim_mobject::{About, MobjectId};
use rnim_scene::Scene;

#[derive(Clone, Copy, Debug)]
enum GrowPoint {
    Fixed(Vec3),
    Center,
    Edge(Vec3),
    ArrowStart,
}

fn grow(
    class: &'static str,
    mobject: MobjectId,
    point: GrowPoint,
    color: Option<ManimColor>,
) -> TransformB {
    let desc = format!("{point:?}|{:?}", color.map(|c| c.to_rgba()));
    let mut b = TransformB::new(class, Some(desc), Box::new(move |_, m| Ok((m, false))));
    b.start_fn = Some(Box::new(move |scene: &mut Scene, m| {
        let p = match point {
            GrowPoint::Fixed(p) => p,
            GrowPoint::Center => scene.tree.get_center(m),
            GrowPoint::Edge(e) => scene.tree.get_critical_point(m, e),
            GrowPoint::ArrowStart => scene.tree.get_start(m)?,
        };
        let start = scene.tree.copy(m)?;
        if matches!(point, GrowPoint::ArrowStart) {
            // `Arrow.scale(0, scale_tips=True, about_point=start)`: plain scale, then the stroke
            // width follows the (now zero) length.
            if scene.tree.get_length(start) != 0.0 {
                scene.tree.scale_plain(start, 0.0, About::Point(p));
                scene.tree.set_stroke_width_from_length(start);
            }
        } else {
            scene.tree.scale(start, 0.0, About::default());
            scene.tree.move_to(start, p, Vec3::ZERO, Vec3::ONE);
        }
        if let Some(c) = color {
            scene.tree.set_color(start, c, true);
        }
        Ok(start)
    }));
    let _ = mobject;
    b
}

/// `GrowFromPoint`: grow a mobject out of a point.
pub struct GrowFromPoint;

impl GrowFromPoint {
    /// Grow `mobject` from `point`.
    pub fn new(mobject: MobjectId, point: Vec3) -> Anim {
        Self::with(mobject, point, None)
    }
    /// Grow from `point`, starting in `point_color`.
    pub fn with(mobject: MobjectId, point: Vec3, point_color: Option<ManimColor>) -> Anim {
        Anim::new(
            mobject,
            Options {
                introducer: true,
                ..Default::default()
            },
            grow(
                "GrowFromPoint",
                mobject,
                GrowPoint::Fixed(point),
                point_color,
            ),
        )
    }
}

/// `GrowFromCenter`.
pub struct GrowFromCenter;

impl GrowFromCenter {
    /// Grow `mobject` from its own center.
    pub fn new(mobject: MobjectId) -> Anim {
        Anim::new(
            mobject,
            Options {
                introducer: true,
                ..Default::default()
            },
            grow("GrowFromCenter", mobject, GrowPoint::Center, None),
        )
    }
}

/// `GrowFromEdge`.
pub struct GrowFromEdge;

impl GrowFromEdge {
    /// Grow `mobject` from its critical point in direction `edge` (e.g. `DOWN`).
    pub fn new(mobject: MobjectId, edge: Vec3) -> Anim {
        Anim::new(
            mobject,
            Options {
                introducer: true,
                ..Default::default()
            },
            grow("GrowFromEdge", mobject, GrowPoint::Edge(edge), None),
        )
    }
}

/// `GrowArrow`.
pub struct GrowArrow;

impl GrowArrow {
    /// Grow an arrow from its start, tip included.
    pub fn new(arrow: MobjectId) -> Anim {
        Anim::new(
            arrow,
            Options {
                introducer: true,
                ..Default::default()
            },
            grow("GrowArrow", arrow, GrowPoint::ArrowStart, None),
        )
    }
}

/// `SpinInFromNothing`.
pub struct SpinInFromNothing;

impl SpinInFromNothing {
    /// Grow from the center while spinning by `PI / 2`.
    pub fn new(mobject: MobjectId) -> Anim {
        Self::with_angle(mobject, PI / 2.0)
    }
    /// Grow from the center while spinning by `angle`.
    pub fn with_angle(mobject: MobjectId, angle: f64) -> Anim {
        let mut b = grow("SpinInFromNothing", mobject, GrowPoint::Center, None);
        b.path = spiral_path(angle, OUT);
        Anim::new(
            mobject,
            Options {
                introducer: true,
                ..Default::default()
            },
            b,
        )
    }
}
