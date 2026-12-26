"""Ground, gardens and street furniture of the Royal Capital map (#33). Buildings come from the finished models (modelplan.py).

Terrain renders: flagstones (`tone`, `slab`), avenue (3-wide street with a slab runner), setts, lawn, glacis, ward_cliff,
canal, quay, parterre (`pattern: quarters|lozenge|knot`), box_hedge, gravel_walk.
Layer 03 features: canal_bridge (`rect`, `along: ns|ew`). Dressing props: PROPS at the end of the file."""
import math

from shapely.affinity import scale, translate
from shapely.geometry import LineString, Point, Polygon, box

import artkit as A
import infernal as I
import natural as N
import villages as V
import wild as W
from artkit import H, INK, IRON, TONES, WHITE, WOODS, turn
from maplib import organic as O
from maplib import style as ST
from maplib.grid import region
from maplib.palette import C

JOINT, JOINT_DARK = H("#8f8777"), H("#6f6a5f")
GRASS, HEDGE, HEDGE_LIGHT = H("#93bb5b"), H("#4f7f3c"), H("#7faa58")
WATER, WATER_DEEP = H("#6fa3a6"), H("#38697a")
BLOOMS = [H("#c64a55"), H("#e5b23f"), H("#8a63a8"), H("#f3f0e6"), H("#d97a9a"), H("#5b7fb8")]
CLOTH = [H("#a93f3a"), H("#3f6a94"), H("#4d7f58"), H("#c08a35"), H("#7d5689")]
OUT = box(-0.6, -0.6, 46.6, 34.6)


# ------------------------------------------------------------ paving
def _flagstones(cv, ctx, g, spec, rng):
    g = O.fix(g.intersection(OUT))
    tones = TONES[spec.get("tone", "ashlar")]
    k = float(spec.get("slab", 0.62))
    A.courses(cv, ctx, g, rng, k * 0.78, k, tones, JOINT, spec.get("along", "x"), 0.7)
    for x, y in W._points_in(g, g.area * 0.12, rng):                   # cracked and patched slabs
        N.polyline(cv, ctx, V._crack((x, y), rng.uniform(0, 6.28), rng.uniform(0.25, 0.6), rng, 0.12), JOINT_DARK, 0.6, 0.7)
    ST.edge_wash(cv, ctx, g, H("#6b6252"), 0.3, 0.3, 4)
    N.stroke_geom(cv, ctx, g, JOINT_DARK, 1.0, 0.9)


def _setts(cv, ctx, g, spec, rng):
    """Lanes of small squared stone with a sunk gutter down the middle."""
    g = O.fix(g.intersection(OUT))
    tones = TONES[spec.get("tone", "warm_setts")]
    for p in O.polygons(g):
        x0, y0, x1, y1 = p.bounds
        A.courses(cv, ctx, p, rng, 0.2, 0.27, tones, JOINT_DARK, "y" if x1 - x0 > y1 - y0 else "x", 0.5, 0.5, 0.25, 0.75)
    V._mottle(cv, ctx, g, rng, 0.5, [H("#6f624f"), WHITE], (0.3, 0.9), 0.13)
    ST.edge_wash(cv, ctx, g, H("#5d5343"), 0.35, 0.35, 4)
    A.coping(cv, ctx, g, rng, TONES["ashlar"], 0.1, 1.0, 0.7)


def _avenue(cv, ctx, g, spec, rng):
    """Royal street 3 squares wide: setts, a runner of pale slabs down the middle and stone gutters."""
    g = O.fix(g.intersection(OUT))
    x0, y0, x1, y1 = g.bounds
    ns = (y1 - y0) > (x1 - x0)
    A.courses(cv, ctx, g, rng, 0.21, 0.29, TONES["setts"], JOINT_DARK, "x" if ns else "y", 0.5, 0.5, 0.25, 0.7)
    a, b = (x0, x1) if ns else (y0, y1)
    m = (a + b) / 2

    def strip(u, v):
        return O.fix((box(u, y0, v, y1) if ns else box(x0, u, x1, v)).intersection(g))
    A.courses(cv, ctx, strip(m - 0.56, m + 0.56), rng, 0.5, 0.56, TONES["ashlar"], JOINT, "y" if ns else "x", 0.7)
    for u in (m - 0.56, m + 0.56):
        N.stroke_geom(cv, ctx, strip(u - 0.05, u + 0.05), JOINT_DARK, 0.8)
    for u, v in ((a, a + 0.26), (b - 0.26, b)):
        A.courses(cv, ctx, strip(u, v), rng, 0.26, 0.6, TONES["granite"], JOINT_DARK, "y" if ns else "x", 0.7)
        ST.fill(cv, ctx, strip(u + 0.08, v - 0.08), ST.SHADOW, 0.16)
    N.stroke_geom(cv, ctx, g, INK, 1.1)


