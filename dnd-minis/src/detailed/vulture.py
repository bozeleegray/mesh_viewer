"""Vulture (#1090), Medium, 25 mm base: a big carrion bird on a rock, wings half open, robbing a dead adventurer.

- Pose: hunched on both feet, wings lifted and mantled, the bare neck looped down over the edge of the rock; an amulet on
  its chain hangs from the beak, just pulled off the skeleton below.
- Head: bald and wrinkled, heavy hooked bill, nostril slot, brow ridge; a ruff of lance-shaped feathers round the neck.
- Wings: primaries fingered at the tip, secondaries and two rows of coverts; a short wedge tail behind the rock.
- Base: sand with a skull, ribs standing out of it, a sword and a few stones.

SRD stat block: Vulture, HP 5 (5.1 and 5.2). Conventions: millimetres, Z up above the base top, it faces -Y, x > 0 is its left.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix
from detailed.beacon_keeper import _cyl, _ring
from detailed.canine import _n
from detailed.figkit import V, basis, feather, finish, ground
from detailed.loft import Loft, cord, lock

META = {"name": "Vulture", "diam": 25.0, "size": "M", "height": 19.0, "color": (132, 116, 100)}
TAGS = {"category": "monster", "race": "vulture", "creature_type": "beast", "role": "beast",
        "weapons": ["beak"], "gear": [], "armor": "none",
        "features": ["feathered wings", "bald head", "hooked beak", "neck ruff", "talons", "stolen amulet", "skull", "ribs", "sword", "boulder"],
        "pose": "hunched on a rock with wings half open, an amulet in its beak"}
INFO = {}
TOP = 4.6


def _wing(f, x, rng):
    fp = config.fdm_pick
    S, E, W, T = V(x * 2.0, 0.6, 14.6), V(x * 5.0, 3.6, 17.4), V(x * 8.6, 1.6, 19.6), V(x * 10.3, 2.2, 17.2)
    th = fp(0.4, 0.55)
    out = lambda d: _n(np.cross(d, _n(T - S))) * (1 if np.cross(d, _n(T - S))[1] > 0 else -1)  # noqa: E731
    # flight feathers: secondaries from the forearm, primaries fanned from the hand
    for i in range(9):
        t = i / 8
        r = E + (W - E) * t
        d = _n(V(x * (0.02 + 0.06 * t), 0.24 - 0.05 * t, -1.0))
        o = V(0, 0.3 * (i % 2), 0)
        e = r + d * (7.6 + 1.6 * t + 0.5 * (i % 2)) + o
        f.add(feather(r + d * 0.2 + o, e, 0.66, V(1, 0.2 * x, 0), th, 0.35, out(d)), k=0.03)
        f.add(Cone(r + d * 2.5 + o + V(0, 0.62, 0), e * 0.85 + r * 0.15 + V(0, 0.3, 0), 0.24, 0.2), k=0.08)
    for i in range(4):
        t = i / 4
        r = S + (E - S) * (0.35 + 0.65 * t)
        d = _n(V(x * 0.05, 0.4 - 0.1 * t, -1.0))
        f.add(feather(r, r + d * (5.6 + 1.7 * t), 0.85, V(1, 0.4 * x, 0), th, 0.3, out(d)), k=0.08)
    for i in range(7):
        t = i / 6
        r = W + (T - W) * t
        d = _n(V(x * (0.05 + 0.02 * t), 0.5 - 0.95 * t, -1.0))
        L = 10.6 + 1.6 * math.sin(math.pi * min(1, 0.35 + 0.5 * t)) - 3.2 * t * t
        e = r + d * L
        q = math.hypot(e[0], e[1])
        if q > 11.6:
            e[:2] *= 11.6 / q
        f.add(feather(r + V(x * 0.2 * (i % 2), 0, 0), e + V(-x * 0.25 * (i % 2), 0, 0), 0.72, V(0.25 * x, 1, 0), th * 1.05, 0.25, V(x, 0, 0), tip=0.4), k=0.03)
    # arm and coverts
    f.add(cord([S, S * 0.5 + E * 0.5 + V(0, 0, 0.3), E, E * 0.5 + W * 0.5 + V(0, 0, 0.25), W, T], [1.5, 1.35, 1.15, 1.05, 0.95, 0.6]), k=0.35)
    path = [S, E, W, T]
    for row, (off, L, w, lift) in enumerate(((1.0, 3.6, 0.85, 0.75), (0.35, 2.5, 0.75, 1.0), (-0.25, 1.7, 0.62, 1.15))):
        for side in (1, -1):                                                            # both faces of the wing
            for j in range(3):
                n = (5, 6, 4)[j]
                for i in range(n):
                    t = (i + 0.5 * (row % 2)) / n
                    p = path[j] + (path[j + 1] - path[j]) * t
                    d = _n(V(x * 0.08, 0.12 * side, -1.0))
                    nr = V(0.05 * x, 1.0 * side, 0.0)
                    f.add(lock(p + nr * lift * (0.62 if j < 2 else 0.42) * (1.45 if side > 0 else 1) - V(0, 0, off), _n(d + nr * 0.12), L * rng.uniform(0.9, 1.1), w, V(1, 0, 0), _n(d - nr * 0.1), t=0.36, wob=0.02), k=0.12)


def _body(f, rng):
    f.add(Loft([(0, 7.0, 7.8, 1.0, 0.7, 0.7), (0, 5.0, 9.6, 2.1, 1.7, 1.7), (0, 2.6, 11.8, 2.9, 2.6, 2.6), (0, 0.4, 13.4, 2.9, 2.6, 2.7), (0, -1.6, 14.2, 2.0, 1.9, 2.0)], V(0, 0.6, 0.8), n=22), k=0.2)
    for i in range(7):                                                                  # tail
        a = (i - 3) / 3
        p = V(0.7 * a, 5.6, 8.9)
        e = V(3.0 * a, 9.2 - 0.6 * a * a, 3.4 + 0.5 * a * a)
        f.add(feather(p, e, 0.72, V(1, 0, 0), config.fdm_pick(0.4, 0.55), 0.3, V(0, 1, 0.3)), k=0.06)
    c0, c1 = V(0, 5.6, 9.2), V(0, -1.4, 14.0)
    ax = _n(c1 - c0)
    B = basis(ax, (0, 0.6, 0.8))
    for r in range(9):                                                                  # body feathers in rows, tail to breast
        o = c0 + (c1 - c0) * (0.05 + 0.95 * r / 8)
        n = 13
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (r % 2)) / n
            d = B @ V(math.sin(a), math.cos(a), 0)
            p = f.surface_point(o, d, t_max=3.6)
            if p is None:
                continue
            f.add(lock(p - d * 0.22, _n(-ax + d * 0.3), rng.uniform(1.7, 2.1), 0.68, np.cross(ax, d), _n(-ax + V(0, 0, -0.25)), t=0.34, wob=0.03), k=0.1)


def _legs(f, rng):
    fp = config.fdm_pick
    for x in (-1, 1):
        h, k, a = V(x * 1.5, 1.4, 11.2), V(x * 2.1, -0.3, 8.4), V(x * 2.2, 0.0, TOP + 0.9)
        f.add(Cone(h, k, 1.9, 1.05), k=0.5)
        f.add(Cone(k, a, 0.8, 0.62), k=0.2)
        for j in range(3):
            f.sub(_ring(Local(a + (k - a) * (0.12 + 0.2 * j), basis(k - a)), 0, 0.82, fp(0.12, 0.1)), k=0.08)
        for r in range(3):                                                              # feathered thigh
            for i in range(8):
                q = 2 * math.pi * (i + 0.5 * (r % 2)) / 8
                d = V(math.cos(q), math.sin(q), 0)
                p = h + (k - h) * (0.25 + 0.3 * r)
                f.add(lock(p + d * (1.45 - 0.22 * r), _n(d * 0.25 + (k - h) * 0.4), 2.0, 0.6, V(-d[1], d[0], 0), _n(V(0, -0.1, -1) - d * 0.15), t=0.34, wob=0.04), k=0.12)
        for ang, L in ((-28, 2.5), (0, 2.9), (28, 2.5), (180, 1.8)):                      # toes and talons
            q = math.radians(ang + 8 * x)
            d = V(math.sin(q), -math.cos(q), 0)
            e = a + d * L
            zt = f_top(e)
            m = a + d * L * 0.5 + V(0, 0, 0.02)
            b = V(e[0], e[1], zt + 0.5)
            f.add(cord([a, V(m[0], m[1], (a[2] + b[2]) / 2 + 0.25), b], [0.62, 0.52, 0.48]), k=0.12)
            f.add(cord([b, b + d * 0.6 + V(0, 0, 0.08), b + d * 1.05 + V(0, 0, -0.55)], [0.42, 0.36, fp(0.24, 0.42)]), k=0.05)


def f_top(p):
    """Height of the boulder's top under p."""
    return TOP - 0.035 * max(0.0, math.hypot(p[0], p[1] - 1.0) - 2.0) ** 2


