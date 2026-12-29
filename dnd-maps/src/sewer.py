"""City Sewers art (#2377): brick vaults cut into the ground under a city, walkways and channels.

Renders: `sewer_ground` (on a `rock_wall` rect over the sheet, listed first), `sewer_floor` (walkways and rooms) and
`sewage` (channels; `flow: ew|ns`, `deep: true` for a cistern). All floor and channel areas draw as one complex, so rooms,
tunnels and channels join without inner edges. Use with `underground: sewer`: dark by default, brick stops the light.
Features: `planks` (`rect`, `along: ew|ns`, `rotten: true`), `sewer_grate` (`line`), `outfall` (`at`, `dir`), `manhole` (`at`).
Props: `refuse`, `slime`, `candle_ring`, `strongbox`.
Grid positions are continuous squares, x east and y south."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import translate
from shapely.geometry import LineString, Point, Polygon, box
from shapely.prepared import prep

import artkit as A
import infernal as I
import natural as N
import under as U
import wild as W
from maplib import organic as O
from maplib import style as ST
from maplib.grid import region, rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
GROUND, GROUND_DARK, GROUND_LIGHT = H("#4a463e"), H("#332f2a"), H("#625c50")
BRICK = [H("#8a5a48"), H("#7c4f40"), H("#966654"), H("#6f4a3e")]
MORTAR = H("#4b3831")
SLAB = [H("#9d9b8c"), H("#93917f"), H("#a7a596"), H("#8a8878")]
JOINT = H("#5d5c50")
KERB = [H("#b9b6a5"), H("#aba896"), H("#c6c3b2")]
SEWAGE, SEWAGE_DEEP, SCUM = H("#7a8a52"), H("#36462f"), H("#a9b06a")
WOOD, WOOD_ROTTEN = H("#a67c4e"), H("#75644c")
IRON = H("#6a6e72")
MOSS = H("#5f7a3f")
WALL_T = 0.36
FLOOR_RENDERS = ("sewer_floor", "sewage")


# ------------------------------------------------------------ geometry
def _union(m, renders):
    """Squares of the areas with one of these renders, as one shape (squares on the sheet edge run on past it)."""
    key = "_sewer_" + "_".join(renders)
    if not hasattr(m, key):
        cells = set()
        for _, cs, sp in m.areas:
            if sp.get("render") in renders:
                cells |= cs
        setattr(m, key, O.fix(U._boxes(cells)))
    return getattr(m, key)


def _first(m, spec):
    return next(sp for _, _, sp in m.areas if sp.get("render") == spec["render"]) is spec


# ------------------------------------------------------------ terrain
def _ground(cv, ctx, g, spec, rng):
    """Packed fill, old foundations and buried pipes round the vaults."""
    ST.fill(cv, ctx, g, GROUND)
    clear = O.fix(g.difference(_union(ctx.m, FLOOR_RENDERS).buffer(WALL_T + 0.15, join_style=2)))
    A.clipped(cv, ctx, clear)
    for x, y in W._points_in(clear, clear.area * 0.9, rng):
        ST.fill(cv, ctx, Point(x, y).buffer(rng.uniform(0.3, 1.0), resolution=5), rng.choice([GROUND_DARK, GROUND_LIGHT]), 0.13)
    for x, y in W._points_in(clear, clear.area * 0.055, rng):                # courses of buried walls
        w, h = rng.uniform(0.7, 2.4), rng.choice([0.32, 0.48])
        q = box(x, y, x + w, y + h) if rng.random() < 0.65 else box(x, y, x + h, y + w)
        A.courses(cv, ctx, q, rng, 0.16, 0.34, [H("#5b5148"), H("#534a42"), H("#655a50")], GROUND_DARK, "x" if w > h and q.bounds[2] - q.bounds[0] > h else "y", 0.5)
    cv.restoreState()
    ST.dashes(cv, ctx, clear, rng, 1.3, GROUND_DARK, 0.6, 0.8, 0.16)
    for x, y in W._points_in(clear, clear.area * 0.35, rng):
        W._pebble(cv, ctx, x, y, rng.choice((0.05, 0.08, 0.12)), rng, rng.choice([GROUND_LIGHT, H("#6f6a5e")]), 0.6, False)


def _floor(cv, ctx, g, spec, rng):
    """The whole complex at once, drawn at its first area: brick walls, then slabs."""
    if not _first(ctx.m, spec):
        return
    g = _union(ctx.m, FLOOR_RENDERS)
    wall = O.fix(g.buffer(WALL_T, join_style=2).difference(g))
    ST.fill(cv, ctx, O.fix(g.buffer(WALL_T + 0.3).difference(g)), GROUND_DARK, 0.5)
    x0, y0, x1, y1 = -1.5, -1.5, 47.5, 35.5
    A.courses(cv, ctx, wall, rng, WALL_T / 2, 0.36, BRICK, MORTAR, "x", 0.5)
    A.slabs(cv, ctx, O.fix(g.intersection(box(x0, y0, x1, y1))), rng, 0.62, SLAB, JOINT, 0.03)
    pg = prep(g)
    for x, y in W._points_in(g, g.area * 0.45, rng):                         # damp
        q = O.fix(Point(x, y).buffer(rng.uniform(0.25, 0.8), resolution=6).intersection(g))
        ST.fill(cv, ctx, q, rng.choice([SEWAGE_DEEP, GROUND_DARK, MOSS]), 0.13)
    A.weeds(cv, ctx, O.fix(g.difference(g.buffer(-0.22))), rng, 5, MOSS, (0.04, 0.1))
    for x, y in W._points_in(g, g.area * 0.18, rng):                         # cracks
        pts = [(x, y)]
        for _ in range(3):
            pts.append((pts[-1][0] + rng.uniform(-0.25, 0.25), pts[-1][1] + rng.uniform(-0.25, 0.25)))
        if all(pg.contains(Point(p)) for p in pts):
            ST.ink_line(cv, ctx, pts, 0.6, C["ink"], 0.5)
    shade = O.fix(g.difference(translate(g, 0.3, 0.36)))                     # shadow of the north and west walls
    ST.fill(cv, ctx, shade, ST.SHADOW, 0.32)
    ST.edge_wash(cv, ctx, g, GROUND_DARK, 0.55, 0.5, 5)
    I._ink(cv, ctx, g, 1.8)
    I._ink(cv, ctx, O.fix(g.buffer(WALL_T, join_style=2)), 1.2)


def _sewage(cv, ctx, g, spec, rng):
    """Channels as one body of water with a kerb of dressed stone; flow lines follow each area."""
    m = ctx.m
    if _first(m, spec):
        w = _union(m, ("sewage",))
        kerb = O.fix(w.buffer(0.16, join_style=2).difference(w).intersection(_union(m, FLOOR_RENDERS)))
        A.courses(cv, ctx, kerb, rng, 0.16, 0.5, KERB, JOINT, "x", 0.5)
        I._ink(cv, ctx, kerb, 0.8)
        ST.fill(cv, ctx, w, SEWAGE)
        for d, a in ((0.2, 0.3), (0.45, 0.3), (0.75, 0.25)):
            ST.fill(cv, ctx, w.buffer(-d), SEWAGE_DEEP, a)
        ST.fill(cv, ctx, O.fix(w.difference(translate(w, 0.16, 0.24))), ST.SHADOW, 0.45)
        I._ink(cv, ctx, w, 1.3)
    if spec.get("deep"):
        for d, a in ((0.35, 0.35), (0.8, 0.35), (1.3, 0.35)):
            ST.fill(cv, ctx, g.buffer(-d), H("#1d2a22"), a)
    ns = spec.get("flow", "ew") == "ns"
    pg = prep(g.buffer(-0.1))
    for col, per, a in ((WHITE, 1.7, 0.3), (SEWAGE_DEEP, 1.5, 0.55), (SCUM, 1.1, 0.7)):
        for x, y in W._points_in(g, g.area * per, rng):
            L, ph = rng.uniform(0.3, 1.1), rng.uniform(0, 6)
            pts = [(L * k / 6, 0.03 * math.sin(ph + k)) for k in range(7)]
            pts = [(x + v, y + u) if ns else (x + u, y + v) for u, v in pts]
            pts = [p for p in pts if pg.contains(Point(p))]
            if len(pts) > 1:
                N.polyline(cv, ctx, pts, col, rng.uniform(0.7, 1.4), a)
    for x, y in W._points_in(g, g.area * 0.4, rng):                          # scum and bubbles
        r = rng.uniform(0.07, 0.2)
        q = O.fix(O.poly_outline(O.blob_points([x, y], [r * (1 if ns else 1.7), r * (1.7 if ns else 1)], rng, 7, 0.3)).intersection(g))
        ST.fill(cv, ctx, q, SCUM, 0.5)
        A.dots(cv, ctx, [(x + rng.uniform(-0.12, 0.12), y + rng.uniform(-0.12, 0.12)) for _ in range(3)], 0.02, WHITE, 0.6)


def _low_ground(cv, ctx, g, spec, rng):
    """Low-ink: hatched ground up to the brick walls."""
    from layers import _hatch
    solid = O.fix(g.difference(_union(ctx.m, FLOOR_RENDERS).buffer(WALL_T, join_style=2)))
    _hatch(cv, ctx, N.gpath(cv, ctx, solid), "diag", C["lowink_hatch"], lw=0.5, geom=solid)


def _low_floor(cv, ctx, g, spec, rng):
    """Low-ink: outline of the whole complex and of its walls, once."""
    if _first(ctx.m, spec):
        g = _union(ctx.m, FLOOR_RENDERS)
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.8)
        N.stroke_geom(cv, ctx, O.fix(g.buffer(WALL_T, join_style=2)), C["lowink_line"], 0.9)


def _low_sewage(cv, ctx, g, spec, rng):
    """Low-ink: the edge of the water once, waves in each area."""
    from layers import _hatch
    if _first(ctx.m, spec):
        N.stroke_geom(cv, ctx, _union(ctx.m, ("sewage",)), C["lowink_line"], 1.0)
    _hatch(cv, ctx, N.gpath(cv, ctx, g), "waves", C["lowink_hatch"], lw=0.5, geom=g)


# ------------------------------------------------------------ features (layer 03)
def f_planks(cv, ctx, f, rng):
    """Plank crossing over a channel; `rotten: true` has gaps and dark boards."""
    c0, r0, c1, r1 = region(f["rect"])
    ew = f.get("along", "ew") == "ew"
    rotten = f.get("rotten")
    x0, y0, x1, y1 = c0, r0 + 0.08, c1 + 1, r1 + 0.92
    if not ew:
        x0, y0, x1, y1 = c0 + 0.08, r0, c1 + 0.92, r1 + 1
    whole = box(x0 - (0.2 if ew else 0), y0 - (0 if ew else 0.2), x1 + (0.2 if ew else 0), y1 + (0 if ew else 0.2))
    ST.soft_shadow(cv, ctx, whole, 0.12, 0.2, 0.12, 0.45, 5)
    a, b = (whole.bounds[0], whole.bounds[2]) if ew else (whole.bounds[1], whole.bounds[3])
    lo, hi = (y0, y1) if ew else (x0, x1)
    for s in (lo + 0.14, hi - 0.14):                                          # bearers
        q = box(a, s - 0.05, b, s + 0.05) if ew else box(s - 0.05, a, s + 0.05, b)
        I._flat(cv, ctx, q, WOOD_ROTTEN, 0.7)
    n = int((b - a) / 0.2)
    for k in range(n):                                                        # boards across the way
        if rotten and rng.random() < 0.28:
            continue
        u, d = a + (b - a) * k / n, (b - a) / n - 0.025
        e0, e1 = lo + rng.uniform(-0.05, 0.05), hi + rng.uniform(-0.05, 0.05)
        if rotten and rng.random() < 0.3:
            e1 = lo + (hi - lo) * rng.uniform(0.35, 0.65)
        q = box(u, e0, u + d, e1) if ew else box(e0, u, e1, u + d)
        I._solid(cv, ctx, q, rng.choice([WOOD_ROTTEN, H("#69583f")] if rotten else [WOOD, H("#b48a5a"), H("#99713f")]), 0.6, 0.02, 0.015)


def f_grate(cv, ctx, f, rng):
    """Iron grate across a channel or passage: {type: sewer_grate, line: [[x, y], [x, y]]}."""
    (ax, ay), (bx, by) = f["line"]
    L = math.dist((ax, ay), (bx, by))
    ln = LineString([(ax, ay), (bx, by)])
    ST.soft_shadow(cv, ctx, ln.buffer(0.07), 0.1, 0.16, 0.08, 0.5, 4)
    I._solid(cv, ctx, ln.buffer(0.06, cap_style=2), IRON, 0.9, 0.0, 0.02)
    n = max(2, int(L / 0.17))
    for k in range(n + 1):
        x, y = ax + (bx - ax) * k / n, ay + (by - ay) * k / n
        I._solid(cv, ctx, Point(x, y).buffer(0.055), H("#83878b"), 0.7, 0.02, 0.012)


def f_outfall(cv, ctx, f, rng):
    """Pipe mouth in a wall that spills into a channel: {type: outfall, at: [x, y], dir: n|s|e|w}."""
    x, y = f["at"]
    a = {"s": 90, "n": -90, "e": 0, "w": 180}[f.get("dir", "s")]
    t = math.radians(a)
    ux, uy = math.cos(t), math.sin(t)

    def P(u, v):
        return (x + u * ux - v * uy, y + u * uy + v * ux)
    ST.fill(cv, ctx, Polygon([P(0.2, -0.2), P(0.95, -0.34), P(1.05, 0), P(0.95, 0.34), P(0.2, 0.2)]), SCUM, 0.75)
    for v in (-0.15, -0.05, 0.06, 0.16):
        N.polyline(cv, ctx, [P(0.2, v), P(0.85, v * 1.6)], WHITE, 1.1, 0.6)
    I._solid(cv, ctx, Polygon([P(-0.32, -0.3), P(0.12, -0.3), P(0.12, 0.3), P(-0.32, 0.3)]), H("#7d7767"), 1.1, 0.08)
    I._solid(cv, ctx, Polygon([P(0.08, -0.34), P(0.24, -0.34), P(0.24, 0.34), P(0.08, 0.34)]), KERB[0], 1.0, 0.06)


def f_manhole(cv, ctx, f, rng):
    """Shaft to the street: a pool of grey daylight and iron rungs at the wall. {type: manhole, at: [x, y]}"""
    x, y = f["at"]
    ST.glow(cv, ctx, x, y, 1.5, H("#f4f3e2"), 0.42, 8)
    ring = Point(x, y).buffer(0.42, resolution=16)
    ST.fill(cv, ctx, ring, H("#fbfae8"), 0.45)
    N.stroke_geom(cv, ctx, ring, IRON, 1.6, dash=(5, 3))
    for k in range(4):
        v = y - 0.34 + 0.1 * k
        N.polyline(cv, ctx, [(x - 0.16, v), (x + 0.16, v)], C["ink"], 3.0)
        N.polyline(cv, ctx, [(x - 0.15, v), (x + 0.15, v)], H("#9ba0a4"), 1.6)


# ------------------------------------------------------------ props (drawn round the origin)
def _p_refuse(cv, c, rng, rot, r=0.45):
    ST.soft_shadow(cv, c, Point(0, 0).buffer(r * 0.9), 0.06, 0.09, 0.12, 0.35, 4)
    ST.fill(cv, c, O.poly_outline(O.blob_points([0, 0], [r, r * 0.8], rng, 9, 0.3)), H("#5f553f"))
    for _ in range(int(46 * r)):
        a, d = rng.uniform(0, 6.28), r * 0.85 * math.sqrt(rng.random())
        x, y, k = d * math.cos(a), 0.8 * d * math.sin(a), rng.random()
        if k < 0.4:
            q = A.turn(box(-0.09, -0.02, 0.09, 0.02), rng.uniform(0, 180))
            I._flat(cv, c, translate(q, x, y), rng.choice([WOOD, WOOD_ROTTEN]), 0.5)
        elif k < 0.7:
            I._flat(cv, c, Point(x, y).buffer(rng.uniform(0.03, 0.07), resolution=4), rng.choice([H("#8d7f5e"), H("#7a3f35"), H("#4d5a3a")]), 0.5)
        else:
            q = A.turn(box(-0.07, -0.015, 0.07, 0.015), rng.uniform(0, 180))
            I._flat(cv, c, translate(q, x, y), H("#e6dcc2"), 0.4)


def _p_slime(cv, c, rng, rot, r=0.4):
    g = O.poly_outline(O.blob_points([0, 0], [r, r * 0.75], rng, 9, 0.35))
    ST.fill(cv, c, g, H("#8fb04a"), 0.8)
    ST.edge_wash(cv, c, g, H("#4d6a22"), 0.14, 0.6, 4)
    ST.fill(cv, c, translate(O.fix(g.buffer(-r * 0.55)), -0.05, -0.05), WHITE, 0.3)
    I._ink(cv, c, g, 0.8, H("#3f5a1c"))


def _p_candles(cv, c, rng, rot, r=0.42, n=7):
    N.stroke_geom(cv, c, Point(0, 0).buffer(r), H("#e8e2d0"), 2.2, 0.8)
    star = [(r * math.cos(math.radians(rot - 90 + 144 * k)), r * math.sin(math.radians(rot - 90 + 144 * k))) for k in range(6)]
    N.polyline(cv, c, star, H("#8e2f2f"), 1.6, 0.8)
    for k in range(n):
        a = 6.283 * k / n
        x, y = r * math.cos(a), r * math.sin(a)
        ST.glow(cv, c, x, y, 0.22, H("#ffd27a"), 0.35, 4)
        I._flat(cv, c, Point(x, y).buffer(0.05), H("#f3ead2"), 0.6)
        ST.fill(cv, c, Point(x, y).buffer(0.022), H("#e8792b"))


def _p_strongbox(cv, c, rng, rot):
    t = lambda g: A.turn(g, rot)
    I._solid(cv, c, t(box(-0.32, -0.2, 0.32, 0.2)), H("#7d5a38"), 1.0, 0.09, 0.03)
    for x in (-0.22, 0.22):
        I._flat(cv, c, t(box(x - 0.04, -0.2, x + 0.04, 0.2)), IRON, 0.6)
    I._flat(cv, c, t(box(-0.07, 0.1, 0.07, 0.24)), H("#d9ae45"), 0.7)


RENDERS = {"sewer_ground": _ground, "sewer_floor": _floor, "sewage": _sewage}
LOWINK = {}
LOWINK_DRAW = {"sewer_ground": _low_ground, "sewer_floor": _low_floor, "sewage": _low_sewage}
FEATURES = {"planks": f_planks, "sewer_grate": f_grate, "outfall": f_outfall, "manhole": f_manhole}
PROPS = {"refuse": _p_refuse, "slime": _p_slime, "candle_ring": _p_candles, "strongbox": _p_strongbox}
LEGEND = [("render", "sewer_ground", "Brick wall and solid ground: blocks movement and sight", GROUND, BRICK[0]),
          ("render", "sewer_floor", "Walkways and rooms: normal ground", SLAB[0], None),
          ("render", "sewage", "Sewage channel: difficult terrain, 2 ft deep", SEWAGE, SEWAGE_DEEP),
          ("feature", "planks", "Plank crossing: normal ground", WOOD, WOOD_ROTTEN),
          ("feature", "sewer_grate", "Iron grate: blocks movement, not sight", SEWAGE_DEEP, IRON),
          ("feature", "manhole", "Shaft to the street: dim daylight, iron rungs", H("#fbfae8"), IRON)]
