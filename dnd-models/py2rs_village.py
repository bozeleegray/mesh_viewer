"""Draft of building functions (`dnd-minis/src/village/`) in Rust: solids built from `vkit.py` and the kits.

`port.py part village.MODULE FUNCTION ...` prints the functions, with the helpers of the same file that they call. The parameters
of a kit function are read from its Rust signature and its defaults from the Python one. What it cannot translate becomes a
comment that starts with TODO; the compiler finds the rest."""
import ast
import glob
import os
import re
import tokenize

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(os.path.dirname(HERE), "dnd-minis", "src")
RENAME = {"box": "bx", "U": "union", "D": "diff", "_planks": "planks", "_brace": "brace", "_grow": "grow"}
KEYWORDS = {"box": "bx_", "ref": "ref_", "in": "in_", "type": "kind", "loop": "loop_", "move": "move_", "fn": "fn_", "mod": "mod_", "crate": "crate_box"}
MATH = {"cos", "sin", "tan", "sqrt", "exp", "acos", "asin", "atan", "floor", "ceil"}


def american(text):
    for a, b in (("ouvred", "ouvered"), ("entred", "entered"), ("entre", "enter"), ("olour", "olor"), ("eighbour", "eighbor"), ("grey", "gray"), ("evelled", "eveled"), ("orey", "ory"), ("ouvre", "ouver")):
        text = re.sub(rf"(?<![a-z]{{4}}){a}", b, text)
    return text


class No(Exception):
    pass


def L(t):
    return ("L", t)


def split(text):
    """Text split at the commas outside brackets."""
    out, depth, cur = [], 0, ""
    for i, c in enumerate(text):
        depth += c in "([{<" and not (c == "<" and text[i - 1] == " ")
        depth -= c in ")]}" or c == ">" and text[i - 1] != "-"
        if c == "," and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += c
    return [p.strip() for p in out + [cur] if p.strip()]


def rust_type(t):
    t = t.strip()
    known = {"f64": "F", "i64": "I", "usize": "N", "bool": "B", "&str": "S", "&'static str": "S", "&Manifold": "M", "Manifold": "M", "V3": "V",
             "&mut Rng": "R", "Option<&mut Rng>": "?R", "&[Manifold]": L("M"), "Vec<Manifold>": L("M"), "&[[f64; 2]]": L(("A", 2)), "Vec<[f64; 2]>": L(("A", 2)),
             "&CrossSection": "X", "CrossSection": "X", "&[V3]": L("V"), "Vec<V3>": L("V"), "&[f64]": L("F"), "Vec<f64>": L("F"), "&[[f64; 3]]": L(("A", 3)),
             "&Cfg": "C", "&[(&str, Vec<Opening>)]": "Q", "&[Opening]": L("W"), "&Opening": "W", "GableInfo": "J"}
    if t in known:
        return known[t]
    if t.startswith("Option<"):
        return ("O", rust_type(t[7:-1]))
    m = re.fullmatch(r"\[f64; (\d)\]", t)
    if m:
        return ("A", int(m[1]))
    for head, tail in (("&[", "]"), ("Vec<", ">")):
        if t.startswith(head) and t.endswith(tail) and ";" not in t[len(head):].partition("[")[0]:
            return L(rust_type(t[len(head):-1]))
    if t.startswith("("):
        return ("T", tuple(rust_type(q) for q in split(t[1:-1])))
    return "?"


def show(t, arg=False):
    if isinstance(t, tuple):
        if t[0] == "L":
            return f"&[{show(t[1])}]" if arg else f"Vec<{show(t[1])}>"
        if t[0] == "A":
            return f"[f64; {t[1]}]"
        if t[0] == "O":
            return f"Option<{show(t[1])}>"
        return "(" + ", ".join(show(q) for q in t[1]) + ")"
    return {"F": "f64", "I": "i64", "N": "usize", "B": "bool", "S": "&'static str", "M": "&Manifold" if arg else "Manifold", "V": "V3", "R": "&mut Rng", "X": "&CrossSection" if arg else "CrossSection", "?R": "Option<&mut Rng>", "C": "&Cfg",
            "W": "Opening", "J": "GableInfo", "Q": "&[(&str, Vec<Opening>)]"}.get(t, "TODO")


def copies(t):
    return t in ("F", "I", "N", "B", "S", "V", "W", "J", "K") or t[0] in ("A", "O") or t[0] == "T" and all(map(copies, t[1]))


KITS = {}


def kits():
    """{function: [(file, parameter types, takes cfg, result type)]} of the Rust kits."""
    if not KITS:
        for path in sorted(glob.glob(os.path.join(HERE, "src", "kits", "**", "*.rs"), recursive=True)):
            text = open(path, encoding="utf-8").read()
            for m in re.finditer(r"^pub fn (\w+)\((.*?)\)(?: -> (.*?))? \{$", text, re.M | re.S):
                names = [p.partition(":")[0].strip().rstrip("_").lower() for p in split(m[2].replace("\n", " "))]
                ps = [p.partition(":")[2].strip() for p in split(m[2].replace("\n", " "))]
                cfg = bool(ps) and ps[0] == "&Cfg"
                KITS.setdefault(m[1], []).append((os.path.relpath(path, os.path.join(HERE, "src", "kits"))[:-3], [rust_type(p) for p in ps[cfg:]], cfg, rust_type(m[3] or "()"), names[cfg:]))
    return KITS


class Module:
    cache = {}

    def __new__(cls, name):
        if name not in cls.cache:
            self = cls.cache[name] = super().__new__(cls)
            self.name = name
            self.tree = ast.parse(open(self.file(), encoding="utf-8").read())
            with open(self.file(), "rb") as f:
                self.notes = {t.start[0]: (t.string.lstrip("# ").rstrip(), t.line.strip().startswith("#")) for t in tokenize.tokenize(f.readline) if t.type == tokenize.COMMENT}
            self.defs = {n.name: n for n in self.tree.body if isinstance(n, ast.FunctionDef)}
            self.consts = {n.targets[0].id: n.value for n in self.tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name)}
            for n in self.tree.body:  # A, B = 1.0, 2.0
                if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Tuple) and isinstance(n.value, ast.Tuple):
                    self.consts.update((a.id, b) for a, b in zip(n.targets[0].elts, n.value.elts))
            self.imports = {(a.asname or a.name): (n.module, a.name) for n in ast.walk(self.tree) if isinstance(n, ast.ImportFrom) and (n.module or "").startswith("village.") for a in n.names}
        return cls.cache[name]

    def file(self):
        return os.path.join(SRC, *self.name.split(".")) + ".py"

    def find(self, name):
        """(module, definition) of a function, through the imports."""
        if name in self.defs:
            return self, self.defs[name]
        if name in self.imports:
            mod, real = self.imports[name]
            try:
                return Module(mod).find(real)
            except (FileNotFoundError, No):
                pass
        raise No(f"function {name}")

    def const(self, name):
        if name in self.consts:
            return self, self.consts[name]
        if name in self.imports:
            return Module(self.imports[name][0]).const(self.imports[name][1])
        raise No(f"name {name}")


