"""Ground, gardens and village furniture of the Japan-Inspired Village map (#34). Buildings come from the finished models.

Terrain renders: street_earth, raked (`stones: [[x, y, r], ...]`, `along: x|y`), moss_garden, paddy
(`stage: flooded|green|gold`), dike, tea, bamboo, lotus_moat, ishigaki (`inner`: name of the mound area), tiled_wall (`line`),
castle_court, koi_pond.
Layer 03 features: red_bridge (`rect`, `along`). Dressing props: PROPS at the end of the file."""
import math

from shapely.affinity import scale, translate
from shapely.geometry import LineString, Point, Polygon, box

import artkit as A
import infernal as I
import natural as N
import villages as V
import wild as W
from artkit import H, INK, TONES, WHITE, WOODS, turn
from maplib import organic as O
from maplib import style as ST
from maplib.grid import region

EARTH, EARTH_DARK, EARTH_LIGHT = H("#d8c096"), H("#a98a5c"), H("#ecdcb8")
GRAVEL, GRAVEL_LINE = H("#e9e4d6"), H("#b3ab98")
MOSS = [H("#88a850"), H("#74953f"), H("#9dbb62"), H("#64853a")]
TILE, TILE_DARK, TILE_LIGHT = H("#6f7b87"), H("#4a545f"), H("#9aa5af")
VERMILION, PLASTER = H("#c8452d"), H("#f3efe4")
PAPER_LIGHT = H("#ffe7a8")
OUT = box(-0.6, -0.6, 46.6, 34.6)


# ------------------------------------------------------------ ground
def _street_earth(cv, ctx, g, spec, rng):
    """Swept earth street with cart ruts and stone-lined gutters."""
    W._feather(cv, ctx, g, EARTH_DARK, None, 0.12, 3, 0.4)
    ST.fill(cv, ctx, g, EARTH)
    V._mottle(cv, ctx, g, rng, 0.9, [EARTH_DARK, EARTH_LIGHT], (0.4, 1.3), 0.16)
    A.dots(cv, ctx, W._points_in(g, g.area * 8, rng), 0.016, EARTH_DARK, 0.7)
    ST.dashes(cv, ctx, g, rng, 1.6, EARTH_DARK, 0.5)
    ST.edge_wash(cv, ctx, g, EARTH_DARK, 0.3, 0.35, 4)
    if spec.get("gutter"):
        q = O.fix(g.intersection(OUT).buffer(-0.04))
        for p in O.polygons(q):
            stones = []
            for x, y in O.densify(list(p.exterior.coords), 0.2, False):
                if -0.2 < x < 46.2 and -0.2 < y < 34.2:
                    stones.append((x, y))
            for x, y in stones:
                W._pebble(cv, ctx, x + rng.uniform(-0.02, 0.02), y + rng.uniform(-0.02, 0.02), rng.uniform(0.06, 0.09), rng, rng.choice(TONES["granite"]), ink=0.45)


def _raked(cv, ctx, g, spec, rng):
    """Raked gravel: straight furrows, rings around the stones."""
    g = O.fix(g.intersection(OUT))
    rocks = [tuple(map(float, s)) for s in spec.get("stones", [])]
    ST.fill(cv, ctx, g, GRAVEL)
    A.dots(cv, ctx, W._points_in(g, g.area * 14, rng), 0.012, GRAVEL_LINE, 0.7)
    A.clipped(cv, ctx, g)
    x0, y0, x1, y1 = g.bounds
    along_x = spec.get("along", "x") == "x"
    if not along_x:
        x0, y0, x1, y1 = y0, x0, y1, x1
    swap = (lambda a, b: (a, b)) if along_x else (lambda a, b: (b, a))
    ln = [LineString([swap(x0, y0 + 0.1 * k), swap(x1, y0 + 0.1 * k)]) for k in range(int((y1 - y0) / 0.1) + 1)]
    halos = O.union([Point(x, y).buffer(r + 0.42) for x, y, r in rocks]) if rocks else Polygon()
    keep = []
    for q in ln:
        d = q.difference(halos)
        keep += [list(p.coords) for p in getattr(d, "geoms", [d]) if p.length > 0.05]
    rings = []
    for x, y, r in rocks:
        for k in range(5):
            rings.append(list(Point(x, y).buffer(r + 0.02 + 0.1 * k, resolution=12).exterior.coords))
    A.segs(cv, ctx, [[(a, b + 0.03) for a, b in p] for p in keep + rings], WHITE, 1.4, 0.9)
    A.segs(cv, ctx, keep + rings, GRAVEL_LINE, 0.8, 0.9)
    cv.restoreState()
    for x, y, r in rocks:
        ST.fill(cv, ctx, O.poly_outline(O.blob_points((x, y), (r * 1.35, r * 1.1), rng, 9, 0.15)), MOSS[1])
        _rock(cv, ctx, x, y - 0.03, r, rng)
        if r > 0.28:
            _rock(cv, ctx, x + r * 0.8, y + r * 0.42, r * 0.5, rng)
    A.coping(cv, ctx, g, rng, TONES["granite"], 0.13, 1.0, 0.6)


def _rock(cv, ctx, x, y, r, rng):
    q = O.fix(Polygon(W._stone_poly(x, y, r, r * 0.78, rng, rng.uniform(0, 3), 8, 0.14)))
    I._solid(cv, ctx, q, rng.choice([H("#8d8f8c"), H("#7e8280"), H("#9b9c96")]), 1.0, 0.12, 0.05)
    ST.fill(cv, ctx, O.fix(translate(scale(q, 0.55, 0.45), -r * 0.12, -r * 0.16)), WHITE, 0.25)
    A.polys(cv, ctx, [list(translate(scale(Point(0, 0).buffer(0.05 + 0.08 * r, resolution=3), 1.4, 0.7), x + rng.uniform(-0.5, 0.5) * r, y + rng.uniform(-0.3, 0.5) * r).exterior.coords) for _ in range(4)], MOSS[2], 0.75)


