"""Kusarikku (bull-man), Medium, 25 mm base: the bull-man of Mesopotamian myth, a protective spirit of doorways, locked
in the lion contest that Akkadian cylinder seals show him in.

Detail pass, sculpted from scratch:
- Pose: braced on his bull's legs against a lion that has reared up at him. His left hand is clenched in the mane under its
  jaw and forces the head back; his right has caught its foreleg by the wrist. As on the seals, his face is turned to the viewer.
- Bull-man: a man's muscled trunk and arms on shaggy bull's haunches with high hocks and cloven hooves; crescent horns,
  bull's ears, a squared beard in rows of ringlets, three curls of hair at each side of the face, a triple belt, arm rings
  and bracelets, and a lashing tail.
- Lion: roaring, with a mane of separate locks, ribs, spread claws and a tufted tail; one forepaw is hooked over his shoulder.
- Base: temple paving with a threshold of carved rosettes, his snapped lance and a toppled offering jar spilling grain.
In FDM the locks, fingers, horns and tails are thicker, the curls fewer, and the grain is a plain heap.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Sphere, rot_matrix, smax
from detailed import lion
from detailed.bodyfur import LockFur
from detailed.canine import FlatCone, _basis, _n, fur_pass, paw_ops
from detailed.folk import Torus
from detailed.lamassu import Curl, _hoof, _rosette
from detailed.nemean_lion import _limb, _lock
from detailed.yokai_kit import finish, ground, lay, new_field

META = {"name": "Kusarikku", "diam": 25.0, "size": "M", "height": 25.0, "color": (206, 166, 122)}
TAGS = {"category": "monster", "race": "kusarikku", "creature_type": "celestial", "role": "guardian",
        "weapons": ["lance"], "gear": ["belt", "bracelets", "broken lance", "offering jar"], "armor": "none",
        "features": ["bull horns", "bull ears", "bull legs", "hooves", "tail", "beard", "lion"],
        "pose": "wrestling a rearing lion, one hand at its throat"}
HEAD_TOP = None


def A(*v):
    return np.array(v, float)


PEL = Local((-4.7, 1.1, 10.9), rot_matrix(6, 0, 58))
CH = Local((-3.9, 0.6, 15.9), rot_matrix(15, 4, 40))
HD = Local((-3.0, -0.9, 22.5), rot_matrix(9, 7, 14), 1.04)
SH_R, EL_R, WR_R = CH.p((-3.3, 0.2, 2.4)), A(-7.0, -5.5, 14.4), A(-2.7, -6.0, 13.2)
SH_L, EL_L, WR_L = CH.p((3.3, 0.2, 2.4)), A(1.3, 4.2, 15.0), A(1.7, 0.9, 15.3)
# the lion
L_PEL, L_CH = A(7.4, 1.8, 6.4), A(5.0, 1.0, 12.4)
LH = Local((4.0, -0.7, 17.9), rot_matrix(-22, -8, -38), 1.12)
L_SH, L_EL, L_WR = A(4.5, -1.4, 12.6), A(2.5, -4.4, 10.9), A(-1.1, -6.0, 12.7)


# ------------------------------------------------------------------ the bull-man
def _trunk():
    ops = []

    def E(L, c, r, k, R=None):
        ops.append(("add", L.ell(c, r, R), k))
    E(PEL, (0, 0.2, 0.2), (2.5, 2.0, 2.0), 0.0)
    ops.append(("add", _limb([PEL.p((0, 0, 0.6)), PEL.p((0, -0.1, 2.6)), CH.p((0, 0.1, -1.0))], [2.1, 1.95, 2.1]), 0.9))
    E(CH, (0, 0.1, 0.3), (2.95, 1.95, 2.7), 0.9)
    E(CH, (0, 0.5, 2.4), (3.3, 1.35, 1.25), 0.8)
    ops.append(("add", _limb([CH.p((0, 0.7, 2.2)), CH.p((0, 0.1, 4.0)), HD.p((0, 0.7, -0.8))], [1.8, 1.5, 1.35]), 0.7))
    for sx in (-1, 1):
        E(CH, (sx * 1.5, -1.2, 1.6), (1.62, 0.85, 1.15), 0.3, rot_matrix(-14, sx * 16, 0))  # pectoral
        E(CH, (sx * 2.35, 0.4, -0.4), (0.9, 1.3, 2.3), 0.45, rot_matrix(0, sx * 12, 0))  # flank
        E(CH, (sx * 1.6, 1.5, 1.0), (1.1, 0.65, 1.6), 0.3, rot_matrix(0, sx * 18, 0))  # shoulder blade
        E(CH, (sx * 0.8, 1.35, -2.2), (0.75, 0.6, 2.4), 0.45)  # along the spine
        ops.append(("add", _limb([CH.p((sx * 0.7, 0.6, 4.1)), CH.p((sx * 2.0, 0.5, 3.2)), CH.p((sx * 3.3, 0.3, 2.6))], [0.8, 0.9, 0.8]), 0.45))
    return ops


def _belly(f):
    """Belly muscles and the saw-tooth muscles of the flank, seated on the finished trunk."""
    todo = []
    for sx in (-1, 1):
        for z, w in ((-0.75, 0.8), (-1.8, 0.78), (-2.85, 0.72)):
            todo.append(((sx * 0.72, 0, z), (0, -1, 0), (0.72, 0.42, 0.52), 0.16))
        for i in range(4):
            todo.append(((0, 0, 0.35 - 0.72 * i), (sx, -0.62 + 0.05 * i, 0), (0.42, 0.75, 0.27), 0.18))
    seats = [(f.surface_point(CH.p(c), CH.R @ _n(A(*d)), 4.0), CH.R @ _n(A(*d)), rad, k) for c, d, rad, k in todo]
    for p, d, rad, k in seats:
        if p is None:
            continue
        up = CH.R @ A(0, 0, 1)
        M = _basis(up, d)
        if rad[1] > 0.5:  # slanting down and forward
            a = np.cross(up, d)
            a = a * (1 if (CH.R.T @ a)[1] < 0 else -1)
            f.add(_limb([p - a * 0.55 + up * 0.3 - d * 0.12, p + a * 0.45 - up * 0.2 - d * 0.14], [0.3, 0.34], 3), k=k)
        else:
            f.add(Ellipsoid(p - d * 0.2, rad, M), k=k)


def _arm(sh, el, wr):
    u, v = _n(el - sh), _n(wr - el)
    out = _n(np.cross(u, v))
    front = _n(np.cross(out, u))
    return [("add", Ellipsoid(sh + u * 0.5, (1.35, 1.4, 1.85), _basis(u, front)), 0.35),
            ("add", _limb([sh, el], [1.05, 0.76]), 0.4),
            ("add", Ellipsoid(sh + (el - sh) * 0.6 + front * 0.42, (0.82, 0.82, 1.45), _basis(u, front)), 0.18),
            ("add", Ellipsoid(sh + (el - sh) * 0.55 - front * 0.45, (0.8, 0.7, 1.65), _basis(u, front)), 0.2),
            ("add", Sphere(el - front * 0.12, 0.74), 0.2),
            ("add", _limb([el, el + (wr - el) * 0.35, wr], [0.8, 0.95, 0.6]), 0.3),
            ("add", Ellipsoid(el + v * 1.3 + out * 0.3, (0.78, 0.86, 1.45), _basis(v, front)), 0.2),
            ("add", Ellipsoid(el + v * 1.4 - out * 0.38, (0.6, 0.7, 1.4), _basis(v, front)), 0.2)]


# hip, stifle, hock, fetlock, hoof heading
LEGS = {-1: (PEL.p((-1.5, 0.2, -0.3)), A(-4.6, -2.7, 7.0), A(-8.6, -2.6, 4.7), A(-7.7, -3.3, 2.35), 40),
        1: (PEL.p((1.5, 0.0, -0.3)), A(0.2, 2.1, 8.4), A(-1.4, 3.4, 4.6), A(-0.1, 2.5, 2.4), 62)}


def PT():
    """Radius at the point of a lock."""
    return config.fdm_pick(0.31, 0.58)


def _bull_leg(hp, st, hk, fl):
    t, s = _n(st - hp), _n(hk - st)
    back = _n(np.cross(np.cross(t, s), t))
    c = _n(fl - hk)
    return [("add", _limb([hp, (hp + st) / 2, st], [2.1, 1.95, 1.2]), 0.6),
            ("add", Ellipsoid(hp * 0.55 + st * 0.45 + back * 0.55, (1.55, 1.75, 2.7), _basis(t, back)), 0.5),
            ("add", Sphere(st, 1.12), 0.3),
            ("add", _limb([st, st * 0.6 + hk * 0.4, hk], [1.2, 1.15, 0.72]), 0.4),
            ("add", Ellipsoid(st * 0.65 + hk * 0.35 - t * 0.1, (0.85, 1.0, 1.6), _basis(s, back)), 0.3),
            ("add", Sphere(hk - c * 0.25, 0.8), 0.2),
            ("add", _limb([hk, fl], [0.68, 0.6]), 0.3), ("add", Sphere(fl, 0.78), 0.25)]


def _wrap_hand(f, c, axis, palm, r, wr, n=4, thumb=1):
    """A fist round a limb of radius r at c: `palm` points from the palm to the limb, the fingers stack along `axis`."""
    axis = _n(axis)
    palm = _n(palm - axis * (palm @ axis))
    side = np.cross(axis, palm)
    q = config.r_feature
    o = c - palm * (r + 0.35)
    f.add(_limb([wr, o], [0.6, 0.66], 2), k=0.2)
    f.add(Ellipsoid(o, (0.55, 1.05, 0.95), np.stack([palm, axis, np.cross(palm, axis)], 1)), k=0.2)
    at = lambda a, h, e: c + (-palm * math.cos(a) + side * math.sin(a)) * (r + e) + axis * h  # noqa: E731
    for i in range(n):
        h = (i - (n - 1) / 2) * 0.55
        f.add(_limb([at(math.radians(a), h, 0.16 + 0.08 * (a in (55, 115))) for a in (20, 55, 85, 115, 165)], [q(0.33), q(0.33), q(0.31), q(0.31), q(0.27)], 3), k=0.05)
    for h, e in ((0.95 * thumb, 0.2),):
        f.add(_limb([at(math.radians(-a), h * g, e) for a, g in ((10, 0.8), (50, 1.0), (100, 0.75))], [0.4, q(0.35), q(0.28)], 3), k=0.08)


def _throat_hand(f):
    """His left hand sunk in the mane under the lion's jaw, fingers spread round the near side of its throat."""
    q = config.r_feature
    o = A(4.6, 0.3, 15.2)
    at = lambda a, z, e: f.surface_point(o + A(0, 0, z), A(-math.cos(math.radians(a)), -math.sin(math.radians(a)), 0), 4.5) + A(-math.cos(math.radians(a)), -math.sin(math.radians(a)), 0) * e  # noqa: E731
    palm = at(-8, 0.0, 0.3)
    fingers = [[at(a, z0 + dz * i, e) for i, (a, e) in enumerate(((4, 0.35), (22, 0.42), (39, 0.3), (54, 0.02)))]
               for z0, dz in ((0.75, 0.12), (0.22, 0.0), (-0.32, -0.08), (-0.85, -0.2))]
    thumb = [at(a, z, e) for a, z, e in ((-8, 0.6, 0.3), (2, 1.35, 0.4), (16, 1.75, 0.2))]
    f.add(_limb([WR_L, palm], [0.62, 0.7], 2), k=0.2)
    f.add(Ellipsoid(palm, (0.55, 0.95, 1.1), rot_matrix(0, 0, -8)), k=0.45)
    for F in fingers:
        f.add(_limb(F, [q(0.34), q(0.34), q(0.32), q(0.28)], 4), k=0.05)
        f.add(Sphere(F[1], q(0.34) + 0.04), k=0.05)
    f.add(_limb(thumb, [0.42, q(0.36), q(0.3)], 4), k=0.06)


