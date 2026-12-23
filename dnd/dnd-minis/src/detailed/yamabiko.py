"""Yamabiko, Small, 25 mm base: the mountain echo of Japanese folklore, a shaggy little ape-like spirit of
the mountains that answers back whenever someone shouts in the valleys; the echo is its voice. It squats on
the lip of a mountain crag, leaning out with both hands cupped round its wide mouth as it hollers back
across the valley, its shaggy coat blowing, long arms and a short tail, a twisted pine clinging to the rock
beside it.

Built directly as one signed-distance field in the 25 mm frame: a stepped crag of rock ledges; a squat
ape-like body with a shaggy coat (locks of fur), long arms bent up to the face, hands cupped round a wide
open mouth, a round face with a broad nose, big round ears and bright eyes under a fringe, short bowed legs
with gripping feet on the ledge, a short tail; a little twisted pine growing from a crack.

Base (rocky): a mountain crag.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Yamabiko", "diam": 25.0, "size": "S", "height": 15.0, "color": (150, 120, 90)}
TAGS = {"category": "monster", "race": "yamabiko", "creature_type": "fey", "role": "echo",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["echo spirit", "shaggy coat", "cupped hands", "big ears"],
        "pose": "squatting on a crag, hands cupped to its mouth, hollering"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8484):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    rock = lambda X, Y, Z: 0.25 * nz(X, Y, Z * 0.6)
    # ---- stepped crag of ledges
    for (x, y, z, a, b, c) in ((0.5, 2.5, 2.0, 7.5, 6.0, 2.4), (1.0, 3.5, 4.6, 5.5, 4.4, 1.6), (-0.5, 1.0, 6.2, 4.0, 3.6, 1.2)):
        f.add(Displace(Box(np.array([x, y, G + z - c]), np.array([a, b, c]), 1.0, rot_matrix(0, 0, 8 * x)), rock, 0.3), k=0.8)
    L = G + 6.1  # ledge top
    # ---- the yamabiko squatting on the lip
    fur = lambda X, Y, Z: 0.08 * nz(X * 3, Y * 3, Z * 3)
    pel = np.array([-0.4, 0.6, L + 1.4])
    f.add(Displace(Ellipsoid(pel, (1.7, 1.5, 1.4)), fur, 0.09), k=0.5)  # squat haunches
    ch = pel + np.array([0, -0.9, 2.2])
    f.add(Displace(Ellipsoid(ch, (1.7, 1.5, 1.7), rot_matrix(-25, 0, 0)), fur, 0.09), k=0.7)  # chest leaning out
    for j in range(16):  # locks of the shaggy coat, blowing to its left
        a = rng.uniform(0, 2 * math.pi)
        z = rng.uniform(-0.6, 1.6)
        p = ch + np.array([1.6 * math.cos(a), 1.4 * math.sin(a), z - 1.0])
        if math.sin(a) < -0.6 and z > 0.2:
            continue  # keep the front of the chest clear for the arms
        d = _n(np.array([math.cos(a) + 0.8, math.sin(a), -0.6]))
        f.add(Cone(p, p + d * rng.uniform(0.8, 1.3), 0.36, rf(0.24)), k=0.1)
    for sx in (-1, 1):  # short bowed legs, gripping feet on the ledge
        kn = pel + np.array([sx * 1.4, -1.2, 0.6])
        ft = np.array([pel[0] + sx * 1.3, pel[1] - 1.0, L + 0.3])
        f.add(Tube([pel + np.array([sx * 0.9, 0, -0.3]), kn, ft], [0.75, 0.6, 0.5]), k=0.3)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0]), (0.55, 0.85, 0.32)), k=0.15)
        for j in range(4):
            f.add(Cone(ft + np.array([-0.35 + 0.23 * j, -1.1, 0.05]), ft + np.array([-0.38 + 0.25 * j, -1.6, -0.25]), rf(0.2), rf(0.18)), k=0.04)  # toes over the lip
    f.add(Cone(pel + np.array([0, 1.3, -0.2]), pel + np.array([0.6, 2.6, 0.8]), 0.5, rf(0.3)), k=0.2)  # short tail
    # ---- round head with big ears, hands cupped round its hollering mouth
    hc = ch + np.array([0, -1.2, 2.4])
    f.add(Cone(ch + np.array([0, -0.4, 1.2]), hc + np.array([0, 0.4, -0.8]), 0.8, 0.8), k=0.3)
    f.add(Displace(Ellipsoid(hc, (1.6, 1.5, 1.5)), fur, 0.09), k=0.3)
    fy = hc[1] - 1.45
    mc = np.array([hc[0], fy - 0.2, hc[2] - 0.5])
    f.add(Ellipsoid(mc + np.array([0, 0.3, 0]), (1.0, 0.7, 0.8)), k=0.3)  # pushed-out muzzle
    f.sub(Ellipsoid(mc + np.array([0, -0.35, 0]), (0.6, 0.5, 0.5)), k=0.08)  # wide open hollering mouth
    f.add(Ellipsoid(np.array([hc[0], fy - 0.2, hc[2] + 0.2]), (0.45, 0.35, 0.3)), k=0.12)  # broad nose
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.6, fy + 0.15, hc[2] + 0.55])
        f.add(Sphere(e, 0.3), k=0.04)  # bright eye
        f.sub(Sphere(e + np.array([0, -0.28, 0]), 0.15 if rf(0.15) == 0.15 else 0.17), k=0.02)
        f.add(Ellipsoid(hc + np.array([sx * 1.65, 0.2, 0.4]), (0.3, 0.85, 0.95), rot_matrix(0, 0, sx * 20)), k=0.15)  # big round ear
    for j in range(7):  # fringe over the brow
        x = -0.9 + 0.3 * j
        p0 = hc + np.array([x, -0.8, 1.2])
        f.add(Cone(p0, p0 + np.array([x * 0.2, -0.6, -0.6]), 0.3, rf(0.22)), k=0.08)
    HEAD_TOP = float(hc[2] + 1.6 - H)
    for sx in (-1, 1):  # long arms up, hands cupped round the mouth
        sh = ch + np.array([sx * 1.6, 0, 0.9])
        el = sh + np.array([sx * 1.1, -1.4, -1.0])
        hd = mc + np.array([sx * 0.95, -0.5, 0.0])
        f.add(Displace(Tube([sh, el, hd], [0.65, 0.55, 0.45]), fur, 0.09), k=0.3)
        f.add(Ellipsoid(hd, (0.32, 0.55, 0.65), rot_matrix(0, 0, -sx * 30)), k=0.12)  # cupped palm
        for j in range(4):
            p0 = hd + np.array([-sx * 0.15, -0.3, 0.5 - 0.3 * j])
            f.add(Cone(p0, p0 + np.array([-sx * 0.55, -0.35, 0]), rf(0.2), rf(0.18)), k=0.04)  # fingers curving round
    # ---- a little twisted pine growing from a crack
    pb = np.array([4.0, 4.6, G + 4.6])
    tr = spline([pb, pb + np.array([0.8, 0.2, 2.0]), pb + np.array([-0.2, 0.6, 3.4]), pb + np.array([1.2, 0.2, 4.6])], 4)
    f.add(Tube(tr, [0.55 - 0.25 * i / (len(tr) - 1) for i in range(len(tr))]), k=0.2)
    for p in (tr[len(tr) // 2], tr[-1]):
        for j in range(7):
            a = j * 2 * math.pi / 7
            d = _n(np.array([math.cos(a), math.sin(a), 0.3]))
            f.add(Cone(p, p + d * 1.3, rf(0.28), rf(0.25)), k=0.06)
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
    """Top of the head above the base top."""
    return HEAD_TOP