def _moss_garden(cv, ctx, g, spec, rng):
    """Cushions of moss, clipped shrubs and half-sunk rocks."""
    W._feather(cv, ctx, g, MOSS[1], None, 0.2, 4, 0.6)
    ST.fill(cv, ctx, g, MOSS[0])
    V._mottle(cv, ctx, g, rng, 2.4, MOSS[1:], (0.25, 0.7), 0.4)
    for x, y in W._points_in(g.buffer(-0.2), g.area * 1.3, rng):       # cushions
        r = rng.uniform(0.12, 0.28)
        q = O.poly_outline(O.blob_points((x, y), (r, r * 0.75), rng, 8, 0.12))
        ST.fill(cv, ctx, translate(q, 0.05, 0.06), ST.SHADOW, 0.18)
        ST.fill(cv, ctx, q, rng.choice(MOSS))
        ST.fill(cv, ctx, translate(scale(q, 0.6, 0.55), -r * 0.14, -r * 0.14), MOSS[2], 0.8)
    A.dots(cv, ctx, W._points_in(g, g.area * 30, rng), 0.013, MOSS[3], 0.7)
    A.dots(cv, ctx, W._points_in(g, g.area * 14, rng), 0.013, H("#c9dc92"), 0.8)
    for x, y in W._points_in(g.buffer(-0.3), g.area * 0.22, rng):
        _rock(cv, ctx, x, y, rng.uniform(0.1, 0.2), rng)


def _castle_court(cv, ctx, g, spec, rng):
    """Beaten court of the castle: pale gravel with worn earth."""
    ST.fill(cv, ctx, g, H("#ddd3bb"))
    V._mottle(cv, ctx, g, rng, 0.9, [H("#bdb094"), WHITE], (0.4, 1.2), 0.2)
    A.dots(cv, ctx, W._points_in(g, g.area * 22, rng), 0.016, H("#a49a84"), 0.8)
    A.weeds(cv, ctx, g, rng, 0.8, MOSS[1])


# ------------------------------------------------------------ rice, bamboo, water
def _paddy(cv, ctx, g, spec, rng):
    """Rice in rows: `flooded` seedlings in open water, `green` full growth, `gold` ripe."""
    stage = spec.get("stage", "green")
    for p in O.polygons(O.fix(g.intersection(OUT))):
        p = O.fix(p.buffer(-0.05, join_style=2))
        water = {"flooded": H("#a5c0ba"), "green": H("#93b089"), "gold": H("#cdb868")}[stage]
        ST.fill(cv, ctx, p, water)
        V._mottle(cv, ctx, p, rng, 1.0, [H("#6f8f8a") if stage != "gold" else H("#a88f45"), WHITE], (0.4, 1.2), 0.22)
        ST.fill(cv, ctx, O.fix(p.difference(translate(p, 0.09, 0.11))), H("#4c5d45"), 0.4)
        if stage == "flooded":
            V._strokes(cv, ctx, p.buffer(-0.1), rng, 1.6, (0.3, 0.8), 0.015, WHITE, 0.9, 0.6)
        x0, y0, x1, y1 = p.buffer(-0.12, join_style=2).bounds
        blades = {0: [], 1: [], 2: []}
        cols = {"flooded": ["#5f9a45", "#74ad52", "#4e8439"], "green": ["#5a8f3a", "#79ad4b", "#97c25c"], "gold": ["#b8952f", "#d9b84c", "#8f9a3f"]}[stage]
        dy, dx, L = {"flooded": (0.25, 0.2, 0.1), "green": (0.22, 0.13, 0.16), "gold": (0.2, 0.12, 0.17)}[stage]
        q = p.buffer(-0.08)
        n = 3 if stage == "flooded" else 4
        for j in range(int((y1 - y0) / dy) + 1):
            for i in range(int((x1 - x0) / dx) + 1):
                x, y = x0 + i * dx + rng.uniform(-0.02, 0.02), y0 + j * dy + rng.uniform(-0.02, 0.02)
                if not q.contains(Point(x, y)):
                    continue
                for k in range(n):
                    a = -1.57 + (k - (n - 1) / 2) * 0.55 + rng.uniform(-0.15, 0.15)
                    r = L * rng.uniform(0.75, 1.2)
                    blades[rng.randrange(3)].append([(x, y), (x + r * math.cos(a), y + r * math.sin(a))])
        for k, b in blades.items():
            A.segs(cv, ctx, b, H(cols[k]), 1.0, 0.95)
        N.stroke_geom(cv, ctx, p, H("#5d5233"), 1.1)


def _dike(cv, ctx, g, spec, rng):
    """Raised earth bank between paddies: grassy edges, trodden crown."""
    fields = [N.named_art(ctx.m, sp["name"]) for _, _, sp in ctx.m.areas if sp.get("render") == "paddy"]
    g = O.fix(g.intersection(OUT).difference(O.union(fields)) if fields else g.intersection(OUT))
    ST.fill(cv, ctx, g, H("#a3b45f"))
    ST.edge_wash(cv, ctx, g, H("#6f8a3e"), 0.25, 0.4, 3)
    crown = O.fix(g.buffer(-0.25))
    W._feather(cv, ctx, crown, H("#cdb485"), None, 0.12, 3, 0.8)
    ST.dashes(cv, ctx, crown, rng, 3, EARTH_DARK, 0.6)
    A.weeds(cv, ctx, O.fix(g.difference(crown)), rng, 12, H("#5f7f36"), (0.05, 0.11))
    A.dots(cv, ctx, W._points_in(O.fix(g.difference(crown)), g.area * 0.8, rng), 0.024, H("#c9472f"))      # spider lilies
    N.stroke_geom(cv, ctx, g, H("#66753a"), 0.8, 0.8)


