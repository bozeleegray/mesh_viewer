"""Yatagarasu, Medium, 25 mm base: the three-legged crow of Japanese myth, the sun's messenger sent by the
gods to guide the first emperor through the mountains of Kumano. It perches on a crag, three legs gripping
the rock, wings half-raised, beak open in a cry, against a great sun disc with rays, a sacred rope with paper
streamers tied round the crag below.

Built directly as one signed-distance field in the 25 mm frame: a rocky crag; a crow with a deep breast,
layered feathers on the body (rows of overlapping scale-like feather tips), wings half-raised with primary
feathers fanned as separate blades, a fanned tail, a heavy beak with an open gape, a bright eye, and three
scaly legs with taloned feet on the rock; a sun disc with a rim and alternating rays behind it; a twisted
shimenawa rope with zigzag paper streamers.

Base (rocky): a mountain crag.

Myth creature (no SRD statistics).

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

META = {"name": "Yatagarasu", "diam": 25.0, "size": "M", "height": 20.0, "color": (40, 40, 50)}
TAGS = {"category": "monster", "race": "yatagarasu", "creature_type": "celestial", "role": "guide",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["three legs", "crow", "sun disc", "sacred rope"],
        "pose": "perched on a crag crying out, wings half-raised before the sun"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=1313):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.5), config.vox(0.075))
    nz = Noise3(0.9, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    rock = lambda X, Y, Z: 0.3 * nz(X, Y, Z * 0.7)
    # ---- the crag
    f.add(Displace(Cone(np.array([0, 0.8, G - 0.5]), np.array([0.3, 0.6, G + 6.0]), 5.5, 2.6), rock, 0.35), k=0.8)
    f.add(Displace(Ellipsoid(np.array([-4.5, 2.5, G + 1.0]), (3.0, 2.5, 2.0)), rock, 0.35), k=0.8)
    f.add(Displace(Ellipsoid(np.array([4.0, -2.0, G + 0.8]), (2.4, 2.0, 1.6)), rock, 0.35), k=0.8)
    CT = G + 7.4  # crag top
    # sacred rope with paper streamers round the crag
    rope = [np.array([4.3 * math.cos(t), 0.8 + 3.8 * math.sin(t), G + 3.2 + 0.25 * math.sin(2 * t)]) for t in np.linspace(0, 2 * math.pi, 37)]
    f.add(Tube(rope, [0.42] * 37), k=0.1)
    for i in range(0, 36, 3):  # twist marks
        d = _n(rope[i + 1] - rope[i])
        f.add(Torus(rope[i], d, 0.42, 0.13), k=0.03)
    for t in (-1.9, -1.2, -0.5):  # zigzag paper streamers on the front
        p = np.array([4.5 * math.cos(t), 0.8 + 4.0 * math.sin(t), G + 3.0])
        out = _n(np.array([math.cos(t), math.sin(t), 0]))
        tan = np.array([-out[1], out[0], 0])
        z = p.copy()
        for k_ in range(3):
            a, b = z, z + np.array([0, 0, -0.75]) + tan * (0.4 if k_ % 2 == 0 else -0.4)
            f.add(Box((a + b) / 2 + out * 0.15, np.array([0.38, 0.3, 0.42]), 0.05, np.column_stack([tan, out, np.array([0, 0, 1.0])])), k=0.05)
            z = b
    # ---- the sun disc behind
    sc = np.array([0, 5.0, CT + 7.0])
    f.add(_FlatEllipse(sc, np.array([1.0, 0, 0]), np.array([0, 0, 1.0]), np.array([0, 1.0, 0]), 5.2, 5.2, 0.45), k=0.2)
    f.add(Torus(sc + np.array([0, -0.35, 0]), (0, 1.0, 0), 5.0, 0.35), k=0.08)  # rim
    for j in range(16):  # rays
        a = j * 2 * math.pi / 16
        d = np.array([math.cos(a), 0, math.sin(a)])
        L = 2.0 if j % 2 == 0 else 1.2
        if (sc + d * (5.2 + L))[2] > G + 21.0:
            L = max(0.5, G + 21.0 - (sc + d * 5.2)[2])
        f.add(Cone(sc + d * 5.0, sc + d * (5.2 + L), 0.5, rf(0.3)), k=0.08)
    f.add(Cone(np.array([0, 4.8, CT - 2.0]), sc - np.array([0, 0, 4.8]), 0.8, 0.8), k=0.3)  # post from the crag
    HEAD_TOP = float(min(G + 21.0, sc[2] + 7.2) - H)
    # ---- the crow
    feather = lambda X, Y, Z: 0.04 * nz(X * 4, Y * 4, Z * 4)
    bc = np.array([0, 0.3, CT + 3.2])
    Rb = rot_matrix(-25, 0, 0)
    f.add(Displace(Ellipsoid(bc, (1.9, 2.6, 2.0), Rb), feather, 0.05), k=0.5)  # body
    f.add(Displace(Ellipsoid(bc + np.array([0, -1.2, 0.9]), (1.7, 1.4, 1.7)), feather, 0.05), k=0.6)  # deep breast
    for row in range(5):  # layered breast feathers
        z = bc[2] + 1.4 - 0.6 * row
        for i in range(-3, 4):
            a = (i + 0.5 * (row % 2)) * 0.35
            p = bc + np.array([1.6 * math.sin(a), -1.2 - 1.3 * math.cos(a), z - bc[2] + 0.9])
            f.add(Ellipsoid(p, (0.42, 0.18, 0.32), rot_matrix(-30, 0, math.degrees(a))), k=0.06)
    hc = bc + np.array([0, -1.6, 3.0])
    f.add(Cone(bc + np.array([0, -0.9, 1.6]), hc + np.array([0, 0.4, -0.5]), 1.2, 0.95), k=0.5)  # neck
    f.add(Ellipsoid(hc, (1.1, 1.25, 1.05)), k=0.3)  # head
    f.add(Cone(hc + np.array([0, -0.9, 0.15]), hc + np.array([0, -2.8, -0.15]), 0.55, rf(0.24)), k=0.15)  # upper beak
    f.add(Cone(hc + np.array([0, -0.9, -0.35]), hc + np.array([0, -2.3, -0.95]), 0.4, rf(0.22)), k=0.12)  # lower beak, open in a cry
    f.add(Ellipsoid(hc + np.array([0, -0.9, 0.35]), (0.5, 0.3, 0.2)), k=0.1)  # nasal bristles
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.85, -0.45, 0.3])
        f.add(Sphere(e, 0.3), k=0.03)
        f.sub(Sphere(e + np.array([sx * 0.2, -0.05, 0]), 0.17), k=0.02)
    HEAD_TOP = float(max(HEAD_TOP + H, hc[2] + 1.1) - H)
    for sx in (-1, 1):  # wings half-raised, primaries fanned
        sh = bc + np.array([sx * 1.6, -0.3, 1.2])
        wr = sh + np.array([sx * 3.0, 1.2, 2.8])
        f.add(Tube([sh, sh + np.array([sx * 1.6, 0.2, 1.8]), wr], [0.9, 0.75, 0.6]), k=0.4)  # wing arm
        f.add(_FlatEllipse((sh + wr) / 2 + np.array([0, 0.6, -0.7]), _n(wr - sh), np.array([0, 0.3, -1.0]), _n(np.cross(_n(wr - sh), np.array([0, 0.3, -1.0]))) * sx,
                           2.4, 1.8, 0.35), k=0.25)  # covert panel
        for j in range(6):  # primary and secondary feathers as blades
            a = math.radians(-20 + 22 * j)
            d = _n(np.array([sx * math.cos(a) * 0.9, 0.35, -math.sin(a) - 0.2]))
            root = wr + np.array([0, 0.2, 0]) - _n(wr - sh) * 0.5 * j
            L = 3.6 - 0.35 * j
            side = _n(np.cross(d, np.array([0, 1.0, 0])))
            f.add(_FlatEllipse(root + d * L * 0.5, d, side, _n(np.cross(d, side)), L * 0.5, 0.45, 0.3), k=0.08)
    for j in range(7):  # fanned tail
        a = math.radians(-36 + 12 * j)
        d = np.array([math.sin(a), math.cos(a), -0.5])
        root = bc + np.array([0, 2.2, -1.0])
        f.add(_FlatEllipse(root + _n(d) * 1.5, _n(d), np.array([math.cos(a), -math.sin(a), 0]), np.array([0, 0.45, 0.9]), 1.7, 0.42, 0.3), k=0.1)
    # three scaly legs with taloned feet on the rock
    for k_, (lx, ly) in enumerate(((-0.9, -0.4), (0.9, -0.4), (0.0, 0.9))):
        hip = bc + np.array([lx * 0.8, ly * 0.6, -1.6])
        ft = np.array([lx * 1.1, 0.3 + ly * 1.0, CT + 0.05])
        f.add(Tube([hip, ft + np.array([0, 0, 0.3])], [0.42, 0.3]), k=0.2)
        for z in np.linspace(0.3, 0.9, 3):
            p = hip + (ft - hip) * z
            f.add(Torus(p, _n(ft - hip), 0.32, 0.1 if rf(0.1) == 0.1 else 0.15), k=0.02)
        for j, a in enumerate((-35, 0, 35, 180)):  # three toes forward, one back
            r = math.radians(a + (180 if ly > 0 and j < 3 else 0))
            d = np.array([math.sin(r), -math.cos(r), 0])
            tip = ft + d * 1.1 + np.array([0, 0, -0.25])
            f.add(Tube([ft, ft + d * 0.7, tip], [0.26, 0.24, rf(0.18)]), k=0.05)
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
    """Top of the sun disc's rays above the base top."""
    return HEAD_TOP