def _skull(f):
    L, rf = HD, config.r_feature
    E = lambda c, r, R=None: L.ell(c, r, R)  # noqa: E731
    lim = lambda pts, rs: _limb([L.p(p) for p in pts], [r * L.s for r in rs])  # noqa: E731
    ops = [("add", E((0, 0.3, 0.35), (1.62, 1.75, 1.75)), 0.3), ("add", E((0, -0.65, -0.65), (1.3, 1.15, 1.35)), 0.35)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 0.8, -1.35, -0.55), (0.52, 0.45, 0.45)), 0.22), ("sub", E((sx * 0.64, -1.85, 0.1), (0.5, 0.34, 0.3)), 0.12)]
    ops += [("add", lim([(0, -1.6, 0.4), (0, -1.98, -0.15), (0, -2.15, -0.52)], [0.24, 0.26, 0.34]), 0.1)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 0.27, -1.93, -0.58), (0.22, 0.25, 0.2)), 0.06),
                ("add", E((sx * 0.64, -1.52, 0.08), (0.42, 0.34, 0.29)), 0.02),
                ("add", lim([(sx * 0.24, -1.72, 0.05), (sx * 0.62, -1.88, 0.32), (sx * 1.1, -1.52, 0.08)], [0.15, 0.16, 0.13]), 0.04),
                ("add", lim([(sx * 0.24, -1.72, 0.02), (sx * 0.64, -1.82, -0.2), (sx * 1.1, -1.52, 0.06)], [0.12, 0.13, 0.12]), 0.04),
                ("add", lim([(sx * 0.08, -1.86, 0.4), (sx * 0.55, -1.86, 0.66), (sx * 1.25, -1.45, 0.52)], [0.24, 0.25, 0.18]), 0.06),  # brow
                ("add", lim([(sx * 0.05, -2.1, -0.95), (sx * 0.6, -2.02, -1.06), (sx * 1.15, -1.72, -1.12), (sx * 1.3, -1.7, -0.8)], [0.24, 0.27, 0.24, 0.17]), 0.05)]
    ops += [("add", lim([(-0.4, -1.88, -1.32), (0, -1.98, -1.36), (0.4, -1.88, -1.32)], [0.16, 0.2, 0.16]), 0.04)]
    f.apply_ops(ops)
    if not config.FDM:
        for sx in (-1, 1):
            f.sub(L.sphere((sx * 0.62, -1.9, 0.08), 0.12), k=0.03)

    # squared beard on the chest, five rows of ringlets
    def beard(X, Y, Z):
        d = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (sum(L.R[a, i] * d[a] for a in range(3)) / L.s for i in range(3))
        v = -z - 1.35
        w = 1.35 + 0.1 * v
        return smax(smax(np.abs(x) - w, np.abs(y + 1.15 + 0.12 * v - 0.18 * x * x) - 0.62, 0.35), np.abs(v - 1.5) - 1.95, 0.3) * 0.8 * L.s
    f.add(Func(beard, L.c - 5.6, L.c + 4.0), k=0.12)
    r = config.fdm_pick(0.4, 0.5)
    for i in range(5):
        v = -0.1 + 0.72 * i
        n = config.fdm_pick(5, 4)
        for j in range(n):
            x = (j - (n - 1) / 2) * (0.6 + 0.045 * v) * (4 / (n - 1))
            f.add(Curl(L.p((x, -1.8 - 0.12 * v + 0.18 * x * x, -1.45 - v)), L.R @ A(0.25 * x, -1, -0.1), r * L.s, 1 if x > 0 else -1, j + i, flat=0.75), k=0.04)
    for sx in (-1, 1):
        for i, (x, y, z) in enumerate(((1.32, -1.25, -1.15), (1.5, -0.9, -0.55))):  # whiskers up to the ears
            f.add(Curl(L.p((sx * x, y, z)), L.R @ A(sx, -0.8, 0), r * L.s, sx, i), k=0.05)
        # the three big curls at each side of the face
        for i, (x, y, z, q) in enumerate(((2.0, -0.1, -0.75, 0.68), (2.3, -0.2, -1.95, 0.78), (2.5, -0.35, -3.25, 0.85))):
            f.add(L.cone((sx * 1.5, 0.4, z + 0.8), (sx * x, y + 0.3, z), 0.55), k=0.2)
            f.add(Curl(L.p((sx * x, y, z)), L.R @ A(sx * 0.75, -1, 0), q * L.s, sx, 0.0, flat=0.8), k=0.06)
    # hair: a cap of waves, a fringe of small curls, a fall down the nape
    f.add(E((0, 0.45, 0.6), (1.78, 1.8, 1.72)), k=0.1)
    for sx in (-1, 1):  # the mass under the locks
        f.add(lim([(sx * 0.6, 0.9, 1.2), (sx * 0.72, 1.75, 0.2), (sx * 0.78, 1.95, -1.6), (sx * 0.7, 1.9, -3.5)], [1.15, 1.2, 1.15, 0.75]), k=0.3)
    for i in range(-3, 4):
        x = i * 0.43
        f.add(Curl(L.p((x, -1.5 + 0.22 * x * x, 1.05 - 0.05 * x * x)), L.R @ A(0.5 * x, -1, 0.35), config.fdm_pick(0.35, 0.45) * L.s, 1 if i > 0 else -1, i), k=0.12)
    for i in range(-5, 6):  # locks combed back over the crown and down the nape
        x, u = 0.33 * i, abs(i) / 5
        Q = [(x * 0.75, -1.15 + 0.5 * u, 2.0 - 0.35 * u), (x * 1.1, 0.4, 2.5 - 0.65 * u * u), (x * 1.2, 2.15 - 0.5 * u * u, 1.3), (x * 1.1, 3.0 - 0.7 * u * u, -0.6), (x * 1.1, 3.3 - 0.8 * u * u, -2.1), (x * 1.0, 2.95 - 0.7 * u * u, -3.9 - 0.3 * (i % 2))]
        f.add(lim(Q, [0.24, 0.3, 0.31, 0.33, 0.33, 0.24]), k=0.05)
    f.add(lim([(-1.72, 0.3, 1.0), (-1.3, -1.05, 1.32), (0, -1.55, 1.42), (1.3, -1.05, 1.32), (1.72, 0.3, 1.0)], [config.fdm_pick(0.32, 0.5)] * 5), k=0.1)  # fillet
    for sx in (-1, 1):  # ears and crescent horns
        b, t = L.p((sx * 1.55, 0.1, 0.35)), L.p((sx * 3.35, -0.15, 0.05))
        op = L.R @ _n(A(sx * -0.1, -1, 0.2))
        sd = np.cross(op, t - b)
        th = config.fdm_pick(0.85, 1.25)
        f.add(FlatCone(b, t, 0.55, 0.33, th, side=sd, rr=0.25), k=0.15)
        f.sub(FlatCone(b + (t - b) * 0.3 + op * th * 0.62, b + (t - b) * 0.85 + op * th * 0.62, 0.27, 0.1, 0.4, side=sd, rr=0.1), k=0.06)
        H = [(sx * 1.0, 0.0, 1.6), (sx * 2.2, -0.15, 2.0), (sx * 3.3, -0.45, 2.9), (sx * 3.5, -0.75, 4.2), (sx * 2.75, -0.95, 5.3)]
        f.add(lim(H, [0.72, 0.68, 0.58, config.fdm_pick(0.44, 0.55), config.fdm_pick(0.26, 0.53)]), k=0.12)
        for q in ((1.45, -0.05, 1.72, 0.76), (1.85, -0.08, 1.84, 0.74), (2.25, -0.15, 2.02, 0.71)):  # rings at the root
            f.add(Torus(L.p((sx * q[0], q[1], q[2])), L.R @ A(sx, -0.1, 0.3), (q[3] - 0.13) * L.s, 0.17), k=0.05)