def _tea(cv, ctx, g, spec, rng):
    """Rounded, clipped tea hedges with narrow picking lanes between the rows."""
    g = O.fix(g.intersection(OUT))
    W._feather(cv, ctx, g, H("#b99a64"), None, 0.14, 3, 0.7)
    ST.fill(cv, ctx, g, H("#bfa06c"))
    A.dots(cv, ctx, W._points_in(g, g.area * 9, rng), 0.016, EARTH_DARK, 0.7)
    x0, y0, x1, y1 = g.bounds
    y = y0 + 0.28
    while y < y1 - 0.1:
        row = O.fix(LineString([(x0 - 0.2, y), (x1 + 0.2, y)]).buffer(0.17, cap_style=2).intersection(g.buffer(-0.12)))
        for p in O.polygons(row):
            if p.length < 0.8:
                continue
            p = O.fix(O.poly_outline(O.displace(O.densify(list(p.buffer(-0.05).buffer(0.05).exterior.coords), 0.16, False), rng, 0.022, 0.4, True)))
            ST.fill(cv, ctx, translate(p, 0.05, 0.08), ST.SHADOW, 0.32)
            I._flat(cv, ctx, p, H("#5d8a3a"), 0.8)
            ST.fill(cv, ctx, O.fix(p.intersection(translate(p, 0, -0.11))), H("#85b04f"), 0.8)
            A.polys(cv, ctx, [A.leaf(a, b, rng.uniform(0, 6.28), 0.075, 0.026, 3) for a, b in W._points_in(p.buffer(-0.02), p.area * 42, rng)], H("#a9cc6a"), 0.8)
            A.polys(cv, ctx, [A.leaf(a, b, rng.uniform(0, 6.28), 0.07, 0.024, 3) for a, b in W._points_in(p.buffer(-0.02), p.area * 26, rng)], H("#3f6a2c"), 0.7)
        y += 0.5


def _bamboo(cv, ctx, g, spec, rng):
    """Bamboo grove from above: culm tops and fans of narrow leaves."""
    W._feather(cv, ctx, g, H("#7b8f45"), None, 0.3, 5, 0.7)
    ST.fill(cv, ctx, g, H("#8a9b4e"), 0.75)
    pts = W._points_in(O.fix(g.buffer(0.12)), g.area * 5.5, rng)
    shade, fans, culms = [], {0: [], 1: [], 2: []}, []
    for x, y in sorted(pts, key=lambda p: p[1]):
        k = rng.randrange(3)
        lv = A.rosette_leaves(x, y, rng.uniform(0.26, 0.4), rng.randint(6, 8), 0.034, rng, vary=0.25)
        fans[k] += lv
        shade += [[(a + 0.09, b + 0.12) for a, b in q] for q in lv]
        culms.append((x, y))
    A.polys(cv, ctx, shade, H("#33451f"), 0.45)
    for k, col in enumerate(("#7da043", "#9cbd58", "#bdd37a")):
        A.polys(cv, ctx, fans[k], H(col))
        A.segs(cv, ctx, [[q[0], q[len(q) // 2]] for q in fans[k]], H("#5c7a30"), 0.4, 0.8)
    A.dots(cv, ctx, culms, 0.052, H("#5c6b2c"))
    A.dots(cv, ctx, culms, 0.036, H("#dbe08f"))


def _lotus(cv, ctx, g, rng, per_sq, rmax=0.24):
    for x, y in W._points_in(g, g.area * per_sq, rng):
        r = rng.uniform(rmax * 0.5, rmax)
        a = rng.uniform(0, 6.28)
        pad = Polygon([(x, y)] + [(x + r * math.cos(a + 0.25 + t * 5.78 / 14), y + r * 0.88 * math.sin(a + 0.25 + t * 5.78 / 14)) for t in range(15)])
        ST.fill(cv, ctx, translate(pad, 0.03, 0.04), ST.SHADOW, 0.3)
        I._flat(cv, ctx, O.fix(pad), rng.choice([H("#7ba653"), H("#6a9548"), H("#93b866")]), 0.5)
        A.segs(cv, ctx, [[(x, y), (x + r * 0.8 * math.cos(a + 0.9 * k), y + r * 0.7 * math.sin(a + 0.9 * k))] for k in range(1, 7)], H("#4f7a38"), 0.4, 0.7)
        if rng.random() < 0.22:
            for rr, col in ((0.13, "#f0b5c8"), (0.085, "#fbe3ea")):
                A.polys(cv, ctx, A.rosette_leaves(x, y, rr, 8, 0.032, rng), H(col))
            A.dots(cv, ctx, [(x, y)], 0.025, H("#e8c04e"))


def _water(cv, ctx, g, rng, tone="#6d9c96", deep="#345f66"):
    ST.fill(cv, ctx, g, H(tone))
    for d, a in ((0.2, 0.3), (0.45, 0.35), (0.8, 0.35)):
        ST.fill(cv, ctx, g.buffer(-d), H(deep), a)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.12, 0.16))), H("#1d3a40"), 0.4)
    V._strokes(cv, ctx, g.buffer(-0.12), rng, 1.8, (0.3, 0.9), 0.025, WHITE, 0.9, 0.4)


