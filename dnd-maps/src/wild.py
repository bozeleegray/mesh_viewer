"""Free-form wilderness art for river maps (#417): a meandering river with
sandy shallows, a soft deep channel, a riffled ford, gravel bars, reed beds,
trampled mud and an overgrown paved road (terrain areas with `render:`), and
the set pieces of layer 03 (a broken stone bridge, fallen masonry, a ruined
toll house, a fallen statue head, a waystone, an eel weir, current arrows).

None of this art follows grid lines. All geometry is in continuous grid
units (x east, y south); `ctx.P` maps to PDF points. The rules raster in
MapModel is untouched."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, translate
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import unary_union
from shapely.prepared import prep

import natural as N
from maplib import organic as O
from maplib import style as ST
from maplib import symbols as S
from maplib.grid import cell, region, rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
FOAM = Color(0.96, 0.98, 1.0)
STONE = H("#c9bfa9")
STONE_DARK = H("#8f8573")
STONE_LIGHT = H("#e2dac8")
STONE_TONES = [H("#c6bba6"), H("#b9ae98"), H("#d0c6b2"), H("#ada28d"), H("#c2b8a4")]
RUBBLE_CORE = H("#7d7263")
IVY = H("#4f7a36")
MOSS = C["moss"]
WOOD_DARK = H("#6e4b2a")
WOOD = H("#a67c4e")
ASH = H("#6d6862")


# ------------------------------------------------------------ helpers
def _parent(ctx, spec):
    return N.named_art(ctx.m, spec["within"]) if spec.get("within") else None


def _clipto(g, parent):
    return O.fix(g.intersection(parent)) if parent is not None else g


def _points_in(g, n, rng):
    pg = prep(g)
    minx, miny, maxx, maxy = g.bounds
    out = []
    for _ in range(int(n)):
        x, y = rng.uniform(minx, maxx), rng.uniform(miny, maxy)
        if pg.contains(Point(x, y)):
            out.append((x, y))
    return out


def _spine(spec):
    sp = O.densify(O.curve_spine(spec["curve"]), 0.2, False)
    return sp, O._normals(sp, False)


def _broken_strokes(cv, ctx, pts, g, rng, color, lw, alpha, gate=0.15, wl=2.0):
    """Polyline split into runs where 1-D noise is high and inside g."""
    nz = O.Noise1D(rng, wl, 2)
    pg = prep(g) if g is not None else None
    run, acc = [], 0.0
    for a, b in zip(pts, pts[1:]):
        acc += math.hypot(b[0] - a[0], b[1] - a[1])
        if nz(acc) > gate and (pg is None or pg.contains(Point(b))):
            run.append(b)
        else:
            if len(run) > 2:
                N.polyline(cv, ctx, run, color, lw, alpha)
            run = []
    if len(run) > 2:
        N.polyline(cv, ctx, run, color, lw, alpha)


def _stipple(cv, ctx, g, rng, density=12, color=None, r=0.7):
    """Low-ink random stipple inside g only."""
    cv.saveState()
    cv.setFillColor(color or C["lowink_hatch"])
    for x, y in _points_in(g, g.area * density, rng):
        X, Y = ctx.P(x, y)
        cv.circle(X, Y, r, fill=1, stroke=0)
    cv.restoreState()


def _feather(cv, ctx, g, color, parent=None, out=0.3, steps=5, alpha=0.35):
    """Fill with a soft edge: stacked buffers from +out to -out."""
    a = 1 - (1 - alpha) ** (1.0 / steps)
    for i in range(steps):
        d = out - 2 * out * i / max(1, steps - 1)
        gi = _clipto(g.buffer(d, resolution=8), parent)
        ST.fill(cv, ctx, gi, color, a)


def _poly_pts(cv, ctx, pts, fill=None, stroke=None, lw=0.8, alpha=1.0, salpha=1.0):
    p = cv.beginPath()
    q = [ctx.P(*xy) for xy in pts]
    p.moveTo(*q[0])
    for xy in q[1:]:
        p.lineTo(*xy)
    p.close()
    cv.saveState()
    if fill is not None:
        cv.setFillColor(fill)
        if alpha < 1:
            cv.setFillAlpha(alpha)
    if stroke is not None:
        cv.setStrokeColor(stroke)
        cv.setLineWidth(lw)
        cv.setLineJoin(1)
        if salpha < 1:
            cv.setStrokeAlpha(salpha)
    cv.drawPath(p, fill=1 if fill is not None else 0, stroke=1 if stroke is not None else 0)
    cv.restoreState()


def _stone_poly(cx, cy, rx, ry, rng, ang=0.0, n=7, jit=0.18):
    pts = []
    for i in range(n):
        a = 2 * math.pi * i / n + rng.uniform(-0.25, 0.25)
        r = 1 + rng.uniform(-jit, jit)
        u, v = rx * r * math.cos(a), ry * r * math.sin(a)
        ca, sa = math.cos(ang), math.sin(ang)
        pts.append((cx + u * ca - v * sa, cy + u * sa + v * ca))
    return pts


def _pebble(cv, ctx, x, y, r, rng, col, ink=0.0, hi=True):
    pts = _stone_poly(x, y, r, r * rng.uniform(0.6, 0.95), rng, rng.uniform(0, math.pi), 7, 0.15)
    _poly_pts(cv, ctx, pts, fill=col, stroke=C["ink"] if ink else None, lw=ink, salpha=0.7)
    if hi and r > 0.05:
        cv.saveState()
        cv.setFillColor(WHITE)
        cv.setFillAlpha(0.35)
        px, py = ctx.P(x - r * 0.3, y - r * 0.3)
        cv.circle(px, py, r * 0.3 * ctx.s, fill=1, stroke=0)
        cv.restoreState()


# ------------------------------------------------------------ terrain areas
def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    import coast
    if spec["render"] in coast.RENDERS:          # sea caves (#421)
        return coast.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    import ruin
    if spec["render"] in ruin.RENDERS:           # hilltop ruin (#46)
        return ruin.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    import crypt
    if spec["render"] in crypt.RENDERS:          # barrow and crypt (#45)
        return crypt.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    import infernal
    if spec["render"] in infernal.RENDERS:       # Infernal Citadel (#1447)
        return infernal.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    import chasm
    if spec["render"] in chasm.RENDERS:          # cliffs, chasms and canyons (#39, #43, #47)
        return chasm.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    import settings
    if spec["render"] in settings.RENDERS:       # Royal Capital, Japan-Inspired Village, Jungle Temple City (#33, #34, #1634)
        return settings.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    import under
    if spec["render"] in under.RENDERS:          # caves, mine, fungal cavern (#40, #41, #42)
        return under.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    import villages
    if spec["render"] in villages.RENDERS:       # arctic, coastal and desert villages (#32, #35, #36)
        return villages.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    import landscapes
    if spec["render"] in landscapes.RENDERS:     # mountain, swamp and forest villages (#31, #37, #38)
        return landscapes.draw_area(cv, ctx, kind, g, spec, idx, lowink)
    rng = rng_for(ctx.m.key, "wild%d" % idx)
    fn = {"river": _river, "channel": _channel, "ford": _ford, "gravel": _gravel, "reeds": _reeds,
          "mud": _mud, "paved": _paved, "hill": _hill, "slope": _slope}[spec["render"]]
    fn(cv, ctx, g, spec, rng, lowink)


def _river(cv, ctx, g, spec, rng, lowink):
    from layers import _hatch
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.0)
        _hatch(cv, ctx, N.gpath(cv, ctx, g), "waves", C["lowink_hatch"], lw=0.5)
        return
    m = ctx.m
    # damp earth and trodden grass along the water
    ST.fill(cv, ctx, O.fix(g.buffer(0.45)), C["grass_dark"], 0.25)
    ST.fill(cv, ctx, O.fix(g.buffer(0.22)), C["mud"], 0.45)
    ST.grass_blades(cv, ctx, O.fix(g.buffer(0.22)), rng, outward=True, every=0.2, color=C["grass_dark"])
    _cut_banks(cv, ctx, g, rng)
    # water body with sandy, pebbled shallows near the banks
    ST.fill(cv, ctx, g, C["water_shallow"])
    ST.fill(cv, ctx, O.fix(g.difference(g.buffer(-0.9))), C["sand"], 0.22)
    ST.fill(cv, ctx, O.fix(g.difference(g.buffer(-0.4))), C["sand"], 0.3)
    band = O.fix(g.difference(g.buffer(-1.3)))
    for x, y in _points_in(band, band.area * 3, rng):
        cv.saveState()
        cv.setFillAlpha(rng.uniform(0.12, 0.22))
        _pebble(cv, ctx, x, y, rng.uniform(0.03, 0.09), rng, rng.choice([C["stone_dark"], C["mud"], C["stone"]]),
                hi=False)
        cv.restoreState()
    # broad pale reflections and bank ripples following the flow
    sp, nm = _spine(spec)
    w = float(spec.get("width", 8))
    for off in (-0.45, -0.41, 0.41, 0.45):
        pts = [(p[0] + n[0] * off * w, p[1] + n[1] * off * w) for p, n in zip(sp, nm)]
        pts = O.displace(pts, rng, 0.06, 1.5, False)
        _broken_strokes(cv, ctx, pts, g, rng, WHITE, 0.8, 0.55, 0.1, 1.6)
    ST.edge_wash(cv, ctx, g, C["water_line"], 0.18, 0.25, 3)
    ST.ink_outline(cv, ctx, g, rng, 1.4, C["water_line"], 0.95, 0.015)


def _cut_banks(cv, ctx, g, rng):
    """Earthen cut banks where the deep channel swings against the shore:
    a brown lip with hachures and roots, outside the water edge."""
    ch = None
    for kind, a, sp, i in N.art(ctx.m):
        if sp.get("render") == "channel":
            ch = a if ch is None else ch.union(a)
    if ch is None:
        return
    for poly in O.polygons(g):
        ring = poly.exterior
        L = ring.length
        k = 0.0
        while k < L:
            p = ring.interpolate(k)
            q = ring.interpolate(min(L, k + 0.05))
            k += rng.uniform(0.08, 0.14)
            if not (-1 < p.x < 47 and -1 < p.y < 35):
                continue
            d = ch.distance(p)
            if d > 1.05:
                continue
            tx, ty = q.x - p.x, q.y - p.y
            t = math.hypot(tx, ty) or 1
            nx, ny = ty / t, -tx / t
            if poly.contains(Point(p.x + nx * 0.05, p.y + ny * 0.05)):
                nx, ny = -nx, -ny
            ln = (0.18 + 0.32 * (1.05 - d)) * rng.uniform(0.7, 1.15)
            N.polyline(cv, ctx, [(p.x, p.y), (p.x + nx * ln, p.y + ny * ln)], C["bank_line"], 0.8, 0.75)
            if rng.random() < 0.06:          # exposed root curling over the lip
                r0 = (p.x + nx * ln * 0.6, p.y + ny * ln * 0.6)
                pts = [(r0[0] + tx / t * u * 0.25 - nx * u * u * 0.3, r0[1] + ty / t * u * 0.25 - ny * u * u * 0.3)
                       for u in (0, 0.3, 0.6, 0.9, 1.2)]
                N.polyline(cv, ctx, pts, C["trunk"], 1.1, 0.85)


def _channel(cv, ctx, g, spec, rng, lowink):
    from layers import _hatch
    parent = _parent(ctx, spec)
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8, dash=(5, 4))
        _hatch(cv, ctx, N.gpath(cv, ctx, g), "waves2", C["lowink_hatch"], lw=0.45)
        return
    _feather(cv, ctx, g, C["water_deep"], parent, 0.45, 6, 0.55)
    for k, a in ((0.5, 0.18), (0.9, 0.18), (1.35, 0.16)):
        _feather(cv, ctx, O.fix(g.buffer(-k)), C["water_deep"], parent, 0.25, 3, a)
    _feather(cv, ctx, O.fix(g.buffer(-1.6)), H("#2d5a74"), parent, 0.3, 3, 0.18)
    sp, nm = _spine(spec)
    w = float(spec.get("width", 5))
    for off in (-0.32, -0.16, 0.0, 0.16, 0.3):
        pts = [(p[0] + n[0] * off * w, p[1] + n[1] * off * w) for p, n in zip(sp, nm)]
        pts = O.displace(pts, rng, 0.07, 1.4, False)
        _broken_strokes(cv, ctx, pts, g.buffer(-0.15), rng, WHITE, 0.9, 0.5, 0.2, 1.8)
        pts2 = [(x, y + 0.06) for x, y in pts]
        _broken_strokes(cv, ctx, pts2, g.buffer(-0.15), rng, C["water_line"], 0.7, 0.35, 0.35, 1.3)


def _ford(cv, ctx, g, spec, rng, lowink):
    parent = _parent(ctx, spec)
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8, dash=(2, 3))
        return
    c = g.centroid
    minx, miny, maxx, maxy = g.bounds
    lobes = []
    y = miny - 0.5
    while y < maxy + 0.5:                 # skewed chain of shoal lobes, bank to bank
        x = c.x + (y - c.y) * 0.18 + rng.uniform(-0.6, 0.6)
        lobes.append(Point(x, y).buffer(rng.uniform(1.0, 1.7), resolution=10))
        y += rng.uniform(0.8, 1.3)
    shoal = _clipto(O.fix(unary_union(lobes + [g])), parent)
    _feather(cv, ctx, shoal, C["water_shallow"], parent, 0.7, 7, 0.8)
    _feather(cv, ctx, O.fix(shoal.buffer(-0.5)), C["sand"], parent, 0.5, 5, 0.3)
    g = shoal
    # riffles: short broken arcs across the current (current runs east)
    for x, y in _points_in(g.buffer(-0.1), g.area * 4, rng):
        L = rng.uniform(0.25, 0.6)
        bend = rng.uniform(0.04, 0.1)
        pts = [(x - bend * (1 - (2 * u - 1) ** 2), y - L / 2 + L * u) for u in (0, 0.25, 0.5, 0.75, 1)]
        N.polyline(cv, ctx, pts, WHITE, rng.uniform(0.7, 1.2), rng.uniform(0.45, 0.8))
    # cobbles of the ford bed with foam on the upstream (west) side
    stones = []
    nz = O.Noise2D(rng_for(ctx.m.key, "fordstones"), 1.6, 2)
    for x, y in _points_in(g.buffer(-0.15), g.area * 3.0, rng):
        if rng.random() < nz(x, y) * 1.4 - 0.2:          # stones gather in clusters
            stones.append((y, x, rng.uniform(0.05, 0.14)))
    for y, x, r in sorted(stones):
        _pebble(cv, ctx, x, y, r, rng, rng.choice(STONE_TONES), ink=0.5)
        cx, cy = ctx.P(x - r * 0.9, y)
        cv.saveState()
        cv.setStrokeColor(FOAM)
        cv.setLineWidth(1.1)
        cv.setStrokeAlpha(0.85)
        rr = r * 1.1 * ctx.s
        cv.arc(cx - rr * 0.6, cy - rr, cx + rr * 0.6, cy + rr, 110, 140)
        cv.restoreState()
        N.polyline(cv, ctx, [(x + r, y - r * 0.6), (x + r + 0.25, y - r * 0.9)], WHITE, 0.6, 0.5)
        N.polyline(cv, ctx, [(x + r, y + r * 0.6), (x + r + 0.25, y + r * 0.9)], WHITE, 0.6, 0.5)


def _gravel(cv, ctx, g, spec, rng, lowink):
    from layers import _hatch
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8)
        _stipple(cv, ctx, g, rng, 18)
        return
    for k in (0.45, 0.3, 0.16):                         # ripples lapping the bar
        ring = O.fix(g.buffer(k))
        for poly in O.polygons(ring):
            pts = list(poly.exterior.coords)
            _broken_strokes(cv, ctx, pts, None, rng, WHITE, 0.8, 0.6, 0.0, 0.8)
    ST.fill(cv, ctx, O.fix(g.buffer(0.12)), C["gravel_dark"], 0.45)
    sg = ST.scallop(g, rng, 0.09)
    ST.fill(cv, ctx, sg, C["gravel"])
    ST.edge_wash(cv, ctx, sg, C["gravel_dark"], 0.25, 0.4, 4)
    tones = [C["stone"], C["stone_dark"], C["gravel_dark"], C["rock_light"], C["sand"], H("#b8a78a")]
    for x, y in _points_in(g, g.area * 60, rng):
        _pebble(cv, ctx, x, y, rng.uniform(0.025, 0.065), rng, rng.choice(tones), hi=False)
    for x, y in _points_in(g.buffer(-0.12), g.area * 4, rng):
        _pebble(cv, ctx, x, y, rng.uniform(0.07, 0.13), rng, rng.choice(STONE_TONES), ink=0.45)
    if g.area > 3:                                       # a bleached driftwood branch
        c = g.centroid
        a = rng.uniform(-0.4, 0.4)
        L = min(1.6, math.sqrt(g.area))
        x0, y0 = c.x - L / 2 * math.cos(a), c.y - L / 2 * math.sin(a)
        x1, y1 = c.x + L / 2 * math.cos(a), c.y + L / 2 * math.sin(a)
        N.polyline(cv, ctx, [(x0, y0), (x1, y1)], C["ink"], 4.6, 0.85)
        N.polyline(cv, ctx, [(x0, y0), (x1, y1)], H("#cdbfa3"), 3.4, 1.0)
        mx, my = (x0 + x1) / 2, (y0 + y1) / 2
        N.polyline(cv, ctx, [(mx, my), (mx + 0.3, my - 0.25)], C["ink"], 2.6, 0.85)
        N.polyline(cv, ctx, [(mx, my), (mx + 0.3, my - 0.25)], H("#cdbfa3"), 1.6, 1.0)
    ST.ink_outline(cv, ctx, sg, rng, 0.8, C["ink_soft"], 0.7, 0.01)


def reed_clump(cv, ctx, x, y, rng, scale=1.0, lowink=False, wind=None):
    """Top-down reed tuft: stems fanning from a root, combed by the wind.
    Stems are batched into one path per colour (dark, mid, light tips)."""
    n = rng.randint(7, 12)
    a0 = rng.uniform(0, 2 * math.pi)
    lean = rng.uniform(-0.35, 0.35) + (wind if wind is not None else 0.0)
    paths = {}
    tips = []
    X0, Y0 = ctx.P(x, y)
    for k in range(n):
        a = -math.pi / 2 + lean + rng.uniform(-0.8, 0.8) if k % 4 else a0 + 2 * math.pi * k / n
        L = rng.uniform(0.12, 0.28) * scale
        ex, ey = x + L * math.cos(a), y + L * math.sin(a)
        tone = 0 if lowink else rng.choice((0, 0, 1, 1, 2))
        p = paths.get(tone)
        if p is None:
            p = paths[tone] = cv.beginPath()
        p.moveTo(X0, Y0)
        p.lineTo(*ctx.P(ex, ey))
        if not lowink and rng.random() < 0.15:
            tips.append((ex, ey, a))
    cols = [C["lowink_line"]] if lowink else [H("#4b5524"), H("#7d7a3c"), H("#cfc685")]
    cv.saveState()
    cv.setLineCap(1)
    for tone, p in sorted(paths.items()):
        cv.setStrokeColor(cols[tone])
        cv.setLineWidth((0.8 if lowink else 1.05) * (1.0 if tone < 2 else 0.8))
        cv.drawPath(p, stroke=1, fill=0)
    if tips:                                             # cattail heads
        p = cv.beginPath()
        for ex, ey, a in tips:
            p.moveTo(*ctx.P(ex, ey))
            p.lineTo(*ctx.P(ex + 0.05 * math.cos(a), ey + 0.05 * math.sin(a)))
        cv.setStrokeColor(H("#5e3f22"))
        cv.setLineWidth(2.4)
        cv.drawPath(p, stroke=1, fill=0)
    cv.restoreState()


def _reeds(cv, ctx, g, spec, rng, lowink):
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8, dash=(3, 2))
        for x, y in _points_in(g, g.area * 6, rng):
            reed_clump(cv, ctx, x, y, rng, 0.9, lowink=True)
        return
    _feather(cv, ctx, g, H("#8d9646"), None, 0.3, 5, 0.9)
    _feather(cv, ctx, O.fix(g.buffer(-0.3)), H("#5a6330"), None, 0.3, 4, 0.45)
    pts = [(y, x) for x, y in _points_in(g.buffer(0.15), g.area * 110, rng)]
    wind = O.Noise2D(rng_for(ctx.m.key, "wind"), 3.0, 2)
    for y, x in sorted(pts):
        # a dark root shadow under each clump gives the bed depth
        cv.saveState()
        cv.setFillColor(H("#3d4420"))
        cv.setFillAlpha(0.18)
        X, Y = ctx.P(x + 0.04, y + 0.05)
        cv.circle(X, Y, 0.06 * ctx.s, fill=1, stroke=0)
        cv.restoreState()
        reed_clump(cv, ctx, x, y, rng, 1.15, wind=0.9 + 1.4 * (wind(x, y) - 0.5))


def _mud(cv, ctx, g, spec, rng, lowink):
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8, dash=(1.5, 2.5))
        return
    _feather(cv, ctx, g, C["mud"], None, 0.4, 6, 0.6)
    ST.edge_wash(cv, ctx, g, H("#5e4a33"), 0.25, 0.18, 4)
    c = g.centroid
    for dx in (-0.55, 0.55):                             # wheel ruts down to the water
        pts = O.displace([(c.x + dx, c.y - 1.2 + 0.1 * k) for k in range(25)], rng, 0.05, 1.0, False)
        _broken_strokes(cv, ctx, pts, g, rng, H("#4a3826"), 1.6, 0.5, -0.4, 1.2)
    for x, y in _points_in(g.buffer(-0.1), g.area * 9, rng):   # hoof and boot prints
        a = rng.uniform(-0.3, 0.3) + math.pi / 2
        for sgn in (-1, 1):
            px, py = x + sgn * 0.035 * math.cos(a + math.pi / 2), y + sgn * 0.035 * math.sin(a + math.pi / 2)
            cv.saveState()
            cv.setFillColor(H("#4a3826"))
            cv.setFillAlpha(0.55)
            X, Y = ctx.P(px, py)
            cv.ellipse(X - 1.2, Y - 1.8, X + 1.2, Y + 1.8, fill=1, stroke=0)
            cv.restoreState()
    for x, y in _points_in(g.buffer(-0.2), max(2, g.area * 0.8), rng):   # puddles
        pts = _stone_poly(x, y, rng.uniform(0.1, 0.22), rng.uniform(0.06, 0.12), rng, rng.uniform(0, 3), 9, 0.2)
        _poly_pts(cv, ctx, pts, fill=C["water_shallow"], stroke=H("#4a3826"), lw=0.5, alpha=0.85)
        N.polyline(cv, ctx, pts[1:3], WHITE, 0.8, 0.7)


def _paved(cv, ctx, g, spec, rng, lowink):
    """Old paved road: kerbs and worn flagstones, lost under grass in places,
    best kept near the bridge."""
    from layers import _hatch
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.9)
        _stipple(cv, ctx, g, rng, 10)
        return
    ST.fill(cv, ctx, O.fix(g.buffer(0.18).difference(g)), C["grass_dark"], 0.35)
    ST.fill(cv, ctx, g, C["dirt"])
    ST.edge_wash(cv, ctx, g, C["dirt_dark"], 0.4, 0.4, 5)
    sp, nm = _spine(spec)
    w = float(spec.get("width", 2))
    ends = [sp[0], sp[-1]]
    bridge = min(ends, key=lambda p: abs(p[1] - 17))      # end nearer the river
    over = O.Noise2D(rng_for(ctx.m.key, "paved%s" % spec.get("name")), 2.2, 2)
    gi = prep(g.buffer(-0.06))
    acc = 0.0
    last = sp[0]
    stones = []
    i = 0
    while i < len(sp) - 1:
        p, n = sp[i], nm[i]
        acc += math.hypot(p[0] - last[0], p[1] - last[1])
        last = p
        tx, ty = -n[1], n[0]
        L = rng.uniform(0.32, 0.5)
        u = -w / 2 + 0.2
        while u < w / 2 - 0.2:
            ww = rng.uniform(0.3, 0.55)
            cx, cy = p[0] + n[0] * (u + ww / 2), p[1] + n[1] * (u + ww / 2)
            dB = math.hypot(cx - bridge[0], cy - bridge[1])
            keep = 0.25 + 0.6 * math.exp(-dB / 5.0) + 0.55 * (over(cx, cy) - 0.5)
            if rng.random() < keep and gi.contains(Point(cx, cy)):
                hu, hv = ww / 2 - 0.03, L / 2 - 0.03
                q = [(cx + n[0] * a + tx * b, cy + n[1] * a + ty * b) for a, b in
                     ((-hu, -hv), (hu, -hv), (hu, hv), (-hu, hv))]
                q = [(x + rng.uniform(-0.03, 0.03), y + rng.uniform(-0.03, 0.03)) for x, y in q]
                stones.append(q)
            u += ww
        # kerb stones on both edges
        for sgn in (-1, 1):
            if rng.random() < 0.55 + 0.4 * math.exp(-math.hypot(p[0] - bridge[0], p[1] - bridge[1]) / 6):
                cx, cy = p[0] + n[0] * sgn * (w / 2 - 0.1), p[1] + n[1] * sgn * (w / 2 - 0.1)
                q = [(cx + n[0] * a + tx * b, cy + n[1] * a + ty * b) for a, b in
                     ((-0.08, -L / 2 + 0.02), (0.08, -L / 2 + 0.02), (0.08, L / 2 - 0.02), (-0.08, L / 2 - 0.02))]
                stones.append(q)
        step = L
        j = i
        d = 0.0
        while j < len(sp) - 1 and d < step:
            d += math.hypot(sp[j + 1][0] - sp[j][0], sp[j + 1][1] - sp[j][1])
            j += 1
        i = max(j, i + 1)
    for q in stones:
        _poly_pts(cv, ctx, q, fill=rng.choice(STONE_TONES), stroke=C["ink_soft"], lw=0.55, salpha=0.8)
        if rng.random() < 0.12:
            a, b = q[0], q[2]
            N.polyline(cv, ctx, [a, ((a[0] + b[0]) / 2 + 0.03, (a[1] + b[1]) / 2), b], C["ink_soft"], 0.45, 0.7)
    for x, y in _points_in(g, g.area * 3, rng):          # grass and moss in the joints
        if rng.random() < 0.6:
            S.tuft(cv, *ctx.P(x, y), ctx.s, rng)
        else:
            cv.saveState()
            cv.setFillColor(MOSS)
            cv.setFillAlpha(0.4)
            cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.05, 0.12) * ctx.s, rng, 7, 0.3), fill=1, stroke=0)
            cv.restoreState()


def _hill(cv, ctx, g, spec, rng, lowink):
    """Grassy hilltop: lit from the north-west, darker to the south-east,
    with outcrops of bedrock breaking the turf."""
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.0)
        return
    ST.fill(cv, ctx, g, H("#a8c86a"))
    c = g.centroid
    R = math.sqrt(g.area / math.pi)
    ST.glow(cv, ctx, c.x - R * 0.3, c.y - R * 0.3, R * 0.9, color=H("#e4f0a8"), alpha=0.45)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, -0.6, -0.6))), C["grass_dark"], 0.35)
    for x, y in _points_in(g.buffer(-0.4), 4, rng):         # bedrock outcrops
        rock = O.fix(Polygon(_stone_poly(x, y, rng.uniform(0.35, 0.7), rng.uniform(0.2, 0.4), rng,
                                         rng.uniform(0, 3), 8, 0.25)))
        ST.soft_shadow(cv, ctx, rock, 0.1, 0.13, 0.15, 0.4, 3)
        ST.fill(cv, ctx, rock, H("#bdb5a5"))
        ST.fill(cv, ctx, O.fix(rock.difference(translate(rock, -0.08, -0.08))), ST.SHADOW, 0.3)
        ST.ink_outline(cv, ctx, rock, rng, 0.9, C["ink"], 0.85, 0.01)
        for _k in range(2):
            a = (x + rng.uniform(-0.2, 0.2), y + rng.uniform(-0.1, 0.1))
            N.polyline(cv, ctx, [a, (a[0] + rng.uniform(0.1, 0.25), a[1] + rng.uniform(-0.1, 0.1))], C["ink"],
                       0.5, 0.6)
    for x, y in _points_in(g, g.area * 2.5, rng):
        if rng.random() < 0.6:
            S.tuft(cv, *ctx.P(x, y), ctx.s, rng)
        else:
            from natural import flowers
            flowers(cv, *ctx.P(x, y), ctx.s, rng)


def _slope(cv, ctx, g, spec, rng, lowink):
    """Turf slope of a hill (a bank band): downhill hachures that thicken on
    the shaded south-east side, a few loose stones."""
    inner = N.named_art(ctx.m, spec["band_of"])
    inner_top = O.fix(inner.buffer(-float(spec.get("width", 1)))) if inner is not None else None
    col = C["lowink_line"] if lowink else C["bank_line"]
    if not lowink:
        ST.fill(cv, ctx, g, C["grass"])
        ST.fill(cv, ctx, O.fix(g.intersection(translate(g, 0.0, 0.0)).difference(translate(inner, -0.5, -0.5))),
                C["grass_dark"], 0.35)
    if inner_top is None or inner_top.is_empty:
        return
    from shapely.ops import nearest_points
    outer_ring = unary_union([p.exterior for p in O.polygons(inner)])
    for poly in O.polygons(inner_top):
        ring = poly.exterior
        L = ring.length
        k = 0.0
        while k < L:
            p = ring.interpolate(k)
            q = nearest_points(outer_ring, p)[0]
            dx, dy = q.x - p.x, q.y - p.y
            d = math.hypot(dx, dy) or 1
            shade = max(0.0, (dx + dy) / (d * math.sqrt(2)))      # 1 = facing south-east
            ln = rng.uniform(0.55, 1.0) if int(k / 0.11) % 2 == 0 else rng.uniform(0.3, 0.55)
            N.polyline(cv, ctx, [(p.x, p.y), (p.x + dx * ln, p.y + dy * ln)], col, 0.6 + 0.8 * shade,
                       0.55 + 0.35 * shade)
            k += 0.11 + 0.08 * (1 - shade)
    if not lowink:
        for x, y in _points_in(g, g.area * 1.2, rng):
            S.rock(cv, *ctx.P(x, y), ctx.s, rng)
        ST.ink_outline(cv, ctx, inner_top, rng, 0.9, C["ink"], 0.55, 0.012)


# ------------------------------------------------------------ wildlife (layer 03)
def draw_wildlife(cv, ctx):
    for i, w in enumerate(ctx.m.d.get("wildlife", [])):
        rng = rng_for(ctx.m.key, "life%d" % i)
        x, y = w["at"]
        rot = math.radians(w.get("rot", 0))
        if w["type"] == "heron":
            _heron(cv, ctx, x, y, rot, rng)
        elif w["type"] == "fish":
            for k in range(w.get("n", 3)):
                fx, fy = x + rng.uniform(-0.5, 0.5), y + rng.uniform(-0.35, 0.35)
                _fish(cv, ctx, fx, fy, rot + rng.uniform(-0.5, 0.5), rng.uniform(0.18, 0.3))


def _fish(cv, ctx, x, y, a, L):
    ca, sa = math.cos(a), math.sin(a)
    def P(u, v):
        return (x + u * ca - v * sa, y + u * sa + v * ca)
    body = [P(L * 0.5, 0), P(L * 0.2, L * 0.13), P(-L * 0.3, L * 0.07), P(-L * 0.45, L * 0.16), P(-L * 0.42, 0),
            P(-L * 0.45, -L * 0.16), P(-L * 0.3, -L * 0.07), P(L * 0.2, -L * 0.13)]
    _poly_pts(cv, ctx, body, fill=H("#26475a"), alpha=0.35)


def _heron(cv, ctx, x, y, a, rng):
    ca, sa = math.cos(a), math.sin(a)
    def P(u, v):
        return (x + u * ca - v * sa, y + u * sa + v * ca)
    for k in (0.12, 0.22, 0.32):                          # rings round its legs
        g = Point(*P(-0.05, 0)).buffer(k)
        N.stroke_geom(cv, ctx, g, WHITE, 0.7, 0.6 - k)
    body = O.fix(Polygon([P(0.22, 0), P(0.1, 0.1), P(-0.2, 0.09), P(-0.32, 0), P(-0.2, -0.09), P(0.1, -0.1)]))
    ST.soft_shadow(cv, ctx, body, 0.12, 0.15, 0.06, 0.35, 3)
    ST.fill(cv, ctx, body, H("#9aa3ab"))
    wing = O.fix(Polygon([P(0.12, 0.08), P(-0.28, 0.06), P(-0.34, 0.0), P(-0.28, -0.06), P(0.12, -0.08)]))
    ST.fill(cv, ctx, wing, H("#6f7880"), 0.7)
    ST.ink_outline(cv, ctx, body, rng, 0.7, C["ink"], 0.9, 0.0)
    N.polyline(cv, ctx, [P(0.2, 0), P(0.3, 0.06), P(0.38, 0.02)], C["ink"], 2.2)        # neck
    N.polyline(cv, ctx, [P(0.2, 0), P(0.3, 0.06), P(0.38, 0.02)], H("#e8ecef"), 1.3)
    _poly_pts(cv, ctx, [P(0.38, 0.035), P(0.56, 0.0), P(0.38, 0.0)], fill=H("#d9a43a"), stroke=C["ink"], lw=0.4)
    X, Y = ctx.P(*P(0.38, 0.02))
    cv.setFillColor(H("#2a2a2a"))
    cv.circle(X, Y, 0.035 * ctx.s, fill=1, stroke=0)


# ------------------------------------------------------------ layer 03 features
FEATURES = ("stone_bridge", "masonry", "ruin_shack", "statue_head", "waystone", "weir")


def _rect_grid(reg):
    c0, r0, c1, r1 = region(reg)
    return float(c0), float(r0), float(c1 + 1), float(r1 + 1)


def draw_feature(cv, ctx, f):
    rng = rng_for(ctx.m.key, "feat%s" % f["name"])
    {"stone_bridge": _bridge, "masonry": _masonry, "ruin_shack": _ruin, "statue_head": _statue,
     "waystone": _waystone, "weir": _weir}[f["type"]](cv, ctx, f, rng)


def _foam_ring(cv, ctx, geom, rng, upstream=True):
    for k in (0.06, 0.14, 0.24):
        ring = O.fix(geom.buffer(k))
        for poly in O.polygons(ring):
            pts = list(poly.exterior.coords)
            _broken_strokes(cv, ctx, pts, None, rng, FOAM, 1.2 - k * 2, 0.85 - k, -0.2 + k, 0.6)
    if upstream:     # downstream wake (east)
        minx, miny, maxx, maxy = geom.bounds
        cy = (miny + maxy) / 2
        for dy in (-0.25, 0.25):
            pts = [(maxx + 0.05 + 0.15 * k, cy + dy * (1 + 0.25 * k) + rng.uniform(-0.02, 0.02)) for k in range(7)]
            N.polyline(cv, ctx, pts, WHITE, 0.8, 0.55)


def _blocks_along(cv, ctx, a, b, thick, rng, tone=None, gap_from=None):
    """Coursed parapet blocks between grid points a and b (thickness across)."""
    L = math.hypot(b[0] - a[0], b[1] - a[1])
    if L < 0.05:
        return
    tx, ty = (b[0] - a[0]) / L, (b[1] - a[1]) / L
    nx, ny = -ty, tx
    u = 0.0
    while u < L - 0.02:
        bl = min(L - u, rng.uniform(0.32, 0.6))
        p0 = (a[0] + tx * u, a[1] + ty * u)
        q = [(p0[0] + nx * (-thick / 2), p0[1] + ny * (-thick / 2)),
             (p0[0] + tx * bl + nx * (-thick / 2), p0[1] + ty * bl + ny * (-thick / 2)),
             (p0[0] + tx * bl + nx * (thick / 2), p0[1] + ty * bl + ny * (thick / 2)),
             (p0[0] + nx * (thick / 2), p0[1] + ny * (thick / 2))]
        q = [(x + rng.uniform(-0.012, 0.012), y + rng.uniform(-0.012, 0.012)) for x, y in q]
        _poly_pts(cv, ctx, q, fill=tone or rng.choice(STONE_TONES), stroke=C["ink"], lw=0.7)
        # top highlight on the lit (north-west) half
        hl = [q[0], q[1], ((q[1][0] + q[2][0]) / 2, (q[1][1] + q[2][1]) / 2),
              ((q[0][0] + q[3][0]) / 2, (q[0][1] + q[3][1]) / 2)]
        _poly_pts(cv, ctx, hl, fill=WHITE, alpha=0.18)
        u += bl


def _bridge(cv, ctx, f, rng):
    x0, y0, x1, y1 = _rect_grid(f["rect"])
    brk = f.get("broken", "s")
    river = N.named_art(ctx.m, "river")
    # jagged broken end
    ye = y1 if brk == "s" else y0
    sgn = -1 if brk == "s" else 1                       # inward direction from the broken end
    jag = []
    n = 9
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n
        d = rng.uniform(0.0, 0.42) if 0 < i < n else rng.uniform(0.25, 0.55)
        jag.append((x, ye + sgn * d))
    if brk == "s":
        deck = Polygon([(x0, y0), (x1, y0)] + jag[::-1])
    else:
        deck = Polygon(jag + [(x1, y1), (x0, y1)])
    deck = O.fix(deck)
    land_y = y0 if brk == "s" else y1
    # cast shadow on the water and piers with cutwaters (upstream = west)
    ST.soft_shadow(cv, ctx, deck, 0.32, 0.4, 0.45, 0.5, 6)
    piers = []
    yy = ye + sgn * 0.95
    while (y0 + 0.4) < yy < (y1 - 0.4):
        if river is not None and river.contains(Point((x0 + x1) / 2, yy)):
            piers.append(yy)
        yy += sgn * 2.4
    for py in piers:
        cw = O.fix(Polygon([(x0 + 0.05, py - 0.42), (x0 - 0.62, py), (x0 + 0.05, py + 0.42)]))
        tail = O.fix(Point(x1, py).buffer(0.42, resolution=8).intersection(box(x1 - 0.05, py - 1, x1 + 1, py + 1)))
        for gpart in (cw, tail):
            _foam_ring(cv, ctx, gpart, rng, upstream=(gpart is tail))
            ST.fill(cv, ctx, gpart, STONE)
            ST.fill(cv, ctx, O.fix(gpart.intersection(box(x0 - 1, py, x1 + 1, py + 1))), ST.SHADOW, 0.25)
            ST.ink_outline(cv, ctx, gpart, rng, 1.0, C["ink"], 0.9, 0.01)
            ST.fill(cv, ctx, O.fix(gpart.difference(gpart.buffer(-0.06))), C["moss"], 0.5)
    # deck: coursed paving across the bridge, worn in the middle
    ST.fill(cv, ctx, deck, STONE)
    cv.saveState()
    cv.clipPath(N.gpath(cv, ctx, deck), stroke=0, fill=0)
    yy = y0 + rng.uniform(0, 0.3)
    row = 0
    while yy < y1:
        hh = rng.uniform(0.28, 0.38)
        xx = x0 + 0.16 - (0.25 if row % 2 else 0)
        while xx < x1 - 0.16:
            ww = rng.uniform(0.35, 0.6)
            q = [(xx + 0.02, yy + 0.02), (xx + ww - 0.02, yy + 0.02), (xx + ww - 0.02, yy + hh - 0.02),
                 (xx + 0.02, yy + hh - 0.02)]
            q = [(x + rng.uniform(-0.015, 0.015), y + rng.uniform(-0.015, 0.015)) for x, y in q]
            _poly_pts(cv, ctx, q, fill=rng.choice(STONE_TONES), stroke=C["ink_soft"], lw=0.45, salpha=0.75)
            xx += ww
        yy += hh
        row += 1
    mid = O.fix(box(x0 + 0.55, y0 - 1, x1 - 0.55, y1 + 1).buffer(0.25))
    ST.fill(cv, ctx, mid, C["dirt"], 0.3)
    ST.dashes(cv, ctx, O.fix(mid.intersection(deck)), rng, 3.0, alpha=0.4)
    for x, y in _points_in(deck, deck.area * 2.5, rng):
        if rng.random() < 0.5:
            S.tuft(cv, *ctx.P(x, y), ctx.s, rng)
        else:
            cv.setFillColor(MOSS)
            cv.setFillAlpha(0.45)
            cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.05, 0.13) * ctx.s, rng, 7, 0.3), fill=1, stroke=0)
            cv.setFillAlpha(1)
    for _ in range(3):                                   # cracks
        cx, cy = rng.uniform(x0 + 0.3, x1 - 0.3), rng.uniform(y0 + 0.3, y1 - 0.3)
        pts = [(cx, cy)]
        for _k in range(4):
            pts.append((pts[-1][0] + rng.uniform(-0.15, 0.15), pts[-1][1] + rng.uniform(0.05, 0.18)))
        N.polyline(cv, ctx, pts, C["ink"], 0.6, 0.75)
    # exposed rubble core along the broken edge with arch voussoirs
    core = O.fix(deck.intersection(LineString(jag).buffer(0.22)))
    ST.fill(cv, ctx, core, RUBBLE_CORE, 0.85)
    for (ax, ay), (bx, by) in zip(jag, jag[1:]):
        mx, my = (ax + bx) / 2, (ay + by) / 2
        N.polyline(cv, ctx, [(mx, my), (mx + rng.uniform(-0.04, 0.04), my + sgn * 0.22)], C["ink"], 0.6, 0.8)
        _pebble(cv, ctx, mx + rng.uniform(-0.05, 0.05), my + sgn * 0.12, rng.uniform(0.04, 0.07), rng,
                rng.choice(STONE_TONES), ink=0.4, hi=False)
    cv.restoreState()
    # parapets, missing near the break; wing walls flare out at the land end
    t = 0.17
    for xp in (x0 + t / 2, x1 - t / 2):
        miss = rng.uniform(0.4, 1.1)
        if brk == "s":
            a, b = (xp, y0), (xp, y1 - miss)
        else:
            a, b = (xp, y0 + miss), (xp, y1)
        _blocks_along(cv, ctx, a, b, t, rng)
        # ivy trailing over the parapet
        for _ in range(rng.randint(1, 3)):
            vy = rng.uniform(min(a[1], b[1]) + 0.3, max(a[1], b[1]) - 0.3)
            for k in range(rng.randint(4, 8)):
                lx, ly = xp + rng.uniform(-0.14, 0.14), vy + rng.uniform(-0.3, 0.3)
                cv.setFillColor(IVY if k % 2 else H("#6a9a46"))
                cv.drawPath(S._blob(cv, *ctx.P(lx, ly), rng.uniform(0.035, 0.06) * ctx.s, rng, 6, 0.25), fill=1,
                            stroke=0)
    wl = -1 if brk == "s" else 1
    for xp, dx in ((x0 + t / 2, -1), (x1 - t / 2, 1)):
        _blocks_along(cv, ctx, (xp, land_y), (xp + dx * 0.45, land_y + wl * 0.5), t, rng)
    ST.ink_outline(cv, ctx, deck, rng, 1.3, C["ink"], 0.9, 0.01)
    # a carved warden's mask on the keystone of the land arch
    kx, ky = (x0 + x1) / 2, land_y - wl * 0.18 if False else land_y + (0.2 if brk == "s" else -0.2)
    _poly_pts(cv, ctx, _stone_poly(kx, ky, 0.16, 0.12, rng, 0, 8, 0.05), fill=STONE_LIGHT, stroke=C["ink"], lw=0.7)
    for ex in (-0.05, 0.05):
        X, Y = ctx.P(kx + ex, ky - 0.02)
        cv.setFillColor(C["ink"])
        cv.circle(X, Y, 0.013 * ctx.s, fill=1, stroke=0)
    N.polyline(cv, ctx, [(kx - 0.05, ky + 0.05), (kx, ky + 0.07), (kx + 0.05, ky + 0.05)], C["ink"], 0.6)


def _masonry(cv, ctx, f, rng):
    """Fallen bridge blocks in the water under the gap, half submerged."""
    x0, y0, x1, y1 = _rect_grid(f["rect"])
    blocks = []
    for _ in range(13):
        cx, cy = rng.uniform(x0 - 0.3, x1 + 0.6), rng.uniform(y0 + 0.1, y1 - 0.1)
        w, h = rng.uniform(0.18, 0.42), rng.uniform(0.14, 0.3)
        g = rotate(box(cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2), rng.uniform(0, 180), use_radians=False)
        blocks.append((cy, g, rng.random() < 0.4))
    # a whole fallen parapet section lying askew
    blocks.append((y0 + 1.5, rotate(box(x0 + 0.2, y0 + 1.3, x0 + 1.5, y0 + 1.5), 24), False))
    for cy, g, sub in sorted(blocks, key=lambda t: t[0]):
        _foam_ring(cv, ctx, g, rng, upstream=False)
        ST.fill(cv, ctx, g, rng.choice(STONE_TONES), 0.55 if sub else 1.0)
        if sub:
            ST.fill(cv, ctx, g, C["water_deep"], 0.3)
        else:
            ST.fill(cv, ctx, O.fix(g.difference(translate(g, -0.05, -0.05))), ST.SHADOW, 0.3)
            ST.ink_outline(cv, ctx, g, rng, 0.8, C["ink"], 0.85, 0.005)
            ST.fill(cv, ctx, O.fix(g.difference(g.buffer(-0.04))), C["moss"], 0.4)


def _ruin(cv, ctx, f, rng):
    x0, y0, x1, y1 = _rect_grid(f["rect"])
    t = 0.22
    outer = box(x0, y0, x1, y1)
    # floor: worn flagstones lost under grass and fallen slates
    ST.soft_shadow(cv, ctx, outer, 0.18, 0.22, 0.3, 0.3, 4)
    ST.fill(cv, ctx, outer, H("#9d927d"))
    cv.saveState()
    cv.clipPath(N.gpath(cv, ctx, outer.buffer(-t)), stroke=0, fill=0)
    yy = y0
    row = 0
    while yy < y1:
        hh = rng.uniform(0.3, 0.42)
        xx = x0 - (0.2 if row % 2 else 0)
        while xx < x1:
            ww = rng.uniform(0.35, 0.6)
            if rng.random() < 0.8:
                q = [(xx + 0.025, yy + 0.025), (xx + ww - 0.025, yy + 0.025), (xx + ww - 0.025, yy + hh - 0.025),
                     (xx + 0.025, yy + hh - 0.025)]
                q = [(x + rng.uniform(-0.02, 0.02), y + rng.uniform(-0.02, 0.02)) for x, y in q]
                _poly_pts(cv, ctx, q, fill=rng.choice(STONE_TONES), stroke=C["ink_soft"], lw=0.45, salpha=0.7)
            xx += ww
        yy += hh
        row += 1
    for x, y in _points_in(outer, 7, rng):
        ST.fill(cv, ctx, O.fix(Point(x, y).buffer(rng.uniform(0.25, 0.5)).intersection(outer)), C["grass"], 0.75)
    for x, y in _points_in(outer, 16, rng):
        S.tuft(cv, *ctx.P(x, y), ctx.s, rng)
    # hearth in the south-east corner with ash and a hearthstone
    hx, hy = x1 - t - 0.45, y1 - t - 0.35
    _poly_pts(cv, ctx, _stone_poly(hx, hy, 0.42, 0.3, rng, 0, 9, 0.08), fill=STONE_DARK, stroke=C["ink"], lw=0.8)
    _poly_pts(cv, ctx, _stone_poly(hx, hy, 0.26, 0.18, rng, 0, 9, 0.12), fill=ASH, stroke=None)
    for _ in range(5):
        _pebble(cv, ctx, hx + rng.uniform(-0.18, 0.18), hy + rng.uniform(-0.1, 0.1), 0.035, rng, H("#2f2b27"),
                hi=False)
    # slates and a fallen roof beam
    for _ in range(22):
        cx, cy = rng.uniform(x0 + 0.3, x1 - 0.3), rng.uniform(y0 + 0.3, y1 - 0.3)
        g = rotate(box(cx - 0.09, cy - 0.06, cx + 0.09, cy + 0.06), rng.uniform(0, 180))
        ST.fill(cv, ctx, g, H("#5f6670"), 0.9)
        ST.ink_outline(cv, ctx, g, rng, 0.4, C["ink"], 0.7, 0.0)
    cv.restoreState()
    S.log(cv, *ctx.P(x0 + 0.5, y0 + 0.6), *ctx.P(x1 - 0.9, y1 - 0.5), ctx.s, rng, width=0.24)
    # broken walls: a door gap on the road side, the north-east corner fallen
    door = f.get("door", "w")
    my = (y0 + y1) / 2
    segs = [((x0, y0), (x0 + (x1 - x0) * 0.62, y0)),                # north (east part fallen)
            ((x1, y0 + (y1 - y0) * 0.45), (x1, y1)),                 # east (north part fallen)
            ((x0, y1), (x1, y1))]                                    # south
    if door == "w":
        segs += [((x0, y0), (x0, my - 0.45)), ((x0, my + 0.45), (x0, y1))]
    for a, b in segs:
        a2 = (a[0] + (t / 2 if a[0] == x0 and b[0] == x0 else -t / 2 if a[0] == x1 and b[0] == x1 else 0),
              a[1] + (t / 2 if a[1] == y0 and b[1] == y0 else -t / 2 if a[1] == y1 and b[1] == y1 else 0))
        b2 = (b[0] + (a2[0] - a[0]), b[1] + (a2[1] - a[1]))
        g = LineString([a2, b2]).buffer(t / 2, cap_style=2)
        ST.soft_shadow(cv, ctx, g, 0.12, 0.16, 0.2, 0.4, 4)
        _blocks_along(cv, ctx, a2, b2, t, rng)
    # collapsed corner: tumbled blocks spilling outward
    for _ in range(16):
        cx, cy = x1 - rng.uniform(-0.4, 1.4), y0 + rng.uniform(-0.4, 1.2)
        g = rotate(box(cx - 0.1, cy - 0.07, cx + 0.1, cy + 0.07), rng.uniform(0, 180))
        ST.soft_shadow(cv, ctx, g, 0.05, 0.06, 0.06, 0.35, 2)
        ST.fill(cv, ctx, g, rng.choice(STONE_TONES))
        ST.ink_outline(cv, ctx, g, rng, 0.6, C["ink"], 0.85, 0.0)
    if not f.get("barrier", True):      # no toll barrier (sea chapel, #914)
        return
    # the broken toll barrier: a post by the road and its pole in the grass
    px, py = x0 - 0.12, y0 - 0.2
    X, Y = ctx.P(px, py)
    cv.setFillColor(WOOD_DARK)
    cv.setStrokeColor(C["ink"])
    cv.setLineWidth(0.7)
    cv.circle(X, Y, 0.07 * ctx.s, fill=1, stroke=1)
    a = ctx.P(px + 0.25, py - 0.35)
    b = ctx.P(px + 2.1, py - 0.62)
    cv.setLineCap(1)
    cv.setStrokeColor(C["ink"])
    cv.setLineWidth(4.6)
    cv.line(*a, *b)
    for k in range(6):
        u0, u1 = k / 6.0, (k + 1) / 6.0
        cv.setStrokeColor(H("#c0392b") if k % 2 == 0 else H("#f2ead8"))
        cv.setLineWidth(3.0)
        cv.line(a[0] + (b[0] - a[0]) * u0, a[1] + (b[1] - a[1]) * u0, a[0] + (b[0] - a[0]) * u1,
                a[1] + (b[1] - a[1]) * u1)


def _statue(cv, ctx, f, rng):
    """A colossal helmeted stone head lying on its side in the channel."""
    cx, cy = f["center"]
    ang = -18
    head = rotate(Point(cx, cy).buffer(1.0, resolution=16), 0)
    head = O.fix(rotate(Polygon([(cx + 0.95 * math.cos(a) * (1.0 if math.cos(a) > 0 else 0.92),
                                  cy + 0.62 * math.sin(a)) for a in [i * math.pi / 18 for i in range(36)]]),
                        ang, origin=(cx, cy)))
    _foam_ring(cv, ctx, head, rng)
    ST.fill(cv, ctx, translate(head, 0.12, 0.16), H("#24485c"), 0.35)          # shadow in the water
    ST.fill(cv, ctx, head, H("#b3ab9b"))
    ST.fill(cv, ctx, O.fix(head.difference(translate(head, -0.12, -0.12))), ST.SHADOW, 0.3)
    ST.fill(cv, ctx, O.fix(head.intersection(translate(head.buffer(-0.25), -0.1, -0.1))), STONE_LIGHT, 0.5)

    def R(u, v):        # head-local (u along the face axis, v across) -> grid
        a = math.radians(ang)
        return (cx + u * math.cos(a) - v * math.sin(a), cy + u * math.sin(a) + v * math.cos(a))
    # helmet crest ridge and cheek guard
    N.polyline(cv, ctx, [R(-0.85, -0.05), R(-0.3, -0.12), R(0.2, -0.1), R(0.55, -0.02)], C["ink"], 1.2, 0.85)
    N.polyline(cv, ctx, [R(-0.2, 0.55), R(0.05, 0.2), R(0.35, 0.05)], C["ink"], 0.9, 0.8)
    # the face, looking up out of the water
    face = O.fix(Point(*R(0.62, 0.22)).buffer(0.36).intersection(head))
    ST.fill(cv, ctx, face, STONE_LIGHT, 0.45)
    for v in (0.1, 0.36):                                 # deep-cut eye sockets
        g = Point(*R(0.56, v)).buffer(0.1)
        ST.fill(cv, ctx, g, H("#2e2a26"), 0.9)
        ST.fill(cv, ctx, Point(*R(0.58, v - 0.02)).buffer(0.035), STONE, 0.9)
    for k in range(5):                                    # ridged helmet plates
        u = -0.75 + k * 0.22
        N.polyline(cv, ctx, [R(u, -0.5), R(u + 0.06, -0.15), R(u + 0.08, 0.2)], C["ink"], 0.7, 0.6)
    N.polyline(cv, ctx, [R(0.5, 0.0), R(0.6, 0.2), R(0.5, 0.45)], C["ink"], 1.0, 0.85)     # brow
    N.polyline(cv, ctx, [R(0.62, 0.23), R(0.8, 0.25), R(0.74, 0.32)], C["ink"], 0.9, 0.85)  # nose
    N.polyline(cv, ctx, [R(0.83, 0.12), R(0.86, 0.24), R(0.83, 0.36)], C["ink"], 0.8, 0.8)  # lips
    for _ in range(4):                                   # cracks
        u, v = rng.uniform(-0.6, 0.3), rng.uniform(-0.4, 0.4)
        pts = [R(u, v)]
        for _k in range(3):
            u += rng.uniform(0.05, 0.15)
            v += rng.uniform(-0.1, 0.1)
            pts.append(R(u, v))
        N.polyline(cv, ctx, pts, C["ink"], 0.55, 0.7)
    ST.fill(cv, ctx, O.fix(head.difference(head.buffer(-0.12))), C["moss"], 0.55)    # algae at the waterline
    ST.ink_outline(cv, ctx, head, rng, 1.4, C["ink"], 0.95, 0.012)
    # the broken spear shaft beside it
    a, b = R(-0.4, 0.95), R(1.3, 1.25)
    g = LineString([a, b]).buffer(0.08, cap_style=2)
    _foam_ring(cv, ctx, g, rng, upstream=False)
    ST.fill(cv, ctx, g, H("#a9a190"), 0.85)
    ST.ink_outline(cv, ctx, g, rng, 0.8, C["ink"], 0.85, 0.0)


def _waystone(cv, ctx, f, rng):
    cx, cy = f["center"]
    st = O.fix(Polygon(_stone_poly(cx, cy, 0.3, 0.22, rng, 0.3, 6, 0.12)))
    for x, y in _points_in(Point(cx, cy).buffer(0.48), 30, rng):        # pebble ring
        if Point(x, y).distance(Point(cx, cy)) > 0.36:
            _pebble(cv, ctx, x, y, rng.uniform(0.03, 0.05), rng, rng.choice(STONE_TONES), ink=0.3, hi=False)
    ST.soft_shadow(cv, ctx, st, 0.55, 0.7, 0.35, 0.5, 6)                  # tall stone, long shadow
    ST.fill(cv, ctx, st, H("#a8a294"))
    ST.fill(cv, ctx, O.fix(st.difference(translate(st, -0.07, -0.07))), ST.SHADOW, 0.35)
    ST.fill(cv, ctx, O.fix(st.intersection(translate(st.buffer(-0.08), -0.05, -0.05))), STONE_LIGHT, 0.5)
    for _ in range(5):                                   # lichen
        x, y = rng.uniform(cx - 0.18, cx + 0.18), rng.uniform(cy - 0.12, cy + 0.12)
        cv.setFillColor(H("#b8b25a"))
        cv.setFillAlpha(0.6)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), 0.03 * ctx.s, rng, 6, 0.3), fill=1, stroke=0)
        cv.setFillAlpha(1)
    for k in range(5):                                   # carved runes
        x = cx - 0.15 + k * 0.075
        y = cy - 0.02
        a = (x, y - 0.06)
        b = (x + rng.choice((-0.02, 0.02)), y + 0.06)
        N.polyline(cv, ctx, [a, b], C["ink"], 0.6, 0.85)
        N.polyline(cv, ctx, [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2), ((a[0] + b[0]) / 2 + 0.03, a[1] + 0.02)],
                   C["ink"], 0.5, 0.85)
    ST.ink_outline(cv, ctx, st, rng, 1.2, C["ink"], 0.95, 0.008)
    # offerings at its foot: candle stubs, a flower garland and coins
    for k, dx in enumerate((-0.18, 0.0, 0.17)):
        x, y = cx + dx, cy + 0.33 + (0.04 if k == 1 else 0)
        ST.glow(cv, ctx, x, y, 0.22, alpha=0.25, steps=4)
        X, Y = ctx.P(x, y)
        cv.setFillColor(H("#f2ead8"))
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(0.4)
        cv.circle(X, Y, 0.035 * ctx.s, fill=1, stroke=1)
        cv.setFillColor(H("#f0a43a"))
        cv.circle(X, Y, 0.015 * ctx.s, fill=1, stroke=0)
    for k in range(14):
        a = 2 * math.pi * k / 14
        X, Y = ctx.P(cx - 0.42 + 0.12 * math.cos(a), cy + 0.12 + 0.08 * math.sin(a))
        cv.setFillColor(H("#5f8f42") if k % 2 else rng.choice([H("#e8d36b"), H("#b98ac9"), WHITE]))
        cv.circle(X, Y, 0.024 * ctx.s, fill=1, stroke=0)
    for _ in range(3):
        X, Y = ctx.P(cx + rng.uniform(0.25, 0.4), cy + rng.uniform(0.0, 0.2))
        cv.setFillColor(H("#c9a646"))
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(0.3)
        cv.circle(X, Y, 0.02 * ctx.s, fill=1, stroke=1)


def _weir(cv, ctx, f, rng):
    pts = O.densify([tuple(p) for p in f["line"]], 0.22, False)
    for i, (x, y) in enumerate(pts):
        if rng.random() < 0.18:                          # gaps where stakes have rotted away
            continue
        N.polyline(cv, ctx, [(x - 0.12, y - 0.04), (x - 0.22, y - 0.08)], FOAM, 0.9, 0.8)   # upstream foam
        N.polyline(cv, ctx, [(x - 0.12, y + 0.04), (x - 0.22, y + 0.08)], FOAM, 0.9, 0.8)
        X, Y = ctx.P(x, y)
        cv.setFillColor(WOOD_DARK)
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(0.6)
        cv.circle(X, Y, rng.uniform(0.045, 0.065) * ctx.s, fill=1, stroke=1)
        if i + 1 < len(pts) and rng.random() < 0.55:      # wattle between stakes
            nx_, ny_ = pts[i + 1]
            mid = ((x + nx_) / 2 + 0.03, (y + ny_) / 2)
            N.polyline(cv, ctx, [(x, y), mid, (nx_, ny_)], WOOD, 1.4, 0.9)
    for x, y in pts[::3]:                                # ripples downstream
        N.polyline(cv, ctx, [(x + 0.15, y - 0.1), (x + 0.3, y), (x + 0.15, y + 0.1)], WHITE, 0.6, 0.5)


def draw_current(cv, ctx):
    """Flow arrows along the deep channel (layer 03)."""
    for a, b in ctx.m.d.get("current", []):
        (ax, ay), (bx, by) = a, b
        mx, my = (ax + bx) / 2, (ay + by) / 2
        L = math.hypot(bx - ax, by - ay)
        nx, ny = -(by - ay) / L, (bx - ax) / L
        c = (mx + nx * 0.25, my + ny * 0.25)
        pts = [((1 - t) ** 2 * ax + 2 * (1 - t) * t * c[0] + t * t * bx,
                (1 - t) ** 2 * ay + 2 * (1 - t) * t * c[1] + t * t * by) for t in [k / 16 for k in range(17)]]
        N.polyline(cv, ctx, pts, WHITE, 4.2, 0.55)
        N.polyline(cv, ctx, pts, C["water_line"], 1.8, 0.9)
        dx, dy = pts[-1][0] - pts[-3][0], pts[-1][1] - pts[-3][1]
        d = math.hypot(dx, dy) or 1
        ux, uy = dx / d, dy / d
        tip = pts[-1]
        head = [tip, (tip[0] - ux * 0.38 + uy * 0.17, tip[1] - uy * 0.38 - ux * 0.17),
                (tip[0] - ux * 0.28, tip[1] - uy * 0.28),
                (tip[0] - ux * 0.38 - uy * 0.17, tip[1] - uy * 0.38 + ux * 0.17)]
        _poly_pts(cv, ctx, head, fill=C["water_line"], stroke=WHITE, lw=0.9, salpha=0.7)


def draw_rules_marks(cv, ctx):
    """Difficult-terrain corner marks on layer 21 (maps with rules_overlay)."""
    for (c, r) in sorted(ctx.m.difficult()):
        S.difficult_mark(cv, *ctx.P(c + 0.04, r + 0.04), ctx.s)


# ------------------------------------------------------------ layer 06 / 07
def draw_elevation(cv, ctx, arrow):
    from maplib.text import FONT_B, halo_text
    m = ctx.m
    for kind, g, spec, idx in N.art(m):
        r = spec.get("render")
        if r == "channel":
            N.stroke_geom(cv, ctx, g, C["water_line"], 1.6, 0.95, dash=(8, 4))
        elif r == "river":
            N.stroke_geom(cv, ctx, g, C["bank_line"], 1.4, 0.9)
            ring = [p.exterior for p in O.polygons(g)]
            for rg in ring:
                L = rg.length
                k = 1.0
                while k < L:
                    p = rg.interpolate(k)
                    q = rg.interpolate(k + 0.05)
                    k += 3.0
                    if not (0.5 < p.x < 45.5 and 0.5 < p.y < 33.5):
                        continue
                    tx, ty = q.x - p.x, q.y - p.y
                    t = math.hypot(tx, ty) or 1
                    nx, ny = ty / t, -tx / t
                    if not g.contains(Point(p.x + nx * 0.1, p.y + ny * 0.1)):
                        nx, ny = -nx, -ny
                    arrow(cv, ctx, p.x - nx * 0.5, p.y - ny * 0.5, p.x + nx * 0.45, p.y + ny * 0.45)
    for sd in m.d.get("soundings", []):
        x, y = ctx.P(*sd["at"])
        halo_text(cv, x, y - 4, sd["text"], size=11, font=FONT_B, align="center", color=C["dm_blue"])


def draw_fog(cv, ctx):
    """Soft fog banks over the water (layer 07)."""
    m = ctx.m
    rng = rng_for(m.key, "fog")
    import landscapes
    river = landscapes.fog_area(m)               # `fog: true` is the area named river, a list names other areas
    if river is None:
        return
    area = O.fix(river.buffer(1.2))
    for x, y in _points_in(area, area.area * 0.6, rng):
        ST.glow(cv, ctx, x, y, rng.uniform(0.8, 2.0), color=WHITE, alpha=0.22, steps=4, squash=0.55)


# ------------------------------------------------------------ layers 04 / 05 printed pieces
def _piece_rect(p):
    c0, r0 = cell("%s%d" % (p["col"], int(p["row"])))
    w, h = (p["h"], p["w"]) if p.get("rot", 0) == 90 else (p["w"], p["h"])
    return c0, r0, c0 + w, r0 + h


def draw_piece_footprints(cv, ctx):
    from maplib.text import halo_text
    for p in ctx.m.d.get("pieces", []):
        c0, r0, c1, r1 = _piece_rect(p)
        x0, y1 = ctx.P(c0, r0)
        x1, y0 = ctx.P(c1, r1)
        cv.saveState()
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(1.4)
        cv.setDash(7, 4)
        cv.rect(x0, y0, x1 - x0, y1 - y0, fill=0, stroke=1)
        cv.setDash()
        q = 0.18 * ctx.s
        for cx, cy, dx, dy in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
            cv.setLineWidth(2.6)
            cv.line(cx, cy, cx + dx * q, cy)
            cv.line(cx, cy, cx, cy + dy * q)
        cv.restoreState()
        if p.get("tag", "optional"):
            halo_text(cv, (x0 + x1) / 2, (y0 + y1) / 2 - 4, p.get("tag", "optional"), size=10, align="center", angle=90)


def draw_piece_tops(cv, ctx):
    import chasm
    import structures
    for p in ctx.m.d.get("pieces", []):
        if chasm.draw_piece_top(cv, ctx, p):
            continue
        c0, r0, c1, r1 = _piece_rect(p)
        x0, y1 = ctx.P(c0, r0)
        x1, y0 = ctx.P(c1, r1)
        structures._deck(cv, x0 + 2, y0 - 6, x1 - 2, y1 + 6, ctx.s, rng_for(ctx.m.key, "piece%s" % p["key"]))
