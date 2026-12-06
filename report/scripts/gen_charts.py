#!/usr/bin/env python3
"""Emit pure-TikZ chart snippets into report/charts/*.tex from CSVs."""
import csv, os, statistics as st

D='report/data'; O='report/charts'; os.makedirs(O, exist_ok=True)
M='manimcolor'; R='rnimcolor'

def rows(name):
    return list(csv.DictReader(open(f'{D}/{name}.csv')))

def mean(rows, lib, cfg, key='wall_s'):
    xs=[float(r[key]) for r in rows if r.get('library')==lib and r.get('config')==cfg and r.get(key)]
    if not xs: return None,None
    return st.mean(xs), (st.stdev(xs) if len(xs)>1 else 0.0)

def axis_header(w, H, ylabel, ymax=None, xticks=None, xlabel=None):
    t=[f"\\begin{{tikzpicture}}",
       f"  \\draw[very thick, themegrey!70!black] (0,0) -- (0,{H:.2f}) node[left, font=\\footnotesize] {{{ylabel}}};"
       f"  \\draw[very thick, themegrey!70!black] (0,0) -- ({w:.2f},0);"]
    if ymax:
        for k in range(5):
            v=ymax*k/4; yp=H*k/4
            t.append(f"  \\draw[themegrey!15] (0,{yp:.2f}) -- ({w:.2f},{yp:.2f});")
            t.append(f"  \\node[font=\\scriptsize, anchor=east] at (-0.12,{yp:.2f}) {{{v:.0f}}};")
    if xticks:
        for lab,x in xticks:
            t.append(f"  \\draw[themegrey!70!black] ({x:.2f},-0.08) -- ({x:.2f},0);")
            t.append(f"  \\node[font=\\footnotesize, anchor=north east, rotate=45] at ({x:.2f},-0.14) {{{lab}}};")
    if xlabel:
        t.append(f"  \\node[font=\\footnotesize] at ({w/2:.2f},-{0.95}) {{{xlabel}}};")
    t.append("  \\begin{scope}[every node/.style={font=\\scriptsize}]")
    return "\n".join(t)+"\n"

def bars(labels, mvals, rvals, merrs, rerrs, w=9.2, H=5.6, ymax=None, ylabel='wall time (s)', fname='chart', xlabel=None):
    ymax = ymax or (max([v for v in mvals+rvals if v is not None] or [1])*1.25)
    step = w/(len(labels)*2+1)
    out=[axis_header(w,H,ylabel,ymax=ymax,
        xticks=[(lab, step*(2*i+2)) for i,lab in enumerate(labels)], xlabel=xlabel)]
    for i,(mv,rv) in enumerate(zip(mvals,rvals)):
        bx = step*(2*i+2)
        my = mv/ymax*H if mv is not None else None
        ry = rv/ymax*H if rv is not None else None
        if mv is not None:
            out.append(f"    \\fill[{M}!80] ({bx-step*0.9:.2f},0) rectangle ({bx-step*0.3:.2f},{my:.2f});")
            out.append(f"    \\draw[{M}!80!black] ({bx-step*0.9:.2f},0) rectangle ({bx-step*0.3:.2f},{my:.2f});")
        if rv is not None:
            out.append(f"    \\fill[{R}!80] ({bx-step*0.3:.2f},0) rectangle ({bx+step*0.9:.2f},{ry:.2f});")
            out.append(f"    \\draw[{R}!60!black] ({bx-step*0.3:.2f},0) rectangle ({bx+step*0.9:.2f},{ry:.2f});")
    out.append("\\end{scope}\n\\end{tikzpicture}")
    open(f'{O}/{fname}.tex','w').write("\n".join(out))
    print('wrote', fname)

