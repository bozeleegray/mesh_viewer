"""Infernal Citadel (#229), batch 5: daily life of the fiends.

  hell_bazaar   Fiends' Bazaar (#245, 3x2): four stalls (masks, bottled souls, weapons, maps) round a T of 1-inch aisles,
                a cage of imps between the two back stalls, and a skull-lantern arch over each of the three entrances.
                The four hide canopies lift off.

A stall is built in its own frame: x along the counter, customers at -y, counter front at y = 0, back wall at y = 11.
Shared parts come from `hell_kit.py`. Units mm, Z up, front = -Y."""
import functools
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Cone, Ellipsoid, field_from_ops
from village.hell_citadel import _rack, _shield
from village.hell_kit import PH, basalt_face, basalt_plate, bone, flame, horn, jag, mark, skull
from village.hell_punishment import soul_face
from village.hell_towers import horned_mask
from village.ud_deepworks import hull
from village.ud_kit import ball, lathe, turn
from village.vkit import CLEAR, D, G, U, box, cyl, cyl_x, cyl_y, rod
from village.vkit_organic import chain as limb

TIP = lambda: fdm_pick(0.42, 0.58)
SW, SD = 19.0, 11.0                                # stall: width, depth to the back of its wall
WT = 2.4                                           # back wall
CT = PH + 9.4                                      # counter top
ZE = PH + 25.0                                     # underside of the canopies
AX, AY = 3 * G / 2 - 0.3, G - 0.2                  # half-sizes of the plate
XC, YC = 25.2, 13.2                                # stall centre in x, counter front in y
POST = SW / 2 - 1.3                                # posts at the counter's ends
PINS = [(s * x, y) for s in (-1, 1) for x, y in ((POST - 1.3, 1.7), (4.5, SD - 1.7))]        # locating pins of a canopy


# ------------------------------------------------------------------ stall
def stall_frame(rng, k):
    """Back wall with columnar basalt outside, clawed counter, two horned posts with pins for the canopy."""
    w = SW / 2
    y0 = SD - WT
    m = [box(-w, w, y0, SD, PH - 0.7, ZE), basalt_face(SW, PH, ZE - 1.6, rng).rotate((0, 0, 180)).translate((0, SD, 0))]
    m += [turn(basalt_face(WT, PH, ZE - 1.6, rng, width=(2.0, 2.4), proud=(0.1, 0.4)), 0, 0, 90 * s).translate((s * w, SD - WT / 2, 0)) for s in (-1, 1)]
    m += [box(-w - 0.3, w + 0.3, y0 + 0.5, SD + 0.6, ZE - 1.7, ZE)]
    # outside: a marked iron plate held by two claws, over a hanging chain
    m += [cyl_y(0, PH + 14.5, 4.2, SD - 0.5, SD + 0.7, 8), turn(mark(k, 3.2, -SD - 1.2, -SD - 0.5), 0, 0, 180).translate((0, 0, PH + 14.5))]
    for s in (-1, 1):
        m.append(horn([(s * 6.6, SD + 0.1, ZE - 2.0), (s * 6.9, SD + 0.35, PH + 16), (s * 6.2, SD + 0.2, PH + 11), (s * 3.6, SD + 0.35, PH + 10.2)], 1.1, 0.6, seg=14) ^ box(-20, 20, 0, SD + 1.15, 0, 99))
    m += [horn([(s * a, SD, PH - 0.5), (s * a, SD + 0.35, PH + 2.0), (s * (a - 0.2), SD + 0.3, PH + 4.6), (s * (a - 0.6), SD, PH + 7.0)], 1.0, 0.5, seg=12) ^ box(-20, 20, 0, SD + 1.15, 0, 99) for s in (-1, 1) for a in (2.4, 5.0, 7.6)]
    # counter: slab over a front of ribs and a mark
    m += [box(-w + 1, w - 1, 0.7, 4.0, PH - 0.7, CT - 0.5), hull([(s * a, y, z) for s in (-1, 1) for a, y, z in ((w - 1.0, 0.7, CT - 1.9), (w - 0.6, 0.0, CT - 1.2), (w - 0.6, 0.0, CT), (w - 0.6, 4.8, CT), (w - 0.6, 4.8, CT - 1.2), (w - 1.0, 4.0, CT - 1.9))])]
    m += [horn([(u, 0.8, PH + 7.4), (u, 0.2, PH + 5.2), (u, 0.4, PH + 2.6), (u + 0.01, 0.0, PH - 0.2)], 0.8, 0.8, seg=12) for u in (-5.8, -3.8, 3.8, 5.8)]
    m += [mark(k, 2.6, 0.0, 1.0).translate((0, 0, PH + 3.9))]
    for s in (-1, 1):
        x = s * POST
        m += [horn([(x, 1.7, PH - 0.5), (x + s * 0.35, 1.5, PH + 8), (x - s * 0.2, 1.7, PH + 16), (x, 1.7, ZE - 1.3)], 1.45, 1.15, rings=5, seg=16),
              lathe([(0, -0.4), (1.7, -0.4), (1.7, 0.6), (1.2, 1.6), (0, 1.6)], x, 1.7, PH, 20) ^ box(-w, w, 0, 9, 0, 99), cyl(x, 1.7, ZE - 2.8, 1.0, 1.61, 20, r2=2.2), cyl(x, 1.7, ZE - 1.2, 2.2, 1.2, 20)]
    return U(m + [cyl(x, y, ZE - 0.1, 0.9, 1.7, 20, r2=0.75) for x, y in PINS])


