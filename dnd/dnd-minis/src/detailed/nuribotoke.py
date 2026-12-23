"""Nuribotoke, Medium, 25 mm base: the lacquered buddha of Japanese folklore (Sawaki Suushi), a yokai that bursts out
of a family's neglected household Buddhist altar at night: a pot-bellied figure the colour of black lacquer, with a
catfish-like tail, whose eyeballs dangle out of their sockets on long stalks, swinging as it moves. It leans out of
the open doors of a butsudan altar cabinet, arms spread, eyes dangling down to its chest, a tail curling out behind,
the altar's offerings knocked askew.

Built directly as one signed-distance field in the 25 mm frame: a butsudan cabinet on a low stand with two open
doors, a stepped interior, a curved roof cornice; the nuribotoke: a smooth, pot-bellied black body, short arms
spread with stubby fingers, a bald round head with empty sockets and two eyeballs hanging down on long optic stalks,
a wide grinning mouth, a fish-like tail with fins curling out of the cabinet; a candle stand, an incense burner, a
rice offering bowl and a bell knocked over.

Base (flagstone): a tatami room.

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

META = {"name": "Nuribotoke", "diam": 25.0, "size": "M", "height": 17.0, "color": (40, 40, 45)}
TAGS = {"category": "monster", "race": "nuribotoke", "creature_type": "undead", "role": "altar yokai",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["black lacquer body", "dangling eyeballs", "fish tail", "butsudan altar"],
        "pose": "leaning out of a household altar, eyes dangling"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=10707):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.07))
    G = H + 0.2
    # ---- butsudan cabinet on a low stand
    bc = np.array([0.0, 3.5])
    f.add(Box(np.array([bc[0], bc[1], G + 0.6]), (4.6, 3.0, 0.6), 0.1), k=0.03)  # stand
    S0 = G + 1.2
    f.add(Box(np.array([bc[0], bc[1] + 0.5, S0 + 6.0]), (4.0, 2.4, 6.0), 0.1), k=0.03)  # cabinet
    f.sub(Box(np.array([bc[0], bc[1] - 0.4, S0 + 6.3]), (3.3, 2.0, 5.3), 0.1), k=0.05)  # open interior
    for j in range(3):  # stepped altar tiers inside
        f.add(Box(np.array([bc[0], bc[1] + 1.4 - 0.5 * j, S0 + 1.4 + 1.2 * j]), (3.3, 0.6, 0.15 + 0.6 * j), 0.05), k=0.02)
    f.add(Box(np.array([bc[0], bc[1] + 0.3, S0 + 12.3]), (4.6, 2.8, 0.45), 0.1), k=0.03)  # cornice
    f.add(Box(np.array([bc[0], bc[1] + 0.3, S0 + 12.9]), (4.0, 2.4, 0.3), 0.1), k=0.03)
    for sx in (-1, 1):  # open doors swung out
        hinge = np.array([bc[0] + sx * 4.0, bc[1] - 1.9, S0 + 6.0])
        f.add(Box(hinge + np.array([sx * 1.2, -1.4, 0]), (0.38, 1.9, 5.6), 0.05, rot_matrix(0, 0, sx * 40)), k=0.02)
        f.add(Box(hinge + np.array([sx * 1.25, -1.45, 0]), (0.45, 1.6, 4.6), 0.05, rot_matrix(0, 0, sx * 40)), k=0.01)  # door panel frame
    # ---- the nuribotoke leaning out of the altar
    tc = np.array([bc[0], bc[1] - 2.2, S0 + 5.6])
    f.add(Ellipsoid(tc, (2.4, 2.0, 2.6), rot_matrix(-15, 0, 0)), k=0.6)  # pot belly
    f.add(Ellipsoid(tc + np.array([0, -0.9, -0.7]), (1.9, 1.3, 1.6)), k=0.5)  # sagging belly front
    for sx in (-1, 1):  # short arms spread, stubby fingers
        sh = tc + np.array([sx * 2.1, -0.4, 1.4])
        hd = sh + np.array([sx * 2.0, -1.4, 0.8])
        f.add(Tube([sh, sh + np.array([sx * 1.0, -0.5, -0.2]), hd], [0.8, 0.65, 0.55]), k=0.3)
        f.add(Sphere(hd, 0.6), k=0.12)
        for k_ in range(3):
            d = _n(np.array([sx * 0.6, -1.0, 0.3 * (k_ - 1)]))
            f.add(Cone(hd, hd + d * 0.8, 0.3, rf(0.22)), k=0.04)
    hc = tc + np.array([0, -1.2, 3.2])
    f.add(Tube([tc + np.array([0, -0.4, 2.0]), hc + np.array([0, 0.3, -0.8])], [1.1, 1.0]), k=0.4)
    f.add(Sphere(hc, 1.5), k=0.3)  # bald round head
    for sx in (-1, 1):
        so = hc + np.array([sx * 0.6, -1.25, 0.3])
        f.sub(Sphere(so, 0.4), k=0.05)  # empty sockets
        eye = so + np.array([sx * 0.4, -1.4, -2.4])
        f.add(Tube(spline([so, so + np.array([sx * 0.1, -0.8, -0.6]), eye + np.array([0, 0.1, 0.45])], 2), [0.3, 0.28, 0.28, 0.28, 0.3]), k=0.04)  # optic stalks
        f.add(Sphere(eye, 0.55), k=0.04)  # dangling eyeball
        f.sub(Sphere(eye + np.array([0, -0.48, 0.0]), 0.2), k=0.02)  # pupil
    gr = [hc + np.array([1.0 * math.sin(t), -1.35 * math.cos(t), -0.6 + 0.25 * abs(math.sin(t))]) for t in np.linspace(-1.1, 1.1, 7)]
    f.sub(Tube(gr, [0.16 if rf(0.16) == 0.16 else 0.18] * 7), k=0.02)  # wide grin
    # fish-like tail curling out of the cabinet's side
    T = spline([tc + np.array([0.5, 1.5, -1.5]), np.array([bc[0] + 3.6, bc[1] - 1.0, S0 + 2.2]), np.array([bc[0] + 5.8, bc[1] - 3.0, S0 + 1.6]),
                np.array([bc[0] + 6.8, bc[1] - 5.2, S0 + 2.8])], 3)
    f.add(Tube(T, np.linspace(1.1, 0.5, len(T)).tolist()), k=0.3)
    tp = T[-1]
    for s in (-1, 1):
        f.add(Ellipsoid(tp + np.array([0.3, -0.4, s * 0.9]), (0.35, 0.8, 1.1), rot_matrix(s * 30, 0, 0)), k=0.1)  # tail fin lobes
    f.add(Ellipsoid(T[len(T) // 2] + np.array([0, 0, 0.9]), (0.3, 0.9, 0.7)), k=0.1)  # dorsal fin
    HEAD_TOP = float(S0 + 13.1 - H)
    # ---- knocked-over offerings
    cs = np.array([-6.5, -2.5, G])
    f.add(Cone(cs, cs + np.array([0, 0, 0.5]), 0.9, 0.6), k=0.03)
    f.add(Tube([cs + np.array([0, 0, 0.4]), cs + np.array([0, 0, 2.6])], [0.3, 0.3]), k=0.02)  # candle stand
    f.add(Tube([cs + np.array([0, 0, 2.6]), cs + np.array([0, 0, 3.6])], [0.42, 0.42]), k=0.02)
    ib = np.array([-4.0, -6.5, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - ib[0]) ** 2 + (Y - ib[1]) ** 2 + (Z - ib[2] - 0.7) ** 2) - 1.0, Z - (ib[2] + 1.2)), ib - 1.4, ib + 1.6), k=0.05)  # incense burner
    for k_ in range(3):
        f.add(Tube([ib + np.array([-0.3 + 0.3 * k_, 0, 1.3]), ib + np.array([-0.4 + 0.35 * k_, 0.1, 2.8])], [0.25 if rf(0.25) == 0.25 else 0.3] * 2), k=0.02)  # incense sticks
    rb = np.array([4.5, -6.5, G + 0.6])
    f.add(Ellipsoid(rb, (1.0, 1.0, 0.6), rot_matrix(0, 60, 20)), k=0.05)  # toppled rice bowl
    f.add(Ellipsoid(rb + np.array([0.8, -0.6, -0.4]), (0.9, 0.7, 0.25)), k=0.1)  # spilt rice
    bl = np.array([6.5, -1.5, G + 0.7])
    f.add(Ellipsoid(bl, (0.9, 0.9, 0.7)), k=0.05)  # rin bell
    f.add(Torus(bl + np.array([0, 0, 0.4]), (0, 0, 1), 0.7, 0.18 if rf(0.18) == 0.18 else 0.22), k=0.02)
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
    """Top of the altar cabinet above the base top."""
    return HEAD_TOP
