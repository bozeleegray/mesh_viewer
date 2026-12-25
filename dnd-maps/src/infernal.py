"""Infernal Citadel art (#1447): ash waste, basalt paving, lava, the citadel wall and top-down plans of the
Infernal Citadel buildings (#229), whose footprints follow the dnd-minis models.

Terrain renders (`render:` on an area): basalt_floor, basalt_bank, lava_flow, ash_drift, basalt_columns, citadel_wall.
Layer 03 features: glow_crack (`at: [[x, y], ...]`), avenue (`rect`), infernal_circle (`center`, `radius`),
basalt_steps (`rect`, `down: n|s|e|w`). Dressing props: PROPS at the end of the file.
Grid positions are continuous squares, x east and y south."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, translate
from shapely.geometry import MultiPoint, Point, Polygon, box
from shapely.ops import voronoi_diagram

import natural as N
from maplib import organic as O
from maplib import style as ST
from maplib.grid import cell, region, rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
PAVING = [H("#8f868c"), H("#867d84"), H("#988f94"), H("#7f767d")]
JOINT = H("#5b5259")
FLOOR = [H("#a39a9d"), H("#9a9195"), H("#ada4a6"), H("#928a8e")]
STONE = H("#5a525a")
STONE_LIGHT = H("#776e76")
STONE_DARK = H("#38323a")
IRON = H("#6a6a72")
LAVA = H("#e4622a")
LAVA_HOT = H("#f9b23c")
LAVA_CORE = H("#ffe58a")
CRUST = [H("#6b433a"), H("#7a4a3c"), H("#5b3a35")]
BONE = H("#ece2cc")
FLESH = H("#a4645c")
CLOTH = H("#8e2f2f")
WOOD = H("#7a5a42")
PAPER = H("#efe3c4")
SOUL = H("#a9d8cf")

RENDERS = ("basalt_floor", "basalt_bank", "lava_flow", "ash_drift", "basalt_columns", "citadel_wall")
FEATURES = ("glow_crack", "avenue", "infernal_circle", "basalt_steps")


# ------------------------------------------------------------ helpers
def _clip(cv, ctx, g):
    from reportlab.pdfgen.canvas import FILL_EVEN_ODD
    cv.clipPath(N.gpath(cv, ctx, g), stroke=0, fill=0, fillMode=FILL_EVEN_ODD)


def _ink(cv, ctx, g, lw=0.8, color=None):
    N.stroke_geom(cv, ctx, g, color or C["ink"], lw)


def _flat(cv, ctx, g, fill, lw=0.7):
    ST.fill(cv, ctx, g, fill)
    if lw:
        _ink(cv, ctx, g, lw)


def _solid(cv, ctx, g, fill, lw=1.0, shadow=0.1, bevel=0.03):
    """Raised block: cast shadow to the south-east, lit north-west edge, inked outline."""
    if shadow:
        ST.soft_shadow(cv, ctx, g, shadow, shadow * 1.2, 0.12, 0.45, 4)
    ST.fill(cv, ctx, g, fill)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, bevel, bevel))), WHITE, 0.3)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, -bevel, -bevel))), ST.SHADOW, 0.35)
    _ink(cv, ctx, g, lw)


def _disc(x, y, r, n=12):
    return Point(x, y).buffer(r, resolution=n)


def _octagon(x, y, a):
    r = a / math.cos(math.pi / 8)
    return Polygon([(x + r * math.cos(math.pi / 8 * (2 * k + 1)), y + r * math.sin(math.pi / 8 * (2 * k + 1))) for k in range(8)])


def _voronoi(g, step, rng, gap):
    """Irregular cells about `step` across that fill g, `gap` apart."""
    x0, y0, x1, y1 = g.bounds
    seeds, y, row = [], y0 - step, 0
    while y < y1 + step:
        x = x0 - step + (step / 2 if row % 2 else 0)
        while x < x1 + step:
            seeds.append((x + rng.uniform(-0.28, 0.28) * step, y + rng.uniform(-0.28, 0.28) * step))
            x += step
        y += step * 0.87
        row += 1
    from shapely.prepared import prep
    near = prep(g)
    for c in voronoi_diagram(MultiPoint(seeds), envelope=g.envelope.buffer(1.0)).geoms:
        if near.intersects(c):
            for p in O.polygons(O.fix(c.intersection(g).buffer(-gap / 2, join_style=2))):
                if p.area > 0.004:
                    yield p


def _pave(cv, ctx, g, rng, step=0.46, tones=PAVING, joint=JOINT, lw=0.3):
    ST.fill(cv, ctx, g, joint)
    for p in _voronoi(g, step, rng, 0.035):
        ST.fill(cv, ctx, p, rng.choice(tones))
        if lw:
            _ink(cv, ctx, p, lw, STONE_DARK)


def _lava(cv, ctx, g, rng, step=0.55, crust=0.5, rim=True):
    """Glowing melt, hottest away from the edge, with drifting crust plates."""
    ST.fill(cv, ctx, g, LAVA)
    for d, col, a in ((0.12, LAVA_HOT, 0.35), (0.35, LAVA_HOT, 0.45), (0.7, LAVA_CORE, 0.4)):
        ST.fill(cv, ctx, g.buffer(-d), col, a)
    for p in _voronoi(g, step, rng, 0.16):
        if rng.random() < crust:
            q = O.fix(p.buffer(-0.03).buffer(0.03))
            if q.area > 0.02:
                ST.fill(cv, ctx, q, rng.choice(CRUST), 0.85)
                ST.fill(cv, ctx, O.fix(q.difference(translate(q, 0.03, 0.03))), LAVA_HOT, 0.45)
    if rim:
        ST.edge_wash(cv, ctx, g, STONE_DARK, 0.16, 0.6, 4)
        _ink(cv, ctx, g, 1.3, STONE_DARK)


def _mark(cv, ctx, k, x, y, r, color=None, lw=1.2, ang=0.0):
    """The four invented marks of the model kit (village/hell_kit.py): eye, trident, horned head, flame in a bowl."""
    L = {0: [[(-1, 0), (-0.5, -0.45), (0, -0.6), (0.5, -0.45), (1, 0), (0.5, 0.45), (0, 0.6), (-0.5, 0.45), (-1, 0)], [(0, -0.35), (0, 0.35)]],
         1: [[(0, 1), (0, -1)], [(-0.7, -0.8), (-0.7, -0.2), (0, 0.2), (0.7, -0.2), (0.7, -0.8)]],
         2: [[(-0.8, -1), (-0.65, -0.35), (-0.4, 0.3), (0, 0.9), (0.4, 0.3), (0.65, -0.35), (0.8, -1)], [(-0.65, -0.35), (0, -0.1), (0.65, -0.35)]],
         3: [[(-0.8, 0.2), (-0.45, 0.8), (0.45, 0.8), (0.8, 0.2)], [(-0.35, 0.3), (-0.3, -0.3), (0.05, -1), (0.35, -0.2), (0.3, 0.3)]]}[k % 4]
    ca, sa = math.cos(math.radians(ang)), math.sin(math.radians(ang))
    for pts in L:
        N.polyline(cv, ctx, [(x + r * (u * ca - v * sa), y + r * (u * sa + v * ca)) for u, v in pts], color or CLOTH, lw)


def _skull(cv, ctx, x, y, r):
    _flat(cv, ctx, O.fix(_disc(x, y, r).union(box(x - 0.5 * r, y + 0.5 * r, x + 0.5 * r, y + 1.35 * r))), BONE, 0.5)
    for q in (-0.4, 0.4):
        ST.fill(cv, ctx, _disc(x + q * r, y + 0.15 * r, 0.25 * r, 5), STONE_DARK)


def _fire(cv, ctx, x, y, r, bowl=True):
    """Fire bowl of radius r."""
    ST.glow(cv, ctx, x, y, r * 3.2, LAVA_HOT, 0.3, 5)
    if bowl:
        _solid(cv, ctx, _disc(x, y, r), IRON, 0.8, 0.05, 0.02)
    ST.fill(cv, ctx, _disc(x, y, r * 0.75), LAVA)
    ST.fill(cv, ctx, _disc(x, y, r * 0.5), LAVA_HOT)
    ST.fill(cv, ctx, _disc(x, y, r * 0.24), LAVA_CORE)


def _horn(cv, ctx, x, y, L, a, w=0.07, color=None):
    """Tapering horn from (x, y) of length L in direction a (degrees, clockwise from east)."""
    t = math.radians(a)
    ux, uy = math.cos(t), math.sin(t)
    g = Polygon([(x - uy * w, y + ux * w), (x + ux * L * 0.55 - uy * w * 0.8, y + uy * L * 0.55 + ux * w * 0.8), (x + ux * L, y + uy * L),
                 (x + ux * L * 0.5 + uy * w * 0.5, y + uy * L * 0.5 - ux * w * 0.5), (x + uy * w, y - ux * w)])
    _solid(cv, ctx, O.fix(g), color or STONE_DARK, 0.6, 0.03, 0.015)


def _chain(cv, ctx, p, q, lw=2.2):
    n = max(2, int(math.dist(p, q) / 0.11))
    for i in range(n):
        x, y = p[0] + (q[0] - p[0]) * (i + 0.5) / n, p[1] + (q[1] - p[1]) * (i + 0.5) / n
        a = math.degrees(math.atan2(q[1] - p[1], q[0] - p[0]))
        g = rotate(box(x - 0.055, y - (0.035 if i % 2 else 0.018), x + 0.055, y + (0.035 if i % 2 else 0.018)), a, origin=(x, y))
        _flat(cv, ctx, g, IRON, 0.45)


# ------------------------------------------------------------ terrain
def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    rng = rng_for(ctx.m.key, "infernal%d" % idx)
    if lowink:
        return _lowink(cv, ctx, g, spec, idx)
    {"basalt_floor": _floor, "basalt_bank": _bank, "lava_flow": _flow, "ash_drift": _drift, "basalt_columns": _columns,
     "citadel_wall": _wall}[spec["render"]](cv, ctx, g, spec, rng, idx)


def _lowink(cv, ctx, g, spec, idx):
    from layers import _hatch
    r = spec["render"]
    if r == "basalt_floor":
        return N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.7, 0.8)
    if r == "citadel_wall":
        g = wall_geom(ctx.m, idx)
    N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.0)
    style = {"lava_flow": "waves2", "ash_drift": "dots", "basalt_columns": "cross", "citadel_wall": "cross", "basalt_bank": None}[r]
    if style:
        _hatch(cv, ctx, N.gpath(cv, ctx, g), style, C["lowink_hatch"], lw=0.5, geom=g)
    else:
        N._cell_bank_hachures(cv, ctx, ctx.m.areas[idx][1], True)


def _floor(cv, ctx, g, spec, rng, idx):
    ST.soft_shadow(cv, ctx, g, 0.05, 0.06, 0.25, 0.3, 4)
    _pave(cv, ctx, g, rng, float(spec.get("step", 0.5)))
    for _ in range(int(g.area / 5)):
        x0, y0, x1, y1 = g.bounds
        q = O.fix(_disc(rng.uniform(x0, x1), rng.uniform(y0, y1), rng.uniform(0.6, 1.6)).intersection(g))
        ST.fill(cv, ctx, q, rng.choice([STONE_DARK, WHITE]), 0.05)
    ST.edge_wash(cv, ctx, g, C["ash"], 0.3, 0.4, 4)
    _ink(cv, ctx, g, 0.8, JOINT)


def _bank(cv, ctx, g, spec, rng, idx):
    ST.fill(cv, ctx, g, STONE_LIGHT)
    ST.edge_wash(cv, ctx, g, STONE_DARK, 0.4, 0.4)
    N._cell_bank_hachures(cv, ctx, ctx.m.areas[idx][1], False)
    _ink(cv, ctx, g, 1.0)


def _flow(cv, ctx, g, spec, rng, idx):
    wide = g.area > 6
    if wide:
        for d, a in ((0.9, 0.12), (0.55, 0.16), (0.28, 0.22)):        # glow and scorched ground along the melt
            ST.fill(cv, ctx, O.fix(g.buffer(d)), LAVA if d > 0.3 else STONE_DARK, a)
    _lava(cv, ctx, g, rng, 0.75 if wide else 0.4, 0.55 if wide else 0.35)


def _drift(cv, ctx, g, spec, rng, idx):
    ST.soft_shadow(cv, ctx, g, 0.08, 0.1, 0.2, 0.2, 4)
    ST.fill(cv, ctx, g, H("#d6cec8"))
    ST.edge_wash(cv, ctx, g, H("#9d928c"), 0.4, 0.35)
    cv.saveState()
    _clip(cv, ctx, g)
    x0, y0, x1, y1 = g.bounds
    y = y0
    while y < y1:                                                     # wind ripples
        x = x0 + rng.uniform(0, 0.6)
        while x < x1:
            L = rng.uniform(0.4, 1.1)
            N.polyline(cv, ctx, [(x + L * t / 6, y + 0.06 * math.sin(math.pi * t / 6)) for t in range(7)], H("#a99e97"), 0.8, 0.8)
            x += L + rng.uniform(0.15, 0.5)
        y += rng.uniform(0.16, 0.26)
    cv.restoreState()


def _columns(cv, ctx, g, spec, rng, idx):
    """Clusters of hexagonal basalt columns seen from above, the tallest lightest."""
    ST.soft_shadow(cv, ctx, g, 0.25, 0.3, 0.2, 0.45, 5)
    ST.fill(cv, ctx, g, STONE_DARK)
    r, tone = 0.2, [STONE_DARK, STONE, H("#685f67"), STONE_LIGHT, H("#8a8188")]
    x0, y0, x1, y1 = g.bounds
    c = g.centroid
    size = math.sqrt(g.area)
    y, row = y0, 0
    while y < y1 + r:
        x = x0 + (r * 0.87 if row % 2 else 0)
        while x < x1 + r:
            hx = Polygon([(x + r * 0.96 * math.sin(math.pi / 3 * k), y + r * 0.96 * math.cos(math.pi / 3 * k)) for k in range(6)])
            if g.contains(Point(x, y)):
                near = 1 - min(1, math.dist((x, y), (c.x, c.y)) / (size * 0.65))
                _flat(cv, ctx, hx, tone[min(4, max(0, int(near * 4 + rng.uniform(-0.6, 1.4))))], 0.5)
                ST.fill(cv, ctx, O.fix(hx.difference(translate(hx, 0.03, 0.03))), WHITE, 0.2)
            x += r * 1.74
        y += r * 1.5
        row += 1


# ---- citadel wall: outer face 0.15 squares inside the footprint line, as on the printed modules
def wall_geom(m, idx):
    """Wall band of a ring area (`ring`, minus openings): 0.81 squares thick, flush with the printed hell_wall."""
    spec = m.areas[idx][2]
    c0, r0, c1, r1 = region(spec["ring"])
    g = box(c0 + 0.15, r0 + 0.15, c1 + 0.85, r1 + 0.85).difference(box(c0 + 0.96, r0 + 0.96, c1 + 0.04, r1 + 0.04))
    for q in spec.get("minus", []):
        a, b, c, d = region(q)
        g = g.difference(box(a, b - 0.5, c + 1, d + 1.5))
    return O.fix(g)


def _wall(cv, ctx, _, spec, rng, idx):
    g = wall_geom(ctx.m, idx)
    c0, r0, c1, r1 = region(spec["ring"])
    ST.soft_shadow(cv, ctx, g, 0.35, 0.42, 0.25, 0.5, 6)
    _pave(cv, ctx, g, rng, 0.3, [STONE_LIGHT, H("#6e656d"), H("#817880")], STONE_DARK, 0.25)
    par = O.fix(g.difference(box(c0 + 0.31, r0 + 0.31, c1 + 0.69, r1 + 0.69)))
    _flat(cv, ctx, par, STONE, 0.8)
    runs = [((c0 + 0.6, r0 + 0.23), (c1 + 0.4, r0 + 0.23), -90), ((c0 + 0.6, r1 + 0.77), (c1 + 0.4, r1 + 0.77), 90),
            ((c0 + 0.23, r0 + 0.6), (c0 + 0.23, r1 + 0.4), 180), ((c1 + 0.77, r0 + 0.6), (c1 + 0.77, r1 + 0.4), 0)]
    for (ax, ay), (bx, by), a in runs:                               # horned merlons, two to a square, and claws at the foot
        n = int(round((abs(bx - ax) + abs(by - ay)) * 2))
        for i in range(n):
            x, y = ax + (bx - ax) * (i + 0.5) / n, ay + (by - ay) * (i + 0.5) / n
            if not par.contains(Point(x, y)):
                continue
            t = math.radians(a)
            if i % 2 == 0:
                _horn(cv, ctx, x + 0.06 * math.cos(t), y + 0.06 * math.sin(t), 0.16, a, 0.09, STONE)
            _solid(cv, ctx, box(x - 0.11, y - 0.07, x + 0.11, y + 0.07) if a % 180 else box(x - 0.07, y - 0.11, x + 0.07, y + 0.11), STONE_LIGHT, 0.6, 0.04, 0.02)
    _ink(cv, ctx, g, 1.6)


# ------------------------------------------------------------ features
def draw_feature(cv, ctx, f):
    rng = rng_for(ctx.m.key, f["name"])
    {"glow_crack": _crack, "avenue": _avenue, "infernal_circle": _circle, "basalt_steps": _steps}[f["type"]](cv, ctx, f, rng)


def _crack(cv, ctx, f, rng):
    """Glowing crack in the ground; decoration only, a figure can stand on it."""
    pts = f["at"]
    out = []
    for (x0, y0), (x1, y1) in zip(pts[:-1], pts[1:]):
        n = max(2, int(math.dist((x0, y0), (x1, y1)) / 0.3))
        out += [(x0 + (x1 - x0) * i / n + rng.uniform(-0.12, 0.12), y0 + (y1 - y0) * i / n + rng.uniform(-0.12, 0.12)) for i in range(n)]
    out.append(tuple(pts[-1]))
    twigs = [[p, (p[0] + rng.uniform(-0.7, 0.7), p[1] + rng.uniform(-0.7, 0.7))] for p in out[2:-2:4]]
    for ln, k in [(out, 1.0)] + [(t, 0.55) for t in twigs]:
        for lw, col, a in ((12, LAVA, 0.18), (6.5, STONE_DARK, 0.75), (3.6, LAVA, 1.0), (1.4, LAVA_CORE, 1.0)):
            N.polyline(cv, ctx, ln, col, lw * k, a)


def _avenue(cv, ctx, f, rng):
    """Processional avenue: large slabs with a marked slab every third square."""
    c0, r0, c1, r1 = region(f["rect"])
    g = box(c0 + 0.08, r0, c1 + 0.92, r1 + 1)
    ST.fill(cv, ctx, g, JOINT)
    for r in range(r0, r1 + 1):
        for k in range(2 * (c1 - c0 + 1)):
            q = box(c0 + 0.1 + k * 0.4725, r + 0.02, c0 + 0.1 + (k + 1) * 0.4725 - 0.03, r + 0.98)
            _solid(cv, ctx, q.intersection(g), rng.choice(FLOOR), 0.4, 0, 0.02)
    _ink(cv, ctx, g, 1.2)
    xm = (c0 + c1 + 1) / 2
    for i, r in enumerate(range(r0 + 1, r1 + 1, 2)):
        q = Polygon([(xm, r - 0.12), (xm + 0.62, r + 0.5), (xm, r + 1.12), (xm - 0.62, r + 0.5)])
        _solid(cv, ctx, q, STONE_LIGHT, 0.9, 0, 0.03)
        _mark(cv, ctx, i, xm, r + 0.5, 0.26, LAVA_HOT, 1.8)


def _circle(cv, ctx, f, rng):
    """Carved ring with the four marks and glowing grooves."""
    x, y = f["center"]
    R = float(f["radius"])
    ST.glow(cv, ctx, x, y, R * 1.25, LAVA_HOT, 0.25, 6)
    ring = _disc(x, y, R, 32).difference(_disc(x, y, R * 0.8, 32))
    _solid(cv, ctx, ring, STONE, 1.1, 0.04, 0.03)
    n = 12
    for k in range(n):
        a = 360 / n * k
        _mark(cv, ctx, k, x + 0.9 * R * math.cos(math.radians(a)), y + 0.9 * R * math.sin(math.radians(a)), 0.07 * R, LAVA_HOT, 1.2, a + 90)
    q = [(x + 0.78 * R * math.cos(math.radians(60 * k - 90)), y + 0.78 * R * math.sin(math.radians(60 * k - 90))) for k in range(6)]
    for tri in (q[0::2] + q[:1], q[1::2] + q[1:2], q + q[:1]):
        N.polyline(cv, ctx, tri, STONE_DARK, 3.2, 0.8)
        N.polyline(cv, ctx, tri, LAVA_HOT, 1.4)


def _steps(cv, ctx, f, rng):
    c0, r0, c1, r1 = region(f["rect"])
    down = f.get("down", "s")
    n = 5
    for k in range(n):                                                # k = 0 at the top of the flight
        t0, t1 = k / n, (k + 1) / n
        q = {"s": box(c0, r0 + t0, c1 + 1, r0 + t1), "n": box(c0, r1 + 1 - t1, c1 + 1, r1 + 1 - t0),
             "e": box(c0 + t0, r0, c0 + t1, r1 + 1), "w": box(c1 + 1 - t1, r0, c1 + 1 - t0, r1 + 1)}[down]
        _solid(cv, ctx, q, FLOOR[k % 4], 0.8, 0.03, 0.035)
    for x in (c0 + 0.12, c1 + 0.88):
        _fire(cv, ctx, x, r0 + 0.5 if down in "ns" else r0 + 0.2, 0.12)


# ------------------------------------------------------------ building plans (layers 05 and 22)
class Frame:
    """Plan frame of a building: u across the front, v from the back wall (0) to the front (h). `front` is the map side
    the model's front (-Y) faces."""

    def __init__(self, cv, ctx, b, front):
        self.cv, self.ctx, self.b = cv, ctx, b
        self.x, self.y = cell("%s%d" % (b["col"], int(b["row"])))
        self.w, self.h = b["w"], b["h"]
        self.front = front

    def pt(self, u, v):
        x, y, w, h = self.x, self.y, self.w, self.h
        return {"s": (x + u, y + v), "n": (x + w - u, y + h - v), "e": (x + v, y + w - u), "w": (x + h - v, y + u)}[self.front]

    def poly(self, pts):
        return O.fix(Polygon([self.pt(*p) for p in pts]))

    def rect(self, u0, v0, u1, v1):
        return self.poly([(u0, v0), (u1, v0), (u1, v1), (u0, v1)])

    def disc(self, u, v, r):
        return _disc(*self.pt(u, v), r)

    def ang(self, a):
        """Direction a (degrees; 90 = towards the front) as a map angle."""
        return a + {"s": 0, "n": 180, "e": -90, "w": 90}[self.front]

    # shorthands
    def flat(self, g, col, lw=0.7):
        _flat(self.cv, self.ctx, g, col, lw)

    def solid(self, g, col, lw=0.9, shadow=0.06):
        _solid(self.cv, self.ctx, g, col, lw, shadow)

    def fire(self, u, v, r, bowl=True):
        _fire(self.cv, self.ctx, *self.pt(u, v), r, bowl)

    def horn(self, u, v, L, a, w=0.06, col=None):
        _horn(self.cv, self.ctx, *self.pt(u, v), L, self.ang(a), w, col)

    def mark(self, k, u, v, r, col=None, lw=1.2):
        _mark(self.cv, self.ctx, k, *self.pt(u, v), r, col, lw, self.ang(90) - 90)

    def skull(self, u, v, r):
        _skull(self.cv, self.ctx, *self.pt(u, v), r)

    def chain(self, a, b):
        _chain(self.cv, self.ctx, self.pt(*a), self.pt(*b))

    def shell(self, rng, doors, t=0.13, floor=FLOOR, step=0.36, e=0.05, gap=0.24):
        """Paved floor inside basalt walls with openings [(side, position)] and claws at the corners."""
        w, h = self.w, self.h
        out = self.rect(e, e, w - e, h - e)
        ST.soft_shadow(self.cv, self.ctx, out, 0.3, 0.36, 0.2, 0.45, 5)
        _pave(self.cv, self.ctx, out, rng, step, floor)
        wall = out.difference(self.rect(e + t, e + t, w - e - t, h - e - t))
        for s, p in doors:
            wall = wall.difference({"f": self.rect(p - gap, h - e - t - 0.1, p + gap, h), "b": self.rect(p - gap, 0, p + gap, e + t + 0.1),
                                    "l": self.rect(0, p - gap, e + t + 0.1, p + gap), "r": self.rect(w - e - t - 0.1, p - gap, w, p + gap)}[s])
        ST.edge_wash(self.cv, self.ctx, out, STONE_DARK, t + 0.18, 0.4, 4)
        self.solid(O.fix(wall), STONE, 1.3, 0.05)
        for u, v, a in ((e, e, 225), (w - e, e, 315), (e, h - e, 135), (w - e, h - e, 45)):
            self.horn(u + (0.1 if u < 1 else -0.1), v + (0.1 if v < 1 else -0.1), 0.18, a, 0.06, STONE)