def _neck_head(f, rng):
    fp = config.fdm_pick
    neck = [V(0, -0.8, 14.4), V(0, -2.4, 16.6), V(-0.2, -4.2, 17.9), V(-0.6, -6.0, 17.6), V(-1.0, -7.2, 16.3)]
    f.add(cord(neck, [1.7, 1.25, 1.1, 1.05, 1.1]), k=0.4)
    for i in range(6):                                                                  # skin folds round the bare neck
        t = 0.36 + 0.09 * i
        j = t * 4
        a = int(j)
        p, d = neck[a] + (neck[a + 1] - neck[a]) * (j - a), _n(neck[a + 1] - neck[a])
        f.add(_ring(Local(p + V(0, 0, 0.08), basis(d + rng.uniform(-0.2, 0.2, 3))), 0, 0.98, fp(0.3, 0.26)), k=0.16)
    ax = _n(V(0, -1.6, 2.2))
    B = basis(ax, (0, 1, 0.4))
    for r, (o, L, n) in enumerate(((0.5, 2.7, 14), (1.1, 2.3, 13), (1.7, 1.8, 11))):       # ruff
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (r % 2)) / n
            d = B @ V(math.sin(a), math.cos(a), 0)
            f.add(lock(V(0, -0.9, 14.5) + ax * o + d * (1.5 - 0.2 * r), _n(d * 1.0 + ax * 0.15), L * rng.uniform(0.85, 1.15), 0.52, np.cross(ax, d), _n(d * 0.35 - ax + V(0, 0, -0.3)), t=0.38, wob=0.05), k=0.12)
    K = Local(V(-1.2, -7.6, 15.9), rot_matrix(0, 0, -14) @ rot_matrix(34, 0, 0), 1.0)       # local -Y runs along the bill
    f.add(K.ell((0, 0, 0.1), (1.35, 1.75, 1.35)), k=0.35)
    f.add(K.ell((0, -1.2, -0.1), (0.95, 1.1, 0.95)), k=0.3)
    f.add(Loft([(*K.p((0, -1.3, 0.05)), 0.85, 0.8, 0.8), (*K.p((0, -2.4, 0.05)), 0.7, 0.72, 0.72), (*K.p((0, -3.4, -0.1)), 0.56, 0.62, 0.62)], K.R @ V(0, 0, 1), n=12, cap=1.0), k=0.1)
    hook = [K.p(p) for p in ((0, -3.3, -0.1), (0, -3.85, -0.4), (0, -4.1, -0.95), (0, -4.05, -1.6))]
    for a, b, r, s in zip(hook, hook[1:], (0.58, 0.52, 0.42), (0.52, 0.42, fp(0.27, 0.44))):
        f.add(Cone(a, b, r, s), k=0.1)
    f.add(Loft([(*K.p((0, -1.2, -0.75)), 0.62, 0.4, 0.4), (*K.p((0, -2.4, -1.05)), 0.5, 0.36, 0.36), (*K.p((0, -3.2, -1.1)), 0.42, 0.34, 0.34)], K.R @ V(0, 0, 1), n=10, cap=1.0), k=0.05)
    for x in (-1, 1):
        f.sub(K.ell((x * 1.15, -0.7, 0.35), (0.4, 0.55, 0.45)), k=0.12)
        f.add(K.sphere((x * 0.98, -0.7, 0.32), 0.42), k=0.02)
        f.add(cord([K.p(p) for p in ((x * 0.72, -1.55, 0.6), (x * 1.18, -0.8, 0.88), (x * 1.2, 0.2, 0.8))], [0.26, 0.32, 0.22]), k=0.08)
        f.sub(K.ell((x * 0.72, -1.95, 0.32), (0.2, 0.34, 0.14)), k=0.03)
        if not config.FDM:
            f.sub(cord([K.p((x * 0.9, -0.6, -0.55)), K.p((x * 0.78, -1.8, -0.52)), K.p((x * 0.6, -3.0, -0.62))], [0.1, 0.12, 0.08]), k=0.04)
    INFO["top"] = 19.0
    return K


