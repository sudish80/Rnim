//! Node data stored in the arena.

use crate::tree::MobjectId;
use rnim_core::color::{manim_colors::*, ManimColor};
use rnim_core::Vec3;

/// The broad class of a mobject (what `type(mobject)` distinguishes at the base level).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobjectKind {
    /// Plain `Mobject`.
    Mobject,
    /// `Group` of mobjects.
    Group,
    /// `VMobject` (vectorized: cubic Bezier points, fill and stroke).
    VMobject,
    /// `VGroup`.
    VGroup,
    /// `VDict`: a VGroup addressable by string key.
    VDict,
    /// `VectorizedPoint`.
    VectorizedPoint,
}

impl MobjectKind {
    /// True for kinds that render with fill/stroke (`VMobject` family).
    pub fn is_vectorized(self) -> bool {
        !matches!(self, MobjectKind::Mobject | MobjectKind::Group)
    }
}

/// Stroke cap style (`CapStyleType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CapStyle {
    /// Cairo/Manim `AUTO`; renders as round.
    #[default]
    Auto,
    /// Round caps.
    Round,
    /// Butt caps.
    Butt,
    /// Square caps.
    Square,
}

/// Stroke join style (`LineJointType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum JointType {
    /// Manim `AUTO`; renders as round.
    #[default]
    Auto,
    /// Round joins.
    Round,
    /// Bevel joins.
    Bevel,
    /// Miter joins.
    Miter,
}

/// Visual style of a vectorized mobject. Colors carry their opacity in `alpha`.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    /// Fill colors (more than one means a gradient along `sheen_direction`).
    pub fill: Vec<ManimColor>,
    /// Stroke colors.
    pub stroke: Vec<ManimColor>,
    /// Stroke width in Manim units (`4` = default).
    pub stroke_width: f64,
    /// Background stroke colors (drawn behind the fill).
    pub background_stroke: Vec<ManimColor>,
    /// Background stroke width.
    pub background_stroke_width: f64,
    /// Sheen factor (lightening towards `sheen_direction`).
    pub sheen_factor: f64,
    /// Sheen direction, default `UL`.
    pub sheen_direction: Vec3,
    /// Stroke cap.
    pub cap_style: CapStyle,
    /// Stroke joint.
    pub joint_type: JointType,
    /// If true the mobject is shaded in 3D.
    pub shade_in_3d: bool,
}

impl Default for Style {
    /// Manim `VMobject` defaults: white stroke, no fill, width 4.
    fn default() -> Self {
        Style {
            fill: vec![WHITE.opacity(0.0)],
            stroke: vec![WHITE],
            stroke_width: 4.0,
            background_stroke: vec![BLACK],
            background_stroke_width: 0.0,
            sheen_factor: 0.0,
            sheen_direction: rnim_core::constants::UL,
            cap_style: CapStyle::Auto,
            joint_type: JointType::Auto,
            shade_in_3d: false,
        }
    }
}

impl Style {
    /// Fill opacity (alpha of the first fill color).
    pub fn fill_opacity(&self) -> f64 {
        self.fill.first().map_or(0.0, |c| c.a)
    }
    /// Stroke opacity (alpha of the first stroke color).
    pub fn stroke_opacity(&self) -> f64 {
        self.stroke.first().map_or(0.0, |c| c.a)
    }

    /// Effective fill color list: a single color with non-zero sheen expands to
    /// `[color, lightened color]` exactly like `VMobject.generate_rgbas_array`.
    pub fn fill_rgbas(&self) -> Vec<ManimColor> {
        Self::with_sheen(&self.fill, self.sheen_factor)
    }

    /// Effective stroke color list (see [`Style::fill_rgbas`]).
    pub fn stroke_rgbas(&self) -> Vec<ManimColor> {
        Self::with_sheen(&self.stroke, self.sheen_factor)
    }

