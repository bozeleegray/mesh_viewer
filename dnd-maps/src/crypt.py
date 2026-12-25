"""Barrow and crypt art (#45). Terrain renders: `mound` (a turfed barrow with a
kerb of stones), `carved_band` (an interlace strip that divides two scenes on
one sheet), `crypt_rock` (packed earth and stone round the rooms) and
`crypt_floor` (flagged floors with dressed walls; all such areas draw as one
complex). Layer 03 features: `barrow_door`, `standing_stone`, `sarcophagus`,
`pillar`, `sealed_door`, `dais`, `cave_in`, `crypt_steps`, `floor_spiral`.

All geometry is in continuous grid units (x east, y south); `ctx.P` maps to
PDF points."""
import math

from reportlab.lib.colors import Color, HexColor
from reportlab.pdfgen.canvas import FILL_EVEN_ODD
from shapely.affinity import rotate, translate
from shapely.geometry import LineString, Point, Polygon, box

import natural as N
import wild as W
from maplib import organic as O
from maplib import style as ST
from maplib import symbols as S
from maplib.grid import cell, region, rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
EARTH, EARTH_DARK, EARTH_LIGHT = H("#6b5c4c"), H("#463a30"), H("#84735f")
WALL = [H("#8d867a"), H("#9b9386"), H("#7f786d"), H("#a49c8e")]
FLAG = [H("#b3ab9c"), H("#aaa293"), H("#bcb4a5"), H("#a39b8d"), H("#b7ad9a")]
STONE, STONE_LIGHT, STONE_DARK = H("#a8a294"), H("#cbc5b7"), H("#7b7569")
LICHEN = [H("#b8b25a"), H("#cfc98c"), H("#8f9a5b")]
MOSS = H("#6f8a45")
BONE = H("#efe7d2")
GOLD, GOLD_DARK = H("#d9ae45"), H("#9a7426")
BRONZE = H("#a9793e")
IRON = H("#6f747a")
WAX = H("#9c2f2a")
BLACK = H("#17120e")
WALL_T = 0.3             # drawn thickness of a dressed wall, squares

RENDERS = ("mound", "carved_band", "crypt_rock", "crypt_floor")
FEATURES = ("barrow_door", "standing_stone", "sarcophagus", "pillar", "sealed_door", "dais", "cave_in",
            "crypt_steps", "floor_spiral")


# ------------------------------------------------------------ helpers
def _rect(f):
    c0, r0, c1, r1 = region(f["rect"] if "rect" in f else f["cells"][0])
    return float(c0), float(r0), float(c1 + 1), float(r1 + 1)


def _clip(cv, ctx, g):
    cv.clipPath(N.gpath(cv, ctx, g), stroke=0, fill=0, fillMode=FILL_EVEN_ODD)


def _dot(cv, ctx, x, y, r, fill, lw=0.0, alpha=1.0):
    g = Point(x, y).buffer(r, resolution=10)
    ST.fill(cv, ctx, g, fill, alpha)
    if lw:
        N.stroke_geom(cv, ctx, g, C["ink"], lw)


def _slab(cv, ctx, g, fill, rng, lw=1.1, shadow=0.0, bevel=0.07):
    """A dressed stone: cast shadow, lit north-west and shaded south-east edge."""
    if shadow:
        ST.soft_shadow(cv, ctx, g, shadow, shadow * 1.25, 0.2, 0.45, 5)
    ST.fill(cv, ctx, g, fill)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, bevel, bevel))), WHITE, 0.28)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, -bevel, -bevel))), ST.SHADOW, 0.3)
    ST.ink_outline(cv, ctx, g, rng, lw, C["ink"], 0.95, 0.008)


def _spiral(cx, cy, R, turns, a0, sgn=1, n=60, r0=0.0):
    out = []
    for i in range(n + 1):
        t = i / n
        a = a0 + sgn * 2 * math.pi * turns * t
        r = r0 + (R - r0) * t
        out.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return out


def _lichen(cv, ctx, g, rng, n):
    for x, y in W._points_in(g, n, rng):
        cv.saveState()
        cv.setFillColor(rng.choice(LICHEN))
        cv.setFillAlpha(0.6)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.02, 0.05) * ctx.s, rng, 7, 0.35), fill=1, stroke=0)
        cv.restoreState()


def _skull(cv, ctx, x, y, r, a=0.0):
    ca, sa = math.cos(a), math.sin(a)
    _dot(cv, ctx, x, y, r, BONE, 0.6)
    jaw = Polygon([(x + u * ca - v * sa, y + u * sa + v * ca)
                   for u, v in ((-0.55 * r, 0.7 * r), (0.55 * r, 0.7 * r), (0.45 * r, 1.4 * r), (-0.45 * r, 1.4 * r))])
    ST.fill(cv, ctx, jaw, BONE)
    N.stroke_geom(cv, ctx, jaw, C["ink"], 0.5)
    for u in (-0.4, 0.4):
        _dot(cv, ctx, x + u * r * ca - 0.25 * r * sa, y + u * r * sa + 0.25 * r * ca, 0.24 * r, BLACK)


