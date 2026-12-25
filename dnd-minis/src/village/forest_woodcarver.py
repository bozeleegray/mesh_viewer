"""Forest Treetop Village (#314): Woodcarver's Workshop (#325, `forest_woodcarver`, 2x2).

A living-tree workshop open to the front. Four barked corner trunks (the two front ones with buttress
roots) carry a plank back wall, a left wall with a round window (ring frame and cross mullion) and a low
right wall that leaves the bench in view; a wall-top ring beam and a front lintel carved with nine leaf
scrolls seat the roof. Inside, a plank floor, a tool rack on the back wall (four chisels, a mallet and a
saw hanging from a batten) between three carved panels (leaf, spiral, owl face), a workbench with a
half-carved figure, a mallet and curled shavings, a shaving pile on the floor and a chopping stump with a
hand axe. In the yard: a stack of three barked logs with end-grain rings and chocks, a carved sign post
with stacked knobs and an acorn finial, and toadstools on the moss plate. The leaf-shingled gable roof is a
separate piece that locates on the wall tops.

Detail pass: a spring-pole lathe, a carved owl on the low wall and a sawhorse with a log being sawn.
Two printed pieces: workshop (plate, building and yard) and roof. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village import vkit
from village.vkit import CLEAR, G, D, U, box, cyl, cyl_x, cyl_y, rod
from village.forest_moonwell import PH, _chain, _toadstool, _rock, _moss_plate
from village.forest_small import _bark_trunk, _roots, _leaf_spray

W, Dp, YC = 42.4, 34.0, 2.5
ZF = PH + 0.8
HW = ZF + 32.0
YB = 15.8            # inner face of the back wall


def _curl(cx, cy, z0, yaw, rng, r=1.2):
    """Shaving curl: six points along a half circle of radius r, arching up from z0."""
    pts = []
    for a in np.linspace(0, math.pi, 6):
        x, z = r * math.cos(a), r * math.sin(a) * rng.uniform(0.8, 1.1)
        pts.append((cx + x * math.cos(yaw), cy + x * math.sin(yaw), z0 + z))
    return _chain(pts, config.r_haft(0.35), config.seg(12))


def _panels():
    fw = fdm_pick(0.7, 1.0)
    z0, z1 = ZF + 13.0, ZF + 23.0
    zc = (z0 + z1) / 2
    ya, yb = 14.8, 15.9
    parts = []
    for x in (-12.0, 0.0, 12.0):
        parts.append(box(x - 4, x + 4, ya, yb, z0, z1))
        parts.append(box(x - 4, x + 4, ya - 0.5, ya + 0.1, z0, z1) - box(x - 4 + fw, x + 4 - fw, ya - 1, ya + 1, z0 + fw, z1 - fw))
    sg = config.seg(16)
    # leaf with midrib groove
    leaf = Manifold.sphere(1.0, sg).scale((2.6, 0.5, 1.4))
    rib = box(-2.4, 2.4, -0.5, -0.5 + fdm_pick(0.2, 0.2) + 0.05, -fdm_pick(0.15, 0.25), fdm_pick(0.15, 0.25))
    leaf = (leaf - rib).rotate((0, 60, 0)).translate((-12.0, ya, zc))
    parts.append(leaf)
    # spiral
    pts = []
    for a in np.linspace(0, 4 * math.pi, 14):
        r = 0.25 * a
        pts.append((r * math.cos(a), ya, zc + r * math.sin(a)))
    parts.append(_chain(pts, config.r_haft(0.45), config.seg(12)))
    # owl face
    for ex in (-1.6, 1.6):
        parts.append(cyl_y(12.0 + ex, zc + 1.2, 1.3, ya - 0.5, ya + 0.3, config.seg(24)) -
                     cyl_y(12.0 + ex, zc + 1.2, 0.6, ya - 1, ya + 1, config.seg(24)))
    top = box(12 - 0.7, 12 + 0.7, ya - 0.5, ya + 0.3, zc - 0.5, zc + 0.1)
    bot = box(12 - 0.25, 12 + 0.25, ya - 0.5, ya + 0.3, zc - 2.4, zc - 2.0)
    parts.append(Manifold.batch_hull([top, bot]))
    return U(parts)


def _tools():
    y = 15.2
    zb = ZF + 26.0
    rb = config.r_haft(0.6)
    parts = [rod((-16, y, zb), (16, y, zb), rb, config.seg(16))]
    for x in (-16.0, 16.0):      # batten brackets to the wall
        parts.append(box(x - 0.8, x + 0.8, y - 0.8, YB + 0.3, zb - 0.9, zb + 0.9))
    for x in (-14.0, -11.0, -8.0, -5.0):
        parts.append(cyl(x, y, zb - 3.6, 0.9, 3.6, config.seg(16)))
        parts.append(rod((x, y, zb - 3.4), (x, y, zb - 7.4), config.r_haft(0.4), config.seg(12)))
    parts.append(rod((3, y, zb), (3, y, zb - 5.5), config.r_haft(0.45), config.seg(12)))
    parts.append(cyl_x(y, zb - 5.8, 1.5, 3 - 2.25, 3 + 2.25, config.seg(20)))
    bt = fdm_pick(1.0, 1.2)
    bz0, bz1 = zb - 3.4, zb - 0.4
    parts.append(box(9, 15, y - bt / 2, y + bt / 2, bz0, bz1))
    hole = fdm_pick(1.2, 0.8)
    frame = box(14.7, 17.2, y - bt / 2, y + bt / 2, bz0 - 0.2, bz0 + 2.3) - \
        box(14.7 + (2.5 - hole) / 2, 17.2 - (2.5 - hole) / 2, y - 2, y + 2, bz0 - 0.2 + (2.5 - hole) / 2, bz0 + 2.3 - (2.5 - hole) / 2)
    parts.append(frame)
    parts.append(rod((10.5, YB + 0.3, bz1 - 0.6), (10.5, y - 0.2, bz1 - 0.6), config.r_haft(0.5), config.seg(12)))
    return U(parts)


def _bench(rng):
    zt0, zt1 = ZF + 9.0, ZF + 10.5
    parts = [box(-8, 10, 4, 9, zt0, zt1)]
    for x0 in (-7.2, 7.6):
        for y0 in (4.8, 6.6):
            parts.append(box(x0, x0 + 1.6, y0, y0 + 1.6, ZF - 0.1, zt0 + 0.1))
    for y0 in (4.8, 6.6):
        parts.append(box(-7.2, 9.2, y0 + 0.2, y0 + 1.4, ZF + 3, ZF + 4.4))
    # half-carved figure
    fig = box(-4.5, -1.5, 5.0, 8.0, zt1 - 0.1, zt1 + 5.0)
    for k in range(3):
        fig = fig - box(-1.5 - 0.4, -1.0, 5.0 + k * 1.0 + 0.1, 5.0 + k * 1.0 + 0.9, zt1 + 0.8 + k * 1.2, zt1 + 1.8 + k * 1.2).rotate((0, 0, 0))
    head = Manifold.sphere(1.6, config.seg(20)).translate((-3, 6.5, zt1 + 5.4))
    parts += [fig, head]
    # lying mallet
    zc = zt1 + 1.1
    parts += [cyl_x(7.5, zc, 1.2, 3.5, 6.5, config.seg(20)),
              rod((5.0, 7.5, zc), (5.0, 4.6, zc), config.r_haft(0.45), config.seg(12))]
    for cx, cy in ((-0.5, 5.0), (1.5, 8.0), (7.8, 5.2), (8.3, 8.0), (-6.5, 8.0)):
        parts.append(_curl(cx, cy, zt1 + 0.0, rng.uniform(0, math.pi), rng))
    # shaving pile on the floor
    for _ in range(12):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 3.2)
        parts.append(_curl(2 + r * math.cos(a), 6.5 + r * math.sin(a), ZF + 0.0, rng.uniform(0, math.pi), rng))
    return U(parts)


def _stump():
    sx, sy = -13.0, -6.0
    zt = ZF + 6.0
    st = cyl(sx, sy, ZF - 0.1, 3.2, 6.1, config.seg(40), r2=3.0)
    w = fdm_pick(0.3, 0.6)
    cuts = [cyl(sx, sy, zt - 0.3, r + w, 1, config.seg(40)) - cyl(sx, sy, zt - 1, r, 3, config.seg(40)) for r in (2.1, 1.0)]
    st = D(st, cuts)
    handle = rod((sx, sy, ZF + 7.5), (-9.5, -8.0, ZF + 12.0), config.r_haft(0.5), config.seg(12))
    thick = box(sx - 0.4, sx + 0.4, sy - 1.3, sy + 1.3, ZF + 7.0, ZF + 9.4)
    edge = box(sx + 0.7, sx + 0.7 + fdm_pick(0.6, 1.0), sy - 1.5, sy + 1.5, zt - 1.0, zt + 1.4)
    return U([st, handle, Manifold.batch_hull([thick, edge])])


def _pole_lathe():
    """Spring-pole lathe along the low right wall: a bed of two rails on four legs, two poppets, a turned
    workpiece with beads between them, a treadle on the floor, and a springy pole from the wall top whose
    cord runs down round the workpiece to the treadle."""
    rl = config.r_haft(0.55)
    zb = ZF + 7.5
    parts = []
    for x in (13.6, 16.4):
        parts.append(box(x - 0.6, x + 0.6, -12.0, -1.0, zb - 1.2, zb))
        for y in (-11.2, -1.8):
            parts.append(box(x - 0.55, x + 0.55, y - 0.55, y + 0.55, ZF - 0.1, zb - 1.1))
    for y in (-10.0, -3.4):
        parts.append(box(13.2, 16.8, y - 0.8, y + 0.8, zb - 0.1, zb + 4.2))
    zc = zb + 3.0
    wp = [cyl_y(15.0, zc, 0.9, -9.3, -4.1, config.seg(16))]
    for y in (-8.2, -6.7, -5.2):
        wp.append(Manifold.sphere(1.0, config.seg(16)).scale((1.25, 0.6, 1.25)).translate((15.0, y, zc)))
    parts += wp
    # treadle hinged at the floor, cord to the pole tip, the pole from the low wall top
    tt = fdm_pick(0.8, 1.1)
    parts.append(Manifold.batch_hull([box(10.4, 11.0, -7.2, -5.8, ZF - 0.1, ZF - 0.1 + tt),
                                      box(15.4, 16.0, -7.2, -5.8, ZF + 1.4, ZF + 1.4 + tt)]))
    tip = (15.6, -6.0, ZF + 21.0)
    parts.append(rod((19.2, 6.0, ZF + 10.9), tip, config.r_haft(0.75), config.seg(12)))
    parts.append(rod((19.2, 6.0, ZF + 10.0), (19.2, 6.0, ZF + 12.0), rl, config.seg(12)))
    rc = fdm_pick(0.45, 0.6)
    parts.append(rod(tip, (15.6, -6.0, zc + 0.8), rc, config.seg(12)))
    parts.append(rod((15.6, -6.0, zc - 0.8), (15.7, -6.5, ZF + 1.4 + tt), rc, config.seg(12)))
    return U(parts)


def _owl(x, y, z):
    """Finished carved owl standing on the low right wall top: a round body, a head with ear tufts, two
    sunken eye discs, a beak and folded-wing grooves (resin)."""
    body = Manifold.sphere(1.0, config.seg(20)).scale((1.4, 1.2, 1.8)).translate((x, y, z + 1.6))
    head = Manifold.sphere(1.25, config.seg(20)).translate((x, y - 0.1, z + 3.9))
    tufts = [Manifold.batch_hull([Manifold.sphere(0.5, 10).translate((x + s_ * 0.7, y, z + 4.5)),
                                  Manifold.sphere(fdm_pick(0.2, 0.45), 8).translate((x + s_ * 1.1, y, z + 5.7))]) for s_ in (-1, 1)]
    beak = Manifold.sphere(1.0, 10).scale((0.3, 0.4, 0.45)).translate((x, y - 1.25, z + 3.6))
    owl = U([body, head, beak] + tufts)
    cuts = [cyl_y(x + s_ * 0.5, z + 4.1, 0.42, y - 2.0, y - 0.95, 16) for s_ in (-1, 1)]
    if not config.FDM:
        cuts += [box(x + s_ * 1.0 - 0.12, x + s_ * 1.0 + 0.12, y - 2.0, y - 0.2, z + 0.6, z + 2.6) for s_ in (-1, 1)]
    return D(owl, cuts)


def _sawhorse(x, y):
    """Sawhorse with a log across it and a bow saw standing in a half-made cut."""
    rl = config.r_haft(0.55)
    zt = ZF + 5.0
    parts = [box(x - 4.0, x + 4.0, y - 0.6, y + 0.6, zt - 0.6, zt + 0.6)]
    for xe in (x - 3.0, x + 3.0):
        for s_ in (-1, 1):
            parts.append(rod((xe, y, zt), (xe + 0.4 * s_, y + 2.0 * s_, ZF - 0.2), rl, config.seg(10)))
    lz = zt + 0.6 + 1.6
    log = cyl_x(y, lz, 1.7, x - 5.5, x + 5.5, config.seg(24))
    log = log - box(x + 1.6, x + 1.6 + fdm_pick(0.4, 0.8), y - 3, y + 3, lz - 0.4, lz + 3)
    parts.append(log)
    bt = fdm_pick(0.6, 1.0)
    sx = x + 1.6 + fdm_pick(0.2, 0.4)
    blade = box(sx - bt / 2, sx + bt / 2, y - 3.0, y + 3.0, lz - 0.3, lz + 0.5)
    frame = [rod((sx, y - 3.0, lz), (sx, y - 3.0, lz + 5.0), rl, config.seg(10)),
             rod((sx, y + 3.0, lz), (sx, y + 3.0, lz + 5.0), rl, config.seg(10)),
             rod((sx, y - 3.0, lz + 5.0), (sx, y + 3.0, lz + 5.0), config.r_haft(0.45), config.seg(10)),
             rod((sx, y, lz + 0.4), (sx, y, lz + 5.0), config.r_haft(0.45), config.seg(10))]
    return U(parts + [blade] + frame)


def _workshop(rng):
    z_post = lambda z: 2.8 - 0.6 * (z - PH) / (HW - PH)
    parts = [box(-20, 20, -16.6, 16.6, PH - 0.2, ZF) - U([box(-20.5, 20.5, y - 0.15, y + 0.15, ZF - 0.3, ZF + 1) for y in np.arange(-15.0, 16.0, 3.0)])]
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(_bark_trunk(sx * 19.0, sy * 15.0, PH - 0.3, HW, z_post, rng, n_ridge=8))
    roots = U([_roots(-19.0, -15.0, 2.8, (200, 245, 290), rng, 6.0, 4.0), _roots(19.0, -15.0, 2.8, (250, 295, 340), rng, 6.0, 4.0)])
    parts.append(roots)
    zg0, zg1 = ZF + 0.5, HW - 3.5
    # back wall
    back = box(-19, 19, YB, 18.2, PH - 0.1, HW) - U([box(x - 0.15, x + 0.15, YB - 0.35, YB + 0.05, zg0, zg1) for x in np.arange(-16.9, 17.0, 2.6)])
    parts.append(back)
    # left wall with window
    left = box(-20.4, -18.0, -15, 15.8, PH - 0.1, HW) - U([box(-18.35, -17.95, y - 0.15, y + 0.15, zg0, zg1) for y in np.arange(-13.0, 15.0, 2.6)])
    hole = cyl_x(2.0, ZF + 18.0, 3.4, -25, -15, config.seg(40))
    ring = cyl_x(2.0, ZF + 18.0, 4.6, -21.6, -20.0, config.seg(40)) - hole
    mw = fdm_pick(0.9, 1.2)
    mull = [box(-20.4, -18.0, 2.0 - mw / 2, 2.0 + mw / 2, ZF + 18.0 - 3.6, ZF + 18.0 + 3.6),
            box(-20.4, -18.0, 2.0 - 3.6, 2.0 + 3.6, ZF + 18.0 - mw / 2, ZF + 18.0 + mw / 2)]
    parts.append(U([left - hole, ring] + mull))
    parts.append(box(18.0, 20.4, -15.0, 15.8, PH - 0.1, ZF + 11.0))
    # ring beams
    zb = HW - 3.2
    parts += [box(-19, 19, YB, 18.2, zb, HW), box(-20.4, -18.0, -17.0, 18.2, zb, HW), box(18.0, 20.4, -17.0, 18.2, zb, HW)]
    lint = box(-19, 19, -17.0, -14.6, zb, HW)
    scr = []
    for k, x in enumerate(np.linspace(-16, 16, 9)):
        lf = Manifold.sphere(1.0, config.seg(16)).scale((1.6, 0.5, 0.9)).rotate((0, 30 if k % 2 else -30, 0))
        scr.append(lf.translate((x, -16.9, HW - 1.6)))
    parts.append(U([lint] + scr))
    parts += [_panels(), _tools(), _bench(rng), _stump()]
    # detail pass: spring-pole lathe, a carved owl on the low wall, a sawhorse with a log being sawn
    parts += [_pole_lathe(), _owl(19.2, -12.0, ZF + 11.0), _sawhorse(0.0, -9.0)]
    return U(parts)


def _logs(rng):
    out = []
    for (y, z) in ((-22.6, PH + 1.9), (-18.2, PH + 1.9), (-20.4, PH + 5.3)):
        lg = cyl_x(y, z, 2.2, 2.0, 18.0, config.seg(32))
        rr = config.r_haft(0.4)
        for j in range(6):
            a = 2 * math.pi * j / 6 + 0.4
            c = 2.2 + 0.35 - rr
            out.append(rod((2.3, y + c * math.cos(a), z + c * math.sin(a)), (17.7, y + c * math.cos(a), z + c * math.sin(a)), rr, config.seg(8)))
        w = fdm_pick(0.3, 0.5)
        cuts = []
        for xe, d in ((2.0, 1), (18.0, -1)):
            xa = xe - 1 if d > 0 else xe - 0.3
            xb = xe + 0.3 if d > 0 else xe + 1
            for r0 in (1.4, 0.6):
                cuts.append(cyl_x(y, z, r0 + w, xa, xb, config.seg(32)) - cyl_x(y, z, r0, xa - 1, xb + 1, config.seg(32)))
        out.append(D(lg, cuts))
    return U(out)


def _yard(rng):
    out = [_logs(rng)]
    out.append(_rock(0.9, -22.6, PH - 0.3, 1.8, 1.8, 2.4, rng))
    out.append(_rock(19.4, -18.2, PH - 0.3, 1.8, 1.8, 2.4, rng))
    sx, sy = -18.0, -21.0
    sg = config.seg(32)
    out.append(cyl(sx, sy, PH - 0.3, 1.6, 20.3, sg))
    for dz in (6, 10, 14, 18):
        out.append(Manifold.sphere(1.9, config.seg(20)).translate((sx, sy, PH + dz)))
    out.append(Manifold.sphere(2.2, config.seg(24)).scale((1, 1, 1.15)).translate((sx, sy, PH + 22.0)))
    out.append(cyl(sx, sy, PH + 23.2, 2.3, 1.6, sg, r2=1.5))
    out.append(Manifold.sphere(0.8, config.seg(12)).translate((sx, sy, PH + 25.0)))
    for (x, y, h, rc) in ((23.0, -10.5, 2.2, 1.6), (22.8, -3.5, 1.6, 1.2), (23.4, 7.0, 2.0, 1.4), (22.6, -18.0, 1.5, 1.2)):
        out.append(_toadstool(x, y, PH - 0.2, h, rc))
    return U(out)


def _roof(rng):
    tp = 1.0
    roof, info = vkit.gable_roof(W, Dp, HW, rng, pitch=45.0, kind="shingle", oe=2.6, og=2.0, gable="plank", lip_depth=3.0)
    P = math.radians(45.0)
    tv = vkit.T / math.cos(P)
    Ye = Dp / 2 + 2.6
    r_top = info["ridge_top"]
    sl = Ye / math.cos(P)
    t = fdm_pick(0.6, 0.75)
    base_leaf = Manifold.sphere(1.0, config.seg(16)).scale((1.7, 2.4, t))
    leaves = []
    for s in (-1, 1):
        Dir = np.array([0, -s * math.cos(P), math.sin(P)])
        N = np.array([0, s * math.sin(P), math.cos(P)])
        X = np.cross(Dir, N)
        A = np.stack([X, Dir, N], 1)
        O = np.array([0, s * Ye, HW + (Dp / 2 - Ye) * tp + tv])
        for k, a in enumerate(np.arange(0.5, sl - 1.5, 3.0)):
            off = 1.6 if k % 2 else 0.0
            for e in np.arange(-W / 2 - 1.5 + off, W / 2 + 1.5 + 1e-6, 3.2):
                if abs(e) > W / 2 + 1.5:
                    continue
                c = O + a * Dir + 0.45 * N + e * X
                leaves.append(base_leaf.transform(np.hstack([A, c.reshape(3, 1)])))
    Xe = W / 2 + 2.0
    cap = [cyl_x(0, r_top + 1.2, config.r_haft(1.4), -Xe, Xe, config.seg(20))]
    for x in np.linspace(-18, 18, 6):
        cap.append(_leaf_spray((x, 0, r_top + 2.4), 90.0, rng, n=4, size=1.8))
    roof = U([roof] + leaves + cap)
    zb = HW - 3.2
    c = CLEAR
    cut = [box(-19 - c, 19 + c, YB - c, 18.2 + c, zb - c, HW + c), box(-20.4 - c, -16.0, -17 - c, 18.2 + c, zb - c, HW + c),
           box(16.0, 20.4 + c, -17 - c, 18.2 + c, zb - c, HW + c), box(-19 - c, 19 + c, -17 - c, -14.6 + c, zb - c, HW + c)]
    return D(roof, cut)


def forest_woodcarver(seed=325):
    """Woodcarver's Workshop (2x2). Pieces: workshop (plate, building, yard), roof."""
    rng = np.random.default_rng(seed)
    hx = G - 0.05
    clip = box(-hx, hx, -hx, hx, -1, 200)
    shop = _workshop(rng).translate((0, YC, 0))
    yard = _yard(rng)
    keep = [(-15.0, YC, 19.0), (0.0, YC, 19.0), (15.0, YC, 19.0), (10.0, -20.4, 10.0), (-18.0, -21.0, 4.5),
            (23.0, -10.5, 2.5), (22.8, -3.5, 2.5), (23.4, 7.0, 2.5), (22.6, -18.0, 2.5)]
    plate = _moss_plate(rng, keep)
    workshop = U([plate, shop, yard]) ^ clip
    roof = _roof(rng).translate((0, YC, 0)) ^ clip
    return {"workshop": workshop, "roof": roof}


forest_woodcarver.open_view = (("roof",),)
FOREST_WOODCARVER = {
    "forest_woodcarver": ("Woodcarver's Workshop", (2, 2), forest_woodcarver),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_woodcarver.py",
#  "items": [
#   {"id": "village:forest_woodcarver", "name": "Woodcarver's Workshop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_woodcarver.jpg", "function": "forest_woodcarver",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
