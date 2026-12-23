"""Amanojaku, Small, 25 mm base: the contrary imp of Japanese folklore, a small oni that reads people's hidden
desires and goads them into doing the opposite, the eternal troublemaker; in Buddhist art it is the squirming little
demon trodden underfoot by the guardian kings (Bishamonten and the Shitenno). Here, on a temple plinth, the great
armoured foot of a guardian statue pins the amanojaku flat on its belly, and the imp squirms and grins up
defiantly, one clawed hand reaching for a dropped mallet, its tongue stuck out.

Built directly as one signed-distance field in the 25 mm frame: a carved stone lotus plinth; the guardian's great
armoured boot and greave with scale plates and a flaring hem of armour skirt, the other foot's toe beside it; the
amanojaku sprawled under it: a squat body pinned at the back, kicking legs, arms splayed, a big head lifted with
stubby horns, bulging eyes, a wide grin, a stuck-out tongue and wild hair; a dropped mallet.

Base (flagstone): a temple floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Amanojaku", "diam": 25.0, "size": "S", "height": 14.0, "color": (110, 120, 100)}
TAGS = {"category": "monster", "race": "amanojaku", "creature_type": "fiend", "role": "contrary imp",
        "weapons": ["mallet"], "gear": [], "armor": "none",
        "features": ["small oni", "pinned underfoot", "stuck-out tongue"],
        "pose": "pinned under a guardian's armoured foot, squirming"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=9393):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.065))
    G = H + 0.2
    # ---- carved stone lotus plinth
    P = G + 1.6
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt(X ** 2 + Y ** 2) - (10.5 - 0.6 * np.clip((Z - G) / 1.6, 0, 1)), np.maximum(Z - P, (G - 0.5) - Z)),
               (-11, -11, G - 0.6), (11, 11, P + 0.1)), k=0.1)
    for j in range(16):  # lotus petals round the rim
        a = j * 2 * math.pi / 16
        p = np.array([10.1 * math.cos(a), 10.1 * math.sin(a), G + 0.8])
        f.add(Ellipsoid(p, (0.9, 0.5, 0.75), rot_matrix(0, 0, math.degrees(a) + 90)), k=0.15)
    # ---- the guardian's great armoured boot and greave (back right), pressing down
    fb = np.array([0.6, 0.3, P + 1.2])
    f.add(Ellipsoid(fb + np.array([0, -0.8, 1.0]), (2.2, 3.4, 1.3)), k=0.3)  # boot foot
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - fb[0]) ** 2 + (Y - fb[1] - 0.8) ** 2) - 2.0, np.maximum(Z - (P + 11.0), (fb[2] + 1.0) - Z)),
               fb + np.array([-2.3, -1.5, 0.9]), fb + np.array([2.3, 3.1, 11.1])), k=0.3)  # greave column
    for z in np.arange(P + 2.0, P + 9.0, 1.2):  # scale plates on the greave
        f.add(Torus(np.array([fb[0], fb[1] + 0.8, z]), (0, 0, 1), 2.05, 0.25), k=0.05)
    for j in range(10):  # flaring armour-skirt hem at the top
        a = j * 2 * math.pi / 10
        p = np.array([fb[0], fb[1] + 0.8, P + 10.5]) + np.array([2.4 * math.cos(a), 2.4 * math.sin(a), 0])
        f.add(Box(p, (0.9, 0.35, 0.9), 0.1, rot_matrix(20, 0, math.degrees(a) + 90)), k=0.1)
    f.add(Ellipsoid(np.array([-5.5, 4.5, P + 0.8]), (1.6, 2.4, 1.0)), k=0.2)  # the other foot's toe
    # ---- the amanojaku pinned flat on its belly under the boot
    bc = np.array([0.5, -2.0, P + 1.0])
    f.add(Ellipsoid(bc, (1.6, 2.2, 1.0), rot_matrix(-8, 0, 0)), k=0.3)  # squat body, pinned at the back
    for sx in (-1, 1):  # kicking legs, sticking up behind
        hp = bc + np.array([sx * 0.8, 1.6, 0.2])
        kn = hp + np.array([sx * 0.8, 1.2, 0.4])
        ft = kn + np.array([sx * 0.2, -0.4, 1.8 + 0.6 * sx])
        f.add(Tube([hp, kn, ft], [0.6, 0.45, 0.4]), k=0.15)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0.1]), (0.4, 0.7, 0.3)), k=0.08)
    # arms splayed, one reaching for the dropped mallet
    sh_r = bc + np.array([-1.3, -1.2, 0.3])
    hd_r = sh_r + np.array([-2.6, -1.6, -0.6])
    f.add(Tube([sh_r, sh_r + np.array([-1.3, -0.4, 0.3]), hd_r], [0.5, 0.42, 0.38]), k=0.15)
    f.add(Sphere(hd_r, 0.42), k=0.08)
    for k_ in range(3):
        f.add(Cone(hd_r, hd_r + np.array([-0.4 + 0.3 * k_, -0.7, -0.2]), 0.22 if rf(0.22) == 0.22 else 0.24, rf(0.15)), k=0.02)
    sh_l = bc + np.array([1.3, -1.2, 0.3])
    hd_l = sh_l + np.array([1.8, -0.8, -0.6])
    f.add(Tube([sh_l, sh_l + np.array([1.0, 0.2, 0.3]), hd_l], [0.5, 0.42, 0.38]), k=0.15)
    f.add(Sphere(hd_l, 0.42), k=0.08)  # pounding the floor
    mp = np.array([-5.0, -6.0, P + 0.45])
    f.add(Tube([mp + np.array([0.9, 0.9, 0]), mp + np.array([-0.8, -0.8, 0])], [0.3, 0.3]), k=0.03)  # mallet handle
    f.add(Tube([mp + np.array([-1.4, -0.2, 0.1]), mp + np.array([-0.2, -1.4, 0.1])], [0.6, 0.6]), k=0.03)  # mallet head
    # big head lifted, grinning defiantly with its tongue out
    hc = bc + np.array([0, -2.6, 1.3])
    f.add(Tube([bc + np.array([0, -1.6, 0.4]), hc + np.array([0, 0.5, -0.5])], [0.6, 0.55]), k=0.2)
    f.add(Sphere(hc, 1.25), k=0.2)
    for sx in (-1, 1):
        f.add(Cone(hc + np.array([sx * 0.6, 0.0, 0.95]), hc + np.array([sx * 0.95, 0.1, 1.6]), 0.3, rf(0.15)), k=0.03)  # stubby horns
        e = hc + np.array([sx * 0.45, -1.1, 0.3])
        f.add(Sphere(e, 0.32), k=0.02)  # bulging eyes
        f.sub(Sphere(e + np.array([0, -0.25, 0.02]), 0.15 if rf(0.15) == 0.15 else 0.17), k=0.02)
    f.add(Sphere(hc + np.array([0, -1.3, -0.05]), 0.28), k=0.06)  # nose
    gr = [hc + np.array([0.85 * math.sin(t), -1.05 * math.cos(t), -0.45 + 0.2 * abs(math.sin(t))]) for t in np.linspace(-1.1, 1.1, 7)]
    f.sub(Tube(gr, [0.14 if rf(0.14) == 0.14 else 0.18] * 7), k=0.02)  # wide grin
    f.add(Tube(spline([hc + np.array([0, -1.05, -0.5]), hc + np.array([0, -1.5, -0.8]), hc + np.array([0.1, -1.7, -1.2])], 2), [0.3, 0.32, 0.32, 0.3, 0.28]), k=0.04)  # tongue stuck out
    for j in range(9):  # wild hair
        a = math.radians(-100 + 25 * j)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.9 + np.array([0, 0.2, 0.7])
        f.add(Cone(p, p + d * 0.9 + np.array([0, 0.3, 0.4]), 0.38, rf(0.22)), k=0.08)
    HEAD_TOP = float(P + 11.4 - H)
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the guardian's greave above the base top."""
    return HEAD_TOP
