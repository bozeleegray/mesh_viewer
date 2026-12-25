"""Humbaba (Huwawa), Large, 50 mm base: the giant whom Enlil set to guard the Cedar Forest, fought by Gilgamesh and Enkidu
in the Epic of Gilgamesh. He comes out of the trees over a felled cedar, one paw raised to strike, one hooked in a trunk.

Detail pass: a body of his own, no longer the human kit (`myth_kit.py`) scaled up with grooves in a human face.
- Face: one coiled gut, as on the Old Babylonian clay masks of him: rows that double back across the brow, a loop round
  each eye, rings round the roaring mouth and coils down the cheeks, with more loops hanging as a beard.
- Body: broad and heavy, covered in overlapping horny scales, larger over the shoulders and back, plates down the belly.
- Forearms and paws of a lion, shaggy, with pads and hooked claws; shanks and talons of a vulture; the horns of a wild
  bull; a tail that ends in a snake's head, reared to strike.
- A short fleece skirt of tufted tiers (the Sumerian kaunakes) under a rolled belt.

Base (earth): the Cedar Forest. A cedar of Lebanon with flat boughs, scored by his claws; the trunk the heroes felled, its
rings showing, with a bronze axe left in it; the stump; a shield torn by three claws; cones and roots.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter, label

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix
from detailed.bodyfur import LockFur
from detailed.canine import FurRegion, _n, fur_pass
from detailed.thunderbird import _foot, _grad, _limb, _shard
from detailed.undead import spline

META = {"name": "Humbaba", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 122, 96)}
TAGS = {"category": "monster", "race": "humbaba", "creature_type": "giant", "role": "guardian of the forest",
        "weapons": ["claws", "talons", "horns", "bite"], "gear": ["fleece skirt", "belt"], "armor": "none",
        "features": ["coiled gut face", "bull horns", "lion paws", "vulture talons", "scaled hide", "snake-headed tail", "giant"],
        "pose": "striding over a felled cedar, one paw raised to strike"}
HEAD_TOP = None

TREE = np.array([15.6, 9.4])  # foot of the standing cedar
LOG = (np.array([-3.6, -12.4, 2.5]), np.array([20.4, -4.4, 2.3]))  # axis of the felled one


# ---------------------------------------------------------------- the forest
def _ground(H, R_top, seed):
    n1, n2, n3, n4 = Noise2(6.0, seed), Noise2(1.7, seed + 1), Noise2(5.0, seed + 2), Noise2(0.55, seed + 3)

    def fn(X, Y, Z):
        x, y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        r = np.hypot(x, y)
        top = 0.75 + 0.2 * n1(x, y) + 0.12 * n2(x, y) + 0.09 * n4(x, y) + 0.3 * np.clip(1 - np.abs(n3(x, y)) / 0.09, 0, 1)  # litter, roots
        top = top * np.clip((R_top - 0.25 - r) / 0.9, 0, 1) ** 0.5
        return np.maximum((Z - H - top) * 0.8, r - (R_top - 0.25))
    return Func(fn, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 1.7))


def _bark(a, b, r0, r1, seed, rough=0.3):
    """A sawn length of trunk from a to b: furrowed bark on the side, growth rings on the ends."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ln = float(np.linalg.norm(b - a))
    w = (b - a) / ln
    u = _n(np.cross(w, (0.3, 0.1, 1.0) if abs(w[2]) < 0.8 else (1.0, 0, 0)))
    v = np.cross(w, u)
    nz, big = Noise3(0.95, seed), Noise3(4.0, seed + 1)

    def fn(X, Y, Z):
        dx, dy, dz = X - a[0], Y - a[1], Z - a[2]
        p, q, h = (dx * e[0] + dy * e[1] + dz * e[2] for e in (u, v, w))
        rad = np.sqrt(p * p + q * q)
        side = rad - (r0 + (r1 - r0) * np.clip(h / ln, 0, 1)) + 0.25 * big(p, q, h)
        side = side + rough * (0.75 - 1.7 * np.minimum(np.abs(nz(p, q, h * 0.27)), 0.45))
        s = rad / 0.62
        cap = np.maximum(-h, h - ln) + 0.17 * np.abs(2 * (s - np.floor(s)) - 1)
        return np.maximum(side, cap) * 0.8
    m = max(r0, r1) + 0.6
    return Func(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def _cedar(f, P, rng, seed):
    """A cedar of Lebanon: a leaning trunk and level boughs, each a flat spray of needle tufts."""
    fp = config.fdm_pick
    nz = Noise3(0.8, seed)
    path = [P(*TREE, -0.4), P(15.8, 9.4, 12), P(15.4, 9.2, 26), P(15.0, 9.4, 38), P(14.4, 9.8, 48.5)]
    f.add(Displace(_limb(path, [3.0, 2.35, 2.0, 1.45, 0.7], 6), lambda X, Y, Z: 0.5 * (0.6 - 1.7 * np.minimum(np.abs(nz(X, Y, Z * 0.2)), 0.5)), 0.4), k=0.2)
    for a, l_ in ((200, 4.6), (262, 4.4), (320, 4.0), (30, 4.0), (100, 5.0), (150, 4.6)):  # roots
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        c = P(*TREE, 0)
        f.add(_limb([c + (0, 0, 3.4) + d * 1.6, c + d * 3.0 + (0, 0, 1.6), c + d * l_ + (0, 0, 0.4)], [1.1, 1.0, 0.6], 5), k=0.6)
    # (height, bearing, length of the bough, half width of the spray)
    boughs = ((30.0, 45, 5.6, 2.6), (32.5, 118, 6.6, 3.0), (37.5, -30, 6.4, 3.0), (38.6, 72, 6.0, 3.0), (39.8, 160, 7.4, 3.2), (42.6, 262, 6.4, 3.0),
              (44.2, 20, 6.0, 2.8), (45.0, 120, 6.2, 2.9), (47.6, 205, 5.2, 2.6), (48.4, 320, 4.8, 2.5), (49.8, 80, 3.4, 2.3))
    for i, (z, a, ln, w) in enumerate(boughs):
        t = np.interp(z, [0, 12, 26, 38, 48.5], np.arange(5))
        j = min(int(t), 3)
        c = path[j] + (path[j + 1] - path[j]) * (t - j)
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        s = np.array([-d[1], d[0], 0])
        up = np.array([0, 0, 1.0])
        lim = 24.2 - 1.0  # stay over the base
        while np.hypot(*(c + d * (ln + 0.6))[:2]) > lim:
            ln -= 0.2
        f.add(_limb([c - up * 1.0, c + d * ln * 0.5 - up * 0.2, c + d * ln * 0.95 + up * 0.1], [0.95, 0.75, 0.55], 5), k=0.3)
        for lx, ly, rx, ry in ((0.62, 0.0, ln * 0.42, w * 0.72), (0.5, 0.55, ln * 0.3, w * 0.5), (0.55, -0.55, ln * 0.3, w * 0.5), (0.88, 0.2, ln * 0.22, w * 0.45)):
            o = c + d * ln * lx + s * w * ly + up * (0.25 - 0.25 * abs(ly))
            M = np.stack([d, s, up], 1)
            f.add(Ellipsoid(o, (rx, ry, 0.72), M), k=0.25)
            for _ in range(int(9 * rx * ry) + 6):  # tufts over the spray and round its edge
                th, q = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1))
                r_ = np.array([rx * q * math.cos(th), ry * q * math.sin(th), 0.62 * math.sqrt(max(0, 1 - q * q))])
                g = _n(np.array([math.cos(th) * q, math.sin(th) * q, 0.55 + 0.6 * (1 - q)]) + rng.uniform(-0.25, 0.25, 3))
                p = o + M @ r_
                if np.hypot(*p[:2]) < 24.0:
                    f.add(Cone(p, p + M @ g * 0.62, fp(0.38, 0.5), fp(0.31, 0.42)), k=0.05)
        for q in (0.45, 0.75):  # upright cones
            if (i + int(q * 4)) % 3 == 0:
                o = c + d * ln * q + s * w * 0.25 + up * 0.8
                f.add(Ellipsoid(o + up * 0.7, (0.62, 0.62, 1.05)), k=0.08)
    for z, a, l_ in ((9.0, -20, 2.6), (15.0, 95, 3.4), (20.5, 10, 3.0), (24.5, 140, 3.0)):  # dead snags
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.25])
        c = P(15.7, 9.3, z)
        f.add(_limb([c, c + d * (1.8 + l_ * 0.5), c + d * (1.8 + l_) + (0, 0, 0.4)], [0.8, 0.6, fp(0.42, 0.5)], 4), k=0.3)


