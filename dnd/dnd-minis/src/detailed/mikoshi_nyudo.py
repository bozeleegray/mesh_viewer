"""Mikoshi-nyudo, Medium, 25 mm base: the looking-over monk of Japanese folklore, a shaven-headed priest
who appears at night by walls and fences; the more one looks up at him, the taller he grows, his neck
stretching up to peer down over the top of whatever the traveller hides behind. He stands behind a bamboo
fence, his robe and short body ordinary, but his neck rises in a long, sinuous S high over the fence, his big
bald head hanging down over the top to leer at the viewer with a wide grin and bulging eyes.

Built directly as one signed-distance field in the 25 mm frame: a bamboo fence (posts, horizontal rails,
vertical culms with nodes, bindings); the monk behind it (robe with a kesa, sleeves, hands gripping the top
rail), a long sinuous neck with throat folds rising from his collar and arching over, a big bald head
(heavy brow, bulging eyes, broad nose, wide grin with teeth, long earlobes) hanging down on the near side.

Base (earth): a lane beside the fence.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Mikoshi-nyudo", "diam": 25.0, "size": "M", "height": 21.0, "color": (140, 120, 100)}
TAGS = {"category": "monster", "race": "mikoshi-nyudo", "creature_type": "fey", "role": "omen",
        "weapons": [], "gear": ["kesa"], "armor": "none",
        "features": ["stretching neck", "bald monk", "leering grin", "peers over fences"],
        "pose": "behind a bamboo fence, neck arching over to leer down"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6262):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 22.5), config.vox(0.075))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- bamboo fence across the base
    fy = 0.0
    FH = 9.0
    for x in (-9.0, 0.0, 9.0):
        f.add(Cone(np.array([x, fy, G - 0.4]), np.array([x, fy, G + FH + 0.6]), 0.65, 0.6), k=0.1)  # posts
    for z in (G + 2.5, G + 6.0, G + FH - 0.3):
        f.add(Cone(np.array([-10.5, fy - 0.7, z]), np.array([10.5, fy - 0.7, z]), 0.35, 0.35), k=0.08)  # rails
    for x in np.arange(-10.0, 10.5, 0.85):  # vertical culms
        h = FH - 0.3 * ((x * 7) % 3)
        f.add(Cone(np.array([x, fy, G - 0.4]), np.array([x, fy, G + h]), 0.36, 0.34), k=0.04)
        for z in np.arange(G + 1.5, G + h - 0.3, 2.2):
            f.add(Torus(np.array([x, fy, z + 0.5 * ((x * 3) % 1)]), (0, 0, 1.0), 0.36, 0.1 if rf(0.1) == 0.1 else 0.13), k=0.02)  # nodes
    for x in (-9.0, 0.0, 9.0):
        for z in (G + 2.5, G + 6.0, G + FH - 0.3):
            f.add(Torus(np.array([x, fy - 0.4, z]), (1.0, 0, 0.3), 0.55, 0.15), k=0.03)  # bindings
    # ---- the monk behind the fence
    mx, my = 1.5, 3.4
    f.add(Dress((mx, my), 2.2, 1.8, G + 8.0, G + 0.0, flare=0.12, folds=(0.2, 12), hem_amp=0.12, bead=0.3, seed=seed), k=0.2)
    ch = np.array([mx, my, G + 9.2])
    f.add(Ellipsoid(ch, (2.3, 1.7, 1.9)), k=0.6)
    f.add(Tube([ch + np.array([1.8, -1.0, 1.0]), ch + np.array([-1.2, -1.5, -1.6])], [0.45, 0.45]), k=0.15)  # kesa strap
    for sx in (-1, 1):  # arms forward, hands gripping the top rail
        sh = ch + np.array([sx * 2.1, 0, 0.6])
        hd = np.array([mx + sx * 2.0, fy - 0.3, G + FH - 0.1])
        f.add(Tube([sh, sh + np.array([sx * 0.4, -1.4, -0.5]), hd], [0.8, 0.65, 0.48]), k=0.3)
        f.add(Ellipsoid(sh + np.array([sx * 0.4, -0.9, -1.3]), (0.7, 0.9, 1.2)), k=0.3)  # sleeve
        f.add(Ellipsoid(hd + np.array([0, -0.2, 0.25]), (0.55, 0.5, 0.45)), k=0.15)
        for j in range(4):
            f.add(Cone(hd + np.array([-0.3 + 0.2 * j, -0.4, 0.3]), hd + np.array([-0.3 + 0.2 * j, -0.75, -0.25]), rf(0.2), rf(0.18)), k=0.04)  # fingers over the rail
    # ---- the long sinuous neck rising and arching over the fence
    nk = spline([ch + np.array([0, -0.3, 1.4]), ch + np.array([0.6, 0.4, 5.0]), ch + np.array([-0.8, -0.6, 9.0]),
                 np.array([0.0, fy - 1.2, G + 19.0]), np.array([-0.6, fy - 3.4, G + 17.2])], 5)
    nn = len(nk)
    f.add(Tube(nk, [0.95 - 0.15 * i / (nn - 1) for i in range(nn)]), k=0.3)
    for i in range(2, nn - 2, 3):  # throat folds
        f.add(Torus(nk[i], _n(nk[i + 1] - nk[i - 1]), 0.88, 0.15), k=0.05)
    # big bald head hanging down over the near side
    hc = nk[-1] + np.array([0, -1.0, -1.4])
    Rh = rot_matrix(25, 0, 0)
    f.add(Ellipsoid(hc, (1.9, 1.8, 2.1), Rh), k=0.3)
    fy_ = hc[1] - 1.7
    f.add(Ellipsoid(np.array([hc[0], fy_ + 0.35, hc[2] + 0.75]), (1.7, 0.5, 0.45)), k=0.25)  # heavy brow
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.75, fy_ + 0.3, hc[2] + 0.2])
        f.add(Sphere(e, 0.48), k=0.05)  # bulging eye
        f.sub(Sphere(e + np.array([0, -0.43, -0.1]), 0.22), k=0.02)
        f.add(Ellipsoid(hc + np.array([sx * 1.9, 0.3, -0.5]), (0.35, 0.6, 1.2)), k=0.2)  # long earlobe
    f.add(Cone(np.array([hc[0], fy_ + 0.2, hc[2] - 0.1]), np.array([hc[0], fy_ - 0.35, hc[2] - 0.7]), 0.35, 0.55), k=0.2)  # broad nose
    mc = np.array([hc[0], fy_ + 0.35, hc[2] - 1.2])
    grin = [mc + np.array([x, 0.08 * abs(x), 0.3 * (x / 1.2) ** 2]) for x in (-1.2, -0.6, 0.0, 0.6, 1.2)]
    f.sub(Tube(grin, [0.2, 0.34, 0.38, 0.34, 0.2]), k=0.05)  # wide grin
    for x in (-0.6, -0.2, 0.2, 0.6):
        f.add(Box(mc + np.array([x, 0.15, 0.12 + 0.3 * (x / 1.2) ** 2]), np.array([0.17, 0.25, 0.27]), 0.05), k=0.02)  # teeth
    HEAD_TOP = float(max(p[2] for p in nk) + 0.95 - H)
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
    """Top of the arching neck above the base top."""
    return HEAD_TOP
