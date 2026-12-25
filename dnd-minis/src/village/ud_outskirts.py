"""Underdark Cavern City (#99), batch 7: Cave Lizard Stable (#117), Prison Pits (#118), Crystal Garden (#119).
Units mm, Z up, front = -Y."""
import math

import numpy as np

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3
from village.ud_crossings import cable
from village.ud_deepworks import hull
from village.ud_defense import _flags, _niche
from village.ud_kit import (PH, ball, basket, bracket, cave_plate, crescent, crystal, crystals, emblem, fungi, glow_lamp, lancet, lathe, polar, puffball,
                            rock, spider, spire, stool, toadstool, trumpet, turn, urn)
from village.ud_market import _skull, cask, heap, lump
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod


# ------------------------------------------------------------------ Cave Lizard Stable
def lizard(seed, L=30.0, s=1.0):
    """Cave gecko lying on the plane z=0, head to local +Y: splayed climbing toes, curling tail, dorsal ridge."""
    ops = []
    e = lambda c, r, k=1.0: ops.append(("add", Ellipsoid(tuple(q * s for q in c), tuple(q * s for q in r)), k * s))
    k = lambda a, b, ra, rb, kk=0.8: ops.append(("add", Cone(tuple(q * s for q in a), tuple(q * s for q in b), ra * s, rb * s), kk * s))
    e((0, 0, 1.4), (2.7, 6.2, 2.4), 0.0)
    e((0, 8.6, 1.6), (2.3, 3.2, 1.9), 1.6)
    k((0, 5.0, 1.4), (0, 8.0, 1.5), 1.9, 1.8)
    tail = [(0, -5.0, 1.2), (0.8, -8.6, 1.0), (2.8, -11.6, 0.9), (5.6, -13.0, 0.8), (7.8, -12.0, 0.7)]
    for i, (a, b) in enumerate(zip(tail[:-1], tail[1:])):
        k(a, b, 1.9 - 0.32 * i, 1.58 - 0.32 * i)
    for sx, y0, x1, y1, x2, y2 in ((1, 3.6, 5.2, 5.6, 6.2, 8.8), (-1, 3.4, -5.4, 2.6, -7.4, 5.2), (1, -3.6, 5.6, -3.0, 7.2, -6.2), (-1, -3.8, -5.2, -5.6, -6.8, -2.6)):
        k((sx * 1.8, y0, 1.2), (x1, y1, 1.2), 1.15, 0.95)
        k((x1, y1, 1.2), (x2, y2, 0.6), 0.95, 0.75)
        a0 = math.atan2(y2 - y1, x2 - x1)
        for d in (-0.75, 0.0, 0.75):
            k((x2, y2, 0.5), (x2 + 1.9 * math.cos(a0 + d), y2 + 1.9 * math.sin(a0 + d), 0.4), 0.6, 0.7, 0.3)
    m = rock(ops, 0.25)
    add = [ball(q * 1.7 * s, 9.4 * s, 2.7 * s, 0.75 * s, seg=14) for q in (-1, 1)]
    add += [hull([(q * 0.45 * s, y * s, z * s) for q in (-1, 1) for y, z in ((y0 - 0.9, h - 0.6), (y0 + 0.7, h - 0.6), (y0 - 0.5, h + 0.8), (y0 - 0.1, h + 0.8))]) for y0, h in ((5.6, 3.1), (3.4, 3.5), (1.2, 3.75), (-1.0, 3.75), (-3.2, 3.4))]
    return U([m] + add)


def saddle(x, y, z, ang=0.0):
    """Riding saddle over a beam that runs along local X at height z: seat, pommel horn, cantle, girth and stirrups."""
    ops = [("add", Ellipsoid((0, 0, 0.2), (3.0, 2.5, 1.5)), 0.0)]
    for s in (-1, 1):
        ops += [("add", Cone((0, s * 1.6, 0.4), (0, s * 2.3, -3.6), 1.6, 1.1), 0.8), ("add", Cone((-2.4, s * 0.9, 1.0), (-2.9, 0, 2.9), 0.8, 0.8), 0.6)]
    ops += [("add", Cone((2.3, 0, 0.9), (3.0, 0, 3.4), 0.9, 0.6), 0.6)]
    m = [rock(ops, 0.25)]
    r = fdm_pick(0.45, 0.6)
    for s in (-1, 1):
        m += [cable([(0.3, s * 2.3, -3.0), (0.3, s * 2.4, -4.6)], r), cable([(0.3, s * 2.4, -4.6), (-0.9, s * 2.4, -6.4), (1.5, s * 2.4, -6.4), (0.3, s * 2.4, -4.6)], r)]
    return turn(U(m).translate((0, 0, z)), x, y, ang)


def nest(x, y, z, rng, r=5.4):
    """Egg nest: ring of woven bone and root bundles round a clutch of ridged eggs."""
    m = [lathe([(0, -0.4), (r + 0.8, -0.4), (r + 1.3, 1.2), (r + 0.4, 2.6), (r - 1.3, 2.7), (r - 2.2, 1.2), (0, 0.9)], x, y, z, 36)]
    q = fdm_pick(0.6, 0.75)
    for k in range(13):
        a = 360 * k / 13
        m.append(cable([polar(x, y, r + 1.1, a) + (z + 0.9,), polar(x, y, r - 0.2, a + 24) + (z + 2.8,), polar(x, y, r - 1.2, a + 46) + (z + 1.8,)], q))
    for a, d, t in ((0, 1.9, 0), (120, 1.9, 10), (240, 1.9, -10), (0, 0.0, 0)):
        px, py = polar(x, y, d, a)
        h = 3.0 if d else 4.6
        m.append(lathe([(0, 0), (1.3, 0), (1.75, 1.3), (1.6, 2.8), (0.95, 4.0), (0.35, 4.5), (0, 4.5)], px, py, z + (0.5 if d else 1.6), 24))
        m += [cyl(px, py, z + (0.5 if d else 1.6) + 1.2, 1.95, fdm_pick(0.6, 1.0), 24)]
    return U(m)