def shelf(z, w=SW - 2.0, d=3.2):
    """Shelf on the inner face of the back wall; 45-degree underside."""
    y = SD - WT
    return hull([(s * w / 2, a, b) for s in (-1, 1) for a, b in ((y + 0.3, z), (y - d, z), (y - d, z - 1.0), (y + 0.3, z - 1.0 - d))])


def canopy(rng, k, n=4):
    """Hide stretched over claw ribs: flat underside with sockets, sagging bays, a ridge with a horn at each end."""
    x0, x1, ya, yb = -SW / 2 + 0.3, SW / 2 - 0.3, -1.2, SD + 0.8
    yr, H, e = 5.6, 7.0, 1.4
    b = (x1 - x0) / n
    m = []
    for i in range(n):
        a, c = x0 + i * b, x0 + (i + 1) * b
        sec = [(a, 0.0), (a + b * 0.25, 0.5), (a + b * 0.5, 0.68), (a + b * 0.75, 0.5), (c, 0.0)]
        for (p, u), (q, v) in zip(sec[:-1], sec[1:]):
            pts = []
            for x, dn in ((p, u), (q, v)):
                pts += [(x, ya + 0.9 * dn, ZE), (x, yb - 0.4 * dn, ZE), (x, ya + 0.9 * dn, ZE + e), (x, yb - 0.4 * dn, ZE + e), (x, yr - 0.5, ZE + H - dn), (x, yr + 0.5, ZE + H - dn)]
            m.append(hull(pts))
    r = fdm_pick(0.7, 0.8)
    zz = lambda f: ZE + e + (H - e) * f
    lim = box(x0 - 0.9, x1 + 0.9, ya - 0.9, SD + 0.95, ZE, 99)
    for i in range(n + 1):
        x = min(max(x0 + i * b, x0 + 0.3), x1 - 0.3)
        m += [limb([(x, ya + 0.2, ZE + 0.7), (x, ya + 0.1, zz(0)), (x, yr, zz(1) + 0.1), (x, yb - 0.1, zz(0)), (x, yb - 0.2, ZE + 0.7)], [r, r, r + 0.1, r, r], 12) ^ lim]
        if 0 < i < n:
            m.append(horn([(x, yr, zz(1)), (x, yr - 0.3, zz(1) + 1.6), (x, yr + 0.4, zz(1) + 3.4)], 0.95, TIP(), seg=12))
    for s, x in ((-1, x0), (1, x1)):
        m.append(horn([(x - s * 1.0, yr, zz(1) - 0.6), (x + s * 0.0, yr, zz(1) + 1.6), (x + s * 0.3, yr, zz(1) + 4.0), (x - s * 1.4, yr, zz(1) + 6.4)], 1.35, TIP(), rings=2, seg=14))
        m += [turn(mark((k + 1) % 4, 1.7, -0.6, 0.4, ring=False), 0, 0, 90 * s).translate((x, yr, ZE + 2.9))]
    # mark sewn on the front slope, seams on the back one
    lean = math.degrees(math.atan2(yr - 0.5 - ya, H - e))
    m.append(mark(k, 2.5, -0.5, 0.9).rotate((-lean, 0, 0)).translate((0, (ya + yr) / 2 - 0.15, zz(0.5))))
    lb = math.degrees(math.atan2(yb - yr - 0.5, H - e))
    m.append(mark((k + 2) % 4, 2.3, -0.5, 1.1).rotate((-lb, 0, 0)).rotate((0, 0, 180)).translate((0, (yb + yr) / 2 + 0.1, zz(0.5))))
    return D(U(m), [cyl(x, y, ZE - 1, 0.9 + CLEAR, 2.95, 20) for x, y in PINS])


