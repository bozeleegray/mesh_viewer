"""Chochin-obake, Medium, 25 mm base: the paper-lantern ghost of Japanese folklore, one of the tsukumogami
(household things that come alive after a hundred years). An old paper lantern hangs from a bent bamboo pole
on a night street; its paper has split along the ribs into a wide grinning mouth, a single great eye has
opened above the split, and a long tongue lolls out of the tear and down to lick the cobbles. The candle
still burns inside the mouth.

Built directly as one signed-distance field in the 25 mm frame: the barrel-shaped lantern body with raised
bamboo ribs, lacquered top and bottom rims and a wire handle; a ragged mouth cut through the paper with a
candle flame inside; one bulging eye with a lid and pupil; the tongue, which reaches the ground and carries
the lantern's weight for printing; and a node-ringed bamboo pole planted behind it, bent over with a hook.

Base (cobblestone): a night street with a dropped straw sandal.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Chochin-obake", "diam": 25.0, "size": "M", "height": 19.0, "color": (222, 176, 112)}
TAGS = {"category": "monster", "race": "chochin-obake", "creature_type": "undead", "role": "haunt",
        "weapons": [], "gear": ["bamboo pole", "candle"], "armor": "none",
        "features": ["paper lantern", "single eye", "split mouth", "long tongue", "tsukumogami"],
        "pose": "hanging from a bent pole, tongue lolling to the ground"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=4417):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    rag = Noise3(0.35, seed + 1)
    G = H + 0.2
    # ---- lantern body: a barrel of paper over bamboo ribs
    lc = np.array([0.0, -0.6, G + 10.6])
    RX, RZ = 3.7, 4.5
    f.add(Ellipsoid(lc, (RX, RX, RZ)), k=0.1)
    for dz in np.linspace(-3.9, 3.9, 11):
        r = RX * math.sqrt(max(1.0 - (dz / RZ) ** 2, 0.0))
        f.add(Torus(lc + np.array([0, 0, dz]), (0, 0, 1.0), r - 0.02, 0.15), k=0.05)  # bamboo ribs
    # lacquered rims and the wire handle
    for sz in (-1, 1):
        z0 = lc[2] + sz * (RZ - 0.55)
        f.add(Cone(np.array([lc[0], lc[1], z0]), np.array([lc[0], lc[1], z0 + sz * 0.5]), 1.75, 1.75), k=0.15)
        f.add(Torus(np.array([lc[0], lc[1], z0 + sz * 0.5]), (0, 0, 1.0), 1.9, 0.26), k=0.05)
    top = lc[2] + RZ + 0.35
    f.add(Torus(np.array([lc[0], lc[1], top + 0.95]), (1.0, 0, 0), 0.75, rf(0.2)), k=0.05)  # handle loop
    # ---- the split mouth: a ragged tear across the front of the paper
    mc = lc + np.array([0.0, -RX + 0.3, -1.3])
    f.sub(Displace(Ellipsoid(mc, (2.9, 2.3, 1.05), rot_matrix(0, 4, 0)), lambda X, Y, Z: 0.22 * rag(X, Y, Z), 0.25), k=0.15)
    f.sub(Ellipsoid(mc + np.array([0, 0.9, 0.0]), (2.1, 2.0, 0.8)), k=0.1)  # deep throat
    for sx in (-1, 1):  # torn paper flaps curling at the corners of the grin
        fc = mc + np.array([sx * 2.75, 0.45, 0.25])
        f.add(_FlatEllipse(fc, _n((0.3, 1.0, 0.0)), _n((0, 0, 1.0)), _n((1.0, -0.3, 0.0)), 0.55, 0.75, 0.27), k=0.06)
    for i, x in enumerate(np.linspace(-1.9, 1.9, 5)):  # jagged paper shreds along the upper lip
        z = mc[2] + 0.95 - 0.12 * (i % 2)
        y = lc[1] - RX * math.sqrt(max(1.0 - (x / RX) ** 2 - ((z - lc[2]) / RZ) ** 2, 0.0)) + 0.1
        f.add(Cone(np.array([x, y, z]), np.array([x + 0.08, y - 0.05, z - 0.45 - 0.15 * (i % 2)]), 0.28, 0.2), k=0.04)
    # candle flame burning in the throat
    fc = mc + np.array([0.0, 1.4, -0.75])
    f.add(Cone(fc + np.array([0, 0, -0.5]), fc, 0.32, 0.32), k=0.05)  # candle stub
    f.add(Sphere(fc + np.array([0, 0, 0.35]), 0.34), k=0.05)
    f.add(Cone(fc + np.array([0, 0, 0.35]), fc + np.array([0.05, -0.1, 1.0]), 0.34, 0.2), k=0.1)  # flame tip
    # ---- one great eye above the tear
    ec = lc + np.array([0.0, -RX + 0.05, 1.75])
    f.sub(Ellipsoid(ec + np.array([0, -0.2, 0]), (1.95, 1.0, 1.4)), k=0.12)  # socket torn in the paper
    f.add(Sphere(ec + np.array([0, 0.5, 0]), 1.45), k=0.05)  # eyeball
    f.add(Sphere(ec + np.array([0.2, -0.75, -0.1]), 0.6), k=0.05)  # pupil boss
    f.sub(Sphere(ec + np.array([0.22, -1.25, -0.1]), 0.32), k=0.04)  # pupil pit
    f.add(Displace(Ellipsoid(ec + np.array([0, -0.15, 1.15]), (2.0, 0.6, 0.38), rot_matrix(-15, 0, 0)),
                   lambda X, Y, Z: 0.08 * nz(X, Y, Z), 0.1), k=0.1)  # heavy paper lid
    # ---- the tongue: out of the mouth, over the lower lip and down to lick the cobbles
    T = spline([mc + np.array([0.0, 1.0, -0.4]), mc + np.array([0.15, -1.4, -0.45]),
                mc + np.array([0.5, -2.6, -1.6]), np.array([0.9, -5.2, G + 3.6]),
                np.array([1.3, -6.2, G + 1.2]), np.array([2.2, -5.4, G + 0.15])], 5)
    nT = len(T)
    for i in range(nT - 1):
        a, b = T[i], T[i + 1]
        d = _n(b - a)
        w = 1.05 - 0.35 * i / (nT - 1)
        side = _n(np.cross(d, np.array([0, 0, 1.0])) if abs(d[2]) < 0.95 else np.array([1.0, 0, 0]))
        up = _n(np.cross(side, d))
        f.add(_FlatEllipse((a + b) / 2, side, d, up, w, np.linalg.norm(b - a) * 0.75 + 0.25, 0.32), k=0.12)
    ups = []
    for i in range(nT - 1):
        d = _n(T[i + 1] - T[i])
        side = _n(np.cross(d, np.array([0, 0, 1.0])) if abs(d[2]) < 0.95 else np.array([1.0, 0, 0]))
        ups.append(_n(np.cross(side, d)))
    for i in range(1, nT - 3):  # shallow central groove along the upper face of the tongue
        u = ups[i] if ups[i] @ np.array([0, -0.3, 1.0]) > 0 else -ups[i]
        f.sub(Cone(T[i] + u * 0.4, T[i + 1] + u * 0.4, 0.14), k=0.04)
    # ---- bent bamboo pole planted behind, a hook down to the handle
    P = spline([np.array([4.6, 5.6, G - 0.6]), np.array([4.7, 5.5, G + 9.0]), np.array([4.3, 4.6, G + 16.5]),
                np.array([2.6, 2.2, G + 19.4]), np.array([0.6, 0.1, G + 19.0])], 6)
    nP = len(P)
    f.add(Displace(Tube(P, [0.75 - 0.2 * i / (nP - 1) for i in range(nP)]), lambda X, Y, Z: 0.04 * nz(X, Y, Z), 0.05), k=0.1)
    for i in range(3, nP - 4, 4):  # bamboo nodes
        d = _n(P[i + 1] - P[i - 1])
        f.add(Torus(P[i], d, 0.72 - 0.2 * i / (nP - 1), 0.14), k=0.06)
    hk = P[-1]
    f.add(Tube([hk, hk + np.array([-0.2, -0.3, -0.9]), np.array([lc[0], lc[1], top + 1.7])], [rf(0.24)] * 3), k=0.05)  # cord
    f.add(Torus(np.array([lc[0], lc[1], top + 1.55]), (0, 1.0, 0), 0.32, rf(0.16)), k=0.03)  # hook
    for sx in (-1, 1):  # a split-bamboo stake bracing the foot of the pole
        f.add(Cone(np.array([4.6 + sx * 0.7, 5.6, G + 2.2]), np.array([4.6 + sx * 2.0, 5.6 + 0.8, G - 0.3]), 0.3, 0.32), k=0.15)
    HEAD_TOP = float(max(p[2] for p in P) + 0.6 - H)
    # ---- a dropped straw sandal (zori) on the street
    zc = np.array([-5.6, -3.0, G + 0.08])
    zr = rot_matrix(0, 0, 32)
    f.add(Box(zc, np.array([1.25, 2.6, 0.28]), 0.25, zr), k=0.15)
    for sx in (-1, 1):
        a = zc + zr @ np.array([sx * 0.8, 0.4, 0.25])
        f.add(Tube(spline([a, zc + zr @ np.array([sx * 0.4, -0.9, 0.75]), zc + zr @ np.array([0, -1.6, 0.3])], 3), [rf(0.2)] * 7), k=0.04)
    for j in range(-4, 5):  # plaited straw
        f.sub(Box(zc + zr @ np.array([0, j * 0.55, 0.53]), np.array([1.3, 0.07, 0.07]), 0.0, zr), k=0.02)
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the bent bamboo pole above the base top."""
    return HEAD_TOP