def _skull(f, K):
    f.add(K.ell((0, 0.4, 1.9), (1.6, 1.95, 1.65)), k=0.05)
    f.add(K.ell((0, -0.9, 1.0), (1.2, 1.0, 1.0)), k=0.3)
    f.add(K.box((0, -1.15, 0.15), (0.85, 0.7, 0.55), 0.25), k=0.15)
    for x in (-1, 1):
        f.sub(K.ell((x * 0.68, -1.75, 1.45), (0.5, 0.7, 0.48)), k=0.06)
        f.add(K.ell((x * 1.25, -0.9, 0.85), (0.35, 0.7, 0.28)), k=0.12)
        f.sub(K.ell((x * 1.5, 0.0, 1.3), (0.35, 0.7, 0.5)), k=0.2)
    f.sub(K.cone((0, -2.0, 0.95), (0, -1.9, 0.6), 0.18, 0.28), k=0.04)
    if not config.FDM:
        for x in (-0.55, -0.2, 0.2, 0.55):
            f.sub(K.cone((x, -1.9, 0.2), (x, -1.9, -0.4), 0.09), k=0.03)


def _base(g, R_top, seed, rng):
    fp = config.fdm_pick
    n1, n2 = Noise2(3.6, seed), Noise2(0.7, seed + 1)
    ground(g, R_top, lambda X, Y: 0.45 + 0.3 * n1(X, Y) + 0.09 * np.sin(3.0 * (Y + 0.35 * X + 1.2 * n1(X * 0.6, Y * 0.6))) + 0.03 * n2(X, Y))
    n = Noise3(2.0, seed)

    def boulder(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        r, a = np.hypot(X, (Y - 1.0) * 1.05), np.arctan2(Y - 1.0, X)
        R = 5.6 - 0.32 * np.clip(Z, 0, 9) + 0.5 * np.cos(3 * a + 0.8) + 0.3 * np.cos(5 * a)
        top = Z - (TOP - 0.035 * np.clip(r - 2.0, 0, 9) ** 2)
        strata = 0.16 * np.cos(2.6 * Z + 1.5 * n(X, Y, Z))
        q = np.hypot(np.maximum(r - R + strata + 0.8, 0), np.maximum(top + 0.8, 0)) + np.minimum(np.maximum(r - R + strata + 0.8, top + 0.8), 0) - 0.8
        return (q + 0.16 * n(X * 1.6, Y * 1.6, Z * 1.6) * np.clip(-top, 0, 1)) * 0.8
    g.add(Func(boulder, (-7.6, -6.4, -0.6), (7.6, 8.4, TOP + 0.6)), k=0.1)
    g.sub(cord([V(4.9, -4.2, 0.6), V(4.2, -2.8, 2.8), V(3.4, -1.8, 4.6)], [0.3, 0.34, 0.26]), k=0.1)  # crack
    for x, y, r in ((7.8, 3.4, 1.3), (-7.6, 5.0, 1.5), (-8.8, 2.6, 0.9), (3.4, 9.0, 0.9)):
        b = Box(V(x, y, 0.4), V(r, r * 0.9, r * 0.8), 0.25, rot_matrix(*rng.uniform(-25, 25, 3)))
        g.add(b, k=0.08)
    _skull(g, Local(V(-4.0, -8.0, 0.35), rot_matrix(0, 0, -26) @ rot_matrix(-6, 9, 0), 0.95))
    for i in range(4):                                                                  # ribs out of the sand, spine between
        y = -6.6 - 0.0 * i
        x = 1.0 + 1.75 * i
        o = V(x, -7.9 + 0.12 * i * i, 0)
        for s, h in ((-1, 3.0 - 0.3 * i), (1, 3.3 - 0.35 * i)):
            r = fp(0.42, 0.55)
            g.add(cord([o + V(0, s * 0.2, 0.5), o + V(0.1, s * 1.5, 0.9 + 0.2 * h), o + V(0.2, s * 1.75, h * 0.75), o + V(0.3, s * 1.0, h)], [r * 1.1, r * 1.05, r, r * 0.95]), k=0.08)
        g.add(Ellipsoid(o + V(0, 0, 0.5), (0.75, 0.6, 0.6)), k=0.1)
    # sword driven into the sand on the left, leaning on the rock
    s0, s1 = V(8.8, -4.6, 0.0), V(7.0, -0.6, 7.0)
    S = Local(s0, basis(s1 - s0, (0.9, 0.3, 0)))
    g.add(Loft([(*S.p((0, 0, -0.4)), 0.42, 0.8, 0.8), (*S.p((0, 0, 5.2)), 0.44, 0.9, 0.9)], S.R[:, 1], n=8, cap=0.4), k=0.04)
    g.add(S.box((0, 0, 5.5), (0.5, 2.0, 0.45), 0.18), k=0.04)
    g.add(S.cone((0, 0, 5.8), (0, 0, 7.6), 0.48), k=0.04)
    g.add(S.sphere((0, 0, 8.0), 0.72), k=0.05)


def _amulet(f, K):
    """Chain over the bill and a disc hanging in front of the rock."""
    fp = config.fdm_pick
    a, b = K.p((0.55, -2.7, -0.75)), K.p((-0.55, -2.7, -0.75))
    c = V(*((a + b) / 2)) + V(0, -0.1, -4.6)
    for p, s in ((a, 1), (b, -1)):
        m = (p + c) / 2 + V(s * 0.55, 0, 0)
        n = 9
        for i in range(n):                                                              # links as beads on a cord
            t = i / (n - 1)
            q = p * (1 - t) ** 2 + 2 * m * t * (1 - t) + c * t * t
            f.add(Sphere(q, fp(0.44, 0.52)), k=0.05)
        f.add(cord([p, p * 0.25 + m * 0.5 + c * 0.25, c], [fp(0.33, 0.48)] * 3), k=0.05)
    D = Local(c + V(0, 0, -1.3), rot_matrix(90, 0, 0) @ np.eye(3))
    f.add(_cyl(D, -0.4, 0.4, 1.45), k=0.06)
    f.add(_ring(D, 0.35, 1.2, 0.26), k=0.05)
    f.add(D.ell((0, 0, 0.4), (0.55, 0.55, 0.4)), k=0.03)
    return c


def build(seed=1090):
    INFO.clear()
    rng = np.random.default_rng(seed)
    R_b, _H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, 22.6), config.vox(0.088))
    _body(f, rng)
    for x in (-1, 1):
        _wing(f, x, rng)
    _legs(f, rng)
    K = _neck_head(f, rng)
    INFO["amulet"] = [round(float(v), 1) for v in _amulet(f, K)]
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    _base(g, R_top, seed, rng)
    f.d = np.minimum(f.d, g.d)
    return finish(f, META["diam"], INFO)


def measure_height(m):
    """Top of the bent neck above the base top (wings excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vulture.py",
#  "items": [
#   {"id": "detail:vulture", "name": "Vulture", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/vulture.jpg", "hp": 5, "armor_class": 10, "challenge": 0.0, "stat_block": "Vulture (SRD 5.1)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "grassland", "hills"],
#     "features": ["bald head", "boulder", "feathered wings", "hooked beak", "neck ruff", "ribs", "skull", "stolen amulet", "sword", "talons"],
#     "pose": ["hunched on a rock with wings half open, an amulet in its beak"],
#     "race": ["vulture"],
#     "role": ["beast"],
#     "weapons": ["beak"]}}
#  ]}
# ///
