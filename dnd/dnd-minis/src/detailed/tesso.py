"""Tesso, Medium, 25 mm base: the iron rat of Japanese folklore, the vengeful spirit of the monk Raigo of Mii-dera,
who starved himself to death in rage and returned as a giant rat with teeth of iron and a body of stone, leading
eighty-four thousand rats to devour the sutras and Buddhist statues of the rival Enryaku-ji. It crouches on a heap
of torn sutra scrolls in a temple, gnawing a scroll held in its forepaws, a monk's rosary still about its neck,
while smaller rats swarm over the scrolls around it.

Built directly as one signed-distance field in the 25 mm frame: a huge rat with a hunched, stony body, coarse
fur ridges, heavy haunches, a long scaly tail curling round the base, clawed forepaws gripping a scroll, a long
snout with whiskers, round ears, beady eyes and great iron incisors; a prayer-bead rosary on its neck; a heap of
unrolled sutra scrolls with wooden rollers; a toppled wooden sutra box; four smaller rats.

Base (flagstone): a temple floor.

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

META = {"name": "Tesso", "diam": 25.0, "size": "M", "height": 13.0, "color": (110, 100, 95)}
TAGS = {"category": "monster", "race": "tesso", "creature_type": "monstrosity", "role": "vengeful spirit",
        "weapons": [], "gear": ["rosary"], "armor": "none",
        "features": ["giant rat", "iron teeth", "rat swarm", "torn sutras"],
        "pose": "crouched on a heap of sutra scrolls gnawing one"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rat(f, p, yaw, s, rf):
    """A small rat at p facing yaw (deg), scale s."""
    a = math.radians(yaw)
    d = np.array([math.sin(a), -math.cos(a), 0])
    sd = np.array([math.cos(a), math.sin(a), 0])
    b = p + np.array([0, 0, 0.75 * s])
    f.add(Ellipsoid(b, (0.85 * s, 1.35 * s, 0.75 * s), rot_matrix(0, 0, yaw)), k=0.2)
    h = b + d * 1.3 * s + np.array([0, 0, 0.15 * s])
    f.add(Cone(h - d * 0.3 * s, h + d * 0.9 * s, 0.6 * s, rf(0.3)), k=0.2)  # head and snout
    for sx in (-1, 1):
        f.add(Sphere(h + sd * sx * 0.45 * s + np.array([0, 0, 0.45 * s]), 0.32 * s), k=0.08)  # ears
    tl = b - d * 1.2 * s
    f.add(Tube(spline([tl, tl - d * 1.2 * s + sd * 0.6 * s + np.array([0, 0, -0.5 * s]), tl - d * 2.0 * s + sd * 1.4 * s + np.array([0, 0, -0.6 * s])], 2),
               [0.34, 0.32, 0.32, 0.32, 0.32]), k=0.08)


def build(seed=2727):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- heap of unrolled sutra scrolls with wooden rollers
    for (x, y, yaw, L, z) in ((0.5, 1.0, 15, 13.0, 0.0), (-1.5, -2.0, -30, 11.0, 0.5), (2.5, 3.5, 70, 10.0, 0.6), (-3.0, 3.0, 110, 9.0, 0.3)):
        c = np.array([x, y, G + z + 0.25])
        f.add(Box(c, (L / 2, 1.4, 0.4), 0.1, rot_matrix(rng.uniform(-4, 4), 0, yaw)), k=0.15)  # paper strip
        a = math.radians(yaw)
        d = np.array([math.cos(a), math.sin(a), 0])
        for e in (-1, 1):
            q = c + d * e * L / 2 + np.array([0, 0, 0.35])
            ax = np.array([-math.sin(a), math.cos(a), 0])
            f.add(Tube([q - ax * 1.7, q + ax * 1.7], [0.55, 0.55]), k=0.08)  # roller / rolled end
    f.add(Box(np.array([-6.5, -4.5, G + 1.0]), (2.0, 1.4, 1.2), 0.15, rot_matrix(0, 25, 35)), k=0.1)  # toppled sutra box
    f.sub(Box(np.array([-6.5, -4.5, G + 1.9]), (1.1, 0.5, 1.2), 0.1, rot_matrix(0, 25, 35)), k=0.05)
    # ---- the great rat, hunched
    bc = np.array([0.5, 1.5, G + 4.8])
    f.add(Displace(Ellipsoid(bc, (3.2, 4.0, 3.2), rot_matrix(-20, 0, 0)), lambda X, Y, Z: 0.12 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.15), k=0.6)  # stony body
    for sx in (-1, 1):
        f.add(Ellipsoid(bc + np.array([sx * 2.0, 2.0, -1.8]), (1.4, 2.2, 1.8)), k=0.7)  # haunches
        f.add(Ellipsoid(bc + np.array([sx * 2.2, 2.0, -4.2]), (0.8, 2.0, 0.45)), k=0.3)  # hind feet
    for i in range(7):  # coarse fur ridges along the spine
        p = bc + np.array([0, 3.0 - 1.0 * i, 3.0 - 0.15 * abs(i - 3) - (0.6 if i == 0 else 0)])
        for sx in (-1, 0, 1):
            f.add(Cone(p + np.array([sx * 0.9, 0, -0.2 * abs(sx)]), p + np.array([sx * 1.3, 0.9, 0.4 - 0.3 * abs(sx)]), 0.45, rf(0.28)), k=0.15)
    # head down, gnawing
    hc = bc + np.array([0, -3.8, 0.6])
    f.add(Ellipsoid(hc, (1.7, 1.8, 1.6)), k=0.6)
    sn = hc + np.array([0, -2.6, -0.8])
    f.add(Cone(hc + np.array([0, -0.6, -0.2]), sn, 1.15, 0.45), k=0.4)  # long snout
    f.add(Sphere(sn + np.array([0, -0.2, 0.05]), 0.38), k=0.1)  # nose
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 1.3, 0.4, 1.4]), (0.75, 0.3, 0.8), rot_matrix(0, sx * 20, 0)), k=0.15)  # round ears
        f.sub(Ellipsoid(hc + np.array([sx * 1.3, 0.15, 1.45]), (0.5, 0.15, 0.55), rot_matrix(0, sx * 20, 0)), k=0.05)
        e = hc + np.array([sx * 0.85, -1.2, 0.5])
        f.add(Sphere(e, 0.32), k=0.04)  # beady eyes
        for k_ in range(3):  # whiskers
            d = _n(np.array([sx * 1.0, -0.3, 0.25 - 0.25 * k_]))
            f.add(Cone(sn + np.array([sx * 0.35, 0.3, 0.1]), sn + np.array([sx * 0.35, 0.3, 0.1]) + d * 1.6, 0.17 if rf(0.17) == 0.17 else 0.2, rf(0.15)), k=0.03)
    for sx in (-1, 1):  # great iron incisors
        f.add(Box(sn + np.array([sx * 0.2, 0.05, -0.75]), (0.18 if rf(0.18) == 0.18 else 0.3, 0.18 if rf(0.18) == 0.18 else 0.3, 0.55), 0.06), k=0.03)
    # forepaws gripping a scroll it gnaws
    sc = sn + np.array([0, 0.2, -1.6])
    f.add(Tube([sc + np.array([-1.8, 0, 0]), sc + np.array([1.8, 0, 0])], [0.65, 0.65]), k=0.1)  # scroll
    f.add(Box(sc + np.array([0.8, 0.8, -1.0]), (0.9, 0.35, 1.2), 0.1, rot_matrix(-30, 0, 0)), k=0.15)  # torn paper trailing to the heap
    for sx in (-1, 1):
        sh = bc + np.array([sx * 1.8, -2.4, -0.8])
        pw = sc + np.array([sx * 1.1, 0.1, 0.2])
        f.add(Tube([sh, pw + np.array([0, 0.4, 0.4]), pw], [0.85, 0.55, 0.45]), k=0.3)
        for k_ in range(3):
            d = _n(np.array([sx * 0.2 * (k_ - 1), -0.6, -1.0]))
            f.add(Cone(pw, pw + d * 0.85, 0.2 if rf(0.2) == 0.2 else 0.22, rf(0.15)), k=0.04)  # claws
    # rosary of the monk it was, round its neck
    nk = bc + np.array([0, -2.7, 0.4])
    for j in range(20):
        a = j * 2 * math.pi / 20
        p = nk + np.array([2.0 * math.cos(a), 0.6 * math.sin(a), 1.4 * math.sin(a) - 0.4])
        f.add(Sphere(p, 0.36), k=0.05)
    f.add(Tube([nk + np.array([0, -0.8, -1.6]), nk + np.array([0, -0.8, -2.6])], [0.3, 0.3]), k=0.04)  # tassel
    f.add(Sphere(nk + np.array([0, -0.8, -1.5]), 0.42), k=0.05)
    # long scaly tail curling round the base
    tb = bc + np.array([0, 3.6, -2.2])
    T = spline([tb, tb + np.array([1.5, 2.6, -1.8]), np.array([6.5, 6.0, G + 0.5]), np.array([9.0, 0.5, G + 0.45]), np.array([7.5, -5.5, G + 0.4])], 4)
    f.add(Tube(T, np.linspace(0.85, 0.4, len(T)).tolist()), k=0.15)
    for i in range(2, len(T) - 1):
        f.add(Torus(T[i], _n(T[i + 1] - T[i - 1]), max(0.82 - 0.03 * i, 0.38), 0.11 if rf(0.11) == 0.11 else 0.15), k=0.02)
    HEAD_TOP = float(bc[2] + 3.8 - H)
    # ---- smaller rats swarming over the scrolls
    for (x, y, yaw, s) in ((-5.5, 1.0, 60, 1.0), (4.5, -5.5, -30, 0.95), (-2.5, -7.0, 10, 0.9), (-4.0, 6.5, 200, 0.95)):
        _rat(f, np.array([x, y, G + 0.4]), yaw, s, rf)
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
    """Top of the rat's back above the base top."""
    return HEAD_TOP