def beast_pens(seed=117):
    """Cave Lizard Stable (#117), 3x2. Pieces: base, roof (a flat-bottomed slab that drops over pins on the walls)."""
    rng = np.random.default_rng(seed)
    n = Noise3(3.2, seed)
    disp = lambda X, Y, Z: 0.9 * n(X, Y, Z * 0.7)
    X0, YF, YB, ZT = 34.4, -2.0, 24.4, 36.0
    ops = [("add", Displace(Box((0, 21.0, ZT / 2), (35.0, 3.0, ZT / 2 + 1), 0.6), disp, 1.0), 1.0)]
    ops += [("add", Displace(Box((s * 34.2, 11.0, ZT / 2), (1.2, 12.6, ZT / 2 + 1), 0.4), disp, 0.9), 1.4) for s in (-1, 1)]
    ops += [("add", spire(x, y, [(0, r * 1.4), (h * 0.3, r), (h, 0.7)], seed + i, 6, 0.6), 1.2) for i, (x, y, h, r) in enumerate([(-36.0, 22.6, 24, 2.8), (36.0, 21.8, 20, 2.6), (-14.0, 23.6, 17, 2.4), (14.6, 23.8, 22, 2.6), (35.8, -22.4, 12, 2.2), (-35.6, -22.8, 14, 2.4), (-30.6, -23.4, 7, 1.6)])]
    plate = cave_plate(3, 2, seed, ops=ops, flat=[(-32, 32, 0, 18)], puddles=[(14.0, -19.6, 5.6, 3.0)])
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    m = [plate ^ (lim ^ box(-60, 60, -60, 60, 0, ZT))]
    t = fdm_pick(2.4, 2.4)
    bays = (-22.6, 0.0, 22.6)
    for x in (-11.3, 11.3):                                           # stall dividers with a scooped front
        m.append(hull([(x + s * t / 2, y, z) for s in (-1, 1) for y, z in ((YF, PH - 0.5), (19.0, PH - 0.5), (YF, 20.0), (10.0, ZT), (19.0, ZT))]))
    m.append(D(box(-X0 - 1.0, X0 + 1.0, YF - 1.3, YF + 1.3, PH - 0.5, ZT), [pointed_shape(x, PH, 17.4, 31.0, -30, 30) for x in bays]))
    m += [D(pointed_shape(x, PH, 17.4, 31.0, YF - 2.0, YF, grow=1.6), [pointed_shape(x, PH - 1, 17.4, 32.0, -30, 30), box(-60, 60, -60, 60, -5, PH - 0.4)]) for x in bays]
    for i, x in enumerate((-33.9, -11.3, 11.3, 33.9)):                # carved piers with stalagmite caps
        m.append(lathe([(0, -0.4), (2.7, -0.4), (2.4, 2.0), (1.8, 3.4), (1.7, 24.0), (2.5, 28.0), (2.7, ZT - PH - 1.2), (2.7, ZT - PH), (0, ZT - PH)], x, YF - 0.8, PH, 10))
        m.append(cyl(x, YF - 0.8, PH + 15.0, 2.2, 1.4, 10))
    # climbing holds: chamfered ledges and knobs up the back wall of every stall
    for b in bays:
        for k in range(11):
            u, z = b + rng.uniform(-7.2, 7.2), 5.5 + k * 2.6 + rng.uniform(-0.4, 0.4)
            w, d = rng.uniform(1.6, 2.6), rng.uniform(1.8, 2.8)
            m.append(hull([(u + s * w, 18.8, zz) for s in (-1, 1) for zz in (z - d * 1.15 - 0.8, z + 0.3)] + [(u + s * w * 0.7, 18.2 - d, zz) for s in (-1, 1) for zz in (z - 0.9, z)]))
    # half gates: left bay closed by a stone hurdle, right bay's hurdle stands open against the divider
    def hurdle(w):
        h = 11.0
        g = [box(-w / 2, w / 2, -0.7, 0.7, z, z + 1.6) for z in (0.0, 4.6, 9.2)] + [box(q - 0.8, q + 0.8, -0.8, 0.8, 0, h + 0.4) for q in np.linspace(-w / 2 + 0.8, w / 2 - 0.8, 5)]
        return U(g + [ball(q, -0.8, 10.0, 0.75, seg=12) for q in (-w / 2 + 0.8, w / 2 - 0.8)])
    m.append(hurdle(17.6).translate((-22.6, YF, PH - 0.1)))
    m.append(hurdle(14.0).rotate((0, 0, -96)).translate((31.8, -10.2, PH - 0.1)))
    # beasts, bedding, water
    m.append(lizard(1, s=0.86).rotate((90, 0, 0)).rotate((0, 0, 0)).translate((0.4, 18.2, 20.0)))
    m.append(lizard(2, s=0.92).rotate((0, 0, 160)).translate((22.4, 7.6, PH - 0.2)))
    m.append(lizard(3, s=0.8).rotate((90, 0, 0)).rotate((0, 0, 90)).translate((35.0, 10.0, 21.0)))
    m += [lump(b + rng.uniform(-6, 6), rng.uniform(2, 15), PH - 0.2, rng.uniform(0.8, 1.5), rng, 0.6) for b in (-22.6, -22.6, -22.6, 0, 0, 22.6)]
    m += [urn(-15.0, 14.8, PH - 0.1, 1.9, 4.6)]
    # yard: trough, nest, saddle rack, tack wall, casks and lamp
    tr = D(hull([(sx * (7.0 if z else 6.2), sy * (2.9 if z else 2.3), z) for sx in (-1, 1) for sy in (-1, 1) for z in (0, 5.4)]), [hull([(sx * (5.9 if z > 3 else 5.2), sy * (1.8 if z > 3 else 1.4), z) for sx in (-1, 1) for sy in (-1, 1) for z in (2.6, 5.5)])])
    tr = U([tr] + [heap(q, 0, 3.0, 1.7, rng, 5, 1.0) for q in (-3.4, 0.0, 3.4)] + [cyl_y(q, 2.8, 1.0, -3.2, 3.2, 14) ^ box(-9, 9, -3.2, 3.2, 0, 6) for q in (-5.0, 5.0)])
    m.append(tr.rotate((0, 0, 8)).translate((-5.4, -12.2, PH - 0.2)))
    m.append(nest(9.4, -10.6, PH - 0.1, rng))
    rx, ry, rz = -24.6, -13.6, 14.0
    m += [cyl_x(ry, rz, 1.0, rx - 9.4, rx + 9.4, 18)]
    for s in (-1, 1):
        m += [hull([(rx + s * 8.2 + a, ry + b, z) for a in (-0.9, 0.9) for b, z in ((-4.6, PH - 0.3), (-2.8, PH - 0.3), (-1.0, rz + 1.2), (1.0, rz + 1.2), (4.6, PH - 0.3), (2.8, PH - 0.3))]) - pointed_shape(ry, PH - 1, 4.4, 8.6, -60, 60).rotate((0, 0, 90))]
        m += [ball(rx + s * 9.4, ry, rz, 1.4, seg=16)]
    m += [saddle(rx - 4.2, ry, rz + 1.0), saddle(rx + 3.8, ry, rz + 1.0)]
    rr = fdm_pick(0.5, 0.65)                                          # bridles on the pier pegs
    for x in (-11.3, 11.3):
        m += [cyl_y(x, PH + 20.4, 0.75, YF - 4.6, YF - 1, 12), ball(x, YF - 4.6, PH + 20.4, 1.0, seg=14)]
        m += [cable([(x, YF - 3.3, PH + 20.0), (x + s * 1.9, YF - 3.0, PH + 15.6), (x + s * 1.3, YF - 2.9, PH + 10.8), (x, YF - 2.8, PH + 9.6)], rr) for s in (-1, 1)] + [cable([(x - 1.8, YF - 3.0, PH + 14.6), (x + 1.8, YF - 3.0, PH + 14.6)], rr)]
    m += [cask(26.0, -17.6, PH - 0.2, 2.6, 7.0), basket(31.2, -13.6 - 5.4, PH - 0.2, 2.4, 3.8), glow_lamp(18.6, -14.6, PH - 0.2, 12.0), fungi(-14.6, -21.6, PH, rng, 5, 0.75), crystals(33.4, -5.6, PH - 0.2, 5, 8, rng, 1.1), toadstool(3.8, -21.0, PH - 0.2, 3.6, 2.2), _skull(20.6, -20.8, PH - 0.2, 1.6, 20)]
    # back and west faces
    fr, cu, inn = [], [], []
    for u, mot in ((-25.0, "spider"), (0.0, "web"), (25.0, "crescent")):
        f, c, i = _niche(-u, 8.0, 7.0, 20.0, -24.0, 1.9, mot, rng)
        fr.append(turn(f, 0, 0, 180))
        cu.append(turn(c, 0, 0, 180))
        inn += [turn(q, 0, 0, 180) for q in i]
    f, c, i = _niche(-9.0, 8.0, 7.0, 20.0, -35.6, 1.0, "crescent", rng)
    fr.append(turn(f, 0, 0, -90))
    cu.append(turn(c, 0, 0, -90))
    inn += [turn(q, 0, 0, -90) for q in i]
    pins = [(x, y) for x in (-22.6, 22.6) for y in (21.0,)] + [(-11.3, 13.0), (11.3, 13.0)]
    hp = 2.6
    m += [box(x - 1.0, x + 1.0, y - 2.0, y + 2.0, ZT - 2, ZT + hp - 0.6) + hull([(x + s * a, y + q * b, z) for s in (-1, 1) for q in (-1, 1) for a, b, z in ((1.0, 2.0, ZT + hp - 0.61), (0.6, 1.6, ZT + hp))]) for x, y in pins]
    base = U([D(U(m + fr), cu)] + inn) ^ lim
    # ---- roof: three riveted stone slabs, joined by iron cover straps
    c = fdm_pick(0.3, 0.4)
    ya, yb = -6.2, 25.0
    rf = [box(-37.0, 37.0, ya, yb, ZT, ZT + 3.0)]
    for b, h in zip(bays, (6.4, 7.6, 6.8)):
        rf.append(hull([(b + s * w, y, z) for s in (-1, 1) for w, y0, y1, z in ((11.2, ya, yb, ZT + 2.9), (10.8, ya + 0.6, yb - 0.6, ZT + 4.2), (8.6, ya + 5.0, yb - 5.0, ZT + h)) for y in (y0, y1)]))
        z = ZT + h
        if b == 0.0:
            rf.append(spider(6.4, -0.8, 0.7).rotate((-90, 0, 0)).rotate((0, 0, 180)).translate((b, 9.4, z)))
        else:
            rf.append(D(cyl(b, 9.4, z - 0.4, 6.0, 1.2, 48), [cyl(b, 9.4, z + 0.2, 5.0, 2, 48)]))
            rf.append(crescent(3.8, -0.9, 0.6).rotate((-90, 0, 0)).rotate((0, 0, 180)).translate((b, 9.4, z)))
        for s in (-1, 1):                                             # rivets on the slab borders
            rf += [ball(b + s * 9.4, y, ZT + 4.2 + (h - 4.2) * 0.64, 0.95, seg=14) for y in np.linspace(ya + 7.0, yb - 7.0, 4)]
    for x in (-37.0 + 1.4, -11.3, 11.3, 37.0 - 1.4):
        rf.append(hull([(x + s * w, y, z) for s in (-1, 1) for w, y0, y1, z in ((1.6, ya - 0.5, yb, ZT), (1.6, ya - 0.5, yb, ZT + 5.0), (1.1, ya + 0.1, yb - 0.6, ZT + 5.7)) for y in (y0, y1)]))
        rf += [ball(x, y, ZT + 5.6, 0.95, (1, 1, 0.8), 14) for y in np.linspace(ya + 2.0, yb - 2.4, 6)]
        rf += [ball(x + q * 1.6, y, ZT + 1.9, 0.85, (0.7, 1, 1), 14) for q in ((-1,) if x < -30 else (1,) if x > 30 else ()) for y in np.linspace(ya + 2.0, yb - 2.4, 8)]
        rf += [ball(x, yb - 0.1, ZT + q, 0.75, seg=12) for q in (1.4, 3.6)]
    rf += [box(-37.0, 37.0, ya - 0.4, ya + 0.1, ZT + 0.0, ZT + 2.2)] + [ball(x, ya - 0.3, ZT + 1.3, 0.75, seg=12) for x in np.arange(-33.0, 34.0, 4.4)]
    rf += [ball(x, yb, ZT + 1.6, 0.75, seg=12) for x in np.arange(-33.0, 34.0, 4.4)]
    rf += [rock([("add", spire(x, y, [(ZT + 2.5, r * 1.3), (ZT + 5, r), (ZT + h, 0.6)], seed + int(x) + 50, 5, 0.4), 0.0)], 0.25) for x, y, h, r in ((-34.0, 21.4, 13, 2.2), (-30.8, 23.0, 9, 1.6), (33.6, 21.6, 15, 2.4), (30.0, 22.8, 9, 1.6), (34.4, -3.0, 9, 1.7))]
    rf += [crystals(-16.6, 20.6, ZT + 4.0, 5, 9, rng, 1.2), fungi(14.8, 20.2, ZT + 4.4, rng, 4, 0.75), puffball(-34.6, 3.0, ZT + 3.0, 1.6)]
    roof = D(U(rf), [box(x - 1.0 - c, x + 1.0 + c, y - 2.0 - c, y + 2.0 + c, ZT - 1, ZT + hp + 0.4) for x, y in pins]) ^ box(-37.9, 37.9, -25.2, 25.2, ZT, 200)
    return {"base": base, "roof": roof}


