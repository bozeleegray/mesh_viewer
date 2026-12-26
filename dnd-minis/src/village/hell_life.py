"""Infernal Citadel (#229), batch 5: daily life of the fiends.

  hell_barracks Legion Barracks (#243, 3x2): symmetric hall with six bunks, polearm racks, shield rows and the legion's standard
                under a flat roof with horned battlements that lifts off.
  hell_tavern   Brimstone Tavern (#244, 3x2): a bar heated by a lava channel, three booths from imp to Large, a notice wall with
                bounties and a hanging sign; hipped roof with a smokestack.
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
from village.hell_kit import (PH, basalt_face, basalt_plate, bone, brazier, extrude, flame, glyph, horn, horned_parapet, jag, lava_pool,
                              mark, pave, rect, ring_bolt, skull)
from village.hell_punishment import hip_cover, inner, outer, soul_face, torch
from village.hell_towers import horned_mask
from village.ud_deepworks import frustum, hull, inset, seat_plate
from village.ud_kit import ball, lathe, turn
from village.vkit import CLEAR, D, G, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod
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


# ------------------------------------------------------------------ shared by the barracks and the tavern
# `hell_industry` takes `imp` from this module, so the two halls import its parts when they are built.
LIE = lambda m: m.rotate((-90, 0, 0))              # face-local relief laid on its back: (x, 0, z) -> (x, z, 0), relief up


def shield(u, z, k, r=3.2):
    """Shield of the legion hung on a face (face-local): horned heater shield; FDM: octagonal, without thin points."""
    b = [cyl_y(u, z, r * 0.6, -1.1, 0.4, 16)]
    if config.FDM:
        return U(b + [cyl_y(u, z, r, -1.6, 0.4, 8), mark(k, r * 0.74, -2.4, -1.4, ring=False).translate((u, 0, z)), ball(u, -1.5, z + r * 0.8, 0.62, seg=10)])
    return U(b + [_shield(u, -0.7, z, k, r)])


def glaive(L, ang=0.0, k=1):
    """Glaive flat on a face, foot at the origin, turned by ang degrees; k: side of the blade's hook."""
    r = fdm_pick(0.55, 0.65)
    b = hull([(k * a, y, c) for y in (-1.7, -0.7) for a, c in ((-0.6, L * 0.76), (0.6, L * 0.76), (1.7, L * 0.84), (1.3, L * 0.93), (0.1, L), (-0.6, L * 0.9))])
    m = [rod((0, -1.2, 0), (0, -1.2, L * 0.8), r, 12), b, cyl(0, -1.2, L * 0.74, r + 0.45, 1.1, 14), ball(0, -1.2, 0.2, r + 0.35, seg=12)]
    return U(m).rotate((0, ang, 0))


def standard(h, w, k=1, y=0.0):
    """Legion standard on a face (face-local), foot at z = 0: pole with a horned skull, crossbar with claw ends, a two-tailed
    banner with a border, mark k, a row of letters and three tassels."""
    zb = h - 6.4                                       # crossbar
    zl = max(3.5, zb - 22.0)                           # tips of the tails
    a = w / 2
    m = [cyl(0, y - 1.5, -0.3, 0.8, h - 4.6, 14), cyl_x(y - 1.5, zb, 0.85, -a - 1.4, a + 1.4, 14), box(-0.8, 0.8, y - 1.5, 0.4, 0, h - 5.4)]
    m += [horn([(s * (a + 1.0), y - 1.5, zb), (s * (a + 2.2), y - 1.5, zb + 0.6), (s * (a + 1.8), y - 1.5, zb + 3.2)], 0.95, TIP(), seg=12) for s in (-1, 1)]
    cloth = lambda q, y0, y1: U([hull([(i * (a - q), b, c) for i in (0, s) for b in (y0, y1) for c in (zb, zl + 4.4 + q)] + [(i, b, c) for b in (y0, y1) for i, c in ((s * (a - q), zl + 4.4), (s * a * 0.55, zl + q * 1.6))]) for s in (-1, 1)])
    e = fdm_pick(0.8, 1.1)
    m += [cloth(0.0, y - 2.3, 0.3), cloth(0.0, y - 2.9, y - 2.0) - cloth(e, y - 5, y + 1).translate((0, 0, -0.01))]
    m += [mark(k, a * 0.66, y - 3.1, y - 2.0).translate((0, 0, zb - 2.0 - a * 0.72))]
    g = fdm_pick(2.2, 2.7)
    n = 3 if w >= 9 else 2
    m += [glyph(2 + 3 * i, g, g, y - 2.9, y - 2.0, fdm_pick(0.65, 1.0)).translate(((i - (n - 1) / 2) * (g + 0.45), 0, zb - 4.4 - a * 1.4 - g)) for i in range(n)]
    m += [ball(s * a * 0.55, y - 1.7, zl + 0.2, 0.95, (0.9, 0.9, 1.3), 12) for s in (-1, 1)]
    m += [skull(0, y - 1.3, h - 6.0, 1.75), lathe([(0, -0.3), (1.8, -0.3), (1.8, 0.8), (1.1, 1.6), (0, 1.6)], 0, y - 1.5, 0, 20)]
    return U(m)