def _front(b):
    return b.get("front") or (b.get("doors") or [{"side": "s"}])[0]["side"]


def _f_gatehouse(F, rng, top):
    m = 1.5
    pas = F.rect(m - 0.51, 0, m + 0.51, 2)
    body = O.fix(F.rect(0.01, 0.03, 2.99, 0.98).union(F.rect(m - 0.62, 0.03, m + 0.62, 1.69)))
    ST.soft_shadow(F.cv, F.ctx, body, 0.4, 0.5, 0.25, 0.5, 6)
    _pave(F.cv, F.ctx, F.rect(0, 0, 3, 2), rng, 0.4)
    if top:
        F.solid(body, STONE_LIGHT, 1.4)
        _pave(F.cv, F.ctx, F.rect(m - 0.56, 0.1, m + 0.56, 1.5), rng, 0.26, [H("#8a8188"), STONE_LIGHT])
        for v in (0.55, 0.9, 1.2):                                    # murder holes
            for u in (m - 0.28, m, m + 0.28):
                F.flat(F.rect(u - 0.035, v - 0.035, u + 0.035, v + 0.035), STONE_DARK, 0.3)
        F.solid(F.rect(m - 0.5, 1.3, m + 0.5, 1.4), IRON)
    else:
        F.solid(O.fix(body.difference(pas)), STONE, 1.4)
        for s in (-1, 1):                                             # guard alcoves at the back of the wings
            F.flat(F.rect(m + s * 1.02 - 0.3, 0.0, m + s * 1.02 + 0.3, 0.55), FLOOR[1], 0.8)
            for k in range(3):
                F.flat(F.disc(m + s * 1.02 - 0.18 + 0.18 * k, 0.46, 0.04), IRON, 0.5)
        for u in (0.12, 0.29, 0.46, 0.63, 0.8, 0.97):                 # portcullis across the passage
            F.flat(F.rect(m - 0.56 + u - 0.03, 1.32, m - 0.56 + u + 0.03, 1.4), IRON, 0.5)
        F.flat(F.rect(m - 0.56, 1.345, m + 0.56, 1.375), IRON, 0.5)
    for s in (-1, 1):                                                 # octagonal gate towers
        x, y = F.pt(m + s * 1.04, 1.53)
        F.solid(_octagon(x, y, 0.42), STONE, 1.3, 0.14)
        for k in range(8):
            _horn(F.cv, F.ctx, x + 0.36 * math.cos(math.pi / 4 * k), y + 0.36 * math.sin(math.pi / 4 * k), 0.13, 45 * k, 0.05)
        if top:
            _spire(F, x, y, 0.36)
        else:
            F.flat(_octagon(x, y, 0.29), FLOOR[1], 0.8)
            F.fire(m + s * 1.04, 1.53, 0.1)
    for s in (-1, 1):                                                 # the devil's face: horns, eyes and fangs over the maw
        F.horn(m + s * 0.4, 1.66, 0.3, 90 - s * 20, 0.07, BONE)
        F.flat(F.disc(m + s * 0.2, 1.74, 0.05), LAVA_HOT, 0.6)
        F.horn(m + s * 0.08, 1.7, 0.18, 90, 0.03, BONE)
        F.horn(m + s * 0.3, 1.7, 0.14, 90, 0.03, BONE)