def simple_bars(labels, vals, ymax, fname, ylabel, col=R, border=f'{R}!60!black', fmt='{:.2f}', w=9.0, H=5.6):
    step = w/(len(labels)*1.5+1); yscale = H/ymax
    out=[f"\\begin{{tikzpicture}}",
         f"  \\draw[very thick, themegrey!70!black] (0,0) -- (0,{H:.2f}) node[left, font=\\footnotesize] {{{ylabel}}};"
         f"  \\draw[very thick, themegrey!70!black] (0,0) -- ({w:.2f},0);"]
    for k in range(5):
        v=ymax*k/4; yp=H*k/4
        out.append(f"  \\draw[themegrey!15] (0,{yp:.2f}) -- ({w:.2f},{yp:.2f});")
        out.append(f"  \\node[font=\\scriptsize, anchor=east] at (-0.12,{yp:.2f}) {{{v:.0f}}};")
    for i,(lab,v) in enumerate(zip(labels,vals)):
        bx = step*(i*1.5+1); h = v*yscale
        out.append(f"    \\fill[{col}!70] ({bx-0.32:.2f},0) rectangle ({bx+0.32:.2f},{h:.2f});")
        out.append(f"    \\draw[{border}] ({bx-0.32:.2f},0) rectangle ({bx+0.32:.2f},{h:.2f});")
        out.append(f"  \\node[font=\\footnotesize, anchor=north east, rotate=45] at ({bx:.2f},-0.14) {{{lab}}};")
    out.append("\\end{tikzpicture}")
    open(f'{O}/{fname}.tex','w').write("\n".join(out))
    print('wrote', fname)

def linechart(xs, mvals, rvals, xlabel, fname, ylabel='wall time (s)', logx=False):
    ymax = max([v for v in mvals+rvals if v is not None] or [1])*1.2
    w=9.2; H=6.0
    out=[f"\\begin{{tikzpicture}}",
         f"  \\draw[very thick, themegrey!70!black] (0,0) -- (0,{H:.2f}) node[left, font=\\footnotesize] {{{ylabel}}};"
         f"  \\draw[very thick, themegrey!70!black] (0,0) -- ({w:.2f},0);"]
    for k in range(5):
        v=ymax*k/4; yp=H*k/4
        out.append(f"  \\draw[themegrey!15] (0,{yp:.2f}) -- ({w:.2f},{yp:.2f});")
        out.append(f"  \\node[font=\\scriptsize, anchor=east] at (-0.12,{yp:.2f}) {{{v:.0f}}};")
    def px(x):
        if logx: return w*( (x-6)/(8000-6) )
        return w*(x-xs[0])/(xs[-1]-xs[0])
    def py(v): return H*v/ymax
    prev_m=prev_r=None
    for x,mv,rv in zip(xs,mvals,rvals):
        if mv is not None:
            out.append(f"    \\fill[{M}!80] ({px(x)-0.07:.2f},{py(mv)-0.07:.2f}) rectangle ({px(x)+0.07:.2f},{py(mv)+0.07:.2f});")
            out.append(f"    \\draw[{M}] ({px(x)-0.07:.2f},{py(mv)-0.07:.2f}) rectangle ({px(x)+0.07:.2f},{py(mv)+0.07:.2f});")
            if prev_m is not None:
                out.append(f"    \\draw[{M}, thick] ({prev_m[0]:.2f},{prev_m[1]:.2f}) -- ({px(x):.2f},{py(mv):.2f});")
            prev_m=(px(x),py(mv))
        if rv is not None:
            out.append(f"    \\fill[{R}!70] ({px(x)-0.07:.2f},{py(rv)-0.07:.2f}) rectangle ({px(x)+0.07:.2f},{py(rv)+0.07:.2f});")
            out.append(f"    \\draw[{R}] ({px(x)-0.07:.2f},{py(rv)-0.07:.2f}) rectangle ({px(x)+0.07:.2f},{py(rv)+0.07:.2f});")
            if prev_r is not None:
                out.append(f"    \\draw[{R}, thick] ({prev_r[0]:.2f},{prev_r[1]:.2f}) -- ({px(x):.2f},{py(rv):.2f});")
            prev_r=(px(x),py(rv))
    if logx:
        for xv in (10,100,1000,5000):
            out.append(f"  \\node[font=\\footnotesize, anchor=north east, rotate=45] at ({px(xv):.2f},-0.14) {{{xv}}};")
    else:
        for x in xs:
            out.append(f"  \\node[font=\\footnotesize, anchor=north east, rotate=45] at ({px(x):.2f},-0.14) {{{x}}};")
    out.append(f"  \\node[font=\\footnotesize] at ({w/2:.2f},-{0.95}) {{{xlabel}}};")
    out.append("\\end{tikzpicture}")
    open(f'{O}/{fname}.tex','w').write("\n".join(out))
    print('wrote', fname)

