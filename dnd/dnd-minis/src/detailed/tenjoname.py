"""Tenjoname, Medium, 25 mm base: the ceiling licker of Japanese folklore (Toriyama Sekien), a tall, gaunt, stooping
yokai that appears in cold, empty old houses at night and licks the ceilings with its enormous tongue, leaving the
dark stains found on old ceiling boards. It stands on spindly legs in a dim old room, stretched up to its full
height, its long tongue lolling up to lick a smoke-stained rafter beam, its wild hair bristling, its long arms
hanging down.

Built directly as one signed-distance field in the 25 mm frame: a tall, emaciated figure with a ribbed torso and a
loincloth, spindly legs with knobbly knees and long feet, long thin arms hanging down with long fingers; a head
tipped back with a wild bristly mane, bulging eyes, a big nose and a gaping mouth from which an enormous tongue
curls up to the rafter; an old house frame: two posts and a crossbeam rafter with stains, ceiling boards; a
toppled andon lamp.

Base (flagstone): an old house floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Tenjoname", "diam": 25.0, "size": "M", "height": 20.0, "color": (120, 100, 90)}
TAGS = {"category": "monster", "race": "tenjoname", "creature_type": "fey", "role": "house yokai",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["tall gaunt body", "enormous tongue", "wild hair"],
        "pose": "stretched up licking a rafter beam"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6565):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- old house frame: posts, a crossbeam rafter, ceiling boards
    yb = 3.5
    BZ = G + 18.0
    for sx in (-1, 1):
        f.add(Box(np.array([sx * 7.5, yb, G + 9.2]), (0.6, 0.6, 9.4), 0.08), k=0.03)
    f.add(Displace(Box(np.array([0, yb, BZ]), (8.2, 0.75, 0.6), 0.1), lambda X, Y, Z: 0.06 * nz(X * 2, Y * 2, Z * 2), 0.08), k=0.05)  # rafter beam
    f.add(Box(np.array([0, yb + 1.4, BZ + 0.75]), (8.2, 2.4, 0.3), 0.05), k=0.03)  # ceiling boards behind
    for x in (-5.0, -2.5, 2.5, 5.0):
        f.sub(Box(np.array([x, yb + 1.4, BZ + 0.45]), (0.1 if rf(0.1) == 0.1 else 0.15, 2.5, 0.1 if rf(0.1) == 0.1 else 0.15), 0.02), k=0.01)
    for (x, s) in ((-1.0, 0.9), (0.6, 0.7), (2.2, 0.5)):  # licked stains on the beam
        f.add(Ellipsoid(np.array([x, yb - 0.7, BZ - 0.1]), (s, 0.15 if rf(0.15) == 0.15 else 0.3, s * 0.5)), k=0.05)
    # ---- the gaunt figure, stretched up
    c = np.array([0.0, -0.5])
    hip = np.array([c[0], c[1], G + 7.0])
    for (sx, dy) in ((-1, -0.6), (1, 0.6)):
        ft = np.array([c[0] + sx * 1.3, c[1] + dy, G])
        kn = (hip + ft) / 2 + np.array([sx * 0.4, -0.5, 0.2])
        f.add(Tube([hip + np.array([sx * 0.6, 0, 0]), kn, ft + np.array([0, 0, 0.5])], [0.65, 0.42, 0.38]), k=0.2)
        f.add(Sphere(kn, 0.52), k=0.12)  # knobbly knee
        f.add(Ellipsoid(ft + np.array([0, -0.8, 0.3]), (0.5, 1.3, 0.3)), k=0.1)  # long foot
    f.add(Ellipsoid(hip + np.array([0, 0, 0.3]), (1.2, 0.9, 0.8)), k=0.4)  # pelvis
    f.add(Box(hip + np.array([0, -0.75, -0.3]), (0.7, 0.25, 0.9), 0.15), k=0.1)  # loincloth flap
    f.add(Torus(hip + np.array([0, 0, 0.55]), (0, 0, 1), 1.05, 0.25), k=0.1)
    sp = spline([hip + np.array([0, 0, 0.6]), hip + np.array([0, 0.3, 3.5]), hip + np.array([0, 0.7, 6.5])], 3)
    f.add(Tube(sp, [0.95, 0.9, 0.95, 1.05, 1.15, 1.2, 1.2]), k=0.5)  # long thin torso
    ch = sp[-2]
    for j in range(5):  # ribs
        z = -0.4 - 0.5 * j
        f.add(Tube([ch + np.array([-0.95, 0.1, z]), ch + np.array([0, -1.0, z - 0.3]), ch + np.array([0.95, 0.1, z])], [0.17 if rf(0.17) == 0.17 else 0.2] * 3), k=0.06)
    sh = sp[-1]
    for sx in (-1, 1):  # long thin arms hanging down, long fingers
        s0 = sh + np.array([sx * 1.4, 0, -0.2])
        el = s0 + np.array([sx * 0.5, -0.3, -3.2])
        hd = el + np.array([sx * 0.3, -0.5, -3.0])
        f.add(Tube([sh + np.array([sx * 0.6, 0, 0]), s0, el, hd], [0.7, 0.45, 0.36, 0.33]), k=0.2)
        f.add(Sphere(el, 0.42), k=0.1)
        for k_ in range(4):
            f.add(Tube([hd, hd + np.array([sx * 0.2 * (k_ - 1.5) * 0.4, -0.15 * (k_ - 1.5), -1.2])], [0.24 if rf(0.24) == 0.24 else 0.28] * 2), k=0.03)
    # ---- head tipped back, wild mane, the enormous tongue licking the rafter
    hc = sh + np.array([0, -0.4, 1.9])
    f.add(Tube([sh, hc + np.array([0, 0.3, -0.7])], [0.55, 0.5]), k=0.3)
    f.add(Ellipsoid(hc, (1.1, 1.15, 1.2)), k=0.3)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.45, -0.95, 0.4])
        f.add(Sphere(e, 0.32), k=0.03)  # bulging eyes rolled up
        f.sub(Sphere(e + np.array([0, -0.2, 0.15]), 0.14 if rf(0.14) == 0.14 else 0.16), k=0.02)
    f.add(Cone(hc + np.array([0, -1.0, 0.2]), hc + np.array([0, -1.5, -0.2]), 0.35, rf(0.3)), k=0.1)  # big nose
    mo = hc + np.array([0, -0.85, -0.6])
    f.sub(Ellipsoid(mo, (0.6, 0.5, 0.45)), k=0.05)  # gaping mouth
    T = spline([mo + np.array([0, -0.1, 0.1]), mo + np.array([0, -1.2, 1.2]), mo + np.array([0, -1.5, 3.0]), np.array([0.0, yb - 1.4, BZ - 1.2]),
                np.array([-0.4, yb - 0.6, BZ - 0.65])], 4)
    nT = len(T)
    f.add(Tube(T, [0.55 + 0.25 * math.sin(math.pi * i / (nT - 1)) for i in range(nT)]), k=0.15)  # enormous tongue
    f.add(Ellipsoid(np.array([-0.5, yb - 0.6, BZ - 0.75]), (1.0, 0.5, 0.3)), k=0.15)  # tongue tip flattened on the beam
    for j in range(14):  # wild bristly mane
        a = math.radians(-160 + 320 * j / 13)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.9 + np.array([0, 0.2, 0.5])
        f.add(Cone(p, p + d * 1.6 + np.array([0, 0.6, 0.5 - 0.4 * abs(math.cos(a))]), 0.45, rf(0.25)), k=0.12)
    HEAD_TOP = float(BZ + 0.9 - H)
    # ---- toppled andon lamp
    al = np.array([-5.0, -5.0, G + 0.9])
    f.add(Box(al, (0.9, 0.9, 1.6), 0.1, rot_matrix(70, 0, 30)), k=0.05)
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the ceiling boards above the base top."""
    return HEAD_TOP