def _lotus_moat(cv, ctx, g, spec, rng):
    """Castle moat with stone edging and beds of lotus."""
    g = O.fix(g.intersection(OUT))
    _water(cv, ctx, g, rng)
    A.coping(cv, ctx, g, rng, TONES["granite"], 0.17, 1.3, 0.5)
    _lotus(cv, ctx, g.buffer(-0.4), rng, float(spec.get("lotus", 1.3)))


def _koi_pond(cv, ctx, g, spec, rng):
    _water(cv, ctx, g, rng, "#7fb0ad", "#3f7078")
    for x, y in O.densify(list(O.polygons(g)[0].exterior.coords), 0.3, False):
        _rock(cv, ctx, x + rng.uniform(-0.04, 0.04), y + rng.uniform(-0.04, 0.04), rng.uniform(0.11, 0.19), rng)
    _lotus(cv, ctx, g.buffer(-0.45), rng, 0.8, 0.18)
    for x, y in W._points_in(g.buffer(-0.4), max(3, g.area * 0.7), rng):
        _koi(cv, ctx, x, y, rng.uniform(0, 360), rng)


def _koi(cv, ctx, x, y, a, rng):
    body = O.fix(Polygon([(0.16, 0), (0.1, 0.042), (-0.04, 0.04), (-0.13, 0.012), (-0.2, 0.05), (-0.2, -0.05), (-0.13, -0.012), (-0.04, -0.04), (0.1, -0.042)]))
    col = rng.choice([H("#e5652f"), H("#f4efe6"), H("#e9a93c")])
    ST.fill(cv, ctx, translate(turn(body, a), x + 0.04, y + 0.05), ST.SHADOW, 0.3)
    I._flat(cv, ctx, translate(turn(body, a), x, y), col, 0.4)
    ST.fill(cv, ctx, translate(turn(box(0.0, -0.035, 0.07, 0.035), a), x, y), H("#d5452c") if col == H("#f4efe6") else WHITE, 0.85)


# ------------------------------------------------------------ castle stone and walls
def _ishigaki(cv, ctx, g, spec, rng):
    """Battered dry-stone rampart around a mound: fitted boulders, lit on the north and west faces."""
    inner = N.named_art(ctx.m, spec["inner"]) if spec.get("inner") else g.buffer(-1)
    g = O.fix(g.intersection(OUT))
    mound = O.fix(g.union(inner))
    A.clipped(cv, ctx, O.fix(OUT.difference(mound)))                   # the shadow falls outside only
    ST.soft_shadow(cv, ctx, mound, 0.3, 0.38, 0.3, 0.4, 6)
    cv.restoreState()
    ST.fill(cv, ctx, g, H("#4d4a44"))
    from shapely.ops import nearest_points
    for p in I._voronoi(g, 0.42, rng, 0.035):
        c = p.centroid
        q = nearest_points(inner, c)[0]
        dx, dy = c.x - q.x, c.y - q.y
        d = math.hypot(dx, dy) or 1
        lit = (dx + dy) / d / 1.41                                     # +1 faces south-east (shade), -1 north-west
        tone = rng.choice([H("#a8a499"), H("#9a968b"), H("#b5b1a6"), H("#8f8b80")])
        ST.fill(cv, ctx, p, tone)
        ST.fill(cv, ctx, p, ST.SHADOW if lit > -0.2 else WHITE, max(0.02, min(0.42, 0.16 + 0.2 * lit + 0.14 * d)) if lit > -0.2 else 0.15)
        ST.fill(cv, ctx, O.fix(p.difference(translate(p, 0.035, 0.035))), WHITE, 0.4)
        N.stroke_geom(cv, ctx, p, H("#3f3c36"), 0.5)
    A.weeds(cv, ctx, g, rng, 0.8, MOSS[1])
    rim = O.fix(inner.buffer(0.1).difference(inner.buffer(-0.1)))
    I._solid(cv, ctx, rim, TONES["granite"][2], 0.9, 0.06, 0.03)


def _tiled_wall(cv, ctx, g, spec, rng):
    """White plaster wall under a tiled coping; the wall stands in the middle of its squares."""
    line = [tuple(map(float, p)) for p in spec["line"]]
    w = float(spec.get("art_width", 0.55))
    ST.soft_shadow(cv, ctx, g, 0.24, 0.3, 0.15, 0.45, 5)
    ST.fill(cv, ctx, O.fix(translate(g, 0.05, 0.08).union(g)), PLASTER)
    N.stroke_geom(cv, ctx, O.fix(translate(g, 0.05, 0.08).union(g)), INK, 1.0)
    ST.fill(cv, ctx, g, TILE)
    ribs = []
    for (ax, ay), (bx, by) in zip(line, line[1:]):
        L = math.hypot(bx - ax, by - ay)
        ux, uy = (bx - ax) / L, (by - ay) / L
        k = 0.05
        while k < L:
            x, y = ax + ux * k, ay + uy * k
            ribs.append([(x - uy * w / 2, y + ux * w / 2), (x + uy * w / 2, y - ux * w / 2)])
            k += 0.1
        side = LineString([(ax, ay), (bx, by)]).buffer(-w / 2 if ux + -uy >= 0 else w / 2, single_sided=True)
        ST.fill(cv, ctx, O.fix(side.intersection(g)), ST.SHADOW, 0.12)
    A.segs(cv, ctx, ribs, TILE_DARK, 1.0, 0.85, 0)
    N.stroke_geom(cv, ctx, g, INK, 1.1)
    N.polyline(cv, ctx, line, INK, 6.2)
    N.polyline(cv, ctx, line, TILE_LIGHT, 4.6)
    N.polyline(cv, ctx, line, WHITE, 1.0, 0.5)
    for x, y in (line[0], line[-1]):
        I._solid(cv, ctx, Point(x, y).buffer(0.1), TILE_DARK, 0.8, 0, 0.02)


