"""Invisible Stalker, Medium, 25 mm base: an air elemental hunter made visible only by the wind it is
made of, lunging forward over a windswept courtyard with both clawed hands reaching. The figure is a
humanoid outline built from streaming, spiralling currents of air, its legs dissolving into a whirling
funnel that tears up leaves and dust from the flagstones.

Body: the human kit's pose (`human.solve_pose`) gives the joints. Every segment (spine, neck, upper arms,
forearms) is wound with several helical wind-streams. Each stream is a tapering tube that spirals round
the segment at its own phase, so the limbs read as hollow cages of moving air. A faint inner core keeps
the figure in one body. Head: a swirl of streams round a small hollow, with two eye-glints. Hands: five
streaming claw-currents that curl to points. Legs: below the hips the streams flare into a whirlwind
funnel spinning down to the ground, with fallen leaves caught up in it.

Base (flagstone): a courtyard with scattered leaves and a toppled urn.

Engraved HP 104 (SRD 5.1 Invisible Stalker).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.human import solve_pose

META = {"name": "Invisible Stalker", "diam": 25.0, "size": "M", "height": 24.0, "color": (190, 206, 214)}
TAGS = {"category": "monster", "race": "invisible stalker", "creature_type": "elemental", "role": "hunter",
        "weapons": ["slam"], "gear": [], "armor": "none",
        "features": ["wind body", "whirlwind legs", "swirling currents", "invisible"], "pose": "lunging, hands reaching"}
HEAD_TOP = None


def _frame(d):
    d = _n(d)
    a = np.cross(d, (0, 0, 1.0))
    if np.linalg.norm(a) < 1e-3:
        a = np.cross(d, (1.0, 0, 0))
    a = _n(a)
    return a, np.cross(d, a)


def _helix(ops, a, b, r0, r1, turns, phase, rt, n=14, k=0.08):
    """A wind-stream spiralling from a to b, radius r0 -> r1 round the axis, tube radius rt."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    u, v = _frame(b - a)
    pts = []
    for i in range(n + 1):
        t = i / n
        ang = phase + 2 * math.pi * turns * t
        r = r0 + (r1 - r0) * t
        pts.append(a + (b - a) * t + (u * math.cos(ang) + v * math.sin(ang)) * r)
    for i in range(n):
        ops.append(("add", Cone(pts[i], pts[i + 1], rt, rt), k))
    return pts


