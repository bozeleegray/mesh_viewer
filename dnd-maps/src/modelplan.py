"""Plans of the village buildings (#31, #32, #35 to #38), drawn from horizontal slices of the finished dnd-minis models (trace_plans.py), so walls, doors and furniture lie where the printed pieces have them.

Layer 22 shows the model with its roof lifted off, cut like a floor plan at `cut` mm above the floor; layer 05 shows
the complete model from above. Scenery without a removable roof looks the same on both layers. planstyles.py holds the
colours, and what slices cannot tell: fires, water, foliage, cloth."""
import hashlib
import json
import os
import subprocess
import sys

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import scale, translate
from shapely.geometry import Point, Polygon, box
from shapely.ops import unary_union

import natural as N
from infernal import Frame, _front
from maplib import organic as O
from maplib import style as ST
from maplib.palette import C
from planstyles import SETS, STYLES
import plans_capital
import plans_japan
import plans_jungle

H = HexColor
HERE = os.path.dirname(os.path.abspath(__file__))
MINIS = os.path.join(os.path.dirname(os.path.dirname(HERE)), "dnd-minis", "src")
CACHE = os.path.join(os.path.dirname(HERE), "plans")
MM = 25.4
WHITE = Color(1, 1, 1)
for _mod in (plans_capital, plans_japan, plans_jungle):       # sets with a style file of their own (#33, #34, #1634)
    SETS.update(_mod.SETS)
    STYLES.update(_mod.STYLES)
FIRE = (H("#e4622a"), H("#f9b23c"), H("#ffe58a"))


def has_plan(key):
    return key.split("_")[0] in SETS


def uses_plan(m, b):
    """The mine map draws its entrance from below (under.py); every other map shows the model plan."""
    return has_plan(b["key"]) and not m.d.get("underground")


# ------------------------------------------------------------ slices
def _stamp():
    """Hash of the sources the slices depend on, so the cache follows the models."""
    h = hashlib.sha256()
    for d in (os.path.join(MINIS, "village"), os.path.join(MINIS, "detailkit")):
        for f in sorted(os.listdir(d)):
            if f.endswith(".py"):
                h.update(open(os.path.join(d, f), "rb").read())
    h.update(open(os.path.join(HERE, "trace_plans.py"), "rb").read())
    return h.hexdigest()[:16]


_DATA = {}
_DIR = []


def cache_dir():
    if not _DIR:
        _DIR.append(os.path.join(CACHE, _stamp()))
    return _DIR[0]


def prepare(keys):
    """Slice the models of `keys` that are not in the cache (needs manifold3d, like dnd-minis itself)."""
    d = cache_dir()
    todo = sorted({k for k in keys if has_plan(k) and not os.path.exists(os.path.join(d, k + ".json"))})
    if todo:
        subprocess.run([sys.executable, os.path.join(HERE, "trace_plans.py"), d] + todo, check=True)


def digests(m):
    """{model key: hash of its slices} of the models that map m draws. The slices are rounded to 0.1 mm, so a change
    that cannot be seen on the map leaves the hash alone."""
    keys = sorted({b["key"] for b in m.d.get("buildings", []) if uses_plan(m, b)})
    prepare(keys)
    out = {}
    for k in keys:
        with open(os.path.join(cache_dir(), k + ".json"), "rb") as f:
            out[k] = hashlib.sha256(f.read()).hexdigest()[:12]
    return out


def slices(key):
    """{"size", "floor", "lifted", "parts": {name: [(z, geometry in squares), ...]}}"""
    if key not in _DATA:
        prepare([key])
        with open(os.path.join(cache_dir(), key + ".json")) as f:
            d = json.load(f)
        for pn, p in d["parts"].items():
            lv = []
            for z, rings in p["levels"]:
                g = Polygon()
                polys = [O.fix(Polygon([(r[i] / 254.0, r[i + 1] / 254.0) for i in range(0, len(r), 2)])) for r in rings]
                for q in sorted(polys, key=lambda q: -q.area):          # even-odd: holes lie inside larger rings
                    g = g.symmetric_difference(q)
                lv.append((z, O.fix(g)))
            d["parts"][pn] = lv
        d["lifted"] = STYLES.get(key, {}).get("lifted", d["lifted"])      # a style may open another storey (#33)
        _DATA[key] = d
    return _DATA[key]


