"""Underground art (#40 limestone caves, #41 mine, #42 fungal cavern), used by maps
with the key `underground: limestone | mine | fungal | sewer` (the tone set).

The open space of such a map is every square that is not `rock_wall` inside the
`deep_rock` area. All of it draws as one complex: walls follow the grid at one-square
resolution and their noise only ever eats into the rock, so a floor square is
always drawn whole.

Terrain renders: `deep_rock`, `cavern`, `dark_water`, `wet_rock`, `stalagmites`,
`rockfall`, `lichen`, `spores`, `glow_pool`, `crevasse`, `shrine_floor`, `mountainside`.
Layer 03 features: `column`, `rope_drop`, `webs`, `guano`, `rails`, `minecart`, `timbers`,
`mine_shaft`, `ore_vein`, `ore_heap`, `office`, `giant_mushroom`, `natural_bridge`,
`shrine_altar`. Layers 05 / 22 draw the printed mine entrance; layer 07 is `draw_dark`.

All geometry is in continuous grid units (x east, y south); `ctx.P` maps to
PDF points."""
import math

from reportlab.lib.colors import Color, HexColor
from reportlab.pdfgen.canvas import FILL_EVEN_ODD
from shapely.affinity import rotate, translate
from shapely.geometry import LineString, MultiPoint, Point, Polygon, box
from shapely.prepared import prep

import natural as N
import wild as W
from crypt import _clip, _dot, _flags, _rect, _slab
from maplib import organic as O
from maplib import style as ST
from maplib import symbols as S
from maplib.grid import rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
BLACK = H("#0f0c10")
WOOD, WOOD_DARK, WOOD_LIGHT = H("#94693f"), H("#5f4126"), H("#b98d5c")
IRON, IRON_LIGHT = H("#5b6066"), H("#a7adb3")
NIGHT = Color(0.05, 0.05, 0.16)
FOAM = Color(0.96, 0.99, 1.0)

TONES = {
    "limestone": dict(rock=H("#6b6355"), deep=H("#4a443b"), light=H("#978d7a"), floor=H("#c9bfa9"), hi=H("#e2dac6"),
                      lo=H("#a2977f"), shade=H("#4b4335"), water=H("#86b7bb"), abyss=H("#24505f"), wet=H("#9aa39a"),
                      stone=[H("#d8cfbb"), H("#c4b9a2"), H("#b3a78f")]),
    "mine": dict(rock=H("#6a5847"), deep=H("#463a2e"), light=H("#927c65"), floor=H("#b99e79"), hi=H("#d2ba94"),
                 lo=H("#93785a"), shade=H("#43331f"), water=H("#7d9c90"), abyss=H("#2c4b4a"), wet=H("#8f846c"),
                 stone=[H("#a99a88"), H("#8f8170"), H("#c0b19c")]),
    "fungal": dict(rock=H("#4d4660"), deep=H("#322d42"), light=H("#746b8b"), floor=H("#8d83a3"), hi=H("#aaa0bd"),
                   lo=H("#6b6285"), shade=H("#2a2440"), water=H("#79e0d2"), abyss=H("#1f3f58"), wet=H("#7e8aa0"),
                   stone=[H("#a59cb8"), H("#8b819f"), H("#bdb4cc")]),
    # city sewers (#2377): sewer.py draws the ground, floors and channels
    "sewer": dict(rock=H("#4a463e"), deep=H("#332f2a"), light=H("#625c50"), floor=H("#9d9b8c"), hi=H("#a7a596"),
                  lo=H("#8a8878"), shade=H("#332f2a"), water=H("#7a8a52"), abyss=H("#36462f"), wet=H("#7d7b6c"),
                  stone=[H("#b9b6a5"), H("#aba896"), H("#c6c3b2")]),
}
CAPS = {"teal": (H("#3fb8a8"), H("#b9fff0")), "violet": (H("#9a5fc4"), H("#ecc9ff")),
        "amber": (H("#dc9440"), H("#ffe9b0")), "rose": (H("#cf5b7c"), H("#ffd0dc"))}

RENDERS = ("deep_rock", "cavern", "dark_water", "wet_rock", "stalagmites", "rockfall", "lichen", "spores", "glow_pool",
           "crevasse", "shrine_floor", "mountainside")
FEATURES = ("column", "rope_drop", "webs", "guano", "rails", "minecart", "timbers", "mine_shaft", "ore_vein", "ore_heap",
            "office", "giant_mushroom", "natural_bridge", "shrine_altar")


ROCK = ("deep_rock", "sewer_ground")          # solid ground: the squares that later areas open are the caves or vaults


# ------------------------------------------------------------ geometry
def tone(m):
    return TONES[m.d["underground"]]


def _boxes(cells):
    """Union of squares; squares on the edge of the sheet run on past it."""
    out = []
    for c, r in sorted(cells):
        out.append(box(-1.5 if c == 0 else c, -1.5 if r == 0 else r, 47.5 if c == 45 else c + 1, 35.5 if r == 33 else r + 1))
    return O.union(out) if out else Polygon()


def _rough(g, rng, amp, wl=1.7):
    """Outline of g moved by smooth noise of amplitude `amp`."""
    out = None
    for poly in O.polygons(g):
        rings = []
        for ring in [poly.exterior] + list(poly.interiors):
            pts = O.displace(O.densify(list(ring.coords)[:-1], 0.16), rng, amp, wl, True)
            rings.append(O.fix(Polygon(pts)))
        p = rings[0]
        for h in rings[1:]:
            p = O.fix(p.difference(h))
        out = p if out is None else O.fix(out.union(p))
    return out if out is not None else Polygon()


def open_cells(m):
    if getattr(m, "_under_cells", None) is None:
        rock = set()
        for _, cs, sp in m.areas:
            if sp.get("render") in ROCK:
                rock |= cs
        m._under_cells = {c for c in rock if m.kind[c] != "rock_wall"}
    return m._under_cells


def open_art(m):
    """The whole open space as drawn: every open square, plus uneven walls
    cut up to 0.4 squares into the rock."""
    if getattr(m, "_under_art", None) is None:
        base = _boxes(open_cells(m))
        if m.d["underground"] == "sewer":          # built vaults: straight walls (#2377)
            m._under_art = base
            return base
        g = base.buffer(0.48, resolution=6).buffer(-0.27, resolution=6)
        g = O.fix(_rough(g, rng_for(m.key, "walls"), 0.17).union(base)).buffer(0)
        y1 = max(r for _, cs, sp in m.areas if sp.get("render") == "deep_rock" for _, r in cs) + 1
        if y1 < 34:
            g = O.fix(g.intersection(box(-2, -2, 48, y1 + 0.05)))
        m._under_art = g.simplify(0.006)
    return m._under_art


def _over(ctx, g, spec, rng, grow=0.24, amp=0.12, ease=0.0):
    """Art outline of an area laid over the floor, kept inside the walls. `ease`
    rounds the outer corners of an area given in squares (up to 1: every square of
    the area keeps its centre inside)."""
    if not any(k in spec for k in ("curve", "poly", "blob", "blobs", "line", "arc", "outline")):
        cs = next(cs for _, cs, sp in ctx.m.areas if sp is spec)
        g = _boxes(cs).buffer(grow + 0.2, resolution=6).buffer(-0.2, resolution=6)
        w, h = max(c for c, _ in cs) - min(c for c, _ in cs) + 1, max(r for _, r in cs) - min(r for _, r in cs) + 1
        if ease and len(cs) == w * h and min(w, h) > 2:      # a full rectangle becomes a rounded pool
            a, b = w / 2 + grow + 0.12, h / 2 + grow + 0.12
            n = 2.3
            while ((w - 1) / 2 / a) ** n + ((h - 1) / 2 / b) ** n > 0.82:      # corner squares stay inside
                n += 0.1
            x, y = min(c for c, _ in cs) + w / 2, min(r for _, r in cs) + h / 2
            g = Polygon([(x + a * math.copysign(abs(math.cos(k)) ** (2 / n), math.cos(k)),
                          y + b * math.copysign(abs(math.sin(k)) ** (2 / n), math.sin(k)))
                         for k in [i * math.pi / 60 for i in range(120)]])
        elif ease:
            r = O.fix(g.buffer(-ease, resolution=10).buffer(ease, resolution=10))
            g = r if r.area > 0.8 * g.area else g
        g = _rough(g, rng, amp, 1.5)
    return O.fix(g.intersection(open_art(ctx.m).buffer(-0.02)))


def _first(ctx, spec, render):
    return spec is next(sp for _, _, sp in ctx.m.areas if sp.get("render") == render)


def _blobs(cv, ctx, g, rng, n, picks, size):
    """Soft translucent patches clipped to g; picks = [(colour, alpha), ...]."""
    cv.saveState()
    _clip(cv, ctx, g)
    for x, y in W._points_in(g, n, rng):
        col, a = rng.choice(picks)
        cv.setFillColor(col)
        cv.setFillAlpha(a)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(*size) * ctx.s, rng, 9, 0.35), fill=1, stroke=0)
    cv.restoreState()


def _lowink(cv, ctx, g, hatch=None, dash=None, lw=0.8):
    from layers import _hatch
    N.stroke_geom(cv, ctx, g, C["lowink_line"], lw, dash=dash)
    if hatch:
        _hatch(cv, ctx, N.gpath(cv, ctx, g), hatch, C["lowink_hatch"], lw=0.5, geom=g)


def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    rng = rng_for(ctx.m.key, "under%d" % idx)
    globals()["_" + spec["render"]](cv, ctx, g, spec, rng, lowink)


# ------------------------------------------------------------ rock and floor
def _hatch_marks(cv, ctx, zone, rng, step, color, lw, alpha, near=None):
    """Bundles of three or four parallel strokes, each bundle turned its own way."""
    pg = prep(zone)
    x0, y0, x1, y1 = zone.bounds
    cv.saveState()
    cv.setStrokeColor(color)
    cv.setStrokeAlpha(alpha)
    cv.setLineCap(1)
    p = cv.beginPath()
    y = max(-0.5, y0)
    while y < min(34.5, y1):
        x = max(-0.5, x0)
        while x < min(46.5, x1):
            cx, cy = x + rng.uniform(-0.12, 0.12) + step / 2, y + rng.uniform(-0.12, 0.12) + step / 2
            x += step
            if not pg.contains(Point(cx, cy)):
                continue
            a = rng.uniform(0, math.pi)
            ca, sa = math.cos(a), math.sin(a)
            n = rng.randint(3, 4)
            for k in range(n):
                v = (k - (n - 1) / 2) * 0.115
                L = step * rng.uniform(0.38, 0.56)
                q0, q1 = (cx + v * sa - L * ca, cy - v * ca - L * sa), (cx + v * sa + L * ca, cy - v * ca + L * sa)
                if near is not None and near.intersects(LineString([q0, q1])):
                    continue
                p.moveTo(*ctx.P(*q0))
                p.lineTo(*ctx.P(*q1))
        y += step
    cv.setLineWidth(lw)
    cv.drawPath(p, stroke=1, fill=0)
    cv.restoreState()