class Draft:
    """The functions of one file. `types`: {"function.parameter": type} where the guess is wrong; `kit`: {python name: rust name}."""

    def __init__(self, module, types=None, kit=None, public=False):
        self.public, self.said, self.uses = public, set(), set()
        self.m, self.types, self.kit = Module(module), types or {}, {**RENAME, **(kit or {})}
        self.done, self.order, self.consts, self.busy = {}, [], {}, set()

    def signature(self, d):
        out = []
        defaults = [None] * (len(d.args.args) - len(d.args.defaults)) + d.args.defaults
        for a, q in zip(d.args.args, defaults):
            t = self.types.get(f"{d.name}.{a.arg}")
            if not t:
                k = q.value if isinstance(q, ast.Constant) else None
                t = "R" if a.arg == "rng" else "S" if a.arg == "leaf" else "B" if isinstance(k, bool) else "S" if isinstance(k, str) else "F"
            out.append((a.arg, t, q))
        return out

    def function(self, name, main=None, module=None):
        """(rust name, [(name, type, default)], takes cfg, result type) of a helper that is not in a kit, drafted once."""
        if name not in self.done:
            if name in self.busy:
                raise No(f"recursion {name}")
            self.busy.add(name)
            m, d = (module or self.m).find(name)
            f = Fn(self, d, main, m)
            self.done[name] = f.result()
            self.order.append(name)
        return self.done[name][0]

    def header(self, body, key):
        """The description of the model and the `use` lines for what its code calls."""
        d = self.m.defs[key]
        doc = american(ast.get_docstring(d) or "TODO describe the model")
        uses, called = {}, set(re.findall(r"(?<![.:\w])(\w+)\(", body))
        for file, f in self.uses:
            if f in called:
                uses.setdefault(file.replace("/", "::"), set()).add(f)
        basic = {k for k, q in kits().items() if any(f[0] == "village" for f in q)} & called | {q for q in ("G", "T", "FLOOR", "CLEAR", "CYC", "Opening") if re.search(rf"\b{q}\b", body)}
        basic -= {f for file, f in self.uses if file != "village"} | {self.done[n][0][0] for n in self.order}
        geom = [q for q in ("M3", "V3", "linspace", "v") if re.search(rf"\b{q}\(|\b{q}::", body)]
        out = [f"//! {q}".rstrip() for q in doc.splitlines()]
        out += [f"use crate::geom::{{{', '.join(geom)}}};"] * bool(geom)
        out += [f"use crate::kits::village::{{{', '.join(sorted(basic | uses.pop('village', set())))}}};"]
        out += [f"use crate::kits::{k}::{{{', '.join(sorted(q))}}};" for k, q in sorted(uses.items())]
        out += ["use crate::rng::Rng;"] * ("Rng" in body)
        out += [f"use crate::{{Built, Cfg, {'Manifold, ' * ('Manifold' in body)}Result}};"]
        x = [q for q in ("CrossSection", "JoinType") if q in body]
        out += [f"use manifold_csg::{{{', '.join(x)}}};"] * bool(x) + ["use std::f64::consts::PI;"] * bool(re.search(r"\bPI\b", body))
        return "\n".join(out) + "\n\n"

    def text(self):
        consts = "".join(f"const {n}: {t} = {c};\n" for n, (c, t) in self.consts.items())
        return ("".join("pub " + q for q in consts.splitlines(True)) if self.public else consts) + "\n" + "\n\n".join(self.done[n][1] for n in self.order)


