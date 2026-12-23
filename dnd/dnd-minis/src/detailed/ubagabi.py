"""Ubagabi, Small, 25 mm base: the old woman's fire of Japanese (Kawachi) folklore, the ghost of an old woman who stole
lamp oil from the Hiraoka shrine, who now flies at night as a fireball with her wrinkled face in the flames. A
fireball with an old woman's grimacing face flares up from beside the shrine's stone lantern, a tail of flame
curling behind it, the oil jar she stole tipped over on the shrine steps.

Built directly as one signed-distance field in the 25 mm frame: two worn shrine steps and a stone lantern (tōrō)
with a firebox and roof; a fireball rising on a curling tail of flame, ringed with flame tongues, with an old
woman's wrinkled face in front: a furrowed brow, squinting eyes, a hooked nose, a toothless grimace and wisps of
hair streaming into the flames; a tipped oil jar with spilt oil.

Base (flagstone): a shrine precinct.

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

META = {"name": "Ubagabi", "diam": 25.0, "size": "S", "height": 14.0, "color": (210, 120, 60)}
TAGS = {"category": "monster", "race": "ubagabi", "creature_type": "undead", "role": "fire ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fireball", "old woman's face", "shrine lantern", "stolen oil"],
        "pose": "flaring up beside a stone lantern"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=11515):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.065))
    G = H + 0.2
    # ---- worn shrine steps
    for j in range(2):
        f.add(Box(np.array([0, 5.5 + 1.6 * j, G + 0.3 + 0.6 * j]), (6.0, 2.4 - 0.8 * j, 0.35 + 0.6 * j), 0.2), k=0.03)
    # ---- stone lantern
    sl = np.array([4.5, 2.0, G])
    f.add(Box(sl + np.array([0, 0, 0.4]), (1.3, 1.3, 0.45), 0.1), k=0.05)
    f.add(Tube([sl + np.array([0, 0, 0.8]), sl + np.array([0, 0, 4.2])], [0.6, 0.5]), k=0.05)
    f.add(Box(sl + np.array([0, 0, 4.4]), (1.0, 1.0, 0.25), 0.05), k=0.05)
    f.add(Box(sl + np.array([0, 0, 5.3]), (0.85, 0.85, 0.7), 0.1), k=0.05)  # firebox
    f.sub(Box(sl + np.array([0, -0.7, 5.3]), (0.45, 0.4, 0.45), 0.05), k=0.02)  # light window
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(X - sl[0]), np.abs(Y - sl[1])) - (1.6 - 1.2 * np.clip((Z - sl[2] - 6.4) / 0.8, 0, 1)),
                                          np.maximum(sl[2] + 6.0 - Z, Z - sl[2] - 7.0)),
               sl + np.array([-1.8, -1.8, 5.9]), sl + np.array([1.8, 1.8, 7.1])), k=0.05)  # roof
    f.add(Sphere(sl + np.array([0, 0, 7.3]), 0.4), k=0.05)  # finial
    # ---- tipped oil jar and spilt oil on the step
    oj = np.array([-3.5, 5.0, G + 1.3])
    ax = _n(np.array([1.0, -0.4, 0.1]))
    f.add(Tube([oj - ax * 0.8, oj + ax * 0.6], [0.8, 0.7]), k=0.2)
    f.add(Tube([oj + ax * 0.6, oj + ax * 1.2], [0.45, 0.5]), k=0.1)
    f.add(Ellipsoid(oj + ax * 2.0 + np.array([0, 0, -0.55]), (1.3, 0.9, 0.4)), k=0.1)  # spilt oil
    # ---- the fireball on a curling tail of flame, rising from beside the lantern
    tb = np.array([2.0, 0.5, G])
    T = spline([tb, tb + np.array([-0.6, -0.4, 2.0]), tb + np.array([0.4, -0.8, 4.0]), tb + np.array([-0.6, -1.4, 6.0]), tb + np.array([-1.5, -1.8, 7.0])], 3)
    f.add(Tube(T, np.linspace(0.6, 1.3, len(T)).tolist()), k=0.3)
    fc = np.array([-2.0, -2.0, G + 9.0])
    f.add(Sphere(fc, 2.0), k=0.5)  # fireball
    for j in range(12):  # flame tongues licking back and up
        a = j * 2 * math.pi / 12
        d = np.array([math.cos(a), 0.6 + 0.2 * math.sin(a), math.sin(a)])
        if d[1] < 0.3 and abs(math.sin(a)) < 0.4 and math.cos(a) < 0:
            pass
        p = fc + _n(np.array([math.cos(a), 0.5, math.sin(a)])) * 1.7
        q = p + _n(np.array([math.cos(a) * 0.6, 1.0, math.sin(a) * 0.6 + 0.6])) * (1.6 + 0.4 * (j % 3))
        f.add(Tube(spline([p, (p + q) / 2 + np.array([0.2 * math.sin(3 * a), 0, 0.2]), q], 2), [0.6, 0.5, 0.42, 0.34, rf(0.25)]), k=0.25)
    # ---- the old woman's face at the front of the fireball
    fa = fc + np.array([0, -1.7, 0])
    f.add(Ellipsoid(fa, (1.3, 0.6, 1.4)), k=0.3)
    for z in (0.55, 0.8):  # furrowed brow
        f.add(Tube([fa + np.array([-0.8, -0.35, z]), fa + np.array([0, -0.5, z + 0.05]), fa + np.array([0.8, -0.35, z])], [0.14 if rf(0.14) == 0.14 else 0.18] * 3), k=0.05)
    for sx in (-1, 1):
        f.sub(Tube([fa + np.array([sx * 0.2, -0.55, 0.25]), fa + np.array([sx * 0.4, -0.6, 0.2]), fa + np.array([sx * 0.65, -0.52, 0.28])], [0.09 if rf(0.09) == 0.09 else 0.12] * 3), k=0.01)  # squinting eyes
        f.add(Ellipsoid(fa + np.array([sx * 0.6, -0.45, -0.35]), (0.3, 0.2, 0.3)), k=0.1)  # sunken cheeks
    f.add(Tube(spline([fa + np.array([0, -0.55, 0.2]), fa + np.array([0, -0.9, -0.1]), fa + np.array([0, -0.75, -0.4])], 2), [0.22, 0.25, 0.24, 0.22, rf(0.2)]), k=0.06)  # hooked nose
    f.sub(Ellipsoid(fa + np.array([0, -0.55, -0.75]), (0.45, 0.25, 0.14 if rf(0.14) == 0.14 else 0.18)), k=0.03)  # toothless grimace
    f.add(Ellipsoid(fa + np.array([0, -0.4, -1.15]), (0.4, 0.25, 0.25)), k=0.1)  # pointed chin
    for j in range(6):  # wisps of hair streaming back into the flames
        a = math.radians(-70 + 28 * j)
        p = fa + np.array([1.1 * math.sin(a), 0.2, 1.0 * math.cos(a) * 0.9])
        f.add(Tube(spline([p, p + np.array([0.4 * math.sin(a), 1.0, 0.5]), p + np.array([0.6 * math.sin(a), 2.0, 0.6])], 2), [0.32, 0.3, 0.28, 0.26, rf(0.22)]), k=0.08)
    HEAD_TOP = float(fc[2] + 3.6 - H)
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
    """Top of the fireball's flames above the base top."""
    return HEAD_TOP
