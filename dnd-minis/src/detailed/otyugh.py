"""Otyugh, Large, 50 mm base: at home in the sewer, with the rat-catcher head first in its maw.

Detail pass, sculpted from scratch:
- Body: a sagging sack of hide on three elephant's legs, the hind one still up on the quay, so that it tips forward into
  the channel. Pebbled plates of crusted skin, large on the back and small on the belly, wrinkles drawn up round the mouth.
- Maw: gaping across the whole front, thick crumpled lips, two rows of crooked fangs.
- Rat-catcher: gone to the hips. Two booted legs kick, one hand has hold of the lip, and the tongue is round his thigh.
- Eye stalk: bent over from the back, three lidded eyes looking down at what it has caught.
- Right tentacle: coiled round the rat-catcher's pole and waving it, the day's bag still hanging from the crossbar.
- Left tentacle: the rat-catcher's terrier has it by the end and will not let go.

Base: a brick quay with a drain running out of its face, sewage with rings and scum, fallen blocks, bones, a skull, a fish's
skeleton, a bottle, and one live rat drifting past in the rat-catcher's hat.

Engraved HP 114 (SRD 5.1 Otyugh).

Conventions: millimetres, z = 0 at the base top, the otyugh faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.loft import curve
from detailed.parts import bone_ops, skull_ops
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, merge, new_field, rod

META = {"name": "Otyugh", "diam": 50.0, "size": "L", "height": 25.8, "color": (150, 138, 104)}
TAGS = {"category": "monster", "race": "otyugh", "creature_type": "aberration", "role": "scavenger",
        "weapons": ["bite", "tentacles"], "gear": ["rat-catcher's pole", "hat", "refuse", "bones", "skull"], "armor": "none",
        "features": ["maw", "teeth", "eye stalk", "spiked tentacles", "three legs", "swallowed rat-catcher", "terrier", "rats",
                     "sewer"],
        "pose": "tipping off a sewer quay, a rat-catcher head first in its maw"}
HEAD_TOP = None

WATER = 1.1
QUAY = 4.2                                      # top of the quay
QY = 8.2                                        # its face
BODY = A(0, 2.2, 14.0)
_m = _n(A(0, -0.84, 0.54))                      # the way the maw faces
MAW = Local(A(0, -5.6, 16.6), np.stack([A(1.0, 0, 0), np.cross(_m, A(1.0, 0, 0)), _m], 1))  # local y up, z outward
MA, MB, DROOP = 7.6, 5.3, 1.5                   # half width and height of the gape; how far its corners hang


def bezier(ctrl, t):
    """Point of a Bezier curve (also used by other figures)."""
    P = [np.asarray(p, float) for p in ctrl]
    while len(P) > 1:
        P = [a + (b - a) * t for a, b in zip(P[:-1], P[1:])]
    return P[0]


def gape(t, s=1.0):
    """Point of the rim of the maw in its own frame, s times as far out."""
    return MA * s * math.cos(t), MB * s * math.sin(t) - DROOP * (s * math.cos(t)) ** 2


class Hose(Func):
    """Round tube of skin along a curve, with ring wrinkles of uneven spacing and depth. pts: (x, y, z, r)."""

    def __init__(self, pts, seed, ring=0.2, gap=(0.9, 1.7), n=220, clear=0.0):
        q = curve(pts, 6 * n)
        u = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q[:, :3], axis=0), axis=1))]
        q = np.stack([np.interp(np.linspace(0, u[-1], n), u, q[:, j]) for j in range(4)], 1)  # even steps
        C, r = q[:, :3], q[:, 3]
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
        T = np.gradient(C, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        rng = np.random.default_rng(seed)
        cut, x = np.zeros(n), clear + 0.5
        while x < s[-1]:
            w = rng.uniform(0.2, 0.32) * config.fdm_pick(1.0, 1.4)
            cut = np.maximum(cut, rng.uniform(0.45, 1.0) * np.exp(-((s - x) / w) ** 2))
            x += rng.uniform(*gap) * float(np.interp(x, s, r)) ** 0.5
        self.C, self.r, self.T, self.s = C, r, T, s
        tree = cKDTree(C)

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
            d, i = tree.query(P, distance_upper_bound=float(r.max()) + 3.5, workers=-1)
            far = i == n
            d[far], i[far] = float(r.max()) + 3.5, 0
            t = ((P - C[i]) * T[i]).sum(1)
            j = np.clip(i + t / (s[-1] / n), 0, n - 1)
            k = np.arange(n)
            return ((d - np.interp(j, k, r) + ring * config.fdm_pick(1.0, 0.6) * np.interp(j, k, cut)) * 0.85).reshape(X.shape)
        m = float(r.max()) + 0.3
        super().__init__(fn, C.min(0) - m, C.max(0) + m)

    def at(self, t):
        i = int(round(t * (len(self.C) - 1)))
        return self.C[i], self.T[i], self.r[i]


# ------------------------------------------------------------------ the sewer
def _quay(g, seed):
    n1, n2 = Noise3(3.0, seed), Noise3(0.8, seed + 1)
    pick = config.fdm_pick
    jw = pick(0.2, 0.34)

    def groove(q):
        return np.clip(1 - np.abs(q) / jw, 0, 1)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        lump = 0.14 * n1(X, Y, Z) + pick(0.09, 0.03) * n2(X, Y, Z)
        # the edge has fallen away at the right
        edge = QY + 0.25 * n1(X, 3.0, Z) + 3.2 * np.clip((X - 9.5) / 4, 0, 1) * np.clip((Z - 1.2) / 2.5, 0, 1)
        d = smax(Z - QUAY + lump, edge - Y + lump, 0.4)
        h = 1.35  # courses of brick on the face
        c = np.floor(Z / h)
        face = np.maximum(groove((Z / h - c - 0.5) * h - h / 2) + groove((Z / h - c - 0.5) * h + h / 2),
                          groove(((X + 1.5 * (c % 2)) / 3.0 % 1 - 0.5) * 3.0))
        wy = np.clip(1.4 - np.abs(Y - edge), 0, 1) * (Z < QUAY - 0.35)
        r = np.floor((Y - QY) / 3.4)  # flags on top
        top = np.maximum(groove(((Y - QY) / 3.4 % 1 - 0.5) * 3.4 - 1.7) + groove(((Y - QY) / 3.4 % 1 - 0.5) * 3.4 + 1.7),
                         groove(((X + 2.1 * (r % 2) + 0.4) / 4.4 % 1 - 0.5) * 4.4))
        return (d + 0.3 * np.where(wy > 0, face * wy, top * (Z > QUAY - 0.7))) * 0.8
    g.add(Func(fn, (-25, QY - 0.7, -0.7), (25, 25, QUAY + 0.5)))
    # the drain: a ring of voussoirs round a dark hole, and what runs out of it
    c = A(-15.2, QY - 0.1, 2.75)
    for j in range(9):
        a = math.pi * (j / 8.0) * 1.3 - 0.15 * math.pi
        o = A(math.cos(a), 0, math.sin(a))
        g.add(Box(c + o * 2.15, (0.48, 0.65, 0.5), 0.12, np.stack([o, A(0, 1.0, 0), np.cross(o, A(0, 1.0, 0))], 1)), k=0.05)
    g.sub(Cone(c - A(0, 1.5, 0), c + A(0, 1.6, 0), 1.6), k=0.08)
    g.add(_limb([c + A(0, 1.6, -1.1), c + A(0, 0, -1.05), c + A(0, -1.0, -1.35), c + A(0.1, -1.7, -2.0)], [0.9, 0.95, 1.05, 1.4], 6), k=0.3)


def _sewage(g, seed):
    n1, n2 = Noise3(3.6, seed + 5), Noise3(1.1, seed + 6)
    rings = [((-9.6, -5.0), 0.2, 1.7, 4.5), ((10.0, -4.0), 0.2, 1.7, 4.5), ((-15.0, 6.0), 0.22, 1.4, 3.5), ((-8.0, -17.0), 0.14, 1.5, 4.0)]

    def fn(X, Y, Z):
        h = WATER + 0.16 * n1(X, Y, 0.0) + 0.2 * np.clip(n2(X, Y, 0.0) - 0.15, 0, 0.35)
        for c, a, p, s in rings:
            r = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2)
            h = h + a * np.cos(2 * math.pi * r / p) * np.exp(-r / s)
        h = h - 0.8 * np.clip((np.sqrt(X * X + Y * Y) - 23.0) / 1.2, 0, 1) ** 2
        return (Z - h) * 0.8
    g.add(Func(fn, (-25, -25, -0.7), (25, 25, WATER + 0.9)), k=0.15)


def _blocks(g, seed):
    """Blocks fallen from the quay; the terrier stands on two of them."""
    n1 = Noise3(0.9, seed + 9)
    for c, e, r in (((11.4, -15.8, 1.2), (3.3, 2.5, 1.35), (3, -4, 38)), ((15.6, -11.6, 1.0), (2.6, 2.4, 1.25), (-5, 4, 20)),
                    ((19.6, 5.4, 1.5), (2.3, 1.9, 1.5), (9, 6, -25)), ((15.8, 5.9, 0.9), (1.9, 1.5, 1.2), (-12, 14, 40)), ((18.6, 1.0, 0.7), (1.6, 1.4, 1.0), (6, -14, 10))):
        g.add(Displace(Box(c, e, 0.35, rot_matrix(*r)), lambda X, Y, Z: config.fdm_pick(0.16, 0.08) * n1(X, Y, Z), 0.2), k=0.08)


def _refuse(g, rng, seed):
    pick = config.fdm_pick
    n1 = Noise3(1.3, seed + 12)
    muck = lambda X, Y, Z: 0.4 * n1(X, Y, Z)  # noqa: E731
    g.add(Displace(Ellipsoid((-11.5, 15.0, QUAY), (6.2, 4.2, 1.9)), muck, 0.5), k=0.6)
    g.add(Displace(Ellipsoid((11.5, 16.0, QUAY), (5.4, 3.8, 1.5)), muck, 0.5), k=0.6)
    # a broken barrel, sunk in the heap
    b = Local(A(-12.6, 14.8, QUAY + 1.6), rot_matrix(0, 62, 28))
    for j in range(10):
        a = 2 * math.pi * j / 10
        if j in (3, 4):
            continue
        ln = rng.uniform(2.3, 3.4)
        g.add(b.box((2.35 * math.cos(a), 2.35 * math.sin(a), ln - 3.0), (pick(0.4, 0.55), 0.8, ln), 0.15, rot_matrix(0, 0, math.degrees(a))), k=0.03)
    for z in (-1.6, 1.4):
        g.add(Torus(b.p((0, 0, z)), b.R[:, 2], 2.72, pick(0.33, 0.5)), k=0.04)
    # bones, a skull, a fish's skeleton
    ops = bone_ops((-7.5, 17.6, QUAY + 1.2), (-3.0, 19.8, QUAY + 0.6), r=0.55, knob=0.95)
    ops += bone_ops((8.4, 15.2, QUAY + 1.4), (14.2, 17.6, QUAY + 1.7), r=0.55, knob=0.95)
    ops += bone_ops((-20.2, -3.0, WATER + 0.3), (-17.4, -8.0, WATER + 0.5), r=0.55, knob=0.95)
    ops += skull_ops((11.0, 13.0, QUAY + 1.9), yaw=15, pitch=10, scale=1.15)
    g.apply_ops(ops)
    fc, fa = A(2.6, 20.0, QUAY + 0.35), _n(A(1.0, -0.25, 0))
    fs = A(-fa[1], fa[0], 0)
    g.add(Cone(fc - fa * 3.0, fc + fa * 2.4, pick(0.34, 0.5)), k=0.05)
    for k in range(pick(6, 4)):
        q = fc + fa * (-2.0 + pick(0.8, 1.25) * k)
        ln = 1.7 - 0.22 * abs(k - pick(3.5, 2))
        g.add(_limb([q - fs * ln - fa * 0.5, q, q + fs * ln - fa * 0.5], [pick(0.33, 0.48)] * 2, 5), k=0.05)
    g.add(Ellipsoid(fc + fa * 3.3, (1.3, 0.95, 0.75), np.stack([fa, fs, A(0, 0, 1.0)], 1)), k=0.15)
    g.sub(Sphere(fc + fa * 3.5 + A(0, 0, 0.75), 0.33), k=0.04)
    for s in (-1, 1):
        g.add(Cone(fc - fa * 2.8, fc - fa * 4.0 + fs * s * 1.1, pick(0.34, 0.5), pick(0.36, 0.5)), k=0.08)
    # a bottle, bobbing
    L = Local(A(-1.2, -20.6, WATER + 0.4), rot_matrix(0, 66, 12))
    g.add(L.cone((0, 0, -1.0), (0, 0, 0.9), 1.05), k=0.05)
    g.add(L.cone((0, 0, 1.4), (0, 0, 3.0), 0.55, 0.46), k=0.35)
    g.add(Torus(L.p((0, 0, 2.95)), L.R[:, 2], 0.42, pick(0.24, 0.34)), k=0.05)


# ------------------------------------------------------------------ small animals
def _rat(f, L, s=1.0, tail=None, dead=False):
    """Rat in a local frame: nose toward -y, z up."""
    pick = config.fdm_pick
    L = Local(L.c, L.R, L.s * s)
    f.add(L.ell((0, 0.7, 0.05), (1.0, 1.45, 1.0)), k=0.1)
    f.add(L.ell((0, -0.75, 0.0 if dead else 0.25), (0.75, 1.0, 0.75)), k=0.4)
    h = A(0, -1.95, -0.1) if dead else A(0, -1.75, 0.75)
    f.add(L.ell(h, (0.62, 0.85, 0.58)), k=0.25)
    f.add(L.cone(h + A(0, -0.4, -0.05), h + A(0, -1.15, -0.15), 0.42, 0.24), k=0.15)
    for sx in (-1, 1):
        f.add(L.ell(h + A(sx * 0.55, 0.35, 0.45), (pick(0.42, 0.5), pick(0.3, 0.42), pick(0.45, 0.5)), rot_matrix(0, sx * 28, 0)), k=0.05)
        if not config.FDM:
            f.sub(L.sphere(h + A(sx * 0.6, 0.08, 0.5), 0.2), k=0.05)
            f.sub(L.sphere(h + A(sx * 0.42, -0.52, 0.3), 0.13), k=0.03)
        f.add(L.ell((sx * 0.8, 1.2, -0.45), (0.45, 0.8, 0.6)), k=0.15)
        q = A(sx * 0.6, -1.1, -0.45)
        f.add(_limb([L.p(q), L.p(q + A(sx * 0.12, -0.45, -0.45))], [pick(0.34, 0.48)] * 2, 3), k=0.1)
    if tail:
        f.add(rod([L.p((0, 1.9, 0)), *tail], [0.42, 0.36, 0.32], 7), k=0.12)


def _hat(g):
    """The rat-catcher's hat, brim up, with a passenger."""
    pick = config.fdm_pick
    L = Local(A(-9.6, -16.2, WATER + 0.55), rot_matrix(5, -6, 20))

    def brim(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        r = np.sqrt((x / 1.08) ** 2 + y ** 2)
        a = np.arctan2(y, x)
        z0 = 0.085 * np.clip(r - 2.0, 0, 9) ** 2 * (1 + 0.55 * np.cos(2 * a)) + 0.12 * np.sin(3 * a + 1)
        return smax(np.abs(z - z0) - pick(0.36, 0.55), r - 4.7 - 0.15 * np.sin(5 * a), 0.3) * 0.75
    g.add(Func(brim, L.c - 5.8, L.c + 5.8), k=0.12)
    g.add(Torus(L.p((0, 0, 0.35)), L.R[:, 2], 2.5, 0.42), k=0.15)
    g.sub(L.ell((0, 0, 0.5), (2.2, 2.2, 0.75)), k=0.12)
    _rat(g, Local(L.p((0.1, 0.1, 1.15)), L.R @ rot_matrix(-6, 0, 24)), 1.2, tail=[L.p((-0.3, 2.9, 0.9)), L.p((-2.0, 3.6, 1.1)), L.p((-3.3, 2.6, 1.25))])
    # a feather in the band
    p = L.p((3.0, -1.6, 0.4))
    g.add(rod([p, p + A(1.4, -0.4, 0.7), p + A(2.8, -0.3, 0.6)], [0.4, 0.55, 0.34], 6), k=0.15)


def _terrier(f):
    """Braced on the blocks, hauling back on the end of the tentacle. Local -y is the way it looks."""
    pick = config.fdm_pick
    d = _n(A(5.4, 5.4, 0))
    D = Local(A(12.4, -15.0, 5.6), np.stack([-np.cross(-d, A(0, 0, 1.0)) * -1, -d, A(0, 0, 1.0)], 1))
    D.R[:, 0] = np.cross(D.R[:, 1], D.R[:, 2])
    p = D.p
    n1 = Noise3(0.55, 41)
    fur = lambda X, Y, Z: pick(0.22, 0.12) * n1(X, Y, 0.45 * Z)  # noqa: E731
    f.add(Displace(D.ell((0, -1.2, 0.35), (1.55, 1.9, 1.75)), fur, 0.2), k=0.1)     # chest
    f.add(Displace(D.ell((0, 1.6, 0.0), (1.3, 2.3, 1.35)), fur, 0.2), k=0.5)
    f.add(Displace(D.ell((0, 3.3, -0.35), (1.4, 1.3, 1.4)), fur, 0.2), k=0.4)       # haunches, low
    f.add(Displace(_limb([p((0, -1.8, 0.9)), p((0, -2.9, 1.7)), p((0, -3.5, 1.9))], [1.25, 1.05, 1.0], 4), fur, 0.2), k=0.4)
    H = Local(p((0, -3.9, 2.0)), D.R @ rot_matrix(8, 0, 0))
    f.add(Displace(H.ell((0, 0, 0.1), (1.25, 1.2, 1.1)), fur, 0.2), k=0.2)
    f.add(H.box((0, -1.55, 0.12), (0.72, 1.1, 0.46), 0.3), k=0.25)    # muzzle, over the tentacle
    f.add(H.box((0, -1.1, -0.95), (0.6, 0.95, 0.36), 0.25), k=0.2)     # jaw, under it
    f.add(H.ell((0, -2.6, 0.38), (0.42, 0.35, 0.34)), k=0.06)
    for s in (-1, 1):
        f.add(_limb([H.p((s * 0.8, -0.2, 0.9)), H.p((s * 1.15, 0.1, 1.6)), H.p((s * 1.5, -0.45, 1.35))], [0.55, 0.5, pick(0.32, 0.48)], 4), k=0.1)  # folded ears
        f.add(H.ell((s * 0.55, -0.98, 0.62), (0.48, 0.35, 0.24), rot_matrix(0, s * 25, 0)), k=0.1)  # bushy brow
        f.sub(H.sphere((s * 0.62, -1.18, 0.35), 0.2), k=0.04)
        f.add(_limb([H.p((s * 0.55, -1.7, 0.0)), H.p((s * 0.75, -1.75, -0.55))], [0.42, pick(0.3, 0.45)], 3), k=0.12)  # whiskers
        fz = A(0, 0, 0)
        for hip, kn, ft, r in (((s * 0.95, -1.7, -0.6), (s * 1.2, -2.0, -2.0), (s * 1.3, -2.9, -3.05), 0.62),
                               ((s * 0.95, 3.0, -0.6), (s * 1.45, 1.7, -1.7), (s * 1.35, 2.3, -3.0), 0.8)):
            f.add(_limb([p(hip), p(kn), p(ft) + fz], [r + 0.15, r * 0.8, pick(0.46, 0.55)], 6), k=0.2)
            f.add(D.ell(A(ft) + A(0, -0.35, 0.0), (0.55, 0.75, 0.42)), k=0.12)
    f.add(rod([p((0, 4.3, 0.2)), p((0, 5.0, 1.0)), p((0, 5.0, 2.3))], [0.55, 0.48, 0.38], 5), k=0.15)  # tail straight up
    f.add(Torus(p((0, -2.75, 1.45)), D.R @ _n(A(0, -1.0, 0.75)), 1.13, pick(0.32, 0.42)), k=0.04)  # collar
    return H


# ------------------------------------------------------------------ the otyugh
LEGS = (((-7.2, -1.8, 9.0), (-10.0, -3.6, 5.4), (-9.6, -5.0, 0.3), 1.0), ((7.4, -1.2, 9.0), (10.4, -2.6, 5.4), (10.0, -4.0, 0.3), 1.0),
        ((0.6, 9.0, 11.0), (1.2, 13.4, 8.4), (1.0, 13.2, QUAY), 0.96))


def _hide(X, Y, Z, n1):
    q = np.sqrt((X - MAW.c[0]) ** 2 + (Y - MAW.c[1]) ** 2 + (Z - MAW.c[2]) ** 2)
    r = q + 1.2 * n1(X, Y, Z)
    wrinkle = 0.34 * np.sin(2 * math.pi * r / 1.9) * np.clip((q - 7.2) / 2, 0, 1) * np.clip((15.0 - q) / 4, 0, 1)
    roll = 0.5 * np.sin(1.15 * Z + 1.3 * n1(X, Y, 0.0) + 0.25 * X) * np.clip((13.5 - Z) / 4, 0, 1)
    return 0.55 * n1(X, Y, Z) + wrinkle + roll


def _body(f, seed):
    n1 = Noise3(4.2, seed + 20)
    parts = [((0, 2.2, 14.6), (11.0, 9.6, 9.4), 2.0), ((0, 4.6, 19.2), (8.4, 7.4, 7.0), 2.2), ((0, -3.6, 13.6), (9.8, 6.0, 7.0), 2.2),
             ((-7.2, 3.4, 11.0), (4.6, 5.8, 5.2), 2.0), ((7.4, 3.8, 11.4), (4.6, 5.8, 5.2), 2.0), ((0, -3.2, 8.4), (6.6, 5.0, 3.8), 1.8),
             ((-2.6, 6.5, 7.6), (4.2, 4.0, 3.0), 1.6), ((-7.4, 1.4, 18.4), (3.6, 3.6, 3.4), 1.6), ((7.4, 1.2, 18.0), (3.6, 3.6, 3.4), 1.6)]
    sack = [(Ellipsoid(c, r), k) for c, r, k in parts]

    def fn(X, Y, Z):  # the lumps first, then the relief once over all of them
        d = np.full(np.broadcast_shapes(X.shape, Y.shape, Z.shape), 1e3)
        for p, k in sack:
            d = -smax(-d, -p(X, Y, Z), k)
        return d + _hide(X, Y, Z, n1)
    box = np.array([p.bbox() for p, _k in sack])
    f.add(Func(fn, box[:, 0].min(0) - 2.5, box[:, 1].max(0) + 2.5), k=2.0)
    for i, (hip, kn, ft, s) in enumerate(LEGS):
        f.add(Hose([(*hip, 4.6 * s), (*kn, 3.9 * s), (*(A(kn) * 0.4 + A(ft) * 0.6), 3.1 * s), (*(A(ft) + A(0, 0, 1.4)), 3.3 * s)], seed + 30 + i, ring=0.42, gap=(0.7, 1.15)), k=1.3)
        f.add(Ellipsoid(A(ft) + A(0, 0, 0.9), (3.9 * s, 3.9 * s, 1.5)), k=0.7)


def _toes(f):
    for (_h, _k, ft, s), out in zip(LEGS, ((-0.45, -1.0), (0.45, -1.0), (0.1, 1.0))):
        a0 = math.atan2(out[1], out[0])
        for j in (-1.5, -0.5, 0.5, 1.5):
            a = a0 + 0.62 * j
            o = A(math.cos(a), math.sin(a), 0)
            c = A(ft) + o * 3.35 * s + A(0, 0, 0.85)
            M = np.stack([o, A(-o[1], o[0], 0), A(0, 0, 1.0)], 1)
            f.add(Ellipsoid(c, (1.35, 1.05, 1.15), M), k=0.25)
            f.add(Ellipsoid(c + o * 0.85 + A(0, 0, -0.05), (0.95, 0.72, 0.62), M), k=0.02)  # nail


def _pebble(f, rng, keep_out):
    """Crusted skin: plates split by cracks, over the whole creature except near the maw (and finer low down)."""
    if config.QUALITY == "draft" and config.FDM:
        return
    pick = config.fdm_pick
    idx = np.argwhere(np.abs(f.d) < 0.7)
    P = f.lo + idx * f.h
    lo, hi = P.min(0), P.max(0)
    out = np.zeros(len(P))
    vol = float(np.prod(hi - lo))
    top = np.clip((P[:, 2] - 11.0) / 7.0 + 0.12 * np.clip(P[:, 1], -4, 8), 0, 1)
    for size, amp, w in ((pick(1.05, 1.7), pick(0.24, 0.2), 1 - top), (pick(1.9, 2.6), pick(0.36, 0.26), top)):
        pts = rng.uniform(lo, hi, (int(vol / size ** 3), 3))
        d, _ = cKDTree(pts).query(P, k=2, workers=-1)
        e = (d[:, 1] - d[:, 0]) / (pick(0.5, 0.7) * size)
        out += w * amp * (np.clip(e, 0, 1) ** 0.6 - 0.75)
    limb = np.clip((np.hypot(P[:, 0], P[:, 1] - 3.0) - 12.0) / 2.5, 0, 1)      # softer on the tentacles
    fade = (1 - limb * pick(0.35, 1.0)) * np.clip((np.linalg.norm(P - keep_out, axis=1) - 8.0) / 2.5, 0.15, 1)
    f.d[tuple(idx.T)] -= (out * fade).astype(np.float32)


def _warts(f, rng):
    for _ in range(70):
        a, el = rng.uniform(0, 2 * math.pi), rng.uniform(-0.1, 1.5)
        d = A(math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el))
        p = f.surface_point(BODY, d, 14.0)
        if p is None or np.linalg.norm(p - MAW.c) < 9.5:
            continue
        r = rng.uniform(0.5, 1.25)
        f.add(Ellipsoid(p - d * 0.25 * r, (r, r, 0.8 * r), axes(d)), k=0.25)
        if r > 0.85 and not config.FDM:  # burst at the top
            f.sub(Sphere(p + d * r * 0.72, r * 0.42), k=0.12)