def _quay(cv, ctx, g, spec, rng):
    g = O.fix(g.intersection(OUT))
    A.courses(cv, ctx, g, rng, 0.42, 0.6, TONES["granite"], JOINT_DARK, "x", 0.7)
    V._mottle(cv, ctx, g, rng, 0.4, [H("#5f6a58"), WHITE], (0.3, 0.8), 0.14)
    A.coping(cv, ctx, g, rng, TONES["ashlar"], 0.2, 1.2, 0.8)


def _gravel_walk(cv, ctx, g, spec, rng):
    g = O.fix(g.intersection(OUT))
    ST.fill(cv, ctx, g, H("#dfd3b2"))
    A.dots(cv, ctx, W._points_in(g, g.area * 34, rng), 0.018, H("#b9a87e"), 0.8)
    A.dots(cv, ctx, W._points_in(g, g.area * 20, rng), 0.018, WHITE, 0.8)
    ST.edge_wash(cv, ctx, g, H("#a08c5e"), 0.2, 0.3, 3)
    N.stroke_geom(cv, ctx, g, JOINT, 1.0)


# ------------------------------------------------------------ green
def _lawn(cv, ctx, g, spec, rng):
    """Mown grass in stripes, with daisies."""
    ST.fill(cv, ctx, g, GRASS)
    A.clipped(cv, ctx, g)
    x0, y0, x1, y1 = g.bounds
    k, x = 0, x0
    while x < x1:
        if k % 2:
            ST.fill(cv, ctx, box(x, y0, x + 0.5, y1), H("#a5c96c"), 0.55)
        x, k = x + 0.5, k + 1
    cv.restoreState()
    A.weeds(cv, ctx, g, rng, 2.2, C["grass_dark"], (0.04, 0.09))
    A.dots(cv, ctx, W._points_in(g, g.area * 1.6, rng), 0.022, H("#fbf7e6"))
    A.dots(cv, ctx, W._points_in(g, g.area * 0.6, rng), 0.022, H("#efcf52"))
    ST.edge_wash(cv, ctx, g, C["grass_dark"], 0.3, 0.45, 4)
    N.stroke_geom(cv, ctx, g, H("#4f6f33"), 1.0, 0.9)


def _glacis(cv, ctx, g, spec, rng):
    """Grass slope at the foot of the ward walls."""
    ST.fill(cv, ctx, g, H("#86ae52"))
    V._mottle(cv, ctx, g, rng, 1.0, [H("#6c9441"), H("#a6c96e")], (0.3, 0.8), 0.25)
    A.weeds(cv, ctx, g, rng, 5, H("#557a35"), (0.05, 0.13))
    A.dots(cv, ctx, W._points_in(g, g.area * 1.4, rng), 0.024, H("#f0e08a"))
    for x, y in W._points_in(g.buffer(-0.15), g.area * 0.35, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.05, 0.12), rng, rng.choice(TONES["granite"]), ink=0.5)
    ST.edge_wash(cv, ctx, g, H("#4c6b33"), 0.3, 0.4, 4)
    N.stroke_geom(cv, ctx, g, H("#4f6f33"), 1.0, 0.9)


def _hedge_solid(cv, ctx, g, rng):
    ST.soft_shadow(cv, ctx, g, 0.08, 0.1, 0.1, 0.4, 3)
    ST.fill(cv, ctx, g, HEDGE)
    ST.fill(cv, ctx, O.fix(g.intersection(translate(g, -0.05, -0.05)).buffer(-0.02)), HEDGE_LIGHT, 0.75)
    A.dots(cv, ctx, W._points_in(g, g.area * 45, rng), 0.018, HEDGE, 0.9)
    N.stroke_geom(cv, ctx, g, H("#2f4d24"), 0.8)


