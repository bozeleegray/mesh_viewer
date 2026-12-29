"""Cliffs, chasms and canyons (#39, #43, #47). Terrain renders:

  rock    `cavern_rock` (underground rock), `mesa` (banded sandstone), `alp` (mountain rock, snow higher up)
  floors  `cavern_floor`, `canyon`, `pass_road`, `scree`, `snow_chute`: every such area of a map draws as one
          surface; rock walls rise from its edge or cliffs drop from it
  others  `isle`, `temple_floor`, `abyss`, `lip_ledge`, `black_lake`, `lake_rim`, `quicksand`, `flood_channel`

Layer 03 features are listed in FEATURES, dressing props in PROPS. The module also draws contours (layer 06),
the snow squall (layer 07) and the outline of hidden places (layer 18).

All geometry is in continuous grid units (x east, y south); `ctx.P` maps to PDF points."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, translate
from shapely.geometry import LineString, MultiPoint, Point, Polygon, box
from shapely.ops import voronoi_diagram

import coast
import crypt
import natural as N
import ruin
import wild as W
from maplib import organic as O
from maplib import style as ST
from maplib import symbols as S
from maplib.grid import cell, region, region_cells, rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
FRAME = box(-1.5, -1.5, 47.5, 35.5)
FLOORS = ("cavern_floor", "canyon", "pass_road", "scree", "snow_chute")
RENDERS = FLOORS + ("cavern_rock", "mesa", "alp", "isle", "temple_floor", "abyss", "lip_ledge", "black_lake",
                    "lake_rim", "quicksand", "flood_channel")
FEATURES = ("rock_bridge", "rope_bridge", "arch_bridge", "raft", "roost", "rock_column", "stalagmites", "temple_front",
            "colossus", "fallen_column", "rope_ladder", "beacon", "waterfall", "altar")

# base, light, dark of each kind of ground; `rock` and `rock_light` are its cliffs
THEME = {
    "cavern_floor": dict(base=H("#a3a1a9"), light=H("#c2c2c8"), dark=H("#6a6673"), rock=H("#6f6b78"), rock_light=H("#a5a2ac")),
    "canyon": dict(base=H("#e8ca8f"), light=H("#f6e4b6"), dark=H("#bd9058"), rock=H("#b8743f"), rock_light=H("#e0a368")),
    "pass": dict(base=H("#cbb994"), light=H("#e3d8bc"), dark=H("#927e60"), rock=H("#8b8680"), rock_light=H("#c4c0b8")),
}
STRATA = [H("#c98148"), H("#dc9d61"), H("#c67a48"), H("#e2ad72"), H("#d08c56"), H("#e8bd86"), H("#dba56c")]
VOID = [H("#4b4756"), H("#34313f"), H("#22202c"), H("#15131c"), H("#0b0a10")]
GLOW = H("#7fe0c4")
ROPE = H("#b9975c")
WOOD, WOOD_DARK = H("#a07a50"), H("#6b4c2e")
SANDSTONE = [H("#e3b981"), H("#d9ab70"), H("#ecc793"), H("#cf9f64")]
GRANITE = [H("#b8b2a8"), H("#a9a399"), H("#c6c0b5"), H("#9c968c")]
BONE = H("#efe7d2")
GOLD = [H("#e0b84c"), H("#c99a32"), H("#f0d070")]


# ------------------------------------------------------------ helpers
def _theme(m):
    r = {sp.get("render") for _, _, sp in m.areas}
    return THEME["cavern_floor" if "cavern_floor" in r else "canyon" if "canyon" in r else "pass"]


def floor_geom(m):
    """Union of every open-floor area of the map."""
    if getattr(m, "_floors", None) is None:
        g = O.union([a for _, a, sp, _ in N.art(m) if sp.get("render") in FLOORS])
        g = O.fix(g.buffer(0.3).buffer(-0.62).buffer(0.38)).simplify(0.02)      # water-worn, not square, corners
        rng = rng_for(m.key, "floorring")

        def worn(ring):
            return O.displace(O.densify(list(ring.coords)[:-1], 0.25, True), rng, 0.07, 1.1, True)
        m._floors = O.union([O.fix(Polygon(worn(p.exterior), [worn(r) for r in p.interiors])) for p in O.polygons(g)])
    return m._floors


def _rect(f):
    c0, r0, c1, r1 = region(f["rect"] if "rect" in f else f["cells"][0])
    return float(c0), float(r0), float(c1 + 1), float(r1 + 1)


def _clip(cv, ctx, g):
    crypt._clip(cv, ctx, g)


def _dot(cv, ctx, x, y, r, fill, lw=0.0, alpha=1.0):
    crypt._dot(cv, ctx, x, y, r, fill, lw, alpha)


def _mix(a, b, t):
    t = max(0.0, min(1.0, t))
    return Color(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t)


def _blobs(cv, ctx, g, n, rng, r, picks):
    """Watercolour mottling inside g: picks = [(color, alpha), ...]."""
    cv.saveState()
    _clip(cv, ctx, g)
    for x, y in W._points_in(g, n, rng):
        col, a = rng.choice(picks)
        cv.setFillColor(col)
        cv.setFillAlpha(a)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(*r) * ctx.s, rng, 9, 0.35), fill=1, stroke=0)
    cv.restoreState()


def _soft(x, y, rx, ry, rng):
    """Rounded, irregular patch."""
    return O.fix(Polygon(O.chaikin(W._stone_poly(x, y, rx, ry, rng, 0.0, 9, 0.25), 2, True)))


def _cracks(cv, ctx, g, n, rng, lw=0.55, alpha=0.5):
    for x, y in W._points_in(g, n, rng):
        a, pts = rng.uniform(0, 2 * math.pi), [(x, y)]
        for _ in range(rng.randint(2, 4)):
            a += rng.uniform(-0.8, 0.8)
            L = rng.uniform(0.14, 0.4)
            pts.append((pts[-1][0] + L * math.cos(a), pts[-1][1] + L * math.sin(a)))
        ST.ink_line(cv, ctx, pts, lw, C["ink"], alpha)


def _hatched(cv, ctx, g, style, spacing=0.25, lw=0.5, outline=0.9, dash=None):
    """Low-ink version of an area."""
    from layers import _hatch
    if outline:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], outline, dash=dash)
    if style:
        _hatch(cv, ctx, N.gpath(cv, ctx, g), style, C["lowink_hatch"], lw=lw, spacing=spacing, geom=g)


def _tuft(cv, ctx, x, y, rng, col, r=0.16, n=6):
    for _ in range(n):
        a = -math.pi / 2 + rng.uniform(-1.0, 1.0)
        L = r * rng.uniform(0.6, 1.2)
        N.polyline(cv, ctx, [(x, y), (x + L * math.cos(a), y + L * math.sin(a))], col, 0.8, 0.9)


# ------------------------------------------------------------ cliff faces
def _pairs(poly, mode, h, shelf=None):
    """[(top, foot)] round each ring of a polygon. `in`: the ground drops inward from the edge; `out`: it drops
    outward; `wall`: rock rises outward; `pass`: rock rises on the north side and drops away on the south side,
    as beside a road cut into a slope that climbs to the north. On `shelf` areas the north side drops away."""
    for ring in [poly.exterior] + list(poly.interiors):
        pts = O.densify(list(ring.coords)[:-1], 0.2, True)
        n = len(pts)
        out = []
        for i, p in enumerate(pts):
            a, b = pts[(i - 2) % n], pts[(i + 2) % n]
            tx, ty = b[0] - a[0], b[1] - a[1]
            t = math.hypot(tx, ty) or 1
            nx, ny = -ty / t, tx / t
            if poly.contains(Point(p[0] + nx * 0.04, p[1] + ny * 0.04)):
                nx, ny = -nx, -ny
            k = {"in": -1.0, "out": 1.0, "wall": 1.0}.get(mode, 0.0)
            if mode == "pass":
                k = max(-1.0, min(1.0, 0.35 - 1.5 * ny))
                q = (p[0] + nx * h * abs(k), p[1] + ny * h * abs(k))
                out.append((q, p) if k > 0 else (p, q))
                continue
            q = (p[0] + nx * h * k, p[1] + ny * h * k)
            drops = shelf is not None and ny < -0.5 and shelf.contains(Point(p))     # open side of a cliff ledge
            out.append((q, p) if mode == "wall" and not drops else (p, q))
        out.append(out[0])
        yield out


def _faces(cv, ctx, g, mode, h, rng, rock, light, dark=0.2, shelf=None):
    """Faceted rock faces along the edges of g, shaded away from the north-west light."""
    for poly in O.polygons(g):
        for pr in _pairs(poly, mode, h, shelf):
            i = 0
            while i < len(pr) - 1:
                j = min(len(pr) - 1, i + rng.randint(1, 4))
                (p0, q0), (p1, q1) = pr[i], pr[j]
                i = j
                if not FRAME.contains(Point(p0)):
                    continue
                dx, dy = (q0[0] + q1[0] - p0[0] - p1[0]) / 2, (q0[1] + q1[1] - p0[1] - p1[1]) / 2
                d = math.hypot(dx, dy)
                if d < 0.08:
                    continue
                away = -(dx / d * N.LIGHT[0] + dy / d * N.LIGHT[1])
                f0, f1, tone = rng.uniform(0.3, 0.6), rng.uniform(0.3, 0.6), rng.uniform(-0.05, 0.05)
                m0 = (p0[0] + (q0[0] - p0[0]) * f0, p0[1] + (q0[1] - p0[1]) * f0)
                m1 = (p1[0] + (q1[0] - p1[0]) * f1, p1[1] + (q1[1] - p1[1]) * f1)
                for quad, col, base in (([p0, p1, m1, m0], light, 0.0), ([m0, m1, q1, q0], rock, dark)):
                    W._poly_pts(cv, ctx, quad, fill=col)
                    a = base + 0.3 * away + tone
                    if a > 0:
                        W._poly_pts(cv, ctx, quad, fill=ST.SHADOW, alpha=min(0.75, a))
                u = rng.uniform(0.2, 0.8)
                a_ = (m0[0] + (m1[0] - m0[0]) * u, m0[1] + (m1[1] - m0[1]) * u)
                ST.ink_line(cv, ctx, [a_, (a_[0] + dx * 0.4, a_[1] + dy * 0.4)], 0.45, C["ink"], 0.45)
                ST.ink_line(cv, ctx, [p0, m0, q0], 0.75, C["ink"], 0.7)
                ST.ink_line(cv, ctx, [m0, m1], 0.5, C["ink"], 0.5)


# ------------------------------------------------------------ dispatch
def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    rng = rng_for(ctx.m.key, "chasm%d" % idx)
    r = spec["render"]
    if r in FLOORS:
        first = next(sp for _, _, sp in ctx.m.areas if sp.get("render") in FLOORS)
        if spec is first:
            _floor(cv, ctx, lowink)
        if r in ("scree", "snow_chute"):
            {"scree": _scree, "snow_chute": _chute}[r](cv, ctx, g, spec, rng, lowink)
        return
    {"cavern_rock": _relief, "alp": _relief, "mesa": _mesa, "isle": _isle, "temple_floor": _temple, "abyss": _abyss,
     "lip_ledge": _lip, "black_lake": _lake, "lake_rim": _rim, "quicksand": _quicksand,
     "flood_channel": _flood}[r](cv, ctx, g, spec, rng, lowink)


# ------------------------------------------------------------ rock
def _relief(cv, ctx, g, spec, rng, lowink):
    """Rock as inked facets, lit by the slope of a height field that rises away from the open floor."""
    floor = floor_geom(ctx.m)
    if lowink:
        return _hatched(cv, ctx, O.fix(g.difference(floor)), "diag", 0.3, outline=0)
    alp = spec["render"] == "alp"
    nz = O.Noise2D(rng_for(ctx.m.key, "height"), 4.5, 2)
    sn = O.Noise2D(rng_for(ctx.m.key, "snow"), 3.0, 2)
    lo, mid, hi = (H("#77736f"), H("#a09b93"), H("#d2cdc4")) if alp else (H("#37343f"), H("#56525f"), H("#827e8c"))

    def height(x, y):
        return 0.5 * min(3.0, floor.distance(Point(x, y))) + 7.0 * nz(x, y)
    ST.fill(cv, ctx, g, mid)
    open_ = O.fix(g.difference(floor.buffer(-0.2)))
    snow = []
    seeds = [(rng.uniform(-1.5, 47.5), rng.uniform(-1.5, 35.5)) for _ in range(3200 if alp else 2100)]
    for cg in voronoi_diagram(MultiPoint(seeds), envelope=FRAME).geoms:
        q = cg.intersection(open_)
        if q.is_empty:
            continue
        c = cg.centroid
        e = 0.35
        gx = (height(c.x + e, c.y) - height(c.x - e, c.y)) / (2 * e)
        gy = (height(c.x, c.y + e) - height(c.x, c.y - e)) / (2 * e)
        lit = 0.7 * (gx + gy) + rng.uniform(-0.12, 0.12)
        col = _mix(mid, hi, lit * 0.8) if lit > 0 else _mix(mid, lo, -lit * 0.95)
        if alp:                                   # snow lies high up (north) and on gentle, lit ground
            depth = sn(c.x, c.y) + 0.4 * (1 - c.y / 20.0) - 0.12 * abs(gx) - 0.1 * abs(gy)
            if depth > 0.5:
                snow.append(q)
                col = _mix(H("#cfdbe6"), WHITE, 0.6 + lit * 0.5)
        ST.fill(cv, ctx, q, col)
        if snow and snow[-1] is q:
            continue
        N.stroke_geom(cv, ctx, q, C["ink"], 0.5, 0.3)
        t = math.hypot(gx, gy)
        if t > 0.35:                              # strokes down the fall line
            for _ in range(2):
                x, y, L = c.x + rng.uniform(-0.3, 0.3), c.y + rng.uniform(-0.3, 0.3), rng.uniform(0.2, 0.5)
                N.polyline(cv, ctx, [(x, y), (x - gx / t * L, y - gy / t * L)], C["ink"], 0.7, 0.4)
    drift = O.fix(O.union(snow).buffer(0.12).buffer(-0.12))
    if not drift.is_empty:
        ST.ink_outline(cv, ctx, drift, rng, 0.9, H("#6f8499"), 0.7, 0.05)
        for x, y in W._points_in(drift, 520, rng):       # wind ripples
            N.polyline(cv, ctx, [(x, y), (x + 0.2, y + 0.05), (x + 0.42, y + 0.02)], H("#9db2c6"), 0.8, 0.6)
    _cracks(cv, ctx, open_, 420, rng, 0.7, 0.45)
    if alp:
        for x, y in W._points_in(open_.intersection(box(-2, 23, 48, 36)), 260, rng):   # turf low down
            _tuft(cv, ctx, x, y, rng, rng.choice([H("#7d8b4a"), H("#95a05a")]), 0.13, 5)
    else:
        ST.edge_wash(cv, ctx, open_, H("#1d1b26"), 0.9, 0.35, 5)


def _mesa(cv, ctx, g, spec, rng, lowink):
    """Sandstone in stepped, banded ledges that rise away from the canyon floor."""
    floor = floor_geom(ctx.m)
    if lowink:
        rock = O.fix(g.difference(floor))
        _hatched(cv, ctx, rock, "diag", 0.3, outline=0)
        for d in (1.6, 3.4, 5.6):
            N.stroke_geom(cv, ctx, floor.buffer(d), C["lowink_hatch"], 0.6)
        return
    ST.fill(cv, ctx, g, STRATA[-1])
    _blobs(cv, ctx, g, 700, rng, (0.4, 1.3), [(H("#f0cb97"), 0.22), (H("#b9713f"), 0.13), (H("#e9b67c"), 0.2)])
    for k, d in enumerate((9.2, 7.4, 5.9, 4.5, 3.2, 2.1, 1.2)):
        lv = floor.buffer(d, resolution=6).simplify(0.1)
        ring = O.union([O.fix(Polygon(O.displace(O.densify(list(p.exterior.coords)[:-1], 0.3, True), rng, 0.34, 2.2, True)))
                        for p in O.polygons(lv)])
        ST.fill(cv, ctx, ring, STRATA[k])
        for o, a in ((0.12, 0.3), (0.26, 0.2), (0.45, 0.12)):       # the step above shades the north and west side
            ST.fill(cv, ctx, O.fix(ring.difference(translate(ring, o, o * 1.2))), H("#4a2412"), a)
        ST.fill(cv, ctx, O.fix(ring.difference(translate(ring, -0.09, -0.11))), H("#ffe9c2"), 0.55)
        ST.ink_outline(cv, ctx, ring, rng, 1.0, H("#5b2f18"), 0.8, 0.015)
        band = O.fix(ring.difference(floor.buffer(max(0.0, d - 1.0))))
        for q in (0.3, 0.62):                                       # thin beds within the step
            coast._lines_in(cv, ctx, O.fix(ring.buffer(-q)), rng, H("#8a4a26"), 0.7, 0.4, 0.0, 2.6)
        _cracks(cv, ctx, band, band.area * 0.35, rng, 0.6, 0.45)
    top = O.fix(g.difference(floor.buffer(1.3)))
    for x, y in W._points_in(top, 420, rng):
        if rng.random() < 0.55:
            W._pebble(cv, ctx, x, y, rng.uniform(0.05, 0.14), rng, rng.choice(STRATA), 0.6)
        else:
            _tuft(cv, ctx, x, y, rng, rng.choice([H("#7f8347"), H("#9a9150"), H("#6b6a38")]), 0.17, 6)


# ------------------------------------------------------------ floors
def _ground(cv, ctx, g, th, rng, walls=True, shelf=None):
    """Texture shared by every open floor."""
    ST.fill(cv, ctx, g, th["base"])
    _blobs(cv, ctx, g, g.area * 3.2, rng, (0.25, 0.75), [(th["light"], 0.3), (th["dark"], 0.13), (th["light"], 0.2)])
    ST.dashes(cv, ctx, g, rng, 2.2, th["dark"], 0.6, 0.8, 0.16)
    _cracks(cv, ctx, g.buffer(-0.2), g.area * 0.35, rng, 0.5, 0.35)
    for x, y in W._points_in(g.buffer(-0.08), g.area * 1.4, rng):
        W._pebble(cv, ctx, x, y, rng.choice((0.02, 0.03, 0.04, 0.07)), rng, rng.choice([th["light"], th["rock_light"], th["dark"]]),
                  0.4, False)
    if walls:                                    # the rock to the north and west throws its shadow on the floor
        for d, a in ((0.7, 0.1), (0.48, 0.12), (0.28, 0.14)):
            s = O.fix(g.difference(translate(g, d, d * 1.1)))
            ST.fill(cv, ctx, s if shelf is None else O.fix(s.difference(shelf)), ST.SHADOW, a)
    ST.edge_wash(cv, ctx, g, th["dark"], 0.4, 0.4, 5)


def _floor(cv, ctx, lowink):
    m, g = ctx.m, floor_geom(ctx.m)
    if lowink:
        N.stroke_geom(cv, ctx, g, C["ink"], 1.8)
        return
    rng = rng_for(m.key, "floor")
    th = _theme(m)
    is_pass = th is THEME["pass"]
    if is_pass:
        ST.soft_shadow(cv, ctx, g, 0.15, 0.55, 0.9, 0.35, 5)
    shelf = O.union([a.buffer(0.3) for _, a, sp, _i in N.art(m) if sp.get("shelf")])
    shelf = None if shelf.is_empty else shelf
    _faces(cv, ctx, g, "pass" if is_pass else "wall", 0.95 if is_pass else 0.75, rng, th["rock"], th["rock_light"], shelf=shelf)
    _ground(cv, ctx, g, th, rng, not is_pass, shelf)
    for p in O.polygons(g):                      # fallen stones at the foot of the walls
        ring = p.exterior
        k = 0.0
        while k < ring.length:
            q = ring.interpolate(k)
            k += rng.uniform(0.35, 1.5)
            c = p.buffer(-0.16)
            if c.is_empty or not FRAME.contains(q):
                continue
            e = O.union([c]).boundary
            z = e.interpolate(e.project(q))
            W._pebble(cv, ctx, z.x, z.y, rng.uniform(0.04, 0.12), rng, th["rock_light"], 0.7)
    if is_pass:                                  # wheel ruts and drifted snow along the upper road
        for _, a, sp, _i in N.art(m):
            if "curve" in sp and sp.get("ruts", True):
                spine, nm = W._spine(sp)
                for off in (-0.42, 0.42):
                    pts = [(p[0] + n[0] * off, p[1] + n[1] * off) for p, n in zip(spine, nm)]
                    W._broken_strokes(cv, ctx, O.displace(pts, rng, 0.05, 1.3, False), g, rng, th["dark"], 2.0, 0.6, -0.25, 3.0)
        high = O.fix(g.intersection(box(-2, -2, 48, 15)))
        for x, y in W._points_in(high, 60, rng):
            s = O.fix(_soft(x, y, rng.uniform(0.25, 0.7), rng.uniform(0.12, 0.3), rng).intersection(g))
            ST.fill(cv, ctx, translate(s, 0.03, 0.04), H("#8fa3b8"), 0.5)
            ST.fill(cv, ctx, s, WHITE, 0.85)
    ST.ink_outline(cv, ctx, g, rng, 1.9, C["ink"], 0.95, 0.015)


def _scree(cv, ctx, g, spec, rng, lowink):
    """A fan of loose, sharp stones; the coarse ones lie at its foot (south)."""
    if lowink:
        _hatched(cv, ctx, g, "dots", dash=(4, 3))
        for x, y in W._points_in(g, g.area * 2.5, rng):
            N.stroke_geom(cv, ctx, Polygon(W._stone_poly(x, y, 0.1, 0.07, rng, rng.uniform(0, 3), 5)), C["lowink_line"], 0.5)
        return
    y0, y1 = g.bounds[1], g.bounds[3]
    ST.fill(cv, ctx, g, H("#a8a196"), 0.85)
    for x, y in W._points_in(g, g.area * 1.6, rng):                 # runnels where the stones slid
        N.polyline(cv, ctx, ST.wobble([(x, y), (x + rng.uniform(-0.2, 0.2), y + rng.uniform(0.6, 1.4))], rng, 0.06),
                   H("#6f695f"), 1.0, 0.4)
    pts = sorted(W._points_in(g.buffer(0.1), g.area * 15, rng), key=lambda p: p[1])
    for x, y in pts:
        t = (y - y0) / (y1 - y0)
        r = rng.uniform(0.035, 0.07) + 0.12 * t * rng.random() ** 2
        q = W._stone_poly(x, y, r, r * rng.uniform(0.5, 0.8), rng, rng.uniform(0, 3), 5, 0.25)
        if r > 0.09:
            W._poly_pts(cv, ctx, [(a + 0.03, b + 0.05) for a, b in q], fill=ST.SHADOW, alpha=0.4)
        W._poly_pts(cv, ctx, q, fill=rng.choice(GRANITE), stroke=C["ink"], lw=0.5, salpha=0.75)
    ST.ink_outline(cv, ctx, g, rng, 0.8, C["ink"], 0.4, 0.05)


def _chute(cv, ctx, g, spec, rng, lowink):
    """Avalanche track: smooth snow with runnels and a tongue of debris at the foot."""
    if lowink:
        return _hatched(cv, ctx, g, None, dash=(6, 3))
    ST.fill(cv, ctx, g.buffer(0.12), H("#9fb2c6"), 0.7)
    ST.fill(cv, ctx, g, H("#f3f7fa"))
    ST.edge_wash(cv, ctx, g, H("#8fa8c0"), 0.5, 0.45, 5)
    x0, y0, x1, y1 = g.bounds
    for k in range(9):
        x = x0 + (x1 - x0) * (k + 0.5) / 9 + rng.uniform(-0.1, 0.1)
        pts = O.displace(O.densify([(x, y0), (x + rng.uniform(-0.2, 0.2), y1)], 0.3, False), rng, 0.12, 2.5, False)
        W._broken_strokes(cv, ctx, pts, g, rng, H("#8fa8c0"), 1.4, 0.7, 0.0, 1.8)
    for x, y in W._points_in(g.intersection(box(x0, y1 - 3.2, x1, y1)), 170, rng):
        r = rng.uniform(0.06, 0.19)
        ST.fill(cv, ctx, Point(x + 0.03, y + 0.05).buffer(r), H("#7f97b0"), 0.6)
        W._poly_pts(cv, ctx, W._stone_poly(x, y, r, r * 0.8, rng, 0, 7, 0.2), fill=WHITE, stroke=H("#6d8298"), lw=0.6)
    ST.ink_outline(cv, ctx, g, rng, 1.0, H("#5d7288"), 0.8, 0.02)


def _isle(cv, ctx, g, spec, rng, lowink):
    """Rock island standing out of the lake."""
    if lowink:
        return N.stroke_geom(cv, ctx, g, C["ink"], 1.6)
    th = THEME["cavern_floor"]
    ST.soft_shadow(cv, ctx, g, 0.4, 0.55, 0.7, 0.6, 6, H("#050a0e"))
    _faces(cv, ctx, g, "out", 0.55, rng, th["rock"], th["rock_light"])
    _ground(cv, ctx, g, dict(th, base=H("#b0aba6"), light=H("#d0cbc2")), rng, False)
    ST.ink_outline(cv, ctx, g, rng, 1.8, C["ink"], 0.95, 0.02)


def _temple(cv, ctx, g, spec, rng, lowink):
    """Rock-cut hall: sandstone flags inside smooth walls."""
    g = O.union([box(c, r, c + 1, r + 1) for c, r in sorted(dict((id(s), cs) for _, cs, s in ctx.m.areas)[id(spec)])])
    if lowink:
        return N.stroke_geom(cv, ctx, g, C["ink"], 1.8)
    ST.fill(cv, ctx, O.fix(g.buffer(0.32, join_style=2)), H("#8f5a34"))
    N.stroke_geom(cv, ctx, O.fix(g.buffer(0.32, join_style=2)), C["ink"], 1.6)
    ST.fill(cv, ctx, g, H("#a97a4a"))
    x0, y0, x1, y1 = g.bounds
    y, row = y0, 0
    while y < y1 - 0.01:
        x = x0 - (0.45 if row % 2 else 0.0)
        while x < x1:
            q = box(x + 0.02, y + 0.02, x + 0.88, y + 0.58).intersection(g)
            if not q.is_empty and q.area > 0.01 and rng.random() > 0.03:
                ST.fill(cv, ctx, q, rng.choice(SANDSTONE))
                N.stroke_geom(cv, ctx, q, C["ink"], 0.5, 0.6)
            x += 0.9
        y += 0.6
        row += 1
    _cracks(cv, ctx, g.buffer(-0.2), g.area * 0.5, rng, 0.6, 0.5)
    for d, a in ((0.6, 0.16), (0.35, 0.18), (0.18, 0.18)):
        ST.fill(cv, ctx, O.fix(g.difference(translate(g, d, d * 1.1))), ST.SHADOW, a)
    for x, y in W._points_in(g, 22, rng):                           # sand blown in from the wash
        ST.fill(cv, ctx, O.fix(_soft(x, y1 - (y1 - y) * 0.45, rng.uniform(0.3, 0.7), 0.25, rng).intersection(g)), H("#f3dfb0"), 0.4)
    N.stroke_geom(cv, ctx, g, C["ink"], 2.0)


# ------------------------------------------------------------ depths
def _abyss(cv, ctx, g, spec, rng, lowink):
    """A drop, seen from above. `bottom: void` fades to black, `river` shows white water far below,
    `rocks` a boulder-strewn foot."""
    bottom, th = spec.get("bottom", "void"), _theme(ctx.m)
    if lowink:
        N.stroke_geom(cv, ctx, g, C["ink"], 2.0)
        return _hatched(cv, ctx, O.fix(g.buffer(-0.3)), "cross", 0.22, outline=0)
    h = float(spec.get("wall", 0.95))
    cv.saveState()
    _clip(cv, ctx, g)
    if bottom == "void":
        ST.fill(cv, ctx, g, VOID[0])
        for k in range(1, 9):                    # ledges and buttresses going down into the dark
            lv = O.fix(g.buffer(-0.28 * k))
            if lv.is_empty:
                break
            lv = O.union([O.fix(Polygon(O.displace(O.densify(list(p.exterior.coords)[:-1], 0.25, True), rng, 0.2, 1.1, True)))
                          for p in O.polygons(lv)])
            ST.fill(cv, ctx, lv, _mix(VOID[1], VOID[4], (k - 1) / 5.0))
            ST.ink_outline(cv, ctx, lv, rng, 0.7, H("#6d687c"), max(0.05, 0.5 - 0.09 * k), 0.02)
        _faces(cv, ctx, g, "in", h, rng, th["rock"], th["rock_light"], 0.35)
        for x, y in W._points_in(g.buffer(-0.9), g.area * 0.4, rng):  # thin mist
            ST.glow(cv, ctx, x, y, rng.uniform(0.5, 1.3), H("#8fa0c8"), 0.1, 4, 0.45)
    else:
        ST.fill(cv, ctx, g, H("#5d574f"))
        inner = O.fix(g.buffer(-h * 0.85))
        if bottom == "river":
            ST.fill(cv, ctx, inner, H("#4d8ba3"))
            ST.edge_wash(cv, ctx, inner, H("#1e4354"), 0.35, 0.6, 4)
            x0, y0, x1, y1 = inner.bounds
            for k in range(70):
                y = rng.uniform(y0, y1)
                pts = O.displace(O.densify([(x0, y), (x1, y)], 0.25, False), rng, 0.16, 1.4, False)
                W._broken_strokes(cv, ctx, pts, inner, rng, rng.choice([WHITE, H("#a9d2de")]), rng.uniform(1.0, 2.8), 0.7, 0.12, 1.0)
        n = inner.area * (1.2 if bottom == "river" else 5)
        for x, y in W._points_in(inner, n, rng):
            W._pebble(cv, ctx, x, y, rng.uniform(0.06, 0.24), rng, rng.choice(GRANITE), 0.8)
        ST.fill(cv, ctx, g, H("#1a1c2a"), 0.18)                       # depth haze over the bottom
        _faces(cv, ctx, g, "in", h, rng, th["rock"], th["rock_light"], 0.3)
    for d, a in ((0.9, 0.2), (0.5, 0.2)):
        ST.fill(cv, ctx, O.fix(g.difference(translate(g, d, d * 1.1))), H("#08070c"), a)
    cv.restoreState()
    ST.ink_outline(cv, ctx, g, rng, 2.4, C["ink"], 0.95, 0.02)


def _lip(cv, ctx, g, spec, rng, lowink):
    """Shelf one step below the floor, along the lip of the chasm."""
    if lowink:
        return _hatched(cv, ctx, g, "diag", 0.35, dash=(5, 3))
    th = THEME["cavern_floor"]
    ST.fill(cv, ctx, g, _mix(th["base"], th["dark"], 0.55))
    _blobs(cv, ctx, g, g.area * 4, rng, (0.2, 0.45), [(th["light"], 0.16), (H("#3a3644"), 0.2)])
    cv.saveState()
    _clip(cv, ctx, g)
    _faces(cv, ctx, g, "in", 0.26, rng, th["rock"], th["rock_light"], 0.25)
    cv.restoreState()
    _cracks(cv, ctx, g, g.area * 1.5, rng, 0.6, 0.6)
    ST.ink_outline(cv, ctx, g, rng, 1.6, C["ink"], 0.95, 0.02)


# ------------------------------------------------------------ water and sand
def _rim(cv, ctx, g, spec, rng, lowink):
    """Shallows. Areas with the same `join:` name draw as one, so a stream runs into the lake without a line."""
    if spec.get("join"):
        same = [(a, sp) for _, a, sp, _i in N.art(ctx.m) if sp.get("join") == spec["join"]]
        if same[0][1] is not spec:
            return
        g = O.union([a for a, _ in same])
    if lowink:
        return coast._lowink(cv, ctx, g, rng, "waves", dash=(4, 3))
    ST.fill(cv, ctx, g.buffer(0.22), H("#4a4753"), 0.5)
    ST.fill(cv, ctx, g, H("#5f8b95"))
    ST.edge_wash(cv, ctx, g, H("#a9c8c9"), 0.18, 0.5, 3)
    for x, y in W._points_in(g, g.area * 2.2, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.03, 0.09), rng, rng.choice([H("#8d9aa0"), H("#6f7d86")]), 0.4, False)
    coast._lines_in(cv, ctx, O.fix(g.buffer(-0.15)), rng, WHITE, 0.8, 0.5, 0.05, 1.2)
    ST.ink_outline(cv, ctx, g, rng, 1.2, H("#1c3a46"), 0.9)


def _lake(cv, ctx, g, spec, rng, lowink):
    """Still black water: a dark sheet with faint ripples and the glimmer of the fungi."""
    if lowink:
        return coast._lowink(cv, ctx, g, rng, "waves2")
    W._feather(cv, ctx, g, H("#2f6171"), None, 0.3, 5, 0.9)
    for k, col in enumerate((H("#234d5d"), H("#193d4d"), H("#112f3d"), H("#0c2430"))):
        ST.fill(cv, ctx, O.fix(g.buffer(-0.45 * (k + 1))), col, 0.85)
    for k in range(12):
        coast._lines_in(cv, ctx, O.fix(g.buffer(-0.35 - 0.65 * k)), rng, H("#7fb6c2"), 0.8, 0.45 - 0.025 * k, 0.3, 1.7)
    for x, y in W._points_in(g.buffer(-1.0), 26, rng):                # rings where drops fall from the roof
        for r in (0.1, 0.22, 0.36):
            N.stroke_geom(cv, ctx, Point(x, y).buffer(r), H("#a6d3da"), 0.6, 0.45 - r)


def _quicksand(cv, ctx, g, spec, rng, lowink):
    if lowink:
        for k in range(4):
            N.stroke_geom(cv, ctx, O.fix(g.buffer(-0.22 * k)), C["lowink_line"], 0.8, dash=(3, 2))
        return
    ST.fill(cv, ctx, g.buffer(0.15), H("#b98f58"), 0.5)
    ST.fill(cv, ctx, g, H("#c79f66"))
    c = g.centroid
    for k in range(1, 6):
        r = O.fix(g.buffer(-0.19 * k))
        if r.is_empty:
            break
        ST.fill(cv, ctx, r, H("#8a6438"), 0.17)
        ST.ink_outline(cv, ctx, r, rng, 0.9, H("#5f4223"), 0.65, 0.04)
    for _ in range(9):
        a, d = rng.uniform(0, 6.28), rng.uniform(0.1, 0.8)
        _dot(cv, ctx, c.x + d * math.cos(a), c.y + d * math.sin(a), rng.uniform(0.03, 0.06), H("#ecd2a0"), 0.5)
    ST.ink_outline(cv, ctx, g, rng, 1.3, H("#5f4223"), 0.9, 0.03)


def _flood(cv, ctx, g, spec, rng, lowink):
    """Dry flood channel: a scoured bed of cracked mud and gravel strings, with arrows along the flow."""
    pts, nm = W._spine(spec)
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8, dash=(7, 4))
    else:
        g = O.fix(g.intersection(floor_geom(ctx.m).buffer(-0.15)))
        W._feather(cv, ctx, g, H("#c9a570"), None, 0.25, 4, 0.6)
        for x, y in W._points_in(g.buffer(-0.2), g.area * 1.9, rng):  # mud curls
            r = rng.uniform(0.16, 0.34)
            q = W._stone_poly(x, y, r, r * 0.75, rng, rng.uniform(0, 3), 6, 0.2)
            W._poly_pts(cv, ctx, q, fill=rng.choice([H("#dcbc88"), H("#d0ab74"), H("#e6caa0")]), stroke=H("#8d6a40"), lw=0.6,
                        alpha=0.8, salpha=0.7)
        for off in (-1.15, -0.4, 0.45, 1.2):
            ln = O.displace([(p[0] + n[0] * off, p[1] + n[1] * off) for p, n in zip(pts, nm)], rng, 0.2, 2.5, False)
            W._broken_strokes(cv, ctx, ln, g, rng, H("#8d6a40"), 1.3, 0.6, -0.05, 2.4)
        for x, y in W._points_in(g, g.area * 2.2, rng):
            W._pebble(cv, ctx, x, y, rng.uniform(0.03, 0.09), rng, rng.choice(STRATA + [H("#cbb898")]), 0.5)
    blue = C["lowink_line"] if lowink else H("#2f6c8c")
    for i in range(9, len(pts) - 12, 24):
        (x, y), (nx, ny) = pts[i], nm[i]
        a, b = pts[i + 6][0] - x, pts[i + 6][1] - y
        L = math.hypot(a, b)
        a, b = a / L, b / L
        if not (0.8 < x < 45 and 0.8 < y < 33.2):
            continue
        shaft = [(x - a * 0.5, y - b * 0.5), (x + a * 0.35, y + b * 0.35)]
        for col, lw in ((WHITE, 5.5), (blue, 3.0)):
            N.polyline(cv, ctx, shaft, col, lw, 0.9)
        W._poly_pts(cv, ctx, [(x + a * 0.7, y + b * 0.7), (x + a * 0.3 - b * 0.18, y + b * 0.3 + a * 0.18),
                              (x + a * 0.3 + b * 0.18, y + b * 0.3 - a * 0.18)], fill=blue, stroke=WHITE, lw=0.8)


# ------------------------------------------------------------ layer 03 features
def draw_feature(cv, ctx, f):
    rng = rng_for(ctx.m.key, "chf_" + f["name"])
    {"rock_bridge": _rock_bridge, "rope_bridge": _rope_bridge, "arch_bridge": _arch_bridge, "raft": _raft,
     "roost": _roost, "rock_column": _column, "stalagmites": _stalagmites, "temple_front": _front,
     "colossus": _colossus, "fallen_column": _fallen, "rope_ladder": _rope_ladder, "beacon": _beacon,
     "waterfall": _waterfall, "altar": _altar}[f["type"]](cv, ctx, f, rng)


def _rock_bridge(cv, ctx, f, rng):
    """Natural arch, east-west, one square wide, flaring where it joins the floor."""
    x0, y0, x1, y1 = _rect(f)
    ym, n = (y0 + y1) / 2, 40
    up, dn = [], []
    n1, n2 = O.Noise1D(rng, 1.4, 2), O.Noise1D(rng, 1.4, 2)
    for i in range(n + 1):
        t = i / n
        x = x0 - 0.5 + (x1 - x0 + 1.0) * t
        w = 0.47 + 0.5 * max(0.0, abs(2 * t - 1) - 0.74) * 4
        up.append((x, ym - w - 0.07 * n1(x)))
        dn.append((x, ym + w + 0.07 * n2(x)))
    g = O.fix(Polygon(up + dn[::-1]))
    th = THEME["cavern_floor"]
    gap = O.union([a for _, a, sp, _i in N.art(ctx.m) if sp.get("render") == "abyss"])
    cv.saveState()
    _clip(cv, ctx, gap)                                     # sides and shadow only over the drop
    ST.soft_shadow(cv, ctx, g, 0.6, 0.95, 0.4, 0.6, 5, H("#000000"))
    _faces(cv, ctx, g, "out", 0.3, rng, th["rock"], th["rock_light"])
    cv.restoreState()
    ST.fill(cv, ctx, g, th["base"])
    cv.saveState()
    _clip(cv, ctx, gap.buffer(0.25))
    _blobs(cv, ctx, g, 40, rng, (0.15, 0.4), [(th["light"], 0.4), (th["dark"], 0.2)])
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.0, 0.1))), WHITE, 0.35)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.0, -0.13))), ST.SHADOW, 0.35)
    _cracks(cv, ctx, g.buffer(-0.12), 26, rng, 0.8, 0.75)
    for side in (up, dn):
        ST.ink_line(cv, ctx, side, 1.8, C["ink"], 0.95)
    cv.restoreState()


def _rope_bridge(cv, ctx, f, rng):
    """Plank and rope bridge, east-west, a little slack in the middle and with boards missing."""
    x0, y0, x1, y1 = _rect(f)
    a, b, ym = x0 - 0.25, x1 + 0.25, (y0 + y1) / 2

    def sag(x):
        return 0.12 * math.sin(math.pi * (x - a) / (b - a))
    cv.saveState()
    _clip(cv, ctx, O.union([g for _, g, sp, _i in N.art(ctx.m) if sp.get("render") == "abyss"]))
    for off in (-0.4, 0.4):
        N.polyline(cv, ctx, [(a + (b - a) * k / 20, ym + off + 0.75 + sag(a + (b - a) * k / 20)) for k in range(21)],
                   H("#000000"), 5, 0.35)
    cv.restoreState()
    x = a
    while x < b - 0.12:
        w = rng.uniform(0.17, 0.23)
        if rng.random() > 0.1 or x < a + 0.4 or x > b - 0.6:
            t = rng.uniform(-0.03, 0.03)
            q = [(x, ym - 0.4 + sag(x)), (x + w, ym - 0.4 + t + sag(x)), (x + w, ym + 0.4 + t + sag(x)), (x, ym + 0.4 + sag(x))]
            W._poly_pts(cv, ctx, q, fill=rng.choice([WOOD, H("#b08a5c"), H("#8d6a42")]), stroke=C["ink"], lw=0.8)
            N.polyline(cv, ctx, [(x + w / 2, ym - 0.32 + sag(x)), (x + w / 2, ym + 0.32 + sag(x))], WOOD_DARK, 0.4, 0.7)
        x += w + 0.035
    for off in (-0.45, 0.45):
        ln = [(a + (b - a) * k / 24, ym + off + sag(a + (b - a) * k / 24)) for k in range(25)]
        N.polyline(cv, ctx, ln, C["ink"], 4.0)
        N.polyline(cv, ctx, ln, ROPE, 2.6)
        for p in ln[1:-1:2]:
            N.polyline(cv, ctx, [(p[0], p[1] - 0.05), (p[0] + 0.05, p[1] + 0.05)], C["ink"], 0.8)
        for x in (a, b):
            _dot(cv, ctx, x + 0.04, ym + off + 0.06, 0.14, ST.SHADOW, alpha=0.4)
            _dot(cv, ctx, x, ym + off, 0.12, WOOD_DARK, 1.1)
            _dot(cv, ctx, x, ym + off, 0.055, WOOD)


def _arch_bridge(cv, ctx, f, rng):
    """Dressed-stone bridge, north-south, one square wide between its parapets."""
    x0, y0, x1, y1 = _rect(f)
    g = box(x0 + 0.02, y0 - 0.35, x1 - 0.02, y1 + 0.35)
    ST.soft_shadow(cv, ctx, g, 0.6, 0.35, 0.3, 0.55, 5, H("#000000"))
    ST.fill(cv, ctx, g, H("#8a847a"))
    y = y0 - 0.33
    while y < y1 + 0.3:
        h = rng.uniform(0.22, 0.32)
        xs = [x0 + 0.16, x0 + 0.16 + rng.uniform(0.25, 0.42), x1 - 0.16]
        for a, b in zip(xs, xs[1:]):
            W._poly_pts(cv, ctx, [(a + 0.01, y), (b - 0.01, y), (b - 0.01, y + h - 0.02), (a + 0.01, y + h - 0.02)],
                        fill=rng.choice(GRANITE), stroke=C["ink"], lw=0.6, salpha=0.7)
        y += h
    for x in (x0 + 0.09, x1 - 0.09):
        W._blocks_along(cv, ctx, (x, y0 - 0.35), (x, y1 + 0.35), 0.17, rng)
        for yy in (y0 - 0.38, y1 + 0.38):
            q = box(x - 0.14, yy - 0.14, x + 0.14, yy + 0.14)
            crypt._slab(cv, ctx, q, GRANITE[2], rng, 1.0, 0.05, 0.04)
    N.stroke_geom(cv, ctx, g, C["ink"], 1.4)


def _log(cv, ctx, a, b, w, rng):
    N.polyline(cv, ctx, [(a[0] + 0.04, a[1] + 0.07), (b[0] + 0.04, b[1] + 0.07)], ST.SHADOW, w * ctx.s, 0.35)
    N.polyline(cv, ctx, [a, b], C["ink"], w * ctx.s + 2)
    N.polyline(cv, ctx, [a, b], rng.choice([WOOD, H("#8b6b48"), H("#94744c")]), w * ctx.s)
    N.polyline(cv, ctx, [(a[0], a[1] - w * 0.2), (b[0], b[1] - w * 0.2)], H("#c9a878"), 0.9, 0.7)
    for p in (a, b):
        _dot(cv, ctx, p[0], p[1], w * 0.42, H("#c8a878"), 0.7)


def _raft(cv, ctx, f, rng):
    """Raft of five logs, split in two, its lashings trailing."""
    cx, cy = f["center"]
    t = math.radians(f.get("angle", 0))

    def P(u, v):
        return cx + u * math.cos(t) - v * math.sin(t), cy + u * math.sin(t) + v * math.cos(t)
    for k in range(5):
        v = -0.52 + 0.26 * k
        slip = 0.0 if k < 3 else 0.35
        _log(cv, ctx, P(-0.95 + slip + rng.uniform(-0.1, 0.1), v + slip * 0.6), P(0.95 + slip + rng.uniform(-0.2, 0.1), v + slip * 0.9),
             0.2, rng)
    for u in (-0.6, 0.55):
        N.polyline(cv, ctx, [P(u, -0.62), P(u + 0.03, 0.1)], C["ink"], 3.6)
        N.polyline(cv, ctx, [P(u, -0.62), P(u + 0.03, 0.1)], ROPE, 2.4)
    N.polyline(cv, ctx, ST.wobble([P(0.55, 0.1), P(0.9, -0.2), P(1.3, 0.15), P(1.5, -0.15)], rng, 0.08), ROPE, 1.8)
    _log(cv, ctx, P(-1.5, 0.9), P(-0.5, 1.15), 0.15, rng)
    N.polyline(cv, ctx, [P(1.1, -0.9), P(1.9, -0.45)], WOOD_DARK, 3.0)                 # the paddle
    ST.fill(cv, ctx, rotate(box(P(2.0, -0.4)[0] - 0.2, P(2.0, -0.4)[1] - 0.08, P(2.0, -0.4)[0] + 0.2, P(2.0, -0.4)[1] + 0.08),
                            f.get("angle", 0) + 30), WOOD)


def _roost(cv, ctx, f, rng):
    """Dragon roost: scorched, claw-scored rock with gnawed bones and a scatter of coin."""
    x0, y0, x1, y1 = _rect(f)
    cx, cy, R = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2
    for k in range(6):
        ST.fill(cv, ctx, Polygon(W._stone_poly(cx, cy, R * (0.98 - 0.13 * k), R * (0.92 - 0.13 * k), rng, 0.3, 14, 0.12)),
                H("#1f1a1c"), 0.13)
    for k in range(9):                                       # claw marks, three abreast
        a, d = rng.uniform(0, 6.28), rng.uniform(0.35, 0.9) * R
        x, y, t = cx + d * math.cos(a), cy + d * math.sin(a), rng.uniform(0, 3.1)
        for j in (-0.1, 0.0, 0.1):
            p = (x - j * math.sin(t), y + j * math.cos(t))
            q = (p[0] + 0.45 * math.cos(t + j), p[1] + 0.45 * math.sin(t + j))
            N.polyline(cv, ctx, [p, q], H("#17131a"), 1.6, 0.85)
            N.polyline(cv, ctx, [(p[0] + 0.02, p[1] + 0.02), (q[0] + 0.02, q[1] + 0.02)], H("#e0dbd4"), 0.5, 0.7)
    gx, gy = x1 - 1.0, y0 + 0.95                             # the start of a hoard
    ST.fill(cv, ctx, _soft(gx, gy, 0.72, 0.52, rng), H("#8a6420"), 0.9)
    for _ in range(170):
        a, d = rng.uniform(0, 6.28), abs(rng.gauss(0, 0.38))
        _dot(cv, ctx, gx + d * math.cos(a), gy + d * 0.75 * math.sin(a), rng.uniform(0.03, 0.055), rng.choice(GOLD), 0.4)
    for col, dx, dy in ((H("#b23a48"), -0.2, 0.1), (H("#3f7fae"), 0.25, -0.1), (H("#4f9a63"), 0.05, 0.28)):
        W._poly_pts(cv, ctx, W._stone_poly(gx + dx, gy + dy, 0.07, 0.06, rng, 0, 6, 0.1), fill=col, stroke=C["ink"], lw=0.6)
    for _ in range(9):
        a, d = rng.uniform(1.5, 4.6), rng.uniform(0.55, 0.95) * R
        crypt._bone(cv, ctx, cx + d * math.cos(a), cy + d * math.sin(a), rng.uniform(0.25, 0.5), rng.uniform(0, 3.1))
    crypt._skull(cv, ctx, x0 + 0.8, y1 - 0.8, 0.17, 0.4)


def _column(cv, ctx, f, rng):
    """Natural pillar where stalactite and stalagmite have joined."""
    x0, y0, x1, y1 = _rect(f)
    cx, cy, R = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2 * 0.95
    th = _theme(ctx.m)
    g = O.fix(Polygon(O.chaikin(W._stone_poly(cx, cy, R, R, rng, 0, 13, 0.1), 2, True)))
    ST.soft_shadow(cv, ctx, g, 0.3, 0.38, 0.35, 0.55, 5)
    for k, c in enumerate((th["rock"], _mix(th["rock"], th["rock_light"], 0.5), th["rock_light"], th["light"])):
        q = translate(O.fix(g.buffer(-R * 0.24 * k)), -0.03 * k, -0.035 * k)
        ST.fill(cv, ctx, q, c)
        ST.fill(cv, ctx, O.fix(q.difference(translate(q, -0.09, -0.11))), ST.SHADOW, 0.32)
        ST.ink_outline(cv, ctx, q, rng, 1.5 if k == 0 else 0.7, C["ink"], 0.9 if k == 0 else 0.6, 0.02)


def _stalagmites(cv, ctx, f, rng):
    """Field of stalagmites: half cover, difficult."""
    pts = []
    for c, r in sorted(ctx.m.feature_cells[f["name"]]):
        for dx, dy, big in ((0.3, 0.32, 1), (0.72, 0.6, 1), (0.25, 0.78, 0), (0.75, 0.2, 0)):
            pts.append((r + dy + rng.uniform(-0.1, 0.1), c + dx + rng.uniform(-0.1, 0.1), rng.uniform(0.15, 0.22) if big else 0.09))
    th = THEME["cavern_floor"]
    for y, x, r in sorted(pts):
        ST.fill(cv, ctx, Polygon([(x - r * 0.7, y + r * 0.7), (x + r * 0.7, y - r * 0.7), (x + r * 3.2, y + r * 3.6)]), ST.SHADOW, 0.35)
        for k, col in enumerate((th["rock"], th["rock_light"], WHITE)):
            _dot(cv, ctx, x - 0.02 * k, y - 0.02 * k, r * (1 - 0.34 * k), col, 0.9 if k == 0 else 0.4)


def _front(cv, ctx, f, rng):
    """Temple facade cut into the cliff, from above: cornice, engaged columns and steps. `door: [x0, x1]`."""
    x0, y0, x1, y1 = _rect(f)
    d0, d1 = f["door"]
    ST.soft_shadow(cv, ctx, box(x0, y0 + 0.2, x1, y1 + 0.1), 0.25, 0.4, 0.3, 0.5, 5)
    for k in range(4):                                        # steps down to the wash
        crypt._slab(cv, ctx, box(d0 - 1.1 + 0.18 * k, y1 - 0.1, d1 + 1.1 - 0.18 * k, y1 + 0.95 - 0.24 * k), SANDSTONE[k % 4], rng,
                    0.9, 0.05 if k == 0 else 0, 0.04)
    for a, b in ((x0, d0), (d1, x1)):
        crypt._slab(cv, ctx, box(a, y0 + 0.08, b, y1), H("#d8a871"), rng, 1.6, 0, 0.09)
        crypt._slab(cv, ctx, box(a + 0.06, y0 + 0.3, b - 0.06, y0 + 0.58), H("#ecc894"), rng, 0.9, 0, 0.05)
        x = a + 0.18
        while x < b - 0.2:                                    # carved frieze
            _dot(cv, ctx, x, y0 + 0.44, 0.07, H("#b06f3c"), 0.6)
            N.polyline(cv, ctx, [(x + 0.12, y0 + 0.34), (x + 0.2, y0 + 0.54)], H("#7a4522"), 0.9)
            x += 0.33
        n = max(2, int(round(b - a)))
        for k in range(n):
            x = a + (b - a) * (k + 0.5) / n
            _dot(cv, ctx, x + 0.06, y1 + 0.02, 0.29, ST.SHADOW, alpha=0.35)
            _dot(cv, ctx, x, y1 - 0.08, 0.28, H("#cf9c62"), 1.2)
            for j in range(12):
                t = 2 * math.pi * j / 12
                N.polyline(cv, ctx, [(x + 0.17 * math.cos(t), y1 - 0.08 + 0.17 * math.sin(t)),
                                     (x + 0.27 * math.cos(t), y1 - 0.08 + 0.27 * math.sin(t))], H("#7a4522"), 0.6)
            _dot(cv, ctx, x - 0.02, y1 - 0.1, 0.16, H("#f0cf9d"), 0.6)
    crypt._slab(cv, ctx, box(d0 - 0.05, y0 - 0.02, d1 + 0.05, y0 + 0.16), H("#ecc894"), rng, 1.2, 0, 0.04)     # threshold


def _colossus(cv, ctx, f, rng):
    """Seated stone king from above, facing south, on a square plinth."""
    x0, y0, x1, y1 = _rect(f)
    cx = (x0 + x1) / 2
    crypt._slab(cv, ctx, box(x0 + 0.06, y0 + 0.04, x1 - 0.06, y1 - 0.04), H("#c08a52"), rng, 1.6, 0.16, 0.08)
    for s in (-1, 1):                                          # thighs and feet, then arms
        crypt._slab(cv, ctx, box(cx + s * 0.2 - 0.1, y0 + 0.42, cx + s * 0.2 + 0.1, y1 - 0.14), H("#e3b57c"), rng, 0.8, 0.02, 0.03)
        crypt._slab(cv, ctx, box(cx + s * 0.34 - 0.06, y0 + 0.22, cx + s * 0.34 + 0.06, y0 + 0.66), H("#d8a86e"), rng, 0.7, 0.02, 0.03)
    crypt._slab(cv, ctx, Point(cx, y0 + 0.3).buffer(0.3).intersection(box(x0, y0 + 0.1, x1, y0 + 0.5)), H("#e6ba82"), rng, 1.0, 0.03, 0.04)
    _dot(cv, ctx, cx + 0.03, y0 + 0.33, 0.19, ST.SHADOW, alpha=0.35)
    _dot(cv, ctx, cx, y0 + 0.29, 0.18, H("#f2d3a2"), 1.0)
    _dot(cv, ctx, cx, y0 + 0.25, 0.11, H("#d9a463"), 0.7)
    _cracks(cv, ctx, box(x0 + 0.1, y0 + 0.1, x1 - 0.1, y1 - 0.1), 5, rng, 0.7, 0.7)


def _altar(cv, ctx, f, rng):
    """Sandstone altar on two steps, its top carved with a sun."""
    x0, y0, x1, y1 = _rect(f)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    for k, col in enumerate((SANDSTONE[1], SANDSTONE[2])):
        d = 0.08 + 0.24 * k
        crypt._slab(cv, ctx, box(x0 + d, y0 + d, x1 - d, y1 - d), col, rng, 1.3, 0.12 if k == 0 else 0.04, 0.06)
    crypt._slab(cv, ctx, box(cx - 0.55, cy - 0.36, cx + 0.55, cy + 0.36), H("#f0cf9d"), rng, 1.5, 0.14, 0.06)
    for k in range(12):
        a = 2 * math.pi * k / 12
        N.polyline(cv, ctx, [(cx + 0.17 * math.cos(a), cy + 0.17 * math.sin(a)), (cx + 0.29 * math.cos(a), cy + 0.29 * math.sin(a))],
                   H("#7a4522"), 1.4)
    _dot(cv, ctx, cx, cy, 0.13, GOLD[0], 1.0)
    for dx in (-0.45, 0.45):
        _dot(cv, ctx, cx + dx, cy, 0.05, BONE, 0.7)


def _fallen(cv, ctx, f, rng):
    """Fallen column of six drums, 1 x 3 squares, its capital rolled clear."""
    x0, y0, x1, y1 = _rect(f)
    horiz = (x1 - x0) > (y1 - y0)
    L, cx, cy = max(x1 - x0, y1 - y0), (x0 + x1) / 2, (y0 + y1) / 2
    w = (L - 0.12) / 6
    for k in range(6):
        u, off = -L / 2 + 0.06 + w * (k + 0.5), rng.uniform(-0.05, 0.05) * (1 + k * 0.3)
        g = box(-w / 2 + 0.025, -0.36, w / 2 - 0.025, 0.36)
        if k == 5:
            g = box(-w / 2 + 0.03, -0.43, w / 2 - 0.02, 0.43)
        g = translate(rotate(g, rng.uniform(-4, 4) * (1 + k * 0.4)), u, off)
        if not horiz:
            g = rotate(g, 90, origin=(0, 0))
        g = translate(g, cx, cy)
        crypt._slab(cv, ctx, g, SANDSTONE[k % 4], rng, 1.1, 0.12, 0.05)
        for v in (-0.2, -0.07, 0.07, 0.2):                       # flutes
            a, b = (u - w * 0.4, off + v), (u + w * 0.4, off + v)
            if not horiz:
                a, b = (-a[1], a[0]), (-b[1], b[0])
            N.polyline(cv, ctx, [(cx + a[0], cy + a[1]), (cx + b[0], cy + b[1])], H("#7a4522"), 0.8, 0.7)


def _rope_ladder(cv, ctx, f, rng):
    """Rope ladder down a cliff, north-south."""
    x0, y0, x1, y1 = _rect(f)
    cx, a, b = (x0 + x1) / 2, y0 - 0.25, y1 + 0.2
    for s in (-0.22, 0.22):
        N.polyline(cv, ctx, [(cx + s + 0.1, a), (cx + s + 0.1, b)], ST.SHADOW, 3, 0.4)
    y = a + 0.1
    while y < b:
        for col, lw in ((C["ink"], 4.6), (H("#c69c64"), 3.2)):
            N.polyline(cv, ctx, [(cx - 0.27, y), (cx + 0.27, y + 0.02)], col, lw)
        y += 0.24
    for s in (-0.22, 0.22):
        ln = ST.wobble([(cx + s, a), (cx + s, b)], rng, 0.02)
        N.polyline(cv, ctx, ln, C["ink"], 3.2)
        N.polyline(cv, ctx, ln, H("#e2c48c"), 2.0)
        _dot(cv, ctx, cx + s, b, 0.1, WOOD_DARK, 1.0)


def _beacon(cv, ctx, f, rng):
    """Beacon tower: a drum of masonry with an iron fire basket."""
    x0, y0, x1, y1 = _rect(f)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    ST.soft_shadow(cv, ctx, Point(cx, cy).buffer(0.46), 0.35, 0.42, 0.3, 0.55, 5)
    for a0 in range(0, 360, 30):
        q = O.fix(Polygon(O.arc_points((cx, cy), 0.47, a0 + 2, a0 + 28) + O.arc_points((cx, cy), 0.27, a0 + 28, a0 + 2)))
        crypt._slab(cv, ctx, q, rng.choice(GRANITE), rng, 0.9, 0, 0.03)
    _dot(cv, ctx, cx, cy, 0.27, H("#2c2622"), 1.0)
    for r, col in ((0.22, H("#c8451d")), (0.16, H("#ef8b2c")), (0.09, H("#ffd96a"))):
        W._poly_pts(cv, ctx, W._stone_poly(cx, cy, r, r, rng, 0, 9, 0.28), fill=col)
    ST.glow(cv, ctx, cx, cy, 1.5, H("#ffc060"), 0.35)


def _waterfall(cv, ctx, f, rng):
    """Stream going over the lip of the chasm; `from` and `to` are the ends of the fall."""
    (ax, ay), (bx, by) = f["from"], f["to"]
    L = math.hypot(bx - ax, by - ay)
    ux, uy = (bx - ax) / L, (by - ay) / L
    w = f.get("width", 1.0)
    W._poly_pts(cv, ctx, [(ax - uy * w * 0.55, ay + ux * w * 0.55), (ax + uy * w * 0.55, ay - ux * w * 0.55),
                          (bx + uy * w * 0.35, by - ux * w * 0.35), (bx - uy * w * 0.35, by + ux * w * 0.35)],
                fill=H("#8fc0cc"), alpha=0.55)
    for _ in range(22):
        v, t0 = rng.uniform(-0.48, 0.48) * w, rng.uniform(0, 0.4)
        N.polyline(cv, ctx, [(ax + ux * L * t - uy * v * (1 - 0.35 * t), ay + uy * L * t + ux * v * (1 - 0.35 * t))
                             for t in (t0, t0 + 0.3, t0 + 0.6)], WHITE, rng.uniform(0.8, 1.8), 0.7)
    for _ in range(6):
        ST.glow(cv, ctx, bx + rng.uniform(-0.3, 0.3), by + rng.uniform(-0.3, 0.3), 0.45, WHITE, 0.25, 4)


# ------------------------------------------------------------ dressing props (points, not grid units)
class _At:
    """Lets a prop, which is given points, draw in grid units round its own centre."""
    def __init__(self, x, y, s):
        self.x, self.y, self.s = x, y, s

    def P(self, gx, gy):
        return self.x + gx * self.s, self.y - gy * self.s


def glowcaps(cv, x, y, s, rng, rot=0.0, n=6, r=0.55):
    """Cluster of glowing cave fungi."""
    c = _At(x, y, s)
    ST.glow(cv, c, 0, 0, r * 2.6, GLOW, 0.42, 8)
    items = sorted((rng.uniform(-r, r) * 0.8, rng.uniform(-r, r), rng.uniform(0.1, 0.24)) for _ in range(n))
    for gy, gx, q in items:
        ST.fill(cv, c, Point(gx + 0.05, gy + 0.07).buffer(q), ST.SHADOW, 0.4)
        for k, col in enumerate((H("#2f8f86"), H("#59c2ad"), H("#a8f0d8"))):
            ST.fill(cv, c, Point(gx - 0.02 * k, gy - 0.02 * k).buffer(q * (1 - 0.3 * k)), col)
        N.stroke_geom(cv, c, Point(gx, gy).buffer(q), H("#123f3f"), 0.9)
        for _k in range(3):
            a = rng.uniform(0, 6.28)
            _dot(cv, c, gx + 0.6 * q * math.cos(a), gy + 0.6 * q * math.sin(a), 0.02, WHITE)


def cactus(cv, x, y, s, rng, rot=0.0, r=0.26):
    c = _At(x, y, s)
    for gx, gy, q in ((0, 0, r), (r * 1.3, r * 0.5, r * 0.55), (-r * 1.1, r * 0.8, r * 0.5)):
        ST.fill(cv, c, Point(gx + 0.1, gy + 0.13).buffer(q), ST.SHADOW, 0.35)
        pts = [(gx + q * (1 if k % 2 else 0.84) * math.cos(math.pi * k / 9), gy + q * (1 if k % 2 else 0.84) * math.sin(math.pi * k / 9))
               for k in range(18)]
        W._poly_pts(cv, c, pts, fill=H("#5f8a4c"), stroke=C["ink"], lw=0.9)
        for k in range(9):
            a = 2 * math.pi * k / 9
            N.polyline(cv, c, [(gx, gy), (gx + q * 0.8 * math.cos(a), gy + q * 0.8 * math.sin(a))], H("#a7c77d"), 0.7, 0.8)
        _dot(cv, c, gx, gy, q * 0.24, H("#e0698a"), 0.5)


def scrub(cv, x, y, s, rng, rot=0.0, r=0.32):
    """Dry thorn bush."""
    c = _At(x, y, s)
    ST.fill(cv, c, Point(0.06, 0.08).buffer(r * 0.8), ST.SHADOW, 0.25)
    for _ in range(26):
        a, L = rng.uniform(0, 6.28), r * rng.uniform(0.6, 1.1)
        m = (L * 0.55 * math.cos(a), L * 0.55 * math.sin(a))
        N.polyline(cv, c, [(0, 0), m, (L * math.cos(a + 0.3), L * math.sin(a + 0.3))], rng.choice([H("#6d5a2c"), H("#8c8440"), H("#a39a55")]),
                   1.1, 0.95)


def ox_skull(cv, x, y, s, rng, rot=0.0):
    """Bleached skull with horns."""
    c = _At(x, y, s)
    t = math.radians(rot)

    def R(u, v):
        return u * math.cos(t) - v * math.sin(t), u * math.sin(t) + v * math.cos(t)
    for k in (-1, 1):
        for col, lw in ((C["ink"], 4.2), (H("#c9b48a"), 2.8)):
            N.polyline(cv, c, [R(k * 0.1, -0.12), R(k * 0.28, -0.18), R(k * 0.36, -0.34)], col, lw)
    head = [R(*p) for p in ((-0.14, -0.18), (0.14, -0.18), (0.12, 0.02), (0.07, 0.26), (-0.07, 0.26), (-0.12, 0.02))]
    W._poly_pts(cv, c, [(a + 0.04, b + 0.06) for a, b in head], fill=ST.SHADOW, alpha=0.35)
    W._poly_pts(cv, c, head, fill=BONE, stroke=C["ink"], lw=0.9)
    for k in (-1, 1):
        _dot(cv, c, *R(k * 0.075, -0.05), 0.035, H("#2a211a"))


def cairn(cv, x, y, s, rng, rot=0.0):
    """Way-marker of piled stones."""
    c = _At(x, y, s)
    ST.fill(cv, c, Point(0.1, 0.13).buffer(0.3), ST.SHADOW, 0.35)
    for r, n in ((0.24, 7), (0.12, 4), (0.0, 1)):
        for k in range(n):
            a = 2 * math.pi * k / n + r
            W._poly_pts(cv, c, W._stone_poly(r * math.cos(a), r * math.sin(a), 0.12, 0.09, rng, a, 7, 0.15),
                        fill=rng.choice(GRANITE), stroke=C["ink"], lw=0.8)


def cold_brazier(cv, x, y, s, rng, rot=0.0):
    """Bronze fire bowl full of old ash."""
    c = _At(x, y, s)
    _dot(cv, c, 0.07, 0.09, 0.24, ST.SHADOW, alpha=0.35)
    for r, col in ((0.24, H("#8a6a34")), (0.18, H("#4a4038")), (0.12, H("#8d867c"))):
        _dot(cv, c, 0, 0, r, col, 0.9)


PROPS = {"cold_brazier": cold_brazier, "glowcaps": glowcaps, "cactus": cactus, "scrub": scrub, "ox_skull": ox_skull, "cairn": cairn}


# ------------------------------------------------------------ layers 05, 06, 07, 18
def draw_piece_top(cv, ctx, p):
    """Layer 05 tops of the Mountain Stone Town pieces; True if one was drawn."""
    c0, r0, c1, r1 = W._piece_rect(p)
    reg = dict(name=p["key"], cells=[_name(c0, r0)])
    rng = rng_for(ctx.m.key, "top" + p["key"])
    if p["key"] == "mtn_beacon":
        _beacon(cv, ctx, reg, rng)
    elif p["key"] == "mtn_stone_bridge":
        reg = dict(name=p["key"], rect="%s-%s" % (_name(c0, r0), _name(c1 - 1, r1 - 1)))
        _arch_bridge(cv, ctx, reg, rng)
    elif p["key"] == "mtn_gatehouse":
        g = box(c0 + 0.06, r0 + 0.06, c1 - 0.06, r1 - 0.06)
        ST.soft_shadow(cv, ctx, g, 0.35, 0.45, 0.3, 0.55, 5)
        crypt._slab(cv, ctx, g, H("#a39d93"), rng, 1.8, 0, 0.08)
        for x in (c0 + 0.45, c1 - 0.45):
            crypt._slab(cv, ctx, box(x - 0.42, r0 + 0.02, x + 0.42, r1 - 0.02), H("#b9b3a9"), rng, 1.4, 0.06, 0.07)
            for y in (r0 + 0.25, r1 - 0.25):
                for dx in (-0.28, 0.0, 0.28):
                    crypt._slab(cv, ctx, box(x + dx - 0.1, y - 0.12, x + dx + 0.1, y + 0.12), GRANITE[2], rng, 0.8, 0.02, 0.03)
        for k in range(5):
            y = r0 + 0.35 + (r1 - r0 - 0.7) * k / 4
            N.polyline(cv, ctx, [(c0 + 0.95, y), (c1 - 0.95, y)], C["ink"], 0.8, 0.6)
    else:
        return False
    return True


def _name(c, r):
    from maplib.grid import cell_name
    return cell_name(c, r)


def draw_elevation(cv, ctx):
    """`contours: [{ft, line | ring}]`, depth lines in every abyss with a `depth:` label, and the ledges of a mesa."""
    from maplib.text import FONT_B, halo_text
    m = ctx.m
    for c in m.d.get("contours", []):
        pts = O.catmull_rom(c.get("ring") or c["line"], "ring" in c)
        if "ring" in c:
            pts.append(pts[0])
        N.polyline(cv, ctx, pts, C["bank_line"], 1.8 if c["ft"] % 20 == 0 else 1.2, 0.95)
        inside = [p for p in pts if 0.8 < p[0] < 45.2 and 0.6 < p[1] < 33.4]
        for k in range(int(c.get("labels", 3))):
            p = inside[int(len(inside) * (k + 0.5) / c.get("labels", 3))]
            halo_text(cv, *ctx.P(*p), "%d ft" % c["ft"], size=11, font=FONT_B, align="center")
    for _, g, sp, _i in N.art(m):
        if sp.get("render") == "abyss":
            for d in (0.5, 1.0):
                N.stroke_geom(cv, ctx, O.fix(g.buffer(-d)), H("#e8e4f0") if sp.get("bottom", "void") == "void" else WHITE, 1.3, 0.9,
                              dash=(7, 4))
            for x, y in sp.get("depth_at", []):
                halo_text(cv, *ctx.P(x, y), sp["depth"], size=12, font=FONT_B, align="center")
        elif sp.get("render") == "mesa":
            for ft, d in sp.get("levels", {}).items():
                q = floor_geom(m).buffer(float(d)).intersection(box(0, 0, 46, 34))
                N.stroke_geom(cv, ctx, q, C["bank_line"], 1.5, 0.95)
                for p in O.polygons(q)[:1]:
                    for t in (0.12, 0.4, 0.62, 0.88):
                        z = p.exterior.interpolate(t, normalized=True)
                        if 1 < z.x < 45 and 0.7 < z.y < 33.3:
                            halo_text(cv, *ctx.P(z.x, z.y), "+%s ft" % ft, size=11, font=FONT_B, align="center")


def draw_squall(cv, ctx):
    """Snow squall of layer 07: wind-driven bands of snow over the `squall:` ellipses [x, y, rx, ry]."""
    rng = rng_for(ctx.m.key, "squall")
    for x, y, rx, ry in ctx.m.d["lighting"]["squall"]:
        for _ in range(int(rx * ry * 1.3)):
            a, d = rng.uniform(0, 6.28), math.sqrt(rng.random())
            ST.glow(cv, ctx, x + rx * d * math.cos(a), y + ry * d * math.sin(a), rng.uniform(0.9, 2.0), WHITE, 0.2, 4, 0.45)
        for _ in range(int(rx * ry * 16)):
            a, d = rng.uniform(0, 6.28), math.sqrt(rng.random())
            p = (x + rx * d * math.cos(a), y + ry * d * math.sin(a))
            L = rng.uniform(0.1, 0.45)
            N.polyline(cv, ctx, [p, (p[0] + L, p[1] + 0.3 * L)], WHITE, rng.uniform(0.8, 2.2), 0.9)


def draw_reveal(cv, ctx, sc):
    """Layer 18: outline of squares the player view does not show (`reveal: [regions]` on a secret)."""
    cells = set()
    for r in sc["reveal"]:
        cells |= region_cells(r)
    g = O.union([box(c, r, c + 1, r + 1) for c, r in cells])
    ST.fill(cv, ctx, g, WHITE, 0.45)
    N.stroke_geom(cv, ctx, g, C["dm_red"], 2.2, dash=(7, 4))


# ------------------------------------------------------------ legend
def legend_items(cv, ctx, sq):
    s = ctx.s
    renders = {sp.get("render") for _, _, sp in ctx.m.areas}
    kinds = set(ctx.m.kind.values())
    types = {f["type"] for f in ctx.m.features}
    th = _theme(ctx.m) if renders & set(FLOORS) else None
    out = []

    def add(test, label, col, dots=None, rim=None):
        def draw(x, y):
            sq(cv, x, y, s, col)
            if rim is not None:
                cv.setFillColor(rim)
                cv.rect(x - 0.15 * s, y - 0.15 * s, 0.3 * s, 0.3 * s, fill=1, stroke=0)
            for k in range(9 if dots is not None else 0):
                cv.setFillColor(dots)
                cv.circle(x + ((k % 3) - 1) * 0.15 * s, y + (k // 3 - 1) * 0.15 * s, 0.045 * s, fill=1, stroke=0)
        if test:
            out.append((label, draw))
    add("cavern_rock" in renders, ctx.m.d.get("rock_legend", "Cave rock: blocks movement and sight"), H("#56525f"))
    add("mesa" in renders, "Cliff: blocks movement; climb only where marked", STRATA[0], rim=STRATA[5])
    add("alp" in renders, "Mountainside and cliffs: blocks movement", H("#a09b93"), rim=WHITE)
    add(any(sp.get("render") == "abyss" for _, _, sp in ctx.m.areas), "Chasm or drop: do not step in", VOID[0], rim=VOID[4])
    add("lip_ledge" in renders, "Ledge along the chasm lip, 10 ft down", H("#807c89"))
    add("isle" in renders, "Island rock: normal ground", H("#b0aba6"))
    add("quicksand" in kinds, "Quicksand: hazard, difficult terrain", H("#c79f66"), rim=H("#8a6438"))
    add("flood_channel" in renders, "Flood channel: arrows show the flow", H("#dcbc88"), rim=H("#2f6c8c"))
    add("scree" in kinds, "Scree: difficult, may slide", H("#a8a196"), dots=H("#6f695f"))
    add("loose_snow" in kinds, "Loose snow: difficult terrain", H("#f3f7fa"), rim=H("#dbe6ef"))
    add("stalagmites" in types, "Stalagmites: half cover, difficult", th and th["base"], dots=th and th["rock"])
    add("rock_column" in types, "Rock column: blocks, three-quarters cover", th and th["base"], rim=th and th["rock"])
    add("fallen_column" in types, "Fallen column: half cover, difficult", SANDSTONE[0], rim=H("#b06f3c"))
    add("colossus" in types, "Statue: blocks, three-quarters cover", H("#c08a52"), rim=H("#f2d3a2"))
    add("rope_ladder" in types, "Rope ladder: climb, costs double", H("#c69c64"), rim=H("#e2c48c"))
    return out