def _maw(f, rng, seed):
    pick = config.fdm_pick
    n1 = Noise3(1.7, seed + 50)
    L = MAW
    rim = []
    N = 46
    for t in np.linspace(0, 2 * math.pi, N, endpoint=False):
        x, y = gape(t)
        q = f.surface_point(L.p((x, y, -4.0)), L.R[:, 2], 14.0)
        rim.append(L.p((x, y, 1.0)) if q is None else q)
    rim = np.array(rim)
    z = (rim - L.c) @ L.R[:, 2]
    z = np.array([np.mean([z[(i + j) % N] for j in range(-3, 4)]) for i in range(N)])
    rim = np.array([L.p((*gape(2 * math.pi * i / N), z[i])) for i in range(N)])

    def hole(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, w = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        v = y + DROOP * (x / MA) ** 2
        flare = 1.0 + 0.03 * np.clip(w, -6, 4)
        r = np.sqrt((x / (MA * flare)) ** 2 + (v / (MB * flare)) ** 2)
        d = (r - 1.0) * MB * 0.8
        ridge = 0.3 * np.sin(2.1 * w + 1.5 * n1(X, Y, Z))      # ribbed gullet
        return smax(d + ridge, -5.2 - w, 1.5) * 0.8
    f.sub(Func(hole, L.c - 11, L.c + 11), k=0.7)
    # lips: two crumpled rolls
    for s, r, dz in ((1.04, 1.25, -0.1), (1.27, 0.95, -0.7)):
        P, R = [], []
        for i in list(range(N)) + [0]:
            t = 2 * math.pi * i / N
            fold = 0.5 + 0.5 * math.sin(9 * t + 2.0 * math.sin(3 * t + s))
            q = L.p((*gape(t, s), z[i] + dz))
            if s > 1.1:
                hit = f.surface_point(L.p((*gape(t, s), z[i] - 5)), L.R[:, 2], 12.0)
                q = q if hit is None else hit - L.R[:, 2] * 0.25
            P.append(q)
            R.append(r * (0.78 + 0.36 * fold))
        f.add(_limb(P, R, 2), k=0.45)
    # fangs
    for row, (s, m, ln, r, dz) in enumerate(((0.95, 25, 2.7, 0.66, 0.35), (0.86, 20, 1.9, 0.52, -1.5))):
        for j in range(m):
            t = 2 * math.pi * (j + 0.5 * row + rng.uniform(-0.22, 0.22)) / m
            x, y = gape(t, s)
            zz = float(np.interp(t % (2 * math.pi), np.linspace(0, 2 * math.pi, N + 1), np.r_[z, z[0]])) + dz
            p = L.p((x, y, zz))
            inn = -L.R @ _n(A(x / MA, (y + DROOP) / MB, 0))
            side = L.R @ _n(A(-math.sin(t), math.cos(t), 0)) * rng.uniform(-0.3, 0.3)
            d = _n(inn + L.R[:, 2] * rng.uniform(0.25, 0.75) + side)
            n = ln * rng.uniform(0.7, 1.3) * (1.2 if math.sin(t) < 0 and row == 0 else 1.0)
            r_ = r * rng.uniform(0.85, 1.15)
            f.add(_limb([p - d * 0.7, p + d * 0.45 * n, p + d * n * 0.9 + L.R[:, 2] * 0.25 * n], [max(r_, pick(0, 0.62)), max(r_ * 0.8, pick(0.4, 0.55)), pick(0.3, 0.48)], 5), k=0.1)
            f.add(Sphere(p - d * 0.3, r_ * 1.35), k=0.3)  # gum


def _eye(f, c, d, r):
    d = _n(d)
    M = axes(d, (0.05, 0.1, 1.0))
    pick = config.fdm_pick
    b = c + d * r * 0.55                             # the ball stands well out of its socket
    f.add(Sphere(c, r * 1.25), k=0.35)
    f.add(Sphere(b, r), k=0.0)
    for s in (-1, 1):  # lids: the upper one heavy
        w = pick(0.36, 0.46) if s < 0 else pick(0.3, 0.42)
        q = []
        for a in np.linspace(0, math.pi, 9):
            o = _n(M[:, 0] * math.cos(a) + M[:, 1] * s * math.sin(a) * (0.55 if s < 0 else 0.8) + d * (0.25 + 0.5 * math.sin(a)))
            q.append(b + o * r * 1.0)
        f.add(_limb(q, [w, w], 2), k=0.12)
    f.sub(_limb([b + _n(d + M[:, 1] * v) * r * 1.03 for v in (-0.42, 0.0, 0.42)], [0.14, pick(0.32, 0.36), 0.14], 4), k=0.03)


STALK = [(2.6, 6.8, 23.5, 2.7), (3.6, 9.6, 28.0, 2.0), (5.4, 9.0, 33.0, 1.65), (7.0, 4.2, 36.6, 1.5), (7.2, -1.6, 36.4, 1.55), (6.6, -5.4, 34.4, 1.8)]
LOOK = A(2.0, -24.0, 26.0)


def _stalk_head(f):
    c = A(6.3, -6.6, 33.6)
    d = _n(LOOK - c)  # at the kicking legs, and past them at the next one
    M = axes(d, (0, 0.2, 1.0))
    f.add(Ellipsoid(c, (3.3, 2.1, 2.3), M), k=0.7)
    for x, y, r in ((-2.25, 0.1, 1.1), (0.0, 0.55, 1.35), (2.25, 0.1, 1.1)):
        _eye(f, c + M[:, 0] * x + M[:, 1] * y + d * (1.55 if x == 0 else 1.05), _n(d + M[:, 0] * x * 0.14), r)
    for j in range(5):  # bristles of horn along the crown
        t = -1 + 0.5 * j
        o = _n(-d * 0.8 + A(0, 0, 1.0) + M[:, 0] * t * 0.7)
        p = c + M[:, 0] * t * 2.0 + o * 1.3
        f.add(Cone(p, p + o * (1.9 - 0.5 * abs(t)), 0.6, config.fdm_pick(0.3, 0.48)), k=0.2)


POLE = Local(A(-16.6, -7.4, 27.0), axes(_n(A(0.16, 0.1, 1.0)), (0, 1.0, 0)))
P_LO, P_HI = -10.5, 12.0


def _right_tentacle(seed):
    """Up from the shoulder, then twice round the pole."""
    a0 = 0.2
    hel = []
    for j in range(16):
        a = a0 + j * math.pi / 4
        o = POLE.R[:, 0] * math.cos(a) + POLE.R[:, 1] * math.sin(a)
        r = 1.35 - 0.018 * j
        hel.append((*(POLE.c + o * (0.4 + r) + POLE.R[:, 2] * (-2.6 + 0.36 * j)), r))
    p0 = A(hel[0][:3])
    t0 = _n(A(hel[1][:3]) - p0)
    pts = [(-7.0, 2.4, 18.4, 3.0), (-11.8, 3.6, 21.4, 2.3), (-15.0, 1.6, 23.6, 1.9), (*(p0 - t0 * 2.4 + A(0, 0.6, -0.2)), 1.5), *hel]
    return Hose(pts, seed + 61, ring=0.24, gap=(0.7, 1.3), n=420, clear=2.0)


def _pad(f, h, L=5.2, up=None, w=2.1):
    """Leaf-shaped, thorny end of a tentacle, going on from the hose."""
    pick = config.fdm_pick
    c, t, r = h.at(1.0)
    t = _n(t if up is None else t * 0.5 + _n(up) * 0.8)
    M = axes(t, (0, 1.0, 0.3))
    q = c + t * L * 0.45
    f.add(_limb([c, q], [r, r], 3), k=0.3)
    f.add(Ellipsoid(q, (w, 0.95, L * 0.6), M), k=0.4)
    for s in (-1, 1):
        f.sub(_limb([q + M[:, 1] * s * 1.0 - t * L * 0.4, q + M[:, 1] * s * 1.05 + t * L * 0.45], [0.22, 0.2], 3), k=0.15)
        for j in range(4):
            z = (-0.3 + 0.24 * j) * L
            x = w * 0.86 * math.sqrt(max(0.0, 1 - (z / (L * 0.6)) ** 2))
            o = _n(M[:, 0] * s + t * 0.45)
            f.add(Cone(q + M[:, 0] * s * x * 0.85 + t * z, q + M[:, 0] * s * x * 0.85 + t * z + o * 1.65, 0.6, pick(0.29, 0.48)), k=0.12)
            for e in (-1, 1):
                b = q + M[:, 0] * s * x * 0.45 + M[:, 1] * e * 0.7 + t * z
                f.add(Cone(b, b + _n(M[:, 1] * e + t * 0.3) * 1.05, 0.55, pick(0.3, 0.48)), k=0.12)
    f.add(Cone(q + t * L * 0.45, q + t * L * 0.86, 0.75, pick(0.3, 0.48)), k=0.2)


def _suckers(f, h, side, t0, t1, n):
    if config.FDM:
        return
    for i in range(n):
        c, t, r = h.at(t0 + (t1 - t0) * i / (n - 1))
        o = _n(A(side) - t * float(A(side) @ t))
        b = np.cross(t, o)
        for s in (-1, 1):
            d = _n(o + b * s * 0.55)
            f.add(Torus(c + d * r * 0.93, d, 0.27 * r + 0.14, 0.26), k=0.1)


# ------------------------------------------------------------------ the rat-catcher
def _catcher(f, seed):
    pick = config.fdm_pick
    n1 = Noise3(1.5, seed + 80)
    crease = lambda X, Y, Z: 0.22 * np.sin(2.6 * (Y + 0.5 * Z) + 2.2 * n1(X, Y, Z))  # noqa: E731
    pel = A(0.2, -9.6, 18.4)
    f.add(Displace(_limb([A(0.1, -2.0, 15.2), A(0.2, -6.5, 17.2), pel], [3.3, 2.9, 2.6], 5), crease, 0.3), k=0.1)  # coat rucked up at the waist
    f.add(Displace(Ellipsoid(pel + A(0, -0.8, 0.1), (2.75, 2.2, 2.1)), crease, 0.3), k=0.25)
    bx = _n(A(0, -1.0, 0.35))
    f.add(Torus(pel + A(0, 0.75, -0.2), bx, 2.42, pick(0.42, 0.5)), k=0.05)  # belt
    legs = ((pel + A(-1.45, -1.3, 0.1), A(-3.5, -16.4, 20.6), A(-4.6, -14.9, 27.6), _n(A(-0.25, -1.0, 0.12))),
            (pel + A(1.45, -1.3, 0.0), A(3.9, -16.6, 17.4), A(5.0, -21.0, 14.2), _n(A(0.35, -0.55, -0.85))))
    out = []
    for i, (hip, kn, an, toe) in enumerate(legs):
        f.add(Displace(_limb([hip, hip * 0.5 + kn * 0.5 + A(0, 0, 0.1), kn], [2.0, 1.9, 1.55], 5), crease, 0.3), k=0.35)
        d = _n(an - kn)
        f.add(_limb([kn, kn + d * 1.6], [1.55, 1.6], 3), k=0.2)
        top = kn + d * 2.1
        f.add(_limb([top, top * 0.6 + an * 0.4, an], [1.6, 1.62, 1.2], 6), k=0.05)        # boot
        f.add(Torus(top, d, 1.55, pick(0.45, 0.55)), k=0.05)                              # turned-down cuff
        f.add(Torus(top + d * 0.75, d, 1.5, pick(0.32, 0.45)), k=0.12)
        for z in (0.55, 0.75):
            f.sub(Torus(top * (1 - z) + an * z, _n(d + A(0.2, 0.2, 0)), 1.62, 0.2), k=0.12)
        toe = _n(toe - d * float(toe @ d) * 0.75)
        S = _n(np.cross(d, toe))
        M = np.stack([S, _n(np.cross(d, S)) * -1, d], 1)
        M[:, 1] = np.cross(M[:, 2], M[:, 0])
        fw = M[:, 1] if M[:, 1] @ toe > 0 else -M[:, 1]
        so = an + d * 0.95
        f.add(Ellipsoid(so + fw * 1.35, (1.25, 2.5, 1.0), M), k=0.35)
        f.add(Ellipsoid(so - fw * 0.35, (1.12, 1.25, 1.15), M), k=0.2)
        # sole and heel
        f.add(Box(so + fw * 1.25 + d * 0.85, (1.15, 2.45, pick(0.33, 0.5)), 0.3, M), k=0.04)
        f.add(Box(so - fw * 0.65 + d * 1.35, (1.0, 0.75, 0.45), 0.15, M), k=0.04)
        if not config.FDM:
            for a in (-0.45, 0.45):  # hobnails
                for b in (0.6, 1.5, 2.4):
                    f.add(Sphere(so + fw * b + S * a + d * 1.2, 0.24), k=0.03)
        out.append((hip, kn))
    # satchel strap and a patch on the seat
    f.add(Box(pel + A(-0.9, -1.3, 2.0), (0.75, 0.7, 0.3), 0.15, rot_matrix(20, -14, 10)), k=0.05)
    # the tongue has him by the thigh
    hip, kn = out[1]
    a = _n(kn - hip)
    M = axes(a, (0, 0, 1.0))
    P = [MAW.p((3.4, -2.4, -2.5)), MAW.p((3.9, -2.7, 0.5))]
    for j in range(13):
        q = -0.5 * math.pi + 0.62 * j
        P.append(hip + a * (1.2 + 0.23 * j) + (M[:, 0] * math.cos(q) + M[:, 1] * math.sin(q)) * 2.35)
    P.append(P[-1] + a * 1.0 + A(0.4, 0, 0.9))
    P.append(P[-1] + A(0.7, -0.6, 1.0))
    f.add(_limb(P, [1.4, 1.2, 0.95, 0.85, 0.75, 0.7, pick(0.42, 0.55)], 3), k=0.1)
    # one hand on the lip
    x, y = gape(math.radians(214), 1.0)
    w = MAW.p((x * 0.78, y * 0.72, 1.6))
    e = MAW.p((x * 0.3, y * 0.35, -1.5))
    f.add(Displace(_limb([e, e * 0.3 + w * 0.7], [1.5, 1.3], 4), crease, 0.3), k=0.15)
    f.add(_limb([e, w], [0.95, 0.75], 4), k=0.1)
    kn_ = MAW.p((x * 1.0, y * 0.95, 2.75))
    f.add(_limb([w, kn_], [0.8, 0.95], 3), k=0.25)
    along = MAW.R @ _n(A(-y, x, 0))
    for j in range(4):
        b = kn_ + along * (j - 1.5) * pick(0.72, 0.85)
        o = MAW.R @ _n(A(x, y, 0))
        f.add(_limb([b, b + o * 1.0 + MAW.R[:, 2] * 0.1, b + o * 1.9 - MAW.R[:, 2] * 0.75, b + o * 2.3 - MAW.R[:, 2] * 1.4], [pick(0.45, 0.52), pick(0.43, 0.5), pick(0.41, 0.5), pick(0.39, 0.5)], 5), k=0.05)


def _pole(f):
    pick = config.fdm_pick
    L = POLE
    f.add(L.cone((0, 0, P_LO), (0, 0, P_HI), pick(0.55, 0.65)), k=0.05)
    f.add(L.cone((0, 0, P_LO), (0, 0, P_LO + 1.0), 0.72), k=0.05)
    for z in (-7.4, 4.6, 8.0):  # joints of the cane
        f.add(Torus(L.p((0, 0, z)), L.R[:, 2], 0.5, 0.26), k=0.08)
    z = P_HI - 1.0
    bar = _n(A(1.0, -0.35, 0))
    c = L.p((0, 0, z))
    f.add(Cone(c - bar * 3.6, c + bar * 3.6, pick(0.45, 0.6)), k=0.08)
    f.add(L.sphere((0, 0, P_HI), 0.85), k=0.1)
    f.add(_limb([c + A(0, 0, 0.6) - bar * 0.6, c - A(0, 0, 0.6) + bar * 0.6], [0.72, 0.72], 2), k=0.1)  # lashing
    # the bag: hung by the tails, noses down
    for q, yaw, s, dz in ((-2.4, 20, 1.15, 0.0), (2.5, 165, 1.25, -0.4)):
        b = c + bar * q
        R = rot_matrix(0, 0, yaw) @ np.stack([A(1.0, 0, 0), A(0, 0, 1.0), A(0, -1.0, 0)], 1)
        o = Local(b + A(0, 0, -4.4 + dz), R)
        _rat(f, o, s, dead=True, tail=[b + A(0.2, 0, -1.2), b + A(0, 0, 0.1)])
        f.add(Torus(b, bar, 0.62, pick(0.3, 0.45)), k=0.08)
        if config.FDM:
            f.add(_limb([b, o.p((0, 1.5, 0))], [0.65, 0.8], 3), k=0.2)


def build(seed=1140):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    D = META["diam"]
    h = 0.13
    f, g = new_field(D, 43.0, h), new_field(D, 13.0, h)
    _quay(g, seed)
    _sewage(g, seed)
    _blocks(g, seed)
    _refuse(g, rng, seed)
    _hat(g)
    # ---- the creature
    _body(f, seed)
    st = Hose(STALK, seed + 60, ring=0.26, gap=(0.7, 1.2), clear=1.5)
    f.add(st, k=1.6)
    rt = _right_tentacle(seed)
    f.add(rt, k=1.0)
    bite = A(15.75, -11.6, 7.45)
    lt = Hose([(7.2, 2.2, 18.0, 3.0), (12.6, 3.6, 19.6, 2.3), (18.2, 1.4, 17.6, 1.95), (20.6, -3.4, 13.0, 1.6), (19.6, -8.2, 8.8, 1.25),
               (*(bite + A(1.2, 0.6, 0.0)), 0.95), (*(bite + A(-1.4, 1.2, 0.5)), 0.9), (12.6, -8.6, 10.6, 0.95)], seed + 62, ring=0.24, gap=(0.7, 1.3), n=420, clear=2.0)
    f.add(lt, k=1.0)
    _pebble(f, rng, MAW.c)
    _warts(f, rng)
    _toes(f)
    _suckers(f, rt, (0, -0.3, -1.0), 0.14, 0.42, 9)
    _suckers(f, lt, (0, -0.5, -1.0), 0.14, 0.7, 14)
    top = f.surface_point(BODY, (0, 0.15, 1.0), 14.0)
    HEAD_TOP = float(top[2])
    _maw(f, rng, seed)
    _stalk_head(f)
    _pole(f)
    _pad(f, rt, 5.0, up=(-0.6, -0.4, 0.9))
    _pad(f, lt, 5.0, up=(-0.35, 0.0, 1.0), w=1.9)
    _catcher(f, seed)
    _terrier(f)
    X, Y, Z = g.grid()
    R_top = base_dims(D)[2]
    g.d = smax(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2 - 0.05 * np.clip(Z, 0, 6)), 0.25).astype(np.float32)
    merge(f, g, 0.12)
    parts = finish(f, D, 0.004).decompose()
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the body (stalk, pole and tentacles excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/otyugh.py",
#  "items": [
#   {"id": "detail:otyugh", "name": "Otyugh", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.8, "preview": "dnd-minis/previews/detail/otyugh.jpg", "hp": 114, "armor_class": 14, "challenge": 5.0, "stat_block": "Otyugh (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["caves", "laboratory", "ruins", "sewer", "swamp", "underdark"],
#     "features": ["eye stalk", "maw", "rats", "sewer", "spiked tentacles", "swallowed rat-catcher", "teeth", "terrier", "three legs"],
#     "gear": ["bones", "hat", "rat-catcher's pole", "refuse", "skull"],
#     "pose": ["tipping off a sewer quay, a rat-catcher head first in its maw"],
#     "race": ["otyugh"],
#     "role": ["scavenger"],
#     "weapons": ["bite", "tentacles"]}}
#  ]}
# ///
