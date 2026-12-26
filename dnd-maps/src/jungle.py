"""Ground, plants and stonework of the Jungle Temple City map (#1634). Buildings come from the finished models.

Terrain renders: jungle_floor, plaza (`edge: true` raised rim), causeway, terrace (raised stone platform), thicket, pool, milpa,
ruin_terrace, village_earth.
Layer 03 features: ceiba, stela (`at`), vines (`track`). `trees: {crowns: jungle}` draws the woods as mixed jungle crowns.
Dressing props: PROPS at the end of the file."""
import math

from shapely.affinity import rotate, scale, translate
from shapely.geometry import LineString, Point, Polygon, box

import artkit as A
import infernal as I
import natural as N
import villages as V
import wild as W
from artkit import H, INK, TONES, WHITE, WOODS, turn
from maplib import organic as O
from maplib import style as ST

LIME, LIME_DARK, LIME_JOINT = TONES["limestone"], H("#a79d84"), H("#93896f")
LEAF = [H("#4d8038"), H("#3f6e33"), H("#639846"), H("#7fae52")]
LITTER = [H("#a67c45"), H("#8a6235"), H("#c19a5b"), H("#6f8a3a"), H("#b5863f")]
RED, TEAL, OCHER = H("#b8513a"), H("#3f9384"), H("#d9a63f")
SOIL = H("#a9814f")
OUT = box(-0.6, -0.6, 46.6, 34.6)


# ------------------------------------------------------------ ground
def _jungle_floor(cv, ctx, g, spec, rng):
    """Leaf litter, roots and small ferns over the base ground."""
    V._mottle(cv, ctx, g, rng, 0.5, [H("#5f7a35"), H("#a3b15c"), H("#8b6d3f")], (0.5, 1.6), 0.2)
    by = {}
    for x, y in W._points_in(g, g.area * 5, rng):
        by.setdefault(rng.randrange(len(LITTER)), []).append(A.leaf(x, y, rng.uniform(0, 6.28), rng.uniform(0.06, 0.13), 0.022, 3))
    for k, q in by.items():
        A.polys(cv, ctx, q, LITTER[k], 0.8)
    ferns = []
    for x, y in W._points_in(g, g.area * 0.35, rng):
        ferns += _fern(x, y, rng.uniform(0.16, 0.28), rng)
    A.segs(cv, ctx, ferns, H("#3f6e33"), 0.8, 0.85)


def _fern(x, y, r, rng):
    out = []
    a0 = rng.uniform(0, 6.28)
    for k in range(6):
        a = a0 + 1.047 * k + rng.uniform(-0.2, 0.2)
        L = r * rng.uniform(0.8, 1.15)
        out.append([(x, y), (x + L * math.cos(a), y + L * math.sin(a))])
        for t in (0.35, 0.55, 0.75, 0.92):
            px, py = x + L * t * math.cos(a), y + L * t * math.sin(a)
            m = L * 0.32 * (1.15 - t)
            for s in (1, -1):
                out.append([(px, py), (px + m * math.cos(a + s * 0.95), py + m * math.sin(a + s * 0.95))])
    return out


def _village_earth(cv, ctx, g, spec, rng):
    """Swept earth between the houses."""
    W._feather(cv, ctx, g, H("#c79f68"), None, 0.3, 5, 0.75)
    ST.fill(cv, ctx, g, H("#cda874"), 0.75)
    V._mottle(cv, ctx, g, rng, 0.9, [H("#a47c49"), H("#e3c897")], (0.4, 1.3), 0.17)
    A.dots(cv, ctx, W._points_in(g, g.area * 7, rng), 0.017, H("#96713f"), 0.7)
    for x, y in W._points_in(g, g.area * 1.0, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.02, 0.05), rng, rng.choice([H("#bda37a"), H("#e6d7b4")]), hi=False)
    A.weeds(cv, ctx, g, rng, 0.7, LEAF[2])


# ------------------------------------------------------------ limestone
def _worn(cv, ctx, g, rng, step, weeds=1.0):
    A.slabs(cv, ctx, g, rng, step, LIME, LIME_JOINT, 0.028)
    V._mottle(cv, ctx, g, rng, 0.6, [H("#8d8a6a"), WHITE, H("#b58f63")], (0.4, 1.2), 0.16)
    for x, y in W._points_in(g, g.area * 0.3, rng):
        N.polyline(cv, ctx, V._crack((x, y), rng.uniform(0, 6.28), rng.uniform(0.3, 0.9), rng, 0.14), H("#7d745c"), 0.6, 0.8)
    A.weeds(cv, ctx, g, rng, 1.3 * weeds, LEAF[2])
    A.dots(cv, ctx, W._points_in(g, g.area * 0.9 * weeds, rng), 0.05, H("#8fa858"), 0.5)


