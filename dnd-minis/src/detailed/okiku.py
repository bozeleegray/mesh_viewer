"""Okiku, Medium, 25 mm base: the plate-counting ghost of the Bancho Sarayashiki ghost story, a servant girl thrown
down a well after being falsely blamed for losing one of her master's ten precious plates, who rises from the well
each night counting "one... two..." up to nine, then shrieks at the missing tenth. She rises from the well mouth
waist-up, pale and drooping, long wet hair hanging over her face, one hand holding a stack of plates, the other
lifting a single plate to count it, nine plates scattered and stacked on the well curb.

Built directly as one signed-distance field in the 25 mm frame: a round stone well curb with fitted blocks and a
rim, a wooden lid pushed aside, a bucket; Okiku rising from the shaft: a drooping kimono with wide sleeves, a long
fall of wet hair over her bowed face, thin hands, a stack of plates on one forearm and one plate held up; plates on
the curb.

Base (flagstone): a samurai mansion garden.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Okiku", "diam": 25.0, "size": "M", "height": 15.0, "color": (205, 205, 200)}
TAGS = {"category": "monster", "race": "okiku", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["plates"], "armor": "none",
        "features": ["ghost", "well", "counting plates", "long wet hair"],
        "pose": "rising from a well counting plates"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _plate(f, c, n, r=1.0):
    """A shallow plate centred c with normal n."""
    f.add(Torus(c, n, r - 0.2, 0.3), k=0.1)
    f.add(Func(lambda X, Y, Z, c=c, n=_n(n): np.maximum(np.abs((X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2]) - 0.3,
                                                       np.sqrt(np.maximum((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Z - c[2]) ** 2 - ((X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2]) ** 2, 0)) - (r - 0.1)),
               c - r - 0.4, c + r + 0.4), k=0.1)


def build(seed=11717):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.068))
    G = H + 0.2
    # ---- round stone well curb
    wc = np.array([0.0, 1.5])
    RW, TW = 4.6, G + 3.2

    def curb(X, Y, Z):
        r = np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2)
        return np.maximum(np.maximum(r - RW, (RW - 1.3) - r), np.maximum(Z - TW, (G - 0.5) - Z))

    f.add(Func(curb, (wc[0] - RW - 0.2, wc[1] - RW - 0.2, G - 0.6), (wc[0] + RW + 0.2, wc[1] + RW + 0.2, TW + 0.1)), k=0.05)
    f.add(Torus(np.array([wc[0], wc[1], TW]), (0, 0, 1), RW - 0.65, 0.55), k=0.1)  # rim
    f.sub(Torus(np.array([wc[0], wc[1], G + 1.6]), (0, 0, 1), RW + 0.05, 0.15 if rf(0.15) == 0.15 else 0.2), k=0.02)  # block course
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2) - (RW - 1.2), np.maximum(Z - (G + 1.4), (G - 0.5) - Z)),
               (wc[0] - RW, wc[1] - RW, G - 0.6), (wc[0] + RW, wc[1] + RW, G + 1.5)), k=0.05)  # dark water plug
    f.add(Box(np.array([wc[0] + 5.0, wc[1] + 3.8, G + 0.4]), (2.6, 2.4, 0.4), 0.08, rot_matrix(0, 0, 25)), k=0.03)  # lid pushed aside
    for x in (-1.2, 0.0, 1.2):
        f.add(Box(np.array([wc[0] + 5.0, wc[1] + 3.8, G + 0.85]) + np.array([x * math.cos(0.44), x * math.sin(0.44), 0]), (0.2, 2.3, 0.12), 0.03, rot_matrix(0, 0, 25)), k=0.01)  # lid battens
    bk = np.array([-6.0, -3.5, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bk[0]) ** 2 + (Y - bk[1]) ** 2) - (1.1 + 0.12 * (Z - bk[2])), np.maximum(Z - (bk[2] + 2.0), (bk[2] - 0.4) - Z)),
               bk - np.array([1.5, 1.5, 0.5]), bk + np.array([1.5, 1.5, 2.1])), k=0.05)  # bucket
    for z in (0.5, 1.5):
        f.add(Torus(bk + np.array([0, 0, z]), (0, 0, 1), 1.2 + 0.12 * z, 0.18), k=0.02)
    # ---- Okiku rising waist-up from the shaft
    c = np.array([wc[0] - 0.3, wc[1] - 0.8])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c[0]) ** 2 / 1.9 ** 2 + (Y - c[1]) ** 2 / 1.6 ** 2) * 1.6 - 1.6, np.maximum(Z - (G + 6.5), (G + 1.0) - Z)),
               (c[0] - 2.2, c[1] - 2.0, G + 0.9), (c[0] + 2.2, c[1] + 2.0, G + 6.6)), k=0.3)  # drooping kimono column
    tc = np.array([c[0], c[1] - 0.2, G + 7.2])
    f.add(Ellipsoid(tc, (1.45, 1.05, 1.5), rot_matrix(15, 0, 0)), k=0.5)
    for sx in (-1, 1):
        f.add(Tube([tc + np.array([sx * 0.6, -0.8, 1.1]), tc + np.array([-sx * 0.2, -1.05, -0.2])], [0.22, 0.22]), k=0.08)  # collar
    # arms in drooping sleeves: left forearm carries a stack of plates, right lifts one plate
    sh_l = tc + np.array([1.4, 0, 0.8])
    el_l = sh_l + np.array([0.5, -1.0, -1.2])
    hd_l = el_l + np.array([-0.5, -1.2, 0.1])
    f.add(Tube([sh_l, el_l], [0.6, 0.55]), k=0.2)
    f.add(Ellipsoid(el_l + np.array([0.1, 0.3, -0.9]), (0.6, 0.8, 1.3)), k=0.3)  # drooping sleeve
    f.add(Tube([el_l, hd_l], [0.32, 0.3]), k=0.1)
    for j in range(4):  # stack of plates
        _plate(f, hd_l + np.array([-0.1, -0.2, 0.35 + 0.42 * j]), (0, 0, 1), 1.05)
    sh_r = tc + np.array([-1.4, 0, 0.8])
    el_r = sh_r + np.array([-0.7, -1.0, -0.6])
    hd_r = el_r + np.array([0.3, -0.8, 1.4])
    f.add(Tube([sh_r, el_r], [0.6, 0.55]), k=0.2)
    f.add(Ellipsoid(el_r + np.array([-0.1, 0.3, -0.9]), (0.6, 0.8, 1.3)), k=0.3)
    f.add(Tube([el_r, hd_r], [0.32, 0.3]), k=0.1)
    _plate(f, hd_r + np.array([0.1, -0.45, 0.4]), (0, 1, 0.3), 1.1)  # the plate being counted
    # bowed head under a long fall of wet hair
    hc = tc + np.array([0, -0.6, 2.3])
    f.add(Tube([tc + np.array([0, 0, 1.2]), hc + np.array([0, 0.2, -0.6])], [0.42, 0.4]), k=0.2)
    f.add(Ellipsoid(hc, (0.95, 1.05, 1.15), rot_matrix(20, 0, 0)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, 0.1, 0.4]), (1.1, 1.0, 0.85)), k=0.15)  # crown of hair
    for j in range(14):
        a = math.radians(-170 + 340 * j / 13)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.95 + np.array([0, 0.05, 0.4])
        front = abs(a) > math.radians(110)
        L = 4.0 if front else 4.8
        Q = spline([p, p + d * 0.5 + np.array([0, -0.4 if front else 0.2, -1.2]), p + d * 0.6 + np.array([0, -0.6 if front else 0.4, -L])], 2)
        f.add(Tube(Q, [0.4, 0.38, 0.36, 0.34, 0.32]), k=0.15)
    HEAD_TOP = float(hc[2] + 1.4 - H)
    # ---- plates scattered and stacked on the well curb
    for j, a in enumerate((-150, -110, -60, 150)):
        r = math.radians(a)
        p = np.array([wc[0] + (RW - 0.6) * math.cos(r), wc[1] + (RW - 0.6) * math.sin(r), TW + 0.75])
        _plate(f, p, (0.2 * math.cos(r), 0.2 * math.sin(r), 1.0), 0.95)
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
    """Top of her head above the base top."""
    return HEAD_TOP