def _box_hedge(cv, ctx, g, spec, rng):
    _hedge_solid(cv, ctx, O.fix(g.buffer(-0.12, join_style=2)), rng)


def _parterre(cv, ctx, g, spec, rng):
    """Formal bed: clipped box edging in a pattern over gravel, each compartment planted in one color."""
    pat = spec.get("pattern", "quarters")
    for j, p in enumerate(O.polygons(g)):
        x0, y0, x1, y1 = p.bounds
        x0, y0, x1, y1 = x0 + 0.1, y0 + 0.1, x1 - 0.1, y1 - 0.1
        w, h = x1 - x0, y1 - y0
        whole = box(x0, y0, x1, y1)
        ST.fill(cv, ctx, whole, H("#e2d6b6"))
        A.dots(cv, ctx, W._points_in(whole, whole.area * 22, rng), 0.018, H("#b9a87e"), 0.8)
        t = 0.11
        rim = O.fix(whole.difference(whole.buffer(-t, join_style=2)))
        cx, cy, q = (x0 + x1) / 2, (y0 + y1) / 2, min(w, h)
        inner = whole.buffer(-t, join_style=2)
        if pat == "lozenge":
            loz = Polygon([(cx, y0), (x1, cy), (cx, y1), (x0, cy)])
            loz2 = scale(loz, 0.52, 0.52)
            bars = O.union([loz.boundary.buffer(t / 2), loz2.boundary.buffer(t / 2)])
            beds = [O.fix(inner.difference(loz.buffer(t))), O.fix(loz.buffer(-t).difference(loz2.buffer(t))), loz2.buffer(-t)]
        elif pat == "knot":
            r = q * 0.3
            c1 = [Point(cx + dx * w * 0.21, cy + dy * h * 0.21).buffer(r * 0.9) for dx in (-1, 1) for dy in (-1, 1)]
            bars = O.union([c.boundary.buffer(t / 2) for c in c1] + [Point(cx, cy).buffer(q * 0.42).boundary.buffer(t / 2)])
            beds = [O.fix(c.buffer(-t)) for c in c1]
        else:
            disc = Point(cx, cy).buffer(q * 0.27)
            cross = O.union([box(cx - 0.11, y0, cx + 0.11, y1), box(x0, cy - 0.11, x1, cy + 0.11), disc.buffer(0.1)])
            beds = [O.fix(b) for b in O.polygons(O.fix(inner.difference(cross).buffer(-0.04)))]
            bars = O.union([O.fix(b.buffer(t).difference(b)) for b in beds] + [disc.boundary.buffer(t / 2)])
            beds = [O.fix(b.buffer(-0.05)) for b in beds] + [disc.buffer(-0.08)]
        for k, b in enumerate(beds):
            ST.fill(cv, ctx, b, H("#7a9a4c"))
            pts = W._points_in(b, b.area * 105, rng)
            A.dots(cv, ctx, pts, 0.034, BLOOMS[(k + j) % len(BLOOMS)])
            A.dots(cv, ctx, pts[::3], 0.014, WHITE, 0.8)
        _hedge_solid(cv, ctx, O.fix(O.union([rim, O.fix(bars.intersection(whole))])), rng)


# ------------------------------------------------------------ cliff and water
def _ward_cliff(cv, ctx, g, spec, rng):
    """Crag under the castle ward, falling away to the outside; a parapet follows its inner edge."""
    g = O.fix(g.intersection(box(-0.4, -0.4, 46.4, 34.4)))
    hull = box(*spec.get("inner", [30, 1, 45, 14]))
    ST.fill(cv, ctx, g, H("#6d675e"))
    for p in I._voronoi(g, 0.55, rng, 0.02):
        c = p.centroid
        d = hull.distance(c)
        base = H("#b3aa9b") if d < 0.35 else H("#9b9284") if d < 0.7 else H("#7f786c")
        ST.fill(cv, ctx, p, base)
        ST.fill(cv, ctx, O.fix(p.difference(translate(p, 0.07, 0.07))), WHITE, 0.3)
        ST.fill(cv, ctx, O.fix(p.difference(translate(p, -0.09, -0.09))), ST.SHADOW, 0.35)
        N.stroke_geom(cv, ctx, p, H("#4d473e"), 0.6)
    A.weeds(cv, ctx, g, rng, 1.6, H("#5d7f3c"), (0.06, 0.16))
    par = O.fix(hull.buffer(0.28, join_style=2).difference(hull).intersection(g))
    I._solid(cv, ctx, par, TONES["ashlar"][2], 1.0, 0.08, 0.04)
    k = 0.0
    ring = hull.buffer(0.14, join_style=2).exterior
    while k < ring.length:                                             # merlons
        q = ring.interpolate(k)
        if g.contains(q):
            I._solid(cv, ctx, box(q.x - 0.13, q.y - 0.13, q.x + 0.13, q.y + 0.13), TONES["ashlar"][0], 0.7, 0.04, 0.03)
        k += 0.5