def _spire(F, x, y, a):
    """Octagonal spire from above."""
    g = _octagon(x, y, a)
    F.solid(g, H("#4c444d"), 1.2, 0.2)
    q = list(g.exterior.coords)
    for k in range(8):
        t = math.atan2((q[k][1] + q[k + 1][1]) / 2 - y, (q[k][0] + q[k + 1][0]) / 2 - x)
        lit = -(math.cos(t) + math.sin(t)) / 1.42
        ST.fill(F.cv, F.ctx, Polygon([q[k], q[k + 1], (x, y)]), WHITE if lit > 0 else STONE_DARK, 0.3 * abs(lit))
        N.polyline(F.cv, F.ctx, [q[k], (x, y)], C["ink"], 0.8)
    F.flat(_disc(x, y, 0.05), BONE, 0.6)


def _f_throne(F, rng, top):
    if top:
        F.solid(F.rect(0.03, 0.05, 2.97, 2.95), STONE_LIGHT, 1.5, 0.35)
        _hip(F, 0.12, 0.12, 2.88, 2.88, rng, 0.62)
        _spire(F, *F.pt(1.5, 1.5), 0.62)
        for u, v, a in ((0.3, 0.3, 225), (2.7, 0.3, 315), (0.3, 2.7, 135), (2.7, 2.7, 45)):
            F.horn(u, v, 0.4, a, 0.09, BONE)
        return
    F.shell(rng, [("f", 1.5)], 0.13, gap=0.3)
    for s in (-1, 1):                                                 # lava channels between claw columns
        _lava(F.cv, F.ctx, F.rect(*sorted((1.5 + s * 1.02, 1.5 + s * 1.2))[:1], 0.3, sorted((1.5 + s * 1.02, 1.5 + s * 1.2))[1], 2.7), rng, 0.25, 0.3)
        for k in range(4):
            v = 0.45 + 0.7 * k
            F.solid(F.disc(1.5 + s * 1.11, v, 0.11), STONE, 0.9, 0.1)
            F.horn(1.5 + s * 1.06, v, 0.2, 90 + s * 90, 0.05)
    F.solid(F.disc(1.5, 1.45, 0.56), STONE_LIGHT, 1.1, 0.05)
    _ink(F.cv, F.ctx, F.disc(1.5, 1.45, 0.47), 1.0, LAVA_HOT)
    F.mark(0, 1.5, 1.45, 0.34, LAVA_HOT, 2.0)
    F.solid(F.rect(1.08, 0.2, 1.92, 0.72), STONE_LIGHT, 1.0)          # the loose throne
    F.solid(F.rect(1.2, 0.22, 1.8, 0.6), STONE, 1.0)
    F.flat(F.rect(1.32, 0.36, 1.68, 0.6), CLOTH)
    for s in (-1, 1):
        F.horn(1.5 + s * 0.2, 0.32, 0.32, 270 + s * 35, 0.06, BONE)
        F.skull(1.5 + s * 0.25, 0.6, 0.06)
        F.mark(2, 1.5 + s * 0.72, 0.36, 0.14, LAVA, 1.6)


