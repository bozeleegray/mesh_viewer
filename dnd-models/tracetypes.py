"""Types of the expressions of a figure, found by running it. Used by `py2rs_traced.py`.

`trace(modules, build)` runs the figure for both printers at draft quality and notes the type of the value of every expression.
A type: F number, I integer, B truth value, S text, N None, V point (3 numbers), M rotation, G, GB and GV the same on the points of
a grid, P part, OP part with its blend, J joints, PO pose, Field, Local, R random numbers, N2, N3 noise, Pchip curve, Solid, Fn function, ? unknown;
('L', t) list, ('A', t) array, ('T', (t, ...)) tuple, ('AR', n) row of n numbers, ('D', {key: t}) dict, ('O', t) t or None."""
import ast
import importlib.abc
import importlib.util
import os
import sys

import numpy as np

SEEN = {}
NUM = (int, float, np.integer, np.floating)


def kind(x, deep=0):
    if x is None: return "N"
    if isinstance(x, (bool, np.bool_)): return "B"
    if isinstance(x, (int, np.integer)): return "I"
    if isinstance(x, (float, np.floating)): return "F"
    if isinstance(x, str): return "S"
    if isinstance(x, np.ndarray):
        b = x.dtype == bool
        if x.ndim == 0: return "B" if b else "F"
        if x.ndim == 1:
            if len(x) > 1500: return "GB" if b else "G"
            return "V" if len(x) == 3 and not b else ("A", "B" if b else "I" if x.dtype.kind == "i" else "F")
        if x.ndim == 2:
            if x.shape == (3, 3): return "M"
            if x.shape[1] == 3: return "GV" if len(x) > 1500 else ("A", "V")
            if x.shape[0] * x.shape[1] > 1500 or 1 in x.shape: return "GB" if b else "G"
            return ("A", ("AR", x.shape[1]))
        return "GV" if x.ndim == 4 and x.shape[-1] == 3 else "GB" if b else "G"
    if isinstance(x, tuple):
        if len(x) == 3 and isinstance(x[0], str) and x[0] in ("add", "sub") and callable(x[1]): return "OP"
        if len(x) == 3 and all(isinstance(q, NUM) and not isinstance(q, bool) for q in x): return "V"
        if len(x) == 3 and all(isinstance(q, np.ndarray) and kind(q) == "G" for q in x): return "GV"
        if len(x) == 6 and all(isinstance(q, NUM) and not isinstance(q, bool) for q in x): return ("AR", 6)  # a row of a loft
        if len(x) > 40: return ("L", kind(x[0], deep + 1))
        return ("T", tuple(kind(q, deep + 1) for q in x)) if deep < 6 else "?"
    if isinstance(x, list):
        t = "?"
        for q in x[:: max(1, len(x) // 12)]: t = join(t, kind(q, deep + 1))
        return ("L", t)
    if isinstance(x, dict) and x and set(map(str, x)) <= {"s", "hs", "head", "Rh", "chest", "Rc"} or isinstance(x, dict) and "Rh" in x and "crown" in x: return "J"
    if isinstance(x, dict) and "pelvis" in x and "hand" in x: return "PO"
    if isinstance(x, dict): return ("D", {k: kind(q, deep + 1) for k, q in list(x.items())[:40] if isinstance(k, (int, str, float))})
    from detailkit import sdf
    n = type(x).__name__
    if isinstance(x, sdf.Prim): return "P"
    if n in ("Field", "Local", "Pchip"): return n
    return {"Generator": "R", "Noise2": "N2", "Noise3": "N3", "PchipInterpolator": "Pchip", "Manifold": "Solid", "OpList": "OpList",
            "function": "Fn", "method": "Fn", "builtin_function_or_method": "Fn"}.get(n, "?")


def join(a, b):
    if a == b or b == "?": return a
    if a == "?": return b
    s = {a, b} if isinstance(a, str) and isinstance(b, str) else set()
    if s and s <= {"I", "F"}: return "F"
    if s and s <= {"I", "F", "G"}: return "G"
    if s and s <= {"B", "GB"}: return "GB"
    if s and s <= {"V", "GV"}: return "GV"
    opt = lambda t: isinstance(t, tuple) and t[0] == "O"
    if a == "N": return b if opt(b) else ("O", b)
    if b == "N": return a if opt(a) else ("O", a)
    if opt(a): return ("O", join(a[1], b[1] if opt(b) else b))
    if opt(b): return join(b, a)
    if a[0] in ("L", "A") and b[0] in ("L", "A"): return ("A" if "A" in (a[0], b[0]) else "L", join(a[1], b[1]))
    if a[0] == b[0] == "T" and len(a[1]) == len(b[1]): return ("T", tuple(map(join, a[1], b[1])))
    if a[0] == b[0] == "D": return ("D", {k: join(a[1].get(k, "?"), b[1].get(k, "?")) for k in {**a[1], **b[1]}})
    if a == "V" and b[0] in ("L", "A") or b == "V" and a[0] in ("L", "A"): return b if a == "V" else a
    return a


def note(key, x):
    t = kind(x)
    if key in SEEN:
        if SEEN[key] != t: SEEN[key] = join(SEEN[key], t)
    else:
        SEEN[key] = t
    return x


def spot(mod, n):
    return (mod, n.lineno, n.col_offset, n.end_lineno, n.end_col_offset)


class Mark(ast.NodeTransformer):
    def __init__(self, mod): self.mod = mod

    def visit(self, n):
        if isinstance(n, (ast.Import, ast.ImportFrom, ast.JoinedStr, ast.Global)): return n
        s = spot(self.mod, n) if hasattr(n, "lineno") else None
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id in ("super", "print"): return n
        for name, old in ast.iter_fields(n):
            if name in ("annotation", "returns", "ctx", "op", "ops") or isinstance(n, ast.Dict) and name == "keys": continue
            if isinstance(n, ast.ClassDef) and name in ("bases", "keywords") or name == "decorator_list": continue
            if isinstance(old, list): old[:] = [self.visit(q) if isinstance(q, ast.AST) else q for q in old]
            elif isinstance(old, ast.AST): setattr(n, name, self.visit(old))
        if isinstance(n, ast.expr) and not isinstance(n, (ast.Starred, ast.Slice)) and isinstance(getattr(n, "ctx", None), (ast.Load, type(None))):
            if isinstance(n, ast.Tuple) and any(isinstance(q, ast.Slice) for q in n.elts): return n
            c = ast.Call(ast.Name("NOTE_", ast.Load()), [ast.Constant(s), n], [])
            return ast.fix_missing_locations(ast.copy_location(c, n))
        return n


class Finder(importlib.abc.MetaPathFinder, importlib.abc.Loader):
    def __init__(self, src, names): self.src, self.names = src, names

    def find_spec(self, name, path=None, target=None):
        if name.startswith("detailed.") and name.split(".")[1] in self.names:
            f = os.path.join(self.src, "detailed", name.split(".")[1] + ".py")
            return importlib.util.spec_from_file_location(name, f, loader=self)

    def create_module(self, spec): return None

    def exec_module(self, m):
        m.__dict__["NOTE_"] = note
        with open(m.__spec__.origin, encoding="utf-8") as f: tree = ast.parse(f.read())
        exec(compile(Mark(m.__name__.split(".")[1]).visit(tree), m.__spec__.origin, "exec"), m.__dict__)


def trace(src, key, also=()):
    """(types by spot, values of the module on resin, on FDM)"""
    sys.path.insert(0, src)
    names = {key, *also}
    sys.meta_path.insert(0, Finder(src, names))
    sys.setrecursionlimit(5000)
    values = []
    for fdm in (False, True):
        for m in [m for m in sys.modules if m.startswith("detailed.") and m.split(".")[1] in names]: del sys.modules[m]
        from detailkit import config
        config.set_mode("draft", fdm)
        m = importlib.import_module("detailed." + key)
        before = {k: v for k, v in m.__dict__.items()}
        try: m.build()
        except Exception:  # some shapes do not close on the coarse grid
            config.set_mode("print", fdm)
            m.build()
        values.append((before, m.__dict__))
    return SEEN, values
