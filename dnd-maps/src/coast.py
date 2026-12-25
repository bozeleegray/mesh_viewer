"""Coast and sea-cave art (#421): open sea with swell and surf, sandy
shallows, a beach with wet sand, foam lace and a wrack line, rock pools,
weed-slick boulders, a cliff face, a rock headland, cave floors and cave
water (terrain areas with `render:`), the layer 03 set pieces of a cove (a
cut cliff stair, a plank dock, a wreck), and the map-specific layer
23 Tide - high water.

All geometry is in continuous grid units (x east, y south); `ctx.P` maps to
PDF points. The rules raster in MapModel is untouched: a square is water,
sand or rock by the smooth shape that holds its centre."""
import math

from reportlab.lib.colors import Color, HexColor
from reportlab.pdfgen.canvas import FILL_EVEN_ODD
from shapely.geometry import LineString, Point, Polygon, box
from shapely.prepared import prep

import natural as N
import wild as W
from maplib import organic as O
from maplib import style as ST
from maplib import symbols as S
from maplib.grid import cell, region, rng_for
from maplib.palette import C
from mapdata import TERRAIN

H = HexColor
WHITE = Color(1, 1, 1)
FOAM = Color(0.97, 0.99, 1.0)
SEA_DARK = H("#2c5f7e")
SEA_FAR = H("#22506d")
WET_SAND = H("#c9ad73")
DRY_SAND = H("#ecd9a6")
WRACK = H("#5d5a32")
KELP = H("#556b2f")
ROCK = H("#8a8277")
ROCK_DARK = H("#5f584f")
ROCK_LIGHT = H("#b5ada0")
CAVE_FLOOR = H("#a39c90")
CAVE_DARK = H("#4a443d")
CAVE_WATER = H("#3f7486")
ANEMONE = [H("#c8506a"), H("#d9824a"), H("#9b4f8f")]
FRAME = box(-1.5, -1.5, 47.5, 35.5)

RENDERS = ("sea", "surf", "beach", "rock_pool", "beach_rocks", "cliff", "headland", "cave_floor", "cave_water",
           "reef", "kelp", "stack", "sandbar")
FEATURES = ("cliff_stair", "dock", "wreck", "ship", "blowhole", "hoist")


# ------------------------------------------------------------ helpers
def _water(kind):
    return TERRAIN[kind]["fill"].startswith("water")


def visible_water(m):
    """Water as finally painted: water areas add, later land areas cut."""
    if getattr(m, "_vis_water", None) is not None:
        return m._vis_water
    g = Polygon()
    for k, a, sp, i in N.art(m):
        if a is None or a.is_empty:
            continue
        g = O.fix(g.union(a)) if _water(k) else O.fix(g.difference(a))
    m._vis_water = g
    return g


def _rings(g):
    out = []
    for p in O.polygons(g):
        out.append(list(p.exterior.coords))
        out += [list(r.coords) for r in p.interiors]
    return out


def _runs(pts, keep):
    """Split a polyline into runs of consecutive points where keep(p) holds."""
    out, run = [], []
    for p in pts:
        if keep(p):
            run.append(p)
        else:
            if len(run) > 2:
                out.append(run)
            run = []
    if len(run) > 2:
        out.append(run)
    return out


def _off_frame(p, k):
    """True if point p lies more than k + 0.25 squares inside the art frame."""
    x, y = p
    return min(x + 1.5, 47.5 - x, y + 1.5, 35.5 - y) > k + 0.25


def _lines_in(cv, ctx, g, rng, color, lw, alpha, gate=0.15, wl=2.0, step=0.18):
    """Broken strokes along every ring of g, away from the art frame."""
    for ring in _rings(g):
        pts = O.densify(ring, step, False)
        for run in _runs(pts, lambda p: _off_frame(p, 0) and -0.5 < p[0] < 46.5 and -0.5 < p[1] < 34.5):
            W._broken_strokes(cv, ctx, run, None, rng, color, lw, alpha, gate, wl)


def _clip(cv, ctx, g):
    cv.clipPath(N.gpath(cv, ctx, g), stroke=0, fill=0, fillMode=FILL_EVEN_ODD)


def _lowink(cv, ctx, g, rng, hatch=None, dash=None):
    from layers import _hatch
    N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.9, dash=dash)
    if hatch == "stipple":
        W._stipple(cv, ctx, g, rng, 10)
    elif hatch:
        _hatch(cv, ctx, N.gpath(cv, ctx, g), hatch, C["lowink_hatch"], lw=0.5, geom=g)


def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    rng = rng_for(ctx.m.key, "coast%d" % idx)
    {"sea": _sea, "surf": _surf, "beach": _beach, "rock_pool": _rock_pool, "beach_rocks": _beach_rocks,
     "cliff": _cliff, "headland": _headland, "cave_floor": _cave_floor,
     "cave_water": _cave_water, "reef": _reef, "kelp": _kelp, "stack": _stack,
     "sandbar": _sandbar}[spec["render"]](cv, ctx, g, spec, rng, lowink)


# ------------------------------------------------------------ open water
def _sea(cv, ctx, g, spec, rng, lowink):
    if lowink:
        return _lowink(cv, ctx, g, rng, "waves2")
    ST.fill(cv, ctx, g, C["water_deep"])
    land = O.fix(FRAME.difference(g))
    # deeper water further from land: stacked soft bands
    for k, a, col in ((1.5, 0.16, SEA_DARK), (3.0, 0.16, SEA_DARK), (5.0, 0.18, SEA_FAR), (8.0, 0.2, SEA_FAR)):
        band = O.fix(g.difference(land.buffer(k, resolution=8)))
        W._feather(cv, ctx, band, col, g, 0.8, 4, a)
    # mottled colour from low-frequency noise
    nz = O.Noise2D(rng_for(ctx.m.key, "seanz"), 6.0, 2)
    cv.saveState()
    _clip(cv, ctx, g)
    for x, y in W._points_in(g, g.area * 0.9, rng):
        v = nz(x, y)
        col, a = (WHITE, 0.05) if v > 0.6 else (SEA_FAR, 0.08) if v < 0.4 else (None, 0)
        if col is None:
            continue
        cv.setFillColor(col)
        cv.setFillAlpha(a)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.8, 1.6) * ctx.s, rng, 9, 0.3), fill=1, stroke=0)
    cv.restoreState()
    # swell lines running parallel to the shore, fading offshore
    for k, a, lw in ((0.7, 0.55, 1.1), (1.4, 0.45, 1.0), (2.4, 0.35, 0.9), (3.8, 0.25, 0.8), (5.6, 0.18, 0.8)):
        ring = O.fix(land.buffer(k, resolution=10))
        for pts in _rings(ring):
            pts = O.densify(pts, 0.2, False)
            pts = O.displace(pts, rng, 0.12, 2.0, False)
            for run in _runs(pts, lambda p: _off_frame(p, 0) and g.contains(Point(p))):
                W._broken_strokes(cv, ctx, run, None, rng, WHITE, lw, a, 0.25, 2.2)
                W._broken_strokes(cv, ctx, [(x, y + 0.07) for x, y in run], None, rng, SEA_FAR, 0.7, a * 0.6,
                                  0.4, 1.6)
    # whitecaps: small crescent ticks offshore
    far = O.fix(g.difference(land.buffer(2.0)))
    for x, y in W._points_in(far, far.area * 0.5, rng):
        L = rng.uniform(0.18, 0.38)
        pts = [(x - L / 2 + L * u, y - 0.08 * math.sin(math.pi * u)) for u in (0, 0.25, 0.5, 0.75, 1)]
        N.polyline(cv, ctx, pts, WHITE, rng.uniform(0.7, 1.1), rng.uniform(0.35, 0.6))