# ------------------------------------------------------------------ the lion
def _lion_body():
    G = _n(A(-0.93, -0.36, 0))
    ops = [("add", _limb([L_PEL, L_PEL * 0.5 + L_CH * 0.5 + A(0.5, 0.2, 0), L_CH], [2.0, 1.75, 2.2]), 0.0),
           ("add", Ellipsoid(L_CH + G * 0.5, (2.2, 2.0, 2.9), rot_matrix(0, -12, 20)), 0.8),
           ("add", _limb([L_CH, A(4.8, 0.4, 15.6), LH.p((0, 0.6, 0))], [2.2, 2.0, 1.6]), 0.8)]
    legs = ((A(7.0, 0.3, 6.0), A(4.7, -1.4, 5.2), A(8.3, -2.3, 3.0), A(6.9, -3.2, 0.9)),
            (A(7.6, 3.2, 6.0), A(5.6, 4.7, 4.8), A(9.0, 5.0, 2.9), A(7.7, 4.6, 0.9)))
    paws = []
    for sx, (hp, st, hk, pw) in zip((1, -1), legs):
        t, s = _n(st - hp), _n(hk - st)
        ops += [("add", _limb([hp, (hp + st) / 2, st], [1.75, 1.7, 1.05]), 0.6),
                ("add", Ellipsoid((hp + st) / 2 + A(0.5, 0, -0.3), (1.25, 1.5, 2.0), _basis(t, (1, 0, 0))), 0.4),
                ("add", _limb([st, st * 0.6 + hk * 0.4, hk], [1.05, 1.0, 0.62]), 0.35), ("add", Sphere(hk, 0.68), 0.2),
                ("add", _limb([hk, pw], [0.66, 0.66]), 0.25)]
        paws.append((pw * (1, 1, 0) + A(-0.3, -0.1, 0.15), G, A(0, 0, 1), sx, False, 1.1))
    # the caught foreleg, and the other hooked over his shoulder
    ops += [("add", Ellipsoid(L_SH + A(0.2, -0.1, 0.2), (1.5, 1.2, 1.9), rot_matrix(0, 25, 0)), 0.5),
            ("add", _limb([L_SH, L_SH * 0.45 + L_EL * 0.55, L_EL], [1.35, 1.25, 0.92]), 0.45),
            ("add", _limb([L_EL, L_EL * 0.6 + L_WR * 0.4, L_WR], [0.95, 0.98, 0.7]), 0.35)]
    s2, e2, w2 = A(4.4, 2.6, 13.4), A(2.4, 5.4, 16.6), SH_L + A(0.5, 0.5, 2.3)
    ops += [("add", _limb([s2, (s2 + e2) / 2, e2], [1.35, 1.2, 0.9]), 0.45), ("add", _limb([e2, w2], [0.92, 0.7]), 0.35)]
    paws.append((L_WR + _n(L_WR - L_EL) * 1.5, _n(A(-0.5, -0.45, 0.75)), _n(A(0.65, 0.35, 0.75)), 1, True, 1.12))
    paws.append((w2 + A(-1.1, -0.35, -0.95), _n(A(-0.8, -0.35, -0.45)), _n(A(-0.35, 0.1, 0.9)), -1, True, 1.1))
    return ops, paws