def _plaza(cv, ctx, g, spec, rng):
    """Raised plaza of worn lime plaster and slabs with a faded red border."""
    g = O.fix(g.intersection(OUT))
    ST.soft_shadow(cv, ctx, g, 0.18, 0.24, 0.2, 0.45, 5)
    for k, (d, col) in enumerate(((0.0, LIME_DARK), (0.12, LIME[1]))):   # two risers of the edge
        q = O.fix(g.buffer(-d, join_style=2))
        ST.fill(cv, ctx, q, col)
        N.stroke_geom(cv, ctx, q, INK, 1.1 if k == 0 else 0.7)
    top = O.fix(g.buffer(-0.24, join_style=2))
    _worn(cv, ctx, top, rng, float(spec.get("slab", 0.72)))
    N.stroke_geom(cv, ctx, top, INK, 0.8)
    band = O.fix(top.buffer(-0.16, join_style=2).difference(top.buffer(-0.36, join_style=2)))
    ST.fill(cv, ctx, band, RED, 0.34)
    for x, y in W._points_in(band, band.area * 7, rng):                # worn gaps in the paint
        ST.fill(cv, ctx, O.fix(O.poly_outline(O.blob_points((x, y), (0.16, 0.11), rng, 7, 0.3)).intersection(band)), LIME[0], 0.75)


def _causeway(cv, ctx, g, spec, rng):
    """White road on a low embankment, with curb stones."""
    g = O.fix(g.intersection(OUT))
    ST.soft_shadow(cv, ctx, g, 0.12, 0.16, 0.2, 0.4, 4)
    ST.fill(cv, ctx, g, H("#efe8d6"))
    V._mottle(cv, ctx, g, rng, 1.0, [H("#c9bd9c"), WHITE, H("#a9a77e")], (0.3, 1.1), 0.24)
    for x, y in W._points_in(g, g.area * 0.7, rng):
        N.polyline(cv, ctx, V._crack((x, y), rng.uniform(0, 6.28), rng.uniform(0.3, 1.0), rng, 0.14), H("#a3987b"), 0.6, 0.8)
    A.dots(cv, ctx, W._points_in(g, g.area * 9, rng), 0.018, H("#b8ac8b"), 0.8)
    inner = O.fix(g.buffer(-0.24, join_style=2))
    for p in I._voronoi(O.fix(g.difference(inner)), 0.36, rng, 0.03):
        I._solid(cv, ctx, p, rng.choice(LIME), 0.5, 0, 0.025)
    A.weeds(cv, ctx, O.fix(g.difference(g.buffer(-0.35))), rng, 4, LEAF[2])
    N.stroke_geom(cv, ctx, g, INK, 0.9)


def _terrace(cv, ctx, g, spec, rng):
    """Stone platform in receding courses; its top is open ground."""
    g = O.fix(g.intersection(OUT))
    n = int(spec.get("courses", 3))
    w = float(spec.get("tread", 0.17))
    ST.soft_shadow(cv, ctx, g, 0.32, 0.42, 0.25, 0.5, 6)
    for k in range(n):
        q = O.fix(g.buffer(-w * k, join_style=2))
        nx = O.fix(g.buffer(-w * (k + 1), join_style=2))
        ring = O.fix(q.difference(nx))
        A.courses(cv, ctx, ring, rng, w, 0.42, [LIME[0], LIME[1], LIME[3]], LIME_JOINT, "x", 0.5)
        ST.fill(cv, ctx, O.fix(ring.difference(translate(q, -w, -w))), ST.SHADOW, 0.32)
        ST.fill(cv, ctx, O.fix(ring.difference(translate(q, w, w))), WHITE, 0.35)
        N.stroke_geom(cv, ctx, q, INK, 1.0)
    top = O.fix(g.buffer(-w * n, join_style=2))
    _worn(cv, ctx, top, rng, 0.62, 0.7)
    N.stroke_geom(cv, ctx, top, INK, 0.9)