def _canal(cv, ctx, g, spec, rng):
    g = O.fix(g.intersection(OUT))
    x0, y0, x1, y1 = g.bounds
    ST.fill(cv, ctx, g, WATER)
    for d, a in ((0.25, 0.35), (0.5, 0.35), (0.8, 0.3)):
        ST.fill(cv, ctx, g.buffer(-d), WATER_DEEP, a)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0, 0.3))), H("#23424b"), 0.45)          # shade of the quay wall
    V._strokes(cv, ctx, g.buffer(-0.12), rng, 2.2, (0.3, 1.1), 0.025, WHITE, 0.9, 0.42)
    V._strokes(cv, ctx, g.buffer(-0.12), rng, 1.2, (0.3, 0.9), 0.025, H("#1f4a58"), 0.8, 0.45)
    wall = O.fix(g.intersection(box(x0, y0, x1, y0 + 0.14)))
    A.courses(cv, ctx, wall, rng, 0.14, 0.45, TONES["granite"], JOINT_DARK, "x", 0.7)
    A.weeds(cv, ctx, O.fix(g.intersection(box(x0, y0 + 0.12, x1, y0 + 0.2))), rng, 14, H("#4d7a4a"), (0.03, 0.08))
    N.stroke_geom(cv, ctx, g, C["water_line"], 1.2)


def f_canal_bridge(cv, ctx, f, rng):
    """Low stone bridge with parapets; it runs north-south unless `along: ew`."""
    c0, r0, c1, r1 = region(f["rect"])
    x0, y0, x1, y1 = c0, r0, c1 + 1, r1 + 1
    ns = f.get("along", "ns") == "ns"
    deck = box(x0, y0 - 0.12, x1, y1) if ns else box(x0 - 0.12, y0, x1 + 0.12, y1)
    ST.soft_shadow(cv, ctx, deck, 0.3, 0.2, 0.2, 0.5, 5)
    for k in (0.3, 0.7):                                               # cutwaters of the two piers
        for s in (0, 1):
            if ns:
                x, y = (x0, x1)[s], y0 + k * (y1 - y0)
                q = Polygon([(x, y - 0.18), (x + (0.24 if s else -0.24), y), (x, y + 0.18)])
                I._solid(cv, ctx, q, TONES["granite"][0], 0.8, 0.05, 0.02)
    A.courses(cv, ctx, deck, rng, 0.24, 0.42, TONES["market"], JOINT_DARK, "x" if ns else "y", 0.6)
    mid = (y0 + y1) / 2 if ns else (x0 + x1) / 2
    for d, a in ((0.7, 0.14), (0.4, 0.14)):                            # humped deck: lighter at the crown
        ST.fill(cv, ctx, O.fix((box(x0, mid - d, x1, mid + d) if ns else box(mid - d, y0, mid + d, y1)).intersection(deck)), WHITE, a)
    for s in (0, 1):
        par = (box(x0, y0 - 0.12, x0 + 0.17, y1) if not s else box(x1 - 0.17, y0 - 0.12, x1, y1)) if ns else \
            (box(x0 - 0.12, y0, x1 + 0.12, y0 + 0.17) if not s else box(x0 - 0.12, y1 - 0.17, x1 + 0.12, y1))
        I._solid(cv, ctx, par, TONES["ashlar"][2], 1.0, 0.07, 0.035)
        px, py = par.centroid.x, par.centroid.y
        for e in ((px, y0 + 0.02), (px, y1 - 0.12)) if ns else ((x0 + 0.02, py), (x1 - 0.02, py)):
            I._solid(cv, ctx, box(e[0] - 0.14, e[1] - 0.14, e[0] + 0.14, e[1] + 0.14), TONES["ashlar"][0], 0.9, 0.06, 0.03)
            I._solid(cv, ctx, Point(*e).buffer(0.075), TONES["ashlar"][2], 0.6, 0.02, 0.015)


