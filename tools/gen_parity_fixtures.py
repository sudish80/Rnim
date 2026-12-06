#!/usr/bin/env python3
"""Generate parity fixtures from a real Manim CE 0.19.1 installation (maintainer tool).

    python3 -m venv venv && venv/bin/pip install manim==0.19.1
    venv/bin/python tools/gen_parity_fixtures.py tests/parity/fixtures

Writes rate_functions.json, geometry.json and animations.json. rnim's tests compare against
them (crates/rnim-anim/tests/parity.rs, crates/rnim-mobject/tests/parity.rs).
"""
import json, sys, pathlib, math
import numpy as np
from manim import *
from manim.utils import rate_functions as rf

out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)

def tolist(a): return np.asarray(a, dtype=float).tolist()

# ---------------------------------------------------------------- rate functions
names = ["linear","smooth","smoothstep","smootherstep","smoothererstep","rush_into","rush_from","slow_into",
 "double_smooth","there_and_back","there_and_back_with_pause","running_start","wiggle","lingering",
 "exponential_decay"] + [n for n in dir(rf) if n.startswith("ease_")]
ts = [-0.5, 0.0, 0.05, 0.1, 0.25, 0.3333333333333333, 0.5, 0.6, 0.75, 0.9, 0.95, 1.0, 1.5]
(out/"rate_functions.json").write_text(json.dumps({n: [float(getattr(rf, n)(t)) for t in ts] for n in names} | {"_t": ts}))

# ---------------------------------------------------------------- geometry points
def label_sq(): return Square(side_length=0.4)
def sq(): return Square()
l1 = lambda: Line(ORIGIN, RIGHT*2)
l2 = lambda: Line(ORIGIN, UP*2)
circ = lambda: Circle()
def arrow_tip(shape): return Arrow(LEFT*2, RIGHT*2, tip_shape=shape)

def bracelabel():
    s = Square(); b = Brace(s, DOWN, 0.2); l = label_sq(); b.put_at_tip(l); return VGroup(s, b, l)

