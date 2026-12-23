"""Keukegen, Small, 25 mm base: the hairy-hairy-hairy yokai of Japanese folklore (Toriyama Sekien), a small creature
like a dog-sized ball of long, matted hair, that lives in the damp, dark crawlspaces under old houses and brings
sickness to the household. It shuffles out from under the raised floor of an old house, a shaggy heap of long hair
with only two glinting eyes and a little nose peeking out, its feet hidden, dust balls and a mouldy wooden bowl
around it, mushrooms sprouting from the damp posts.

Built directly as one signed-distance field in the 25 mm frame: the edge of a raised house floor (floorboards on short
foundation stones with posts) leaving a dark crawlspace; the keukegen: a lumpy round body entirely covered in long,
clumped, drooping hair locks that sweep to the ground, a fringe parting to show two eyes and a small nose, two tiny
paws peeking from under the hair; dust balls, a mouldy bowl, mushrooms on the posts.

Base (earth): a damp crawlspace.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus, mushroom_ops
from detailed.undead import Tube, spline

META = {"name": "Keukegen", "diam": 25.0, "size": "S", "height": 11.0, "color": (90, 80, 70)}
TAGS = {"category": "monster", "race": "keukegen", "creature_type": "monstrosity", "role": "sickness bringer",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["ball of hair", "two eyes", "crawlspace"],
        "pose": "shuffling out from under a raised floor"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=10303):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 12.0), config.vox(0.065))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- the edge of a raised house floor at the back, on stones and posts
    FZ = G + 6.0
    f.add(Box(np.array([0, 7.5, FZ]), (12.5, 4.5, 0.5), 0.05), k=0.03)  # floor
    for x in np.arange(-11, 12, 1.8):
        f.sub(Box(np.array([x, 3.0, FZ]), (0.08 if rf(0.08) == 0.08 else 0.15, 0.3, 0.6), 0.02), k=0.01)  # board ends
    f.add(Box(np.array([0, 3.2, FZ - 0.7]), (12.5, 0.5, 0.4), 0.05), k=0.03)  # sill beam
    posts = []
    for x in (-7.0, 0.5, 7.0):
        p = np.array([x, 4.0, G])
        f.add(Displace(Ellipsoid(p + np.array([0, 0, 0.4]), (1.2, 1.1, 0.8)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.2)  # foundation stone
        f.add(Box(p + np.array([0, 0, 3.4]), (0.55, 0.55, 2.8), 0.05), k=0.03)  # short post
        posts.append(p)
    for p in posts[::2]:  # mushrooms sprouting from the damp posts
        for (dz, s) in ((2.0, 0.8), (3.2, 0.65)):
            for op, prim, k in mushroom_ops(p + np.array([0.5, -0.4, dz]), (0.8, -0.4, 0.3), s=s):
                getattr(f, op)(prim, k=k)
    # ---- the keukegen: a heap of long matted hair
    c = np.array([0.0, -1.0, G])
    f.add(Displace(Ellipsoid(c + np.array([0, 0, 2.6]), (2.8, 2.6, 2.6)), lambda X, Y, Z: 0.15 * nz(X * 2, Y * 2, Z * 2), 0.2), k=0.5)
    n = 0
    for j in range(46):  # long clumped hair locks drooping to the ground
        zc = 1 - 2 * (j + 0.5) / 46
        if zc < -0.3:
            continue
        a = j * math.pi * (3 - math.sqrt(5))
        rr = math.sqrt(1 - zc * zc)
        d = np.array([rr * math.cos(a), rr * math.sin(a), zc])
        p = c + np.array([0, 0, 2.6]) + d * np.array([2.6, 2.4, 2.4])
        out = _n(np.array([d[0], d[1], 0]) + np.array([0, 0, 0.0001]))
        if d[1] < -0.5 and zc > -0.1 and zc < 0.55 and abs(d[0]) < 0.6:
            continue  # leave the face parting clear
        tip = np.array([p[0] + out[0] * 1.2, p[1] + out[1] * 1.2, G + 0.2 + 0.4 * ((j * 5) % 3)])
        Q = spline([p, p + out * 0.8 + np.array([0, 0, -0.5]), tip], 2)
        f.add(Tube(Q, [0.55, 0.52, 0.48, 0.44, 0.4]), k=0.2)
        n += 1
    # fringe parting to show two eyes and a small nose
    fc = c + np.array([0, -2.45, 3.0])
    f.add(Ellipsoid(fc + np.array([0, 0.3, 0]), (1.0, 0.5, 0.75)), k=0.3)  # face patch
    for sx in (-1, 1):
        e = fc + np.array([sx * 0.42, -0.2, 0.15])
        f.add(Sphere(e, 0.27), k=0.02)  # glinting eyes
        f.sub(Sphere(e + np.array([0, -0.2, 0.05]), 0.12 if rf(0.12) == 0.12 else 0.15), k=0.01)
        f.add(Tube(spline([fc + np.array([sx * 0.1, 0, 1.1]), fc + np.array([sx * 0.6, -0.3, 0.8]), fc + np.array([sx * 1.0, -0.3, 0.1])], 2), [0.42, 0.4, 0.38, 0.36, 0.34]), k=0.12)  # parted fringe
    f.add(Sphere(fc + np.array([0, -0.4, -0.3]), 0.22), k=0.05)  # little nose
    for sx in (-1, 1):  # two tiny paws peeking out
        f.add(Ellipsoid(c + np.array([sx * 1.0, -2.6, 0.35]), (0.42, 0.55, 0.3)), k=0.1)
        for k_ in range(3):
            f.add(Sphere(c + np.array([sx * 1.0 + (k_ - 1) * 0.2, -3.05, 0.3]), 0.17 if rf(0.17) == 0.17 else 0.2), k=0.02)
    HEAD_TOP = float(FZ + 0.5 - H)
    # ---- dust balls and a mouldy bowl
    for (x, y, s) in ((-4.5, -5.5, 0.7), (4.5, -6.0, 0.6), (-6.5, -2.0, 0.55), (6.0, -2.5, 0.75)):
        f.add(Displace(Sphere(np.array([x, y, G + s * 0.6]), s), lambda X, Y, Z: 0.12 * nz(X * 6, Y * 6, Z * 6), 0.15), k=0.15)
    bw = np.array([4.0, -8.0, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bw[0]) ** 2 + (Y - bw[1]) ** 2 + (Z - bw[2] - 1.1) ** 2) - 1.2, Z - (bw[2] + 1.0)), bw - 1.6, bw + 1.6), k=0.05)
    f.add(Displace(Ellipsoid(bw + np.array([0, 0, 0.9]), (0.8, 0.8, 0.25)), lambda X, Y, Z: 0.08 * nz(X * 6, Y * 6, Z * 6), 0.1), k=0.05)  # mould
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised floor above the base top."""
    return HEAD_TOP
