"""Manim CE 0.18.0 comparison scenes.

Each class renders one feature group; the same content is implemented in
report/scenes/rust (rnim) and both are rendered at 720p30.
Render: manim -qm report/scenes/python/all_scenes.py <SceneName>... [--disable_caching]
"""
from manim import *

# 1. LETTERS ----------------------------------------------------------------
class Letters(Scene):
    def construct(self):
        t1 = Text("Rust", font="DejaVu Serif", weight=BOLD, font_size=48, color=BLUE)
        t2 = Text("Manim", font="DejaVu Sans", slant=ITALIC, font_size=48, color=RED)
        t3 = Text("graphics", font_size=48, color=GREEN)
        g = VGroup(t1, t2, t3).arrange(DOWN, buff=0.5)
        self.play(FadeIn(g, run_time=0.8))
        self.play(Indicate(t1, run_time=0.8))
        self.wait(0.4)

# 2. NUMBERS ----------------------------------------------------------------
class Numbers(Scene):
    def construct(self):
        num = DecimalNumber(0, num_decimal_places=0, font_size=72)
        self.play(FadeIn(num, run_time=0.4))
        self.play(ChangeDecimalToValue(num, 10), run_time=1.6)
        self.wait(0.5)

# 3. MATH / LATEX -----------------------------------------------------------
class Math(Scene):
    def construct(self):
        eq = MathTex(r"x^2 + y^2 = r^2", substrings_to_isolate=["x", "y", "r"])
        eq.set_color_by_tex("x", RED)
        eq.set_color_by_tex("y", GREEN)
        eq.set_color_by_tex("r", BLUE)
        self.play(FadeIn(eq, run_time=0.6))
        self.play(Indicate(eq, run_time=1.0))
        self.wait(0.4)

# 4. SHAPES (BASIC) ----------------------------------------------------------
class ShapesBasic(Scene):
    def construct(self):
        s1 = Circle(radius=0.5, color=RED)
        s2 = Square(side_length=1.0, color=BLUE)
        s3 = Rectangle(width=1.4, height=0.8, color=GREEN)
        s4 = Triangle().scale(0.5).set_color(YELLOW)
        s5 = Ellipse(width=1.2, height=0.7, color=PURPLE)
        s6 = RegularPolygon(6, radius=0.55, color=ORANGE)
        s7 = Star(outer_radius=0.5, color=TEAL)
        g = VGroup(s1, s2, s3, s4, s5, s6, s7).arrange(RIGHT, buff=0.35).scale(0.9)
        self.play(Create(g), run_time=2.0)
        self.wait(0.6)

# 5. SHAPES (ARROWS / ADVANCED) ----------------------------------------------
class ShapesArrows(Scene):
    def construct(self):
        a1 = Arc(radius=0.8, start_angle=0, angle=PI / 2, color=RED)
        a2 = Annulus(inner_radius=0.3, outer_radius=0.6, color=BLUE).set_fill(BLUE, 0.5)
        a3 = AnnularSector(inner_radius=0.3, outer_radius=0.7, angle=PI / 2, color=GREEN)
        a4 = Arrow(LEFT * 0.6, RIGHT * 0.6, color=YELLOW)
        a5 = DoubleArrow(UP * 0.4, DOWN * 0.4, color=PURPLE)
        a6 = DashedLine(LEFT * 0.4 + DOWN * 1.2, RIGHT * 0.4 + DOWN * 1.2, color=ORANGE)
        a7 = Brace(Line(LEFT * 0.3 + DOWN * 2.0, RIGHT * 0.3 + DOWN * 2.0), UP, color=WHITE)
        g = VGroup(a1, a2, a3, a4, a5, a6, a7).arrange(RIGHT, buff=0.4).scale(0.85)
        self.play(Create(g), run_time=2.0)
        self.wait(0.6)

# 6. COLORS / STYLING ---------------------------------------------------------
class Colors(Scene):
    def construct(self):
        c1 = Circle(radius=0.5).set_fill(RED, 1.0).set_stroke(WHITE, 3)
        c2 = Circle(radius=0.5).set_fill(BLUE, 0.4)
        c3 = Circle(radius=0.5).set_fill(color=[RED, BLUE], opacity=1.0)
        c4 = Square(side_length=1.0).set_stroke(color=GREEN, width=6).set_fill(opacity=0)
        c5 = Circle(radius=0.5).set_fill(YELLOW, 0.8).set_stroke(PURPLE, 2)
        g = VGroup(c1, c2, c3, c4, c5).arrange(RIGHT, buff=0.5)
        self.play(FadeIn(g), run_time=1.0)
        self.play(FadeToColor(c1, ORANGE), run_time=0.8)
        self.wait(0.4)

