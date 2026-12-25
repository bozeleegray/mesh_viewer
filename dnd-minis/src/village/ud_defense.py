"""Underdark Cavern City (#99), batch 5: Cavern Gatehouse (#111), Cavern Wall (#112), Watch Spire (#113).

The wall walk of every module lies at WALK; abutting ends carry half dog-bone sockets (vkit_join) that take one
separate clip. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3
from village.ud_deepworks import hull, rivet
from village.ud_kit import (PH, ball, bracket, cave_plate, crescent, crystal, crystals, fungi, glow_lamp, lathe, polar, rock, spider, spire,
                            toadstool, turn, web_panel)
from village.vkit import D, U, box, cyl, cyl_x, pointed_shape, rod
from village.vkit_join import dogbone_clip, dogbone_socket

WALK = 36.0            # wall-walk height of the gate and every wall module
HY = 12.5              # half depth of a module


def _flags(x0, x1, y0, y1, z, seed):
    """Cutters: joints of the flagged wall walk."""
    rng = np.random.default_rng(seed)
    g, d = fdm_pick(0.35, 0.5), 0.35
    ys = np.linspace(y0, y1, 4)
    out = [box(x0, x1, y - g / 2, y + g / 2, z - d, z + 1) for y in ys[1:-1]]
    for a, b in zip(ys[:-1], ys[1:]):
        x = x0 + rng.uniform(3, 6)
        while x < x1 - 2.5:
            out.append(box(x - g / 2, x + g / 2, a, b, z - d, z + 1))
            x += rng.uniform(5.5, 8.5)
    return U(out)


def _fused(xs, y, seed, z1, r=4.6, amp=0.8):
    """Row of fused stalagmites standing in a wall face: ops of fluted columns, their tips rising past z1 as merlons."""
    rng = np.random.default_rng(seed)
    out = []
    for i, x in enumerate(xs):
        h = z1 + rng.uniform(8.0, 11.5)
        rr = r * rng.uniform(0.88, 1.1)
        out.append(("add", spire(x, y, [(0, rr * 1.1), (4, rr), (z1 - 3, rr * 0.72), (z1 + 2.5, rr * 0.62), (h - 3, rr * 0.34), (h, 0.7)], seed + 11 * i, 7, amp), 1.4))
    return out


def _merlons(pts, seed):
    """Free-standing stalagmite tips (x, y, h) on the wall walk, set over the fused spires below."""
    return [rock([("add", spire(x, y, [(WALK - 1.0, 2.15), (WALK + 3, 1.95), (WALK + h - 2.5, 1.25), (WALK + h, 0.75)], seed + 7 * i, 6, 0.4), 0.0)], 0.25) for i, (x, y, h) in enumerate(pts)]


def _niche(u, z0, w, h, y_face, dep, motif=None, rng=None):
    """Pointed recess in a front (-Y) wall face with a stepped rim. Returns (solid, cutter, contents)."""
    fr = pointed_shape(u, z0, w, h, y_face - 0.9, y_face + dep + 1, grow=1.5)
    sill = hull([(u + s * q, y, z) for s in (-1, 1) for q, y, z in ((w / 2 + 1.9, y_face - 1.4, z0 - 1.6), (w / 2 + 1.9, y_face - 1.4, z0 + 0.05), (w / 2 + 1.9, y_face + 3, z0 + 0.05), (w / 2 + 1.2, y_face + 2, z0 - 3.8))])
    c = pointed_shape(u, z0, w, h, y_face - 9, y_face + dep)
    inn = []
    if motif == "web":
        inn = [web_panel(w, h, z0, y_face + dep - 0.7, y_face + dep + 0.5, u=u, spokes=9, rings=3)]
    elif motif == "spider":
        inn = [spider(w * 0.36, y_face + dep - 1.0, y_face + dep + 0.3).translate((u, 0, z0 + h * 0.48))]
    elif motif == "crystal":
        inn = [crystals(u, y_face + dep * 0.55, z0, 5, h * 0.55, rng, 1.1, 1.8)]
    elif motif == "crescent":
        inn = [crescent(w * 0.32, y_face + dep - 1.0, y_face + dep + 0.3).translate((u, 0, z0 + h * 0.5))]
    return U([fr, sill]), c, inn


def _clip(x, y=0.0):
    return dogbone_clip(x=x, y=y, z=WALK + 0.01)      # shown lying on the walk


# ------------------------------------------------------------------ wall modules
def cavern_wall(seed=112):
    """Cavern Wall, straight module (#112), 2x1. Pieces: wall, clip. Walk 21.5 mm wide."""
    rng = np.random.default_rng(seed)
    n = Noise3(3.0, seed)
    disp = lambda X, Y, Z: 0.6 * n(X, Y, Z * 0.5)
    ops = _fused(np.linspace(-21.4, 21.4, 6), -8.4, seed, WALK, 4.4)
    ops += [("add", Displace(Box((0, 2.6, WALK / 2), (26, 9.4, WALK / 2 + 1), 0.5), disp, 0.7), 1.6)]
    ops += [("add", spire(x, 9.6, [(0, r * 1.5), (h * 0.3, r), (h, 0.7)], seed + 90 + i, 6, 0.6), 1.2) for i, (x, h, r) in enumerate([(-22.5, 20, 2.6), (22.8, 24, 2.7), (-0.4, 27, 2.6)])]
    plate = cave_plate(2, 1, seed, ops=ops)
    lim = box(-25.2, 25.2, -HY, HY, 0, 200)
    body = plate ^ lim
    fr, cu, inn = [], [], []
    for u, m in ((-11.4, "web"), (11.4, "crystal")):                        # casemates at the back
        f, c, i = _niche(u, PH + 1.2, 13.0, 25.0, -HY + 1.0, 9.0, m, rng)
        fr.append(turn(f, 0, 0, 180))
        cu.append(turn(c, 0, 0, 180))
        inn += [turn(q, 0, 0, 180) for q in i]
    for u, m in ((-12.8, "spider"), (4.3, "crescent"), ):       # shallow carved niches between the front spires
        f, c, i = _niche(u, 11.0, 4.6, 15.0, -10.8, 2.6, m, rng)
        fr.append(f)
        cu.append(c)
        inn += i
    deck = box(-60, 60, -60, 60, WALK, 100)
    m = D(U([body] + fr), [deck, _flags(-25.2, 25.2, -9.0, HY, WALK, seed)] + cu)
    m = D(m, [dogbone_socket((25.4, 1.6, 0), WALK), dogbone_socket((-25.4, 1.6, 180), WALK)])
    curb = [hull([(x, y, z) for x in (-25.2, 25.2) for y, z in ((-10.6, WALK - 0.3), (-8.9, WALK - 0.3), (-10.6, WALK + 3.2), (-9.4, WALK + 3.2))])]
    grow = [bracket(-4.4, -11.6, 17.5, 2.0, 0), bracket(-3.6, -11.4, 13.4, 1.6, 0), bracket(12.9, -11.7, 21.5, 2.0, 0), bracket(13.6, -11.6, 17.0, 1.7, 0), bracket(12.4, -11.8, 12.8, 1.5, 0), crystals(22.0, -10.4, PH, 4, 7, rng, 1.0, 1.7), toadstool(0.6, 11.0, PH, 3.4, 1.9)]
    curb += _merlons([(x, -10.0, 8.0 + rng.uniform(0, 4.5)) for x in np.linspace(-21.4, 21.4, 6)], seed)
    wall = U([m] + curb + inn + grow) ^ lim
    return {"wall": wall, "clip": _clip(0.0, 1.6)}


def cavern_corner(seed=212):
    """Cavern Wall, corner module (#112), 1x1. Pieces: corner, clip. Ends at +X and at the back (+Y)."""
    rng = np.random.default_rng(seed)
    n = Noise3(3.0, seed)
    disp = lambda X, Y, Z: 0.6 * n(X, Y, Z * 0.5)
    ops = _fused((-2.6, 6.0), -8.4, seed, WALK, 4.3) + [("add", spire(-8.6, y, [(0, 4.8), (4, 4.3), (WALK - 3, 3.2), (WALK + 2.5, 2.7), (WALK + h - 3, 1.5), (WALK + h, 0.7)], seed + 5 + i, 7, 0.8), 1.4) for i, (y, h) in enumerate([(-8.6, 15.0), (0.2, 9.0), (8.4, 10.5)])]
    ops += [("add", Displace(Box((2.6, 2.6, WALK / 2), (10.4, 10.4, WALK / 2 + 1), 0.5), disp, 0.7), 1.6)]
    body = cave_plate(1, 1, seed, ops=ops)
    fr, cu, inn = [], [], []
    for a, u, m in ((0, 1.8, "spider"), (-90, -4.2, "crescent")):
        f, c, i = _niche(u, 11.0, 4.2, 15.0, -10.8, 2.6, m, rng)
        fr.append(turn(f, 0, 0, a))
        cu.append(turn(c, 0, 0, a))
        inn += [turn(q, 0, 0, a) for q in i]
    deck = box(-60, 60, -60, 60, WALK, 100)
    m = D(U([body] + fr), [deck, _flags(-9.0, HY, -9.0, HY, WALK, seed)] + cu + [dogbone_socket((12.7, 1.6, 0), WALK), dogbone_socket((-1.6 + 3.2, 12.7, 90), WALK)])
    curb = [hull([(x, y, z) for x in (-10.6, HY) for y, z in ((-10.6, WALK - 0.3), (-8.9, WALK - 0.3), (-10.6, WALK + 3.2), (-9.4, WALK + 3.2))]), hull([(x, y, z) for y in (-10.6, HY) for x, z in ((-10.6, WALK - 0.3), (-8.9, WALK - 0.3), (-10.6, WALK + 3.2), (-9.4, WALK + 3.2))])]
    grow = [bracket(-11.4, 5.0, 14.0, 1.8, -90), crystals(9.4, -10.6, PH, 4, 6, rng, 0.9, 1.4)]
    curb += _merlons([(-9.9, -9.9, 14.5), (-1.6, -10.0, 9.0), (7.0, -10.0, 10.5), (-10.0, -0.6, 9.6), (-10.0, 7.8, 11.0)], seed)
    return {"corner": U([m] + curb + inn + grow) ^ box(-HY, HY, -HY, HY, 0, 200), "clip": _clip(3.0, 3.0)}


# ------------------------------------------------------------------ Cavern Gate
def guard_face(u, y, z, seed):
    """Carved guardian: a stern helmed face about 17 mm wide and 27 mm tall, relief about 4 mm, on the plane y."""
    e = lambda c, r: ("add", Ellipsoid((u + c[0], y + c[1], z + c[2]), r), 0.8)
    k = lambda a, b, ra, rb, kk=0.6: ("add", Cone((u + a[0], y + a[1], z + a[2]), (u + b[0], y + b[1], z + b[2]), ra, rb), kk)
    ops = [e((0, 0.6, 14.5), (6.4, 3.6, 9.0))]
    for s in (-1, 1):
        ops += [k((s * 6.2, -1.6, 19.4), (s * 1.0, -3.4, 17.4), 1.1, 1.2), e((s * 3.9, -1.9, 13.2), (2.2, 1.7, 1.7)), k((s * 1.4, -2.9, 9.7), (s * 4.2, -2.0, 8.0), 0.8, 0.6, 0.4)]
        ops += [k((s * 4.6, -0.8, 8.0), (s * 3.4, -2.0, -0.4), 1.7, 0.9), k((s * 1.8, -1.6, 7.0), (s * 1.3, -2.8, -2.2), 1.6, 0.9)]   # beard locks
    ops += [k((0, -3.4, 17.6), (0, -4.6, 12.0), 0.9, 1.5), k((-1.7, -2.9, 7.6), (1.7, -2.9, 7.6), 0.7, 0.7, 0.4)]
    m = rock(ops, 0.25)
    cut = [hull([(u + s * a, y + b, z + c) for b in (-6, -1.5) for a, c in ((1.5, 15.2), (4.9, 16.6), (3.4, 17.3), (3.2, 14.9))]) for s in (-1, 1)]
    cut += [hull([(u + a, y + b, z + c) for b in (-6, -2.3) for a, c in ((-2.4, 9.0), (2.4, 9.0), (-1.6, 8.4), (1.6, 8.4), (0, 9.5))])]
    m = D(m, cut) + U([ball(u + s * 3.2, y - 1.3, z + 16.0, 0.95, seg=14) for s in (-1, 1)])
    # helmet: riveted brow band, domed crown with a pointed ridge, cheek guards
    band = hull([(u + s * a, y + b, z + c) for s in (-1, 1) for a, b in ((8.4, 1.5), (8.0, -1.4), (4.6, -3.4)) for c in (19.6, 22.6)])
    crown = hull([(u + s * a, y + b, z + c) for s in (-1, 1) for a, b, c in ((8.0, 1.5, 22.5), (7.6, -1.0, 22.5), (4.4, -2.9, 22.5), (5.6, 1.5, 26.8), (3.0, -1.4, 26.6))])
    ridge = hull([(u + s * a, y + b, z + c) for s in (-1, 1) for a, b, c in ((0.9, -4.4, 18.6), (0.9, 1.0, 18.6), (0.9, -4.2, 23.4), (0.7, -1.6, 28.6), (0.7, 1.5, 28.6))])
    cheek = [hull([(u + s * a, y + b, z + c) for a, b, c in ((8.4, 1.5, 19.7), (6.2, 1.5, 19.7), (8.2, -1.4, 19.7), (6.0, -2.2, 19.7), (7.8, 1.5, 9.6), (5.8, 1.5, 7.6), (7.4, -1.2, 9.6), (5.6, -1.7, 7.6))]) for s in (-1, 1)]
    riv = [ball(u + s * a, y - b, z + 21.1, 0.75, seg=12) for s in (-1, 1) for a, b in ((2.6, 3.4), (5.4, 2.8), (7.6, 1.7))]
    return U([m, band, crown, ridge] + cheek + riv)


def cavern_gate(seed=111):
    """Cavern Gatehouse (#111), 3x1. Pieces: gate, portcullis, clip."""
    rng = np.random.default_rng(seed)
    n = Noise3(3.4, seed)
    disp = lambda X, Y, Z: 0.7 * n(X, Y, Z * 0.5)
    W, HP, ZT = 14.0, 31.5, 41.0                                     # passage width and height, gate deck
    ops = [("add", Displace(Box((s * 24.0, 1.6, WALK / 2), (15.4, 9.6, WALK / 2 + 1), 0.8), disp, 0.8), 1.6) for s in (-1, 1)]
    ops += [("add", Displace(Box((0, 1.6, ZT / 2), (14.2, 9.6, ZT / 2 + 1), 0.8), disp, 0.5), 1.6)]
    prof = lambda r, h: [(0, r * 1.25), (5, r), (h * 0.6, r * 0.66), (h - 6, r * 0.38), (h, 0.7)]
    ops += [("add", spire(x, y, prof(r, h), seed + 7 * i, 7, 0.7), 1.3) for i, (x, y, r, h) in enumerate([(35.0, -9.4, 3.2, 47), (-35.0, -9.4, 3.2, 45), (12.4, -10.0, 2.6, 52), (-12.4, -10.0, 2.6, 54), (30.6, 10.4, 2.4, 26), (-32.0, 10.2, 2.6, 30), (15.4, 10.6, 2.2, 20)])]
    plate = cave_plate(3, 1, seed, flat=[(-7, 7, -13, 13)], ops=ops)
    lim = box(-37.9, 37.9, -HY, HY, 0, 200)
    body = plate ^ lim
    yf = -9.0
    # corbelled parapet over the faces and the arch
    par = []
    for a, b, z in ((-37.9, -14.6, WALK), (14.6, 37.9, WALK), (-14.6, 14.6, ZT)):
        par.append(hull([(x, y, q) for x in (a, b) for y, q in ((yf + 1, z - 5.0), (yf - 0.1, z - 5.0), (yf - 3.2, z - 1.8), (yf - 3.2, z + 1.0), (yf + 1, z + 1.0))]))
        par.append(box(a, b, yf - 3.2, yf - 0.6, z + 0.9, z + 4.2))
        k = max(2, int(round((b - a) / 7.6)))
        p = (b - a) / k
        for i in range(k):
            x = a + (i + 0.5) * p
            par.append(hull([(x + q, y, zz) for y, g in ((yf - 3.5, 0.55), (yf - 2.8, 1.0)) for q, zz in ((-1.7 * g, z + 1.6), (1.7 * g, z + 1.6), (0, z + 1.6 - 2.1 * g), (0, z + 1.6 + 2.1 * g))]))      # carved lozenges
            par.append(hull([(x + s * q, y, zz) for s in (-1, 1) for q, y, zz in ((p * 0.31, yf - 3.2, z + 4.1), (p * 0.31, yf - 0.6, z + 4.1), (p * 0.27, yf - 3.0, z + 6.6), (p * 0.27, yf - 0.8, z + 6.6), (0.6, yf - 2.4, z + 9.4), (0.6, yf - 1.4, z + 9.4))]))
    # arch surround front and back
    arch = [pointed_shape(0, PH, W, HP, y, 0, grow=g) for y, g in ((-HY, 1.4), (-HY + 1.0, 3.0))] + [pointed_shape(0, PH, W, HP, 0, y, grow=g) for y, g in ((HY, 1.4), (HY - 1.0, 3.0))]
    back, bcut, binn = [], [], []
    for u, m in ((-24.6, "web"), (24.6, "spider")):                  # guard niches at the back
        f, c, i = _niche(u, PH + 1.0, 11.0, 26.0, -HY + 1.6, 7.4, m, rng)
        back.append(turn(f, 0, 0, 180))
        bcut.append(turn(c, 0, 0, 180))
        binn += [turn(q, 0, 0, 180) for q in i]
        back_seat = hull([(u + s * 5.6, y, z) for s in (-1, 1) for y, z in ((-HY + 5.8, PH + 1), (-HY + 9.4, PH + 1), (-HY + 5.8, PH + 5.4), (-HY + 9.4, PH + 5.4))])
        binn.append(turn(back_seat, 0, 0, 180))
    decks = [box(-60, -14.6, -60, 60, WALK, 100), box(14.6, 60, -60, 60, WALK, 100), box(-14.61, 14.61, -60, 60, ZT, 100)]
    c = fdm_pick(0.35, 0.45)
    pw, pt = 17.6, 2.6                                               # portcullis width and thickness
    yp = -4.6
    slot = [box(-pw / 2 - c, pw / 2 + c, yp - pt / 2 - c, yp + pt / 2 + c, PH - 0.4, ZT + 1)]
    holes = [hull([(x + q * a, y + t * a, z) for q in (-1, 1) for t in (-1, 1) for a, z in ((1.2, PH + 20), (1.2, ZT - 1.5), (1.7, ZT + 0.1))]) for x, y in ((-5.4, 2.4), (0.0, 2.4), (5.4, 2.4), (-2.7, 7.4), (2.7, 7.4))]
    st = []
    for s in (-1, 1):                                                 # two steps up from the wall walk to the gate deck
        x0, x1 = sorted((s * 14.0, s * 19.4))
        st += [box(x0, x1, 2.4, HY - 0.6, WALK - 0.3, WALK + 1.7), box(*sorted((s * 14.0, s * 17.0)), 2.4, HY - 0.6, WALK - 0.3, WALK + 3.4)]
    gate = D(U([body] + arch + back), decks + bcut)
    par += _merlons([(34.6, -10.0, 11.5), (-34.6, -10.0, 9.5), (12.0, -10.0, 16.5), (-12.0, -10.0, 18.0)], seed)
    gate = D(U([gate] + par), [_flags(-37.9, -14.6, yf - 0.6, HY, WALK, 1), _flags(14.6, 37.9, yf - 0.6, HY, WALK, 2), _flags(-14.6, 14.6, yf - 0.6, HY, ZT, 3) - box(-9.4, 9.4, -3.4, 9.8, ZT - 2, ZT + 5)])
    # windlass frame behind the slot
    r = fdm_pick(1.0, 1.1)
    wl = []
    for s in (-1, 1):
        wl += [hull([(s * x, y, z) for x in (10.2, 12.4) for y, z in ((yp + 1.9, ZT - 0.5), (yp + 7.6, ZT - 0.5), (yp + 2.6, ZT + 9.0), (yp + 5.2, ZT + 9.0))]), ball(s * 12.5, yp + 3.9, ZT + 7.0, 0.9, seg=12)]
    wl += [cyl_x(yp + 3.9, ZT + 7.0, 1.5, -10.4, 10.4, config.seg(24))] + [cyl_x(yp + 3.9, ZT + 7.0, 2.3, q - 0.7, q + 0.7, config.seg(24)) for q in (-6.4, -3.6, 3.6, 6.4)]
    wl += [rod((s * 13.0 - s * 1.0, yp + 3.9, ZT + 7.0), (s * 14.0, yp + 3.9, ZT + 7.0), r, 14) for s in (-1, 1)] + [hull([(13.2 + a, yp + 3.9 + b, ZT + z) for a in (0, 1.3) for b, z in ((-0.8, 6.2), (0.8, 6.2), (-0.8, 10.6), (0.8, 10.6))]), rod((13.4, yp + 3.9, ZT + 10.2), (16.6, yp + 3.9, ZT + 10.2), 0.75, 12)]
    gate = D(gate, [pointed_shape(0, PH, W, HP, -30, 30)] + slot + holes)
    faces = [guard_face(s * 23.8, yf + 1.1, 5.4, seed + s) for s in (-1, 1)]
    keystone = [hull([(q, y, z) for y, dz in ((-HY, 0), (yf + 2, 0)) for q, z in ((-1.6, 32.6), (1.6, 32.6), (-2.6, 36.4), (2.6, 36.4))]) - pointed_shape(0, PH, W, HP, -30, 30)]
    grow = [crystals(-15.4, -10.6, PH, 4, 7, rng, 1.0, 1.5), toadstool(17.4, -10.1, PH, 5.2, 2.2), bracket(37.0, -2.0, 18, 2.0, 90), bracket(37.0, 1.6, 13.5, 1.6, 90), bracket(-36.8, 1.0, 21, 2.0, -90)]
    gate = D(U([gate] + st + wl + faces + binn + keystone + grow), [dogbone_socket((38.1, 1.6, 0), WALK), dogbone_socket((-38.1, 1.6, 180), WALK)]) ^ lim
    # portcullis: strapped grid with pointed feet, built in its slot, half raised
    up = 14.0
    b = fdm_pick(1.6, 1.8)
    z0, H = PH + up, 34.0
    pc = []
    for x in np.linspace(-pw / 2 + b / 2, pw / 2 - b / 2, 6):
        pc += [box(x - b / 2, x + b / 2, yp - pt / 2, yp + pt / 2, z0 + 2.6, z0 + H), hull([(x + s * q, yp + t * w, z) for s in (-1, 1) for t in (-1, 1) for q, w, z in ((b / 2, pt / 2, z0 + 2.61), (0.4, 0.5, z0))])]
    for z in np.linspace(z0 + 4.6, z0 + H - 1.0, 7):
        pc.append(box(-pw / 2, pw / 2, yp - pt / 2 + 0.6, yp + pt / 2 - 0.6, z - b / 2, z + b / 2))
        pc += [ball(x, yp + q * (pt / 2 - 0.6), z, 0.8, (1, 0.9, 1), 20) for x in np.linspace(-pw / 2 + b / 2, pw / 2 - b / 2, 6)[:-1] + (pw - b) / 10 for q in (-1, 1)]
    pc.append(box(-pw / 2, pw / 2, yp - pt / 2, yp + pt / 2, z0 + H - 1.8, z0 + H + 0.8))
    pc = U(pc) ^ box(-pw / 2, pw / 2, yp - pt / 2, yp + pt / 2, 0, 200)
    return {"gate": gate, "portcullis": pc, "clip": _clip(26.0, 1.6)}


# ------------------------------------------------------------------ Watch Stalactite
def watch_stalactite(seed=113):
    """Watch Spire (#113), 1x1. One piece: a slim spire with an exterior spiral stair to a landing door, a
    square platform with a clear 25 mm circle, corner stalagmites, and a crystal in an iron cradle."""
    rng = np.random.default_rng(seed)
    ZP = 74.0
    pf = [(0, 9.4), (4, 8.2), (30, 6.4), (50, 6.3), (60, 7.2)]
    R = lambda z: float(np.interp(z, *zip(*pf)))
    ops = [("add", spire(0, 0, pf, seed, 9, 0.6), 1.0), ("add", spire(-9.6, -9.8, [(0, 2.8), (4, 1.8), (12, 0.6)], seed + 3, 5, 0.4), 0.8), ("add", spire(10.0, 9.4, [(0, 3.0), (4, 2.0), (15, 0.6)], seed + 4, 5, 0.4), 0.8)]
    plate = cave_plate(1, 1, seed, ops=ops)
    b = HY
    ch = 2.4                                                          # clipped platform corners
    octo = lambda q, z, c: [(sx * (q - c * k), sy * (q - c * (1 - k)), z) for sx in (-1, 1) for sy in (-1, 1) for k in (0, 1)]
    head = [hull([(*polar(0, 0, 7.0, a), 58.0) for a in range(0, 360, 20)] + octo(b, ZP - 3.6, ch)), hull(octo(b, ZP - 3.61, ch) + octo(b, ZP, ch))]
    ribs = [turn(hull([(q, y, z) for q in (-0.9, 0.9) for y, z in ((-6.0, 54.0), (-7.4, 55.0), (-b - 0.0, ZP - 6.0), (-b - 0.0, ZP - 3.0), (-6.0, ZP - 3.0))]), 0, 0, a) for a in (0, 90, 180, 270)]
    fr, cu, inn = [], [], []
    # spiral stair: wedge steps growing out of the spire, undersides steeper than 45 degrees
    N, da, rise = 27, 15.0, 1.5
    a0 = -30.0
    step = []
    for k in range(N):
        a, z = a0 + da * k, PH + 1.4 + rise * k
        ri, ro = R(z) - 1.0, 11.9
        q = [polar(0, 0, ro, a - da * 0.62), polar(0, 0, ro, a + da * 0.62)]
        p = [polar(0, 0, ri, a - da * 0.8), polar(0, 0, ri, a + da * 0.8)]
        step.append(hull([(*c, w) for c in q for w in (z - 1.4, z)] + [(*c, w) for c in p for w in (max(0.5, z - 1.4 - (ro - ri) * 1.05), z)]))
    stair = U(step) ^ cyl(0, 0, 0, 12.4, 100, config.seg(96))
    al = a0 + da * (N - 1) + 14                                       # landing and door
    zl = PH + 1.4 + rise * (N - 1)
    land = hull([(*polar(0, 0, 11.9, al + d), w) for d in (-16, 0, 16, 28) for w in (zl - 1.5, zl)] + [(*polar(0, 0, 5.0, al + d), w) for d in (-24, 0, 36) for w in (zl - 9.0, zl)]) ^ cyl(0, 0, 0, 12.4, 100, config.seg(96))
    ad = al + 6
    dz = 13.0                                                         # small carved door into the inner shaft
    fr.append(turn(pointed_shape(0, zl - 0.3, 6.0, dz, -R(zl) - 1.0, -2, grow=1.4), 0, 0, ad))
    cu.append(turn(pointed_shape(0, zl, 6.0, dz, -20, -R(zl) + 1.4), 0, 0, ad))
    inn.append(turn(U([box(q - fdm_pick(0.35, 0.55), q + fdm_pick(0.35, 0.55), -R(zl) + 0.9, -R(zl) + 1.7, zl, zl + 9.0) for q in (-1.8, 0.0, 1.8)] + [ball(1.9, -R(zl) + 1.3, zl + 5.4, 0.75, seg=12)]), 0, 0, ad))
    # slit windows on every side, at two levels where the stair leaves room
    for a, z in ((0, 27), (90, 33), (180, 13), (-90, 19.5), (0, 48), (180, 48), (-90, 46.5)):
        if z > zl - 14 and abs((a - ad + 180) % 360 - 180) < 40:
            continue
        w, h = 1.9, 8.0 if z > 40 else 7.0
        fr.append(turn(pointed_shape(0, z, w, h, -R(z) - 1.1, -2, grow=fdm_pick(1.2, 1.5)), 0, 0, a))
        fr.append(turn(hull([(s * q, y, zz) for s in (-1, 1) for q, y, zz in ((2.7, -R(z) - 1.6, z - 1.2), (2.7, -R(z) - 1.6, z + 0.05), (2.7, -3, z + 0.05), (2.0, -R(z) + 0.8, z - 3.8))]), 0, 0, a))
        cu.append(turn(pointed_shape(0, z, w, h, -20, -R(z) + 2.2), 0, 0, a))
    m = D(U([plate] + head + ribs + [stair, land] + fr), cu)
    # platform: flagged floor, hatch, corner spires, cradle
    g = fdm_pick(0.35, 0.5)
    fl = [cyl(0, 0, ZP - 0.4, 9.0 + g / 2, 2, 64) - cyl(0, 0, ZP - 1, 9.0 - g / 2, 4, 64)] + [turn(box(-g / 2, g / 2, -30, -9.0, ZP - 0.4, ZP + 2), 0, 0, a) for a in range(15, 375, 30)]
    fl += [box(-3.4, 3.4, -3.4, 3.4, ZP - 0.4, ZP + 1) - box(-3.4 + g, 3.4 - g, -3.4 + g, 3.4 - g, ZP - 1, ZP + 2)] + [box(-2.9, 2.9, q - g / 2, q + g / 2, ZP - 0.4, ZP + 1) for q in (-1.1, 1.1)]
    m = D(m, fl)
    top = []
    for i, (sx, sy, h) in enumerate(((1, -1, 9.0), (-1, 1, 8.0), (1, 1, 10.0))):
        x, y = sx * 10.7, sy * 10.7
        top.append(rock([("add", spire(x, y, [(ZP - 0.5, 1.75), (ZP + 3, 1.35), (ZP + h, 0.6)], seed + 20 + i, 5, 0.3), 0.0)], 0.25))
    x, y = -9.8, -9.8
    rr = fdm_pick(0.6, 0.75)
    top += [lathe([(0, -0.5), (1.35, -0.5), (1.2, 1.0), (1.1, 6.0), (2.3, 7.6), (2.3, 8.8), (0, 8.8)], x, y, ZP, 24), crystal(x, y, ZP + 8.7, 1.6, 11.0), crystal(x + 0.5, y + 0.6, ZP + 8.6, 0.9, 5.6, 14, 130), crystal(x - 0.5, y - 0.6, ZP + 8.6, 0.8, 4.6, 14, 310)]
    lx, ly = x, y
    for a in (0, 90, 180, 270):
        p = [(*polar(lx, ly, q, a + 45), ZP + w) for q, w in ((1.6, 7.6), (2.15, 10.6), (1.95, 14.2))]
        top += [Manifold.batch_hull([ball(*p[i], rr * (1.15 - 0.1 * i), seg=12), ball(*p[i + 1], rr * (1.05 - 0.1 * i), seg=12)]) for i in (0, 1)]
    top.append(D(cyl(lx, ly, ZP + 10.0, 2.15 + rr, 1.3, 32), [cyl(lx, ly, ZP + 9, 2.15 - rr, 4, 32)]))
    grow = [crystals(10.2, -10.0, PH, 4, 6, rng, 0.9, 1.4), toadstool(-10.2, 9.8, PH, 2.8, 1.8), bracket(*polar(0, 0, R(24) + 0.3, 150), 26, 1.7, 150), bracket(*polar(0, 0, R(24) + 0.3, 142), 22.4, 1.4, 142)]
    lim = box(-12.6, 12.6, -12.6, 12.6, 0, ZP - 0.01) + box(-12.65, 12.65, -12.65, 12.65, ZP - 0.02, 200)
    return {"tower": U([m] + inn + top + grow) ^ lim}


UD_DEFENSE = {
    "ud_cavern_gate": ("Cavern Gatehouse", (3, 1), cavern_gate),
    "ud_cavern_wall": ("Cavern Wall, straight", (2, 1), cavern_wall),
    "ud_cavern_wall_corner": ("Cavern Wall, corner", (1, 1), cavern_corner),
    "ud_watch_stalactite": ("Watch Spire", (1, 1), watch_stalactite),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_defense.py",
#  "items": [
#   {"id": "village:ud_cavern_gate", "name": "Cavern Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/ud_cavern_gate.jpg", "function": "cavern_gate",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_cavern_wall", "name": "Cavern Wall, straight", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/ud_cavern_wall.jpg", "function": "cavern_wall",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_cavern_wall_corner", "name": "Cavern Wall, corner", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/ud_cavern_wall_corner.jpg", "function": "cavern_corner",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_watch_stalactite", "name": "Watch Spire", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/ud_watch_stalactite.jpg", "function": "watch_stalactite",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