# ------------------------------------------------------------ props
def _p_lamp(cv, c, rng, rot):
    """Iron street lamp on a stone foot."""
    ST.glow(cv, c, 0, 0, 0.6, H("#ffd873"), 0.32, 5)
    I._solid(cv, c, box(-0.13, -0.13, 0.13, 0.13), TONES["granite"][2], 0.8, 0.05, 0.02)
    A.segs(cv, c, [[(-0.17, 0), (0.17, 0)], [(0, -0.17), (0, 0.17)]], IRON, 2.4)
    I._solid(cv, c, Polygon(A._star(0, 0, 0.115, 6, 0.87)), H("#ffe9a0"), 1.2, 0.02, 0.015)
    A.dots(cv, c, [(0, 0)], 0.03, IRON)


def _p_statue(cv, c, rng, rot, r=0.36, color=None):
    I._solid(cv, c, Point(0, 0).buffer(r), TONES["granite"][0], 1.0, 0.07, 0.03)
    I._solid(cv, c, turn(box(-r * 0.62, -r * 0.62, r * 0.62, r * 0.62), rot), TONES["ashlar"][2], 0.9, 0.05, 0.03)
    A.figure(cv, c, 0, 0, r * 0.44, color or A.BRONZE, rot)


def _p_booth(cv, c, rng, rot, w=1.6, color=None, open=False):
    """Market booth: trestle with wares, half under a striped awning."""
    a = color or rng.choice(CLOTH)
    I._solid(cv, c, turn(box(-w / 2 + 0.06, -0.08, w / 2 - 0.06, 0.4), rot), WOODS[2], 0.9, 0.08, 0.02)
    n = 3
    for k in range(n):
        u0 = -w / 2 + 0.12 + k * (w - 0.24) / n
        A.goods(cv, c, u0, 0.14, u0 + (w - 0.24) / n - 0.04, 0.37, rng, rot, [rng.choice([H("#c0452f"), H("#e0a63f"), H("#7f9f4a"), H("#8a5a3a"), H("#e6d7b0"), H("#7d5689"), H("#d9793f")])], 0.045)
    cv.saveState()
    A.awning(cv, _shift(c, 0, -0.16, rot), w, 0.52, rot, a)
    cv.restoreState()
    for x in (-w / 2, w / 2):
        I._solid(cv, c, turn(Point(x, 0.38).buffer(0.045), rot), WOODS[3], 0.6, 0.03, 0.01)


def _shift(c, dx, dy, rot=0.0):
    """Drawing frame moved by (dx, dy) in the turned frame of a prop."""
    a = math.radians(rot)
    ox, oy = dx * math.cos(a) - dy * math.sin(a), dx * math.sin(a) + dy * math.cos(a)

    class At:
        s = c.s

        def P(self, gx, gy):
            return c.P(gx + ox, gy + oy)
    return At()


def _p_topiary(cv, c, rng, rot, shape="ball", r=0.26, tub=True):
    if tub:
        I._solid(cv, c, turn(box(-r * 0.95, -r * 0.95, r * 0.95, r * 0.95), rot), TONES["ashlar"][0], 0.9, 0.06, 0.03)
    if shape == "spiral":
        for k, q in enumerate((1.0, 0.74, 0.48, 0.24)):
            I._solid(cv, c, Point(0.02 * k, 0.02 * k).buffer(r * q * 0.92), HEDGE_LIGHT if k % 2 else HEDGE, 0.7, 0.06 if k == 0 else 0.02, 0.025)
        return
    I._solid(cv, c, Point(0, 0).buffer(r * 0.9), HEDGE, 0.8, 0.09, 0.03)
    ST.fill(cv, c, Point(-0.05, -0.05).buffer(r * 0.55), HEDGE_LIGHT, 0.8)
    A.dots(cv, c, W._points_in(Point(0, 0).buffer(r * 0.8), 26, rng), 0.014, H("#36592a"))