# ------------------------------------------------------------------ goods
def bottle(x, y, z, r, h, kind=0):
    """Stoppered soul bottle: 0 round flask, 1 tall phial, 2 square jar."""
    n = max(fdm_pick(0.62, 0.85), 0.42 * r)
    if kind == 2:
        b = hull([(i * a, j * a, q) for i in (-1, 1) for j in (-1, 1) for a, q in ((r * 0.85, -0.2), (r * 0.85, h * 0.6), (n, h * 0.78))])
    else:
        prof = [(0, -0.2), (r * 0.7, -0.2), (r, h * 0.2), (r, h * 0.42), (n, h * 0.7), (0, h * 0.7)] if kind == 0 else [(0, -0.2), (r * 0.9, -0.2), (r * 0.9, h * 0.6), (n, h * 0.76), (0, h * 0.76)]
        b = lathe(prof, seg=20)
    return U([b, cyl(0, 0, h * 0.6, n, h * 0.32, 16), cyl(0, 0, h * 0.88, n + 0.3, max(fdm_pick(0.8, 1.1), h * 0.14), 16)]).translate((x, y, z))


def soul_flask(x, y, z):
    """Large flask on a clawed foot with a face pressed against the glass."""
    m = [bottle(0, 0, 0.6, 2.5, 8.6), lathe([(0, -0.2), (2.4, -0.2), (1.7, 1.0), (0, 1.0)], seg=20)]
    m.append(soul_face(0, 0, 0, fdm_pick(0.5, 0.62)).translate((0, -1.75, 3.2)) ^ box(-1.9, 1.9, -9, 0, 0.9, 6))
    return U(m).translate((x, y, z))


def goods_masks(rng):
    y = SD - WT
    m = [horned_mask(fdm_pick(0.86, 1.0)).translate((s * 5.0, y + 0.1, PH + 17.6)) for s in (-1, 1)] + [soul_face(0, 0, 0, 0.8).translate((0, y - 0.1, PH + 16.6))]
    m += [soul_face(0, 0, 0, 0.72).translate((s * 5.0, y - 0.1, PH + 10.6)) for s in (-1, 1)]
    m += [ball(0, y - 0.2, PH + 21.6, 0.9, seg=12)]
    for x, s in ((-5.0, 0.72), (0.2, 0.8), (5.2, 0.72)):                         # on the counter, leaning on a wedge
        m += [hull([(x + i * 1.7, a, b) for i in (-1, 1) for a, b in ((2.2, CT - 0.3), (4.7, CT - 0.3), (4.0, CT + 5.6), (4.7, CT + 5.6))]), (soul_face(0, 0, 0, 0.9) if config.FDM and s < 0.8 else horned_mask(fdm_pick(s, 1.0))).rotate((-14, 0, 0)).translate((x, 3.3, CT + fdm_pick(4.3 * s + 0.4, 4.6)))]
    return U(m)


def goods_souls(rng):
    y = SD - WT
    m = []
    for z, n in ((PH + 11.0, 5), (PH + 18.0, 6)):
        m.append(shelf(z))
        for i in range(n):
            x = (i - (n - 1) / 2) * 15.0 / n
            m.append(bottle(x, y - 1.5, z, rng.uniform(1.15, 1.35), rng.uniform(4.2, 5.4), (i + n) % 3))
    m += [soul_flask(-5.0, 3.15, CT), soul_flask(0.6, 3.15, CT), bottle(5.2, 1.7, CT, 1.35, 5.0, 1), bottle(4.0, 3.7, CT, 1.2, 4.2, 2), skull(6.4, 3.6, CT - 0.1, 1.25, horns=False)]
    return U(m)


