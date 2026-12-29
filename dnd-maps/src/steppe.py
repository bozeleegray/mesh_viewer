"""Steppe Nomad Camp art (#2375): short-grass ground, trampled earth, and top-down plans of the buildings of set #162.

Renders: `steppe_grass` (over the base grass), `camp_earth` (on `packed_earth`; all areas draw as one patch).
Props: `horse`, `horse_standard`, `sheep`, `round_rug`, `saddle_rack`, `hay_heap`. Building plans: PLANS, keys `steppe_*`.
The plans follow the texts of the finished models (dnd-minis/src/village/steppe_*.py), not slices of them.
Grid positions are continuous squares, x east and y south; in a plan u runs across the front and v from the back to the front."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, scale, translate
from shapely.geometry import LineString, Point, Polygon, box

import artkit as A
import infernal as I
import natural as N
import villages as V
import wild as W
from maplib import organic as O
from maplib import style as ST
from maplib.grid import rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
FELT, FELT_LIGHT, FELT_SHADE = H("#e6dcc6"), H("#f4eddd"), H("#bfb196")
RED, BLUE, GOLD, GREEN = H("#a8412f"), H("#3f6a8c"), H("#d6a23f"), H("#5d7a4c")
WOOD, WOOD_LIGHT, WOOD_DARK = H("#9a6b3f"), H("#bd8f5c"), H("#6d4a2c")
RUG = [RED, BLUE, H("#8a5a2f"), GREEN]
EARTH, EARTH_DARK, EARTH_LIGHT = H("#c6a676"), H("#9c7c50"), H("#dcc496")
HIDE, IRON, STONE = H("#b98d62"), H("#6a6e72"), [H("#a39e92"), H("#b6b1a4"), H("#8d887d")]
HAY = [H("#d9b95c"), H("#c9a546"), H("#e6cb78")]
COATS = [H("#8a5a35"), H("#5b3d28"), H("#b98b56"), H("#d9cdb6"), H("#3f3530"), H("#a06a3c")]


# ------------------------------------------------------------ ground
def _grass(cv, ctx, g, spec, rng):
    """Dry short grass: ochre mottling, wind-combed tufts and small stones."""
    ST.fill(cv, ctx, g, H("#cdbd72"), 0.72)
    V._mottle(cv, ctx, g, rng, 0.45, [H("#a9ad58"), H("#dccf8a"), H("#8fa04e"), H("#cdb873")], (0.6, 2.2), 0.2)
    by = {0: [], 1: [], 2: []}
    for x, y in W._points_in(g, g.area * 5.5, rng):
        L = rng.uniform(0.09, 0.2)
        for k in range(3):
            a = -1.15 + 0.35 * k + rng.uniform(-0.15, 0.15)
            by[rng.randrange(3)].append([(x + 0.03 * k, y), (x + 0.03 * k + L * math.cos(a), y + L * math.sin(a))])
    for k, col in enumerate((H("#7f8f3f"), H("#a58f43"), H("#6d7f3a"))):
        A.segs(cv, ctx, by[k], col, 0.8, 0.7)
    for x, y in W._points_in(g, g.area * 0.12, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.03, 0.08), rng, rng.choice(STONE), hi=False)
    flowers = W._points_in(g, g.area * 0.5, rng)
    A.dots(cv, ctx, flowers[::2], 0.028, H("#f2e9c8"), 0.9)
    A.dots(cv, ctx, flowers[1::2], 0.026, H("#8a6db0"), 0.85)


def _earth(cv, ctx, g, spec, rng):
    """Ground trampled bare by hooves and wheels; every area at once, drawn at the first."""
    areas = [(g2, sp) for _, g2, sp, _ in N.art(ctx.m) if sp.get("render") == "camp_earth"]
    if areas[0][1] is not spec:
        return
    g = O.union([a for a, _ in areas])
    W._feather(cv, ctx, g, EARTH_DARK, None, 0.35, 5, 0.6)
    ST.fill(cv, ctx, g, EARTH, 0.85)
    V._mottle(cv, ctx, g, rng, 1.0, [EARTH_DARK, EARTH_LIGHT], (0.4, 1.3), 0.17)
    prints = []
    for x, y in W._points_in(g, g.area * 2.6, rng):                           # hoof prints: small open arcs
        a = rng.uniform(0, 6.28)
        prints.append([(x + 0.05 * math.cos(a + t), y + 0.05 * math.sin(a + t)) for t in (-2.2, -1.1, 0, 1.1, 2.2)])
    A.segs(cv, ctx, prints, H("#85673f"), 1.0, 0.6)
    A.dots(cv, ctx, W._points_in(g, g.area * 5, rng), 0.017, EARTH_DARK, 0.7)
    for _, sp in areas:                                                       # wheel ruts along the roads
        if sp.get("ruts") and "curve" in sp:
            ln = LineString(O.curve_spine(sp["curve"]))
            for d in (-0.42, 0.42):
                r = ln.parallel_offset(abs(d), "left" if d > 0 else "right")
                for part in getattr(r, "geoms", [r]):
                    if len(part.coords) > 1:
                        N.polyline(cv, ctx, list(part.coords), EARTH_DARK, 4.0, 0.35)
    ST.grass_blades(cv, ctx, g, rng, outward=False, every=0.2, color=H("#7f8f3f"))


def _low_earth(cv, ctx, g, spec, rng):
    """Low-ink: one outline round all trampled ground."""
    areas = [(g2, sp) for _, g2, sp, _ in N.art(ctx.m) if sp.get("render") == "camp_earth"]
    if areas[0][1] is spec:
        N.stroke_geom(cv, ctx, O.union([a for a, _ in areas]), C["lowink_line"], 1.0)


# ------------------------------------------------------------ shared parts of the plans
def _scroll(F, u, v, r, col, a=0.0, lw=1.6):
    """Cloud scroll of the set: two spirals back to back."""
    for s in (-1, 1):
        pts = []
        for k in range(13):
            t = k / 12 * 1.55 * math.pi
            q = r * (0.28 + 0.72 * k / 12) * 0.5
            x, y = s * (r * 0.5 - q * math.cos(t)), -q * math.sin(t)
            ca, sa = math.cos(a), math.sin(a)
            pts.append(F.pt(u + x * ca - y * sa, v + x * sa + y * ca))
        N.polyline(F.cv, F.ctx, pts, col, lw)


def _line(F, a, b, col, lw, alpha=1.0):
    N.polyline(F.cv, F.ctx, [F.pt(*a), F.pt(*b)], col, lw, alpha)


def _bar(F, a, b, w, col, lw=0.7, shadow=0.05):
    F.solid(LineString([F.pt(*a), F.pt(*b)]).buffer(w / 2, cap_style=2), col, lw, shadow)


def _rug(F, u0, v0, u1, v1, col, edge=GOLD):
    F.flat(F.rect(u0, v0, u1, v1), col, 0.7)
    d = min(u1 - u0, v1 - v0) * 0.16
    N.stroke_geom(F.cv, F.ctx, F.rect(u0 + d, v0 + d, u1 - d, v1 - d), edge, 1.2)
    _scroll(F, (u0 + u1) / 2, (v0 + v1) / 2, min(u1 - u0, v1 - v0) * 0.5, FELT_LIGHT, 0, 1.0)


def _hearth(F, u, v, r=0.13, pot=True):
    F.flat(F.disc(u, v, r * 1.35), H("#7d766b"), 0.7)
    F.fire(u, v, r, False)
    if pot:
        F.solid(F.disc(u, v, r * 0.72), H("#4a4a4c"), 0.8, 0.03)
        F.flat(F.disc(u, v, r * 0.5), H("#c98f4a"), 0.4)


def _chest(F, u, v, w=0.3, h=0.17, col=RED):
    F.solid(F.rect(u - w / 2, v - h / 2, u + w / 2, v + h / 2), col, 0.8, 0.05)
    _scroll(F, u, v, h * 0.7, GOLD, 0, 0.9)


def _saddle(F, u, v, a=0.0):
    x, y = F.pt(u, v)
    g = rotate(O.fix(scale(Point(0, 0).buffer(0.13), 1, 0.72).union(box(-0.15, -0.06, 0.15, 0.06))), F.ang(a), origin=(0, 0))
    F.solid(translate(g, x, y), WOOD_DARK, 0.7, 0.04)
    F.flat(translate(rotate(scale(Point(0, 0).buffer(0.075), 1.2, 0.6), F.ang(a), origin=(0, 0)), x, y), RED, 0.4)


def _bed(F, u, v, w, h, col):
    F.solid(F.rect(u - w / 2, v - h / 2, u + w / 2, v + h / 2), WOOD_LIGHT, 0.8, 0.04)
    F.flat(F.rect(u - w / 2 + 0.03, v - h / 2 + 0.03, u + w / 2 - 0.03, v + h / 2 - 0.03), col, 0.5)
    F.flat(F.rect(u - w / 2 + 0.05, v - h / 2 + 0.04, u + w / 2 - 0.05, v - h / 2 + 0.14), FELT_LIGHT, 0.4)


def _standard(F, u, v, r=0.1, col=H("#3a2d26")):
    """Horsehair standard from above."""
    x, y = F.pt(u, v)
    ST.soft_shadow(F.cv, F.ctx, Point(x, y).buffer(r), 0.12, 0.16, 0.06, 0.4, 4)
    pts = [[(x + 0.02 * math.cos(k), y + 0.02 * math.sin(k)), (x + r * 1.25 * math.cos(k), y + r * 1.25 * math.sin(k))] for k in [0.35 * j for j in range(18)]]
    A.segs(F.cv, F.ctx, pts, col, 1.6, 0.95)
    F.flat(Point(x, y).buffer(0.035), GOLD, 0.5)


def _tent_roof(F, rng, u, v, r, bands=3, trim=RED, crown=0.2, open_crown=True):
    """Domed felt roof on ropes with a crown ring."""
    x, y = F.pt(u, v)
    g = Point(x, y).buffer(r, resolution=32)
    ST.soft_shadow(F.cv, F.ctx, g, 0.3, 0.36, 0.2, 0.48, 6)
    ST.fill(F.cv, F.ctx, g, FELT)
    for k in range(5):                                                        # lit from the north-west
        q = Point(x - 0.07 * r * k, y - 0.08 * r * k).buffer(r * (0.92 - 0.17 * k), resolution=24)
        ST.fill(F.cv, F.ctx, O.fix(q.intersection(g)), FELT_LIGHT, 0.3)
    ST.fill(F.cv, F.ctx, O.fix(g.difference(translate(g, -0.12 * r, -0.14 * r))), FELT_SHADE, 0.65)
    n = 8 if r < 0.6 else 14 if r < 1 else 20
    seams = [[(x + crown * r * math.cos(t), y + crown * r * math.sin(t)), (x + r * math.cos(t), y + r * math.sin(t))] for t in [6.283 * (k + 0.5) / n for k in range(n)]]
    A.segs(F.cv, F.ctx, seams, H("#a8997c"), 0.8, 0.8)
    for k in range(bands):
        q = r * (0.98 - 0.24 * k)
        N.stroke_geom(F.cv, F.ctx, Point(x, y).buffer(q - 0.03, resolution=24), H("#8c7650"), 1.1, 0.8)
    if r > 0.6:
        for k in range(n // 2):                                               # scrolls sewn on the upper felt
            t = 6.283 * k / (n // 2)
            pu, pv = u + 0.62 * r * math.cos(t), v + 0.62 * r * math.sin(t)
            _scroll(F, pu, pv, 0.17 * r, trim, t + math.pi / 2, 1.5)
    I._ink(F.cv, F.ctx, g, 1.4)
    c = Point(x, y).buffer(crown * r, resolution=16)
    I._solid(F.cv, F.ctx, c, trim, 1.0, 0.05, 0.03)
    ST.fill(F.cv, F.ctx, Point(x, y).buffer(crown * r * 0.74), H("#2d251d") if open_crown else FELT)
    for k in range(4):
        t = math.pi / 4 * k
        d = crown * r * 0.8
        N.polyline(F.cv, F.ctx, [(x - d * math.cos(t), y - d * math.sin(t)), (x + d * math.cos(t), y + d * math.sin(t))], GOLD, 1.5)


def _tent_floor(F, rng, u, v, r, gap=0.24, rugs=True):
    """Felt wall with its inner lattice, open to the front, round a floor of felts."""
    x, y = F.pt(u, v)
    g = Point(x, y).buffer(r, resolution=32)
    ST.soft_shadow(F.cv, F.ctx, g, 0.2, 0.25, 0.16, 0.42, 5)
    ST.fill(F.cv, F.ctx, g, H("#d3bd93"))
    for k in range(3):
        N.stroke_geom(F.cv, F.ctx, Point(x, y).buffer(r * (0.3 + 0.2 * k), resolution=20), H("#a98f63"), 0.8, 0.7)
    if rugs:
        n = 10
        for k in range(n):                                                    # ring of felts along the wall
            t0, t1 = 6.283 * k / n, 6.283 * (k + 0.92) / n
            q = [(x + d * math.cos(t), y + d * math.sin(t)) for d, ts in ((0.86 * r, (t0, (t0 + t1) / 2, t1)), (0.56 * r, (t1, (t0 + t1) / 2, t0))) for t in ts]
            ST.fill(F.cv, F.ctx, Polygon(q), RUG[k % 4], 0.38)
    door = F.rect(u - gap, v, u + gap, v + r + 0.2)
    t = 0.1 if r > 0.6 else 0.07
    wall = O.fix(g.difference(Point(x, y).buffer(r - t, resolution=32)).difference(door))
    ST.fill(F.cv, F.ctx, O.fix(Point(x, y).buffer(r - t, resolution=32).difference(translate(Point(x, y).buffer(r - t, resolution=32), 0.1, 0.12))), ST.SHADOW, 0.3)
    F.solid(wall, FELT, 1.2, 0.0)
    n = int(6.283 * r / 0.085)
    lat = []
    for k in range(n):                                                        # lattice against the wall
        a0, a1 = 6.283 * k / n, 6.283 * (k + 1) / n
        lat.append([(x + (r - t) * math.cos(a0), y + (r - t) * math.sin(a0)), (x + (r - t - 0.05) * math.cos(a1), y + (r - t - 0.05) * math.sin(a1))])
    A.segs(F.cv, F.ctx, [s for s in lat if not door.contains(Point(s[0]))], WOOD_DARK, 1.0, 0.9)
    for s in (-1, 1):                                                         # painted door frame, leaves opened inward
        vv = v + math.sqrt(max(0, r * r - gap * gap))
        F.solid(F.rect(u + s * gap - 0.045, vv - 0.12, u + s * gap + 0.045, vv + 0.05), RED, 0.8, 0.03)
        _bar(F, (u + s * gap, vv - 0.1), (u + s * (gap - 0.05), vv - 0.32), 0.035, H("#c9772f"), 0.6, 0.03)


def _wheel(F, u, v, r, t=0.07, along_u=True):
    """Wheel standing on its rim, seen from above."""
    g = F.rect(u - r, v - t / 2, u + r, v + t / 2) if along_u else F.rect(u - t / 2, v - r, u + t / 2, v + r)
    F.solid(g, WOOD_DARK, 0.8, 0.07)


def _cart(F, u, v, a, load, rng):
    """Two-wheeled cart, 0.95 x 0.6, shafts in direction a."""
    x, y = F.pt(u, v)
    t = math.radians(F.ang(a))

    def T(g):
        return translate(rotate(g, math.degrees(t), origin=(0, 0)), x, y)
    for s in (-1, 1):
        F.solid(T(box(-0.24, s * 0.36 - 0.035, 0.24, s * 0.36 + 0.035)), WOOD_DARK, 0.8, 0.06)
        F.solid(T(box(0.3, s * 0.2 - 0.025, 0.86, s * 0.2 + 0.025)), WOOD_LIGHT, 0.6, 0.04)
    F.solid(T(box(-0.42, -0.29, 0.42, 0.29)), WOOD_LIGHT, 1.0, 0.1)
    for k in range(5):
        N.polyline(F.cv, F.ctx, list(T(LineString([(-0.42, -0.2 + 0.1 * k), (0.42, -0.2 + 0.1 * k)])).coords), WOOD_DARK, 0.6, 0.8)
    if load == "sacks":
        for dx, dy in ((-0.25, -0.13), (0.02, -0.14), (-0.22, 0.12), (0.06, 0.12)):
            F.solid(T(translate(scale(Point(0, 0).buffer(0.12), 1.15, 0.85), dx, dy)), rng.choice([H("#cdb68c"), H("#bfa678")]), 0.7, 0.05)
        F.solid(T(Point(0.28, 0).buffer(0.13)), WOOD, 0.8, 0.06)
    elif load == "felts":
        for k in range(4):
            F.solid(T(box(-0.38, -0.25 + 0.125 * k, 0.38, -0.14 + 0.125 * k)), [FELT, RED, FELT_LIGHT, BLUE][k], 0.7, 0.04)
    else:
        F.solid(T(box(-0.38, -0.25, 0.38, 0.25)), FELT, 0.8, 0.06)
        for s in (-1, 1):
            N.polyline(F.cv, F.ctx, list(T(LineString([(-0.38, -0.25 * s), (0.38, 0.25 * s)])).coords), H("#8c7650"), 1.4)


def _heap(F, u, v, r, rng):
    x, y = F.pt(u, v)
    F.solid(O.poly_outline(O.blob_points([x, y], [r, r * 0.8], rng, 9, 0.2)), HAY[0], 0.9, 0.09)
    A.segs(F.cv, F.ctx, [[(x + d * math.cos(a), y + 0.8 * d * math.sin(a)), (x + d * math.cos(a) + 0.09 * math.cos(b), y + 0.8 * d * math.sin(a) + 0.09 * math.sin(b))]
                         for a, d, b in [(rng.uniform(0, 6.28), rng.uniform(0, r * 0.8), rng.uniform(0, 6.28)) for _ in range(int(110 * r))]], HAY[1], 0.8, 0.9)


def _earth_disc(F, u, v, r, rng):
    x, y = F.pt(u, v)
    g = O.poly_outline(O.blob_points([x, y], [r, r], rng, 12, 0.08))
    ST.fill(F.cv, F.ctx, g, EARTH, 0.85)
    ST.edge_wash(F.cv, F.ctx, g, EARTH_DARK, 0.2, 0.4, 4)


# ------------------------------------------------------------ the buildings
def _f_felt(F, rng, top):
    if top:
        return _tent_roof(F, rng, 1, 0.97, 0.9, 3, RUG[rng.randrange(2)])
    _tent_floor(F, rng, 1, 0.97, 0.9)
    _bed(F, 0.42, 0.95, 0.26, 0.6, BLUE)
    _bed(F, 1.58, 0.95, 0.26, 0.6, RED)
    _chest(F, 0.82, 0.3)
    _chest(F, 1.18, 0.3, col=BLUE)
    F.solid(F.rect(0.82, 0.55, 1.18, 0.72), WOOD_LIGHT, 0.8)
    _hearth(F, 1, 1.05)
    _saddle(F, 0.62, 1.5, 30)


def _f_small(F, rng, top):
    if top:
        _tent_roof(F, rng, 0.5, 0.5, 0.43, 2, WOOD, 0.24)
    else:
        _tent_floor(F, rng, 0.5, 0.5, 0.43, 0.13, False)
        _bed(F, 0.3, 0.48, 0.2, 0.42, GREEN)
        _hearth(F, 0.54, 0.5, 0.075)
        _saddle(F, 0.7, 0.3, 90)
    _bar(F, (0.8, 0.94), (0.97, 0.76), 0.03, WOOD_DARK, 0.5, 0.03)             # bow at the door


def _f_great(F, rng, top):
    if top:
        _tent_roof(F, rng, 1.45, 1.42, 1.32, 3, BLUE, 0.4, False)
        x, y = F.pt(1.45, 1.42)
        I._solid(F.cv, F.ctx, Point(x, y).buffer(0.46, resolution=20), FELT_LIGHT, 1.1, 0.14, 0.04)      # upper tier with its crown
        for k in range(10):
            t = 0.6283 * k
            _scroll(F, 1.45 + 0.35 * math.cos(t), 1.42 + 0.35 * math.sin(t), 0.12, RED, t + 1.57, 1.2)
        I._solid(F.cv, F.ctx, Point(x, y).buffer(0.17), GOLD, 1.0, 0.06, 0.03)
        ST.fill(F.cv, F.ctx, Point(x, y).buffer(0.1), H("#2d251d"))
    else:
        _tent_floor(F, rng, 1.45, 1.42, 1.32, 0.28)
        F.flat(F.rect(1.27, 0.85, 1.63, 2.6), RED, 0.8)                       # runner to the throne
        N.stroke_geom(F.cv, F.ctx, F.rect(1.32, 0.9, 1.58, 2.55), GOLD, 1.3)
        F.solid(F.rect(0.95, 0.36, 1.95, 0.86), WOOD_LIGHT, 1.0, 0.08)        # dais and throne
        F.solid(F.rect(1.08, 0.42, 1.82, 0.76), WOOD, 0.9, 0.05)
        F.solid(F.rect(1.29, 0.4, 1.61, 0.68), GOLD, 1.0, 0.07)
        F.flat(F.rect(1.34, 0.47, 1.56, 0.66), RED, 0.5)
        for s in (-1, 1):
            _standard(F, 1.45 + s * 0.6, 0.5, 0.08)
            F.solid(F.rect(1.45 + s * 0.68 - 0.13, 1.1, 1.45 + s * 0.68 + 0.13, 1.85), WOOD_LIGHT, 0.9)      # feast tables
            for k in range(3):
                F.flat(F.disc(1.45 + s * 0.93, 1.22 + 0.25 * k, 0.075), RUG[k], 0.6)
                F.flat(F.disc(1.45 + s * 0.68, 1.22 + 0.25 * k, 0.045), GOLD, 0.4)
            for v in (0.98, 1.95):
                F.solid(F.disc(1.45 + s * 0.38, v, 0.055), RED, 0.8, 0.08)
        _hearth(F, 1.45, 1.45, 0.14, False)
        for k in range(4):                                                    # guard rack
            _bar(F, (2.18 + 0.05 * k, 2.02 + 0.05 * k), (2.03 + 0.05 * k, 2.25 + 0.02 * k), 0.025, IRON, 0.4, 0.02)
    _cart(F, 0.42, 2.64, 180, "felts", rng)
    _standard(F, 2.7, 2.7, 0.13)


def _f_wagon(F, rng, top):
    for s in (0.25, 1.75):
        for u in (0.62, 1.72):
            _wheel(F, u, s, 0.3, 0.1)
    F.solid(F.rect(0.18, 0.3, 2.12, 1.7), WOOD_LIGHT, 1.2, 0.18)
    for k in range(9):
        _line(F, (0.18, 0.44 + 0.14 * k), (2.12, 0.44 + 0.14 * k), WOOD_DARK, 0.6, 0.8)
    for v in (0.3, 1.66):
        F.solid(F.rect(0.18, v, 2.12, v + 0.06), RED, 0.8, 0.02)
    for k in range(3):                                                        # rear steps
        F.solid(F.rect(0.02 + 0.055 * k, 0.8, 0.08 + 0.055 * k, 1.2), WOOD, 0.6, 0.02)
    _bar(F, (2.12, 1.0), (2.9, 1.0), 0.07, WOOD, 0.8, 0.08)
    for s in (-1, 1):
        _bar(F, (2.12, 1 + 0.35 * s), (2.5, 1.0), 0.05, WOOD, 0.7, 0.06)
    for u in (2.55, 2.85):
        _bar(F, (u, 0.55), (u, 1.45), 0.07, WOOD_DARK, 0.8, 0.08)
    if top:
        return _tent_roof(F, rng, 1.2, 1.0, 0.68, 3, BLUE, 0.22)
    x, y = F.pt(1.2, 1.0)
    G = F.disc(1.2, 1.0, 0.68)
    ST.fill(F.cv, F.ctx, G, H("#d3bd93"))
    F.solid(O.fix(G.difference(Point(x, y).buffer(0.6)).difference(F.rect(0.4, 0.8, 0.8, 1.2))), FELT, 1.1, 0.05)
    _rug(F, 0.95, 0.72, 1.45, 1.28, RED)
    _hearth(F, 1.2, 1.0, 0.09)
    _bed(F, 1.6, 1.0, 0.22, 0.5, BLUE)
    _chest(F, 1.2, 0.56, 0.3, 0.13)


def _f_train(F, rng, top):
    for u, v, a, load in ((0.5, 0.95, 250, "sacks"), (1.5, 0.45, 180, "felts"), (2.5, 0.95, 110, "lashed")):
        _cart(F, u, v, a, load, rng)
    for (u, v, a), col in zip(((0.1, 0.62, 80), (0.22, 0.28, 55), (1.1, 0.08, 0), (1.5, 0.08, 0), (1.9, 0.08, 0), (2.78, 0.28, -55), (2.9, 0.62, -80)), (RED, BLUE, RED, GOLD, BLUE, RED, GOLD)):
        x, y = F.pt(u, v)                                                     # shields on the outer side
        F.solid(translate(rotate(scale(Point(0, 0).buffer(0.17), 1, 0.35), F.ang(a), origin=(0, 0)), x, y), col, 0.8, 0.06)
    F.chain((0.82, 0.66), (1.08, 0.52))
    F.chain((1.92, 0.52), (2.18, 0.66))


def _f_lines(F, rng, top):
    for k in range(3):
        _earth_disc(F, 0.55 + 0.95 * k, 0.64, 0.38, rng)
    for k, u in enumerate((0.15, 1.02, 1.97, 2.85)):
        F.solid(F.disc(u, 0.4, 0.055), WOOD, 0.8, 0.12)
    _line(F, (0.15, 0.4), (2.85, 0.4), C["ink"], 2.6)
    _line(F, (0.15, 0.4), (2.85, 0.4), H("#d9c69a"), 1.5)
    for k in range(3):
        horse(F.cv, F.ctx, *F.pt(0.55 + 0.95 * k, 0.66), F.ang(-90), COATS[rng.randrange(6)], 0.62)
        _heap(F, 0.5 + 0.95 * k, 0.16, 0.13, rng)
    F.solid(F.rect(1.12, 0.06, 1.42, 0.17), WOOD_DARK, 0.8)
    F.flat(F.rect(1.15, 0.085, 1.39, 0.145), H("#86b0bd"), 0.4)


def _f_corral(F, rng, top):
    _earth_disc(F, 1.5, 1.45, 1.3, rng)
    x, y = F.pt(1.5, 1.45)
    N.stroke_geom(F.cv, F.ctx, Point(x, y).buffer(0.95), EARTH_DARK, 9, 0.25)
    n = 14
    P = [(1.5 + 1.3 * math.cos(math.radians(110 + 320 * k / (n - 1))), 1.45 + 1.3 * math.sin(math.radians(110 + 320 * k / (n - 1)))) for k in range(n)]
    for d, col in ((0.03, WOOD), (-0.03, WOOD_LIGHT)):
        for a, b in zip(P[:-1], P[1:]):
            m = 1 + d
            _bar(F, (1.5 + (a[0] - 1.5) * m, 1.45 + (a[1] - 1.45) * m), (1.5 + (b[0] - 1.5) * m, 1.45 + (b[1] - 1.45) * m), 0.045, col, 0.6, 0.07)
    for u, v in P:
        F.solid(F.disc(u, v, 0.065), WOOD_DARK, 0.8, 0.1)
    _bar(F, P[0], (P[0][0] - 0.12, P[0][1] - 0.72), 0.06, WOOD_LIGHT, 0.8, 0.08)      # gate, swung open
    for u, v in (P[0], P[-1]):
        _standard(F, u, v, 0.07)
    F.solid(F.disc(1.5, 1.35, 0.075), WOOD, 0.9, 0.12)                        # snubbing post
    N.stroke_geom(F.cv, F.ctx, Point(*F.pt(1.5, 1.35)).buffer(0.1), H("#d9c69a"), 1.6)
    for u, v, a in ((0.95, 0.85, 20), (2.1, 1.0, 100), (1.3, 1.95, -30), (2.05, 1.95, 200)):
        horse(F.cv, F.ctx, *F.pt(u, v), F.ang(a), COATS[rng.randrange(6)], 0.66)


def _f_saddler(F, rng, top):
    for u, v, w, h in ((0.05, 1.45, 0.5, 0.45), (1.5, 1.5, 0.42, 0.42)):      # stretching frames
        N.stroke_geom(F.cv, F.ctx, F.rect(u, v, u + w, v + h), WOOD_DARK, 2.6)
        F.flat(F.rect(u + 0.07, v + 0.07, u + w - 0.07, v + h - 0.07), HIDE, 0.6)
    if top:
        return _tent_roof(F, rng, 1.0, 0.82, 0.78, 2, H("#8a5a2f"))
    _earth_disc(F, 1.0, 0.82, 0.76, rng)
    for k in range(6):
        t = math.radians(30 + 60 * k)
        F.solid(F.disc(1 + 0.72 * math.cos(t), 0.82 + 0.72 * math.sin(t), 0.055), RED, 0.8, 0.1)
    _rug(F, 0.7, 0.7, 1.3, 1.1, BLUE)
    F.solid(F.rect(0.42, 0.62, 0.6, 1.02), WOOD_LIGHT, 0.8)
    _saddle(F, 0.51, 0.72)
    F.solid(F.rect(1.38, 0.6, 1.56, 1.02), WOOD_LIGHT, 0.8)
    _saddle(F, 1.47, 0.8, 90)
    _chest(F, 1.0, 0.32, 0.4, 0.17, H("#8a5a2f"))
    F.solid(F.disc(1.2, 1.35, 0.1), WOOD_DARK, 0.8)


def _f_bowyer(F, rng, top):
    F.solid(F.disc(1.6, 1.58, 0.2), HAY[0], 0.9, 0.08)                        # straw target
    for r in (0.14, 0.07):
        N.stroke_geom(F.cv, F.ctx, F.disc(1.6, 1.58, r), HAY[1], 1.4)
    for k in range(5):
        _bar(F, (0.12, 1.62 + 0.06 * k), (0.72, 1.6 + 0.06 * k), 0.045, WOOD_LIGHT, 0.5, 0.02)
    F.solid(F.disc(1.72, 0.5, 0.11), WOOD, 0.8, 0.08)
    if top:
        return _tent_roof(F, rng, 0.82, 0.8, 0.74, 3, GREEN)
    _tent_floor(F, rng, 0.82, 0.8, 0.74, 0.2)
    _hearth(F, 0.82, 0.86, 0.1)
    F.solid(F.rect(0.5, 0.26, 1.14, 0.42), WOOD_LIGHT, 0.8)
    for u in (0.62, 1.0):                                                     # bows on their forms
        pts = [F.pt(u - 0.13 + 0.26 * k / 8, 0.3 + 0.09 * math.sin(math.pi * k / 8)) for k in range(9)]
        N.polyline(F.cv, F.ctx, pts, C["ink"], 3.2)
        N.polyline(F.cv, F.ctx, pts, H("#c98f4a"), 1.9)
    _bed(F, 0.36, 0.85, 0.2, 0.44, RED)
    _chest(F, 1.3, 0.84, 0.16, 0.36, GREEN)


def _f_forge(F, rng, top):
    _earth_disc(F, 1.0, 0.52, 0.45, rng)
    for a, b in (((0.12, 0.85), (0.12, 0.12)), ((0.12, 0.12), (1.88, 0.12)), ((1.88, 0.12), (1.88, 0.85))):
        _bar(F, a, b, 0.06, FELT, 0.9, 0.12)
    for u, v in ((0.12, 0.12), (1.0, 0.12), (1.88, 0.12), (0.12, 0.85), (1.88, 0.85)):
        F.solid(F.disc(u, v, 0.05), WOOD_DARK, 0.7, 0.1)
    F.solid(F.disc(0.55, 0.46, 0.21), H("#a5805e"), 1.0, 0.08)
    F.fire(0.55, 0.46, 0.13, False)
    F.solid(F.poly([(0.78, 0.4), (1.0, 0.3), (1.0, 0.62), (0.78, 0.52)]), HIDE, 0.8)
    F.solid(F.disc(1.25, 0.62, 0.13), WOOD, 0.8)
    F.solid(F.rect(1.13, 0.57, 1.38, 0.67), IRON, 0.8, 0.05)
    F.solid(F.rect(1.5, 0.26, 1.76, 0.42), IRON, 0.8)
    F.solid(F.disc(1.64, 0.7, 0.1), WOOD_DARK, 0.8)
    F.flat(F.disc(1.64, 0.7, 0.07), H("#86b0bd"), 0.4)


def _f_dairy(F, rng, top):
    _bar(F, (0.15, 1.82), (0.95, 1.82), 0.03, H("#d9c69a"), 0.5, 0.03)         # foal line
    horse(F.cv, F.ctx, *F.pt(0.45, 1.62), F.ang(100), COATS[2], 0.42)
    for u in (1.5, 1.75):
        F.solid(F.disc(u, 1.72, 0.11), H("#a5714a"), 0.8, 0.08)
    if top:
        _tent_roof(F, rng, 1.08, 0.82, 0.76, 3, BLUE)
        for u, v in ((0.72, 0.55), (1.44, 0.6)):                              # curd boards on the roof
            F.solid(F.rect(u - 0.18, v - 0.1, u + 0.18, v + 0.1), WOOD_LIGHT, 0.7, 0.04)
            A.dots(F.cv, F.ctx, [F.pt(u - 0.12 + 0.08 * k, v - 0.05 + 0.09 * j) for k in range(4) for j in range(2)], 0.026, WHITE)
        return
    _tent_floor(F, rng, 1.08, 0.82, 0.76, 0.2)
    _hearth(F, 1.08, 0.86, 0.12)
    F.solid(F.rect(0.5, 0.6, 0.74, 1.0), HIDE, 0.9, 0.06)
    F.solid(F.disc(1.5, 0.66, 0.1), WOOD, 0.8)
    F.solid(F.disc(1.56, 0.94, 0.1), WOOD, 0.8)
    F.solid(F.rect(0.9, 0.26, 1.3, 0.4), WOOD_LIGHT, 0.8)
    for k in range(4):
        F.flat(F.disc(0.96 + 0.09 * k, 0.33, 0.032), FELT_LIGHT, 0.5)


def _f_feltyard(F, rng, top):
    _earth_disc(F, 1.0, 1.0, 0.92, rng)
    F.solid(F.rect(0.15, 0.2, 1.05, 0.9), H("#c9b27c"), 0.9, 0.05)            # reed mat with fleece
    for x, y in [(0.25 + 0.13 * k, 0.3 + 0.13 * j) for k in range(6) for j in range(4)]:
        F.flat(F.disc(x + rng.uniform(-0.03, 0.03), y + rng.uniform(-0.03, 0.03), 0.075), FELT_LIGHT, 0.35)
    F.solid(F.rect(0.2, 1.2, 1.1, 1.42), FELT, 1.0, 0.1)                      # the roll
    for k in range(5):
        _line(F, (0.3 + 0.17 * k, 1.2), (0.3 + 0.17 * k, 1.42), H("#8c7650"), 1.3)
    for u in (0.2, 1.1):
        _line(F, (u, 1.31), (0.65, 1.85), H("#8c7650"), 1.6)
    F.fire(1.55, 0.5, 0.24, False)
    F.solid(F.disc(1.55, 0.5, 0.2), IRON, 0.9, 0.08)
    F.flat(F.disc(1.55, 0.5, 0.155), RED, 0.5)
    for v, col in ((0.92, BLUE), (1.2, GOLD)):
        F.solid(F.disc(1.72, v, 0.11), IRON, 0.8, 0.06)
        F.flat(F.disc(1.72, v, 0.08), col, 0.4)
    F.solid(F.rect(1.3, 1.5, 1.85, 1.88), FELT_LIGHT, 0.9, 0.12)
    _scroll(F, 1.575, 1.69, 0.3, BLUE, 0, 2.0)


def _f_shrine(F, rng, top):
    x, y = F.pt(0.5, 0.5)
    N.stroke_geom(F.cv, F.ctx, Point(x, y).buffer(0.42), EARTH_DARK, 5, 0.4)
    for r, n in ((0.3, 11), (0.19, 8), (0.09, 4)):
        for k in range(n):
            a = 6.283 * k / n + r
            I._solid(F.cv, F.ctx, O.poly_outline(W._stone_poly(x + r * math.cos(a), y + r * math.sin(a), 0.09, 0.075, rng, a, 7, 0.15)), rng.choice(STONE), 0.7, 0.05, 0.02)
    for k in range(4):                                                        # flag lines to the corners
        a = math.pi / 4 + math.pi / 2 * k
        N.polyline(F.cv, F.ctx, [(x, y), (x + 0.62 * math.cos(a), y + 0.62 * math.sin(a))], C["ink"], 0.9)
        for j in range(1, 6):
            q = box(-0.04, -0.028, 0.04, 0.028)
            I._flat(F.cv, F.ctx, translate(rotate(q, math.degrees(a), origin=(0, 0)), x + 0.115 * j * math.cos(a), y + 0.115 * j * math.sin(a)), [BLUE, WHITE, RED, GREEN, GOLD][j - 1], 0.4)
    _standard(F, 0.5, 0.5, 0.09, BLUE)


def _f_shaman(F, rng, top):
    for u in (0.5, 1.5):                                                      # spirit posts
        F.solid(F.disc(u, 1.74, 0.09), WOOD, 0.9, 0.14)
        F.solid(F.poly([(u - 0.24, 1.7), (u, 1.77), (u + 0.24, 1.7), (u, 1.84)]), WOOD_DARK, 0.7, 0.05)
        for k, col in enumerate((BLUE, WHITE, RED)):
            _line(F, (u, 1.74), (u - 0.12 + 0.12 * k, 1.96), col, 2.0)
    if top:
        _tent_roof(F, rng, 1.0, 0.82, 0.78, 3, BLUE)
        for k in range(4):                                                    # smoke from the crown
            x, y = F.pt(1.0, 0.82)
            ST.fill(F.cv, F.ctx, Point(x + 0.1 * k, y - 0.13 * k).buffer(0.1 + 0.05 * k), WHITE, 0.3)
        return
    _tent_floor(F, rng, 1.0, 0.82, 0.78, 0.2)
    _hearth(F, 1.0, 0.8, 0.13, False)
    F.solid(F.disc(0.55, 0.62, 0.15), HIDE, 0.9, 0.06)                        # drum
    _scroll(F, 0.55, 0.62, 0.15, RED, 0, 1.2)
    F.solid(F.disc(1.46, 0.6, 0.08), WOOD, 0.8)
    for s in (-1, 1):
        F.horn(1.46, 0.6, 0.2, -90 + 40 * s, 0.03, H("#d9cdb6"))
    _chest(F, 1.0, 0.24, 0.32, 0.15, BLUE)
    _bed(F, 0.44, 1.02, 0.2, 0.34, GREEN)
    _rug(F, 1.25, 0.9, 1.6, 1.2, RED)


def _f_mound(F, rng, top):
    x, y = F.pt(1.5, 1.45)
    for k in range(12):                                                       # kerb and ring of standing stones
        a = 0.5236 * k + 0.26
        I._solid(F.cv, F.ctx, O.poly_outline(W._stone_poly(x + 1.36 * math.cos(a), y + 1.33 * math.sin(a), 0.11, 0.07, rng, a, 7, 0.12)), rng.choice(STONE), 0.8, 0.14, 0.03)
    for r, col, a in ((1.18, H("#8d9a4c"), 1), (0.95, H("#9da856"), 1), (0.7, H("#adb663"), 1), (0.42, H("#bcc272"), 1)):
        g = O.poly_outline(O.blob_points([x, y], [r, r * 0.97], rng, 14, 0.05))
        ST.soft_shadow(F.cv, F.ctx, g, 0.06, 0.09, 0.12, 0.3, 4)
        ST.fill(F.cv, F.ctx, g, col, a)
        ST.grass_blades(F.cv, F.ctx, g, rng, outward=True, every=0.14, color=H("#6d7f3a"))
    g = F.poly([(1.28, 2.75), (1.36, 2.15), (1.64, 2.15), (1.74, 2.75)])      # robbers' trench
    F.flat(g, EARTH_DARK, 1.0)
    ST.fill(F.cv, F.ctx, F.poly([(1.38, 2.4), (1.38, 2.15), (1.64, 2.15), (1.62, 2.4)]), H("#2d251d"), 0.9)
    for u, v in ((1.02, 2.6), (2.02, 2.62)):
        F.solid(O.poly_outline(O.blob_points(list(F.pt(u, v)), [0.2, 0.15], rng, 9, 0.2)), EARTH, 0.8, 0.07)
    if top:
        return _standard(F, 1.5, 1.42, 0.14)
    ch = F.rect(0.98, 0.95, 2.02, 1.95)                                       # chamber, its top lifted off
    F.flat(ch, WOOD_DARK, 1.4)
    F.flat(F.rect(1.06, 1.03, 1.94, 1.87), H("#a5886a"), 0.9)
    ST.edge_wash(F.cv, F.ctx, F.rect(1.06, 1.03, 1.94, 1.87), H("#2d251d"), 0.2, 0.6, 4)
    F.solid(F.rect(1.3, 1.15, 1.62, 1.75), WOOD, 0.9, 0.06)
    F.flat(F.rect(1.36, 1.2, 1.56, 1.7), H("#4a3826"), 0.6)
    F.skull(1.46, 1.27, 0.05)
    _line(F, (1.46, 1.38), (1.46, 1.64), H("#e6dcc2"), 2.6)
    _chest(F, 1.8, 1.2, 0.18, 0.2, GOLD)
    F.solid(F.disc(1.8, 1.6, 0.1), H("#a9793e"), 0.8)
    _saddle(F, 1.17, 1.3, 90)


def _f_ring(F, rng, top):
    _earth_disc(F, 1.42, 1.72, 1.02, rng)
    x, y = F.pt(1.42, 1.72)
    for lw, col in ((5.2, C["ink"]), (3.6, H("#e0c98f"))):
        N.stroke_geom(F.cv, F.ctx, Point(x, y).buffer(0.95, resolution=24), col, lw)
    for k in range(12):
        a = 0.5236 * k
        I._flat(F.cv, F.ctx, Point(x + 0.95 * math.cos(a), y + 0.95 * math.sin(a)).buffer(0.045), WOOD_DARK, 0.6)
    N.stroke_geom(F.cv, F.ctx, Point(x, y).buffer(0.2), WHITE, 2.2, 0.8)
    for s in (-1, 1):
        _line(F, (1.42 + 0.36 * s, 1.5), (1.42 + 0.36 * s, 1.94), WHITE, 2.2, 0.8)
    for k in range(3):                                                        # archery targets
        F.solid(F.disc(0.35 + 0.42 * k, 0.26, 0.16), HAY[0], 0.9, 0.1)
        F.flat(F.disc(0.35 + 0.42 * k, 0.26, 0.1), RED, 0.5)
        F.flat(F.disc(0.35 + 0.42 * k, 0.26, 0.05), GOLD, 0.4)
    if top:
        F.solid(F.rect(1.75, 0.08, 2.9, 0.66), FELT, 1.1, 0.25)               # judges' awning
        for k in range(4):
            F.flat(F.rect(1.83 + 0.27 * k, 0.08, 1.95 + 0.27 * k, 0.66), BLUE, 0.3)
        _line(F, (1.75, 0.37), (2.9, 0.37), H("#8c7650"), 1.4)
    else:
        _rug(F, 1.8, 0.12, 2.85, 0.62, RED)
        for k in range(3):
            F.solid(F.disc(2.05 + 0.28 * k, 0.3, 0.09), RUG[k + 1], 0.7, 0.05)
    F.solid(F.disc(2.7, 1.2, 0.2), HIDE, 1.0, 0.12)                           # war drum
    _scroll(F, 2.7, 1.2, 0.2, RED, 0, 1.6)
    F.solid(F.rect(2.58, 1.75, 2.82, 2.45), WOOD_LIGHT, 0.9, 0.08)            # feast table
    for k in range(4):
        F.flat(F.disc(2.7, 1.85 + 0.17 * k, 0.055), RUG[k], 0.5)
    for u, v in ((0.12, 0.8), (0.14, 2.8), (2.84, 2.8)):
        _standard(F, u, v, 0.1, RED)


def _f_trade(F, rng, top):
    for k, v in enumerate((0.45, 1.1)):                                       # pack frames on trestles
        F.solid(F.rect(2.45, v - 0.18, 2.9, v + 0.18), WOOD_LIGHT, 0.9, 0.08)
        if k:
            for s in (-0.1, 0.1):
                F.solid(F.rect(2.48, v + s - 0.08, 2.87, v + s + 0.08), RUG[k], 0.7, 0.04)
    _rug(F, 0.75, 1.6, 1.65, 1.95, RED)
    _standard(F, 0.2, 1.8, 0.11)
    body = O.fix(F.rect(0.55, 0.15, 1.85, 1.45).union(F.disc(0.7, 0.8, 0.65)).union(F.disc(1.7, 0.8, 0.65)))
    if top:
        ST.soft_shadow(F.cv, F.ctx, body, 0.3, 0.36, 0.2, 0.48, 6)
        F.flat(body, FELT, 1.4)
        ST.fill(F.cv, F.ctx, O.fix(body.difference(translate(body, 0.12, 0.16))), FELT_LIGHT, 0.7)
        ST.fill(F.cv, F.ctx, O.fix(body.difference(translate(body, -0.1, -0.14))), FELT_SHADE, 0.7)
        _line(F, (0.7, 0.8), (1.7, 0.8), H("#8c7650"), 2.4)
        for k in range(6):
            _line(F, (0.7 + 0.2 * k, 0.17), (0.7 + 0.2 * k, 1.43), H("#a8997c"), 0.9)
        for k in range(4):
            _scroll(F, 0.75 + 0.3 * k, 1.18, 0.2, RED, 0, 1.6)
        return
    ST.soft_shadow(F.cv, F.ctx, body, 0.2, 0.25, 0.16, 0.42, 5)
    ST.fill(F.cv, F.ctx, body, H("#d3bd93"))
    F.solid(O.fix(body.difference(body.buffer(-0.1)).difference(F.rect(0.6, 1.2, 1.8, 1.7))), FELT, 1.2, 0)
    for k, (u, v) in enumerate(((0.35, 0.55), (0.35, 0.85), (0.62, 0.4), (2.0, 0.5), (2.02, 0.85))):
        F.solid(F.rect(u - 0.13, v - 0.11, u + 0.13, v + 0.11), RUG[k % 4], 0.8, 0.05)
    for k in range(5):                                                        # spice sacks
        F.solid(F.disc(0.95 + 0.17 * k, 0.38, 0.085), H("#cdb68c"), 0.7, 0.04)
        F.flat(F.disc(0.95 + 0.17 * k, 0.38, 0.055), [RED, GOLD, H("#c9772f"), GREEN, H("#7a3f35")][k], 0.3)
    F.solid(F.rect(0.9, 0.8, 1.5, 1.05), WOOD_LIGHT, 0.9)
    for u in (1.05, 1.3):
        F.flat(F.disc(u, 0.92, 0.07), GOLD, 0.6)


def _f_cook(F, rng, top):
    _earth_disc(F, 0.9, 0.5, 0.42, rng)
    F.flat(F.rect(0.72, 0.4, 1.3, 0.62), H("#4a3d33"), 0.8)
    for k in range(4):
        F.fire(0.8 + 0.14 * k, 0.51, 0.07, False)
    _bar(F, (0.62, 0.51), (1.42, 0.51), 0.03, IRON, 0.5, 0.08)
    F.solid(translate(scale(Point(0, 0).buffer(0.2), 1, 0.55), *F.pt(1.02, 0.51)) if F.front in "ns" else translate(scale(Point(0, 0).buffer(0.2), 0.55, 1), *F.pt(1.02, 0.51)), H("#a8653a"), 0.9, 0.08)
    F.fire(0.34, 0.45, 0.2, False)
    F.solid(F.disc(0.34, 0.45, 0.19), IRON, 1.0, 0.1)
    F.flat(F.disc(0.34, 0.45, 0.145), H("#c98f4a"), 0.5)
    F.solid(F.rect(1.55, 0.15, 1.8, 0.8), WOOD_LIGHT, 0.9, 0.07)
    for k in range(4):
        F.flat(F.disc(1.675, 0.24 + 0.15 * k, 0.055), HAY[1], 0.5)
    for k in range(5):
        _bar(F, (0.75, 0.86 + 0.025 * k), (1.15, 0.84 + 0.025 * k), 0.03, WOOD, 0.4, 0.01)


def _f_eagle(F, rng, top):
    for u, v in ((0.06, 0.06), (0.94, 0.06), (0.06, 0.94), (0.94, 0.94)):
        F.solid(F.disc(u, v, 0.07), WOOD_DARK, 0.8, 0.1)
    F.solid(F.rect(0.1, 0.08, 0.9, 0.86), WOOD_LIGHT, 1.1, 0.35)
    for k in range(6):
        _line(F, (0.1, 0.2 + 0.11 * k), (0.9, 0.2 + 0.11 * k), WOOD_DARK, 0.6, 0.8)
    F.solid(F.rect(0.1, 0.06, 0.9, 0.14), FELT, 0.8, 0.06)
    for u in (0.4, 0.6):                                                      # ladder
        _bar(F, (u, 0.84), (u, 1.0), 0.035, WOOD, 0.5, 0.03)
    x, y = F.pt(0.32, 0.27)                                                   # hooded eagle on its perch
    for s in (-1, 1):
        F.flat(translate(rotate(scale(Point(0, 0).buffer(0.1), 1, 0.4), s * 35, origin=(0, 0)), x + s * 0.06, y), H("#5b3d28"), 0.6)
    F.flat(Point(x, y + 0.05).buffer(0.035), GOLD, 0.5)
    _standard(F, 0.8, 0.22, 0.09, RED)


PLANS = {"steppe_felt_tent": _f_felt, "steppe_small_tent": _f_small, "steppe_great_tent": _f_great, "steppe_tent_wagon": _f_wagon,
         "steppe_cart_train": _f_train, "steppe_horse_lines": _f_lines, "steppe_corral": _f_corral, "steppe_saddler": _f_saddler,
         "steppe_bowyer": _f_bowyer, "steppe_field_forge": _f_forge, "steppe_dairy_tent": _f_dairy, "steppe_felt_yard": _f_feltyard,
         "steppe_sky_shrine": _f_shrine, "steppe_shaman_tent": _f_shaman, "steppe_burial_mound": _f_mound, "steppe_wrestling_ring": _f_ring,
         "steppe_trade_tent": _f_trade, "steppe_cook_camp": _f_cook, "steppe_eagle_tower": _f_eagle}


def draw_plan(cv, ctx, b, i, top):
    """Plan of building i: its interior (layer 22) or, with `top`, its roof (layer 05)."""
    PLANS[b["key"]](I.Frame(cv, ctx, b, I._front(b)), rng_for(ctx.m.key, "plan%d" % i), top)


# ------------------------------------------------------------ props
def horse(cv, c, x, y, a, coat, k=1.0):
    """Horse from above, about 1.3 k squares long, head in direction a (degrees, clockwise from east)."""
    dark = H("#2f2620")

    def T(g):
        return translate(rotate(scale(g, k, k, origin=(0, 0)), a, origin=(0, 0)), x, y)
    body = O.fix(scale(Point(-0.28, 0).buffer(0.19), 1.15, 0.95, origin=(-0.28, 0)).union(scale(Point(0.1, 0).buffer(0.165), 1.1, 1, origin=(0.1, 0))).union(box(-0.28, -0.155, 0.1, 0.155)).buffer(0.05).buffer(-0.05))
    neck = Polygon([(0.16, -0.11), (0.44, -0.055), (0.44, 0.055), (0.16, 0.11)])
    head = O.fix(Polygon([(0.38, -0.07), (0.5, -0.075), (0.68, -0.035), (0.68, 0.035), (0.5, 0.075), (0.38, 0.07)]).buffer(0.012))
    ST.soft_shadow(cv, c, T(O.fix(body.union(neck).union(head))), 0.1 * k + 0.05, 0.13 * k + 0.06, 0.08, 0.45, 4)
    tail = [T(LineString([(-0.48, 0), (-0.6, 0.03 * s), (-0.72, 0.06 * s)])) for s in (-1, 0, 1)]
    A.segs(cv, c, [list(t.coords) for t in tail], dark, 2.6 * k)
    for g in (body, neck, head):
        I._flat(cv, c, T(g), coat, 0.8)
    ST.fill(cv, c, T(box(-0.45, -0.1, 0.12, -0.02)), WHITE, 0.16)
    A.segs(cv, c, [list(T(LineString([(0.1, 0), (0.46, 0)])).coords)], dark, 3.0 * k)
    for s in (-1, 1):
        I._flat(cv, c, T(Polygon([(0.42, 0.045 * s), (0.4, 0.105 * s), (0.47, 0.065 * s)])), coat, 0.5)


def _p_horse(cv, c, rng, rot, coat=None):
    horse(cv, c, 0, 0, rot, COATS[coat if coat is not None else rng.randrange(6)], 0.8)


def _p_standard(cv, c, rng, rot, color=H("#3a2d26")):
    ST.soft_shadow(cv, c, Point(0, 0).buffer(0.2), 0.2, 0.26, 0.08, 0.45, 5)
    for r, w in ((0.3, 2.0), (0.2, 2.4)):
        A.segs(cv, c, [[(0.03 * math.cos(k), 0.03 * math.sin(k)), (r * math.cos(k), r * math.sin(k))] for k in [0.2618 * j + r for j in range(24)]], color, w)
    I._flat(cv, c, Point(0, 0).buffer(0.075), GOLD, 0.8)
    I._flat(cv, c, Point(0, 0).buffer(0.03), IRON, 0.5)


def _p_sheep(cv, c, rng, rot, n=5):
    for k in range(n):
        x, y, a = rng.uniform(-0.75, 0.75), rng.uniform(-0.5, 0.5), rng.uniform(0, 360)
        t = lambda g: translate(rotate(g, a, origin=(0, 0)), x, y)
        g, _, _ = ST.lobed(0, 0, 0.15, rng, 7)
        g = scale(g, 1.25, 0.85, origin=(0, 0))
        ST.soft_shadow(cv, c, t(g), 0.06, 0.08, 0.05, 0.4, 3)
        I._flat(cv, c, t(scale(Point(0.2, 0).buffer(0.055), 1.3, 0.9)), H("#4a4038"), 0.5)
        I._flat(cv, c, t(g), rng.choice([FELT_LIGHT, H("#efe6d2"), H("#8a7a68")]), 0.7)


def _p_rug(cv, c, rng, rot, r=0.42):
    for q, col in ((1.0, RED), (0.78, GOLD), (0.7, BLUE), (0.4, FELT_LIGHT), (0.3, RED)):
        I._flat(cv, c, Point(0, 0).buffer(r * q), col, 0.6)


def _p_saddles(cv, c, rng, rot):
    I._solid(cv, c, A.turn(box(-0.42, -0.04, 0.42, 0.04), rot), WOOD_LIGHT, 0.8, 0.08, 0.02)
    for k in range(3):
        g = O.fix(scale(Point(0, 0).buffer(0.12), 0.8, 1.2).union(box(-0.05, -0.17, 0.05, 0.17)))
        I._solid(cv, c, A.turn(translate(g, -0.28 + 0.28 * k, 0), rot), WOOD_DARK, 0.7, 0.06, 0.02)
        I._flat(cv, c, A.turn(translate(Point(0, 0).buffer(0.06), -0.28 + 0.28 * k, 0), rot), RUG[k], 0.5)


def _p_hay(cv, c, rng, rot, r=0.4):
    I._solid(cv, c, O.poly_outline(O.blob_points([0, 0], [r, r * 0.85], rng, 10, 0.18)), HAY[0], 0.9, 0.1, 0.04)
    A.segs(cv, c, [[(d * math.cos(a), d * math.sin(a)), (d * math.cos(a) + 0.1 * math.cos(b), d * math.sin(a) + 0.1 * math.sin(b))]
                   for a, d, b in [(rng.uniform(0, 6.28), rng.uniform(0, r * 0.75), rng.uniform(0, 6.28)) for _ in range(60)]], HAY[1], 0.9, 0.9)


RENDERS = {"steppe_grass": _grass, "camp_earth": _earth}
LOWINK = {}
LOWINK_DRAW = {"camp_earth": _low_earth}
FEATURES = {}
PROPS = {"horse": _p_horse, "horse_standard": _p_standard, "sheep": _p_sheep, "round_rug": _p_rug, "saddle_rack": _p_saddles, "hay_heap": _p_hay}
LEGEND = [("prop", "horse", "Horse: half cover; it shies from loud noise", COATS[0], COATS[1]),
          ("prop", "horse_standard", "Horsehair standard: no effect on movement", GOLD, H("#3a2d26"))]
