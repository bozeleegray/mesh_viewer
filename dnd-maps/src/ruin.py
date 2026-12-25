"""Hilltop ruin art (#46): hill tiers, a broken curtain wall and tower (terrain
`render:` on `wall_high` / `wall_low`), rubble, an overgrown courtyard, a beast
den cut into the hillside, the set pieces of layer 03 (`old_well`,
`broken_stair`, `fallen_wall`, `nest`), turf over the den on layer 05, contours
on layer 06 and the dusk tint of layer 07.

All geometry is in continuous grid units (x east, y south); `ctx.P` maps to PDF
points."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, translate
from shapely.geometry import LineString, Point, Polygon, box

import natural as N
from maplib import organic as O
from maplib import style as ST
from maplib import symbols as S
from maplib.grid import cell, rng_for
from maplib.palette import C
from structures import shape
from wild import IVY, MOSS, STONE_TONES, WHITE, WOOD, WOOD_DARK, _points_in, _poly_pts, _stone_poly

H = HexColor
CORE = H("#8b8070")
OLD_TONES = [H("#a69c86"), H("#998f79"), H("#aca38f"), H("#8e846f")]
PAVE_TONES = [H("#bfb59d"), H("#b1a78f"), H("#c8bfa9"), H("#a79d86")]
TIER = {5: H("#a5c964"), 10: H("#afce6c"), 15: H("#bad377"), 20: H("#c6da86")}
DEN_FLOOR, DEN_DARK, CRAG = H("#9c8462"), H("#2e251c"), H("#aaa08d")
THATCH = [H("#8a6a3e"), H("#a5824d"), H("#6d5230"), H("#b89760")]
DUSK = Color(0.20, 0.10, 0.30)

RENDERS = ("tier", "yard", "tower_floor", "bramble", "wall", "rubble", "crag", "den")
FEATURES = ("old_well", "broken_stair", "fallen_wall", "nest")


# ------------------------------------------------------------ helpers
def _frame(pts):
    """(F, L): F(s, v) is the grid point `s` along the polyline and `v` to its
    right-hand side; corners are eased so courses do not overlap."""
    line = LineString(pts)
    L = line.length

    def F(s, v):
        p = line.interpolate(max(0.0, min(L, s)))
        a, b = line.interpolate(max(0.0, s - 0.22)), line.interpolate(min(L, s + 0.22))
        tx, ty = b.x - a.x, b.y - a.y
        d = math.hypot(tx, ty) or 1
        over = s - L if s > L else min(s, 0.0)        # run past the ends, for tumbled stones
        return p.x - ty / d * v + tx / d * over, p.y + tx / d * v + ty / d * over
    return F, L


def _spine(spec):
    if "line" in spec:
        return spec["line"]
    a = spec["arc"]
    return O.arc_points(a["center"], sum(a["radii"]) / 2.0, a.get("from", 0), a.get("to", 360))


def _block(cv, ctx, x, y, w, h, ang, rng, tones=STONE_TONES, moss=0.25, shadow=0.07):
    """One tumbled building stone."""
    g = rotate(box(x - w / 2, y - h / 2, x + w / 2, y + h / 2), ang)
    pts = [(px + rng.uniform(-0.03, 0.03) * w * 3, py + rng.uniform(-0.03, 0.03) * h * 3)
           for px, py in list(g.exterior.coords)[:-1]]
    g = O.fix(Polygon(pts))
    ST.fill(cv, ctx, translate(g, shadow, shadow * 1.25), ST.SHADOW, 0.4)
    _poly_pts(cv, ctx, pts, fill=rng.choice(tones), stroke=C["ink"], lw=0.7)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, -0.22 * h, -0.22 * h))), ST.SHADOW, 0.26)
    if rng.random() < moss:
        ST.fill(cv, ctx, O.fix(g.intersection(Point(x - w * 0.2, y).buffer(h * 0.45))), MOSS, 0.6)


def _outer_ring_runs(g):
    return [p.exterior for p in O.polygons(g)]


def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    rng = rng_for(ctx.m.key, "ruin%d" % idx)
    {"tier": _tier, "yard": _yard, "tower_floor": _tower_floor, "wall": _wall, "rubble": _rubble, "crag": _crag,
     "den": _den, "bramble": _bramble}[spec["render"]](cv, ctx, g, spec, rng, lowink)


# ------------------------------------------------------------ hill tiers
def _tier(cv, ctx, g, spec, rng, lowink):
    """One 5 ft step of a grassy hill: lighter turf the higher it lies, a soft
    shadow to the south-east and hachures running downhill from its edge."""
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.9)
    else:
        ST.soft_shadow(cv, ctx, g, 0.28, 0.38, 0.95, 0.3, 7)
        ST.fill(cv, ctx, g, TIER.get(spec.get("ft", 5), TIER[20]))
        ST.edge_wash(cv, ctx, O.fix(g.difference(translate(g, -0.5, -0.5))), C["grass_dark"], 0.35, 0.3, 4)
        ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.16, 0.16))), WHITE, 0.16)
        for x, y in _points_in(g, int(g.area * 0.5), rng):      # mottled turf
            ST.fill(cv, ctx, Polygon(_stone_poly(x, y, rng.uniform(0.3, 0.8), rng.uniform(0.2, 0.5), rng,
                                                 rng.uniform(0, 3), 9, 0.3)),
                    rng.choice([C["grass_dark"], H("#dbe6a0"), C["grass"]]), 0.1)
    col = C["lowink_hatch"] if lowink else H("#55743a")
    for ring in _outer_ring_runs(g):
        L, k = ring.length, 0.0
        while k < L:
            p, q = ring.interpolate(k), ring.interpolate((k + 0.05) % L)
            tx, ty = q.x - p.x, q.y - p.y
            d = math.hypot(tx, ty) or 1
            nx, ny = ty / d, -tx / d
            if g.contains(Point(p.x + nx * 0.06, p.y + ny * 0.06)):
                nx, ny = -nx, -ny
            shade = max(0.0, (nx + ny) / math.sqrt(2))
            ln = rng.uniform(0.35, 0.95) * (0.7 + 0.5 * shade)
            j = rng.uniform(-0.12, 0.12)
            N.polyline(cv, ctx, [(p.x, p.y), (p.x + nx * ln * 0.5 + tx / d * j * 0.4, p.y + ny * ln * 0.5 + ty / d * j * 0.4),
                                 (p.x + nx * ln + tx / d * j, p.y + ny * ln + ty / d * j)], col, 0.6 + 0.6 * shade,
                       0.45 + 0.35 * shade)
            k += rng.uniform(0.16, 0.34) - 0.08 * shade


# ------------------------------------------------------------ courtyard and tower floor
def _yard(cv, ctx, g, spec, rng, lowink):
    """Trampled courtyard: dry turf, bare earth and what is left of the paving."""
    if lowink:
        return
    ST.fill(cv, ctx, g, H("#c2c583"))
    nz = O.Noise2D(rng_for(ctx.m.key, "yardnz"), 4.0, 2)
    cv.saveState()
    cv.clipPath(N.gpath(cv, ctx, g), stroke=0, fill=0)
    for x, y in _points_in(g, int(g.area * 5), rng):
        v = nz(x, y)
        col, a = (C["dirt"], 0.42) if v > 0.5 else (C["grass"], 0.3) if v < 0.42 else (None, 0)
        if col is not None:
            ST.fill(cv, ctx, Polygon(_stone_poly(x, y, rng.uniform(0.3, 0.75), rng.uniform(0.25, 0.5), rng,
                                                 rng.uniform(0, 3), 9, 0.3)), col, a)
    x0, y0, x1, y1 = g.bounds
    y, row = y0, 0
    while y < y1:                                  # flagstones survive where the noise is high
        h = rng.uniform(0.42, 0.56)
        x = x0 - (0.3 if row % 2 else 0)
        while x < x1:
            w = rng.uniform(0.45, 0.85)
            v = nz(x + w / 2, y + h / 2)
            if v > 0.55 and rng.random() < min(1.0, (v - 0.5) * 7):
                q = [(x + 0.03, y + 0.03), (x + w - 0.03, y + 0.03), (x + w - 0.03, y + h - 0.03), (x + 0.03, y + h - 0.03)]
                q = [(a + rng.uniform(-0.035, 0.035), b + rng.uniform(-0.035, 0.035)) for a, b in q]
                _poly_pts(cv, ctx, q, fill=rng.choice(PAVE_TONES), stroke=C["ink_soft"], lw=0.5, salpha=0.65)
                if rng.random() < 0.3:             # cracked flag
                    N.polyline(cv, ctx, ST.wobble([q[0], (x + w * rng.uniform(0.3, 0.7), y + h * 0.5), q[2]], rng, 0.03),
                               C["ink"], 0.45, 0.6)
            x += w
        y += h
        row += 1
    cv.restoreState()
    ST.edge_wash(cv, ctx, g, C["grass_dark"], 0.7, 0.35, 5)
    for x, y in _points_in(g, int(g.area * 0.9), rng):
        (S.tuft if rng.random() < 0.75 else N.flowers)(cv, *ctx.P(x, y), ctx.s, rng)


def _tower_floor(cv, ctx, g, spec, rng, lowink):
    """Ring-laid flagstones of a roofless round tower, grass in the joints."""
    (cx, cy), R = spec["arc"]["center"], spec["arc"]["radii"][1]
    if lowink:
        for r in (R * 0.33, R * 0.66):
            N.stroke_geom(cv, ctx, Point(cx, cy).buffer(r), C["lowink_hatch"], 0.5)
        return
    ST.fill(cv, ctx, g, H("#8d856f"))
    r = 0.0
    while r < R:
        h = 0.55
        n = max(1, int(2 * math.pi * (r + h / 2) / 0.72))
        off = rng.uniform(0, 1)
        for k in range(n):
            if rng.random() < 0.08:
                continue
            a0, a1 = [math.degrees(2 * math.pi * (k + off + e) / n) for e in (0.03 / max(r, 0.3), 1 - 0.03 / max(r, 0.3))]
            band = O.arc_points((cx, cy), min(R, r + h) - 0.03, a0, a1, 8)
            band += O.arc_points((cx, cy), r + 0.02, a1, a0, 8) if r > 0 else []
            _poly_pts(cv, ctx, band, fill=rng.choice(PAVE_TONES), stroke=C["ink_soft"], lw=0.5, salpha=0.75)
        r += h
    for x, y in _points_in(g, 9, rng):
        ST.fill(cv, ctx, O.fix(Polygon(_stone_poly(x, y, rng.uniform(0.2, 0.5), rng.uniform(0.15, 0.4), rng, 0, 8, 0.3))
                               .intersection(g)), C["grass"], 0.6)
    for x, y in _points_in(g, 26, rng):
        S.tuft(cv, *ctx.P(x, y), ctx.s, rng)
    # shade under the standing north and west walls
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.85, 1.0))), ST.SHADOW, 0.2)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.6, 0.7))), ST.SHADOW, 0.2)


def _bramble(cv, ctx, g, spec, rng, lowink):
    """Undergrowth run wild: low leaf mounds, arching thorny stems, berries."""
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8)
        for x, y in _points_in(g, int(g.area * 2), rng):
            ST.crown(cv, ctx, x, y, rng.uniform(0.18, 0.32), rng, lowink=True, trunk=False)
        return
    ST.soft_shadow(cv, ctx, g, 0.06, 0.08, 0.35, 0.28, 4)
    ST.fill(cv, ctx, ST.scallop(g, rng, 0.18), C["undergrowth"], 0.75)
    ST.edge_wash(cv, ctx, g, C["canopy_dark"], 0.4, 0.35, 4)
    patches = [p for p in O.polygons(g) if p.area > 0.3]
    pts = sorted((q for p in patches for q in _points_in(p.buffer(-0.12), int(p.area * 5), rng)), key=lambda q: q[1])
    for x, y in pts:
        r = rng.uniform(0.17, 0.38)
        ST.fill(cv, ctx, Point(x + 0.07, y + 0.09).buffer(r, resolution=5), ST.SHADOW, 0.28)
        ST.crown(cv, ctx, x, y, r, rng, base=rng.choice([C["undergrowth"], C["canopy"], H("#7f9a4a"), H("#5f8f45")]),
                 trunk=False)
    for x, y in [q for p in patches for q in _points_in(p.buffer(-0.35), int(p.area * 1.2), rng)]:     # thorny stems
        a, ln = rng.uniform(0, 2 * math.pi), rng.uniform(0.5, 1.0)
        bow = rng.uniform(-0.25, 0.25)
        stem = [(x + ln * t * math.cos(a) - bow * math.sin(math.pi * t) * math.sin(a),
                 y + ln * t * math.sin(a) + bow * math.sin(math.pi * t) * math.cos(a)) for t in [k / 7 for k in range(8)]]
        N.polyline(cv, ctx, stem, H("#4e3320"), 1.3, 0.9)
        for px, py in stem[1:-1]:
            b = a + rng.choice((-1, 1)) * 1.3
            N.polyline(cv, ctx, [(px, py), (px + 0.06 * math.cos(b), py + 0.06 * math.sin(b))], H("#4e3320"), 0.7)
        for _ in range(3):
            q = stem[rng.randrange(1, 8)]
            ST.fill(cv, ctx, Point(q[0] + 0.03, q[1] + 0.03).buffer(0.032, resolution=4), rng.choice([H("#7a2438"), H("#a33a3f")]))


# ------------------------------------------------------------ walls
def _wall(cv, ctx, g, spec, rng, lowink):
    """Ruined masonry from above. `wall_high`: 8 ft and more, two dressed faces
    round a rubble core, long shadow. `wall_low`: broken to 3 ft, mossy, gapped,
    short shadow, tumbled stones along its foot."""
    high = spec["kind"] == "wall_high"
    F, L = _frame(_spine(spec))
    W = 1.0 if "line" in spec else spec["arc"]["radii"][1] - spec["arc"]["radii"][0]
    hw = W / 2 - 0.02
    if lowink:
        N.stroke_geom(cv, ctx, g, C["ink"] if high else C["lowink_line"], 1.8 if high else 1.0)
        from layers import _hatch
        _hatch(cv, ctx, N.gpath(cv, ctx, g), "diag", C["lowink_hatch"], lw=0.6 if high else 0.4, spacing=0.16 if high else 0.4)
        return
    if high:
        ST.soft_shadow(cv, ctx, g, 0.5, 0.62, 0.3, 0.55, 8)
        ST.soft_shadow(cv, ctx, g, 0.12, 0.15, 0.3, 0.35, 4)
        ST.fill(cv, ctx, g, CORE)
    else:
        ST.soft_shadow(cv, ctx, g.buffer(-0.08), 0.13, 0.17, 0.22, 0.4, 5)
        ST.fill(cv, ctx, g.buffer(-0.1), H("#857c68"), 0.85)
        if not spec.get("bare"):                    # `bare: true`: no turf round the wall (underground)
            ST.grass_blades(cv, ctx, g.buffer(-0.08), rng, outward=True, every=0.18)
    tones = STONE_TONES if high else OLD_TONES
    # rubble core
    for _ in range(int(L * W * (13 if high else 9))):
        s, v = rng.uniform(0.05, L - 0.05), rng.uniform(-hw + 0.24, hw - 0.24)
        x, y = F(s, v)
        r = rng.uniform(0.05, 0.12)
        _poly_pts(cv, ctx, _stone_poly(x, y, r, r * 0.8, rng, rng.uniform(0, 3), 7, 0.2),
                  fill=rng.choice(tones if high else OLD_TONES + [MOSS]), stroke=C["ink"], lw=0.45, salpha=0.7)
    # dressed faces: two rows of blocks with joints out of step
    dep = 0.27
    for side in (-1, 1):
        s = 0.0
        while s < L - 0.04:
            bl = min(L - s, rng.uniform(0.34, 0.66))
            end = min(s, L - s - bl) < 0.35
            if rng.random() < (0.24 if not high else 0.3 if end else 0.03):
                s += bl
                continue
            j = 0.012 if high else 0.045
            v0, v1 = side * (hw - (0 if high else rng.uniform(0, 0.09))), side * (hw - dep - rng.uniform(-0.03, 0.05))
            q = [F(s + 0.012, v0), F(s + bl - 0.012, v0), F(s + bl - 0.012, v1), F(s + 0.012, v1)]
            q = [(x + rng.uniform(-j, j), y + rng.uniform(-j, j)) for x, y in q]
            _poly_pts(cv, ctx, q, fill=rng.choice(tones), stroke=C["ink"], lw=0.85 if high else 0.7)
            p = O.fix(Polygon(q))
            ST.fill(cv, ctx, O.fix(p.difference(translate(p, 0.05, 0.05))), WHITE, 0.32 if high else 0.14)
            ST.fill(cv, ctx, O.fix(p.difference(translate(p, -0.05, -0.05))), ST.SHADOW, 0.25)
            if rng.random() < (0.12 if high else 0.42):
                c = p.centroid
                ST.fill(cv, ctx, O.fix(p.intersection(Point(c.x + rng.uniform(-0.1, 0.1), c.y).buffer(0.17))), MOSS, 0.65)
            s += bl
    if high:                                       # upstanding remains of the parapet
        ST.ink_outline(cv, ctx, g, rng, 1.7, C["ink"], 0.95, 0.012)
        for _ in range(max(1, int(L / 2.6))):      # ivy spilling over a face
            s, side = rng.uniform(0.3, max(0.4, L - 0.3)), rng.choice((-1, 1))
            for _k in range(rng.randint(5, 9)):
                x, y = F(s + rng.gauss(0, 0.25), side * (hw + rng.uniform(-0.25, 0.1)))
                r = rng.uniform(0.05, 0.1)
                ST.fill(cv, ctx, Point(x + 0.02, y + 0.03).buffer(r, resolution=3), ST.SHADOW, 0.3)
                ST.fill(cv, ctx, Point(x, y).buffer(r, resolution=3), rng.choice([IVY, C["canopy"], C["canopy_dark"]]), 0.95)
    # stones fallen from the wall
    for _ in range(int(L * (0.7 if high else 2.0))):
        s, side = rng.uniform(0, L), rng.choice((-1, 1))
        x, y = F(s, side * (hw + rng.uniform(0.08, 0.32)))
        _block(cv, ctx, x, y, rng.uniform(0.1, 0.24), rng.uniform(0.08, 0.16), rng.uniform(0, 180), rng, tones)
    if not spec.get("clean"):
        for s0, d in ((0.0, -1), (L, 1)):              # ragged ends
            for _ in range(5):
                x, y = F(s0 + d * rng.uniform(-0.12, 0.2), rng.uniform(-hw, hw))
                _block(cv, ctx, x, y, rng.uniform(0.18, 0.36), rng.uniform(0.14, 0.24), rng.uniform(0, 180), rng, tones)


def _rubble(cv, ctx, g, spec, rng, lowink):
    """Fallen masonry: dust and chips under stones of every size."""
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.7, dash=(3, 2))
        for x, y in _points_in(g, int(g.area * 2.2), rng):
            N.stroke_geom(cv, ctx, rotate(box(x - 0.13, y - 0.09, x + 0.13, y + 0.09), rng.uniform(0, 180)),
                          C["lowink_line"], 0.5)
        return
    for d, a in ((0.25, 0.16), (0.0, 0.22), (-0.3, 0.25)):
        ST.fill(cv, ctx, g.buffer(d), H("#a89c84"), a)
    for x, y in _points_in(g.buffer(0.15), int(g.area * 16), rng):        # chips
        r = rng.uniform(0.025, 0.055)
        _poly_pts(cv, ctx, _stone_poly(x, y, r, r * 0.8, rng, 0, 5, 0.2), fill=rng.choice(OLD_TONES), stroke=C["ink"],
                  lw=0.35, salpha=0.6)
    items = []
    core = g.buffer(-0.55)
    for x, y in _points_in(g, int(g.area * 5.2), rng):
        big = (not core.is_empty) and core.contains(Point(x, y)) and rng.random() < 0.3
        w = rng.uniform(0.32, 0.52) if big else rng.uniform(0.13, 0.32)
        items.append((w, x, y))
    for w, x, y in sorted(items):
        _block(cv, ctx, x, y, w, w * rng.uniform(0.55, 0.85), rng.uniform(0, 180), rng, STONE_TONES + OLD_TONES[:2], 0.2,
               0.05 + 0.1 * w)
    for x, y in _points_in(g, int(g.area * 0.7), rng):
        S.tuft(cv, *ctx.P(x, y), ctx.s, rng)


# ------------------------------------------------------------ den
def _den_geom(m):
    return O.union([a for k, a, sp, i in N.art(m) if sp.get("render") == "den"])


def _crag(cv, ctx, g, spec, rng, lowink):
    """Rock breaking out of the hillside: jointed plates, turf in the cracks."""
    if lowink:
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.2)
        from layers import _hatch
        _hatch(cv, ctx, N.gpath(cv, ctx, O.fix(g.difference(_den_geom(ctx.m)))), "diag", C["lowink_hatch"], lw=0.5,
               spacing=0.25)
        return
    ST.soft_shadow(cv, ctx, g, 0.45, 0.5, 0.5, 0.5, 7)
    ST.rock_face(cv, ctx, g, O.fix(g.buffer(-0.42)), rng, CRAG)
    top = O.fix(g.buffer(-0.42))
    ST.fill(cv, ctx, top, H("#c3baa6"))
    from shapely.geometry import MultiPoint
    from shapely.ops import voronoi_diagram
    seeds = MultiPoint(_points_in(g, int(g.area * 1.5), rng))
    for cellg in voronoi_diagram(seeds, envelope=g.buffer(1)).geoms:
        p = O.fix(cellg.intersection(top).buffer(-0.03))
        for q in O.polygons(p):
            if q.area < 0.03:
                continue
            ST.fill(cv, ctx, q, rng.choice([H("#c9c0ac"), H("#b9af9a"), H("#d2cab8"), H("#aea48f")]))
            ST.fill(cv, ctx, O.fix(q.difference(translate(q, -0.09, -0.09))), ST.SHADOW, 0.3)
            ST.fill(cv, ctx, O.fix(q.difference(translate(q, 0.07, 0.07))), WHITE, 0.3)
            ST.ink_outline(cv, ctx, q, rng, 0.8, C["ink"], 0.8, 0.02)
    for x, y in _points_in(top, int(g.area * 0.35), rng):
        ST.fill(cv, ctx, Polygon(_stone_poly(x, y, rng.uniform(0.15, 0.4), rng.uniform(0.12, 0.3), rng, 0, 8, 0.3)),
                rng.choice([MOSS, C["grass"]]), 0.7)
    for x, y in _points_in(top, int(g.area * 1.0), rng):
        S.tuft(cv, *ctx.P(x, y), ctx.s, rng)


def _den(cv, ctx, g, spec, rng, lowink):
    """Hollow under the crag, seen as if the rock above were lifted off."""
    if lowink:
        N.stroke_geom(cv, ctx, g, C["ink"], 1.6)
        return
    rock = O.union([a for k, a, sp, i in N.art(ctx.m) if sp.get("render") == "crag"])
    lip = O.fix(g.buffer(0.34))
    cv.saveState()                                 # no rock face across the open mouth
    cv.clipPath(N.gpath(cv, ctx, rock.buffer(-0.05)), stroke=0, fill=0)
    ST.fill(cv, ctx, O.fix(lip.difference(g)), DEN_DARK, 0.9)
    ST.rock_face(cv, ctx, g, lip, rng, H("#7d7260"), step=0.36)     # walls drop inward to the floor
    cv.restoreState()
    ST.fill(cv, ctx, g, DEN_FLOOR)
    for x, y in _points_in(g, int(g.area * 4), rng):
        ST.fill(cv, ctx, O.fix(Polygon(_stone_poly(x, y, rng.uniform(0.2, 0.5), rng.uniform(0.15, 0.35), rng, 0, 9, 0.3))
                               .intersection(g)), rng.choice([H("#b39a74"), H("#7f6a4d"), H("#8b7a58")]), 0.35)
    ST.dashes(cv, ctx, g, rng, 5, H("#5f4c35"), 0.6)
    a0 = O.fix(g.difference(translate(g, 0.75, 0.85)))
    ST.fill(cv, ctx, a0, DEN_DARK, 0.3)
    ST.edge_wash(cv, ctx, g, DEN_DARK, 0.75, 0.55, 7)
    for x, y in _points_in(g.buffer(-0.12).difference(g.buffer(-0.5)), 22, rng):
        S.boulder(cv, *ctx.P(x, y), ctx.s, rng, r=rng.uniform(0.06, 0.13))
    # daylight at the mouth: fade the floor into the turf outside
    mx, my = spec["mouth"]
    cv.saveState()
    cv.clipPath(N.gpath(cv, ctx, g), stroke=0, fill=0)
    ST.glow(cv, ctx, mx + 0.6, my, 2.2, C["dirt"], 0.92, 10)
    cv.restoreState()


def _nest(cv, ctx, f, rng):
    """Owlbear bed: a ring of torn branches, dead leaves, feathers and bones."""
    cx, cy = f["center"]
    R = float(f.get("radius", 1.2))
    ST.soft_shadow(cv, ctx, Point(cx, cy).buffer(R), 0.1, 0.12, 0.3, 0.4, 4)
    ST.fill(cv, ctx, Point(cx, cy).buffer(R * 0.95), H("#6b5433"))
    for _ in range(170):                           # leaf litter
        r, a = R * 0.9 * math.sqrt(rng.random()), rng.uniform(0, 2 * math.pi)
        x, y = cx + r * math.cos(a), cy + r * math.sin(a)
        _poly_pts(cv, ctx, _stone_poly(x, y, 0.075, 0.04, rng, rng.uniform(0, 3), 6, 0.2),
                  fill=rng.choice([H("#9a6a35"), H("#b58646"), H("#7d5a2e"), H("#8f8a4a"), H("#a8763c")]), alpha=0.95)
    for k in range(64):                            # branches woven round the rim
        a = 2 * math.pi * k / 64 + rng.uniform(-0.06, 0.06)
        r = R * rng.uniform(0.84, 1.06)
        t = a + math.pi / 2 + rng.uniform(-0.45, 0.45)
        ln = rng.uniform(0.3, 0.6)
        x, y = cx + r * math.cos(a), cy + r * math.sin(a)
        p, q = (x - ln / 2 * math.cos(t), y - ln / 2 * math.sin(t)), (x + ln / 2 * math.cos(t), y + ln / 2 * math.sin(t))
        N.polyline(cv, ctx, [p, q], C["ink"], 4.4, 0.9)
        N.polyline(cv, ctx, [p, q], rng.choice(THATCH), 3.0)
    for _ in range(9):                             # shed feathers
        r, a = R * rng.uniform(0.1, 1.25), rng.uniform(0, 2 * math.pi)
        x, y, t = cx + r * math.cos(a), cy + r * math.sin(a), rng.uniform(0, 2 * math.pi)
        ux, uy = math.cos(t), math.sin(t)
        q = [(x - ux * 0.17, y - uy * 0.17), (x - uy * 0.045, y + ux * 0.045), (x + ux * 0.15, y + uy * 0.15),
             (x + uy * 0.045, y - ux * 0.045)]
        _poly_pts(cv, ctx, q, fill=rng.choice([H("#e8dfcb"), H("#c9b48e"), H("#8f7450")]), stroke=C["ink"], lw=0.5)
        N.polyline(cv, ctx, [(x - ux * 0.24, y - uy * 0.24), q[2]], C["ink"], 0.4, 0.8)


# ------------------------------------------------------------ layer 03 set pieces
def draw_feature(cv, ctx, f):
    rng = rng_for(ctx.m.key, "ruinf%s" % f["name"])
    {"old_well": _old_well, "broken_stair": _stair, "fallen_wall": _fallen, "nest": _nest}[f["type"]](cv, ctx, f, rng)


def _old_well(cv, ctx, f, rng):
    c, r = cell(f["cells"][0])
    x, y = c + 0.5, r + 0.5
    ST.soft_shadow(cv, ctx, Point(x, y).buffer(0.45), 0.13, 0.17, 0.15, 0.45, 5)
    ST.fill(cv, ctx, Point(x, y).buffer(0.45), CORE)
    n = 11
    for k in range(n):
        if k == 3:                                 # a stone has dropped out of the rim
            continue
        a0, a1 = 360.0 * k / n + 2, 360.0 * (k + 1) / n - 2
        q = O.arc_points((x, y), 0.46, a0, a1, 9) + O.arc_points((x, y), 0.29, a1, a0, 9)
        _poly_pts(cv, ctx, q, fill=rng.choice(STONE_TONES), stroke=C["ink"], lw=0.9)
    hole = Point(x, y).buffer(0.28)
    ST.fill(cv, ctx, hole, H("#1f2a30"))
    ST.fill(cv, ctx, O.fix(hole.intersection(translate(hole, 0.12, 0.13))), H("#3f6a7c"), 0.8)
    ST.fill(cv, ctx, Point(x + 0.09, y + 0.1).buffer(0.05), WHITE, 0.5)
    N.stroke_geom(cv, ctx, hole, C["ink"], 1.0)
    for d, w in ((0.0, 0.1), (0.13, 0.05)):        # rotten windlass beam across the rim
        g = rotate(box(x - 0.5, y - w / 2 + d, x + 0.42, y + w / 2 + d), -24, origin=(x, y))
        ST.fill(cv, ctx, translate(g, 0.04, 0.05), ST.SHADOW, 0.4)
        ST.fill(cv, ctx, g, WOOD_DARK if w < 0.08 else WOOD)
        N.stroke_geom(cv, ctx, g, C["ink"], 0.7)


def _stair(cv, ctx, f, rng):
    """Curved stair climbing the inside of a round wall and stopping in the air:
    treads widen in tone as they rise, the last ones are cracked and hanging."""
    ctr, (r0, r1) = f["center"], f["radii"]
    a0, a1 = f["from"], f["to"]                    # foot -> broken head
    n = int(f.get("steps", 12))
    whole = O.arc_band(ctr, (r0, r1), a0, a1)
    ST.soft_shadow(cv, ctx, whole, 0.2, 0.25, 0.25, 0.5, 6)
    for k in range(n):
        b0, b1 = a0 + (a1 - a0) * k / n, a0 + (a1 - a0) * (k + 1) / n
        t = k / (n - 1.0)
        inner = r0 + (rng.uniform(0.04, 0.12) if k < n - 3 else rng.uniform(0.2, 0.45))
        g = O.arc_band(ctr, (inner, r1), b0, b1)
        ST.fill(cv, ctx, translate(g, 0.06 + 0.12 * t, 0.08 + 0.14 * t), ST.SHADOW, 0.25)
        ST.fill(cv, ctx, g, H("#a99f8a"))
        ST.fill(cv, ctx, g, WHITE, 0.45 * t)
        edge = [O.arc_points(ctr, r, b0, b0 + 0.01)[0] for r in (inner, r1)]
        N.stroke_geom(cv, ctx, g, C["ink"], 0.9)
        N.polyline(cv, ctx, edge, C["ink"], 1.7)
        if k >= n - 4:                             # cracks near the broken head
            m0 = O.arc_points(ctr, r1 - 0.1, (b0 + b1) / 2, (b0 + b1) / 2 + 0.01)[0]
            m1 = O.arc_points(ctr, inner + 0.1, b0 + (b1 - b0) * rng.uniform(0.2, 0.8), b1)[0]
            N.polyline(cv, ctx, ST.wobble([m0, m1], rng, 0.05), C["ink"], 0.8, 0.8)
    for _ in range(9):                             # treads that already fell
        a = a1 + (a1 - a0) / abs(a1 - a0) * rng.uniform(2, 24)
        x, y = O.arc_points(ctr, rng.uniform(r0 - 0.2, r1 - 0.1), a, a + 0.01)[0]
        _block(cv, ctx, x, y, rng.uniform(0.16, 0.36), rng.uniform(0.12, 0.22), rng.uniform(0, 180), rng)
    # arrow up the stair
    N.polyline(cv, ctx, O.arc_points(ctr, (r0 + r1) / 2, a0 + (a1 - a0) * 0.06, a0 + (a1 - a0) * 0.62), C["ink"], 1.2, 0.75)
    tip = O.arc_points(ctr, (r0 + r1) / 2, a0 + (a1 - a0) * 0.62, a0 + (a1 - a0) * 0.68)
    ux, uy = tip[-1][0] - tip[0][0], tip[-1][1] - tip[0][1]
    d = math.hypot(ux, uy) or 1
    ux, uy = ux / d * 0.2, uy / d * 0.2
    x, y = tip[0]
    _poly_pts(cv, ctx, [(x + ux, y + uy), (x - uy * 0.55, y + ux * 0.55), (x + uy * 0.55, y - ux * 0.55)], fill=C["ink"],
              alpha=0.8)


def _fallen(cv, ctx, f, rng):
    """Slabs of the toppled tower, still coursed, lying where they fell:
    `slabs: [[x, y, length, width, angle], ...]`."""
    for x, y, ln, wd, ang in f["slabs"]:
        t = math.radians(ang)
        ux, uy = math.cos(t), math.sin(t)

        def P(u, v):
            bow = 0.22 * (1 - (2 * u / ln) ** 2)    # the wall was round: slabs are bowed
            return x + ux * u - uy * (v + bow), y + uy * u + ux * (v + bow)

        rows = max(2, int(round(wd / 0.3)))
        poly = [P(-ln / 2 + ln * k / 8, -wd / 2) for k in range(9)] + [P(ln / 2 - ln * k / 8, wd / 2) for k in range(9)]
        g = O.fix(Polygon(poly))
        ST.soft_shadow(cv, ctx, g, 0.16, 0.2, 0.2, 0.5, 5)
        ST.fill(cv, ctx, g, CORE)
        for j in range(rows):
            u = -ln / 2 - (rng.uniform(0, 0.25) if j % 2 else 0)
            v0, v1 = -wd / 2 + wd * j / rows, -wd / 2 + wd * (j + 1) / rows
            while u < ln / 2 - 0.05:
                bl = rng.uniform(0.36, 0.6)
                a, b = max(u, -ln / 2 - 0.12), min(u + bl, ln / 2 + 0.12)
                u += bl
                if b - a < 0.1 or (min(a + ln / 2, ln / 2 - b) < 0.3 and rng.random() < 0.35):
                    continue
                q = [P(a + 0.012, v0 + 0.012), P(b - 0.012, v0 + 0.012), P(b - 0.012, v1 - 0.012), P(a + 0.012, v1 - 0.012)]
                _poly_pts(cv, ctx, q, fill=rng.choice(STONE_TONES), stroke=C["ink"], lw=0.8)
                p = O.fix(Polygon(q))
                ST.fill(cv, ctx, O.fix(p.difference(translate(p, -0.05, -0.05))), ST.SHADOW, 0.22)
                ST.fill(cv, ctx, O.fix(p.difference(translate(p, 0.04, 0.04))), WHITE, 0.25)
        for _ in range(int(ln * 4)):
            px, py = P(rng.uniform(-ln / 2 - 0.3, ln / 2 + 0.3), rng.choice((-1, 1)) * (wd / 2 + rng.uniform(0.02, 0.3)))
            _block(cv, ctx, px, py, rng.uniform(0.1, 0.25), rng.uniform(0.08, 0.17), rng.uniform(0, 180), rng)


# ------------------------------------------------------------ layer 05: turf over the den
def draw_tops(cv, ctx):
    for kind, g, spec, idx in N.art(ctx.m):
        if spec.get("render") != "den":
            continue
        rng = rng_for(ctx.m.key, "dentop")
        mx, my = spec["mouth"]
        rock = O.union([a for k, a, sp, i in N.art(ctx.m) if sp.get("render") == "crag"])
        top = O.fix(rock.buffer(-0.3).difference(box(mx - float(spec.get("open", 1.1)), my - 3, mx + 4, my + 3)))
        ST.soft_shadow(cv, ctx, top, 0.4, 0.3, 0.3, 0.6, 6)
        ST.fill(cv, ctx, top, H("#c3baa6"))
        turf = O.fix(top.buffer(-0.12))
        ST.fill(cv, ctx, turf, TIER[5])
        for x, y in _points_in(turf, int(turf.area * 0.8), rng):      # mottled like the hill
            ST.fill(cv, ctx, O.fix(Polygon(_stone_poly(x, y, rng.uniform(0.3, 0.8), rng.uniform(0.2, 0.5), rng,
                                                       rng.uniform(0, 3), 9, 0.3)).intersection(turf)),
                    rng.choice([C["grass_dark"], H("#dbe6a0")]), 0.14)
        ST.edge_wash(cv, ctx, turf, C["grass_dark"], 0.5, 0.45, 5)
        ST.ink_outline(cv, ctx, top, rng, 1.6, C["ink"], 0.95, 0.03)
        ST.grass_blades(cv, ctx, turf, rng, outward=True, every=0.18)
        for x, y in _points_in(turf, int(turf.area * 2), rng):
            S.tuft(cv, *ctx.P(x, y), ctx.s, rng)
        for x, y in _points_in(turf.buffer(-0.3), 16, rng):
            S.boulder(cv, *ctx.P(x, y), ctx.s, rng, r=rng.uniform(0.12, 0.28))


# ------------------------------------------------------------ layer 06 / 07
def draw_elevation(cv, ctx, arrow):
    """Contours of every hill tier, 5 ft apart, with labels and downhill arrows."""
    from maplib.text import FONT_B, halo_text
    m = ctx.m
    tiers = [(sp["ft"], g) for k, g, sp, i in N.art(m) if sp.get("render") == "tier"]
    if not tiers:
        return
    rock = O.union([g for k, g, sp, i in N.art(m) if sp.get("render") in ("crag", "den")])
    for ft, g in tiers:
        ring = g.exterior.difference(rock)
        for ln in getattr(ring, "geoms", [ring]):
            N.polyline(cv, ctx, list(ln.coords), C["paper"], 4.2 if ft % 10 == 0 else 3.2, 0.7)
            N.polyline(cv, ctx, list(ln.coords), C["bank_line"], 2.4 if ft % 10 == 0 else 1.3)
        c = g.centroid
        for a in (-62, 28, 118, 205):              # label where a ray from the centre meets the contour
            ray = LineString([(c.x, c.y), (c.x + 60 * math.cos(math.radians(a)), c.y + 60 * math.sin(math.radians(a)))])
            hit = ray.intersection(g.exterior)
            hit = list(getattr(hit, "geoms", [hit]))[-1]
            if not hit.is_empty and not rock.buffer(0.4).contains(hit):
                halo_text(cv, *ctx.P(hit.x, hit.y + 0.07), "+%d ft" % ft, size=11, font=FONT_B, align="center")
    cv.setStrokeColor(C["ink_soft"])
    cv.setFillColor(C["ink_soft"])
    cv.setLineWidth(1.2)
    low, high = tiers[0][1], tiers[-1][1]
    for k in range(16):
        p = high.exterior.interpolate((k + 0.3) / 16.0, normalized=True)
        q = low.exterior.interpolate(low.exterior.project(p))
        if LineString([p, q]).intersects(rock):
            continue
        arrow(cv, ctx, p.x + (q.x - p.x) * 0.3, p.y + (q.y - p.y) * 0.3, p.x + (q.x - p.x) * 0.72, p.y + (q.y - p.y) * 0.72)


def draw_dusk(cv, ctx):
    """Low sun in the west: long shadows to the east and an amber edge."""
    m = ctx.m
    solid = O.union([g for k, g, sp, i in N.art(m) if k == "wall_high"])
    for k in range(5):
        ST.fill(cv, ctx, O.fix(translate(solid, 0.5 + 0.55 * k, 0.12 + 0.1 * k).difference(solid)), DUSK, 0.13)
    for gy, gx, R, *_ in N.tree_items(m):
        ST.fill(cv, ctx, LineString([(gx, gy), (gx + 2.4 * R + 0.8, gy + 0.5)]).buffer(R * 0.7), DUSK, 0.14)
    a = 0.032
    for k in range(12):                            # amber light fading eastward
        ST.fill(cv, ctx, box(-1, -1, 4 + 2.6 * k, 35), H("#ff8a3c"), a)


# ------------------------------------------------------------ legend
def legend_items(cv, ctx, sq):
    s = ctx.s
    used = set(ctx.m.kind.values())
    out = []

    def wall(x, y, tones, h, lw):
        for j in range(2):
            for k in range(3):
                q = [(x + (-0.3 + 0.2 * k + dx) * s, y + (-h + h * j + dy) * s)
                     for dx, dy in ((0.01, 0.01), (0.19, 0.01), (0.19, h - 0.01), (0.01, h - 0.01))]
                shape(cv, q, fill=tones[(j + k) % len(tones)], lw=lw, s=s)

    if "wall_high" in used:
        out.append(("Standing wall (8 ft or more): blocks movement, three-quarters cover",
                    lambda x, y: wall(x, y, STONE_TONES, 0.24, 1.4)))
    if "wall_low" in used:
        out.append(("Broken wall (3 ft, mossy): half cover, difficult to climb over",
                    lambda x, y: wall(x, y, OLD_TONES[:2] + [MOSS], 0.13, 0.7)))
    if "rubble" in used:
        out.append(("Rubble: difficult terrain", lambda x, y: [
            shape(cv, [(x + (dx + a) * s, y + (dy + b) * s) for a, b in ((-0.09, -0.06), (0.08, -0.08), (0.1, 0.05), (-0.07, 0.08))],
                  fill=STONE_TONES[k % 5], lw=0.7, s=s)
            for k, (dx, dy) in enumerate(((-0.2, -0.12), (0.02, -0.17), (0.2, -0.05), (-0.1, 0.08), (0.13, 0.15)))]))
    if "undergrowth" in used and "wall_high" in used:
        out.append(("Undergrowth: difficult terrain", lambda x, y: sq(cv, x, y, s, C["undergrowth"])))
    return out