def _surf(cv, ctx, g, spec, rng, lowink):
    if lowink:
        return _lowink(cv, ctx, g, rng, "waves", dash=(4, 3))
    W._feather(cv, ctx, g, C["water_shallow"], None, 0.6, 6, 0.85)
    W._feather(cv, ctx, O.fix(g.buffer(-0.6)), C["sand"], None, 0.5, 4, 0.18)
    # sand ripples seen through the water
    for x, y in W._points_in(g.buffer(-0.3), g.area * 2.0, rng):
        L = rng.uniform(0.3, 0.6)
        pts = [(x - L / 2 + L * u, y + 0.05 * math.sin(2 * math.pi * u)) for u in (0, 0.25, 0.5, 0.75, 1)]
        N.polyline(cv, ctx, pts, H("#9fc9c9"), 0.7, 0.6)
    _lines_in(cv, ctx, O.fix(g.buffer(-0.35)), rng, WHITE, 0.9, 0.5, 0.2, 1.8)


# ------------------------------------------------------------ beach
def _beach(cv, ctx, g, spec, rng, lowink):
    m = ctx.m
    if lowink:
        return _lowink(cv, ctx, g, rng, "stipple")
    sea = visible_water(m)
    ST.fill(cv, ctx, g, C["sand"])
    nz = O.Noise2D(rng_for(m.key, "sandnz"), 3.0, 2)
    cv.saveState()
    _clip(cv, ctx, g)
    for x, y in W._points_in(g, g.area * 2.0, rng):           # dune-dry and damp patches
        v = nz(x, y)
        col, a = (DRY_SAND, 0.35) if v > 0.55 else (WET_SAND, 0.18) if v < 0.42 else (None, 0)
        if col is None:
            continue
        cv.setFillColor(col)
        cv.setFillAlpha(a)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.5, 1.1) * ctx.s, rng, 9, 0.3), fill=1, stroke=0)
    cv.restoreState()
    # wet sand toward the waterline
    near = sea.buffer(1.0, resolution=10)
    W._feather(cv, ctx, O.fix(g.intersection(near)), WET_SAND, g, 0.4, 5, 0.6)
    W._feather(cv, ctx, O.fix(g.intersection(sea.buffer(0.45))), H("#b39966"), g, 0.2, 3, 0.4)
    # ripple marks on the wet sand
    wet = O.fix(g.intersection(sea.buffer(1.0)))
    for x, y in W._points_in(wet, wet.area * 6, rng):
        L = rng.uniform(0.2, 0.42)
        pts = [(x - L / 2 + L * u, y + 0.04 * math.sin(2 * math.pi * u + 1)) for u in (0, 0.33, 0.66, 1)]
        N.polyline(cv, ctx, pts, H("#a88f5c"), 0.6, 0.55)
    # wrack line: weed and driftwood along the last high water
    hw = O.fix(sea.buffer(float(spec.get("wrack", 2.2)), resolution=10))
    for ring in _rings(hw):
        pts = O.displace(O.densify(ring, 0.15, False), rng, 0.25, 1.8, False)
        for run in _runs(pts, lambda p: g.buffer(-0.2).contains(Point(p))):
            W._broken_strokes(cv, ctx, run, None, rng, WRACK, 1.6, 0.6, 0.0, 0.9)
            for p in run[::9]:
                if rng.random() < 0.25:      # driftwood stick
                    a = rng.uniform(0, math.pi)
                    L = rng.uniform(0.2, 0.45)
                    q0 = (p[0] - L / 2 * math.cos(a), p[1] - L / 2 * math.sin(a))
                    q1 = (p[0] + L / 2 * math.cos(a), p[1] + L / 2 * math.sin(a))
                    N.polyline(cv, ctx, [q0, q1], C["ink"], 2.8, 0.75)
                    N.polyline(cv, ctx, [q0, q1], H("#cdbfa3"), 1.8, 1.0)
    # shells and pebbles
    tones = [C["rock_light"], C["stone"], H("#e8e0cf"), H("#d7b9a6")]
    for x, y in W._points_in(g.buffer(-0.1), g.area * 5, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.025, 0.06), rng, rng.choice(tones), hi=False)
    # foam lace at the water's edge
    edge = O.fix(sea.intersection(g.buffer(1.6)))
    for k, lw, a in ((0.08, 2.4, 0.9), (0.3, 1.2, 0.65), (0.6, 0.9, 0.45)):
        lace = O.fix(edge.buffer(-k))
        for ring in _rings(lace):
            pts = O.displace(O.densify(ring, 0.12, False), rng, 0.05, 0.9, False)
            for run in _runs(pts, lambda p: _off_frame(p, 0) and g.distance(Point(p)) < 0.4 + k):
                W._broken_strokes(cv, ctx, run, None, rng, FOAM, lw, a, -0.2 + k, 1.2)


def _rock_pool(cv, ctx, g, spec, rng, lowink):
    if lowink:
        return _lowink(cv, ctx, g, rng, "waves")
    rim = O.fix(g.buffer(0.22).difference(g))
    ST.fill(cv, ctx, rim, ROCK, 0.9)
    ST.ink_outline(cv, ctx, g.buffer(0.22), rng, 0.8, C["ink"], 0.6)
    ST.fill(cv, ctx, g, C["water_shallow"])
    ST.edge_wash(cv, ctx, g, CAVE_WATER, 0.3, 0.5, 4)
    for x, y in W._points_in(g.buffer(-0.08), g.area * 6, rng):       # weed and pebbles on the bottom
        if rng.random() < 0.5:
            cv.saveState()
            cv.setFillColor(KELP)
            cv.setFillAlpha(0.55)
            cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.05, 0.11) * ctx.s, rng, 7, 0.4), fill=1, stroke=0)
            cv.restoreState()
        else:
            W._pebble(cv, ctx, x, y, rng.uniform(0.03, 0.07), rng, ROCK_LIGHT, hi=False)
    for x, y in W._points_in(g.buffer(-0.05), g.area * 2.5, rng):     # anemones
        cv.saveState()
        cv.setFillColor(rng.choice(ANEMONE))
        X, Y = ctx.P(x, y)
        cv.circle(X, Y, rng.uniform(1.6, 2.8), fill=1, stroke=0)
        cv.restoreState()
    for ring in _rings(rim):                                          # rim boulders
        pts = O.densify(ring, 0.35, False)
        for p in pts:
            if rng.random() < 0.45:
                S.boulder(cv, *ctx.P(*p), ctx.s, rng, r=rng.uniform(0.08, 0.16))
    ST.ink_outline(cv, ctx, g, rng, 0.9, C["water_line"], 0.8)