def _mane(f, rng):
    ax0, ax1 = LH.p((0, 0.2, 0.0)), A(5.0, 0.8, 12.6)
    f.add(LH.ell((0, 0.9, 0.0), (1.75, 1.3, 1.75)), k=0.5)
    f.add(Ellipsoid(A(4.5, 0.2, 15.0), (2.5, 2.5, 2.7)), k=0.7)
    out, G = [], _n(A(-0.86, -0.5, 0))
    side = A(-G[1], G[0], 0)
    back = LH.R @ A(0, 1.0, 0)
    for i in range(6):
        q = i / 5
        o = ax0 * (1 - q) + ax1 * q
        ax = _n(back * (1 - q) + A(0.35, 0.25, -1.0) * q)
        u = _n(np.cross((0.1, 0.2, 1.0), ax))
        v = np.cross(ax, u)
        n = config.fdm_pick(15, 11)
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n + rng.uniform(-0.1, 0.1)
            rd = u * math.cos(a) + v * math.sin(a)
            p = f.surface_point(o, rd, 3.6)
            if p is None or (q > 0.2 and rd @ G > 0.55):  # the throat and chest get rows of their own
                continue
            d = ax * 0.9 + rd * (0.5 - 0.3 * q) + A(0.1, 0, -0.55)
            out.append(_lock(p - rd * 0.3, d, A(rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), -0.35), rng.uniform(1.7, 2.4), config.fdm_pick(0.52, 0.62), PT()))
    for i, z in enumerate(np.linspace(15.4, 11.4, 5)):
        for j in range(4 + i % 2):
            x = (j - (3 + i % 2) / 2) * 0.62
            p = f.surface_point(A(4.9, 0.7, z), _n(G + side * x * 0.75), 4.0)
            if p is not None:
                out.append(_lock(p + A(0, 0, 0.2) - G * 0.2, A(0, 0, -1) + side * x * 0.15 + G * 0.5, G * -0.3 + side * rng.uniform(-0.25, 0.25), rng.uniform(1.7, 2.2), config.fdm_pick(0.5, 0.6), PT()))
    for q in out[::-1]:
        f.add(q, k=0.09)


