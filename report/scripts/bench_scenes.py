#!/usr/bin/env python3
"""Per-scene render-time breakdown (the 13 comparison scenes), 5 runs each."""
import csv, os, subprocess, sys
sys.path.insert(0, os.path.dirname(__file__))
import bench

SCENES = ['Letters', 'Numbers', 'Math', 'ShapesBasic', 'ShapesArrows', 'Colors',
          'Positioning', 'Transforms', 'Creation', 'FadeGrow', 'Graphs',
          'Objects', 'Output']
RUNS = 5

with open('report/data/bench_scenes.csv', 'w', newline='') as fh:
    w = csv.writer(fh)
    w.writerow(['library', 'scene', 'run', 'wall_s', 'cpu_pct', 'rss_kb', 'out_bytes'])
    for scene in SCENES:
        for run in range(RUNS):
            out = f'media/videos/all_scenes/720p30/{scene}.mp4'
            if os.path.exists(out):
                os.remove(out)
            d = bench.timed(['manim', '-qm', '--disable_caching', '-o', scene,
                             'report/scenes/python/all_scenes.py', scene], out)
            w.writerow(['manim', scene, run, d['wall_s'], d['cpu_pct'], d['rss_kb'], d['out_bytes']])
            fh.flush()
            print('manim', scene, run, d['wall_s'], flush=True)
        for run in range(RUNS):
            out = f'report/videos/rust/720p30/{scene}.mp4'
            if os.path.exists(out):
                os.remove(out)
            d = bench.timed(['target/release/examples/report_scenes', scene], out)
            w.writerow(['rnim', scene, run, d['wall_s'], d['cpu_pct'], d['rss_kb'], d['out_bytes']])
            fh.flush()
            print('rnim', scene, run, d['wall_s'], flush=True)
print('done')