def _p_urn(cv, c, rng, rot, color=None):
    A.pot(cv, c, 0, 0, 0.21, TONES["ashlar"][2], color or rng.choice(BLOOMS), rng)


def _p_carriage(cv, c, rng, rot, color=None, team=2):
    """Coach drawn by horses, front towards +x."""
    a = color or H("#7c2f35")
    for x in (-0.5, 0.12):                                             # axles and wheels
        N.polyline(cv, c, list(turn(LineString([(x, -0.36), (x, 0.36)]), rot).coords), H("#4a3a2c"), 2.6)
        for y in (-0.38, 0.38):
            I._solid(cv, c, turn(box(x - 0.21, y - 0.035, x + 0.21, y + 0.035), rot), H("#c79e4c"), 0.7, 0.05, 0.01)
    I._solid(cv, c, turn(box(-0.72, -0.29, 0.22, 0.29).buffer(0.05), rot), a, 1.0, 0.12, 0.04)
    I._solid(cv, c, turn(box(-0.6, -0.2, 0.06, 0.2), rot), H("#93444a"), 0.7, 0, 0.03)
    I._flat(cv, c, turn(box(-0.3, -0.06, -0.18, 0.06), rot), H("#d9b04c"), 0.5)
    I._solid(cv, c, turn(box(0.26, -0.22, 0.42, 0.22), rot), WOODS[1], 0.8, 0.05, 0.02)
    N.polyline(cv, c, list(turn(LineString([(0.42, 0), (1.5, 0)]), rot).coords), H("#5d4630"), 2.2)
    for i in range(team):
        y = (-0.17, 0.17)[i] if team == 2 else 0.0
        coat = rng.choice([H("#8a5a3a"), H("#6e4630"), H("#e9e2d4"), H("#a77a50")])
        body = O.union([scale(Point(0.98, y).buffer(0.13), 2.3, 0.92), LineString([(1.22, y), (1.44, y)]).buffer(0.06), scale(Point(1.52, y).buffer(0.065), 1.6, 0.9)])
        I._solid(cv, c, turn(O.fix(body), rot), coat, 0.8, 0.08, 0.02)
        N.polyline(cv, c, list(turn(LineString([(1.2, y), (1.46, y)]), rot).coords), H("#33261c"), 1.6)
        N.polyline(cv, c, list(turn(LineString([(0.7, y), (0.58, y + 0.03)]), rot).coords), H("#33261c"), 1.8)
        N.polyline(cv, c, list(turn(LineString([(1.12, y - 0.12), (1.12, y + 0.12)]), rot).coords), H("#4a2f22"), 1.6)


def _p_banner(cv, c, rng, rot, color=None, length=0.85):
    """Pole with a long royal pennant blowing to the east."""
    a = color or H("#31538a")
    pts = [(length * t / 10, 0.09 * math.sin(3.6 * t / 10 + 0.4) * t / 10) for t in range(11)]
    w = [0.17 * (1 - 0.6 * t / 10) for t in range(11)]
    flag = O.fix(Polygon([(x, y - v) for (x, y), v in zip(pts, w)] + [(length * 0.84, pts[-1][1])] + [(x, y + v) for (x, y), v in reversed(list(zip(pts, w)))]))
    ST.soft_shadow(cv, c, turn(flag, rot), 0.12, 0.17, 0.1, 0.35, 3)
    I._flat(cv, c, turn(flag, rot), a, 0.8)
    ST.fill(cv, c, turn(O.fix(flag.intersection(LineString(pts).buffer(0.045))), rot), H("#e3bd58"))
    I._solid(cv, c, Point(0, 0).buffer(0.075), H("#d9b04c"), 0.8, 0.06, 0.02)