def _beach_rocks(cv, ctx, g, spec, rng, lowink):
    if lowink:
        _lowink(cv, ctx, g, rng, None)
        for x, y in W._points_in(g, g.area * 3, rng):
            S.boulder(cv, *ctx.P(x, y), ctx.s, rng, lowink=True, r=rng.uniform(0.12, 0.22))
        return
    ST.soft_shadow(cv, ctx, g, 0.15, 0.2, 0.3, 0.3, 5)
    W._feather(cv, ctx, g, ROCK_DARK, None, 0.2, 4, 0.18)
    pts = W._points_in(g.buffer(-0.1), g.area * 4, rng)
    for x, y in sorted(pts, key=lambda p: p[1]):
        r = rng.uniform(0.2, 0.38)
        poly = W._stone_poly(x, y, r, r * rng.uniform(0.6, 0.9), rng, rng.uniform(0, math.pi), 8, 0.2)
        sh = [(px + 0.06, py + 0.08) for px, py in poly]
        W._poly_pts(cv, ctx, sh, fill=C["ink"], alpha=0.3)
        W._poly_pts(cv, ctx, poly, fill=rng.choice([ROCK, ROCK_LIGHT, H("#9a9184")]), stroke=C["ink"], lw=0.8)
        W._poly_pts(cv, ctx, [(px + (x - px) * 0.35 - 0.03, py + (y - py) * 0.35 - 0.04) for px, py in poly],
                    fill=WHITE, alpha=0.18)
        for k in range(3):                     # weed fringe on the low (south) side
            a = rng.uniform(0.3, 2.8)
            N.polyline(cv, ctx, [(x + r * 0.8 * math.cos(a), y + r * 0.7 * math.sin(a)),
                                 (x + r * 1.1 * math.cos(a), y + r * 1.0 * math.sin(a) + 0.08)], KELP, 1.4, 0.7)
        for k in range(4):                     # barnacles
            bx, by = x + rng.uniform(-r, r) * 0.6, y + rng.uniform(-r, r) * 0.5
            X, Y = ctx.P(bx, by)
            cv.saveState()
            cv.setFillColor(H("#efe9dc"))
            cv.circle(X, Y, 1.0, fill=1, stroke=0)
            cv.restoreState()


# ------------------------------------------------------------ cliff and headland
def _face(cv, ctx, top_pts, g, rng, depth_max=3.0, base=None):
    """Cliff face seen from above: slabs dropping from the top edge
    (top_pts) across g, shaded away from the north-west light, with
    strata, striations and scree at the foot."""
    base = base or ROCK
    pts = O.densify(top_pts, 0.2, False)
    pg = prep(g)
    drops = []
    for i, p in enumerate(pts):
        a, b = pts[max(0, i - 1)], pts[min(len(pts) - 1, i + 1)]
        tx, ty = b[0] - a[0], b[1] - a[1]
        t = math.hypot(tx, ty) or 1
        nx, ny = -ty / t, tx / t
        if not pg.contains(Point(p[0] + nx * 0.15, p[1] + ny * 0.15)):
            nx, ny = -nx, -ny
        d = 0.1
        while d < depth_max and pg.contains(Point(p[0] + nx * d, p[1] + ny * d)):
            d += 0.05
        drops.append((p, (nx, ny), d))
    i = 0
    while i < len(drops) - 1:
        j = min(len(drops) - 1, i + rng.randint(1, 3))
        (p0, n0, d0), (p1, n1, d1) = drops[i], drops[j]
        q0 = (p0[0] + n0[0] * d0, p0[1] + n0[1] * d0)
        q1 = (p1[0] + n1[0] * d1, p1[1] + n1[1] * d1)
        f0, f1 = rng.uniform(0.3, 0.55), rng.uniform(0.3, 0.55)
        m0 = (p0[0] + (q0[0] - p0[0]) * f0, p0[1] + (q0[1] - p0[1]) * f0)
        m1 = (p1[0] + (q1[0] - p1[0]) * f1, p1[1] + (q1[1] - p1[1]) * f1)
        nx, ny = (n0[0] + n1[0]) / 2, (n0[1] + n1[1]) / 2
        face = -(nx * N.LIGHT[0] + ny * N.LIGHT[1])        # 1 = facing away from the light
        tone = rng.uniform(-0.05, 0.05)
        W._poly_pts(cv, ctx, [p0, p1, m1, m0], fill=ROCK_LIGHT)
        W._poly_pts(cv, ctx, [p0, p1, m1, m0], fill=N.SHADOW, alpha=max(0.0, 0.12 * face + tone))
        W._poly_pts(cv, ctx, [m0, m1, q1, q0], fill=base)
        W._poly_pts(cv, ctx, [m0, m1, q1, q0], fill=N.SHADOW, alpha=max(0.0, 0.2 + 0.32 * face + tone))
        for k in range(rng.randint(1, 3)):                  # striations down the face
            u = rng.uniform(0.15, 0.85)
            a_ = (m0[0] + (m1[0] - m0[0]) * u, m0[1] + (m1[1] - m0[1]) * u)
            b_ = (q0[0] + (q1[0] - q0[0]) * u, q0[1] + (q1[1] - q0[1]) * u)
            ln = rng.uniform(0.5, 0.95)
            ST.ink_line(cv, ctx, [a_, (a_[0] + (b_[0] - a_[0]) * ln, a_[1] + (b_[1] - a_[1]) * ln)], 0.45,
                        C["ink"], 0.45)
        ST.ink_line(cv, ctx, ST.wobble([p0, m0, q0], rng, 0.02), 0.8, C["ink"], 0.75)
        ST.ink_line(cv, ctx, ST.wobble([m0, m1], rng, 0.02), 0.55, C["ink"], 0.5)
        i = j
    # scree and fallen blocks along the foot
    foot = [(p[0] + n[0] * d, p[1] + n[1] * d) for p, n, d in drops]
    for k in range(0, len(foot), 2):
        if rng.random() < 0.4:
            x, y = foot[k]
            S.boulder(cv, *ctx.P(x + rng.uniform(-0.1, 0.1), y + rng.uniform(-0.05, 0.12)), ctx.s, rng,
                      r=rng.uniform(0.07, 0.15))
    ST.ink_line(cv, ctx, ST.wobble(pts, rng, 0.02), 1.8, C["ink"], 0.9)
    return foot


def _grass_lip(cv, ctx, pts, rng, side=-1):
    """Turf overhanging a cliff edge: short grass strokes on the top side."""
    pts = O.densify(pts, 0.12, False)
    for i in range(1, len(pts) - 1):
        a, b = pts[i - 1], pts[i + 1]
        tx, ty = b[0] - a[0], b[1] - a[1]
        t = math.hypot(tx, ty) or 1
        nx, ny = -ty / t * side, tx / t * side
        L = rng.uniform(0.08, 0.2)
        p = pts[i]
        N.polyline(cv, ctx, [p, (p[0] + nx * L + rng.uniform(-0.04, 0.04), p[1] + ny * L)],
                   C["grass_dark"], 1.0, 0.85)


def _cliff(cv, ctx, g, spec, rng, lowink):
    """Cliff face band below a top edge (`top`: points along the cliff edge;
    the face drops from it across the band)."""
    top = spec["top"]
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8)
        S.cliff_hatch(cv, [ctx.P(*p) for p in O.densify(top, 0.2, False)], ctx.s, spec.get("downhill", 1), lowink=True)
        ST.ink_line(cv, ctx, O.densify(top, 0.2, False), 1.4, C["lowink_line"])
        return
    ST.soft_shadow(cv, ctx, g, 0.1, 0.55, 0.6, 0.45, 6)
    ST.fill(cv, ctx, g, ROCK)
    cv.saveState()
    _clip(cv, ctx, g.buffer(0.04))
    _face(cv, ctx, top, g, rng, 2.5)
    cv.restoreState()
    ST.ink_line(cv, ctx, ST.wobble(O.densify(top, 0.2, False), rng, 0.02), 1.8, C["ink"], 0.9)
    _grass_lip(cv, ctx, top, rng, spec.get("lip_side", -1))


