"""Kuchisake-onna, Medium, 25 mm base: the slit-mouthed woman of Japanese folklore, the vengeful ghost of a woman
whose mouth was slashed from ear to ear, who wanders at dusk with her face hidden behind a mask, stopping lone
passers-by to ask "Am I pretty?", then pulling the mask away to reveal her ruined grin. She stands under a street
lamp in a long coat with a mask pulled down off one ear, her mouth split to her ears in a terrible smile, long
black hair falling to her waist, a huge pair of shears in her hand.

Built directly as one signed-distance field in the 25 mm frame: a tall, slender woman in a long belted trench
coat with lapels, a turned-up collar, buttons and a flared hem over heeled shoes; long straight hair with a
fringe; a pale face with wide staring eyes and a mouth slashed open from ear to ear in a grin full of teeth; a
gauze mask hanging from one ear by its loop; one hand holding out huge tailor's shears, the other at the mask; an
old street lamp on an iron post and a utility pole sign.

Base (cobblestone): a dusk street corner.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Kuchisake-onna", "diam": 25.0, "size": "M", "height": 19.0, "color": (150, 130, 120)}
TAGS = {"category": "monster", "race": "kuchisake_onna", "creature_type": "undead", "role": "vengeful ghost",
        "weapons": ["shears"], "gear": ["surgical mask"], "armor": "none",
        "features": ["slit mouth", "long coat", "long black hair"],
        "pose": "standing under a street lamp, mask pulled down, shears held out"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=4343):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.07))
    G = H + 0.2
    # ---- old street lamp on an iron post
    lp = np.array([-6.5, 5.0])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - lp[0]) ** 2 + (Y - lp[1]) ** 2) - (1.1 - 0.4 * np.clip((Z - G) / 1.2, 0, 1)), np.maximum(Z - (G + 1.2), (G - 0.5) - Z)),
               (lp[0] - 1.3, lp[1] - 1.3, G - 0.6), (lp[0] + 1.3, lp[1] + 1.3, G + 1.3)), k=0.1)  # post foot
    top = np.array([lp[0], lp[1], G + 17.0])
    f.add(Tube([np.array([lp[0], lp[1], G + 1.0]), top], [0.5, 0.4]), k=0.1)  # post
    arm = spline([top, top + np.array([1.2, -0.6, 0.9]), top + np.array([2.6, -1.6, 0.4])], 3)
    f.add(Tube(arm, [0.4] * len(arm)), k=0.05)
    lh = arm[-1] + np.array([0, 0, -1.0])
    f.add(Tube([arm[-1], lh + np.array([0, 0, 0.5])], [0.3, 0.3]), k=0.03)
    f.add(Cone(lh + np.array([0, 0, 0.3]), lh + np.array([0, 0, -0.7]), 0.4, 1.4), k=0.05)  # lamp shade
    f.add(Sphere(lh + np.array([0, 0, -0.8]), 0.55), k=0.05)  # bulb
    f.add(Box(np.array([lp[0] + 0.5, lp[1], G + 9.0]), (0.15 if rf(0.15) == 0.15 else 0.3, 1.0, 1.8), 0.05), k=0.03)  # sign plate
    # ---- the woman in a long coat
    c = np.array([0.8, -0.5])
    for sx in (-1, 1):  # legs and heeled shoes
        ft = np.array([c[0] + sx * 0.6, c[1] - 0.2 * sx, G])
        f.add(Tube([ft + np.array([0, 0.1, 0.6]), ft + np.array([0, 0.1, 4.0])], [0.38, 0.45]), k=0.15)
        f.add(Ellipsoid(ft + np.array([0, -0.5, 0.35]), (0.42, 0.9, 0.35)), k=0.1)
        f.add(Tube([ft + np.array([0, 0.25, 0.0]), ft + np.array([0, 0.25, 0.6])], [0.25 if rf(0.25) == 0.25 else 0.3] * 2), k=0.05)  # heel
    f.add(Dress((c[0], c[1], G), 1.35, 1.15, G + 9.5, G + 2.6, flare=0.18, folds=(0.22, 9), hem_amp=0.15, bead=0.3, seed=seed), k=0.2)  # coat skirt
    tc = np.array([c[0], c[1], G + 11.0])
    f.add(Ellipsoid(tc, (1.45, 1.05, 2.0)), k=0.6)  # torso
    f.add(Torus(np.array([c[0], c[1], G + 9.6]), (0, 0, 1), 1.35, 0.3), k=0.15)  # belt
    f.add(Box(np.array([c[0] + 0.3, c[1] - 1.35, G + 9.6]), (0.4, 0.15 if rf(0.15) == 0.15 else 0.3, 0.35), 0.05), k=0.03)  # buckle
    for sx in (-1, 1):  # lapels
        f.add(Tube([tc + np.array([sx * 0.9, -0.85, 1.6]), tc + np.array([sx * 0.25, -1.05, -0.3]), tc + np.array([sx * 0.2, -1.0, -1.2])], [0.3, 0.28, 0.26]), k=0.1)
    for z in (-0.4, 0.6):
        f.add(Sphere(tc + np.array([0.5, -1.05, z]), 0.22), k=0.03)  # buttons
    for sx in (-1, 1):  # turned-up collar
        f.add(Ellipsoid(tc + np.array([sx * 0.7, -0.2, 2.1]), (0.4, 0.7, 0.55)), k=0.15)
    # arms: right holds out huge shears, left hand at the hanging mask
    hands = []
    for sx in (-1, 1):
        sh = tc + np.array([sx * 1.45, 0, 1.4])
        if sx < 0:
            el = sh + np.array([-0.6, -0.9, -1.6])
            hd = el + np.array([-0.2, -1.9, 0.3])
        else:
            el = sh + np.array([0.6, -0.6, -1.4])
            hd = el + np.array([-0.6, -0.8, 1.5])
        f.add(Tube([sh, el, hd], [0.55, 0.48, 0.38]), k=0.25)
        f.add(Torus(el + (hd - el) * 0.75, _n(hd - el), 0.45, 0.15 if rf(0.15) == 0.15 else 0.18), k=0.05)  # cuff
        f.add(Sphere(hd, 0.33), k=0.1)
        hands.append(hd)
    # huge tailor's shears, open
    sp = hands[0]
    piv = sp + np.array([0, -1.3, 0.1])
    for s in (-1, 1):
        d = _n(np.array([0.2 * s, -1.0, 0.15 * s]))
        f.add(Func(lambda X, Y, Z, d=d: np.maximum(np.maximum(
            np.abs((X - piv[0]) * 0 + (Z - piv[2]) - d[2] / -d[1] * -(Y - piv[1])) - 0.3,
            np.abs((X - piv[0]) - d[0] / -d[1] * -(Y - piv[1])) - 0.3 - 0.12 * np.clip(1 + (Y - piv[1]) / 2.8, 0, 1)),
            np.maximum(Y - piv[1], (piv[1] - 2.8) - Y)),
            piv - np.array([1.5, 3.8, 1.5]), piv + np.array([1.5, 0.1, 1.5])), k=0.03)  # blade
        f.add(Torus(piv + np.array([0.15 * s, 0.9, 0.3 * s]), (1, 0, 0), 0.5, 0.2 if rf(0.2) == 0.2 else 0.22), k=0.04)  # finger loops
    f.add(Sphere(piv, 0.35), k=0.03)
    # ---- the head: long hair with a fringe, pale face, slit mouth
    hc = tc + np.array([0, -0.3, 3.4])
    f.add(Tube([tc + np.array([0, 0, 1.8]), hc + np.array([0, 0.2, -0.8])], [0.5, 0.45]), k=0.2)
    f.add(Ellipsoid(hc, (1.0, 1.1, 1.3)), k=0.2)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.38, -0.95, 0.2])
        f.add(Sphere(e, 0.25), k=0.03)  # staring eyes
        f.sub(Sphere(e + np.array([0, -0.2, 0]), 0.13 if rf(0.13) == 0.13 else 0.15), k=0.02)
    f.add(Cone(hc + np.array([0, -1.0, 0.1]), hc + np.array([0, -1.2, -0.25]), 0.18, rf(0.2)), k=0.06)
    # the slit grin from ear to ear
    gr = lambda t: hc + np.array([0.95 * math.sin(t), -1.05 * math.cos(t) + 0.05, -0.55 + 0.35 * abs(math.sin(t)) ** 1.5])
    G_ = [gr(t) for t in np.linspace(-1.35, 1.35, 9)]
    f.sub(Tube(G_, [0.18, 0.2, 0.22, 0.24, 0.26, 0.24, 0.22, 0.2, 0.18]), k=0.04)
    for t in np.linspace(-0.9, 0.9, 7):
        p = gr(t)
        f.add(Cone(p + np.array([0, 0, 0.17]), p + np.array([0, -0.05, -0.05]), 0.14 if rf(0.14) == 0.14 else 0.15, rf(0.1)), k=0.01)  # teeth
    # the gauze mask hanging from her left ear
    ear = hc + np.array([1.0, 0, 0])
    f.add(Tube([ear + np.array([0, -0.1, 0.1]), ear + np.array([0.2, -0.5, -1.5])], [0.17 if rf(0.17) == 0.17 else 0.2] * 2), k=0.03)  # loop
    f.add(Box(ear + np.array([0.35, -0.75, -2.2]), (0.25, 0.75, 0.65), 0.15, rot_matrix(0, 0, 35)), k=0.05)  # mask
    # long straight black hair with a fringe
    for j in range(15):
        a = math.radians(-155 + 310 * j / 14)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.85 + np.array([0, 0.1, 0.7])
        front = abs(a) > math.radians(115)
        if front:
            continue
        drop = 5.5 if abs(a) < math.radians(80) else 3.8
        Q = spline([p, p + d * 0.5 + np.array([0, 0.15, -1.3]), p + d * 0.7 + np.array([0, 0.3, -drop])], 2)
        f.add(Tube(Q, [0.42, 0.42, 0.4, 0.38, 0.35]), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.6, 0.85]), (1.05, 0.55, 0.4)), k=0.15)  # straight-cut fringe
    HEAD_TOP = float(top[2] + 1.0 - H)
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the street lamp above the base top."""
    return HEAD_TOP