beast_pens.open_view = (("roof",),)


# ------------------------------------------------------------------ Prison Pits
def shackles(x, y, z, L=7.0, ang=0.0):
    """Pair of wall chains with open cuffs, hanging on a wall whose face is y (outward -Y at ang 0)."""
    t = fdm_pick(0.7, 0.8)
    m = [box(-2.6, 2.6, -0.8, 0.8, z - 0.9, z + 0.9), ball(-1.8, -0.8, z, 0.7, seg=12), ball(1.8, -0.8, z, 0.7, seg=12)]
    for s in (-1, 1):
        u = s * 1.5
        k = int(L / 1.6)
        for i in range(k):                                           # links lying on the wall, turned in turn
            zz = z - 1.4 - 1.6 * i
            m.append(ball(u + s * 0.12 * i, -0.35, zz, 1.0, ((0.62, 0.9, 1.05) if i % 2 else (0.95, 0.75, 1.0)), 12))
        zz = z - 1.6 - 1.6 * k
        cu = cyl_y(0, 0, 1.7, -t - 0.5, 0.6, 24) - cyl_y(0, 0, fdm_pick(0.95, 0.75), -9, 9, 20)
        m.append(cu.translate((u + s * 0.12 * k, 0, zz)))
    return turn(U(m), x, y, ang)