def _bone(cv, ctx, x, y, L, a):
    dx, dy = L / 2 * math.cos(a), L / 2 * math.sin(a)
    N.polyline(cv, ctx, [(x - dx, y - dy), (x + dx, y + dy)], C["ink"], 3.0)
    N.polyline(cv, ctx, [(x - dx, y - dy), (x + dx, y + dy)], BONE, 1.8)


# ------------------------------------------------------------ terrain
def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    rng = rng_for(ctx.m.key, "crypt%d" % idx)
    {"mound": _mound, "carved_band": _band, "crypt_rock": _rock,
     "crypt_floor": _floor}[spec["render"]](cv, ctx, g, spec, rng, lowink)


def _mound(cv, ctx, g, spec, rng, lowink):
    """Turfed barrow, lit from the north-west, with a kerb of boulders at its
    foot. `gap: [x, y, r]` leaves the kerb open at the doorway."""
    gx, gy, gr = spec.get("gap", [-99, -99, 0])
    ring = O.polygons(g)[0].exterior
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.0)
    else:
        ST.fill(cv, ctx, g, H("#93b955"))
        ST.edge_wash(cv, ctx, g, C["grass_dark"], 0.9, 0.5, 6)
        n = 9
        for k in range(1, n):                       # the crown rises toward the light
            b = g.buffer(-0.42 * k)
            if b.is_empty:
                break
            ST.fill(cv, ctx, translate(b, -0.05 * k, -0.06 * k), H("#dcec9c"), 0.085)
        for d, a in ((0.5, 0.14), (1.0, 0.13), (1.7, 0.12)):
            ST.fill(cv, ctx, O.fix(g.difference(translate(g, -d, -d * 1.1))), H("#2f4a22"), a)
        for d, every in ((-0.7, 0.34), (-1.5, 0.42), (-2.4, 0.55)):    # turf terraces
            b = g.buffer(d)
            if not b.is_empty:
                ST.grass_blades(cv, ctx, b, rng, outward=True, every=every, alpha=0.6)
        for x, y in W._points_in(g.buffer(-0.5), 46, rng):
            S.tuft(cv, *ctx.P(x, y), ctx.s, rng)
    k = 0.0
    while k < ring.length:
        p = ring.interpolate(k)
        q = ring.interpolate((k + 0.05) % ring.length)
        r = rng.uniform(0.2, 0.3)
        k += r * 2.05
        if math.hypot(p.x - gx, p.y - gy) < gr:
            continue
        st = O.fix(Polygon(W._stone_poly(p.x, p.y, r, r * 0.68, rng, math.atan2(q.y - p.y, q.x - p.x), 8, 0.1)))
        if lowink:
            ST.fill(cv, ctx, st, C["paper"])
            N.stroke_geom(cv, ctx, st, C["lowink_line"], 0.8)
            continue
        _slab(cv, ctx, st, rng.choice([STONE, H("#b3ad9f"), H("#9a9486")]), rng, 0.9, 0.09, 0.05)
        _lichen(cv, ctx, st, rng, 2)


def _band(cv, ctx, g, spec, rng, lowink):
    """Two-strand interlace carved on a strip of stone, one square wide."""
    c0, r0, c1, r1 = region(spec["rect"])
    x0, x1 = float(c0), float(c1 + 1)
    y0, y1 = r0 - 0.5, r1 + 1.5
    strip = box(x0, y0, x1, y1)
    ink = C["lowink_line"] if lowink else C["ink"]
    if lowink:
        ST.fill(cv, ctx, strip, C["paper"])
    else:
        ST.fill(cv, ctx, strip, H("#8b8478"))
        ST.edge_wash(cv, ctx, strip, EARTH_DARK, 0.3, 0.5, 5)
        for y in range(int(r0), int(r1) + 2, 4):        # joints between the carved slabs
            N.polyline(cv, ctx, [(x0, y), (x1, y)], C["ink"], 1.2, 0.7)
    for x in (x0 + 0.08, x1 - 0.08):
        N.polyline(cv, ctx, [(x, y0), (x, y1)], ink, 1.4)
    for x in (x0, x1):
        N.polyline(cv, ctx, [(x, y0), (x, y1)], ink, 2.4)
    xm = (x0 + x1) / 2

    def strand(y, sgn):
        """The half wave of one strand that is centred on the crossing at y."""
        return [(xm + sgn * 0.25 * math.sin(math.pi * u), y + u) for u in [i / 12 - 0.5 for i in range(13)]]

    def lay(pts):
        cv.saveState()
        cv.setLineCap(0)
        for col, w in ((ink, 0.19), (C["paper"] if lowink else H("#d3cbb9"), 0.145)):
            cv.setStrokeColor(col)
            cv.setLineWidth(w * ctx.s)
            p = cv.beginPath()
            p.moveTo(*ctx.P(*pts[0]))
            for q in pts[1:]:
                p.lineTo(*ctx.P(*q))
            cv.drawPath(p, stroke=1, fill=0)
        cv.restoreState()

    for i in range(int(y1 - y0) + 1):
        y = y0 + i
        sgn = 1 if i % 2 else -1                         # each strand weaves over, then under
        lay(strand(y, sgn if i % 2 else -sgn))
        lay(strand(y, -sgn if i % 2 else sgn))
        for dx in (-0.33, 0.33):                         # drilled dots in the spandrels
            _dot(cv, ctx, xm + dx, y, 0.045, ink)


