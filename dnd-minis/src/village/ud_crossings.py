"""Underdark Cavern City (#99), batch 6: Chasm Web Bridge (#114), Natural Stone Span (#115), Underground Lake Dock (#116).

Both bridges meet the cavern walls and each other: end joints at the wall-walk height WALK with the same dog-bone
sockets as batch 5. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Displace, Func, Noise3
from village.ud_defense import WALK, _flags, _niche
from village.ud_deepworks import _chain, hull
from village.ud_kit import (PH, ball, basket, bracket, cave_plate, crystals, fungi, glow_lamp, lathe, polar, rock, spire, toadstool, trumpet,
                            turn, urn)
from village.ud_market import _skull, cask, cocoon
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod
from village.vkit_fit import make_room
from village.vkit_join import dogbone_clip, dogbone_socket

HY = 12.5


def cable(pts, r, seg=12):
    """Silk cable through a list of points."""
    b = [ball(*p, r, seg=seg) for p in pts]
    return U([Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])])


# ------------------------------------------------------------------ Web Bridge
def _half_orb(xc, y, z, R, r, tilt=0.0):
    """Half orb web standing in the plane y: five spokes from a hub on the deck edge and two sagging cross strands."""
    A = [math.radians(a) for a in (14, 48, 90, 132, 166)]
    p = lambda q, a: (xc + q * math.cos(a), y, z + q * math.sin(a))
    out = [cable([p(0, 0), p(R * (1.0 if 40 < math.degrees(a) < 140 else 0.86), a)], r) for a in A]
    for q in (0.42, 0.78):
        for a, b in zip(A[:-1], A[1:]):
            out.append(cable([p(R * q, a), p(R * q * 0.86, (a + b) / 2), p(R * q, b)], r))
    return U(out)


@make_room(("abutments", "deck"))
def web_bridge(seed=114):
    """Web Bridge (#114), 3x1. Pieces: abutments, deck, clip."""
    rng = np.random.default_rng(seed)
    n = Noise3(3.2, seed)
    disp = lambda X, Y, Z: 0.7 * n(X, Y, Z * 0.5)
    ops = []
    for s in (-1, 1):
        ops += [("add", Displace(Box((s * 32.6, 0, WALK / 2), (6.6, 10.8, WALK / 2 + 1), 0.8), disp, 0.8), 1.6),
                ("add", Displace(Box((s * 26.0, 0, 15.6), (4.6, 9.4, 18.0), 0.8), disp, 0.8), 1.6)]
        for i, (x, y, h, r) in enumerate([(28.6, -10.2, 50, 3.0), (28.6, 10.2, 48, 3.0), (35.6, -10.4, 30, 2.6), (35.4, 10.4, 26, 2.6), (22.4, 0.0, 17, 2.6), (23.0, -8.6, 24, 2.4)]):
            ops.append(("add", spire(s * x, y, [(0, r * 1.5), (h * 0.25, r), (h * 0.7, r * 0.72), (h - 4, r * 0.45), (h, 0.7)], seed + 13 * i + (s > 0), 7, 0.6), 1.2))
    plate = cave_plate(3, 1, seed, ops=ops, puddles=[(8.0, -5.6, 5.6, 3.0)], spires=[(-13.8, 8.4, 9, 1.8), (13.6, 7.6, 12, 2.0), (-15.6, -8.8, 6, 1.5)])
    lim = box(-37.9, 37.9, -HY, HY, 0, 200)
    LX, TH = 26.6, 2.6                                                # deck half length and thickness
    c = fdm_pick(0.3, 0.4)
    fr, cu, inn = [], [], []
    for s in (-1, 1):
        for a in (0, 180):
            f, k, i = _niche(s * 32.0 * (1 if a == 0 else -1), 12.0, 5.0, 14.0, -11.2, 2.4, "crescent" if a == 0 else "spider", rng)
            fr.append(turn(f, 0, 0, a))
            cu.append(turn(k, 0, 0, a))
            inn += [turn(q, 0, 0, a) for q in i]
    m = D(U([plate ^ lim] + fr), cu + [box(-LX - c, LX + c, -20, 20, WALK - TH, 100), box(-60, 60, -8.2, 8.2, WALK, 100),
                                       _flags(-37.9, -LX, -8.0, 8.0, WALK, 1), _flags(LX, 37.9, -8.0, 8.0, WALK, 2)])
    # taut anchor strands with wrapped remains, tied back to the abutments at 45 degrees
    r = fdm_pick(0.7, 0.85)
    zt = WALK - TH - 0.4
    hang = []
    for x, y, zc, rr, h, kind in ((-8.4, 2.0, 9.0, 3.0, 15.0, "body"), (4.6, 5.0, 14.0, 2.0, 8.0, "sac"), (11.6, -3.4, 15.0, 1.8, 7.4, "sac"), (0.4, -7.6, 17.0, 1.5, 6.0, "sac")):
        hang.append(cyl(x, y, PH - 0.4, r, zt - PH, 14))
        hang.append(lathe([(0, -0.4), (2.0, -0.4), (r, 2.4), (0, 2.4)], x, y, PH, 14))
        for a in (30, 150, 270):                                     # ground guys
            gx, gy = polar(x, y, 4.0, a)
            hang.append(cable([(x, y, PH + 5.4), (gx, max(-11.4, min(11.4, gy)), PH + 0.1)], r))
        cc = [cocoon(x, y, zc, rr, h, ang=20)]
        if kind == "body":                                           # a wrapped adventurer: feet, shoulders, half-covered skull
            cc += [ball(x, y, zc + h * 0.62, 3.3, (1.15, 0.8, 0.9)), lathe([(0, -2.8), (r, -2.8), (2.3, 0.4), (0, 1.2)], x, y, zc + 1.2, 20), _skull(x, y - 0.3, zc + h - 0.8, 2.0, -14),
                   cable([polar(x, y, 3.3, a) + (zc + h * 0.5 + 3.2 * a / 360,) for a in range(0, 361, 30)], 0.6), cable([polar(x, y, 3.1, a) + (zc + h * 0.24 + 3.2 * a / 360,) for a in range(0, 361, 30)], 0.6)]
        else:
            cc.append(lathe([(0, -1.6), (r, -1.6), (rr * 0.6, 0.1), (0, 0.6)], x, y, zc, 20))
        hang += cc
        s = 1 if x > 0 else -1
        d = 24.5 - abs(x)
        hang.append(cable([(x, y, zt - 0.8), (s * 24.5, y, zt - 0.8 - d * 1.02)], r))
        d = min(24.5 + abs(x), 27.0)
        hang.append(cable([(x, y, zt - 0.8), (x - s * d, y * 0.8, zt - 0.8 - d * 1.02)], r))
    grow = [bracket(34.6, -11.6, 30.0, 1.9, 0), bracket(-29.6, -11.6, 31.0, 1.8, 0), fungi(17.4, 2.0, PH, rng, 4, 0.7), crystals(-17.6, 1.4, PH, 5, 8, rng, 1.1, 1.8), _skull(3.0, -1.6, PH - 0.2, 1.7, 30)]
    wraps = []
    for s in (-1, 1):                                                # silk lashings on the head stalagmites
        for y in (-10.2, 10.2):
            wraps += [lathe([(0, -0.7), (2.4, -0.7), (3.0, 0), (2.4, 0.7), (0, 0.7)], s * 28.9, y, z, 24) for z in (WALK + 3.0, WALK + 4.6)]
    base = D(U([m] + inn + hang + grow + wraps) ^ lim, [box(-LX - c, LX + c, -20, 20, WALK - TH, WALK + 0.8), dogbone_socket((38.1, 1.6, 0), WALK), dogbone_socket((-38.1, 1.6, 180), WALK)])
    # ---- deck: a woven mat that prints flat, railings of half orb webs under a sagging hand cable
    z0 = WALK - TH
    w, t = fdm_pick(1.3, 1.5), fdm_pick(1.2, 1.4)
    yr = 11.4
    mat = []
    ny = 8
    for k in range(ny + 1):                                          # long cables, round on top
        y = -9.4 + 18.8 * k / ny
        mat.append(hull([(x, y + q, z) for x in (-LX, LX) for q, z in ((-w / 2, z0), (w / 2, z0), (-w / 2, z0 + 1.9), (w / 2, z0 + 1.9), (-w * 0.25, WALK), (w * 0.25, WALK))]))
    nx = 15
    for k in range(nx + 1):                                          # cross strands, alternately high and low
        x = -LX + t / 2 + (2 * LX - t) * k / nx
        mat.append(box(x - t / 2, x + t / 2, -yr - 0.9, yr + 0.9, z0, z0 + (1.5 if k % 2 else 2.2)))
    rail = []
    rr = fdm_pick(0.65, 0.8)
    top = lambda x: WALK + 8.6 + 2.6 * (x / LX) ** 2
    for s in (-1, 1):
        rail.append(box(-LX, LX, s * yr - 1.0, s * yr + 1.0, z0, WALK + 0.2))
        n = 24                                                       # twisted edge rope
        for k in range(n):
            a, b = -LX + 0.6 + (2 * LX - 1.2) * k / n, -LX + 0.6 + (2 * LX - 1.2) * (k + 0.8) / n
            rail.append(hull([(q + d, y, z) for q, z in ((a, z0 + 0.3), (b, WALK - 0.1)) for d in (0, 1.0) for y in (s * yr, s * (yr + 1.1))]))
        xs = np.linspace(-LX + 1.0, LX - 1.0, 13)
        rail.append(cable([(x, s * yr, top(x)) for x in xs], fdm_pick(0.9, 1.0), 14))
        for xc in (-17.4, 0.0, 17.4):
            rail.append(_half_orb(xc, s * yr, WALK - 0.2, top(xc) - WALK + 0.2, rr))
        for x in (-LX + 1.0, -8.7, 8.7, LX - 1.0):
            rail += [cable([(x, s * yr, WALK - 0.5), (x, s * yr, top(x))], fdm_pick(0.9, 1.0), 14), ball(x, s * yr, top(x), 1.3, seg=16)]
    deck = U(mat + rail) ^ box(-LX, LX, -HY, HY, 0, 200)
    return {"abutments": base, "deck": deck, "clip": dogbone_clip(-32.2, 0.0, WALK + 0.01, 90)}


web_bridge.open_view = (("deck",),)


# ------------------------------------------------------------------ Stone Span
def stone_span(seed=115):
    """Stone Span (#115), 3x1. Pieces: span, clip. Crown 6 mm above the end decks; underside a rough pointed arch."""
    rng = np.random.default_rng(seed)
    CR = WALK + 6.0
    n1, n2 = Noise3(5.0, seed), Noise3(1.7, seed + 1)
    zu = lambda ax: np.where(ax < 26.0, CR - 6.2 - 1.08 * ax, CR - 6.2 - 1.08 * 26 - (ax - 26.0) * 7)

    def fn(X, Y, Z):
        b = 1.3 * n1(X, Y, Z * 0.7) + 0.4 * n2(X, Y, Z)
        hy = 10.6 + 0.6 * np.cos(X / 9.0) + 0.05 * np.maximum(0, 20 - Z)
        d = np.maximum(np.abs(Y) - hy + 0.9 * b, (zu(np.abs(X)) - Z) * 0.68 + 1.2 * b)
        return np.maximum(d, Z - CR - 2) * 0.8
    ops = [("add", Func(fn, (-39, -13.5, -1), (39, 13.5, CR + 2)), 1.0)]
    ops += [("add", spire(x, y, [(0, r * 1.5), (h * 0.3, r), (h, 0.7)], seed + i, 6, 0.6), 1.2) for i, (x, y, h, r) in enumerate([(24.4, -8.6, 15, 2.4), (-23.4, 8.4, 18, 2.6), (-19.4, -9.2, 8, 1.8), (18.6, 9.0, 9, 1.8)])]
    plate = cave_plate(3, 1, seed, ops=ops, puddles=[(-2.0, 0.5, 9.0, 5.4)])
    lim = box(-37.9, 37.9, -HY, HY, 0, 200)
    cut = []
    N = 4
    for s in (-1, 1):                                                 # carved steps
        cut.append(box(*sorted((s * 27.6, s * 60)), -30, 30, WALK, 100))
        for k in range(N - 1):
            a, b = 27.6 - 4.4 * k, 27.6 - 4.4 * (k + 1)
            z = WALK + 1.5 * (k + 1)
            cut.append(box(*sorted((s * (b - 0.01), s * a)), -30, 30, z, 100))
    cut.append(box(-14.5, 14.5, -30, 30, CR, 100))
    fr, cu, inn = [], [], []
    for u, a, mot in ((-32.0, 0, "web"), (32.0, 0, "spider"), (-32.0, 180, "crescent"), (32.0, 180, "web")):
        f, k, i = _niche(u, 13.0, 6.0, 15.0, -11.0, 2.4, mot, rng)
        fr.append(turn(f, 0, 0, a))
        cu.append(turn(k, 0, 0, a))
        inn += [turn(q, 0, 0, a) for q in i]
    m = D(U([plate ^ lim] + fr), cut + cu)
    wear = [_flags(-14.4, 14.4, -8.6, 8.6, CR, 3), _flags(-37.9, -27.8, -8.6, 8.6, WALK, 4), _flags(27.8, 37.9, -8.6, 8.6, WALK, 5)]
    nose = []
    for s in (-1, 1):
        for k in range(N):                                            # worn nosing groove on every tread, a crescent on the risers' ends
            x, z = s * (27.6 - 4.4 * k), WALK + 1.5 * (k + 1)
            nose.append(box(x - s * 1.6 - 0.2, x - s * 1.6 + 0.2, -8.4, 8.4, z - 0.3, z + 1))
    m = D(m, wear + nose)
    # low broken parapet: rough set stones, some missing or snapped
    zdeck = lambda ax: WALK if ax > 27.6 else WALK + 1.5 * min(4, 1 + int((27.6 - ax) / 4.4))
    par = []
    for s in (-1, 1):
        x = -36.6
        while x < 35.0:
            L = rng.uniform(4.4, 6.6)
            x1 = min(x + L, 37.4)
            h = rng.choice([4.6, 5.2, 5.6, 3.0, 1.6, 0.0], p=[.25, .2, .15, .15, .13, .12])
            if h > 0 and x1 - x > 2.5:
                zb = min(zdeck(abs(x)), zdeck(abs(x1)))
                h0, h1 = h + rng.uniform(-0.6, 0.5), h + rng.uniform(-0.9, 0.5)
                za = max(zdeck(abs(x)), zdeck(abs(x1)), zdeck(abs((x + x1) / 2)))
                par.append(hull([(q, s * yy, z) for q, dz in ((x + 0.2, h0), (x1 - 0.2, h1)) for yy, z in ((8.4, zb - 1.0), (10.8, zb - 1.0), (8.5, za + dz), (10.7, za + dz - 0.3))]))
            x = x1
        for x in (-36.2, 36.2, -14.2, 14.2):                          # end posts
            z = zdeck(abs(x))
            par.append(rock([("add", spire(x, s * 10.0, [(z - 2.0, 1.9), (z + 3, 1.6), (z + 8.6, 0.65)], seed + int(x) + 40, 5, 0.35), 0.0)], 0.25) ^ lim)
    grow = [bracket(-26.0, -11.2, 27.0, 2.0, 0), bracket(-24.8, -11.0, 31.0, 1.7, 0), bracket(25.6, 11.2, 28, 2.0, 180), crystals(-15.6, 5.0, PH, 5, 9, rng, 1.2, 1.8), fungi(14.0, -6.0, PH, rng, 3, 0.95), toadstool(-13.6, -7.6, PH, 4.0, 2.2)]
    span = U([m] + par + inn + grow) ^ lim
    span = D(span, [dogbone_socket((38.1, 1.6, 0), WALK), dogbone_socket((-38.1, 1.6, 180), WALK)])
    return {"span": span, "clip": dogbone_clip(0.0, 0.0, CR + 0.01)}


# ------------------------------------------------------------------ Lake Dock
def fish(x, y, z, L, ang=0.0, tilt=0.0):
    """Eyeless cave fish, nose to local -Y: smooth head, thick lips, dorsal and tail fins."""
    t = fdm_pick(0.4, 0.55)
    m = [ball(0, 0, 0, L * 0.42, (0.36, 1.0, 0.5), 20), ball(0, -L * 0.36, -L * 0.02, L * 0.11, (1, 0.7, 0.7), 12)]
    m += [hull([(s * t, a, b) for s in (-1, 1) for a, b in ((L * 0.3, -L * 0.05), (L * 0.3, L * 0.05), (L * 0.56, -L * 0.17), (L * 0.56, L * 0.17), (L * 0.46, 0))]), hull([(s * t, a, b) for s in (-1, 1) for a, b in ((-L * 0.12, L * 0.12), (L * 0.18, L * 0.1), (L * 0.1, L * 0.28))])]
    return U(m).rotate((tilt, 0, 0)).rotate((0, 0, ang)).translate((x, y, z))


def ring(x, y, z, r=1.7, t=0.55, ang=0.0):
    """Mooring ring hanging flat against a face, outward -Y at ang 0, with its staple."""
    m = Manifold.revolve(cyl_section(r, t), config.seg(28)).rotate((90, 0, 0))
    return turn(U([m.translate((0, -t * 0.6, z)), box(-0.9, 0.9, -t * 2.2, 0.8, z + r - 0.9, z + r + 0.9)]), x, y, ang)


def cyl_section(r, t):
    from manifold3d import CrossSection
    return CrossSection.circle(t, 14).translate((r, 0))


def punt(x, y, z, L=26.0, W=9.0, ang=0.0, rng=None):
    """Flat-bottomed boat, sloping ends towards local +-Y: strakes, thwarts, pole, bow lantern, a catch basket."""
    h = 4.6
    o = lambda w, l0, l1, z0, z1: hull([(sx * w * (1 if zz == z1 else 0.86), sy * (l1 if zz == z1 else l0), zz) for sx in (-1, 1) for sy in (-1, 1) for zz in (z0, z1)])
    t = fdm_pick(1.2, 1.5)
    m = D(o(W / 2, L / 2 - 4.0, L / 2, -0.6, h), [o(W / 2 - t, L / 2 - 5.0, L / 2 - 1.6, 1.0, h + 0.1)])
    m = [m, box(-W / 2 - 0.5, W / 2 + 0.5, -L / 2 - 0.5, L / 2 + 0.5, h - 1.0, h + 0.4) - box(-W / 2 + t, W / 2 - t, -L / 2 + 1.6, L / 2 - 1.6, h - 2.0, h + 1.0)]
    m += [box(-W / 2 + 0.6, W / 2 - 0.6, y0 - 1.1, y0 + 1.1, h - 1.7, h - 0.4) for y0 in (-L * 0.24, L * 0.16)]
    m += [box(-W / 2 + 0.6, W / 2 - 0.6, a, b, 0.8, h + 0.4) ^ o(W / 2, L / 2 - 4.0, L / 2, -0.6, h + 0.4) for a, b in ((-L / 2, -L / 2 + 3.2), (L / 2 - 3.2, L / 2))]
    m += [cyl(0, -L / 2 + 1.8, h, fdm_pick(0.6, 0.7), 5.0, 12), lathe([(0, 4.4), (0.6, 4.4), (1.5, 5.4), (1.5, 7.4), (0.4, 9.0), (0, 9.0)], 0, -L / 2 + 1.8, h, 12)]
    m += [rod((-1.8, -L * 0.36, h + 0.3), (1.2, L * 0.46, h + 0.9), fdm_pick(0.6, 0.7), 12), basket(0.0, L * 0.02, 1.0, 1.9, 3.0), fish(0.2, L * 0.02, 4.6, 4.2, 40)]
    return U(m).rotate((0, 0, ang)).translate((x, y, z))


def lake_dock(seed=116):
    """Lake Dock (#116), 3x2. One piece."""
    rng = np.random.default_rng(seed)
    n1, n2, n3 = Noise3(9.0, seed), Noise3(2.2, seed + 1), Noise3(4.0, seed + 2)
    ZS, ZA, ZB = 7.0, 3.6, 2.2                                        # shore, shallow shelf, deep water
    hx, hy = 37.9, 25.2
    centers = [(-26.0, -18.0), (12.0, -21.5), (31.0, -4.0)]

    def h(X, Y):
        z0 = 0 * X + 0 * Y
        ys = 9.6 + 2.0 * n1(X, z0, z0) + 0.0035 * X * X
        yd = -2.0 + 2.6 * n1(X * 0.8, z0 + 30, z0) + 0.006 * X * X - 3.0
        e1 = np.clip((Y - ys) / 2.0 + 0.5, 0, 1)
        e2 = np.clip((Y - yd) / 1.1 + 0.5, 0, 1)
        rip = z0
        for cx, cy in centers:
            q = np.sqrt((X - cx) ** 2 + (Y - cy) ** 2)
            rip = rip + 0.22 * np.cos(q * 2 * math.pi / 3.4) * np.exp(-q / 13.0)
        sw = 0.18 * np.sin((Y + 2.0 * n3(X, Y, z0)) * 2 * math.pi / 4.2)
        water = ZB + (ZA - ZB) * e2 + rip + sw * (1 - 0.4 * e2)
        land = ZS + 0.6 * n1(X, Y, z0) + 0.45 * n2(X, Y, z0)
        return water * (1 - e1) + land * e1

    def fn(X, Y, Z):
        d = (Z - h(X, Y)) * 0.75
        ed = np.minimum(hx - np.abs(X), hy - np.abs(Y))
        return np.maximum(d, -ed)
    ops = [("add", Func(fn, (-hx, -hy, -1), (hx, hy, ZS + 2)), 0.0)]
    ops += [("add", spire(x, y, [(0, r * 1.5), (3 + 0.2 * hh, r), (hh, 0.7)], seed + i, 6, 0.6), 1.0) for i, (x, y, hh, r) in enumerate([(-35.0, 22.4, 27, 3.4), (-29.8, 23.4, 17, 2.4), (-36.0, 15.0, 15, 2.2), (35.0, 22.6, 22, 3.0), (36.2, 15.8, 14, 2.0), (-35.4, -22.8, 11, 2.2), (35.6, -23.0, 9, 1.9), (-31.0, -23.6, 6, 1.5)])]
    lim = box(-hx, hx, -hy, hy, 0, 200)
    out = [rock(ops) ^ lim]
    # stone jetty: slab deck on pointed arches
    jx0, jx1, jy0, ZJ = -9.5, 9.5, -20.4, 11.0
    jet = box(jx0, jx1, jy0, 13.0, 1.0, ZJ)
    g = fdm_pick(0.4, 0.6)
    face = []
    for sx in (jx0, jx1):
        s = -1 if sx < 0 else 1
        face += [box(sx - 0.3, sx + 0.3, jy0 - 1, 13, z - g / 2, z + g / 2) for z in (4.6, 8.4)]
        face += [box(sx - 0.3, sx + 0.3, q - g / 2, q + g / 2, a, b) for q, a, b in [(-17.8, 4.6, 8.4), (-6.8, 4.6, 8.4), (5.0, 4.6, 8.4)] + [(q, 8.4, 11.5) for q in (-15.4, -10.2, -4.6, 1.0, 7.4)]]
    face += [box(jx0 - 1, jx1 + 1, jy0 - 0.3, jy0 + 0.3, z - g / 2, z + g / 2) for z in (4.6, 8.4)] + [box(q - g / 2, q + g / 2, jy0 - 0.3, jy0 + 0.3, a, b) for q, a, b in ((-4.6, 1, 4.6), (4.6, 1, 4.6), (0, 4.6, 8.4), (-5.4, 8.4, 12), (4.4, 8.4, 12))]
    keel = [pointed_shape(q, 2.0, 6.4, 6.4, -40, 40, seg=48).rotate((0, 0, 90)) for q in (-12.6, -1.0)]
    jet = D(jet, [_flags(jx0, jx1, jy0, 13.0, ZJ, 9)] + face + keel)
    cop = [hull([(x, y, z) for y in (jy0 - 0.6, 12.0) for x, z in ((sx - s * 0.2, ZJ - 1.7), (sx + s * 0.7, ZJ - 1.0), (sx + s * 0.7, ZJ + 0.9), (sx - s * 1.5, ZJ + 0.9), (sx - s * 1.5, ZJ - 1.0))]) for sx, s in ((jx0, -1), (jx1, 1))]
    cop += [hull([(x, y, z) for x in (jx0 - 0.7, jx1 + 0.7) for y, z in ((jy0 + 0.2, ZJ - 1.7), (jy0 - 0.7, ZJ - 1.0), (jy0 - 0.7, ZJ + 0.9), (jy0 + 1.5, ZJ + 0.9), (jy0 + 1.5, ZJ - 1.0))])]
    out += [jet] + cop
    rg = [(jx1 + 0.6, -6.8, 90), (jx1 + 0.6, 5.0, 90), (jx0 - 0.6, -6.8, -90), (-4.6, jy0 - 0.6, 0), (4.8, jy0 - 0.6, 0)]
    out += [ring(x, y, 6.4, 1.8, fdm_pick(0.55, 0.65), a) for x, y, a in rg]
    out += [turn(box(-1.3, 1.3, -0.75, 1.4, 7.0, 9.6), x, y, a) for x, y, a in rg]
    for x, y in ((7.4, -17.9), (-7.4, -17.9), (7.4, 1.2)):              # bollards with a cast line
        out += [lathe([(0, -0.3), (1.9, -0.3), (1.2, 0.8), (1.1, 3.2), (1.9, 4.2), (1.9, 4.8), (1.0, 5.6), (0, 5.8)], x, y, ZJ, 20)]
    out += [lathe([(0.9, 1.2), (1.9, 1.2), (2.1, 1.7), (1.9, 2.2), (0.9, 2.2)], 7.4, -17.9, ZJ, 20)]
    # punt on the east side, moored by a line that sags to the coping
    out.append(punt(19.0, -9.2, 2.6, 27.0, 9.6, 6))
    out.append(cable([(8.9, -17.6, ZJ + 1.6), (12.4, -18.6, ZJ - 0.6), (17.0, -20.4, 7.6)], fdm_pick(0.55, 0.7)))
    # crane on the west edge: post, braced jib, windlass, net bag just clearing the slabs
    kx, ky = -5.6, 6.2
    out += [hull([(kx + a, ky + b, z) for z, w in ((ZJ - 0.4, 2.0), (ZJ + 3.0, 1.5)) for a in (-w, w) for b in (-w, w)]), box(kx - 1.4, kx + 1.4, ky - 1.4, ky + 1.4, ZJ, ZJ + 27.0), lathe([(0, 0), (2.1, 0), (2.1, 1.0), (0, 3.4)], kx, ky, ZJ + 26.9, 8)]
    tip = -9.6
    out += [box(kx - 1.0, kx + 1.0, tip - 1.4, ky + 4.0, ZJ + 22.0, ZJ + 24.4), hull([(kx + a, y, z) for a in (-0.8, 0.8) for y, z in ((ky - 1.0, ZJ + 9.6), (ky - 1.0, ZJ + 12.4), (tip + 3.8, ZJ + 22.1), (tip + 6.8, ZJ + 22.1))]), hull([(kx + a, y, z) for a in (-0.8, 0.8) for y, z in ((ky + 1.2, ZJ + 18.2), (ky + 1.2, ZJ + 20.2), (ky + 4.0, ZJ + 22.1), (ky + 2.4, ZJ + 22.1))])]
    out += [cyl_x(tip, ZJ + 22.6, 2.3, kx - 1.5, kx + 1.5, 28), cyl_x(tip, ZJ + 22.6, 0.9, kx - 2.2, kx + 2.2, 14), cable([(kx, tip + 1.8, ZJ + 24.2), (kx, ky - 1.2, ZJ + 26.2)], fdm_pick(0.5, 0.65))]
    out += [cyl_x(ky + 3.0, ZJ + 6.0, 1.7, kx - 2.6, kx + 2.6, 24)] + [cyl_x(ky + 3.0, ZJ + 6.0, 2.5, q - 0.6, q + 0.6, 24) for q in (kx - 2.4, kx + 2.4)] + [hull([(kx + s * 0.9 + a, y, z) for a in (-0.7, 0.7) for y, z in ((ky + 1.0, ZJ + 1.6), (ky + 1.0, ZJ + 6.6), (ky + 3.8, ZJ + 5.0), (ky + 3.8, ZJ + 7.0))]) for s in (-1, 1)]
    out += [box(kx + 2.8, kx + 4.0, ky + 2.4, ky + 3.6, ZJ + 5.4, ZJ + 9.4), cyl_x(ky + 3.0, ZJ + 9.0, 0.7, kx + 3.0, kx + 6.2, 12)]
    out.append(_chain(kx, tip, ZJ + 14.6, ZJ + 21.0))
    zn = ZJ
    prof = [(0.5, 0.0), (3.4, 3.0), (4.4, 6.0), (4.0, 8.6), (2.4, 11.6), (0.9, 14.0), (0.9, 15.2)]
    R = lambda z: float(np.interp(z, [q[1] for q in prof], [q[0] for q in prof]))
    bag = lathe([(0, -0.3)] + [(a - 0.8 if a > 1 else a, b) for a, b in prof] + [(0, 15.2)], kx, tip, zn, 32)
    net = []
    rr = fdm_pick(0.42, 0.55)
    for k in range(7):
        for s in (-1, 1):
            net.append(cable([polar(kx, tip, R(z), 360 / 7 * k + s * 9.0 * z) + (zn + z,) for z in np.linspace(0.3, 14.0, 9)], rr, 8))
    fs = [fish(*polar(kx, tip, R(z) + 0.25, a), zn + z, 6.6, a + b, t) for a, z, b, t in ((10, 4.4, 70, 20), (75, 6.8, 100, -25), (140, 4.6, 80, 30), (205, 7.0, 95, -20), (265, 4.8, 75, 25), (325, 7.6, 110, -30))]
    out += [bag] + net + fs + [lathe([(0, 0), (1.6, 0), (1.9, 0.7), (1.6, 1.4), (0, 1.4)], kx, tip, zn + 13.0, 16)]
    # shore: drying rack with split fish, casks, crates, lamp, growths
    rx, ry = 24.0, 19.0
    out += [cyl(rx + s * 7.0, ry, ZS - 1.0, 0.95, 16.0, 14) for s in (-1, 1)] + [cyl_x(ry, ZS + 13.6, 0.8, rx - 8.2, rx + 8.2, 14)] + [cable([(rx + s * 7.0, ry + 3.6, ZS - 0.4), (rx + s * 7.0, ry, ZS + 6.0)], 0.75) for s in (-1, 1)]
    for q in (-4.6, -1.6, 1.4, 4.4):                                  # fish hung by the tail, nose down
        out += [hull([(rx + q + a, ry + b, ZS + z) for b in (-0.55, 0.55) for a, z in ((-0.3, 3.6), (0.3, 3.6), (-1.15, 6.6), (1.15, 6.6), (-0.45, 10.6), (0.45, 10.6), (-1.2, 13.0), (1.2, 13.0))])]
    out += [cask(-17.4, 18.6, ZS - 0.4, 2.6, 7.0), cask(-22.6, 20.0, ZS - 0.4, 2.3, 6.2), cask(-20.6, 14.6, ZS - 0.6, 2.2, 6.0, 30, True)]
    cr = D(box(-3.0, 3.0, -2.6, 2.6, 0, 5.0), [box(-1.9, 1.9, -1.5, 1.5, 3.8, 6)] + [box(-4, 4, -4, 4, z, z + 0.4) - box(-2.8, 2.8, -2.4, 2.4, 0, 9) for z in (1.5, 3.1)])
    out += [cr.rotate((0, 0, 14)).translate((13.4, 20.6, ZS - 0.4)), fish(12.8, 20.4, ZS + 4.3, 4.6, 60), fish(14.2, 21.0, ZS + 4.4, 4.2, 110)]
    out += [glow_lamp(-13.0, 14.6, ZS - 0.2, 11.0), glow_lamp(12.6, 13.6, ZS - 0.4, 9.0), toadstool(-27.6, 15.6, ZS - 0.4, 9.0, 4.6, 1.5, rng, 40), fungi(30.6, 14.6, ZS - 0.7, rng, 3, 0.95), crystals(-32.6, 9.0, 5.0, 6, 9, rng, 1.2), trumpet(3.0, 21.6, ZS - 0.2, 5.0, 2.2), urn(6.4, 18.8, ZS - 0.2, 1.7, 4.4), crystals(-25.0, -10.0, 2.0, 5, 7, rng, 1.1)]
    return {"dock": U(out) ^ lim}


UD_CROSSINGS = {
    "ud_web_bridge": ("Chasm Web Bridge", (3, 1), web_bridge),
    "ud_stone_span": ("Natural Stone Span", (3, 1), stone_span),
    "ud_lake_dock": ("Underground Lake Dock", (3, 2), lake_dock),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_crossings.py",
#  "items": [
#   {"id": "village:ud_lake_dock", "name": "Underground Lake Dock", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_lake_dock.jpg", "function": "lake_dock",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_stone_span", "name": "Natural Stone Span", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/ud_stone_span.jpg", "function": "stone_span",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_web_bridge", "name": "Chasm Web Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/ud_web_bridge.jpg", "function": "web_bridge",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