def _headland(cv, ctx, g, spec, rng, lowink):
    """Solid rock of the headland that holds the caves: dark mottled rock
    with cracks; cliff faces where it meets water or beach (not where it
    meets the named `top` area, the cliff top)."""
    m = ctx.m
    if lowink:
        from layers import _hatch
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.2)
        _hatch(cv, ctx, N.gpath(cv, ctx, g), "dots", C["lowink_hatch"], lw=0.45)
        return
    ST.soft_shadow(cv, ctx, g, 0.3, 0.45, 0.8, 0.5, 7)
    ST.fill(cv, ctx, g, ROCK_DARK)
    nz = O.Noise2D(rng_for(m.key, "rocknz"), 2.5, 3)
    cv.saveState()
    _clip(cv, ctx, g)
    for x, y in W._points_in(g, g.area * 2.5, rng):
        v = nz(x, y)
        col, a = (ROCK_LIGHT, 0.12 + 0.3 * (v - 0.55)) if v > 0.55 else (CAVE_DARK, 0.2) if v < 0.42 else (ROCK, 0.25)
        cv.setFillColor(col)
        cv.setFillAlpha(min(0.35, a))
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.35, 0.8) * ctx.s, rng, 9, 0.35), fill=1, stroke=0)
    cv.restoreState()
    # rock grain: short strokes following a slowly turning bedding direction
    ang = O.Noise2D(rng_for(m.key, "grain"), 6.0, 2)
    for x, y in W._points_in(g, g.area * 9, rng):
        a = 2.4 * math.pi * ang(x, y)
        L = rng.uniform(0.12, 0.3)
        N.polyline(cv, ctx, [(x, y), (x + L * math.cos(a), y + L * math.sin(a))], CAVE_DARK, 0.6, 0.55)
    for x, y in W._points_in(g.buffer(-0.5), g.area * 0.6, rng):       # cracks
        pts = [(x, y)]
        a = rng.uniform(0, 2 * math.pi)
        for k in range(rng.randint(2, 4)):
            a += rng.uniform(-0.7, 0.7)
            L = rng.uniform(0.2, 0.5)
            pts.append((pts[-1][0] + L * math.cos(a), pts[-1][1] + L * math.sin(a)))
        ST.ink_line(cv, ctx, pts, 0.7, C["ink"], 0.55)
    # seaward and beach-side faces: rock_face band inside the outline
    top_area = N.named_art(m, spec["top"]) if spec.get("top") else None
    inner = O.fix(g.buffer(-float(spec.get("face", 0.8))))
    keep = O.fix(g.difference(top_area.buffer(1.8))) if top_area is not None else g
    cv.saveState()
    _clip(cv, ctx, keep)
    ST.rock_face(cv, ctx, g, inner, rng, base=ROCK)
    cv.restoreState()
    ST.ink_outline(cv, ctx, g, rng, 1.8, C["ink"], 0.9)


# ------------------------------------------------------------ offshore (#914)
def _rock(cv, ctx, x, y, r, rng, foam=False):
    poly = W._stone_poly(x, y, r, r * rng.uniform(0.6, 0.9), rng, rng.uniform(0, math.pi), 8, 0.2)
    if foam:                                 # surf breaking round the rock
        ring = O.fix(Polygon(poly).buffer(0.09))
        for pts in _rings(ring):
            N.polyline(cv, ctx, pts + pts[:1], FOAM, 2.2, 0.75)
    W._poly_pts(cv, ctx, [(px + 0.05, py + 0.07) for px, py in poly], fill=C["ink"], alpha=0.3)
    W._poly_pts(cv, ctx, poly, fill=rng.choice([ROCK, ROCK_LIGHT, H("#9a9184")]), stroke=C["ink"], lw=0.8)
    W._poly_pts(cv, ctx, [(px + (x - px) * 0.35 - 0.03, py + (y - py) * 0.35 - 0.04) for px, py in poly],
                fill=WHITE, alpha=0.18)
    for k in range(3):                       # weed and barnacles
        a = rng.uniform(0.3, 2.8)
        N.polyline(cv, ctx, [(x + r * 0.8 * math.cos(a), y + r * 0.7 * math.sin(a)),
                             (x + r * 1.1 * math.cos(a), y + r * math.sin(a) + 0.08)], KELP, 1.4, 0.7)


def _reef(cv, ctx, g, spec, rng, lowink):
    """Rocks awash: a pale shoal, rock heads ringed with breaking surf."""
    if lowink:
        _lowink(cv, ctx, g, rng, None, dash=(3, 3))
        for x, y in W._points_in(g, g.area * 2.5, rng):
            S.boulder(cv, *ctx.P(x, y), ctx.s, rng, lowink=True, r=rng.uniform(0.1, 0.2))
        return
    W._feather(cv, ctx, g, C["water_shallow"], None, 0.5, 5, 0.7)
    W._feather(cv, ctx, O.fix(g.buffer(-0.3)), H("#8fb9a8"), None, 0.3, 3, 0.35)
    _lines_in(cv, ctx, O.fix(g.buffer(0.25)), rng, FOAM, 1.6, 0.7, -0.1, 1.2)
    _lines_in(cv, ctx, O.fix(g.buffer(0.55)), rng, WHITE, 0.9, 0.45, 0.1, 1.5)
    nz = O.Noise2D(rng_for(ctx.m.key, "reefnz"), 1.5, 2)
    pts = [p for p in W._points_in(g.buffer(-0.1), g.area * 9, rng) if nz(*p) > 0.35]
    for x, y in sorted(pts, key=lambda p: p[1]):
        _rock(cv, ctx, x, y, rng.uniform(0.12, 0.28), rng, foam=True)


def _kelp(cv, ctx, g, spec, rng, lowink):
    """Kelp forest over deep water: dark fronds trailing with the current."""
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8, dash=(6, 3))
        W._stipple(cv, ctx, g, rng, 6)
        return
    W._feather(cv, ctx, g, H("#2f5a4a"), None, 0.5, 5, 0.6)
    drift = float(spec.get("drift", 0.0))          # frond direction (radians, 0 = east)
    for x, y in W._points_in(g.buffer(-0.15), g.area * 7, rng):
        a = drift + rng.uniform(-0.5, 0.5)
        L = rng.uniform(0.6, 1.2)
        pts = []
        for k in range(7):
            u = k / 6
            w = 0.08 * math.sin(u * 2 * math.pi + rng.uniform(0, 1))
            pts.append((x + L * u * math.cos(a) - w * math.sin(a), y + L * u * math.sin(a) + w * math.cos(a)))
        N.polyline(cv, ctx, pts, H("#2e4a1f"), rng.uniform(2.0, 3.0), 0.85)
        N.polyline(cv, ctx, pts, H("#8a9a3e"), 0.9, 0.75)
        for p in pts[2::2]:                        # blades and floats
            cv.saveState()
            cv.setFillColor(H("#6d7f33"))
            cv.setFillAlpha(0.7)
            cv.drawPath(S._blob(cv, *ctx.P(*p), rng.uniform(0.04, 0.08) * ctx.s, rng, 6, 0.4), fill=1, stroke=0)
            cv.restoreState()
    N.stroke_geom(cv, ctx, g, H("#2f5a4a"), 0.8, 0.5, dash=(5, 4))


def _stack(cv, ctx, g, spec, rng, lowink):
    """Sea stack: a rock pillar with a guano-white top and surf at its foot."""
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.4)
        from layers import _hatch
        _hatch(cv, ctx, N.gpath(cv, ctx, g), "dots", C["lowink_hatch"], lw=0.45)
        return
    for k, lw, a in ((0.12, 2.6, 0.85), (0.35, 1.4, 0.6), (0.65, 0.9, 0.4)):
        for pts in _rings(O.fix(g.buffer(k))):
            pts = O.displace(O.densify(pts, 0.12, True), rng, 0.05, 0.8, True)
            W._broken_strokes(cv, ctx, pts + pts[:1], None, rng, FOAM, lw, a, -0.3 + k, 1.0)
    ST.soft_shadow(cv, ctx, g, 0.35, 0.5, 0.6, 0.5, 6)
    ST.fill(cv, ctx, g, ROCK)
    inner = O.fix(g.buffer(-0.35))
    if not inner.is_empty:
        ST.rock_face(cv, ctx, g, inner, rng, base=ROCK)
        ST.fill(cv, ctx, inner, ROCK_LIGHT)
        ST.fill(cv, ctx, inner, C["grass"], 0.35)
        for x, y in W._points_in(inner, inner.area * 25, rng):
            X, Y = ctx.P(x, y)
            cv.saveState()
            cv.setFillColor(H("#f4f1e8"))
            cv.circle(X, Y, rng.uniform(0.8, 1.8), fill=1, stroke=0)
            cv.restoreState()
    ST.ink_outline(cv, ctx, g, rng, 1.6, C["ink"], 0.9)


