"""The types of the parameters and results of the building functions in `dnd-minis/src/village/`. Used by `py2rs_buildings.py`.

The builders run with a stand-in for `manifold3d` whose solids are empty shells: nothing is modeled, only the calls are noted,
which takes a second. A type is F, I, B, S, N (None), M solid, X outline, R random numbers, Op, Surface, D dictionary, ("N", k) for
k numbers, ("L", t) list, ("T", (t, ...)) tuple, ("O", t) optional, "Fn"."""
import collections
import importlib
import inspect
import os
import sys
import types

import numpy as np


class Stub:
    """Answers every call of a solid or outline with another one."""
    def __init__(self, *a, **k): pass
    def __getattr__(self, name):
        if name.startswith("__"): raise AttributeError(name)
        return lambda *a, **k: type(self)()
    def __add__(self, o): return type(self)()
    __sub__ = __xor__ = __radd__ = __add__
    def is_empty(self): return False
    def volume(self): return 1.0
    def decompose(self): return [type(self)()]
    def bounding_box(self): return (-10.0, -10.0, 0.0, 10.0, 10.0, 10.0)
    def bounds(self): return (-10.0, -10.0, 10.0, 10.0)
    def to_polygons(self): return [np.array([(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)])]
    def num_tri(self): return 24
    def area(self): return 1.0

    def to_mesh(self):  # a plate, a tower and the inner faces of a wide shaft, for the rays of `Surface`
        v, f = [], []
        for x, z, turn in ((40.0, 2.2, 1), (10.0, 70.0, 1), (30.0, 40.0, -1)):
            n = len(v)
            v += [(a, b, c) for a in (-x, x) for b in (-x, x) for c in (0.0, z)]
            f += [[n + i for i in t[::turn]] for t in ((0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1), (2, 3, 7), (2, 7, 6), (1, 5, 7), (1, 7, 3))]
        return types.SimpleNamespace(vert_properties=np.array(v), tri_verts=np.array(f))


for _n in ("cylinder", "cube", "sphere", "extrude", "revolve", "batch_hull", "hull_points", "batch_boolean", "circle", "square"):
    setattr(Stub, _n, classmethod(lambda cls, *a, **k: cls()))
Manifold = type("Manifold", (Stub,), {"extrude": classmethod(lambda c, *a, **k: Manifold()), "revolve": classmethod(lambda c, *a, **k: Manifold())})
CrossSection = type("CrossSection", (Stub,), {"extrude": lambda s, *a, **k: Manifold(), "revolve": lambda s, *a, **k: Manifold()})
NUMBER = (int, float, np.integer, np.floating)


def kind(x):
    n = type(x).__name__
    if x is None: return "N"
    if isinstance(x, (bool, np.bool_)): return "B"
    if isinstance(x, (int, np.integer)): return "I"
    if isinstance(x, (float, np.floating)): return "F"
    if isinstance(x, str): return "S"
    if n in ("Manifold", "CrossSection", "Generator", "Surface", "Noise3"): return {"Manifold": "M", "CrossSection": "X", "Generator": "R"}.get(n, n)
    if isinstance(x, np.ndarray):
        if x.ndim == 1: return ("N", len(x)) if len(x) in (2, 3) else ("L", "F")
        return ("L", kind(x[0])) if x.ndim == 2 and len(x) else "?"
    if isinstance(x, dict):
        if "kind" in x and "u" in x: return "OPEN"
        if x and set(x) <= {"front", "right", "back", "left"} and all(isinstance(q, (list, tuple)) and all(kind(o) == "OPEN" for o in q) for q in x.values()): return "FACES"
        return "D"
    if isinstance(x, tuple) and len(x) == 3 and x[0] in ("add", "sub") and not isinstance(x[1], NUMBER): return "Op"
    if isinstance(x, tuple) and len(x) > 1 and all(isinstance(q, NUMBER) and not isinstance(q, bool) for q in x): return ("N", len(x))
    if isinstance(x, (tuple, list)):
        ts = [kind(q) for q in x]
        if isinstance(x, tuple) and 1 < len(ts) and any(t in ("M", "L") or t[0] == "L" or t == "D" for t in ts): return ("T", tuple(ts))
        if isinstance(x, tuple) and len(set(map(str, ts))) > 1 and len(ts) < 8 and any(isinstance(t, str) for t in ts): return ("T", tuple(ts))
        if isinstance(x, tuple) and any(isinstance(q, np.ndarray) for q in x): return ("T", tuple(ts))
        t = "?"
        for q in ts: t = join(t, q)
        return ("L", t)
    return "Fn" if callable(x) else "?"