def _props(f, P, rng, seed):
    fp, rf = config.fdm_pick, config.r_feature
    a, b = (P(*q) for q in LOG)
    f.add(_bark(a, b, 2.75, 2.35, seed), k=0.1)
    w = _n(b - a)
    for t, an, l_ in ((5.2, 200, 1.7), (17.5, 95, 2.6), (21.0, 160, 1.5)):  # lopped branches
        c, d = a + w * t, np.array([math.cos(math.radians(an)) * 0.6, -0.55 if an != 95 else 0.5, 0.75])
        f.add(_limb([c + d * 1.6, c + d * (2.4 + l_)], [0.85, 0.7], 2), k=0.25)
    # stump, with the hinge of splinters where the tree broke away
    c = P(-14.0, -3.6, 0.0)
    f.add(_bark(c - (0, 0, 0.5), c + (0.15, 0, 4.2), 3.25, 2.75, seed + 5), k=0.15)
    f.sub(Ellipsoid(c + (-2.0, -1.8, 4.9), (2.4, 2.2, 1.3), rot_matrix(18, -18, 0)), k=0.08)
    for i in range(6):
        q = c + (1.9 - 0.35 * i, 0.8 + 0.25 * (i % 3), 3.7)
        f.add(_limb([q, q + (0.1, 0.1, 1.2 + 0.9 * ((i * 2) % 3))], [0.62, fp(0.32, 0.48)], 2), k=0.06)
    for an, l_ in ((150, 5.0), (215, 5.2), (285, 4.8), (75, 4.8), (20, 4.6)):
        d = np.array([math.cos(math.radians(an)), math.sin(math.radians(an)), 0])
        f.add(_limb([c + (0, 0, 2.0) + d * 2.2, c + d * 3.6 + (0, 0, 1.2), c + d * l_ + (0, 0, 0.4)], [0.95, 0.85, 0.55], 5), k=0.5)
    # the bronze axe, left in the log
    c = a + w * 18.4 + (0, 0, 3.0)
    d = _n(np.array([0.30, -0.62, 0.62]))  # along the haft
    e = _n(np.cross(np.cross(d, (0, 0, -1.0)), d))  # the way the blade points, square to the haft
    n = np.cross(d, e)
    o = c - e * 1.5  # the eye
    f.add(_limb([o - d * 1.7, o + d * 5, o + d * 11.0 + e * 0.35], [0.62, 0.55, 0.62], 4), k=0.05)
    f.add(Sphere(o + d * 11.2 + e * 0.35, 0.82), k=0.15)
    for t in np.linspace(7.0, 10.0, 6):  # grip binding
        f.add(_limb([o + d * t - n * 0.3, o + d * (t + 0.1) - e * 0.42, o + d * t + n * 0.3], [0.3] * 3, 2), k=0.08)

    def blade(X, Y, Z):
        h, q, t = ((X - o[0]) * g[0] + (Y - o[1]) * g[1] + (Z - o[2]) * g[2] for g in (d, e, n))
        half = 1.0 + 0.2 * np.clip(q, 0, 4) ** 1.7
        return np.maximum(np.maximum(np.abs(h) - half, np.abs(t) - (0.72 - 0.1 * np.clip(q, 0, 4))), np.maximum(-q - 0.3, np.hypot(q, h * 0.8) - 3.5)) * 0.8
    f.add(Func(blade, o - 4.6, o + 4.6), k=0.05)
    for s in (-0.95, 0.95):
        f.add(_limb([o + d * s + n * 0.55 * math.cos(q) - e * 0.85 * math.sin(q) for q in np.linspace(0, math.pi, 7)], [0.34] * 7, 2), k=0.05)
    # shield, thrown down on the roots, torn from rim to rim by three claws
    c, R = P(-12.6, -14.0, 1.9), rot_matrix(20, -14, 0)
    G = lambda x, y, z: c + R @ np.array([x, y, z], float)  # noqa: E731

    def disc(X, Y, Z):
        x, y, z = ((X - c[0]) * R[0, i] + (Y - c[1]) * R[1, i] + (Z - c[2]) * R[2, i] for i in range(3))
        r = np.hypot(x, y)
        s = r / 1.15
        face = z - 0.075 * (3.9 ** 2 - r * r) * 0.6 - 0.12 * np.abs(2 * (s - np.floor(s)) - 1)
        return np.maximum(np.maximum(r - 4.1, face - 0.35), -z - 1.6) * 0.8
    f.add(Func(disc, c - 5.0, c + 5.0), k=0.1)
    f.add(_limb([G(4.05 * math.cos(q), 4.05 * math.sin(q), 0.15) for q in np.linspace(0, 2 * math.pi, 25)], [0.48] * 25, 2), k=0.06)
    f.add(Ellipsoid(G(0.0, 0, 0.9), (1.25, 1.25, 1.0), R), k=0.08)
    for q in np.linspace(0, 2 * math.pi, 12, endpoint=False):
        f.add(Sphere(G(2.95 * math.cos(q), 2.95 * math.sin(q), 0.7), 0.36), k=0.03)
    for s in (-1.5, 0.0, 1.5):  # clean through
        f.sub(Ellipsoid(G(-0.62 * s + 0.3, 0.78 * s + 0.4, 0.7), (3.5 - 0.35 * abs(s), 0.4, 1.7), R @ rot_matrix(0, 0, 38)), k=0.05)
    # fallen cones, sticks and stones
    for x, y, an in ((3.0, -19.6, 25), (7.6, -16.2, 100), (-20.6, 2.4, 60), (-1.0, 20.6, 140), (8.6, 17.6, 10), (-5.4, -18.6, 160)):
        R2 = rot_matrix(0, 0, an) @ rot_matrix(0, 84, 0)
        o = P(x, y, 1.35)
        f.add(Ellipsoid(o, (0.95, 0.95, 1.5), R2), k=0.1)
        for i in range(5):
            for j in range(7):
                q, h = 2 * math.pi * (j + 0.5 * (i % 2)) / 7, -1.0 + 0.5 * i
                r = 0.95 * math.sqrt(max(0, 1 - (h / 1.5) ** 2))
                f.add(Ellipsoid(o + R2 @ np.array([r * math.cos(q), r * math.sin(q), h]), (0.34, 0.34, 0.24), R2), k=0.03)
    for x, y, an, l_ in ((1.6, -21.6, 5, 2.6), (-20.6, -7.6, 80, 2.0), (4.6, 20.8, 160, 2.8), (21.8, -1.0, 100, 1.8)):
        d = np.array([math.cos(math.radians(an)), math.sin(math.radians(an)), 0.03])
        f.add(_limb([P(x, y, 1.05) - d * l_, P(x, y, 1.2), P(x, y, 1.05) + d * l_], [0.45, 0.5, rf(0.36)], 3), k=0.1)
    for _ in range(16):
        q, r = rng.uniform(0, 2 * math.pi), rng.uniform(10, 21.5)
        s = rng.uniform(0.5, 1.0)
        f.add(_shard((r * math.cos(q), r * math.sin(q)), a[2] - 2.0, s, s, rng.uniform(-14, 14, 2), int(rng.integers(1e6)), sides=5), k=0.06)


