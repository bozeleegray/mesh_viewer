"""Gaki, Medium, 25 mm base: the hungry ghost of Japanese Buddhist folklore, the spirit of a greedy person
reborn with an insatiable hunger it can never satisfy: skeletal limbs, a hugely swollen belly, a tiny mouth
and a needle-thin throat. It kneels in a graveyard over a toppled offering bowl, clawing at the spilled rice
with one hand and cramming it toward its pinhole mouth with the other, beside a weathered grave marker and a
burnt-out incense holder.

Built directly as one signed-distance field in the 25 mm frame: a kneeling skeletal body (ribs showing over
a hollow chest, a distended belly with a navel, knobbed spine, thin arms and legs with bony joints, long-
fingered hands), a big skull-like head with sunken eyes, a few wisps of hair, a puckered tiny mouth on a
thin neck; a loincloth; a toppled bowl with spilled rice; a stone grave marker with a carved panel and an
incense holder with stubs.

Base (earth): a graveyard.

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

META = {"name": "Gaki", "diam": 25.0, "size": "M", "height": 12.0, "color": (170, 150, 130)}
TAGS = {"category": "monster", "race": "gaki", "creature_type": "undead", "role": "hungry ghost",
        "weapons": [], "gear": [], "armor": "loincloth",
        "features": ["swollen belly", "skeletal limbs", "tiny mouth", "needle-thin neck"],
        "pose": "kneeling over a spilled offering bowl, clawing at the rice"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5454):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    skin = lambda X, Y, Z: 0.03 * nz(X * 1.5, Y * 1.5, Z * 1.5)
    # ---- kneeling legs: knees on the ground, shins back, bony feet
    pel = np.array([0, 0.6, G + 3.4])
    for sx in (-1, 1):
        hip = pel + np.array([sx * 0.9, 0, -0.2])
        kn = np.array([sx * 1.4, -1.6, G + 0.6])
        an = np.array([sx * 1.3, 2.4, G + 0.55])
        f.add(Tube([hip, kn], [0.6, 0.42]), k=0.25)  # thin thigh
        f.add(Sphere(kn, 0.62), k=0.15)  # knobbed knee
        f.add(Tube([kn, an], [0.42, 0.35]), k=0.2)  # shin along the ground
        f.add(Ellipsoid(an + np.array([0, 0.9, 0.05]), (0.42, 1.0, 0.35)), k=0.15)  # foot, sole up
    f.add(Displace(Ellipsoid(pel, (1.5, 1.2, 1.0)), skin, 0.05), k=0.4)  # bony hips
    f.add(Displace(Ellipsoid(pel + np.array([0, -0.2, -0.3]), (1.6, 1.3, 0.6)), lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2), 0.09), k=0.2)  # loincloth
    # ---- distended belly, hollow ribbed chest, knobbed spine
    belly = pel + np.array([0, -1.2, 1.6])
    f.add(Displace(Ellipsoid(belly, (2.0, 2.0, 1.9)), skin, 0.05), k=0.5)  # swollen belly
    f.sub(Sphere(belly + np.array([0, -2.0, -0.1]), 0.18), k=0.05)  # navel
    ch = pel + np.array([0, -0.6, 4.2])
    f.add(Displace(Ellipsoid(ch, (1.5, 1.1, 1.3)), skin, 0.05), k=0.5)  # narrow chest
    for j in range(5):  # ribs over the hollow chest
        z = ch[2] + 0.8 - 0.42 * j
        f.add(Tube(spline([ch + np.array([-1.35, 0.2, z - ch[2] - 0.15]), ch + np.array([-0.6, -1.05, z - ch[2]]), ch + np.array([0, -0.95, z - ch[2] - 0.3]),
                           ch + np.array([0.6, -1.05, z - ch[2]]), ch + np.array([1.35, 0.2, z - ch[2] - 0.15])], 2), [0.27] * 9), k=0.06)
    for j in range(6):  # spine knobs down the back
        p = pel + np.array([0, 0.75 - 0.15 * (j > 2), 0.6 + 0.65 * j])
        f.add(Sphere(p, 0.3), k=0.1)
    # ---- needle-thin neck and big skull-like head
    hc = ch + np.array([0, -0.9, 3.0])
    f.add(Cone(ch + np.array([0, -0.3, 1.0]), hc + np.array([0, 0.4, -1.2]), 0.34, 0.3), k=0.15)  # thin neck
    f.add(Displace(Ellipsoid(hc, (1.7, 1.75, 1.8)), skin, 0.05), k=0.25)
    fy = hc[1] - 1.7
    for sx in (-1, 1):
        e = np.array([sx * 0.65, fy + 0.25, hc[2] + 0.2])
        f.sub(Ellipsoid(e, (0.5, 0.45, 0.45)), k=0.15)  # sunken socket
        f.add(Sphere(e + np.array([0, 0.25, -0.05]), 0.25), k=0.03)  # small staring eye
        f.add(Ellipsoid(np.array([sx * 1.0, fy + 0.55, hc[2] - 0.6]), (0.4, 0.3, 0.35)), k=0.15)  # sharp cheekbone
        f.add(Ellipsoid(hc + np.array([sx * 1.65, 0.1, 0.0]), (0.25, 0.5, 0.7)), k=0.15)  # ear
        for k_ in range(3):  # a few wisps of hair
            p0 = hc + np.array([sx * (0.8 + 0.25 * k_), 0.9, 1.3])
            f.add(Cone(p0, p0 + np.array([sx * 0.5, 0.8, -0.4 - 0.3 * k_]), rf(0.2), rf(0.18)), k=0.05)
    f.add(Cone(np.array([0, fy + 0.15, hc[2] - 0.1]), np.array([0, fy - 0.25, hc[2] - 0.55]), 0.18, 0.26), k=0.1)  # nose
    mc = np.array([0, fy + 0.1, hc[2] - 1.0])
    f.add(Torus(mc, (0, 1.0, 0), 0.24, 0.16), k=0.05)  # puckered tiny mouth
    f.sub(Sphere(mc + np.array([0, -0.15, 0]), 0.13 if rf(0.13) == 0.13 else 0.15), k=0.02)
    HEAD_TOP = float(hc[2] + 1.8 - H)
    # ---- thin arms: one clawing at the rice, one cramming it toward the mouth
    bowl = np.array([1.2, -5.0, G + 0.6])
    sh = ch + np.array([1.4, 0, 0.7])
    el = sh + np.array([0.9, -1.0, -2.4])
    hd = bowl + np.array([-0.4, 0.8, 0.4])
    f.add(Tube([sh, el, hd], [0.42, 0.34, 0.3]), k=0.2)
    f.add(Sphere(el, 0.4), k=0.1)
    sh2 = ch + np.array([-1.4, 0, 0.7])
    el2 = sh2 + np.array([-1.2, -1.6, -1.2])
    hd2 = mc + np.array([-0.3, -0.9, -0.3])
    f.add(Tube([sh2, el2, hd2], [0.42, 0.34, 0.3]), k=0.2)
    f.add(Sphere(el2, 0.4), k=0.1)
    for (h, fwd) in ((hd, np.array([0.2, -1.0, -0.6])), (hd2, np.array([0.6, 0.3, 0.5]))):
        f.add(Ellipsoid(h, (0.36, 0.42, 0.3)), k=0.1)
        side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
        for j in range(4):  # long bony fingers
            d = _n(fwd + side * (j - 1.5) * 0.35)
            f.add(Tube([h + d * 0.3, h + d * 0.9, h + d * 1.4 + np.array([0, 0, -0.25])], [0.17 if rf(0.17) == 0.17 else 0.2, 0.17 if rf(0.17) == 0.17 else 0.2, rf(0.16)]), k=0.04)
    f.add(Sphere(hd2 + np.array([0.4, 0.15, 0.25]), 0.3), k=0.05)  # a clump of rice in the fist
    # ---- toppled bowl with spilled rice
    ba = _n(np.array([0.6, -0.6, 0.5]))
    f.add(Cone(bowl, bowl + ba * 1.1, 0.9, 1.4), k=0.1)
    f.sub(Sphere(bowl + ba * 1.9, 1.05), k=0.15)
    for j in range(16):  # spilled rice grains
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.5, 2.4)
        p = bowl + np.array([r * math.cos(a) - 0.8, r * math.sin(a) + 0.2, -0.3])
        f.add(Ellipsoid(p, (0.34, 0.28, 0.28), rot_matrix(0, 0, math.degrees(a))), k=0.05)
    # ---- grave marker and incense holder
    gm = np.array([-5.6, 4.4, G])
    f.add(Displace(Box(gm + np.array([0, 0, 3.6]), np.array([1.4, 1.0, 3.6]), 0.2), lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2), 0.1), k=0.2)
    f.add(Cone(gm + np.array([0, 0, 7.1]), gm + np.array([0, 0, 7.9]), 1.2, 0.5), k=0.2)
    f.sub(Box(gm + np.array([0, -1.0, 4.0]), np.array([0.65, 0.18, 2.4]), 0.08), k=0.04)  # carved panel
    f.add(Box(gm + np.array([0, -0.3, 0.5]), np.array([2.0, 1.8, 0.5]), 0.2), k=0.2)  # plinth
    ic = np.array([-3.0, 0.8, G + 0.5])
    f.add(Cone(ic, ic + np.array([0, 0, 0.9]), 0.9, 1.0), k=0.1)  # incense holder
    for j in range(3):
        f.add(Cone(ic + np.array([-0.4 + 0.4 * j, 0, 0.9]), ic + np.array([-0.45 + 0.4 * j, 0.05 * j, 1.8 - 0.3 * j]), rf(0.2), rf(0.18)), k=0.03)  # stubs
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
    """Top of the head above the base top."""
    return HEAD_TOP
