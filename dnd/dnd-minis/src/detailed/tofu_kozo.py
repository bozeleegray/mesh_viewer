"""Tofu-kozo, Small, 25 mm base: the tofu boy of Japanese folklore, a small child under an enormous straw
hat who appears on rainy nights carrying a tray with a block of tofu stamped with a maple leaf, and trots
along behind travellers offering it; he is harmless, though in some tellings the tofu grows mould on
whoever eats it. He stands on a wet stone path in a short kimono and geta, holding his tray out in both
hands, the big hat tipped back to show a round, shy face.

Built directly as one signed-distance field in the 25 mm frame: geta and bare feet, a short kimono with a
sash, arms forward holding a lacquered tray with a block of tofu (a maple-leaf stamp pressed into its top),
a round child's head with a shy smile and big eyes, a wide conical straw hat with plaited rings and a chin
cord; puddles and a dropped umbrella on the path.

Base (flagstone): a wet stone path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Tofu-kozo", "diam": 25.0, "size": "S", "height": 15.0, "color": (200, 160, 120)}
TAGS = {"category": "monster", "race": "tofu-kozo", "creature_type": "fey", "role": "harmless follower",
        "weapons": [], "gear": ["straw hat", "tofu tray", "geta"], "armor": "none",
        "features": ["child", "huge straw hat", "tofu with a maple-leaf stamp"],
        "pose": "standing on a wet path, offering a tray of tofu"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8181):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    G = H + 0.15
    # ---- geta and bare feet
    for sx in (-1, 1):
        gc = np.array([sx * 1.1, 0.3, G])
        f.add(Box(gc + np.array([0, 0, 1.0]), np.array([0.7, 1.5, 0.3]), 0.1), k=0.05)
        for ty in (-0.9, 0.8):
            f.add(Box(gc + np.array([0, ty, 0.42]), np.array([0.65, 0.3, 0.42]), 0.08), k=0.04)
        ft = gc + np.array([0, -0.15, 1.5])
        f.add(Ellipsoid(ft, (0.48, 1.0, 0.3)), k=0.15)
        f.add(Tube(spline([ft + np.array([-0.45, 0.2, -0.15]), ft + np.array([0, -0.5, 0.25]), ft + np.array([0.45, 0.2, -0.15])], 3), [rf(0.24)] * 7), k=0.05)  # thong
        f.add(Cone(ft + np.array([0, 0.2, 0.1]), np.array([sx * 1.0, 0.1, G + 3.6]), 0.42, 0.5), k=0.25)  # shin
    # ---- short kimono with a sash
    f.add(Dress((0.0, 0.1), 1.75, 1.45, G + 7.2, G + 3.0, flare=0.12, folds=(0.16, 12), hem_amp=0.1, bead=0.32, seed=seed), k=0.2)
    f.add(Ellipsoid(np.array([0, 0.1, G + 7.8]), (1.8, 1.4, 1.6)), k=0.6)
    f.add(Torus(np.array([0, 0.1, G + 6.6]), (0, 0, 1.0), 1.8, 0.3), k=0.06)  # sash
    f.add(Ellipsoid(np.array([0.9, -1.3, G + 6.6]), (0.4, 0.2, 0.35)), k=0.06)  # sash knot
    for sx in (-1, 1):
        f.add(Tube([np.array([sx * 0.85, -0.6, G + 9.1]), np.array([-sx * 0.35, -1.35, G + 6.9])], [0.26, 0.26]), k=0.1)  # collar
    # ---- arms forward holding the tray
    tc = np.array([0, -3.3, G + 7.2])
    for sx in (-1, 1):
        sh = np.array([sx * 1.7, 0.1, G + 8.6])
        el = np.array([sx * 2.0, -1.4, G + 7.2])
        hd = tc + np.array([sx * 1.65, 0.2, -0.25])
        f.add(Tube([sh, el, hd], [0.68, 0.6, 0.48]), k=0.3)
        f.add(Ellipsoid(el + np.array([0, 0.3, -0.6]), (0.55, 0.8, 0.9)), k=0.25)  # sleeve
        f.add(Ellipsoid(hd, (0.4, 0.45, 0.35)), k=0.12)
    f.add(Box(tc, np.array([1.9, 1.5, 0.22]), 0.12), k=0.05)  # lacquered tray
    f.add(Box(tc + np.array([0, 0, 0.3]), np.array([1.9, 1.5, 0.12]), 0.06), k=0.0)
    tf = tc + np.array([0, 0, 1.0])
    f.add(Box(tf, np.array([1.1, 0.85, 0.75]), 0.15), k=0.05)  # block of tofu
    leaf_c = tf + np.array([0, 0, 0.76])
    for lobe in range(5):  # maple-leaf stamp pressed into the top
        a = math.radians(90 + (lobe - 2) * 40)
        u = np.array([math.cos(a), math.sin(a), 0])
        f.sub(_FlatEllipse(leaf_c + u * 0.32, u, np.array([-u[1], u[0], 0]), np.array([0, 0, 1.0]), 0.36, 0.13, 0.1), k=0.02)
    # ---- round child's head, shy smile
    hc = np.array([0, -0.2, G + 11.1])
    f.add(Cone(np.array([0, 0.1, G + 9.0]), hc + np.array([0, 0.2, -1.2]), 0.6, 0.6), k=0.3)
    f.add(Ellipsoid(hc, (1.75, 1.65, 1.75)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.4, -0.9]), (1.35, 1.2, 0.9)), k=0.5)  # round cheeks
    fy = hc[1] - 1.85
    for sx in (-1, 1):
        e = np.array([sx * 0.6, fy + 0.2, hc[2] + 0.1])
        f.sub(Ellipsoid(e, (0.36, 0.25, 0.38)), k=0.06)
        f.add(Sphere(e + np.array([0, 0.02, 0]), 0.33), k=0.02)  # big eye
        f.sub(Sphere(e + np.array([0, -0.3, 0.02]), 0.17), k=0.02)  # pupil
        f.add(Ellipsoid(np.array([sx * 0.95, fy + 0.4, hc[2] - 0.55]), (0.35, 0.15, 0.22)), k=0.08)  # rosy cheek
        f.add(Ellipsoid(hc + np.array([sx * 1.7, 0.1, -0.1]), (0.3, 0.45, 0.55)), k=0.15)  # ear
    f.add(Sphere(np.array([0, fy + 0.05, hc[2] - 0.35]), 0.3), k=0.08)  # button nose
    smile = [np.array([x, fy + 0.35, hc[2] - 0.9 + 0.18 * (x / 0.5) ** 2]) for x in (-0.5, -0.25, 0.0, 0.25, 0.5)]
    f.sub(Tube(smile, [0.1, 0.12, 0.13, 0.12, 0.1]), k=0.03)  # shy smile
    # ---- enormous straw hat tipped back
    hn = _n(np.array([0, 0.35, 1.0]))
    kc = hc + np.array([0, 0.5, 1.35])
    ku = np.array([1.0, 0, 0])
    kv = _n(np.cross(hn, ku))
    f.add(_FlatEllipse(kc, ku, kv, hn, 5.4, 5.4, 0.38), k=0.15)  # broad brim
    f.add(Cone(kc, kc + hn * 2.6, 3.2, 0.4), k=0.4)  # conical crown
    for r in (1.4, 2.4, 3.4, 4.4):
        f.add(Torus(kc + hn * 0.36, hn, r, 0.13), k=0.03)  # plaited rings
    for sx in (-1, 1):
        f.add(Tube(spline([kc + ku * sx * 1.6 - hn * 0.2, hc + np.array([sx * 1.3, -0.8, -1.2]), hc + np.array([0, -1.2, -1.9])], 3), [rf(0.22)] * 7), k=0.05)  # chin cord
    HEAD_TOP = float((kc + hn * 2.6)[2] + 0.4 - H)
    # ---- puddles and a dropped paper umbrella
    for (x, y, a) in ((-5.6, -4.6, 1.8), (5.2, -5.4, 1.4), (6.2, 4.2, 1.2)):
        f.add(Ellipsoid(np.array([x, y, G - 0.3]), (a, a * 0.7, 0.42)), k=0.3)  # still puddle surface
    uc = np.array([-5.2, 3.6, G + 1.0])
    ua = _n(np.array([1.0, -0.4, 0.3]))
    f.add(Cone(uc, uc + ua * 2.4, 1.8, 0.3), k=0.1)  # closed canopy lying on its side
    f.add(Cone(uc - ua * 3.0, uc + ua * 2.8, 0.26, 0.26), k=0.05)  # shaft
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
    """Top of the straw hat's crown above the base top."""
    return HEAD_TOP