def _deep_rock(cv, ctx, g, spec, rng, lowink):
    """Solid rock: dark, hatched in the old map-maker's way round every wall."""
    t = tone(ctx.m)
    art = open_art(ctx.m)
    ext = O.fix(g.union(_boxes(next(cs for _, cs, sp in ctx.m.areas if sp is spec))))
    solid = O.fix(ext.difference(art))
    band = O.fix(art.buffer(0.95).difference(art).intersection(ext))
    if lowink:
        _hatch_marks(cv, ctx, band, rng, 0.46, C["lowink_line"], 0.7, 1.0, prep(art))
        return
    ST.fill(cv, ctx, ext, t["rock"])
    nz = O.Noise2D(rng_for(ctx.m.key, "rocknz"), 5.0, 3)
    cv.saveState()
    _clip(cv, ctx, ext)
    for x, y in W._points_in(solid, solid.area * 1.5, rng):
        v = nz(x, y)
        cv.setFillColor(t["light"] if v > 0.56 else t["deep"])
        cv.setFillAlpha(0.16 if v > 0.56 else 0.22)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.5, 1.3) * ctx.s, rng, 9, 0.35), fill=1, stroke=0)
    cv.restoreState()
    for d, a in ((1.3, 0.2), (2.2, 0.2), (3.4, 0.2)):                    # darker away from the caves
        ST.fill(cv, ctx, O.fix(ext.difference(art.buffer(d, resolution=6))), t["deep"], a)
    for d, a in ((0.95, 0.2), (0.55, 0.2)):
        ST.fill(cv, ctx, O.fix(art.buffer(d, resolution=6).intersection(ext)), t["light"], a)
    far = O.fix(solid.difference(art.buffer(1.0)))
    _hatch_marks(cv, ctx, far, rng, 0.85, BLACK, 0.7, 0.32)
    for x, y in W._points_in(far, far.area * 0.5, rng):
        W._pebble(cv, ctx, x, y, rng.choice((0.07, 0.1, 0.15, 0.22)), rng, rng.choice([t["light"], t["rock"]]), 0.6, False)
    _hatch_marks(cv, ctx, band, rng, 0.42, BLACK, 0.95, 0.75, prep(art))


def _cavern(cv, ctx, g, spec, rng, lowink):
    """Every open square at once, drawn at the first `cavern` area."""
    if not _first(ctx, spec, "cavern"):
        return
    m, t, art = ctx.m, tone(ctx.m), open_art(ctx.m)
    if lowink:
        ST.fill(cv, ctx, art, C["paper"])
        N.stroke_geom(cv, ctx, art, C["ink"], 1.9)
        return
    ST.fill(cv, ctx, art, t["floor"])
    nz = O.Noise2D(rng_for(m.key, "floornz"), 3.0, 2)
    cv.saveState()
    _clip(cv, ctx, art)
    for x, y in W._points_in(art, art.area * 3.2, rng):
        v = nz(x, y)
        col, a = (t["hi"], 0.3) if v > 0.56 else (t["lo"], 0.26) if v < 0.44 else (None, 0)
        if col is None:
            continue
        cv.setFillColor(col)
        cv.setFillAlpha(a)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.3, 0.8) * ctx.s, rng, 9, 0.35), fill=1, stroke=0)
    cv.restoreState()
    {"limestone": _flowstone, "mine": _dug_floor, "fungal": _sponge}[m.d["underground"]](cv, ctx, art, t, rng)
    ST.edge_wash(cv, ctx, art, t["shade"], 0.55, 0.5, 6)
    for d, a in ((0.4, 0.12), (0.28, 0.13), (0.15, 0.15)):               # shade under the north and west walls
        ST.fill(cv, ctx, O.fix(art.difference(translate(art, d, d * 1.15))), ST.SHADOW, a)
    foot = O.fix(art.buffer(-0.1))
    for poly in O.polygons(foot):                                         # loose stones along the walls
        for ring in [poly.exterior] + list(poly.interiors):
            k = 0.0
            while k < ring.length:
                p = ring.interpolate(k)
                k += rng.uniform(0.25, 1.5)
                if -0.4 < p.x < 46.4 and -0.4 < p.y < 34.4:
                    W._pebble(cv, ctx, p.x, p.y, rng.uniform(0.045, 0.13), rng, rng.choice(t["stone"]), 0.6)
    N.stroke_geom(cv, ctx, art, t["light"], 5.0, 0.55)
    ST.ink_outline(cv, ctx, art, rng, 2.7, BLACK, 0.95, 0.012)


def _flowstone(cv, ctx, art, t, rng):
    """Limestone: ripple rings of old pools, cracks and drip puddles."""
    inner = art.buffer(-0.3)
    for x, y in W._points_in(inner, art.area * 0.16, rng):
        n, a0, r = rng.randint(2, 4), rng.uniform(0, 6.3), rng.uniform(0.2, 0.5)
        for k in range(n):
            q = r * (1 + 0.42 * k)
            pts = [(x + q * math.cos(a0 + u), y + 0.72 * q * math.sin(a0 + u)) for u in [i * 0.26 for i in range(rng.randint(7, 15))]]
            for run in _inside(pts, inner):
                ST.ink_line(cv, ctx, run, 0.7, t["shade"], 0.38)
                ST.ink_line(cv, ctx, [(u + 0.03, v + 0.035) for u, v in run], 0.8, WHITE, 0.35)
    _cracks(cv, ctx, inner, rng, art.area * 0.5, 0.42)
    for x, y in W._points_in(inner, art.area * 0.22, rng):
        r = rng.uniform(0.07, 0.17)
        pud = O.fix(Polygon(W._stone_poly(x, y, r * 1.3, r, rng, rng.uniform(0, 3), 9, 0.15)))
        ST.fill(cv, ctx, pud, t["water"], 0.7)
        N.stroke_geom(cv, ctx, pud, t["shade"], 0.5, 0.5)
        N.polyline(cv, ctx, [(x - r * 0.6, y - r * 0.3), (x, y - r * 0.5)], WHITE, 0.8, 0.8)


def _dug_floor(cv, ctx, art, t, rng):
    """Mine: trodden dirt, chips of spoil and pick marks."""
    inner = art.buffer(-0.12)
    ST.dashes(cv, ctx, inner, rng, 7.0, t["shade"], 0.4, 0.7, 0.14)
    for x, y in W._points_in(inner, art.area * 5.0, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.018, 0.05), rng, rng.choice(t["stone"]), 0.35, False)
    for x, y in W._points_in(inner, art.area * 0.35, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.05, 0.09), rng, rng.choice(t["stone"]), 0.6)
    _cracks(cv, ctx, inner, rng, art.area * 0.22, 0.32)


def _sponge(cv, ctx, art, t, rng):
    """Spongy fungus mat: pores, threads and crowds of small caps."""
    inner = art.buffer(-0.15)
    _blobs(cv, ctx, art, rng, art.area * 1.0, [(H("#5f9d94"), 0.16), (H("#a875b8"), 0.15), (H("#5b527a"), 0.2)], (0.3, 0.9))
    cv.saveState()
    for x, y in W._points_in(inner, art.area * 9, rng):                  # pores
        r = rng.uniform(0.02, 0.055)
        X, Y = ctx.P(x, y)
        cv.setFillColor(t["shade"])
        cv.setFillAlpha(0.42)
        cv.ellipse(X - r * ctx.s, Y - r * 0.75 * ctx.s, X + r * ctx.s, Y + r * 0.75 * ctx.s, fill=1, stroke=0)
        cv.setStrokeColor(t["hi"])
        cv.setStrokeAlpha(0.6)
        cv.setLineWidth(0.5)
        cv.arc(X - r * ctx.s, Y - r * 0.8 * ctx.s, X + r * ctx.s, Y + r * 0.7 * ctx.s, 200, 140)
    cv.restoreState()
    for x, y in W._points_in(inner, art.area * 0.5, rng):                # threads
        a = rng.uniform(0, 6.3)
        pts = [(x, y)]
        for _ in range(rng.randint(4, 8)):
            a += rng.uniform(-0.6, 0.6)
            pts.append((pts[-1][0] + 0.16 * math.cos(a), pts[-1][1] + 0.16 * math.sin(a)))
        for run in _inside(pts, inner):
            ST.ink_line(cv, ctx, run, 0.8, H("#d9d0ea"), 0.4)
    keep = _boxes({c for c in open_cells(ctx.m) if ctx.m.kind[c] == "sponge"}).buffer(-0.1)
    pts = W._points_in(keep, keep.area * 0.75, rng)
    for x, y in sorted(pts, key=lambda p: p[1]):
        for _ in range(rng.randint(1, 4)):
            _cap(cv, ctx, x + rng.gauss(0, 0.13), y + rng.gauss(0, 0.13), rng.uniform(0.045, 0.12), rng)


def _cap(cv, ctx, x, y, r, rng, hue=None):
    """A small mushroom from above."""
    dark, light = CAPS[hue or rng.choice(("teal", "teal", "violet", "violet", "amber", "rose"))]
    _dot(cv, ctx, x + 0.35 * r, y + 0.45 * r, r, ST.SHADOW, 0, 0.35)
    _dot(cv, ctx, x, y, r, dark, 0.6)
    _dot(cv, ctx, x - 0.2 * r, y - 0.22 * r, 0.55 * r, light, 0, 0.6)
    for _ in range(3 if r > 0.07 else 0):
        a, d = rng.uniform(0, 6.3), rng.uniform(0.3, 0.75) * r
        _dot(cv, ctx, x + d * math.cos(a), y + d * math.sin(a), 0.13 * r, WHITE, 0, 0.8)


def _inside(pts, g):
    """Runs of a polyline that stay inside g."""
    pg = prep(g)
    out, run = [], []
    for p in pts:
        if pg.contains(Point(p)):
            run.append(p)
        else:
            if len(run) > 1:
                out.append(run)
            run = []
    if len(run) > 1:
        out.append(run)
    return out


def _cracks(cv, ctx, g, rng, n, alpha):
    for x, y in W._points_in(g, n, rng):
        a = rng.uniform(0, math.pi)
        pts = [(x, y)]
        for _ in range(rng.randint(2, 4)):
            a += rng.uniform(-0.8, 0.8)
            L = rng.uniform(0.1, 0.24)
            pts.append((pts[-1][0] + L * math.cos(a), pts[-1][1] + L * math.sin(a)))
        for run in _inside(pts, g):
            ST.ink_line(cv, ctx, run, 0.55, BLACK, alpha)