def f_red_bridge(cv, ctx, f, rng):
    """Lacquered plank bridge with railings: {type: red_bridge, rect, along: ns|ew}."""
    c0, r0, c1, r1 = region(f["rect"])
    x0, y0, x1, y1 = c0, r0, c1 + 1, r1 + 1
    ns = f.get("along", "ns") == "ns"
    e = 0.2
    deck = box(x0 + 0.08, y0 - e, x1 - 0.08, y1 + e) if ns else box(x0 - e, y0 + 0.08, x1 + e, y1 - 0.08)
    ST.soft_shadow(cv, ctx, deck, 0.26, 0.3, 0.2, 0.5, 5)
    ST.fill(cv, ctx, deck, H("#b98a58"))
    a, b = (y0 - e, y1 + e) if ns else (x0 - e, x1 + e)
    k, by = a, {}
    lines = []
    while k < b:
        w = rng.uniform(0.13, 0.19)
        q = box(x0 + 0.08, k, x1 - 0.08, min(b, k + w)) if ns else box(k, y0 + 0.08, min(b, k + w), y1 - 0.08)
        by.setdefault(rng.randrange(4), []).append(list(q.exterior.coords)[:-1])
        lines.append([(x0 + 0.08, k), (x1 - 0.08, k)] if ns else [(k, y0 + 0.08), (k, y1 - 0.08)])
        k += w
    for i, q in by.items():
        A.polys(cv, ctx, q, TONES["wood"][i])
    A.segs(cv, ctx, lines, H("#5f4426"), 0.8, 0.9, 0)
    m = (a + b) / 2
    for d, al in ((0.8, 0.12), (0.45, 0.12)):
        ST.fill(cv, ctx, O.fix((box(x0, m - d, x1, m + d) if ns else box(m - d, y0, m + d, y1)).intersection(deck)), WHITE, al)
    for s in (0, 1):
        r = (box(x0 + 0.02, a, x0 + 0.14, b) if not s else box(x1 - 0.14, a, x1 - 0.02, b)) if ns else (box(a, y0 + 0.02, b, y0 + 0.14) if not s else box(a, y1 - 0.14, b, y1 - 0.02))
        I._solid(cv, ctx, r, VERMILION, 0.9, 0.08, 0.025)
        n = max(2, int((b - a) / 0.8))
        for i in range(n + 1):
            v = a + (b - a) * i / n
            q = Point(r.centroid.x, v) if ns else Point(v, r.centroid.y)
            I._solid(cv, ctx, q.buffer(0.085), H("#8f2f20"), 0.7, 0.04, 0.02)
            A.dots(cv, ctx, [(q.x, q.y)], 0.035, H("#d9b04c"))


# ------------------------------------------------------------ props
def _p_stone_lantern(cv, c, rng, rot, r=0.24):
    ST.glow(cv, c, 0, 0, 0.5, H("#ffd873"), 0.25, 4)
    I._solid(cv, c, Point(0, 0).buffer(r * 0.8), TONES["granite"][0], 0.8, 0.07, 0.02)
    hexa = Polygon([(r * math.cos(1.047 * k), r * math.sin(1.047 * k)) for k in range(6)])
    I._solid(cv, c, turn(hexa, rot), TONES["granite"][2], 0.9, 0.07, 0.03)
    A.segs(cv, c, [[(0, 0), tuple(turn(Point(r * math.cos(1.047 * k), r * math.sin(1.047 * k)), rot).coords[0])] for k in range(6)], INK, 0.6, 0.8)
    I._solid(cv, c, Point(0, 0).buffer(r * 0.27), TONES["granite"][1], 0.7, 0.03, 0.02)


def _p_paper_lantern(cv, c, rng, rot, color=None):
    """Paper lantern hung from a post."""
    ST.glow(cv, c, 0.16, 0, 0.62, H("#ffcf6a"), 0.36, 5)
    I._solid(cv, c, turn(Point(-0.14, 0).buffer(0.055), rot), WOODS[3], 0.7, 0.05, 0.01)
    N.polyline(cv, c, list(turn(LineString([(-0.14, 0), (0.16, 0)]), rot).coords), WOODS[3], 2.6)
    q = turn(scale(Point(0.16, 0).buffer(0.13), 0.9, 1.1), rot)
    I._solid(cv, c, q, color or rng.choice([H("#d4472f"), H("#f6e6c0"), H("#d4472f")]), 0.8, 0.05, 0.02)
    ST.fill(cv, c, turn(scale(Point(0.16, 0).buffer(0.07), 0.9, 1.1), rot), PAPER_LIGHT, 0.9)
    A.dots(cv, c, [tuple(turn(Point(0.16, 0), rot).coords[0])], 0.026, INK)


