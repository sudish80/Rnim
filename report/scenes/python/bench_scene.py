"""Benchmark scene: `manim -ql bench_scene.py Bench100` etc.
Quality is taken from the CLI flag; scene content mirrors bench_scene.rs."""
import math
import sys

from manim import *

N = int(sys.argv[-1]) if sys.argv[-1].isdigit() else 100


class Bench(Scene):
    def construct(self):
        n = N
        secs = 3.0
        title = Text("Benchmark", font_size=48).to_edge(UP, buff=0.5)
        self.play(FadeIn(title), run_time=0.5)
        dots = VGroup(
            *[
                Dot(radius=0.15, color=WHITE).move_to(
                    [3 * math.cos(2 * PI * i / n), 3 * math.sin(2 * PI * i / n), 0]
                )
                for i in range(n)
            ]
        )
        self.play(Create(dots), run_time=secs * 0.6)
        sq = Square(side_length=3.0, color=RED, stroke_width=2)
        self.play(Transform(dots, sq), run_time=secs * 0.4)
