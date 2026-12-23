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
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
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
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.08))
    nz = Noise3(0.9, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    fc = np.array([0.0, 1.5, G])
    # ---- ring of hearth stones
    for j in range(10):
        a = j * 2 * math.pi / 10
        p = fc + np.array([3.6 * math.cos(a), 3.6 * math.sin(a), 0.3])
        f.add(Displace(Ellipsoid(p, (0.95, 0.8, 0.7), rot_matrix(0, 0, math.degrees(a))), lambda X, Y, Z: 0.1 * nz(X * 4, Y * 4, Z * 4), 0.12), k=0.15)
    # ---- stack of split logs leaning into a cone
    for j in range(6):
        a = j * 2 * math.pi / 6 + 0.3
        b = fc + np.array([2.6 * math.cos(a), 2.6 * math.sin(a), 0.4])
        t = fc + np.array([0.5 * math.cos(a), 0.5 * math.sin(a), 3.4])
        f.add(Displace(Tube([b, t], [0.6, 0.5]), lambda X, Y, Z: 0.06 * nz(X * 6, Y * 6, Z * 2), 0.08), k=0.1)
    # flame tongues licking up between the logs
    for j in range(7):
        a = j * 2 * math.pi / 7
        b = fc + np.array([1.2 * math.cos(a), 1.2 * math.sin(a), 1.2])
        tip = b + np.array([0.4 * math.cos(a + 1), 0.4 * math.sin(a + 1), 2.8 + 0.5 * (j % 2)])
        Q = spline([b, (b + tip) / 2 + np.array([0.3 * math.cos(a), 0.3 * math.sin(a), 0]), tip], 2)
        f.add(Tube(Q, [0.6, 0.55, 0.45, 0.35, rf(0.25)]), k=0.25)
    # ---- the twisting smoke column, puff by puff
    C = spline([fc + np.array([0, 0, 3.8]), fc + np.array([0.8, -0.4, 5.5]), fc + np.array([-0.6, -0.8, 8.0]), fc + np.array([0.2, -1.2, 10.0])], 5)
    for i, p in enumerate(C):
        r = 0.9 + 0.08 * i
        for k_ in range(3):
            a = i * 1.1 + k_ * 2.1
            off = np.array([0.45 * r * math.cos(a), 0.45 * r * math.sin(a), 0])
            f.add(Sphere(p + off, r * (0.6 + 0.25 * ((i + k_) % 3) / 2)), k=0.2)
    # ---- the smoke torso, ribbed
    tc = fc + np.array([0.2, -1.4, 11.8])
    f.add(Displace(Ellipsoid(tc, (2.3, 1.5, 2.2)), lambda X, Y, Z: 0.18 * nz(X * 1.8, Y * 1.8, Z * 1.8), 0.25), k=0.7)
    for z in (-0.6, 0.0, 0.6):  # gaunt ribs
        f.add(Tube([tc + np.array([-1.5, -1.0, z]), tc + np.array([0, -1.45, z - 0.2]), tc + np.array([1.5, -1.0, z])], [0.22, 0.24, 0.22]), k=0.15)
    # long wispy arms reaching out, curling smoky fingers
    for sx in (-1, 1):
        sh = tc + np.array([sx * 2.0, 0, 1.3])
        el = sh + np.array([sx * 2.2, -1.2, 0.4 if sx > 0 else -0.8])
        hd = el + np.array([sx * 1.8, -1.6, 1.4 if sx > 0 else -0.2])
        A = spline([sh, el, hd], 3)
        f.add(Displace(Tube(A, np.linspace(0.85, 0.5, len(A)).tolist()), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.4)
        for k_ in range(4):  # curling fingers
            a = math.radians(-40 + 27 * k_)
            d = _n(np.array([sx * math.cos(a), -0.8, math.sin(a)]))
            sd = _n(np.cross(d, np.array([0, 0, 1.0])))
            F = spline([hd, hd + d * 1.0, hd + d * 1.6 + sd * sx * 0.4, hd + d * 1.6 + sd * sx * 0.9 + np.array([0, 0, -0.3])], 2)
            f.add(Tube(F, np.linspace(0.38, 0.32, len(F)).tolist()), k=0.12)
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
    # smoke hair streaming back into curling wisps
    for j in range(5):
        a = math.radians(-80 + 40 * j)
        p = hc + np.array([1.0 * math.sin(a), 0.6 * math.cos(a), 0.9])
        L = 3.0 + 0.6 * (j % 3)
        Q = spline([p, p + np.array([2.0 * math.sin(a), 1.4, 1.2]), p + np.array([3.0 * math.sin(a), L, 0.9]),
                    p + np.array([3.0 * math.sin(a) + 0.6, L + 0.8, -0.3])], 2)
        f.add(Tube(Q, np.linspace(0.7, 0.42, len(Q)).tolist()), k=0.15)
        f.add(Sphere(Q[-1], 0.5), k=0.2)  # curl knob
    HEAD_TOP = float(hc[2] + 2.0 - H)
    # ---- a few scattered firewood pieces
    for (x, y, yaw) in ((-7.0, -3.5, 30), (6.5, -5.0, -40), (6.0, 6.0, 70)):
        a = math.radians(yaw)
        d = np.array([math.cos(a), math.sin(a), 0])
        p = np.array([x, y, G + 0.25])
        f.add(Tube([p - d * 1.5, p + d * 1.5], [0.5, 0.45]), k=0.1)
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
