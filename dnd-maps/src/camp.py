"""Camp art (#44): a waist-high stake palisade (terrain `render: stakes`), the
set pieces of layer 03 (`tent`, `lookout`, `wagon`, `horse_line`, `pen`,
`fire_pit`), tent canvas on layer 05, the lookout height on layer 06 and
firelight on layer 07.

Tents are drawn cut open on layer 03 (canvas walls, floor, bedding), so figures
and DM markers inside them stay visible; layer 05 closes them. All geometry is
in continuous grid units (x east, y south); `ctx.P` maps to PDF points."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, translate
from shapely.geometry import LineString, MultiPoint, Point, Polygon, box

import natural as N
from maplib import organic as O
from maplib import style as ST
from maplib.grid import cell, region, rng_for
from maplib.palette import C
from mapdata import TERRAIN
from structures import _barrel, _crate, shape, xf, lrect
from wild import _poly_pts

H = HexColor
WHITE = Color(1, 1, 1)
WOOD, WOOD_DARK, WOOD_LIGHT = H("#a67c4e"), H("#6e4b2a"), H("#c79e6c")
CANVAS = {   # base, stripe, shaded
    "canvas": (H("#d9c9a3"), H("#c6b388"), H("#a08d66")),
    "hide": (H("#b58f63"), H("#a37d53"), H("#7c5c3a")),
    "red": (H("#e4d6b4"), H("#a8483a"), H("#93805c")),
}
FLOOR = H("#8f7a55")
ROPE = H("#e9dfc4")
STRAW = [H("#d8b960"), H("#c4a24a"), H("#e6cf86")]
BLANKET = [H("#8d4437"), H("#4f6d8c"), H("#6b7f4a"), H("#7b6188"), H("#a8803a")]
IRON = H("#4c4d52")
NIGHT = Color(0.05, 0.07, 0.20)

FEATURES = ("tent", "lookout", "wagon", "horse_line", "pen", "fire_pit")


def _rect(f):
    c0, r0, c1, r1 = region(f["rect"])
    return float(c0), float(r0), float(c1 + 1), float(r1 + 1)


def draw_feature(cv, ctx, f):
    rng = rng_for(ctx.m.key, "camp%s" % f["name"])
    {"tent": _tent, "lookout": _lookout, "wagon": _wagon, "horse_line": _horse_line, "pen": _pen,
     "fire_pit": _fire_pit}[f["type"]](cv, ctx, f, rng)


def _dot(cv, ctx, x, y, r, fill, stroke=None, lw=0.6, alpha=1.0):
    ST.fill(cv, ctx, Point(x, y).buffer(r, resolution=8), fill, alpha)
    if stroke is not None:
        N.stroke_geom(cv, ctx, Point(x, y).buffer(r, resolution=8), stroke, lw)


def _post(cv, ctx, x, y, r, rng):
    _dot(cv, ctx, x + 0.05, y + 0.06, r, ST.SHADOW, alpha=0.3)
    _dot(cv, ctx, x, y, r, WOOD, C["ink"], 0.8)
    _dot(cv, ctx, x - r * 0.25, y - r * 0.25, r * 0.4, WOOD_LIGHT, alpha=0.8)


def _beam(cv, ctx, a, b, w, fill=WOOD, lw=0.7):
    g = LineString([a, b]).buffer(w / 2, cap_style=2)
    ST.fill(cv, ctx, translate(g, 0.05, 0.06), ST.SHADOW, 0.25)
    ST.fill(cv, ctx, g, fill)
    N.stroke_geom(cv, ctx, g, C["ink"], lw)


# ------------------------------------------------------------ packed dirt (terrain)
def draw_packed(cv, ctx, idx, lowink):
    """All `render: packed` areas as one patch of dirt, without inner edges;
    drawn once, at the last such area."""
    areas = [(i, g) for _, g, spec, i in N.art(ctx.m) if spec.get("render") == "packed"]
    if idx != areas[-1][0]:
        return
    g = O.union([a for _, a in areas])
    if lowink:
        from layers import _hatch
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.9)
        _hatch(cv, ctx, N.gpath(cv, ctx, g), "dots", C["lowink_hatch"], lw=0.5, geom=g)
        return
    rng = rng_for(ctx.m.key, "packed")
    ST.fill(cv, ctx, O.fix(g.buffer(0.18).difference(g)), C["grass_dark"], 0.35)
    ST.fill(cv, ctx, g, C["dirt"])
    ST.edge_wash(cv, ctx, g, C["dirt_dark"], 0.45, 0.45, 5)
    ST.dashes(cv, ctx, g, rng, 2.4)
    ST.grass_blades(cv, ctx, g, rng, outward=False, every=0.2)


# ------------------------------------------------------------ stake palisade (terrain)
def draw_stakes(cv, ctx, g, spec, idx, lowink):
    """Sharpened stakes on a low earth bank, leaning away from `inside`."""
    rng = rng_for(ctx.m.key, "stakes%d" % idx)
    ix, iy = spec.get("inside", [23, 17])
    spine = LineString(O.curve_spine(spec["curve"]))
    L = spine.length

    def at(k):
        p, q = spine.interpolate(k), spine.interpolate(min(L, k + 0.05))
        o = spine.interpolate(max(0, k - 0.05))
        tx, ty = q.x - o.x, q.y - o.y
        d = math.hypot(tx, ty) or 1
        nx, ny = -ty / d, tx / d
        if (p.x - ix) * nx + (p.y - iy) * ny < 0:
            nx, ny = -nx, -ny
        return p.x, p.y, tx / d, ty / d, nx, ny

    if not lowink:
        ST.soft_shadow(cv, ctx, g, 0.08, 0.12, 0.3, 0.3, 4)
        ST.fill(cv, ctx, g, C["dirt_dark"], 0.8)
        ST.edge_wash(cv, ctx, g, C["mud"], 0.3, 0.45, 4)
        ST.grass_blades(cv, ctx, g, rng, outward=False, every=0.24)
        ST.dashes(cv, ctx, g, rng, 2.0, C["bank_line"], 0.5)
    ink = C["lowink_line"] if lowink else C["ink"]
    stakes = []
    k = 0.12
    while k < L - 0.05:
        x, y, tx, ty, nx, ny = at(k)
        lean = rng.uniform(-0.16, 0.16)
        ux, uy = nx + tx * lean, ny + ty * lean
        ln, w = rng.uniform(0.62, 0.8), rng.uniform(0.065, 0.085)
        bx, by = x - nx * 0.3, y - ny * 0.3
        sx, sy = -uy, ux
        tip = (bx + ux * ln, by + uy * ln)
        sh = (bx + ux * ln * 0.72, by + uy * ln * 0.72)
        body = [(bx + sx * w, by + sy * w), (sh[0] + sx * w, sh[1] + sy * w), tip,
                (sh[0] - sx * w, sh[1] - sy * w), (bx - sx * w, by - sy * w)]
        cut = [body[1], tip, body[3]]
        stakes.append((by, body, cut))
        k += rng.uniform(0.21, 0.27)
    if not lowink:
        for _, body, _ in stakes:
            ST.fill(cv, ctx, translate(Polygon(body), 0.09, 0.11), ST.SHADOW, 0.3)
    for _, body, cut in sorted(stakes, key=lambda t: t[0]):
        _poly_pts(cv, ctx, body, fill=C["paper"] if lowink else rng.choice([WOOD, H("#99704a"), H("#b0875a")]),
                  stroke=ink, lw=0.7)
        if not lowink:
            _poly_pts(cv, ctx, cut, fill=H("#e3c795"), stroke=ink, lw=0.6)
    # binding rail along the foot of the stakes, in lengths
    k = 0.0
    while k < L - 0.3:
        e = min(L, k + rng.uniform(1.6, 2.4))
        pts = []
        for i in range(7):
            x, y, tx, ty, nx, ny = at(k + (e - k) * i / 6)
            pts.append((x - nx * 0.14, y - ny * 0.14))
        rail = LineString(pts).buffer(0.05, cap_style=2)
        ST.fill(cv, ctx, rail, C["paper"] if lowink else WOOD_DARK)
        N.stroke_geom(cv, ctx, rail, ink, 0.6)
        for j in (0, 6):
            _dot(cv, ctx, *pts[j], 0.07, C["paper"] if lowink else ROPE, ink, 0.5)
        k = e


# ------------------------------------------------------------ tents
def tent_frame(f):
    """(F, W, D): F(u, v) maps the tent's own frame to the grid: u across
    (0..W), v from the back wall (0) to the door wall (D)."""
    x0, y0, x1, y1 = _rect(f)
    side = f.get("door", "s")
    if side in "ns":
        W, D = x1 - x0, y1 - y0
        return (lambda u, v: (x0 + u, y0 + v if side == "s" else y1 - v)), W, D
    W, D = y1 - y0, x1 - x0
    return (lambda u, v: (x0 + v if side == "e" else x1 - v, y0 + u)), W, D


INSET = 0.1          # canvas stays inside the footprint
WALL = 0.2           # drawn width of a canvas wall
FLAP = 0.95          # door opening, squares


def _tent(cv, ctx, f, rng):
    F, W, D = tent_frame(f)
    base, stripe, shade = CANVAS[f.get("canvas", "canvas")]
    x0, y0, x1, y1 = _rect(f)
    outer = box(x0 + INSET, y0 + INSET, x1 - INSET, y1 - INSET)
    inner = outer.buffer(-WALL, join_style=2)
    ST.soft_shadow(cv, ctx, outer, 0.22, 0.28, 0.3, 0.42, 6)
    # guy ropes and pegs
    pegs = []
    for v in (INSET + 0.05, D - INSET - 0.05):
        pegs += [((INSET, v), (-0.32, v + (0.22 if v > D / 2 else -0.22))),
                 ((W - INSET, v), (W + 0.32, v + (0.22 if v > D / 2 else -0.22)))]
    n = int(D) - 1
    for k in range(1, n + 1):
        v = D * k / (n + 1)
        pegs += [((INSET, v), (-0.35, v)), ((W - INSET, v), (W + 0.35, v))]
    for a, b in pegs:
        p, q = F(*a), F(*b)
        N.polyline(cv, ctx, [(p[0] + 0.05, p[1] + 0.07), (q[0] + 0.03, q[1] + 0.04)], ST.SHADOW, 1.2, 0.3)
        N.polyline(cv, ctx, [p, q], ROPE, 1.1)
        _dot(cv, ctx, *q, 0.05, WOOD_DARK, C["ink"], 0.5)
    # floor
    ST.fill(cv, ctx, outer, FLOOR)
    ST.dashes(cv, ctx, inner, rng, 3.0, C["bank_line"], 0.35)
    _furnish(cv, ctx, f, F, W, D, rng)
    # shade falling in from the lit walls (north and west)
    ST.fill(cv, ctx, O.fix(inner.difference(translate(inner, 0.16, 0.18))), ST.SHADOW, 0.32)
    # canvas walls with a door gap
    u0, u1 = W / 2 - FLAP / 2, W / 2 + FLAP / 2
    gap = MultiPoint([F(u0, D - INSET - WALL - 0.05), F(u1, D)]).envelope
    wall = O.fix(outer.difference(inner).difference(gap))
    ST.fill(cv, ctx, wall, base)
    cv.saveState()
    cv.clipPath(N.gpath(cv, ctx, wall), stroke=0, fill=0)
    ring = outer.exterior
    k = 0.0
    while k < ring.length:                    # folds, or stripes on the captain's canvas
        p, q = ring.interpolate(k), ring.interpolate(min(ring.length, k + 0.14))
        inn = [(p.x, p.y), (q.x, q.y)]
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        far = [(a + (cx - a) * 0.3, b + (cy - b) * 0.3) for a, b in inn]
        _poly_pts(cv, ctx, [inn[0], inn[1], far[1], far[0]], fill=stripe, alpha=0.95)
        k += 0.34
    cv.restoreState()
    ST.fill(cv, ctx, O.fix(wall.intersection(box(x0, y1 - INSET - WALL, x1, y1)
                                             .union(box(x1 - INSET - WALL, y0, x1, y1)))), shade, 0.4)
    ST.ink_outline(cv, ctx, wall, rng, 1.2, C["ink"], 0.95, 0.008)
    # flaps tied back outside the door
    for u, d in ((u0, -1), (u1, 1)):
        _poly_pts(cv, ctx, [F(u, D - INSET), F(u + d * 0.34, D - INSET), F(u + d * 0.16, D + 0.3), F(u, D + 0.16)],
                  fill=base, stroke=C["ink"], lw=0.9)
        N.polyline(cv, ctx, [F(u + d * 0.05, D), F(u + d * 0.14, D + 0.2)], shade, 0.8)
    for v in (INSET + WALL / 2, D - INSET - WALL / 2):     # ridge pole ends
        if v < D / 2:
            _post(cv, ctx, *F(W / 2, v), 0.075, rng)


def _bedroll(cv, ctx, F, u, v, rng, ln=1.15, w=0.44):
    """Bedroll with its head at v (toward the back wall), unrolled doorward."""
    j = rng.uniform(-0.05, 0.05)
    q = [F(u - w / 2 + j, v), F(u + w / 2 + j, v), F(u + w / 2 - j, v + ln), F(u - w / 2 - j, v + ln)]
    ST.fill(cv, ctx, translate(Polygon(q), 0.05, 0.06), ST.SHADOW, 0.3)
    _poly_pts(cv, ctx, q, fill=H("#cdbd97"), stroke=C["ink"], lw=0.7)
    col = rng.choice(BLANKET)
    t = rng.uniform(0.34, 0.48)
    _poly_pts(cv, ctx, [F(u - w / 2 - 0.02, v + t), F(u + w / 2 + 0.02, v + t + rng.uniform(-0.08, 0.08)),
                        F(u + w / 2 + 0.02, v + ln + 0.02), F(u - w / 2 - 0.02, v + ln + 0.02)],
              fill=col, stroke=C["ink"], lw=0.7)
    for k in (0.62, 0.86):
        N.polyline(cv, ctx, [F(u - w / 2 + 0.05, v + ln * k), F(u + w / 2 - 0.08, v + ln * k + 0.05)], C["ink"], 0.5,
                   0.4)
    _poly_pts(cv, ctx, [F(u - 0.13, v + 0.06), F(u + 0.13, v + 0.05), F(u + 0.14, v + 0.26), F(u - 0.12, v + 0.27)],
              fill=H("#ece3cb"), stroke=C["ink"], lw=0.5)


def _furnish(cv, ctx, f, F, W, D, rng):
    kind = f.get("furnish", "crew")
    s = ctx.s
    edge = INSET + WALL
    if kind == "crew":
        n = int(f.get("beds", max(2, int(W))))
        for i in range(n):
            _bedroll(cv, ctx, F, edge + (W - 2 * edge) * (i + 0.5) / n, edge + 0.08, rng, min(1.15, D - 2 * edge - 0.25))
        if D >= 3:                             # packs and a lantern by the door
            for u in (edge + 0.3, W - edge - 0.3):
                ST.fill(cv, ctx, Point(F(u, D - edge - 0.35)).buffer(0.17), rng.choice(BLANKET))
                N.stroke_geom(cv, ctx, Point(F(u, D - edge - 0.35)).buffer(0.17), C["ink"], 0.7)
    elif kind == "stores":
        for u, v in ((edge + 0.3, edge + 0.3), (edge + 0.75, edge + 0.27), (edge + 0.28, edge + 0.8)):
            _crate(cv, *ctx.P(*F(u, v)), s, rng, 0.19)
        for u, v in ((W - edge - 0.25, edge + 0.28), (W - edge - 0.25, edge + 0.68)):
            _barrel(cv, *ctx.P(*F(u, v)), s, 0.18)
    elif kind == "captain":
        # rug
        q = [F(0.75, 1.0), F(W - 0.55, 1.0), F(W - 0.55, D - 0.75), F(0.75, D - 0.75)]
        _poly_pts(cv, ctx, q, fill=H("#7d2f2c"), stroke=C["ink"], lw=0.8)
        c = Polygon(q).centroid
        for k, col in ((0.86, H("#d3a74a")), (0.8, H("#7d2f2c")), (0.45, H("#c79a45")), (0.36, H("#4a5f78"))):
            _poly_pts(cv, ctx, [(c.x + (x - c.x) * k, c.y + (y - c.y) * k) for x, y in q], fill=col)
        # cot along the back wall
        _poly_pts(cv, ctx, [F(edge + 0.05, edge + 0.05), F(edge + 1.45, edge + 0.05), F(edge + 1.45, edge + 0.62),
                            F(edge + 0.05, edge + 0.62)], fill=WOOD_DARK, stroke=C["ink"], lw=0.8)
        _poly_pts(cv, ctx, [F(edge + 0.45, edge + 0.1), F(edge + 1.4, edge + 0.1), F(edge + 1.4, edge + 0.57),
                            F(edge + 0.45, edge + 0.57)], fill=H("#5d6f45"), stroke=C["ink"], lw=0.6)
        _poly_pts(cv, ctx, [F(edge + 0.1, edge + 0.12), F(edge + 0.38, edge + 0.12), F(edge + 0.38, edge + 0.55),
                            F(edge + 0.1, edge + 0.55)], fill=H("#efe6cf"), stroke=C["ink"], lw=0.5)
        # map table with a candle
        a, b = W - edge - 0.62, D - edge - 1.25
        t = [F(a, b), F(a + 0.58, b), F(a + 0.58, b + 0.95), F(a, b + 0.95)]
        ST.fill(cv, ctx, translate(Polygon(t), 0.08, 0.1), ST.SHADOW, 0.35)
        _poly_pts(cv, ctx, t, fill=WOOD, stroke=C["ink"], lw=0.9)
        _poly_pts(cv, ctx, [F(a + 0.1, b + 0.12), F(a + 0.5, b + 0.16), F(a + 0.47, b + 0.7), F(a + 0.08, b + 0.66)],
                  fill=H("#efe2bd"), stroke=C["ink"], lw=0.5)
        N.polyline(cv, ctx, [F(a + 0.16, b + 0.25), F(a + 0.28, b + 0.38), F(a + 0.24, b + 0.5), F(a + 0.4, b + 0.6)],
                   H("#a8483a"), 0.9, dash=(2, 1.5))
        _dot(cv, ctx, *F(a + 0.3, b + 0.83), 0.16, H("#fde58a"), alpha=0.5)
        _dot(cv, ctx, *F(a + 0.3, b + 0.83), 0.045, H("#fff4c4"), C["ink"], 0.5)
        _dot(cv, ctx, *F(a - 0.22, b + 0.5), 0.14, WOOD_LIGHT, C["ink"], 0.7)            # stool


def draw_tops(cv, ctx):
    """Layer 05: closed canvas over every tent."""
    for f in ctx.m.features:
        if f["type"] != "tent":
            continue
        rng = rng_for(ctx.m.key, "canvas%s" % f["name"])
        F, W, D = tent_frame(f)
        base, stripe, shade = CANVAS[f.get("canvas", "canvas")]
        lo, wd, dd = INSET, W - INSET, D - INSET
        outer = Polygon([F(lo, lo), F(wd, lo), F(wd, dd), F(lo, dd)])
        ST.soft_shadow(cv, ctx, outer, 0.24, 0.3, 0.3, 0.45, 6)
        hip = 0.42 * min(W, D) / 2                 # sloped back wall
        r0, r1 = F(W / 2, lo + hip), F(W / 2, dd)
        faces = [[F(lo, lo), r0, r1, F(lo, dd)], [F(wd, lo), r0, r1, F(wd, dd)], [F(lo, lo), F(wd, lo), r0]]
        c = outer.centroid
        for q in faces:
            g = O.fix(Polygon(q))
            ST.fill(cv, ctx, g, base)
            dx, dy = g.centroid.x - c.x, g.centroid.y - c.y
            d = math.hypot(dx, dy) or 1
            face = -(dx / d * ST.LIGHT_DIR[0] + dy / d * ST.LIGHT_DIR[1])
            cv.saveState()
            cv.clipPath(N.gpath(cv, ctx, g), stroke=0, fill=0)
            v = lo
            while v < dd:                          # cloth widths across the ridge
                sw = 0.3 if f.get("canvas") == "red" else 0.05
                _poly_pts(cv, ctx, [F(lo, v), F(wd, v), F(wd, v + sw), F(lo, v + sw)], fill=stripe, alpha=0.95)
                v += 0.6
            cv.restoreState()
            ST.fill(cv, ctx, g, ST.SHADOW if face > 0 else WHITE, 0.24 * abs(face))
            for _ in range(4):                     # sag lines from the ridge
                v = rng.uniform(lo + hip, dd)
                e = q[0] if rng.random() < 0.5 else q[-1]
                p = F(W / 2, v)
                m = ((p[0] + e[0]) / 2 + rng.uniform(-0.1, 0.1), (p[1] + e[1]) / 2 + rng.uniform(-0.1, 0.1))
                N.polyline(cv, ctx, [p, m], shade, 0.7, 0.55)
            ST.ink_outline(cv, ctx, g, rng, 1.1, C["ink"], 0.9, 0.012)
        N.polyline(cv, ctx, [r0, r1], C["ink"], 1.8)
        _poly_pts(cv, ctx, [F(W / 2 - 0.36, dd), F(W / 2 + 0.36, dd), F(W / 2, dd - 0.5)], fill=H("#2b2118"),
                  stroke=C["ink"], lw=0.9)
        for d in (-1, 1):
            _poly_pts(cv, ctx, [F(W / 2 + d * 0.36, dd), F(W / 2 + d * 0.08, dd - 0.4), F(W / 2 + d * 0.5, dd + 0.2)],
                      fill=base, stroke=C["ink"], lw=0.8)
        _dot(cv, ctx, *r1, 0.05, WOOD_DARK, C["ink"], 0.6)
        if f.get("canvas") == "red":               # pennant on the ridge
            p = F(W / 2, lo + hip)
            N.polyline(cv, ctx, [p, (p[0] + 0.05, p[1] - 0.5)], WOOD_DARK, 1.8)
            _poly_pts(cv, ctx, [(p[0] + 0.05, p[1] - 0.5), (p[0] + 0.62, p[1] - 0.36), (p[0] + 0.04, p[1] - 0.2)],
                      fill=H("#8e2f2a"), stroke=C["ink"], lw=0.7)


# ------------------------------------------------------------ lookout
def _lookout(cv, ctx, f, rng):
    x0, y0, x1, y1 = _rect(f)
    deck = box(x0 + 0.05, y0 + 0.05, x1 - 0.05, y1 - 0.05)
    ST.soft_shadow(cv, ctx, deck, 0.5, 0.62, 0.35, 0.5, 8)      # 10 ft up: long shadow
    side = f.get("ladder", "s")
    lx = x0 + float(f.get("ladder_at", 0.5))
    ly = y0 + float(f.get("ladder_at", 0.5))
    # ladder foot stands in the next square
    a, b = {"s": ((lx, y1 - 0.1), (lx, y1 + 0.8)), "n": ((lx, y0 + 0.1), (lx, y0 - 0.8)),
            "e": ((x1 - 0.1, ly), (x1 + 0.8, ly)), "w": ((x0 + 0.1, ly), (x0 - 0.8, ly))}[side]
    dx, dy = b[0] - a[0], b[1] - a[1]
    L = math.hypot(dx, dy)
    nx, ny = -dy / L * 0.17, dx / L * 0.17
    for k in range(6):
        t = (k + 0.7) / 6.2
        p = (a[0] + dx * t, a[1] + dy * t)
        _beam(cv, ctx, (p[0] - nx, p[1] - ny), (p[0] + nx, p[1] + ny), 0.06, WOOD_LIGHT, 0.5)
    for sg in (-1, 1):
        _beam(cv, ctx, (a[0] + nx * sg, a[1] + ny * sg), (b[0] + nx * sg, b[1] + ny * sg), 0.075, WOOD, 0.6)
    # deck planks
    y = y0 + 0.05
    while y < y1 - 0.06:
        h = min(rng.uniform(0.2, 0.27), y1 - 0.05 - y)
        g = box(x0 + 0.05 - rng.uniform(0, 0.04), y, x1 - 0.05 + rng.uniform(0, 0.04), y + h)
        ST.fill(cv, ctx, g, rng.choice([WOOD, H("#b58a5a"), H("#9a7247"), H("#ab8253")]))
        for _ in range(3):
            gx = rng.uniform(x0 + 0.1, x1 - 0.7)
            gy = y + h * rng.uniform(0.25, 0.75)
            N.polyline(cv, ctx, [(gx, gy), (gx + rng.uniform(0.25, 0.6), gy + 0.01)], WOOD_DARK, 0.5, 0.6)
        N.stroke_geom(cv, ctx, g, C["ink"], 0.8)
        y += h
    # rail with a gap at the ladder head
    i = 0.12
    cs = {"n": ((x0 + i, y0 + i), (x1 - i, y0 + i)), "s": ((x0 + i, y1 - i), (x1 - i, y1 - i)),
          "w": ((x0 + i, y0 + i), (x0 + i, y1 - i)), "e": ((x1 - i, y0 + i), (x1 - i, y1 - i))}
    for sd, (p, q) in cs.items():
        if sd != side:
            _beam(cv, ctx, p, q, 0.1, WOOD_DARK, 0.7)
        elif sd in "ns":
            _beam(cv, ctx, (lx + 0.4, p[1]), q, 0.1, WOOD_DARK, 0.7)
        else:
            _beam(cv, ctx, (p[0], ly + 0.4), q, 0.1, WOOD_DARK, 0.7)
    for px, py in ((x0 + i, y0 + i), (x1 - i, y0 + i), (x0 + i, y1 - i), (x1 - i, y1 - i)):
        _post(cv, ctx, px, py, 0.12, rng)
    # alarm horn on its hook and a quiver of bolts against the rail
    hx, hy = x1 - 0.45, y0 + 0.36
    horn = [(hx - 0.16, hy - 0.05), (hx + 0.12, hy - 0.09), (hx + 0.14, hy + 0.09), (hx - 0.16, hy + 0.0)]
    _poly_pts(cv, ctx, horn, fill=H("#e6d8b4"), stroke=C["ink"], lw=0.7)
    q = rotate(box(x1 - 0.5, y1 - 0.62, x1 - 0.32, y1 - 0.25), 14)
    ST.fill(cv, ctx, q, H("#6a4026"))
    N.stroke_geom(cv, ctx, q, C["ink"], 0.7)
    for k in range(4):
        N.polyline(cv, ctx, [(x1 - 0.47 + k * 0.045, y1 - 0.6), (x1 - 0.47 + k * 0.05, y1 - 0.74)], H("#d8cfb8"), 1.1)


# ------------------------------------------------------------ stolen wagon
def _wagon(cv, ctx, f, rng):
    """2 x 3 wagon standing north-south with its shafts to the north."""
    x0, y0, x1, y1 = _rect(f)
    cx = (x0 + x1) / 2
    bed = box(x0 + 0.38, y0 + 0.95, x1 - 0.38, y1 - 0.1)
    for sx in (-0.34, 0.34):                       # shafts and crossbar
        _beam(cv, ctx, (cx + sx, y0 + 1.0), (cx + sx * 0.85, y0 + 0.08), 0.08, WOOD_DARK)
    _beam(cv, ctx, (cx - 0.4, y0 + 0.62), (cx + 0.4, y0 + 0.62), 0.07, WOOD_DARK)
    ST.soft_shadow(cv, ctx, bed, 0.24, 0.3, 0.25, 0.45, 5)
    for wy in (y0 + 1.4, y1 - 0.6):                # axles and wheels, seen edge on
        _beam(cv, ctx, (x0 + 0.12, wy), (x1 - 0.12, wy), 0.09, WOOD_DARK)
        for wx in (x0 + 0.2, x1 - 0.2):
            w = box(wx - 0.075, wy - 0.4, wx + 0.075, wy + 0.4)
            ST.fill(cv, ctx, translate(w, 0.08, 0.1), ST.SHADOW, 0.35)
            ST.fill(cv, ctx, w, H("#7d5733"))
            N.stroke_geom(cv, ctx, w, C["ink"], 0.9)
            _dot(cv, ctx, wx, wy, 0.07, IRON, C["ink"], 0.6)
    ST.fill(cv, ctx, bed, WOOD)
    bx0, by0, bx1, by1 = bed.bounds
    for k in range(1, 6):
        x = bx0 + (bx1 - bx0) * k / 6
        N.polyline(cv, ctx, [(x, by0), (x, by1)], WOOD_DARK, 0.7, 0.8)
    # load: crates, sacks, a barrel and a half-drawn tarpaulin
    s = ctx.s
    _crate(cv, *ctx.P(bx0 + 0.3, by0 + 0.35), s, rng, 0.2)
    _crate(cv, *ctx.P(bx1 - 0.33, by0 + 0.33), s, rng, 0.21)
    _barrel(cv, *ctx.P(bx1 - 0.28, by0 + 0.8), s, 0.18)
    for dx, dy in ((0.24, 0.8), (0.5, 0.92), (0.3, 1.08)):
        g = O.poly_outline(O.blob_points((bx0 + dx, by0 + dy), (0.18, 0.13), rng, 8, 0.15))
        ST.fill(cv, ctx, translate(g, 0.03, 0.04), ST.SHADOW, 0.3)
        ST.fill(cv, ctx, g, H("#d6c394"))
        N.stroke_geom(cv, ctx, g, C["ink"], 0.6)
    tarp = [(bx0 - 0.06, by1 - 0.72), (bx0 + 0.4, by1 - 0.85), (bx0 + 0.8, by1 - 0.68), (bx1 + 0.06, by1 - 0.8),
            (bx1 + 0.05, by1 + 0.05), (bx0 - 0.05, by1 + 0.04)]
    ST.fill(cv, ctx, translate(Polygon(tarp), 0.04, 0.05), ST.SHADOW, 0.3)
    _poly_pts(cv, ctx, tarp, fill=H("#6f7f63"), stroke=C["ink"], lw=1.0)
    for k in (0.2, 0.5, 0.78):
        x = bx0 + (bx1 - bx0) * k
        N.polyline(cv, ctx, [(x, by1 - 0.7), (x + 0.07, by1 - 0.3), (x + 0.02, by1)], H("#4a573f"), 0.8, 0.8)
    N.stroke_geom(cv, ctx, bed, C["ink"], 1.5)


# ------------------------------------------------------------ horse line
def _horse_line(cv, ctx, f, rng):
    """Picket rope between posts, with hay and droppings along it."""
    x0, y0, x1, y1 = _rect(f)
    y = (y0 + y1) / 2
    for _ in range(int((x1 - x0) * 26)):           # scattered hay
        px, py = rng.uniform(x0 + 0.2, x1 - 0.2), y + rng.gauss(0, 0.2)
        a = rng.uniform(0, math.pi)
        N.polyline(cv, ctx, [(px, py), (px + 0.16 * math.cos(a), py + 0.16 * math.sin(a))], rng.choice(STRAW), 0.9)
    n = max(2, int(round((x1 - x0) / 2)) + 1)
    posts = [x0 + 0.2 + (x1 - x0 - 0.4) * k / (n - 1) for k in range(n)]
    for a, b in zip(posts, posts[1:]):
        pts = [(a + (b - a) * t / 8, y + 0.1 * math.sin(math.pi * t / 8)) for t in range(9)]
        N.polyline(cv, ctx, [(px + 0.06, py + 0.12) for px, py in pts], ST.SHADOW, 1.6, 0.35)
        N.polyline(cv, ctx, pts, C["ink"], 2.4)
        N.polyline(cv, ctx, pts, ROPE, 1.4)
        for t in (2, 5):                           # tether ends with a loop
            px, py = pts[t]
            N.polyline(cv, ctx, [(px, py), (px + 0.04, py + 0.2), (px - 0.05, py + 0.36)], ROPE, 1.1)
            N.stroke_geom(cv, ctx, Point(px - 0.05, py + 0.42).buffer(0.06), ROPE, 1.1)
    for px in posts:
        _post(cv, ctx, px, y, 0.11, rng)


# ------------------------------------------------------------ captive pen
def _pen(cv, ctx, f, rng):
    """Locked cage of lashed poles: bars on the footprint edge, straw inside."""
    x0, y0, x1, y1 = _rect(f)
    g = box(x0 + 0.1, y0 + 0.1, x1 - 0.1, y1 - 0.1)
    ST.fill(cv, ctx, g, C["dirt_dark"], 0.75)
    for _ in range(int(g.area * 22)):
        px, py = rng.uniform(x0 + 0.2, x1 - 0.35), rng.uniform(y0 + 0.2, y1 - 0.35)
        a = rng.uniform(0, math.pi)
        N.polyline(cv, ctx, [(px, py), (px + 0.2 * math.cos(a), py + 0.2 * math.sin(a))], rng.choice(STRAW), 0.9, 0.9)
    # water bowl
    _dot(cv, ctx, x1 - 0.6, y0 + 0.55, 0.13, WOOD, C["ink"], 0.7)
    _dot(cv, ctx, x1 - 0.6, y0 + 0.55, 0.09, C["water_shallow"])
    door = f.get("door", "w")
    i = 0.12
    for sd, (p, q) in {"n": ((x0 + i, y0 + i), (x1 - i, y0 + i)), "s": ((x0 + i, y1 - i), (x1 - i, y1 - i)),
                       "w": ((x0 + i, y0 + i), (x0 + i, y1 - i)), "e": ((x1 - i, y0 + i), (x1 - i, y1 - i))}.items():
        _beam(cv, ctx, p, q, 0.09, WOOD_DARK, 0.7)
        n = int(round(math.hypot(q[0] - p[0], q[1] - p[1]) / 0.31))
        for k in range(n + 1):
            _post(cv, ctx, p[0] + (q[0] - p[0]) * k / n, p[1] + (q[1] - p[1]) * k / n, 0.075, rng)
        if sd == door:                             # gate leaf, hinges and an iron lock
            mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
            tx, ty = (q[0] - p[0]) / (y1 - y0 - 2 * i), (q[1] - p[1]) / (y1 - y0 - 2 * i)
            _beam(cv, ctx, (mx - tx * 0.48, my - ty * 0.48), (mx + tx * 0.48, my + ty * 0.48), 0.2, H("#8a6339"), 1.1)
            for d in (-0.34, 0.34):
                b = LineString([(mx + tx * d - ty * 0.11, my + ty * d - tx * 0.11),
                                (mx + tx * d + ty * 0.11, my + ty * d + tx * 0.11)]).buffer(0.035, cap_style=2)
                ST.fill(cv, ctx, b, IRON)
            lock = Point(mx + tx * 0.1, my + ty * 0.1).buffer(0.09)
            ST.fill(cv, ctx, lock, H("#c9a24a"))
            N.stroke_geom(cv, ctx, lock, C["ink"], 0.9)
            _dot(cv, ctx, mx + tx * 0.1, my + ty * 0.1, 0.025, C["ink"])


# ------------------------------------------------------------ campfire
def _fire_pit(cv, ctx, f, rng):
    c, r = cell(f["cells"][0])
    x, y = c + 0.5, r + 0.5
    ST.glow(cv, ctx, x, y, 1.9, H("#ffb347"), 0.42, 8)
    ST.fill(cv, ctx, O.poly_outline(O.blob_points((x, y), 0.4, rng, 10, 0.1)), H("#3a322b"), 0.9)
    for k in range(11):
        a = 2 * math.pi * k / 11
        g = O.poly_outline(O.blob_points((x + 0.4 * math.cos(a), y + 0.4 * math.sin(a)), 0.1, rng, 7, 0.2))
        ST.fill(cv, ctx, translate(g, 0.03, 0.04), ST.SHADOW, 0.35)
        ST.fill(cv, ctx, g, rng.choice([C["stone"], C["stone_dark"], C["rock_light"]]))
        N.stroke_geom(cv, ctx, g, C["ink"], 0.8)
    for a in (20, 80, 140):
        d = (0.27 * math.cos(math.radians(a)), 0.27 * math.sin(math.radians(a)))
        _beam(cv, ctx, (x - d[0], y - d[1]), (x + d[0], y + d[1]), 0.09, H("#4b3422"), 0.6)
    for rad, col in ((0.24, H("#d9542b")), (0.17, H("#f0a43a")), (0.09, H("#fff0a8"))):
        pts = []
        for k in range(16):
            a = 2 * math.pi * k / 16 + rad * 5
            q = rad * (1.15 if k % 2 == 0 else 0.62) * rng.uniform(0.9, 1.1)
            pts.append((x + q * math.cos(a), y + q * math.sin(a)))
        ST.fill(cv, ctx, O.fix(Polygon(pts)), col, 0.95)


# ------------------------------------------------------------ dressing prop
def weapon_rack(cv, x, y, s, rng, rot=0.0, **kw):
    shape(cv, xf(lrect(-0.42, -0.07, 0.42, 0.07), x, y, rot, s), fill=WOOD_DARK, lw=0.8, shadow=0.12, s=s)
    for k, u in enumerate((-0.32, -0.16, 0.0, 0.16, 0.32)):
        blade = H("#b9bec4") if k % 2 == 0 else H("#8a5f38")
        shape(cv, xf([(u - 0.025, -0.22), (u + 0.025, -0.22), (u + 0.025, 0.2), (u, 0.3), (u - 0.025, 0.2)], x, y,
                     rot, s), fill=blade, lw=0.5, s=s)
        shape(cv, xf(lrect(u - 0.06, -0.13, u + 0.06, -0.09), x, y, rot, s), fill=IRON, lw=0.4, s=s)


PROPS = {"weapon_rack": weapon_rack}


# ------------------------------------------------------------ layer 06 / 07
def draw_elevation(cv, ctx):
    from maplib.text import FONT_B, halo_text
    for f in ctx.m.features:
        if f["type"] == "lookout":
            x0, y0, x1, y1 = _rect(f)
            N.stroke_geom(cv, ctx, box(x0, y0, x1, y1), C["bank_line"], 2.2)
            halo_text(cv, *ctx.P((x0 + x1) / 2, y1 + 0.45), "Platform +%s ft" % f.get("height", 10), size=12, font=FONT_B,
                      align="center")


def light_zones(m):
    """(bright, dim, dark) geometry for `lighting: {lights: [{at, bright, dim}]}`
    (radii in squares). Features with `blocks_sight: true` cast shadows and are
    dark inside, and terrain kinds with `sight` (standing walls) cast shadows too.
    Everything outside the dim radius is dark or, with `ambient: dim` (dusk), dim;
    `dark_areas:` names terrain areas that are dark either way."""
    L = m.d["lighting"]
    everywhere = box(-2, -2, 48, 36)
    bright, lit = Polygon(), Polygon()
    walls = [_rect(f) for f in m.features if f.get("blocks_sight")]
    walls += [(c, r, c + 1, r + 1) for (c, r), k in sorted(m.kind.items()) if TERRAIN[k].get("sight")]
    for lt in L["lights"]:
        lx, ly = lt["at"]
        shade = Polygon()
        for x0, y0, x1, y1 in walls:
            cs = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            shade = O.fix(shade.union(MultiPoint(
                cs + [(lx + (x - lx) * 60, ly + (y - ly) * 60) for x, y in cs]).convex_hull))
        full = O.fix(Point(lx, ly).buffer(float(lt["dim"]), resolution=48).difference(shade))
        lit = O.fix(lit.union(full))
        bright = O.fix(bright.union(full.intersection(Point(lx, ly).buffer(float(lt["bright"]), resolution=48))))
    if L.get("beams"):                    # lighthouse beam (#35), high above every wall
        import villages
        cone = O.union([villages.beam_geom(b) for b in L["beams"]])
        bright, lit = O.fix(bright.union(cone)), O.fix(lit.union(cone.buffer(0.8)))
    if L.get("ambient") == "dim":
        dark = O.union([N.named_art(m, nm) for nm in L.get("dark_areas", [])])
        bright = O.fix(bright.difference(dark))
        return bright, O.fix(everywhere.difference(bright).difference(dark)), dark
    return bright, O.fix(lit.difference(bright)), O.fix(everywhere.difference(lit))


def draw_light(cv, ctx, hatch):
    """Night view: hatched dim and dark zones over a blue tint, warm firelight."""
    bright, dim, dark = light_zones(ctx.m)
    if ctx.m.d["lighting"].get("ambient") == "dim":
        import ruin
        ruin.draw_dusk(cv, ctx)
    for g, a, style, sp, lw in ((dim, 0.24, "diag", 0.25, 0.7), (dark, 0.5, "diag_dense", 0.12, 0.6)):
        ST.fill(cv, ctx, g, NIGHT, a)
        hatch(cv, ctx, N.gpath(cv, ctx, g), style, Color(0.08, 0.08, 0.18), lw=lw, spacing=sp)
    for lt in ctx.m.d["lighting"]["lights"]:
        cv.saveState()
        cv.clipPath(N.gpath(cv, ctx, bright.union(dim)), stroke=0, fill=0)
        ST.glow(cv, ctx, lt["at"][0], lt["at"][1], float(lt["dim"]), H("#ff9d3c"), 0.3, 9)
        cv.restoreState()
    N.stroke_geom(cv, ctx, bright, H("#ffd27a"), 1.8, 0.95, dash=(8, 4))


# ------------------------------------------------------------ legend, tips
def legend_items(cv, ctx, sq):
    s = ctx.s
    used = set(ctx.m.kind.values())
    types = {f["type"] for f in ctx.m.features}
    out = []

    def stakes(x, y):
        for k in range(5):
            u = x + (k - 2) * 0.12 * s
            shape(cv, [(u - 0.045 * s, y - 0.25 * s), (u + 0.045 * s, y - 0.25 * s), (u + 0.045 * s, y + 0.1 * s),
                       (u, y + 0.27 * s), (u - 0.045 * s, y + 0.1 * s)], fill=WOOD, lw=0.6, s=s)

    def tent(x, y):
        shape(cv, [(x - 0.28 * s, y - 0.25 * s), (x + 0.28 * s, y - 0.25 * s), (x + 0.28 * s, y + 0.25 * s),
                   (x - 0.28 * s, y + 0.25 * s)], fill=CANVAS["canvas"][0], lw=0.8, s=s)
        shape(cv, [(x - 0.17 * s, y - 0.25 * s), (x + 0.17 * s, y - 0.25 * s), (x + 0.17 * s, y + 0.14 * s),
                   (x - 0.17 * s, y + 0.14 * s)], fill=FLOOR, lw=0.6, s=s)

    def pen(x, y):
        sq(cv, x, y, s, C["dirt_dark"])
        for k in range(5):
            for v in (-0.25, 0.25):
                cv.setFillColor(WOOD)
                cv.circle(x + (k - 2) * 0.125 * s, y + v * s, 0.05 * s, fill=1, stroke=1)
                cv.circle(x + v * s, y + (k - 2) * 0.125 * s, 0.05 * s, fill=1, stroke=1)

    if "stakes" in used:
        out.append(("Stake palisade: half cover, difficult to cross", stakes))
    if "tent" in types:
        out.append(("Tent: canvas blocks sight; enter by the flap", tent))
    if "lookout" in types:
        out.append(("Lookout platform: 10 ft up, by ladder", lambda x, y: sq(cv, x, y, s, WOOD)))
    if "pen" in types:
        out.append(("Locked pen: bars block movement, not sight", pen))
    return out
