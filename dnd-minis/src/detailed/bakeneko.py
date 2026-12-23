"""Bakeneko, Small, 25 mm base: the monster cat of Japanese folklore, a house cat grown old and large that gains
uncanny powers: it walks on its hind legs, licks the lamp oil, and dances at night with a tenugui towel tied on its
head. It dances on its hind legs on the tatami beside a toppled andon lamp, a cloth tied over its head, one paw
raised beckoning and the other swinging a fan, its tail curling up, a ghostly will-o'-the-wisp flame floating by.

Built directly as one signed-distance field in the 25 mm frame: tatami floor; the cat standing up on its hind legs
mid-dance: a long furry body, a round head with pointed ears poking through a tied tenugui towel with a knot, big
round eyes with slit pupils, a whiskered muzzle with a little grin, a raised beckoning paw, a folding fan in the
other paw, a long curling tail; a toppled andon lamp with a spilt oil dish; a floating flame (onibi) on a wisp.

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

META = {"name": "Bakeneko", "diam": 25.0, "size": "S", "height": 13.0, "color": (200, 170, 120)}
TAGS = {"category": "monster", "race": "bakeneko", "creature_type": "monstrosity", "role": "monster cat",
        "weapons": [], "gear": ["tenugui", "fan"], "armor": "none",
        "features": ["cat on hind legs", "towel on head", "dancing"],
        "pose": "dancing on its hind legs with a towel on its head"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _cyl(c, r, z0, z1):
    return Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.maximum(Z - z1, z0 - Z)),
                (c[0] - r - 0.1, c[1] - r - 0.1, z0 - 0.1), (c[0] + r + 0.1, c[1] + r + 0.1, z1 + 0.1))


def build(seed=10505):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), config.vox(0.058))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- round tatami floor with seams
    f.add(_cyl((0, 0), R_top - 1.2, G - 0.7, G + 0.5), k=0.1)
    for x in (-3.5, 3.5):
        f.sub(Box(np.array([x, 0, G + 0.5]), (0.25, 11, 0.2), 0.05), k=0.03)
    T = G + 0.5
    # ---- the cat dancing on its hind legs
    c = np.array([-0.5, 0.0])
    for (sx, dy, lift) in ((-1, -0.6, 0.0), (1, 0.6, 0.8)):  # hind legs, one lifted mid-step
        ft = np.array([c[0] + sx * 0.9, c[1] + dy, T + lift])
        kn = np.array([c[0] + sx * 1.1, c[1] + dy - 0.8, T + 2.0 + lift * 0.5])
        hp = np.array([c[0] + sx * 0.7, c[1] + 0.3, T + 3.6])
        f.add(Tube([hp, kn, ft + np.array([0, 0.4, 0.4])], [0.85, 0.55, 0.4]), k=0.25)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0.25]), (0.45, 0.9, 0.3)), k=0.1)  # long hind paw
    f.add(Ellipsoid(np.array([c[0], c[1] + 0.3, T + 3.8]), (1.3, 1.1, 1.0)), k=0.4)  # haunches
    tc = np.array([c[0], c[1] + 0.1, T + 5.6])
    f.add(Ellipsoid(tc, (1.15, 0.95, 1.9)), k=0.5)  # long furry body
    f.add(Ellipsoid(tc + np.array([0, -0.75, -0.2]), (0.75, 0.35, 1.2)), k=0.2)  # pale belly fur
    # raised beckoning paw (maneki pose) and a fan in the other
    sh_r = tc + np.array([-1.0, -0.2, 1.2])
    el_r = sh_r + np.array([-0.8, -0.6, 0.4])
    hd_r = el_r + np.array([0.1, -0.3, 1.3])
    f.add(Tube([sh_r, el_r, hd_r], [0.5, 0.4, 0.38]), k=0.15)
    f.add(Sphere(hd_r, 0.45), k=0.1)
    f.add(Ellipsoid(hd_r + np.array([0, -0.2, 0.35]), (0.35, 0.25, 0.3)), k=0.05)  # curled paw tip
    sh_l = tc + np.array([1.0, -0.2, 1.2])
    el_l = sh_l + np.array([1.0, -0.6, -0.6])
    hd_l = el_l + np.array([0.6, -0.8, 0.4])
    f.add(Tube([sh_l, el_l, hd_l], [0.5, 0.4, 0.38]), k=0.15)
    f.add(Sphere(hd_l, 0.45), k=0.1)
    fp = hd_l + np.array([0.2, -0.3, 0.3])
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(Y - fp[1]) - 0.3,
                                                     np.sqrt((X - fp[0]) ** 2 + (Z - fp[2]) ** 2) - 2.0),
                                          np.maximum(-(Z - fp[2]) + 0.35 * np.abs(X - fp[0]) * 0, np.abs(np.arctan2(X - fp[0], Z - fp[2])) - 0.9)),
               fp - np.array([2.2, 0.5, 0.2]), fp + np.array([2.2, 0.5, 2.2])), k=0.03)  # open folding fan
    # ---- round head with a tied tenugui towel
    hc = tc + np.array([0, -0.2, 2.8])
    f.add(Tube([tc + np.array([0, 0, 1.5]), hc + np.array([0, 0.1, -0.7])], [0.65, 0.6]), k=0.3)
    f.add(Ellipsoid(hc, (1.35, 1.2, 1.15)), k=0.3)
    for sx in (-1, 1):
        f.add(Cone(hc + np.array([sx * 0.75, 0.1, 0.65]), hc + np.array([sx * 1.05, 0.1, 1.8]), 0.5, rf(0.2)), k=0.08)  # pointed ears
        e = hc + np.array([sx * 0.5, -1.0, 0.15])
        f.add(Sphere(e, 0.3), k=0.03)  # big round eyes
        f.sub(Box(e + np.array([0, -0.27, 0]), (0.06 if rf(0.06) == 0.06 else 0.12, 0.1, 0.22), 0.02), k=0.01)  # slit pupils
        for k_ in range(3):  # whiskers
            d = _n(np.array([sx * 1.0, -0.4, 0.15 - 0.15 * k_]))
            b = hc + np.array([sx * 0.35, -1.2, -0.35])
            f.add(Cone(b, b + d * 1.2, 0.17 if rf(0.17) == 0.17 else 0.2, rf(0.15)), k=0.02)
    f.add(Ellipsoid(hc + np.array([0, -1.05, -0.4]), (0.55, 0.35, 0.35)), k=0.15)  # muzzle
    f.add(Sphere(hc + np.array([0, -1.35, -0.2]), 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)  # nose
    f.sub(Tube([hc + np.array([-0.3, -1.3, -0.6]), hc + np.array([0, -1.38, -0.5]), hc + np.array([0.3, -1.3, -0.6])], [0.08 if rf(0.08) == 0.08 else 0.12] * 3), k=0.01)  # little grin
    # tenugui towel tied over the head, ears poking through, knot under the chin
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - hc[0]) ** 2 / 1.5 ** 2 + (Y - hc[1] - 0.15) ** 2 / 1.35 ** 2 + (Z - hc[2] - 0.15) ** 2 / 1.3 ** 2) - 1.0, (hc[2] + 0.4) - Z),
               hc - 1.8, hc + 1.8), k=0.08)  # towel cap
    for sx in (-1, 1):
        f.add(Tube([hc + np.array([sx * 1.25, -0.2, 0.4]), hc + np.array([sx * 0.9, -0.85, -0.85]), hc + np.array([sx * 0.2, -1.05, -1.25])], [0.3, 0.3, 0.3]), k=0.1)  # towel sides down the cheeks
    kt = hc + np.array([0, -1.0, -1.35])
    f.add(Sphere(kt, 0.35), k=0.05)  # knot under the chin
    for sx in (-1, 1):
        f.add(Ellipsoid(kt + np.array([sx * 0.55, -0.15, -0.25]), (0.5, 0.2, 0.3), rot_matrix(0, sx * 30, 0)), k=0.05)  # knot ends
    # long curling tail
    tb = np.array([c[0], c[1] + 1.1, T + 3.6])
    Tl = spline([tb, tb + np.array([0.6, 1.8, 0.4]), tb + np.array([1.8, 2.4, 2.6]), tb + np.array([1.2, 1.8, 4.4]), tb + np.array([0.2, 1.4, 4.6])], 3)
    f.add(Tube(Tl, np.linspace(0.55, 0.42, len(Tl)).tolist()), k=0.15)
    HEAD_TOP = float(hc[2] + 1.9 - H)
    # ---- toppled andon lamp, spilt oil dish, a floating onibi flame
    al = np.array([5.5, 3.5, T + 0.8])
    f.add(Box(al, (0.9, 0.9, 1.6), 0.1, rot_matrix(70, 0, -30)), k=0.05)
    od = np.array([3.6, 2.0, T])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - od[0]) ** 2 + (Y - od[1]) ** 2) - 0.9, np.abs(Z - od[2] - 0.15) - 0.15),
               od - 1.1, od + 1.1), k=0.03)
    f.add(Ellipsoid(od + np.array([0.9, -0.6, 0.12]), (1.2, 0.8, 0.12 if rf(0.12) == 0.12 else 0.2)), k=0.1)  # spilt oil
    ob = np.array([-5.0, -3.5, T])
    W = spline([ob, ob + np.array([0.4, 0.2, 2.0]), ob + np.array([-0.2, 0.0, 4.2])], 2)
    f.add(Tube(W, [0.45, 0.35, 0.3, 0.3, 0.32]), k=0.1)  # wisp tail
    fl = ob + np.array([-0.2, 0.0, 5.0])
    f.add(Sphere(fl, 0.8), k=0.2)
    f.add(Cone(fl + np.array([0, 0, 0.4]), fl + np.array([0.1, 0, 1.7]), 0.6, rf(0.2)), k=0.25)  # flame tip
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
    """Top of its ears above the base top."""
    return HEAD_TOP
