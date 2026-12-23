"""Fujin, Medium, 25 mm base: the wind god of Japanese myth, a wild, demon-like green deity who carries the winds in a
great bag slung over his shoulders and lets them loose across the world, the partner of the thunder god Raijin. He
strides on a billowing cloud, grinning fiercely, both fists gripping the mouth of his huge, swelling wind bag which
arcs over his head like a hood, its loose end streaming, his scarf and loincloth whipping in the gale.

Built directly as one signed-distance field in the 25 mm frame: a billowing cloud of puffs rising from the ground;
a muscular, crouching-striding demon body with a tiger-skin loincloth, a flying scarf; arms raised gripping the
wind bag, a huge billowing sack arcing behind and over him with folds and a cinched mouth streaming a gust; a head
with wild hair, two small horns, bulging eyes, a broad nose and a fanged grin.

Base (rocky): a stormy peak.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Fujin", "diam": 25.0, "size": "M", "height": 20.0, "color": (90, 140, 100)}
TAGS = {"category": "monster", "race": "fujin", "creature_type": "celestial", "role": "wind god",
        "weapons": [], "gear": ["wind bag"], "armor": "none",
        "features": ["wind bag", "demon-like god", "cloud", "flying scarf"],
        "pose": "striding on a cloud, wind bag billowing overhead"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=9999):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- billowing cloud of puffs rising from the ground
    cc = np.array([0.0, 0.5, G + 2.0])
    f.add(Displace(Ellipsoid(np.array([0.0, 0.5, G + 0.8]), (7.4, 6.4, 2.6)), lambda X, Y, Z: 0.15 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.2), k=0.5)  # cloud mass
    for j in range(16):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.5, 6.5)
        p = cc + np.array([r * math.cos(a), r * math.sin(a) * 0.8, rng.uniform(-1.5, 1.5)])
        f.add(Displace(Sphere(p, rng.uniform(1.6, 2.4)), lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.15), k=0.7)
    for j in range(4):  # curling cloud wisps
        a = j * math.pi / 2 + 0.4
        b = cc + np.array([6.5 * math.cos(a), 5.0 * math.sin(a), 0.5])
        f.add(Tube(spline([b, b + np.array([1.0 * math.cos(a), 1.0 * math.sin(a), 1.2]), b + np.array([0.3 * math.cos(a), 0.3 * math.sin(a), 2.2])], 2), [0.8, 0.7, 0.6, 0.5, 0.45]), k=0.3)
    C = G + 3.6
    # ---- muscular striding body
    hip = np.array([0.0, 0.5, C + 3.6])
    for (sx, dy, bend) in ((-1, -1.6, 0.8), (1, 1.4, -0.3)):
        ft = np.array([sx * 1.6, 0.5 + dy, C + 0.4])
        kn = (hip + ft) / 2 + np.array([sx * 0.8, -0.6 if dy < 0 else 0.4, bend])
        f.add(Tube([hip + np.array([sx * 0.8, 0, 0]), kn, ft + np.array([0, 0, 0.5])], [1.0, 0.8, 0.6]), k=0.3)
        f.add(Sphere(kn, 0.75), k=0.15)
        f.add(Ellipsoid(ft + np.array([0, -0.5, 0.2]), (0.6, 1.1, 0.4)), k=0.15)
    f.add(Ellipsoid(hip + np.array([0, 0, 0.3]), (1.6, 1.2, 1.0)), k=0.4)
    for j in range(8):  # tiger-skin loincloth with stripes
        a = j * 2 * math.pi / 8
        p = hip + np.array([1.5 * math.cos(a), 1.15 * math.sin(a), -0.1])
        f.add(Cone(p, p + np.array([0.4 * math.cos(a), 0.3 * math.sin(a) + 0.3, -1.4]), 0.45, rf(0.3)), k=0.12)
    tc = hip + np.array([0, -0.2, 2.6])
    f.add(Ellipsoid(tc, (2.0, 1.5, 2.0)), k=0.6)
    for sx in (-1, 1):
        f.add(Ellipsoid(tc + np.array([sx * 0.8, -1.25, 0.6]), (0.8, 0.4, 0.6)), k=0.25)  # pecs
    for z in (-0.3, -0.9):
        f.add(Ellipsoid(tc + np.array([0, -1.4, z]), (0.9, 0.3, 0.28)), k=0.2)  # abs
    # flying scarf streaming behind
    S = spline([tc + np.array([-1.0, 0.6, 1.4]), tc + np.array([-2.5, 2.0, 0.8]), tc + np.array([-3.6, 4.0, 1.6]), tc + np.array([-4.4, 5.6, 0.6])], 2)
    f.add(Tube(S, np.linspace(0.55, 0.45, len(S)).tolist()), k=0.15)
    # ---- arms raised gripping the mouth of the huge wind bag arcing overhead
    hc = tc + np.array([0, -0.6, 2.7])
    bag = spline([hc + np.array([-3.0, -0.4, 0.6]), hc + np.array([-3.4, 1.6, 3.6]), hc + np.array([0.0, 2.6, 5.2]), hc + np.array([3.4, 1.6, 3.6]),
                  hc + np.array([3.0, -0.4, 0.6])], 4)
    nbg = len(bag)
    f.add(Displace(Tube(bag, [1.1 + 1.5 * math.sin(math.pi * i / (nbg - 1)) for i in range(nbg)]), lambda X, Y, Z: 0.15 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.2), k=0.4)
    for i in range(3, nbg - 3, 3):  # bag folds
        d = _n(bag[i + 1] - bag[i - 1])
        r = 1.1 + 1.5 * math.sin(math.pi * i / (nbg - 1))
        f.add(Torus(bag[i], d, r * 0.95, 0.25), k=0.15)
    for sx in (-1, 1):
        sh = tc + np.array([sx * 2.0, -0.2, 1.4])
        hd = bag[0 if sx < 0 else -1] + np.array([0, -0.4, -0.4])
        el = (sh + hd) / 2 + np.array([sx * 1.0, -0.4, -0.6])
        f.add(Tube([sh, el, hd], [0.95, 0.75, 0.65]), k=0.35)
        f.add(Sphere(hd, 0.75), k=0.15)  # fists gripping the bag
        f.add(Torus(bag[0 if sx < 0 else -1], _n(bag[1] - bag[0]) if sx < 0 else _n(bag[-1] - bag[-2]), 1.0, 0.3), k=0.1)  # cinched mouth cord
    g0 = bag[-1]  # gust streaming from the loose mouth
    f.add(Tube(spline([g0, g0 + np.array([1.6, -0.8, -1.0]), g0 + np.array([2.6, -0.2, -2.6]), g0 + np.array([2.4, 1.0, -3.6])], 2), [0.8, 0.72, 0.65, 0.58, 0.52, 0.46, 0.4]), k=0.2)
    # ---- the head: wild hair, small horns, bulging eyes, fanged grin
    f.add(Tube([tc + np.array([0, -0.2, 1.6]), hc + np.array([0, 0.3, -0.8])], [0.8, 0.75]), k=0.4)
    f.add(Ellipsoid(hc, (1.3, 1.3, 1.4)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -1.05, 0.55]), (1.1, 0.4, 0.3)), k=0.15)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.5, -1.15, 0.2])
        f.add(Sphere(e, 0.34), k=0.03)
        f.sub(Sphere(e + np.array([0, -0.27, 0]), 0.15 if rf(0.15) == 0.15 else 0.17), k=0.02)
        f.add(Cone(hc + np.array([sx * 0.45, -0.3, 1.1]), hc + np.array([sx * 0.6, -0.2, 1.8]), 0.3, rf(0.15)), k=0.03)  # small horns
        f.add(Cone(hc + np.array([sx * 0.5, -1.15, -0.75]), hc + np.array([sx * 0.55, -1.2, -0.25]), 0.2 if rf(0.2) == 0.2 else 0.22, rf(0.12)), k=0.02)  # fangs
    f.add(Cone(hc + np.array([0, -1.2, 0.2]), hc + np.array([0, -1.6, -0.25]), 0.35, 0.45), k=0.12)
    f.sub(Ellipsoid(hc + np.array([0, -1.1, -0.6]), (0.75, 0.3, 0.22)), k=0.04)  # grin
    for j in range(12):  # wild hair blown back
        a = math.radians(-130 + 260 * j / 11)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 1.1 + np.array([0, 0.3, 0.5])
        f.add(Cone(p, p + d * 0.8 + np.array([0, 1.6, 0.4]), 0.45, rf(0.25)), k=0.12)
    HEAD_TOP = float(max(q[2] for q in bag) + 2.6 - H)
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
    """Top of the wind bag above the base top."""
    return HEAD_TOP
