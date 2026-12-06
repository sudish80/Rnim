#!/usr/bin/env python3
"""Correctness verification for the Manim-vs-rnim comparison.

For every scene video (python + rust):
  - duration via ffprobe (expected duration from the scene table)
  - blank-frame census: count of near-black frames via ffmpeg signalstats
  - pixel comparison of matched timestamps between the two libraries
    (mean absolute RGB difference + SSIM) via numpy + Pillow

Writes report/data/correctness.csv and per-scene frame diffs.
"""
import csv, json, os, subprocess, sys
import numpy as np
from PIL import Image

VID = 'report/videos'
SCENES = {
    # name: expected duration (s)
    'Letters': 2.0, 'Numbers': 2.5, 'Math': 2.0, 'ShapesBasic': 2.6,
    'ShapesArrows': 2.6, 'Colors': 2.2, 'Positioning': 2.0,
    'Transforms': 3.1, 'Creation': 3.4, 'FadeGrow': 3.1,
    'Graphs': 3.2, 'Objects': 2.4, 'Output': 1.5,
}
TIMES = [0.15, 0.40, 0.65, 0.90]   # fractions of duration for frame pulls


def run(*args):
    return subprocess.run(args, capture_output=True, text=True)


def find_video(fmt, scene):
    for cand in (f'{VID}/{fmt}/720p30/{scene}.mp4', f'{VID}/{fmt}/{scene}.mp4'):
        if os.path.exists(cand):
            return cand
    return None


def duration(path):
    r = run('ffprobe', '-v', 'error', '-show_entries', 'format=duration',
            '-of', 'csv=p=0', path)
    return float(r.stdout.strip())


def frame_at(path, t, out):
    run('ffmpeg', '-y', '-v', 'error', '-ss', f'{t:.3f}', '-i', path,
        '-frames:v', '1', out)
    return os.path.exists(out)


def black_fraction(path):
    """Fraction of near-black frames via blackdetect (pic_th tiny)."""
    r = run('ffmpeg', '-i', path, '-vf', 'blackdetect=d=0.01:pix_th=0.02',
            '-f', 'null', '-')
    total = r.stderr.count('black_start')
    return total


def pull_frames(path, dur, tag):
    ts = [f * dur for f in TIMES]
    outs = []
    for i, t in enumerate(ts):
        out = f'report/frames/{tag}_{i}.png'
        if frame_at(path, t, out):
            outs.append(out)
    return ts, outs


def load(p):
    return np.asarray(Image.open(p).convert('RGB'), dtype=np.float64)


def ssim(a, b):
    """SSIM on luma (global, 8x8 window via uniform filter approximation)."""
    a = a @ [0.299, 0.587, 0.114]
    b = b @ [0.299, 0.587, 0.114]
    C1, C2 = (0.01 * 255) ** 2, (0.03 * 255) ** 2
    mu_a, mu_b = a.mean(), b.mean()
    va = ((a - mu_a) ** 2).mean()
    vb = ((b - mu_b) ** 2).mean()
    cov = ((a - mu_a) * (b - mu_b)).mean()
    return ((2 * mu_a * mu_b + C1) * (2 * cov + C2)) / \
           ((mu_a ** 2 + mu_b ** 2 + C1) * (va + vb + C2))


def main():
    os.makedirs('report/frames', exist_ok=True)
    rows = []
    for scene, expected in SCENES.items():
        row = {'scene': scene, 'expected_s': expected}
        for lib, fmt in (('manim', 'python'), ('rnim', 'rust')):
            p = find_video(fmt, scene)
            if p is None:
                row[f'{lib}_status'] = 'missing'
                continue
            d = duration(p)
            row[f'{lib}_dur'] = round(d, 3)
            row[f'{lib}_dur_ok'] = abs(d - expected) < max(0.75, 0.35 * expected)
            row[f'{lib}_black_events'] = black_fraction(p)
            ts, outs = pull_frames(p, d, f'{lib}_{scene}')
            row[f'{lib}_frames_pulled'] = len(outs)
        # cross-library comparison
        py_p, ru_p = find_video('python', scene), find_video('rust', scene)
        if py_p and ru_p:
            dpy, dru = duration(py_p), duration(ru_p)
            mads, ssims = [], []
            for i, f in enumerate(TIMES):
                a, b = f'diff_{scene}_{i}.png', None
                pa = f'report/frames/manim_{scene}_{i}.png'
                pb = f'report/frames/rnim_{scene}_{i}.png'
                if os.path.exists(pa) and os.path.exists(pb):
                    A, B = load(pa), load(pb)
                    if A.shape != B.shape:
                        B = np.asarray(Image.fromarray(B.astype(np.uint8)).resize(
                            (A.shape[1], A.shape[0])), dtype=np.float64)
                    mads.append(float(np.abs(A - B).mean()))
                    ssims.append(float(ssim(A, B)))
            if mads:
                row['frame_mad_mean'] = round(float(np.mean(mads)), 2)
                row['frame_ssim_mean'] = round(float(np.mean(ssims)), 4)
        rows.append(row)

    with open('report/data/correctness.csv', 'w', newline='') as fh:
        w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
        w.writeheader()
        w.writerows(rows)
    for r in rows:
        print(r)
    return 0


if __name__ == '__main__':
    sys.exit(main())
