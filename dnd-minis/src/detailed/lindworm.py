"""Lindworm, Large, 50 mm base: the wingless serpent-dragon of Norse and Germanic folklore, which lives deep in
the forest and broods over a treasure that grows as it grows. It rears out of its own coil over the hoard, its
only two legs planted on the gold, jaws open at whoever has come for it.

Head, claws, scale texture and back spines from the Young Dragon (`young_dragon.py`). Built here:
- Body: one seamless tube from the skull down the reared neck and once round the base to a raised tail tip.
- Two short, strong forelegs under the chest, three clawed toes each. No wings, no hind legs.
- Hoard: a mound of overlapping coins with a goblet, a ring crown and a half-buried round shield.

Base (earth): forest floor with a mossy stone and toadstools.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, field_from_ops, rot_matrix
from detailed import young_dragon as yd
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus, mushroom_ops
from detailed.undead import tube_chunks

META = {"name": "Lindworm", "diam": 50.0, "size": "L", "height": 27.0, "color": (86, 104, 70)}
TAGS = {"category": "monster", "race": "lindworm", "creature_type": "dragon", "role": "hoard guardian",
        "weapons": ["bite", "claws"], "gear": ["treasure hoard"], "armor": "scale",
        "features": ["two legs", "wingless", "serpent body", "horns", "back spines", "coins", "goblet", "crown"],
        "pose": "reared out of its coil over a hoard, jaws open"}
HEAD_TOP = None
MOUND = np.array([0.0, -5.0])


def mound_z(x, y):
    """Height of the hoard above the base top."""
    q = ((x - MOUND[0]) / 8.6) ** 2 + ((y - MOUND[1]) / 6.6) ** 2
    return 3.0 * math.sqrt(max(0.0, 1.0 - q))


def build(seed=2061):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    t_fin = config.fdm_pick(0.7, 1.1)
    ctrl = [(0, -5.2, 22.4), (0, -3.6, 20.0), (0, -1.8, 16.6), (0, -0.6, 12.6), (0.3, 1.4, 8.6), (1.8, 5.2, 5.0),
            (6.0, 10.2, 2.9), (12.0, 10.4, 2.3), (16.2, 4.6, 2.1), (16.0, -4.0, 1.9), (10.6, -12.6, 1.7),
            (1.5, -16.4, 1.5), (-8.0, -14.8, 1.3), (-15.0, -8.0, 1.2), (-16.6, 0.6, 1.2), (-13.4, 8.0, 1.5), (-9.0, 11.6, 3.4),
            (-7.6, 12.4, 6.2)]
    P = yd.catmull([(x, y, H + z) for x, y, z in ctrl], 8)
    s = yd.arclen(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    L = s[-1]
    r = np.interp(s, [0, 4, 9, 14, 20, 30, 50, 75, L], [1.7, 1.9, 2.5, 2.9, 2.8, 2.5, 2.0, 1.4, 0.55])
    r = np.maximum(r, config.r_haft(0.5))
    dors = []
    for p, t in zip(P, T):  # the back: behind the reared neck, upward along the ground
        w = np.clip((p[2] - H - 4.0) / 5.0, 0.0, 1.0) * (p[1] < 6.0)
        hint = w * _n((0, 0.85, 0.5)) + (1 - w) * np.array([0, 0, 1.0])
        dors.append(_n(hint - t * (hint @ t)))
    dors = np.asarray(dors)
    # ---- body, chest and head
    ops = [("add", tb, 0.1) for tb in tube_chunks(P, list(r), 20, exact=True)]
    ops.append(("add", Ellipsoid((0, -1.5, H + 12.6), (3.4, 2.9, 3.6), rot_matrix(12, 0, 0)), 1.4))
    hc, hR = np.array([0.0, -7.2, H + 24.8]), rot_matrix(16, 0, 6)
    hb, det, info = yd.head_ops(hc, hR, jaw_open=34.0)
    ops += hb
    ops.append(("add", Cone(P[0], hc + hR @ np.array([0, 1.4, -0.4]), r[0], 1.75), 0.7))
    # ---- the two forelegs, planted on the hoard
    for sx in (-1, 1):
        px, py = sx * 5.0, -7.0 - 0.8 * (sx > 0)
        paw = np.array([px, py, H + mound_z(px, py) + 0.7])
        sh, el = np.array([sx * 2.5, -1.8, H + 13.0]), np.array([sx * 6.4, -2.2, H + 9.0])
        wr = paw + np.array([-sx * 0.1, 1.0, 1.7])
        ops += [("add", Ellipsoid(sh, (1.9, 2.0, 2.5), rot_matrix(0, sx * 25, 0)), 1.1),
                ("add", yd.limb_tube([sh, el, wr, paw], [1.75, 1.25, 0.9, 0.95], n_per=8), 0.5),
                ("add", Ellipsoid((sh + el) / 2 + np.array([0, -0.3, 0.1]), (1.35, 1.4, 1.9), rot_matrix(0, sx * 45, 0)), 0.7),
                ("add", Ellipsoid(paw, (1.35, 1.4, 0.65)), 0.4)]
        for a in (-34, 0, 34):
            d = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), 0.0])
            q = paw + d * 2.7
            q[2] = H + mound_z(q[0], q[1]) + 0.5
            ops.append(("add", yd.limb_tube([paw + d * 0.6, (paw + q) / 2 + np.array([0, 0, 0.45]), q], [0.6, 0.55, 0.48]), 0.15))
            det += yd.claw_ops(q, _n(q - paw), (0, 0, -1.0), 1.5, 0.42)
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 31.5), config.vox(config.fdm_pick(0.12, 0.13)))
    f.apply_ops(ops)
    yd.scale_pass(f, P, r, s, T, dors, [(info["mouth0"], info["mouth1"], 0.9)], seed=seed)
    for op, p, k in det + yd.dorsal_spines(P, r, s, T, dors, t_fin):
        f.apply(p, op, k)
    yd.eye_details(f, info)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m = f.to_manifold()
    # ---- the hoard
    n1 = Noise3(1.4, seed + 1)
    rough = lambda X, Y, Z: 0.18 * n1(X, Y, Z)  # noqa: E731
    g = [("add", Displace(Ellipsoid((MOUND[0], MOUND[1], H - 0.1), (8.6, 6.6, 3.0)), rough, 0.3), 0.0)]
    tc = config.fdm_pick(0.24, 0.4)
    for _ in range(330):
        a, q = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1.12))
        x, y = MOUND[0] + math.cos(a) * 8.6 * q, MOUND[1] + math.sin(a) * 6.6 * q
        c = np.array([x, y, H + mound_z(x, y) + 0.12])
        n = _n(np.array([(x - MOUND[0]) / 8.6 ** 2 * 6, (y - MOUND[1]) / 6.6 ** 2 * 6, 1.0]) + rng.normal(0, 0.28, 3))
        u = _n(np.cross(n, (0.3, 1.0, 0.2)))
        rc = rng.uniform(0.62, 0.85)
        g.append(("add", _FlatEllipse(c, u, np.cross(n, u), n, rc, rc, tc), 0.03))
    c = np.array([-1.2, -10.2, H + mound_z(-1.2, -10.2)])  # goblet, leaning
    ax = _n((-0.35, -0.35, 1.0))
    g += [("add", Cone(c - ax * 0.4, c + ax * 1.5, 0.75, rf(0.34)), 0.1), ("add", Cone(c + ax * 1.4, c + ax * 2.9, 0.5, 1.0), 0.15),
          ("add", Torus(c + ax * 1.5, ax, 0.32, 0.26), 0.05), ("add", Torus(c + ax * 3.4, ax, 1.05, rf(0.25)), 0.05),
          ("sub", Cone(c + ax * 2.9, c + ax * 4.4, 0.62, 0.85), 0.05)]
    c = np.array([1.9, -10.0, H + mound_z(1.9, -10.0) + 0.5])  # crown
    ax = _n((0.35, -0.55, 1.0))
    e1 = _n(np.cross(ax, (0, 1.0, 0)))
    e2 = np.cross(ax, e1)
    g.append(("add", Torus(c, ax, 1.35, 0.42), 0.05))
    for j in range(8):
        d = e1 * math.cos(j * math.pi / 4) + e2 * math.sin(j * math.pi / 4)
        g.append(("add", Cone(c + d * 1.35, c + d * 1.5 + ax * 1.35, 0.42, rf(0.2)), 0.08))
    c = np.array([7.2, -4.4, H + 1.5])  # round shield, half buried
    n = _n((0.75, -0.45, 0.6))
    u = _n(np.cross(n, (0, 0, 1.0)))
    g += [("add", _FlatEllipse(c, u, np.cross(n, u), n, 2.5, 2.5, 0.5), 0.05), ("add", Torus(c + n * 0.2, n, 2.4, rf(0.3)), 0.05),
          ("add", Ellipsoid(c + n * 0.3, (0.8, 0.8, 0.8)), 0.08)]
    # ---- forest floor
    g.append(("add", Displace(Ellipsoid((-4.5, 6.6, H + 0.2), (2.8, 2.2, 2.2)), lambda X, Y, Z: 0.3 * n1(X, Y, Z), 0.4), 0.2))
    for x, y, sc in ((-8.2, 3.4, 1.0), (-9.6, 1.2, 0.75), (12.4, -16.6, 0.9), (14.6, -14.8, 0.7)):
        g += mushroom_ops(np.array([x, y, H - 0.1]), (0.05, -0.1, 1.0), s=sc)
    ground = field_from_ops(g, config.vox(0.11), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return HEAD_TOP