def _sandbar(cv, ctx, g, spec, rng, lowink):
    """Shallows over a sand bar: sand showing strongly through clear water."""
    if lowink:
        return _lowink(cv, ctx, g, rng, "waves", dash=(2, 3))
    W._feather(cv, ctx, g, C["water_shallow"], None, 0.6, 5, 0.85)
    W._feather(cv, ctx, O.fix(g.buffer(-0.35)), C["sand"], None, 0.45, 5, 0.5)
    for x, y in W._points_in(g.buffer(-0.25), g.area * 4, rng):
        L = rng.uniform(0.25, 0.5)
        pts = [(x - L / 2 + L * u, y + 0.05 * math.sin(2 * math.pi * u)) for u in (0, 0.25, 0.5, 0.75, 1)]
        N.polyline(cv, ctx, pts, H("#b8a67a"), 0.7, 0.55)
    _lines_in(cv, ctx, O.fix(g.buffer(-0.1)), rng, WHITE, 1.0, 0.6, 0.0, 1.2)


# ------------------------------------------------------------ caves
def cave_complex(m):
    """Union of every cave_floor area (caves and passages draw as one)."""
    if getattr(m, "_caves", None) is None:
        m._caves = O.union([a for k, a, sp, i in N.art(m) if sp.get("render") == "cave_floor" and a is not None])
    return m._caves


def _cave_floor(cv, ctx, g, spec, rng, lowink):
    first = next(sp for k, a, sp, i in N.art(ctx.m) if sp.get("render") == "cave_floor")
    if spec is not first:
        return
    g = cave_complex(ctx.m)
    if lowink:
        N.stroke_geom(cv, ctx, g, C["ink"], 1.8)
        W._stipple(cv, ctx, g, rng, 4)
        return
    m = ctx.m
    ST.fill(cv, ctx, O.fix(g.buffer(0.18)), CAVE_DARK)                 # wall rim
    ST.fill(cv, ctx, g, CAVE_FLOOR)
    nz = O.Noise2D(rng_for(m.key, "cavenz"), 2.0, 2)
    cv.saveState()
    _clip(cv, ctx, g)
    for x, y in W._points_in(g, g.area * 4, rng):
        v = nz(x, y)
        col, a = (ROCK_LIGHT, 0.3) if v > 0.58 else (ROCK_DARK, 0.18) if v < 0.42 else (None, 0)
        if col is None:
            continue
        cv.setFillColor(col)
        cv.setFillAlpha(a)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.25, 0.6) * ctx.s, rng, 8, 0.35), fill=1, stroke=0)
    # wet sheen and small puddles
    for x, y in W._points_in(g.buffer(-0.3), g.area * 0.5, rng):
        cv.setFillColor(CAVE_WATER)
        cv.setFillAlpha(0.35)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.08, 0.2) * ctx.s, rng, 7, 0.35), fill=1, stroke=0)
    cv.restoreState()
    # flagstone-like fractures in the bedrock
    for x, y in W._points_in(g.buffer(-0.2), g.area * 1.2, rng):
        a = rng.uniform(0, math.pi)
        L = rng.uniform(0.2, 0.45)
        ST.ink_line(cv, ctx, ST.wobble([(x, y), (x + L * math.cos(a), y + L * math.sin(a)),
                                        (x + L * math.cos(a) + 0.12, y + L * math.sin(a) + 0.1)], rng, 0.02),
                    0.45, C["ink"], 0.45)
    # shadow pooled along the walls, rubble at their foot
    ST.edge_wash(cv, ctx, g, CAVE_DARK, 0.4, 0.55, 5)
    for ring in _rings(g):
        for p in O.densify(ring, 0.3, False):
            if rng.random() < 0.3 and -0.5 < p[0] < 46.5 and -0.5 < p[1] < 34.5:
                q = g.buffer(-0.15).exterior.interpolate(g.buffer(-0.15).exterior.project(Point(p))) \
                    if g.buffer(-0.15).geom_type == "Polygon" else Point(p)
                S.boulder(cv, *ctx.P(q.x, q.y), ctx.s, rng, r=rng.uniform(0.05, 0.12))
    ST.ink_outline(cv, ctx, g, rng, 2.4, C["ink"], 0.95, 0.02)


def _cave_water(cv, ctx, g, spec, rng, lowink):
    deep = spec["kind"] == "water_deep"
    if lowink:
        return _lowink(cv, ctx, g, rng, "waves2" if deep else "waves", dash=None if deep else (4, 3))
    if deep:
        W._feather(cv, ctx, g, CAVE_WATER, None, 0.35, 5, 0.85)
        W._feather(cv, ctx, O.fix(g.buffer(-0.5)), SEA_FAR, None, 0.35, 4, 0.35)
        _lines_in(cv, ctx, O.fix(g.buffer(-0.25)), rng, WHITE, 0.8, 0.35, 0.3, 1.4)
    else:
        ST.fill(cv, ctx, g, H("#6fa2ad"))
        ST.edge_wash(cv, ctx, g, CAVE_DARK, 0.25, 0.4, 4)
        for x, y in W._points_in(g.buffer(-0.1), g.area * 4, rng):
            W._pebble(cv, ctx, x, y, rng.uniform(0.03, 0.07), rng, ROCK_LIGHT, hi=False)
        _lines_in(cv, ctx, O.fix(g.buffer(-0.12)), rng, WHITE, 0.8, 0.55, 0.0, 1.0)
        ST.ink_outline(cv, ctx, g, rng, 1.0, C["water_line"], 0.8)


# ------------------------------------------------------------ layer 03 set pieces
def draw_feature(cv, ctx, f):
    rng = rng_for(ctx.m.key, "cf_" + f["name"])
    {"cliff_stair": _stair, "dock": _dock, "wreck": _wreck, "ship": _ship, "blowhole": _blowhole,
     "hoist": _hoist}[f["type"]](cv, ctx, f, rng)


def _stair(cv, ctx, f, rng):
    """Steps cut into the cliff, descending toward `down` (n/s/e/w). The
    art may overhang the rules squares by `overhang` squares at both ends."""
    c0, r0, c1, r1 = region(f["rect"])
    ov = float(f.get("overhang", 0.35))
    down = f.get("down", "s")
    vert = down in ("n", "s")
    x0, y0, x1, y1 = c0 + 0.08, r0, c1 + 0.92, r1 + 1
    if vert:
        y0, y1 = y0 - ov, y1 + ov
    else:
        x0, x1 = c0 - ov, c1 + 1 + ov
        y0, y1 = r0 + 0.08, r1 + 0.92
    W._poly_pts(cv, ctx, [(x0 - 0.06, y0), (x1 + 0.06, y0), (x1 + 0.06, y1), (x0 - 0.06, y1)], fill=CAVE_DARK)
    n = int(f.get("steps", 8))
    for i in range(n):
        t0, t1 = i / n, (i + 1) / n
        shade = 0.08 + 0.35 * t0 if down in ("s", "e") else 0.43 - 0.35 * t0
        if vert:
            q = [(x0, y0 + (y1 - y0) * t0), (x1, y0 + (y1 - y0) * t0), (x1, y0 + (y1 - y0) * t1 - 0.03),
                 (x0, y0 + (y1 - y0) * t1 - 0.03)]
        else:
            q = [(x0 + (x1 - x0) * t0, y0), (x0 + (x1 - x0) * t1 - 0.03, y0), (x0 + (x1 - x0) * t1 - 0.03, y1),
                 (x0 + (x1 - x0) * t0, y1)]
        W._poly_pts(cv, ctx, q, fill=ROCK_LIGHT, stroke=C["ink"], lw=0.6)
        W._poly_pts(cv, ctx, q, fill=N.SHADOW, alpha=shade)
    for side in ((x0, y0, x0, y1), (x1, y0, x1, y1)) if vert else ((x0, y0, x1, y0), (x0, y1, x1, y1)):
        ST.ink_line(cv, ctx, ST.wobble([(side[0], side[1]), (side[2], side[3])], rng, 0.02), 1.6, C["ink"], 0.9)