# ---------------- quality ----------------
q=rows('bench_quality')
labels=['480p15','720p30','1080p60','480p15v']
mvals=[];rvals=[]
for cfg in labels:
    a,b=mean(q,'manim',cfg); c,d=mean(q,'rnim',cfg)
    mvals.append(a or 0); rvals.append(c or 0)
if any(mvals) and any(rvals):
    bars(labels,mvals,rvals,[0]*4,[0]*4,ymax=max(mvals+rvals)*1.3,fname='quality_bar',ylabel='wall time (s)')

# ---------------- startup ----------------
s=rows('bench_startup')
imp=st.mean([float(r['wall_s']) for r in s if r.get('library')=='manim' and r.get('config')=='import' and r.get('wall_s')])
sin_=st.mean([float(r['wall_s']) for r in s if r.get('library')=='manim' and r.get('config')=='Scene init' and r.get('wall_s')])
rinit=st.mean([float(r['wall_s']) for r in s if r.get('library')=='rnim' and r.get('wall_s')])
simple_bars(['import manim','Scene init manim','Scene init rnim'],[imp,sin_,rinit],
            max(imp,sin_,rinit)*1.3,'startup_bar','seconds')

# ---------------- scaling ----------------
sc=rows('bench_scaling')
ns=[10,100,500,1000,5000]
mvals=[];rvals=[]
for n in ns:
    a,b=mean(sc,'manim',f'n={n}'); c,d=mean(sc,'rnim',f'n={n}')
    mvals.append(a or 0); rvals.append(c or 0)
if any(mvals) and any(rvals):
    linechart(ns,mvals,rvals,'mobjects in scene ($n$)','scaling_line',logx=True)

# ---------------- memory ----------------
mem_labels=['480p15','720p30','1080p60']
mm=[st.mean([float(r['rss_kb']) for r in q if r.get('library')=='manim' and r.get('config')==c and r.get('rss_kb')])/1024 for c in mem_labels]
rr=[st.mean([float(r['rss_kb']) for r in q if r.get('library')=='rnim' and r.get('config')==c and r.get('rss_kb')])/1024 for c in mem_labels]
simple_bars(mem_labels,mm,rr,max(mm+rr)*1.4,'memory_bar','peak RSS (MiB)',col=M,border=f'{M}!60!black') if False else None
bars(mem_labels,mm,rr,[0]*3,[0]*3,ymax=max(mm+rr)*1.4,fname='memory_bar',ylabel='peak RSS (MiB)')

# ---------------- cpu ----------------
cpulabels=['480p15','720p30','1080p60']
mc=[st.mean([float(r['cpu_pct']) for r in q if r.get('library')=='manim' and r.get('config')==c and r.get('cpu_pct')]) for c in cpulabels]
rc=[st.mean([float(r['cpu_pct']) for r in q if r.get('library')=='rnim' and r.get('config')==c and r.get('cpu_pct')]) for c in cpulabels]
if any(mc) and any(rc):
    bars(cpulabels,mc,rc,[0]*3,[0]*3,ymax=max(mc+rc)*1.4,fname='cpu_bar',ylabel='CPU \\% (of 400\\%)')

# ---------------- filesize ----------------
fslabels=['480p15','720p30','1080p60','480p15v']
mfs=[];rfs=[]
for c in fslabels:
    ma=[float(r['out_bytes']) for r in q if r.get('library')=='manim' and r.get('config')==c and r.get('out_bytes')]
    ra=[float(r['out_bytes']) for r in q if r.get('library')=='rnim' and r.get('config')==c and r.get('out_bytes')]
    mfs.append(st.mean(ma)/1024 if ma else 0)
    rfs.append(st.mean(ra)/1024 if ra else 0)
if any(mfs) and any(rfs):
    bars(fslabels,mfs,rfs,[0]*4,[0]*4,ymax=max(mfs+rfs)*1.4,fname='filesize_bar',ylabel='output size (KiB)')

# ---------------- speedup ----------------
groups=[];vals=[]
for cfg in labels:
    a,b=mean(q,'manim',cfg); c,d=mean(q,'rnim',cfg)
    if a and c: groups.append(cfg); vals.append(a/c)