def blade(L, k=0):
    """Sword lying along x on z = 0: broad blade with a ridge (k = 1: hooked), guard with horns, wrapped grip."""
    t = 1.0
    if k == 0:
        b = hull([(a, q, z) for a, q, z in ((0, -0.95, 0), (0, 0.95, 0), (0, 0, t), (L - 1.8, -0.8, 0), (L - 1.8, 0.8, 0), (L - 1.8, 0, t), (L, 0, 0), (L, 0, 0.6), (0, -0.95, 0.55), (0, 0.95, 0.55), (L - 1.8, -0.8, 0.55), (L - 1.8, 0.8, 0.55))])
    else:
        p = [(0, 0, 0.8), (L * 0.35, 0.5, 0.95), (L * 0.7, 0.2, 1.2), (L, -1.6, 0.45)]
        b = U([hull([(x + 0.0, yy + s * w, z) for x, yy, w in (a, c) for s in (-1, 1) for z in (0, 0.8)]) for a, c in zip(p[:-1], p[1:])])
    g = horn([(0.2, -2.0, 0.65), (-0.3, -1.0, 0.65), (-0.3, 1.0, 0.65), (0.2, 2.0, 0.65)], 0.62, 0.62, seg=10)
    return U([b, g, rod((-0.3, 0, 0.6), (-3.4, 0, 0.6), 0.6, 12), ball(-3.6, 0, 0.65, 0.85, seg=12)])


def goods_weapons(rng):
    y = SD - WT
    m = [_rack(3.6, y - 0.2, PH, 9.6, fdm_pick(4, 3), 21.5)]
    if config.FDM:                                     # round shields: the points of the horned ones are too thin
        m += [U([cyl_y(-5.2, z, 3.0, y - 1.2, y + 0.3, 8), mark(k, 2.2, y - 2.0, y - 1.0, ring=False).translate((-5.2, 0, z))]) for z, k in ((PH + 18.4, 2), (PH + 11.6, 3))]
    else:
        m += [_shield(-5.2, y - 0.2, PH + 18.0, 2, 3.1), _shield(-5.2, y - 0.2, PH + 11.2, 1, 2.7)]
    m += [blade(8.6, 0).rotate((0, 0, 8)).translate((-3.4, 2.2, CT - 0.1)), blade(8.0, 1).rotate((0, 0, 176)).translate((3.6, 3.7, CT - 0.1))]
    # horned helm on the counter
    h = [ball(0, 0, 1.5, 1.7, (1, 1.05, 1.15), 20), cyl(0, 0, 0, 1.75, 1.6, 20)] + [horn([(s * 1.3, 0, 2.2), (s * 2.5, 0, 2.7), (s * 2.7, 0, 4.4)], 0.6, TIP(), seg=10) for s in (-1, 1)]
    m.append(D(U(h), [box(-1.1, 1.1, -3, -1.2, 1.1, 1.7), box(-0.35, 0.35, -3, -1.2, -1, 1.7)]).translate((6.2, 2.4, CT - 0.1)))
    if config.FDM:                                     # glaive blades at full thickness, backed by the wall
        m.append(_rack(3.6, y + 0.35, PH, 9.6, 3, 21.5))
    return U(m)