# ---------------------------------------------------------------- the parts of beasts
def _paw(f, c, toes, back, s, sx, spread=1.0, hook=1.0):
    """A lion's paw at c (centre of the palm). toes: where the toes point; back: out of the back of the hand."""
    t = _n(np.asarray(toes, float))
    u = np.asarray(back, float)
    u = _n(u - t * float(u @ t))
    M = np.stack([np.cross(t, u), t, u], 1)
    G = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", Ellipsoid(c, np.array([2.0, 2.0, 1.25]) * s, M), 0.5)]
    toe = [(-1.55, 1.3, -24), (-0.55, 1.75, -8), (0.55, 1.75, 8), (1.55, 1.3, 24)]
    for x, y, a in toe:
        a = math.radians(a * spread)
        d = np.array([math.sin(a), math.cos(a), 0])
        o = np.array([x * (0.9 + 0.1 * spread), y - 0.4, 0.15])
        k = o + d * 1.15 + (0, 0, 0.5)
        e = o + d * 2.05 + (0, 0, 0.0)
        ops += [("add", _limb([G(*(o - d * 0.8)), G(*k), G(*e)], np.array([0.85, 0.82, 0.78]) * s, 4), 0.15),
                ("add", Ellipsoid(G(*(e - d * 0.35 - np.array([0, 0, 0.55]))), np.array([0.6, 0.72, 0.5]) * s, M), 0.08)]  # pad
        r0, tip = 0.5 * s, fp(0.31, 0.5)
        ops.append(("add", _limb([G(*(e + (0, 0, 0.3))), G(*(e + d * 0.95 + (0, 0, 0.35))), G(*(e + d * 1.75 - np.array([0, 0, 0.25 * hook]))), G(*(e + d * 2.05 - np.array([0, 0, 1.15 * hook])))],
                                [r0, r0 * 0.95, max(r0 * 0.75, tip), tip], 5), 0.06))
    for x, y, r in ((-0.75, -0.25, 0.75), (0.75, -0.25, 0.75), (0, 0.25, 0.85)):  # palm pad, three lobes
        ops.append(("add", Ellipsoid(G(x, y, -1.05), np.array([r, 0.7, 0.45]) * s, M), 0.12))
    i = -1 if (np.cross(t, u)[0] * sx) > 0 else 1  # dewclaw on the inner side
    ops += [("add", _limb([G(i * 1.4, -1.0, 0), G(i * 2.25, -0.4, -0.2), G(i * 2.6, 0.3, -0.4)], np.array([0.75, 0.68, 0.6]) * s, 4), 0.2),
            ("add", _limb([G(i * 2.6, 0.3, -0.3), G(i * 2.85, 1.05, -0.5), G(i * 2.7, 1.5, -1.2)], [0.46 * s, max(0.38 * s, tip), tip], 4), 0.06)]
    f.apply_ops(ops)