# ------------------------------------------------------------ water
def _dark_water(cv, ctx, g, spec, rng, lowink):
    """Cave water. Shallow areas draw as one sheet of water with the deep ones,
    at the first of them; a deep area then darkens its own part."""
    t = tone(ctx.m)
    if _first(ctx, spec, "dark_water"):
        parts = []
        for i, (_, a, sp, _) in enumerate(N.art(ctx.m)):
            if sp.get("render") == "dark_water":
                parts.append(_over(ctx, a, sp, rng_for(ctx.m.key, "water%d" % i), ease=0.95))
        g_all = O.fix(O.union(parts).buffer(0.12, resolution=6).buffer(-0.12, resolution=6))
        ctx.m._under_water = g_all
        if lowink:
            _lowink(cv, ctx, g_all, "waves")
        else:
            wet = O.fix(g_all.buffer(0.2).intersection(open_art(ctx.m)))
            ST.fill(cv, ctx, wet, t["shade"], 0.32)
            ST.fill(cv, ctx, g_all, t["water"])
            ST.edge_wash(cv, ctx, g_all, t["abyss"], 0.3, 0.35, 5)
            W._feather(cv, ctx, g_all.buffer(-0.45), t["abyss"], g_all, 0.2, 4, 0.28)
            for x, y in W._points_in(g_all.buffer(-0.08), g_all.area * 3.5, rng):
                W._pebble(cv, ctx, x, y, rng.uniform(0.03, 0.08), rng, rng.choice(t["stone"]), 0.3, False)
            for d, a in ((0.12, 0.75), (0.3, 0.5), (0.55, 0.4)):
                for poly in O.polygons(g_all.buffer(-d)):
                    pts = O.displace(O.densify(list(poly.exterior.coords), 0.12, False), rng, 0.03, 0.9, False)
                    W._broken_strokes(cv, ctx, pts, g_all, rng, WHITE, 1.0, a, 0.05 + d * 0.4, 1.1)
            ST.ink_outline(cv, ctx, g_all, rng, 1.3, H("#22424c"), 0.9, 0.01)
    if spec["kind"] == "water_deep":
        d = O.fix(_over(ctx, g, spec, rng, 0.08, 0.08, 0.95))
        if lowink:
            return _lowink(cv, ctx, d, "waves2", (4, 3))
        W._feather(cv, ctx, d, t["abyss"], ctx.m._under_water, 0.28, 6, 0.92)
        W._feather(cv, ctx, d.buffer(-0.5), BLACK, d, 0.25, 4, 0.35)
        for poly in O.polygons(d.buffer(-0.2)):
            pts = O.displace(O.densify(list(poly.exterior.coords), 0.12, False), rng, 0.05, 1.2, False)
            W._broken_strokes(cv, ctx, pts, None, rng, WHITE, 0.9, 0.4, 0.2, 1.3)
    if "curve" in spec and not lowink:                                       # current
        sp, nm = W._spine(spec)
        w = float(spec.get("width", 1.4))
        for off in (-0.26, 0.0, 0.24):
            pts = [(p[0] + n[0] * off * w, p[1] + n[1] * off * w) for p, n in zip(sp, nm)]
            W._broken_strokes(cv, ctx, O.displace(pts, rng, 0.06, 1.4, False), ctx.m._under_water.buffer(-0.1), rng, FOAM,
                              1.1, 0.7, 0.0, 1.3)


def _wet_rock(cv, ctx, g, spec, rng, lowink):
    """Slick rim of a pool: dark, with streaks of shine."""
    t = tone(ctx.m)
    g = _over(ctx, g, spec, rng, 0.14, 0.14, 1.0)
    if lowink:
        _lowink(cv, ctx, g, None, (2, 2))
        W._stipple(cv, ctx, g, rng, 9)
        return
    W._feather(cv, ctx, g, t["wet"], open_art(ctx.m), 0.15, 5, 0.85)
    ST.edge_wash(cv, ctx, g, t["shade"], 0.3, 0.3, 4)
    c = g.centroid
    for x, y in W._points_in(g.buffer(-0.1), g.area * 5, rng):
        a = math.atan2(y - c.y, x - c.x) + math.pi / 2
        L = rng.uniform(0.08, 0.2)
        N.polyline(cv, ctx, [(x - L * math.cos(a), y - L * math.sin(a)), (x + L * math.cos(a), y + L * math.sin(a))], WHITE,
                   rng.uniform(0.7, 1.5), 0.6)


def _glow_pool(cv, ctx, g, spec, rng, lowink):
    g = _over(ctx, g, spec, rng, 0.16, 0.16, 1.0)
    if lowink:
        return _lowink(cv, ctx, g, "waves")
    art = open_art(ctx.m)
    c = g.centroid
    for d, a in ((1.7, 0.09), (1.2, 0.12), (0.75, 0.16), (0.35, 0.22)):
        ST.fill(cv, ctx, O.fix(g.buffer(d, resolution=8).intersection(art)), H("#a4fff0"), a)
    ST.fill(cv, ctx, g, H("#4fc9bf"))
    for d, a in ((0.25, 0.3), (0.55, 0.35), (0.95, 0.4), (1.4, 0.45)):
        ST.fill(cv, ctx, g.buffer(-d, resolution=8), H("#c9fff4"), a)
    for d in (0.15, 0.45, 0.85, 1.25):
        for poly in O.polygons(g.buffer(-d)):
            pts = O.displace(O.densify(list(poly.exterior.coords), 0.12, False), rng, 0.05, 1.1, False)
            W._broken_strokes(cv, ctx, pts, None, rng, WHITE, 1.1, 0.75, 0.0, 1.0)
    for x, y in W._points_in(g.buffer(-0.1), g.area * 7, rng):
        _dot(cv, ctx, x, y, rng.uniform(0.012, 0.035), WHITE, 0, 0.9)
    ST.ink_outline(cv, ctx, g, rng, 1.4, H("#1b5f5f"), 0.95, 0.012)
    for poly in O.polygons(g.buffer(0.1)):
        k = 0.0
        while k < poly.exterior.length:
            p = poly.exterior.interpolate(k)
            k += rng.uniform(0.3, 0.9)
            if rng.random() < 0.5:
                W._pebble(cv, ctx, p.x, p.y, rng.uniform(0.06, 0.13), rng, rng.choice(tone(ctx.m)["stone"]), 0.7)
            else:
                _cap(cv, ctx, p.x, p.y, rng.uniform(0.06, 0.11), rng, "teal")


# ------------------------------------------------------------ ground cover
def spire(cv, ctx, x, y, r, rng, t, lowink=False):
    """One stalagmite from above: stepped rings up to a pale wet tip."""
    if lowink:
        for q in (1.0, 0.55):
            N.stroke_geom(cv, ctx, Point(x, y).buffer(r * q, resolution=5), C["lowink_line"], 0.6)
        return
    base = O.fix(Polygon(W._stone_poly(x, y, r, r * 0.92, rng, rng.uniform(0, 3), 10, 0.1)))
    sh = O.fix(MultiPoint(list(base.exterior.coords) + [(x + 1.5 * r, y + 1.75 * r)]).convex_hull)
    ST.fill(cv, ctx, sh, ST.SHADOW, 0.34)
    ST.fill(cv, ctx, base, t["stone"][2])
    ST.fill(cv, ctx, O.fix(base.difference(translate(base, -0.35 * r, -0.4 * r))), t["shade"], 0.5)
    N.stroke_geom(cv, ctx, base, C["ink"], 1.0)
    for q, col in ((0.68, t["stone"][1]), (0.42, t["stone"][0]), (0.2, WHITE)):
        g = O.fix(Polygon(W._stone_poly(x - 0.1 * r * (1 - q), y - 0.12 * r * (1 - q), r * q, r * q * 0.92, rng, 0, 9, 0.1)))
        ST.fill(cv, ctx, g, col)
        N.stroke_geom(cv, ctx, g, C["ink"], 0.55, 0.65)


def _stalagmites(cv, ctx, g, spec, rng, lowink):
    t = tone(ctx.m)
    g = _over(ctx, g, spec, rng, 0.02, 0.1)
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.7, dash=(3, 2))
    else:
        W._feather(cv, ctx, g, t["lo"], open_art(ctx.m), 0.2, 5, 0.5)
    put = []
    for x, y in W._points_in(g.buffer(-0.12), g.area * 30, rng):
        r = rng.choice((0.1, 0.13, 0.17, 0.22, 0.27))
        if all(math.hypot(x - a, y - b) > (r + q) * 1.06 for a, b, q in put):
            put.append((x, y, r))
    for x, y, r in sorted(put, key=lambda p: p[1]):
        spire(cv, ctx, x, y, r, rng, t, lowink)


def _rockfall(cv, ctx, g, spec, rng, lowink):
    """Fallen roof: angular blocks of every size on a skirt of grit."""
    t = tone(ctx.m)
    g = _over(ctx, g, spec, rng, 0.08, 0.14)
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.7, dash=(3, 2))
        for x, y in W._points_in(g, g.area * 3, rng):
            N.stroke_geom(cv, ctx, Polygon(W._stone_poly(x, y, 0.15, 0.11, rng, rng.uniform(0, 3), 6, 0.2)),
                          C["lowink_line"], 0.5)
        return
    W._feather(cv, ctx, g, t["lo"], open_art(ctx.m), 0.25, 5, 0.75)
    for x, y in W._points_in(g, g.area * 22, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.025, 0.06), rng, rng.choice(t["stone"]), 0.4, False)
    put = []
    for x, y in W._points_in(g.buffer(-0.12), g.area * 14, rng):
        put.append((rng.choice((0.09, 0.12, 0.16, 0.2, 0.26, 0.34)), x, y))
    for r, x, y in sorted(put):
        st = O.fix(Polygon(W._stone_poly(x, y, r, r * rng.uniform(0.62, 0.92), rng, rng.uniform(0, 3), 6, 0.17)))
        _slab(cv, ctx, st, rng.choice(t["stone"] + [t["light"]]), rng, 0.9, 0.05 + 0.1 * r, 0.05)


def _lichen(cv, ctx, g, spec, rng, lowink):
    """Every lichen path at once: firm ground under a pale crust."""
    if not _first(ctx, spec, "lichen"):
        return
    m = ctx.m
    g = O.union([_over(ctx, a, sp, rng_for(m.key, "lichen%d" % i)) for i, (_, a, sp, _) in enumerate(N.art(m))
                 if sp.get("render") == "lichen"])
    g = O.fix(g.buffer(0.3, resolution=6).buffer(-0.3, resolution=6).intersection(open_art(m).buffer(-0.02)))
    if lowink:
        _lowink(cv, ctx, g, None, (6, 3))
        W._stipple(cv, ctx, g, rng, 5)
        return
    W._feather(cv, ctx, g, H("#c7d79a"), open_art(m), 0.16, 5, 0.9)
    _blobs(cv, ctx, g, rng, g.area * 9, [(H("#e8f0c0"), 0.45), (H("#94b57c"), 0.42), (H("#7fb99f"), 0.36), (H("#a9b56f"), 0.4)], (0.1, 0.36))
    for x, y in W._points_in(g.buffer(-0.05), g.area * 7, rng):            # crusty rosettes
        r = rng.uniform(0.05, 0.16)
        a0 = rng.uniform(0, 6.3)
        pts = [(x + r * (1 + 0.28 * math.sin(5 * a + a0)) * math.cos(a), y + r * (1 + 0.28 * math.sin(5 * a + a0)) * math.sin(a))
               for a in [i * math.pi / 10 for i in range(20)]]
        W._poly_pts(cv, ctx, pts, fill=rng.choice([H("#eef4cf"), H("#d5e2a4"), H("#b7d3a0")]), stroke=H("#5e7a4c"), lw=0.55,
                    alpha=0.85, salpha=0.7)
    ST.edge_wash(cv, ctx, g, H("#5e7a4c"), 0.22, 0.35, 4)
    for poly in O.polygons(g):
        pts = O.densify(list(poly.exterior.coords), 0.12, False)
        W._broken_strokes(cv, ctx, pts, None, rng, H("#43583a"), 1.1, 0.75, -0.2, 1.0)


