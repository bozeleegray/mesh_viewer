"""Kasa-obake, Small, 25 mm base: the haunted paper umbrella of Japanese folklore, a hundred-year-old
oil-paper parasol come to life, hopping on a single bare leg on a temple path, its one huge eye rolling
and a long tongue lolling out of a grinning mouth in its canopy, two little arms flung out for balance.

The canopy: a closed, furled umbrella shape (a tall cone of oil paper in pleated panels between ribs,
the ribs standing proud and the paper sagging between them), with a small finial and a ring at the tip.
Face: one great eye (a bulging ball in a lidded socket) and a wide mouth with a long tongue. Arms: two
thin arms with three-fingered hands. Leg: the umbrella's shaft becomes a hairy shin ending in a bare foot
in a wooden geta clog, hopping.

Base (flagstone): a temple garden path with a stone lantern, a fallen maple leaf and pebbles.

Folklore yokai (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Kasa-obake", "diam": 25.0, "size": "S", "height": 20.0, "color": (176, 80, 64)}
TAGS = {"category": "monster", "race": "kasa-obake", "creature_type": "fey", "role": "trickster",
        "weapons": ["tongue"], "gear": ["geta"], "armor": "none",
        "features": ["one eye", "long tongue", "umbrella", "one leg"], "pose": "hopping"}
HEAD_TOP = None


def build(seed=100):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    tilt = rot_matrix(-12, 8, 0)
    up = tilt @ np.array([0, 0, 1.0])
    fwd = tilt @ np.array([0, -1.0, 0])
    sd = tilt @ np.array([1.0, 0, 0])
    base_c = np.array([0.0, 0.6, H + 7.2])  # where the canopy meets the shaft
    top = base_c + up * 12.0
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.0), h)
    # pleated canopy: a cone body plus ribs and sagging panels
    nrib = 10
    f.add(Cone(base_c + up * 0.4, top - up * 0.6, 3.6, 0.6), k=0.0)
    f.sub(Box(base_c - up * 3.0, np.array([6.0, 6.0, 3.0]), 0.0, tilt), k=0.05)  # flat underside (no round cap)
    for j in range(nrib):
        a = 2 * math.pi * j / nrib
        d = sd * math.cos(a) + fwd * math.sin(a)
        p0 = base_c + up * 0.2 + d * 3.95
        p1 = top - up * 0.8 + d * 0.75
        f.add(Cone(p0, p1, rf(0.32), rf(0.26)), k=0.08)  # rib
        am = a + math.pi / nrib
        dm = sd * math.cos(am) + fwd * math.sin(am)
        f.sub(Cone(base_c + up * 1.4 + dm * 4.2, top - up * 2.2 + dm * 1.25, 0.55, 0.25), k=0.15)  # paper sag between ribs
    f.add(Torus(base_c + up * 0.15, up, 3.75, rf(0.42)), k=0.1)  # hem
    f.add(Cone(top - up * 0.9, top + up * 0.9, 0.5, 0.25), k=0.1)  # finial
    f.add(Torus(top + up * 1.0, fwd, 0.45, rf(0.22)), k=0.03)  # tip ring
    # face: one great eye and a grinning mouth with a long tongue
    ec = base_c + up * 6.5 + fwd * 2.15
    f.sub(Ellipsoid(ec, (1.35, 1.0, 1.2), np.stack([sd, fwd, up], 1)), k=0.1)
    f.add(Sphere(ec - fwd * 0.2, 1.15), k=0.05)  # eyeball
    f.sub(Sphere(ec + fwd * 0.9 + sd * 0.25, 0.42), k=0.04)  # pupil
    f.add(Torus(ec + fwd * 0.3 + up * 0.25, _n(fwd + up * 0.4), 1.25, rf(0.32)), k=0.06)  # upper lid
    mc = base_c + up * 3.4 + fwd * 2.95
    f.sub(Ellipsoid(mc, (1.6, 1.0, 0.55), np.stack([sd, fwd, up], 1)), k=0.08)  # wide mouth
    tg = [mc, mc + fwd * 1.2 - up * 0.6, mc + fwd * 1.8 - up * 2.4 + sd * 0.4, mc + fwd * 1.5 - up * 3.8 + sd * 0.8]
    f.add(Tube(tg, [0.55, 0.6, 0.55, 0.45]), k=0.1)  # long tongue lolling out
    # arms flung out
    for sx in (-1, 1):
        s0 = base_c + up * 4.6 + sd * sx * 2.8 + fwd * 0.6
        el = s0 + sd * sx * 2.4 + up * (1.2 if sx > 0 else -0.6)
        wr = el + sd * sx * 1.8 + up * (1.6 if sx > 0 else 0.4) + fwd * 0.4
        f.add(Tube([s0, el, wr], [0.42, 0.36, 0.32]), k=0.1)
        for a in (-35, 0, 35):
            d = _n(sd * sx * math.cos(math.radians(a)) + up * math.sin(math.radians(a)))
            f.add(Cone(wr, wr + d * 0.9, rf(0.26), rf(0.2)), k=0.03)  # three fingers
    # the leg: shaft becoming a hairy shin, bare foot in a geta clog
    knee = base_c - up * 0.3 + np.array([0.2, -0.6, -2.8])
    ank = np.array([0.4, -0.4, H + 2.4])
    f.add(Tube([base_c + up * 0.6, base_c - up * 0.5, knee, ank], [0.65, 0.7, 0.75, 0.6]), k=0.15)
    f.add(Ellipsoid(knee, (0.9, 0.85, 0.9)), k=0.2)  # knee
    for _ in range(12):  # hair on the shin
        t = rng.uniform(0.1, 0.9)
        q = knee + (ank - knee) * t
        d = _n(rng.normal(size=3) * np.array([1, 1, 0.2]))
        f.add(Cone(q + d * 0.55, q + d * 0.95 + np.array([0, 0, -0.3]), rf(0.22), rf(0.18)), k=0.02)
    foot = ank + np.array([0, -1.1, -0.9])
    f.add(Ellipsoid(foot, (0.75, 1.3, 0.45)), k=0.25)
    for x in (-0.45, -0.15, 0.15, 0.45):
        f.add(Sphere(foot + np.array([x, -1.2, -0.1]), rf(0.26)), k=0.03)  # toes
    gc = foot + np.array([0, -0.2, -0.75])
    f.add(Box(gc, np.array([0.95, 1.8, 0.25]), 0.12), k=0.05)  # geta board
    f.add(Cone(gc - np.array([0, 0.6, 0.2]) + np.array([0.4, -0.6, 0.35]), gc + np.array([-0.4, -0.6, 0.35]), rf(0.22), rf(0.22)), k=0.03)  # thong
    for y in (-0.9, 0.9):
        f.add(Box(gc + np.array([0, y, -0.55]), np.array([0.85, 0.2, 0.4]), 0.05), k=0.03)  # two teeth
    # it's hopping: a tiny contact pad under the rear tooth so the figure stays one piece
    f.add(Cone(gc + np.array([0, 0.9, -0.8]), np.array([gc[0], gc[1] + 0.9, H - 0.2]), 0.42, 0.55), k=0.1)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(top[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # stone lantern, a maple leaf, pebbles
    gops = []
    lc = np.array([-6.8, 5.2, H])
    gops.append(("add", Cone(lc, lc + np.array([0, 0, 0.8]), 1.6, 1.5), 0.05))  # foot
    gops.append(("add", Cone(lc + np.array([0, 0, 0.8]), lc + np.array([0, 0, 3.2]), 0.65, 0.6), 0.1))  # post
    gops.append(("add", Box(lc + np.array([0, 0, 4.1]), np.array([1.2, 1.2, 0.9]), 0.15), 0.1))  # light box
    gops.append(("sub", Box(lc + np.array([0, -1.0, 4.1]), np.array([0.55, 0.5, 0.55]), 0.05), 0.03))  # window
    gops.append(("add", Cone(lc + np.array([0, 0, 5.0]), lc + np.array([0, 0, 5.9]), 2.1, 0.5), 0.1))  # roof
    gops.append(("add", Sphere(lc + np.array([0, 0, 6.2]), 0.45), 0.05))  # finial
    mlc = np.array([6.0, -6.6, H + 0.2])
    for k_ in range(5):
        a = math.radians(-90 + 45 * (k_ - 2))
        d = np.array([math.cos(a), math.sin(a), 0])
        gops.append(("add", Cone(mlc, mlc + d * 1.6, 0.42, rf(0.22)), 0.08))  # maple leaf lobes
    for c, r in (((7.6, 4.0), 0.7), ((-3.6, -8.6), 0.55), ((9.0, -1.4), 0.5)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.15), (r * 1.2, r, r * 0.7)), 0.15))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the canopy tip above the base top."""
    return HEAD_TOP
