"""Shared drawing parts of the three village settings Royal Capital (#33), Japan-Inspired Village (#34) and Jungle
Temple City (#1634): laid stone courses, coping, clipped lines in one path, planted trees, flights of steps, inlays.

Geometry is in squares, x east and y south; light comes from the north-west."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, scale, translate
from shapely.geometry import LineString, Point, Polygon, box
from shapely.prepared import prep

import infernal as I
import natural as N
import wild as W
from maplib import organic as O
from maplib import style as ST
from maplib.grid import region, rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
INK = C["ink"]
BRONZE, IRON = H("#7b8f78"), H("#4a4a50")
WOODS = [H("#a67c4e"), H("#8f6a42"), H("#b98f60"), H("#7a5636")]
TONES = {"ashlar": [H("#cdc6b7"), H("#c3bbab"), H("#d7d0c2"), H("#b8b0a0")], "granite": [H("#b7b5ae"), H("#a9a7a0"), H("#c5c3bc"), H("#9c9a93")],
         "limestone": [H("#ded6c1"), H("#d2c9b2"), H("#e8e1cf"), H("#c6bda5")], "market": [H("#cbb99b"), H("#c0ad8e"), H("#d6c6aa"), H("#b39f80")],
         "setts": [H("#a7a297"), H("#9a958a"), H("#b4afa4"), H("#8d887d")], "warm_setts": [H("#b3a288"), H("#a6957b"), H("#c0b096"), H("#98876d")],
         "wood": [H("#a67c4e"), H("#98703f"), H("#b48a5c"), H("#8a6438")]}


# ------------------------------------------------------------ batched primitives
def segs(cv, ctx, lines, color, lw, alpha=1.0, cap=1):
    """Many polylines as one path."""
    cv.saveState()
    cv.setStrokeColor(color)
    cv.setLineWidth(lw)
    cv.setLineCap(cap)
    cv.setLineJoin(1)
    if alpha < 1:
        cv.setStrokeAlpha(alpha)
    p = cv.beginPath()
    for pts in lines:
        p.moveTo(*ctx.P(*pts[0]))
        for q in pts[1:]:
            p.lineTo(*ctx.P(*q))
    cv.drawPath(p, fill=0, stroke=1)
    cv.restoreState()


def polys(cv, ctx, shapes, color, alpha=1.0):
    """Many simple rings as one filled path."""
    if not shapes:
        return
    cv.saveState()
    cv.setFillColor(color)
    if alpha < 1:
        cv.setFillAlpha(alpha)
    p = cv.beginPath()
    for pts in shapes:
        p.moveTo(*ctx.P(*pts[0]))
        for q in pts[1:]:
            p.lineTo(*ctx.P(*q))
        p.close()
    cv.drawPath(p, fill=1, stroke=0)
    cv.restoreState()


def dots(cv, ctx, pts, r, color, alpha=1.0):
    """Many small discs as one filled path."""
    if not pts:
        return
    cv.saveState()
    cv.setFillColor(color)
    if alpha < 1:
        cv.setFillAlpha(alpha)
    p = cv.beginPath()
    for x, y in pts:
        p.circle(*ctx.P(x, y), r * ctx.s)
    cv.drawPath(p, fill=1, stroke=0)
    cv.restoreState()


def clipped(cv, ctx, g):
    cv.saveState()
    I._clip(cv, ctx, g)


# ------------------------------------------------------------ laid stone
def courses(cv, ctx, g, rng, h, w, tones, joint, along="x", lw=0.6, bond=0.5, jitter=0.3, alpha=0.9):
    """Rows of dressed stones `h` deep and about `w` long inside g; the rows run along x or y."""
    pg = prep(g)
    x0, y0, x1, y1 = g.bounds
    x0, y0, x1, y1 = max(x0, -0.6), max(y0, -0.6), min(x1, 46.6), min(y1, 34.6)
    if along == "y":
        x0, y0, x1, y1 = y0, x0, y1, x1
    swap = (lambda a, b: (b, a)) if along == "y" else (lambda a, b: (a, b))
    clipped(cv, ctx, g)
    ST.fill(cv, ctx, g, tones[0])
    by, joints = {}, []
    n = max(1, round((y1 - y0) / h))
    h = (y1 - y0) / n
    for r in range(n):
        v = y0 + r * h
        u = x0 - w * (bond if r % 2 else 0) - rng.uniform(0, 0.12) * w
        if r:
            joints.append([swap(x0, v), swap(x1, v)])
        while u < x1:
            L = w * rng.uniform(1 - jitter, 1 + jitter)
            q = [swap(u, v), swap(u + L, v), swap(u + L, v + h), swap(u, v + h)]
            if pg.intersects(Polygon(q)):
                by.setdefault(rng.randrange(len(tones)), []).append(q)
                joints.append([swap(u, v), swap(u, v + h)])
            u += L
    for k, q in by.items():
        if k:
            polys(cv, ctx, q, tones[k])
    segs(cv, ctx, [[(x + 0.018, y + 0.018) for x, y in ln] for ln in joints], WHITE, lw, 0.35, 0)
    segs(cv, ctx, joints, joint, lw, alpha, 0)
    cv.restoreState()


def slabs(cv, ctx, g, rng, step, tones, joint, gap=0.035, lw=0.0):
    """Irregular fitted slabs."""
    ST.fill(cv, ctx, g, joint)
    by = {}
    cells = list(I._voronoi(g, step, rng, gap))
    for p in cells:
        by.setdefault(rng.randrange(len(tones)), []).append(list(p.exterior.coords)[:-1])
    for k, q in by.items():
        polys(cv, ctx, q, tones[k])
    segs(cv, ctx, [list(p.exterior.coords)[:3] for p in cells], WHITE, 0.7, 0.35)
    return cells


def coping(cv, ctx, g, rng, tones, width=0.16, lw=1.0, step=0.5):
    """Band of edge stones just inside the outline of g."""
    band = O.fix(g.difference(g.buffer(-width, join_style=2)))
    ST.fill(cv, ctx, band, tones[2])
    ticks = []
    for p in O.polygons(g):
        for ring in [p.exterior] + list(p.interiors):
            k = 0.0
            while k < ring.length:
                a, b = ring.interpolate(k), ring.interpolate(k + 0.02)
                d = math.hypot(b.x - a.x, b.y - a.y) or 1
                nx, ny = -(b.y - a.y) / d, (b.x - a.x) / d
                if not g.contains(Point(a.x + nx * width * 0.5, a.y + ny * width * 0.5)):
                    nx, ny = -nx, -ny
                ticks.append([(a.x, a.y), (a.x + nx * width, a.y + ny * width)])
                k += step * rng.uniform(0.8, 1.2)
    segs(cv, ctx, ticks, H("#7d766b"), 0.6, 0.8, 0)
    N.stroke_geom(cv, ctx, O.fix(g.buffer(-width, join_style=2)), H("#7d766b"), 0.7, 0.9)
    N.stroke_geom(cv, ctx, g, INK, lw)


def weeds(cv, ctx, g, rng, per_sq, color, L=(0.05, 0.12)):
    """Tufts of grass in the joints."""
    out = []
    for x, y in W._points_in(g, g.area * per_sq, rng):
        for _ in range(4):
            a = rng.uniform(-2.4, -0.7)
            k = rng.uniform(*L)
            out.append([(x, y), (x + k * math.cos(a), y + k * math.sin(a))])
    segs(cv, ctx, out, color, 0.9, 0.9)


def leaf(x, y, a, L, w, n=4):
    """Pointed leaf ring from (x, y) in direction a."""
    ca, sa = math.cos(a), math.sin(a)
    up = [(t, w * math.sin(math.pi * min(1, t ** 0.8))) for t in [k / n for k in range(1, n)]]
    pts = [(0, 0)] + up + [(1, 0)] + [(t, -v) for t, v in reversed(up)]
    return [(x + L * (u * ca) - v * sa, y + L * (u * sa) + v * ca) for u, v in pts]


def rosette_leaves(x, y, r, n, w, rng, a0=None, vary=0.15):
    a0 = rng.uniform(0, 6.28) if a0 is None else a0
    return [leaf(x, y, a0 + 6.283 * k / n + rng.uniform(-0.15, 0.15), r * rng.uniform(1 - vary, 1 + vary), w) for k in range(n)]


# ------------------------------------------------------------ planted trees
CROWN = {"lime": ("#86ad4b", "#557c30", "#bcd37c"), "plane": ("#96ab58", "#66793a", "#c9d592"), "cherry": ("#efb9c9", "#cf87a0", "#fbe6ed"),
         "maple": ("#c9603c", "#94402a", "#e8a067"), "cacao": ("#4f8644", "#33602f", "#86b266"), "orchard": ("#79a546", "#4d7430", "#aecb70")}


def _pads(cv, c, x, y, r, rng, n, cols, squash=0.72):
    """Cloud-pruned pine: needle pads on a bent trunk."""
    a = rng.uniform(-0.5, 0.5)
    line = [(x - r * 0.75 * math.cos(a), y + r * 0.62), (x - r * 0.2, y + r * 0.3), (x + r * 0.12, y - r * 0.05), (x + r * 0.45 * math.cos(a), y - r * 0.45)]
    spots = [(x - 0.55 * r, y + 0.36 * r, 0.42), (x + 0.5 * r, y + 0.32 * r, 0.44), (x - 0.42 * r, y - 0.28 * r, 0.44), (x + 0.42 * r, y - 0.36 * r, 0.42), (x + 0.02 * r, y + 0.02 * r, 0.5)][-n:]
    for px, py, k in spots:
        ST.soft_shadow(cv, c, scale(Point(px, py).buffer(k * r), 1.15, squash), 0.16 * r + 0.05, 0.22 * r + 0.06, 0.14, 0.35, 3)
    N.polyline(cv, c, line, INK, 5.2 * r + 1.2)
    N.polyline(cv, c, line, H("#8a6242"), 5.2 * r)
    for px, py, k in spots:
        k *= rng.uniform(0.9, 1.1)
        g, _, _ = ST.lobed(0, 0, k * r, rng, 9)
        g = translate(scale(g, 1.15, squash, origin=(0, 0)), px, py)
        ST.fill(cv, c, g, H(cols[1]))
        top = O.fix(translate(scale(g, 0.86, 0.84), -0.03 * r, -0.05 * r))
        ST.fill(cv, c, top, H(cols[0]))
        ST.fill(cv, c, translate(scale(g, 0.5, 0.45), -0.08 * r, -0.09 * r), H(cols[2]), 0.6)
        nd = []
        for qx, qy in W._points_in(top, 60 * k * r * r + 6, rng):
            t = rng.uniform(-2.5, -0.6)
            nd.append([(qx, qy), (qx + 0.05 * math.cos(t), qy + 0.05 * math.sin(t))])
        segs(cv, c, nd, H(cols[1]), 0.6, 0.8)
        ST.ink_outline(cv, c, g, rng, 0.9, INK, 0.9, 0.008)


def tree(cv, c, x, y, r, rng, style="lime", shade=True):
    if style == "pine":
        return _pads(cv, c, x, y, r, rng, 5, ("#5d8a4e", "#355c36", "#9dbb77"))
    base, dark, light = (H(v) for v in CROWN[style])
    if shade:
        ST.soft_shadow(cv, c, Point(x, y).buffer(r * 0.92), 0.12 + 0.2 * r, 0.16 + 0.24 * r, 0.3, 0.4, 5)
    if style == "cherry":                                              # fallen petals
        pts = [(x + rng.gauss(0, 0.75) * r, y + rng.gauss(0, 0.75) * r) for _ in range(int(70 * r))]
        dots(cv, c, pts, 0.022, H("#f3c6d4"))
    if style == "maple":
        pts = [(x + rng.gauss(0, 0.7) * r, y + rng.gauss(0, 0.7) * r) for _ in range(int(40 * r))]
        dots(cv, c, pts, 0.024, H("#d07a45"))
    g = ST.crown(cv, c, x, y, r, rng, base=base, dark=dark, light=light)
    if style in ("cherry", "maple"):
        dots(cv, c, W._points_in(g.buffer(-0.05), 60 * r * r, rng), 0.024, light)
        dots(cv, c, W._points_in(g.buffer(-0.05), 34 * r * r, rng), 0.02, dark, 0.8)
    if style == "lime":
        dots(cv, c, W._points_in(g.buffer(-0.05), 40 * r * r, rng), 0.02, light, 0.8)
    if style == "cacao":
        polys(cv, c, [leaf(px, py, rng.uniform(0, 6.28), 0.16, 0.035) for px, py in W._points_in(g, 26 * r * r, rng)], light, 0.75)
        for px, py in W._points_in(g.buffer(-0.12 * r), 7 * r, rng):
            I._flat(cv, c, Polygon(leaf(px, py, rng.uniform(0, 3), 0.13, 0.04)), rng.choice([H("#d9803a"), H("#b8442f"), H("#e0b23f")]), 0.4)
    if style == "orchard":
        dots(cv, c, W._points_in(g.buffer(-0.08), 16 * r, rng), 0.035, H("#d9663a"))


def f_planted(cv, ctx, f, rng):
    """Street and garden trees: {type: planted, style, radius, at: [[x, y], ...], pit: square|round|none}."""
    r0 = float(f.get("radius", 0.7))
    for x, y in f["at"]:
        pit = f.get("pit")
        if pit:
            g = box(x - 0.3, y - 0.3, x + 0.3, y + 0.3) if pit == "square" else Point(x, y).buffer(0.36)
            I._flat(cv, ctx, g, H("#8d7350"), 0.8)
            N.stroke_geom(cv, ctx, g.buffer(-0.06), C["paper"], 0.6, 0.5)
    for x, y in sorted(f["at"], key=lambda p: p[1]):
        tree(cv, ctx, x, y, r0 * rng.uniform(0.9, 1.08), rng, f.get("style", "lime"))


# ------------------------------------------------------------ steps and inlays
def f_steps(cv, ctx, f, rng):
    """Flight of steps: {type: steps, rect, down: n|s|e|w, treads, tone, cheeks: true}."""
    c0, r0, c1, r1 = region(f["rect"])
    x0, y0, x1, y1 = c0, r0, c1 + 1, r1 + 1
    if f.get("box"):
        x0, y0, x1, y1 = f["box"]
    down = f.get("down", "s")
    tones = TONES[f.get("tone", "ashlar")]
    L = (y1 - y0) if down in "ns" else (x1 - x0)
    n = int(f.get("treads", max(3, round(L * 4.5))))
    whole = box(x0, y0, x1, y1)
    ST.soft_shadow(cv, ctx, whole, 0.1, 0.13, 0.15, 0.35, 4)
    risers = []
    for k in range(n):                                                 # k = 0 is the top tread
        a, b = k / n, (k + 1) / n
        q = {"s": box(x0, y0 + a * L, x1, y0 + b * L), "n": box(x0, y1 - b * L, x1, y1 - a * L),
             "e": box(x0 + a * L, y0, x0 + b * L, y1), "w": box(x1 - b * L, y0, x1 - a * L, y1)}[down]
        ST.fill(cv, ctx, q, tones[2] if k % 2 else tones[0])
        ST.fill(cv, ctx, q, ST.SHADOW, 0.22 * k / n)
        e = {"s": [(x0, y0 + b * L), (x1, y0 + b * L)], "n": [(x0, y1 - b * L), (x1, y1 - b * L)],
             "e": [(x0 + b * L, y0), (x0 + b * L, y1)], "w": [(x1 - b * L, y0), (x1 - b * L, y1)]}[down]
        risers.append(e)
    sh = {"s": (0, 0.045), "n": (0, -0.045), "e": (0.045, 0), "w": (-0.045, 0)}[down]
    segs(cv, ctx, [[(x + sh[0], y + sh[1]) for x, y in e] for e in risers[:-1]], ST.SHADOW, 3.2, 0.35, 0)
    segs(cv, ctx, [[(x - sh[0], y - sh[1]) for x, y in e] for e in risers], WHITE, 1.4, 0.6, 0)
    segs(cv, ctx, risers, INK, 0.9, 0.9, 0)
    if f.get("cheeks", True):
        w = 0.15
        for q in ((box(x0, y0, x0 + w, y1), box(x1 - w, y0, x1, y1)) if down in "ns" else (box(x0, y0, x1, y0 + w), box(x0, y1 - w, x1, y1))):
            I._solid(cv, ctx, q, tones[2], 0.9, 0.05, 0.03)
    N.stroke_geom(cv, ctx, whole, INK, 1.1)


def _star(cx, cy, r, n, inner, a0=-90.0):
    pts = []
    for k in range(2 * n):
        a = math.radians(a0 + 180.0 * k / n)
        q = r if k % 2 == 0 else r * inner
        pts.append((cx + q * math.cos(a), cy + q * math.sin(a)))
    return pts


INLAY = {"compass": ("#d9d1bf", "#8a6f58", "#41566e", "#c8a24e"), "sun": ("#d8cba6", "#a9573c", "#c98a45", "#e4c06a"), "arcane": ("#c9c6cf", "#5d5a93", "#7c78ad", "#b9a45a"),
         "garden": ("#d9d1bf", "#a19680", "#8d9c78", "#c8a24e")}


def f_inlay(cv, ctx, f, rng):
    """Stone inlay in the paving: {type: inlay, style: compass|sun|arcane|garden, center, radius}."""
    x, y = f["center"]
    R = float(f["radius"])
    base, dark, mid, gold = (H(v) for v in INLAY[f.get("style", "compass")])
    d = lambda r: Point(x, y).buffer(r, resolution=24)
    I._flat(cv, ctx, d(R), base, 1.1)
    ring = O.fix(d(R * 0.96).difference(d(R * 0.84)))
    ST.fill(cv, ctx, ring, mid, 0.75)
    n = max(12, int(R * 14))
    segs(cv, ctx, [[(x + R * k * math.cos(6.283 * i / n), y + R * k * math.sin(6.283 * i / n)) for k in (0.84, 0.96)] for i in range(n)], base, 1.4, 1, 0)
    N.stroke_geom(cv, ctx, ring, INK, 0.7)
    style = f.get("style", "compass")
    if style == "arcane":
        for k, m in ((3, 0.0), (3, 60.0)):
            p = [(x + R * 0.82 * math.cos(math.radians(-90 + m + 120 * i)), y + R * 0.82 * math.sin(math.radians(-90 + m + 120 * i))) for i in range(3)]
            N.polyline(cv, ctx, p + [p[0]], dark, 2.6, 0.9)
            N.polyline(cv, ctx, p + [p[0]], gold, 1.0, 0.9)
        for i in range(6):
            a = math.radians(60 * i - 60)
            I._flat(cv, ctx, Point(x + R * 0.62 * math.cos(a), y + R * 0.62 * math.sin(a)).buffer(R * 0.085), mid, 0.7)
        I._flat(cv, ctx, d(R * 0.24), dark, 0.8)
        I._flat(cv, ctx, Polygon(_star(x, y, R * 0.2, 4, 0.35)), gold, 0.5)
        return
    if style == "sun":
        I._flat(cv, ctx, Polygon(_star(x, y, R * 0.8, 16, 0.66)), mid, 0.7)
        I._flat(cv, ctx, d(R * 0.48), base, 0.8)
        for i in range(20):
            a = 6.283 * i / 20
            I._flat(cv, ctx, Point(x + R * 0.4 * math.cos(a), y + R * 0.4 * math.sin(a)).buffer(R * 0.045, resolution=4), dark, 0.4)
        I._flat(cv, ctx, d(R * 0.29), dark, 0.8)
        I._flat(cv, ctx, Polygon(_star(x, y, R * 0.24, 8, 0.5)), gold, 0.5)
        return
    for ang, r, c1 in ((45, 0.74, mid), (0, 0.82, dark)):
        for i in range(4):
            a = math.radians(-90 + ang + 90 * i)
            tip = (x + R * r * math.cos(a), y + R * r * math.sin(a))
            for s, col in ((1, c1), (-1, WHITE)):
                b = a + s * math.pi / 4
                q = Polygon([(x, y), tip, (x + R * r * 0.24 * math.cos(b), y + R * r * 0.24 * math.sin(b))])
                ST.fill(cv, ctx, q, col, 0.85)
                I._ink(cv, ctx, q, 0.6)
    I._flat(cv, ctx, d(R * 0.11), gold, 0.8)


def f_stepping(cv, ctx, f, rng):
    """Stepping stones along a curve: {type: stepping, track: [[x, y], ...], step, size, tone}."""
    line = LineString(O.curve_spine(f["track"]))
    tones = TONES[f.get("tone", "granite")]
    step, size = float(f.get("step", 0.42)), float(f.get("size", 0.17))
    k = 0.0
    side = 1
    while k <= line.length:
        p, q = line.interpolate(k), line.interpolate(k + 0.02)
        d = math.hypot(q.x - p.x, q.y - p.y) or 1
        off = side * 0.07
        x, y = p.x - (q.y - p.y) / d * off, p.y + (q.x - p.x) / d * off
        g = O.fix(Polygon(W._stone_poly(x, y, size * rng.uniform(0.85, 1.15), size * rng.uniform(0.7, 0.95), rng, rng.uniform(0, 3))))
        I._solid(cv, ctx, g, rng.choice(tones), 0.8, 0.04, 0.02)
        side, k = -side, k + step


FEATURES = {"planted": f_planted, "steps": f_steps, "inlay": f_inlay, "stepping": f_stepping}


# ------------------------------------------------------------ small parts for props
def turn(g, rot):
    return rotate(g, rot, origin=(0, 0))


def flame(cv, c, x, y, r):
    I._fire(cv, c, x, y, r, False)


def figure(cv, c, x, y, r, stone, a=0.0):
    """Standing stone figure from above: shoulders, head and a raised arm."""
    I._solid(cv, c, translate(rotate(scale(Point(0, 0).buffer(r), 1.25, 0.72), a, origin=(0, 0)), x, y), stone, 0.7, 0.08, 0.02)
    arm = rotate(LineString([(r * 0.9, 0), (r * 1.5, -r * 1.0)]).buffer(r * 0.2), a, origin=(0, 0))
    I._solid(cv, c, translate(arm, x, y), stone, 0.6, 0.04, 0.01)
    I._solid(cv, c, Point(x, y).buffer(r * 0.52), stone, 0.7, 0.03, 0.02)


def pot(cv, c, x, y, r, col, plant=None, rng=None):
    I._solid(cv, c, Point(x, y).buffer(r), col, 0.8, 0.06, 0.02)
    I._flat(cv, c, Point(x, y).buffer(r * 0.7), H("#5e4a34"), 0.5)
    if plant is not None:
        polys(cv, c, rosette_leaves(x, y, r * 1.25, 9, r * 0.2, rng), H("#6f9a45"))
        dots(cv, c, [(x + rng.gauss(0, 0.5) * r, y + rng.gauss(0, 0.5) * r) for _ in range(9)], r * 0.17, plant)


def awning(cv, c, w, h, rot, a, b=None, n=None, scallop=True):
    """Striped cloth roof w x h around the origin; the front (south at rot 0) is scalloped."""
    b = b or H("#f0e6cf")
    n = n or max(3, int(w / 0.22))
    g = box(-w / 2, -h / 2, w / 2, h / 2)
    lobes = [Point(-w / 2 + (k + 0.5) * w / n, h / 2).buffer(w / n / 2, resolution=6) for k in range(n)] if scallop else []
    full = O.fix(O.union([g] + lobes))
    ST.soft_shadow(cv, c, turn(full, rot), 0.16, 0.22, 0.12, 0.42, 4)
    ST.fill(cv, c, turn(full, rot), b)
    for k in range(0, n, 2):
        q = O.union([box(-w / 2 + k * w / n, -h / 2, -w / 2 + (k + 1) * w / n, h / 2)] + ([lobes[k]] if scallop else []))
        ST.fill(cv, c, turn(O.fix(q), rot), a)
    ST.fill(cv, c, turn(box(-w / 2, 0.0, w / 2, h / 2), rot), ST.SHADOW, 0.12)
    N.polyline(cv, c, list(turn(LineString([(-w / 2, 0), (w / 2, 0)]), rot).coords), INK, 0.7, 0.6)
    I._ink(cv, c, turn(full, rot), 1.0)


def goods(cv, c, x0, y0, x1, y1, rng, rot, cols, r=0.05):
    """Rows of wares on a counter."""
    n, k = max(1, int((x1 - x0) / (2.3 * r))), max(1, int((y1 - y0) / (2.3 * r)))
    for i in range(n):
        for j in range(k):
            g = Point(x0 + (i + 0.5) * (x1 - x0) / n, y0 + (j + 0.5) * (y1 - y0) / k).buffer(r * rng.uniform(0.8, 1.05), resolution=4)
            I._flat(cv, c, turn(g, rot), cols[(i * len(cols)) // n] if len(cols) < n else rng.choice(cols), 0.4)


def lines_turn(rot, *lines):
    return [list(turn(LineString(ln), rot).coords) for ln in lines]


def seed(ctx, salt):
    return rng_for(ctx.m.key, salt)
