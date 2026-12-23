"""Uwan, Medium, 25 mm base: the shouting yokai of Japanese folklore (Toriyama Sekien), which lurks in old temples and
abandoned houses and bursts out with a deafening shout of "Uwan!" at anyone who passes. Here it bursts half out of a
crumbling earthen temple wall under a tiled coping, a hulking, wild-haired figure with blackened ohaguro teeth and
a mouth stretched in a roar, its clawed hands spread wide, plaster cracking and tumbling round it, a startled crow
flapping off the coping.

Built directly as one signed-distance field in the 25 mm frame: a thick earthen tsuijibei wall with horizontal
lines, a tiled roof coping with ridge and eaves, a broken hole bursting outward with plaster chunks; the uwan:
a hulking torso, huge shoulders, arms flung wide with clawed hands, a head thrown forward with wild hair, bulging
eyes, a broad nose, a huge roaring mouth lined with blackened teeth; fallen plaster and a crow on the coping.

Base (rocky): a temple lane.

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

META = {"name": "Uwan", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 130, 110)}
TAGS = {"category": "monster", "race": "uwan", "creature_type": "fey", "role": "shouting yokai",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["bursting from a wall", "blackened teeth", "roaring mouth", "clawed hands"],
        "pose": "bursting half out of a temple wall, roaring"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7373):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.078))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- the earthen tsuijibei wall with a tiled coping
    yw = 4.0
    WT = G + 11.0
    f.add(Displace(Box(np.array([0, yw, (G - 0.6 + WT) / 2]), (12.5, 1.6, (WT - G + 0.6) / 2), 0.2),
                   lambda X, Y, Z: 0.08 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.1), k=0.05)
    for z in (G + 3.0, G + 6.0, G + 9.0):  # horizontal lines (sujibei)
        f.add(Box(np.array([0, yw - 1.6, z]), (12.5, 0.2, 0.2), 0.05), k=0.02)
    f.add(Box(np.array([0, yw, WT + 0.4]), (12.5, 2.4, 0.3), 0.1), k=0.03)  # coping eaves
    f.add(Box(np.array([0, yw, WT + 1.1]), (12.5, 1.2, 0.5), 0.1), k=0.05)  # coping
    for x in np.arange(-12, 12.5, 1.2):  # tile rolls on the eaves
        f.add(Tube([np.array([x, yw - 2.4, WT + 0.75]), np.array([x, yw + 2.4, WT + 0.75])], [0.3, 0.3]), k=0.03)
    f.add(Tube([np.array([-12.5, yw, WT + 1.7]), np.array([12.5, yw, WT + 1.7])], [0.5, 0.5]), k=0.05)  # ridge
    # ---- the hole it bursts out of, with plaster chunks
    hc0 = np.array([0.5, yw - 1.6, G + 6.0])
    f.sub(Ellipsoid(hc0 + np.array([0, -0.2, 0]), (4.0, 1.2, 4.0)), k=0.2)  # shallow crater in the wall face
    for j in range(12):  # broken plaster rim
        a = j * 2 * math.pi / 12
        p = hc0 + np.array([4.0 * math.cos(a), -0.6, 4.0 * math.sin(a)])
        f.add(Box(p, (0.6, 0.4, 0.45), 0.1, rot_matrix(rng.uniform(-30, 30), rng.uniform(-30, 30), math.degrees(a))), k=0.05)
    # ---- the uwan bursting out
    tc = hc0 + np.array([0, -1.8, 0.3])
    f.add(Ellipsoid(tc, (2.6, 1.8, 2.6)), k=0.7)  # hulking torso
    for sx in (-1, 1):
        f.add(Sphere(tc + np.array([sx * 2.4, -0.2, 1.4]), 1.2), k=0.6)  # huge shoulders
    for sx in (-1, 1):  # arms flung wide, clawed hands spread
        sh = tc + np.array([sx * 2.8, -0.3, 1.4])
        el = sh + np.array([sx * 2.0, -1.4, 0.8])
        hd = el + np.array([sx * 1.2, -1.6, 1.4])
        f.add(Tube([sh, el, hd], [1.0, 0.75, 0.6]), k=0.35)
        f.add(Sphere(hd, 0.65), k=0.15)
        for k_ in range(4):
            a = math.radians(-40 + 27 * k_)
            d = _n(np.array([sx * math.cos(a) * 0.6, -0.7, math.sin(a) + 0.3]))
            f.add(Tube(spline([hd, hd + d * 0.9, hd + d * 1.4 - np.array([0, 0.3, 0.3])], 2), [0.32, 0.3, 0.28, 0.26, rf(0.22)]), k=0.04)  # claws
    # head thrust forward, roaring
    hc = tc + np.array([0, -2.0, 2.0])
    f.add(Tube([tc + np.array([0, -0.8, 1.6]), hc + np.array([0, 0.6, -0.6])], [1.2, 1.0]), k=0.5)
    f.add(Ellipsoid(hc, (1.6, 1.5, 1.7)), k=0.4)
    f.add(Ellipsoid(hc + np.array([0, -1.2, 0.75]), (1.4, 0.45, 0.35)), k=0.2)  # heavy brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.6, -1.35, 0.35])
        f.add(Sphere(e, 0.42), k=0.04)  # bulging eyes
        f.sub(Sphere(e + np.array([0, -0.35, 0]), 0.18), k=0.02)
    f.add(Cone(hc + np.array([0, -1.5, 0.3]), hc + np.array([0, -2.0, -0.15]), 0.4, 0.5), k=0.15)  # broad nose
    mo = hc + np.array([0, -1.3, -0.85])
    f.sub(Ellipsoid(mo, (1.1, 0.8, 0.75)), k=0.08)  # huge roaring mouth
    for j in range(6):  # blackened ohaguro teeth, top and bottom
        x = -0.75 + 0.3 * j
        f.add(Box(mo + np.array([x, -0.55, 0.58]), (0.13, 0.15, 0.22), 0.04), k=0.01)
        f.add(Box(mo + np.array([x, -0.55, -0.6]), (0.13, 0.15, 0.22), 0.04), k=0.01)
    for j in range(16):  # wild hair
        a = math.radians(-170 + 340 * j / 15)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 1.3 + np.array([0, 0.2, 0.8])
        f.add(Cone(p, p + d * 1.6 + np.array([0, 0.4, 0.8 - 0.6 * abs(math.cos(a))]), 0.5, rf(0.28)), k=0.15)
    HEAD_TOP = float(WT + 2.2 - H)
    # ---- fallen plaster on the lane
    for j in range(7):
        p = np.array([rng.uniform(-7, 7), rng.uniform(-8, -1), G + 0.3])
        f.add(Box(p, (rng.uniform(0.5, 0.9), rng.uniform(0.4, 0.8), 0.35), 0.1, rot_matrix(rng.uniform(-15, 15), rng.uniform(-15, 15), rng.uniform(0, 90))), k=0.03)
    # ---- a startled crow on the coping
    cw = np.array([-7.0, yw, WT + 2.2])
    f.add(Ellipsoid(cw + np.array([0, 0, 0.5]), (0.6, 0.9, 0.6), rot_matrix(-20, 0, 0)), k=0.15)
    f.add(Sphere(cw + np.array([0, -0.8, 1.0]), 0.4), k=0.1)
    f.add(Cone(cw + np.array([0, -1.1, 1.0]), cw + np.array([0, -1.7, 0.9]), 0.22, rf(0.15)), k=0.03)
    for sx in (-1, 1):
        f.add(Ellipsoid(cw + np.array([sx * 0.9, 0.2, 1.1]), (1.0, 0.6, 0.3), rot_matrix(0, sx * -40, 0)), k=0.1)  # wings flapping up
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
    """Top of the wall's ridge above the base top."""
    return HEAD_TOP