def complex_geom(m):
    """Union of the squares of every `crypt_floor` area: sharp-cornered."""
    if getattr(m, "_crypt", None) is None:
        cells = set()
        for _, cs, sp in m.areas:
            if sp.get("render") == "crypt_floor":
                cells |= cs
        m._crypt = O.union([box(c, r, c + 1, r + 1) for c, r in sorted(cells)]).simplify(0.001)
    return m._crypt


def _rock(cv, ctx, g, spec, rng, lowink):
    if lowink:
        from layers import _hatch
        solid = O.fix(g.difference(complex_geom(ctx.m).buffer(WALL_T, join_style=2)))
        _hatch(cv, ctx, N.gpath(cv, ctx, solid), "diag", C["lowink_hatch"], lw=0.5, spacing=0.3)
        return
    ST.fill(cv, ctx, g, EARTH)
    nz = O.Noise2D(rng_for(ctx.m.key, "earthnz"), 4.0, 3)
    cv.saveState()
    _clip(cv, ctx, g)
    for x, y in W._points_in(g, g.area * 1.6, rng):
        v = nz(x, y)
        col, a = (EARTH_LIGHT, 0.22) if v > 0.55 else (EARTH_DARK, 0.2) if v < 0.45 else (None, 0)
        if col is None:
            continue
        cv.setFillColor(col)
        cv.setFillAlpha(a)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.4, 1.1) * ctx.s, rng, 9, 0.35), fill=1, stroke=0)
    cv.restoreState()
    clear = O.fix(g.difference(complex_geom(ctx.m).buffer(0.55)))
    ST.dashes(cv, ctx, clear, rng, 1.6, EARTH_DARK, 0.6, 0.8, 0.18)
    for x, y in W._points_in(clear, g.area * 0.42, rng):       # stones in the packed earth
        r = rng.choice((0.06, 0.09, 0.13, 0.2))
        W._pebble(cv, ctx, x, y, r, rng, rng.choice([EARTH_LIGHT, H("#7d7060"), H("#93836d")]), 0.6, False)
    # old roots, reaching down from the turf along the top edge
    x0, y0, x1, _ = g.bounds
    x = x0 + 0.8
    while x < x1 - 0.5:
        a, px, py = math.pi / 2 + rng.uniform(-0.5, 0.5), x, 0.0
        pts = [(px, py)]
        for _k in range(rng.randint(4, 9)):
            a += rng.uniform(-0.45, 0.45)
            px, py = px + 0.3 * math.cos(a), py + 0.3 * abs(math.sin(a))
            if not clear.contains(Point(px, py)):
                break
            pts.append((px, py))
        for i in range(len(pts) - 1):
            w = 3.4 * (1 - i / len(pts)) + 0.6
            N.polyline(cv, ctx, pts[i:i + 2], C["ink"], w + 1.2, 0.8)
            N.polyline(cv, ctx, pts[i:i + 2], H("#8b6f4e"), w)
        x += rng.uniform(0.9, 2.6)


def _flags(cv, ctx, g, rng):
    """Irregular flagstones in courses half a square to a square deep."""
    minx, miny, maxx, maxy = g.bounds
    grout = H("#6d655a")
    ST.fill(cv, ctx, g, grout)
    cv.saveState()
    _clip(cv, ctx, g)
    y = miny
    while y < maxy:
        h = rng.choice((0.5, 0.62, 0.75))
        x = minx - rng.uniform(0, 0.8)
        while x < maxx:
            w = rng.uniform(0.55, 1.15)
            b = box(x, y, x + w, y + h)
            if g.intersects(b):
                j = 0.022
                q = [(x + j, y + j), (x + w - j, y + j), (x + w - j, y + h - j), (x + j, y + h - j)]
                q = [(a + rng.uniform(-0.02, 0.02), c + rng.uniform(-0.02, 0.02)) for a, c in q]
                W._poly_pts(cv, ctx, q, fill=rng.choice(FLAG), stroke=C["ink"], lw=0.5, salpha=0.6)
                N.polyline(cv, ctx, [(q[3][0] + 0.03, q[3][1] - 0.03), (q[0][0] + 0.03, q[0][1] + 0.03),
                                     (q[1][0] - 0.03, q[1][1] + 0.03)], WHITE, 0.9, 0.3)
                roll = rng.random()
                if roll < 0.12:                         # cracked slab
                    ST.ink_line(cv, ctx, ST.wobble([(x + w * rng.uniform(0.2, 0.8), y + j),
                                                    (x + w * rng.uniform(0.2, 0.8), y + h - j)], rng, 0.05),
                                0.6, C["ink"], 0.6)
                elif roll < 0.2:                        # damp or moss
                    cv.saveState()
                    cv.setFillColor(rng.choice([MOSS, STONE_DARK]))
                    cv.setFillAlpha(0.22)
                    cv.drawPath(S._blob(cv, *ctx.P(x + w / 2, y + h / 2), 0.3 * ctx.s, rng, 9, 0.4), fill=1, stroke=0)
                    cv.restoreState()
            x += w
        y += h
    cv.restoreState()


