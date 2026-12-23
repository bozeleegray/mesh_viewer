"""Mujina, Small, 25 mm base: the shape-shifting badger of Japanese folklore, a trickster that takes human form to
fool travellers, most famously as the faceless person (noppera-bo) of Lafcadio Hearn's tale on the Kii-no-kuni slope.
Here the badger is caught mid-transformation on a dark road by a moat wall: a squat badger standing upright in a
merchant's kimono and straw hat, half its face still a stripy badger muzzle and half already a smooth, blank, egg-like
face, a paper lantern in one paw, its bushy tail poking out from under the kimono hem.

Built directly as one signed-distance field in the 25 mm frame: a stone moat-wall segment and a willow stump; the
mujina standing upright: stubby legs with claws, a kimono with an obi and wide sleeves, a bushy striped tail
poking out behind, short arms (one holding a lantern on a short pole); a head split down the middle - badger snout
with eye mask stripes on one side, a blank smooth face on the other - under a wide straw hat.

Base (cobblestone): a night road by a moat.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Mujina", "diam": 25.0, "size": "S", "height": 12.0, "color": (120, 110, 95)}
TAGS = {"category": "monster", "race": "mujina", "creature_type": "fey", "role": "shape-shifter",
        "weapons": [], "gear": ["lantern", "straw hat"], "armor": "none",
        "features": ["badger", "half faceless", "kimono", "transformation"],
        "pose": "standing upright mid-transformation, lantern in paw"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=11313):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 13.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- stone moat-wall segment at the back and a willow stump
    for j in range(5):
        for k_ in range(3):
            x = -9.0 + 3.6 * j + (1.8 if k_ % 2 else 0)
            if abs(x) > 9.5:
                continue
            f.add(Displace(Box(np.array([x, 8.0, G + 0.8 + 1.6 * k_]), (1.7, 1.2, 0.75), 0.25), lambda X, Y, Z: 0.08 * nz(X * 3, Y * 3, Z * 3), 0.1), k=0.05)
    ws = np.array([-6.5, 2.5, G])
    f.add(Displace(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - ws[0]) ** 2 + (Y - ws[1]) ** 2) - 1.3, np.maximum(Z - (ws[2] + 2.6), (ws[2] - 0.5) - Z)),
                        ws - np.array([1.5, 1.5, 0.6]), ws + np.array([1.5, 1.5, 2.7])), lambda X, Y, Z: 0.1 * nz(X * 4, Y * 4, Z), 0.12), k=0.1)
    for j in range(5):  # willow shoots
        a = j * 2 * math.pi / 5
        b = ws + np.array([0.6 * math.cos(a), 0.6 * math.sin(a), 2.5])
        f.add(Tube(spline([b, b + np.array([0.8 * math.cos(a), 0.8 * math.sin(a), 1.2]), b + np.array([1.4 * math.cos(a), 1.4 * math.sin(a), 0.2])], 2), [0.3] * 5), k=0.05)
    # ---- the mujina standing upright in a kimono
    c = np.array([0.8, -0.5])
    for sx in (-1, 1):  # stubby legs and clawed feet
        ft = np.array([c[0] + sx * 0.7, c[1] - 0.2, G])
        f.add(Tube([ft + np.array([0, 0.1, 0.4]), ft + np.array([0, 0.1, 1.6])], [0.45, 0.5]), k=0.15)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0.3]), (0.5, 0.75, 0.32)), k=0.1)
        for k_ in range(3):
            f.add(Cone(ft + np.array([(k_ - 1) * 0.25, -1.0, 0.2]), ft + np.array([(k_ - 1) * 0.28, -1.4, 0.05]), 0.15 if rf(0.15) == 0.15 else 0.18, rf(0.1)), k=0.02)
    f.add(Dress((c[0], c[1], G + 1.2), 1.6, 1.4, G + 5.0, G + 1.2, flare=0.2, folds=(0.22, 9), hem_amp=0.15, bead=0.25, seed=seed), k=0.2)  # kimono
    tc = np.array([c[0], c[1], G + 5.6])
    f.add(Ellipsoid(tc, (1.6, 1.3, 1.4)), k=0.5)  # squat body
    f.add(Torus(np.array([c[0], c[1], G + 4.8]), (0, 0, 1), 1.55, 0.35), k=0.2)  # obi
    for sx in (-1, 1):
        f.add(Tube([tc + np.array([sx * 0.7, -1.0, 0.9]), tc + np.array([-sx * 0.2, -1.25, -0.4])], [0.22, 0.22]), k=0.08)
    # bushy striped tail poking out from under the hem
    tb = np.array([c[0], c[1] + 1.4, G + 1.6])
    TL = spline([tb, tb + np.array([0.6, 1.4, -0.6]), tb + np.array([1.6, 2.2, -0.4]), tb + np.array([2.4, 2.4, 0.4])], 3)
    f.add(Tube(TL, [0.9 + 0.2 * math.sin(math.pi * i / (len(TL) - 1)) - 0.4 * (i / (len(TL) - 1)) ** 2 for i in range(len(TL))]), k=0.2)
    for i in (2, 4):
        d = _n(TL[i + 1] - TL[i - 1])
        f.add(Torus(TL[i], d, 1.0, 0.18), k=0.05)  # stripes
    # short arms in sleeves: right holds a lantern on a short pole, left raised to the hat brim
    sh_r = tc + np.array([-1.5, 0, 0.6])
    hd_r = sh_r + np.array([-1.0, -1.2, -0.6])
    f.add(Tube([sh_r, hd_r], [0.65, 0.45]), k=0.25)
    f.add(Ellipsoid((sh_r + hd_r) / 2 + np.array([0, 0.3, -0.6]), (0.6, 0.75, 0.85)), k=0.25)  # sleeve
    f.add(Sphere(hd_r, 0.42), k=0.1)
    lp = hd_r + np.array([-0.2, -0.2, 0.3])
    f.add(Tube([lp + np.array([0, 0, -0.3]), lp + np.array([-0.6, -0.4, 1.6])], [0.25 if rf(0.25) == 0.25 else 0.28] * 2), k=0.02)
    lc = lp + np.array([-0.6, -0.4, 0.2])
    f.add(Tube([lp + np.array([-0.6, -0.4, 1.6]), lc + np.array([0, 0, 0.9])], [0.22 if rf(0.22) == 0.22 else 0.25] * 2), k=0.02)
    f.add(Ellipsoid(lc, (0.7, 0.7, 0.85)), k=0.04)  # paper lantern
    for z in (-0.4, 0.4):
        f.add(Torus(lc + np.array([0, 0, z]), (0, 0, 1), 0.65, 0.12 if rf(0.12) == 0.12 else 0.15), k=0.01)
    sh_l = tc + np.array([1.5, 0, 0.6])
    hd_l = sh_l + np.array([0.6, -0.8, 1.5])
    f.add(Tube([sh_l, hd_l], [0.65, 0.45]), k=0.25)
    f.add(Sphere(hd_l, 0.42), k=0.1)
    # ---- the head, half badger, half blank face
    hc = tc + np.array([0, -0.3, 2.2])
    f.add(Tube([tc + np.array([0, 0, 1.0]), hc + np.array([0, 0.2, -0.6])], [0.6, 0.55]), k=0.3)
    f.add(Ellipsoid(hc, (1.2, 1.15, 1.2)), k=0.3)
    # badger half (its right, x < 0): snout, eye-mask stripe, small eye, ear
    f.add(Ellipsoid(hc + np.array([-0.45, -1.05, -0.25]), (0.5, 0.75, 0.45), rot_matrix(0, 0, -10)), k=0.2)  # snout
    f.add(Sphere(hc + np.array([-0.45, -1.75, -0.2]), 0.22), k=0.04)  # nose
    f.add(Tube([hc + np.array([-0.2, -0.9, 0.6]), hc + np.array([-0.55, -0.95, 0.2]), hc + np.array([-1.0, -0.6, -0.1])], [0.2, 0.22, 0.2]), k=0.05)  # mask stripe
    f.add(Sphere(hc + np.array([-0.55, -0.95, 0.25]), 0.18), k=0.02)  # eye
    f.add(Ellipsoid(hc + np.array([-1.0, 0.0, 0.6]), (0.3, 0.2, 0.35)), k=0.08)  # ear
    # blank half (its left, x > 0): smooth, egg-like, featureless
    f.add(Ellipsoid(hc + np.array([0.45, -0.75, 0.0]), (0.75, 0.55, 1.0)), k=0.35)
    # wide straw hat, its left paw at the brim
    hz = hc + np.array([0, 0.1, 0.95])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - hz[0]) ** 2 + (Y - hz[1]) ** 2) - (2.4 - 2.1 * np.clip((Z - hz[2]) / 0.9, 0, 1)), np.maximum(hz[2] - Z, Z - (hz[2] + 0.9))) * 0.8,
               hz - np.array([2.6, 2.6, 0.2]), hz + np.array([2.6, 2.6, 1.0])), k=0.05)  # wide conical straw hat
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - hz[0]) ** 2 + (Y - hz[1]) ** 2) - 2.4, np.maximum(hz[2] - 0.45 - Z, Z - hz[2] - 0.05)), hz - np.array([2.6, 2.6, 0.6]), hz + np.array([2.6, 2.6, 0.2])), k=0.1)  # thick brim
    HEAD_TOP = float(hc[2] + 1.8 - H)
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
    """Top of its straw hat above the base top."""
    return HEAD_TOP
