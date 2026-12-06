#!/usr/bin/env python3
"""Benchmark driver: 5 runs per configuration, wall time + peak RSS + CPU%.

Writes:
  report/data/bench_quality.csv   (quality sweep, both libraries)
  report/data/bench_scaling.csv   (object-count sweep, both libraries)
  report/data/bench_startup.csv   (startup/import/init, both libraries)

Each row: library, config, run, wall_s, max_rss_kb, cpu_pct, out_bytes, frames.
The mean/std summary is computed by charts/summary step (and the report tables).
"""
import csv
import os
import re
import subprocess
import sys
import time

RUNS = 5
SCENE = 'report/scenes/python/bench_scene.py'
RUST = 'target/release/examples/bench_scene'
RUST_START = 'target/release/examples/bench_startup'

QUALITIES = [
    # (manim flags, rnim args, tag)
    (['-ql'], ['low'], '480p15'),
    (['-qm'], ['medium'], '720p30'),
    (['-qh'], ['high'], '1080p60'),
    (['-ql', '--resolution', '480,854'], ['vertical'], '480p15v'),
]

SCALING = [10, 100, 500, 1000, 5000]

TIME_RE = re.compile(r'Elapsed \(wall clock\) time .*?: ([\d:.]+|[\d.]+)')
CPU_RE = re.compile(r'Percent of CPU this job (?:got|spent): ([\d.]+)%')
RSS_RE = re.compile(r'Maximum resident set size \(kbytes\): (\d+)')


def parse_time_v(stderr):
    wall = None
    for m in TIME_RE.finditer(stderr):
        wall = m.group(1)
    cpu = CPU_RE.search(stderr)
    rss = RSS_RE.search(stderr)
    def to_s(t):
        if t is None:
            return None
        if ':' in t:
            parts = [float(p) for p in t.split(':')]
            v = 0.0
            for p in parts:
                v = v * 60 + p
            return v
        return float(t)
    return to_s(wall), float(cpu.group(1)) if cpu else None, int(rss.group(1)) if rss else None


def size_of(path):
    try:
        return os.path.getsize(path)
    except OSError:
        return None


def frames_of(path):
    r = subprocess.run(['ffprobe', '-v', 'error', '-count_frames', '-select_streams', 'v:0',
                        '-show_entries', 'stream=nb_read_frames', '-of', 'csv=p=0', path],
                       capture_output=True, text=True)
    try:
        return int(r.stdout.strip())
    except ValueError:
        return None


def timed(cmd, out_path):
    """Run cmd under /usr/bin/time -v; return (wall_s, cpu_pct, rss_kb, out_bytes, frames)."""
    r = subprocess.run(['/usr/bin/time', '-v'] + cmd, capture_output=True, text=True)
    wall, cpu, rss = parse_time_v(r.stderr)
    return {
        'wall_s': wall, 'cpu_pct': cpu, 'rss_kb': rss,
        'out_bytes': size_of(out_path) if out_path else None,
        'frames': frames_of(out_path) if out_path and out_path.endswith('.mp4') else None,
        'rc': r.returncode,
    }


def rows_quality():
    for flags, rargs, tag in QUALITIES:
        for run in range(RUNS):
            # manim
            out = f'media/videos/bench_scene/{tag if tag != "480p15v" else "480p15"}/Bench100.mp4'
            if os.path.exists(out):
                os.remove(out)
            d = timed(['manim', *flags, '--disable_caching', '-o', 'Bench100', SCENE, 'Bench', '100'], out)
            yield {'library': 'manim', 'config': tag, 'run': run, **d}
            # rnim
            out = f'report/bench/videos/rust/{tag}/bench_100.mp4'
            if os.path.exists(out):
                os.remove(out)
            d = timed([RUST, rargs[0], '100', '3'], out)
            yield {'library': 'rnim', 'config': tag, 'run': run, **d}


def rows_scaling():
    for n in SCALING:
        for run in range(RUNS):
            out = 'media/videos/bench_scene/480p15/Bench100.mp4'
            if os.path.exists(out):
                os.remove(out)
            d = timed(['manim', '-ql', '--disable_caching', '-o', 'Bench100', SCENE, 'Bench', str(n)], out)
            yield {'library': 'manim', 'config': f'n={n}', 'run': run, **d}
            out = 'report/bench/videos/rust/480p15/bench_100.mp4'
            if os.path.exists(out):
                os.remove(out)
            d = timed([RUST, 'low', str(n), '3'], out)
            yield {'library': 'rnim', 'config': f'n={n}', 'run': run, **d}


def rows_startup():
    for run in range(RUNS):
        d = timed(['python3', '-c', 'import manim'], None)
        yield {'library': 'manim', 'config': 'import', 'run': run, **d}
        d = timed(['python3', '-c', 'import manim; manim.Scene()'], None)
        yield {'library': 'manim', 'config': 'Scene init', 'run': run, **d}
        d = timed([RUST_START], None)
        yield {'library': 'rnim', 'config': 'Scene init', 'run': run, **d}


def main():
    os.makedirs('report/data', exist_ok=True)
    stages = [('quality', rows_quality), ('scaling', rows_scaling), ('startup', rows_startup)]
    only = sys.argv[1:] if len(sys.argv) > 1 else None
    for name, gen in stages:
        if only and name not in only:
            continue
        path = f'report/data/bench_{name}.csv'
        with open(path, 'w', newline='') as fh:
            w = csv.writer(fh)
            w.writerow(['library', 'config', 'run', 'wall_s', 'cpu_pct', 'rss_kb', 'out_bytes', 'frames', 'rc'])
            for row in gen():
                w.writerow([row['library'], row['config'], row['run'], row['wall_s'],
                            row['cpu_pct'], row['rss_kb'], row['out_bytes'], row['frames'], row['rc']])
                fh.flush()
                print(name, row['library'], row['config'], row['run'], row['wall_s'], flush=True)
    print('done')


if __name__ == '__main__':
    main()