def _snake_head(f, c, fwd, up, s):
    fwd = _n(fwd)
    side = _n(np.cross(fwd, up))
    M = np.stack([side, fwd, np.cross(side, fwd)], 1)
    G = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", Ellipsoid(G(0, 0.3, 0.25), np.array([1.6, 1.7, 0.95]) * s, M), 0.4),
           ("add", _limb([G(0, 1.0, 0.55), G(0, 2.6, 0.75), G(0, 3.6, 0.65)], np.array([1.05, 0.9, 0.68]) * s, 4), 0.25),
           ("add", _limb([G(0, 0.4, -0.5), G(0, 1.8, -1.35), G(0, 2.9, -1.9)], np.array([0.95, 0.66, 0.5]) * s, 4), 0.15),
           ("add", _limb([G(0, 1.0, -0.4), G(0, 2.4, -0.95), G(0, 3.6, -1.0)], np.array([0.4, 0.36, 0.32]) * s, 4), 0.05)]
    for sx in (-1, 1):
        ops += [("add", Ellipsoid(G(sx * 1.05, -0.1, 0.05), np.array([0.8, 1.2, 0.75]) * s, M), 0.25),
                ("add", _limb([G(sx * 0.55, 2.2, 1.35), G(sx * 1.0, 1.2, 1.35), G(sx * 1.1, 0.3, 1.0)], np.array([0.26, 0.32, 0.26]) * s, 3), 0.1),
                ("add", Sphere(G(sx * 0.98, 1.3, 0.92), 0.42 * s), 0.03),
                ("add", _limb([G(sx * 0.45, 3.2, 0.25), G(sx * 0.47, 3.25, -0.85)], [0.36 * s, fp(0.3, 0.46)], 2), 0.05),
                ("sub", Sphere(G(sx * 0.32, 4.2, 0.95), 0.17 * s), 0.05)]
    f.apply_ops(ops)


# ---------------------------------------------------------------- the face
RX, RY, RZ = 4.9, 4.5, 5.3  # radii of the head


def _face_y(x, z):
    """Depth of the face at (x, z) in the frame of the head: a rounded mask with brow, cheeks and muzzle."""
    y = RY * np.sqrt(np.clip(1 - (x / RX) ** 2 - (z / RZ) ** 2, 0.02, 1))
    y = y + 0.75 * np.exp(-((z - 2.0) / 0.9) ** 2 - (x / 3.2) ** 2)  # brow
    y = y + 0.55 * np.exp(-((np.abs(x) - 2.7) / 1.0) ** 2 - ((z + 0.9) / 1.0) ** 2)  # cheeks
    y = y + 1.25 * np.exp(-(x / 2.6) ** 2 - ((z + 2.7) / 2.0) ** 2)  # muzzle
    return -y


