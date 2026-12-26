"""Infernal Citadel (#229), batch 7, on the set kit (village/hell_kit.py): terrain outside the walls.

  hell_lava_bridge  Chain Bridge over Lava (#248, 3x1). `base`: lava tile with a stepped basalt abutment at each end;
                    `deck`: iron deck with grates between two horned pylons, hung on two chains. The deck is flat
                    underneath, drops over four pins and has 20.2 mm clear between the railings.
  hell_ash_hovels   Ash-Waste Hovels (#249, 2x2). `base`: two huts of slag, bone and scrap, ash drifts, hearth, bedding,
                    begging bowl and broken chains; `roof_scrap`, `roof_slag`: lift off, hollow at more than 45 degrees.
  hell_fire_pit     Lava Pool and Vents (#250, 2x2). One piece: crusted flow, a fire vent, a steam vent and two
                    clusters of basalt columns; the level top of the large one takes a 25 mm base.

`crust_tile` gives every lava tile the same edge: the crust plates along the edge repeat with each grid square and are
symmetric about its middle, so cracks and heights run on from tile to tile, whichever way the tiles are turned.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold, Mesh, OpType
from scipy.spatial import Voronoi

from detailkit import config
from detailkit.config import fdm_pick
from village.hell_kit import (PH, basalt_face, basalt_plate, bone, chain, columns, extrude, fang, flame, horn, mark, pave, rect, skull)
from village.ud_deepworks import hull
from village.ud_outskirts import shackles
from village.ud_kit import ball, lathe, polar, turn
from village.vkit import G, D, U, _ccw, box, cyl, cyl_y, pointed_shape, rod

LAVA = 1.25            # molten surface; the crust plates along a tile edge stand at PH
EDGE = (2.9, 10.1, 15.3, 22.5)      # crust seeds along one grid square, all 2.9 mm in, so that the cracks meet the edge square


# ------------------------------------------------------------------ shared parts
def lay(pts, r, seg=10):
    """Bent rod through pts, with ball joints."""
    b = [ball(*p, r, seg=seg) for p in pts]
    return U([Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])])


def crust_tile(nx, ny, rng, pools=(), swells=(), slabs=(), pitch=6.0, lift=0.55):
    """Lava tile of nx x ny squares, edge to edge. pools: (x, y, r) left molten, with ripples; swells: (x, y, r, h)
    where the crust is pushed up by h; slabs: (x, y, r, turn, tilt) broken plates heaved up on edge. See the module docstring for the edges."""
    hx, hy = nx * G / 2, ny * G / 2
    seeds, rim = [], 0
    for n, a, b, sw in ((nx, hx, hy, False), (ny, hy, hx, True)):
        for i in range(n):
            for u in EDGE:
                for s in (-1, 1):
                    p = (-a + i * G + u, s * (b - 2.9))
                    p = p[::-1] if sw else p
                    if all(math.dist(p, q) > 1.5 for q in seeds):       # the corner seed belongs to both edges
                        seeds.append(p)
    rim = len(seeds)
    mx, my = hx - 7.6, hy - 7.6
    kx, ky = max(1, round(2 * mx / pitch)), max(1, round(2 * my / pitch))
    for i in range(kx):
        for j in range(ky):
            seeds.append((-mx + (i + 0.5 + rng.uniform(-0.3, 0.3)) * 2 * mx / kx, -my + (j + 0.5 + rng.uniform(-0.3, 0.3)) * 2 * my / ky))
    p = np.array(seeds)
    v = Voronoi(np.vstack([p] + [p * s + o for s, o in (((-1, 1), (-2 * hx, 0)), ((-1, 1), (2 * hx, 0)), ((1, -1), (0, -2 * hy)), ((1, -1), (0, 2 * hy)))]))
    gap = fdm_pick(0.75, 0.95)
    lim = np.array([hx, hy])
    out = [box(-hx, hx, -hy, hy, 0, LAVA)]
    for i in range(len(p)):
        c = v.vertices[v.regions[v.point_region[i]]]
        mid = c.mean(axis=0)
        if i >= rim and any(math.dist(mid, q[:2]) < q[2] for q in pools):
            continue
        far = c + np.where(np.abs(np.abs(c) - lim) < 1e-6, np.sign(c) * 2.0, 0.0)       # run on over the grid line, then trimmed
        cs = CrossSection([_ccw(far)]).offset(-gap / 2, JoinType.Miter)
        ct = cs.offset(-fdm_pick(0.3, 0.35), JoinType.Miter)
        if ct.is_empty():
            continue
        a, b = cs.to_polygons()[0], ct.to_polygons()[0]
        h, tl = 0.0, np.zeros(2)
        if i >= rim:
            h = rng.uniform(0.0, lift) + sum(q[3] * max(0.0, 1 - (math.dist(mid, q[:2]) / q[2]) ** 2) for q in swells)
            tl = rng.uniform(-0.09, 0.09, 2)
        out.append(hull([(*q, LAVA - 0.4) for q in a] + [(*q, PH - 0.35 + h * 0.6) for q in a] + [(*q, PH + h + tl @ (q - mid)) for q in b]))
    for x, y, r, a, t in slabs:
        q = [polar(0, 0, r * rng.uniform(0.8, 1.1), 72 * k + rng.uniform(-12, 12)) for k in range(5)]
        s = hull([(*c, -0.8) for c in q] + [(u * 0.9, w * 0.9, 0.7) for u, w in q])
        out.append(s.rotate((t, 0, 0)).translate((0, 0, LAVA + 0.62 * r * math.sin(math.radians(t)))).rotate((0, 0, a)).translate((x, y, 0)))
    w = fdm_pick(0.5, 0.65)
    for x, y, r in pools:                                               # slow folds in the molten surface, and gas bubbles
        a0 = rng.uniform(0, 360)
        for k, q in enumerate(np.arange(1.6, r - 0.6, 1.9)):
            st = a0 + 75 * k
            out.append(lay([(*polar(x, y, q * (1 + 0.12 * math.sin(3 * math.radians(t))), t), LAVA - 0.05) for t in np.linspace(st, st + 250, 14)], w, 8))
        for _ in range(3):
            q = polar(x, y, rng.uniform(0.2, 0.8) * r, rng.uniform(0, 360))
            out.append(ball(*q, LAVA, rng.uniform(0.8, 1.3), (1, 1, 0.8), 16))
    return U(out) ^ box(-hx, hx, -hy, hy, 0, 99)


def on_wall(m):
    """Relief built on the ground plane (z up) turned into face-local coordinates (x along, -y out, z up)."""
    return m.rotate((90, 0, 0))


def slag_face(L, z0, z1, rng, size=4.2, rise=0.8):
    """Face-local: lumps of slag fused into a wall."""
    m = [on_wall(pave(rect(-L / 2, L / 2, z0, z1), 0.1, rng, size, rise))]
    for _ in range(int(L * (z1 - z0) / 38)):
        r = rng.uniform(1.0, 1.9)
        m.append(ball(rng.uniform(-L / 2 + r, L / 2 - r), 0.1, rng.uniform(z0 + r, z1 - r), r, (1.15, 0.65, 0.8), 14))
    return U(m)


def scrap_sheet(w, h, rng):
    """Ground-plane sheet of scrap iron about the origin, lying on z = 0: bent rim, ribs or patches, rivets."""
    t = fdm_pick(0.85, 1.1)
    c = 0.8
    o = [(-w / 2 + c, -h / 2), (w / 2, -h / 2), (w / 2, h / 2 - c), (w / 2 - c, h / 2), (-w / 2, h / 2), (-w / 2, -h / 2 + c)]
    m = [extrude(CrossSection([_ccw(o)]), -0.6, t)]
    k = rng.integers(3)
    if k == 0:                                                         # corrugated
        n = max(2, int(w / 1.9))
        m += [cyl_y(-w / 2 + (i + 0.5) * w / n, t - 0.1, 0.5, -h / 2 + 0.5, h / 2 - 0.5, 10) for i in range(n)]
    elif k == 1:                                                       # patched
        m += [box(-w * 0.28, w * 0.2, -h * 0.25, h * 0.22, 0, t + 0.5).rotate((0, 0, rng.uniform(-14, 14)))]
    r = fdm_pick(0.42, 0.55)
    m += [ball(sx * (w / 2 - 1.1), sy * (h / 2 - 1.1), t, r, seg=10) for sx in (-1, 1) for sy in (-1, 1)]
    return U(m)


def scrap_field(x0, x1, y0, y1, rng, w=6.0, h=6.5):
    """Ground-plane shingling of scrap sheets over a rectangle, each askew."""
    m = []
    nx, ny = max(1, round((x1 - x0) / w)), max(1, round((y1 - y0) / h))
    dx, dy = (x1 - x0) / nx, (y1 - y0) / ny
    for j in range(ny):
        for i in range(nx + j % 2):
            x = x0 + (i + 0.5 - 0.5 * (j % 2)) * dx
            m.append(scrap_sheet(dx * rng.uniform(1.0, 1.18), dy * rng.uniform(1.0, 1.15), rng).rotate((0, 0, rng.uniform(-7, 7)))
                     .translate((x, y0 + (j + 0.5) * dy, rng.uniform(-0.25, 0.3))))
    return U(m)


def heightfield(f, x0, x1, y0, y1, step, z0=0.0):
    """Solid from z0 up to the surface f(X, Y) over a rectangle."""
    nx, ny = int(round((x1 - x0) / step)) + 1, int(round((y1 - y0) / step)) + 1
    X, Y = np.meshgrid(np.linspace(x0, x1, nx), np.linspace(y0, y1, ny), indexing="ij")
    top = np.column_stack([X.ravel(), Y.ravel(), np.maximum(f(X, Y), z0 + 0.2).ravel()])
    bot = top.copy()
    bot[:, 2] = z0
    ix = np.arange(nx * ny).reshape(nx, ny)
    a, b, c, d = ix[:-1, :-1].ravel(), ix[1:, :-1].ravel(), ix[1:, 1:].ravel(), ix[:-1, 1:].ravel()
    n = nx * ny
    F = [np.column_stack([a, b, c]), np.column_stack([a, c, d]), np.column_stack([a, c, b]) + n, np.column_stack([a, d, c]) + n]
    ring = np.concatenate([ix[:-1, 0], ix[-1, :-1], ix[:0:-1, -1], ix[0, :0:-1]])
    nxt = np.roll(ring, -1)
    F += [np.column_stack([ring, ring + n, nxt + n]), np.column_stack([ring, nxt + n, nxt])]
    return Manifold(Mesh(np.ascontiguousarray(np.vstack([top, bot]), np.float32), np.ascontiguousarray(np.vstack(F), np.uint32)))


# ------------------------------------------------------------------ Chain Bridge over Lava (#248)
DZ = 11.0              # deck
DT = 3.0               # deck thickness
XD = 27.4              # half length of the deck piece
XA = 17.6              # lava face of the abutments
XP = 23.2              # pylon axis
CW = 10.3              # half of the clear width between the railings
YE = 12.5              # outer faces
PINS = [(s * 24.2, t * 8.2) for s in (-1, 1) for t in (-1, 1)]


def abutment(rng):
    """East abutment: a seat for the deck, four steps down to the ground, horned cheeks."""
    zs = DZ - DT
    x0, x1 = XD + 0.25, 37.6
    n = 4
    run, rise = (x1 - x0) / n, (DZ - PH) / n
    m = [box(XA, x0 + 0.3, -YE + 0.5, YE - 0.5, 0.5, zs)]
    for i in range(n):
        a, z = x0 + i * run, DZ - i * rise
        m.append(box(x0 - 0.1, a + run, -YE + 0.5, YE - 0.5, 0.5, z - 0.45))
        y = -CW + 0.1
        while y < CW - 0.2:                                             # slabs across the tread
            w = rng.uniform(3.4, 6.0) if CW - y > 8 else CW - 0.1 - y
            m.append(box(a + 0.02, a + run - 0.2, y, y + w - fdm_pick(0.4, 0.6), z - 1.0, z - rng.uniform(0, 0.18)))
            y += w
        m.append(box(a + run - 0.7, a + run, -CW, CW, z - rise, z - 0.1))                   # worn nosing
    for s in (-1, 1):                                                   # cheeks along the steps, ending in a horned post
        m.append(hull([(x, y, z) for y in (s * CW, s * (YE - 0.5)) for x, z in ((x0, 1), (x1, 1), (x0, DZ + 1.6), (x0 + 1.2, DZ + 1.6), (x1, PH + 2.6))]))
        ph = PH + 6.0
        m.append(box(x1 - 2.6, x1, *sorted((s * CW, s * YE)), 1, ph))
        m.append(horn([(x1 - 1.3, s * (CW + 1.1), ph - 0.6), (x1 - 0.9, s * (CW + 1.15), ph + 2.4), (x1 - 1.6, s * (CW + 1.1), ph + 4.6), (x1 - 3.0, s * (CW + 1.0), ph + 6.4)], 1.1, fdm_pick(0.4, 0.55), 3, 14))
        side = basalt_face(x1 - 2.7 - XA, PH - 0.3, DZ + 3, rng, proud=(0.12, 0.45)).translate(((XA + x1 - 2.7) / 2, -YE + 0.5, 0))
        side = side ^ hull([(x, y, z) for y in (-20, 0) for x, z in ((XA, 0), (x1, 0), (XA, zs), (x0, zs), (x0 + 0.01, DZ + 1.2), (x0 + 1.2, DZ + 1.2), (x1, PH + 2.3))])
        side = side ^ (box(XA, x0, -20, 0, 0, zs) + box(x0, x1, -20, 0, 0, 40))
        m.append(side if s < 0 else side.mirror((0, 1, 0)))
    m.append(turn(basalt_face(2 * YE - 1.4, 0.8, zs - 0.3, rng, (2.4, 3.6), (2.4, 5.0), (0.2, 0.9)).translate((0, -0.0, 0)), 0, 0, -90).translate((XA, 0, 0)))
    m += [columns(XA - 1.2, y, LAVA, rng, k, h, 1.25) for y, k, h in ((-9.6, 5, 5.6), (-2.0, 4, 3.4), (7.2, 6, 4.8))]
    for x, y in PINS:
        if x > 0:
            m.append(cyl(x, y, zs - 0.3, 1.5, 1.4, 24, r2=1.25))
    return U(m)


def pylon(rng):
    """Horned portal across the deck at the origin (faces to -x and +x; built along Y after a turn)."""
    top = DZ + 37.0
    d = 2.5
    prof = [(-YE, DZ - DT), (YE, DZ - DT), (YE, DZ + 29), (YE - 1.0, DZ + 31), (YE - 1.0, DZ + 33), (5.2, top), (3.4, top + 2.4), (-3.4, top + 2.4), (-5.2, top), (-YE + 1.0, DZ + 33), (-YE + 1.0, DZ + 31), (-YE, DZ + 29)]
    pf = CrossSection([_ccw(prof)])
    slab = lambda cs, y0, y1: Manifold.extrude(cs, y1 - y0).rotate((90, 0, 0)).translate((0, y1, 0))
    m = [slab(pf, -d + 0.7, d - 0.7), slab(pf ^ rect(-YE, YE, 0, DZ + 6), -d, d)]
    arch = pointed_shape(0, DZ, 2 * CW, 33.0, -9, 9)
    ringy = [pointed_shape(0, DZ - 0.3, 2 * CW, 33.3, -d, d, grow=1.3) ^ box(-YE, YE, -9, 9, 0, 99)]
    m = [D(U(m + ringy), [arch])]
    out = []
    for q in (0, 180):
        f = []
        for t, L in ((14, 3.0), (26, 4.4), (38, 6.0), (49, 4.2)):       # fangs under the arch
            zsp = DZ + 33.0 - 2 * CW * math.sqrt(3) / 2
            x, z = -CW + 2 * CW * math.cos(math.radians(t)), zsp + 2 * CW * math.sin(math.radians(t))
            if q == 0:
                f += [fang(s * (x + 0.4), 0, z + 0.6, L, fdm_pick(1.15, 1.25), (-s * 0.6, 0)) for s in (-1, 1)]
        f.append(mark(2, 2.9, -d + 0.1, -d + 1.2).translate((0, 0, DZ + 36.2)))
        for s in (-1, 1):                                               # iron straps with rivets up the legs
            for z in (DZ + 8.5, DZ + 15.5, DZ + 22.5):
                f.append(box(*sorted((s * (CW + 0.01), s * YE)), -d + 0.1, 0, z, z + 1.5) if z < DZ + 16 else hull([(s * x_, y_, z_) for x_ in (CW + 0.3, YE) for y_ in (-d + 0.1, 0) for z_ in (z, z + 1.5)]))
                f.append(ball(s * (YE - 1.0), -d + 0.15, z + 0.75, 0.55, seg=12))
        f = D(U(f), [arch]) + U(f[:8] if q == 0 else [])
        out.append(f.rotate((0, 0, q)))
    for s in (-1, 1):                                                   # the great horns, and a spur below each
        out.append(horn([(s * 9.0, 0, DZ + 32.0), (s * 10.2, 0, DZ + 36.5), (s * 10.6, 0, DZ + 41.5), (s * 9.6, 0, DZ + 46.5), (s * 6.8, 0, DZ + 51.0)], 2.0, fdm_pick(0.45, 0.6), fdm_pick(4, 0), 20))
        out.append(horn([(s * 5.0, 0, top - 0.8), (s * 5.7, 0, top + 2.4), (s * 5.4, 0, top + 5.2), (s * 4.4, 0, top + 7.4)], 1.3, fdm_pick(0.42, 0.55), 0, 14))
    out.append(skull(0, 0, top + 2.0, 2.3, 0, True))
    # outer sides of the legs: sunk panels with a mark, and masonry joints on the faces above the arch
    g = fdm_pick(0.4, 0.6)
    cut = []
    for s in (-1, 1):
        lozenge = lambda z: hull([(x, y, z + v) for y, f in ((-0.5, 0.45), (0.3, 1.0)) for x, v in ((-1.5 * f, 0), (1.5 * f, 0), (0, -2.4 * f), (0, 2.4 * f))])
        side = [lozenge(DZ + z) for z in fdm_pick((5.4, 19.4), (5.4, 12.4, 19.4, 26.0))]
        if not config.FDM:
            side += [mark(k, 1.75, -0.5, 1, ring=False, w=0.6).translate((0, 0, DZ + z)) for k, z in ((3, 12.4), (1, 26.0))]
        side += [box(-9, 9, -0.45, 1, z, z + g) for z in (DZ + 1.6, DZ + 8.8, DZ + 15.8, DZ + 22.8, DZ + 28.8)]
        cut.append(turn(U(side).mirror((0, 1, 0)).translate((0, -YE, 0)), 0, 0, 90 * s))
        for q in (-1, 1):
            f = [hull([(s * (x0 + e), q * y, z0 + 0.0), (s * (x0 + e + g), q * y, z0), (s * (x1_ + e), q * y, z1), (s * (x1_ + e + g), q * y, z1)] + [(s * (x0 + e), q * 9, z0), (s * (x0 + e + g), q * 9, z0), (s * (x1_ + e), q * 9, z1), (s * (x1_ + e + g), q * 9, z1)])
                 for e in (0,) for y in (d - 0.7 - 0.4,) for x0, z0, x1_, z1 in ((6.6, DZ + 29.0, 8.0, DZ + 35.4),)]
            cut += f
    return D(U(m + out), cut).rotate((0, 0, 90))


def bridge_deck(rng):
    zb = DZ - DT
    g = 0.3
    m = [box(-XD, XD, -CW - 0.6, CW + 0.6, zb, DZ - 0.45), box(-XD, XD, -YE, -CW, zb, DZ + 1.2), box(-XD, XD, CW, YE, zb, DZ + 1.2)]
    cut = []
    xs = np.linspace(-XD, XD, 12)
    for i, (a, b) in enumerate(zip(xs[:-1], xs[1:])):                   # tread plates, every second one an open grate
        m.append(box(a + (0 if i == 0 else g / 2), b - (0 if i == 10 else g / 2), -CW - 0.1, CW + 0.1, zb + 1, DZ))
        if i % 2 and 1 < i < 9:
            n = 7
            p = 17.6 / n
            w = p - fdm_pick(1.1, 1.3)
            cut += [box(a + fdm_pick(0.95, 1.35), b - fdm_pick(0.95, 1.35), -8.8 + p * (k + 0.5) - w / 2, -8.8 + p * (k + 0.5) + w / 2, 0, 40) for k in range(n)]
        else:                                                           # checker studs, low enough for a base to stand on
            m += [hull([(x + dx, y + dy, z) for z, r in ((DZ - 0.2, 0.62), (DZ + 0.22, 0.3)) for dx, dy in ((r * 1.6, 0), (-r * 1.6, 0), (0, r), (0, -r))])
                  for ix, x in enumerate(np.linspace(a + 1.2, b - 1.2, 3)) for y in np.arange(-8.6 + 1.1 * (ix % 2), 9, 2.45)]
    m = D(U(m), cut)
    py = pylon(rng)
    m = [m] + [py.rotate((0, 0, 0 if s > 0 else 180)).translate((s * XP, 0, 0)) for s in (-1, 1)]      # skulls look outward
    # main chains from the pylons, hangers, a lower guard chain, fascia with rivets and marks
    yc = CW + 1.1
    xt, zt, zm = XP - 1.6, DZ + 28.5, DZ + 11.0
    sag = zt - zm
    r = fdm_pick(0.62, 0.8)
    n = 7
    zc = lambda x: zm + sag * (x / xt) ** 2
    hx = [-15.6, -10.4, -5.2, 0.0, 5.2, 10.4, 15.6]
    nodes = [-xt] + hx + [xt]
    for s in (-1, 1):
        y = s * yc
        m += [chain((a, y, zc(a)), (b, y, zc(b)), 0.15, fdm_pick(1.45, 0.94)) for a, b in zip(nodes[:-1], nodes[1:])]
        for i, x in enumerate(hx):
            m += [cyl(x, y, DZ + 0.6, r, zc(x) - DZ - 0.4, 14), ball(x, y, zc(x), 1.15, seg=16), cyl(x, y, DZ + 1.0, 1.15, 1.3, 16, r2=r + 0.1), ball(x, y, DZ + 6.0, r + 0.45, seg=14)]
        m += [chain((a, y, DZ + 6.0), (b, y, DZ + 6.0), 0.9, fdm_pick(1.4, 0.94)) for a, b in zip([-XP + 2] + hx, hx + [XP - 2])]
        m += [horn([(x, y, DZ + 1.0), (x, y, DZ + 2.4), (x + 0.15, y, DZ + 4.2)], 0.95, fdm_pick(0.4, 0.55), seg=12) for x in (-13, -7.8, -2.6, 2.6, 7.8, 13)]
        fas = [] if config.FDM else [box(-XD, XD, -YE - 0.15, -YE + 0.2, zb, zb + 1.2), box(-XD, XD, -YE - 0.15, -YE + 0.2, DZ, DZ + 1.2)]
        fas += [ball(x, -YE, zb + 2.2, 0.55, (1, 0.35, 1), 12) for x in np.linspace(-26, 26, 27)]
        fas = U(fas) ^ box(-XD, XD, -G / 2 + 0.03, 0, 0, 99)
        m.append(fas if s < 0 else fas.mirror((0, 1, 0)))
    m = D(U(m), [cyl(x, y, zb - 1, 1.75, 2.55, 24) for x, y in PINS])
    return m ^ box(-XD, XD, -G / 2 + 0.02, G / 2 - 0.02, zb, 200)


def lava_bridge(seed=248):
    """Chain Bridge over Lava (#248), 3x1. See the module docstring."""
    rng = np.random.default_rng(seed)
    tile = crust_tile(3, 1, rng, pools=((-4.0, 2.5, 5.0), (10.0, -3.4, 4.2)), swells=((-12, -3, 5, 0.7), (3, -3, 4, 0.8)))
    e = abutment(rng)
    w = abutment(rng).rotate((0, 0, 180))
    parts = [tile, e, w, skull(-4.4, 2.8, LAVA - 1.0, 1.9, 24).rotate((0, 0, 0))]
    parts += [horn([(x, y, LAVA - 0.5), (x + 0.6 * d, y - 0.4, LAVA + 2.2), (x + 2.0 * d, y - 0.9, LAVA + 3.9), (x + 3.8 * d, y - 1.2, LAVA + 4.6)], 0.95, fdm_pick(0.42, 0.55), seg=12) for x, y, d in ((6.2, 5.4, 1), (8.8, 6.2, 1), (11.4, 6.6, 1))]      # ribs of something that fell in
    base = U(parts) ^ box(-3 * G / 2, 3 * G / 2, -G / 2, G / 2, 0, 99)
    return {"base": base, "deck": bridge_deck(rng)}


lava_bridge.open_view = (("deck",), ())


# ------------------------------------------------------------------ Lava Pool and Vents (#250)
def column_stand(x, y, z, rng, r_top=12.6, R=3.0, room=None):
    """Basalt columns whose tops are level over a circle of radius r_top at z, with lower broken ones round them.
    room: CrossSection the columns keep inside."""
    p = R * math.sqrt(3)
    gap = fdm_pick(0.4, 0.6)
    hexa = [(R * math.cos(math.radians(60 * k)), R * math.sin(math.radians(60 * k))) for k in range(6)]
    a0 = 0.0
    full, top, m = [], [], []
    for i in range(-6, 7):
        for j in range(-6, 7):
            cx, cy = 1.5 * R * i, p * (j + 0.5 * (i % 2))
            d = math.hypot(cx, cy)
            if d > r_top + 2.2 * R:
                continue
            cs = CrossSection([_ccw([(x + cx + a, y + cy + b) for a, b in hexa])])
            if room is not None:
                cs = cs ^ room
            if cs.area() < 5:
                continue
            q = cs.offset(-gap / 2, JoinType.Miter)
            if d < r_top + 0.55 * R:
                full.append(cs)
                m.append(Manifold.batch_hull([extrude(q, 0.6, z - 0.35), extrude(q.offset(-0.3, JoinType.Miter), 0.6, z)]))
            elif rng.random() < 0.8:
                h = LAVA + (z - LAVA) * rng.uniform(0.25, 0.8)
                t = rng.uniform(-0.22, 0.22, 2)
                o = q.to_polygons()[0]
                m.append(hull([(a, b, 0.6) for a, b in o] + [(a, b, h + t[0] * (a - x - cx) + t[1] * (b - y - cy)) for a, b in o]))
    core = CrossSection.batch_boolean(full, OpType.Add).offset(0.02).offset(-0.75, JoinType.Miter)
    m.append(extrude(core, 0.5, z - 0.8))
    return U(m)


def vent(x, y, rng, h=6.0, r=6.2, rc=2.5):
    """Spatter cone with a glowing throat: overlapping tongues of lava that ran down from the rim and froze at different
    lengths, clots thrown on top. Returns (solid, throat z)."""
    zt = PH + h
    prof = lambda t: rc + 0.7 + (r - rc - 0.7) * t ** 1.5                # radius at the fraction t of the way down
    m = [lathe([(0, 0.6)] + [(prof(t), zt - 0.4 - (h + 0.4) * t) for t in np.linspace(1, 0, 9)] + [(0, zt - 0.4)], x, y, 0, 36)]
    n = 15
    for k in range(n):
        a = 360 * k / n + rng.uniform(-9, 9)
        e = 1.08 if k % 5 == 0 else rng.uniform(0.35, 1.0)
        w = rng.uniform(0.75, 1.15)
        T = np.linspace(0, e, 7)
        b = [ball(*polar(x, y, prof(t) - w * 0.25, a + 9 * math.sin(5 * t + k)), max(PH - 0.4, zt - 0.4 - (h + 0.2) * t), w * (0.85 + 0.45 * t / e), seg=12) for t in T]
        m += [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]
    for _ in range(9):
        t = rng.uniform(0.1, 0.95)
        m.append(ball(*polar(x, y, prof(t), rng.uniform(0, 360)), zt - 0.4 - h * t, rng.uniform(0.9, 1.5), (1.2, 1, 0.75), 9))
    return D(U(m), [cyl(x, y, zt - 2.0, rc - 0.8, 6.0, 28, r2=rc + 1.0)]), zt - 2.0


def steam(x, y, z, h, rng):
    """Billowing steam: a leaning column of rolling puffs that widens upwards and breaks into three heads."""
    m = []
    n = 9
    for i, t in enumerate(np.linspace(0, 1, n)):
        cx, cy = x + 2.6 * math.sin(2.6 * t) * t, y + 1.6 * math.sin(4.0 * t)
        q = 1.5 + 1.9 * t ** 0.8 * (1.0 if t < 0.85 else 0.85)
        cz = z + (h - 3.0) * t
        m.append(ball(cx, cy, cz, q, seg=20))
        a0 = 47 * i
        for k in range(4 if i else 0):
            a = a0 + 90 * k + rng.uniform(-14, 14)
            m.append(ball(*polar(cx, cy, q * 0.6, a), cz + rng.uniform(-0.5, 0.7), q * rng.uniform(0.6, 0.78), seg=16))
    for a, d, u, q in ((40, 2.2, 1.4, 2.0), (170, 2.0, 2.4, 1.7), (285, 2.4, 0.6, 1.8)):
        m.append(ball(*polar(cx, cy, d, a), cz + u, q, seg=18))
    return U(m)


def reaching_hand(x, y, z, ang):
    """A burnt hand and forearm rising out of the lava."""
    r = fdm_pick(0.55, 0.7)
    m = [lay([(0, 0, -1), (0.2, 0, 2.6), (0.0, -0.1, 5.0)], 1.15, 12), ball(0, -0.1, 5.8, 1.45, (1.05, 0.7, 1.05), 14)]
    for k, (a, L) in enumerate(((-34, 2.4), (-12, 3.1), (9, 3.2), (30, 2.7))):
        s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
        m.append(lay([(s * 1.1, -0.1, 5.8 + c * 1.0), (s * (1.1 + L * 0.55), -0.4, 5.8 + c * (1.0 + L * 0.55)), (s * (1.1 + L * 0.8), -1.5, 5.8 + c * (1.0 + L * 0.85))], r, 10))
    m.append(lay([(-1.0, 0, 5.2), (-2.3, -0.5, 5.9), (-2.7, -1.4, 6.9)], r, 10))
    return U(m).rotate((0, 0, ang)).translate((x, y, z))


def fire_pit(seed=250):
    """Lava Pool and Vents (#250), 2x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    room = rect(-24.6, 24.6, -24.6, 24.6)
    A, B = (-10.6, 10.0), (12.6, -14.6)
    F, S = (15.0, 14.6), (-15.2, -15.0)
    tile = crust_tile(2, 2, rng, pools=((3.4, -3.4, 5.0), (-3.6, -14.0, 4.4), (17.4, 0.6, 3.4)), swells=((15, 15, 11, 1.0), (-15, -15, 11, 1.0)),
                      slabs=((-1.4, -8.6, 3.0, 25, 34), (8.6, 3.6, 3.0, 150, 30), (-20.4, -5.2, 2.9, 200, 28), (4.6, 16.2, 2.9, -70, 36), (2.4, -20.2, 2.8, 80, 26)), lift=0.8)
    keep = room - CrossSection.circle(8.4, 48).translate(F) - CrossSection.circle(8.4, 48).translate(S) - CrossSection.circle(4.4, 48).translate((3.8, -3.6)) - CrossSection.circle(3.6, 48).translate((-3.6, -14.6))
    parts = [tile, column_stand(*A, 12.0, rng, room=keep), column_stand(*B, 6.0, rng, 5.4, room=keep)]
    v, zt = vent(*F, rng, 6.5, 6.6, 2.7)
    parts += [v, flame(F[0], F[1], zt - 0.3, 19.0, 2.9, rng, 6), flame(F[0], F[1], zt - 0.3, 11.0, 3.3, rng, 7)]
    v, zt = vent(*S, rng, 4.6, 6.4, 2.5)
    parts += [v, steam(S[0], S[1], zt + 0.2, 20.0, rng)]
    parts += [reaching_hand(3.8, -3.6, LAVA, 15), skull(-3.6, -14.6, LAVA - 0.8, 1.9, -20)]
    return {"tile": U(parts) ^ box(-G, G, -G, G, 0, 99)}


fire_pit.open_view = ((),)


# ------------------------------------------------------------------ Ash-Waste Hovels (#249)
TW = 2.6               # hut walls
WH = 35.2              # wall heads
SEAT = 1.2             # depth and width of the 45-degree seat in a wall head
HUT_A = [(-23.5, 0.6), (-1.8, 0.6), (-1.2, 9.0), (-3.4, 22.6), (-14.6, 23.6), (-23.5, 20.8)]
HUT_B = [(3.0, -3.6), (22.4, -3.6), (23.5, 4.6), (23.5, 17.6), (16.6, 20.2), (2.6, 18.4)]


def grown(P, d):
    return CrossSection([P]).offset(d, JoinType.Miter)


def loft(a, z0, b, z1):
    """Hull of outline a at z0 and outline b at z1."""
    return Manifold.batch_hull([extrude(a, z0, z0 + 0.001), extrude(b, z1 - 0.001, z1)])


def edges(P):
    """Sides of a counter-clockwise outline: (length, function that puts a face-local solid on the side)."""
    out = []
    for (ax, ay), (bx, by) in zip(P, P[1:] + P[:1]):
        L = math.hypot(bx - ax, by - ay)
        a = math.degrees(math.atan2(by - ay, bx - ax))
        out.append((L, lambda m, a=a, x=(ax + bx) / 2, y=(ay + by) / 2: m.rotate((0, 0, a)).translate((x, y, 0))))
    return out


def lashed_bones(L, z0, z1, rng):
    """Face-local: long bones stood side by side and tied with two cords."""
    m = []
    n = max(2, int(L / 2.9))
    for i in range(n):
        x = -L / 2 + (i + 0.5) * L / n
        t = z1 - rng.uniform(0.6, 3.0)
        m.append(bone((x + rng.uniform(-0.3, 0.3), -0.25, z0 + 1.2), (x + rng.uniform(-0.3, 0.3), -0.25, t - 1.2), 1.05))
    for z in (z0 + (z1 - z0) * 0.3, z0 + (z1 - z0) * 0.7):
        m += [box(-L / 2 + 0.2, L / 2 - 0.2, -1.6, 0.2, z + q, z + q + fdm_pick(0.75, 1.2)) for q in (0, fdm_pick(1.05, 1.7))]
    return U(m)


def hut(P, rng, clad, door, holes=()):
    """Walls of a hut on outline P. clad: cladding per side ('slag', 'scrap', 'bone'); door: (side, offset, w, h);
    holes: (side, offset, z, r) spy holes barred with a bone. Returns (solid, inside outline)."""
    inn = grown(P, -TW)
    body = extrude(grown(P, 0), 0.5, WH)
    tex, cut, extra, room_tex = [], [], [], []
    es = edges(P)
    for i, ((L, put), c) in enumerate(zip(es, clad)):
        z0, z1 = PH - 0.3, WH - 0.2
        if c == "slag":
            t = slag_face(L - 1.0, z0, z1, rng)
        elif c == "scrap":
            t = on_wall(scrap_field(-L / 2 + 0.6, L / 2 - 0.6, z0, z1, rng)) ^ box(-L / 2 - 0.4, L / 2 + 0.4, -4, 1, z0, z1)
        else:
            t = lashed_bones(L - 1.2, z0, z1, rng)
        tex.append(put(t))
        # inside: rough blocks pressed into the slag, none at the seat
        w = L - 2 * TW - 1.0
        if w > 3:
            room_tex.append(put(on_wall(pave(rect(-w / 2, w / 2, PH, WH - 3.4), 0, rng, 4.8, 0.3)).mirror((0, 1, 0)).translate((0, TW, 0))))
    for x, y in P:                                                      # corner posts of tusk, foot in the ground, tip over the wall head
        c = np.mean(P, axis=0)
        d = (np.array([x, y]) - c) / np.linalg.norm(np.array([x, y]) - c)
        q = np.array([x, y]) - d * 1.1
        extra.append(horn([(*(q + d * 0.2), 1.0), (*(q + d * 0.5), 12.0), (*(q + d * 0.3), 24.0), (*(q - d * 0.1), WH - 0.9)], 1.7, 1.25, 5, 16) ^ box(-99, 99, -99, 99, 0, WH - 0.4))
    k, u, w, h = door
    put = es[k][1]
    cut.append(put(pointed_shape(u, PH, w, h, -6, TW + 2)))
    for s in (-1, 1):                                                   # two tusks lean together over the door
        extra.append(put(horn([(u + s * (w / 2 + 1.0), -1.3, 1.2), (u + s * (w / 2 + 2.1), -1.6, h * 0.35), (u + s * (w / 2 + 0.9), -1.5, h * 0.72), (u + s * 1.6, -1.5, PH + h + 1.9), (u - s * 2.4, -1.4, PH + h + 4.4)], 1.65, fdm_pick(0.6, 0.7), 6, 16)))
    for k2, u2, z, r in holes:
        p2 = es[k2][1]
        cut.append(p2(cyl_y(u2, z, r, -6, TW + 2, 24)))
        extra.append(p2(U([bone((u2 - 0.6, -0.1, z - r - 0.8), (u2 + 0.6, -0.1, z + r + 0.8), 0.8), D(cyl_y(u2, z, r + 1.3, -1.7, 0.6, 24), [cyl_y(u2, z, r, -6, 6, 24)])])))
    m = D(U([body] + tex), [extrude(inn, PH - 0.45, 99), loft(inn.offset(-0.01), WH - SEAT, inn.offset(SEAT, JoinType.Miter), WH + 0.01)] + cut)
    room = extrude(inn.offset(-0.01), PH, 99)
    extra = D(U(extra), cut + [room, loft(inn.offset(-0.01), WH - SEAT, inn.offset(SEAT, JoinType.Miter), WH + 0.01)])
    room_tex = D(U(room_tex), cut)
    floor = pave(inn.offset(-0.1), PH, rng, 4.6, 0.12)
    return U([m, extra, room_tex, floor]) ^ box(-99, 99, -99, 99, 0, WH), inn


def hut_roof(P, rng, kind, lean=(0.0, 0.0), rise=14.5):
    """Lift-off roof for the hut on outline P: frustum with a 45-degree plug in the wall head seat, hollow inside."""
    inn = grown(P, -TW)
    c = np.array(CrossSection([P]).bounds()).reshape(2, 2).mean(axis=0) + np.array(lean)
    shrink = lambda f: CrossSection([[(c[0] + (x - c[0]) * f, c[1] + (y - c[1]) * f) for x, y in P]])
    ov = 1.5
    z1, z2 = WH + ov, WH + ov + 1.3
    cl = fdm_pick(0.2, 0.3)
    f1 = 0.24
    zt = z2 + rise
    eave = grown(P, ov)
    m = [loft(inn.offset(-cl, JoinType.Miter), WH - SEAT + 0.15, inn.offset(SEAT - cl, JoinType.Miter), WH + 0.15), extrude(grown(P, -0.4), WH + 0.02, WH + 0.6),
         loft(grown(P, 0.0), WH + 0.02, eave, z1), extrude(eave, z1 - 0.01, z2), loft(grown(P, ov - 0.7), z2 - 0.01, shrink(f1), zt)]
    # cladding, side by side
    lo = grown(P, ov - 0.7).to_polygons()[0]
    lo = [tuple(q) for q in lo]
    hi = [(c[0] + (x - c[0]) * f1, c[1] + (y - c[1]) * f1) for x, y in P]
    k0 = min(range(len(lo)), key=lambda k: math.dist(lo[k], P[0]))
    lo = lo[k0:] + lo[:k0]
    clad, ribs = [], []
    for i in range(len(P)):
        j = (i + 1) % len(P)
        a, b, d, e = (np.array([*lo[i], z2]), np.array([*lo[j], z2]), np.array([*hi[j], zt]), np.array([*hi[i], zt]))
        X = (b - a) / np.linalg.norm(b - a)
        N = np.cross(X, (d + e) / 2 - (a + b) / 2)
        N = N / np.linalg.norm(N)
        V = np.cross(N, X)
        O = (a + b) / 2
        uv = lambda q: ((q - O) @ X, (q - O) @ V)
        quad = CrossSection([_ccw([uv(q) for q in (a, b, d, e)])])
        x0, y0, x1, y1 = quad.bounds()
        if kind == "scrap":
            t = scrap_field(x0, x1, y0, y1, rng, 6.4, 6.0) ^ extrude(quad.offset(0.2, JoinType.Miter), -1, 4)
        else:
            t = pave(quad, 0.1, rng, 5.2, 0.9)
            for _ in range(int(quad.area() / 45)):
                x, y = rng.uniform(x0, x1), rng.uniform(y0, y1)
                t = t + (ball(x, y, 0.4, rng.uniform(1.0, 1.8), (1.2, 1.0, 0.7), 14) ^ extrude(quad, -1, 4))
        clad.append(t.transform(np.column_stack([X, V, N, O])))
        n2 = np.array([*(np.array(lo[i]) - c), 0.0])
        n2 = n2 / np.linalg.norm(n2)
        A, E = np.array([*lo[i], z2]), np.array([*hi[i], zt])
        if kind == "scrap":                                             # ribs of a great beast up the hips, tips past the smoke hole
            ribs.append(horn([A - n2 * 0.6 + (0, 0, 0.2), A + (E - A) * 0.33 + n2 * 1.0 + (0, 0, 0.8), A + (E - A) * 0.7 + n2 * 0.9 + (0, 0, 0.6), E + n2 * 0.6 + (0, 0, 1.0), E + n2 * 0.9 + (0, 0, 5.0), E - n2 * 1.0 + (0, 0, 8.4)], 1.5, fdm_pick(0.5, 0.6), 0, 14))
        else:
            ribs.append(bone(A - n2 * 1.3 + (0, 0, 2.2), E + n2 * 0.2 + (0, 0, 0.6), 1.15))
    if kind == "scrap":                                                 # smoke hole with a wisp caught in it
        ribs += [D(extrude(shrink(f1).offset(0.6), zt - 1.5, zt + 1.4), [extrude(shrink(f1).offset(-1.2), zt - 0.4, zt + 3)])]
        ribs += [lay([(c[0], c[1], zt - 1), (c[0] + 1.0, c[1], zt + 2.4), (c[0] - 0.8, c[1] + 0.6, zt + 5.2), (c[0] + 0.4, c[1] - 0.4, zt + 7.8)], fdm_pick(1.0, 1.1), 14)]
    else:
        ribs += [extrude(shrink(f1).offset(0.9), zt - 1.0, zt + 1.2), skull(c[0], c[1] - 0.4, zt + 0.9, 3.0, 0, True)]
    m = U(m + clad + ribs)
    lim = Manifold.batch_hull([extrude(grown(P, 0.0), WH, WH + 0.01), extrude(grown(P, 5.0), WH + 5.0, zt + 30)]) + extrude(grown(P, 0.0), WH - 3, WH + 0.01)
    # hollow: from the plug up to a small roof top, everywhere steeper than 45 degrees
    hol = loft(inn.offset(-cl - 1.35, JoinType.Miter), WH - SEAT + 0.14, shrink(0.10), zt - 3.6)
    return D(m ^ lim, [hol]) ^ box(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, 0, 200)


def cuff(x, y, z, ang, r=1.9, open_=True):
    """Iron cuff lying on the ground, sprung open."""
    t = fdm_pick(0.6, 0.75)
    m = Manifold.revolve(rect(r - t, r + t, -0.3, 1.5), 28)
    if open_:
        m = m - hull([(0, 0, -2), (0, 0, 3), (5, -2.6, -2), (5, -2.6, 3), (5, 2.6, -2), (5, 2.6, 3)])
    return U([m, ball(-r - 0.5, 0, 0.6, 0.95, seg=12)]).rotate((0, 0, ang)).translate((x, y, z))


def ground_chain(P, z, s=1.3):
    """Chain dropped on the ground along P."""
    return U([chain((*a, z), (*b, z), 0.0, s) for a, b in zip(P[:-1], P[1:])])


def hearth(x, y, z, rng):
    """Meager fire: a broken ring of slag, three embers and one low flame under a dented pot on bone legs."""
    m = [cyl(x, y, z - 0.6, 3.6, 0.9, 28)]
    for k in range(8):
        if k == 5:
            continue
        r = rng.uniform(1.1, 1.5)
        m.append(ball(*polar(x, y, 3.7, 45 * k + rng.uniform(-8, 8)), z + 0.5, r, (1.1, 1, 0.8), 10))
    m += [rod((x - 2.4, y - 0.8, z + 0.6), (x + 2.0, y + 1.0, z + 0.9), 0.75, 12), rod((x + 1.6, y - 1.9, z + 0.6), (x - 1.2, y + 2.0, z + 1.0), 0.7, 12)]
    m += [flame(x, y, z + 0.5, 4.4, 1.3, rng, 4)]
    top = (x, y, z + 11.5)
    for a in (35, 155, 275):
        m.append(bone((*polar(x, y, 4.9, a), z + 0.3), (*polar(x, y, 0.9, a + 180), z + 12.0), 0.7))
    pr = 2.3
    pot = D(lathe([(0, 0), (1.3, 0), (pr, 1.2), (pr, 2.9), (pr + 0.35, 3.3), (pr + 0.35, 3.9), (0, 3.9)], x, y, z + 5.0, 28), [cyl(x, y, z + 7.6, pr - 0.85, 3, 24)])
    m += [pot, rod((x, y, z + 6.5), top, fdm_pick(0.6, 0.75), 12)]
    return U(m)


def bed(L, w, rng):
    """Bedding along x, foot at z = 0: a heap of ash and rag, a torn blanket with folds, a bundle for a pillow."""
    m = [hull([(sx * (L / 2 - q), sy * (w / 2 - q), z) for sx in (-1, 1) for sy in (-1, 1) for q, z in ((0.3, -0.5), (0, 0.4), (0.9, 1.5))])]
    m += [lay([(-L * 0.12 + 0.9 * math.sin(k * 2.1), y, 1.45), (L * 0.18, y + 0.5 * math.sin(k * 3.0), 1.75), (L / 2 - 0.9, y * 0.95, 1.3)], fdm_pick(0.6, 0.75), 10) for k, y in enumerate(np.linspace(-w / 2 + 1.2, w / 2 - 1.2, 5))]
    m += [box(-L * 0.17, -L * 0.17 + 1.3, -w / 2 + 0.1, w / 2 - 0.1, 0, 2.2)]                             # turned-down edge
    m += [ball(-L / 2 + 2.0, 0, 1.6, 1.7, (0.95, w / 4.4, 0.8), 18), box(-L / 2 + 1.7, -L / 2 + 2.4, -w / 2 + 0.9, w / 2 - 0.9, 0.5, 3.1)]
    for k in range(6):
        y = rng.uniform(-w / 2 + 0.6, w / 2 - 0.6)
        m.append(rod((-L / 2 + 0.4, y, 0.7), (-L / 2 + rng.uniform(3.4, 5), y + rng.uniform(-0.8, 0.8), 1.7), fdm_pick(0.4, 0.55), 8))
    return U(m)


def begging_bowl(x, y, z):
    """Cracked bowl with two coins in it on a square of rag."""
    m = [hull([(x + a, y + b, z + q) for a, b in ((-3.4, -2.6), (3.0, -3.0), (3.5, 2.4), (-2.9, 2.9)) for q in (-0.4, 0.45)])]
    b = D(lathe([(0, 0), (1.2, 0), (1.4, 0.5), (2.5, 2.2), (2.6, 2.9), (0, 2.9)], x, y, z + 0.3, 32), [lathe([(0, 1.3), (1.0, 1.3), (fdm_pick(1.65, 1.3), 2.3), (fdm_pick(1.8, 1.45), 4), (0, 4)], x, y, z + 0.3, 28)])
    b = D(b, [hull([(x - 0.1, y - 1.5, z + 1.9), (x - 0.9, y - 4, z + 4.4), (x + 0.9, y - 4, z + 4.4), (x - 0.9, y - 1.2, z + 4.4), (x + 0.9, y - 1.2, z + 4.4)])])
    m += [b, cyl(x - 0.5, y + 0.3, z + 1.3, 0.85, 0.75, 16), cyl(x + 0.55, y - 0.1, z + 1.3, 0.85, 1.1, 16), cyl(x + 2.4, y - 2.2, z + 0.2, 0.85, 0.75, 16)]
    return U(m)


def ash(rng, bumps):
    """Drifted ash: smooth mounds (x, y, rx, ry, turn, height) with wind ripples on them."""
    def f(X, Y):
        Z = np.full_like(X, 0.9)
        for x, y, rx, ry, a, h in bumps:
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            U_, V_ = (X - x) * c + (Y - y) * s, -(X - x) * s + (Y - y) * c
            d = (U_ / rx) ** 2 + (V_ / ry) ** 2
            Z = np.maximum(Z, 0.9 + (h + 1.1) * np.clip(1 - d, 0, None) ** 0.8) + 0.0
        on = np.clip((Z - 2.2) / 1.0, 0, 1)
        return Z + on * 0.24 * np.sin(2 * math.pi * (X * 0.86 + Y * 0.5 + 0.7 * np.sin(Y * 0.45)) / 2.3)
    e = G - 0.9                                                         # drifts run out before the edge of the plate
    return heightfield(lambda X, Y: np.minimum(f(X, Y), 1.9 + 1.1 * np.minimum(e - np.abs(X), e - np.abs(Y))), -G + 0.9, G - 0.9, -G + 0.9, G - 0.9, 0.4 if config.QUALITY == "print" else 0.8, 0.5)


def ash_hovels(seed=249):
    """Ash-Waste Hovels (#249), 2x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    plate = basalt_plate(2, 2, rng, skip=grown(HUT_A, 0.2) + grown(HUT_B, 0.2), size=5.0)
    a, ia = hut(HUT_A, rng, ("slag", "bone", "scrap", "slag", "bone", "scrap"), (0, 0.0, 13.0, 30.0), ((2, 0.0, 22.0, 2.4), (5, 0.0, 22.0, 2.4)))
    b, ib = hut(HUT_B, rng, ("scrap", "bone", "slag", "bone", "scrap", "slag"), (0, 0.0, 13.0, 30.0), ((2, 0.0, 22.0, 2.4), (4, 0.0, 22.0, 2.4)))
    drift = ash(rng, ((-25, 0, 8, 6, 20, 5.0), (-1.5, -2, 5, 7, 70, 4.2), (25, -5, 6, 9, 0, 4.6), (23, 24, 13, 5, -8, 5.0), (-7, 25, 9, 3.4, 0, 3.0), (-17.5, -20.6, 6.5, 3.6, -6, 2.0), (19.5, -21.0, 5.0, 3.2, 8, 1.8), (1, 20, 4, 6, 0, 3.4)))
    drift = D(drift, [extrude(ia.offset(1.0), 0, 60), extrude(ib.offset(1.0), 0, 60), box(-20.0, -6.0, -9, 5, PH, 60), box(5.6, 19.6, -13, 2, PH, 60)])
    parts = [plate, drift, a, b, hearth(-1.6, -13.6, PH, rng), begging_bowl(8.0, -19.6, PH + 0.1)]
    # inside: bedding against the back walls, a shelf of finds, chains on hooks
    parts += [bed(14.0, 6.4, rng).rotate((0, 0, -6)).translate((-13.2, 17.6, PH)), bed(12.5, 5.6, rng).rotate((0, 0, 90)).translate((18.6, 10.8, PH))]
    parts += [skull(-6.6, 8.4, PH, 1.7, -30), ball(6.6, 13.6, PH + 1.2, 1.7, (1, 1, 0.9), 16), cyl(6.6, 13.6, PH + 2.2, 0.9, 1.6, 16)]
    parts += [shackles(*(np.array(q) + 0.05 * n), 24.0, 7.0, a) for q, n, a in (((-10.0, 20.5), np.array([0, -1]), 5.0), ((8.0, 16.5), np.array([0, -1]), -7.0))]
    # broken chains: a stake with a ring, a run of chain that ends in the ash, cuffs sprung open
    sx, sy = -18.6, -14.6
    parts += [horn([(sx, sy, 1.0), (sx + 0.2, sy, 5.0), (sx - 0.4, sy + 0.2, 9.4)], 1.7, 0.7, 3, 16), D(cyl(sx, sy, PH + 3.4, 2.3, 1.3, 24), [cyl(sx, sy, PH, 1.2, 9, 20)])]
    zc = PH + 0.75
    parts += [chain((sx + 1.9, sy, PH + 3.8), (sx + 5.6, sy - 1.6, zc), 0.5, 1.3), ground_chain([(sx + 5.6, sy - 1.6), (sx + 8.4, sy - 5.0), (sx + 6.4, sy - 7.8)], zc), cuff(sx + 4.0, sy - 8.0, PH, 160)]
    parts += [cuff(18.2, -17.6, PH, 40), ground_chain([(16.4, -18.8), (13.6, -21.4)], zc), bone((-9.0, -8.0, PH + 0.9), (-5.6, -6.4, PH + 0.9), 0.8), bone((20.0, -13.0, PH + 0.9), (22.6, -10.4, PH + 0.9), 0.8)]
    base = U(parts) ^ box(-G + 0.2, G - 0.2, -G + 0.2, G - 0.2, 0, WH)
    return {"base": base, "roof_scrap": hut_roof(HUT_A, rng, "scrap", (0.8, 0.6)), "roof_slag": hut_roof(HUT_B, rng, "slag", (-0.6, 0.8))}


ash_hovels.open_view = (("roof_scrap", "roof_slag"), ())
ash_hovels.open_el = 62.0


HELL_TERRAIN = {
    "hell_lava_bridge": ("Chain Bridge over Lava", (3, 1), lava_bridge),
    "hell_ash_hovels": ("Ash-Waste Hovels", (2, 2), ash_hovels),
    "hell_fire_pit": ("Lava Pool and Vents", (2, 2), fire_pit),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_terrain.py",
#  "items": [
#   {"id": "village:hell_ash_hovels", "name": "Ash-Waste Hovels", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_ash_hovels.jpg", "function": "ash_hovels",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_fire_pit", "name": "Lava Pool and Vents", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_fire_pit.jpg", "function": "fire_pit",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_lava_bridge", "name": "Chain Bridge over Lava", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_lava_bridge.jpg", "function": "lava_bridge",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
