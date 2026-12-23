"""Akashita, Medium, 25 mm base: the red tongue of Japanese folklore (Toriyama Sekien), a hairy, clawed beast's face
that looms out of a black storm cloud over a farm's water sluice gate, its long red tongue lolling down; the tale
tells of a quarrel over irrigation water, and the akashita that came to guard the gate. A dark billowing cloud rises
behind a wooden sluice gate in an irrigation channel, and out of the cloud leans a shaggy, fanged face with a great
lolling tongue and a clawed hand gripping the gate's top beam.

Built directly as one signed-distance field in the 25 mm frame: an irrigation channel cut through the ground with
stone-lined banks and water; a wooden sluice gate (two posts, a crossbeam, a raised board gate with a handle); a
billowing storm cloud of lumpy puffs rising behind; the akashita's shaggy face emerging from the cloud with a heavy
brow, glaring eyes, a wide fanged mouth and an enormous tongue lolling down over the gate, and a hairy clawed hand
on the beam; rice-paddy dykes with seedlings.

Base (earth): a rice-paddy field.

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

META = {"name": "Akashita", "diam": 25.0, "size": "M", "height": 19.0, "color": (90, 85, 95)}
TAGS = {"category": "monster", "race": "akashita", "creature_type": "fey", "role": "sluice guardian",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["storm cloud", "red tongue", "shaggy face", "sluice gate"],
        "pose": "looming from a cloud over a sluice gate, tongue lolling"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7979):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.083))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- paddy dykes either side of the channel (the channel runs along Y down the middle)
    for sx in (-1, 1):
        f.add(Displace(Box(np.array([sx * 6.5, 0, G + 0.5]), (4.0, 12.5, 0.9), 0.4), lambda X, Y, Z: 0.1 * nz(X * 2, Y * 2, Z * 2), 0.12), k=0.1)
        for j in range(6):  # stone-lined bank
            f.add(Ellipsoid(np.array([sx * 2.7, -9 + 3.4 * j, G + 0.8]), (0.5, 1.4, 0.7)), k=0.1)
        for j in range(5):  # rice seedlings in rows
            for k_ in range(2):
                b = np.array([sx * (5.0 + 2.0 * k_), -6 + 3.0 * j, G + 1.3])
                if math.hypot(b[0], b[1]) > R_top - 1.2:
                    continue
                for a in (-25, 0, 25):
                    r = math.radians(a)
                    f.add(Cone(b, b + np.array([0.6 * math.sin(r), 0.1, 1.4]), 0.3, rf(0.2)), k=0.04)
    f.add(Box(np.array([0, 0, G + 0.3]), (2.3, 12.5, 0.3), 0.1), k=0.05)  # water in the channel
    # ---- wooden sluice gate across the channel
    yg = 1.0
    for sx in (-1, 1):
        f.add(Box(np.array([sx * 2.6, yg, G + 3.6]), (0.45, 0.45, 3.6), 0.05), k=0.03)
    f.add(Box(np.array([0, yg, G + 7.1]), (3.4, 0.5, 0.45), 0.05), k=0.03)  # top beam
    f.add(Box(np.array([0, yg, G + 2.2]), (2.2, 0.35, 1.8), 0.05), k=0.03)  # gate board, raised
    for z in (G + 1.2, G + 2.4, G + 3.4):
        f.add(Box(np.array([0, yg - 0.35, z]), (2.2, 0.12 if rf(0.12) == 0.12 else 0.2, 0.12 if rf(0.12) == 0.12 else 0.2), 0.03), k=0.01)
    f.add(Tube([np.array([0, yg, G + 4.0]), np.array([0, yg, G + 6.7])], [0.3, 0.3]), k=0.03)  # handle rod
    f.add(Torus(np.array([0, yg, G + 5.6]), (0, 1, 0), 0.5, 0.18), k=0.02)
    # ---- billowing storm cloud rising behind
    cc = np.array([0.0, 5.5, G + 10.0])
    for j in range(18):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.5, 4.5)
        p = cc + np.array([r * math.cos(a), 1.2 * math.sin(a), rng.uniform(-4.0, 4.0)])
        s = rng.uniform(1.6, 2.6)
        f.add(Displace(Sphere(p, s), lambda X, Y, Z: 0.15 * nz(X * 2, Y * 2, Z * 2), 0.2), k=0.6)
    f.add(Tube([np.array([0, 5.5, G - 0.3]), cc + np.array([0, 0, -3.5])], [2.2, 2.6]), k=0.8)  # cloud column to the ground
    # ---- the shaggy face leaning out of the cloud
    hc = cc + np.array([0, -3.5, 1.5])
    f.add(Ellipsoid(hc, (2.3, 1.8, 2.2)), k=0.6)
    f.add(Ellipsoid(hc + np.array([0, -1.5, 0.9]), (2.0, 0.6, 0.45)), k=0.2)  # heavy brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.85, -1.6, 0.45])
        f.sub(Sphere(e, 0.5), k=0.06)
        f.add(Sphere(e + np.array([0, 0.05, 0]), 0.42), k=0.03)  # glaring eyes
        f.sub(Sphere(e + np.array([0, -0.38, 0]), 0.18), k=0.02)
    f.add(Cone(hc + np.array([0, -1.6, 0.4]), hc + np.array([0, -2.2, -0.2]), 0.45, 0.6), k=0.15)  # nose
    mo = hc + np.array([0, -1.5, -0.9])
    f.sub(Ellipsoid(mo, (1.4, 0.8, 0.65)), k=0.08)  # wide mouth
    for sx in (-1, 1):
        f.add(Cone(mo + np.array([sx * 1.0, -0.4, 0.55]), mo + np.array([sx * 0.9, -0.45, -0.3]), 0.3, rf(0.15)), k=0.03)  # fangs
    T = spline([mo + np.array([0, -0.2, -0.2]), mo + np.array([0, -1.2, -0.8]), mo + np.array([0, -1.6, -2.2]), np.array([0.2, yg - 0.9, G + 6.0]),
                np.array([0.3, yg - 1.0, G + 4.6])], 4)
    f.add(Tube(T, [0.75 + 0.15 * math.sin(math.pi * i / (len(T) - 1)) for i in range(len(T))]), k=0.15)  # enormous lolling tongue
    f.add(Ellipsoid(np.array([0.3, yg - 1.0, G + 4.4]), (0.9, 0.4, 0.6)), k=0.1)  # tongue tip
    for j in range(16):  # shaggy mane round the face
        a = math.radians(-170 + 340 * j / 15)
        d = np.array([math.sin(a), 0, math.cos(a)])
        p = hc + d * 2.0 + np.array([0, -0.6, 0])
        f.add(Cone(p, p + d * 1.2 + np.array([0, 0.4, 0]), 0.55, rf(0.3)), k=0.2)
    # a hairy clawed hand gripping the gate's top beam
    sh = hc + np.array([2.6, 0.5, -1.0])
    hd = np.array([2.0, yg - 0.2, G + 7.7])
    f.add(Tube(spline([sh, (sh + hd) / 2 + np.array([0.6, 0, 0.6]), hd], 2), [0.9, 0.75, 0.6, 0.55, 0.5]), k=0.3)
    f.add(Sphere(hd, 0.6), k=0.12)
    for k_ in range(4):
        b = hd + np.array([-0.5 + 0.33 * k_, -0.5, 0])
        f.add(Tube(spline([b, b + np.array([0, -0.3, -0.6]), b + np.array([0, 0.0, -1.1])], 2), [0.28, 0.27, 0.26, 0.25, rf(0.2)]), k=0.03)  # claws over the beam
    HEAD_TOP = float(cc[2] + 6.0 - H)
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
    """Top of the storm cloud above the base top."""
    return HEAD_TOP