def _face(f, hc, HM, rng):
    fp = config.fdm_pick
    L = lambda q: hc + HM @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r, M=np.eye(3): Ellipsoid(L(q), r, HM @ M)  # noqa: E731

    def mask(X, Y, Z):
        x, y, z = ((X - hc[0]) * HM[0, i] + (Y - hc[1]) * HM[1, i] + (Z - hc[2]) * HM[2, i] for i in range(3))
        d = np.maximum((_face_y(x, z) + 0.1 - y) * 0.6, y - 0.5)
        return np.maximum(d, (np.sqrt((x / RX) ** 2 + (z / RZ) ** 2) - 0.96) * 4.0)
    f.add(Func(mask, hc - 7.6, hc + 7.6), k=0.3)
    f.sub(E((0, -5.4, -2.8), (2.05, 3.1, 1.35)), k=0.15)  # the roar
    f.add(_limb([L((0, -2.6, -3.3)), L((0, -4.2, -3.55)), L((0, -5.1, -3.6))], [0.95, 0.8, 0.6], 4), k=0.1)  # tongue
    for sx in (-1, 1):
        f.sub(E((sx * 1.85, _face_y(1.85, 0.75) - 0.1, 0.75), (0.95, 0.75, 0.85)), k=0.1)
    tip = fp(0.3, 0.46)
    for top in (True, False):  # teeth: fangs at the corners, blunt between
        for i, x in enumerate(np.linspace(-1.55, 1.55, 7)):
            c = math.sqrt(1 - (x / 2.15) ** 2)
            fang = i in (1, 5)
            z0 = -2.8 + (1 if top else -1) * 1.38 * c
            l_ = (1.25 if fang else 0.62) * (1 if top else 0.85)
            y = _face_y(x, z0) + 0.45
            f.add(_limb([L((x, y + 0.15, z0 + (0.2 if top else -0.2))), L((x, y, z0 - (l_ if top else -l_)))], [0.4 if fang else 0.36, tip], 2), k=0.03)
    r = fp(0.46, 0.5)

    def gut(pts, rad=r, lift=0.0, n=7):
        """One run of the gut through (x, z) points of the face, laid on its surface, with the pinches of a bowel."""
        q2 = np.array(spline([np.array([x, z], float) for x, z in pts], n))
        q = [L((x, float(_face_y(x, z)) - lift, z)) for x, z in q2]
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))])
        f.add(_limb(q, rad * (1 + 0.07 * np.sin(s * 2 * math.pi / 1.15)), 2), k=0.04)
    mir = lambda pts: [(-x, z) for x, z in pts]  # noqa: E731
    # brow: a single run doubling back on itself from the crown down to the bridge of the nose
    gut([(-1.5, 4.75), (0, 4.85), (1.5, 4.75), (2.55, 4.3), (2.2, 3.85), (0, 3.92), (-2.2, 3.85), (-3.2, 3.4), (-2.9, 2.92), (-1.2, 2.95), (0, 2.8), (1.2, 2.95), (2.9, 2.92), (3.6, 2.4),
         (3.2, 2.02), (1.6, 2.1), (0.45, 1.6), (0, 1.3), (-0.45, 1.6), (-1.6, 2.1), (-3.2, 2.02), (-3.75, 2.45)], lift=0.12)
    for m in (lambda p: p, mir):
        # round the eye, then out over the cheekbone, down the jaw and back up beside the mouth
        gut(m([(0.6, 1.0), (0.95, -0.2), (1.9, -0.62), (2.95, -0.15), (3.25, 0.85), (2.95, 1.45)]), rad=fp(0.4, 0.46))
        gut(m([(4.0, 2.1), (4.15, 1.1), (4.0, 0.0), (3.5, -0.95), (2.4, -1.4), (1.75, -1.3)]))
        gut(m([(4.45, 0.4), (4.45, -0.8), (4.0, -1.7), (3.05, -2.1), (2.95, -2.9), (2.55, -3.9), (1.5, -4.55), (0, -4.75)]), lift=0.05)
        gut(m([(4.2, -2.3), (3.9, -2.8), (3.75, -3.5), (3.2, -4.0)]))
        # eye: a staring ball with a drilled pupil under a heavy lid
        x, y = m([(1.85, 0.75)])[0]
        ey = float(_face_y(1.85, 0.75))
        f.add(Sphere(L((x, ey - 0.05, y)), 0.84), k=0.0)
        f.sub(Sphere(L((x * 0.97, ey - 1.0, y - 0.05)), 0.27), k=0.04)
        f.add(_limb([L((x - 0.9, ey - 0.1, y + 0.3)), L((x, ey - 0.72, y + 0.62)), L((x + 0.9, ey - 0.1, y + 0.3))], [0.28, 0.34, 0.28], 4), k=0.05)
    gut([(-2.05, -1.95), (-1.1, -1.42), (0, -1.3), (1.1, -1.42), (2.05, -1.95), (2.3, -2.75), (1.95, -3.6), (1.05, -4.08), (0, -4.2), (-1.05, -4.08), (-1.95, -3.6), (-2.3, -2.75), (-2.05, -1.95)],
        rad=fp(0.42, 0.48), lift=0.1)  # lips
    # nose: a fat bulb between two curled wings
    ny = float(_face_y(0, -0.4))
    f.add(_limb([L((0, ny - 0.1, 1.3)), L((0, ny - 0.75, 0.3)), L((0, ny - 0.95, -0.45))], [0.5, 0.72, 1.0], 5), k=0.15)
    for sx in (-1, 1):
        f.add(E((sx * 1.05, ny - 0.4, -0.62), (0.72, 0.8, 0.62)), k=0.1)
        f.sub(E((sx * 0.72, ny - 1.15, -1.15), (0.3, 0.42, 0.3)), k=0.06)
    # beard: loops of gut hanging from the jaw
    for row, (n, y0, z0, l_, wd) in enumerate(((6, -2.6, -4.3, 6.6, 5.9), (5, -3.9, -5.0, 5.0, 4.7), (4, -4.8, -5.2, 3.3, 3.5))):
        for i in range(n):
            x = (i - (n - 1) / 2) * wd / (n - 1) * 1.05
            ln = l_ * (1 - 0.35 * abs(x / 3.3) ** 2) + rng.uniform(-0.25, 0.25)
            w, z1, yb = 0.47, z0 + 0.13 * x * x, y0 + 0.13 * x * x
            q = [hc + HM @ np.array([x + sx * w * g, yb + 0.5, z1]) - np.array([0, 0.12 * h * ln, h * ln]) for sx, g, h in
                 ((-1, 0.8, 0.0), (-1, 1.0, 0.45), (-1, 1.0, 0.85), (0, 0, 1.03), (1, 1.0, 0.85), (1, 1.0, 0.45), (1, 0.8, 0.0))]
            f.add(_limb(q, [r] * 7, 5), k=0.05)
    f.add(_limb([L((0, -2.2, -5.6)), L((0, -2.4, -5.6)) - (0, 0, 3.4)], [1.7, 1.2], 3), k=0.1)  # what they hang on


