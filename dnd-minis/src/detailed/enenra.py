"""Enenra, Medium, 25 mm base: the smoke yokai of Japanese folklore, a monster made of smoke that rises from bonfires
in human form; only the pure of heart can see it. It billows up out of a crackling bonfire of logs as a twisting
column of smoke that swells into a gaunt human torso with long, wispy arms reaching out, its face formed from the
smoke, hollow-eyed, its hair streaming away in curls.

Built directly as one signed-distance field in the 25 mm frame: a ring of hearth stones, a stack of split logs
with bark texture and licking flame tongues; a twisting, lumpy smoke column of puffs rising into a ribbed torso,
shoulders, two long arms ending in curling smoky fingers, a gaunt face (brow, hollow eye sockets, cheekbones, open
mouth) and smoke hair streaming back into curling wisps.

Base (earth): a clearing with a bonfire.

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

META = {"name": "Enenra", "diam": 25.0, "size": "M", "height": 20.0, "color": (140, 140, 150)}
TAGS = {"category": "monster", "race": "enenra", "creature_type": "elemental", "role": "smoke spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["made of smoke", "bonfire", "human form"],
        "pose": "rising from a bonfire, arms reaching out"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3333):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.08))
    nz = Noise3(0.9, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    fc = np.array([0.0, 1.5, G])
    # ---- ring of hearth stones
    for j in range(12):
        a = j * 2 * math.pi / 12
        p = fc + np.array([4.1 * math.cos(a), 4.1 * math.sin(a), 0.3])
        f.add(Displace(Ellipsoid(p, (0.95, 0.8, 0.7), rot_matrix(0, 0, math.degrees(a))), lambda X, Y, Z: 0.1 * nz(X * 4, Y * 4, Z * 4), 0.12), k=0.15)
    # ---- stack of split logs leaning into a cone
    for j in range(6):
        a = j * 2 * math.pi / 6 + 0.3
        b = fc + np.array([3.1 * math.cos(a), 3.1 * math.sin(a), 0.4])
        t = fc + np.array([0.6 * math.cos(a), 0.6 * math.sin(a), 3.0])
        f.add(Displace(Tube([b, t], [0.6, 0.5]), lambda X, Y, Z: 0.06 * nz(X * 6, Y * 6, Z * 2), 0.08), k=0.1)
    # flame tongues licking up between and around the logs
    for j in range(13):
        a = j * 2 * math.pi / 13
        rr = 1.0 + 1.1 * (j % 2)
        b = fc + np.array([rr * math.cos(a), rr * math.sin(a), 0.9])
        tip = b + np.array([-0.35 * rr * math.cos(a) + 0.5 * math.cos(a + 1.6), -0.35 * rr * math.sin(a) + 0.5 * math.sin(a + 1.6), 2.6 + 0.8 * ((j * 7) % 3) / 2])
        Q = spline([b, (b + tip) / 2 + np.array([0.35 * math.cos(a + 0.8), 0.35 * math.sin(a + 0.8), 0]), tip], 3)
        f.add(Tube(Q, np.linspace(0.62, fp(0.27, 0.46), len(Q)).tolist()), k=0.25)
    # ---- the twisting smoke column, rising from just above the flames
    C = spline([fc + np.array([0, 0, 3.6]), fc + np.array([0.5, -0.3, 5.6]), fc + np.array([-0.6, -0.8, 8.0]), fc + np.array([0.2, -1.2, 10.0])], 5)
    CR = []
    for i, p in enumerate(C):
        r = 0.55 + 0.11 * i
        CR.append(r)
        for k_ in range(3):
            a = i * 1.1 + k_ * 2.1
            off = np.array([0.45 * r * math.cos(a), 0.45 * r * math.sin(a), 0])
            f.add(Sphere(p + off, r * (0.6 + 0.25 * ((i + k_) % 3) / 2)), k=0.2)
    # trailing wisps spiralling round the column and up round the torso
    tc = fc + np.array([0.2, -1.4, 11.8])
    for ph in (0.0, math.pi):
        W = []
        n_ = 40
        for i in range(n_):
            t = i / (n_ - 1)
            if t < 0.7:
                u = t / 0.7 * (len(C) - 1)
                i0 = min(int(u), len(C) - 2)
                ax = C[i0] + (C[i0 + 1] - C[i0]) * (u - i0)
                rr = CR[i0] * 1.05 + 0.15
            else:
                u = (t - 0.7) / 0.3
                ax = C[-1] + (tc + np.array([0, 0, 1.0]) - C[-1]) * u
                rr = 1.3 + 0.9 * math.sin(math.pi * u)
            a = ph + t * 4.2 * math.pi
            W.append(ax + np.array([rr * math.cos(a), rr * math.sin(a) * 0.8, 0]))
        f.add(Tube(spline(W[::2], 3), [fp(0.3, 0.48)] * len(spline(W[::2], 3))), k=0.2)
    # ---- the smoke torso, ribbed
    f.add(Displace(Ellipsoid(tc, (2.3, 1.5, 2.2)), lambda X, Y, Z: 0.18 * nz(X * 1.8, Y * 1.8, Z * 1.8), 0.25), k=0.7)
    for z in (-0.6, 0.0, 0.6):  # gaunt ribs
        f.add(Tube([tc + np.array([-1.5, -1.0, z]), tc + np.array([0, -1.45, z - 0.2]), tc + np.array([1.5, -1.0, z])], [fp(0.22, 0.45), fp(0.24, 0.47), fp(0.22, 0.45)]), k=0.15)
    # long arms: solid to the elbow, then unravelling into twisting strands of smoke and long ethereal fingers
    for sx in (-1, 1):
        sh = tc + np.array([sx * 2.0, 0, 1.3])
        el = sh + np.array([sx * 2.2, -1.2, 0.4 if sx > 0 else -0.8])
        hd = el + np.array([sx * 1.8, -1.6, 1.4 if sx > 0 else -0.2])
        f.add(Displace(Tube([sh, (sh + el) / 2, el], [0.85, 0.75, 0.62]), lambda X, Y, Z: 0.07 * nz(X * 2, Y * 2, Z * 2), 0.08), k=0.4)
        fa = hd - el
        u1 = _n(np.cross(fa, (0, 0, 1)))
        u2 = _n(np.cross(fa, u1))
        for k_ in range(3):  # strands twisting from the elbow to the hand
            ST = []
            for i in range(9):
                t = i / 8
                a = k_ * 2 * math.pi / 3 + t * 1.6 * math.pi
                rr = 0.42 * math.sin(math.pi * t) + 0.12
                ST.append(el + fa * t + (u1 * math.cos(a) + u2 * math.sin(a)) * rr)
            f.add(Tube(ST, np.linspace(fp(0.36, 0.48), fp(0.28, 0.47), len(ST)).tolist()), k=0.15)
        f.add(Ellipsoid(hd, (0.5, 0.5, 0.4)), k=0.2)  # palm of smoke
        for k_ in range(4):  # long, tapering, curling fingers
            a = math.radians(-45 + 30 * k_)
            d = _n(np.array([sx * math.cos(a), -0.8, math.sin(a)]))
            sd = _n(np.cross(d, np.array([0, 0, 1.0])))
            F = spline([hd, hd + d * 1.2, hd + d * 2.0 + sd * sx * 0.45, hd + d * 2.1 + sd * sx * 1.0 + np.array([0, 0, -0.45]),
                        hd + d * 1.8 + sd * sx * 1.2 + np.array([0, 0, -0.7])], 2)
            f.add(Tube(F, np.linspace(fp(0.32, 0.48), fp(0.27, 0.46), len(F)).tolist()), k=0.1)
    # ---- the smoke face
    hc = tc + np.array([0, -0.6, 3.0])
    f.add(Tube([tc + np.array([0, 0, 1.6]), hc], [1.0, 0.95]), k=0.5)
    f.add(Ellipsoid(hc, (1.25, 1.3, 1.5)), k=0.4)
    f.add(Ellipsoid(hc + np.array([0, -0.95, 0.55]), (1.05, 0.4, 0.3)), k=0.2)  # brow
    for sx in (-1, 1):
        f.sub(Ellipsoid(hc + np.array([sx * 0.45, -1.2, 0.1]), (0.32, 0.3, 0.4)), k=0.08)  # hollow eyes
        f.add(Ellipsoid(hc + np.array([sx * 0.7, -0.9, -0.35]), (0.3, 0.25, 0.3)), k=0.12)  # cheekbones
    f.add(Cone(hc + np.array([0, -1.2, 0.15]), hc + np.array([0, -1.5, -0.3]), 0.24, rf(0.25)), k=0.1)
    f.sub(Ellipsoid(hc + np.array([0, -1.2, -0.85]), (0.4, 0.3, 0.35)), k=0.06)  # moaning mouth
    # smoke hair: many fine wisps streaming up and back, each ending in a curl
    for j in range(14):
        a = math.radians(-95 + 190 * j / 13)
        el_ = 0.6 + 0.35 * ((j * 5) % 3)
        p = hc + np.array([1.05 * math.sin(a), 0.75 * math.cos(a) + 0.2, 0.7 + 0.3 * math.cos(a)])
        L = 2.2 + 0.7 * ((j * 3) % 4) / 3
        e = p + np.array([2.2 * math.sin(a), L, el_ + 0.6])
        cs = 1 if j % 2 else -1
        Q = spline([p, p + np.array([1.0 * math.sin(a), 0.9, el_ + 0.4]), e,
                    e + np.array([0.45 * cs, 0.45, -0.25]), e + np.array([0.55 * cs, 0.05, -0.55]), e + np.array([0.2 * cs, -0.05, -0.35])], 2)
        f.add(Tube(Q, np.linspace(fp(0.42, 0.55), fp(0.27, 0.46), len(Q)).tolist()), k=0.15)
    HEAD_TOP = float(hc[2] + 2.0 - H)
    # ---- a wooden bucket of water left at the fire's edge, a ladle across it
    bk = np.array([6.2, -4.6, G - 0.1])
    cyl = lambda c, r, z0, z1: Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.maximum(Z - z1, z0 - Z)),
                                    (c[0] - r - 0.1, c[1] - r - 0.1, z0 - 0.1), (c[0] + r + 0.1, c[1] + r + 0.1, z1 + 0.1))
    f.add(cyl(bk, 1.3, G - 0.4, G + 2.0), k=0.05)
    if not config.FDM:
        f.sub(cyl(bk, 0.95, G + 1.7, G + 2.6), k=0.03)  # the water, below the rim
        for z in (0.5, 1.5):
            f.add(Torus(bk + np.array([0, 0, z + 0.1]), (0, 0, 1.0), 1.32, 0.12), k=0.03)  # hoops
    for sx in (-1, 1):
        f.add(Box(bk + np.array([sx * 1.25, 0, 2.3]), (fp(0.3, 0.45), fp(0.3, 0.5), 0.6), 0.06), k=0.05)  # handle staves
    f.add(Tube([bk + np.array([-1.3, 0, 2.75]), bk + np.array([1.3, 0, 2.75])], [fp(0.28, 0.47)] * 2), k=0.05)  # handle bar
    lb = bk + np.array([-0.4, -0.6, 2.0])
    f.add(Tube([lb, lb + np.array([-2.2, -0.9, -1.85])], [fp(0.28, 0.46)] * 2), k=0.05)  # ladle handle propped on the rim
    f.add(Ellipsoid(lb + np.array([-2.35, -0.95, -1.9]), (0.55, 0.55, fp(0.3, 0.46))), k=0.08)  # ladle cup on the ground
    # ---- a few scattered firewood pieces
    for (x, y, yaw) in ((-7.0, -3.5, 30), (-3.0, -8.5, -20), (6.0, 6.0, 70)):
        a = math.radians(yaw)
        d = np.array([math.cos(a), math.sin(a), 0])
        p = np.array([x, y, G + 0.25])
        f.add(Tube([p - d * 1.5, p + d * 1.5], [fp(0.5, 0.55), fp(0.45, 0.52)]), k=0.1)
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
    """Top of its smoke head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/enenra.py",
#  "items": [
#   {"id": "detail:enenra", "name": "Enenra", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/enenra.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["forest"],
#     "features": ["bonfire", "human form", "made of smoke"],
#     "origin": ["japanese"],
#     "pose": ["rising from a bonfire, arms reaching out"],
#     "race": ["enenra"],
#     "role": ["smoke spirit"]}}
#  ]}
# ///