def _lion_head(f):
    b, d, e, _ = lion.head_ops(LH.c, LH.R, LH.s, config.fdm_pick(40.0, 34.0))
    f.apply_ops(b)
    f.apply_ops(d)
    f.apply_ops(e)


def _props(f, rng):
    rh = config.r_haft(0.4)
    a, b = lay(f, -6.6, -8.4) + A(0, 0, 0.35), lay(f, 1.6, -10.0) + A(0, 0, 0.35)  # the snapped lance
    f.add(Cone(a, b, rh), k=0.05)
    d = _n(b - a)
    for i in range(4):
        f.add(Cone(a, a - d * (0.7 + 0.3 * (i % 2)) + A(0.12 * (i - 1.5), 0.25 * (i - 1.5), 0.1 * i), 0.42, config.fdm_pick(0.26, 0.45)), k=0.05)
    f.add(Torus(b, d, rh, config.r_feature(0.2)), k=0.04)
    f.add(FlatCone(b + d * 0.5, b + d * 1.5, 0.45, 0.85, config.fdm_pick(0.8, 1.2), side=np.cross(d, (0, 0, 1.0)), rr=0.2), k=0.08)
    f.add(FlatCone(b + d * 1.4, b + d * 3.6, 0.88, 0.3, config.fdm_pick(0.8, 1.2), side=np.cross(d, (0, 0, 1.0)), rr=0.2), k=0.05)