def build(seed=3131):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-24.8, -24.8, H - 0.6), (24.8, 24.8, H + 53.5), config.vox(0.178))
    f.add(_ground(H, R_top, seed + 1))
    _props(f, P, rng, seed + 11)
    _cedar(f, P, rng, seed + 31)

    # ---- the body, also in a field of its own, as the form that the scales follow
    hc = P(0.2, -5.2, 38.4)
    HM = rot_matrix(9, 0, -7)
    chest, belly, pel = P(0, 0.2, 29.2), P(0, 0.2, 23.0), P(0, 1.6, 18.2)
    b = Field((-19.0, -13.0, H + 1.0), (19.0, 11.0, H + 41.0), config.vox(0.2))
    ops = [("add", Ellipsoid(chest, (6.9, 4.5, 5.6), rot_matrix(12, 0, 0)), 0.0), ("add", Ellipsoid(belly, (5.4, 4.5, 4.9)), 1.6), ("add", Ellipsoid(pel, (5.2, 4.2, 3.6)), 1.4),
           ("add", _limb([P(0, 0.6, 33.0), P(0, -1.6, 35.6), hc + (0, 1.4, -0.6)], [4.0, 3.6, 3.4], 4), 1.2)]
    arms = {-1: (P(-7.6, 0.6, 32.0), P(-14.4, 2.2, 29.8), P(-16.4, -3.2, 35.4)), 1: (P(7.6, 0.6, 32.0), P(13.4, -2.6, 27.2), P(14.6, 3.2, 31.0))}
    legs = {-1: (P(-3.6, 1.8, 17.4), P(-6.4, -1.8, 11.4), P(-6.9, 3.4, 6.4), P(-7.0, 1.2, 1.75)), 1: (P(3.5, 1.4, 16.2), P(6.0, -6.6, 13.9), P(6.1, -4.2, 9.2), P(6.2, -8.0, 5.95))}
    for sx, (sh, el, wr) in arms.items():
        ax = _n(el - sh)
        ops += [("add", Ellipsoid(P(sx * 3.1, -3.0, 30.0), (3.5, 1.7, 2.5), rot_matrix(8, sx * 14, 0)), 0.35),  # breast
                ("add", _limb([P(sx * 1.6, 1.2, 35.4), P(sx * 5.0, 1.2, 34.0), sh + (0, 0.2, 0.8)], [2.2, 2.1, 2.0], 3), 0.8),  # trapezius
                ("add", Ellipsoid(sh + ax * 0.6 + (0, 0, 0.4), (3.0, 3.1, 3.3)), 0.6), ("add", _limb([sh, sh + (el - sh) * 0.55, el], [2.5, 2.35, 1.9], 4), 0.6),
                ("add", _limb([sh + ax * 2.6 + (0, -0.7, 0.7), sh + ax * 4.4 + (0, -0.9, 0.7), sh + ax * 6.2 + (0, -0.4, 0.3)], [1.5, 1.75, 1.2], 4), 0.35),  # biceps
                ("add", Sphere(el, 1.95), 0.4), ("add", _limb([el, el + (wr - el) * 0.35, wr], [2.0, 2.35, 1.6], 4), 0.4),
                ("add", _limb([P(sx * 5.4, 2.2, 31.5), P(sx * 5.6, 2.0, 27.0), P(sx * 4.2, 1.6, 22.0)], [2.0, 1.9, 1.3], 4), 0.8)]  # lat
    for sx, (hp, kn, an, ft) in legs.items():
        ops += [("add", _limb([hp, (hp + kn) / 2 + (sx * 0.3, -0.4, 0.0), kn], [3.5, 3.3, 2.2], 5), 0.9), ("add", Ellipsoid(kn + (0, -0.5, 0.1), (1.9, 1.7, 2.0)), 0.4),
                ("add", _limb([kn, kn + (an - kn) * 0.4 + (0, 0.5, 0), an], [2.1, 2.15, 1.25], 5), 0.4)]
    for sx in (-1, 1):  # belly muscle, under the plates
        for z in (24.6, 21.9):
            ops.append(("add", Ellipsoid(P(sx * 1.5, -3.6, z), (1.7, 1.2, 1.4)), 0.3))
    b.apply_ops(ops)
    f.apply_ops(ops)
    f.add(Ellipsoid(hc + HM @ np.array([0, 0.3, 0.1]), (RX, RY, RZ), HM), k=0.5)

    def shingle(a0, a1, flow, pitch, w, put, keep, rad, t_max=9.0, fld=b):
        a0, a1 = np.asarray(a0, float), np.asarray(a1, float)
        A = _n(a1 - a0)
        u = _n(np.cross(A, (0.31, 0.2, 0.93) if abs(A[2]) < 0.9 else (1.0, 0, 0)))
        v = np.cross(A, u)
        n = max(1, int(round(np.linalg.norm(a1 - a0) / pitch)))
        for i in range(n + 1):
            o = a0 + (a1 - a0) * i / n
            m = max(6, int(2 * math.pi * rad / w))
            for j in range(m):
                q = 2 * math.pi * (j + 0.5 * (i % 2)) / m
                p = fld.surface_point(o, u * math.cos(q) + v * math.sin(q), t_max=t_max)
                if p is None or not keep(p):
                    continue
                g = _grad(fld, p, 0.3)
                fl = np.asarray(flow, float) - g * float(np.dot(flow, g))
                if np.linalg.norm(fl) > 0.15:
                    put(p, _n(fl), g, w * rng.uniform(0.93, 1.07))

    def scale(p, d, g, w):
        """One horny scale: a keeled shield whose free edge stands off the hide."""
        d = _n(d + g * 0.2)
        g = _n(g - d * float(g @ d))
        M = np.stack([np.cross(d, g), d, g], 1)
        f.add(Ellipsoid(p + d * w * 0.1 - g * 0.05, (w * 0.56, w * 0.78, fp(0.37, 0.42)), M), k=0.02)
        f.add(_limb([p - d * w * 0.35 + g * 0.2, p + d * w * 0.62 + g * 0.27], [0.17, 0.2], 2), k=0.08)
    beard = lambda p: abs(p[0]) < 3.4 and p[1] < -2.5 and p[2] > H + 27.6  # noqa: E731
    trunk = lambda p: abs(p[0]) < 8.6 and p[2] > H + 20.4 and not beard(p) and not (abs(p[0]) < 2.6 and p[1] < -1.5)  # noqa: E731
    shingle(P(0, 0.6, 18.8), P(0, 0.4, 35.4), (0, 0, -1.0), 1.1, 1.5, scale, trunk, 5.6)
    for sx, (sh, el, wr) in arms.items():
        ax = _n(el - sh)
        shingle(sh - ax * 0.6, el + ax * 0.6, ax, 1.05, 1.4, scale, lambda p, sx=sx: p[0] * sx > 7.6, 2.7, t_max=5.0)
    for sx, (sh, el, wr) in arms.items():  # cap of the shoulder and the slope up to the neck
        shingle(sh + (0, 0, -1.6), sh + (0, 0, 3.0), (sx * 0.5, 0, -1.0), 1.1, 1.5, scale, lambda p, sx=sx: p[2] > H + 30.4 and 5.6 < p[0] * sx < 10.6, 3.2, t_max=5.0)
        shingle(P(sx * 2.4, 1.2, 33.4), P(sx * 7.0, 1.0, 32.6), (sx * 1.0, 0, -0.5), 1.1, 1.5, scale, lambda p: p[2] > H + 33.2 and not beard(p), 2.6, t_max=4.5)
    for sx, (hp, kn, an, ft) in legs.items():
        side = lambda p, sx=sx: p[0] * sx > 0.4 and p[2] < H + 17.0  # noqa: E731
        shingle(hp, kn, _n(kn - hp) + (0, 0, -0.4), 1.05, 1.35, scale, side, 3.0, t_max=5.0)
        shingle(kn + (0, 0, 0.6), kn + (an - kn) * 0.92, _n(an - kn), 0.9, 1.15, scale, side, 1.8, t_max=3.2)
    for z in np.arange(21.4, 27.6, 1.25):  # plates down the belly
        q = [b.surface_point(P(x, 0, z), (0, -1.0, 0), t_max=9) for x in (-2.6, -1.3, 0, 1.3, 2.6)]
        f.add(_limb([p + (0, 0.28, 0.12 * abs(i - 2)) for i, p in enumerate(q)], [0.45, 0.66, 0.68, 0.66, 0.45], 3), k=0.06)

    # ---- lion's forearms, then the paws
    def lock(p, d, g, w, l_=2.3, out=0.7):
        s = np.cross(d, g) * rng.uniform(-0.35, 0.35)
        f.add(_limb([p - g * 0.3, p + (d + s * 0.4) * l_ * 0.4 + g * out * 0.5, p + (d + s) * l_ * 0.8 + g * out * 0.8, p + (d + s * 0.4) * l_ + g * out * 0.6], [w * 0.75, w, w * 0.8, fp(0.31, 0.48)], 4), k=0.07)
    for sx, (sh, el, wr) in arms.items():
        ax = _n(wr - el)
        shingle(el + ax * 0.6, wr - ax * 0.4, -ax + np.array([0, 0, -0.5]), 1.25, 0.62, lock, lambda p, el=el: True, 0.8, t_max=3.6)
    _paw(f, arms[-1][2] + (-0.4, -1.3, 2.2), (-0.12, -0.42, 0.9), (0, 0.9, 0.42), 1.22, -1, spread=1.25)
    tr = P(15.3, 9.2, 33.2)
    _paw(f, tr + (-0.7, -3.3, 0.0), (0.12, 0.12, 1.0), (-0.1, -1.0, 0.1), 1.12, 1, hook=1.25)
    pw = [(arms[-1][2] + (-0.4, -0.5, 1.6), (-0.12, -0.42, 0.9), 2.7), (tr + (-0.7, -3.7, -0.6), (0.12, 0.12, 1.0), 2.5)]
    fur_pass(f, [LockFur([(c - _n(t) * 1.4, c + _n(t) * 1.6, r_)], -_n(t), 0.7, 2.2, 0.2, seed + 40 + i) for i, (c, t, r_) in enumerate(pw)],
             FurRegion([], (0, 0, 1), 1.0, 2.0, 0.0, seed), quiet=[(pw[0][0] + (0, -2.6, -1.5), pw[0][0] + (-0.4, -4.0, 1.5), 1.9)], band=0.5)
    for x in (-1.4, -0.3, 0.8, 1.9):  # claw marks down the bark
        f.sub(_limb([P(15.6 + x, 7.0 + 0.12 * x * x, 28.0), P(15.5 + x, 6.9 + 0.12 * x * x, 22.0), P(15.9 + x, 6.9 + 0.12 * x * x, 16.5 - x)], [0.3, 0.45, 0.2], 4), k=0.08)

    # ---- vulture's shanks and talons
    for sx, (hp, kn, an, ft) in legs.items():
        f.add(_limb([an, (an + ft) / 2, ft], [1.3, 1.05, 1.15], 4), k=0.3)
        ax = _n(ft - an)
        fr = _n(np.array([0, -1.0, 0]) - ax * float(-ax[1]))
        lt = np.cross(ax, fr)
        for t in np.linspace(0.05, 0.9, 7):  # scutes
            c = an + (ft - an) * t
            f.add(_limb([c + lt * q * 0.95 + fr * (1.02 - 0.55 * q * q) + ax * 0.12 * (1 - q * q) for q in (-0.9, 0, 0.9)], [0.3, 0.36, 0.3], 3), k=0.08)
        f.add(_limb([an + (0, 0.6, 0), an - ax * 0.2 - fr * 1.6], [0.9, fp(0.4, 0.5)], 3), k=0.3)  # spur
        up = np.array([0, 0, 1.0])
        f.apply_ops(_foot(f, ft, (sx * 0.16, -1.0, -0.05), up, 1.18, [(-36, 3.9), (0, 4.5), (36, 3.9), (180, 2.9)], 1.7 if sx > 0 else 0.7))

    # ---- fleece skirt: a rolled belt over three tiers of locks
    wb = Field((-9, -8, H + 14), (9, 9, H + 25), config.vox(0.2))
    wb.apply_ops([ops[1], ops[2]])
    for z, w in ((20.5, 0.8), (19.2, 0.72)):
        f.add(_limb([wb.surface_point(P(0, 1.0, z), (math.cos(q), math.sin(q), 0), t_max=9) + (0.25 * math.cos(q), 0.25 * math.sin(q), 0) for q in np.linspace(0, 2 * math.pi, 33)], [w] * 33, 2), k=0.1)
    tuft = lambda l_: (lambda p, d, g, w: lock(p, _n(d + g * 0.12), g, w, l_, 0.9))  # noqa: E731
    for z, l_ in ((14.6, 3.0), (16.4, 3.0), (18.2, 2.9)):
        shingle(P(0, 0.4, z), P(0, 0.4, z + 0.2), (0, 0, -1.0), 1.0, 0.72, tuft(l_), lambda p: True, 4.0, t_max=14.0)
    for z, l_, n in ((15.6, 3.4, 5), (17.0, 3.4, 6), (18.6, 3.2, 7)):  # and hanging between them
        for i in range(n):
            x = (i - (n - 1) / 2) * 1.0
            p = wb.surface_point(P(x, 1.0, max(z, 17.6)), (0, -1.0, 0), t_max=9)
            if p is not None:
                lock(p - (0, 0, max(0, 17.6 - z)), np.array([0, -0.12, -1.0]), np.array([0, -1.0, 0]), 0.72, l_, 0.7)
    for sx, (hp, kn, an, ft) in legs.items():  # over the thighs
        shingle(hp + (kn - hp) * 0.1, hp + (kn - hp) * 0.55, _n(kn - hp) + (0, 0, -0.6), 1.7, 0.72, tuft(2.9), lambda p, sx=sx: p[0] * sx > 0.6 and p[2] < H + 19.0, 2.3, t_max=5.5)

    # ---- tail, ending in a snake's head
    tail = [P(0, 4.6, 18.0), P(-0.6, 9.4, 14.6), P(-2.4, 13.6, 7.8), P(-7.0, 16.6, 3.0), P(-13.0, 14.8, 2.4), P(-17.4, 10.0, 4.4), P(-18.2, 5.6, 9.6), P(-17.0, 6.0, 15.0), P(-16.2, 3.4, 18.0)]
    Q = np.array(spline(tail, 14))
    rs = np.interp(np.linspace(0, 1, len(Q)), [0, 0.15, 0.5, 0.85, 1.0], [2.9, 2.2, 1.75, 1.35, 1.15])
    t_ops = [("add", _limb(Q, rs, 1), 0.6)]
    f.apply_ops(t_ops)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    for i, h in enumerate(np.arange(1.5, s[-1] - 0.4, 0.95)):
        c = np.array([np.interp(h, s, Q[:, k]) for k in range(3)])
        c2 = np.array([np.interp(h + 0.3, s, Q[:, k]) for k in range(3)])
        r, ax = float(np.interp(h, s, rs)), _n(c2 - c)
        u = _n(np.cross(ax, (0.2, 0.1, 1.0)))
        v = np.cross(ax, u)
        m = max(6, int(2 * math.pi * r / 1.05))
        for j in range(m):
            q = 2 * math.pi * (j + 0.5 * (i % 2)) / m
            g = u * math.cos(q) + v * math.sin(q)
            scale(c + g * r, ax, g, 1.12)
    _snake_head(f, Q[-1] + (0.0, -0.5, 0.2), (0.1, -1.0, -0.12), (0, 0, 1.0), 1.25)

    # ---- head: hair, ears, horns, face
    L = lambda q: hc + HM @ np.asarray(q, float)  # noqa: E731
    hb = Field(hc - 8, hc + 8, config.vox(0.2))
    hb.add(Ellipsoid(hc + HM @ np.array([0, 0.3, 0.1]), (RX, RY, RZ), HM))
    hb.add(_limb([L((0, 1.0, -1.0)), P(0, 0.4, 33.0)], [4.3, 4.3], 3), k=1.0)
    curl = lambda p, d, g, w: lock(p, d, g, w, 3.1, 1.0)  # noqa: E731
    shingle(L((0, 0.6, -5.2)), L((0, 0.6, 5.0)), HM @ np.array([0, 0.55, -1.0]), 1.45, 0.72, curl, lambda p: (HM.T @ (p - hc))[1] > 0.4, 2.4, t_max=8.0, fld=hb)
    for sx in (-1, 1):
        M = rot_matrix(0, sx * 74, 0) @ rot_matrix(-18, 0, 0)  # ear, out from under the horn
        c = np.array([sx * 6.1, 0.4, 0.9])
        t = fp(0.6, 0.75)
        f.add(Ellipsoid(L(c), (1.05, t, 2.1), HM @ M), k=0.25)
        f.sub(Ellipsoid(L(c) + HM @ M @ np.array([0, -t, 0.1]), (0.6, t * 0.8, 1.45), HM @ M), k=0.08)
        horn = [L((sx * q[0], q[1], q[2])) for q in ((3.0, 0.2, 3.4), (5.6, 0.3, 4.6), (7.9, -0.3, 6.6), (8.2, -1.3, 9.4), (6.7, -2.2, 11.8))]
        W = np.array(spline(horn, 10))
        hr = np.interp(np.linspace(0, 1, len(W)), [0, 0.35, 0.75, 1.0], [1.6, 1.32, 0.8, fp(0.36, 0.52)])
        f.add(_limb(W, hr, 1), k=0.2)
        for i in range(5, 24, 2):  # growth rings, fading toward the tip
            ax = _n(W[i + 1] - W[i - 1])
            u = _n(np.cross(ax, (0, 1.0, 0.2)))
            v = np.cross(ax, u)
            f.add(_limb([W[i] + (u * math.cos(q) + v * math.sin(q)) * (hr[i] - 0.12) for q in np.linspace(0, 2 * math.pi, 13)], [0.3 - 0.005 * i] * 13, 1), k=0.12)
    _face(f, hc, HM, rng)

    if config.FDM:  # round the knife edges that a 0.4 mm nozzle cannot draw, and thicken everything
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.75) - 0.12
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.4, R_top - 0.2, R - 0.3)).astype(np.float32)
    air, _ = label(f.d >= 0)  # fill the air pockets sealed in between overlapping scales and locks
    f.d[(air > 0) & (air != air[0, 0, -1])] = -0.02
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(hc[2] + RZ - H)
    out, _ = textured_base(D, "earth", seed=seed)
    for q in f.to_manifold().decompose():
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
    return out


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/humbaba.py",
#  "items": [
#   {"id": "detail:humbaba", "name": "Humbaba", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/humbaba.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["forest"],
#     "features": ["bull horns", "coiled gut face", "giant", "lion paws", "scaled hide", "snake-headed tail", "vulture talons"],
#     "gear": ["belt", "fleece skirt"],
#     "origin": ["mesopotamian"],
#     "pose": ["striding over a felled cedar, one paw raised to strike"],
#     "race": ["humbaba"],
#     "role": ["guardian of the forest"],
#     "weapons": ["bite", "claws", "horns", "talons"]}}
#  ]}
# ///