def goods_maps(rng):
    y = SD - WT
    m = []
    # pigeonholes full of scrolls, left; a hung map, right
    cs = box(-9.1, 0.0, y - 3.0, y + 0.3, PH + 10.2, PH + 23.0) + hull([(x, a, b) for x in (-9.1, 0.0) for a, b in ((y + 0.3, PH + 10.3), (y - 3.0, PH + 10.3), (y + 0.3, PH + 7.0))])
    holes, rolls = [], []
    for i in range(2):
        for j in range(3):
            x, z = -6.9 + 4.3 * i, PH + 12.6 + 4.0 * j
            holes.append(hull([(x + a, b, z + c) for b in (y - 4, y - 0.7) for a, c in ((-1.4, 0), (0, 1.4), (1.4, 0), (0, -1.4))]))
            L = rng.uniform(0.3, 1.0)
            rolls += [D(cyl_y(x, z - 0.15, 1.05, y - 3.2 - L, y, 16), [] if config.FDM else [cyl_y(x, z - 0.15, 0.4, y - 5, y - 2.9 - L, 10)])]
    m += [D(cs, holes)] + rolls
    m += [box(0.7, 8.3, y - 0.9, y + 0.3, PH + 11.6, PH + 21.8), cyl_x(y - 0.6, PH + 22.0, 0.95, 0.3, 8.7, 16), cyl_x(y - 0.6, PH + 11.4, 0.95, 0.3, 8.7, 16)]
    m.append(mark(1, fdm_pick(2.2, 2.6), y - 1.5, y - 0.7, ring=not config.FDM).translate((4.5, 0, PH + 17.6)))
    m += [limb([(1.7 + 1.4 * i, y - 0.95, PH + 13.7 + (0.7 if i % 2 else 0)) for i in range(5)], 0.5, 10)]
    # open map on the counter with curled ends, weighted by a skull, and a compass
    w = 4.6
    mp = [box(-w, w, -1.8, 1.8, -0.2, 0.55)] + [rod((s * w, -1.8, 0.65), (s * w, 1.8, 0.65), 0.75, 14) for s in (-1, 1)]
    mp += [limb([(-3.2 + 1.1 * i, 0.9 * math.sin(1.7 * i), 0.5) for i in range(6)], fdm_pick(0.35, 0.5), 8), ball(2.9, 0.9, 0.55, 0.65, seg=10), ball(-2.9, -1.1, 0.55, 0.65, seg=10)]
    m.append(U(mp).rotate((0, 0, -6)).translate((-2.4, 2.4, CT)))
    m += [skull(4.6, 2.9, CT - 0.1, fdm_pick(1.35, 1.7), horns=not config.FDM), lathe([(0, -0.2), (1.2, -0.2), (1.2, 0.9), (0, 0.9)], 7.0, 1.5, CT, 20), rod((7.0, 1.5, CT + 0.7), (7.5, 1.1, CT + 2.6), fdm_pick(0.45, 0.65), 10)]
    return U(m)


# ------------------------------------------------------------------ imps, cage, arches
@functools.lru_cache(maxsize=None)
def _imp(kind, quality, fdm):
    """Imp about 9 mm tall facing -y. 0: squats and grips the bars, 1: perched, one hand raised."""
    r = fdm_pick(0.48, 0.6)
    E, C = Ellipsoid, Cone
    ops = [("add", E((0, 0.3, 2.3), (1.35, 1.2, 1.7)), 0.0), ("add", E((0, 0.1, 3.7), (1.25, 1.0, 1.0)), 0.4), ("add", E((0, -0.4, 5.7), (1.6, 1.4, 1.35)), 0.3),
           ("add", C((0, -1.5, 5.4), (0, -2.3, 5.2), 0.5, 0.42), 0.2), ("sub", E((-0.65, -1.7, 6.0), (0.36, 0.5, 0.3)), 0.08), ("sub", E((0.65, -1.7, 6.0), (0.36, 0.5, 0.3)), 0.08),
           ("sub", E((0, -1.75, 4.75), (0.7, 0.5, 0.2)), 0.08)]
    for s in (-1, 1):
        ops += [("add", C((s * 0.8, 0.2, 1.6), (s * 2.0, -1.0, 2.7), 0.85, 0.65), 0.3), ("add", C((s * 2.0, -1.0, 2.7), (s * 1.6, -0.7, 0.5), 0.62, r), 0.2), ("add", C((s * 1.6, -0.6, 0.4), (s * 1.8, -1.8, 0.3), 0.58, 0.55), 0.2),
                ("add", C((s * 1.3, -0.2, 6.0), (s * 2.7, 0.3, 6.6), 0.6, r * 0.95), 0.2)]
        ha = (s * 1.2, -2.6, 4.0) if kind == 0 or s < 0 else (s * 3.2, -1.2, 7.2)
        el = (s * 2.2, -1.0, 3.2) if kind == 0 or s < 0 else (s * 2.7, -0.4, 4.6)
        ops += [("add", C((s * 1.1, 0, 4.1), el, 0.62, r), 0.25), ("add", C(el, ha, r, r), 0.2), ("add", E(ha, (0.72, 0.72, 0.72)), 0.2)]
    m = [field_from_ops(ops, config.vox(0.17), pad=0.6).to_manifold()]
    t = fdm_pick(0.38, 0.54)
    for s in (-1, 1):
        m.append(horn([(s * 0.8, -0.5, 6.6), (s * 1.3, -0.5, 7.7), (s * 0.9, -0.9, 8.9)], 0.58, t, seg=10))
        w = fdm_pick(0.42, 0.55)
        k, a, b, c = (s * 1.9, 1.7, 6.4), (s * 3.3, 1.9, 2.8), (s * 2.0, 2.2, 1.6), (s * 0.5, 1.1, 2.6)
        m += [Manifold.batch_hull([ball(*q, w, seg=8) for q in (k, a, b)]), Manifold.batch_hull([ball(*q, w, seg=8) for q in (k, b, c)]), limb([(s * 0.6, 0.7, 4.0), k, a], [0.65, 0.6, 0.5], 10)]
    m.append(horn([(0, 1.0, 1.0), (0.6, 2.4, 0.7), (2.2, 2.8, 0.8), (3.2, 1.8, 1.6)], 0.6, fdm_pick(0.45, 0.58), seg=10))
    return U(m)