def _merge(levels):
    """Slices of several pieces as one list [(z, geometry)], heights rounded to 0.5 mm."""
    by = {}
    for z, g in levels:
        by.setdefault(round(z * 2) / 2, []).append(g)
    return [(z, O.fix(unary_union(by[z]))) for z in sorted(by)]


# ------------------------------------------------------------ drawing
class Plan(Frame):
    def geom(self, g):
        """Plan geometry (u, v in squares) -> map geometry."""
        from shapely.ops import transform
        import numpy as np

        def f(u, v):
            u, v = np.asarray(u), np.asarray(v)
            x, y, w, h = self.x, self.y, self.w, self.h
            return {"s": (x + u, y + v), "n": (x + w - u, y + h - v), "e": (x + v, y + w - u), "w": (x + h - v, y + u)}[self.front]
        return O.fix(transform(f, g)) if not g.is_empty else g

    def fill(self, g, col, a=1.0):
        ST.fill(self.cv, self.ctx, g, col, a)

    def line(self, g, lw, a=1.0, col=None):
        N.stroke_geom(self.cv, self.ctx, g, col or C["ink"], lw, a)


def _mix(a, b, t):
    return Color(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t)


def _sq(shape):
    """Shape in mm -> squares."""
    return scale(shape, 1 / MM, 1 / MM, origin=(0, 0))


def _relief(F, levels, color, z0, z1, ink=0.34, lw=0.7, lift=0.22, bevel=0.035, paint=(), tint=0.12):
    """Stacked slices: lighter with height, lit from the north-west. Coinciding outlines of vertical faces add up to a
    dark line, while the outlines of a slope stay faint. paint: [(shape, colour, z from)] recolours parts."""
    for z, g0 in levels:
        if g0.is_empty:
            continue
        t = max(0.0, min(1.0, (z - z0) / max(1.0, z1 - z0)))
        c = color(z) if callable(color) else color
        g = F.geom(g0)
        F.fill(g, _mix(_mix(c, C["ink"], tint), WHITE, lift * t))
        for shape, col, zf in paint:
            if z >= zf:
                q = O.fix(g0.intersection(shape))
                if not q.is_empty:
                    F.fill(F.geom(q), _mix(_mix(col, C["ink"], 0.12), WHITE, lift * t))
        F.fill(O.fix(g.difference(translate(g, bevel, bevel))), WHITE, 0.24)
        F.fill(O.fix(g.difference(translate(g, -bevel, -bevel))), ST.SHADOW, 0.3)
        F.line(g, lw, ink)


def _shadow(F, g, h):
    """Cast shadow of a mass h mm tall, joined to its foot."""
    if g.is_empty:
        return
    d = min(0.4, h / MM * 0.18)
    m = F.geom(g.buffer(0.02).simplify(0.02))
    dx, dy = d, d * 1.15
    quads = [m, translate(m, dx, dy)]
    for p in O.polygons(m):
        r = list(p.exterior.coords)
        quads += [Polygon([a, b, (b[0] + dx, b[1] + dy), (a[0] + dx, a[1] + dy)]).buffer(0) for a, b in zip(r, r[1:])]
    sweep = O.fix(unary_union(quads))
    ST.soft_shadow(F.cv, F.ctx, sweep, 0.0, 0.0, 0.14, 0.42, 5)


def _style(key):
    st = dict(SETS[key.split("_")[0]])
    st.update(STYLES.get(key, {}))
    for k in ("water", "liquid"):
        st[k] = [(_sq(q), c) for q, c in st.get(k, [])]
    st["paint"] = [(_sq(q), c, 0) for q, c in st.get("paint", [])]
    st["top_paint"] = [(_sq(q), c, z) for q, c, z in st.get("top_paint", [])]
    st["low_paint"] = [(_sq(q), c, 0) for q, c in st.get("low_paint", [])]
    st["planks"] = [(_sq(q), c) for q, c in st.get("planks", [])]
    if "room" in st:
        st["room"] = _sq(st["room"])
    return st


