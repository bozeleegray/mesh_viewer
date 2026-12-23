"""Raijin, Medium, 25 mm base: the thunder god of Japanese myth, a fierce, demon-like deity who rides the storm clouds
beating a ring of taiko drums to make thunder, and who is said to eat the navels of children (so they cover their
bellies in a storm); the partner of the wind god Fujin. He leaps on a storm cloud inside an arc of linked taiko drums,
a drumstick raised in each fist, a zig-zag lightning bolt cracking down from the drums to the cloud, his scarf
whipping, his face a snarl.

Built directly as one signed-distance field in the 25 mm frame: a storm cloud (mass and puffs) with curling wisps; a
muscular leaping demon body with a tiger-skin loincloth and a flying scarf; two drumsticks raised; an arc (halo) of
eight small taiko drums linked by a ring behind him, each drum with a mitsudomoe-style boss and studded heads; a
head with wild hair, two horns, bulging eyes, a broad nose and fanged snarl; a zig-zag lightning bolt.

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

META = {"name": "Raijin", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 60, 50)}
TAGS = {"category": "monster", "race": "raijin", "creature_type": "celestial", "role": "thunder god",
        "weapons": ["drumsticks"], "gear": ["taiko drums"], "armor": "none",
        "features": ["ring of drums", "demon-like god", "lightning", "cloud"],
        "pose": "leaping on a cloud, drumsticks raised, inside a ring of drums"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=10101):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- storm cloud
    f.add(Displace(Ellipsoid(np.array([0.0, 0.5, G + 0.8]), (7.4, 6.4, 2.6)), lambda X, Y, Z: 0.15 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.2), k=0.5)
    cc = np.array([0.0, 0.5, G + 2.0])
    for j in range(12):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.5, 5.5)
        p = cc + np.array([r * math.cos(a), r * math.sin(a) * 0.8, rng.uniform(-1.0, 1.2)])
        f.add(Displace(Sphere(p, rng.uniform(1.6, 2.3)), lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.15), k=0.7)
    C = G + 3.6
    # ---- leaping body: one knee raised, the other leg pushing off the cloud
    hip = np.array([0.0, 0.3, C + 3.8])
    ft_r = np.array([-1.6, -0.6, C + 0.4])
    kn_r = (hip + ft_r) / 2 + np.array([-0.8, -0.6, 0.4])
    f.add(Tube([hip + np.array([-0.8, 0, 0]), kn_r, ft_r + np.array([0, 0, 0.5])], [1.0, 0.8, 0.6]), k=0.3)
    f.add(Ellipsoid(ft_r + np.array([0, -0.5, 0.2]), (0.6, 1.1, 0.4)), k=0.15)
    kn_l = hip + np.array([1.6, -1.6, 0.4])
    ft_l = kn_l + np.array([0.4, 0.6, -2.0])
    f.add(Tube([hip + np.array([0.8, 0, 0]), kn_l, ft_l], [1.0, 0.8, 0.6]), k=0.3)  # raised knee
    f.add(Ellipsoid(ft_l + np.array([0, -0.4, -0.1]), (0.6, 1.0, 0.4)), k=0.15)
    for k in (kn_r, kn_l):
        f.add(Sphere(k, 0.75), k=0.15)
    f.add(Ellipsoid(hip + np.array([0, 0, 0.3]), (1.6, 1.2, 1.0)), k=0.4)
    for j in range(8):  # tiger-skin loincloth
        a = j * 2 * math.pi / 8
        p = hip + np.array([1.5 * math.cos(a), 1.15 * math.sin(a), -0.1])
        f.add(Cone(p, p + np.array([0.4 * math.cos(a), 0.3 * math.sin(a) + 0.3, -1.4]), 0.45, rf(0.3)), k=0.12)
    tc = hip + np.array([0, -0.2, 2.6])
    f.add(Ellipsoid(tc, (2.0, 1.5, 2.0)), k=0.6)
    for sx in (-1, 1):
        f.add(Ellipsoid(tc + np.array([sx * 0.8, -1.25, 0.6]), (0.8, 0.4, 0.6)), k=0.25)
    for z in (-0.3, -0.9):
        f.add(Ellipsoid(tc + np.array([0, -1.4, z]), (0.9, 0.3, 0.28)), k=0.2)
    S = spline([tc + np.array([1.0, 0.6, 1.4]), tc + np.array([2.6, 1.8, 2.2]), tc + np.array([3.6, 3.0, 1.4]), tc + np.array([4.6, 3.6, 2.4])], 2)
    f.add(Tube(S, np.linspace(0.55, 0.45, len(S)).tolist()), k=0.15)  # flying scarf
    # ---- the arc of eight linked taiko drums behind him
    hc = tc + np.array([0, -0.6, 2.7])
    rc = hc + np.array([0, 2.4, 0.4])
    RR = 5.2
    ring = [rc + np.array([RR * math.cos(math.radians(a)), 0, RR * math.sin(math.radians(a))]) for a in np.linspace(-20, 200, 23)]
    f.add(Tube(ring, [0.55] * len(ring)), k=0.3)  # linking ring
    f.add(Tube([tc + np.array([0, 1.2, 1.0]), rc + np.array([0, 0, -0.4])], [0.7, 0.55]), k=0.3)  # ring strut from his back (a sash knot)
    for j in range(8):
        a = math.radians(-15 + 210 * j / 7)
        p = rc + np.array([RR * math.cos(a), 0, RR * math.sin(a)])
        f.add(Tube([p + np.array([0, 0.75, 0]), p + np.array([0, -0.75, 0])], [1.05, 1.05]), k=0.05)  # drum body (faces the viewer)
        f.add(Torus(p + np.array([0, -0.75, 0]), (0, 1, 0), 1.0, 0.18 if rf(0.18) == 0.18 else 0.22), k=0.02)  # studded head rim
        f.add(Sphere(p + np.array([0, -0.85, 0]), 0.4), k=0.03)  # boss
    lowest = min((rc + np.array([RR * math.cos(math.radians(a)), 0, RR * math.sin(math.radians(a))]) for a in (-20, 200)), key=lambda q: q[2])
    # ---- arms raising two drumsticks
    for sx in (-1, 1):
        sh = tc + np.array([sx * 2.0, -0.2, 1.4])
        el = sh + np.array([sx * 1.4, -0.6, 1.2])
        hd = el + np.array([sx * 0.2, -0.8, 1.5])
        f.add(Tube([sh, el, hd], [0.95, 0.75, 0.65]), k=0.35)
        f.add(Sphere(hd, 0.7), k=0.15)
        f.add(Tube([hd + np.array([-sx * 0.3, 0.2, -0.4]), hd + np.array([sx * 1.0, 0.6, 1.6])], [0.3, 0.3]), k=0.03)  # drumstick
        f.add(Sphere(hd + np.array([sx * 1.0, 0.6, 1.6]), 0.4), k=0.03)
    # ---- the head: wild hair, horns, bulging eyes, fanged snarl
    f.add(Tube([tc + np.array([0, -0.2, 1.6]), hc + np.array([0, 0.3, -0.8])], [0.8, 0.75]), k=0.4)
    f.add(Ellipsoid(hc, (1.3, 1.3, 1.4)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -1.05, 0.55]), (1.1, 0.4, 0.3)), k=0.15)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.5, -1.15, 0.2])
        f.add(Sphere(e, 0.34), k=0.03)
        f.sub(Sphere(e + np.array([0, -0.27, 0]), 0.15 if rf(0.15) == 0.15 else 0.17), k=0.02)
        f.add(Cone(hc + np.array([sx * 0.5, -0.3, 1.0]), hc + np.array([sx * 0.8, -0.1, 2.1]), 0.32, rf(0.15)), k=0.03)  # horns
        f.add(Cone(hc + np.array([sx * 0.5, -1.15, -0.75]), hc + np.array([sx * 0.55, -1.2, -0.25]), 0.2 if rf(0.2) == 0.2 else 0.22, rf(0.12)), k=0.02)
    f.add(Cone(hc + np.array([0, -1.2, 0.2]), hc + np.array([0, -1.6, -0.25]), 0.35, 0.45), k=0.12)
    f.sub(Ellipsoid(hc + np.array([0, -1.1, -0.6]), (0.75, 0.32, 0.25)), k=0.04)  # snarl
    for j in range(12):
        a = math.radians(-130 + 260 * j / 11)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 1.1 + np.array([0, 0.3, 0.5])
        f.add(Cone(p, p + d * 1.0 + np.array([0, 0.6, 1.2]), 0.45, rf(0.25)), k=0.12)  # wild hair flaring up
    HEAD_TOP = float(rc[2] + RR + 1.2 - H)
    # ---- zig-zag lightning bolt from the lowest drum down to the cloud
    lb = rc + np.array([RR * math.cos(math.radians(-15)), -0.3, RR * math.sin(math.radians(-15))])
    pts = [lb, lb + np.array([0.8, -0.6, -1.4]), lb + np.array([0.1, -0.9, -2.4]), lb + np.array([1.0, -1.3, -3.8]), np.array([lb[0] + 0.5, lb[1] - 1.5, G + 1.4])]
    for a_, b_ in zip(pts[:-1], pts[1:]):
        f.add(Tube([a_, b_], [0.42, 0.42]), k=0.05)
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
    """Top of the drum ring above the base top."""
    return HEAD_TOP