def _dock(cv, ctx, f, rng):
    """Plank walkway on posts; planks run across the long axis."""
    from props_nature import _circle
    c0, r0, c1, r1 = region(f["rect"])
    gx0, gy0, gx1, gy1 = c0 + 0.12, r0 - 0.1, c1 + 0.88, r1 + 1.05
    vert = (r1 - r0) >= (c1 - c0)
    if not vert:
        gx0, gy0, gx1, gy1 = c0 - 0.1, r0 + 0.12, c1 + 1.05, r1 + 0.88
    W._poly_pts(cv, ctx, [(gx0 + 0.08, gy0 + 0.12), (gx1 + 0.08, gy0 + 0.12), (gx1 + 0.08, gy1 + 0.12),
                          (gx0 + 0.08, gy1 + 0.12)], fill=C["ink"], alpha=0.3)
    L = (gy1 - gy0) if vert else (gx1 - gx0)
    n = max(3, int(L / 0.2))
    for i in range(n):
        t0, t1 = i / n, (i + 1) / n - 0.012
        if vert:
            q = [(gx0, gy0 + L * t0), (gx1, gy0 + L * t0), (gx1, gy0 + L * t1), (gx0, gy0 + L * t1)]
        else:
            q = [(gx0 + L * t0, gy0), (gx0 + L * t1, gy0), (gx0 + L * t1, gy1), (gx0 + L * t0, gy1)]
        q = [(x + rng.uniform(-0.015, 0.015), y) for x, y in q]
        W._poly_pts(cv, ctx, q, fill=rng.choice([W.WOOD, H("#9a7046"), H("#b08757")]), stroke=C["ink"], lw=0.5)
    k = 0.0
    while k <= L + 0.01:                                 # posts
        for side in (0, 1):
            if vert:
                X, Y = ctx.P(gx0 if side == 0 else gx1, gy0 + k)
            else:
                X, Y = ctx.P(gx0 + k, gy0 if side == 0 else gy1)
            _circle(cv, X, Y, 0.07 * ctx.s, fill=W.WOOD_DARK, stroke=C["ink"], lw=0.6)
        k += 1.0
    ST.ink_outline(cv, ctx, box(gx0, gy0, gx1, gy1), rng, 1.0, C["ink"], 0.85, 0.01)


def _wreck(cv, ctx, f, rng):
    """Broken hull of a small boat: keel, ribs and loose planks."""
    cx, cy = f["center"]
    a = math.radians(f.get("angle", 0))
    L = float(f.get("length", 3.0))
    Wd = float(f.get("beam", 1.1))
    ca, sa = math.cos(a), math.sin(a)

    def P(u, v):
        return (cx + u * ca - v * sa, cy + u * sa + v * ca)
    hull = [P(-L / 2 + L * t, (Wd / 2) * math.sin(math.pi * t) ** 0.6 * s)
            for s in (1, -1) for t in ([k / 12 for k in range(13)] if s == 1 else [1 - k / 12 for k in range(13)])]
    W._poly_pts(cv, ctx, [(x + 0.1, y + 0.14) for x, y in hull], fill=C["ink"], alpha=0.25)
    W._poly_pts(cv, ctx, hull, fill=H("#6b5034"), alpha=0.55)
    for k in range(1, 9):                                  # ribs, some broken
        t = k / 9
        half = (Wd / 2) * math.sin(math.pi * t) ** 0.6
        top = half if rng.random() > 0.3 else half * rng.uniform(0.3, 0.7)
        bot = -half if rng.random() > 0.3 else -half * rng.uniform(0.3, 0.7)
        u = -L / 2 + L * t
        N.polyline(cv, ctx, [P(u, bot), P(u + 0.06, 0), P(u, top)], C["ink"], 3.6, 0.85)
        N.polyline(cv, ctx, [P(u, bot), P(u + 0.06, 0), P(u, top)], H("#8a6a45"), 2.4, 1.0)
    N.polyline(cv, ctx, [P(-L / 2 - 0.2, 0), P(L / 2 + 0.1, 0)], C["ink"], 4.4, 0.9)       # keel
    N.polyline(cv, ctx, [P(-L / 2 - 0.2, 0), P(L / 2 + 0.1, 0)], H("#7a5a38"), 3.0, 1.0)
    for v in (0.45, -0.45):                                # surviving strakes
        u0 = rng.uniform(-L / 2 + 0.2, 0)
        u1 = u0 + rng.uniform(0.6, 1.2)
        s0 = (Wd / 2) * math.sin(math.pi * ((u0 + L / 2) / L)) ** 0.6 * v / 0.5
        s1 = (Wd / 2) * math.sin(math.pi * ((u1 + L / 2) / L)) ** 0.6 * v / 0.5
        N.polyline(cv, ctx, [P(u0, s0 * 0.9), P(u1, s1 * 0.9)], C["ink"], 4.0, 0.85)
        N.polyline(cv, ctx, [P(u0, s0 * 0.9), P(u1, s1 * 0.9)], H("#a07c52"), 2.8, 1.0)
    for k in range(4):                                     # loose planks
        u, v = rng.uniform(-L / 2, L / 2), rng.uniform(-1.2, 1.2) * Wd
        b = rng.uniform(0, math.pi)
        q0 = P(u - 0.25 * math.cos(b), v - 0.25 * math.sin(b))
        q1 = P(u + 0.25 * math.cos(b), v + 0.25 * math.sin(b))
        N.polyline(cv, ctx, [q0, q1], C["ink"], 3.4, 0.8)
        N.polyline(cv, ctx, [q0, q1], H("#b08b5e"), 2.2, 1.0)