geo = {
 "Arc": lambda: Arc(radius=1.5, start_angle=0, angle=TAU*0.6),
 "ArcBetweenPoints": lambda: ArcBetweenPoints(LEFT*2, RIGHT*2, angle=TAU/3),
 "CurvedArrow": lambda: CurvedArrow(LEFT*2, RIGHT*2),
 "CurvedDoubleArrow": lambda: CurvedDoubleArrow(LEFT*2, RIGHT*2),
 "Circle": lambda: Circle(),
 "Dot": lambda: Dot(ORIGIN),
 "AnnotationDot": lambda: AnnotationDot(),
 "Ellipse": lambda: Ellipse(width=4, height=2),
 "AnnularSector": lambda: AnnularSector(inner_radius=1, outer_radius=2, angle=TAU/4, start_angle=0),
 "Sector": lambda: Sector(radius=2, angle=TAU/3, start_angle=0),
 "Annulus": lambda: Annulus(inner_radius=1, outer_radius=2),
 "CubicBezier": lambda: CubicBezier(LEFT*2, LEFT+UP*3, RIGHT+DOWN*3, RIGHT*2),
 "ArcPolygon": lambda: ArcPolygon(UP*1.5, DL*1.5, DR*1.5, angle=PI/4),
 "ArcPolygonFromArcs": lambda: ArcPolygonFromArcs(ArcBetweenPoints(LEFT*2, RIGHT*2, angle=PI/4), ArcBetweenPoints(RIGHT*2+UP, LEFT*2+UP, angle=PI/4)),
 "Line": lambda: Line(LEFT*3+DOWN, RIGHT*3+UP),
 "DashedLine": lambda: DashedLine(LEFT*3, RIGHT*3),
 "TangentLine": lambda: TangentLine(Circle(), alpha=0.125, length=3, d_alpha=1e-6),
 "Elbow": lambda: Elbow(width=1, angle=0),
 "Arrow": lambda: Arrow(LEFT*3, RIGHT*3),
 "Vector": lambda: Vector(RIGHT*2+UP*2),
 "DoubleArrow": lambda: DoubleArrow(LEFT*3, RIGHT*3),
 "Angle": lambda: Angle(l1(), l2(), radius=0.8),
 "RightAngle": lambda: RightAngle(l1(), l2(), length=0.6),
 "Polygon": lambda: Polygon(ORIGIN, RIGHT*2, UP*2, LEFT),
 "RegularPolygon": lambda: RegularPolygon(6),
 "Triangle": lambda: Triangle(),
 "Star": lambda: Star(5),
 "Polygram": lambda: Polygram([UL, UR, DR], [DL*0.5, UR*0.5, UL*0.5]),
 "RegularPolygram": lambda: RegularPolygram(6, density=2),
 "Rectangle": lambda: Rectangle(grid_xstep=1.0, grid_ystep=1.0),
 "Square": lambda: Square(),
 "RoundedRectangle": lambda: RoundedRectangle(width=4, height=2, corner_radius=0.5),
 "Cutout": lambda: Cutout(Square(side_length=4), Circle()),
 "ArrowTriangleFilledTip": lambda: arrow_tip(ArrowTriangleFilledTip),
 "ArrowTriangleTip": lambda: arrow_tip(ArrowTriangleTip),
 "ArrowCircleFilledTip": lambda: arrow_tip(ArrowCircleFilledTip),
 "ArrowCircleTip": lambda: arrow_tip(ArrowCircleTip),
 "ArrowSquareFilledTip": lambda: arrow_tip(ArrowSquareFilledTip),
 "ArrowSquareTip": lambda: arrow_tip(ArrowSquareTip),
 "StealthTip": lambda: arrow_tip(StealthTip),
 "Brace": lambda: VGroup(Square(), Brace(Square())),
 "BraceBetweenPoints": lambda: BraceBetweenPoints(LEFT*2+DOWN, RIGHT*2+UP),
 "BraceLabel": bracelabel,
 "ArcBrace": lambda: VGroup(Arc(radius=2, start_angle=0, angle=PI/2), ArcBrace(Arc(radius=2, start_angle=0, angle=PI/2), RIGHT)),
 "SurroundingRectangle": lambda: VGroup(Circle(), SurroundingRectangle(Circle())),
 "BackgroundRectangle": lambda: VGroup(BackgroundRectangle(Circle(), color=BLACK), Circle()),
 "Cross": lambda: Cross(Square()),
 "Underline": lambda: VGroup(Circle(), Underline(Circle())),
}
def poly_area(mob):
    total = 0.0
    for sub in mob.get_subpaths():
        pts = []
        for i in range(0, len(sub), 4):
            c = sub[i:i+4]
            for t in np.linspace(0, 1, 40, endpoint=False):
                pts.append(bezier(c)(t))
        pts = np.array(pts); x, y = pts[:,0], pts[:,1]
        total += 0.5*np.sum(x*np.roll(y,-1) - np.roll(x,-1)*y)
    return abs(total)
def disc(dx, r=1): return Circle(radius=r).shift(RIGHT*dx)
bools = {
 "Union": lambda: Union(disc(-0.5), disc(0.5)),
 "Intersection": lambda: Intersection(disc(-0.5), disc(0.5)),
 "Difference": lambda: Difference(disc(-0.5), disc(0.5)),
 "Exclusion": lambda: Exclusion(disc(-0.5), disc(0.5)),
}
G = {}
for name, fn in geo.items():
    m = fn()
    if m is None: continue
    G[name] = [tolist(s.points) for s in m.family_members_with_points()]
areas = {n: float(poly_area(fn())) for n, fn in bools.items()}
(out/"geometry.json").write_text(json.dumps({"points": G, "areas": areas}))

# ---------------------------------------------------------------- animation states
scene = Scene()
ALPHAS = [0.0, 0.1, 0.5, 0.9, 1.0]
def rec(mob):
    fam = mob.family_members_with_points()
    return [{"points": tolist(s.points),
             "fill": tolist(s.fill_rgbas) if hasattr(s, "fill_rgbas") else [],
             "stroke": tolist(s.stroke_rgbas) if hasattr(s, "stroke_rgbas") else [],
             "stroke_width": float(s.stroke_width) if hasattr(s, "stroke_width") else 0.0} for s in fam]

def s_fill(m, c, o): return m.set_fill(c, opacity=o)
cases = {}
def case(name):
    def deco(f): cases[name] = f; return f
    return deco