def ladder(x, y0, z0, y1, z1, w=6.0, n=7):
    """Ladder leaning from (y0, z0) up to (y1, z1)."""
    r = fdm_pick(0.7, 0.8)
    m = [rod((x + s * w / 2, y0, z0), (x + s * w / 2, y1, z1), r + 0.1, 14) for s in (-1, 1)]
    for i in range(n):
        f = (i + 0.7) / (n + 0.2)
        m.append(rod((x - w / 2, y0 + (y1 - y0) * f, z0 + (z1 - z0) * f), (x + w / 2, y0 + (y1 - y0) * f, z0 + (z1 - z0) * f), r, 12))
    return U(m)


def prison_pits(seed=118):
    """Prison Pits (#118), 2x2. Pieces: base, grate_left, grate_right. Cavern floor at ZF, cells cut down to PH."""
    rng = np.random.default_rng(seed)
    n = Noise3(3.0, seed)
    disp = lambda X, Y, Z: 0.7 * n(X, Y, Z * 0.7)
    ZF = 25.0
    ops = [("add", Displace(Box((0, 0, ZF / 2), (24.0, 24.0, ZF / 2 + 1), 0.6), disp, 0.8), 1.2)]
    ops += [("add", spire(x, y, [(0, r * 1.4), (h * 0.3, r), (h, 0.7)], seed + i, 6, 0.6), 1.2) for i, (x, y, h, r) in enumerate([(-23.4, 23.4, 48, 4.2), (23.6, -23.6, 33, 2.8), (-23.6, -23.6, 36, 3.0), (0.0, -24.0, 20, 2.4), (23.8, 4.0, 18, 2.4), (-23.8, 2.0, 15, 2.2)])]
    plate = cave_plate(2, 2, seed, ops=ops)
    lim = box(-25.2, 25.2, -25.2, 25.2, 0, 200)
    gx, gy = -14.2, 14.6                                              # guard post
    post = [("add", spire(gx, gy, [(ZF - 2, 9.8), (ZF + 6, 9.2), (ZF + 28, 8.2), (ZF + 38, 5.2), (ZF + 48, 1.8), (ZF + 53, 0.7)], seed + 30, 13, 0.7), 0.0)]
    m = plate ^ (lim ^ (box(-60, 60, -60, 60, 0, ZF) + cyl(-23.4, 23.4, 0, 4.0, 90) + cyl(23.6, -23.6, 0, 3.4, 90) + cyl(-23.6, -23.6, 0, 3.4, 90)))
    ps, pc = [], []
    ps.append(pointed_shape(gx, ZF - 0.3, 12.0, 31.0, 5.2, 14, grow=1.7))
    pc.append(pointed_shape(gx, ZF, 12.0, 31.0, -40, 21.0) ^ box(-60, 60, 4.0, 60, 0, 100))
    for a in (90, 180, -90):                                          # slit windows round the hut
        f, c0 = lancet(gx, gy, a, ZF + 11.0, 3.4, 13.0, 9.6, 4.0, bar=True, slope=0.04)
        ps.append(f)
        pc.append(c0)
    m = D(U([m, rock(post, 0.3)] + ps), pc)
    PX = 1.4
    pits = []
    c = fdm_pick(0.3, 0.4)
    RB = 2.6                                                          # rebate depth for the grates
    for s in (-1, 1):
        x0, x1 = sorted((s * PX, s * 21.6))
        pits.append(box(x0, x1, -21.0, 3.4, PH, 60) ^ box(-60, 60, -60, 60, 0, ZF + 1))
        pits.append(box(x0 - (0.7 if s < 0 else 0), x1 + (0.7 if s > 0 else 0), -22.2, 4.6, ZF - RB, ZF + 1))
    # steep stair from the ground at the back up to the floor
    N = 9
    st = [box(10.0, 22.0, 9.4 + 1.75 * k, 60, ZF - (k + 1) * (ZF - PH) / N if k < N - 1 else PH, 60) for k in range(N)]
    # barred cell windows through the front and side rock
    wn, wc, wb = [], [], []
    r = fdm_pick(0.75, 0.85)
    for a, us in ((0, (-15.8, -7.6, 7.6, 15.8)), (90, (-12.6, -4.6)), (-90, (4.6, 12.6))):
        for u in us:
            w, h, z = 4.6, 12.0, 8.0
            wn.append(turn(pointed_shape(u, z, w, h, -25.0, -22.0, grow=1.3), 0, 0, a))
            wn.append(turn(hull([(u + q * p, y, zz) for q in (-1, 1) for p, y, zz in ((w / 2 + 1.7, -25.2, z - 1.6), (w / 2 + 1.7, -25.2, z + 0.05), (w / 2 + 1.7, -22, z + 0.05), (w / 2 + 1.0, -22.6, z - 4.4))]), 0, 0, a))
            wc.append(turn(pointed_shape(u, z, w, h, -40, -20.0), 0, 0, a))
            wb.append(turn(U([cyl(u + q, -23.6, z - 0.4, r, h - 0.6, 14) for q in (-1.05, 1.05)] + [cyl_x(-23.6, z + 5.4, r, u - 2.8, u + 2.8, 14)]) ^ pointed_shape(u, z - 0.5, w, h + 0.5, -30, -20, grow=0.5), 0, 0, a))
    fl = [_flags(-24.0, -20.0 + 44.0, 5.6, 9.0, ZF, 2)]
    m = D(U([m] + wn), pits + st + wc + fl)
    x = []
    x += wb
    # cells: chains, cots of straw, bowls, bones
    for s in (-1, 1):
        x += [shackles(s * 6.4, 3.4, ZF - RB - 2.2, 6.6), shackles(s * 21.6 if s < 0 else 21.6, -9.0, ZF - RB - 2.6, 5.0, -90 if s < 0 else 90)]
    x += [shackles(-15.6, 3.4, ZF - RB - 2.2, 8.0), _skull(-6.0, -4.0, PH - 0.1, 1.8, 30), rod((-9.6, -5.6, PH + 0.5), (-13.0, -3.4, PH + 0.5), 0.75, 12), rod((-9.0, -3.4, PH + 0.5), (-12.4, -6.0, PH + 0.5), 0.75, 12)]
    x += [box(-20.8, -14.0, -20.4, -8.0, PH - 0.2, PH + 1.6)] + [lump(rng.uniform(-19.6, -15.2), rng.uniform(-19, -9.4), PH + 1.2, 1.3, rng, 0.6) for _ in range(6)]
    x += [box(3.0, 14.6, -20.6, -14.4, PH - 0.2, PH + 1.6)] + [lump(rng.uniform(4.2, 13.4), rng.uniform(-19.4, -15.6), PH + 1.2, 1.3, rng, 0.6) for _ in range(6)] + [lathe([(0, -0.1), (1.3, -0.1), (1.9, 1.5), (1.1, 1.5), (0.8, 1.0), (0, 1.0)], 5.0, -9.4, PH, 20), puffball(19.4, -18.6, PH, 1.7)]
    x.append(ladder(15.6, -3.4, PH, 2.7, ZF - RB - 0.6, 6.0, 7))
    # guard post: stool, key rack beside the door, lantern, emblem
    x += [stool(gx - 2.6, 17.6, ZF, 5.2, 2.0)]
    kr = [box(-5.7, 5.7, 0, 1.9, 9.4, 20.0) - box(-4.6, 4.6, -1, 0.6, 10.5, 19.2), box(-5.9, 5.9, -0.6, 1.7, 19.6, 21.0)]
    kr = [D(U(kr), [box(q - 0.3, q + 0.3, 1.2, 3, 9.0, 19.6) for q in (-2.7, 0.0, 2.7)])]
    kr += [hull([(q * 5.0 + a, b, z) for a in (-0.9, 0.9) for b, z in ((0.1, 0), (1.4, 0), (0.1, 20), (1.4, 20))]) for q in (-1, 1)]
    for u, L in ((-3.0, 5.0), (0.0, 5.8), (3.0, 4.6)):                # big keys on hooks: ring bow, shank, bit
        t0 = fdm_pick(0.45, 0.55)
        bow = cyl_y(u, 17.0, 1.35, -0.5, 0.8, 20) - cyl_y(u, 16.8, fdm_pick(0.55, 0.45), -2, 0.45, 14)
        kr += [bow, cyl_y(u, 18.2, 0.6, -1.0, 0.8, 12), box(u - t0, u + t0, -0.5, 0.8, 16.0 - L, 16.0), box(u - t0, u + 1.3, -0.5, 0.8, 16.0 - L, 17.2 - L), box(u - t0, u + 1.0, -0.5, 0.8, 18.0 - L, 19.0 - L)]
    x.append(U(kr).translate((1.0, 6.4, ZF - 0.1)))
    x += [emblem(3.0, 7.4, 11.0).translate((gx, 0, ZF + 36.6))]
    # winch crane with the chain hooked back to its post
    kx, ky = 12.4, 7.0
    H = 25.0
    x += [box(kx - 1.4, kx + 1.4, ky - 1.4, ky + 1.4, ZF - 0.3, ZF + H), hull([(kx + a * w, ky + b * w, z) for a in (-1, 1) for b in (-1, 1) for w, z in ((2.1, ZF - 0.2), (1.4, ZF + 3.4))]), lathe([(0, 0), (2.1, 0), (2.1, 0.9), (0, 3.2)], kx, ky, ZF + H - 0.1, 8)]
    tip = -9.0
    x += [box(kx - 1.0, kx + 1.0, tip - 1.4, ky, ZF + H - 4.4, ZF + H - 2.0), hull([(kx + a, y, z) for a in (-0.8, 0.8) for y, z in ((ky - 1.0, ZF + H - 15.8), (ky - 1.0, ZF + H - 13.0), (tip + 3.6, ZF + H - 4.3), (tip + 6.6, ZF + H - 4.3))])]
    x += [cyl_x(tip, ZF + H - 3.6, 2.2, kx - 1.5, kx + 1.5, 28), cyl_x(tip, ZF + H - 3.6, 0.9, kx - 2.2, kx + 2.2, 14)]
    a, b = (kx + 1.1, tip + 1.4, ZF + H - 5.0), (kx + 1.1, ky - 1.2, ZF + H - 19.4)
    k = 13
    x += [ball(*[p + (q - p) * i / k for p, q in zip(a, b)], 1.05, ((1.0, 0.8, 0.8) if i % 2 else (0.7, 1.0, 1.0)), 12) for i in range(k + 1)]
    x += [cable([(kx + 1.1, ky - 2.6, ZF + 6.2), (kx + 1.1, ky - 3.6, ZF + 4.6), (kx + 1.1, ky - 2.6, ZF + 3.2), (kx + 1.1, ky - 1.3, ZF + 3.8)], 0.8)]
    dz = ZF + 9.0
    x += [cyl_x(ky, dz, 2.2, kx - 4.6, kx - 1.2, 24)] + [cyl_x(ky, dz, 3.0, q - 0.6, q + 0.6, 24) for q in (kx - 4.4, kx - 1.9)] + [box(kx - 6.0, kx - 4.8, ky - 0.7, ky + 0.7, dz - 0.6, dz + 4.4), cyl_x(ky, dz + 3.8, 0.7, kx - 7.6, kx - 5.2, 12), hull([(kx - 1.0 - q, ky + b, zz) for b in (-1.0, 1.0) for q, zz in ((0.0, dz - 7.0), (0.4, dz - 7.0), (0.0, dz), (3.6, dz - 1.6), (3.6, dz))])]
    x += [glow_lamp(-0.6, 17.6, ZF - 0.1, 11.0), cask(5.6, 19.6, ZF - 0.1, 2.4, 6.4), fungi(-3.2, 21.0, ZF - 0.2, rng, 3, 0.95), crystals(-4.6, -24.2, PH - 0.2, 4, 6, rng, 0.9, 1.4), bracket(-24.4, 16.0, 13.0, 2.0, -90), bracket(-24.4, 18.6, 17.6, 1.7, -90), bracket(24.4, 15.0, 13.0, 2.0, 90), bracket(24.4, 11.6, 9.6, 1.7, 90), toadstool(3.4, 24.0, ZF - 0.2, 2.6, 1.6)]
    # back face between stair and spire: carved crescent niche
    f, c2, i2 = _niche(-(-7.0), 5.0, 7.0, 15.0, -24.0, 2.2, "web", rng)
    base = U([D(U([m, turn(f, 0, 0, 180)]), [turn(c2, 0, 0, 180)])] + [turn(q, 0, 0, 180) for q in i2] + x) ^ lim
    # ---- grates: flat iron lattices with a hinged hatch, lock and lifting ring
    out = {"base": base}
    for s, name in ((-1, "grate_left"), (1, "grate_right")):
        x0, x1 = sorted((s * PX, s * 22.3))
        x0, x1, y0, y1 = x0 + c, x1 - c, -22.2 + c, 4.6 - c
        z0, z1 = ZF - RB, ZF - 0.2
        w = 2.0
        fr = [box(x0, x1, y0, y1, z0, z1) - box(x0 + w, x1 - w, y0 + w, y1 - w, 0, 99)]
        bw = fdm_pick(1.4, 1.5)
        nx, ny = 5, 6
        fr += [box(q - bw / 2, q + bw / 2, y0 + 1, y1 - 1, z0, z1 - 0.3) for q in np.linspace(x0 + w / 2, x1 - w / 2, nx + 1)[1:-1]]
        fr += [box(x0 + 1, x1 - 1, q - bw / 2, q + bw / 2, z0, z1 - 0.9) for q in np.linspace(y0 + w / 2, y1 - w / 2, ny + 1)[1:-1]]
        fr += [ball(q, p, z1 - 0.2, 0.8, (1, 1, 0.8), 20) for q in np.linspace(x0 + w / 2, x1 - w / 2, nx + 1) for p in (y0 + w / 2, y1 - w / 2)]
        cx = (x0 + x1) / 2
        fr += [box(cx - 2.6, cx + 2.6, y0 + 2.4, y0 + 5.4, z0, z1 + 0.6), cyl(cx, y0 + 3.9, z1 + 0.5, 1.1, 0.8, 18) - box(cx - 0.35, cx + 0.35, y0 + 3.0, y0 + 4.8, z1 + 0.7, z1 + 3)]
        yr = y0 + 13.2
        fr += [cyl(cx, yr, z0, 3.4, z1 + 0.5 - z0, 32) - cyl(cx, yr, 0, 3.4 - fdm_pick(1.1, 1.3), 99, 32)]
        fr += [box(q - 1.6, q + 1.6, y1 - 1.6 - 1.6, y1 - 0.2, z0, z1 + 0.7) for q in (cx - 5.6, cx + 5.6)]
        out[name] = U(fr)
    return out