# ------------------------------------------------------------------ Legion Barracks
def bunk(k, rng):
    """Bunk 9.4 x 18.6 mm, its head against a wall (face-local, foot at z = 0): stone frame with arched lockers in its sides,
    clawed corner posts, straw mattress, rolled pillow, a blanket with mark k tucked over the foot, a horned headboard."""
    w, L, h = 4.7, 18.6, 5.6
    m = [box(-w + 0.4, w - 0.4, -L + 0.5, 0.3, -0.3, h)]
    m = [D(m[0], [hull([(x, -L / 2 + q + a, z) for x in (s * (w - 1.7), s * (w + 1)) for a, z in ((-2.2, 0.9), (2.2, 0.9), (2.2, 2.6), (-2.2, 2.6), (0, 4.6))]) for s in (-1, 1) for q in (-4.4, 1.6)])]
    m += [box(-w, w, -L, 0.3, h - 1.0, h + 0.6), box(-w, w, -L, 0.3, -0.3, 0.7)]
    for s in (-1, 1):                                  # posts at the foot
        m += [cyl(s * (w - 0.9), -L + 0.9, -0.3, 1.0, h + 3.0, 14), horn([(s * (w - 0.9), -L + 0.9, h + 2.2), (s * (w - 0.7), -L + 0.6, h + 3.8), (s * (w - 1.3), -L + 1.0, h + 5.4)], 1.0, TIP(), seg=12)]
        m += [ball(s * (w - 0.8), -L + 0.7, 0.4, 1.15, (1, 1, 0.8), 12)]
    m += [box(-w + 0.9, w - 0.9, -L + 0.2, -L + 1.5, h, h + 2.4)] + [ball(q, -L + 0.2, h + 1.4, 0.62, seg=10) for q in (-1.9, 0, 1.9)]
    # mattress, pillow, blanket
    x = w - 0.8
    m += [hull([(s * (x - a), y, z) for s in (-1, 1) for y in (-L + 1.2, -0.6) for a, z in ((0, h), (0, h + 1.3), (0.6, h + 1.9))])]
    m += [Manifold.batch_hull([ball(s * (x - 1.3), -3.2, h + 2.4, 1.25, (1, 1.25, 0.9), 16) for s in (-1, 1)]), cyl_x(-3.2, h + 2.4, 1.5, -0.5, 0.5, 16)]
    yb = -7.0
    m += [hull([(s * (x + 0.3 - a), y, z) for s in (-1, 1) for y in (-L + 1.3, yb) for a, z in ((0, h), (0, h + 1.8), (0.7, h + 2.5))])]
    m += [Manifold.batch_hull([ball(s * (x - 0.6), yb, h + 2.1, 0.95, (1, 1.2, 0.9), 14) for s in (-1, 1)])]
    m += [LIE(mark(k, 2.7, -0.75, 0.3)).translate((0, -12.6, h + 2.5))]
    # headboard
    m += [hull([(s * a, y, z) for s in (-1, 1) for y in (-1.3, 0.3) for a, z in ((w, 0), (w, h + 5.0), (w - 1.6, h + 7.6))]), mark((k + 2) % 4, 1.9, -2.0, -1.0, ring=False).translate((0, 0, h + 5.0))]
    m += [horn([(s * (w - 1.0), -0.5, h + 5.0), (s * (w + 0.1), -0.8, h + 7.4), (s * (w - 0.4), -0.7, h + 10.6)], 1.05, TIP(), seg=12) for s in (-1, 1)]
    return U(m)


def crest(R, z):
    """Arms of the legion on a face: an octagonal iron plate with the trident over two crossed glaives."""
    o = lambda q, y0, y1: Manifold.cylinder(y1 - y0, q, q, 8).rotate((0, 0, 22.5)).rotate((-90, 0, 0)).translate((0, y0, z))
    L = 3.5 * R
    m = [glaive(L, s * 38.0, s).translate((-s * L * 0.5 * math.sin(math.radians(38)), 0, z - L * 0.5 * math.cos(math.radians(38)))) for s in (-1, 1)]
    m += [o(R + 1.0, -1.4, 0.4), o(R, -2.0, 0.4), mark(1, R * 0.82, -2.8, -1.6).translate((0, 0, z))]
    m += [ball(R * 1.02 * math.cos(math.radians(45 * i + 22.5)), -1.4, z + R * 1.02 * math.sin(math.radians(45 * i + 22.5)), 0.7, seg=10) for i in range(8)]
    return U(m)