def _p_barge(cv, c, rng, rot, length=2.6, load=True):
    """Flat canal boat, bow towards +x."""
    L = length / 2
    hull = Polygon([(-L, -0.26), (-L * 0.9, -0.33), (L * 0.62, -0.33), (L, -0.06), (L, 0.06), (L * 0.62, 0.33), (-L * 0.9, 0.33), (-L, 0.26)])
    ST.fill(cv, c, turn(hull.buffer(0.07), rot), WHITE, 0.3)
    I._solid(cv, c, turn(hull, rot), H("#7a5636"), 1.1, 0.08, 0.03)
    inner = scale(hull, 0.9, 0.74)
    I._flat(cv, c, turn(inner, rot), H("#a9845a"), 0.7)
    A.segs(cv, c, A.lines_turn(rot, *[[(x, -0.23), (x, 0.23)] for x in [-L * 0.85 + 0.16 * k for k in range(int(L * 1.5 / 0.16))]]), H("#6e4b2a"), 0.6, 0.8)
    if load:
        for k in range(4):
            x = -L * 0.72 + k * 0.33
            I._solid(cv, c, turn(box(x, -0.18, x + 0.26, rng.uniform(0.02, 0.2)), rot), rng.choice([H("#c9a873"), H("#8a6a4c"), H("#d8c79c"), H("#4d6f8a")]), 0.7, 0.04, 0.025)
    N.polyline(cv, c, list(turn(LineString([(-L * 0.6, 0.27), (L * 0.75, 0.2)]), rot).coords), H("#d9c39a"), 1.8)


def _p_well(cv, c, rng, rot, r=0.36):
    I._solid(cv, c, Point(0, 0).buffer(r), TONES["ashlar"][2], 1.0, 0.09, 0.03)
    for k in range(12):
        a = 6.283 * k / 12
        N.polyline(cv, c, [(q * r * math.cos(a), q * r * math.sin(a)) for q in (0.66, 1.0)], JOINT_DARK, 0.7)
    I._flat(cv, c, Point(0, 0).buffer(r * 0.66), H("#2c4d59"), 0.8)
    ST.fill(cv, c, Point(-0.05, -0.05).buffer(r * 0.3), H("#7fb0bb"), 0.6)
    I._solid(cv, c, turn(box(-r * 1.1, -0.04, r * 1.1, 0.04), rot), WOODS[1], 0.7, 0.05, 0.01)
    I._solid(cv, c, turn(Point(0.02, 0).buffer(0.08), rot), WOODS[0], 0.7, 0.03, 0.01)


def _p_sundial(cv, c, rng, rot):
    I._solid(cv, c, Point(0, 0).buffer(0.3), TONES["ashlar"][2], 0.9, 0.07, 0.03)
    I._solid(cv, c, Point(0, 0).buffer(0.2), H("#c9a24e"), 0.7, 0.03, 0.02)
    A.segs(cv, c, [[(0.13 * math.cos(6.283 * k / 12), 0.13 * math.sin(6.283 * k / 12)), (0.18 * math.cos(6.283 * k / 12), 0.18 * math.sin(6.283 * k / 12))] for k in range(12)], INK, 0.8)
    I._solid(cv, c, turn(Polygon([(-0.02, 0.1), (0.02, 0.1), (0.0, -0.13)]), rot), H("#6b5a2c"), 0.6, 0.05, 0.005)


def _p_pigeons(cv, c, rng, rot, n=7):
    for _ in range(n):
        x, y, a = rng.uniform(-0.42, 0.42), rng.uniform(-0.38, 0.38), rng.uniform(0, 360)
        col = rng.choice([H("#8b929c"), H("#a4abb3"), H("#e8e6e0"), H("#6f7681")])
        b = O.union([scale(Point(0, 0).buffer(0.05), 1.5, 0.85), Point(0.085, 0).buffer(0.027), Polygon([(-0.06, -0.02), (-0.13, -0.03), (-0.13, 0.03), (-0.06, 0.02)])])
        I._solid(cv, c, translate(turn(O.fix(b), a), x, y), col, 0.4, 0.025, 0.008)


def _p_bollards(cv, c, rng, rot, length=1.6, n=3, chain=True):
    pts = [(-length / 2 + length * k / (n - 1), 0) for k in range(n)]
    if chain:
        for a, b in zip(pts, pts[1:]):
            q = turn(LineString([a, ((a[0] + b[0]) / 2, 0.07), b]), rot)
            N.polyline(cv, c, list(q.coords), IRON, 1.6)
    for p in pts:
        I._solid(cv, c, turn(Point(*p).buffer(0.08), rot), H("#6c6a68"), 0.8, 0.05, 0.02)