def _floor(cv, ctx, g, spec, rng, lowink):
    """Every `crypt_floor` area at once, drawn at the first of them."""
    first = next(sp for _, _, sp in ctx.m.areas if sp.get("render") == "crypt_floor")
    if spec is not first:
        return
    g = complex_geom(ctx.m)
    frame = box(-1, -1, ctx.sheet.cols, ctx.sheet.rows)
    wall = O.fix(g.buffer(WALL_T, join_style=2).difference(g).intersection(frame))
    if lowink:
        ST.fill(cv, ctx, wall, C["paper"])
        N.stroke_geom(cv, ctx, g.buffer(WALL_T, join_style=2), C["lowink_line"], 0.8)
        N.stroke_geom(cv, ctx, g, C["ink"], 1.8)
        return
    _flags(cv, ctx, g, rng)
    ST.edge_wash(cv, ctx, g, H("#4b4238"), 0.5, 0.45, 5)
    for d, a in ((0.34, 0.13), (0.24, 0.14), (0.14, 0.16)):       # shade under the north and west walls
        ST.fill(cv, ctx, O.fix(g.difference(translate(g, d, d * 1.15))), ST.SHADOW, a)
    ST.soft_shadow(cv, ctx, O.fix(g.buffer(WALL_T, join_style=2)).exterior.buffer(0.12), 0, 0, 0.3, 0.4, 4)
    ST.fill(cv, ctx, wall, STONE_DARK)
    for poly in O.polygons(g):
        for ring in [poly.exterior] + list(poly.interiors):
            pts = list(ring.coords)[:-1]
            n = len(pts)
            for i in range(n):
                a, b = pts[i], pts[(i + 1) % n]
                L = math.hypot(b[0] - a[0], b[1] - a[1])
                tx, ty = (b[0] - a[0]) / L, (b[1] - a[1]) / L
                nx, ny = -ty, tx
                if poly.contains(Point((a[0] + b[0]) / 2 + nx * 0.05, (a[1] + b[1]) / 2 + ny * 0.05)):
                    nx, ny = -nx, -ny
                if a[0] == b[0] == ctx.sheet.cols:          # the way in, at the edge of the sheet
                    continue
                # at a convex corner of the room the course runs on to fill the corner
                past = [Point(a[0] - tx * 0.05 + k * nx * 0.05, a[1] - ty * 0.05 + k * ny * 0.05) for k in (1, -1)]
                e = 0.0 if any(poly.contains(q) for q in past) else WALL_T
                h = WALL_T / 2
                W._blocks_along(cv, ctx, (a[0] - tx * e + nx * h, a[1] - ty * e + ny * h),
                                (b[0] + nx * h, b[1] + ny * h), WALL_T, rng)
    ST.fill(cv, ctx, wall, H("#4a4034"), 0.22)                    # ties the courses together
    N.stroke_geom(cv, ctx, g, C["ink"], 2.2)
    N.stroke_geom(cv, ctx, g.buffer(WALL_T, join_style=2), C["ink"], 1.2, 0.85)


# ------------------------------------------------------------ layer 03 features
def draw_feature(cv, ctx, f):
    rng = rng_for(ctx.m.key, "crypt%s" % f["name"])
    {"barrow_door": _barrow_door, "standing_stone": _standing, "sarcophagus": _sarcophagus, "pillar": _pillar,
     "sealed_door": _sealed_door, "dais": _dais, "cave_in": _cave_in, "crypt_steps": _steps,
     "floor_spiral": _floor_spiral}[f["type"]](cv, ctx, f, rng)


def _barrow_door(cv, ctx, f, rng):
    """Stone-lined cutting into the mound, facing east: two side walls, a
    capstone over the dark way down, and two portal stones."""
    x0, y0, x1, y1 = _rect(f)
    a, b = y0 + 1, y1 - 1                              # the passage between the side walls
    cut = box(x0 + 0.2, a, x1 + 0.15, b)
    bare = O.poly_outline(O.blob_points((x0 + 0.85, (a + b) / 2), (1.05, 1.75), rng, 12, 0.06))
    ST.fill(cv, ctx, bare, H("#5f7a38"), 0.6)          # turf cut back round the stones
    ST.fill(cv, ctx, O.fix(bare.buffer(-0.12)), EARTH_DARK, 0.55)
    _flags(cv, ctx, cut, rng)
    n = 9                                              # darkness thickens toward the capstone
    for k in range(n):
        ST.fill(cv, ctx, box(x0 + 0.2, a, x0 + 0.85 + (x1 - x0 - 1.0) * (1 - k / n), b), BLACK, 0.2)
    for y, sgn in ((a, -1), (b, 1)):
        W._blocks_along(cv, ctx, (x0 + 0.2, y + sgn * 0.17), (x1 - 0.1, y + sgn * 0.17), 0.34, rng)
        ST.grass_blades(cv, ctx, box(x0, y + sgn * 0.36 - 0.02, x1 - 0.2, y + sgn * 0.36 + 0.02), rng, True, 0.2)
    cap = O.fix(Polygon(W._stone_poly(x0 + 0.5, (a + b) / 2, 0.52, 1.5, rng, 0.0, 12, 0.05)))
    _slab(cv, ctx, cap, H("#b1ab9d"), rng, 1.5, 0.16, 0.09)
    _lichen(cv, ctx, cap, rng, 16)
    for dy, sgn in ((-0.52, 1), (0.52, -1)):           # paired spirals pecked into the capstone
        N.polyline(cv, ctx, _spiral(x0 + 0.5, (a + b) / 2 + dy, 0.3, 2.6, 0.6, sgn), C["ink"], 1.3, 0.8)
    for y, r in ((a - 0.32, 0.42), (b + 0.32, 0.4)):
        st = O.fix(Polygon(W._stone_poly(x1 - 0.2, y, r, r * 0.72, rng, rng.uniform(-0.2, 0.2), 8, 0.08)))
        _slab(cv, ctx, st, STONE, rng, 1.3, 0.3, 0.08)
        _lichen(cv, ctx, st, rng, 6)