def _scatter(d, st, lift):
    """Small loose things on the base plate (lily pads and reeds, toadstools and leaves) as one paint entry."""
    if "scatter" not in st:
        return []
    fl = d["floor"] + 0.3
    lv = [g for pn in d["parts"] if pn not in lift for z, g in d["parts"][pn] if z > fl]
    small = [p for p in O.polygons(O.fix(unary_union(lv).buffer(0.004))) if p.area < st.get("scatter_max", 0.034)]
    return [(O.fix(unary_union(small).buffer(0.01)), st["scatter"], 0)] if small else []


def _planks(F, items):
    """Boards laid across a walkway whose thin deck the slices miss."""
    for q, c in items:
        x0, y0, x1, y1 = q.bounds
        tall = y1 - y0 > x1 - x0
        n = max(1, int(round(max(x1 - x0, y1 - y0) / 0.13)))
        for k in range(n):
            a, e = (k + 0.06) / n, (k + 0.94) / n
            b = box(x0, y0 + (y1 - y0) * a, x1, y0 + (y1 - y0) * e) if tall else box(x0 + (x1 - x0) * a, y0, x0 + (x1 - x0) * e, y1)
            g = F.geom(b)
            F.fill(g, _mix(c, C["ink"], 0.05 + 0.13 * ((k * 7) % 5) / 4))
            F.fill(O.fix(g.difference(translate(g, 0.025, 0.025))), WHITE, 0.25)
            F.line(g, 0.5, 0.7)


def _water(F, items):
    for q, c in items:
        g = F.geom(q)
        F.fill(g, c)
        ST.edge_wash(F.cv, F.ctx, g, C["ink"], 0.07, 0.35, 3)
        F.line(g, 0.6, 0.7)


def _marks(F, st, top):
    if top and st["lifted"]:
        return
    for x, y, r in st.get("fire", []):
        X, Y = F.pt(x / MM, y / MM)
        ST.glow(F.cv, F.ctx, X, Y, r / MM * 3.4, FIRE[1], 0.32, 5)
        for k, c in zip((1.0, 0.68, 0.34), FIRE):
            F.fill(Point(X, Y).buffer(r / MM * k, resolution=8), c)
    for x, y, r in st.get("lamp", []):
        X, Y = F.pt(x / MM, y / MM)
        ST.glow(F.cv, F.ctx, X, Y, r / MM * 4, FIRE[2], 0.35, 5)
        F.fill(Point(X, Y).buffer(r / MM, resolution=8), FIRE[2])


def draw_plan(cv, ctx, b, i, top):
    """Plan of building i: its ground floor (layer 22) or, with `top`, its roof (layer 05)."""
    d = slices(b["key"])
    st = _style(b["key"])
    d = dict(d, lifted=list(st.get("lift", d["lifted"])))         # pieces taken off for the open plan
    st["lifted"] = bool(d["lifted"]) or st.get("cut_open", False)
    sc = _scatter(d, st, d["lifted"])
    st["low_paint"] = sc + st["low_paint"]
    st["paint"] = st["paint"] + sc
    st["base_paint"] = [(q, c, d["floor"] + 0.4) for q, c, _ in st["low_paint"]] + st["top_paint"]
    F = Plan(cv, ctx, b, _front(b))
    (_top if top or not st["lifted"] else _open)(F, d, st)
    _marks(F, st, top)


def _inside(wall, plate):
    """Area enclosed by the walls: door and window gaps closed, holes filled. Returns (room, wall line)."""
    hull = wall.convex_hull.area
    for r in (0.3, 0.42, 0.55, 0.7):
        g = O.fix(wall.buffer(r, join_style=2).buffer(-r, join_style=2))
        holes = [Polygon(q) for p in O.polygons(g) for q in p.interiors]
        room = O.fix(unary_union(holes).intersection(plate)) if holes else Polygon()
        if room.area > 0.3 * hull:
            return room, g
    return Polygon(), wall