def _spores(cv, ctx, g, spec, rng, lowink):
    """Hazard: puffballs under a haze of drifting spores, marked with dots."""
    g = _over(ctx, g, spec, rng, 0.12, 0.2, 1.0)
    edge = C["lowink_line"] if lowink else H("#7a2f55")
    if lowink:
        W._stipple(cv, ctx, g, rng, 34, C["lowink_line"], 0.9)
    else:
        W._feather(cv, ctx, g, H("#d98aa8"), open_art(ctx.m), 0.35, 6, 0.55)
        put = []
        for x, y in W._points_in(g.buffer(-0.2), g.area * 5, rng):
            r = rng.choice((0.1, 0.14, 0.19, 0.26))
            if all(math.hypot(x - a, y - b) > (r + q) * 1.1 for a, b, q in put):
                put.append((x, y, r))
        for x, y, r in sorted(put, key=lambda p: p[1]):
            _dot(cv, ctx, x + 0.4 * r, y + 0.5 * r, r, ST.SHADOW, 0, 0.35)
            _dot(cv, ctx, x, y, r, H("#e9c3b4"), 0.9)
            _dot(cv, ctx, x - 0.2 * r, y - 0.22 * r, 0.62 * r, H("#fbeadf"), 0, 0.7)
            _dot(cv, ctx, x, y, 0.2 * r, H("#6b2f48"), 0.4)
        _blobs(cv, ctx, g, rng, g.area * 1.6, [(H("#ffd9e4"), 0.16), (H("#f6b2c8"), 0.14)], (0.4, 0.9))
        cv.saveState()
        for x, y in W._points_in(g, g.area * 46, rng):
            cv.setFillColor(rng.choice([H("#8c2f5c"), H("#fff2c9"), H("#c74f7f")]))
            cv.circle(*ctx.P(x, y), rng.uniform(0.7, 1.7), fill=1, stroke=0)
        cv.restoreState()
    N.stroke_geom(cv, ctx, g, edge, 1.5, 0.95, dash=(2, 5))


def _crevasse(cv, ctx, g, spec, rng, lowink):
    g = O.fix(g.intersection(open_art(ctx.m)))
    if lowink:
        from layers import _hatch
        N.stroke_geom(cv, ctx, g, C["ink"], 1.5)
        _hatch(cv, ctx, N.gpath(cv, ctx, g), "cross", C["lowink_line"], lw=0.5, spacing=0.14)
        return
    t = tone(ctx.m)
    ST.soft_shadow(cv, ctx, g, 0, 0, 0.35, 0.35, 5)
    ST.fill(cv, ctx, g, t["deep"])
    ST.rock_face(cv, ctx, g.buffer(-0.36), g, rng, t["light"], step=0.36)
    for d, a in ((0.3, 0.45), (0.42, 0.6), (0.55, 0.75)):
        ST.fill(cv, ctx, g.buffer(-d), BLACK, a)
    ST.ink_outline(cv, ctx, g, rng, 2.0, BLACK, 0.95, 0.015)


def _shrine_floor(cv, ctx, g, spec, rng, lowink):
    g = _boxes(next(cs for _, cs, sp in ctx.m.areas if sp is spec))
    if lowink:
        return _lowink(cv, ctx, g, None)
    _flags(cv, ctx, g, rng)
    ST.fill(cv, ctx, g, H("#6d6190"), 0.22)
    for x, y in W._points_in(g, g.area * 1.6, rng):
        _cap(cv, ctx, x, y, rng.uniform(0.03, 0.07), rng)


def _mountainside(cv, ctx, g, spec, rng, lowink):
    """Open hillside below the rock face at the mouth of the mine."""
    y0 = min(r for _, r in next(cs for _, cs, sp in ctx.m.areas if sp is spec))
    g = box(-1.5, y0, 47.5, 35.5)
    top = [(-1.5 + 0.35 * i, y0 + 0.42 + rng.uniform(-0.12, 0.2)) for i in range(142)]
    face = O.fix(Polygon([(-1.5, y0 - 0.02), (48.5, y0 - 0.02)] + top[::-1]))
    if lowink:
        ST.fill(cv, ctx, g, C["paper"])
        for i in range(0, len(top) - 1, 1):
            N.polyline(cv, ctx, [(top[i][0], y0), top[i]], C["lowink_line"], 0.6)
        N.polyline(cv, ctx, [(-1, y0), (47, y0)], C["ink"], 1.8)
        return
    ST.fill(cv, ctx, g, H("#a9b574"))
    _blobs(cv, ctx, g, rng, 260, [(H("#c6b98d"), 0.4), (H("#8ba05a"), 0.35), (H("#b8ad93"), 0.45)], (0.3, 0.9))
    for x, y in W._points_in(g, g.area * 5, rng):
        if rng.random() < 0.3:
            S.tuft(cv, *ctx.P(x, y), ctx.s, rng)
        else:
            W._pebble(cv, ctx, x, y, rng.uniform(0.03, 0.12), rng, rng.choice([H("#b7ab97"), H("#9c907c")]), 0.5)
    for k in range(3):
        ST.fill(cv, ctx, O.fix(face.buffer(0.1 + 0.14 * k)), ST.SHADOW, 0.12)
    ST.fill(cv, ctx, face, H("#7b6c5b"))
    _crag_face(cv, ctx, [(x, y0) for x, _ in top], top, rng, [H("#97866f"), H("#a08f7a"), H("#8b7b66")])
    N.polyline(cv, ctx, [(-1.5, y0), (47.5, y0)], BLACK, 2.6)
    for x, _y in W._points_in(box(0, 0, 46, 1), 46, rng):                    # boulders at the foot of the face
        S.boulder(cv, *ctx.P(x, y0 + rng.uniform(0.5, 0.8)), ctx.s, rng, r=rng.uniform(0.1, 0.24))


# ------------------------------------------------------------ layer 03 features
def draw_feature(cv, ctx, f):
    globals()["_f_" + f["type"]](cv, ctx, f, rng_for(ctx.m.key, "under_" + f["name"]))


def _bar(cv, ctx, a, b, w, fill, lw=0.9, shadow=0.0):
    """A squared beam from a to b."""
    g = LineString([a, b]).buffer(w / 2, cap_style=2)
    if shadow:
        ST.fill(cv, ctx, translate(g, shadow, shadow * 1.2), ST.SHADOW, 0.35)
    ST.fill(cv, ctx, g, fill)
    N.stroke_geom(cv, ctx, g, C["ink"], lw)
    dx, dy = b[0] - a[0], b[1] - a[1]
    L = math.hypot(dx, dy) or 1
    for k in (-0.2, 0.22):
        N.polyline(cv, ctx, [(a[0] - dy / L * w * k + dx * 0.06, a[1] + dx / L * w * k + dy * 0.06),
                             (b[0] - dy / L * w * k - dx * 0.06, b[1] + dx / L * w * k - dy * 0.06)], WOOD_DARK, 0.5, 0.7)
    return g


def _f_column(cv, ctx, f, rng):
    """Floor-to-ceiling dripstone column; blocks its square."""
    t = tone(ctx.m)
    x0, y0, x1, y1 = _rect(f)
    cx, cy, r = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) * 0.47
    for k in range(7):
        a = 2 * math.pi * k / 7 + rng.uniform(-0.3, 0.3)
        spire(cv, ctx, cx + r * 0.8 * math.cos(a), cy + r * 0.8 * math.sin(a), r * rng.uniform(0.22, 0.34), rng, t)
    g = O.fix(Polygon(W._stone_poly(cx, cy, r * 0.78, r * 0.74, rng, 0, 14, 0.09)))
    _slab(cv, ctx, g, t["stone"][1], rng, 1.5, 0.3, 0.09)
    for k in range(16):
        a = 2 * math.pi * k / 16 + rng.uniform(-0.12, 0.12)
        N.polyline(cv, ctx, [(cx + r * 0.36 * math.cos(a), cy + r * 0.36 * math.sin(a)),
                             (cx + r * 0.72 * math.cos(a), cy + r * 0.7 * math.sin(a))], C["ink"], 0.7, 0.6)
    top = O.fix(Polygon(W._stone_poly(cx, cy, r * 0.38, r * 0.36, rng, 0, 10, 0.1)))
    ST.fill(cv, ctx, top, t["stone"][0])
    N.stroke_geom(cv, ctx, top, C["ink"], 0.9, 0.8)


def _crag_face(cv, ctx, lip, foot, rng, tones):
    """Broken rock between a lip and its foot, seen from above: leaning facets in
    two courses, darker toward the foot."""
    n = len(lip) - 1
    i = 0
    prev = 0.0
    while i < n:
        j = min(n, i + rng.randint(1, 4))
        lean = rng.uniform(-0.14, 0.14) if j < n else 0.0

        def at(k, u, d):
            a, b = lip[k], foot[k]
            return a[0] + (b[0] - a[0]) * u + d * u, a[1] + (b[1] - a[1]) * u
        f0, f1 = rng.uniform(0.35, 0.65), rng.uniform(0.35, 0.65)
        m = rng.randint(i, j)
        col = rng.choice(tones)
        W._poly_pts(cv, ctx, [at(i, 0, 0), at(j, 0, 0), at(j, f1, lean), at(m, (f0 + f1) / 2 + 0.1, 0), at(i, f0, prev)], fill=col,
                    stroke=C["ink"], lw=0.8)
        W._poly_pts(cv, ctx, [at(i, f0, prev), at(m, (f0 + f1) / 2 + 0.1, 0), at(j, f1, lean), at(j, 1, lean), at(i, 1, prev)], fill=col,
                    stroke=C["ink"], lw=0.8)
        W._poly_pts(cv, ctx, [at(i, f0, prev), at(m, (f0 + f1) / 2 + 0.1, 0), at(j, f1, lean), at(j, 1, lean), at(i, 1, prev)],
                    fill=BLACK, alpha=rng.uniform(0.25, 0.45))
        prev = lean
        i = j


def _f_rope_drop(cv, ctx, f, rng):
    """A step in the floor, falling to the south: rock face, rope from a spike,
    and the stream going over (`fall: [x0, x1]`)."""
    t = tone(ctx.m)
    x0, y0, x1, y1 = _rect(f)
    art = open_art(ctx.m)
    lip = O.displace(O.densify([(x0 - 0.5, y0), (x1 + 0.5, y0)], 0.18, False), rng, 0.09, 1.3, False)
    foot = O.displace(O.densify([(x0 - 0.5, y0 + 0.66), (x1 + 0.5, y0 + 0.66)], 0.18, False), rng, 0.1, 1.0, False)
    face = O.fix(Polygon(lip + foot[::-1]).buffer(0).intersection(art))
    ST.fill(cv, ctx, O.fix(translate(face, 0, 0.3).intersection(art)), ST.SHADOW, 0.35)
    ST.fill(cv, ctx, face, t["light"])
    cv.saveState()
    _clip(cv, ctx, face)
    _crag_face(cv, ctx, lip, foot, rng, [t["light"], t["stone"][2], t["lo"]])
    cv.restoreState()
    N.polyline(cv, ctx, [p for p in lip if art.contains(Point(p))], BLACK, 2.6)
    N.polyline(cv, ctx, [p for p in foot if art.contains(Point(p))], C["ink"], 1.2, 0.8)
    if f.get("fall"):
        a, b = f["fall"]
        c, d = f.get("fall_foot", f["fall"])
        left = O.displace(O.densify([(a, y0 - 0.03), (c, y0 + 0.78)], 0.1, False), rng, 0.05, 0.4, False)
        right = O.displace(O.densify([(b, y0 - 0.03), (d, y0 + 0.78)], 0.1, False), rng, 0.05, 0.4, False)
        w = O.fix(Polygon(left + right[::-1]).buffer(0).intersection(art))
        ST.fill(cv, ctx, w, t["water"], 0.95)
        for _ in range(26):
            u, v = rng.uniform(0.05, 0.95), rng.uniform(0.0, 0.5)
            v1 = v + rng.uniform(0.2, 0.45)
            top, foot_x = a + (b - a) * u, c + (d - c) * u
            N.polyline(cv, ctx, [(top + (foot_x - top) * k, y0 + 0.75 * k) for k in (v, v1)], WHITE, rng.uniform(0.8, 1.8), 0.85)
        for x, y in W._points_in(box(c - 0.1, y0 + 0.6, d + 0.1, y0 + 1.0).intersection(art), 26, rng):
            _dot(cv, ctx, x, y, rng.uniform(0.04, 0.1), WHITE, 0, 0.7)
    rx = float(f["rope_at"])
    _dot(cv, ctx, rx, y0 - 0.42, 0.08, IRON, 1.0)
    rope = O.displace(O.densify([(rx, y0 - 0.42), (rx + 0.02, y0), (rx, y0 + 0.95)], 0.1, False), rng, 0.03, 0.7, False)
    N.polyline(cv, ctx, rope, C["ink"], 4.4)
    N.polyline(cv, ctx, rope, H("#d9bd84"), 2.6)
    N.polyline(cv, ctx, rope, H("#8a6a3a"), 1.0, 0.9, dash=(2, 2.4))
    coil = [(rx + 0.17 * (1 - u / 34) * math.cos(u * 0.5) + 0.02, y0 + 1.1 + 0.13 * (1 - u / 34) * math.sin(u * 0.5)) for u in range(28)]
    N.polyline(cv, ctx, coil, C["ink"], 3.6)
    N.polyline(cv, ctx, coil, H("#d9bd84"), 2.0)