def _standing(cv, ctx, f, rng):
    """Monolith seen from above with a long shadow; `fallen: true` lies flat
    over its two squares; `facing:` turns it (degrees)."""
    x0, y0, x1, y1 = _rect(f)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    if f.get("fallen"):
        w, h = (x1 - x0) / 2 - 0.12, (y1 - y0) / 2 - 0.16
        st = O.fix(Polygon(W._stone_poly(cx, cy, w, h, rng, math.radians(f.get("facing", 0)), 10, 0.07)))
        _slab(cv, ctx, st, STONE, rng, 1.3, 0.12, 0.09)
        ST.ink_line(cv, ctx, ST.wobble([(cx + 0.1, y0 + 0.2), (cx + 0.2, cy), (cx + 0.05, y1 - 0.2)], rng, 0.05), 1.2)
    else:
        ang = math.radians(f.get("facing", 0))
        st = O.fix(Polygon(W._stone_poly(cx, cy, rng.uniform(0.38, 0.44), rng.uniform(0.24, 0.3), rng, ang, 7, 0.1)))
        ST.fill(cv, ctx, Point(cx, cy).buffer(0.5), C["dirt_dark"], 0.28)            # trodden hollow
        ln = rng.uniform(1.0, 1.35)
        sh = O.fix(O.union([translate(st, ln * k / 8, ln * 1.15 * k / 8) for k in range(9)]).convex_hull)
        ground = O.union([g for _, g, sp, _ in N.art(ctx.m) if sp.get("render") in ("carved_band", "crypt_rock")])
        for k in range(3):                             # the shadow stays in its own scene
            ST.fill(cv, ctx, O.fix(sh.buffer(0.05 - 0.05 * k).difference(ground)), ST.SHADOW, 0.16)
        _slab(cv, ctx, st, rng.choice([STONE, H("#b2ac9e"), H("#9b9587")]), rng, 1.4, 0.0, 0.08)
        top = st.buffer(-0.1)
        ST.fill(cv, ctx, translate(top, -0.03, -0.03), STONE_LIGHT, 0.55)
        for _ in range(2):
            t = rng.uniform(-0.18, 0.18)
            a = (cx + t * math.cos(ang), cy + t * math.sin(ang))
            N.polyline(cv, ctx, [a, (a[0] - 0.13 * math.sin(ang), a[1] + 0.13 * math.cos(ang))], C["ink"], 0.6, 0.6)
    _lichen(cv, ctx, st, rng, 7)
    ST.grass_blades(cv, ctx, st, rng, outward=True, every=0.16)