def _ship(cv, ctx, f, rng):
    """Single-masted cutter at anchor, seen from above: hull, deck planks,
    rails, mast(s) with a furled boom, hatch, stern cabin, rudder, anchor
    cable. `masts` are grid points; their squares go in `solid`."""
    from props_nature import _circle
    cx, cy = f["center"]
    a = math.radians(f.get("angle", 0))
    L = float(f.get("length", 9.0))
    B = float(f.get("beam", 2.8))
    ca, sa = math.cos(a), math.sin(a)

    def P(u, v):                       # u along the keel (bow = +u), v across
        return (cx + u * ca - v * sa, cy + u * sa + v * ca)

    def half(u):                       # half-beam at station u
        t = (u + L / 2) / L
        if t > 0.62:                   # fine bow
            return B / 2 * math.sqrt(max(0.0, 1 - ((t - 0.62) / 0.38) ** 2))
        return B / 2 * (0.82 + 0.18 * math.sin(math.pi * t / 1.24))
    us = [-L / 2 + L * k / 30 for k in range(31)]
    hull = [P(u, half(u)) for u in us] + [P(u, -half(u)) for u in reversed(us)]
    # wake and foam where the tide runs past the anchored hull
    for k, lw, al in ((0.15, 2.4, 0.7), (0.4, 1.2, 0.45)):
        for pts in _rings(O.fix(Polygon(hull).buffer(k))):
            W._broken_strokes(cv, ctx, pts + pts[:1], None, rng, FOAM, lw, al, 0.0, 1.0)
    W._poly_pts(cv, ctx, [(x + 0.18, y + 0.24) for x, y in hull], fill=C["ink"], alpha=0.3)
    W._poly_pts(cv, ctx, hull, fill=H("#4f3824"), stroke=C["ink"], lw=1.6)
    inner = [P(u, half(u) * 0.86) for u in us[1:-1]] + [P(u, -half(u) * 0.86) for u in reversed(us[1:-1])]
    W._poly_pts(cv, ctx, inner, fill=H("#b08a5a"))
    ip = Polygon(inner)
    for v in [B * (k / 14 - 0.5) for k in range(1, 14)]:       # deck planks along the keel
        seg = LineString([P(-L, v), P(L, v)]).intersection(ip)
        for ln in getattr(seg, "geoms", [seg]):
            if not ln.is_empty and ln.length > 0.1:
                N.polyline(cv, ctx, list(ln.coords), H("#7d5c38"), 0.6, 0.8)
    W._poly_pts(cv, ctx, inner, stroke=H("#3a2818"), lw=2.2)       # rail
    # stern cabin, hatch, rudder, bowsprit
    cab = [P(-L / 2 + 0.35, -B * 0.28), P(-L / 2 + 1.6, -B * 0.28), P(-L / 2 + 1.6, B * 0.28),
           P(-L / 2 + 0.35, B * 0.28)]
    W._poly_pts(cv, ctx, [(x + 0.06, y + 0.08) for x, y in cab], fill=C["ink"], alpha=0.35)
    W._poly_pts(cv, ctx, cab, fill=H("#6e4b2a"), stroke=C["ink"], lw=1.0)
    N.polyline(cv, ctx, [P(-L / 2 + 0.35, 0), P(-L / 2 + 1.6, 0)], H("#3a2818"), 1.2, 0.9)
    hu = float(f.get("hatch", 0.6))
    hatch = [P(hu - 0.45, -0.38), P(hu + 0.45, -0.38), P(hu + 0.45, 0.38), P(hu - 0.45, 0.38)]
    W._poly_pts(cv, ctx, hatch, fill=H("#5a3f25"), stroke=C["ink"], lw=0.9)
    for k in range(1, 4):
        N.polyline(cv, ctx, [P(hu - 0.45 + 0.9 * k / 4, -0.38), P(hu - 0.45 + 0.9 * k / 4, 0.38)], C["ink"], 0.5,
                   0.7)
    N.polyline(cv, ctx, [P(-L / 2 - 0.05, 0), P(-L / 2 - 0.55, 0)], C["ink"], 4.0, 0.9)
    N.polyline(cv, ctx, [P(L / 2 - 0.1, 0), P(L / 2 + 1.3, 0)], C["ink"], 3.0, 0.9)
    N.polyline(cv, ctx, [P(L / 2 - 0.1, 0), P(L / 2 + 1.3, 0)], H("#a07c52"), 1.8, 1.0)
    # anchor cable from the bow, dashed under water
    if f.get("anchor"):
        N.polyline(cv, ctx, [P(L / 2 + 0.3, 0), tuple(f["anchor"])], C["ink"], 1.2, 0.6, dash=(4, 3))
    # masts with furled sail along the boom
    for mx, my in f.get("masts", []):
        bx, by = mx - ca * L * 0.42, my - sa * L * 0.42
        N.polyline(cv, ctx, [(mx, my), (bx, by)], C["ink"], 7.0, 0.85)
        N.polyline(cv, ctx, [(mx, my), (bx, by)], H("#e8dfc8"), 5.4, 1.0)
        for t in (0.25, 0.5, 0.75):
            q = (mx + (bx - mx) * t, my + (by - my) * t)
            N.polyline(cv, ctx, [(q[0] - sa * 0.12, q[1] + ca * 0.12), (q[0] + sa * 0.12, q[1] - ca * 0.12)],
                       C["ink"], 0.8, 0.8)
        for sgn in (1, -1):            # shrouds to the rails
            N.polyline(cv, ctx, [(mx, my), (mx - sa * sgn * B * 0.43, my + ca * sgn * B * 0.43)], C["ink"], 0.7,
                       0.7)
        X, Y = ctx.P(mx, my)
        _circle(cv, X, Y, 0.17 * ctx.s, fill=H("#6e4b2a"), stroke=C["ink"], lw=1.0)
    for lx, ly in f.get("lanterns", []):
        ST.glow(cv, ctx, lx, ly, 1.4, alpha=0.3)
        X, Y = ctx.P(lx, ly)
        _circle(cv, X, Y, 0.08 * ctx.s, fill=H("#f2d36b"), stroke=C["ink"], lw=0.6)


def _blowhole(cv, ctx, f, rng):
    """Blowhole: a dark shaft in the cave floor with spray rings around it."""
    cx, cy = f["center"]
    r = float(f.get("radius", 0.36))
    hole = W._stone_poly(cx, cy, r, r * 0.85, rng, rng.uniform(0, math.pi), 10, 0.15)
    ST.fill(cv, ctx, O.fix(Point(cx, cy).buffer(r * 2.4)), CAVE_WATER, 0.35)
    for k, al in ((1.5, 0.75), (2.0, 0.55), (2.6, 0.35)):
        X, Y = ctx.P(cx, cy)
        cv.saveState()
        cv.setStrokeColor(WHITE)
        cv.setStrokeAlpha(al)
        cv.setLineWidth(1.2)
        cv.setDash(3, 4)
        cv.circle(X, Y, r * k * ctx.s, fill=0, stroke=1)
        cv.restoreState()
    for p in hole:
        S.boulder(cv, *ctx.P(p[0] + (p[0] - cx) * 0.25, p[1] + (p[1] - cy) * 0.25), ctx.s, rng,
                  r=rng.uniform(0.05, 0.09))
    W._poly_pts(cv, ctx, hole, fill=H("#1d1a17"), stroke=C["ink"], lw=1.4)
    W._poly_pts(cv, ctx, [(cx + (x - cx) * 0.55, cy + (y - cy) * 0.55) for x, y in hole], fill=H("#2c4f5c"),
                alpha=0.8)


def _hoist(cv, ctx, f, rng):
    """Cargo hoist on the cliff top: an A-frame and winch on the top square,
    a rope down the face and a cargo net on the beach below."""
    from props_nature import _circle
    c0, r0, c1, r1 = region(f["rect"])
    x = c0 + 0.5
    top, foot = r0 + 0.5, r1 + 0.5
    for dx in (-0.32, 0.32):                       # A-frame legs leaning over the edge
        N.polyline(cv, ctx, [(x + dx, top - 0.25), (x + dx * 0.2, top + 0.75)], C["ink"], 4.0, 0.9)
        N.polyline(cv, ctx, [(x + dx, top - 0.25), (x + dx * 0.2, top + 0.75)], H("#8a6a45"), 2.6, 1.0)
    W._poly_pts(cv, ctx, [(x - 0.3, top - 0.42), (x + 0.3, top - 0.42), (x + 0.3, top - 0.18),
                          (x - 0.3, top - 0.18)], fill=H("#6e4b2a"), stroke=C["ink"], lw=0.9)   # winch drum
    N.polyline(cv, ctx, [(x, top - 0.3), (x, top + 0.75)], H("#d8c79a"), 1.6, 1.0)
    N.polyline(cv, ctx, [(x, top + 0.75), (x + 0.05, foot - 0.2)], H("#d8c79a"), 1.4, 0.95, dash=(5, 2))
    X, Y = ctx.P(x, foot)
    for k in range(5):                             # cargo net over a bale
        _circle(cv, X + rng.uniform(-6, 6), Y + rng.uniform(-6, 6), 0.16 * ctx.s, fill=H("#b39a6a"),
                stroke=C["ink"], lw=0.5)
    for d in (-0.2, 0.0, 0.2):
        N.polyline(cv, ctx, [(x - 0.3, foot + d), (x + 0.3, foot + d)], C["ink"], 0.5, 0.7)
        N.polyline(cv, ctx, [(x + d, foot - 0.3), (x + d, foot + 0.3)], C["ink"], 0.5, 0.7)


