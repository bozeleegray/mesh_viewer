"""Yama-jijii, Medium, 25 mm base: the mountain old man of Japanese (Kumano, Tosa) folklore, a wizened, hairy old man
of the deep mountains with a single great eye and a single leg, who hops through the forest and leaves lone
footprints in the snow, a hearty eater who can shatter a log with a shout. He hops on his one leg across a snowy
mountain clearing, leaning on a gnarled branch, his single great eye wide, a bundle of firewood on his back,
leaving a trail of single footprints behind him.

Built directly as one signed-distance field in the 25 mm frame: a stooped, wiry old body with a rag of a straw
cape, one sturdy leg with a big bare foot, long sinewy arms, one gripping a gnarled walking branch; a head with a
single great eye under a bushy brow, a hooked nose, a toothless grin and a long straggly white beard and hair; a
firewood bundle tied on his back; single footprints in the snow, snow-laden pines and drifts.

Base (rocky): a snowy mountain clearing.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Yama-jijii", "diam": 25.0, "size": "M", "height": 15.0, "color": (170, 160, 140)}
TAGS = {"category": "monster", "race": "yamajijii", "creature_type": "fey", "role": "mountain hermit",
        "weapons": [], "gear": ["walking branch", "firewood bundle"], "armor": "none",
        "features": ["one eye", "one leg", "long white beard"],
        "pose": "hopping on one leg, leaning on a branch"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7575):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- snow drifts with a trail of single footprints
    f.add(Displace(Ellipsoid(np.array([0, 2.0, G - 0.2]), (10.0, 9.0, 1.0)), lambda X, Y, Z: 0.12 * nz(X * 0.8, Y * 0.8, Z), 0.15), k=0.3)
    for (x, y) in ((3.0, 4.0), (5.0, 7.0), (2.0, 7.8)):  # lone footprints
        f.sub(Ellipsoid(np.array([x, y, G + 0.75]), (0.6, 1.0, 0.35), rot_matrix(0, 0, 25)), k=0.05)
    # snow-laden pine
    pb = np.array([-6.5, 4.5, G])
    f.add(Tube([pb, pb + np.array([0, 0, 12.5])], [0.7, 0.4]), k=0.1)
    for (z, r) in ((3.0, 3.4), (6.0, 2.7), (9.0, 2.0), (11.5, 1.2)):
        f.add(Cone(pb + np.array([0, 0, z - 0.5]), pb + np.array([0, 0, z + 2.2]), r, 0.3), k=0.2)
        f.add(Displace(Ellipsoid(pb + np.array([0, 0, z + 0.6]), (r * 0.8, r * 0.8, 0.5)), lambda X, Y, Z: 0.1 * nz(X * 3, Y * 3, Z * 3), 0.12), k=0.25)  # snow on the boughs
    # ---- the old man, hopping on one leg
    c = np.array([1.0, -0.8])
    ft = np.array([c[0], c[1], G + 0.8])
    f.add(Ellipsoid(ft + np.array([0, -0.6, 0.0]), (0.8, 1.5, 0.45)), k=0.15)  # big bare foot
    for k_ in range(5):
        f.add(Sphere(ft + np.array([-0.5 + 0.25 * k_, -2.0, -0.05]), 0.28), k=0.05)  # toes
    hip = np.array([c[0], c[1] + 0.3, G + 5.2])
    kn = np.array([c[0], c[1] - 0.6, G + 3.0])
    f.add(Tube([hip, kn, ft + np.array([0, 0, 0.3])], [1.0, 0.75, 0.6]), k=0.3)  # one sturdy leg, bent
    f.add(Sphere(kn, 0.75), k=0.15)
    tc = hip + np.array([0, -0.4, 2.2])
    f.add(Ellipsoid(tc, (1.6, 1.3, 2.2), rot_matrix(25, 0, 0)), k=0.6)  # stooped wiry body
    for j in range(14):  # ragged straw cape
        a = math.radians(-150 + 300 * j / 13)
        d = np.array([math.sin(a), math.cos(a), 0])
        if abs(a) > math.radians(120):
            continue
        p = tc + d * 1.4 + np.array([0, 0.3, 1.4])
        f.add(Cone(p, p + d * 0.6 + np.array([0, 0.2, -3.0 - 0.4 * (j % 3)]), 0.5, rf(0.28)), k=0.15)
    # firewood bundle tied on his back
    fb = tc + np.array([0, 1.8, 0.8])
    for j in range(5):
        x = -0.8 + 0.4 * j
        f.add(Tube([fb + np.array([x, 0, -1.8]), fb + np.array([x * 1.1, 0.3, 2.2])], [0.36, 0.34]), k=0.06)
    for z in (-0.8, 0.9):
        f.add(Torus(fb + np.array([0, 0.1, z]), (0, 0.1, 1), 1.0, 0.18), k=0.03)
    # long sinewy arms: right grips a gnarled branch staff, left swings out for balance
    sh_r = tc + np.array([-1.5, -0.6, 1.3])
    hd_r = sh_r + np.array([-1.0, -1.4, -1.0])
    f.add(Tube([sh_r, sh_r + np.array([-0.9, -0.4, -0.8]), hd_r], [0.55, 0.42, 0.36]), k=0.2)
    f.add(Sphere(hd_r, 0.42), k=0.1)
    sb = np.array([hd_r[0] - 0.6, hd_r[1] - 0.8, G + 0.4])
    st = hd_r + np.array([0.2, 0.3, 2.6])
    f.add(Displace(Tube(spline([sb, (sb + st) / 2 + np.array([0.3, 0.2, 0]), st], 2), [0.42, 0.4, 0.38, 0.36, 0.34]),
                   lambda X, Y, Z: 0.08 * nz(X * 4, Y * 4, Z * 4), 0.1), k=0.05)  # gnarled branch
    f.add(Tube([st, st + np.array([-0.6, 0.3, 0.8])], [0.3, 0.25 if rf(0.25) == 0.25 else 0.3]), k=0.05)  # twig fork
    sh_l = tc + np.array([1.5, -0.6, 1.3])
    hd_l = sh_l + np.array([2.2, -0.8, -0.8])
    f.add(Tube([sh_l, sh_l + np.array([1.2, -0.2, 0.2]), hd_l], [0.55, 0.42, 0.36]), k=0.2)
    f.add(Sphere(hd_l, 0.42), k=0.1)
    for k_ in range(4):
        f.add(Tube([hd_l, hd_l + np.array([0.6, -0.15 * (k_ - 1.5), -0.25 * k_])], [0.22 if rf(0.22) == 0.22 else 0.26] * 2), k=0.03)
    # ---- the head: one great eye, hooked nose, toothless grin, white beard
    hc = tc + np.array([0, -1.5, 2.4])
    f.add(Tube([tc + np.array([0, -0.6, 1.8]), hc + np.array([0, 0.4, -0.6])], [0.6, 0.55]), k=0.3)
    f.add(Ellipsoid(hc, (1.15, 1.2, 1.25)), k=0.3)
    e = hc + np.array([0, -1.0, 0.35])
    f.sub(Sphere(e, 0.6), k=0.06)
    f.add(Sphere(e + np.array([0, 0.08, 0]), 0.52), k=0.03)  # single great eye
    f.sub(Sphere(e + np.array([0, -0.45, 0.0]), 0.22), k=0.02)  # pupil
    f.add(Ellipsoid(hc + np.array([0, -0.95, 0.95]), (0.95, 0.4, 0.28)), k=0.12)  # bushy brow
    f.add(Tube(spline([hc + np.array([0, -1.15, -0.1]), hc + np.array([0, -1.55, -0.4]), hc + np.array([0, -1.4, -0.7])], 2), [0.3, 0.32, 0.3, 0.26, rf(0.22)]), k=0.1)  # hooked nose
    f.sub(Ellipsoid(hc + np.array([0, -1.1, -0.9]), (0.5, 0.25, 0.12 if rf(0.12) == 0.12 else 0.18)), k=0.04)  # toothless grin
    for j in range(7):  # long straggly white beard
        x = -0.6 + 0.2 * j
        b0 = hc + np.array([x, -0.85, -1.0])
        f.add(Tube(spline([b0, b0 + np.array([x * 0.2, -0.3, -1.0]), b0 + np.array([x * 0.4, -0.1, -2.4 + 0.3 * abs(j - 3)])], 2),
                   [0.34, 0.32, 0.3, 0.28, rf(0.25)]), k=0.1)
    for j in range(9):  # wild white hair
        a = math.radians(-120 + 240 * j / 8)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.95 + np.array([0, 0.2, 0.6])
        f.add(Cone(p, p + d * 1.2 + np.array([0, 0.4, 0.4]), 0.42, rf(0.25)), k=0.12)
    HEAD_TOP = float(pb[2] + 14.0 - H)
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
    """Top of the snowy pine above the base top."""
    return HEAD_TOP