def _threshold(f):
    """A stone sill with a row of rosettes on its face, behind the fighters."""
    M = rot_matrix(0, 0, 0)
    c = A(0.4, 9.0, 0.55)
    f.add(Box(c, (6.6, 1.35, 1.0), 0.15, M), k=0.05)
    f.add(Box(c + A(0, 0.1, 1.15), (5.4, 1.1, 0.45), 0.12, M), k=0.05)
    f.sub(Box(c + A(-6.4, -1.0, 1.2), (1.3, 1.0, 0.9), 0.05, rot_matrix(18, 24, 35)), k=0.08)
    n = config.fdm_pick(6, 5)
    for i in range(n):
        for sy in (-1, 1):
            x = (i - (n - 1) / 2) * 12.0 / n
            f.add(_rosette(c + A(x, sy * 1.33, 0.12), (0, sy, 0), config.fdm_pick(0.88, 0.95), petals=8, h=0.36), k=0.03)


def _jar(f):
    """Offering jar on its side, broken at the shoulder, grain spilling from it."""
    c, M = A(2.2, -6.3, 1.15), rot_matrix(84, 0, -84)
    L = Local(c, M)
    f.add(L.ell((0, 0, 0), (1.25, 1.25, 1.55)), k=0.08)
    f.add(L.cone((0, 0, 1.1), (0, 0, 2.0), 0.72, 0.7), k=0.1)
    f.add(Torus(L.p((0, 0, 2.1)), M @ A(0, 0, 1), 0.72, 0.3), k=0.05)
    f.sub(L.cone((0, 0, 2.35), (0, 0, 3.4), config.fdm_pick(0.4, 0.3), 0.42), k=0.05)
    for z in (-0.35, 0.35):
        f.add(Torus(L.p((0, 0, z)), M @ A(0, 0, 1), 1.22, 0.16), k=0.06)
    m = L.p((0, 0, 3.0)) * A(1, 1, 0)
    f.add(Ellipsoid(m + A(0, 0, 0.15), (1.3, 1.0, 0.5), rot_matrix(0, 0, 25)), k=0.2)
    if not config.FDM:  # grains
        for i in range(26):
            a, q = 2.4 * i, 0.27 * math.sqrt(i)
            p = lay(f, m[0] + 1.25 * q * math.cos(a), m[1] + q * math.sin(a), -0.07)
            if p[2] < 1.0:
                f.add(Ellipsoid(p, (0.36, 0.26, 0.26), rot_matrix(0, 0, 70 * i)), k=0.02)