def barracks(seed=243):
    """Legion Barracks (#243), 3x2. Pieces: base, roof. The plan is symmetric about x = 0."""
    from village.hell_industry import shell
    rng = np.random.default_rng(seed)
    ZW = 46.0
    r = (-35.0, 35.0, -22.3, 22.3)
    inn = inset(r, 3.0)                                # (-32, 32, -19.3, 19.3)
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    wins = [(f, s * u, 21.0, 4.0, 13.0) for f, u in (("front", 28.4), ("back", 23.0), ("left", 10.0), ("right", 10.0)) for s in (-1, 1)]
    spot = lambda u, z, q=4.4: cyl_y(u, z, q, -9, 9, 24)
    clear = {"front": [box(s * 18.4 - 4.4, s * 18.4 + 4.4, -9, 9, 5.0, 33.0) for s in (-1, 1)] + [spot(s * 28.4, 10.2) for s in (-1, 1)],
             "back": [spot(0, 26.0, 8.0)] + [spot(q, 9.6) for q in (-23.0, -8.2, 0, 8.2, 23.0)]}
    clear["left"] = clear["right"] = [spot(s * 10.0, 10.0) for s in (-1, 1)]
    claws = [(f, s * u, h) for f, u, h in (("front", 12.9, 38), ("back", 14.2, 38), ("back", 31.4, 38), ("left", 18.6, 38), ("right", 18.6, 38)) for s in (-1, 1)] + [("left", 0.0, 38), ("right", 0.0, 38)]
    m, cut, ins = shell(r, ZW, rng, (0.0, 16.0, 33.0), wins, (), clear, claws, k0=1)
    add = [outer(U([standard(35.0, 7.6).translate((s * 18.4, 0, PH)) for s in (-1, 1)] + [shield(s * 28.4, 10.2, 0, 3.4) for s in (-1, 1)]), "front", r)]
    add += [outer(U([crest(6.4, 26.0)] + [shield(q, 9.6, k, 3.4) for q, k in ((-23.0, 0), (-8.2, 2), (0, 1), (8.2, 2), (23.0, 0))]), "back", r)]
    add += [outer(U([shield(s * 10.0, 10.0, 2, 3.4) for s in (-1, 1)]), f, r) for f in ("left", "right")]
    ins.append(outer(horned_mask(0.62).translate((0, -1.4, PH + 34.6)), "front", r))
    # ---- six bunks, their heads on the side walls
    for f in ("left", "right"):
        for i, y in enumerate((-13.6, 0.0, 13.6)):
            u = y if f == "left" else -y
            ins.append(inner(bunk(1, rng).translate((u, 0, PH)), f, inn))
        ins += [inner(U([torch(PH + 25.0)] + [shield(s * 17.0, PH + 27.6, 2, fdm_pick(2.1, 2.2)) for s in (-1, 1)]), f, inn)]
        ins += [inner(U([box(-1.9, 1.9, -0.9, 0.4, -2.0, 2.0), glyph(k, 2.4, 2.8, -1.7, -0.6, fdm_pick(0.7, 1.05)).translate((0, 0, -1.4))]).translate((u, 0, PH + 33.4)), f, inn) for u, k in ((-10.0, 1), (0.0, 3), (10.0, 5)) if u == 0.0]
    # ---- back wall: the standard between two polearm racks, shields in a row above and beside them
    ins += [inner(standard(38.0, 9.6).translate((0, 0, PH)), "back", inn)]
    ins += [inner(_rack(s * 9.6, 0, PH, 6.8, fdm_pick(3, 2), 23.0), "back", inn) for s in (-1, 1)]
    row = [(s * u, k) for s in (-1, 1) for u, k in ((16.4, 0), (29.6, 2))]
    ins += [inner(U([shield(u, PH + 23.0, k, fdm_pick(2.7, 2.8)) for u, k in row] + [shield(s * 9.6, PH + 30.6, 1, 3.0) for s in (-1, 1)] + [shield(s * u, PH + 13.8, k, 2.6) for s in (-1, 1) for u, k in ((17.6, 2), (23.0, 1), (28.4, 0))]), "back", inn)]
    # ---- front wall: torches beside the door, shield rows over the front bunks
    ins += [inner(U([torch(PH + 21.0).translate((s * 12.6, 0, 0)) for s in (-1, 1)] + [shield(s * u, z, k, 2.6) for s in (-1, 1) for u, z, k in ((17.6, PH + 13.8, 0), (23.2, PH + 13.8, 1), (28.8, PH + 13.8, 2))] + [shield(s * 19.8, PH + 24.6, 1, 3.4) for s in (-1, 1)]), "front", inn)]
    # the mark of the legion cut into the floor
    cut.append(LIE(mark(1, 7.6, -1, 0.55, w=1.3)).translate((0, -2.0, PH)))
    base = U([D(U(m + add), cut)] + ins) ^ lim
    # ---- roof: a walk behind horned battlements; it seats in the 45-degree wall head like the hipped roofs of the set
    zr, e = ZW + 4.2, 1.6
    o = inset(r, -e)
    walk = rect(o[0] + 2.7, o[1] - 2.7, o[2] + 2.7, o[3] - 2.7)
    hatch = rect(-6.4, 6.4, 7.4, 18.0)
    fl = [seat_plate(inn, ZW, 1.7), frustum(r, zr - 1.4 - e, o, zr - 1.4), box(*r, ZW, zr - 0.45), pave(walk - hatch.offset(0.4), zr, rng, 5.5)]
    fl = [D(U(fl), [LIE(mark(1, 9.0, -2, 0.5, w=1.6)).translate((0, -6.4, zr))])]
    lo = box(-99, 99, -99, 99, ZW, 200)
    par = lambda L, y, n: U([horned_parapet(-L, L, -y, zr, n, breast=3.0, corbel=1.4, reach=e, hl=5.0)]) ^ lo
    fl += [turn(par(o[1], r[3], 9), 0, 0, a) for a in (0, 180)] + [turn(par(o[3], r[1], 5), 0, 0, a) for a in (90, -90)]
    # hatch: plank door with straps, hinges and a ring
    fl += [extrude(hatch, zr - 0.6, zr + 0.8) - extrude(hatch.offset(-1.4), zr + 0.2, zr + 9)]
    fl += [box(-4.9 + 2.45 * i + 0.17, -4.9 + 2.45 * (i + 1) - 0.17, 8.9, 16.5, zr - 0.6, zr + 0.75) for i in range(4)]
    fl += [box(-4.9, 4.9, y, y + 1.3, zr, zr + 1.2) for y in (10.0, 14.2)] + [ball(q, y + 0.65, zr + 1.2, 0.6, seg=10) for y in (10.0, 14.2) for q in (-3.6, 0, 3.6)]
    fl += [cyl_x(y + 0.65, zr + 0.9, 0.9, -7.0, -4.6, 14) for y in (10.0, 14.2)] + [LIE(ring_bolt(0, 0, 0, 1.5)).translate((2.6, 13.8, zr + 0.75))]
    fl += [brazier(i * 31.4, j * 18.7, zr - 0.1, rng, 7.0, 2.6, 5.6) for i in (-1, 1) for j in (-1, 1)]
    # letters on both sides of the breast wall, a skull on each corner
    g, lw = fdm_pick(2.5, 2.9), fdm_pick(0.7, 1.05)
    for a, n, u, y in ((0, 13, o[1] - 3.4, o[3]), (90, 7, o[3] - 3.4, o[1])):
        for q in (0, 180):
            fl += [turn(U([glyph(3 * i + a // 45, g, g, -0.7, 0.3, lw).translate((x, -y, zr + 2.8 - g)), ball(x + u / (n - 1), -y, zr + 1.4, 0.7, seg=10) if i < n - 1 else None]), 0, 0, a + q) for i, x in enumerate(np.linspace(-u, u, n))]
            fl += [turn(glyph(3 * i + 2, g, g, -0.7, 0.3, lw).translate((x, y - 2.4, zr + 2.9 - g)), 0, 0, a + q) for i, x in enumerate(np.linspace(-u * 0.78, u * 0.78, n - 3))]
    fl += [skull(i * (o[1] - 1.5), j * (o[3] - 1.5), zr + 2.6, fdm_pick(1.5, 1.6), math.degrees(math.atan2(i, -j))) for i in (-1, 1) for j in (-1, 1)]
    roof = U(fl) ^ lim
    return {"base": base, "roof": roof}


# ------------------------------------------------------------------ Brimstone Tavern
def mug(x, y, z, s=1.0, ang=0.0):
    """Tankard 3 mm tall at s = 1, its handle towards +x."""
    t = max(0.42 * s, fdm_pick(0.35, 0.52))
    m = [lathe([(0, -0.1), (1.05 * s, -0.1), (0.9 * s, 0.6 * s), (0.9 * s, 2.2 * s), (1.05 * s, 2.7 * s), (0, 2.7 * s)], seg=20), ball(0, 0, 2.7 * s, 0.95 * s, (1, 1, 0.55), 14)]
    m += [limb([(0.7 * s, 0, 2.2 * s), (1.9 * s, 0, 2.0 * s), (1.9 * s, 0, 0.9 * s), (0.7 * s, 0, 0.6 * s)], t, 10)]
    return U(m).rotate((0, 0, ang)).translate((x, y, z))


def keg(R, d):
    """Keg end on a face (face-local, centred on (0, 0)), d proud: hoops, boards, a tap."""
    g = fdm_pick(0.35, 0.5)
    m = [D(cyl_y(0, 0, R - 0.5, -d + 0.5, 0.4, 32), [box(q - g / 2, q + g / 2, -d - 1, -d + 0.8, -R, R) for q in (-R * 0.4, 0, R * 0.4)] if R > 2.4 else [])]
    m += [cyl_y(0, 0, R, -d, -d + 1.2, 32) - cyl_y(0, 0, R - fdm_pick(0.8, 1.1), -d - 1, -d + 3, 32), cyl_y(0, 0, R + 0.1, -d * 0.45, 0.4, 32)]
    return U(m + [cyl_y(0, -R * 0.35, 0.75, -d - 1.2, -d + 1, 12), box(-0.6, 0.6, -d - 1.2, -d + 0.8, -R * 0.35, -R * 0.35 + 1.6)])


def bounty(w, h, k, face=True):
    """Bounty bill pinned to a board (face-local, foot at z = 0): curled sheet, a sketched head, a line of letters, a nail."""
    m = [hull([(s * w / 2, y, z) for s in (-1, 1) for y, z in ((0.3, 0), (-0.9, 0), (0.3, h), (-0.6, h))]), cyl_x(-0.7, 0.1, 0.62, -w / 2, w / 2, 12)]
    g = fdm_pick(1.5, 2.2)
    n = max(1, int((w - 0.5) / (g + 0.35)))
    m += [glyph(k + 3 * i, g, g, -1.4, -0.5, fdm_pick(0.6, 0.95)).translate(((i - (n - 1) / 2) * (g + 0.35), 0, 0.9)) for i in range(n)]
    if face:
        z = (h + g + 1.0) / 2 + 0.2
        q = min(w * 0.3, (h - g - 1.6) * 0.42)
        m += [ball(0, -0.7, z, q, (0.85, 0.45, 1), 16)] + [horn([(s * q * 0.6, -0.8, z + q * 0.5), (s * q * 1.2, -0.8, z + q * 0.9), (s * q * 1.0, -0.8, z + q * 1.5)], 0.5, TIP(), seg=10) for s in (-1, 1)]
        m = [D(U(m), [ball(s * q * 0.35, -0.7 - q * 0.42, z + 0.1, max(0.3, q * 0.2), seg=8) for s in (-1, 1)] if not config.FDM else [])]
    return U(m + [ball(0, -0.7, h - 0.5, 0.6, seg=10)])


def notice_wall(rng):
    """Notice wall (face-local, 13 x 21 mm, foot at z = 0): plank board in a horned iron frame, four bills, a dagger through one."""
    w, h = 6.5, 21.0
    m = [D(box(-w, w, -1.2, 0.4, 0, h), [box(-w, w, -2, -0.9, z - 0.15, z + 0.15) for z in np.arange(3.0, h, 3.0)] if not config.FDM else [])]
    m += [box(-w - 0.6, w + 0.6, -2.0, 0.4, z, z + 1.3) for z in (-0.4, h - 0.6)] + [box(s * w - 0.65, s * w + 0.65, -2.0, 0.4, -0.4, h + 0.6) for s in (-1, 1)]
    m += [horn([(s * w, -1.0, h), (s * (w + 0.9), -1.3, h + 2.4), (s * (w - 0.8), -1.1, h + 5.0)], 1.1, TIP(), seg=12) for s in (-1, 1)] + [skull(0, -0.8, h + 0.3, 1.6)]
    m += [ball(s * w, -2.0, z, 0.62, seg=10) for s in (-1, 1) for z in (0.3, 7.0, 13.6, h)]
    for u, z, a, b, k, t in ((-3.4, 10.8, 5.0, 8.4, 0, 4), (2.9, 11.6, 5.4, 7.6, 5, -5), (-3.6, 1.6, 4.6, 8.0, 2, -3), (3.1, 1.6, 5.0, 8.6, 7, 3)):
        m.append(bounty(a, b, k).rotate((0, t, 0)).translate((u, -1.0, z)))
    # dagger
    m += [rod((3.0, -2.2, 6.4), (3.4, -4.4, 7.4), fdm_pick(0.55, 0.7), 12), rod((2.0, -2.6, 6.9), (4.2, -2.6, 6.3), fdm_pick(0.45, 0.6), 10), ball(3.45, -4.6, 7.5, 0.8, seg=12)]
    return U(m)


def booth(w, d, hs, hb, k, rng, t=1.7):
    """High-backed bench (face-local: back at y = 0, seat towards -y), foot at z = 0: tufted back and cushion between two claw-footed
    cheeks that end in horns. w: width over the cheeks, d: depth, hs and hb: heights of the seat and the back."""
    a = w / 2
    c = fdm_pick(1.3, 1.5)
    m = [box(-a, a, -d, 0.3, -0.3, hs - 1.0), box(-a, a, -t, 0.3, 0, hb), cyl_x(-t * 0.55, hb, t * 0.75, -a, a, 18)]
    m += [hull([(s * (a - c), y, z) for s in (-1, 1) for y, z in ((-d - 0.3, hs - 1.4), (-d - 0.3, hs - 0.5), (-d + 0.3, hs), (-t, hs), (-t, hs - 1.4))])]
    for s in (-1, 1):
        x = s * (a - c / 2)
        m += [hull([(x + i * c / 2, y, z) for i in (-1, 1) for y, z in ((-d - 0.4, -0.3), (0.3, -0.3), (-d - 0.4, hs + hs * 0.35), (-t - 0.4, hs + (hb - hs) * 0.62), (0.3, hb))])]
        m += [horn([(x, -d - 0.1, hs * 1.3 - 1.0), (x, -d - 0.7, hs * 1.3 + 1.2), (x, -d + 0.7, hs * 1.3 + 3.0)], c * 0.72, TIP(), seg=12), ball(x, -d - 0.3, 0.5, c * 0.8, (1, 1.3, 1), 12)]
        m += [horn([(x, -0.6, hb - 0.4), (x + s * 0.3, -0.8, hb + w * 0.12), (x - s * 1.0, -0.7, hb + w * 0.26)], c * 0.75, TIP(), seg=12)]
    # tufts: diamonds between buttons
    pw = fdm_pick(3.2, 3.8)
    n = max(2, int((w - 2 * c) / pw))
    q = (w - 2 * c) / n
    nz = max(1, int((hb - hs - 1.0) / pw))
    qz = (hb - hs - 0.6) / nz
    m += [ball(-a + c + q * (i + 0.5), -t, hs + 0.4 + qz * (j + 0.5), 1.0, (q * 0.49, 0.75, qz * 0.49), 14) for i in range(n) for j in range(nz)]
    f = -d + 0.2
    if hs > 5:                                         # iron marks on the outer sides
        q = min(d * 0.32, 2.8)
        m += [turn(mark(k + 1, q, -a - 0.7, -a + 0.3), 0, 0, 90 * s).translate((0, -d * 0.52, hs * 0.62)) for s in (-1, 1)]
    m += [mark(k, min(hs * 0.32, 2.6), f - 1.0, f + 0.3, ring=False).translate((0, 0, hs * 0.44))] if hs > 5 else []
    return U(m)


def slab_table(w, d, h):
    """Stone table with a bevelled top on a clawed pedestal; middle of the foot at the origin."""
    a, b = w / 2, d / 2
    m = [frustum((-a + 0.7, a - 0.7, -b + 0.7, b - 0.7), h - 1.6, (-a, a, -b, b), h - 0.9), box(-a, a, -b, b, h - 0.91, h)]
    p = lathe([(0, -0.3), (2.3, -0.3), (2.3, 0.6), (1.2, 2.2), (1.2, h - 3.4), (2.3, h - 1.5), (0, h - 1.5)], seg=20)
    u = a - 3.2 if w > 9 else 0.0
    m += [p.scale((1, min(1.0, (b - 0.2) / 2.3), 1)).translate((s * u, 0, 0)) for s in ((-1, 1) if u else (0,))]
    return U(m)


def lava_bar(rng, x0, x1, y0, y1, h=10.2):
    """Bar heated by lava: solid counter along x with its front at y0; barred fire vents and claws in the front, a kerbed lava channel
    along the back half of its top, fed from a devil's mouth in the left wall (`lava_spout`), a cauldron and a grill plate over
    the channel, tankards on the free half. Global position, foot at PH."""
    from village.hell_industry import fire_grate
    zt = PH + h
    yc0, yc1 = y0 + 2.9, y1 - 0.9
    m, cut = [box(x0, x1, y0 + 0.6, y1 - 0.2, PH - 0.5, zt - 1.0), frustum((x0, x1 - 0.2, y0 + 0.6, y1 - 0.2), zt - 2.0, (x0, x1 + 0.4, y0, y1), zt - 1.3), box(x0, x1 + 0.4, y0, y1, zt - 1.31, zt)], []
    ch = rect(x0 + 0.1, x1 - 1.4, yc0, yc1)
    cut.append(extrude(ch, zt - 0.8, zt + 2))
    ins = [lava_pool(ch, zt - 0.5, rng, z0=zt - 2.5)]
    n = 4
    p = (x1 - x0 - 1.0) / n
    for i in range(n):
        s, c = fire_grate(0, PH + 2.0, 3.4, 5.6, rng)
        at = (x0 + 0.5 + p * (i + 0.5), y0 + 0.6, 0)
        ins.append(s.translate(at))
        cut.append(c.translate(at))
    for i in range(1, n + 1):
        x = x0 + 0.5 + p * i - (0.3 if i == n else 0)
        ins.append(horn([(x, y0 + 0.4, PH - 0.4), (x, y0 - 0.4, PH + 2.6), (x, y0 + 0.4, PH + 5.4), (x, y0 + 0.2, zt - 1.2)], 0.95, 0.8, seg=12))
    # cauldron on two bars, grill plate with skewers, smoke
    yc = (yc0 + yc1) / 2
    r = fdm_pick(0.55, 0.65)
    xa, xb = x0 + 7.6, x0 + 13.6
    ins += [rod((xa + q, yc0 - 0.6, zt + 0.3), (xa + q, yc1 + 0.6, zt + 0.3), r + 0.1, 12) for q in (-1.4, 1.4)]
    ins += [lathe([(0, -0.2), (1.3, -0.2), (2.3, 1.2), (2.4, 2.4), (1.9, 3.4), (2.3, 3.9), (2.3, 4.3), (0, 4.3)], xa, yc, zt + 0.4, 28)]
    ins += [ball(xa + a, yc + b, zt + 4.6, q, seg=12) for a, b, q in ((0.8, 0.4, 0.85), (-0.7, 0.7, 0.75), (-0.2, -0.8, 0.8))] + [rod((xa + 0.6, yc - 0.4, zt + 4.0), (xa + 2.3, yc + 0.7, zt + 7.6), r, 12)]
    ins += [box(xb - 2.6, xb + 2.6, yc0 - 0.5, yc1 + 0.5, zt - 0.6, zt + 0.7)] + [cyl_y(xb + q, zt + 1.1, 0.75, yc0 - 0.2, yc1 + 0.2, 12) for q in (-1.6, 0, 1.6)]
    # tankards, a coin heap and a skull bowl on the free half
    ins += [mug(x0 + a, y0 + 1.35, zt - 0.05, fdm_pick(0.95, 1.1), q) for a, q in ((4.0, 200), (12.4, -30), (15.6, 150), (21.6, 20))] + [ball(x0 + 8.0, y0 + 1.3, zt, 1.0, (1.2, 1, 0.7), 12), ball(x0 + 9.2, y0 + 1.5, zt, 0.7, seg=10)]
    ins += [turn(mark(3, 2.7, -0.7, 0.3), x1, (y0 + y1) / 2, 90).translate((0, 0, PH + 4.6))]
    return D(U(m), cut), U(ins), (xa, xb, yc, zt)


def lava_spout(z, drop):
    """Devil's mask on a wall (face-local) that spits a rope of lava down to z - drop."""
    m = [horned_mask(1.0).translate((0, 0, z)), cyl_y(0, z, 4.6, -0.8, 0.4, 8)]
    m += [limb([(0, -1.0, z - 3.2), (0, -2.7, z - 4.4), (0, -3.0, z - 6.5), (0, -3.0, z - drop - 0.6)], [0.9, 0.95, 0.9, 1.3], 14), ball(0, -3.0, z - drop, 1.7, (1, 1, 0.5), 16)]
    return U(m)


def tavern_sign(y=-2.7):
    """Hanging sign (face-local, 12 mm wide, plate 1.6 mm thick at y): two claw brackets, a beam, two chains and a round plate with
    the tavern's own device: a horned tankard that boils over, over three drops of brimstone. Its beam is at z = 0."""
    m = []
    for s in (-1, 1):
        m += [box(s * 5.0 - 1.1, s * 5.0 + 1.1, -1.0, 0.4, -4.6, 1.6), limb([(s * 5.0, 0.2, -4.0), (s * 5.0, y * 0.75, -2.2), (s * 5.0, y, 0)], 0.75, 12), ball(s * 5.0, -1.0, 0.8, 0.62, seg=10)]
        m += [horn([(s * 6.0, y, 0), (s * 7.6, y, 0.5), (s * 7.2, y, 3.4)], 0.95, TIP(), seg=12)]
        m += [ball(s * 3.4, y, -1.0 - 1.25 * i, 0.9, ((0.7, 0.85, 1.05) if i % 2 else (1.0, 0.8, 1.0)), 12) for i in range(3)]
    m += [cyl_x(y, 0, 0.9, -6.4, 6.4, 14)]
    zc = -9.4
    m += [cyl_y(0, zc, 6.2, y - 0.8, y + 0.8, 40), cyl_y(0, zc, 6.2, y - 1.4, y + 0.8, 40) - cyl_y(0, zc, 6.2 - fdm_pick(0.9, 1.1), y - 3, y + 3, 40)]
    m += [box(s * 3.4 - 0.8, s * 3.4 + 0.8, y - 0.8, y + 0.8, zc + 3.0, -3.0) for s in (-1, 1)]
    y1 = y - 0.7
    d = [hull([(s * a, b, zc + c) for s in (-1, 1) for b in (y1 - 0.9, y1 + 0.3) for a, c in ((1.9, -2.6), (1.6, 0.8))]), box(-2.2, 2.2, y1 - 1.1, y1 + 0.3, zc - 3.0, zc - 2.0), box(-2.0, 2.0, y1 - 1.1, y1 + 0.3, zc + 0.4, zc + 1.4)]
    d += [horn([(s * 1.4, y1 - 0.2, zc - 0.6), (s * 3.4, y1 - 0.2, zc - 0.4), (s * 3.7, y1 - 0.2, zc + 2.4)], 0.8, TIP(), seg=12) for s in (-1, 1)]
    d += [horn([(q, y1 - 0.2, zc + 1.0), (q * 1.4 + 0.3, y1 - 0.2, zc + 1.0 + h * 0.5), (q * 1.1, y1 - 0.2, zc + 1.0 + h)], 0.75, TIP(), seg=12) for q, h in ((-1.1, 2.4), (0, 3.7), (1.1, 2.4))]
    d += [ball(q, y1 - 0.1, zc - 4.0 - (0.4 if q == 0 else 0), 0.62, (1, 0.9, 1.2), 10) for q in (-1.7, 0, 1.7)]
    return U(m + d)


def tavern(seed=244):
    """Brimstone Tavern (#244), 3x2. Pieces: base, roof. The front wall stands back 2 mm to make room for the sign."""
    from village.hell_industry import forge_stack, shell
    from village.hell_terrain import steam
    rng = np.random.default_rng(seed)
    ZW = 46.0
    r = (-35.0, 35.0, -20.3, 22.3)
    yc = 1.0
    inn = inset(r, 3.0)                                # (-32, 32, -17.3, 19.3)
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    wins = [("front", -26.6, 20.0, 5.0, 14.0), ("front", 15.4, 20.0, 4.0, 13.0), ("right", -9.4, 21.0, 5.0, 14.0), ("right", 9.4, 21.0, 5.0, 14.0),
            ("left", -12.4, 22.0, 4.0, 13.0), ("back", -2.4, 21.0, 5.0, 14.0)]
    gr = [("back", 14.0, 6.0, 6.0, 9.0), ("back", 25.0, 6.0, 6.0, 9.0), ("left", 7.4, 6.0, 7.0, 10.0)]
    clear = {"front": [box(-21.6, -11.8, -9, 9, 9.0, 32.0), box(19.6, 32.0, -9, 9, 15.6, 38.0)], "back": [box(-30.6, -9.4, -9, 9, 0, 20.4), box(-26.6, -13.4, -9, 9, 22.0, 34.0), cyl_y(19.5, 28.0, 7.0, -9, 9, 8)],
             "left": [cyl_y(7.4, 27.0, 5.4, -9, 9, 24)], "right": []}
    claws = (("front", -10.9 - 0.6, 30), ("front", 32.0, 34), ("right", 0.0, 38), ("right", -18.2, 38), ("right", 18.2, 38), ("left", -4.4, 38), ("left", -18.2, 38), ("left", 17.6, 34), ("back", 8.0, 38), ("back", 31.6, 38), ("back", -32.0, 34))
    m, cut, ins = shell(r, ZW, rng, (0.0, 16.0, 33.0), wins, gr, clear, claws, k0=4)
    # ---- outside: sign, bounty board, keg rack, chimney device
    add = [outer(horned_mask(0.62).translate((0, -1.4, PH + 34.6)), "front", r), outer(tavern_sign().translate((25.6, 0, 35.0)), "front", r)]
    bd = [box(-4.6, 4.6, -1.0, 0.4, 0, 20.0), box(-5.2, 5.2, -1.7, 0.4, -0.6, 0.8), box(-5.2, 5.2, -1.7, 0.4, 19.4, 20.8), bounty(6.0, 9.0, 1).rotate((0, 3, 0)).translate((-0.8, -0.8, 9.6)), bounty(6.4, 7.4, 6).rotate((0, -4, 0)).translate((0.9, -0.8, 1.4))]
    add += [outer(U(bd).translate((-16.7, 0, 10.2)), "front", r)]
    add += [outer(soul_face(*q), f, r) for f, q in (("front", (-27.2, 9.4, 1, 0.95, 4)), ("front", (15.6, 9.0, 0, 0.95, -5)), ("right", (-9.4, 9.6, 1, 1.0, -4)), ("right", (9.4, 9.6, 1, 1.0, 5)), ("left", (-11.4, 10.6, 1, 0.95, 5)), ("back", (-2.4, 9.8, 0, 1.0, 0)))]
    add += [outer(U([mug(0, -0.6, 0, 2.2, 0) ^ box(-9, 9, -2.8, 9, -1, 9)]).translate((26.4, 0, 6.0)), "front", r), outer(U([box(22.4, 31.0, -2.6, 0.4, 4.6, 6.1), hull([(x, y, z) for x in (22.4, 31.0) for y, z in ((-2.6, 4.7), (0.4, 4.7), (0.4, 1.9))])]), "front", r)]
    kr = [box(-10.2, 10.2, -2.2, 0.4, PH - 0.3, PH + 1.2), box(-10.2, 10.2, -1.2, 0.4, PH, 19.6)] + [keg(4.5, 1.7).translate((q, 0, z)) for q, z in ((-5.0, PH + 5.4), (5.0, PH + 5.4), (0, PH + 13.2))]
    kr += [box(s * 9.9 - 0.8, s * 9.9 + 0.8, -2.0, 0.4, PH, 19.0) for s in (-1, 1)] + [horn([(s * 9.9, -1.0, 18.4), (s * 10.6, -1.4, 21.0), (s * 9.2, -1.2, 23.4)], 1.1, TIP(), seg=12) for s in (-1, 1)]
    add += [outer(U(kr).translate((-20.0, 0, 0)), "back", r)]
    add += [outer(U([bounty(6.0, 10.4, 3).rotate((0, -4, 0)).translate((-3.3, 0, 0)), bounty(5.6, 9.2, 0).rotate((0, 5, 0)).translate((3.4, 0, 0.9))]).translate((-20.0, 0, 23.0)), "back", r)]
    add += [outer(U([cyl_y(0, 0, 6.6, -1.2, 0.4, 8), mark(3, 5.0, -2.1, -0.8)]).translate((19.5, 0, 28.0)), "back", r), outer(U([cyl_y(0, 0, 4.9, -1.0, 0.4, 8), mark(0, 3.8, -1.9, -0.6)]).translate((7.4, 0, 27.0)), "left", r)]
    # ---- bar, back left, with the keeper behind it and shelves on the wall
    solid, dress, (xa, xb, by, zt) = lava_bar(rng, -32.3, -6.0, 3.2, 10.0)
    ins += [solid, dress, inner(lava_spout(PH + 18.4, 8.0).translate((by - yc, 0, 0)), "left", inn)]
    ins += [steam(0, 0, 0, 21.0, rng).scale((0.72, 0.62, 0.8)).translate((-10.2, by, zt - 0.6))]
    ins += [lathe([(0, -0.3), (2.2, -0.3), (2.2, 2.4), (1.7, 3.0), (0, 3.0)], -18.6, 12.9, PH, 24), imp(-18.6, 12.7, PH + 3.0, 0, 1, 1.15)]
    sw = 22.0
    for z in (PH + 11.6, PH + 19.4):
        ins.append(shelf(z, sw, 3.0).translate((-20.4, inn[3] - (SD - WT), 0)))
        n = fdm_pick(9, 7)
        for i in range(n):
            x = -20.4 + (i - (n - 1) / 2) * (sw - 1.6) / n
            if i == 4 and z < PH + 15:
                ins.append(skull(x, 17.8, z - 0.1, fdm_pick(1.2, 1.35), horns=False))
            else:
                ins.append(bottle(x, 17.8, z, rng.uniform(0.95, 1.12), rng.uniform(4.0, 5.4), int(rng.integers(3))))
    ins += [inner(keg(2.9, 3.0).translate((q, 0, PH + 3.1)), "back", inn) for q in (-28.6, -22.4, -12.4)]
    ins += [inner(U([horned_mask(0.9).translate((-20.4, 0, PH + 32.4))] + [glaive(17.0, s * 62.0, s).translate((-20.4 - s * 7.6, 0, PH + 28.4)) for s in (-1, 1)]), "back", inn)]
    for x in (-27.0, -19.6, -12.2):                    # stools
        ins += [lathe([(0, -0.3), (1.6, -0.3), (1.6, 0.4), (0.8, 1.2), (0.8, 4.4), (1.9, 5.4), (1.9, 6.2), (0, 6.2)], x, -0.4, PH, 22)]
    # ---- three booths: Large, back right; for Medium folk, front right; for imps, front left
    ins += [inner(booth(20.6, 9.4, 9.6, 27.0, 2, rng, 2.2).translate((21.4, 0, PH)), "back", inn), slab_table(17.0, 5.2, 14.0).translate((21.4, 5.4, PH))]
    ins += [mug(16.6, 5.4, PH + 13.95, 1.55, 30), skull(26.4, 5.6, PH + 13.9, 1.7, 20), lathe([(0, -0.1), (1.6, -0.1), (2.3, 0.6), (2.3, 1.0), (0, 1.0)], 21.6, 5.2, PH + 14, 24), bone((20.4, 4.6, PH + 15.4), (22.9, 5.8, PH + 15.5), 0.6)]
    bm = booth(12.6, 4.6, 5.8, 13.4, 1, rng)
    ins += [bm.translate((25.5, -0.6, PH)), bm.rotate((0, 0, 180)).translate((25.5, inn[2], PH)), slab_table(11.0, 4.2, 9.0).translate((25.5, -8.9, PH))]
    ins += [mug(22.4, -8.6, PH + 8.95, fdm_pick(0.95, 1.1), 90), mug(28.4, -9.4, PH + 8.95, fdm_pick(0.95, 1.1), -60), bottle(25.4, -8.8, PH + 9, 1.1, 4.8, 0)]
    ins += [inner(booth(7.6, 3.6, 3.8, 8.6, 0, rng, 1.4).translate((-14.0, 0, PH)), "left", inn), slab_table(4.6, 4.6, 6.0).translate((-24.6, -13.0, PH)), mug(-24.6, -13.2, PH + 5.95, 0.95, 120), imp(-30.0, -13.0, PH + 3.7, 90, 0, 0.85)]
    # ---- notice wall and the rest of the walls
    ins += [inner(notice_wall(rng).translate((-5.6, 0, PH + 10.4)), "left", inn)]
    ins += [inner(torch(PH + 24.0).translate((u, 0, 0)), f, inn) for f, u in (("right", 0.0), ("front", -11.4), ("front", 11.4), ("back", 7.6))]
    ins += [inner(soul_face(*q), f, inn) for f, q in (("back", (2.4, PH + 10.6, 0, 1.0, 4)), ("front", (20.4, PH + 25.0, 0, 0.9, 5)), ("left", (-15.0, PH + 16.0, 1, 0.8, -4)), ("right", (17.0, PH + 20.0, 0, 0.9, 4)), ("front", (-14.4, PH + 9.6, 1, 0.9, -4)), ("front", (13.8, PH + 13.4, 0, 0.9, 5)))]
    ins += [inner(keg(3.2, 3.4).translate((14.0, 0, PH + 3.2)), "front", inn)]
    ins += [inner(U([horned_mask(1.0).translate((21.4, 0, PH + 33.6))]), "back", inn), inner(shield(-25.6, PH + 26.6, 3, 3.4), "front", inn), inner(shield(0.0, PH + 33.6, 0, 2.6), "right", inn)]
    base = U([D(U(m + add), cut)] + ins) ^ lim
    # ---- roof: hip with a spined ridge, the bar's smokestack behind and a dormer on each long side
    rd = (-15.0, 15.0, yc - 2.4, yc + 2.4)
    roof, core = hip_cover(r, inn, ZW, 20.0, rd, rng, layers=6, ribs=((-24.0, -9.0, 9.0, 24.0), (yc,)))
    zr = ZW + 23.0
    x = [frustum((-15.4, 15.4, yc - 2.8, yc + 2.8), zr - 1.0, (-14.8, 14.8, yc - 1.2, yc + 1.2), zr + 1.2)]
    x += [horn([(q, yc, zr + 0.6), (q + 0.4, yc, zr + 0.6 + h * 0.5), (q - 0.3, yc, zr + 0.6 + h)], 1.15, TIP(), seg=12) for q, h in ((-10.0, 4.4), (-6.0, 6.4), (-2.0, 4.4), (2.0, 6.4), (6.0, 4.4), (10.0, 6.4))]
    x += [horn([(s * 13.4, yc, zr), (s * 17.4, yc, zr + 2.2), (s * 18.6, yc, zr + 6.4), (s * 16.4, yc, zr + 10.8)], 1.7, TIP(), rings=4, seg=14) for s in (-1, 1)]
    x += [forge_stack(-17.0, yc + 10.4, ZW + 7.0, ZW + 31.0, 3.6, rng=rng), steam(-17.0, yc + 10.4, ZW + 29.0, 15.0, rng)]
    for a in (0, 180):
        g = D(U([pointed_shape(0, ZW + 5.4, 7.4, 12.0, -19.6, -4.0, grow=1.4), hull([(q, y, z) for q in (-5.8, 5.8) for y, z in ((-20.1, ZW + 4.8), (-20.1, ZW + 6.2), (-8.0, ZW + 4.8), (-8.0, ZW + 6.2))])]), [pointed_shape(0, ZW + 6.3, 7.0, 10.8, -30, -18.2)])
        g = U([g, mug(0, 0, 0, 1.9, 0).translate((-0.7, -18.2, ZW + 6.2)) ^ box(-9, 9, -19.9, -10, 0, 200)] + [horn([(s * 4.6, -18.0, ZW + 11.4), (s * 7.4, -18.4, ZW + 12.6), (s * 6.4, -18.2, ZW + 17.4)], 1.2, TIP(), seg=12) for s in (-1, 1)])
        x.append(turn(g.translate((0, -1.2, 0)), 0, 0, a).translate((0, yc, 0)))
    roof = D(U([roof] + x), [core]) ^ (lim ^ box(-99, 99, -99, 99, ZW - 1.7, 200))
    return {"base": base, "roof": roof}


AROUND = (("from S", 0.0), ("from E", -90.0), ("from N", 180.0), ("from W", 90.0))        # interior sheets: every wall
for _f in (barracks, tavern):
    _f.open_view = (("roof",),)
    _f.open_el = 57.0
    _f.open_az = AROUND


HELL_LIFE = {
    "hell_barracks": ("Legion Barracks", (3, 2), barracks),
    "hell_tavern": ("Brimstone Tavern", (3, 2), tavern),
    "hell_bazaar": ("Fiends' Bazaar", (3, 2), bazaar),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_life.py",
#  "items": [
#   {"id": "village:hell_barracks", "name": "Legion Barracks", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_barracks.jpg", "function": "barracks",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_bazaar", "name": "Fiends' Bazaar", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_bazaar.jpg", "function": "bazaar",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_tavern", "name": "Brimstone Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_tavern.jpg", "function": "tavern",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