for n in ns:
    a,b=mean(sc,'manim',f'n={n}'); c,d=mean(sc,'rnim',f'n={n}')
    if a and c: groups.append(f'$n={n}$'); vals.append(a/c)
if imp and rinit:
    groups.append('startup'); vals.append(imp/rinit)
if vals:
    simple_bars(groups,vals,max(vals)*1.2,'speedup_bar','speedup $t_{manim}/t_{rnim}$',fmt='{:.1f}$\\times$')

# ---------------- correctness ----------------
try:
    cr=rows('correctness')
    scenes=[r['scene'] for r in cr]
    mad=[float(r['frame_mad_mean']) for r in cr]
    ssim=[float(r['frame_ssim_mean']) for r in cr]
    bars(scenes,mad,[0]*len(scenes),[0]*len(scenes),[0]*len(scenes),
         ymax=max(mad)*1.4,fname='diff_bar',ylabel='mean |RGB diff| (0--255)')
    simple_bars(scenes,ssim,1.05,'ssim_bar','SSIM (luma)',col=R,border=f'{R}!60!black',fmt='{:.3f}',w=11.0)
except FileNotFoundError:
    print('correctness.csv missing')

# ---------------- per-scene ----------------
try:
    bs=rows('bench_scenes')
    scenes=sorted({r['scene'] for r in bs})
    mvals=[];rvals=[]
    for s_ in scenes:
        a,b=mean(bs,'manim',s_); c,d=mean(bs,'rnim',s_)
        mvals.append(a or 0); rvals.append(c or 0)
    if any(mvals) and any(rvals):
        bars(scenes,mvals,rvals,[0]*len(scenes),[0]*len(scenes),
             ymax=max(mvals+rvals)*1.3,fname='perscene',ylabel='wall time (s)',w=14.0)
except FileNotFoundError:
    print('bench_scenes.csv missing; skipping perscene')

# ---------------- scatter frames vs wall time ----------------
pts_m=[];pts_r=[]
for r in q:
    if r.get('frames') and r.get('wall_s'):
        (pts_m if r.get('library')=='manim' else pts_r).append((int(r['frames']),float(r['wall_s'])))
if pts_m or pts_r:
    xmax=max(max([p[0] for p in pts_m+pts_r] or [1]),1)
    ymax=max(max([p[1] for p in pts_m+pts_r] or [1]),1)*1.15
    w=9.0; H=6.0
    out=[f"\\begin{{tikzpicture}}",
         f"  \\draw[very thick, themegrey!70!black] (0,0) -- (0,{H:.2f}) node[left, font=\\footnotesize] {{wall time (s)}};"
         f"  \\draw[very thick, themegrey!70!black] (0,0) -- ({w:.2f},0);",
         f"  \\node[font=\\footnotesize] at ({w/2:.2f},-{0.95}) {{frames rendered}};"]
    for k in range(5):
        v=ymax*k/4; yp=H*k/4
        out.append(f"  \\draw[themegrey!15] (0,{yp:.2f}) -- ({w:.2f},{yp:.2f});")
        out.append(f"  \\node[font=\\scriptsize, anchor=east] at (-0.12,{yp:.2f}) {{{v:.0f}}};")
    for k in range(5):
        v=xmax*k/4
        out.append(f"  \\draw[themegrey!15] ({v:.0f},0) -- ({v:.0f},{H:.2f});")
        out.append(f"  \\node[font=\\scriptsize, anchor=north] at ({v:.0f},-0.14) {{{v:.0f}}};")
    for fr,t_ in pts_m:
        out.append(f"    \\fill[{M}!80] ({(fr/xmax)*w-0.07:.2f},{(t_/ymax)*H-0.07:.2f}) rectangle ({(fr/xmax)*w+0.07:.2f},{(t_/ymax)*H+0.07:.2f});")
    for fr,t_ in pts_r:
        out.append(f"    \\fill[{R}!70] ({(fr/xmax)*w-0.07:.2f},{(t_/ymax)*H-0.07:.2f}) rectangle ({(fr/xmax)*w+0.07:.2f},{(t_/ymax)*H+0.07:.2f});")
    out.append("\\end{tikzpicture}")
    open(f'{O}/scatter_frames.tex','w').write("\n".join(out))
    print('wrote scatter_frames')
print('done')