    fn with_sheen(cols: &[ManimColor], sheen: f64) -> Vec<ManimColor> {
        let mut v = cols.to_vec();
        if sheen != 0.0 && v.len() == 1 {
            let c = v[0];
            let cl = |x: f64| (x + sheen).clamp(0.0, 1.0);
            v.push(ManimColor::from_rgba(cl(c.r), cl(c.g), cl(c.b), c.a));
        }
        v
    }
}

/// Arc parameters remembered by `Arc`-like mobjects (`start_angle`, `angle`, `radius`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcInfo {
    /// Start angle in radians.
    pub start_angle: f64,
    /// Swept angle in radians.
    pub angle: f64,
    /// Radius (may be infinite for degenerate arcs between points).
    pub radius: f64,
}

/// Extra data of arrow-like arrows (`Arrow`): limits for tip and stroke size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowInfo {
    /// `max_tip_length_to_length_ratio`.
    pub max_tip_length_to_length_ratio: f64,
    /// `max_stroke_width_to_length_ratio`.
    pub max_stroke_width_to_length_ratio: f64,
    /// Stroke width at construction.
    pub initial_stroke_width: f64,
}

/// Data of `TipableVMobject`s (lines, arcs, arrows) that can carry arrow tips.
#[derive(Clone, Debug, PartialEq)]
pub struct TipInfo {
    /// Tip at the end of the path.
    pub tip: Option<MobjectId>,
    /// Tip at the start of the path.
    pub start_tip: Option<MobjectId>,
    /// Default tip length (`tip_length`).
    pub tip_length: f64,
    /// Present for `Arrow` and subclasses.
    pub arrow: Option<ArrowInfo>,
    /// Axis stored by the first `position_tip` call (`_init_positioning_axis`).
    pub init_axis: Option<Vec3>,
    /// True for `Line` and subclasses (affects `put_start_and_end_on`).
    pub is_line: bool,
    /// True for `DashedLine`: start/end come from the first/last dash.
    pub delegate_endpoints: bool,
}

impl TipInfo {
    /// Default tipable data (`tip_length = 0.35`).
    pub fn new() -> Self {
        TipInfo {
            tip: None,
            start_tip: None,
            tip_length: rnim_core::constants::DEFAULT_ARROW_TIP_LENGTH,
            arrow: None,
            init_axis: None,
            is_line: false,
            delegate_endpoints: false,
        }
    }
}

impl Default for TipInfo {
    fn default() -> Self {
        Self::new()
    }
}

/// A node of the mobject arena.
#[derive(Clone, Debug)]
pub struct Node {
    /// Base kind.
    pub kind: MobjectKind,
    /// Class name for debugging and `get_mobject_type_class` (e.g. `"Circle"`).
    pub name: &'static str,
    /// Control points. For vectorized mobjects: 4 per cubic curve (anchor, handle, handle, anchor).
    pub points: Vec<Vec3>,
    /// Style (ignored by non-vectorized kinds).
    pub style: Style,
    /// Z index (higher draws on top).
    pub z_index: i32,
    /// Submobjects, in order.
    pub children: Vec<MobjectId>,
    /// Keys for `VDict` children (same length as `children` when `kind == VDict`).
    pub keys: Vec<String>,
    /// Tolerance used when comparing points for equality (`tolerance_for_point_equality`).
    pub tolerance: f64,
    /// Arc parameters, for `Arc`-like mobjects.
    pub arc: Option<ArcInfo>,
    /// Tip data, for lines/arcs/arrows.
    pub tipable: Option<TipInfo>,
    /// Target set by `generate_target` (used by `MoveToTarget`).
    pub target: Option<MobjectId>,
    /// State stored by `save_state` (used by `Restore`).
    pub saved_state: Option<MobjectId>,
}

impl Node {
    /// New empty node of the given kind with default style.
    pub fn new(kind: MobjectKind, name: &'static str) -> Self {
        Node {
            kind,
            name,
            points: Vec::new(),
            style: Style::default(),
            z_index: 0,
            children: Vec::new(),
            keys: Vec::new(),
            tolerance: 1e-6,
            arc: None,
            tipable: None,
            target: None,
            saved_state: None,
        }
    }
}