def _p_sake(cv, c, rng, rot, n=5):
    """Straw-wrapped casks stacked in rows."""
    for k in range(n):
        x, y = -0.3 + 0.3 * (k % 3) + 0.15 * (k // 3), 0.14 - 0.24 * (k // 3)
        q = turn(Point(x, y).buffer(0.155), rot)
        I._solid(cv, c, q, H("#e6d5a5"), 0.8, 0.07, 0.03)
        N.stroke_geom(cv, c, q.buffer(-0.035), H("#b39a5e"), 0.7)
        p = turn(Point(x, y), rot)
        ST.fill(cv, c, p.buffer(0.07), rng.choice([VERMILION, H("#31538a"), H("#2f2a26")]))


def _p_stall(cv, c, rng, rot, color=None):
    """Food cart with a split curtain, steaming pots and a lantern."""
    a = color or rng.choice([H("#31538a"), H("#a93f3a"), H("#3f6a4d")])
    for y in (-0.36, 0.36):
        I._solid(cv, c, turn(box(-0.2, y - 0.04, 0.24, y + 0.04), rot), WOODS[3], 0.7, 0.05, 0.01)
    I._solid(cv, c, turn(box(-0.5, -0.3, 0.52, 0.32), rot), WOODS[2], 0.9, 0.09, 0.02)
    for x, col in ((-0.3, "#5a4a40"), (-0.02, "#5a4a40"), (0.28, "#c9a873")):
        I._solid(cv, c, turn(Point(x, 0.18).buffer(0.1), rot), H(col), 0.7, 0.03, 0.02)
        ST.fill(cv, c, turn(Point(x, 0.18).buffer(0.065), rot), rng.choice([H("#d9a24a"), H("#c4703c"), H("#e9ddc0")]))
    roof = box(-0.6, -0.44, 0.6, 0.02)
    ST.soft_shadow(cv, c, turn(roof, rot), 0.12, 0.16, 0.1, 0.4, 4)
    I._flat(cv, c, turn(roof, rot), H("#8a6438"), 0.9)
    A.segs(cv, c, A.lines_turn(rot, *[[(-0.6 + 0.12 * k, -0.44), (-0.6 + 0.12 * k, 0.02)] for k in range(1, 10)]), H("#5f4426"), 0.7, 0.8)
    N.polyline(cv, c, list(turn(LineString([(-0.62, -0.21), (0.62, -0.21)]), rot).coords), H("#5f4426"), 3.0)
    for k in range(4):
        x = -0.56 + k * 0.28
        I._flat(cv, c, turn(box(x, 0.0, x + 0.265, 0.09), rot), a, 0.6)
        ST.fill(cv, c, turn(Point(x + 0.13, 0.045).buffer(0.026), rot), WHITE)
    I._solid(cv, c, turn(Point(0.66, 0.06).buffer(0.085), rot), VERMILION, 0.7, 0.04, 0.02)


def _p_koinobori(cv, c, rng, rot, n=3):
    """Carp streamers on a pole, blowing east."""
    for k in range(n):
        L, y = 0.95 - 0.17 * k, -0.3 + 0.27 * k
        col = (H("#2f3a44"), H("#c8452d"), H("#3f78a8"), H("#d9a23f"))[k % 4]
        pts = [(0.06 + L * t / 8, y + 0.04 * math.sin(t * 0.9 + k)) for t in range(9)]
        w = [0.09, 0.105, 0.11, 0.105, 0.095, 0.08, 0.055, 0.05, 0.11]
        body = O.fix(Polygon([(a, b - v) for (a, b), v in zip(pts, w)] + [(a, b + v) for (a, b), v in reversed(list(zip(pts, w)))]))
        ST.soft_shadow(cv, c, turn(body, rot), 0.12, 0.17, 0.08, 0.35, 3)
        I._flat(cv, c, turn(body, rot), col, 0.7)
        A.segs(cv, c, A.lines_turn(rot, *[[(a, b - v * 0.75), (a + 0.05, b), (a, b + v * 0.75)] for (a, b), v in list(zip(pts, w))[2:7]]), WHITE, 0.8, 0.85)
        ST.fill(cv, c, turn(Point(pts[0][0] + 0.07, pts[0][1] - 0.03).buffer(0.032), rot), WHITE)
        A.dots(cv, c, [tuple(turn(Point(pts[0][0] + 0.07, pts[0][1] - 0.03), rot).coords[0])], 0.014, INK)
    N.polyline(cv, c, list(turn(LineString([(0, -0.42), (0, 0.42)]), rot).coords), WOODS[2], 2.6)
    I._solid(cv, c, Point(0, 0).buffer(0.07), H("#d9b04c"), 0.7, 0.05, 0.015)


def _p_umbrella(cv, c, rng, rot, color=None, r=0.5):
    """Paper parasol over a bench with a red cloth."""
    I._solid(cv, c, turn(box(-0.62, 0.12, 0.62, 0.42), rot), H("#b5392c"), 0.9, 0.08, 0.02)
    A.dots(cv, c, [tuple(turn(Point(x, 0.27), rot).coords[0]) for x in (-0.42, 0.4)], 0.055, H("#e9e2cf"))
    g = Polygon([(r * (1.0 if k % 2 == 0 else 0.93) * math.cos(6.283 * k / 32), -0.12 + r * (1.0 if k % 2 == 0 else 0.93) * math.sin(6.283 * k / 32)) for k in range(32)])
    ST.soft_shadow(cv, c, turn(g, rot), 0.16, 0.2, 0.12, 0.42, 4)
    I._flat(cv, c, turn(g, rot), color or VERMILION, 0.9)
    p = turn(Point(0, -0.12), rot)
    ST.fill(cv, c, O.fix(p.buffer(r * 0.72).difference(p.buffer(r * 0.52))), H("#f4e9d2"), 0.95)
    A.segs(cv, c, [[(p.x, p.y), (p.x + r * 0.97 * math.cos(6.283 * k / 16), p.y + r * 0.97 * math.sin(6.283 * k / 16))] for k in range(16)], H("#7a2a20"), 0.6, 0.8)
    I._solid(cv, c, p.buffer(0.045), H("#33261c"), 0.6, 0.02, 0.01)


def _p_plaques(cv, c, rng, rot):
    """Rack of votive plaques."""
    I._solid(cv, c, turn(box(-0.6, -0.1, 0.6, -0.02), rot), WOODS[3], 0.8, 0.08, 0.015)
    for k in range(9):
        x = -0.54 + 0.125 * k
        I._flat(cv, c, turn(Polygon([(x, -0.02), (x + 0.05, -0.06), (x + 0.1, -0.02), (x + 0.1, 0.09), (x, 0.09)]), rot + rng.uniform(-3, 3)), rng.choice([H("#d9b988"), H("#e3c99c"), H("#caa671")]), 0.5)
        ST.fill(cv, c, turn(Point(x + 0.05, 0.03).buffer(0.018), rot), rng.choice([VERMILION, INK]))
    for x in (-0.62, 0.62):
        I._solid(cv, c, turn(Point(x, -0.05).buffer(0.055), rot), WOODS[3], 0.7, 0.05, 0.01)


def _p_basin(cv, c, rng, rot):
    """Stone water basin with a bamboo spout and a ladle."""
    I._solid(cv, c, O.fix(Polygon(W._stone_poly(0, 0, 0.27, 0.22, rng, 0.4, 8, 0.1))), TONES["granite"][1], 0.9, 0.08, 0.03)
    I._flat(cv, c, scale(Point(0, 0).buffer(0.13), 1.15, 0.9), H("#6fa8b0"), 0.7)
    N.polyline(cv, c, list(turn(LineString([(-0.42, -0.26), (-0.04, -0.04)]), rot).coords), H("#5f7030"), 5.2)
    N.polyline(cv, c, list(turn(LineString([(-0.42, -0.26), (-0.04, -0.04)]), rot).coords), H("#a9bd5e"), 3.6)
    N.polyline(cv, c, list(turn(LineString([(0.02, 0.1), (0.3, 0.2)]), rot).coords), WOODS[2], 1.8)


def _p_rice_rack(cv, c, rng, rot, length=1.7):
    """Rice sheaves hung to dry on a bar."""
    L = length / 2
    shade = turn(box(-L, -0.2, L, 0.2), rot)
    ST.soft_shadow(cv, c, shade, 0.1, 0.14, 0.1, 0.35, 3)
    x = -L
    while x < L:
        for s in (-1, 1):
            q = Polygon([(x, 0), (x + 0.1, 0), (x + 0.12, s * rng.uniform(0.19, 0.25)), (x - 0.02, s * rng.uniform(0.19, 0.25))])
            I._flat(cv, c, turn(q, rot), rng.choice([H("#d8b95a"), H("#c9a648"), H("#e3ca78")]), 0.4)
        x += 0.105
    N.polyline(cv, c, list(turn(LineString([(-L - 0.12, 0), (L + 0.12, 0)]), rot).coords), H("#7a8a3f"), 3.0)


def _p_palanquin(cv, c, rng, rot):
    N.polyline(cv, c, list(turn(LineString([(-1.0, 0), (1.0, 0)]), rot).coords), INK, 5.0)
    N.polyline(cv, c, list(turn(LineString([(-1.0, 0), (1.0, 0)]), rot).coords), H("#8f4a2c"), 3.6)
    I._solid(cv, c, turn(box(-0.38, -0.27, 0.38, 0.27), rot), H("#34302e"), 0.9, 0.12, 0.03)
    I._solid(cv, c, turn(box(-0.42, -0.2, 0.42, 0.2), rot), H("#8f2f2a"), 0.8, 0.03, 0.04)
    N.polyline(cv, c, list(turn(LineString([(-0.42, 0), (0.42, 0)]), rot).coords), H("#d9b04c"), 2.6)
    A.dots(cv, c, [tuple(turn(Point(x, y), rot).coords[0]) for x in (-0.36, 0.36) for y in (-0.15, 0.15)], 0.028, H("#d9b04c"))


def _p_taiko(cv, c, rng, rot):
    I._solid(cv, c, turn(box(-0.32, -0.3, 0.32, 0.3), rot), WOODS[1], 0.8, 0.08, 0.02)
    I._solid(cv, c, turn(box(-0.27, -0.2, 0.27, 0.2).buffer(0.05), rot), H("#a5402c"), 0.9, 0.05, 0.04)
    for x in (-0.27, 0.27):
        N.polyline(cv, c, list(turn(LineString([(x, -0.22), (x, 0.22)]), rot).coords), H("#f0e4c6"), 3.4)
    A.dots(cv, c, [tuple(turn(Point(x, y), rot).coords[0]) for x in (-0.2, 0.2) for y in (-0.18, -0.09, 0, 0.09, 0.18)], 0.017, INK)


def _p_fish_rack(cv, c, rng, rot, length=1.3):
    L = length / 2
    for y in (-0.22, 0.22):
        N.polyline(cv, c, list(turn(LineString([(-L, y), (L, y)]), rot).coords), WOODS[1], 2.4)
    x = -L + 0.06
    while x < L:
        q = O.fix(Polygon([(x, -0.2), (x + 0.045, -0.06), (x + 0.02, 0.12), (x + 0.05, 0.2), (x - 0.05, 0.2), (x - 0.02, 0.12), (x - 0.045, -0.06)]))
        I._solid(cv, c, turn(q, rot + rng.uniform(-2, 2)), rng.choice([H("#c9b8a0"), H("#b7a58c"), H("#a8b1b5")]), 0.4, 0.05, 0.01)
        x += 0.115


def _p_guardian(cv, c, rng, rot):
    """Seated stone fox on a plinth."""
    I._solid(cv, c, turn(box(-0.2, -0.24, 0.2, 0.24), rot), TONES["granite"][1], 0.9, 0.09, 0.03)
    I._solid(cv, c, turn(scale(Point(0, -0.03).buffer(0.115), 0.85, 1.25), rot), H("#f2efe8"), 0.7, 0.05, 0.02)
    I._solid(cv, c, turn(Polygon([(-0.08, 0.06), (-0.075, 0.0), (0, 0.03), (0.075, 0.0), (0.08, 0.06), (0.0, 0.2)]), rot), H("#f2efe8"), 0.6, 0.03, 0.01)
    ST.fill(cv, c, turn(box(-0.09, 0.0, 0.09, 0.045), rot), VERMILION)


def _p_reel_boat(cv, c, rng, rot, length=2.0):
    """Flat river boat with a pole, bow towards +x."""
    L = length / 2
    hull = Polygon([(-L, -0.2), (L * 0.55, -0.24), (L, -0.07), (L, 0.07), (L * 0.55, 0.24), (-L, 0.2)])
    ST.fill(cv, c, turn(hull.buffer(0.06), rot), WHITE, 0.3)
    I._solid(cv, c, turn(hull, rot), WOODS[0], 1.0, 0.08, 0.03)
    I._flat(cv, c, turn(scale(hull, 0.9, 0.7), rot), H("#c69e6c"), 0.7)
    for x in (-L * 0.55, 0.0, L * 0.5):
        I._solid(cv, c, turn(box(x - 0.05, -0.2, x + 0.05, 0.2), rot), WOODS[1], 0.6, 0.02, 0.01)
    I._solid(cv, c, turn(Point(-L * 0.25, 0).buffer(0.12), rot), H("#d5bd83"), 0.7, 0.03, 0.02)
    N.polyline(cv, c, list(turn(LineString([(-L * 0.9, 0.3), (L * 0.7, 0.12)]), rot).coords), H("#b7c06e"), 2.0)


def _p_flag(cv, c, rng, rot, color=None):
    """Narrow upright banner of the clan."""
    q = Polygon([(0, -0.07), (0.6, -0.1), (0.62, 0.06), (0, 0.07)])
    ST.soft_shadow(cv, c, turn(q, rot), 0.1, 0.14, 0.08, 0.35, 3)
    I._flat(cv, c, turn(q, rot), color or H("#2f4a78"), 0.8)
    for x in (0.18, 0.34, 0.5):
        ST.fill(cv, c, turn(Point(x, -0.01).buffer(0.035), rot), WHITE)
    I._solid(cv, c, Point(0, 0).buffer(0.06), INK, 0.6, 0.05, 0.01)


def _p_buckets(cv, c, rng, rot):
    for x, y in ((-0.18, 0.12), (0.16, 0.14), (0.0, -0.15)):
        I._solid(cv, c, Point(x, y).buffer(0.13), WOODS[2], 0.8, 0.06, 0.02)
        I._flat(cv, c, Point(x, y).buffer(0.09), H("#7fb0b8") if x < 0.1 else H("#5a4632"), 0.5)
        N.polyline(cv, c, [(x - 0.13, y), (x + 0.13, y)], WOODS[3], 1.8)


RENDERS = {"street_earth": _street_earth, "raked": _raked, "moss_garden": _moss_garden, "castle_court": _castle_court, "paddy": _paddy, "dike": _dike, "tea": _tea,
           "bamboo": _bamboo, "lotus_moat": _lotus_moat, "koi_pond": _koi_pond, "ishigaki": _ishigaki, "tiled_wall": _tiled_wall}
LOWINK = {"raked": None, "paddy": "diag", "tea": "diag", "bamboo": "dots", "lotus_moat": "waves2", "koi_pond": "waves", "ishigaki": "cross", "tiled_wall": "cross"}
LOWINK = {k: v for k, v in LOWINK.items() if v}
FEATURES = {"red_bridge": f_red_bridge}
PROPS = {"stone_lantern": _p_stone_lantern, "paper_lantern": _p_paper_lantern, "sake_casks": _p_sake, "food_stall": _p_stall, "carp_streamers": _p_koinobori,
         "parasol": _p_umbrella, "votive_rack": _p_plaques, "water_basin": _p_basin, "rice_rack": _p_rice_rack, "palanquin": _p_palanquin,
         "drum": _p_taiko, "fish_rack": _p_fish_rack, "fox_statue": _p_guardian, "river_boat": _p_reel_boat, "clan_flag": _p_flag, "buckets": _p_buckets}
LEGEND = [("render", "street_earth", "Earth street: normal ground", EARTH, None),
          ("render", "raked", "Raked gravel court: normal ground", GRAVEL, None),
          ("render", "moss_garden", "Moss garden: normal ground", MOSS[0], MOSS[2]),
          ("render", "paddy", "Rice paddy: difficult terrain", H("#93b089"), H("#79ad4b")),
          ("render", "dike", "Dike between paddies: normal ground, 1 square wide", H("#a3b45f"), H("#cdb485")),
          ("render", "tea", "Tea hedges: difficult terrain", H("#5d8a3a"), H("#a9cc6a")),
          ("render", "bamboo", "Bamboo grove: difficult, lightly obscured", H("#8a9b4e"), H("#bdd37a")),
          ("render", "ishigaki", "Stone rampart of the castle: blocks movement", H("#a8a499"), H("#6d6a63")),
          ("render", "tiled_wall", "Plaster wall with tiles: blocks movement and sight", TILE, PLASTER)]