def build(seed=4848):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    rng = np.random.default_rng(seed)
    f = new_field(D, 30.0, config.fdm_pick(0.088, 0.092))
    # ---- figure masses, then the coats
    pel = []
    for hp, st, hk, fl, _a in LEGS.values():
        pel += _bull_leg(hp, st, hk, fl)
    f.apply_ops(_trunk() + pel)
    _belly(f)
    tail = [PEL.p((0, 1.6, 0.8)), PEL.p((0.2, 3.3, 0.9)), PEL.p((0.9, 4.6, -1.2)), PEL.p((0.3, 4.9, -4.0)), PEL.p((-0.9, 4.4, -5.6))]
    coat = [LockFur([(PEL.p((0, 0, -0.9)), PEL.p((0, 0, -1.2)), 3.0)] + [(hp, st, 2.4) for hp, st, *_ in LEGS.values()], (-0.35, 0.2, -1), 0.75, 1.9, 0.24, seed),
            LockFur([(st, hk, 1.4) for _h, st, hk, *_ in LEGS.values()], (-0.5, 0.1, -0.9), 0.55, 1.5, 0.15, seed + 1)]

    class Skin:
        caps = []

        def value(self, P):
            return np.zeros(len(P))
    fur_pass(f, coat, Skin(), band=0.6)
    for sx, (_h, _s, hk, fl, a) in LEGS.items():
        hoof = _hoof((0, 0, 0), 1.3, 1.75)
        M = rot_matrix(0, 0, a)
        c = A(fl[0], fl[1], 0.1) + M @ A(0, -0.35, 0)
        f.add(Func(lambda X, Y, Z, M=M, c=c, h=hoof: h(M[0, 0] * (X - c[0]) + M[1, 0] * (Y - c[1]), M[0, 1] * (X - c[0]) + M[1, 1] * (Y - c[1]), Z - c[2]), c - A(2.4, 2.4, 0.4), c + A(2.4, 2.4, 1.9)), k=0.1)
        for i in range(8):  # feathering over the coronet
            t = 2 * math.pi * i / 8 + 0.3
            o = A(math.cos(t), math.sin(t), 0)
            f.add(_lock(fl + o * 0.55 + A(0, 0, 0.3), o * 0.55 + A(0, 0, -1), A(0, 0, 0), 1.0, 0.36, PT()), k=0.08)
        for i in range(4):  # tuft at the hock
            f.add(_lock(hk + A(0, 0, 0.2 - 0.3 * i), A(-0.55, 0.15, -1), A(0, 0, -0.1), 1.0, 0.36, PT()), k=0.1)
    # belt, before the tail and arms so that it lies on the waist
    for i, dz in enumerate((-0.62, 0.0, 0.62)):
        o, n = PEL.p((0, 0, 2.0 + dz)), PEL.R @ A(0, 0, 1)
        pts = [f.surface_point(o, PEL.R @ A(math.cos(t), math.sin(t), 0), 4.0) for t in np.linspace(0, 2 * math.pi, 33)]
        f.add(_limb([p for p in pts if p is not None], [config.fdm_pick(0.34, 0.42)] * 2, 2), k=0.05)
    f.apply_ops(_arm(SH_R, EL_R, WR_R) + _arm(SH_L, EL_L, WR_L))
    f.add(_limb(tail, [0.75, *[config.fdm_pick(a, 0.62) for a in (0.55, 0.48, 0.46, 0.46)]]), k=0.3)
    for i in range(7):
        t = 2 * math.pi * i / 7
        f.add(_lock(tail[-1] + A(math.cos(t), math.sin(t), 0) * 0.25, tail[-1] - tail[-2] + A(math.cos(t), math.sin(t), 0) * 0.5, A(0.3, -0.2, -0.2), 2.0, 0.5, PT()), k=0.08)
    # ---- lion
    g = new_field(D, 30.0, config.fdm_pick(0.088, 0.092))
    ops, paws = _lion_body()
    g.apply_ops(ops)
    short = LockFur([], (0.35, 0.1, -1.0), 0.5, 1.4, 0.11, seed + 3)
    fur_pass(g, [], short, band=0.5)
    for j in range(4):  # ribs
        pts = [g.surface_point(L_CH + A(0.35 + 0.35 * j, 0, 0.3 - 0.95 * j), _n(A(math.cos(t), math.sin(t), -0.25)), 5) for t in np.radians(np.linspace(-125, -30, 7))]
        pts = [p for p in pts if p is not None]
        if len(pts) > 3:
            g.sub(_limb(pts, [0.2] * 2), k=0.35)
    lt = [L_PEL + A(1.4, 0.4, -0.2), A(10.2, 2.4, 6.4), A(11.1, 0.4, 8.6), A(10.6, -1.6, 11.0), A(9.6, -2.2, 12.6)]
    g.add(_limb(lt, [0.8, *[config.fdm_pick(a, 0.64) for a in (0.62, 0.52, 0.48, 0.46)]]), k=0.3)
    for i in range(7):
        t = 2 * math.pi * i / 7
        g.add(_lock(lt[-1] + A(math.cos(t), math.sin(t), 0) * 0.2, _n(lt[-1] - lt[-2]) + A(math.cos(t), math.sin(t), 0) * 0.35, A(-0.4, 0, 0.1), 1.9, 0.5, PT()), k=0.08)
    _mane(g, rng)
    _lion_head(g)
    f.d = np.minimum(f.d, g.d)
    del g
    det = []
    for c, fw, up, sx, front, s in paws:
        b, d = paw_ops(c, fw, up, s=s, front=front, side=sx, spread=1.25 if front else 1.05)
        f.apply_ops(b)
        det += d
    f.apply_ops(det)
    # ---- hands
    _wrap_hand(f, L_WR + (L_EL - L_WR) * 0.1, L_WR - L_EL, _n(L_WR - WR_R), 0.75, WR_R)
    _throat_hand(f)
    # ---- bracelets
    for el, wr in ((EL_R, WR_R), (EL_L, WR_L)):
        d = _n(wr - el)
        for q in (0.95, 0.45):
            f.add(Torus(wr - d * q, d, 0.72, config.fdm_pick(0.3, 0.4)), k=0.05)
    for sh, el in ((SH_R, EL_R), (SH_L, EL_L)):
        d = _n(el - sh)
        f.add(Torus(sh + (el - sh) * 0.43, d, config.fdm_pick(1.1, 1.05), config.fdm_pick(0.32, 0.45)), k=0.06)
    _skull(f)
    HEAD_TOP = float(HD.p((0, 0.4, 2.35))[2])
    f.d -= config.fdm_pick(0.012, 0.075)  # both figures a little thicker all over
    # ---- floor
    f.add(ground(R, "flagstone", seed), k=0.12)
    _props(f, rng)
    _threshold(f)
    _jar(f)
    if config.FDM:
        f.d -= 0.03
    return finish(f, D)


def measure_height(m):
    """Top of the head above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kusarikku.py",
#  "items": [
#   {"id": "detail:kusarikku", "name": "Kusarikku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/kusarikku.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "urban"],
#     "features": ["beard", "bull ears", "bull horns", "bull legs", "hooves", "lion", "tail"],
#     "gear": ["belt", "bracelets", "broken lance", "offering jar"],
#     "origin": ["mesopotamian"],
#     "pose": ["wrestling a rearing lion, one hand at its throat"],
#     "race": ["kusarikku"],
#     "role": ["guardian"],
#     "weapons": ["lance"]}}
#  ]}
# ///