def build(seed=1651):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.088)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rt = rf(0.36)
    pose = {"scale": 1.0, "pelvis": (0.0, 1.2, H + 11.6), "pelvis_rot": (16, 0, 0), "chest_rot": (14, 0, 0),
            "head_rot": (-20, 0, 0), "span_mul": 1.05, "head_scale": 1.0,
            "ankle": {-1: (-1.5, 1.6, H + 3.0), 1: (1.5, 1.6, H + 3.0)},
            "hand": {-1: (-3.6, -8.6, H + 17.0), 1: (3.8, -7.8, H + 14.4)},
            "elbow_pole": {-1: (-1.0, 0.2, -0.4), 1: (1.0, 0.2, -0.4)}}
    J = solve_pose(pose)
    ops = []
    pel, chest, neck, head = J["pelvis"], J["chest"], J["neck"], J["head"]
    # faint inner core, so it stays one body
    ops.append(("add", Cone(pel, chest, 1.2, 1.4), 0.4))
    ops.append(("add", Cone(chest, neck, 1.4, 0.7), 0.4))
    # torso: a cage of streams from the hips to the shoulders
    for j in range(7):
        _helix(ops, pel, chest + (neck - chest) * 0.55, 2.3, 2.6 - 0.5 * (j % 2), 0.9 + 0.12 * j, 2 * math.pi * j / 7, rt, n=18)
    for sx in (-1, 1):
        ops.append(("add", Cone(neck, J[("sh", sx)], 0.7, 0.6), 0.3))  # shoulder line
        sh, el, wr, hd = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        ops.append(("add", Cone(sh, el, 0.5, 0.45), 0.2))
        ops.append(("add", Cone(el, wr, 0.45, 0.4), 0.2))
        for j in range(3):
            ph = 2 * math.pi * j / 3
            _helix(ops, sh, el, 1.0, 0.85, 1.0, ph, rt, n=10)
            _helix(ops, el, wr, 0.85, 0.65, 1.1, ph + 0.5, rt, n=10)
        # streaming claw-currents
        fwd = _n(hd - wr)
        u, v = _frame(fwd)
        for k_ in range(5):
            a = -0.8 + 0.4 * k_
            base_ = wr + fwd * 0.6 + u * a * 0.6
            ctrl = [base_, base_ + fwd * 1.0 + u * a * 0.4, base_ + fwd * 1.8 + u * a * 0.5 - v * 0.6, base_ + fwd * 2.0 + u * a * 0.4 - v * 1.4]
            pts = [(1 - t) ** 3 * ctrl[0] + 3 * (1 - t) ** 2 * t * ctrl[1] + 3 * (1 - t) * t * t * ctrl[2] + t ** 3 * ctrl[3]
                   for t in np.linspace(0, 1, 7)]
            for i in range(6):
                ops.append(("add", Cone(pts[i], pts[i + 1], max(0.42 - 0.03 * i, rt), max(0.39 - 0.03 * i, rt)), 0.06))
    # head: a swirl round a small hollow
    for j in range(5):
        _helix(ops, neck, head + (head - neck) * 0.35, 1.1, 1.5, 1.1, 2 * math.pi * j / 5, rt, n=12)
    ops.append(("add", Ellipsoid(head + np.array([0, 0, 0.3]), (1.55, 1.65, 1.8)), 0.5))
    # legs: a whirlwind funnel from the hips spinning down to the ground
    fb = np.array([pel[0], pel[1] + 0.6, H + 0.4])
    for j in range(9):
        _helix(ops, pel + np.array([0, 0, -0.6]), fb, 2.6, 0.7 + 0.25 * (j % 3), 2.2 + 0.15 * j, 2 * math.pi * j / 9, rt, n=26)
    ops.append(("add", Cone(pel, fb + np.array([0, 0, 0.6]), 1.2, 0.8), 0.4))  # funnel core
    for j in range(5):  # debris caught in the funnel
        t = rng.uniform(0.2, 0.8)
        a = rng.uniform(0, 2 * math.pi)
        c = pel + (fb - pel) * t
        r = 2.6 + (0.9 - 2.6) * t + 0.2
        q = c + np.array([math.cos(a) * r, math.sin(a) * r, 0])
        ops.append(("add", Ellipsoid(q, (0.7, 0.45, 0.38), rot_matrix(rng.uniform(0, 60), 0, math.degrees(a))), 0.12))  # leaf
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 26.0), h)
    f.apply_ops(ops)
    Rh = J["Rh"]
    f.sub(Ellipsoid(head + Rh @ np.array([0, -1.5, 0.1]), (0.9, 0.6, 0.8), Rh), k=0.2)  # hollow face
    for sx in (-1, 1):
        f.add(Sphere(head + Rh @ np.array([sx * 0.45, -1.05, 0.35]), rf(0.34)), k=0.04)  # eye-glints
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- courtyard: scattered leaves, a toppled urn, a swirl of dust round the funnel
    gops = []
    for _ in range(9):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(5.0, 10.5)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), H + 0.15), (0.8, 0.5, 0.3), rot_matrix(0, 0, rng.uniform(0, 180))), 0.05))
    uc = np.array([-7.0, 6.0, H + 1.3])  # toppled urn
    gops.append(("add", Ellipsoid(uc, (1.4, 2.0, 1.3), rot_matrix(0, 0, 30)), 0.2))
    gops.append(("add", Cone(uc + rot_matrix(0, 0, 30) @ np.array([0, -1.8, 0]), uc + rot_matrix(0, 0, 30) @ np.array([0, -2.8, 0.1]), 0.8, 1.0), 0.2))
    gops.append(("sub", Sphere(uc + rot_matrix(0, 0, 30) @ np.array([0, -3.0, 0.1]), 0.7), 0.1))
    for j in range(3):  # dust swirl rings round the funnel foot
        r = 2.0 + 1.1 * j
        n = 16
        for i in range(n - 3):
            a0, a1 = 2 * math.pi * i / n + j, 2 * math.pi * (i + 1) / n + j
            gops.append(("add", Cone((fb[0] + r * math.cos(a0), fb[1] + r * math.sin(a0), H + 0.2),
                                     (fb[0] + r * math.cos(a1), fb[1] + r * math.sin(a1), H + 0.2), 0.36, 0.36), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (reaching hands excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/invisible_stalker.py",
#  "items": [
#   {"id": "detail:invisible_stalker", "name": "Invisible Stalker", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/invisible_stalker.jpg", "hp": 104, "armor_class": 14, "challenge": 6.0, "stat_block": "Invisible Stalker (SRD 5.1)", "engraved": "HP 104",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "laboratory", "plane-of-air", "swamp", "temple", "urban"],
#     "features": ["invisible", "swirling currents", "whirlwind legs", "wind body"],
#     "immunity": ["poison"],
#     "pose": ["lunging, hands reaching"],
#     "race": ["invisible stalker"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["hunter"],
#     "weapons": ["slam"]}}
#  ]}
# ///
