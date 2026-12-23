"""Jinmenju, Medium, 25 mm base: the human-faced tree of Japanese folklore (Toriyama Sekien, after Chinese tales), a
tree that grows in deep mountain valleys and bears flowers shaped like human heads, which say nothing but laugh
constantly, and if they laugh too much they fall from the branch. A gnarled old tree spreads its branches over a
valley stream bank, hung with dozens of smiling, laughing human-headed fruits on short stalks, one fallen fruit
rolling on the ground, its leaves in clusters.

Built directly as one signed-distance field in the 25 mm frame: a gnarled, twisting trunk with roots and bark
ridges, several spreading boughs with twigs and leaf clusters; head-fruits hanging on stalks under the boughs,
each a round face with closed laughing eyes, a nose, a wide open laughing mouth and a tuft of hair; a fallen fruit on
the ground; stream-bank stones.

Base (rocky): a mountain valley.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Jinmenju", "diam": 25.0, "size": "M", "height": 19.0, "color": (110, 90, 60)}
TAGS = {"category": "monster", "race": "jinmenju", "creature_type": "plant", "role": "laughing tree",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["human-faced fruit", "gnarled tree", "laughing"],
        "pose": "spreading its boughs hung with laughing faces"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _face(f, c, fwd, s, rf):
    """A laughing human head-fruit centred c, facing fwd, scale s."""
    fwd = _n(fwd)
    side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
    up = _n(np.cross(side, fwd))
    f.add(Sphere(c, 0.95 * s), k=0.1)
    for sx in (-1, 1):  # closed, laughing eyes (curved slits)
        e = c + fwd * 0.82 * s + side * sx * 0.35 * s + up * 0.2 * s
        f.sub(Tube([e - side * 0.18 * s + up * 0.05 * s, e + up * 0.12 * s, e + side * 0.18 * s + up * 0.05 * s], [0.08 if rf(0.08) == 0.08 else 0.12] * 3), k=0.02)
    f.add(Sphere(c + fwd * 0.95 * s, 0.18 * s if rf(0.18 * s) == 0.18 * s else 0.25), k=0.05)  # nose
    f.sub(Ellipsoid(c + fwd * 0.8 * s - up * 0.35 * s, (0.4 * s, 0.25 * s, 0.22 * s)), k=0.04)  # laughing mouth
    f.add(Cone(c + up * 0.85 * s, c + up * 1.3 * s - fwd * 0.2 * s, 0.35 * s if 0.35 * s > 0.3 else 0.3, rf(0.2)), k=0.05)  # tuft


def build(seed=8585):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- stream-bank stones
    for (x, y, s) in ((7.5, -4.5, 1.2), (-7.5, -4.0, 1.0), (4.0, -8.5, 0.9), (-3.0, -8.8, 0.8)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (s * 1.3, s, s * 0.7)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.2)
    # ---- gnarled, twisting trunk with roots
    tb = np.array([0.5, 3.5, G - 0.4])
    T = spline([tb, tb + np.array([-0.8, -0.2, 4.0]), tb + np.array([0.6, -0.6, 8.0]), tb + np.array([0.0, -0.8, 11.0])], 4)
    f.add(Displace(Tube(T, np.linspace(1.9, 1.2, len(T)).tolist()), lambda X, Y, Z: 0.2 * nz(X * 2.5, Y * 2.5, Z * 0.8), 0.25), k=0.3)
    for a in (-150, -90, -30, 30, 90, 150):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = tb + np.array([0, 0, 1.4]) + d * 1.4
        f.add(Tube(spline([b, b + d * 1.6 + np.array([0, 0, -1.0]), b + d * 2.8 + np.array([0, 0, -1.6])], 2), [0.85, 0.7, 0.55, 0.5, 0.45]), k=0.3)
    # ---- spreading boughs, with leaf clusters and hanging head-fruits
    top = T[-1]
    boughs = []
    for (dx, dy, dz) in ((-7.0, -2.0, 1.5), (6.5, -2.5, 2.0), (-3.0, -5.5, 2.6), (3.0, 3.0, 3.2), (-4.5, 3.5, 2.8)):
        e = top + np.array([dx, dy, dz])
        P = spline([T[-3], T[-3] + np.array([dx * 0.4, dy * 0.4, dz * 0.6 + 0.6]), e], 3)
        f.add(Tube(P, np.linspace(0.9, 0.45, len(P)).tolist()), k=0.3)
        boughs.append(P)
        for p in P[3::2]:
            f.add(Displace(Ellipsoid(p + np.array([0, 0, 0.8]), (1.3, 1.1, 0.7)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.35)  # leaf clusters
    nfruit = 0
    for P in boughs:
        for idx in (len(P) // 2, len(P) - 2):
            p = P[idx]
            fc = p + np.array([0, 0, -1.6])
            f.add(Tube([p, fc + np.array([0, 0, 0.8])], [0.3, 0.3]), k=0.05)  # stalk
            fwd = _n(np.array([fc[0] * 0.3, -1.0, 0.0]))
            _face(f, fc, fwd, 1.0, rf)
            nfruit += 1
    # ---- a fallen fruit rolling on the ground, laughing
    _face(f, np.array([-3.5, -5.0, G + 0.7]), np.array([0.3, -1.0, 0.4]), 0.95, rf)
    HEAD_TOP = float(max(p[2] for P in boughs for p in P) + 1.5 - H)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the canopy above the base top."""
    return HEAD_TOP