def _f_webs(cv, ctx, f, rng):
    """`webs: [[x, y, radius, from, to], ...]` (degrees, clockwise from east) and
    `cocoons: [[x, y, length, angle], ...]`."""
    art = open_art(ctx.m)
    for x, y, R, a0, a1 in f.get("webs", []):
        n = max(3, int(abs(a1 - a0) / 17))
        spokes = [math.radians(a0 + (a1 - a0) * k / n + rng.uniform(-3, 3)) for k in range(n + 1)]
        ends = [R * rng.uniform(0.82, 1.08) for _ in spokes]
        lines = [[(x, y), (x + e * math.cos(a), y + e * math.sin(a))] for a, e in zip(spokes, ends)]
        k = 0.2
        while k < 1.0:
            for i in range(n):
                q0 = (x + k * ends[i] * math.cos(spokes[i]), y + k * ends[i] * math.sin(spokes[i]))
                q1 = (x + k * ends[i + 1] * math.cos(spokes[i + 1]), y + k * ends[i + 1] * math.sin(spokes[i + 1]))
                mid = ((q0[0] + q1[0]) / 2 * 0.88 + x * 0.12, (q0[1] + q1[1]) / 2 * 0.88 + y * 0.12)
                if rng.random() < 0.93:
                    lines.append([q0, ((q0[0] + mid[0]) / 2, (q0[1] + mid[1]) / 2), mid, ((q1[0] + mid[0]) / 2, (q1[1] + mid[1]) / 2), q1])
            k += 0.15
        ST.fill(cv, ctx, O.fix(Polygon([(x, y)] + [ln[1] for ln in lines[:n + 1]]).buffer(0).intersection(art)), WHITE, 0.2)
        for ln in lines:
            pts = O.densify(ln, 0.1, False)
            for run in _inside(pts, art):
                N.polyline(cv, ctx, [(u + 0.03, v + 0.04) for u, v in run], BLACK, 1.0, 0.3)
                N.polyline(cv, ctx, run, WHITE, 1.1, 0.95)
    for x, y, L, a in f.get("cocoons", []):
        g = rotate(O.fix(Polygon(W._stone_poly(x, y, L / 2, L / 5, rng, 0, 12, 0.06))), a)
        ST.soft_shadow(cv, ctx, g, 0.07, 0.09, 0.15, 0.4, 4)
        ST.fill(cv, ctx, g, H("#f1eee4"))
        N.stroke_geom(cv, ctx, g, C["ink"], 0.9)
        cv.saveState()
        _clip(cv, ctx, g)
        for k in range(9):
            u = -L / 2 + L * k / 8
            p = rotate(LineString([(x + u - 0.08, y - 0.3), (x + u + 0.1, y + 0.3)]), a, origin=(x, y))
            N.polyline(cv, ctx, list(p.coords), H("#8f8a7c"), 0.7, 0.8)
        cv.restoreState()


def _f_guano(cv, ctx, f, rng):
    """Droppings under a roost: `spots: [[x, y, radius], ...]`."""
    for x, y, R in f["spots"]:
        for _ in range(int(46 * R * R) + 8):
            a, d = rng.uniform(0, 6.3), R * math.sqrt(rng.random())
            r = rng.uniform(0.03, 0.1) * (1.2 - 0.6 * d / R)
            g = O.fix(Polygon(W._stone_poly(x + d * math.cos(a), y + d * math.sin(a), r * 1.2, r, rng, a, 7, 0.25)))
            ST.fill(cv, ctx, g, rng.choice([H("#f0ece0"), H("#d8d2c0"), H("#7f7560")]), 0.85)
            N.stroke_geom(cv, ctx, g, C["ink"], 0.4, 0.4)


# ---- mine
def track(pts, rad=1.4):
    """Centre line of a track: straight runs joined by eased bends."""
    P = [tuple(map(float, p)) for p in pts]
    out = [P[0]]
    for a, b, c in zip(P, P[1:], P[2:]):
        la, lc = math.dist(a, b), math.dist(b, c)
        d = min(rad, la * 0.5, lc * 0.5)
        q0 = (b[0] + (a[0] - b[0]) * d / la, b[1] + (a[1] - b[1]) * d / la)
        q1 = (b[0] + (c[0] - b[0]) * d / lc, b[1] + (c[1] - b[1]) * d / lc)
        out += [((1 - t) ** 2 * q0[0] + 2 * t * (1 - t) * b[0] + t * t * q1[0], (1 - t) ** 2 * q0[1] + 2 * t * (1 - t) * b[1] + t * t * q1[1])
                for t in [i / 10 for i in range(11)]]
    out.append(P[-1])
    return O.densify(out, 0.12, False)


GAUGE = 0.36             # drawn rail gauge, squares (the printed entrance has 8 mm)


def _f_rails(cv, ctx, f, rng):
    """`line: [[x, y], ...]`; `stop: true` puts a buffer beam at the far end;
    `under: <rockfall area>` lets the named rockfall lie over the track."""
    pts = track(f["line"])
    ln = LineString(pts)
    k, L = 0.12, ln.length
    while k < L:
        p, q = ln.interpolate(k), ln.interpolate(min(L, k + 0.05))
        if q.distance(p) < 1e-6:
            break
        k += 0.36
        tx, ty = (q.x - p.x) / q.distance(p), (q.y - p.y) / q.distance(p)
        h = 0.33 + rng.uniform(-0.03, 0.03)
        j = rng.uniform(-0.03, 0.03)
        _bar(cv, ctx, (p.x + ty * h + tx * j, p.y - tx * h + ty * j), (p.x - ty * h - tx * j, p.y + tx * h - ty * j), 0.13,
             rng.choice([WOOD, WOOD_DARK, H("#7d5a38")]), 0.6, 0.03)
    nm = O._normals(pts, False)
    for sg in (-1, 1):
        rail = [(p[0] + sg * GAUGE / 2 * n[0], p[1] + sg * GAUGE / 2 * n[1]) for p, n in zip(pts, nm)]
        N.polyline(cv, ctx, [(x + 0.025, y + 0.035) for x, y in rail], BLACK, 3.4, 0.35)
        N.polyline(cv, ctx, rail, C["ink"], 3.6)
        N.polyline(cv, ctx, rail, IRON, 2.2)
        N.polyline(cv, ctx, rail, IRON_LIGHT, 0.7)
    if f.get("stop"):
        p, n = pts[-1], nm[-1]
        _bar(cv, ctx, (p[0] + 0.42 * n[0], p[1] + 0.42 * n[1]), (p[0] - 0.42 * n[0], p[1] - 0.42 * n[1]), 0.2, WOOD, 1.2, 0.08)
    if f.get("under"):
        idx, g, sp = next((i, g, sp) for _, g, sp, i in N.art(ctx.m) if sp.get("name") == f["under"])
        _rockfall(cv, ctx, g, sp, rng_for(ctx.m.key, "under%d" % idx), False)


def _ore(cv, ctx, x, y, r, rng, glint=0.35):
    g = O.fix(Polygon(W._stone_poly(x, y, r, r * 0.85, rng, rng.uniform(0, 3), 6, 0.16)))
    _slab(cv, ctx, g, rng.choice([H("#5e564f"), H("#746a5f"), H("#4c4641")]), rng, 0.7, 0.03, 0.03)
    if rng.random() < glint:
        _dot(cv, ctx, x + rng.uniform(-0.3, 0.3) * r, y + rng.uniform(-0.3, 0.3) * r, r * 0.3, rng.choice([H("#f3c64f"), H("#9fe3e6")]), 0.4)


def _f_minecart(cv, ctx, f, rng):
    """Tub on four flanged wheels; `at: [x, y]`, `angle:` along the track, `tipped: true` spills it."""
    x, y = f["at"]
    a = math.radians(f.get("angle", 90))
    ca, sa = math.cos(a), math.sin(a)

    def P(u, v):
        return x + u * ca - v * sa, y + u * sa + v * ca

    def q(u0, v0, u1, v1):
        return Polygon([P(u0, v0), P(u1, v0), P(u1, v1), P(u0, v1)])
    for u in (-0.25, 0.25):
        _bar(cv, ctx, P(u, -0.3), P(u, 0.3), 0.06, IRON, 0.6)
        for v in (-0.27, 0.27):
            g = q(u - 0.11, v - 0.045, u + 0.11, v + 0.045)
            ST.fill(cv, ctx, g, IRON)
            N.stroke_geom(cv, ctx, g, C["ink"], 0.9)
    tub = q(-0.43, -0.29, 0.43, 0.29)
    ST.soft_shadow(cv, ctx, tub, 0.13, 0.17, 0.2, 0.5, 5)
    _slab(cv, ctx, tub, WOOD, rng, 1.6, 0.0, 0.04)
    for u in (-0.38, 0.38):
        N.polyline(cv, ctx, [P(u, -0.29), P(u, 0.29)], IRON, 3.0)
    ins = q(-0.33, -0.2, 0.33, 0.2)
    ST.fill(cv, ctx, ins, H("#33271b"))
    N.stroke_geom(cv, ctx, ins, C["ink"], 1.0)
    if f.get("load", True):
        for _ in range(16):
            _ore(cv, ctx, *P(rng.uniform(-0.25, 0.25), rng.uniform(-0.13, 0.13)), rng.uniform(0.06, 0.1), rng)