prison_pits.open_view = (("grate_left", "grate_right"),)


# ------------------------------------------------------------------ Crystal Garden
def bench(x, y, z, ang, w=14.0):
    """High-backed stone bench facing local -Y: pointed blind arches in the back, scroll ends."""
    b = [box(-w / 2, w / 2, -2.6, 2.2, 5.4, 7.4)]
    b += [hull([(s * (w / 2 - 1.0) + a, y0, zz) for a in (-1.1, 1.1) for y0, zz in ((-2.0, -0.3), (2.6, -0.3), (-2.6, 5.5), (2.6, 5.5))]) for s in (-1, 1)] + [box(-1.0, 1.0, -1.4, 2.2, -0.3, 5.5)]
    bk = box(-w / 2, w / 2, 1.6, 4.0, -0.3, 13.0) + hull([(q, y0, zz) for y0 in (1.6, 4.0) for q, zz in ((-w / 2, 12.9), (w / 2, 12.9), (-w * 0.28, 14.6), (w * 0.28, 14.6), (0, 17.2))])
    cu = [pointed_shape(q, 7.4 + 0.7, 3.0, 5.0, -5, 1.6 + 0.6) for q in (-4.4, 0.0, 4.4)] + [pointed_shape(q, 2.0, 3.0, 8.0, 3.4, 9) for q in (-4.4, 0.0, 4.4)]
    b.append(D(bk, cu))
    b += [cyl_y(s * (w / 2 - 0.6), 9.6, 1.5, -2.6, 2.4, 20) for s in (-1, 1)] + [box(s * (w / 2 - 0.6) - 0.9, s * (w / 2 - 0.6) + 0.9, -2.2, 2.4, 7.0, 9.6) for s in (-1, 1)]
    b += [ball(0, 2.8, 17.0, 1.3, seg=16)]
    return turn(U(b).translate((0, 0, z)), x, y, ang)