def _hip(F, u0, v0, u1, v1, rng, k=0.42, vents=()):
    """Dark hipped roof with an iron ridge."""
    d = min(u1 - u0, v1 - v0) * k * 0.99
    a = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
    i = [(u0 + d, v0 + d), (u1 - d, v0 + d), (u1 - d, v1 - d), (u0 + d, v1 - d)]
    if v1 - v0 < 2 * d:
        i = [(u0 + d, (v0 + v1) / 2), (u1 - d, (v0 + v1) / 2)] * 2
        i = [i[0], i[1], i[1], i[0]]
    F.solid(F.rect(u0, v0, u1, v1), H("#554c55"), 1.3, 0.28)
    for j in range(4):
        q = [F.pt(*p) for p in (a[j], a[(j + 1) % 4], i[(j + 1) % 4], i[j])]
        cx, cy = sum(p[0] for p in q[:2]) / 2 - sum(p[0] for p in q[2:]) / 2, sum(p[1] for p in q[:2]) / 2 - sum(p[1] for p in q[2:]) / 2
        lit = -(cx + cy) / (math.hypot(cx, cy) or 1) / 1.42
        g = O.fix(Polygon(q))
        ST.fill(F.cv, F.ctx, g, WHITE if lit > 0 else STONE_DARK, 0.42 * abs(lit) + 0.02)
        for t in (0.17, 0.34, 0.5, 0.67, 0.84):                       # slate courses
            N.polyline(F.cv, F.ctx, [(q[0][0] + (q[3][0] - q[0][0]) * t, q[0][1] + (q[3][1] - q[0][1]) * t),
                                     (q[1][0] + (q[2][0] - q[1][0]) * t, q[1][1] + (q[2][1] - q[1][1]) * t)], STONE_DARK, 0.6, 0.8)
        N.polyline(F.cv, F.ctx, [q[0], q[3], q[2]], C["ink"], 1.3)
    for u, v in vents:
        F.solid(F.rect(u - 0.1, v - 0.1, u + 0.1, v + 0.1), STONE, 0.9)
        F.fire(u, v, 0.06, False)


