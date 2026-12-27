"""Xorn, Medium, 25 mm base: up through the floor of a treasury, emptying the strongbox into its mouth.

Detail pass, sculpted from scratch. Everything on it comes in threes, 120 degrees apart: arms, eyes, legs, lips.
- Body: a leaning barrel of living rock, its hide broken into tilted facets, with crystals grown out of the shoulders,
  elbows and knees.
- Mouth: on top, gaping between three pointed lips, two rings of fangs, coins heaped in the gullet.
- Right arm: tips a strongbox over the mouth; the coins pour down in a stream.
- Left arm: holds up a kobold thief by the tail, who will not let go of the gem.
- Rear arm: brings a crown, for afterwards.
- Eyes: lidded; the front one looks at the kobold.
- Legs: two stand on the floor. The third is still coming up through it: a xorn glides through stone without breaking it, so
  the flagstones are whole and ripple round it like water.

Base: flagstones, a heap of coins with a goblet and a sword stuck in it, the kobold's sack, a jar.

Engraved HP 73 (SRD 5.1 Xorn).

Conventions: millimetres, z = 0 at the base top, the xorn's front eye faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Displace, Ellipsoid, Func, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.otyugh import _eye
from detailed.parts import sword_ops
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, lay, merge, new_field

META = {"name": "Xorn", "diam": 25.0, "size": "M", "height": 20.0, "color": (132, 118, 104)}
TAGS = {"category": "monster", "race": "xorn", "creature_type": "elemental", "role": "brute",
        "weapons": ["claws", "bite"], "gear": ["strongbox", "coins", "crown", "gem", "sword", "goblet", "sack"], "armor": "none",
        "features": ["three arms", "three eyes", "three legs", "crown mouth", "stony hide", "crystals", "kobold thief", "emerging from stone"],
        "pose": "pouring a strongbox of coins into its mouth, a kobold thief held up by the tail"}
HEAD_TOP = None

BODY = Local(A(0, 2.3, 3.6), rot_matrix(12, 0, 0))   # local z: up its axis
LEN = 15.2                                           # to the rim of the mouth
_RW = (-1.0, 0.0, 2.0, 5.0, 8.0, 11.0, 13.0, 15.2, 17.0)
_RR = (2.6, 3.6, 4.9, 5.75, 6.0, 5.6, 5.0, 4.55, 4.5)
MOUTH = BODY.p((0, 0, LEN))
SUNK = A(-6.9, 5.6, 0.0)                             # where the third leg comes out of the floor


class Disc(Prim):
    """Coin: a flat round disc with a raised rim (resin)."""

    def __init__(self, c, n, r, t):
        self.c, self.n, self.r, self.t = A(c), _n(n), r, t

    def bbox(self):
        return self.c - self.r - 0.1, self.c + self.r + 0.1

    def __call__(self, X, Y, Z):
        q = (X - self.c[0], Y - self.c[1], Z - self.c[2])
        z = sum(q[i] * self.n[i] for i in range(3))
        rr = np.sqrt(np.maximum(sum(v * v for v in q) - z * z, 0))
        dish = (z > 0) * config.fdm_pick(0.07, 0.0) * np.clip((self.r * 0.74 - rr) / 0.08, 0, 1)
        return smax(np.abs(z) - self.t + dish, rr - self.r, 0.08)


class Planes(Prim):
    """Convex cut stone: the intersection of half spaces n . p < d in the frame L."""

    def __init__(self, L, planes, reach):
        self.c, self.reach = L.c, reach * L.s
        self.pl = [(L.R @ _n(n), d * L.s) for n, d in planes]

    def bbox(self):
        return self.c - self.reach, self.c + self.reach

    def __call__(self, X, Y, Z):
        q = (X - self.c[0], Y - self.c[1], Z - self.c[2])
        return np.max(np.stack([np.broadcast_to(sum(q[i] * n[i] for i in range(3)) - d, np.broadcast_shapes(X.shape, Y.shape, Z.shape)) for n, d in self.pl]), 0)


def crystal(c, d, r, ln, spin=0.0):
    """Six-sided crystal with a skewed point, from c along d."""
    P = []
    for j in range(6):
        a = spin + j * math.pi / 3
        w = 1.0 + 0.16 * math.sin(3 * a + spin)
        P.append(((math.cos(a), math.sin(a), 0), r * w))
        P.append(((math.cos(a), math.sin(a), 0.75), (r * (0.15 + 0.12 * math.sin(a)) + ln * 0.75) / 1.25))
    P.append(((0, 0, 1.0), ln - config.fdm_pick(0.12, 0.3)))
    P.append(((0, 0, -1.0), 1.0))
    return Planes(Local(A(c), axes(_n(d))), P, ln + r + 1.0)


def brilliant(c, up, r):
    """Cut gem, table towards `up`."""
    P = [((0, 0, 1.0), 0.55 * r), ((0, 0, -1.0), 1.0 * r)]
    for j in range(8):
        a = j * math.pi / 4
        o = (math.cos(a), math.sin(a))
        P += [((*o, 0), r), ((o[0], o[1], 1.0), 1.02 * r), ((o[0], o[1], -0.9), 0.86 * r)]
    return Planes(Local(A(c), axes(_n(up))), P, 1.6 * r)


# ------------------------------------------------------------------ the treasury
def _floor(g, seed):
    n1, n2, n3 = Noise3(2.6, seed), Noise3(0.7, seed + 1), Noise3(3.0, seed + 2)
    pick = config.fdm_pick
    jw = pick(0.24, 0.36)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        dx, dy = X - SUNK[0], Y - SUNK[1]
        r = np.sqrt(dx * dx + dy * dy) + 1e-6
        fall = np.exp(-np.clip(r - 2.4, 0, 9) / 4.0)
        wave = np.cos(2 * math.pi * (r - 2.6) / 1.75)
        k = 0.45 * fall * np.sin(2 * math.pi * (r - 2.6) / 1.75) / r       # the joints ripple too
        x, y = X + dx * k + 0.12 * n3(X, Y, 0.0), Y + dy * k + 0.12 * n3(X, Y, 5.0)
        x, y = 0.94 * x + 0.34 * y, -0.34 * x + 0.94 * y
        row = np.floor((y + 1.2) / 4.3)
        v = ((y + 1.2) / 4.3 - row - 0.5) * 4.3
        u = (((x + 2.3 * (row % 2)) / 5.2) % 1 - 0.5) * 5.2
        e = np.minimum(2.15 - np.abs(v), 2.6 - np.abs(u))
        h = 0.55 - 0.34 * np.clip(1 - e / jw, 0, 1) ** 1.3 + 0.07 * n1(X, Y, 0.0) + pick(0.05, 0.0) * n2(X, Y, 0.0)
        h = h + 0.46 * wave * fall + 0.25 * fall ** 2
        R = np.sqrt(X * X + Y * Y)
        return (Z - h * np.clip((11.4 - R) / 0.9, 0, 1)) * 0.75
    g.add(Func(fn, (-12.5, -12.5, -0.7), (12.5, 12.5, 1.9)))


def _coin(f, c, n, rng, k=0.04):
    f.add(Disc(c, n, rng.uniform(0.78, 0.98) * config.fdm_pick(1.0, 1.12), config.fdm_pick(0.35, 0.52)), k=k)


def _heap(g, c, rad, n, rng):
    """Heap of coins on the floor."""
    c = A(c)
    g.add(Ellipsoid(c, A(rad) - A(0.3, 0.3, 0.25)), k=0.3)
    for _ in range(n):
        a, q = rng.uniform(0, 2 * math.pi), rng.uniform(0, 1.0) ** 0.55
        x, y = q * math.cos(a), q * math.sin(a)
        p = c + A(x * rad[0], y * rad[1], rad[2] * math.sqrt(max(0, 1 - q * q)))
        if math.hypot(p[0], p[1]) > 10.7:
            continue
        nn = _n(A(x / rad[0], y / rad[1], 0.65 / rad[2]) + rng.normal(0, 0.16, 3))
        p = lay(g, p[0], p[1], 0.12)
        _coin(g, p, nn, rng)


def _hoard(g, rng, seed):
    pick = config.fdm_pick
    _heap(g, (-6.3, -5.6, 0.3), (3.9, 3.5, 2.1), pick(75, 50), rng)
    _heap(g, (5.0, -8.6, 0.2), (2.6, 1.7, 0.9), pick(22, 14), rng)
    # sword stuck in the heap
    g.apply_ops(sword_ops(A(-7.6, -4.4, 0.2), A(0.06, -0.24, 1.0), 6.6, spin=12))
    if config.FDM:
        t, d = A(-7.6, -4.4, 0.2), _n(A(0.06, -0.24, 1.0))
        g.add(_limb([t + d * 7.0, t + d * 10.6], [0.72, 0.66], 3), k=0.1)
        g.add(_limb([t, t + d * 6.8], [0.82, 0.82], 3), k=0.05)
    # goblet on its side
    L = Local(A(-4.3, -8.3, 1.75), axes(_n(A(0.45, -0.85, 0.32))))
    g.add(L.ell((0, 0, 0.9), (1.15, 1.15, 1.35)), k=0.1)
    g.sub(L.ell((0, 0, 2.3), (pick(0.68, 0.45), pick(0.68, 0.45), pick(1.4, 0.8))), k=0.06)
    g.sub(Box(L.p((0, 0, 2.9)), (1.6, 1.6, 1.0), 0.0, L.R), k=0.06)
    g.add(L.cone((0, 0, -0.3), (0, 0, -1.6), 0.4, 0.4), k=0.2)
    g.add(L.sphere((0, 0, -0.85), 0.55), k=0.1)
    g.add(Disc(L.p((0, 0, -1.8)), L.R[:, 2], 0.95, pick(0.32, 0.5)), k=0.15)
    if not config.FDM:
        for j in range(8):  # gadroons
            a = j * math.pi / 4
            g.sub(L.cone((1.2 * math.cos(a), 1.2 * math.sin(a), 0.1), (1.24 * math.cos(a), 1.24 * math.sin(a), 1.2), 0.17), k=0.08)
    # the kobold's sack
    n1 = Noise3(1.2, seed + 7)
    s = A(8.3, -4.4, 1.5)
    d = _n(A(-0.55, -0.8, -0.05))
    pleat = lambda X, Y, Z: 0.16 * n1(X, Y, Z) + 0.1 * np.sin(3.2 * (X - Y) + 2 * n1(X, Y, Z))  # noqa: E731
    g.add(Displace(Ellipsoid(s, (1.9, 1.75, 1.5), rot_matrix(0, 8, 40)), pleat, 0.3), k=0.2)
    g.add(_limb([s + d * 1.2, s + d * 1.9, s + d * 2.7], [1.0, 0.62, 0.95], 4), k=0.2)
    g.add(Torus(s + d * 1.95, d, 0.68, pick(0.24, 0.36)), k=0.05)
    # a jar
    J = Local(A(1.4, 9.0, 1.0), axes(_n(A(0.12, 0.05, 1.0))))
    g.add(J.ell((0, 0, 1.0), (1.45, 1.45, 1.6)), k=0.1)
    g.add(J.cone((0, 0, 2.3), (0, 0, 3.1), 0.75, 0.75), k=0.2)
    g.add(Torus(J.p((0, 0, 3.4)), J.R[:, 2], 0.72, pick(0.32, 0.42)), k=0.08)
    if not config.FDM:
        g.sub(J.cone((0, 0, 3.2), (0, 0, 4.4), 0.38), k=0.05)
    for z in (0.7, 1.5):
        g.sub(Torus(J.p((0, 0, z)), J.R[:, 2], 1.5, pick(0.13, 0.2)), k=0.06)
    # strays
    for x, y in ((-2.2, -10.3), (2.0, -10.0), (10.3, -0.6), (9.6, 1.5), (3.8, 9.7), (-1.3, 10.1), (-10.3, -0.8), (10.2, 0.6), (-3.4, 9.6), (4.0, 7.4), (-9.9, -2.6)):
        p = lay(g, x, y, 0.2)
        _coin(g, p, A(rng.normal(0, 0.16), rng.normal(0, 0.16), 1.0), rng)


# ------------------------------------------------------------------ the xorn
def _loc(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return [L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3)]


ARMS = {  # shoulder (angle on the body, height), elbow, wrist
    "right": ((208, 10.2), (-9.5, -1.6, 16.6), (-7.9, -1.6, 22.8)),
    "left": ((-28, 10.2), (9.6, -2.2, 16.8), (8.5, -4.0, 22.8)),
    "rear": ((90, 10.2), (1.6, 9.9, 17.4), (4.6, 8.0, 23.2)),
}
LEGS = (((0, -1.6, 7.2), (0.2, -5.6, 5.8), (0.2, -6.9, 1.3)), ((3.0, 4.2, 6.6), (6.0, 5.0, 5.2), (6.0, 4.9, 1.3)),
        ((-3.0, 4.2, 6.6), (-6.3, 5.2, 5.2), (SUNK[0], SUNK[1], -0.6)))


def _shoulder(k):
    (a, w), _e, _w = ARMS[k]
    a = math.radians(a)
    return BODY.p((4.3 * math.cos(a), 4.3 * math.sin(a), w))


def _palm(k):
    w = A(ARMS[k][2])
    return BOX.p((-3.9, 0, 0.2)) if k == "right" else w + (A(-0.3, -0.7, 0.9) if k == "left" else A(0.2, -0.7, 1.0))


def _mass(f):
    def fn(X, Y, Z):
        x, y, w = _loc(BODY, X, Y, Z)
        a = np.arctan2(y, x)
        r = np.interp(w, _RW, _RR) * (1 + 0.055 * np.cos(3 * a + math.pi / 2))
        rim = LEN + 0.9 * np.cos(3 * a - math.pi / 2)       # the lips come to a point above each eye
        return smax(smax(np.sqrt(x * x + y * y) - r, w - rim, 0.9), -w, 1.6) * 0.8
    f.add(Func(fn, BODY.p((0, 0, 8)) - 11.5, BODY.p((0, 0, 8)) + 11.5))
    for k, (_s, e, w) in ARMS.items():
        s, e, w = _shoulder(k), A(e), A(w)
        f.add(_limb([s, s * 0.45 + e * 0.55, e], [2.5, 1.95, 1.7], 5), k=1.0)
        f.add(_limb([e, e * 0.6 + w * 0.4, w], [1.65, 1.85, 1.3], 5), k=0.35)
        f.add(_limb([w, _palm(k)], [1.3, 1.4], 4), k=0.4)
    for h, kn, ft in LEGS:
        f.add(_limb([h, kn, ft], [3.0, 2.45, 2.0], 7), k=0.9)


def _crust(f, rng):
    """Break the surface into tilted facets of rock."""
    pick = config.fdm_pick
    idx = np.argwhere(np.abs(f.d) < 0.8)
    P = f.lo + idx * f.h
    lo, hi = P.min(0) - 1, P.max(0) + 1
    out = np.zeros(len(P))
    for size, amp in ((pick(2.7, 3.0), pick(0.56, 0.5)), (pick(1.15, 0), 0.07)):
        if not size:
            continue
        pts = rng.uniform(lo, hi, (int(np.prod(hi - lo) / size ** 3), 3))
        d, i = cKDTree(pts).query(P, k=2, workers=-1)
        e = np.clip((d[:, 1] - d[:, 0]) / (0.34 * size), 0, 1)
        tilt = rng.normal(0, 0.28, (len(pts), 3))
        off = rng.uniform(-0.45, 0.45, len(pts))
        j = i[:, 0]
        q = np.clip(((P - pts[j]) * tilt[j]).sum(1) / (0.6 * size), -0.55, 0.55)
        out += amp * (e ** 0.7 * (0.75 + 0.3 * off[j] + q) - 0.55)
    f.d[tuple(idx.T)] -= out.astype(np.float32)


def _crystals(f, rng):
    """Clusters grown out of the shoulders, knees and back: one large crystal and a few round its foot."""
    pick = config.fdm_pick
    flat = A(1, 1, 0)
    spots = [(_shoulder(k) * 0.6 + A(ARMS[k][1]) * 0.4, _n(A(0, 0, 1.0) + t * _n(A(ARMS[k][1]) * flat)), s) for k, t, s in (("right", 0.1, 1.25), ("left", 0.3, 1.15), ("rear", -0.2, 1.15))]
    spots += [(A(kn), _n(_n(A(kn) * flat) * t + A(0, 0, 1.0)), 1.0) for (_h, kn, _f), t in zip(LEGS, (1.3, 0.8, 0.8))]
    spots += [(BODY.p((0, 0, w)), BODY.R @ _n(A(math.cos(a), math.sin(a), 0.7)), s) for a, w, s in ((1.75, 5.6, 1.35), (-2.35, 5.6, 1.2), (0.0, 5.0, 1.1))]
    for c, d, s in spots:
        p = f.surface_point(c, d, 9.0)
        if p is None:
            continue
        M = axes(d)
        a0 = rng.uniform(0, 6)
        for j in range(5):
            o = 0 if j == 0 else M @ A(math.cos(a0 + 1.57 * j), math.sin(a0 + 1.57 * j), 0)
            v = _n(d + 0.62 * o)
            q = p + o * 0.7 * s - v * 0.9
            ln = s * (3.3 if j == 0 else rng.uniform(1.7, 2.5)) + 0.6
            f.add(crystal(q, v, max(pick(0.48, 0.72), s * (0.56 if j == 0 else 0.4)), ln, rng.uniform(0, 1)), k=0.03)


def _foot(f, ft, out):
    ft = A(ft)
    pick = config.fdm_pick
    a0 = math.atan2(out[1], out[0])
    for t in (-0.72, 0.0, 0.72):
        o = A(math.cos(a0 + t), math.sin(a0 + t), 0)
        b = A(ft[0], ft[1], 1.45) + o * 1.0
        f.add(_limb([b, b + o * 1.3 + A(0, 0, 0.1), b + o * 2.0 - A(0, 0, 0.45)], [1.15, 0.98, 0.72], 5), k=0.25)
        f.add(_limb([b + o * 1.75 - A(0, 0, 0.1), b + o * 2.7 - A(0, 0, 0.2), b + o * 3.35 - A(0, 0, 0.75)], [0.66, 0.52, pick(0.32, 0.56)], 5), k=0.04)


def _talon(f, base, tip, bulge, s=1.0):
    """Finger of rock, two joints, and a hooked claw ending at tip."""
    base, tip, bulge = A(base), A(tip), A(bulge)
    pick = config.fdm_pick
    m1 = base * 0.66 + tip * 0.34 + bulge * 0.85
    m2 = base * 0.36 + tip * 0.64 + bulge
    f.add(_limb([base, m1], [0.95 * s, 0.76 * s], 3), k=0.2)
    f.add(Sphere(m1, 0.84 * s), k=0.08)
    f.add(_limb([m1, m2], [0.7 * s, 0.6 * s], 3), k=0.05)
    f.add(_limb([m2, m2 * 0.45 + tip * 0.55 + bulge * 0.18, tip], [0.66 * s, 0.5 * s, pick(0.31, 0.56)], 5), k=0.05)


def _mouth(f, rng, seed):
    pick = config.fdm_pick
    n1 = Noise3(1.4, seed + 30)
    L = Local(MOUTH, BODY.R)
    lip = lambda a: 0.9 * math.cos(3 * a - math.pi / 2)  # noqa: E731

    def hole(X, Y, Z):
        x, y, w = _loc(L, X, Y, Z)
        r = np.sqrt(x * x + y * y)
        R = np.interp(w, (-6, -3, -0.5, 1.6), (1.6, 2.6, 3.25, 3.7)) + 0.16 * np.sin(4.2 * w + n1(X, Y, Z))
        return smax(r - R, -5.0 - w, 0.8) * 0.8
    f.sub(Func(hole, L.c - 6.2, L.c + 6.2), k=0.35)
    N = 36
    P = [L.p((3.85 * math.cos(a), 3.85 * math.sin(a), lip(a) + 0.1)) for a in np.linspace(0, 2 * math.pi, N + 1)]
    f.add(_limb(P, [0.78 + 0.2 * abs(math.sin(9 * t + 0.6 * math.sin(4 * t))) for t in np.linspace(0, 2 * math.pi, 145)], 4), k=0.3)
    for j in range(23):  # creases across the lips
        a = 2 * math.pi * (j + rng.uniform(-0.25, 0.25)) / 23
        c, o = L.p((3.85 * math.cos(a), 3.85 * math.sin(a), lip(a) + 0.1)), L.R @ A(math.cos(a), math.sin(a), 0)
        f.sub(_limb([c + o * 1.05 - L.R[:, 2] * 0.5, c + o * 0.75 + L.R[:, 2] * 0.75, c - o * 0.3 + L.R[:, 2] * 1.0], [0.12, pick(0.26, 0.3), 0.12], 4), k=0.2)
    for m, R, ln, r, dz, up in ((18, 3.45, 1.75, 0.46, 0.35, 0.95), (13, 3.0, 1.35, 0.42, -1.05, 0.55)):
        if config.FDM:
            m = m * 2 // 3
        for j in range(m):
            a = 2 * math.pi * (j + rng.uniform(-0.15, 0.15)) / m
            o = L.R @ A(math.cos(a), math.sin(a), 0)
            p = L.p((R * math.cos(a), R * math.sin(a), lip(a) * (1 if dz > 0 else 0.6) + dz))
            d = _n(L.R[:, 2] * up - o * 0.75)
            n = ln * rng.uniform(0.8, 1.2)
            f.add(_limb([p - d * 0.5, p + d * n * 0.5, p + d * n * 0.95 + L.R[:, 2] * 0.15], [max(r, pick(0, 0.6)), max(r * 0.85, pick(0, 0.55)), pick(0.29, 0.54)], 4), k=0.08)


def _eyes(f):
    """Three, each in a brow of rock."""
    aim = ((-90, _n(A(0.5, -1.0, 0.1))), (30, _n(A(0.8, 0.45, 0.15))), (150, _n(A(-0.7, 0.75, 0.1))))
    for ang, look in aim:
        a = math.radians(ang)
        o = BODY.R @ A(math.cos(a), math.sin(a), 0)
        c = BODY.p((0, 0, 9.6))
        p = f.surface_point(c, o, 9.0)
        f.add(Ellipsoid(p - o * 0.7, (2.6, 2.3, 1.4), axes(o, (0, 0, 1.0))), k=0.5)
        _eye(f, p - o * 0.35, _n(o + look * 0.8), 1.75)
        S = np.cross(o, BODY.R[:, 2])
        for t in (-1.0, -0.33, 0.33, 1.0):  # brow: four slabs
            q = p + S * t * 2.05 + BODY.R[:, 2] * (2.3 - 0.6 * t * t) + o * (0.3 - 0.35 * t * t)
            f.add(Box(q, (0.82, 0.6, 0.95), 0.12, np.stack([S, BODY.R[:, 2], -o], 1) @ rot_matrix(18, 0, 16 * t)), k=0.08)


# ------------------------------------------------------------------ what it holds
_d = _n(A(0.50, -0.12, -0.86))
_x = _n(A(0.86, 0.05, 0.5) - _d * float(A(0.86, 0.05, 0.5) @ _d))
BOX = Local(MOUTH + A(-2.7, 0.9, 8.2), np.stack([_x, np.cross(_d, _x), _d], 1))  # local z: out of its mouth; +y is the back


def _strongbox(f):
    pick = config.fdm_pick
    L = BOX
    e = A(3.2, 2.1, 1.75)
    f.add(L.box((0, 0, 0), e, 0.15), k=0.05)
    f.sub(L.box((0, 0, 1.2), (e[0] - pick(0.75, 1.1), e[1] - pick(0.75, 1.1), 1.7), 0.1), k=0.04)
    for z in (-0.6, 0.55):  # planks
        for s in (-1, 1):
            f.sub(L.cone((-3.2, s * (e[1] + 0.06), z), (3.2, s * (e[1] + 0.06), z), 0.15), k=0.04)
            f.sub(L.cone((s * (e[0] + 0.06), -2.1, z), (s * (e[0] + 0.06), 2.1, z), 0.15), k=0.04)
    for y in (-0.7, 0.7):
        f.sub(L.cone((-3.2, y, -e[2] - 0.06), (3.2, y, -e[2] - 0.06), 0.15), k=0.04)
    # lid, hanging open from the back edge
    M = L.R @ rot_matrix(-14, 0, 0)
    H = Local(L.p((0, e[1] * (1 if L.R[1, 1] > 0 else -1), e[2])), M)
    sy = 1 if L.R[1, 1] > 0 else -1
    f.add(H.box((0, sy * 0.25, 2.0), (3.2, pick(0.42, 0.6), 2.0), 0.15), k=0.12)
    for x in (-2.1, 2.1):  # iron straps with studs
        f.add(L.box((x, 0, 0), (0.42, e[1] + 0.22, e[2] + 0.02), 0.1), k=0.03)
        f.sub(L.box((x, 0, 1.4), (0.6, e[1] - pick(0.75, 1.1), 1.6), 0.1), k=0.02)
        f.add(L.box((x, 0, -0.2), (0.42, e[1] - 0.1, e[2]), 0.1), k=0.03)
        f.add(H.box((x, sy * 0.25, 2.0), (0.42, pick(0.62, 0.8), 2.02), 0.1), k=0.03)
        for z in (-1.1, 0.0, 1.1):
            f.add(L.sphere((x, -sy * (e[1] + 0.24), z), 0.23), k=0.03)
            f.add(L.sphere((x, z, -e[2] - 0.05), 0.25), k=0.03)
    f.add(L.box((0, -sy * (e[1] + 0.1), 0.95), (0.62, 0.3, 0.72), 0.12), k=0.03)
    f.sub(L.sphere((0, -sy * (e[1] + 0.42), 0.85), 0.24), k=0.03)


def _pour(f, rng):
    """The stream of coins, and the gullet full of them."""
    a, b = BOX.p((0.7, 0, 0.9)), MOUTH + BODY.R @ A(-0.1, 0.1, -2.6)
    pts = [a, a * 0.7 + b * 0.3 + A(0.55, 0, 0.6), a * 0.35 + b * 0.65 + A(0.45, 0, 0.3), b]
    f.add(_limb(pts, [1.05, 0.72, 0.66, 1.1], 6), k=0.1)
    f.add(BOX.ell((0.4, 0, 0.9), (2.3, 1.35, 0.9)), k=0.1)
    f.add(Ellipsoid(MOUTH - BODY.R[:, 2] * 3.4, (2.9, 2.9, 1.9), BODY.R), k=0.1)
    q = np.stack([np.interp(np.linspace(0, 1, 60), np.linspace(0, 1, 4), [p[i] for p in pts]) for i in range(3)], 1)
    for i in range(72):
        c = q[int(i * 59 / 71)]
        o = _n(np.cross(rng.normal(0, 1, 3), b - a))
        w = 0.72 + 0.55 * abs(i / 72 - 0.45)
        _coin(f, c + o * w * rng.uniform(0.8, 1.25), _n(o + rng.normal(0, 0.38, 3)), rng)
    for _ in range(24):
        x, y = rng.uniform(-2.2, 2.2, 2)
        if math.hypot(x, y) < 2.4:
            _coin(f, MOUTH + BODY.R @ A(x, y, -1.5 - 0.1 * (x * x + y * y)), BODY.R @ _n(A(x * 0.2, y * 0.2, 1) + rng.normal(0, 0.3, 3)), rng)
    for _ in range(20):
        x, y = rng.uniform(-2.2, 2.2), rng.uniform(-1.2, 1.2)
        _coin(f, BOX.p((x, y, 1.55 - 0.12 * x * x)), BOX.R @ _n(A(0, 0, 1.0) + rng.normal(0, 0.4, 3)), rng)


def _crown(f, c, up):
    pick = config.fdm_pick
    L = Local(A(c), axes(_n(up), (0, 1.0, 0)))
    R = 1.85

    def band(X, Y, Z):
        x, y, w = _loc(L, X, Y, Z)
        a = np.arctan2(y, x)
        top = 0.75 + 1.5 * (1 - np.abs(((a / (2 * math.pi) * 7) % 1) - 0.5) * 2) ** 1.2
        return smax(np.abs(np.sqrt(x * x + y * y) - R - 0.1 * w) - pick(0.35, 0.6), np.maximum(w - top, -0.7 - w), 0.12) * 0.7
    f.add(Func(band, L.c - 3.2, L.c + 3.2), k=0.04)
    f.add(Torus(L.p((0, 0, -0.5)), L.R[:, 2], R, pick(0.46, 0.6)), k=0.04)
    for j in range(7):
        a = 2 * math.pi * (j + 0.5) / 7
        f.add(L.sphere(((R + 0.22) * math.cos(a), (R + 0.22) * math.sin(a), 2.15), pick(0.4, 0.52)), k=0.08)
        if not config.FDM:
            f.add(L.sphere(((R + 0.35) * math.cos(a), (R + 0.35) * math.sin(a), 0.35), 0.26), k=0.03)


GRIP = A(6.4, -6.5, 23.0)     # where the talons have the tail


def _kobold(f, seed):
    """Upside down, both arms round the gem, kicking."""
    pick = config.fdm_pick
    n1 = Noise3(0.45, seed + 60)
    skin = lambda X, Y, Z: pick(0.09, 0.0) * n1(X, Y, Z)  # noqa: E731
    hip, ch, nk = A(6.2, -7.2, 17.0), A(5.9, -7.4, 14.3), A(5.7, -7.7, 12.9)
    f.add(_limb([GRIP + A(0.5, 0.2, 2.0), GRIP + A(0.1, 0, 0.9), GRIP, A(7.1, -6.7, 20.9), A(6.0, -6.5, 19.0), hip], [pick(0.33, 0.54), pick(0.45, 0.54), 0.54, 0.6, 0.72, 1.0], 7), k=0.1)
    f.add(Displace(_limb([hip, hip * 0.5 + ch * 0.5, ch], [1.12, 1.02, 1.3], 5), skin, 0.1), k=0.25)
    f.add(_limb([ch, nk], [0.95, 0.72], 3), k=0.25)
    for j in range(5):  # belly scutes are on the far side; spines down the back
        q = hip * (1 - j / 4) + ch * (j / 4)
        f.add(_limb([q + A(0, 0.7, 0), q + A(0, 1.55, -0.25)], [0.45, pick(0.3, 0.48)], 2), k=0.08)
    # belt and loincloth fallen the wrong way
    f.add(Torus(hip + A(0, 0, -0.5), _n(ch - hip), 1.08, pick(0.27, 0.36)), k=0.04)
    f.add(_limb([hip + A(-0.1, -1.05, -0.4), hip + A(-0.2, -1.4, -1.2), hip + A(-0.4, -1.3, -2.0)], [0.55, 0.6, pick(0.42, 0.5)], 4), k=0.06)
    # head: crown down, snout to the viewer
    fw, up = _n(A(-0.35, -0.9, 0.22)), None
    up = _n(A(0, 0.12, -1.0) - fw * float(A(0, 0.12, -1.0) @ fw))
    H = Local(nk + A(-0.1, -0.35, -1.35), np.stack([np.cross(-fw, up), -fw, up], 1), 1.16)  # local -y ahead, z the crown
    f.add(H.ell((0, 0.1, 0.1), (1.12, 1.25, 1.0)), k=0.3)
    f.add(H.box((0, -1.35, -0.12), (0.62, 0.95, 0.34), 0.28), k=0.35)
    f.add(H.box((0, -1.05, -0.82), (0.5, 0.85, pick(0.28, 0.5)), 0.24, rot_matrix(12, 0, 0)), k=0.15)
    if not config.FDM:
        f.sub(H.cone((-0.75, -2.0, -0.5), (0.75, -2.0, -0.5), 0.13), k=0.05)
    for s in (-1, 1):
        f.add(H.sphere((s * 0.4, -2.1, 0.12), 0.24), k=0.12)
        f.add(H.sphere((s * 0.68, -0.72, 0.42), 0.44), k=0.04)
        f.sub(H.sphere((s * 0.86, -1.1, 0.46), 0.17), k=0.03)
        f.add(_limb([H.p((s * 0.35, -1.05, 0.8)), H.p((s * 0.95, -0.55, 0.88))], [pick(0.27, 0.42), pick(0.3, 0.42)], 3), k=0.08)
        f.add(_limb([H.p((s * 0.6, 0.55, 0.65)), H.p((s * 0.85, 1.35, 1.2)), H.p((s * 0.85, 2.0, 1.95))], [0.48, pick(0.42, 0.5), pick(0.3, 0.52)], 5), k=0.1)
        f.add(_limb([H.p((s * 0.9, 0.35, -0.1)), H.p((s * 1.65, 0.9, 0.05))], [0.5, pick(0.32, 0.52)], 3), k=0.12)
    # the gem and the arms
    gem = ch + A(-0.35, -2.05, 0.2)
    f.add(brilliant(gem, (-0.25, -0.9, 0.4), 1.6), k=0.02)
    for s, el in ((-1, A(-2.0, -0.9, 0.9)), (1, A(1.9, -1.0, 0.5))):
        sh = ch + A(s * 1.05, -0.25, -0.35)
        e = ch + el
        w = gem + A(s * 1.45, -0.35, 0.5 if s < 0 else -0.5)
        f.add(_limb([sh, e], [0.62, pick(0.48, 0.54)], 4), k=0.2)
        f.add(_limb([e, w], [pick(0.5, 0.54), pick(0.4, 0.54)], 4), k=0.1)
        for j in (-1, 0, 1):
            q = w + A(0, 0, j * pick(0.42, 0.5))
            f.add(_limb([w, q + A(-s * 0.2, -0.35, 0), q + A(-s * 0.75, -0.5, 0)], [pick(0.32, 0.5), pick(0.31, 0.5), pick(0.29, 0.5)], 4), k=0.04)
    # legs
    for hp, kn, an, toe in ((A(0.75, 0, 0.2), A(2.6, -0.6, 1.2), A(3.1, 0.3, 3.1), A(0.2, -0.75, 0.7)), (A(-0.75, -0.1, 0.1), A(-2.4, -1.1, 1.5), A(-2.9, -0.2, 3.2), A(-0.45, -0.7, 0.6))):
        hp, kn, an, toe = hip + hp, hip + kn, hip + an, _n(toe)
        f.add(_limb([hp, hp * 0.5 + kn * 0.5, kn], [0.85, 0.8, 0.56], 4), k=0.2)
        f.add(_limb([kn, kn * 0.6 + an * 0.4, an], [0.54, 0.56, pick(0.4, 0.54)], 4), k=0.1)
        S = _n(np.cross(toe, an - kn))
        f.add(_limb([an, an + toe * 0.9], [0.5, 0.55], 3), k=0.15)
        for j in (-1, 0, 1):
            b = an + toe * 0.8
            f.add(_limb([b, b + toe * 0.7 + S * j * 0.5, b + toe * 1.25 + S * j * 0.62 - _n(an - kn) * 0.15], [pick(0.42, 0.54), pick(0.36, 0.54), pick(0.28, 0.54)], 4), k=0.06)


def _hands(f):
    # right: round the end of the strongbox
    sy = 1 if BOX.R[1, 1] > 0 else -1
    palm = _palm("right")
    _talon(f, palm, BOX.p((-0.5, -sy * 2.35, -0.6)), BOX.R @ A(-0.7, -sy * 1.5, 0), 0.95)
    _talon(f, palm, BOX.p((-0.2, 0.3, -2.15)), BOX.R @ A(-0.7, 0, -1.2), 0.95)
    _talon(f, palm, BOX.p((-0.7, sy * 2.35, -0.3)), BOX.R @ A(-0.7, sy * 1.5, 0), 0.95)
    # left: pinching the tail
    palm = _palm("left")
    _talon(f, palm, GRIP + A(-0.5, -0.45, -0.1), A(0.5, -0.9, 0.95), 0.9)
    _talon(f, palm, GRIP + A(-0.75, 0.3, 0.6), A(-0.4, 0.5, 1.3), 0.9)
    _talon(f, palm, GRIP + A(0.45, -0.25, -0.6), A(0.9, -0.7, -0.6), 0.9)
    # rear: the crown hangs on its talons
    palm = _palm("rear")
    c, up = A(5.0, 3.6, 26.2), _n(A(0.3, -0.35, 1.0))
    _crown(f, c, up)
    back = _n(palm - c)
    _talon(f, palm, c + back * 1.0 + A(0, 0, -0.9), A(0, 0.2, 2.6), 0.9)
    _talon(f, palm, c + A(-1.7, 0.5, -0.5), A(-1.0, 0.2, 0.0), 0.9)
    _talon(f, palm, c + A(1.6, 0.8, -1.1), A(1.0, 0.2, -0.2), 0.9)


def build(seed=1973):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    D = META["diam"]
    f, g = new_field(D, 33.0, 0.09), new_field(D, 14.0, 0.09)
    _floor(g, seed)
    _hoard(g, rng, seed)
    _mass(f)
    _crust(f, rng)
    _crystals(f, rng)
    for (_h, _k, ft), out in list(zip(LEGS, ((0.05, -1.0), (0.75, 0.65))))[:2]:
        _foot(f, ft, out)
    _eyes(f)
    _mouth(f, rng, seed)
    HEAD_TOP = float(MOUTH[2] + 1.3)
    _strongbox(f)
    _pour(f, rng)
    _hands(f)
    _kobold(f, seed)
    X, Y, Z = g.grid()
    R_top = base_dims(D)[2]
    g.d = smax(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15 + 0.1 * np.clip(Z, 0, 6)), 0.2).astype(np.float32)
    merge(f, g, 0.1)
    return finish(f, D, 0.011)


def measure_height(m):
    """Top of the lips (arms and what they hold excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/xorn.py",
#  "items": [
#   {"id": "detail:xorn", "name": "Xorn", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/xorn.jpg", "hp": 73, "armor_class": 19, "challenge": 5.0, "stat_block": "Xorn (SRD 5.1)", "engraved": "HP 73",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["underdark"],
#     "features": ["crown mouth", "crystals", "emerging from stone", "kobold thief", "stony hide", "three arms", "three eyes", "three legs"],
#     "gear": ["coins", "crown", "gem", "goblet", "sack", "strongbox", "sword"],
#     "pose": ["pouring a strongbox of coins into its mouth, a kobold thief held up by the tail"],
#     "race": ["xorn"],
#     "resistance": ["piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