@case("create_circle")
def _(): m = Circle(); return Create(m), [m]
@case("create_vgroup")
def _(): g = VGroup(Square().shift(LEFT*2), Circle().shift(RIGHT*2)); return Create(g), [g]
@case("uncreate_square")
def _(): m = Square(); return Uncreate(m), [m]
@case("draw_border_square")
def _(): m = Square().set_fill(BLUE, 0.8); return DrawBorderThenFill(m), [m]
@case("fadein_square")
def _(): m = Square().set_fill(PINK, 0.5); return FadeIn(m), [m]
@case("fadein_shift_scale")
def _(): m = Circle(); return FadeIn(m, shift=UP, scale=0.5), [m]
@case("fadeout_star")
def _(): m = Star().set_fill(YELLOW, 1); return FadeOut(m), [m]
@case("grow_center")
def _(): m = Square(); return GrowFromCenter(m), [m]
@case("grow_point")
def _(): m = Circle(); return GrowFromPoint(m, 2*RIGHT), [m]
@case("grow_edge")
def _(): m = Square(); return GrowFromEdge(m, DOWN), [m]
@case("grow_arrow")
def _(): m = Arrow(LEFT, RIGHT); return GrowArrow(m), [m]
@case("spin_in")
def _(): m = Square(); return SpinInFromNothing(m), [m]
@case("rotating_square")
def _(): m = Square(); return Rotating(m, rate_func=linear), [m]
@case("rotate_triangle")
def _(): m = Triangle(); return Rotate(m, PI/2), [m]
@case("rotate_about")
def _(): m = Square(); return Rotate(m, angle=PI, about_point=2*RIGHT), [m]
@case("transform_square_circle")
def _(): a = Square(); return Transform(a, Circle()), [a]
@case("transform_circle_star")
def _(): a = Circle(); return Transform(a, Star()), [a]
@case("transform_line_square")
def _(): a = Line(); return Transform(a, Square()), [a]
@case("animate_shift_scale")
def _(): m = Square(); return m.animate.shift(RIGHT*2).scale(0.5), [m]
@case("animate_style")
def _(): m = Square(); return m.animate.set_fill(PINK, 0.5).set_stroke(BLUE, 8), [m]
@case("animate_arrow_scale")
def _(): m = Arrow(LEFT, RIGHT); return m.animate.scale(2), [m]
@case("move_along_path")
def _(): d = Dot(); return MoveAlongPath(d, Circle(radius=2)), [d]
@case("homotopy")
def _(): m = Square(); return Homotopy(lambda x, y, z, t: (x + t, y + 0.5*t*x, z), m), [m]
@case("move_to_target")
def _():
    m = Square(); m.generate_target(); m.target.shift(UP*2).set_color(GREEN); return MoveToTarget(m), [m]
@case("restore")
def _():
    m = Square(); m.save_state(); m.shift(RIGHT*3).set_color(RED); return Restore(m), [m]
@case("group_parallel")
def _():
    a, b = Square(), Circle().shift(DOWN*3)
    return AnimationGroup(a.animate.shift(RIGHT), b.animate(run_time=2).shift(RIGHT)), [a, b]
@case("succession")
def _():
    # Two different mobjects: Manim's `.animate` computes its target eagerly, rnim's at begin.
    a, c = Square(), Circle().shift(DOWN*3)
    return Succession(a.animate.shift(RIGHT), c.animate.shift(UP)), [a, c]
@case("lagged_start")
def _():
    ds = [Dot(RIGHT*i) for i in range(3)]
    return LaggedStart(*[FadeIn(d) for d in ds]), ds

# ---- Phase 4 ----
def recfam(*mobs): return mobs
@case("clockwise_transform")
def _(): a = Square(); return ClockwiseTransform(a, Circle().shift(RIGHT*2)), [a]
@case("counterclockwise_transform")
def _(): a = Square(); return CounterclockwiseTransform(a, Triangle().shift(RIGHT*2)), [a]
@case("apply_pointwise_function")
def _(): m = Square(); return ApplyPointwiseFunction(lambda p: np.array([p[0] + 0.3*p[1]**2, np.sin(p[1]) , p[2]]), m), [m]
@case("apply_matrix")
def _(): m = Square(); return ApplyMatrix([[1, 0.5], [0, 1]], m), [m]
@case("apply_complex_function")
def _(): m = Square().scale(0.5); return ApplyComplexFunction(lambda z: z**2, m), [m]
@case("apply_function")
def _(): m = Square(); return ApplyFunction(lambda mob: mob.shift(UP).scale(0.5), m), [m]
@case("fade_to_color")
def _(): m = Square(); return FadeToColor(m, GREEN), [m]
@case("scale_in_place")
def _(): m = Square(); return ScaleInPlace(m, 2), [m]
@case("shrink_to_center")
def _(): m = Triangle(); return ShrinkToCenter(m), [m]
@case("cyclic_replace")
def _():
    a, b, c = Square().shift(LEFT*3), Circle(), Triangle().shift(RIGHT*3)
    return CyclicReplace(a, b, c), [a, b, c]
