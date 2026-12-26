"""Ground, walls and dressing of the Arctic Village (#32), Coastal Fishing Village (#35) and Desert Oasis Town (#36).
Their buildings are drawn from the finished dnd-minis models (modelplan.py).

Terrain renders: snowfield, snow_path, snowdrift, sea_ice, thin_ice, lead, ice_wall, sand_ripples, packed_earth,
sand_road, dune, oasis_rim, oasis_pool, adobe_wall, breakwater.
Layer 03 features: palms (`at: [[x, y], ...]`, `radius`). Dressing props: PROPS at the end of the file.
Layer 07: `lighting: beams: [{at, angle, spread, length}]`, a cone of bright light (angle clockwise from east).
Grid positions are continuous squares, x east and y south."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, scale, translate
from shapely.geometry import LineString, Point, Polygon, box

import infernal as I
import natural as N
import wild as W
from maplib import organic as O
from maplib import style as ST
from maplib.grid import rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
ICE, ICE_DEEP, ICE_LINE = H("#cde1ea"), H("#8fbdd0"), H("#6f9db3")
SNOW_SHADE = H("#b9cbd8")
SAND_LINE, SAND_DARK, SAND_LIGHT = H("#c9a868"), H("#b98f55"), H("#f7e8bf")
EARTH, EARTH_DARK = H("#d9b887"), H("#a98556")
ADOBE, ADOBE_LIGHT, ADOBE_DARK = H("#c79a63"), H("#dcb67f"), H("#8d6538")
PALM = [H("#6f9a45"), H("#5d8a3c"), H("#83ab50"), H("#4f7d3a")]
RUBBLE = [H("#8f8b86"), H("#a19b92"), H("#b4aea4"), H("#7d7872")]
WOOD, ROPE = H("#a67c4e"), H("#cbb286")
FRAME = box(-1.5, -1.5, 47.5, 35.5)

RENDERS = ("snowfield", "snow_path", "snowdrift", "sea_ice", "thin_ice", "lead", "ice_wall", "sand_ripples", "packed_earth",
           "sand_road", "dune", "oasis_rim", "oasis_pool", "adobe_wall", "breakwater")
FEATURES = ("palms",)
MERGED = ("snow_path", "sand_road")
LOWINK = {"sea_ice": "diag", "thin_ice": "cross", "lead": "waves2", "ice_wall": "cross", "snowdrift": "dots", "dune": "dots",
          "oasis_rim": "waves", "oasis_pool": "waves2", "adobe_wall": "cross", "breakwater": "diag"}


# ------------------------------------------------------------ helpers
def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    r = spec["render"]
    if lowink:
        if r in ("snowfield", "sand_ripples"):
            return
        from layers import _hatch
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.0)
        if r in LOWINK:
            _hatch(cv, ctx, N.gpath(cv, ctx, g), LOWINK[r], C["lowink_hatch"], lw=0.5, geom=g)
        return
    if r in MERGED:                                # crossing paths are one surface, drawn with the first of them
        same = [(a, i) for _, a, sp, i in N.art(ctx.m) if sp.get("render") == r]
        if idx != same[0][1]:
            return
        g = O.union([a for a, _ in same])
    globals()["_" + r](cv, ctx, g, spec, rng_for(ctx.m.key, "villages%d" % idx))


def _wave(x, y, L, amp, rng, slope=0.0, n=7):
    ph = rng.uniform(0, 6.28)
    return [(x + L * t / n, y + slope * L * t / n + amp * math.sin(ph + 4.2 * t / n)) for t in range(n + 1)]


def _strokes(cv, ctx, g, rng, per_sq, length, amp, color, lw, alpha, slope=0.0):
    """Short wavy lines inside g."""
    from shapely.prepared import prep
    pg = prep(g)
    for x, y in W._points_in(g, g.area * per_sq, rng):
        pts = [p for p in _wave(x, y, rng.uniform(*length), amp, rng, slope) if pg.contains(Point(p))]
        N.polyline(cv, ctx, pts, color, lw * rng.uniform(0.7, 1.2), alpha)


def _mottle(cv, ctx, g, rng, per_sq, tones, size=(0.4, 1.1), alpha=0.16):
    for x, y in W._points_in(g, g.area * per_sq, rng):
        q = O.fix(O.poly_outline(O.blob_points((x, y), (rng.uniform(*size), rng.uniform(*size) * 0.7), rng, 9, 0.3)).intersection(g))
        ST.fill(cv, ctx, q, rng.choice(tones), alpha * rng.uniform(0.5, 1.2))


def _crack(p, a, L, rng, step=0.22, bend=0.5):
    pts = [p]
    while L > 0:
        a += rng.uniform(-bend, bend)
        pts.append((pts[-1][0] + step * math.cos(a), pts[-1][1] + step * math.sin(a)))
        L -= step
    return pts


def _stones(cv, ctx, line, rng, step, r, tones, off=0.1):
    """Boulders strewn along a line."""
    for x, y in O.densify(line, step, False):
        q = Polygon(W._stone_poly(x + rng.uniform(-off, off), y + rng.uniform(-off, off), rng.uniform(*r), rng.uniform(*r) * 0.8, rng, rng.uniform(0, 3)))
        I._solid(cv, ctx, O.fix(q), rng.choice(tones), 0.7, 0.05, 0.025)


# ------------------------------------------------------------ snow and ice
def _snowfield(cv, ctx, g, spec, rng):
    """Wind lines of hard snow over the base ground."""
    _strokes(cv, ctx, g, rng, 0.7, (0.5, 1.6), 0.05, SNOW_SHADE, 1.0, 0.55, 0.12)
    _strokes(cv, ctx, g, rng, 0.25, (0.8, 2.0), 0.06, WHITE, 2.4, 0.9, 0.12)


def _snow_path(cv, ctx, g, spec, rng):
    """Trampled, packed snow with runner marks and footprints."""
    W._feather(cv, ctx, g, H("#cfcbc6"), None, 0.16, 4, 0.75)
    ST.fill(cv, ctx, g, H("#dcd8d2"))
    _mottle(cv, ctx, g, rng, 1.2, [H("#bdb6ad"), WHITE], (0.3, 0.9), 0.22)
    ST.edge_wash(cv, ctx, g, H("#a9a7a6"), 0.25, 0.3, 4)
    for x, y in W._points_in(g.buffer(-0.12), g.area * 5, rng):
        q = rotate(scale(Point(x, y).buffer(0.055, resolution=4), 1, 0.55), rng.uniform(0, 180))
        ST.fill(cv, ctx, q, H("#a8a39c"), 0.6)


def _snowdrift(cv, ctx, g, spec, rng):
    """Loose snow heaped by the wind: soft body, sharp lee crest."""
    for p in O.polygons(g):
        ST.soft_shadow(cv, ctx, p, 0.14, 0.18, 0.3, 0.22, 5, H("#7f98ab"))
        ST.fill(cv, ctx, p, H("#f8fbfd"))
        for d, a in ((0.12, 0.2), (0.3, 0.2), (0.55, 0.22)):
            ST.fill(cv, ctx, O.fix(p.difference(translate(p, -d, -d))), SNOW_SHADE, a)
        x0, y0, x1, y1 = p.bounds
        for k in range(max(2, int((y1 - y0) / 0.34))):                 # ridges, bent over the drift
            y = y0 + (k + 0.6) * 0.34
            ln = LineString([(x0 + (x1 - x0) * t / 24, y + 0.35 * math.sin(math.pi * t / 24) - 0.18 + 0.05 * math.sin(t + k)) for t in range(25)])
            q = ln.intersection(p.buffer(-0.12))
            for s in getattr(q, "geoms", [q]):
                if s.length > 0.3 and s.geom_type == "LineString":
                    a, b = sorted((rng.uniform(0, 0.35), rng.uniform(0.6, 1.0)))
                    from shapely.ops import substring
                    s = substring(s, a, b, normalized=True)
                    N.polyline(cv, ctx, list(s.coords), H("#9fb6c6"), 1.0, 0.75)
        ST.ink_outline(cv, ctx, p, rng, 0.9, H("#8fa7b8"), 0.8)


def _sea_ice(cv, ctx, g, spec, rng):
    ST.fill(cv, ctx, g, ICE)
    _mottle(cv, ctx, g, rng, 0.5, [WHITE, WHITE, ICE_DEEP], (0.6, 1.8), 0.4)
    _strokes(cv, ctx, g, rng, 0.5, (0.5, 1.5), 0.05, WHITE, 1.8, 0.8, 0.12)
    from shapely.prepared import prep
    pg = prep(g)
    for x, y in W._points_in(g, g.area / 7, rng):                      # hairline cracks with a white lip
        pts = [q for q in _crack((x, y), rng.uniform(0, 6.28), rng.uniform(1.0, 3.2), rng) if pg.contains(Point(q))]
        N.polyline(cv, ctx, [(u + 0.03, v + 0.03) for u, v in pts], WHITE, 1.4, 0.9)
        N.polyline(cv, ctx, pts, ICE_LINE, 0.8, 0.8)
    # pressure ridge along the shore: tilted slabs of broken ice
    shore = O.fix(g.boundary.intersection(box(-0.5, -0.5, 46.5, 34.3))) if not g.is_empty else Polygon()
    for ln in getattr(shore, "geoms", [shore]):
        if ln.geom_type != "LineString" or ln.length < 1:
            continue
        for x, y in O.densify(list(ln.coords), 0.42, False):
            if rng.random() < 0.62:
                s = rng.uniform(0.1, 0.24)
                q = rotate(box(x - s, y - s * 0.6, x + s, y + s * 0.6), rng.uniform(0, 180))
                I._solid(cv, ctx, q, rng.choice([WHITE, H("#dcebf1"), H("#bcd8e4")]), 0.6, 0.05, 0.03)


def _thin_ice(cv, ctx, g, spec, rng):
    """Dark new ice: water shows through, webbed with cracks."""
    W._feather(cv, ctx, g, H("#7fafc3"), None, 0.2, 4, 0.7)
    ST.edge_wash(cv, ctx, g, H("#5b93ab"), 0.4, 0.3, 4)
    for p in I._voronoi(g, 0.8, rng, 0.0):
        N.stroke_geom(cv, ctx, p, H("#e9f4f8"), 1.0, 0.85)
    for x, y in W._points_in(g, g.area * 1.5, rng):
        N.polyline(cv, ctx, _crack((x, y), rng.uniform(0, 6.28), 0.7, rng), H("#3f7690"), 0.6, 0.7)
    ST.ink_outline(cv, ctx, g, rng, 1.0, ICE_LINE, 0.8)


def _lead(cv, ctx, g, spec, rng):
    """Open water between the ice, with a broken rim and drifting floes."""
    ST.fill(cv, ctx, O.fix(g.buffer(0.22)), H("#e6f1f5"))
    N.stroke_geom(cv, ctx, O.fix(g.buffer(0.22)), ICE_LINE, 0.8, 0.8)
    ST.fill(cv, ctx, g, C["water_deep"])
    for d, a in ((0.35, 0.25), (0.8, 0.3)):
        ST.fill(cv, ctx, g.buffer(-d), H("#22506d"), a)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.09, 0.11))), H("#1d4259"), 0.5)
    _strokes(cv, ctx, g.buffer(-0.2), rng, 1.6, (0.3, 0.7), 0.03, WHITE, 0.8, 0.45)
    for x, y in W._points_in(g.buffer(-0.35), g.area * 0.42, rng):
        q = O.fix(Polygon(W._stone_poly(x, y, rng.uniform(0.12, 0.34), rng.uniform(0.1, 0.24), rng, rng.uniform(0, 3))))
        I._solid(cv, ctx, q, rng.choice([WHITE, H("#dcebf1")]), 0.7, 0.05, 0.03)
    ST.ink_outline(cv, ctx, g, rng, 1.3, C["water_line"], 0.9)


def _ice_wall(cv, ctx, g, spec, rng):
    """Wall of sawn ice blocks, 1 square thick like the printed arctic_ice_wall."""
    ST.soft_shadow(cv, ctx, g, 0.3, 0.36, 0.2, 0.42, 6)
    ST.fill(cv, ctx, g, H("#a9cfe0"))
    for p in O.polygons(g):
        x0, y0, x1, y1 = p.bounds
        for r, (a, b) in enumerate(((0.0, 0.3), (0.3, 0.7), (0.7, 1.0))):
            x = x0 - rng.uniform(0, 0.4)
            while x < x1:
                L = rng.uniform(0.5, 0.95)
                q = O.fix(box(x, y0 + a * (y1 - y0), x + L, y0 + b * (y1 - y0)).intersection(p))
                if not q.is_empty:
                    I._solid(cv, ctx, q, rng.choice([H("#b7d8e6"), H("#a4cbdd"), H("#c6e1ec")] if r != 1 else [H("#d3e8f0"), H("#c9e2ec")]), 0.6, 0, 0.03)
                x += L
        for x, y in W._points_in(p.buffer(-0.15), p.area * 0.8, rng):
            N.polyline(cv, ctx, _crack((x, y), rng.uniform(0, 6.28), 0.5, rng), WHITE, 0.9, 0.9)
    N.stroke_geom(cv, ctx, g, C["ink"], 1.6)


# ------------------------------------------------------------ sand and earth
def _sand_ripples(cv, ctx, g, spec, rng):
    nz = O.Noise2D(rng_for(ctx.m.key, "ripples"), 4.0, 2)
    y = -0.4
    while y < 34.4:
        x = -0.4 + rng.uniform(0, 0.8)
        while x < 46.4:
            L = rng.uniform(0.7, 2.0)
            v = nz(x, y)
            if v > 0.42 and g.contains(Point(x, y)):
                pts = _wave(x, y + 0.5 * nz(x * 0.5, 3), L, 0.05, rng)
                N.polyline(cv, ctx, [(a, b + 0.04) for a, b in pts], SAND_LIGHT, 1.3, 0.8)
                N.polyline(cv, ctx, pts, SAND_LINE, 0.9, min(0.85, v))
            x += L + rng.uniform(0.2, 0.7)
        y += rng.uniform(0.26, 0.4)


def _packed_earth(cv, ctx, g, spec, rng):
    W._feather(cv, ctx, g, EARTH, None, 0.35, 5, 0.8)
    ST.fill(cv, ctx, g, EARTH, 0.6)
    _mottle(cv, ctx, g, rng, 0.8, [EARTH_DARK, SAND_LIGHT, H("#c99f6a")], (0.5, 1.4), 0.14)
    for x, y in W._points_in(g, g.area * 2.2, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.02, 0.05), rng, rng.choice([H("#b89a70"), H("#9b7f58"), H("#efdcb4")]), hi=False)
    for x, y in W._points_in(g, g.area * 0.25, rng):
        N.polyline(cv, ctx, _crack((x, y), rng.uniform(0, 6.28), rng.uniform(0.3, 0.9), rng), EARTH_DARK, 0.6, 0.6)


def _sand_road(cv, ctx, g, spec, rng):
    """Beaten road with wheel ruts along its long side."""
    W._feather(cv, ctx, g, H("#b78f5c"), None, 0.14, 3, 0.5)
    ST.fill(cv, ctx, g, H("#cfa873"))
    _mottle(cv, ctx, g, rng, 1.0, [EARTH_DARK, H("#e4c594")], (0.4, 1.2), 0.16)
    ST.edge_wash(cv, ctx, g, EARTH_DARK, 0.3, 0.4, 4)
    ST.dashes(cv, ctx, g, rng, 1.6, EARTH_DARK, 0.6)
    for x, y in W._points_in(g.buffer(-0.1), g.area * 1.4, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.03, 0.07), rng, rng.choice([H("#b89a70"), H("#e9d3a6")]), hi=False)


def _dune(cv, ctx, g, spec, rng):
    """Dune with a sharp crest: the windward (north-west) flank is lit and rippled, the lee side in shade."""
    for p in O.polygons(g):
        ST.soft_shadow(cv, ctx, p, 0.2, 0.26, 0.4, 0.3, 6)
        W._feather(cv, ctx, p, H("#ecd29a"), None, 0.2, 4, 0.85)
        x0, y0, x1, y1 = p.bounds
        cx, w, h = (x0 + x1) / 2, x1 - x0, y1 - y0
        crest = [(x0 + w * t / 30, y0 + h * (0.72 - 0.3 * math.sin(math.pi * t / 30)) + 0.12 * math.sin(t * 0.7 + cx)) for t in range(31)]
        lee = O.fix(Polygon(crest + [(x1 + 1, y1 + 1), (x0 - 1, y1 + 1)]).intersection(p))
        for k, a in ((0.0, 0.32), (0.3, 0.2), (0.7, 0.16)):
            ST.fill(cv, ctx, O.fix(lee.difference(translate(lee, 0, k)) if k else lee), SAND_DARK, a)
        for k in range(1, int(h / 0.3)):                               # ripples parallel to the crest
            q = LineString([(x, y - 0.3 * k) for x, y in crest]).intersection(p.buffer(-0.12))
            for s in getattr(q, "geoms", [q]):
                if s.geom_type == "LineString" and s.length > 0.3:
                    N.polyline(cv, ctx, list(s.coords), SAND_LINE, 0.9, 0.8)
                    N.polyline(cv, ctx, [(x, y + 0.05) for x, y in s.coords], SAND_LIGHT, 1.2, 0.8)
        q = LineString(crest).intersection(p.buffer(-0.05))
        for s in getattr(q, "geoms", [q]):
            if s.geom_type == "LineString":
                N.polyline(cv, ctx, [(x, y - 0.06) for x, y in s.coords], SAND_LIGHT, 3.0, 0.95)
                N.polyline(cv, ctx, list(s.coords), H("#8f6b3a"), 1.4, 0.9)


def _oasis_rim(cv, ctx, g, spec, rng):
    W._feather(cv, ctx, O.fix(g.buffer(0.3)), H("#9c8a55"), None, 0.2, 3, 0.7)
    ST.fill(cv, ctx, g, H("#8cc7c4"))
    ST.edge_wash(cv, ctx, g, H("#e4d8a4"), 0.5, 0.6, 5)
    _strokes(cv, ctx, g.buffer(-0.1), rng, 2.0, (0.3, 0.7), 0.03, WHITE, 0.9, 0.6)
    ST.ink_outline(cv, ctx, g, rng, 1.3, C["water_line"], 0.9)
    for ln in O.polygons(g):                                           # reeds in clumps
        for x, y in O.densify(list(ln.exterior.coords), 0.3, False):
            if rng.random() < 0.3 and FRAME.contains(Point(x, y)):
                for _ in range(5):
                    a = rng.uniform(-0.12, 0.12)
                    N.polyline(cv, ctx, [(x + a, y), (x + a * 2.2, y - rng.uniform(0.15, 0.32))], rng.choice(PALM), 1.4)


def _oasis_pool(cv, ctx, g, spec, rng):
    W._feather(cv, ctx, g, H("#3f93a3"), None, 0.3, 5, 0.8)
    for d, a in ((0.6, 0.35), (1.3, 0.35)):
        W._feather(cv, ctx, g.buffer(-d), H("#25677c"), None, 0.3, 3, a)
    _strokes(cv, ctx, g.buffer(-0.2), rng, 1.2, (0.4, 1.0), 0.03, WHITE, 1.0, 0.5)
    import props_nature as P
    for x, y in W._points_in(g.buffer(-0.5), 3, rng):
        P.PROPS["lily_pads"](cv, *ctx.P(x, y), ctx.s, rng)


def _adobe_wall(cv, ctx, g, spec, rng):
    """Mud-brick town wall 1 square thick: walk between parapets with rounded merlons on the outer side."""
    ST.soft_shadow(cv, ctx, g, 0.36, 0.42, 0.2, 0.42, 6)
    ST.fill(cv, ctx, g, ADOBE)
    walk = O.fix(g.buffer(-0.2, join_style=2))
    par = O.fix(g.difference(walk))
    I._solid(cv, ctx, par, ADOBE_LIGHT, 1.0, 0, 0.035)
    ST.fill(cv, ctx, walk, H("#d2a870"))
    ST.edge_wash(cv, ctx, walk, ADOBE_DARK, 0.18, 0.4, 3)
    for x, y in W._points_in(walk, walk.area * 1.5, rng):
        N.polyline(cv, ctx, _crack((x, y), rng.uniform(0, 6.28), 0.4, rng), ADOBE_DARK, 0.6, 0.6)
    for p in O.polygons(g):
        ring = p.buffer(-0.1, join_style=2).exterior
        n = int(ring.length / 0.5)
        for k in range(n):
            q = ring.interpolate((k + 0.5) / n, normalized=True)
            if -0.4 < q.x < 46.4 and -0.4 < q.y < 34.4:
                I._solid(cv, ctx, Point(q.x, q.y).buffer(0.105, resolution=4), H("#e6c592"), 0.7, 0.03, 0.02)
    N.stroke_geom(cv, ctx, g, C["ink"], 1.5)


def _breakwater(cv, ctx, g, spec, rng):
    """Paved mole 1 square wide between two rows of dumped rock."""
    ST.soft_shadow(cv, ctx, g, 0.12, 0.16, 0.25, 0.4, 5)
    ST.fill(cv, ctx, O.fix(g.buffer(0.12)), FOAM, 0.5)
    ST.fill(cv, ctx, g, RUBBLE[3])
    core = O.fix(g.buffer(-0.2, join_style=2))
    for p in O.polygons(g):
        for _ in range(2):
            _stones(cv, ctx, list(p.buffer(-0.08).exterior.coords), rng, 0.17, (0.1, 0.17), RUBBLE, 0.07)
    I._pave(cv, ctx, core, rng, 0.42, [H("#bdb7ab"), H("#aea89d"), H("#c8c2b6")], H("#7d766b"), 0.3)
    N.stroke_geom(cv, ctx, core, C["ink"], 1.0)


FOAM = Color(0.97, 0.99, 1.0)


# ------------------------------------------------------------ features and props
def _palm(cv, c, x, y, r, rng, shade=True):
    """Date palm from above: drooping fronds with leaflets around the heart of the crown."""
    n, a0 = rng.randint(9, 11), rng.uniform(0, 6.28)
    fr = []
    for k in range(n):
        a = a0 + 2 * math.pi * k / n + rng.uniform(-0.12, 0.12)
        L, b = r * rng.uniform(0.85, 1.05), rng.uniform(-0.3, 0.3)
        fr.append([(x + L * t * math.cos(a + b * t * t), y + L * t * math.sin(a + b * t * t)) for t in (0.0, 0.2, 0.4, 0.6, 0.8, 1.0)])
    if shade:
        for f in fr:
            ST.fill(cv, c, translate(LineString(f).buffer(0.13 * r), 0.3 * r, 0.36 * r), ST.SHADOW, 0.22)
    for i, f in enumerate(fr):
        col = PALM[i % 4]
        out = []
        for j in range(1, 6):
            (x0, y0), (x1, y1) = f[j - 1], f[j]
            a = math.atan2(y1 - y0, x1 - x0)
            for t in (0.0, 0.5):
                px, py = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
                w = r * 0.24 * math.sin(math.pi * min(0.95, (j - 1 + t) / 5 + 0.12))
                for s in (1, -1):
                    out.append(LineString([(px, py), (px + w * math.cos(a + s * 0.85), py + w * math.sin(a + s * 0.85))]).buffer(0.032 * r + 0.008))
        g = O.fix(O.union(out + [LineString(f).buffer(0.03 * r)]))
        ST.fill(cv, c, g, col)
        N.stroke_geom(cv, c, g, H("#2f4d24"), 0.5, 0.9)
        N.polyline(cv, c, f, H("#c3d38a"), 1.0, 0.9)
    for k in range(5):
        a = 6.28 * k / 5
        ST.fill(cv, c, Point(x + 0.13 * r * math.cos(a), y + 0.13 * r * math.sin(a)).buffer(0.06 * r + 0.01), H("#a8602f"))
    I._solid(cv, c, Point(x, y).buffer(0.09 * r + 0.01), H("#8a6a44"), 0.6, 0, 0.01)


def draw_feature(cv, ctx, f):
    rng = rng_for(ctx.m.key, f["name"])
    for x, y in f["at"]:
        _palm(cv, ctx, x, y, float(f.get("radius", 0.9)) * rng.uniform(0.85, 1.1), rng)


def _turn(g, rot):
    return rotate(g, rot, origin=(0, 0))


def _p_sled(cv, c, rng, rot):
    for y in (-0.16, 0.16):
        I._solid(cv, c, _turn(box(-0.45, y - 0.03, 0.45, y + 0.03), rot), H("#8c6640"), 0.6, 0.04, 0.01)
    for k in range(6):
        I._solid(cv, c, _turn(box(-0.38 + k * 0.14, -0.2, -0.29 + k * 0.14, 0.2), rot), WOOD, 0.6, 0.02, 0.01)
    I._solid(cv, c, _turn(box(-0.3, -0.14, 0.12, 0.14), rot), rng.choice([H("#a8463a"), H("#8a6a4c"), H("#47719a")]), 0.7, 0.04, 0.03)


def _p_kayak(cv, c, rng, rot, length=2.2):
    L = length / 2
    hull = Polygon([(-L, 0), (-L * 0.5, -0.17), (0, -0.23), (L * 0.5, -0.17), (L, 0), (L * 0.5, 0.17), (0, 0.23), (-L * 0.5, 0.17)])
    I._solid(cv, c, _turn(hull.buffer(0.02), rot), H("#b98f60"), 0.9, 0.08, 0.03)
    N.polyline(cv, c, list(_turn(LineString([(-L, 0), (L, 0)]), rot).coords), H("#6f4c2b"), 0.8, 0.8)
    I._solid(cv, c, _turn(scale(Point(0, 0).buffer(0.16), 1.3, 0.9), rot), H("#5d4630"), 0.7, 0, 0.02)
    N.polyline(cv, c, list(_turn(LineString([(-0.7, 0.34), (0.7, 0.3)]), rot).coords), H("#d9c39a"), 2.0)


def _p_ice_blocks(cv, c, rng, rot):
    for x, y, s in ((-0.2, 0.05, 0.17), (0.17, 0.12, 0.17), (-0.02, -0.18, 0.16), (0.0, 0.05, 0.13)):
        I._solid(cv, c, _turn(box(x - s, y - s * 0.75, x + s, y + s * 0.75), rot + rng.uniform(-8, 8)), rng.choice([H("#c6e1ec"), H("#b7d8e6"), H("#dcecf3")]), 0.8, 0.05, 0.03)


def _p_pelts(cv, c, rng, rot, length=1.5):
    """Hides on a stretching line."""
    L = length / 2
    for x in (-L, L):
        I._solid(cv, c, _turn(Point(x, 0).buffer(0.06), rot), WOOD, 0.7, 0.05, 0.01)
    N.polyline(cv, c, list(_turn(LineString([(-L, 0), (L, 0)]), rot).coords), H("#6f4c2b"), 1.2)
    n = max(2, int(length / 0.5))
    for k in range(n):
        x = -L + (k + 0.5) * length / n
        q = Polygon([(x - 0.17, -0.1), (x - 0.06, -0.13), (x + 0.06, -0.13), (x + 0.17, -0.1), (x + 0.13, 0.03), (x + 0.18, 0.14), (x, 0.1), (x - 0.18, 0.14), (x - 0.13, 0.03)])
        I._solid(cv, c, _turn(q, rot), rng.choice([H("#b98f60"), H("#8a6a4c"), H("#d9c7a8"), H("#a57b52")]), 0.6, 0.05, 0.02)


def _p_net(cv, c, rng, rot, w=1.5, h=0.9):
    """Fishing net spread to dry, with cork floats."""
    g = _turn(O.poly_outline(O.blob_points((0, 0), (w / 2, h / 2), rng, 9, 0.18)), rot)
    ST.fill(cv, c, g, H("#8a7c58"), 0.22)
    x0, y0, x1, y1 = g.bounds
    for k in range(int((x1 - x0 + y1 - y0) / 0.13)):
        for s in (1, -1):
            a = x0 - (y1 - y0) + k * 0.13 if s == 1 else x0 + k * 0.13
            q = LineString([(a, y0), (a + s * (y1 - y0), y1)]).intersection(g)
            for ln in getattr(q, "geoms", [q]):
                if ln.geom_type == "LineString":
                    N.polyline(cv, c, list(ln.coords), H("#5f5334"), 0.6, 0.85)
    N.stroke_geom(cv, c, g, H("#5f5334"), 1.4)
    for x, y in O.densify(list(g.exterior.coords), 0.24, False):
        I._flat(cv, c, Point(x, y).buffer(0.04), H("#d9a441"), 0.4)


def _p_crab_pots(cv, c, rng, rot):
    for x, y in ((-0.22, 0.1), (0.2, 0.14), (0.0, -0.18)):
        q = _turn(box(x - 0.17, y - 0.13, x + 0.17, y + 0.13), rot + rng.uniform(-15, 15))
        I._solid(cv, c, q, H("#c9a873"), 0.8, 0.06, 0.02)
        a, b, d, e = list(q.exterior.coords)[:4]
        for t in (0.25, 0.5, 0.75):
            for p, r, s, u in ((a, b, e, d), (b, d, a, e)):
                N.polyline(cv, c, [(p[0] + (r[0] - p[0]) * t, p[1] + (r[1] - p[1]) * t), (s[0] + (u[0] - s[0]) * t, s[1] + (u[1] - s[1]) * t)], H("#6f4c2b"), 0.7)


def _p_buoy(cv, c, rng, rot):
    ST.fill(cv, c, Point(0, 0).buffer(0.26), FOAM, 0.4)
    I._solid(cv, c, Point(0, 0).buffer(0.16), H("#c0452f"), 1.0, 0.05, 0.03)
    I._solid(cv, c, Point(0, 0).buffer(0.08), WHITE, 0.7, 0, 0.02)


def _p_rug(cv, c, rng, rot, w=0.9, h=0.6, color=None):
    a = color or rng.choice([H("#a8463a"), H("#47719a"), H("#7d5689")])
    for k, col in ((0, a), (0.07, H("#e3c375")), (0.12, a), (0.2, H("#e9d8b0"))):
        if h - 2 * k > 0.05:
            I._flat(cv, c, _turn(box(-w / 2 + k, -h / 2 + k, w / 2 - k, h / 2 - k), rot), col, 0.6)
    for x in (-w / 2, w / 2):
        for i in range(6):
            y = -h / 2 + h * (i + 0.5) / 6
            N.polyline(cv, c, list(_turn(LineString([(x, y), (x * 1.09, y)]), rot).coords), H("#e9d8b0"), 0.9)


def _p_shade_cloth(cv, c, rng, rot, w=2.0, h=1.4, color=None):
    """Awning on four poles: shade to rest in; figures stand under it."""
    a = color or H("#cf7a4a")
    sag = Polygon([(-w / 2, -h / 2), (0, -h / 2 + 0.09), (w / 2, -h / 2), (w / 2 - 0.08, 0), (w / 2, h / 2), (0, h / 2 - 0.09), (-w / 2, h / 2), (-w / 2 + 0.08, 0)])
    ST.fill(cv, c, translate(_turn(sag, rot), 0.22, 0.28), ST.SHADOW, 0.28)
    I._flat(cv, c, _turn(sag, rot), a, 0)
    n = max(3, int(w / 0.34))
    for k in range(0, n, 2):
        ST.fill(cv, c, _turn(O.fix(box(-w / 2 + w * k / n, -h, -w / 2 + w * (k + 1) / n, h).intersection(sag)), rot), H("#efe0bd"))
    ST.fill(cv, c, _turn(O.fix(box(-w, 0, w, h).intersection(sag)), rot), ST.SHADOW, 0.1)
    I._ink(cv, c, _turn(sag, rot), 1.0)
    for x in (-w / 2, w / 2):
        for y in (-h / 2, h / 2):
            I._solid(cv, c, _turn(Point(x, y).buffer(0.055), rot), H("#6f4c2b"), 0.6, 0.03, 0.01)


def _p_camel(cv, c, rng, rot):
    """Pack camel seen from above, head towards +x."""
    HAIR, DARK = H("#c79a62"), H("#a87c48")
    for x in (-0.24, 0.2):
        for y in (-0.13, 0.13):
            I._flat(cv, c, _turn(scale(Point(x, y).buffer(0.07), 1.3, 0.8), rot), DARK, 0.5)
    body = O.fix(O.union([scale(Point(0, 0).buffer(0.2), 1.95, 0.85), LineString([(0.3, 0), (0.5, 0.02), (0.62, 0)]).buffer(0.065), scale(Point(0.69, 0).buffer(0.075), 1.5, 0.8)]))
    I._solid(cv, c, _turn(body, rot), HAIR, 0.9, 0.09, 0.03)
    N.polyline(cv, c, list(_turn(LineString([(-0.37, 0), (-0.5, 0.05)]), rot).coords), DARK, 1.6)
    I._solid(cv, c, _turn(box(-0.17, -0.22, 0.15, 0.22), rot), rng.choice([H("#a8463a"), H("#47719a"), H("#7d5689")]), 0.7, 0.02, 0.02)
    I._solid(cv, c, _turn(scale(Point(-0.01, 0).buffer(0.1), 1.2, 1.0), rot), H("#dbb27a"), 0.7, 0.02, 0.03)
    for y in (-0.24, 0.24):
        I._solid(cv, c, _turn(box(-0.12, y - 0.07, 0.1, y + 0.07), rot), H("#b48a5a"), 0.7, 0.04, 0.02)


def _p_block(cv, c, rng, rot):
    """Column drum and dressed stones of a ruin, half sunk in sand."""
    for x, y, w, h in ((-0.22, 0.05, 0.17, 0.11), (0.14, -0.12, 0.14, 0.1), (0.24, 0.17, 0.1, 0.08)):
        I._solid(cv, c, _turn(box(x - w, y - h, x + w, y + h), rot + rng.uniform(-20, 20)), rng.choice([H("#d2b583"), H("#c4a573"), H("#dcc396")]), 0.8, 0.06, 0.03)


def _p_palm(cv, c, rng, rot, r=0.8):
    _palm(cv, c, 0, 0, r, rng)


def _p_lantern_post(cv, c, rng, rot):
    ST.glow(cv, c, 0, 0, 0.55, H("#ffc44d"), 0.35, 5)
    I._solid(cv, c, Point(0, 0).buffer(0.13), H("#6f4c2b"), 0.8, 0.08, 0.02)
    I._solid(cv, c, Point(0, 0).buffer(0.075), H("#ffe58a"), 0.7, 0, 0.01)


# ------------------------------------------------------------ light and legend
def beam_geom(bm):
    x, y = bm["at"]
    a, s, L = math.radians(bm["angle"]), math.radians(bm.get("spread", 20)) / 2, float(bm["length"])
    return Polygon([(x, y)] + [(x + L * math.cos(a - s + 2 * s * k / 12), y + L * math.sin(a - s + 2 * s * k / 12)) for k in range(13)])


def legend_items(cv, ctx, sq):
    s = ctx.s
    kinds = set(ctx.m.kind.values())
    renders = {sp.get("render") for _, _, sp in ctx.m.areas}
    types = {f["type"] for f in ctx.m.features}
    out = []

    def add(test, label, col, rim=None):
        def draw(x, y):
            sq(cv, x, y, s, col)
            if rim is not None:
                cv.setFillColor(rim)
                cv.rect(x - 0.14 * s, y - 0.14 * s, 0.28 * s, 0.28 * s, fill=1, stroke=0)
        if test:
            out.append((label, draw))
    import modelplan

    def way_in(x, y):
        p = cv.beginPath()
        p.moveTo(x - 0.17 * s, y - 0.12 * s)
        p.lineTo(x + 0.17 * s, y - 0.12 * s)
        p.lineTo(x, y + 0.16 * s)
        p.close()
        cv.setFillColor(H("#f2d36b"))
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(1.0)
        cv.drawPath(p, fill=1, stroke=1)
    if any(modelplan.uses_plan(ctx.m, b) for b in ctx.m.buildings):
        out.append(("Yellow arrow: way in; the door is behind it", way_in))
    add("snow_path" in renders, "Trampled snow: normal ground", H("#dcd8d2"))
    add("sea_ice" in kinds, "Sea ice with a crust of snow: normal ground", ICE)
    add("thin_ice" in kinds, "Thin ice: may break; ask your DM", H("#7fafc3"), H("#a9cbd8"))
    add("lead" in renders, "Open lead: freezing deep water (swim)", H("#22506d"), C["water_deep"])
    add("ice_wall" in kinds, "Ice wall: blocks movement and sight", H("#a9cfe0"), H("#d3e8f0"))
    add("packed_earth" in kinds, "Packed earth and roads: normal ground", EARTH)
    add("dune" in kinds, "Dune: loose sand, difficult terrain", H("#ecd29a"), H("#cfae72"))
    add("town_wall" in kinds and "ashlar_wall" not in renders, "Town wall: blocks movement and sight", ADOBE, ADOBE_LIGHT)
    add("breakwater" in renders, "Breakwater: normal ground, 1 square wide", RUBBLE[0], RUBBLE[2])

    def palm(x, y):
        class At:
            def P(self, gx, gy):
                return x + gx * s, y - gy * s
        At.s = s
        _palm(cv, At(), 0, 0, 0.3, rng_for("legend", "palm"), False)
    if "palms" in types:
        out.append(("Date palm: half cover (+2 AC)", palm))
    return out


PROPS = {"sled": I._prop(_p_sled), "kayak": I._prop(_p_kayak), "ice_blocks": I._prop(_p_ice_blocks), "pelts": I._prop(_p_pelts),
         "fishing_net": I._prop(_p_net), "crab_pots": I._prop(_p_crab_pots), "buoy": I._prop(_p_buoy), "rug": I._prop(_p_rug),
         "shade_cloth": I._prop(_p_shade_cloth), "date_palm": I._prop(_p_palm), "camel": I._prop(_p_camel), "fallen_block": I._prop(_p_block), "lantern_post": I._prop(_p_lantern_post)}