def _open(F, d, st):
    fl = float(st.get("level", d["floor"]))
    cut = fl + float(st["cut"])
    lv = _merge([q for pn in d["parts"] if pn not in d["lifted"] for q in d["parts"][pn]])
    plate = lv[0][1]
    low = [(z, g) for z, g in lv if z <= fl + 0.3]
    mid = [(z, g) for z, g in lv if fl + 0.3 < z <= cut]
    wall = mid[-1][1] if mid else Polygon()
    thick = O.fix(unary_union([p for p in O.polygons(wall) if p.area > 0.05] or [Polygon()]))
    room, line = _inside(thick, plate)
    room = st.get("room", room)
    _shadow(F, plate, 2.5)
    _shadow(F, thick, 34)
    gz = d["floor"] + 0.3
    _relief(F, low, lambda z: st["ground"] if z <= gz else st.get("body", st["wall"]), 0, fl, 0.4, 0.5, 0.05, 0.02,
            [(q, c, gz) for q, c, _ in st["low_paint"]], tint=0.03)
    _planks(F, st["planks"])
    _water(F, st["water"])
    if st["floor"] is not None and not room.is_empty:
        F.fill(F.geom(room.difference(unary_union([q for q, _ in st["water"]] or [Polygon()]))), st["floor"])
        for z, g in low[-2:]:
            F.line(F.geom(O.fix(g.intersection(room))), 0.4, 0.5)
        ST.edge_wash(F.cv, F.ctx, F.geom(room), ST.SHADOW, 0.25, 0.25, 4)
    # furniture: every separate body on the floor gets its own tone; sills and thresholds that of the wall
    near = thick.buffer(0.02)
    seeds = [p for z, g in mid[:3] for p in O.polygons(O.fix(g.difference(near))) if p.area > 0.002]
    bodies = sorted(O.polygons(O.fix(unary_union(seeds).buffer(0.012))) if seeds else [], key=lambda p: (round(p.centroid.y, 2), p.centroid.x))
    sill = _mix(st["wall"], WHITE, 0.3)
    band = line.buffer(0.03)
    tone = [(p, sill if p.intersection(band).area > 0.7 * p.area else st["furn"][k % len(st["furn"])]) for k, p in enumerate(bodies)]
    for p in bodies:
        ST.soft_shadow(F.cv, F.ctx, F.geom(p), 0.05, 0.06, 0.06, 0.35, 3)
    for z, g in mid:
        groups = {}
        for p in O.polygons(O.fix(g.difference(near))):
            q = p.representative_point()
            c = next((c for b_, c in tone if b_.distance(q) < 0.01), st["furn"][0])
            groups.setdefault(c.hexval(), (c, []))[1].append(p)
        for _, (c, ps) in sorted(groups.items()):
            _relief(F, [(z, O.fix(unary_union(ps)))], c, fl, cut, 0.4, 0.6, 0.3, 0.018, () if c is sill else st["paint"])
    _water(F, st["liquid"])
    g = F.geom(thick)                                                   # walls, solid where the plan cuts them
    F.fill(g, st["wall"])
    F.fill(O.fix(g.difference(translate(g, 0.03, 0.03))), WHITE, 0.3)
    F.fill(O.fix(g.difference(translate(g, -0.03, -0.03))), ST.SHADOW, 0.35)
    F.line(g, 1.5)
    F.line(F.geom(plate), 0.8, 0.7)


def _top(F, d, st):
    parts = d["parts"]
    tops = {pn: lv[-1][0] for pn, lv in parts.items()}
    fl = d["floor"]
    plate = _merge([lv[0] for lv in parts.values()])[0][1]
    mass = O.fix(unary_union([g for lv in parts.values() for z, g in lv if z > fl + 10] or [Polygon()]))
    _shadow(F, plate, 2.5)
    _shadow(F, mass, max(tops.values()))
    lifted = set(d["lifted"])
    wet = O.fix(unary_union([q for q, _ in st["water"]] or [Polygon()]))
    for pn in sorted(parts, key=lambda pn: (parts[pn][0][0], tops[pn])):
        base = pn not in lifted
        lv = parts[pn]
        if base:
            _relief(F, [q for q in lv if q[0] <= fl + 0.3], st["ground"], 0, tops[pn], tint=0.03)
            if not st.get("planks_over"):
                _planks(F, st["planks"])
            lv = [q for q in lv if q[0] > fl + 0.3]
            if not wet.is_empty and lv:
                _water(F, st["water"])
        col = st.get("top", {}).get(pn) or (st.get("body", st["wall"]) if base else st["roof"])
        _relief(F, lv, col, 0 if base else parts[pn][0][0], tops[pn], paint=st["base_paint"] if base else st["top_paint"])
        if base:
            _water(F, st["liquid"])
            if st.get("planks_over"):
                _planks(F, st["planks"])
    F.line(F.geom(mass), 1.2)