class Fn:
    def __init__(self, draft, d, main, m):
        self.dr, self.m, self.d, self.main = draft, m, d, main
        self.scopes, self.out, self.decl, self.ret, self.cfg, self.tmp = [{}], [], 0, None, False, 0
        self.muts = set()
        self.loads, self.loops = {}, []
        for n in ast.walk(d):
            if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load):
                self.loads.setdefault(n.id, []).append((n.lineno, n.col_offset))

    def fn_name(self):
        n = self.d.name.lstrip("_")
        n = KEYWORDS.get(n, n)
        return re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", n).lower()

    # ---- names
    def name(self, n):
        n = KEYWORDS.get(n, n)
        if n in self.called():
            return n + "_"
        s = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", n).lower()
        if n != s and any(self.rust(q) == s and q != n for q in self.locals()):
            s = "big_" + s
        return s or n

    def called(self):
        """Rust names of the functions called here: a variable must not hide them."""
        if not hasattr(self, "_called"):
            f = {ast.unparse(q.func).split(".")[-1] for q in ast.walk(self.d) if isinstance(q, ast.Call)}
            f = {self.dr.kit.get(q, q).split("::")[-1].lstrip("_") for q in f} | ({"hull"} if "batch_hull" in f else set())
            self._called = f - self.closures()
        return self._called

    def counts(self):
        """Names that a range() runs to."""
        return {a.id for q in ast.walk(self.d) if isinstance(q, ast.Call) and ast.unparse(q.func) == "range" for a in q.args if isinstance(a, ast.Name)}

    def counters(self):
        """Names that only whole numbers are set to and added to."""
        whole = lambda q: isinstance(q, ast.Constant) and type(q.value) is int
        adds = {q.target.id: whole(q.value) for q in ast.walk(self.d) if isinstance(q, ast.AugAssign) and isinstance(q.target, ast.Name)}
        sets = [(k.id, q.value) for q in ast.walk(self.d) if isinstance(q, ast.Assign) for t in q.targets for k in ast.walk(t) if isinstance(k, ast.Name)]
        return {n for n, ok in adds.items() if ok and all(whole(v) for k, v in sets if k == n)}

    def closures(self):
        return {q.name for q in ast.walk(self.d) if isinstance(q, ast.FunctionDef)} | {q.targets[0].id for q in ast.walk(self.d) if isinstance(q, ast.Assign) and isinstance(q.value, ast.Lambda) and isinstance(q.targets[0], ast.Name)}

    def locals(self):
        if not hasattr(self, "_locals"):
            self._locals = {n.id for n in ast.walk(self.d) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)} | {a.arg for n in ast.walk(self.d) if isinstance(n, ast.arguments) for a in n.args}
        return self._locals

    def rust(self, n):
        return n if n == n.lower() else ""

    def look(self, n):
        for s in reversed(self.scopes):
            if n in s:
                return s[n]
        return None

    def bind(self, n, t):
        self.decl += 1
        self.scopes[-1][n] = (self.name(n), t, self.decl, len(self.scopes), len(self.loops))
        return f"@{self.decl}@{self.name(n)}"

    # ---- expressions: (code, type, precedence)
    def e(self, n):
        f = getattr(self, "e_" + type(n).__name__, None)
        if not f:
            raise No(ast.unparse(n)[:80])
        return f(n)

    def par(self, n, p):
        c, t, q = self.e(n)
        return f"({c})" if q < p else c

    def fl(self, n, p=0):
        """As f64."""
        if isinstance(n, ast.Constant) and isinstance(n.value, (int, float)) and not isinstance(n.value, bool):
            s = repr(float(n.value))
            return s
        if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.USub) and isinstance(n.operand, ast.Constant):
            return self.wrap("-" + self.fl(n.operand), 8, p)
        c, t, q = self.e(n)
        if t in ("I", "N"):
            return f"{self.wrap(c, q, 9)} as f64" if p <= 7 else f"({self.wrap(c, q, 9)} as f64)"
        if t != "F":
            raise No(f"{ast.unparse(n)[:60]} is {t}, not a number")
        return self.wrap(c, q, p)

    @staticmethod
    def wrap(c, q, p):
        return f"({c})" if q < p else c

    def recv(self, n):
        """Receiver of a float method."""
        c = self.fl(n, 9)
        return c.replace(".", "_f64.", 0) + ("_f64" if re.fullmatch(r"-?[\d.e-]+", c) else "")

    def as_t(self, n, t, by_ref=False):
        """Code of n as an argument of type t."""
        if (isinstance(t, tuple) and t[0] == "O" or t == "?R") and isinstance(n, ast.Constant) and n.value is None:
            return "None"
        if isinstance(t, tuple) and t[0] == "O":
            if isinstance(n, ast.Name) and self.t(n) == t:
                return self.e(n)[0]
            return "None" if isinstance(n, ast.Constant) and n.value is None else f"Some({self.as_t(n, t[1])})"
        if t == "F":
            return self.fl(n)
        if t == "Q":
            return "&" + self.e(n)[0]
        if t == "S" and isinstance(n, ast.Constant) and n.value is None:
            return '""'
        if t in ("I", "N"):
            if isinstance(n, ast.Constant):
                return str(int(n.value))
            c, u, q = self.e(n)
            return c if u == t or u == "?" else f"{self.wrap(c, q, 9)} as {show(t)}"
        if t == "?R":
            c, u, q = self.e(n)
            return f"Some({'' if c != 'rng' or not any(a.arg == 'rng' for a in self.d.args.args) else '&mut *'}{self.as_t(n, 'R')})".replace("&mut *&mut ", "&mut ")
        if t == "R":
            c, u, q = self.e(n)
            return c if c == "rng" and any(a.arg == "rng" for a in self.d.args.args) else "&mut " + c
        if t == "V":
            return self.vec(n)
        if t == "M":
            return "&" + self.man(n, 9)
        if t == "X":
            c, u, q = self.e(n)
            return "&" + self.wrap(c, q, 9)
        if t == ("A", 3) or t == ("A", 2) or isinstance(t, tuple) and t[0] == "A":
            if isinstance(n, (ast.Tuple, ast.List)):
                return "[" + ", ".join(self.fl(q) for q in n.elts) + "]"
            c, u, q = self.e(n)
            return c if u == t else self.wrap(c, q, 9) + ".0" if u == "V" else self.no(n, t, u)
        if isinstance(t, tuple) and t[0] == "L":
            if isinstance(n, (ast.Tuple, ast.List)) and not any(isinstance(q, ast.Starred) for q in n.elts):
                return "&[" + ", ".join(self.owned(q, t[1]) for q in n.elts) + "]"
            c, u, q = self.e(n)
            return "&" + self.wrap(c, q, 9)
        return self.own(n)

    def no(self, n, t, u):
        raise No(f"{ast.unparse(n)[:60]} is {u}, not {t}")

    def owned(self, n, t):
        """Code of n as a value of type t to be moved."""
        if t == "M":
            return self.man(n, 0, True)
        if t in ("F", "V", "I", "N") or isinstance(t, tuple) and t[0] in ("A", "O"):
            return self.as_t(n, t)
        if isinstance(t, tuple) and t[0] == "T" and isinstance(n, ast.Tuple):
            return "(" + ", ".join(self.owned(q, u) for q, u in zip(n.elts, t[1])) + ")"
        return self.own(n)

    def own(self, n):
        c, t, q = self.e(n)
        if isinstance(n, (ast.Name, ast.Subscript, ast.Attribute)) and not copies(t) and t != "?" and (not isinstance(n, ast.Name) or self.again(n)):
            return c + ".clone()"
        return c

    def again(self, n):
        """Whether a name is read again after this place."""
        if any((n.lineno, n.col_offset) < q for q in self.loads.get(n.id, [])):
            return True
        b = self.look(n.id)
        return bool(b) and b[4] < len(self.loops)

    def man(self, n, p=0, move=False):
        c, t, q = self.e(n)
        if t not in ("M", "?"):
            raise No(f"{ast.unparse(n)[:60]} is {t}, not a solid")
        return self.own(n) if move else self.wrap(c, q, p)

    def vec(self, n, p=0):
        if isinstance(n, (ast.Tuple, ast.List)) and len(n.elts) == 3:
            return "v(" + ", ".join(self.fl(q) for q in n.elts) + ")"
        c, t, q = self.e(n)
        if t == ("A", 3):
            return f"V3({c})"
        if t != "V":
            raise No(f"{ast.unparse(n)[:60]} is {t}, not a vector")
        return self.wrap(c, q, p)

    def t(self, n):
        return self.e(n)[1]

    def e_Constant(self, n):
        k = n.value
        if isinstance(k, bool):
            return str(k).lower(), "B", 10
        if isinstance(k, int):
            return str(k), "I", 10
        if isinstance(k, float):
            return repr(k), "F", 10
        if isinstance(k, str):
            return f'"{k}"', "S", 10
        if k is None:
            return "None", ("O", "F"), 10
        raise No(repr(k))

    def e_Name(self, n):
        b = self.look(n.id)
        if b:
            return b[0], b[1], 10
        if n.id not in self.dr.consts:
            m, k = self.m.const(n.id)
            try:
                here = m is self.m
                old, self.m = self.m, m
                c, t, q = self.e(k)
                c = self.fl(k) if t in ("F", "I") else c
            finally:
                self.m = old
            if isinstance(t, tuple) and t[0] == "A" and not isinstance(k, ast.ListComp):
                return c, t, 10
            if t not in ("F", "I"):
                raise No(f"constant {n.id}")
            if n.id in ("G", "T", "FLOOR", "CLEAR") and m.name == "village.vkit":
                return n.id, "F", 10
            if "cfg" in c:
                self.cfg = True
                return c, "F", 0
            self.dr.consts[n.id] = (c, "f64")
        return n.id, "F", 10

    def e_Attribute(self, n):
        s = ast.unparse(n)
        if s == "config.FDM":
            self.cfg = True
            return "cfg.fdm", "B", 10
        if s in ("math.pi", "np.pi"):
            return "PI", "F", 10
        raise No(s)

    def cond(self, n):
        """As a condition: lists, optional values and numbers have a truth value too."""
        c, t, q = self.e(n)
        w = self.wrap(c, q, 9)
        if t in ("F", "I", "N"):
            return f"{w} != {'0.0' if t == 'F' else '0'}", 3
        return (f"!{w}.is_empty()", 8) if t[0] == "L" else (f"{w}.is_some()", 10) if t[0] == "O" else (f'{w} != ""', 3) if t == "S" else (c, q)

    def e_Set(self, n):
        return self.e_List(n)

    def e_UnaryOp(self, n):
        if isinstance(n.op, ast.Not):
            c, q = self.cond(n.operand)
            return (c[1:] if c.startswith("!") else "!" + self.wrap(c, q, 9)), "B", 8
        c, t, q = self.e(n.operand)
        if t == "V" or t == "F" or t == "I":
            return "-" + self.wrap(c, q, 9), t, 8
        raise No(ast.unparse(n)[:60])

    def e_BoolOp(self, n):
        op, p = (" && ", 2) if isinstance(n.op, ast.And) else (" || ", 1)
        return op.join(self.wrap(*self.cond(q), p + 1) for q in n.values), "B", p

    def e_Compare(self, n):
        parts, left = [], n.left
        for op, r in zip(n.ops, n.comparators):
            if isinstance(op, (ast.In, ast.NotIn)) and isinstance(r, (ast.Tuple, ast.List)):
                t = self.t(left)
                c = "[" + ", ".join(self.owned(q, t) for q in r.elts) + f"].contains(&{self.par(left, 9)})"
                parts.append("!" * isinstance(op, ast.NotIn) + c)
            elif isinstance(op, (ast.In, ast.NotIn)):
                parts.append("!" * isinstance(op, ast.NotIn) + f"{self.par(r, 9)}.contains(&{self.par(left, 9)})")
            else:
                o = {ast.Lt: "<", ast.Gt: ">", ast.LtE: "<=", ast.GtE: ">=", ast.Eq: "==", ast.NotEq: "!=", ast.Is: "==", ast.IsNot: "!="}[type(op)]
                a, b = self.t(left), self.t(r)
                if isinstance(r, ast.Constant) and r.value is None:
                    parts.append(self.par(left, 9) + (".is_none()" if o == "==" else ".is_some()"))
                elif "F" in (a, b) or {a, b} == {"I", "N"} and not isinstance(r, ast.Constant):
                    x = self.fl(left, 5)
                    parts.append(f"{f'({x})' if ' as ' in x else x} {o} {self.fl(r, 5)}")
                else:
                    parts.append(f"{self.par(left, 6)} {o} {self.par(r, 6)}")
            left = r
        return " && ".join(parts), "B", 2 if len(parts) > 1 else 3

    def e_IfExp(self, n):
        c = self.cond(n.test)[0]
        a, b = self.kind(n.body), self.kind(n.orelse)
        if a != b and all(isinstance(q, (ast.Tuple, ast.List)) for q in (n.body, n.orelse)):  # of different lengths
            q = [ast.copy_location(ast.List(k.elts, ast.Load()), k) for k in (n.body, n.orelse)]
            t = next(self.t(k) for k in q if k.elts)
            return f"if {c} {{ {self.owned2(q[0], t)} }} else {{ {self.owned2(q[1], t)} }}", t, 0
        t = "F" if {a, b} <= {"F", "I"} else a if a != L("?") else b
        return f"if {c} {{ {self.owned2(n.body, t)} }} else {{ {self.owned2(n.orelse, t)} }}", t, 0

    def owned2(self, n, t):
        return "vec![]" if isinstance(n, (ast.List, ast.Tuple)) and not n.elts else self.owned(n, t)

    def kind(self, n):
        return L("?") if isinstance(n, (ast.List, ast.Tuple)) and not n.elts else self.t(n)

    def e_BinOp(self, n):
        a, b, o = self.t(n.left), self.t(n.right), type(n.op)
        if a == "M" and b == "M":
            s = {ast.Add: "+", ast.Sub: "-", ast.BitXor: "^"}[o]
            return f"&{self.man(n.left, 9)} {s} &{self.man(n.right, 9)}", "M", 5
        if a == L("F") and b in ("F", "I", "N") and o in (ast.Add, ast.Sub):  # an array and a number
            c, _ = self.it(n.left)
            return f"{self.iter(c)}.map(|a| a {'+' if o is ast.Add else '-'} {self.fl(n.right, 6)}).collect::<Vec<_>>()", a, 10
        if isinstance(a, tuple) and a[0] == "L" or isinstance(b, tuple) and b[0] == "L":
            if o is ast.Add:
                terms, q = [], n
                while isinstance(q, ast.BinOp) and isinstance(q.op, ast.Add):
                    terms.insert(0, q.right)
                    q = q.left
                terms.insert(0, q)
                t = next(k for k in map(self.kind, terms) if k != L("?"))
                return "[" + ", ".join(self.owned2(q, t) for q in terms) + "].concat()", t, 10
            if o is ast.Mult:
                return f"vec![{self.owned(n.left.elts[0], a[1])}; {self.as_t(n.right, 'N')}]", a, 10
        if "V" in (a, b):
            if o in (ast.Add, ast.Sub):
                s = "+" if o is ast.Add else "-"
                return f"{self.vec(n.left, 5)} {s} {self.vec(n.right, 6)}", "V", 5
            if o in (ast.Mult, ast.Div):
                if a == "V" and b == "V" or b == ("A", 3):
                    return f"{self.vec(n.left, 9)}.zip({self.vec(n.right)}, |a, b| a * b)", "V", 10
                if a != "V":
                    return f"{self.vec(n.right, 6)} * {self.fl(n.left, 7)}", "V", 6
                return f"{self.vec(n.left, 6)} {'*' if o is ast.Mult else '/'} {self.fl(n.right, 7)}", "V", 6
        if o is ast.Pow:
            if isinstance(n.right, ast.Constant) and isinstance(n.right.value, int):
                return f"{self.recv(n.left)}.powi({n.right.value})", "F", 10
            return f"{self.recv(n.left)}.powf({self.fl(n.right)})", "F", 10
        s, p = {ast.Add: ("+", 5), ast.Sub: ("-", 5), ast.Mult: ("*", 6), ast.Div: ("/", 6), ast.Mod: ("%", 6), ast.FloorDiv: ("/", 6)}[o]
        if a in ("I", "N") and b in ("I", "N") and o is not ast.Div:
            t = "N" if "N" in (a, b) else "I"
            if o is ast.Mod and t == "I" or o is ast.Mod and a != b:  # never negative in Python
                return f"({self.as_t(n.left, 'I')}).rem_euclid({self.as_t(n.right, 'I')})", "I", 10
            if a != b and not any(isinstance(q, ast.Constant) for q in (n.left, n.right)):
                return f"{self.as_t(n.left, 'I')} {s} {self.as_t(n.right, 'I')}", "I", p
            return f"{self.par(n.left, p)} {s} {self.par(n.right, p + 1)}", t, p
        if o is ast.FloorDiv:
            return f"({self.fl(n.left, 6)} / {self.fl(n.right, 7)}).floor()", "F", 10
        if o is ast.Mod:
            return f"{self.recv(n.left)}.rem_euclid({self.fl(n.right)})", "F", 10
        return f"{self.fl(n.left, p)} {s} {self.fl(n.right, p + 1)}", "F", p

    def e_Subscript(self, n):
        c, t, q = self.e(n.value)
        if isinstance(n.slice, ast.Constant) and isinstance(n.slice.value, str):
            return f"{c}.{n.slice.value}", "F", 10
        if isinstance(n.slice, ast.Slice):
            s = n.slice
            lo = "" if s.lower is None else self.as_t(s.lower, "N")
            if s.upper is None:
                hi = ""
            elif isinstance(s.upper, ast.UnaryOp):
                hi = f"{c}.len() - {self.as_t(s.upper.operand, 'N')}"
            else:
                hi = self.as_t(s.upper, "N")
            return f"{c}[{lo}..{hi}].to_vec()", t, 10
        k = n.slice
        if isinstance(k, ast.UnaryOp) and isinstance(k.operand, ast.Constant):
            i = f"{c}.len() - {k.operand.value}"
        else:
            i = self.as_t(k, "N")
        if t[0] == "T":
            return f"{c}.{i}", t[1][int(i)], 10
        return f"{c}[{i}]", "F" if t == "V" or t[0] == "A" else t[1], 10

    def join(self, ts):
        ts = [t for t in ts if t not in ("?", L("?"))]
        if not ts:
            return "?"
        if all(t in ("F", "I", "N") for t in ts):
            return "F" if "F" in ts or len(set(ts)) > 1 else ts[0]
        if any(t == "V" for t in ts):
            return "V"
        if all(isinstance(t, tuple) and t[0] == "T" for t in ts):
            return ("T", tuple(self.join(q) for q in zip(*(t[1] for t in ts))))
        if len(set(ts)) == 1:
            return ts[0]
        if all(isinstance(t, tuple) and t[0] in "AT" for t in ts):
            n = max(len(t[1]) if t[0] == "T" else t[1] for t in ts)
            return ("T", tuple(self.join([t[1][i] if t[0] == "T" else "F" for t in ts]) for i in range(n)))
        return ts[0]

    def tup(self, n):
        ts = [self.t(q) for q in n.elts]
        if len(ts) > 1 and all(t in ("F", "I", "N") for t in ts):
            return ("A", len(ts))
        return ("T", tuple(ts))

    def e_Tuple(self, n):
        t = self.tup(n)
        if t[0] == "A":
            return self.as_t(n, t), t, 10
        return self.owned(n, t), t, 10

    def e_Dict(self, n):
        q = {k.value: x for k, x in zip(n.keys, n.values)}
        if "kind" in q:
            return self.opening(q), "W", 10
        items = [f'("{k}", {"vec![]" if isinstance(x, ast.List) and not x.elts else self.owned(x, L("W"))})' for k, x in q.items()]
        return f"[{', '.join(items)}]", "Q", 10

    def opening(self, q, base="Opening::default()"):
        """An opening from the keys of its dict; `shutters` is on unless it is given."""
        cs = []
        for k, x in q.items():
            c = self.as_t(x, "S" if k in ("kind", "leaf") else "B" if k in ("shutters", "carve") else "F")
            cs.append(k if c == k else f"{k}: {c}")
        return f"Opening {{ {', '.join(cs)}, ..{base} }}"

    def e_List(self, n):
        if not n.elts:
            return "Vec::new()", L("?"), 10
        if any(isinstance(q, ast.Starred) for q in n.elts):
            t = next(self.t(q.value) for q in n.elts if isinstance(q, ast.Starred))
            return "[" + ", ".join(self.own(q.value) if isinstance(q, ast.Starred) else f"vec![{self.owned(q, t[1])}]" for q in n.elts) + "].concat()", t, 10
        t = self.join([self.t(q) for q in n.elts])
        t = "F" if t == "I" else t
        return "vec![" + ", ".join(self.owned(q, t) for q in n.elts) + "]", L(t), 10

    # ---- iteration
    def it(self, n):
        """(code of something to iterate over by value, type of an item)."""
        if isinstance(n, (ast.Tuple, ast.List)):
            t = self.join([self.t(q) for q in n.elts])
            t = "F" if t == "I" else t
            return "[" + ", ".join(self.owned(q, t) for q in n.elts) + "]", t
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name):
            f = n.func.id
            if f == "range":
                a = [self.as_t(q, "I") for q in n.args]
                r = f"{a[0]}..{a[1]}" if len(a) > 1 else f"0..{a[0]}"
                return r if len(a) < 3 else f"({r}).step_by({a[2]})", "I"
            if f == "enumerate":
                c, t = self.it(n.args[0])
                return f"{self.iter(c)}.enumerate()", ("T", ("N", t))
            if f == "reversed":
                c, t = self.it(n.args[0])
                return f"{self.iter(c)}.rev()", t
            if f == "zip":
                (a, t), (b, u) = map(self.it, n.args)
                pairs = re.fullmatch(r"(\w+)\[1\.\.\]", b)
                if isinstance(n.args[1], ast.Subscript) and isinstance(n.args[1].slice, ast.Slice) and ast.unparse(n.args[1].slice) == "1:":
                    return f"{self.par(n.args[1].value, 9)}.windows(2).map(|w| (w[0], w[1]))", ("T", (t, u))
                return f"{self.iter(a)}.zip({b})", ("T", (t, u))
        if isinstance(n, ast.GeneratorExp):
            n = ast.copy_location(ast.ListComp(n.elt, n.generators), n)
        c, t, q = self.e(n)
        if t[0] == "A":
            return c, "F"
        if t[0] != "L":
            raise No(f"loop over {ast.unparse(n)[:60]}")
        if isinstance(n, (ast.Name, ast.Subscript)):
            return f"{c}.iter().{'copied' if copies(t[1]) else 'cloned'}()", t[1]
        return c, t[1]

    @staticmethod
    def iter(c):
        return c if re.search(r"\.(iter\(\)\.\w+|enumerate|rev|zip|map)\(.*\)$", c) and not c.startswith("[") else f"({c}).into_iter()" if re.match(r"^\w+\.\.", c) else f"{c}.into_iter()"

    def pattern(self, tgt, t):
        if isinstance(tgt, ast.Name):
            return self.bind(tgt.id, t)
        if t[0] == "A":
            return "[" + ", ".join(self.bind(q.id, "F") for q in tgt.elts) + "]"
        if t[0] == "T":
            return "(" + ", ".join(self.pattern(q, u) for q, u in zip(tgt.elts, t[1])) + ")"
        raise No(f"{ast.unparse(tgt)} from {t}")

    def e_ListComp(self, n):
        g = n.generators
        c, t = self.it(g[0].iter)
        self.loops.append(n)
        self.scopes.append({})
        try:
            if len(g) == 1 and not g[0].ifs:
                p = self.pattern(g[0].target, t)
                u = self.t(n.elt)
                u = "F" if u == "I" and False else u
                body = self.owned(n.elt, u)
                return f"{self.iter(c)}.map(|{p}| {body}).collect::<Vec<_>>()", L(u), 10
            head, tail = "", ""
            for i, q in enumerate(g):
                c, t = (c, t) if i == 0 else self.it(q.iter)
                head += f"for {self.pattern(q.target, t)} in {c} {{ "
                tail += " }"
                for k in q.ifs:
                    head += f"if {self.cond(k)[0]} {{ "
                    tail += " }"
            u = self.t(n.elt)
            return f"{{ let mut o = Vec::new(); {head}o.push({self.owned(n.elt, u)});{tail} o }}", L(u), 10
        finally:
            self.scopes.pop()
            self.loops.pop()

    e_GeneratorExp = e_ListComp

    # ---- calls
    def seg(self, n):
        return self.as_t(n, "N")

    def e_Call(self, n):
        f, a, kw = ast.unparse(n.func), n.args, {k.arg: k.value for k in n.keywords}
        base = f.split(".")[-1]
        if f in ("fdm_pick", "config.fdm_pick"):
            self.cfg = True
            t, u = self.t(a[0]), self.t(a[1])
            if {t, u} <= {"F", "I"}:
                return f"cfg.pick({self.fl(a[0])}, {self.fl(a[1])})", "F", 10
            if t[0] == "A" and t == u:
                return f"cfg.choose({self.e(a[0])[0]}, {self.e(a[1])[0]})", t, 10
            if t[0] in "AT":
                return "cfg.choose(vec!" + self.it(a[0])[0] + ", vec!" + self.it(a[1])[0] + ")", L("F"), 10
            return f"cfg.choose({self.own(a[0])}, {self.own(a[1])})", t, 10
        if f in ("fdm_min", "config.fdm_min", "config.r_haft", "config.r_feature", "config.tip", "r_haft", "r_feature"):
            self.cfg = True
            return f"cfg.{base}({', '.join(map(self.fl, a))})", "F", 10
        if f == "config.seg":
            self.cfg = True
            return f"cfg.seg({self.seg(a[0])})", "N", 10
        if f.startswith("math.") and base in MATH or f.startswith("np.") and base in MATH:
            c = f"{self.recv(a[0])}.{base}()"
            return c, "F", 10
        if f in ("math.radians", "np.radians", "np.deg2rad"):
            t = self.t(a[0])
            if t[0] in "LA":
                c, u = self.it(a[0])
                return f"{self.iter(c)}.map(|a| a.to_radians()).collect::<Vec<_>>()", L("F"), 10
            return f"{self.recv(a[0])}.to_radians()", "F", 10
        if f in ("math.degrees", "np.degrees"):
            return f"{self.recv(a[0])}.to_degrees()", "F", 10
        if f in ("math.hypot", "math.atan2", "np.hypot"):
            return f"{self.recv(a[0])}.{base}({self.fl(a[1])})", "F", 10
        if f in ("min", "max") and len(a) > 1:
            c = self.recv(a[0])
            for q in a[1:]:
                c += f".{f}({self.fl(q)})"
            return c, "F", 10
        if f == "abs":
            return f"{self.recv(a[0])}.abs()", "F", 10
        if f == "int":
            return f"{self.fl(a[0], 9)} as i64", "I", 7
        if f == "float":
            return self.fl(a[0]), "F", 0
        if f == "len":
            return f"{self.par(a[0], 9)}.len()", "N", 10
        if f == "round" and len(a) == 1:
            return f"{self.recv(a[0])}.round_ties_even() as i64", "I", 7
        if f == "dict":
            return self.opening(kw, self.e(a[0])[0] if a else "Opening::default()"), "W", 10
        if f == "list" or f == "tuple":
            return self.e(a[0])
        if f == "sorted" and isinstance(a[0], (ast.Tuple, ast.List)) and len(a[0].elts) == 2:
            return f"minmax({', '.join(map(self.fl, a[0].elts))})", ("A", 2), 10
        if f == "np.arange":
            q = [ast.Constant(0.0), a[0]] if len(a) == 1 else a
            q = [*q, ast.Constant(1.0)] if len(q) == 2 else q
            return f"arange({', '.join(map(self.fl, q))})", L("F"), 10
        if f == "np.linspace":
            return f"linspace({self.fl(a[0])}, {self.fl(a[1])}, {self.seg(a[2])}).collect::<Vec<_>>()", L("F"), 10
        if f == "np.stack" and len(a[0].elts) == 3:
            return "M3([" + ", ".join(self.vec(q) for q in a[0].elts) + "])", "K", 10
        if f in ("np.array", "np.asarray"):
            if isinstance(a[0], (ast.List, ast.Tuple)) and len(a[0].elts) == 3 and isinstance(a[0].elts[0], (ast.List, ast.Tuple)):
                rows = [[self.fl(q) for q in k.elts] for k in a[0].elts]
                return "M3([" + ", ".join(f"v({', '.join(c)})" for c in zip(*rows)) + "])", "K", 10
            if isinstance(a[0], (ast.List, ast.Tuple)) and len(a[0].elts) == 3:
                return self.vec(a[0]), "V", 10
            if self.t(a[0]) in ("V", ("A", 3)):
                return self.vec(a[0]), "V", 9
            raise No(ast.unparse(n)[:70])
        if f == "np.linalg.norm":
            return f"{self.vec(a[0], 9)}.len()", "F", 10
        if f == "np.cross":
            return f"{self.vec(a[0], 9)}.cross({self.vec(a[1])})", "V", 10
        if f == "np.random.default_rng":
            return f"Rng::new({self.as_t(a[0], 'I')})", "R", 10
        if f in ("U",):
            return f"union({self.as_t(a[0], L('M'))})", "M", 10
        if f == "D":
            return f"diff({self.as_t(a[0], 'M')}, {self.as_t(a[1], L('M'))})", "M", 10
        if f == "Manifold.batch_hull":
            return f"hull({self.as_t(a[0], L('M'))})", "M", 10
        if f == "Manifold.sphere":
            return f"sphere({self.fl(a[0])}, {self.seg(a[1])})", "M", 10
        if f == "Manifold.cylinder":
            return f"cylinder({', '.join(map(self.fl, a[:3]))}, {self.seg(a[3])})", "M", 10
        if f == "Manifold.cube":
            return f"Manifold::cube({', '.join(map(self.fl, a[0].elts))}, {'true' if len(a) > 1 and a[1].value else 'false'})", "M", 10
        if f == "Manifold.revolve":
            if len(a) > 2:
                return f"revolve_part({self.as_t(a[0], 'X')}, {self.seg(a[1])}, {self.fl(a[2])})", "M", 10
            return f"revolve({self.as_t(a[0], 'X')}, {self.seg(a[1])})", "M", 10
        if f == "Manifold.extrude":
            return f"Manifold::extrude({self.as_t(a[0], 'X')}, {self.fl(a[1])})", "M", 10
        if f == "Manifold.hull_points":
            return f"hull_points({self.as_t(a[0], L('V'))})", "M", 10
        if f == "Manifold":
            return "Manifold::empty()", "M", 10
        if f == "CrossSection.circle":
            return f"CrossSection::circle({self.fl(a[0])}, {self.seg(a[1])} as i32)", "X", 10
        if f == "rng.spawn":
            return "[rng.spawn()]", L("R"), 10
        if f == "CrossSection":
            return f"section({self.as_t(a[0].elts[0], L(('A', 2)))})", "X", 10
        if f in ("cyl", "cyl_x", "cyl_y", "rod"):
            return self.solid(f, a, kw)
        if f == "prism" and ("A" in kw or "O" in kw or len(a) > 3):
            q = {**dict(zip(["poly", "e0", "e1", "A", "O"], a)), **kw}
            c, t, _ = self.e(q["A"]) if "A" in q else ("CYC", "K", 10)
            o = self.vec(q["O"]) if "O" in q else "V3::splat(0.0)"
            return f"prism_on({self.as_t(q['poly'], L(('A', 2)))}, {self.fl(q['e0'])}, {self.fl(q['e1'])}, {c}, {o})", "M", 10
        if f == "_hull":
            return f"hull(&[{', '.join(self.man(q, 0, True) for q in a)}])" if not any(isinstance(q, ast.Starred) for q in a) else f"hull({self.as_t(a[0].value, L('M'))})", "M", 10
        if f == "_sphere":  # the coast files each have one
            self.cfg = True
            return f"sphere(1.0, cfg.seg({self.seg(a[0]) if a else 16}))", "M", 10
        if f == "_slope_xf":
            q = [self.vec(k) for k in a[1:]]
            return f"place({self.as_t(a[0], 'M')}, M3([{q[2]}, {q[3]}, {q[1]}]), {q[0]})", "M", 10
        if isinstance(n.func, ast.Attribute):
            return self.method(n, base, a, kw)
        return self.call(n, f, a, kw)

    def spread(self, args):
        """Arguments with `*sorted((a, b))` written out."""
        out = []
        for q in args:
            if isinstance(q, ast.Starred):
                c, t, _ = self.e(q.value)
                k = t[1] if t[0] == "A" else None
                if not k:
                    raise No(ast.unparse(q))
                out += [ast.copy_location(ast.Subscript(q.value, ast.Constant(i), ast.Load()), q) for i in range(k)]
            else:
                out.append(q)
        return out

    def solid(self, f, a, kw):
        names = {"cyl": ["x", "y", "z", "r", "h", "seg", "r2"], "cyl_x": ["cy", "cz", "r", "x0", "x1", "seg"], "cyl_y": ["cx", "cz", "r", "y0", "y1", "seg"], "rod": ["a", "b", "r", "seg"]}[f]
        q = {**dict(zip(names, self.spread(a))), **kw}
        if "seg" not in q:
            self.cfg = True
        seg = self.seg(q["seg"]) if "seg" in q else f"cfg.seg({24 if f == 'rod' else 48})"
        if f == "rod":
            return f"rod({self.vec(q['a'])}, {self.vec(q['b'])}, {self.fl(q['r'])}, {seg})", "M", 10
        c = [self.fl(q[k]) for k in names[:5]]
        if "r2" in q:
            return f"cone({', '.join(c[:4])}, {self.fl(q['r2'])}, {c[4]}, {seg})", "M", 10
        return f"{f}({', '.join(c)}, {seg})", "M", 10

    def method(self, n, base, a, kw):
        if base == "get" and self.t(n.func.value) == "Q":
            return f"face_ops(&{self.par(n.func.value, 9)}, {self.e(a[0])[0]})", L("W"), 10
        o = n.func.value
        c, t, q = self.e(o)
        c = self.wrap(c, q, 9)
        if t == "M":
            if base in ("translate", "rotate", "scale", "mirror"):
                if isinstance(a[0], ast.Tuple):
                    k = ", ".join(map(self.fl, a[0].elts))
                    return f"{c}.{base}([{k}])" if base == "mirror" else f"{c}.{base}({k})", "M", 10
                if base == "translate":
                    return f"at(&{c}, {self.vec(a[0])})", "M", 10
            if base == "is_empty":
                return f"{c}.is_empty()", "B", 10
            if base == "volume":
                return f"{c}.volume()", "F", 10
            if base == "hull":
                return f"hull(&[{self.own(o)}])", "M", 10
        if t == "R":
            if base == "uniform":
                if not a:
                    a = [ast.Constant(0.0), ast.Constant(1.0)]
                if len(a) == 1 and isinstance(a[0], ast.Starred):
                    k = self.e(a[0].value)[0]
                    if k.isidentifier():
                        return f"{c}.uniform({k}[0], {k}[1])", "F", 10
                    return f"{{ let [a, b] = {k}; {c}.uniform(a, b) }}", "F", 10
                if len(a) == 3:
                    return f"{c}.uniforms({self.fl(a[0])}, {self.fl(a[1])}, {self.seg(a[2])})", L("F"), 10
                return f"{c}.uniform({', '.join(map(self.fl, a))})", "F", 10
            if base == "integers":
                k = [ast.Constant(0), *a] if len(a) == 1 else a
                return f"{c}.integers({', '.join(self.as_t(q, 'I') for q in k)})", "I", 10
            if base == "normal" and len(a) == 2:
                return f"{c}.normal({', '.join(map(self.fl, a))})", "F", 10
            if base == "random":
                return f"{c}.unit()", "F", 10
        if t == "X" and base == "offset":
            return f"{c}.offset({self.fl(a[0])}, {ast.unparse(a[1]).replace('.', '::')}, 2.0, 0)", "X", 10
        if t == "X" and base == "translate":
            return f"{c}.translate({', '.join(map(self.fl, a[0].elts))})", "X", 10
        raise No(ast.unparse(n)[:80])

    def call(self, n, f, a, kw):
        b = self.look(f)
        if b and isinstance(b[1], tuple) and b[1][0] == "fn":
            _, sig, ret = b[1]
            args = self.fill(f, sig, a, kw)
            return f"{b[0]}({', '.join(args)})", ret, 10
        mod, d = self.m.find(f)
        real = d.name
        name = self.dr.kit.get(f, self.dr.kit.get(real, real))
        if (mod is not self.dr.m and not self.dr.public or f in self.dr.kit or mod.name in ("village.vkit", "village.vkit_fit")) and (name.lstrip("_") in kits() or name in kits() or "::" in name):
            rust = name if name in kits() else name.lstrip("_")
            file = None
            if "::" in name:
                file, rust = name.rsplit("::", 1)
            found = [q for q in kits()[rust] if not file or q[0] == file]
            found.sort(key=lambda q: not q[0].startswith("village"))
            _, types, cfg, ret, names = found[0]
            self.cfg |= cfg
            defaults = [None] * (len(d.args.args) - len(d.args.defaults)) + d.args.defaults
            self.dr.uses.add((found[0][0], rust))
            args = [(p.arg, q) for p, q in zip(d.args.args, defaults)]
            named = {a.rstrip("_").lower(): (a, q) for a, q in args}
            if set(names) <= set(named):  # a parameter that nothing uses may be gone
                sig = [(named[k][0], t, named[k][1]) for k, t in zip(names, types)]
            else:
                sig = [(a, t, q) for (a, q), t in zip(args, types)]
            args = self.fill(f, sig, a, kw, mod, [p.arg for p in d.args.args])
            return f"{rust}({', '.join(['cfg'] * cfg + args)})", ret, 10
        rust, sig, cfg, ret = self.dr.function(real, None, mod)
        self.cfg |= cfg
        return f"{rust}({', '.join(['cfg'] * cfg + self.fill(f, sig, a, kw, None, [p.arg for p in d.args.args]))})", ret, 10

    def fill(self, f, sig, a, kw, mod=None, order=None):
        q = {**dict(zip(order or [s[0] for s in sig], self.spread(a))), **kw}
        out = []
        for name, t, default in sig:
            if name in q:
                out.append(self.as_t(q[name], t))
            elif default is None:
                raise No(f"{f}() without {name}")
            else:
                old, self.m = self.m, mod or self.m
                try:
                    out.append(self.as_t(default, t))
                finally:
                    self.m = old
        return out

    def e_Lambda(self, n):
        raise No(ast.unparse(n)[:80])

    # ---- statements
    def put(self, c):
        self.out.append(c)

    def block(self, body, loop=False):
        self.scopes.append({})
        if loop:
            self.loops.append(None)
        self.stmts(body)
        if loop:
            self.loops.pop()
        self.scopes.pop()

    def stmts(self, body):
        for n in body:
            a = n.lineno
            while self.m.notes.get(a - 1, ("", False))[1]:
                a -= 1
            end = n.body[0].lineno - 1 if hasattr(n, "body") else n.end_lineno
            for line in range(a, max(end, n.lineno) + 1):
                if line in self.m.notes and (self.m.name, line) not in self.dr.said and not self.m.notes[line][0].startswith("---"):
                    self.dr.said.add((self.m.name, line))
                    self.put("// " + american(self.m.notes[line][0]))
            k = len(self.out)
            try:
                getattr(self, "s_" + type(n).__name__, self.bad)(n)
            except (No, KeyError, TypeError, AttributeError, IndexError, ValueError) as e:
                del self.out[k:]
                self.put(f"// TODO {type(e).__name__} {str(e).splitlines()[0]}")
                for line in ast.unparse(n).splitlines():
                    self.put("//      " + line)

    def bad(self, n):
        raise No(type(n).__name__)

    def s_Expr(self, n):
        if isinstance(n.value, ast.Constant):
            return
        c = n.value
        if isinstance(c, ast.Call) and isinstance(c.func, ast.Attribute) and c.func.attr in ("append", "extend"):
            name = c.func.value.id
            b = self.item(name, c.args[0] if c.func.attr == "append" else None, c.args[0] if c.func.attr == "extend" else None)
            t = b[1][1]
            self.muts.add(b[2])
            if c.func.attr == "append":
                self.put(f"{b[0]}.push({self.owned(c.args[0], t)});")
            else:
                self.put(f"{b[0]}.extend({self.it(c.args[0])[0]});")
            return
        raise No(ast.unparse(n)[:80])

    def item(self, name, one=None, many=None):
        """The binding of a list; the first item gives an empty list its type."""
        b = self.look(name)
        if b[1] == L("?"):
            t = self.t(one) if one is not None else self.it(many)[1]
            for s in reversed(self.scopes):
                if name in s:
                    s[name] = b = (b[0], L(t), *b[2:])
                    break
        return b

    def s_Import(self, n):
        pass

    s_ImportFrom = s_Pass = s_Import

    def s_AugAssign(self, n):
        name = n.target.id
        b = self.look(name)
        self.muts.add(b[2])
        if isinstance(b[1], tuple) and b[1][0] == "L":
            terms, q = [], n.value
            while isinstance(q, ast.BinOp) and isinstance(q.op, ast.Add):
                terms.insert(0, q.right)
                q = q.left
            for q in [q, *terms]:
                b = self.item(name, many=q)
                self.put(f"{b[0]}.extend({self.it(q)[0]});")
            return
        if b[1] == "M":
            s = {ast.Add: "+", ast.Sub: "-", ast.BitXor: "^"}[type(n.op)]
            self.put(f"{b[0]} = &{b[0]} {s} &{self.man(n.value, 9)};")
            return
        s = {ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.Div: "/"}[type(n.op)]
        self.put(f"{b[0]} {s}= {self.as_t(n.value, b[1]) if b[1] != 'V' or s in '+-' else self.fl(n.value)};")

    def s_Assign(self, n):
        for tgt in n.targets[::-1]:
            if isinstance(tgt, ast.Tuple):
                if isinstance(n.value, ast.Tuple):
                    vals = []
                    for q in n.value.elts:
                        t = self.t(q)
                        t = "F" if t == "I" else t
                        vals.append((self.owned(q, t), t))
                    self.put(f"let ({', '.join(self.pattern(q, t) for q, (c, t) in zip(tgt.elts, vals))}) = ({', '.join(c for c, t in vals)});")
                else:
                    c, t, q = self.e(n.value)
                    m = re.match(r"(.*)\.uniforms\((.*), \d+\)$", c)
                    if m:
                        c, t = "[" + ", ".join([f"{m[1]}.uniform({m[2]})"] * len(tgt.elts)) + "]", ("A", len(tgt.elts))
                    self.put(f"let {self.pattern(tgt, t)} = {c};")
                continue
            if not isinstance(tgt, ast.Name):
                raise No(ast.unparse(n)[:80])
            if isinstance(n.value, ast.Lambda):
                self.closure(tgt.id, n.value.args, n.value.body)
                continue
            if tgt.id in self.counts() | self.counters() and isinstance(n.value, ast.Constant) and type(n.value.value) is int:
                c, t = str(n.value.value), "I"
            elif isinstance(n.value, ast.Constant) and n.value.value is not None and not isinstance(n.value.value, (str, bool)):
                c, t = self.fl(n.value), "F"
            else:
                t = self.kind(n.value)
                if t == "I" and not isinstance(n.value, ast.Call):
                    t = "F"
                c = "Vec::new()" if t == L("?") else self.owned(n.value, t)
            b = self.look(tgt.id)
            if b and tgt.id not in self.scopes[-1] and not (isinstance(b[1], tuple) and b[1][0] == "fn"):
                self.muts.add(b[2])
                self.put(f"{b[0]} = {c};")
            else:
                self.put(f"let {self.bind(tgt.id, t)} = {c};")

    def closure(self, name, args, body):
        sig, self_scopes = [], self.scopes
        defaults = [None] * (len(args.args) - len(args.defaults)) + args.defaults
        self.scopes.append({})
        ps = []
        for a, q in zip(args.args, defaults):
            t = self.dr.types.get(f"{self.d.name}.{name}.{a.arg}", "F")
            sig.append((a.arg, t, q))
            ps.append(f"{self.bind(a.arg, t)}: {show(t, True)}")
        t = self.t(body)
        t = "F" if t == "I" else t
        c = self.owned(body, t)
        self.scopes.pop()
        self.put(f"let {self.bind(name, ('fn', sig, t))} = |{', '.join(ps)}| {c};")

    def s_FunctionDef(self, n):
        if len(n.body) == 1 and isinstance(n.body[0], ast.Return):
            return self.closure(n.name, n.args, n.body[0].value)
        sig = [(a.arg, self.dr.types.get(f"{self.d.name}.{n.name}.{a.arg}", "F"), None) for a in n.args.args]
        out, self.out, ret, self.ret = self.out, [], self.ret, None
        self.scopes.append({})
        ps = [f"{self.bind(a, t)}: {show(t, True)}" for a, t, _ in sig]
        self.stmts(n.body)
        self.scopes.pop()
        body, self.out, t, self.ret = self.out, out, self.ret, ret
        self.put(f"let {self.bind(n.name, ('fn', sig, t))} = |{', '.join(ps)}| {{")
        self.out += body
        self.put("};")

    def s_For(self, n):
        c, t = self.it(n.iter)
        self.scopes.append({})
        p = self.pattern(n.target, t)
        self.put(f"for {p} in {c} {{")
        self.block(n.body, True)
        self.scopes.pop()
        self.put("}")

    def s_While(self, n):
        self.put(f"while {self.cond(n.test)[0]} {{")
        self.block(n.body, True)
        self.put("}")

    def s_If(self, n):
        self.put(f"if {self.cond(n.test)[0]} {{")
        self.block(n.body)
        if n.orelse:
            self.put("} else {")
            self.block(n.orelse)
        self.put("}")

    def s_Continue(self, n):
        self.put("continue;")

    def s_Break(self, n):
        self.put("break;")

    def s_Return(self, n):
        last = n is self.d.body[-1] or not any(n is q for q in self.d.body)
        if self.main and isinstance(n.value, ast.Dict):
            ps = ", ".join(f'("{k.value}", {self.man(q, 0, True)})' for k, q in zip(n.value.keys, n.value.values))
            fit = [q for q in self.d.decorator_list if isinstance(q, ast.Call) and ast.unparse(q.func) == "make_room"]
            if fit:
                kw = {k.arg: self.fl(k.value) for k in fit[0].keywords}
                self.put(f"let mut pieces = vec![{ps}];")
                for q in fit[0].args:
                    self.put(f'make_room(&mut pieces, "{q.elts[0].value}", "{q.elts[1].value}", {kw.get("limit", "60.0")}, {kw.get("reach", "80.0")});')
                self.put("Ok(Built { pieces, info: Vec::new() })")
                return
            self.put(f"Ok(Built {{ pieces: vec![{ps}], info: Vec::new() }})")
            return
        t = self.t(n.value)
        t = "F" if t == "I" else t
        self.ret = t
        c = self.owned(n.value, t)
        self.put(c if n is self.d.body[-1] or last and isinstance(self.d.body[-1], ast.If) is False and not self.nested(n) else f"return {c};")

    def nested(self, n):
        return any(n is k for q in self.d.body if isinstance(q, (ast.If, ast.For, ast.While)) for k in ast.walk(q))

    def result(self):
        sig = self.dr.signature(self.d)
        head = []
        for a, t, q in sig:
            if self.main:
                if a == "seed":
                    self.scopes[-1]["seed"] = (str(q.value), "I", 0, 1, 0)
                continue
            if t == "R":
                self.scopes[-1][a] = ("rng", "R", 0, 1, 0)
                head.append("rng: &mut Rng")
            else:
                head.append(f"{self.bind(a, t)}: {show(t, True)}")
        self.stmts(self.d.body)
        body = "\n".join(self.out)
        doc = ast.get_docstring(self.d)
        doc = american(doc or "")
        doc = "".join(f"/// {q.strip()}\n" for q in doc.splitlines()) if doc and not self.main else ""
        cfg = self.cfg or "cfg" in body
        name = self.fn_name()
        if not re.search(r"\brng\b", body):
            head = [q for q in head if not q.startswith("rng:")]
            sig = [q for q in sig if q[1] != "R"]
        for a, t, _ in sig:  # these come by reference
            if t in ("M", "X", "Q") or t[0] == "L":
                a = self.name(a)
                body = re.sub(rf"&{a}\b(?!\.|\[|\()", a, body)
                if t[0] == "L":
                    body = re.sub(rf"\b{a}\.clone\(\)", f"{a}.to_vec()", body)
        if self.main:
            text = f"pub fn build(cfg: &Cfg) -> Result<Built> {{\n{body}\n}}"
        else:
            text = f"{doc}{'pub ' * self.dr.public}fn {name}({', '.join(['cfg: &Cfg'] * cfg + head)}) -> {show(self.ret) if self.ret else 'TODO'} {{\n{body}\n}}"
        text = re.sub(r"@(\d+)@(\w+)", lambda m: ("mut " if int(m[1]) in self.muts else "") + m[2], text)
        text = re.sub(r"let (\w+) = Rng::new", r"let mut \1 = Rng::new", text)
        return (name, sig, cfg, self.ret), text


def translate(module, functions, main=None, types=None, kit=None, public=False):
    d = Draft(module, types, kit, public)
    for f in functions:
        d.function(f, f == main)
    return (d.header(d.text(), main) if main else "") + d.text()


def part(module, args):
    """The draft for the arguments of `port.py part`."""
    names = [a for a in args if "=" not in a]
    pairs = dict(a.split("=", 1) for a in args if "=" in a)
    types = {k: rust_type(v) if len(v) > 1 else v for k, v in pairs.items() if "." in k}
    kit = {k: v for k, v in pairs.items() if "." not in k and k not in ("main", "pub")}
    return translate(module, names, names[-1] if "main" in pairs else None, types, kit, "pub" in pairs)