def _f_bone(F, rng, top):
    """Bone Spire as modelled (#233): a round flesh tower of 21 mm radius on a paved plate, eight winding ribs."""
    x, y = F.pt(1, 1)
    _pave(F.cv, F.ctx, F.rect(0.02, 0.02, 1.98, 1.98), rng, 0.34)
    for k in range(8):                                                # claws lying out from the foot
        a = 22.5 + 45 * k
        F.horn(1 + 0.86 * math.cos(math.radians(a)), 1 + 0.86 * math.sin(math.radians(a)), 0.24, a + 18, 0.05, BONE)
    F.solid(O.fix(Polygon([(x + (0.84 if k % 2 else 0.77) * math.cos(math.pi / 8 * k), y + (0.84 if k % 2 else 0.77) * math.sin(math.pi / 8 * k)) for k in range(16)])), FLESH, 1.2, 0.35)
    if not top:
        ins = F.disc(1, 1, 0.61)
        _pave(F.cv, F.ctx, ins, rng, 0.26)
        ST.edge_wash(F.cv, F.ctx, ins, STONE_DARK, 0.16, 0.4, 4)
        _ink(F.cv, F.ctx, ins, 1.0)
        for k in range(11):                                           # stair round the back wall
            a0, a1 = (math.radians(F.ang(-190 + 17 * q)) for q in (k, k + 0.9))
            F.flat(O.fix(Polygon([(x + r * math.cos(a), y + r * math.sin(a)) for r, a in ((0.6, a0), (0.6, a1), (0.42, a1), (0.42, a0))])), FLOOR[k % 3], 0.6)
        F.flat(F.rect(0.76, 1.52, 1.24, 1.9), FLOOR[2])               # the mouth
        for k in range(4):
            F.horn(0.82 + 0.12 * k, 1.84, 0.12, -90, 0.035, BONE)
    for k in range(8):                                                # spiral ribs
        a0 = math.radians(F.ang(22.5 + 45 * k))
        if not top and k == 1:                                        # would cross the mouth
            continue
        pts = [(x + (0.84 - t * (0.74 if top else 0.2)) * math.cos(a0 + t * (1.5 if top else 0.35)), y + (0.84 - t * (0.74 if top else 0.2)) * math.sin(a0 + t * (1.5 if top else 0.35))) for t in (0, 0.2, 0.4, 0.6, 0.8, 1)]
        N.polyline(F.cv, F.ctx, pts, C["ink"], 6)
        N.polyline(F.cv, F.ctx, pts, BONE, 4.2)
    if top:
        F.flat(F.disc(1, 1, 0.1), STONE_DARK)
        for k, (u, v) in enumerate(((0.2, 0.2), (1.8, 0.2), (1.8, 1.8), (0.2, 1.8))):      # cocoons and cages on claw arms
            N.polyline(F.cv, F.ctx, [F.pt(1 + (u - 1) * 0.72, 1 + (v - 1) * 0.72), F.pt(u, v)], BONE, 3.4)
            F.solid(F.disc(u, v, 0.1), H("#c9a79a") if k % 2 else IRON, 0.8, 0.12)


def _f_summon(F, rng, top):
    """Summoning Tower as modelled (#235): tower 33 mm square; the stair climbs the right side, the back and the left."""
    _pave(F.cv, F.ctx, F.rect(0.02, 0.02, 1.98, 1.98), rng, 0.36)
    a, b = 0.35, 1.65
    n = 12
    F.solid(F.rect(b - 0.02, 0.08, 1.92, b), STONE, 1.0, 0.1)
    for k in range(n):                                                # right flight, up towards the back
        v = b - (b - a) * k / n
        F.flat(F.rect(b + 0.02, v - (b - a) / n, 1.9, v), FLOOR[k % 3], 0.5)
    F.solid(F.rect(b + 0.02, 0.1, 1.9, a), FLOOR[1], 0.7, 0.05)
    F.solid(F.rect(a, 0.1, b, a), STONE, 1.0, 0.1)
    for k in range(n):                                                # back flight, up towards the left
        u = b - (b - a) * k / n
        F.flat(F.rect(u - (b - a) / n, 0.12, u, a - 0.02), FLOOR[k % 3], 0.5)
    if top:
        F.solid(F.rect(0.08, 0.1, a, a), FLOOR[1], 0.7, 0.2)
        for k in range(n):                                            # left flight, up to the platform at the front
            v = a + (b - a) * k / n
            F.solid(F.rect(0.08, v, a, v + (b - a) / n), FLOOR[k % 3], 0.5, 0.0)
        plat = F.rect(a, a, b, b)
        F.solid(plat, STONE, 1.4, 0.4)
        _pave(F.cv, F.ctx, F.rect(a + 0.07, a + 0.07, b - 0.07, b - 0.07), rng, 0.3)
        x, y = F.pt(1, 1)
        _circle(F.cv, F.ctx, {"center": (x, y), "radius": 0.46}, rng)
        q = [(a + 0.09, a + 0.09), (b - 0.09, a + 0.09), (b - 0.09, b - 0.09), (a + 0.09, b - 0.09)]
        for i in range(4):
            F.chain(q[i], q[(i + 1) % 4])
        for u, v in q:                                                # horned pillars
            F.solid(F.disc(u, v, 0.1), STONE, 0.9, 0.12)
            F.horn(u, v, 0.18, math.degrees(math.atan2(v - 1, u - 1)), 0.04, BONE)
        return
    F.solid(F.rect(a, a, b, b), STONE, 1.4, 0.2)
    ins = F.rect(a + 0.13, a + 0.13, b - 0.13, b - 0.13)
    _pave(F.cv, F.ctx, ins, rng, 0.28)
    ST.edge_wash(F.cv, F.ctx, ins, STONE_DARK, 0.14, 0.4, 4)
    _ink(F.cv, F.ctx, ins, 1.0)
    F.flat(F.rect(0.76, b - 0.14, 1.24, b + 0.02), FLOOR[2])          # door
    F.mark(1, 1, 0.72, 0.15, LAVA_HOT, 1.4)                           # binding cell at the back, behind bars
    F.flat(F.rect(a + 0.13, 0.95, b - 0.13, 0.99), IRON, 0.5)
    for k in range(9):
        F.flat(F.disc(a + 0.2 + 0.1125 * k, 0.97, 0.03), IRON, 0.5)
    for u in (0.8, 1.2):                                              # shackles on the back wall
        F.flat(F.disc(u, a + 0.17, 0.035), IRON, 0.5)
    for u, v, g in ((a, b, 100), (b, b, 80), (a, 0.75, 180), (a, 1.3, 180)):    # talon buttresses
        F.horn(u, v, 0.26, g, 0.06, STONE)


def _f_obelisk(F, rng, top):
    F.solid(F.rect(0.08, 0.08, 0.92, 0.92), STONE_LIGHT, 1.1, 0.1)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        F.horn(0.5 + 0.36 * math.cos(a), 0.5 + 0.36 * math.sin(a), 0.2, 45 + 90 * k, 0.05, STONE_DARK)      # claw horns of the die
    F.solid(F.rect(0.24, 0.24, 0.76, 0.76), STONE, 1.1, 0.4)
    x, y = F.pt(0.5, 0.5)
    q = [F.pt(u, v) for u, v in ((0.24, 0.24), (0.76, 0.24), (0.76, 0.76), (0.24, 0.76))]
    for p in q:
        N.polyline(F.cv, F.ctx, [p, (x, y)], LAVA, 1.8)
    ST.fill(F.cv, F.ctx, Polygon([q[1], q[2], (x, y)]), STONE_DARK, 0.4)
    ST.fill(F.cv, F.ctx, Polygon([q[2], q[3], (x, y)]), STONE_DARK, 0.55)
    F.flat(F.rect(0.43, 0.43, 0.57, 0.57), LAVA_HOT, 0.8)


def _f_prison(F, rng, top):
    if top:
        return _hip(F, 0.05, 0.05, 2.95, 1.95, rng, 0.42, ((0.9, 1.0), (2.1, 1.0)))
    F.shell(rng, [("f", 1.5)])
    for k in range(4):                                                # six cells: four at the back, two at the sides
        u = 0.18 + 0.66 * k
        F.flat(F.rect(u, 0.18, u + 0.64, 0.72), H("#8d848b"), 0.9)
        for j in range(5):
            F.flat(F.rect(u + 0.06 + 0.12 * j, 0.7, u + 0.1 + 0.12 * j, 0.76), IRON, 0.4)
        F.flat(F.disc(u + 0.32, 0.42, 0.1), SOUL, 0.6)
    for u in (0.18, 2.18):
        F.flat(F.rect(u, 1.2, u + 0.64, 1.82), H("#8d848b"), 0.9)
        for j in range(5):
            v = 1.26 + 0.12 * j
            F.flat(F.rect(*((u + 0.61, v, u + 0.67, v + 0.04) if u < 1 else (u - 0.03, v, u + 0.03, v + 0.04))), IRON, 0.4)
        F.flat(F.disc(u + 0.32, 1.5, 0.1), SOUL, 0.6)
    F.solid(F.rect(1.05, 1.0, 1.5, 1.2), WOOD)
    F.solid(F.disc(1.82, 1.1, 0.12), IRON)