def _ruin_terrace(cv, ctx, g, spec, rng):
    """Fallen retaining wall: tumbled blocks under moss and creepers."""
    ST.fill(cv, ctx, O.fix(g.buffer(0.1)), H("#5d6b38"), 0.5)
    cells = list(I._voronoi(g, 0.4, rng, 0.05))
    for p in cells:
        if rng.random() < 0.2:
            continue
        q = translate(rotate(p, rng.uniform(-10, 10)), rng.uniform(-0.04, 0.04), rng.uniform(-0.04, 0.04))
        I._solid(cv, ctx, O.fix(q), rng.choice([H("#b9b094"), H("#a69d82"), H("#c8c0a6"), H("#958d73")]), 0.8, 0.06, 0.035)
        if rng.random() < 0.45:
            ST.fill(cv, ctx, O.fix(scale(q, 0.6, 0.6).intersection(q)), rng.choice([H("#7f9a45"), H("#6b8a3c")]), 0.8)
    A.polys(cv, ctx, [A.leaf(x, y, rng.uniform(0, 6.28), 0.15, 0.045) for x, y in W._points_in(g, g.area * 5, rng)], LEAF[2])
    A.segs(cv, ctx, sum([_fern(x, y, 0.2, rng) for x, y in W._points_in(g, g.area * 0.8, rng)], []), LEAF[1], 0.8)