@case("swap")
def _():
    a, b = Square().shift(LEFT*2), Circle().shift(RIGHT*2)
    return Swap(a, b), [a, b]
@case("fade_transform")
def _():
    a, b = Square(), Circle().shift(RIGHT*3).scale(0.5)
    anim = FadeTransform(a, b); return anim, [anim.mobject]
@case("fade_transform_pieces")
def _():
    a = VGroup(Square(), Circle().shift(RIGHT*2)); b = VGroup(Triangle().shift(UP*2), Square().shift(DOWN*2), Dot())
    anim = FadeTransformPieces(a, b); return anim, [anim.mobject]
@case("indicate")
def _(): m = Square(); return Indicate(m), [m]
@case("focus_on")
def _():
    anim = FocusOn(2*RIGHT + UP); return anim, [anim.mobject]
@case("flash")
def _():
    anim = Flash(ORIGIN); return anim, [anim.lines]
@case("show_passing_flash")
def _(): m = Circle(); return ShowPassingFlash(m), [m]
@case("passing_flash_thinning")
def _():
    m = Circle(); anim = ShowPassingFlashWithThinningStrokeWidth(m)
    return anim, [a.mobject for a in anim.animations]
@case("apply_wave")
def _(): m = Square(); return ApplyWave(m), [m]
@case("wiggle")
def _(): m = Square(); return Wiggle(m), [m]
@case("circumscribe")
def _():
    m = Square(); anim = Circumscribe(m); return anim, [anim.animations[0].mobject]
@case("circumscribe_circle_fade")
def _():
    m = Square(); anim = Circumscribe(m, shape=Circle, fade_in=True, fade_out=True); return anim, [anim.animations[0].mobject]
@case("blink")
def _(): m = Square().set_fill(BLUE, 0.5); return Blink(m), [m]
@case("broadcast")
def _():
    m = Circle(); anim = Broadcast(m); return anim, [a.mobject for a in anim.animations]
@case("show_increasing_subsets")
def _():
    g = VGroup(*[Dot(RIGHT*i) for i in range(4)]); return ShowIncreasingSubsets(g), [g]
@case("show_submobjects_one_by_one")
def _():
    ds = [Dot(RIGHT*i) for i in range(4)]; anim = ShowSubmobjectsOneByOne(ds); return anim, [anim.mobject]
@case("spiral_in")
def _():
    g = VGroup(Square(), Circle().shift(RIGHT*2), Triangle().shift(LEFT*2)); return SpiralIn(g), [g]
@case("update_from_func")
def _(): m = Square(); return UpdateFromFunc(m, lambda mob: mob.shift(UP*0.1)), [m]
@case("update_from_alpha_func")
def _(): m = Square().set_fill(BLUE, 1); return UpdateFromAlphaFunc(m, lambda mob, a: mob.set_opacity(a)), [m]
@case("maintain_position")
def _():
    m = Square(); t = Dot(LEFT*3); anim = MaintainPositionRelativeTo(m, t); t.shift(UP*2); return anim, [m]
@case("change_speed")
def _():
    m = Circle(); return ChangeSpeed(Create(m), speedinfo={0.3: 1, 0.4: 0.1, 0.6: 0.1, 1: 1}, rate_func=linear, affects_speed_updaters=False), [m]
@case("transform_matching_shapes")
def _():
    a = VGroup(Square(), Circle().shift(RIGHT*2)); b = VGroup(Circle().shift(LEFT*2).scale(1.0), Star().shift(RIGHT))
    anim = TransformMatchingShapes(a, b); return anim, [a, b]

A = {}
for name, f in cases.items():
    A[name] = {}
    for alpha in ALPHAS:
        anim, mobs = f()
        if hasattr(anim, 'build') and not isinstance(anim, Animation):
            anim = anim.build()
        anim._setup_scene(scene)
        anim.begin()
        anim.update_mobjects(0)   # the scene loop updates mobjects (FocusOn's target updater) first
        anim.interpolate(alpha)
        A[name][repr(alpha)] = [rec(m) for m in mobs]
(out/"animations.json").write_text(json.dumps({"alphas": ALPHAS, "cases": A}))
print("wrote", [p.name for p in out.glob("*.json")])