def imp(x, y, z, ang, kind=0, s=1.0):
    return turn(_imp(kind, config.QUALITY, config.FDM).scale((s, s, s)).translate((0, 0, z - 0.15)), x, y, ang)


def imp_cage(x, y, rng, r=5.3, H=17.5):
    """Round cage on a stepped foot with clawed legs: bars drawn into a horned crown, two imps inside, one free on top."""
    b = fdm_pick(0.55, 0.66)
    z = PH + 3.0
    m = [lathe([(0, -0.5), (r + 0.5, -0.5), (r + 0.5, 0.8), (r - 0.4, 1.4), (r - 0.4, 1.9), (r + 0.4, 2.6), (r + 0.4, 3.0), (0, 3.0)], 0, 0, PH, 40)]
    n = 11
    for k in range(n):
        a = 2 * math.pi * (k + 0.5) / n
        c, s = math.sin(a), -math.cos(a)
        m.append(limb([(r * c, r * s, z - 0.4), (r * c, r * s, z + H * 0.62), (r * 0.86 * c, r * 0.86 * s, z + H * 0.78), (r * 0.5 * c, r * 0.5 * s, z + H * 0.93), (0.9 * c, 0.9 * s, z + H)], b, 12))
    for q in (0.34, 0.62):
        m.append(cyl(0, 0, z + H * q - 0.55, r + 0.5, 1.1, 40) - cyl(0, 0, z + H * q - 1, r - 0.55, 3, 40))
    m += [lathe([(0, -1.2), (1.3, -1.2), (2.2, 0.0), (2.2, 0.9), (0, 0.9)], 0, 0, z + H, 24), imp(0, 0.3, z + H + 0.9, 12, 1)]
    for k in range(4):
        m.append(turn(horn([(0, -r + 0.3, PH + 1.6), (0, -r - 1.0, PH + 1.8), (0, -r - 1.7, PH + 0.9), (0, -r - 1.8, PH - 0.3)], 1.0, 0.7, seg=12), 0, 0, 90 * k + 45))
    m += [imp(-1.7, -0.9, z, -18), imp(2.0, 0.8, z, 75)]
    # padlock on the lower band
    zl = z + H * 0.34
    m += [box(-1.2, 1.2, -r - 0.95, -r - 0.2, zl - 1.8, zl + 0.5)]
    return U(m).translate((x, y, 0))


def lantern(z, rng):
    """Horned skull that serves as a lantern, its crown at z: iron cap, fire in the crown."""
    s = 2.35
    c = fdm_pick(0.7, 0.8)
    m = [skull(0, 0, z - 2.25 * s, s, horns=True)]
    m.append(lathe([(0, -1.0), (1.7, -1.0), (1.7, -0.2), (c, 0.8), (0, 0.8)], 0, 0, z, 20))
    return U(m)