# ------------------------------------------------------------ plants
def _broad(cv, ctx, x, y, r, rng, tone=None, n=None):
    """Broad-leaved plant with midribs."""
    col = tone or rng.choice(LEAF)
    lv = A.rosette_leaves(x, y, r, n or rng.randint(6, 8), r * 0.23, rng, vary=0.2)
    A.polys(cv, ctx, [[(a + 0.06, b + 0.08) for a, b in q] for q in lv], ST.SHADOW, 0.35)
    for q in lv:
        g = O.fix(Polygon(q))
        ST.fill(cv, ctx, g, col)
        N.stroke_geom(cv, ctx, g, H("#22401f"), 0.45, 0.9)
    A.segs(cv, ctx, [[q[0], q[len(q) // 2]] for q in lv], H("#b7d38a"), 0.6, 0.8)


def _thicket(cv, ctx, g, spec, rng):
    """Understory: broad leaves, ferns and creepers packed tight."""
    W._feather(cv, ctx, g, H("#4d6f31"), None, 0.35, 5, 0.7)
    ST.fill(cv, ctx, g, H("#587c37"), 0.6)
    A.segs(cv, ctx, sum([_fern(x, y, rng.uniform(0.2, 0.34), rng) for x, y in W._points_in(g, g.area * 1.3, rng)], []), H("#9dc062"), 0.8, 0.8)
    by, ribs, shade = {k: [] for k in range(4)}, [], []
    for x, y in W._points_in(O.fix(g.buffer(0.1)), g.area * 2.5, rng):
        r = rng.uniform(0.2, 0.42)
        lv = A.rosette_leaves(x, y, r, rng.randint(5, 8), r * 0.22, rng, vary=0.2)
        by[rng.randrange(4)] += lv
        shade += [[(a + 0.05, b + 0.07) for a, b in q] for q in lv]
        ribs += [[q[0], q[len(q) // 2]] for q in lv]
    A.polys(cv, ctx, shade, H("#1f351a"), 0.4)
    for k in range(4):
        A.polys(cv, ctx, by[k], LEAF[k])
        A.segs(cv, ctx, [q + [q[0]] for q in by[k]], H("#22401f"), 0.4, 0.8)
    A.segs(cv, ctx, ribs, H("#b7d38a"), 0.45, 0.6)
    for x, y in W._points_in(g, g.area * 0.35, rng):                   # blossoms
        A.polys(cv, ctx, A.rosette_leaves(x, y, 0.09, 5, 0.028, rng), rng.choice([H("#e0556a"), H("#f2b13f"), H("#c77fc4"), H("#f6efe2")]))
        A.dots(cv, ctx, [(x, y)], 0.018, H("#f2d36b"))


def _pool(cv, ctx, g, spec, rng):
    """Still forest pool: muddy rim, clear shallows, lily pads and fallen leaves on dark water."""
    W._feather(cv, ctx, g, H("#7a6a3c"), None, 0.3, 5, 0.7)
    ST.fill(cv, ctx, g, H("#8fb7a0"))
    for d, a in ((0.16, 0.3), (0.38, 0.35), (0.66, 0.4), (1.0, 0.4)):
        ST.fill(cv, ctx, g.buffer(-d), H("#2f6a63"), a)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.1, 0.13))), H("#1d3a34"), 0.35)
    V._strokes(cv, ctx, g.buffer(-0.2), rng, 1.5, (0.3, 0.7), 0.02, WHITE, 0.8, 0.45)
    A.polys(cv, ctx, [A.leaf(x, y, rng.uniform(0, 6.28), 0.09, 0.03, 3) for x, y in W._points_in(g, g.area * 2.5, rng)], LITTER[2], 0.9)
    for x, y in W._points_in(g.buffer(-0.25), g.area * 2.2, rng):
        r, a = rng.uniform(0.1, 0.2), rng.uniform(0, 6.28)
        pad = O.fix(Polygon([(x, y)] + [(x + r * math.cos(a + 0.3 + 5.68 * t / 12), y + r * 0.9 * math.sin(a + 0.3 + 5.68 * t / 12)) for t in range(13)]))
        ST.fill(cv, ctx, translate(pad, 0.03, 0.04), ST.SHADOW, 0.3)
        I._flat(cv, ctx, pad, rng.choice(LEAF[1:]), 0.5)
        if rng.random() < 0.25:
            A.polys(cv, ctx, A.rosette_leaves(x, y, 0.09, 7, 0.026, rng), H("#f6e3ec"))
            A.dots(cv, ctx, [(x, y)], 0.022, H("#e8c04e"))
    for p in O.polygons(g):
        for x, y in O.densify(list(p.exterior.coords), 0.42, False):
            if rng.random() < 0.6:
                W._pebble(cv, ctx, x + rng.uniform(-0.05, 0.05), y + rng.uniform(-0.05, 0.05), rng.uniform(0.05, 0.12), rng, rng.choice(TONES["granite"]))


def _milpa(cv, ctx, g, spec, rng):
    """Maize hills with beans and squash between them."""
    W._feather(cv, ctx, g, SOIL, None, 0.18, 4, 0.8)
    ST.fill(cv, ctx, g, SOIL)
    V._mottle(cv, ctx, g, rng, 1.0, [H("#8a653a"), H("#c69d66")], (0.3, 0.9), 0.25)
    x0, y0, x1, y1 = g.bounds
    inner = g.buffer(-0.22)
    hills = []
    j = 0
    y = y0 + 0.35
    while y < y1:
        x = x0 + 0.35 + (0.27 if j % 2 else 0)
        while x < x1:
            if inner.contains(Point(x, y)):
                hills.append((x + rng.uniform(-0.05, 0.05), y + rng.uniform(-0.05, 0.05)))
            x += 0.55
        y, j = y + 0.48, j + 1
    A.dots(cv, ctx, hills, 0.21, H("#8a653a"), 0.6)
    squash = []
    for x, y in hills:
        for _ in range(3):
            a = rng.uniform(0, 6.28)
            squash.append((x + 0.24 * math.cos(a), y + 0.22 * math.sin(a)))
    A.dots(cv, ctx, squash, 0.075, H("#5c8a3c"))
    A.dots(cv, ctx, squash[::6], 0.05, H("#dc8a34"))
    for x, y in hills:
        lv = A.rosette_leaves(x, y, rng.uniform(0.24, 0.31), 7, 0.036, rng, vary=0.2)
        A.polys(cv, ctx, [[(a + 0.05, b + 0.07) for a, b in q] for q in lv], ST.SHADOW, 0.3)
        A.polys(cv, ctx, lv, rng.choice([H("#7fae48"), H("#93bf57"), H("#6d9c3f")]))
        A.segs(cv, ctx, [[q[0], q[len(q) // 2]] for q in lv], H("#d6e29a"), 0.5, 0.8)
    A.dots(cv, ctx, hills, 0.045, H("#e6cf7a"))


def _crown(cv, ctx, x, y, r, rng, lowink=False):
    """One crown of the mixed jungle woods."""
    if lowink:
        return ST.crown(cv, ctx, x, y, r, rng, lowink=True)
    k = rng.random()
    if k < 0.2 and r < 1.3:
        return V._palm(cv, ctx, x, y, r * 1.05, rng, False)
    if k < 0.35:                                                        # umbrella crown in clumps with gaps
        n = rng.randint(5, 7)
        a0 = rng.uniform(0, 6.28)
        A.segs(cv, ctx, [[(x, y), (x + r * 0.7 * math.cos(a0 + 6.283 * i / n), y + r * 0.7 * math.sin(a0 + 6.283 * i / n))] for i in range(n)], H("#6b5138"), 3.4 * r)
        for i in range(n + 1):
            d = 0.0 if i == n else r * 0.6
            ST.crown(cv, ctx, x + d * math.cos(a0 + 6.283 * i / n), y + d * math.sin(a0 + 6.283 * i / n), r * 0.42, rng, base=H("#6c9c42"), dark=H("#3f6a2e"), light=H("#a9cb68"), trunk=False)
        return None
    base, dark, light = rng.choice([("#4c8038", "#2f5627", "#83b356"), ("#5a8f41", "#386330", "#95c065"), ("#3f7336", "#294d25", "#6fa24d"), ("#7a9f3f", "#50702c", "#b6cf6c")])
    g = ST.crown(cv, ctx, x, y, r, rng, base=H(base), dark=H(dark), light=H(light))
    if k > 0.86:                                                        # flowering tree
        A.dots(cv, ctx, W._points_in(g.buffer(-0.08), 34 * r * r, rng), 0.036, rng.choice([H("#e8c33f"), H("#c879b5"), H("#e0704e")]))
    return g


# ------------------------------------------------------------ features
def f_ceiba(cv, ctx, f, rng):
    """Giant ceiba: buttress roots under a wide open crown: {type: ceiba, at: [[x, y], ...], radius}."""
    R = float(f.get("radius", 2.0))
    for x, y in f["at"]:
        roots = []
        for k in range(9):
            a = 6.283 * k / 9 + rng.uniform(-0.2, 0.2)
            L = R * rng.uniform(0.5, 0.72)
            pts = [(x + L * t * math.cos(a + 0.35 * t * math.sin(k)), y + L * t * math.sin(a + 0.35 * t * math.sin(k))) for t in (0, 0.33, 0.66, 1)]
            roots.append(O.fix(Polygon([(p[0] - math.sin(a) * w, p[1] + math.cos(a) * w) for p, w in zip(pts, (0.24, 0.13, 0.07, 0.01))] +
                                       [(p[0] + math.sin(a) * w, p[1] - math.cos(a) * w) for p, w in reversed(list(zip(pts, (0.24, 0.13, 0.07, 0.01))))])))
        g = O.fix(O.union(roots + [Point(x, y).buffer(0.42)]))
        I._solid(cv, ctx, g, H("#a99c86"), 1.1, 0.14, 0.05)
        n = 8
        a0 = rng.uniform(0, 6.28)
        clumps = [(x + R * 0.72 * math.cos(a0 + 6.283 * k / n), y + R * 0.72 * math.sin(a0 + 6.283 * k / n), R * rng.uniform(0.27, 0.36)) for k in range(n)]
        for cx, cy, r in clumps:
            ST.soft_shadow(cv, ctx, Point(cx, cy).buffer(r), 0.4, 0.5, 0.3, 0.38, 4)
        A.segs(cv, ctx, [[(x, y), (x + (cx - x) * 0.55, y + (cy - y) * 0.45), (cx, cy)] for cx, cy, _ in clumps], INK, 7.0)
        A.segs(cv, ctx, [[(x, y), (x + (cx - x) * 0.55, y + (cy - y) * 0.45), (cx, cy)] for cx, cy, _ in clumps], H("#b7ab95"), 5.2)
        I._solid(cv, ctx, Point(x, y).buffer(0.3), H("#c2b7a2"), 1.0, 0.06, 0.04)
        for cx, cy, r in sorted(clumps, key=lambda q: q[1]):
            q = ST.crown(cv, ctx, cx, cy, r, rng, base=H("#5f9643"), dark=H("#37632d"), light=H("#a3ca68"), trunk=False)
            polys = [A.leaf(px, py, rng.uniform(0, 6.28), 0.1, 0.028, 3) for px, py in W._points_in(q.buffer(-0.05), 22 * r * r, rng)]
            A.polys(cv, ctx, polys, H("#c3dd8a"), 0.7)
        for cx, cy, r in clumps[::3]:                                   # bromeliads on the branches
            A.polys(cv, ctx, A.rosette_leaves((cx + x) / 2, (cy + y) / 2, 0.13, 7, 0.03, rng), H("#d0503f"))


def f_stela(cv, ctx, f, rng):
    """Carved standing stones: {type: stela, at: [[x, y], ...], rot}."""
    for x, y in f["at"]:
        _stela(cv, ctx, x, y, rng, float(f.get("rot", 0)))


def _stela(cv, c, x, y, rng, rot=0.0):
    t = lambda g: translate(turn(g, rot), x, y)
    I._solid(cv, c, t(box(-0.36, -0.26, 0.36, 0.26)), LIME[1], 0.9, 0.08, 0.03)
    I._solid(cv, c, t(box(-0.27, -0.15, 0.27, 0.13)), LIME[2], 0.9, 0.14, 0.03)
    for k in range(4):
        I._flat(cv, c, t(box(-0.23 + 0.12 * k, -0.1, -0.14 + 0.12 * k, -0.01)), rng.choice([LIME[3], H("#c79f80")]), 0.4)
    A.segs(cv, c, [list(t(LineString([(-0.23, 0.06), (0.23, 0.06)])).coords)], RED, 1.8, 0.8)
    A.dots(cv, c, [(x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.2, 0.22)) for _ in range(5)], 0.035, H("#7f9a45"), 0.8)


def f_vines(cv, ctx, f, rng):
    """Creepers over stone: {type: vines, track: [[x, y], ...]}."""
    line = LineString(O.curve_spine(f["track"]))
    pts = O.displace([(p.x, p.y) for p in (line.interpolate(k / 40, normalized=True) for k in range(41))], rng, 0.1, 0.7, False)
    N.polyline(cv, ctx, pts, H("#2f4d24"), 2.4)
    N.polyline(cv, ctx, pts, H("#6b8a3c"), 1.2)
    lv = []
    for px, py in O.densify(pts, 0.13, False):
        for s in (1, -1):
            lv.append(A.leaf(px, py, rng.uniform(0, 6.28), rng.uniform(0.1, 0.18), 0.045))
    A.polys(cv, ctx, lv, LEAF[2])
    A.segs(cv, ctx, [q + [q[0]] for q in lv], H("#22401f"), 0.4, 0.8)


# ------------------------------------------------------------ props
def _p_broadleaf(cv, c, rng, rot, r=0.42):
    _broad(cv, c, 0, 0, r, rng)


def _p_bromeliad(cv, c, rng, rot, color=None):
    A.polys(cv, c, A.rosette_leaves(0.04, 0.06, 0.32, 11, 0.045, rng), ST.SHADOW, 0.35)
    A.polys(cv, c, A.rosette_leaves(0, 0, 0.32, 11, 0.045, rng), H("#5a8f41"))
    A.polys(cv, c, A.rosette_leaves(0, 0, 0.21, 9, 0.04, rng), H("#8fbb58"))
    A.polys(cv, c, A.rosette_leaves(0, 0, 0.13, 7, 0.035, rng), color or rng.choice([H("#d6453f"), H("#e98a3a"), H("#c9569a")]))


def _p_maize_rack(cv, c, rng, rot):
    for x in (-0.55, 0.55):
        I._solid(cv, c, turn(Point(x, 0).buffer(0.055), rot), WOODS[3], 0.7, 0.05, 0.01)
    for y in (-0.13, 0.13):
        N.polyline(cv, c, list(turn(LineString([(-0.55, y), (0.55, y)]), rot).coords), WOODS[1], 2.2)
        x = -0.48
        while x < 0.48:
            q = scale(Point(x, y + 0.06).buffer(0.05), 0.75, 1.7)
            I._solid(cv, c, turn(q, rot), rng.choice([H("#e6bb45"), H("#efd06a"), H("#b8503a"), H("#5d5a93")]), 0.45, 0.03, 0.01)
            x += 0.1


def _p_canoe(cv, c, rng, rot, length=2.0):
    """Dugout canoe, bow towards +x."""
    L = length / 2
    hull = Polygon([(L * math.cos(6.283 * k / 28), 0.24 * math.sin(6.283 * k / 28) * (1 - 0.25 * abs(math.cos(6.283 * k / 28)))) for k in range(28)])
    ST.fill(cv, c, turn(hull.buffer(0.05), rot), WHITE, 0.25)
    I._solid(cv, c, turn(hull, rot), H("#8a5f3a"), 1.0, 0.08, 0.03)
    I._flat(cv, c, turn(scale(hull, 0.86, 0.66), rot), H("#6b4629"), 0.7)
    for x in (-L * 0.45, L * 0.35):
        I._solid(cv, c, turn(box(x - 0.05, -0.15, x + 0.05, 0.15), rot), WOODS[2], 0.5, 0.02, 0.01)
    I._solid(cv, c, turn(Point(-0.05, 0).buffer(0.1), rot), H("#c9a873"), 0.6, 0.03, 0.02)
    N.polyline(cv, c, list(turn(LineString([(-0.2, 0.1), (0.55, 0.02)]), rot).coords), H("#d9c39a"), 1.8)


def _p_hearth(cv, c, rng, rot):
    """Three-stone hearth with a griddle and cooking pots."""
    A.dots(cv, c, [(rng.gauss(0, 0.13), rng.gauss(0, 0.13)) for _ in range(24)], 0.04, H("#5b524a"), 0.5)
    for k in range(3):
        a = 2.094 * k + 0.4
        I._solid(cv, c, Point(0.2 * math.cos(a), 0.2 * math.sin(a)).buffer(0.085), TONES["granite"][3], 0.7, 0.05, 0.02)
    I._fire(cv, c, 0, 0, 0.17, False)
    for x, y, r in ((0.36, -0.14, 0.1), (0.33, 0.14, 0.085)):
        I._solid(cv, c, Point(x, y).buffer(r), RED, 0.7, 0.05, 0.02)
        I._flat(cv, c, Point(x, y).buffer(r * 0.55), H("#4a3326"), 0.5)


def _p_macaw(cv, c, rng, rot):
    """Scarlet macaw in flight."""
    parts = [(Polygon([(-0.06, 0), (-0.42, -0.06), (-0.42, 0.04)]), H("#c23a2c")), (Polygon([(0.06, -0.03), (-0.02, -0.4), (-0.14, -0.33), (-0.1, -0.03)]), H("#d9432f")),
             (Polygon([(0.06, 0.03), (-0.02, 0.4), (-0.14, 0.33), (-0.1, 0.03)]), H("#d9432f"))]
    ST.fill(cv, c, translate(turn(O.fix(O.union([g for g, _ in parts])), rot), 0.3, 0.38), ST.SHADOW, 0.25)
    for g, col in parts:
        I._flat(cv, c, turn(g, rot), col, 0.6)
    for s in (1, -1):
        ST.fill(cv, c, turn(Polygon([(-0.02, s * 0.2), (-0.02, s * 0.4), (-0.14, s * 0.33), (-0.12, s * 0.18)]), rot), H("#2f6fb0"))
        ST.fill(cv, c, turn(Polygon([(0.03, s * 0.12), (0.0, s * 0.22), (-0.12, s * 0.2), (-0.1, s * 0.11)]), rot), H("#eebf3f"))
    I._solid(cv, c, turn(scale(Point(0, 0).buffer(0.065), 1.8, 0.95), rot), H("#d9432f"), 0.6, 0, 0.01)
    I._flat(cv, c, turn(Point(0.12, 0).buffer(0.05), rot), H("#f4efe2"), 0.5)


def _p_burner(cv, c, rng, rot):
    """Clay incense burner with a thread of smoke."""
    I._solid(cv, c, turn(box(-0.2, -0.2, 0.2, 0.2), rot), LIME[1], 0.8, 0.07, 0.03)
    I._solid(cv, c, Polygon(A._star(0, 0, 0.17, 8, 0.8)), RED, 0.8, 0.05, 0.02)
    I._fire(cv, c, 0, 0, 0.09, False)
    for k in range(5):
        ST.fill(cv, c, Point(0.09 * k + 0.05, -0.1 * k - 0.03).buffer(0.05 + 0.022 * k), WHITE, 0.3 - 0.045 * k)


def _p_brazier(cv, c, rng, rot):
    """Stone fire bowl on a plinth."""
    I._solid(cv, c, turn(box(-0.25, -0.25, 0.25, 0.25), rot), LIME[1], 0.9, 0.09, 0.03)
    I._solid(cv, c, Point(0, 0).buffer(0.2), LIME[3], 0.8, 0.04, 0.03)
    I._fire(cv, c, 0, 0, 0.18, False)


def _p_hammock(cv, c, rng, rot, color=None):
    for x in (-0.75, 0.75):
        I._solid(cv, c, turn(Point(x, 0).buffer(0.065), rot), WOODS[3], 0.7, 0.05, 0.01)
    q = Polygon([(-0.5, 0), (-0.3, -0.19), (0.3, -0.19), (0.5, 0), (0.3, 0.19), (-0.3, 0.19)])
    A.segs(cv, c, A.lines_turn(rot, [(-0.75, 0), (-0.5, 0)], [(0.5, 0), (0.75, 0)]), H("#e6d7b0"), 1.4)
    I._solid(cv, c, turn(q, rot), color or rng.choice([RED, TEAL, OCHER]), 0.8, 0.12, 0.03)
    A.segs(cv, c, A.lines_turn(rot, *[[(-0.42, y * 0.5), (-0.28, y), (0.28, y), (0.42, y * 0.5)] for y in (-0.12, -0.04, 0.04, 0.12)]), H("#f1e6c8"), 1.0, 0.9)


def _p_jaguar(cv, c, rng, rot):
    """Stone jaguar on a base, facing the front."""
    I._solid(cv, c, turn(box(-0.27, -0.4, 0.27, 0.4), rot), LIME[1], 0.9, 0.09, 0.03)
    body = O.union([scale(Point(0, -0.08).buffer(0.15), 0.95, 1.6), Point(0, 0.2).buffer(0.125), Point(-0.09, 0.29).buffer(0.035), Point(0.09, 0.29).buffer(0.035)] +
                   [Point(x, y).buffer(0.055) for x in (-0.14, 0.14) for y in (-0.24, 0.08)])
    I._solid(cv, c, turn(O.fix(body), rot), OCHER, 0.8, 0.07, 0.03)
    A.dots(cv, c, [tuple(turn(Point(rng.uniform(-0.11, 0.11), rng.uniform(-0.28, 0.12)), rot).coords[0]) for _ in range(13)], 0.021, H("#5e3b22"))


def _p_feathers(cv, c, rng, rot):
    """Drying line of colored feathers."""
    N.polyline(cv, c, list(turn(LineString([(-0.6, 0), (0.6, 0)]), rot).coords), H("#8a6a4c"), 1.4)
    for x in (-0.6, 0.6):
        I._solid(cv, c, turn(Point(x, 0).buffer(0.05), rot), WOODS[3], 0.7, 0.05, 0.01)
    for k in range(13):
        q = A.leaf(-0.54 + 0.09 * k, 0, 1.57 + rng.uniform(-0.12, 0.12), rng.uniform(0.2, 0.3), 0.034)
        I._flat(cv, c, turn(Polygon(q), rot), rng.choice([TEAL, H("#2f9e5b"), RED, H("#2f6fb0"), OCHER]), 0.4)


def _p_fallen_giant(cv, c, rng, rot, length=2.6):
    """Fallen trunk with moss and shelf fungus."""
    L = length / 2
    q = Polygon([(-L, -0.17), (-L * 0.3, -0.21), (L * 0.4, -0.16), (L, -0.1), (L, 0.1), (L * 0.4, 0.17), (-L * 0.3, 0.2), (-L, 0.18)])
    I._solid(cv, c, turn(q, rot), H("#7a5b3c"), 1.0, 0.14, 0.05)
    A.segs(cv, c, A.lines_turn(rot, *[[(-L * 0.95, y), (L * 0.9, y * 0.6)] for y in (-0.09, 0.0, 0.09)]), H("#523a25"), 0.7, 0.7)
    I._flat(cv, c, turn(scale(Point(-L, 0).buffer(0.175), 0.45, 1), rot), H("#d2b184"), 0.8)
    A.dots(cv, c, [tuple(turn(Point(rng.uniform(-L * 0.9, L * 0.9), rng.uniform(-0.15, 0.05)), rot).coords[0]) for _ in range(18)], 0.06, H("#7f9a45"), 0.8)
    A.dots(cv, c, [tuple(turn(Point(rng.uniform(-L * 0.8, L * 0.8), 0.17), rot).coords[0]) for _ in range(5)], 0.055, H("#e0a05a"))


def _p_offerings(cv, c, rng, rot):
    I._flat(cv, c, turn(box(-0.4, -0.24, 0.4, 0.24), rot), H("#d9c07a"), 0.7)
    A.segs(cv, c, A.lines_turn(rot, *[[(-0.4, y), (0.4, y)] for y in (-0.16, -0.08, 0, 0.08, 0.16)]), H("#a98f4d"), 0.5, 0.8)
    for k in range(7):
        x, y = rng.uniform(-0.32, 0.32), rng.uniform(-0.16, 0.16)
        I._solid(cv, c, turn(Point(x, y).buffer(rng.uniform(0.045, 0.085)), rot), rng.choice([RED, TEAL, OCHER, H("#e9ddc0"), H("#7f9f4a")]), 0.5, 0.03, 0.015)


RENDERS = {"jungle_floor": _jungle_floor, "village_earth": _village_earth, "plaza": _plaza, "causeway": _causeway, "terrace": _terrace,
           "ruin_terrace": _ruin_terrace, "thicket": _thicket, "pool": _pool, "milpa": _milpa}
LOWINK = {"thicket": "dots", "pool": "waves", "ruin_terrace": "diag", "milpa": "diag"}
FEATURES = {"ceiba": f_ceiba, "stela": f_stela, "vines": f_vines}
CROWNS = {"jungle": _crown}
PROPS = {"broadleaf": _p_broadleaf, "bromeliad": _p_bromeliad, "maize_rack": _p_maize_rack, "canoe": _p_canoe, "hearth": _p_hearth, "macaw": _p_macaw,
         "incense_burner": _p_burner, "stone_brazier": _p_brazier, "hammock": _p_hammock, "jaguar_statue": _p_jaguar, "feather_line": _p_feathers,
         "fallen_giant": _p_fallen_giant, "offerings": _p_offerings}
LEGEND = [("render", "plaza", "Limestone plaza (+5 ft) and causeway: normal ground", LIME[0], LIME[2]),
          ("render", "terrace", "Stone platform: climb it by its steps", LIME[1], LIME[2]),
          ("render", "thicket", "Undergrowth: difficult, lightly obscured", LEAF[1], LEAF[3]),
          ("render", "ruin_terrace", "Fallen terrace wall: difficult, half cover", H("#a69d82"), H("#7f9a45")),
          ("feature", "ceiba", "Ceiba giant: the trunk square blocks, three-quarters cover", H("#5f9643"), H("#c2b7a2")),
          ("feature", "stela", "Carved stela: half cover", LIME[2], RED)]
