"""Jorogumo, Large, 50 mm base: the binding bride of Japanese folklore, a golden orb-weaver spider that
lives four hundred years and gains the power to take the form of a beautiful woman, luring men to her lair
with the music of a biwa and binding them in silk. She is shown half-transformed: the upper body of a woman
in a kimono rising from the front of a huge spider's body, her long hair loose, one hand plucking a thread of
her web like a lute string, the other beckoning; the spider's eight striped legs stand on the stones of a
waterfall pool, a wrapped victim hangs in the web strung between two dead trees behind her.

Built directly as one signed-distance field in the 50 mm frame: a large banded abdomen and a cephalothorax;
eight long jointed legs with banded segments and claw tips; the woman's torso in a kimono bodice with crossed
collar and obi, arms in sleeves, a face with a calm smile, hair in a loose fall with pins; two dead trees
with an orb web of radial and spiral threads between them; a silk-wrapped victim; pool stones.

Base (rocky): a stony pool edge.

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

META = {"name": "Jorogumo", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 110, 60)}
TAGS = {"category": "monster", "race": "jorogumo", "creature_type": "monstrosity", "role": "seducer",
        "weapons": [], "gear": ["web"], "armor": "none",
        "features": ["spider body", "woman's torso", "orb web", "wrapped victim", "kimono"],
        "pose": "rearing on eight legs before her web, beckoning"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=4004):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 32.0), config.vox(0.12))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    # ---- pool stones
    for j in range(9):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(8.0, 20.0)
        c = np.array([r * math.cos(a), r * math.sin(a), G + 0.3])
        f.add(Displace(Ellipsoid(c, (rng.uniform(1.6, 3.0), rng.uniform(1.4, 2.4), rng.uniform(0.8, 1.4)), rot_matrix(0, 0, rng.uniform(0, 180))),
                       lambda X, Y, Z: 0.2 * nz(X, Y, Z), 0.22), k=0.5)
    # ---- two dead trees with an orb web between them, at the back
    wy = 13.5
    tops = []
    for sx in (-1, 1):
        b = np.array([sx * 15.0, wy, G - 0.5])
        Q = spline([b, b + np.array([-sx * 0.8, 0.3, 10.0]), b + np.array([-sx * 0.3, -0.3, 20.0]), b + np.array([-sx * 1.6, 0.0, 28.0])], 4)
        n = len(Q)
        f.add(Displace(Tube(Q, [1.9 - 1.2 * i / (n - 1) for i in range(n)]), lambda X, Y, Z: 0.15 * nz(X, Y, Z * 0.3), 0.17), k=0.3)
        for (t, dx, dz) in ((0.55, -1, 1), (0.8, 1, 1)):  # bare branches
            p = Q[int(t * (n - 1))]
            f.add(Tube(spline([p, p + np.array([sx * dx * 2.4, 0, dz * 1.6]), p + np.array([sx * dx * 4.0, 0.3, dz * 3.4])], 3), [0.7, 0.6, 0.5, 0.42, 0.38, 0.36, 0.36]), k=0.25)
        tops.append(Q[-1])
    wc = np.array([0, wy, G + 17.0])
    anchors = [np.array([-14.2, wy, G + 26.0]), np.array([14.2, wy, G + 26.0]), np.array([-14.6, wy, G + 8.0]), np.array([14.6, wy, G + 8.0]),
               np.array([-14.4, wy, G + 17.0]), np.array([14.4, wy, G + 17.0]), np.array([0, wy, G + 1.0])]
    for a in anchors:  # radial threads (also braces)
        f.add(Cone(wc, a, rf(0.33), rf(0.33)), k=0.05)
    for j in range(10):  # extra radials
        ang = j * 2 * math.pi / 10 + 0.15
        e = wc + np.array([math.cos(ang) * 11.0, 0, math.sin(ang) * 9.0])
        e[2] = max(e[2], G + 1.0)
        f.add(Cone(wc, e, rf(0.32), rf(0.32)), k=0.04)
    for rr in (2.0, 3.8, 5.6, 7.4, 9.0):  # spiral rings
        pts = [wc + np.array([math.cos(t) * rr * 1.15, 0, math.sin(t) * rr]) for t in np.linspace(0, 2 * math.pi, 41)]
        f.add(Tube(pts, [rf(0.3)] * 41), k=0.04)
    HEAD_TOP = float(max(t[2] for t in tops) + 0.8 - H)
    # silk-wrapped victim hanging in the web
    vc = wc + np.array([5.0, -0.4, -3.0])
    f.add(Displace(Ellipsoid(vc, (1.3, 1.2, 3.2), rot_matrix(0, 15, 0)), lambda X, Y, Z: 0.1 * nz(X * 3, Y * 3, Z * 3), 0.12), k=0.3)
    for z in np.linspace(-2.4, 2.4, 6):
        f.add(Torus(vc + np.array([z * 0.25, 0, z]), (0.25, 0, 1.0), 1.15 * math.sqrt(max(1 - (z / 3.2) ** 2, 0.2)), 0.18), k=0.05)  # silk bands
    # ---- the spider body
    ab = np.array([0, 5.5, G + 9.0])
    Ra = rot_matrix(-15, 0, 0)
    f.add(Displace(Ellipsoid(ab, (6.0, 7.0, 5.0), Ra), lambda X, Y, Z: 0.08 * nz(X, Y, Z), 0.1), k=0.6)  # abdomen
    for j in range(5):  # golden bands
        t = -0.6 + 0.3 * j
        c = ab + Ra @ np.array([0, 7.0 * t, 0])
        rr = math.sqrt(max(1 - t * t, 0.05))
        f.add(Ellipsoid(c, (6.1 * rr, 0.5, 5.1 * rr), Ra), k=0.3)
    ct = np.array([0, -2.0, G + 8.0])
    f.add(Ellipsoid(ct, (4.0, 4.2, 2.8)), k=0.8)  # cephalothorax
    for sx in (-1, 1):  # eight long jointed legs
        for i in range(4):
            root = ct + np.array([sx * 3.2, -2.4 + 1.6 * i, -0.2])
            ang = math.radians(-50 + 33 * i)
            out = np.array([sx * math.cos(ang), math.sin(ang), 0])
            knee = root + out * 6.5 + np.array([0, 0, 7.5 - 0.6 * i])
            foot = root + out * 14.0
            foot[2] = G + 0.5
            if np.linalg.norm(foot[:2]) > R_top - 1.5:
                foot[:2] *= (R_top - 1.5) / np.linalg.norm(foot[:2])
            ank = foot + (knee - foot) * 0.3 + np.array([0, 0, 1.2])
            f.add(Tube([root, knee], [1.0, 0.8]), k=0.4)
            f.add(Sphere(knee, 0.85), k=0.2)
            f.add(Tube([knee, ank], [0.7, 0.55]), k=0.2)
            f.add(Sphere(ank, 0.6), k=0.15)
            f.add(Tube([ank, foot], [0.5, 0.38]), k=0.15)
            for t in (0.3, 0.6):  # bands
                p = root + (knee - root) * t
                f.add(Torus(p, _n(knee - root), 0.92 - 0.1 * t, 0.2), k=0.05)
    # ---- the woman rising from the front of the spider
    wb = ct + np.array([0, -2.6, 2.0])
    f.add(Cone(wb, wb + np.array([0, -0.6, 4.5]), 2.0, 1.5), k=0.8)  # waist rising from the cephalothorax
    f.add(Torus(wb + np.array([0, -0.4, 2.2]), _n(np.array([0, 0.15, 1.0])), 1.75, 0.55), k=0.2)  # obi
    ch = wb + np.array([0, -0.7, 5.8])
    f.add(Ellipsoid(ch, (2.2, 1.6, 2.0)), k=0.6)  # bodice
    for sx in (-1, 1):
        f.add(Tube([ch + np.array([sx * 1.0, -0.8, 1.4]), ch + np.array([-sx * 0.4, -1.6, -1.2])], [0.3, 0.3]), k=0.1)  # crossed collar
    # right hand plucking a web thread like a lute string; left hand beckoning
    sh = ch + np.array([-2.0, 0, 1.0])
    el = sh + np.array([-1.5, -1.0, -1.6])
    hd = el + np.array([-0.4, -2.0, 1.4])
    f.add(Tube([sh, el, hd], [0.75, 0.6, 0.45]), k=0.3)
    f.add(Ellipsoid(el + np.array([-0.2, 0.2, -1.4]), (0.9, 1.3, 1.6)), k=0.3)  # hanging sleeve
    f.add(Ellipsoid(hd, (0.4, 0.5, 0.35)), k=0.1)
    f.add(Cone(hd + np.array([0, -0.4, 0.2]), wc + np.array([-9.5, 0, -6.5]), rf(0.3), rf(0.3)), k=0.03)  # the thread she plucks
    sh2 = ch + np.array([2.0, 0, 1.0])
    el2 = sh2 + np.array([1.4, -1.4, -0.4])
    hd2 = el2 + np.array([0.2, -1.2, 2.2])
    f.add(Tube([sh2, el2, hd2], [0.75, 0.6, 0.45]), k=0.3)
    f.add(Ellipsoid(el2 + np.array([0.3, 0.1, -1.2]), (0.9, 1.2, 1.5)), k=0.3)
    f.add(Ellipsoid(hd2, (0.38, 0.32, 0.5)), k=0.1)
    for j in range(4):
        f.add(Cone(hd2 + np.array([-0.1 + 0.07 * j, -0.1, 0.35]), hd2 + np.array([-0.2 + 0.1 * j, -0.6, 0.65 + 0.05 * j]), rf(0.2), rf(0.18)), k=0.04)  # curling fingers
    hc = ch + np.array([0, -0.4, 3.4])
    f.add(Cone(ch + np.array([0, 0, 1.6]), hc + np.array([0, 0.2, -1.2]), 0.6, 0.6), k=0.3)
    f.add(Ellipsoid(hc, (1.25, 1.35, 1.6)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.45, -0.85]), (0.9, 0.9, 0.7)), k=0.35)
    fy = hc[1] - 1.4
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([hc[0] + sx * 0.5, fy + 0.15, hc[2] + 0.15]), (0.42, 0.14, 0.14), rot_matrix(0, sx * 10, 0)), k=0.04)  # almond eyes
    f.add(Cone(np.array([0, fy + 0.1, hc[2]]), np.array([0, fy - 0.15, hc[2] - 0.45]), 0.17, 0.24), k=0.1)
    f.add(Ellipsoid(np.array([0, fy + 0.25, hc[2] - 0.85]), (0.38, 0.14, 0.12)), k=0.04)  # calm smile
    hair = lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 3)
    f.add(Displace(Ellipsoid(hc + np.array([0, 0.35, 0.4]), (1.45, 1.45, 1.6)), hair, 0.06), k=0.15)
    f.add(Displace(Ellipsoid(hc + np.array([0, 0.6, 1.6]), (1.3, 0.8, 0.75)), hair, 0.06), k=0.25)  # bun
    for sx in (-1, 1):
        f.add(Cone(hc + np.array([sx * 0.4, 0.6, 1.7]), hc + np.array([sx * 2.2, 1.0, 2.3]), rf(0.26), rf(0.24)), k=0.04)  # pins
    f.add(Displace(Box(ch + np.array([0, 1.4, 0.2]), np.array([1.4, 0.45, 3.4]), 0.35, rot_matrix(-10, 0, 0)), hair, 0.06), k=0.4)  # long hair down her back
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
    """Top of the dead trees above the base top."""
    return HEAD_TOP
