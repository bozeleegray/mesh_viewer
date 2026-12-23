"""Shojo, Medium, 25 mm base: the red-haired sea sprites of Japanese folklore and Noh theatre, ape-like beings with
bright red faces and long flowing red hair who live in the sea and love sake above all; an honest man's bottomless
sake jar is their gift. A shojo dances on a wave-washed rock beside a great sake jar, red hair streaming down its
back, a ladle raised to its laughing lips, its other hand fanning, the waves curling round the rock.

Built directly as one signed-distance field in the 25 mm frame: a rock in the surf with curling wave crests and foam;
the shojo: a slender ape-like figure in a short kimono with wide sleeves, bare legs in a dancing step, a round face
with a broad smile and rosy cheeks, and very long flowing hair that sweeps down its back to the rock; a ladle
raised to the lips, a fan in the other hand; a big glazed sake jar with a lid and a rope tie.

Base (rocky): a wave-washed shore rock.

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

META = {"name": "Shojo", "diam": 25.0, "size": "M", "height": 15.0, "color": (190, 70, 60)}
TAGS = {"category": "monster", "race": "shojo", "creature_type": "fey", "role": "sea sprite",
        "weapons": [], "gear": ["sake ladle", "fan", "sake jar"], "armor": "none",
        "features": ["long red hair", "ape-like", "sake", "waves"],
        "pose": "dancing on a rock with a sake ladle"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=10909):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- wave-washed rock and curling waves
    f.add(Displace(Ellipsoid(np.array([0, 0.5, G]), (6.5, 5.5, 2.2)), lambda X, Y, Z: 0.3 * nz(X * 1.2, Y * 1.2, Z * 1.2), 0.35), k=0.3)
    for j in range(6):  # curling wave crests around the rock
        a = j * 2 * math.pi / 6 + 0.3
        b = np.array([8.8 * math.cos(a), 8.8 * math.sin(a), G - 0.2])
        t = np.array([-math.sin(a), math.cos(a), 0])
        W = spline([b - t * 2.0, b + np.array([0, 0, 1.6]) - t * 0.4, b + np.array([0, 0, 2.2]) + t * 0.8, b + np.array([0, 0, 1.4]) + t * 1.6 - np.array([math.cos(a), math.sin(a), 0]) * 0.6], 2)
        ok = [q for q in W if math.hypot(q[0], q[1]) < R_top - 0.6]
        if len(ok) >= 3:
            f.add(Tube(ok, np.linspace(0.9, 0.5, len(ok)).tolist()), k=0.3)
            f.add(Sphere(ok[-1], 0.6), k=0.2)  # foam curl
    T = G + 2.0
    # ---- the shojo dancing
    c = np.array([-0.8, 0.0])
    for (sx, dy, lift) in ((-1, -0.5, 0.0), (1, 0.6, 1.0)):
        ft = np.array([c[0] + sx * 0.9, c[1] + dy, T + lift])
        kn = np.array([c[0] + sx * 1.2, c[1] + dy - 0.7, T + 2.2 + lift * 0.5])
        hp = np.array([c[0] + sx * 0.6, c[1] + 0.2, T + 4.2])
        f.add(Tube([hp, kn, ft + np.array([0, 0, 0.3])], [0.6, 0.45, 0.38]), k=0.2)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0.15]), (0.42, 0.85, 0.3)), k=0.08)
    f.add(Dress((c[0], c[1], T + 3.4), 1.4, 1.2, T + 6.8, T + 3.4, flare=0.25, folds=(0.2, 9), hem_amp=0.2, bead=0.25, seed=seed), k=0.2)  # short kimono
    tc = np.array([c[0], c[1], T + 7.3])
    f.add(Ellipsoid(tc, (1.3, 1.0, 1.4)), k=0.5)
    f.add(Torus(np.array([c[0], c[1], T + 6.6]), (0, 0, 1), 1.3, 0.35), k=0.2)  # obi
    for sx in (-1, 1):
        f.add(Tube([tc + np.array([sx * 0.6, -0.8, 1.0]), tc + np.array([-sx * 0.2, -1.0, -0.4])], [0.22, 0.22]), k=0.08)  # collar
    # arms in wide sleeves: right raises a ladle to the lips, left fans
    hc = tc + np.array([0, -0.3, 2.4])
    sh_r = tc + np.array([-1.3, 0, 0.8])
    el_r = sh_r + np.array([-0.9, -0.8, -0.4])
    hd_r = hc + np.array([-0.6, -1.4, -0.4])
    f.add(Tube([sh_r, el_r], [0.6, 0.55]), k=0.2)
    f.add(Ellipsoid(el_r + np.array([-0.1, 0.2, -0.7]), (0.6, 0.8, 1.0)), k=0.25)
    f.add(Tube([el_r, hd_r], [0.35, 0.32]), k=0.1)
    f.add(Sphere(hd_r, 0.35), k=0.08)
    f.add(Tube([hd_r + np.array([-0.2, 0.2, -0.3]), hd_r + np.array([0.5, -0.4, 0.4])], [0.25 if rf(0.25) == 0.25 else 0.28] * 2), k=0.02)  # ladle handle
    f.add(Cone(hd_r + np.array([0.6, -0.5, 0.5]), hd_r + np.array([0.6, -0.5, 0.9]), 0.4, 0.5), k=0.02)  # ladle cup at the lips
    sh_l = tc + np.array([1.3, 0, 0.8])
    el_l = sh_l + np.array([1.2, -0.4, 0.2])
    hd_l = el_l + np.array([0.6, -0.4, 1.2])
    f.add(Tube([sh_l, el_l], [0.6, 0.55]), k=0.2)
    f.add(Ellipsoid(el_l + np.array([0.1, 0.2, -0.7]), (0.6, 0.8, 1.0)), k=0.25)
    f.add(Tube([el_l, hd_l], [0.35, 0.32]), k=0.1)
    f.add(Sphere(hd_l, 0.35), k=0.08)
    fp = hd_l + np.array([0.1, -0.2, 0.3])
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(Y - fp[1]) - 0.3, np.sqrt((X - fp[0]) ** 2 + (Z - fp[2]) ** 2) - 1.6),
                                          np.maximum(-(Z - fp[2]), np.abs(np.arctan2(X - fp[0], Z - fp[2])) - 0.85)),
               fp - np.array([1.8, 0.5, 0.2]), fp + np.array([1.8, 0.5, 1.8])), k=0.03)  # open fan
    # head: round face, broad smile, rosy cheeks
    f.add(Tube([tc + np.array([0, 0, 1.2]), hc + np.array([0, 0.2, -0.8])], [0.45, 0.45]), k=0.2)
    f.add(Ellipsoid(hc, (1.05, 1.0, 1.15)), k=0.2)
    for sx in (-1, 1):
        f.sub(Tube([hc + np.array([sx * 0.25, -0.92, 0.25]), hc + np.array([sx * 0.4, -0.97, 0.32]), hc + np.array([sx * 0.55, -0.92, 0.25])], [0.08 if rf(0.08) == 0.08 else 0.12] * 3), k=0.01)  # laughing eyes
        f.add(Sphere(hc + np.array([sx * 0.55, -0.8, -0.2]), 0.28), k=0.1)  # rosy cheeks
    f.add(Sphere(hc + np.array([0, -1.05, 0.0]), 0.2), k=0.05)
    f.sub(Ellipsoid(hc + np.array([0, -0.95, -0.45]), (0.4, 0.2, 0.14 if rf(0.14) == 0.14 else 0.18)), k=0.03)  # broad smile
    # very long flowing red hair sweeping down the back to the rock
    f.add(Ellipsoid(hc + np.array([0, 0.25, 0.4]), (1.15, 1.0, 0.85)), k=0.15)
    for j in range(13):
        a = math.radians(-150 + 300 * j / 12)
        d = np.array([math.sin(a), math.cos(a), 0])
        if abs(a) > math.radians(115):
            continue
        p = hc + d * 0.95 + np.array([0, 0.1, 0.3])
        Q = spline([p, p + d * 0.5 + np.array([0, 0.6, -1.5]), p + d * 0.8 + np.array([0.3 * math.sin(j), 1.4, -4.5]),
                    np.array([p[0] + d[0] * 1.0 + 0.4 * math.sin(j), p[1] + 2.4, T + 0.3])], 2)
        f.add(Tube(Q, np.linspace(0.45, 0.4, len(Q)).tolist()), k=0.15)
    HEAD_TOP = float(hc[2] + 1.3 - H)
    # ---- the big glazed sake jar
    jc = np.array([3.6, 2.6, T - 0.3])
    f.add(Ellipsoid(jc + np.array([0, 0, 2.0]), (1.9, 1.9, 2.2)), k=0.1)
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - jc[0]) ** 2 + (Y - jc[1]) ** 2) - 0.9, np.maximum(Z - (jc[2] + 4.8), (jc[2] + 3.6) - Z)),
               jc + np.array([-1.0, -1.0, 3.5]), jc + np.array([1.0, 1.0, 4.9])), k=0.2)  # neck
    f.add(Torus(jc + np.array([0, 0, 4.2]), (0, 0, 1), 0.95, 0.22), k=0.05)  # rope tie
    f.add(Ellipsoid(jc + np.array([0, 0, 4.95]), (1.1, 1.1, 0.35)), k=0.05)  # lid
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
    """Top of its head above the base top."""
    return HEAD_TOP