def skull_arch(rng, half, zs=PH + 16.0):
    """Arch of two long horns that cross at the apex, in the XZ plane at y = 0; clear width 2 * half - 3.1. A skull lantern hangs in the
    apex, its chin 31 mm above the ground; two more sit on the haunches with flames in them."""
    w = 2 * half
    m = []
    for s in (-1, 1):
        p = [(s * half, 0, PH - 0.5), (s * (half + 0.25), 0, PH + 6), (s * half, 0, zs)]
        p += [(s * (-half + w * math.cos(math.radians(t))), 0, zs + w * math.sin(math.radians(t))) for t in (15, 30, 45, 58, 67)]
        m.append(horn(p, 1.4, 0.75, rings=7, seg=16))
        m += [lathe([(0, -0.5), (1.55, -0.5), (1.55, 1.6), (1.2, 2.2), (0, 2.2)], s * half, 0, PH, 20)]
        x, z = -half + w * math.cos(math.radians(24)), zs + w * math.sin(math.radians(24))
        m += [hull([(s * (x + a), b, z + c) for b in (-1.1, 1.1) for a, c in ((-0.6, -2.2), (-0.8, 1.6), (1.9, 1.6), (1.9, 0.8))]), skull(s * (x + 0.8), 0, z + 1.4, 1.6, horns=False), flame(s * (x + 0.8), 0.2, z + 4.4, 4.2, fdm_pick(1.05, 1.5), rng, 4)]
    top = zs + w * math.sin(math.radians(60))
    m += [ball(0, 0, top + 0.3, 1.6, seg=18), rod((0, 0, top), (0, 0, top - 3.4), fdm_pick(0.6, 0.75), 14), lantern(top - 3.2, rng)]
    return U(m)


# ------------------------------------------------------------------ bazaar
STALLS = ((-1, 1, goods_masks), (1, 1, goods_souls), (-1, -1, goods_weapons), (1, -1, goods_maps))      # roof_1 to roof_4


def bazaar(seed=245):
    rng = np.random.default_rng(seed)
    cr = [jag((-31, 0.5), (-14, -1.0), rng, 9, 1.1), jag((13, 1.0), (32, -0.5), rng, 9, 1.1), jag((-2, -21), (1.5, -7), rng, 8, 1.0), jag((-9, 5), (8, 4), rng, 9, 1.0)]
    m = [basalt_plate(3, 2, rng, () if config.FDM else cr)]
    out = {}
    for k, (sx, sy, goods) in enumerate(STALLS):
        put = (lambda q: q.translate((sx * XC, YC, 0))) if sy > 0 else (lambda q: q.rotate((0, 0, 180)).translate((sx * XC, -YC, 0)))
        m.append(put(U([stall_frame(rng, k), goods(rng)])))
        out["roof_%d" % (k + 1)] = put(canopy(rng, k))
    m.append(imp_cage(0, 19.0, rng))
    # stock beside the cage
    for s in (-1, 1):
        x = s * 11.0
        m += [box(x - 2.4, x + 2.4, 18.6, 23.6, PH - 0.5, PH + 5.0)]
        m += [box(x + a - 0.5, x + a + 0.5, 18.2, 24.0, PH - 0.5, PH + 5.4) for a in (-1.9, 1.9)] + [box(x - 2.8, x + 2.8, 18.2, 24.0, PH + 1.6, PH + 2.7)]
    m += [skull(-11.0, 21.0, PH + 4.9, fdm_pick(2.0, 2.4), 10), bottle(10.2, 20.0, PH + 4.9, 1.4, 5.0, 0), bottle(12.0, 22.0, PH + 4.9, 1.2, 4.2, 1), bone((-12.6, 15.4, PH + 0.9), (-8.6, 16.6, PH + 0.9), 0.65), skull(10.6, 16.0, PH, 1.5, -25, horns=False)]
    # arches over the three entrances, their posts outside the 1-inch aisles
    m.append(skull_arch(rng, 14.5).translate((0, -23.2, 0)))
    m += [skull_arch(rng, 14.5).rotate((0, 0, 90 * s)).translate((s * 36.2, 0, 0)) for s in (-1, 1)]
    return {"market": U(m) ^ box(-AX, AX, -AY, AY, 0, 99), **{k: v ^ box(-AX, AX, -AY, AY, 0, 99) for k, v in out.items()}}


bazaar.open_view = (("roof_1", "roof_2", "roof_3", "roof_4"),)
bazaar.open_el = 38.0
bazaar.open_az = (("from SE", -35.0), ("from NW", 145.0))     # the front stalls face the back


HELL_LIFE = {
    "hell_bazaar": ("Fiends' Bazaar", (3, 2), bazaar),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_life.py",
#  "items": [
#   {"id": "village:hell_bazaar", "name": "Fiends' Bazaar", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_bazaar.jpg", "function": "bazaar",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
