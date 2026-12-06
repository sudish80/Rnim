"""Dump Manim CE public API surfaces to text files for the comparison inventory."""
import manim, inspect, types, pkgutil

out = open('report/data/manim_api.txt', 'w')

def dump_class(name):
    try:
        cls = getattr(manim, name)
    except Exception:
        return
    if inspect.isclass(cls) and not name.startswith('_'):
        bases = ', '.join(b.__name__ for b in cls.__mro__[1:3])
        try:
            sig = str(inspect.signature(cls.__init__)) if hasattr(cls, '__init__') else ''
        except (ValueError, TypeError):
            sig = ''
        print(f"{name} : {bases} : {sig}", file=out)

names = sorted(n for n in dir(manim) if not n.startswith('_'))
mobjects, animations, others = [], [], []
for n in names:
    obj = getattr(manim, n)
    if inspect.isclass(obj):
        if issubclass(obj, manim.Mobject) and obj is not manim.Mobject:
            mobjects.append(n)
        elif issubclass(obj, manim.Animation) and obj is not manim.Animation:
            animations.append(n)
        else:
            others.append(n)

print(f"MANIM {manim.__version__}", file=out)
print(f"## Mobject subclasses ({len(mobjects)}):", file=out)
for n in mobjects:
    dump_class(n)
print(f"\n## Animation subclasses ({len(animations)}):", file=out)
for n in animations:
    dump_class(n)
print(f"\n## Other public names ({len(others)}):", file=out)
for n in others:
    obj = getattr(manim, n)
    kind = type(obj).__name__
    print(f"{n} : {kind}", file=out)
out.close()
print("done")