def _f_timbers(cv, ctx, f, rng):
    """Timber sets along a gallery: `line: [[x, y], [x, y]]` is its centre line,
    `span:` its width, `every:` the spacing. Posts stand at the walls."""
    (x0, y0), (x1, y1) = f["line"]
    L = math.dist((x0, y0), (x1, y1))
    tx, ty = (x1 - x0) / L, (y1 - y0) / L
    h = float(f.get("span", 2)) / 2
    k = 0.0
    while k <= L + 1e-6:
        cx, cy = x0 + tx * k, y0 + ty * k
        a, b = (cx - ty * (h + 0.06), cy + tx * (h + 0.06)), (cx + ty * (h + 0.06), cy - tx * (h + 0.06))
        cap = LineString([a, b]).buffer(0.1, cap_style=2)
        ST.fill(cv, ctx, translate(cap, 0.14, 0.18), ST.SHADOW, 0.3)
        ST.fill(cv, ctx, cap, WOOD, 0.72)                                   # the cap is overhead: figures pass below
        N.stroke_geom(cv, ctx, cap, C["ink"], 1.0, 0.85)
        ST.ink_line(cv, ctx, ST.wobble([(a[0] * 0.93 + b[0] * 0.07, a[1] * 0.93 + b[1] * 0.07),
                                        (b[0] * 0.93 + a[0] * 0.07, b[1] * 0.93 + a[1] * 0.07)], rng, 0.02), 0.6, WOOD_DARK, 0.8)
        for (px, py), sg in ((a, 1), (b, -1)):
            px, py = px + sg * ty * 0.06, py - sg * tx * 0.06
            g = box(px - 0.13, py - 0.13, px + 0.13, py + 0.13)
            _slab(cv, ctx, g, WOOD_LIGHT, rng, 1.2, 0.05, 0.03)
            N.stroke_geom(cv, ctx, Point(px, py).buffer(0.07), WOOD_DARK, 0.6)
        k += float(f.get("every", 3))


def _f_mine_shaft(cv, ctx, f, rng):
    """Vertical shaft with a timber collar; `ladder: n|s|e|w` hangs a ladder on that side."""
    x0, y0, x1, y1 = _rect(f)
    ST.soft_shadow(cv, ctx, box(x0, y0, x1, y1), 0, 0, 0.3, 0.4, 5)
    ST.fill(cv, ctx, box(x0, y0, x1, y1), H("#4a3b2c"))
    t = 0.2
    n = 8
    for k in range(n):                                                   # the walls fall away into the dark
        d = t + 0.6 * k / n
        ST.fill(cv, ctx, box(x0 + d, y0 + d, x1 - d, y1 - d), BLACK, 0.34)
    for a, b in ((x0, y0), (x1, y0), (x0, y1), (x1, y1)):
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        N.polyline(cv, ctx, [(a + (cx - a) * 0.2, b + (cy - b) * 0.2), (a + (cx - a) * 0.62, b + (cy - b) * 0.62)], H("#8a745a"), 0.9, 0.5)
    if f.get("ladder"):
        lx = (x0 + x1) / 2
        for sg in (-1, 1):
            N.polyline(cv, ctx, [(lx + sg * 0.2, y0 - 0.12), (lx + sg * 0.13, y0 + 1.25)], C["ink"], 4.6)
            N.polyline(cv, ctx, [(lx + sg * 0.2, y0 - 0.12), (lx + sg * 0.13, y0 + 1.25)], WOOD_LIGHT, 2.8)
        for k in range(7):
            v = y0 + 0.08 + 0.18 * k
            w = 0.2 - 0.05 * (v - y0)
            N.polyline(cv, ctx, [(lx - w, v), (lx + w, v)], C["ink"], 3.6)
            N.polyline(cv, ctx, [(lx - w, v), (lx + w, v)], WOOD_LIGHT, 2.0)
        ST.fill(cv, ctx, box(lx - 0.3, y0 + 0.75, lx + 0.3, y0 + 1.3), BLACK, 0.55)
    for a, b in (((x0, y0 + t / 2), (x1, y0 + t / 2)), ((x0, y1 - t / 2), (x1, y1 - t / 2)),
                 ((x0 + t / 2, y0), (x0 + t / 2, y1)), ((x1 - t / 2, y0), (x1 - t / 2, y1))):
        if f.get("ladder") and a[1] == b[1] == y0 + t / 2:
            mid = (x0 + x1) / 2
            _bar(cv, ctx, a, (mid - 0.3, a[1]), t, WOOD, 1.1)
            _bar(cv, ctx, (mid + 0.3, a[1]), b, t, WOOD, 1.1)
            continue
        _bar(cv, ctx, a, b, t, WOOD, 1.1)


def _star(cv, ctx, x, y, r, col=WHITE):
    p = [(x + (r if k % 2 == 0 else r * 0.2) * math.cos(k * math.pi / 4), y + (r if k % 2 == 0 else r * 0.2) * math.sin(k * math.pi / 4))
         for k in range(8)]
    W._poly_pts(cv, ctx, p, fill=col, alpha=0.95)


def _f_ore_vein(cv, ctx, f, rng):
    """Ore showing in a wall: `line: [[x, y], ...]` along the rock."""
    ln = LineString(f["line"])
    solid = O.fix(box(-1, -1, 47, 35).difference(open_art(ctx.m)))
    k = 0.0
    while k < ln.length:
        p = ln.interpolate(k)
        k += rng.uniform(0.07, 0.17)
        x, y = p.x + rng.gauss(0, 0.13), p.y + rng.gauss(0, 0.13)
        if not solid.contains(Point(x, y)):
            continue
        r = rng.uniform(0.04, 0.13)
        g = O.fix(Polygon(W._stone_poly(x, y, r, r * 0.75, rng, rng.uniform(0, 3), 6, 0.15)))
        ST.fill(cv, ctx, g, rng.choice([H("#f0bf45"), H("#ffdd7a"), H("#c98f2b"), H("#8fdfe4")]))
        N.stroke_geom(cv, ctx, g, C["ink"], 0.7)
        ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.03, 0.03))), WHITE, 0.5)
    k = 0.3
    while k < ln.length:
        p = ln.interpolate(k)
        k += rng.uniform(0.5, 1.1)
        _star(cv, ctx, p.x + rng.gauss(0, 0.14), p.y + rng.gauss(0, 0.14), rng.uniform(0.1, 0.2))


def _f_ore_heap(cv, ctx, f, rng):
    """`heaps: [[x, y, radius], ...]`: piles of broken ore."""
    for x, y, R in f["heaps"]:
        ST.soft_shadow(cv, ctx, Point(x, y).buffer(R * 0.9), 0.08, 0.1, 0.2, 0.45, 4)
        pts = sorted([(rng.uniform(0, 1) ** 0.6, rng.uniform(0, 6.3)) for _ in range(int(120 * R * R) + 10)], reverse=True)
        for d, a in pts:
            _ore(cv, ctx, x + d * R * math.cos(a), y + d * R * 0.9 * math.sin(a), rng.uniform(0.07, 0.13) * (1.25 - 0.5 * d), rng, 0.22)


def _f_office(cv, ctx, f, rng):
    """The foreman's room: plank floor, desk with a ledger, cot, shelves, strongbox."""
    x0, y0, x1, y1 = _rect(f)
    g = box(x0 + 0.05, y0 + 0.05, x1 - 0.05, y1 - 0.05)
    ST.fill(cv, ctx, g, H("#5a4029"))
    y = y0 + 0.05
    while y < y1 - 0.1:
        x = x0 + 0.05
        while x < x1 - 0.06:
            w = min(x1 - 0.05 - x, rng.uniform(1.1, 2.2))
            p = box(x + 0.012, y + 0.012, x + w - 0.012, min(y + 0.312, y1 - 0.05))
            ST.fill(cv, ctx, p, rng.choice([H("#a97c4e"), H("#9b7044"), H("#b58a5a"), H("#8f673f")]))
            N.stroke_geom(cv, ctx, p, C["ink"], 0.5, 0.7)
            ST.ink_line(cv, ctx, ST.wobble([(x + 0.1, y + 0.16), (x + w - 0.1, y + 0.16)], rng, 0.03), 0.4, WOOD_DARK, 0.5)
            x += w
        y += 0.325
    ST.edge_wash(cv, ctx, g, ST.SHADOW, 0.4, 0.4, 5)
    desk = box(x0 + 1.35, y0 + 1.3, x0 + 2.75, y0 + 1.95)
    _slab(cv, ctx, desk, H("#7a5230"), rng, 1.4, 0.13, 0.05)
    led = rotate(box(x0 + 1.75, y0 + 1.42, x0 + 2.2, y0 + 1.76), -8)
    ST.fill(cv, ctx, led, H("#f2ead2"))
    N.stroke_geom(cv, ctx, led, C["ink"], 0.8)
    for k in range(4):
        N.polyline(cv, ctx, [(x0 + 1.79, y0 + 1.52 + 0.05 * k), (x0 + 1.94, y0 + 1.5 + 0.05 * k)], C["ink"], 0.5, 0.7)
    _dot(cv, ctx, x0 + 2.52, y0 + 1.55, 0.09, H("#f2d36b"), 1.0)
    _slab(cv, ctx, box(x0 + 1.85, y0 + 2.12, x0 + 2.25, y0 + 2.5), H("#8d6239"), rng, 1.1, 0.07, 0.04)       # stool
    cot = box(x0 + 0.2, y0 + 0.25, x0 + 1.0, y0 + 1.95)
    _slab(cv, ctx, cot, H("#7a5230"), rng, 1.3, 0.12, 0.05)
    ST.fill(cv, ctx, box(x0 + 0.27, y0 + 0.75, x0 + 0.93, y0 + 1.88), H("#7c4a42"))
    N.stroke_geom(cv, ctx, box(x0 + 0.27, y0 + 0.75, x0 + 0.93, y0 + 1.88), C["ink"], 0.8)
    pil = box(x0 + 0.32, y0 + 0.33, x0 + 0.88, y0 + 0.66)
    ST.fill(cv, ctx, pil, H("#e6ddc6"))
    N.stroke_geom(cv, ctx, pil, C["ink"], 0.8)
    shelf = box(x0 + 0.7, y1 - 0.45, x1 - 0.9, y1 - 0.12)
    _slab(cv, ctx, shelf, H("#7a5230"), rng, 1.2, 0.1, 0.04)
    x = x0 + 0.8
    while x < x1 - 1.05:
        w = rng.uniform(0.08, 0.2)
        b = box(x, y1 - 0.39, x + w, y1 - 0.2)
        ST.fill(cv, ctx, b, rng.choice([H("#8d3f38"), H("#3f5f74"), H("#d9c9a0"), H("#6f7a45")]))
        N.stroke_geom(cv, ctx, b, C["ink"], 0.6)
        x += w + 0.04
    chest = box(x1 - 0.95, y0 + 0.3, x1 - 0.3, y0 + 0.75)
    _slab(cv, ctx, chest, H("#6e4c2c"), rng, 1.3, 0.12, 0.05)
    for u in (0.18, 0.47):
        N.polyline(cv, ctx, [(x1 - 0.95 + u, y0 + 0.3), (x1 - 0.95 + u, y0 + 0.75)], IRON, 2.6)
    _dot(cv, ctx, x1 - 0.625, y0 + 0.6, 0.05, H("#d9ae45"), 0.7)