def _f_torment(F, rng, top):
    if top:
        return _hip(F, 0.05, 0.05, 1.95, 1.95, rng, 0.48, ((0.55, 1.0), (1.45, 1.0)))
    F.shell(rng, [("f", 0.5)])
    F.solid(F.rect(0.25, 0.3, 0.6, 0.95), WOOD)                       # rack
    for v in (0.34, 0.86):
        F.flat(F.rect(0.2, v, 0.65, v + 0.06), IRON, 0.5)
    x, y = F.pt(1.0, 0.45)
    F.solid(_disc(x, y, 0.24).difference(_disc(x, y, 0.17)), WOOD, 0.8)     # wheel
    for k in range(4):
        a = math.pi / 4 * k
        N.polyline(F.cv, F.ctx, [(x - 0.2 * math.cos(a), y - 0.2 * math.sin(a)), (x + 0.2 * math.cos(a), y + 0.2 * math.sin(a))], C["ink"], 1.6)
    F.solid(F.poly([(1.45, 0.25), (1.75, 0.25), (1.8, 0.45), (1.7, 0.62), (1.5, 0.62), (1.4, 0.45)]), IRON)     # iron maiden
    F.fire(1.45, 1.2, 0.13)
    F.solid(F.disc(1.0, 1.25, 0.13), IRON, 0.8)
    F.flat(F.disc(1.0, 1.25, 0.08), FLOOR[0], 0.5)


def _f_arena(F, rng, top):
    F.solid(F.rect(0.05, 0.05, 2.95, 2.95), STONE_LIGHT, 1.4, 0.25)
    x, y = F.pt(1.5, 1.5)
    for r, col in ((1.36, H("#6a6169")), (1.26, STONE_LIGHT)):        # tiers
        F.flat(_disc(x, y, r, 20), col, 0.9)
    _lava(F.cv, F.ctx, _disc(x, y, 1.18, 20), rng, 0.3, 0.35)
    F.solid(_disc(x, y, 1.0, 20), H("#c4b6a4"), 1.2, 0)
    for _ in range(26):
        a, r = rng.uniform(0, 6.28), rng.uniform(0, 0.9)
        N.polyline(F.cv, F.ctx, [(x + r * math.cos(a), y + r * math.sin(a)), (x + r * math.cos(a) + 0.09, y + r * math.sin(a) + 0.03)], H("#8f7f6d"), 0.9)
    for v0, v1 in ((0.03, 0.62), (2.38, 2.97)):                       # beast gates and their ramps over the moat
        F.solid(F.rect(1.24, v0, 1.76, v1), FLOOR[0], 1.0, 0)
        for j in range(5):
            F.flat(F.rect(1.27 + 0.1 * j, 0.3 if v0 < 1 else 2.66, 1.31 + 0.1 * j, 0.36 if v0 < 1 else 2.72), IRON, 0.4)
    F.solid(F.rect(0.1, 1.15, 0.5, 1.85), CLOTH, 1.0, 0.12)           # lord's box with its canopy
    F.mark(2, 0.3, 1.5, 0.14, LAVA_CORE, 1.6)
    for u, v in ((0.2, 0.2), (2.8, 0.2), (0.2, 2.8), (2.8, 2.8)):
        F.fire(u, v, 0.1)


def _f_forge(F, rng, top):
    if top:
        return _hip(F, 0.05, 0.05, 2.95, 1.95, rng, 0.42, ((0.75, 0.8), (0.75, 1.15)))
    F.shell(rng, [("f", 1.5)])
    F.solid(F.poly([(0.2, 0.3), (0.95, 0.2), (1.1, 0.65), (0.8, 1.05), (0.25, 0.95)]), STONE, 1.1)     # horned furnace
    F.horn(0.9, 0.3, 0.3, 340, 0.07, BONE)
    F.horn(0.85, 0.95, 0.3, 20, 0.07, BONE)
    F.fire(0.68, 0.64, 0.2, False)
    _lava(F.cv, F.ctx, F.rect(1.05, 0.58, 2.2, 0.7), rng, 0.2, 0.2)
    F.solid(F.poly([(2.1, 1.0), (2.6, 1.0), (2.8, 1.12), (2.6, 1.25), (2.1, 1.25)]), IRON, 1.0)
    F.flat(F.poly([(2.0, 1.08), (2.7, 1.1), (2.75, 1.13), (2.0, 1.17)]), LAVA_HOT, 0.6)
    F.solid(F.rect(2.3, 0.25, 2.78, 0.75), H("#8b7f78"))
    F.chain((1.2, 1.3), (1.2, 0.3))


def _f_war(F, rng, top):
    _pave(F.cv, F.ctx, F.rect(0.05, 0.05, 2.95, 2.95), rng, 0.42)
    fence = F.rect(0.05, 0.05, 2.95, 2.95).difference(F.rect(0.15, 0.15, 2.85, 3)).difference(F.rect(1, 2.8, 2, 3))
    F.solid(O.fix(fence), STONE, 1.1)
    F.flat(F.rect(1.15, 0.5, 1.85, 2.3), STONE_DARK, 0.9)             # inspection pit under the wagon
    F.solid(F.poly([(0.95, 0.75), (1.2, 0.45), (1.8, 0.45), (2.05, 0.75), (2.05, 1.9), (1.8, 2.25), (1.2, 2.25), (0.95, 1.9)]), H("#6d5f63"), 1.3, 0.2)
    for v in (0.8, 1.35, 1.9):                                        # wheels and hull spikes
        for s in (-1, 1):
            F.solid(F.rect(*sorted((1.5 + s * 0.56, 1.5 + s * 0.7))[:1], v - 0.18, sorted((1.5 + s * 0.56, 1.5 + s * 0.7))[1], v + 0.18), IRON)
            F.horn(1.5 + s * 0.68, v, 0.2, 90 - s * 90, 0.04, BONE)
    F.flat(F.rect(1.2, 1.0, 1.8, 1.6), STONE, 0.9)
    F.mark(2, 1.5, 1.3, 0.2, LAVA_HOT, 1.8)
    F.horn(1.3, 2.22, 0.3, 90, 0.05, BONE)
    F.horn(1.7, 2.22, 0.3, 90, 0.05, BONE)
    for v in (0.4, 0.8):
        F.solid(F.disc(0.45, v, 0.18), H("#8a5a44"), 0.9, 0.1)
    for k in range(4):
        F.flat(F.rect(2.4 + 0.09 * k, 0.35, 2.45 + 0.09 * k, 1.5), IRON, 0.5)
    F.solid(F.rect(0.25, 1.95, 2.75, 2.05), WOOD, 0.9, 0.25)          # tool gantry
    F.solid(F.disc(1.5, 2.0, 0.07), IRON)


def _f_contract(F, rng, top):
    if top:
        return _hip(F, 0.05, 0.05, 1.95, 1.95, rng, 0.48)
    F.shell(rng, [("f", 0.5)])
    F.flat(F.rect(0.2, 0.2, 1.35, 0.36), WOOD)                        # scroll shelves
    for k in range(9):
        F.flat(F.disc(0.27 + 0.125 * k, 0.28, 0.045), PAPER, 0.4)
    F.solid(F.rect(1.45, 0.2, 1.8, 0.75), IRON, 1.0)                  # vault door
    F.flat(F.disc(1.45, 0.48, 0.08), H("#a08a4c"))
    F.solid(F.rect(0.65, 0.6, 1.3, 0.85), H("#5c4334"))
    F.flat(F.rect(0.75, 0.65, 0.92, 0.79), PAPER, 0.4)
    F.flat(F.disc(1.12, 0.72, 0.05), CLOTH, 0.4)
    for v in (1.1, 1.4):
        F.flat(F.rect(0.95, v, 1.7, v + 0.04), IRON, 0.5)             # queue rail
    F.solid(F.rect(1.2, 1.62, 1.8, 1.78), WOOD)


def _f_barracks(F, rng, top):
    if top:
        F.solid(F.rect(0.05, 0.05, 2.95, 1.95), STONE_LIGHT, 1.4, 0.3)
        _pave(F.cv, F.ctx, F.rect(0.2, 0.2, 2.8, 1.8), rng, 0.36)
        for k in range(8):
            for v in (0.12, 1.88):
                F.solid(F.rect(0.12 + 0.37 * k, v - 0.06, 0.3 + 0.37 * k, v + 0.06), STONE, 0.7, 0.04)
        return F.mark(1, 1.5, 1.0, 0.45, CLOTH, 2.6)
    F.shell(rng, [("f", 1.5)])
    for k in range(3):                                                # six bunks, symmetric
        for s in (-1, 1):
            u, v = 1.5 + s * 1.05, 0.38 + 0.5 * k
            F.solid(F.rect(u - 0.26, v - 0.13, u + 0.26, v + 0.13), WOOD, 0.8)
            F.flat(F.rect(*sorted((u - s * 0.24, u + s * 0.08))[:1], v - 0.1, sorted((u - s * 0.24, u + s * 0.08))[1], v + 0.1), CLOTH, 0.5)
    F.flat(F.rect(1.05, 0.18, 1.95, 0.28), WOOD)
    for k in range(6):
        F.flat(F.disc(1.12 + 0.15 * k, 0.23, 0.04), IRON, 0.4)
    F.solid(F.rect(1.3, 0.65, 1.7, 1.25), WOOD)
    F.mark(1, 1.5, 0.95, 0.16, LAVA_HOT, 1.4)