# 7. POSITIONING ---------------------------------------------------------------
class Positioning(Scene):
    def construct(self):
        red = Square(side_length=0.8, color=RED).to_edge(UP, buff=0.3)
        blue = Square(side_length=0.8, color=BLUE).to_edge(LEFT, buff=0.3)
        green = Square(side_length=0.8, color=GREEN).next_to(blue, RIGHT, buff=0.4)
        row = VGroup(Dot(color=YELLOW), Dot(color=ORANGE)).arrange(RIGHT, buff=0.4)
        row.to_edge(DOWN, buff=0.4)
        self.play(FadeIn(red), FadeIn(blue), FadeIn(green), FadeIn(row), run_time=0.8)
        self.play(red.animate.move_to(ORIGIN), run_time=0.8)
        self.wait(0.4)

# 8. TRANSFORMS -----------------------------------------------------------------
class Transforms(Scene):
    def construct(self):
        c = Circle(radius=0.9, color=RED).set_fill(RED, 0.3)
        self.play(FadeIn(c), run_time=0.4)
        sq = Square(side_length=1.5, color=BLUE).set_fill(BLUE, 0.3)
        self.play(Transform(c, sq), run_time=0.9)
        tri = Triangle().scale(0.7).set_color(GREEN)
        self.play(ReplacementTransform(c, tri), run_time=0.9)
        star = Star(outer_radius=0.8, color=ORANGE)
        self.play(FadeTransform(tri, star), run_time=0.9)
        self.wait(0.4)

# 9. CREATION ANIMATIONS ----------------------------------------------------------
class Creation(Scene):
    def construct(self):
        c = Circle(radius=0.7, color=RED)
        self.play(Create(c), run_time=0.9)
        s = Square(side_length=1.2, color=BLUE).shift(RIGHT * 2.2)
        self.play(DrawBorderThenFill(s), run_time=0.9)
        p = Polygon(*[np.array([np.cos(t), np.sin(t), 0]) for t in np.linspace(0, 2 * PI, 5, endpoint=False)]).shift(LEFT * 2.2).set_color(GREEN)
        self.play(Uncreate(p), run_time=0.9)
        self.play(Uncreate(s), run_time=0.7)
        self.play(Uncreate(c), run_time=0.7)
        self.wait(0.3)

# 10. FADE / GROW / SPIN -----------------------------------------------------------
class FadeGrow(Scene):
    def construct(self):
        d = Dot(color=YELLOW).shift(LEFT * 2.0)
        self.play(GrowFromCenter(d), run_time=0.7)
        a = Arrow(ORIGIN, RIGHT * 2.0, color=BLUE)
        self.play(GrowArrow(a), run_time=0.7)
        t = Text("spin", font_size=36, color=RED).shift(RIGHT * 2.0 + DOWN)
        self.play(SpinInFromNothing(t), run_time=0.8)
        self.play(FadeOut(d), FadeOut(a), FadeOut(t), run_time=0.7)
        self.wait(0.3)

# 11. GRAPHS -------------------------------------------------------------------------
class Graphs(Scene):
    def construct(self):
        axes = Axes(x_range=[-3, 3, 1], y_range=[-1, 6, 1], x_length=5.5, y_length=4.0)
        curve = axes.plot(lambda x: x ** 2, color=RED)
        self.play(Create(axes), run_time=0.8)
        self.play(Create(curve), run_time=1.0)
        tracker = ValueTracker(-2.5)
        dot = always_redraw(lambda: Dot(axes.c2p(tracker.get_value(), tracker.get_value() ** 2), color=YELLOW))
        self.add(dot)
        self.play(tracker.animate.set_value(2.5), run_time=1.2)
        self.wait(0.4)

# 12. OBJECTS / GROUPS -----------------------------------------------------------------
class Objects(Scene):
    def construct(self):
        rows = VGroup(
            Text("first row", font_size=32, color=BLUE),
            Text("second row", font_size=32, color=RED),
        ).arrange(DOWN, buff=0.5)
        brace = Brace(rows, LEFT, color=WHITE)
        label = brace.get_text("group")
        dot = LabeledDot("L", point=RIGHT * 2.0)
        self.play(FadeIn(rows), GrowFromCenter(brace), FadeIn(label), FadeIn(dot), run_time=1.2)
        self.wait(0.6)

# 13. OUTPUT ---------------------------------------------------------------------------
class Output(Scene):
    def construct(self):
        c = Circle(radius=0.8, color=BLUE)
        self.play(Create(c), run_time=1.0)
        self.play(FadeOut(c), run_time=0.5)
