"""Dorotabo, Medium, 25 mm base: the muddy-field man of Japanese folklore (Toriyama Sekien), the ghost of an old
farmer whose carefully tended rice fields were sold off by his idle son; at night a one-eyed, three-fingered figure of
dripping mud rises from the paddy, wailing "Give me back my field!" It rises waist-deep from the mud of a flooded
paddy, its body sagging and dripping, its single eye glaring, its three-fingered hands reaching out, rice stalks
and a broken scarecrow around it.

Built directly as one signed-distance field in the 25 mm frame: a flooded paddy (mud surface with ripples) between
earth dykes; the dorotabo: a lumpy, sagging torso of mud rising from a spreading mud mound, drips and runnels down
its body, long arms reaching forward with three long fingers each, a lumpy head with one large eye, a sagging,
wailing mouth; rice stalks in clumps, a broken scarecrow with a straw hat on a pole.

Base (earth): a flooded rice paddy.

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

META = {"name": "Dorotabo", "diam": 25.0, "size": "M", "height": 15.0, "color": (90, 75, 55)}
TAGS = {"category": "monster", "race": "dorotabo", "creature_type": "undead", "role": "mud ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["made of mud", "one eye", "three fingers", "rice paddy"],
        "pose": "rising waist-deep from the mud, arms reaching"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=9191):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- mud surface with ripples, earth dykes at the back
    M = G + 0.6
    f.add(Displace(Box(np.array([0, 0, G]), (12.5, 12.5, 0.6), 0.1), lambda X, Y, Z: 0.08 * nz(X * 1.5, Y * 1.5, Z), 0.1), k=0.05)
    f.add(Displace(Box(np.array([0, 9.0, G + 0.8]), (12.5, 2.0, 1.0), 0.6), lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.15), k=0.2)  # dyke
    for r in (4.2, 5.4):
        f.add(Torus(np.array([0, 0.5, M]), (0, 0, 1), r, 0.3), k=0.05)  # ripples
    # rice stalk clumps
    for (x, y) in ((-7.0, -3.0), (-6.5, 2.5), (6.8, -2.5), (6.0, 3.5), (-3.5, -7.5), (3.5, -7.5)):
        b = np.array([x, y, M - 0.2])
        for j in range(5):
            a = j * 2 * math.pi / 5
            f.add(Cone(b, b + np.array([0.5 * math.cos(a), 0.5 * math.sin(a), 2.0 + 0.4 * (j % 2)]), 0.3, rf(0.2)), k=0.04)
    # broken scarecrow
    sc = np.array([-6.0, 7.5, G + 1.6])
    f.add(Tube([sc, sc + np.array([0.8, 0, 6.0])], [0.35, 0.3]), k=0.04)  # leaning pole
    f.add(Tube([sc + np.array([-1.4, 0, 4.0]), sc + np.array([2.6, 0, 5.0])], [0.3, 0.3]), k=0.03)  # crossbar
    f.add(Cone(sc + np.array([0.8, 0, 6.0]), sc + np.array([0.9, 0, 6.8]), 1.6, 0.3), k=0.05)  # straw hat
    for j in range(5):
        f.add(Cone(sc + np.array([-1.2 + 0.9 * j, 0, 4.3]), sc + np.array([-1.3 + 0.9 * j, 0.2, 3.2]), 0.35, rf(0.22)), k=0.05)  # straw coat fringe
    # ---- the dorotabo rising from a spreading mud mound
    c = np.array([0.0, 0.5])
    f.add(Displace(Ellipsoid(np.array([c[0], c[1], M]), (3.4, 3.0, 1.2)), lambda X, Y, Z: 0.2 * nz(X * 2, Y * 2, Z * 2), 0.25), k=0.6)  # mound
    sp = spline([np.array([c[0], c[1], M + 0.5]), np.array([c[0], c[1] - 0.3, M + 3.5]), np.array([c[0], c[1] - 0.8, M + 6.5])], 3)
    f.add(Displace(Tube(sp, [2.4, 2.2, 2.0, 1.9, 1.8, 1.7, 1.6]), lambda X, Y, Z: 0.25 * nz(X * 1.8, Y * 1.8, Z * 1.8), 0.3), k=0.6)  # sagging torso
    for (a, z0, L) in ((-60, 6.0, 3.0), (-20, 5.5, 2.6), (30, 6.2, 3.4), (70, 5.0, 2.2), (150, 5.8, 3.0), (-140, 5.0, 2.4)):  # drips and runnels
        r = math.radians(a)
        d = np.array([math.sin(r), -math.cos(r), 0])
        p = np.array([c[0], c[1], M]) + d * 1.9 + np.array([0, 0, z0])
        f.add(Tube([p, p + d * 0.3 + np.array([0, 0, -L])], [0.38, 0.45]), k=0.2)
        f.add(Sphere(p + d * 0.3 + np.array([0, 0, -L - 0.2]), 0.5), k=0.15)
    # long arms reaching forward with three long fingers
    sh0 = sp[-1]
    for sx in (-1, 1):
        sh = sh0 + np.array([sx * 1.8, 0, -0.4])
        el = sh + np.array([sx * 1.0, -2.0, -0.2])
        hd = el + np.array([-sx * 0.2, -2.2, 0.4])
        f.add(Displace(Tube([sh, el, hd], [0.9, 0.7, 0.6]), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.35)
        f.add(Sphere(hd, 0.6), k=0.15)
        for k_ in range(3):
            a = math.radians(-25 + 25 * k_)
            d = _n(np.array([sx * math.sin(a) * 0.8 + 0.1 * sx, -1.0, -0.2]))
            F = spline([hd, hd + d * 0.9, hd + d * 1.5 + np.array([0, 0, -0.5])], 2)
            f.add(Tube(F, [0.34, 0.32, 0.3, 0.3, rf(0.25)]), k=0.05)
        f.add(Sphere(hd + np.array([0, -0.2, -0.7]), 0.35), k=0.1)  # drip off the hand
    # lumpy head with one large eye and a sagging wailing mouth
    hc = sh0 + np.array([0, -0.5, 2.0])
    f.add(Displace(Ellipsoid(hc, (1.5, 1.4, 1.6)), lambda X, Y, Z: 0.15 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.2), k=0.5)
    e = hc + np.array([0, -1.25, 0.35])
    f.sub(Sphere(e, 0.65), k=0.06)
    f.add(Sphere(e + np.array([0, 0.1, 0]), 0.55), k=0.03)  # single large eye
    f.sub(Sphere(e + np.array([0, -0.45, 0]), 0.22), k=0.02)
    mo = hc + np.array([0, -1.15, -0.75])
    f.sub(Ellipsoid(mo, (0.55, 0.5, 0.6)), k=0.06)  # sagging wailing mouth
    f.add(Tube([mo + np.array([-0.4, -0.3, -0.5]), mo + np.array([-0.45, -0.35, -1.4])], [0.3, 0.38]), k=0.1)  # mud dripping from the mouth
    HEAD_TOP = float(max(hc[2] + 1.7, sc[2] + 6.8) - H)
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
    """Top of the dorotabo's head or the scarecrow hat above the base top."""
    return HEAD_TOP