def _f_tavern(F, rng, top):
    if top:
        return _hip(F, 0.05, 0.05, 2.95, 1.95, rng, 0.42, ((0.6, 1.0),))
    F.shell(rng, [("f", 1.5)], floor=[H("#a5836a"), H("#9a785f"), H("#ae8d74")])
    F.solid(F.poly([(0.3, 0.3), (1.5, 0.3), (1.5, 0.5), (0.5, 0.5), (0.5, 1.1), (0.3, 1.1)]), STONE)      # lava-heated bar
    N.polyline(F.cv, F.ctx, [F.pt(1.42, 0.4), F.pt(0.4, 0.4), F.pt(0.4, 1.02)], LAVA_HOT, 3)
    for u, v, r in ((1.05, 1.0, 0.13), (0.75, 1.5, 0.13), (2.05, 1.5, 0.13)):
        F.solid(F.disc(u, v, r), WOOD)
        for k in range(3):
            a = 2.1 * k + u
            F.flat(F.disc(u + 0.23 * math.cos(a), v + 0.23 * math.sin(a), 0.055), H("#8d6b50"), 0.5)
    F.solid(F.rect(2.1, 0.25, 2.78, 0.95), CLOTH, 0.9)                # oversized booth
    F.solid(F.rect(2.1, 0.45, 2.5, 0.75), WOOD)
    F.solid(F.rect(2.5, 1.2, 2.78, 1.75), CLOTH, 0.8)


def _f_bazaar(F, rng, top):
    _pave(F.cv, F.ctx, F.rect(0.05, 0.05, 2.95, 1.95), rng, 0.4)
    _ink(F.cv, F.ctx, F.rect(0.05, 0.05, 2.95, 1.95), 1.0)
    col = [H("#8e2f2f"), H("#3f6b66"), H("#6a4a78"), H("#94682f")]
    goods = [BONE, SOUL, IRON, PAPER]
    for k, (u, v) in enumerate(((0.15, 0.12), (1.85, 0.12), (0.15, 1.38), (1.85, 1.38))):
        if top:                                                       # striped awnings
            F.solid(F.rect(u, v, u + 1.0, v + 0.5), col[k], 1.0, 0.15)
            for j in range(0, 5, 2):
                F.flat(F.rect(u + 0.2 * j, v, u + 0.2 * j + 0.1, v + 0.5), H("#d8c9b0"), 0.3)
        else:
            F.solid(F.rect(u, v, u + 1.0, v + 0.5), WOOD, 0.9, 0.08)
            for j in range(6):
                for i in range(2):
                    F.flat(F.disc(u + 0.13 + 0.15 * j, v + 0.15 + 0.2 * i, 0.05), goods[k], 0.4)
    F.solid(F.disc(1.5, 0.4, 0.2), IRON, 0.9, 0.1)                    # cage of imps
    F.flat(F.disc(1.5, 0.4, 0.13), CLOTH, 0.5)
    for u in (0.1, 2.9):
        F.skull(u, 1.0, 0.08)


def _f_altar(F, rng, top):
    for e, col in ((0.06, STONE_LIGHT), (0.24, H("#847b82")), (0.42, FLOOR[0])):
        F.solid(F.rect(e, e, 2 - e, 2 - e), col, 1.0, 0.08)
    for a, b in (((0.5, 0.5), (1.5, 1.5)), ((1.5, 0.5), (0.5, 1.5))):
        N.polyline(F.cv, F.ctx, [F.pt(*a), F.pt(*b)], LAVA, 5)
        N.polyline(F.cv, F.ctx, [F.pt(*a), F.pt(*b)], LAVA_CORE, 2)
    F.solid(F.rect(0.65, 0.78, 1.35, 1.16), STONE, 1.1, 0.12)
    F.mark(3, 1.0, 0.97, 0.15, LAVA_HOT, 1.6)
    F.horn(0.68, 0.95, 0.28, 180, 0.06, BONE)
    F.horn(1.32, 0.95, 0.28, 0, 0.06, BONE)
    for u, v in ((0.24, 0.24), (1.76, 0.24), (0.24, 1.76), (1.76, 1.76)):     # chained guardians
        F.solid(F.disc(u, v, 0.13), STONE, 0.9, 0.12)
        F.skull(u, v, 0.06)
    F.fire(1.0, 0.4, 0.11)
    F.fire(1.0, 1.55, 0.11)


def _f_portal(F, rng, top):
    F.solid(F.rect(0.05, 0.05, 1.95, 0.95), STONE_LIGHT, 1.1, 0.08)
    x, y = F.pt(1, 0.5)
    for r, a in ((0.95, 0.12), (0.7, 0.16), (0.45, 0.2)):
        ST.glow(F.cv, F.ctx, x, y, r, H("#b05ad0"), a, 4)
    F.flat(F.rect(0.3, 0.4, 1.7, 0.6), H("#8c49b0"), 0.8)             # the portal surface seen from above
    F.flat(F.rect(0.4, 0.46, 1.6, 0.54), H("#e0a9f2"), 0)
    for u in (0.2, 1.8):
        F.solid(F.rect(u - 0.15, 0.25, u + 0.15, 0.75), STONE, 1.1, 0.2)
        F.horn(u, 0.3, 0.2, 270, 0.05)
        F.horn(u, 0.7, 0.2, 90, 0.05)


def _f_hovels(F, rng, top):
    for u, v, w, h, a in ((0.12, 0.15, 0.95, 0.8, 0), (1.0, 0.95, 0.85, 0.85, 1)):
        g = F.poly([(u + 0.08, v), (u + w, v + 0.05), (u + w - 0.05, v + h), (u, v + h - 0.08)])
        if top:
            F.solid(g, H("#7b6e68"), 1.0, 0.15)
            for k in range(4):
                N.polyline(F.cv, F.ctx, [F.pt(u + 0.05, v + 0.1 + 0.2 * k), F.pt(u + w - 0.05, v + 0.14 + 0.2 * k)], BONE if k % 2 else STONE_DARK, 3)
        else:
            F.solid(g, H("#6a5f5c"), 1.1, 0.12)
            F.flat(O.fix(g.buffer(-0.1)), H("#b3a79f"), 0.6)
            F.flat(F.rect(u + 0.2, v + 0.18, u + 0.42, v + 0.6), H("#97805f"), 0.5)
            F.flat(F.rect(u + 0.3, v + h - 0.14, u + 0.62, v + h + 0.02), H("#b3a79f"), 0)
    F.fire(0.45, 1.4, 0.1, False)
    F.chain((1.3, 0.4), (1.7, 0.55))


def _f_pit(F, rng, top):
    g = F.rect(0.02, 0.02, 1.98, 1.98)
    _lava(F.cv, F.ctx, g, rng, 0.42, 0.6)
    for u, v in ((0.55, 0.6), (1.4, 1.35)):                           # vents
        ST.glow(F.cv, F.ctx, *F.pt(u, v), 0.45, WHITE, 0.35, 4)
        F.solid(F.disc(u, v, 0.15), STONE)
        F.flat(F.disc(u, v, 0.08), LAVA_CORE, 0.6)
    x, y = F.pt(1.45, 0.5)
    for k in range(7):                                                # basalt columns that hold a figure
        a = math.pi / 3 * k
        d = 0 if k == 6 else 0.21
        q = Polygon([(x + d * math.cos(a) + 0.12 * math.cos(math.pi / 3 * j + 0.52), y + d * math.sin(a) + 0.12 * math.sin(math.pi / 3 * j + 0.52)) for j in range(6)])
        F.solid(q, STONE_LIGHT if k == 6 else STONE, 0.7, 0.05)