def _sarcophagus(cv, ctx, f, rng):
    """Stone coffin over 1 x 2 squares. `lid: effigy | spiral | broken`,
    `head: n|s|e|w` is the end the dead lie toward."""
    x0, y0, x1, y1 = _rect(f)
    vert = (y1 - y0) > (x1 - x0)
    head = f.get("head", "n" if vert else "w")
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2

    def G(u, v):
        """u across the coffin, v from head (-) to foot (+), squares."""
        return {"n": (cx + u, cy + v), "s": (cx - u, cy - v), "w": (cx + v, cy - u), "e": (cx - v, cy + u)}[head]

    def q(u0, v0, u1, v1):
        return Polygon([G(u0, v0), G(u1, v0), G(u1, v1), G(u0, v1)])

    _slab(cv, ctx, q(-0.43, -0.93, 0.43, 0.93), H("#8f887b"), rng, 1.2, 0.17, 0.06)          # plinth
    lid = f.get("lid", "effigy")
    if lid == "broken":
        _slab(cv, ctx, q(-0.36, -0.86, 0.36, 0.86), H("#a29b8d"), rng, 1.0, 0.0, 0.05)
        ST.fill(cv, ctx, q(-0.26, -0.76, 0.26, 0.76), BLACK, 0.92)
        _skull(cv, ctx, *G(0.0, -0.55), 0.11, {"n": 0, "s": math.pi, "w": -math.pi / 2, "e": math.pi / 2}[head])
        for k in range(4):                                                                  # ribs
            v = -0.28 + 0.09 * k
            N.polyline(cv, ctx, [G(-0.13, v + 0.03), G(0, v), G(0.13, v + 0.03)], BONE, 1.6)
        N.polyline(cv, ctx, [G(0, -0.38), G(0, 0.12)], BONE, 1.8)
        half = rotate(q(-0.37, -0.02, 0.37, 0.8), rng.uniform(9, 14))                       # half the lid, askew
        half = translate(half, *[c * 0.13 for c in (G(1, 0)[0] - cx, G(1, 0)[1] - cy)])
        _slab(cv, ctx, half, H("#b6afa1"), rng, 1.2, 0.08, 0.06)
        for _ in range(4):
            W._pebble(cv, ctx, *G(rng.uniform(-0.4, 0.4), rng.uniform(-0.15, 0.1)), rng.uniform(0.03, 0.06), rng,
                      STONE, 0.5)
        return
    _slab(cv, ctx, q(-0.37, -0.87, 0.37, 0.87), H("#b3ac9e"), rng, 1.2, 0.05, 0.06)
    N.stroke_geom(cv, ctx, q(-0.31, -0.81, 0.31, 0.81), C["ink"], 0.7, 0.7)
    if lid == "spiral":
        for v, sgn in ((-0.45, 1), (0.0, -1), (0.45, 1)):
            N.polyline(cv, ctx, _spiral(*G(0, v), 0.21, 2.3, math.pi / 2, sgn), C["ink"], 1.2, 0.8)
        return
    pale = H("#cfc8b9")                                                                     # effigy of a warrior
    body = Polygon([G(-0.2, -0.42), G(0.2, -0.42), G(0.17, 0.1), G(0.13, 0.66), G(-0.13, 0.66), G(-0.17, 0.1)])
    for g in (q(-0.2, -0.76, 0.2, -0.48), body, Point(G(0, -0.6)).buffer(0.105)):
        ST.fill(cv, ctx, translate(g, 0.025, 0.03), ST.SHADOW, 0.35)
        ST.fill(cv, ctx, g, pale)
        N.stroke_geom(cv, ctx, g, C["ink"], 0.8)
    N.polyline(cv, ctx, [G(0, -0.3), G(0, 0.52)], C["ink"], 3.0)                            # sword on the breast
    N.polyline(cv, ctx, [G(0, -0.3), G(0, 0.52)], H("#dcd6c8"), 1.7)
    N.polyline(cv, ctx, [G(-0.11, -0.2), G(0.11, -0.2)], C["ink"], 2.2)
    for u in (-1, 1):                                                                       # folded arms
        N.polyline(cv, ctx, [G(0.18 * u, -0.34), G(0.15 * u, -0.06), G(0.02 * u, -0.12)], C["ink"], 0.9, 0.8)


def _pillar(cv, ctx, f, rng):
    x0, y0, x1, y1 = _rect(f)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    _slab(cv, ctx, box(x0 + 0.06, y0 + 0.06, x1 - 0.06, y1 - 0.06), H("#989184"), rng, 1.3, 0.24, 0.07)
    drum = Point(cx, cy).buffer(0.36, resolution=16)
    _slab(cv, ctx, drum, H("#b9b2a4"), rng, 1.2, 0.07, 0.07)
    N.stroke_geom(cv, ctx, Point(cx, cy).buffer(0.27, resolution=16), C["ink"], 0.7, 0.6)
    N.polyline(cv, ctx, _spiral(cx, cy, 0.2, 2.0, rng.uniform(0, 6), rng.choice((-1, 1))), C["ink"], 1.0, 0.65)
    ST.ink_line(cv, ctx, ST.wobble([(cx + 0.1, cy - 0.33), (cx + 0.2, cy - 0.12), (cx + 0.31, cy - 0.05)], rng, 0.03),
                0.7, C["ink"], 0.7)


def _sealed_door(cv, ctx, f, rng):
    """Two stone leaves across a north-south wall, closed by a wax seal."""
    x0, y0, x1, y1 = _rect(f)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    ST.fill(cv, ctx, box(x0, y0, x1, y1), ST.SHADOW, 0.3)
    for a, b in ((y0 + 0.02, cy - 0.015), (cy + 0.015, y1 - 0.02)):
        _slab(cv, ctx, box(cx - 0.26, a, cx + 0.26, b), H("#a69f91"), rng, 1.5, 0.14, 0.07)
        N.stroke_geom(cv, ctx, box(cx - 0.17, a + 0.1, cx + 0.17, b - 0.1), C["ink"], 0.8, 0.7)
        m = (a + b) / 2 + (-0.14 if a < cy - 0.5 else 0.14)
        N.polyline(cv, ctx, _spiral(cx, m, 0.14, 2.1, 0.4), C["ink"], 1.1, 0.8)
    for y in (cy - 0.24, cy + 0.24):                    # bronze straps to the seal
        g = box(cx - 0.3, y - 0.045, cx + 0.3, y + 0.045)
        ST.fill(cv, ctx, g, BRONZE)
        N.stroke_geom(cv, ctx, g, C["ink"], 0.7)
    N.polyline(cv, ctx, [(cx, cy - 0.3), (cx, cy + 0.3)], C["ink"], 3.4)
    N.polyline(cv, ctx, [(cx, cy - 0.3), (cx, cy + 0.3)], H("#c9a86a"), 2.0)
    _slab(cv, ctx, O.fix(Polygon(W._stone_poly(cx, cy, 0.18, 0.18, rng, 0, 12, 0.07))), WAX, rng, 1.0, 0.04, 0.04)
    N.polyline(cv, ctx, _spiral(cx, cy, 0.1, 1.7, 0), H("#5d1713"), 1.2)