def crystal_garden(seed=119):
    """Crystal Garden (#119), 2x2. One piece of solid scenery; the main crystal is about 58 mm tall."""
    rng = np.random.default_rng(seed)
    n = Noise3(2.6, seed)
    disp = lambda X, Y, Z: 0.6 * n(X, Y, Z)
    ops = [("add", Displace(Ellipsoid((0, 0, 1.0), (9.4, 9.0, 6.4)), disp, 0.6), 0.8), ("add", Displace(Ellipsoid((3.0, 2.0, 5.0), (5.4, 5.0, 4.4)), disp, 0.6), 1.6)]
    ops += [("add", spire(x, y, [(0, r * 1.5), (h * 0.3, r), (h, 0.7)], seed + i, 6, 0.5), 1.0) for i, (x, y, h, r) in enumerate([(-23.4, 23.2, 24, 3.0), (-19.0, 23.8, 13, 2.0), (-23.8, 18.6, 11, 1.8), (23.6, -23.4, 15, 2.4), (19.8, -24.0, 7, 1.6)])]
    r0, r1 = 11.0, 19.6
    plate = cave_plate(2, 2, seed, ops=ops)
    lim = box(-25.2, 25.2, -25.2, 25.2, 0, 200)
    zf = PH + 1.5
    ring = cyl(0, 0, 0.5, r1, zf - 0.5, config.seg(128)) - cyl(0, 0, 0, r0, 9, 96)
    curb = lathe([(r1 - 0.6, 0.5), (r1 + 0.9, 0.5), (r1 + 0.9, zf + 0.3), (r1 + 0.4, zf + 0.8), (r1 - 0.6, zf + 0.8)], seg=config.seg(128)) + lathe([(r0 - 1.2, 0.5), (r0 + 0.5, 0.5), (r0 + 0.5, zf + 0.8), (r0 - 0.7, zf + 0.8), (r0 - 1.2, zf + 0.3)], seg=96)
    g = fdm_pick(0.5, 0.7)
    N = 12
    joints = [turn(box(-g / 2, g / 2, -r1 - 2, -r0 + 1, zf - 0.6, zf + 3), 0, 0, 360 * (k + 0.5) / N) for k in range(N)]
    m = D(U([plate, ring, curb]), joints)
    carve = []
    rm = (r0 + r1) / 2 + 0.1
    t = fdm_pick(0.55, 0.75)
    for k in range(N):                                                # one sign per flagstone, cut 0.5 mm deep
        a = 360 * k / N
        if k % 4 == 0:
            q = crescent(2.5, -0.5, 1.0)
        elif k % 4 == 1:                                              # eight-legged star
            q = U([box(-t / 2, t / 2, -0.5, 1.0, -2.7, 2.7).rotate((0, d, 0)) for d in (0, 45, 90, 135)] + [cyl_y(0, 0, 1.2, -0.5, 1.0, 16)])
        elif k % 4 == 2:                                              # nested lozenge
            lz = lambda p: hull([(p * u, y, p * 1.4 * w) for y in (-0.5, 1.0) for u, w in ((1, 0), (-1, 0), (0, 1), (0, -1))])
            q = (lz(2.0 + t) - lz(2.0 - 0.1).scale((1, 3, 1))) + lz(0.8)
        else:                                                         # ripple rings
            q = U([cyl_y(0, 0, p, -0.5, 1.0, 32) - cyl_y(0, 0, p - t, -3, 3, 32) for p in (2.6,)] + [cyl_y(0, 0, 0.9, -0.5, 1.0, 16)])
        carve.append(turn(q.rotate((90, 0, 0)).translate((0, -rm, zf)), 0, 0, a))
    m = D(m, carve)
    x = []
    # the giant crystal and its court
    x += [crystal(0.6, 0.6, 3.0, 5.6, 55.0, 3, 200), crystal(-3.6, 1.6, 2.6, 3.3, 36.0, 14, 285), crystal(4.6, -1.6, 2.6, 3.4, 32.0, 17, 65), crystal(1.4, 5.0, 3.0, 2.9, 29.0, 16, 170), crystal(-1.6, -4.6, 2.2, 2.6, 24.0, 19, -25), crystal(5.0, 3.6, 3.0, 2.2, 21.0, 25, 120), crystal(-5.2, -2.4, 2.0, 2.0, 16.0, 27, -70), crystal(3.0, -5.6, 1.6, 1.7, 12.0, 27, 25), crystal(-4.4, 5.4, 2.0, 1.8, 14.0, 27, 222), crystal(-6.6, 1.6, 1.6, 1.4, 9.0, 32, 280)]
    d = 23.0 / math.sqrt(2)
    x += [bench(-d - 0.2, -d - 0.2, PH - 0.1, 135.0), bench(d + 0.2, d + 0.2, PH - 0.1, -45.0)]
    x += [crystals(-15.6, 21.8, PH - 0.1, 5, 12, rng, 1.4), crystals(-22.2, 9.0, PH - 0.1, 5, 9, rng, 1.2, 2.0), crystals(22.2, -11.4, PH - 0.1, 6, 13, rng, 1.5), crystals(11.4, -22.4, PH - 0.1, 5, 8, rng, 1.2, 2.0), crystals(3.0, 23.0, PH - 0.1, 4, 7, rng, 1.1, 1.8)]
    x += [toadstool(17.8, -18.4, PH - 0.1, 11.0, 4.6, 1.5, rng, 40), toadstool(21.8, -17.6, PH - 0.1, 5.0, 2.4), puffball(14.6, -20.8, PH - 0.2, 1.7), toadstool(-18.6, 17.4, PH - 0.1, 13.0, 5.0, 1.6, rng, 40), toadstool(-22.0, 14.0, PH - 0.1, 5.4, 2.6), puffball(-14.4, 17.0, PH - 0.2, 1.6), trumpet(-1.6, 23.0, PH - 0.1, 5.0, 2.0), trumpet(0.6, -23.2, PH - 0.1, 4.6, 1.9), fungi(-3.6, -23.0, PH - 0.1, rng, 3, 0.9, 2.8), fungi(23.0, 2.0, PH - 0.1, rng, 3, 0.9, 2.6), puffball(-23.0, 0.6, PH - 0.2, 1.5), toadstool(-23.0, -2.8, PH - 0.1, 3.6, 1.8)]
    return {"garden": U([m] + x) ^ lim}


UD_OUTSKIRTS = {
    "ud_beast_pens": ("Cave Lizard Stable", (3, 2), beast_pens),
    "ud_prison_pits": ("Prison Pits", (2, 2), prison_pits),
    "ud_crystal_garden": ("Crystal Garden", (2, 2), crystal_garden),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_outskirts.py",
#  "items": [
#   {"id": "village:ud_beast_pens", "name": "Cave Lizard Stable", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_beast_pens.jpg", "function": "beast_pens",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_crystal_garden", "name": "Crystal Garden", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_crystal_garden.jpg", "function": "crystal_garden",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_prison_pits", "name": "Prison Pits", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_prison_pits.jpg", "function": "prison_pits",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