def _f_bridge(F, rng, top):
    """Chain bridge; drawn along its long axis whatever the door sides."""
    b = F.b
    G = Frame(F.cv, F.ctx, b, "e" if b.get("rot", 0) == 90 else "s")
    dk = G.rect(0.0, 0.1, 3.0, 0.9)
    ST.soft_shadow(G.cv, G.ctx, dk, 0.2, 0.25, 0.15, 0.5, 5)
    G.flat(dk, IRON, 1.2)
    for k in range(20):
        G.flat(G.rect(0.02 + 0.149 * k, 0.12, 0.13 + 0.149 * k, 0.88), rng.choice([H("#7c7a80"), H("#716f76"), H("#87848a")]), 0.4)
    for v in (0.08, 0.92):
        G.chain((0.2, v), (2.8, v))
    for u in (0.12, 2.88):                                            # horned pylons
        for v in (0.08, 0.92):
            G.solid(G.disc(u, v, 0.11), STONE, 0.9, 0.12)
            G.horn(u, v, 0.2, 180 if u < 1 else 0, 0.05, BONE)


def _f_tower(F, rng, top):
    F.solid(F.rect(0.01, 0.02, 0.99, 0.98), STONE, 1.4, 0.35)
    if top:
        return _spire(F, *F.pt(0.5, 0.5), 0.42)
    _pave(F.cv, F.ctx, F.rect(0.01, 0.12, 0.99, 0.88), rng, 0.28)     # the walk runs through the upper storey
    for v in (0.02, 0.88):
        F.solid(F.rect(0.01, v, 0.99, v + 0.1), STONE, 0.9)
        F.flat(F.rect(0.44, v, 0.56, v + 0.1), STONE_DARK, 0.4)
    for u in (0.1, 0.9):
        F.horn(u, 0.93, 0.18, 90, 0.05)


def _f_corner(F, rng, top):
    x = F.x + (0.17 if "w" in F.b["out"] else 0.83)
    y = F.y + (0.17 if "n" in F.b["out"] else 0.83)
    F.solid(_octagon(x, y, 0.16), STONE_LIGHT, 1.2, 0.12)
    a = {"nw": 45, "ne": 135, "sw": -45, "se": 225}[F.b["out"]]
    _horn(F.cv, F.ctx, x, y, 0.34, a, 0.08, BONE)


def _f_none(F, rng, top):
    """Straight wall modules lie on the wall drawn by the citadel_wall render."""


PLANS = {"hell_gatehouse": _f_gatehouse, "hell_wall": _f_none, "hell_wall_corner": _f_corner, "hell_wall_tower": _f_tower, "hell_throne_hall": _f_throne,
         "hell_bone_spire": _f_bone, "hell_summoning_tower": _f_summon, "hell_obelisk": _f_obelisk, "hell_soul_prison": _f_prison,
         "hell_torture_works": _f_torment, "hell_arena": _f_arena, "hell_hell_forge": _f_forge, "hell_war_machine": _f_war,
         "hell_contract_office": _f_contract, "hell_barracks": _f_barracks, "hell_tavern": _f_tavern, "hell_bazaar": _f_bazaar,
         "hell_dark_altar": _f_altar, "hell_portal": _f_portal, "hell_lava_bridge": _f_bridge, "hell_ash_hovels": _f_hovels, "hell_fire_pit": _f_pit}


def draw_plan(cv, ctx, b, i, top):
    """Plan of building i: its interior (layer 22) or, with `top`, its roof (layer 05)."""
    PLANS[b["key"]](Frame(cv, ctx, b, _front(b)), rng_for(ctx.m.key, "plan%d" % i), top)


# ------------------------------------------------------------ legend
def legend_items(cv, ctx, sq):
    s = ctx.s
    used = set(ctx.m.kind.values())
    out = []

    def two(x, y, a, b):
        sq(cv, x, y, s, a)
        cv.setFillColor(b)
        cv.setLineWidth(0.6)
        cv.rect(x - 0.13 * s, y - 0.13 * s, 0.26 * s, 0.26 * s, fill=1, stroke=1)

    if "lava" in used:
        out.append(("Lava: no safe footing; entering it is a hazard set by the DM", lambda x, y: two(x, y, LAVA, CRUST[0])))
    if "citadel_wall" in used:
        out.append(("Citadel wall: blocks movement and sight; its walk is about 36 mm up", lambda x, y: two(x, y, STONE, STONE_LIGHT)))
    if "ash_drift" in used:
        out.append(("Ash drift: difficult terrain", lambda x, y: sq(cv, x, y, s, H("#d6cec8"))))
    if "basalt" in used:
        out.append(("Basalt paving and roads: normal terrain", lambda x, y: sq(cv, x, y, s, PAVING[0])))
    if any(sp.get("render") == "basalt_columns" for _, _, sp in ctx.m.areas):
        out.append(("Basalt columns: block movement", lambda x, y: two(x, y, STONE_DARK, STONE_LIGHT)))
    return out


# ------------------------------------------------------------ dressing props (x, y in points)
def _prop(fn):
    """Adapter: draws fn(cv, ctx-like, gx, gy, rng, rot, **kw) at a point given in PDF points."""
    class At:
        def __init__(self, x, y, s):
            self.x, self.y, self.s = x, y, s

        def P(self, gx, gy):
            return self.x + gx * self.s, self.y - gy * self.s

    def draw(cv, x, y, s, rng, rot=0.0, **kw):
        fn(cv, At(x, y, s), rng, rot, **kw)
    return draw


def _p_brazier(cv, c, rng, rot):
    for k in range(3):
        _horn(cv, c, 0.12 * math.cos(2.09 * k), 0.12 * math.sin(2.09 * k), 0.2, 120 * k, 0.04)
    _fire(cv, c, 0, 0, 0.17)


def _p_cage(cv, c, rng, rot):
    _solid(cv, c, _disc(0, 0, 0.3), H("#8d848b"), 1.0, 0.12)
    for k in range(6):
        a = math.pi / 6 * k
        N.polyline(cv, c, [(-0.29 * math.cos(a), -0.29 * math.sin(a)), (0.29 * math.cos(a), 0.29 * math.sin(a))], C["ink"], 1.4)
    _flat(cv, c, _disc(0, 0, 0.07), IRON, 0.7)


def _p_spikes(cv, c, rng, rot, n=5):
    for k in range(n):
        x = (k - (n - 1) / 2) * 0.2
        t = math.radians(rot)
        _horn(cv, c, x * math.cos(t), x * math.sin(t), 0.34, rot - 90 + rng.uniform(-14, 14), 0.045, IRON)


def _p_chain_post(cv, c, rng, rot, length=1.2):
    t = math.radians(rot)
    a, b = (-length / 2 * math.cos(t), -length / 2 * math.sin(t)), (length / 2 * math.cos(t), length / 2 * math.sin(t))
    _chain(cv, c, a, b)
    for p in (a, b):
        _solid(cv, c, _disc(*p, 0.1), STONE, 0.9, 0.08)
        _horn(cv, c, *p, 0.2, rot + 60, 0.04, BONE)


def _p_skulls(cv, c, rng, rot):
    for k in range(6):
        _skull(cv, c, rng.uniform(-0.25, 0.25), -0.18 + 0.07 * k, 0.09)


def _p_banner(cv, c, rng, rot, mark=1):
    t = lambda g: rotate(g, rot, origin=(0, 0))
    _solid(cv, c, t(Polygon([(-0.22, -0.4), (0.22, -0.4), (0.22, 0.32), (0, 0.45), (-0.22, 0.32)])), CLOTH, 0.9, 0.08)
    _mark(cv, c, mark, 0, 0, 0.15, LAVA_HOT, 1.4, rot)
    _solid(cv, c, t(box(-0.3, -0.45, 0.3, -0.38)), IRON, 0.7, 0)


def _p_vent(cv, c, rng, rot):
    for r, a in ((0.6, 0.16), (0.42, 0.22)):
        ST.fill(cv, c, _disc(rng.uniform(0, 0.12), -0.12, r), WHITE, a)
    _solid(cv, c, _octagon(0, 0, 0.2), STONE, 0.9, 0.06)
    _flat(cv, c, _disc(0, 0, 0.11), LAVA_HOT, 0.7)


def _p_ingots(cv, c, rng, rot):
    for j in range(2):
        for k in range(3 - j):
            _solid(cv, c, box(-0.36 + 0.24 * k + 0.12 * j, -0.12 + 0.02 * j, -0.15 + 0.24 * k + 0.12 * j, 0.14), IRON, 0.7, 0.04, 0.02)


PROPS = {"hell_brazier": _prop(_p_brazier), "hanging_cage": _prop(_p_cage), "iron_spikes": _prop(_p_spikes), "chain_posts": _prop(_p_chain_post),
         "skull_heap": _prop(_p_skulls), "hell_banner": _prop(_p_banner), "steam_vent": _prop(_p_vent), "ingots": _prop(_p_ingots)}