def _dais(cv, ctx, f, rng):
    """Stepped platform heaped with grave goods."""
    x0, y0, x1, y1 = _rect(f)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    for k, (grow, col) in enumerate(((0.28, H("#958e81")), (0.0, H("#aca597")), (-0.24, H("#c1baac")))):
        g = box(x0 - grow, y0 - grow, x1 + grow, y1 + grow)
        _slab(cv, ctx, g, col, rng, 1.3, 0.16 if k == 0 else 0.07, 0.07)
    # a dark cloth under the hoard
    cloth = O.poly_outline(O.blob_points((cx, cy), (0.68, 0.6), rng, 10, 0.08))
    ST.fill(cv, ctx, cloth, H("#5a2f3c"))
    ST.edge_wash(cv, ctx, cloth, BLACK, 0.15, 0.4, 3)
    N.stroke_geom(cv, ctx, cloth, C["ink"], 0.9)
    ST.glow(cv, ctx, cx, cy, 1.0, H("#ffe39a"), 0.22, 6)
    # round shield with a boss
    for r, col in ((0.29, BRONZE), (0.24, H("#7d2f2c")), (0.09, GOLD)):
        _dot(cv, ctx, cx - 0.33, cy - 0.2, r, col, 0.9)
    for k in range(8):
        a = 2 * math.pi * k / 8
        _dot(cv, ctx, cx - 0.33 + 0.265 * math.cos(a), cy - 0.2 + 0.265 * math.sin(a), 0.016, GOLD_DARK)
    # sword laid across
    a, b = (cx - 0.1, cy + 0.42), (cx + 0.55, cy - 0.38)
    N.polyline(cv, ctx, [a, b], C["ink"], 4.6)
    N.polyline(cv, ctx, [a, b], H("#c3c8cc"), 2.9)
    dx, dy = (b[0] - a[0]) / 1.03, (b[1] - a[1]) / 1.03
    h = (a[0] + dx * 0.16, a[1] + dy * 0.16)
    for w, col in ((4.6, C["ink"]), (2.8, GOLD)):
        N.polyline(cv, ctx, [(h[0] + dy * 0.13, h[1] - dx * 0.13), (h[0] - dy * 0.13, h[1] + dx * 0.13)], col, w)
        N.polyline(cv, ctx, [a, h], col, w)
    # torc: an open ring of twisted gold
    t = [(cx + 0.3 + 0.17 * math.cos(u), cy + 0.27 + 0.17 * math.sin(u)) for u in [0.5 + i * 0.27 for i in range(20)]]
    N.polyline(cv, ctx, t, C["ink"], 4.4)
    N.polyline(cv, ctx, t, GOLD, 3.0)
    N.polyline(cv, ctx, t, GOLD_DARK, 1.0, 0.9, dash=(1.6, 1.6))
    for p in (t[0], t[-1]):
        _dot(cv, ctx, *p, 0.045, GOLD, 0.7)
    # bronze bowl and coins
    _dot(cv, ctx, cx - 0.38, cy + 0.3, 0.15, BRONZE, 0.9)
    _dot(cv, ctx, cx - 0.38, cy + 0.3, 0.105, H("#5b4020"), 0.6)
    for x, y in W._points_in(Point(cx, cy).buffer(0.55), 26, rng):
        _dot(cv, ctx, x, y, 0.028, GOLD, 0.45)
    for x, y in ((x0 + 0.03, y0 + 0.03), (x1 - 0.03, y0 + 0.03), (x0 + 0.03, y1 - 0.03), (x1 - 0.03, y1 - 0.03)):
        _dot(cv, ctx, x, y, 0.09, H("#6b5f52"), 0.8)                   # cold lamps at the corners
        _dot(cv, ctx, x, y, 0.045, BLACK)


def _cave_in(cv, ctx, f, rng):
    """Fallen roof: earth, broken slabs and a snapped lintel (difficult)."""
    cells = sorted(ctx.m.feature_cells[f["name"]])
    g = O.union([box(c, r, c + 1, r + 1) for c, r in cells])
    cv.saveState()
    _clip(cv, ctx, g)
    ST.fill(cv, ctx, O.poly_outline(list(g.buffer(-0.02).exterior.coords)[:-1]), EARTH, 0.75)
    for x, y in W._points_in(g, g.area * 9, rng):
        cv.setFillColor(rng.choice([EARTH_DARK, EARTH_LIGHT]))
        cv.setFillAlpha(0.3)
        cv.drawPath(S._blob(cv, *ctx.P(x, y), rng.uniform(0.08, 0.22) * ctx.s, rng, 8, 0.35), fill=1, stroke=0)
    cv.setFillAlpha(1)
    items = [(y, x, rng.uniform(0.07, 0.24)) for x, y in W._points_in(g.buffer(-0.08), g.area * 13, rng)]
    for y, x, r in sorted(items, key=lambda t: t[2]):
        st = O.fix(Polygon(W._stone_poly(x, y, r, r * rng.uniform(0.6, 0.9), rng, rng.uniform(0, 3), 6, 0.16)))
        _slab(cv, ctx, st, rng.choice(WALL + FLAG[:2]), rng, 0.9, 0.05, 0.035)
    cv.restoreState()
    c = g.centroid
    beam = rotate(box(c.x - 0.62, c.y - 0.1, c.x + 0.62, c.y + 0.1), 24)
    _slab(cv, ctx, beam, H("#b5ad9d"), rng, 1.2, 0.1, 0.05)
    ST.ink_line(cv, ctx, ST.wobble([(c.x - 0.02, c.y - 0.14), (c.x + 0.05, c.y + 0.14)], rng, 0.03), 1.4)