def _p_bookstall(cv, c, rng, rot):
    I._solid(cv, c, turn(box(-0.55, -0.24, 0.55, 0.24), rot), WOODS[1], 0.9, 0.09, 0.02)
    for y in (-0.12, 0.12):
        x = -0.5
        while x < 0.46:
            w = rng.uniform(0.035, 0.07)
            I._flat(cv, c, turn(box(x, y - 0.09, x + w, y + 0.09 * rng.uniform(0.6, 1)), rot), rng.choice(CLOTH + [H("#d9c7a0")]), 0.35)
            x += w + 0.008
    I._solid(cv, c, turn(box(0.62, -0.1, 0.8, 0.1), rot), WOODS[3], 0.7, 0.05, 0.02)


def _p_stage(cv, c, rng, rot, w=1.7, h=0.9):
    """Players' open-air platform with a painted cloth."""
    I._solid(cv, c, turn(box(-w / 2, -h / 2, w / 2, h / 2), rot), WOODS[2], 1.0, 0.14, 0.03)
    A.segs(cv, c, A.lines_turn(rot, *[[(-w / 2 + 0.15 * k, -h / 2), (-w / 2 + 0.15 * k, h / 2)] for k in range(1, int(w / 0.15))]), H("#7a5636"), 0.6, 0.7)
    cloth = Polygon([(-w / 2, -h / 2 - 0.05)] + [(-w / 2 + w * k / 12, -h / 2 + 0.16 + 0.04 * (-1) ** k) for k in range(13)] + [(w / 2, -h / 2 - 0.05)])
    I._solid(cv, c, turn(O.fix(cloth), rot), H("#a93f3a"), 0.8, 0.07, 0.03)
    I._solid(cv, c, turn(box(-0.5, 0.02, -0.24, 0.2), rot), WOODS[1], 0.7, 0.05, 0.02)
    I._solid(cv, c, turn(Point(0.45, 0.1).buffer(0.1), rot), H("#d9b04c"), 0.7, 0.05, 0.02)


def _p_drain(cv, c, rng, rot):
    I._flat(cv, c, Point(0, 0).buffer(0.17), IRON, 0.9)
    A.segs(cv, c, [[(-0.13, y), (0.13, y)] for y in (-0.08, -0.03, 0.02, 0.07)], H("#1f1f22"), 1.6)


RENDERS = {"flagstones": _flagstones, "avenue": _avenue, "setts": _setts, "lawn": _lawn, "glacis": _glacis, "ward_cliff": _ward_cliff,
           "canal": _canal, "quay": _quay, "parterre": _parterre, "box_hedge": _box_hedge, "gravel_walk": _gravel_walk}
LOWINK = {"ward_cliff": "cross", "canal": "waves2", "parterre": "dots", "box_hedge": "cross", "setts": "dots"}
FEATURES = {"canal_bridge": f_canal_bridge}
PROPS = {"street_lamp": _p_lamp, "city_statue": _p_statue, "market_booth": _p_booth, "topiary": _p_topiary, "flower_urn": _p_urn,
         "carriage": _p_carriage, "royal_banner": _p_banner, "barge": _p_barge, "stone_well": _p_well, "sundial": _p_sundial,
         "pigeons": _p_pigeons, "bollards": _p_bollards, "book_stall": _p_bookstall, "street_stage": _p_stage, "drain": _p_drain}
LEGEND = [("render", "avenue", "Avenues and squares: open ground, no cover", TONES["ashlar"][0], TONES["ashlar"][2]),
          ("render", "setts", "Cobbled lane: normal ground", TONES["warm_setts"][0], None),
          ("render", "lawn", "Lawn: normal ground", GRASS, None),
          ("render", "parterre", "Flower bed with box edging: difficult terrain", HEDGE, H("#e2d6b6")),
          ("render", "ward_cliff", "Cliff and parapet of the castle ward: blocks movement", H("#9b9284"), H("#6d675e")),
          ("feature", "canal_bridge", "Canal bridge: normal ground", TONES["market"][0], TONES["ashlar"][2]),
          ("prop", "street_lamp", "Street lamp (lit on layer 07)", TONES["granite"][2], H("#ffe9a0"))]