# ------------------------------------------------------------ layer 24 low tide
def draw_low_tide(cv, ctx):
    """Ground the falling tide uncovers: wet sand and weed, a dashed
    low-water line, labels."""
    from maplib.text import FONT_B, halo_text
    m = ctx.m
    t = m.d.get("low_tide")
    if not t:
        return
    rng = rng_for(m.key, "lowtide")
    parts = []
    for spec in t.get("expose", []):
        if "area" in spec:
            g = N.named_art(m, spec["area"])
        elif "curve" in spec:
            g = O.curve_polygon(spec["curve"], float(spec.get("width", 2)), rng_for(m.key, "lowc"), 0.1, 0.2)
        else:
            g = O.poly_outline(spec["poly"], rng_for(m.key, "lowp"), float(spec.get("edge", 0.25)), 2.0)
        if g is not None and not g.is_empty:
            parts.append(g)
    if not parts:
        return
    g = O.union(parts)
    W._feather(cv, ctx, g, WET_SAND, None, 0.3, 5, 0.9)
    W._feather(cv, ctx, O.fix(g.buffer(-0.6)), C["sand"], None, 0.5, 4, 0.5)
    for x, y in W._points_in(g.buffer(-0.15), g.area * 5, rng):
        L = rng.uniform(0.2, 0.45)
        pts = [(x - L / 2 + L * u, y + 0.04 * math.sin(2 * math.pi * u + 1)) for u in (0, 0.33, 0.66, 1)]
        N.polyline(cv, ctx, pts, H("#a88f5c"), 0.6, 0.6)
    for x, y in W._points_in(g.buffer(-0.3), g.area * 0.35, rng):          # puddles and weed
        cv.saveState()
        cv.setFillColor(C["water_shallow"] if rng.random() < 0.6 else KELP)
        cv.setFillAlpha(0.75)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.1, 0.25) * ctx.s, rng, 8, 0.35), fill=1, stroke=0)
        cv.restoreState()
    vis = visible_water(m)
    for ring in _rings(g):
        pts = O.densify(ring, 0.15, False)
        for run in _runs(pts, lambda p: _off_frame(p, 0) and vis.contains(Point(p))):
            N.polyline(cv, ctx, run, FOAM, 3.0, 0.75)
            N.polyline(cv, ctx, run, C["water_line"], 1.8, 0.95, dash=(3, 4))
    for lb in t.get("labels", []):
        x, y = ctx.P(*lb["at"])
        halo_text(cv, x, y - 5, lb["text"], size=lb.get("size", 13), font=FONT_B, align="center",
                  color=C["water_line"], angle=lb.get("angle", 0))


# ------------------------------------------------------------ layer 23 tide
def tide_geometry(m):
    t = m.d.get("tide") or {}
    parts = []
    for spec in t.get("flood", []):
        if "area" in spec:
            g = N.named_art(m, spec["area"])
        elif "curve" in spec:
            g = O.curve_polygon(spec["curve"], float(spec.get("width", 2)), rng_for(m.key, "tidec"), 0.05, 0.15)
        else:
            g = O.poly_outline(spec["poly"], rng_for(m.key, "tidep"), float(spec.get("edge", 0.2)), 2.0)
        if g is not None and not g.is_empty:
            parts.append(g)
    return O.union(parts) if parts else Polygon()


def draw_tide(cv, ctx):
    from maplib.text import FONT_B, halo_text
    m = ctx.m
    t = m.d.get("tide")
    if not t:
        return
    g = tide_geometry(m)
    rng = rng_for(m.key, "tide")
    W._feather(cv, ctx, g, C["water_shallow"], None, 0.25, 4, 0.62)
    for x, y in W._points_in(g.buffer(-0.2), g.area * 2.5, rng):
        L = rng.uniform(0.3, 0.6)
        pts = [(x - L / 2 + L * u, y - 0.07 * math.sin(math.pi * u)) for u in (0, 0.25, 0.5, 0.75, 1)]
        N.polyline(cv, ctx, pts, C["water_line"], 0.9, 0.55)
    # the high-water line: blue dashes with a foam edge, only where it crosses open ground
    vis = visible_water(m)
    for ring in _rings(g):
        pts = O.densify(ring, 0.15, False)
        for run in _runs(pts, lambda p: _off_frame(p, 0) and not vis.buffer(-0.1).contains(Point(p))):
            N.polyline(cv, ctx, run, FOAM, 3.2, 0.8)
            N.polyline(cv, ctx, run, C["dm_blue"], 1.8, 0.95, dash=(9, 5))
    for lb in t.get("labels", []):
        x, y = ctx.P(*lb["at"])
        halo_text(cv, x, y - 5, lb["text"], size=lb.get("size", 13), font=FONT_B, align="center",
                  color=C["dm_blue"], angle=lb.get("angle", 0))


# ------------------------------------------------------------ legend (player sheet)
def legend_items(cv, ctx, sq):
    s = ctx.s
    used = set(ctx.m.kind.values())
    renders = {sp.get("render") for _, _, sp in ctx.m.areas}
    out = []
    if "sand" in used:
        out.append(("Beach sand: normal ground" if any(sp.get("render") == "beach" for _, _, sp in ctx.m.areas)
                    else "Sand: normal ground", lambda x, y: sq(cv, x, y, s, C["sand"])))
    if "rock_pool" in used:
        out.append(("Rock pool: difficult terrain", lambda x, y: sq(cv, x, y, s, C["water_shallow"])))
    if "beach_rocks" in used:
        out.append(("Weed-slick rocks: difficult terrain", lambda x, y: sq(cv, x, y, s, ROCK)))
    if "rock_wall" in used and ({"cliff", "headland"} & renders):
        out.append(("Cliff face or solid rock: impassable", lambda x, y: sq(cv, x, y, s, ROCK_DARK)))
    if "stone_floor" in used and "cave_floor" in renders:
        out.append(("Cave floor: normal ground", lambda x, y: sq(cv, x, y, s, CAVE_FLOOR)))
    if "reef" in used:
        out.append(("Reef awash: difficult terrain", lambda x, y: sq(cv, x, y, s, H("#8fb9a8"))))
    if "kelp" in used:
        out.append(("Kelp forest: deep water (swim), lightly obscured", lambda x, y: sq(cv, x, y, s, H("#2f5a4a"))))
    if ctx.m.d.get("low_tide"):
        def lw(x, y):
            cv.saveState()
            cv.setStrokeColor(C["water_line"])
            cv.setLineWidth(1.8)
            cv.setDash(3, 4)
            cv.line(x - 0.35 * s, y, x + 0.35 * s, y)
            cv.restoreState()
        out.append(("Low-water line (layer 24 Tide)", lw))
    if ctx.m.d.get("tide"):
        def hw(x, y):
            cv.saveState()
            cv.setStrokeColor(C["dm_blue"])
            cv.setLineWidth(1.8)
            cv.setDash(5, 3)
            cv.line(x - 0.35 * s, y, x + 0.35 * s, y)
            cv.restoreState()
        out.append(("High-water line (layer 23 Tide)", hw))
    return out