def mine_entrance(cv, ctx, b, top):
    """The printed `mtn_mine_entrance` (2 x 2): rock face over the back half, adit on
    the right with the track running out, headframe and shaft front left, spoil front
    right. `top` draws the closed view of layer 05, else the plan of layer 22."""
    from mapdata import building_nw
    c0, r0 = building_nw(b)
    rng = rng_for(ctx.m.key, "mine_entrance")
    x0, y0 = float(c0), float(r0)
    g = box(x0 + 0.03, y0 + 0.03, x0 + 1.97, y0 + 1.97)
    cv.saveState()
    _clip(cv, ctx, g)
    ST.fill(cv, ctx, g, H("#b0a083"))
    for x, y in W._points_in(g, 190, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.02, 0.06), rng, rng.choice([H("#c9bb9f"), H("#8f8168"), H("#a2947b")]), 0.35, False)
    tx = x0 + 1.315
    _f_rails(cv, ctx, {"line": [[tx, y0 + 2.2], [tx, y0 - 0.2]]}, rng)
    crag = O.fix(Polygon([(x0 - 0.2, y0 - 0.2), (x0 + 2.2, y0 - 0.2), (x0 + 2.2, y0 + 0.9), (x0 + 1.86, y0 + 1.02), (x0 + 1.72, y0 + 0.95),
                          (x0 + 0.92, y0 + 0.95), (x0 + 0.72, y0 + 1.04), (x0 + 0.3, y0 + 0.9), (x0 - 0.2, y0 + 0.98)]))
    if not top:                                                    # cut open: the adit runs through the rock
        crag = O.fix(crag.difference(box(tx - 0.39, y0 - 0.3, tx + 0.39, y0 + 1.2)))
    ST.soft_shadow(cv, ctx, crag, 0.1, 0.16, 0.2, 0.5, 5)
    ST.fill(cv, ctx, crag, H("#8b7c68"))
    for x, y in sorted(W._points_in(crag, 60, rng), key=lambda p: p[1]):
        st = O.fix(O.fix(Polygon(W._stone_poly(x, y, rng.uniform(0.12, 0.26), rng.uniform(0.09, 0.18), rng, rng.uniform(0, 3), 6, 0.16)))
                   .intersection(crag))
        if not st.is_empty:
            _slab(cv, ctx, st, rng.choice([H("#a39480"), H("#8b7c68"), H("#75674f"), H("#b3a58f")]), rng, 0.8, 0.0, 0.04)
    N.stroke_geom(cv, ctx, crag, C["ink"], 1.7)
    for y in ((y0 + 0.97,) if top else (y0 + 0.97, y0 + 0.5, y0 + 0.08)):          # timber sets of the adit
        _bar(cv, ctx, (tx - 0.46, y), (tx + 0.46, y), 0.14, WOOD, 1.1, 0.05)
        for sg in (-1, 1):
            _slab(cv, ctx, box(tx + sg * 0.42 - 0.08, y - 0.09, tx + sg * 0.42 + 0.08, y + 0.09), WOOD_LIGHT, rng, 1.0, 0.0, 0.03)
    hx, hy = x0 + 0.43, y0 + 1.5                                   # shaft collar and headframe
    ST.fill(cv, ctx, box(hx - 0.2, hy - 0.2, hx + 0.2, hy + 0.2), BLACK)
    for a, q in (((-0.24, -0.2), (0.24, -0.2)), ((-0.24, 0.2), (0.24, 0.2)), ((-0.2, -0.24), (-0.2, 0.24)), ((0.2, -0.24), (0.2, 0.24))):
        _bar(cv, ctx, (hx + a[0], hy + a[1]), (hx + q[0], hy + q[1]), 0.08, WOOD, 0.8)
    for a in (-0.3, 0.3):
        _bar(cv, ctx, (hx + a, hy - 0.34), (hx + a * 0.4, hy), 0.06, WOOD_DARK, 0.7)
        _bar(cv, ctx, (hx + a, hy + 0.34), (hx + a * 0.4, hy), 0.06, WOOD_DARK, 0.7)
    N.stroke_geom(cv, ctx, Point(hx, hy).buffer(0.13), IRON, 2.6)
    _dot(cv, ctx, hx, hy, 0.04, IRON_LIGHT, 0.7)
    _f_ore_heap(cv, ctx, {"heaps": [[x0 + 1.8, y0 + 1.72, 0.24]]}, rng)
    cv.restoreState()
    N.stroke_geom(cv, ctx, g, C["ink"], 1.6)


# ---- fungal cavern
def _f_giant_mushroom(cv, ctx, f, rng):
    """Stalk that fills its squares (`rect`), under a translucent cap `hang`
    squares wider all round (figures and grid stay readable below it)."""
    x0, y0, x1, y1 = _rect(f)
    cx, cy, R = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2
    dark, light = CAPS[f.get("hue", "teal")]
    pts = []
    for k in range(36):                                                   # flared foot, close to the full footprint
        a = 2 * math.pi * k / 36
        sq = 1 / max(abs(math.cos(a)), abs(math.sin(a)))
        pts.append((cx + R * (0.86 + 0.32 * (sq - 1) + 0.05 * math.sin(6 * a + R)) * math.cos(a),
                    cy + R * (0.86 + 0.32 * (sq - 1) + 0.05 * math.sin(6 * a + R)) * math.sin(a)))
    foot = O.fix(Polygon(pts))
    cap = O.poly_outline(O.blob_points((cx, cy), R + float(f.get("hang", 0.7)), rng, 11, 0.06), rng, 0.05, 1.6)
    ST.soft_shadow(cv, ctx, cap, 0.35, 0.45, 0.5, 0.4, 6)
    _slab(cv, ctx, foot, H("#d9cfc4"), rng, 1.6, 0.1, 0.1)
    for k in range(int(26 * R)):
        a = 2 * math.pi * k / int(26 * R) + rng.uniform(-0.05, 0.05)
        N.polyline(cv, ctx, [(cx + R * 0.45 * math.cos(a), cy + R * 0.45 * math.sin(a)),
                             (cx + R * rng.uniform(0.74, 0.9) * math.cos(a), cy + R * rng.uniform(0.74, 0.9) * math.sin(a))], H("#6d5f63"), 0.8, 0.65)
    ST.fill(cv, ctx, Point(cx, cy).buffer(R * 0.5), H("#f4ecdf"))
    N.stroke_geom(cv, ctx, Point(cx, cy).buffer(R * 0.5), C["ink"], 1.0, 0.7)
    ST.fill(cv, ctx, cap, dark, 0.4)
    Rc = R + float(f.get("hang", 0.7))
    for q in (0.85, 0.65, 0.45, 0.25):
        ST.fill(cv, ctx, Point(cx - 0.12 * Rc * (1 - q), cy - 0.14 * Rc * (1 - q)).buffer(Rc * q * 0.93), light, 0.09)
    ST.edge_wash(cv, ctx, cap, dark, 0.3, 0.55, 4)
    for k in range(int(20 * Rc)):                                         # gills showing at the rim
        a = 2 * math.pi * k / int(20 * Rc)
        N.polyline(cv, ctx, [(cx + Rc * 0.84 * math.cos(a), cy + Rc * 0.84 * math.sin(a)),
                             (cx + Rc * 0.95 * math.cos(a), cy + Rc * 0.95 * math.sin(a))], C["ink"], 0.55, 0.45)
    put = []
    for x, y in W._points_in(cap.buffer(-0.35), cap.area * 5, rng):
        r = rng.uniform(0.07, 0.19)
        if all(math.hypot(x - a, y - b) > (r + q) * 1.5 for a, b, q in put):
            put.append((x, y, r))
    for x, y, r in put:
        g = O.fix(Polygon(W._stone_poly(x, y, r, r * 0.85, rng, rng.uniform(0, 3), 9, 0.1)))
        ST.fill(cv, ctx, g, light, 0.8)
        N.stroke_geom(cv, ctx, g, dark, 0.9, 0.9)
    ST.ink_outline(cv, ctx, cap, rng, 1.9, C["ink"], 0.95, 0.012)


def _f_natural_bridge(cv, ctx, f, rng):
    """A rib of rock over the crevasse, one square wide (north-south)."""
    t = tone(ctx.m)
    x0, y0, x1, y1 = _rect(f)
    left = O.displace(O.densify([(x0 + 0.03, y0), (x0 + 0.03, y1)], 0.15, False), rng, 0.05, 1.0, False)
    right = O.displace(O.densify([(x1 - 0.03, y0), (x1 - 0.03, y1)], 0.15, False), rng, 0.05, 1.0, False)
    g = O.fix(Polygon(left + right[::-1]))
    gap = N.named_art(ctx.m, f["over"])
    g = O.fix(g.intersection(gap.buffer(0.35)))
    ST.fill(cv, ctx, O.fix(translate(g, 0.2, 0.12).intersection(gap)), BLACK, 0.6)
    _slab(cv, ctx, g, t["stone"][0], rng, 1.8, 0.0, 0.1)
    ST.dashes(cv, ctx, g, rng, 7, t["shade"], 0.55, 0.8, 0.13)
    cr = f.get("cracked")
    for _ in range(9 if cr else 3):
        y = rng.uniform(g.bounds[1] + 0.2, g.bounds[3] - 0.2)
        x = rng.choice((x0 + 0.05, x1 - 0.4))
        for run in _inside([(x, y), (x + 0.16, y + 0.07), (x + 0.26, y - 0.04), (x + 0.4, y + 0.05)], g):
            ST.ink_line(cv, ctx, run, 1.1 if cr else 0.7, BLACK, 0.85)


def _f_shrine_altar(cv, ctx, f, rng):
    """Cracked altar slab with a fallen idol's plinth and guttering candles."""
    x0, y0, x1, y1 = _rect(f)
    _slab(cv, ctx, box(x0 + 0.05, y0 + 0.1, x1 - 0.05, y1 - 0.1), H("#7d758c"), rng, 1.3, 0.16, 0.07)
    top = box(x0 + 0.18, y0 + 0.2, x1 - 0.18, y1 - 0.2)
    _slab(cv, ctx, top, H("#a49cb2"), rng, 1.1, 0.05, 0.05)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    ST.ink_line(cv, ctx, ST.wobble([(cx + 0.25, y0 + 0.2), (cx + 0.12, cy), (cx + 0.3, y1 - 0.2)], rng, 0.05), 1.7)
    N.stroke_geom(cv, ctx, Point(cx - 0.3, cy).buffer(0.17), C["ink"], 1.0, 0.8)
    for k in range(6):
        a = k * math.pi / 3
        N.polyline(cv, ctx, [(cx - 0.3, cy), (cx - 0.3 + 0.17 * math.cos(a), cy + 0.17 * math.sin(a))], C["ink"], 0.9, 0.7)
    for x, y in ((x0 + 0.26, y0 + 0.28), (x1 - 0.26, y0 + 0.3), (x1 - 0.3, y1 - 0.29)):
        ST.glow(cv, ctx, x, y, 0.35, H("#ffd27a"), 0.4, 4)
        _dot(cv, ctx, x, y, 0.055, H("#f6ecd2"), 0.8)
        _dot(cv, ctx, x, y, 0.022, H("#e8792b"))


