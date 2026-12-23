"""Nure-onna, Medium, 25 mm base: the wet woman of Japanese folklore, a sea serpent with the head and shoulders of a
woman, with long, dripping-wet hair, who appears on rocky shores and riverbanks washing her hair, sometimes asking
passers-by to hold her baby before she drains their blood with her long tongue. She rises from a coil of long
scaly serpent body on the wet rocks at the water's edge, combing her long wet hair over one shoulder, looking back
over her shoulder at the viewer, a bundle like a swaddled baby set on the rock beside her.

Built directly as one signed-distance field in the 25 mm frame: shore rocks, a pool with ripples and seaweed; a
long serpent body in coils with belly scutes and a scaled back ridge, a tapering tail flicking into the water; a
woman's slender torso, shoulders and arms rising from the coils, one hand drawing a comb through the hair, a
face with almond eyes and a small mouth; very long wet hair falling in heavy, clumped strands down her back and
over the coils; a swaddled bundle on a rock.

Base (rocky): a wet rocky shore.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Nure-onna", "diam": 25.0, "size": "M", "height": 15.0, "color": (90, 110, 100)}
TAGS = {"category": "monster", "race": "nure_onna", "creature_type": "monstrosity", "role": "shore serpent",
        "weapons": [], "gear": ["comb", "bundle"], "armor": "none",
        "features": ["serpent body", "woman's head and torso", "long wet hair"],
        "pose": "coiled on the rocks combing her hair"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8181):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- shore rocks and a pool with ripples and seaweed
    for (x, y, sx_, sy_, sz_) in ((-6.0, 4.5, 3.2, 2.8, 1.8), (5.5, 5.5, 3.0, 2.4, 1.5), (0.5, 1.0, 4.0, 3.2, 1.2), (-6.5, -5.0, 2.0, 1.8, 1.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (sx_, sy_, sz_)), lambda X, Y, Z: 0.25 * nz(X * 1.2, Y * 1.2, Z * 1.2), 0.3), k=0.3)
    pc = np.array([5.0, -5.0, G + 0.1])
    for r in (1.2, 2.2):
        f.add(Torus(pc, (0, 0, 1), r, 0.35), k=0.05)  # ripples
    for j in range(4):  # seaweed
        b = np.array([-3.0 + 2.0 * j, -8.0 + 0.5 * j, G])
        f.add(Tube(spline([b, b + np.array([0.4, 0.3, 0.8]), b + np.array([-0.2, 0.6, 1.6])], 2), [0.36] * 5), k=0.05)
    # ---- the serpent body in coils on the central rock
    T = G + 1.3
    coil = []
    for i in range(40):
        t = i / 39
        a = 2 * math.pi * 1.6 * t
        r = 3.6 - 1.4 * t
        coil.append(np.array([0.5 + r * math.cos(a), 1.0 + r * math.sin(a), T + 0.9 * t * 2]))
    rise = [coil[-1] + np.array([0, -0.4, 1.4]), np.array([0.6, 0.2, T + 5.5])]
    body = spline(coil + rise, 2)
    n = len(body)
    rad = [0.75 + 0.45 * min(i / (n * 0.35), 1.0) for i in range(n)]
    f.add(Tube(body, rad), k=0.3)
    for i in range(3, n - 4, 3):  # dorsal ridge scales
        d = _n(body[i + 1] - body[i - 1])
        f.add(Ellipsoid(body[i] + np.array([0, 0, rad[i] * 0.9]), (0.35, 0.35, 0.2)), k=0.08)
    tail = spline([body[0], body[0] + np.array([1.8, -2.2, -0.6]), pc + np.array([-0.8, 0.8, 0.2]), pc + np.array([0.2, -0.2, 0.0])], 3)
    f.add(Tube(tail, np.linspace(0.75, 0.4, len(tail)).tolist()), k=0.2)  # tail flicking into the pool
    # ---- the woman's torso rising from the coils
    tc = np.array([0.6, 0.2, T + 7.0])
    f.add(Tube([body[-1], tc + np.array([0, 0, -1.0])], [1.2, 1.0]), k=0.5)  # waist
    f.add(Ellipsoid(tc, (1.25, 0.9, 1.6)), k=0.5)  # slender torso
    f.add(Ellipsoid(tc + np.array([0, -0.2, 0.3]), (1.3, 0.95, 1.0)), k=0.3)  # wet white under-robe wrapped at the chest
    f.add(Torus(tc + np.array([0, 0, 0.9]), (0, 0, 1), 1.15, 0.2), k=0.1)  # robe edge
    # arms: right raises a comb through the hair, left rests on the coil
    sh_r = tc + np.array([-1.2, 0, 1.0])
    el_r = sh_r + np.array([-1.0, 0.2, 1.0])
    hd_r = el_r + np.array([0.9, 0.5, 0.8])
    f.add(Tube([sh_r, el_r, hd_r], [0.4, 0.33, 0.3]), k=0.15)
    f.add(Sphere(hd_r, 0.32), k=0.08)
    f.add(Box(hd_r + np.array([0.2, 0.25, 0.25]), (0.7, 0.18 if rf(0.18) == 0.18 else 0.3, 0.3), 0.08, rot_matrix(0, 30, 20)), k=0.03)  # comb
    sh_l = tc + np.array([1.2, 0, 1.0])
    hd_l = np.array([3.0, -0.8, T + 2.6])
    f.add(Tube([sh_l, sh_l + np.array([0.7, -0.4, -1.6]), hd_l], [0.4, 0.33, 0.3]), k=0.15)
    f.add(Sphere(hd_l, 0.32), k=0.08)
    # head looking back over her shoulder at the viewer
    hc = tc + np.array([0.15, -0.2, 2.6])
    f.add(Tube([tc + np.array([0, 0, 1.3]), hc + np.array([0, 0.1, -0.8])], [0.38, 0.35]), k=0.2)
    f.add(Ellipsoid(hc, (0.85, 0.95, 1.05)), k=0.2)
    for sx in (-1, 1):
        f.sub(Ellipsoid(hc + np.array([sx * 0.33, -0.85, 0.1]), (0.2, 0.12, 0.08 if rf(0.08) == 0.08 else 0.12), rot_matrix(0, sx * -12, 0)), k=0.02)  # almond eyes
    f.add(Cone(hc + np.array([0, -0.9, 0.0]), hc + np.array([0, -1.0, -0.25]), 0.15 if rf(0.15) == 0.15 else 0.2, rf(0.15)), k=0.05)
    f.sub(Ellipsoid(hc + np.array([0, -0.88, -0.5]), (0.2, 0.1, 0.06 if rf(0.06) == 0.06 else 0.12)), k=0.02)
    # very long wet hair in heavy, clumped strands
    f.add(Ellipsoid(hc + np.array([0, 0.25, 0.45]), (0.95, 0.85, 0.7)), k=0.15)  # crown
    for j in range(12):
        a = math.radians(-150 + 300 * j / 11)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.8 + np.array([0, 0.1, 0.3])
        front = abs(a) > math.radians(110)
        if front and d[0] < 0:
            continue
        L = 7.0 if not front else 5.5
        Q = spline([p, p + d * 0.5 + np.array([0, 0.2 if not front else -0.6, -1.6]), p + d * 0.9 + np.array([0, 0.6 if not front else -0.9, -L * 0.6]),
                    p + d * 1.2 + np.array([0, 1.2 if not front else -1.0, -L])], 2)
        f.add(Tube(Q, np.linspace(0.45, 0.35, len(Q)).tolist()), k=0.15)
    HEAD_TOP = float(hc[2] + 1.2 - H)
    # ---- a swaddled bundle on the rock beside her
    bb = np.array([-5.5, 4.5, G + 2.1])
    f.add(Ellipsoid(bb, (1.1, 0.75, 0.7), rot_matrix(0, 0, 20)), k=0.1)
    f.add(Sphere(bb + np.array([-0.9, -0.3, 0.2]), 0.5), k=0.08)
    f.add(Torus(bb + np.array([0.1, 0, 0]), (1, 0.3, 0), 0.72, 0.14 if rf(0.14) == 0.14 else 0.18), k=0.02)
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
    """Top of her head above the base top."""
    return HEAD_TOP
