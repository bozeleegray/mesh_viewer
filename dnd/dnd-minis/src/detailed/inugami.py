"""Inugami, Medium, 25 mm base: the dog god of Japanese folklore (Shikoku, Kyushu), a vengeful dog spirit made by a
cruel sorcery and kept by an inugami-mochi family in a jar, to be sent out to possess and curse their enemies. The
spirit bursts out of its broken, rope-bound earthenware jar in a household shrine room, a gaunt, snarling hound
with its body trailing away into a wisp of spirit-mist, paper ofuda talismans torn and fluttering round it.

Built directly as one signed-distance field in the 25 mm frame: a fat earthenware jar on a low stand, its lid
knocked off, cracked open with shards, bound with a rope and hung with torn ofuda talismans; a lean, ribbed
spectral hound rising out of it on a curling wisp, forelegs clawing forward, a snarling muzzle with bared fangs,
pricked ears, a ruff; a toppled offering tray and spilt rice balls.

Base (flagstone): a shrine-room floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Inugami", "diam": 25.0, "size": "M", "height": 18.0, "color": (190, 180, 160)}
TAGS = {"category": "monster", "race": "inugami", "creature_type": "undead", "role": "familiar spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["spectral hound", "broken jar", "ofuda talismans", "spirit wisp"],
        "pose": "bursting out of a jar, forelegs clawing forward"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3939):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- low stand and the fat earthenware jar
    jc = np.array([1.0, 3.5])
    f.add(Box(np.array([jc[0], jc[1], G + 0.4]), (3.6, 3.6, 0.6), 0.2), k=0.05)  # stand
    S = G + 1.0
    J = np.array([jc[0], jc[1], S + 2.6])
    f.add(Ellipsoid(J, (3.0, 3.0, 2.8)), k=0.1)  # body
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - J[0]) ** 2 + (Y - J[1]) ** 2) - 1.9, np.maximum(Z - (J[2] + 3.4), (J[2] + 1.8) - Z)),
               J + np.array([-2.1, -2.1, 1.6]), J + np.array([2.1, 2.1, 3.6])), k=0.3)  # neck
    f.sub(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - J[0]) ** 2 + (Y - J[1]) ** 2) - 1.3, (J[2] + 1.0) - Z),
               J + np.array([-1.5, -1.5, 0.8]), J + np.array([1.5, 1.5, 4.0])), k=0.1)  # mouth hollow
    f.add(Torus(J + np.array([0, 0, 3.4]), (0, 0, 1), 1.75, 0.35), k=0.1)  # lip
    f.sub(Box(J + np.array([0.2, -2.6, 1.7]), (1.5, 1.2, 1.4), 0.1, rot_matrix(0, 20, 10)), k=0.1)  # broken out front
    f.add(Torus(J + np.array([0, 0, 0.9]), (0, 0, 1), 2.85, 0.32), k=0.1)  # binding rope
    for (dx, dy, yaw) in ((-6.2, -3.5, 30), (-4.8, -6.5, 70), (5.5, -5.0, -20)):  # shards
        f.add(Box(np.array([dx, dy, G + 0.3]), (0.9, 0.6, 0.35), 0.1, rot_matrix(0, 10, yaw)), k=0.05)
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(Z - (G + 0.45)) - 0.35, np.sqrt((X - 6.0) ** 2 + (Y - 2.8) ** 2) - 1.8),
                                          -(np.sqrt((X - 6.0) ** 2 + (Y - 2.8) ** 2 + (Z - (G + 1.5)) ** 2) - 1.5)),
               (3.8, 0.6, G - 0.1), (8.2, 5.0, G + 1.0)), k=0.05)  # knocked-off lid
    # ofuda talismans hanging from the rope, torn
    for a in (-120, -80, -40, -160):
        r = math.radians(a)
        p = J + np.array([3.05 * math.cos(r), 3.05 * math.sin(r), 0.5])
        out = np.array([math.cos(r), math.sin(r), 0])
        f.add(Box(p + out * 0.1 + np.array([0, 0, -1.1]), (0.55, 0.32, 1.1), 0.05, rot_matrix(0, 0, a + 90)), k=0.05)
    # ---- the spectral hound bursting out on a wisp of spirit-mist
    W = spline([J + np.array([0, 0, 1.5]), J + np.array([0.3, -0.5, 4.0]), J + np.array([-0.4, -1.6, 6.0]), J + np.array([0, -3.0, 7.2])], 4)
    f.add(Displace(Tube(W, np.linspace(1.4, 1.7, len(W)).tolist()), lambda X, Y, Z: 0.15 * nz(X * 2, Y * 2, Z * 2), 0.2), k=0.6)  # wisp tail
    bc = J + np.array([0, -3.6, 7.4])
    f.add(Ellipsoid(bc, (1.7, 2.4, 1.6), rot_matrix(-25, 0, 0)), k=0.6)  # lean chest
    for z in (-0.4, 0.1, 0.6):  # ribs
        f.add(Tube([bc + np.array([-1.4, 0.4, z - 0.3]), bc + np.array([0, -0.2, z - 1.4]), bc + np.array([1.4, 0.4, z - 0.3])], [0.2, 0.22, 0.2]), k=0.15)
    for j in range(9):  # ruff
        a = math.radians(-100 + 25 * j)
        p = bc + np.array([1.5 * math.sin(a), -1.4, 1.0 + 0.6 * math.cos(a)])
        f.add(Cone(p, p + np.array([0.5 * math.sin(a), 0.6, 0.15 + 0.25 * math.cos(a)]), 0.5, rf(0.3)), k=0.2)
    # forelegs clawing forward
    for sx in (-1, 1):
        sh = bc + np.array([sx * 1.2, -1.4, -0.6])
        el = sh + np.array([sx * 0.4, -1.4, -0.2 + (0.8 if sx > 0 else -0.6)])
        pw = el + np.array([0, -1.6, -1.2 if sx < 0 else 0.2])
        f.add(Tube([sh, el, pw], [0.75, 0.5, 0.42]), k=0.25)
        for k_ in range(4):
            d = _n(np.array([0.25 * (k_ - 1.5), -1.0, -0.7]))
            f.add(Cone(pw, pw + d * 0.9, 0.2 if rf(0.2) == 0.2 else 0.22, rf(0.15)), k=0.04)
    # head, snarling
    hc = bc + np.array([0, -2.6, 1.6])
    f.add(Tube([bc + np.array([0, -1.2, 0.8]), hc], [1.1, 0.95]), k=0.4)
    f.add(Ellipsoid(hc, (1.1, 1.2, 1.05)), k=0.3)
    mz = hc + np.array([0, -1.9, -0.25])
    f.add(Cone(hc + np.array([0, -0.6, 0]), mz, 0.85, 0.5), k=0.25)  # muzzle
    f.add(Sphere(mz + np.array([0, -0.15, 0.2]), 0.32), k=0.05)  # nose
    f.add(Cone(hc + np.array([0, -0.5, -0.65]), mz + np.array([0, 0.1, -0.8]), 0.5, 0.32), k=0.15)  # lower jaw, dropped
    f.sub(Box(mz + np.array([0, 0.5, -0.45]), (0.7, 1.0, 0.2), 0.08, rot_matrix(-15, 0, 0)), k=0.05)  # gape
    for sx in (-1, 1):
        f.add(Cone(mz + np.array([sx * 0.3, 0.2, -0.15]), mz + np.array([sx * 0.3, 0.2, -0.65]), 0.2 if rf(0.2) == 0.2 else 0.22, rf(0.12)), k=0.02)  # fangs
        f.add(Cone(hc + np.array([sx * 0.7, 0.3, 0.6]), hc + np.array([sx * 1.1, 0.6, 2.0]), 0.5, rf(0.2)), k=0.12)  # pricked ears
        f.add(Ellipsoid(hc + np.array([sx * 0.55, -0.85, 0.35]), (0.3, 0.2, 0.15 if rf(0.15) == 0.15 else 0.2), rot_matrix(0, sx * 20, 0)), k=0.04)  # slanted eyes
        for t in range(2):  # snarl wrinkles on the muzzle
            f.add(Tube([hc + np.array([sx * 0.3, -0.9 - 0.35 * t, 0.65 - 0.1 * t]), hc + np.array([sx * 0.7, -1.0 - 0.35 * t, 0.3 - 0.1 * t])], [0.15 if rf(0.15) == 0.15 else 0.18] * 2), k=0.05)
    HEAD_TOP = float(hc[2] + 2.2 - H)
    # ---- toppled offering tray and spilt rice balls
    tr = np.array([-6.0, 3.5, G])
    f.add(Box(tr + np.array([0, 0, 0.6]), (1.6, 1.6, 0.25), 0.1, rot_matrix(30, 0, 20)), k=0.05)
    for (dx, dy) in ((0.5, -2.2), (-1.2, -1.8), (1.6, -1.0)):
        f.add(Ellipsoid(tr + np.array([dx, dy, 0.45]), (0.55, 0.45, 0.55)), k=0.05)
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
    """Top of the hound's ears above the base top."""
    return HEAD_TOP