# ------------------------------------------------------------ layer 06
def draw_elevation(cv, ctx, arrow):
    from maplib.text import FONT_B, halo_text
    m = ctx.m
    if not m.d.get("underground"):
        return
    for f in m.features:
        if f["type"] in ("rope_drop", "mine_shaft"):
            x0, y0, x1, y1 = _rect(f)
        if f["type"] == "rope_drop":
            N.polyline(cv, ctx, [(x0, y0), (x1, y0)], C["bank_line"], 3.0)
            cv.setStrokeColor(C["bank_line"])
            cv.setFillColor(C["bank_line"])
            cv.setLineWidth(1.4)
            for k in range(int(x1 - x0)):
                arrow(cv, ctx, x0 + k + 0.5, y0 - 0.3, x0 + k + 0.5, y0 + 0.75)
        elif f["type"] == "mine_shaft":
            N.stroke_geom(cv, ctx, box(x0, y0, x1, y1), C["bank_line"], 2.4, dash=(6, 3))
            halo_text(cv, *ctx.P((x0 + x1) / 2, (y0 + y1) / 2 + 0.55), "%d ft deep" % f.get("depth", 30), size=12, font=FONT_B,
                      align="center")
    for _, g, sp, _ in N.art(m):
        if sp.get("render") == "crevasse":
            N.stroke_geom(cv, ctx, O.fix(g.intersection(open_art(m))), C["bank_line"], 2.4, dash=(6, 3))
            for x, y in sp.get("depth_at", []):
                halo_text(cv, *ctx.P(x, y + 0.08), "%d ft deep" % sp.get("depth", 20), size=12, font=FONT_B, align="center")


# ------------------------------------------------------------ layer 07
def dark_zones(m):
    """(bright, dim, dark) inside the caves. `lights:` take a point (`at`) or a lit
    terrain area (`area`, radii measured from its edge); rock and features with
    `blocks_sight` stop light. `dim: {areas: [...]}` adds areas in dim light (daylight
    at a cave mouth). All the rest is dark."""
    L = m.d["lighting"]
    art = open_art(m)
    walls = [_rect(f) for f in m.features if f.get("blocks_sight")]
    solid = [(c, r) for c in range(46) for r in range(34) if m.kind[(c, r)] == "rock_wall"]
    bright, lit = Polygon(), Polygon()
    for lt in L.get("lights", []):
        if "area" in lt:
            src = _boxes(next(cs for _, cs, sp in m.areas if sp.get("name") == lt["area"]))
            lx, ly = src.centroid.x, src.centroid.y
        else:
            lx, ly = lt["at"]
            src = Point(lx, ly)
        full = src.buffer(float(lt["dim"]), resolution=32)
        near = full.bounds
        shades = []
        for x0, y0, x1, y1 in walls + [(c + 0.12, r + 0.12, c + 0.88, r + 0.88) for c, r in solid]:
            if x1 < near[0] or x0 > near[2] or y1 < near[1] or y0 > near[3]:
                continue
            cs = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            shades.append(MultiPoint(cs + [(lx + (x - lx) * 60, ly + (y - ly) * 60) for x, y in cs]).convex_hull)
        seen = O.fix(full.difference(O.union(shades))).intersection(art)
        # light reaches the drawn wall between two shaded squares, not slivers in the rock
        seen = O.fix(O.union([p for p in O.polygons(O.fix(seen)) if p.area > 0.05]))
        lit = O.fix(lit.union(seen))
        bright = O.fix(bright.union(seen.intersection(src.buffer(float(lt["bright"]), resolution=32))))
    for f in m.features:                   # the stalk that stops the light is itself lit
        if f["type"] == "giant_mushroom" and f.get("blocks_sight"):
            foot = box(*_rect(f)).buffer(0.02, join_style=2)
            if foot.intersects(bright):
                bright = O.fix(bright.union(foot))
            elif foot.intersects(lit):
                lit = O.fix(lit.union(foot))
    dim = O.fix(lit.difference(bright))
    names = (L.get("dim") or {}).get("areas", [])
    if names:
        cells = set()
        for _, cs, sp in m.areas:
            if sp.get("name") in names:
                cells |= cs
        g = O.fix(_boxes(cells).buffer(0.42, join_style=2).intersection(art).difference(_boxes(open_cells(m) - cells)))
        dim = O.fix(dim.union(g).difference(bright))
    return bright, dim, O.fix(art.difference(bright).difference(dim))


def draw_dark(cv, ctx, hatch):
    bright, dim, dark = dark_zones(ctx.m)
    for g, a, style, sp, lw in ((dim, 0.24, "diag", 0.25, 0.7), (dark, 0.55, "diag_dense", 0.12, 0.6)):
        if g.is_empty:
            continue
        ST.fill(cv, ctx, g, NIGHT, a)
        hatch(cv, ctx, N.gpath(cv, ctx, g), style, Color(0.08, 0.08, 0.18), lw=lw, spacing=sp)
    lights = ctx.m.d["lighting"].get("lights", [])
    for lt in lights:
        if "area" in lt:
            src = _boxes(next(cs for _, cs, sp in ctx.m.areas if sp.get("name") == lt["area"]))
            x, y = src.centroid.x, src.centroid.y
            r = float(lt["dim"]) + 1.5
        else:
            (x, y), r = lt["at"], float(lt["dim"])
        cv.saveState()
        _clip(cv, ctx, O.fix(bright.union(dim)))
        ST.glow(cv, ctx, x, y, r, H(lt.get("color", "#ff9d3c")), 0.3, 9)
        cv.restoreState()
    if lights:
        N.stroke_geom(cv, ctx, bright, H("#ffe9a8"), 1.8, 0.95, dash=(8, 4))


# ------------------------------------------------------------ legend (reference sheet)
def legend_items(cv, ctx, sq):
    m = ctx.m
    if not m.d.get("underground"):
        return []
    s, t = ctx.s, tone(m)
    used = set(m.kind.values())
    types = {f["type"] for f in m.features}
    renders = {sp.get("render") for _, _, sp in m.areas}
    rng = ctx.rng("under-legend")

    def at(x, y):                                  # PDF points on the page -> icon grid
        px0, _, _, py1 = ctx.sheet.play_rect
        return (x - px0) / s, (py1 - y) / s

    def rock(x, y):
        sq(cv, x, y, s, t["rock"])
        cv.setStrokeColor(BLACK)
        for k in range(3):
            cv.line(x + (-0.2 + 0.09 * k) * s, y - 0.18 * s, x + (-0.08 + 0.09 * k) * s, y + 0.02 * s)
            cv.line(x + (0.02 + 0.09 * k) * s, y + 0.2 * s, x + (-0.05 + 0.09 * k) * s, y + 0.03 * s)

    def disc(x, y, r, col, lw=0.8):
        cv.setFillColor(col)
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(lw)
        cv.circle(x, y, r * s, fill=1, stroke=1)

    def spires(x, y):
        sq(cv, x, y, s, t["floor"])
        gx, gy = at(x, y)
        for dx, dy, r in ((-0.1, -0.08, 0.11), (0.1, -0.02, 0.12), (-0.03, 0.13, 0.1)):
            spire(cv, ctx, gx + dx, gy + dy, r, rng, t)

    def shaft(x, y):
        sq(cv, x, y, s, WOOD)
        cv.setFillColor(BLACK)
        cv.rect(x - 0.18 * s, y - 0.18 * s, 0.36 * s, 0.36 * s, fill=1, stroke=1)

    def rails(x, y):
        gx, gy = at(x, y)
        _f_rails(cv, ctx, {"line": [[gx - 0.36, gy], [gx + 0.36, gy]]}, rng)

    def cart(x, y):
        cv.setLineWidth(1.0)
        for w, h, col in ((0.6, 0.4, WOOD), (0.46, 0.27, H("#33271b"))):
            cv.setFillColor(col)
            cv.setStrokeColor(C["ink"])
            cv.rect(x - w / 2 * s, y - h / 2 * s, w * s, h * s, fill=1, stroke=1)
        for dx, dy in ((-0.12, -0.03), (0.0, 0.04), (0.12, -0.02)):
            disc(x + dx * s, y + dy * s, 0.07, H("#6b645c"), 0.6)

    def beam(x, y):
        gx, gy = at(x, y)
        _bar(cv, ctx, (gx - 0.3, gy), (gx + 0.3, gy), 0.12, WOOD, 0.9)
        for d in (-0.28, 0.28):
            _slab(cv, ctx, box(gx + d - 0.09, gy - 0.09, gx + d + 0.09, gy + 0.09), WOOD_LIGHT, rng, 0.9, 0.0, 0.02)

    def shroom(x, y):
        disc(x, y, 0.3, CAPS["teal"][0])
        disc(x, y, 0.17, H("#d9cfc4"))

    def spores(x, y):
        sq(cv, x, y, s, H("#d98aa8"))
        cv.setFillColor(H("#8c2f5c"))
        for k in range(16):
            cv.circle(x + rng.uniform(-0.22, 0.22) * s, y + rng.uniform(-0.22, 0.22) * s, 0.9, fill=1, stroke=0)

    def bridge(x, y):
        sq(cv, x, y, s, BLACK)
        cv.setFillColor(t["stone"][0])
        cv.rect(x - 0.1 * s, y - 0.25 * s, 0.2 * s, 0.5 * s, fill=1, stroke=1)

    out = [("Solid rock: blocks movement and sight", rock)]
    if "stalagmites" in used:
        out.append(("Stalagmites: half cover, difficult terrain", spires))
    if "column" in types:
        out.append(("Dripstone column: blocks its square, three-quarters cover", lambda x, y: (
            disc(x, y, 0.26, t["stone"][1]), disc(x, y, 0.12, t["stone"][0], 0.6))))
    if "wet_rock" in used:
        out.append(("Slippery rim: wet rock, difficult terrain", lambda x, y: sq(cv, x, y, s, t["wet"])))
    if "rope_drop" in types:
        out.append(("Drop with a rope: climb up or down", lambda x, y: (
            sq(cv, x, y, s, t["deep"]), cv.setStrokeColor(H("#d9bd84")), cv.setLineWidth(2.4), cv.line(x, y + 0.24 * s, x, y - 0.24 * s))))
    if "rails" in types:
        out.append(("Rails: normal terrain", rails))
    if "minecart" in types:
        out.append(("Minecart: half cover, can be pushed along the rails", cart))
    if "timbers" in types:
        out.append(("Timber support: figures pass under it", beam))
    if "mine_shaft" in types:
        out.append(("Shaft: open pit, do not walk in", shaft))
    if "sponge" in used:
        out.append(("Spongy ground: difficult terrain", lambda x, y: (
            sq(cv, x, y, s, t["floor"]), _cap(cv, ctx, *at(x - 0.08 * s, y), 0.09, rng, "violet"), _cap(cv, ctx, *at(x + 0.1 * s, y + 0.06 * s), 0.07, rng, "teal"))))
    if "lichen" in used:
        out.append(("Lichen path: normal terrain", lambda x, y: sq(cv, x, y, s, H("#d3dfaa"))))
    if "giant_mushroom" in types:
        out.append(("Giant mushroom: the stalk (pale) blocks, the cap is overhead", shroom))
    if "glow_pool" in renders:
        out.append(("Glowing pool: shallow, difficult, sheds bright light", lambda x, y: (sq(cv, x, y, s, H("#4fc9bf")), disc(x, y, 0.14, H("#c9fff4"), 0.3))))
    if "spore_field" in used:
        out.append(("Spore field: hazard, difficult terrain", spores))
    if "crevasse" in renders:
        out.append(("Crevasse: a deep gap, not passable", lambda x, y: sq(cv, x, y, s, BLACK)))
    if "natural_bridge" in types:
        out.append(("Natural bridge: 1 square wide", bridge))
    return out
