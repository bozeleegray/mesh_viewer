"""Kubikajiri, Medium, 25 mm base: the head-gnawer of Japanese folklore, a yokai said to be the restless ghost of one
buried without a head, which roams graveyards at night digging up the dead in search of its own head and gnawing on
the skulls it finds. A gaunt, hunched figure in a tattered white burial shroud crouches on a dug-up grave mound
beside a toppled gravestone and sotoba planks, a skull clutched to its mouth in long bony fingers, its eyes wild under
tangled hair.

Built directly as one signed-distance field in the 25 mm frame: a dug-up grave mound with spilled earth and a hole;
the kubikajiri: a gaunt crouching figure with a bony spine and ribs, long thin arms with long fingers holding a
skull to its mouth, knobbly knees and long feet, a tattered white shroud draped over its back, a hollow-cheeked
face with wild eyes and a gnawing mouth, tangled hair; a toppled stone gravestone, leaning sotoba planks, a stone
lantern and scattered bones.

Base (rocky): a night graveyard.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Kubikajiri", "diam": 25.0, "size": "M", "height": 13.0, "color": (190, 185, 170)}
TAGS = {"category": "monster", "race": "kubikajiri", "creature_type": "undead", "role": "graveyard ghoul",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["gaunt ghoul", "burial shroud", "gnawing a skull", "graveyard"],
        "pose": "crouched on a dug-up grave gnawing a skull"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _skull(f, c, fwd, s, rf):
    fwd = _n(fwd)
    side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
    up = _n(np.cross(side, fwd))
    f.add(Sphere(c, 0.75 * s), k=0.1)
    f.add(Ellipsoid(c + fwd * 0.4 * s - up * 0.45 * s, (0.45 * s, 0.4 * s, 0.3 * s), np.stack([side, fwd, up], 1)), k=0.08)  # jaw
    for sx in (-1, 1):
        f.sub(Sphere(c + fwd * 0.6 * s + side * sx * 0.28 * s + up * 0.08 * s, 0.22 * s if 0.22 * s > 0.2 else 0.2), k=0.03)  # sockets


def build(seed=11111):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- dug-up grave mound with spilled earth and a hole
    gm = np.array([0.0, 1.5, G])
    f.add(Displace(Ellipsoid(gm, (5.0, 4.0, 2.0)), lambda X, Y, Z: 0.25 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.3), k=0.3)
    f.sub(Ellipsoid(gm + np.array([1.5, 1.0, 1.8]), (1.6, 1.3, 1.0)), k=0.3)  # the dug hole
    for (x, y, s) in ((4.0, -3.0, 1.2), (-4.5, -2.0, 1.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (s * 1.4, s, s * 0.6)), lambda X, Y, Z: 0.15 * nz(X * 3, Y * 3, Z * 3), 0.18), k=0.3)  # spilled earth
    # ---- the kubikajiri crouched on the mound
    T = G + 1.8
    c = np.array([-0.5, 0.5])
    hip = np.array([c[0], c[1] + 0.8, T + 1.6])
    for sx in (-1, 1):  # crouched legs, knobbly knees up, long feet
        kn = np.array([c[0] + sx * 1.6, c[1] - 1.2, T + 2.6])
        ft = np.array([c[0] + sx * 1.3, c[1] - 1.4, T + 0.1])
        f.add(Tube([hip + np.array([sx * 0.6, 0, 0]), kn, ft + np.array([0, 0.3, 0.3])], [0.75, 0.45, 0.4]), k=0.2)
        f.add(Sphere(kn, 0.5), k=0.12)
        f.add(Ellipsoid(ft + np.array([0, -0.6, 0.1]), (0.45, 1.0, 0.28)), k=0.1)
    sp = spline([hip, hip + np.array([0, -0.4, 2.0]), hip + np.array([0, -1.6, 3.3])], 3)
    f.add(Tube(sp, [0.95, 0.9, 0.9, 0.95, 1.0, 1.0, 0.95]), k=0.4)  # hunched, bony torso
    for i in range(len(sp)):  # knobbly spine
        f.add(Sphere(sp[i] + np.array([0, 0.85, 0.2]), 0.32), k=0.08)
    ch = sp[-2]
    for j in range(4):  # ribs
        z = -0.2 - 0.45 * j
        f.add(Tube([ch + np.array([-0.9, 0.2, z]), ch + np.array([0, -0.9, z - 0.2]), ch + np.array([0.9, 0.2, z])], [0.18 if rf(0.18) == 0.18 else 0.22] * 3), k=0.05)
    # tattered burial shroud draped over the back
    for j in range(8):
        a = math.radians(-120 + 240 * j / 7)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = sp[-1] + d * 1.0 + np.array([0, 0.3, 0.3])
        f.add(Cone(p, p + d * 0.6 + np.array([0, 0.6, -2.6 - 0.5 * (j % 3)]), 0.55, rf(0.3)), k=0.2)
    # head and the skull it gnaws
    hc = sp[-1] + np.array([0, -1.0, 1.4])
    f.add(Tube([sp[-1], hc + np.array([0, 0.4, -0.5])], [0.5, 0.45]), k=0.2)
    f.add(Ellipsoid(hc, (0.95, 1.05, 1.1)), k=0.2)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.4, -0.85, 0.3])
        f.add(Sphere(e, 0.26), k=0.03)  # wild eyes
        f.sub(Sphere(e + np.array([0, -0.2, 0]), 0.13 if rf(0.13) == 0.13 else 0.15), k=0.02)
        f.sub(Ellipsoid(hc + np.array([sx * 0.55, -0.75, -0.3]), (0.25, 0.2, 0.3)), k=0.04)  # hollow cheeks
    f.add(Cone(hc + np.array([0, -0.95, 0.15]), hc + np.array([0, -1.15, -0.2]), 0.2, rf(0.2)), k=0.06)
    sk = hc + np.array([0, -1.5, -0.7])
    _skull(f, sk, np.array([0, -1.0, 0.2]), 1.0, rf)
    for j in range(10):  # tangled hair
        a = math.radians(-140 + 280 * j / 9)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.85 + np.array([0, 0.1, 0.5])
        f.add(Tube(spline([p, p + d * 0.7 + np.array([0, 0.3, 0.2]), p + d * 1.0 + np.array([0.3 * math.sin(3 * j), 0.6, -1.4])], 2), [0.38, 0.35, 0.33, 0.3, rf(0.26)]), k=0.12)
    for sx in (-1, 1):  # long thin arms, long fingers clutching the skull
        sh = sp[-1] + np.array([sx * 1.1, 0.1, -0.1])
        el = sh + np.array([sx * 1.1, -0.9, -1.3])
        hd = sk + np.array([sx * 0.75, 0.1, -0.2])
        f.add(Tube([sh, el, hd], [0.45, 0.34, 0.3]), k=0.12)
        f.add(Sphere(el, 0.36), k=0.08)
        for k_ in range(3):
            d = _n(np.array([-sx * 0.8, -0.3, 0.3 * (k_ - 1)]))
            f.add(Tube([hd, hd + d * 0.8], [0.22 if rf(0.22) == 0.22 else 0.25] * 2), k=0.02)
    HEAD_TOP = float(G + 9.5 - H)
    # ---- toppled gravestone, leaning sotoba, a stone lantern, scattered bones
    f.add(Box(np.array([5.5, 3.5, G + 0.7]), (0.8, 2.2, 0.75), 0.15, rot_matrix(0, 0, 20)), k=0.05)  # toppled stone
    for j, (x, y, tilt) in enumerate(((-6.0, 4.5, 8), (-5.0, 5.5, -10), (-3.8, 6.2, 14))):
        f.add(Box(np.array([x, y, G + 2.6]), (0.32, 0.28, 3.2), 0.05, rot_matrix(tilt, tilt * 0.5, 0)), k=0.02)
        f.add(Cone(np.array([x + tilt * 0.03, y - tilt * 0.05, G + 5.7]), np.array([x + tilt * 0.035, y - tilt * 0.055, G + 6.3]), 0.32, 0.1), k=0.02)
    sl = np.array([6.5, -4.0, G])
    f.add(Box(sl + np.array([0, 0, 0.4]), (1.0, 1.0, 0.45), 0.1), k=0.05)
    f.add(Tube([sl + np.array([0, 0, 0.8]), sl + np.array([0, 0, 2.6])], [0.45, 0.4]), k=0.05)
    f.add(Box(sl + np.array([0, 0, 3.2]), (0.8, 0.8, 0.6), 0.1), k=0.05)
    f.add(Cone(sl + np.array([0, 0, 3.7]), sl + np.array([0, 0, 4.6]), 1.3, 0.3), k=0.05)
    for (x, y, a) in ((-3.0, -6.0, 20), (2.0, -7.5, -40), (-6.5, -2.0, 70)):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = np.array([x, y, G + 0.3])
        f.add(Tube([b - d * 0.9, b + d * 0.9], [0.3, 0.3]), k=0.03)
        for e in (-1, 1):
            f.add(Sphere(b + d * e * 1.0, 0.4), k=0.05)  # knobbed bone ends
    _skull(f, np.array([3.5, -5.5, G + 0.6]), np.array([0.5, -1.0, 0.1]), 0.9, rf)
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
    """Top of the sotoba planks above the base top."""
    return HEAD_TOP