def join(a, b):
    if a == b or b == "?": return a
    if a == "?": return b
    if {a, b} == {"I", "F"} if isinstance(a, str) and isinstance(b, str) else False: return "F"
    opt = lambda t: isinstance(t, tuple) and t[0] == "O"
    if a == "N": return b if opt(b) else ("O", b)
    if b == "N": return a if opt(a) else ("O", a)
    if opt(a) or opt(b): return ("O", join(a[1] if opt(a) else a, b[1] if opt(b) else b))
    if a[0] == b[0] == "L": return ("L", join(a[1], b[1]))
    if a[0] == b[0] == "T" and len(a[1]) == len(b[1]): return ("T", tuple(map(join, a[1], b[1])))
    if a[0] == b[0] == "N": return ("L", "F")
    if a == ("L", "?"): return b
    if b == ("L", "?"): return a
    if a[0] == "L" and b[0] == "N": return a if a[1] == "F" else b
    if b[0] == "L" and a[0] == "N": return join(b, a)
    return a


Seen = collections.namedtuple("Seen", "params result")


def trace(src, runs):
    """{(module, name, line): Seen} of every function of `village/` called by runs = [(module, builder), ...]"""
    src = os.path.abspath(src)
    sys.path.insert(0, src)
    fake = types.ModuleType("manifold3d")
    fake.Manifold, fake.CrossSection, fake.Mesh, fake.Mesh64 = Manifold, CrossSection, Stub, Stub
    fake.Error, fake.OpType, fake.JoinType, fake.FillRule = Stub(), Stub(), Stub(), Stub()
    sys.modules["manifold3d"] = fake
    sys.modules.setdefault("trimesh", types.ModuleType("trimesh"))
    from detailkit import config, sdf, snow
    snow.snow_pass = lambda m, *a, **k: m
    snow.top_map = lambda m, h=0.4: (-10.0, -10.0, np.full((51, 51), 10.0), np.ones((51, 51)))
    sdf.field_from_ops = lambda ops, *a, **k: list(ops) and types.SimpleNamespace(to_manifold=Manifold)
    folder, seen = os.path.join(src, "village") + os.sep, {}

    def profile(frame, event, arg):
        c = frame.f_code
        if event not in ("call", "return") or not c.co_filename.startswith(folder) or c.co_name.startswith("<") and c.co_name != "<lambda>": return
        names = c.co_varnames[:c.co_argcount + c.co_kwonlyargcount]
        key = (os.path.basename(c.co_filename)[:-3], c.co_name, c.co_firstlineno, names if c.co_name == "<lambda>" else ())
        s = seen.setdefault(key, Seen({}, ["?"]))
        if event == "call":
            for n in names: s.params[n] = join(s.params.get(n, "?"), kind(frame.f_locals.get(n)))
        else: s.result[0] = join(s.result[0], kind(arg))
    importlib.import_module("village.buildings")  # the files import each other: this order works
    for fdm in (False, True):
        config.set_mode("draft", fdm)
        for module, name in runs:
            m = importlib.import_module("village." + module)
            sys.setprofile(profile)
            try: inspect.unwrap(getattr(m, name))()
            finally: sys.setprofile(None)
    return seen