def _steps(cv, ctx, f, rng):
    """Steps going down toward `down:` (e or w), darker as they fall."""
    x0, y0, x1, y1 = _rect(f)
    n = int((x1 - x0) * 3)
    w = (x1 - x0) / n
    for k in range(n):
        i = k if f.get("down", "w") == "e" else n - 1 - k         # 0 = top step
        g = box(x0 + k * w, y0, x0 + (k + 1) * w, y1)
        ST.fill(cv, ctx, g, FLAG[k % len(FLAG)])
        ST.fill(cv, ctx, g, BLACK, 0.06 + 0.4 * i / n)
        lip = x0 + k * w if f.get("down", "w") == "w" else x0 + (k + 1) * w
        ST.fill(cv, ctx, box(lip - 0.0, y0, lip + 0.07, y1) if f.get("down", "w") == "w"
                else box(lip - 0.07, y0, lip, y1), WHITE, 0.3)
        N.polyline(cv, ctx, ST.wobble([(lip, y0), (lip, y1)], rng, 0.012), C["ink"], 1.2, 0.9)


def _floor_spiral(cv, ctx, f, rng):
    """Triple spiral let into the floor: three linked coils in a ring."""
    cx, cy = f["center"]
    R = float(f.get("radius", 0.9))
    _dot(cv, ctx, cx, cy, R, H("#8a8174"), 1.6, 0.9)
    N.stroke_geom(cv, ctx, Point(cx, cy).buffer(R * 0.93, resolution=20), H("#e2dac7"), 1.6)
    for k in range(3):
        a = math.radians(-90 + 120 * k)
        sx, sy = cx + 0.46 * R * math.cos(a), cy + 0.46 * R * math.sin(a)
        coil = _spiral(sx, sy, 0.4 * R, 2.7, a + 0.3)
        N.polyline(cv, ctx, coil, C["ink"], 3.8, 0.8)
        N.polyline(cv, ctx, coil, H("#e9e1ce"), 2.2)
    _dot(cv, ctx, cx, cy, 0.05 * R, H("#e9e1ce"), 0.8)


# ------------------------------------------------------------ legend (reference sheet)
def legend_items(cv, ctx, sq):
    s = ctx.s
    types = {f["type"] for f in ctx.m.features}
    renders = {sp.get("render") for _, _, sp in ctx.m.areas}

    def box_(x, y, w, h, fill, lw=1.0):
        cv.setFillColor(fill)
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(lw)
        cv.rect(x - w * s / 2, y - h * s / 2, w * s, h * s, fill=1, stroke=1)

    def disc(x, y, r, fill, lw=1.0):
        cv.setFillColor(fill)
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(lw)
        cv.circle(x, y, r * s, fill=1, stroke=1)

    def wall(x, y):
        box_(x, y, 0.56, 0.56, EARTH)
        box_(x, y, 0.36, 0.36, WALL[1], 0.8)
        box_(x, y, 0.22, 0.22, FLAG[0], 0.8)

    def door(x, y):
        box_(x, y, 0.24, 0.6, H("#a69f91"))
        cv.line(x - 0.12 * s, y, x + 0.12 * s, y)
        disc(x, y, 0.08, WAX, 0.7)

    def rubble(x, y):
        sq(cv, x, y, s, EARTH)
        for dx, dy, r in ((-0.12, 0.1, 0.1), (0.1, 0.08, 0.12), (0.0, -0.1, 0.13), (-0.16, -0.12, 0.06)):
            disc(x + dx * s, y + dy * s, r, WALL[1], 0.6)

    out = []
    if "crypt_floor" in renders:
        out.append(("Crypt wall and packed earth: blocks movement and sight", wall))
    if "sarcophagus" in types:
        out.append(("Sarcophagus: half cover, difficult to climb over", lambda x, y: (
            box_(x, y, 0.3, 0.6, H("#8f887b")), box_(x, y, 0.2, 0.5, H("#cfc8b9"), 0.7))))
    if "pillar" in types:
        out.append(("Pillar: blocks its square, three-quarters cover", lambda x, y: (
            box_(x, y, 0.5, 0.5, H("#989184")), disc(x, y, 0.19, H("#b9b2a4")))))
    if "standing_stone" in types:
        out.append(("Standing stone: blocks its square, three-quarters cover",
                    lambda x, y: box_(x, y, 0.34, 0.24, STONE, 1.2)))
    if "sealed_door" in types:
        out.append(("Sealed stone door: blocks movement until opened", door))
    if "cave_in" in types:
        out.append(("Rubble: difficult terrain", rubble))
    return out
