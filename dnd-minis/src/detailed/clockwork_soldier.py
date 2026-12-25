"""Clockwork Soldier, Medium, 25 mm base: a wind-up automaton guardsman marching stiffly across a
tinkerer's workshop floor, a halberd shouldered at an angle, its great winding key turning in its back,
gears grinding behind an open hatch in its barrel chest.

Skeleton laid out on the human kit's joints (`human.solve_pose`) but built as a machine: a barrel torso
with riveted hoops and an open chest hatch showing meshing gears, a hip drum, ball joints at every
shoulder, elbow, hip, knee and ankle, limbs as plain riveted tubes, flat boot plates, three-fingered
clamp hands; a cylindrical helmet head with a domed top, a slot visor and a plume spike; epaulettes of
stacked discs. On the back a large two-bowed winding key. Halberd: a long haft with an axe blade,
a back spike and a top spike.

Base (flagstone): a workshop floor scattered with loose gears, a coiled spring and a screw.

Generic construct (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.human import solve_pose
from detailed.undead import Tube

META = {"name": "Clockwork Soldier", "diam": 25.0, "size": "M", "height": 25.0, "color": (168, 140, 88)}
TAGS = {"category": "monster", "race": "clockwork", "creature_type": "construct", "role": "guardian",
        "weapons": ["halberd"], "gear": ["winding key", "gears"], "armor": "plate",
        "features": ["gears", "rivets", "ball joints", "winding key"], "pose": "marching, halberd shouldered"}
HEAD_TOP = None


def _gear(f, c, n, ax, r, teeth, t, rf):
    """A gear: a thin disc with teeth round its rim and a hub."""
    ax = _n(ax)
    u = _n(np.cross(ax, (0, 0, 1.0)) if abs(ax[2]) < 0.9 else np.cross(ax, (1.0, 0, 0)))
    v = np.cross(ax, u)
    f.add(_FlatEllipse(c, u, v, ax, r, r, t), k=0.03)
    for j in range(teeth):
        a = 2 * math.pi * j / teeth
        d = u * math.cos(a) + v * math.sin(a)
        f.add(Box(c + d * (r + 0.2), np.array([0.28, 0.28, t]), 0.04, np.stack([np.cross(ax, d), d, ax], 1)), k=0.01)
    f.add(Cone(c - ax * (t + 0.15), c + ax * (t + 0.15), rf(0.35), rf(0.35)), k=0.02)  # hub


def _rivets(f, c, ax, R, n, rf):
    ax = _n(ax)
    u = _n(np.cross(ax, (0, 0, 1.0)) if abs(ax[2]) < 0.9 else np.cross(ax, (1.0, 0, 0)))
    v = np.cross(ax, u)
    for j in range(n):
        a = 2 * math.pi * j / n
        f.add(Sphere(c + (u * math.cos(a) + v * math.sin(a)) * R, rf(0.22)), k=0.02)


def build(seed=1885):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    Z = lambda z: H + z  # noqa: E731
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    pose = {"scale": 0.95, "pelvis": (0.0, 0.6, Z(14.2)), "pelvis_rot": (0, 0, 0), "chest_rot": (0, 0, 0),
            "head_rot": (0, 0, 0), "span_mul": 1.05, "head_scale": 0.95,
            "ankle": {-1: (-2.0, 3.0, Z(1.6)), 1: (2.0, -2.6, Z(2.4))},
            "knee_pole": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "hand": {-1: (-4.6, -1.6, Z(20.0)), 1: (4.4, 1.2, Z(12.6))},
            "elbow_pole": {-1: (-0.6, 0.4, -1.0), 1: (0.6, -0.3, -1.0)}}
    J = solve_pose(pose)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(32.0)), h)
    chest, pel, nk = J["chest"], J["pelvis"], J["neck"]
    # barrel torso, hip drum
    f.add(Cone(pel + np.array([0, 0, 1.2]), nk - np.array([0, 0, 0.6]), 2.6, 2.9), k=0.0)
    f.add(Cone(pel - np.array([0, 0, 0.6]), pel + np.array([0, 0, 1.2]), 2.4, 2.4), k=0.3)
    for z in (pel[2] + 1.8, chest[2], nk[2] - 1.2):
        c = np.array([chest[0], chest[1], z])
        f.add(Torus(c, (0, 0, 1.0), 2.85 + 0.1 * (z > chest[2]), rf(0.32)), k=0.04)  # hoops
        _rivets(f, c + np.array([0, 0, 0.35]), (0, 0, 1.0), 2.95, 12, rf)
    hatch = chest + np.array([0, -2.6, -0.6])
    f.sub(Box(hatch, np.array([1.5, 0.9, 1.5]), 0.2), k=0.05)  # open chest hatch
    _gear(f, hatch + np.array([-0.5, 0.2, 0.3]), 10, (0, -1.0, 0), 0.8, 10, 0.32, rf)
    _gear(f, hatch + np.array([0.7, 0.4, -0.5]), 8, (0, -1.0, 0), 0.6, 8, 0.32, rf)
    f.add(Box(hatch + np.array([1.9, -0.6, 0]), np.array([0.3, 0.8, 1.4]), 0.08, rot_matrix(0, 0, 50)), k=0.02)  # hatch door, swung open
    # limbs: tubes with ball joints
    for sx in (-1, 1):
        sh, el, wr, hd = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        for a, b, r in ((sh, el, 0.75), (el, wr, 0.68), (hp, kn, 0.95), (kn, an, 0.85)):
            f.add(Cone(a, b, r, r * 0.95), k=0.05)
            m = (a + b) / 2
            f.add(Torus(m, _n(b - a), r + 0.05, rf(0.24)), k=0.02)  # band
        for j in (sh, el, hp, kn, an):
            f.add(Sphere(j, 1.05 if j is not sh else 1.3), k=0.1)  # ball joints
        for j in range(3):  # epaulette discs
            f.add(_FlatEllipse(sh + np.array([0, 0, 1.0 + 0.35 * j]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), 1.5 - 0.3 * j, 1.5 - 0.3 * j, 0.28), k=0.02)
        # flat boot plate
        g = np.array([an[0], an[1] - 0.8, an[2] - 1.0])
        f.add(Box(g, np.array([1.0, 1.7, 0.4]), 0.15), k=0.15)
        # clamp hands
        fd = _n(hd - el)
        f.add(Sphere(wr, 0.7), k=0.1)
        side = _n(np.cross(fd, (0, 0, 1.0)))
        for a in (-1, 0, 1):
            q = wr + fd * 0.4 + side * a * 0.35
            f.add(Tube([q, q + fd * 0.8, q + fd * 1.0 - np.cross(fd, side) * 0.5], [0.26, 0.24, 0.22]), k=0.03)
    # the lifted foot is mid-step; the planted foot touches the floor
    # helmet head
    hc = J["head"]
    f.add(Cone(nk, nk + np.array([0, 0, 1.0]), 0.8, 0.8), k=0.1)  # neck
    f.add(Cone(hc - np.array([0, 0, 1.7]), hc + np.array([0, 0, 1.2]), 1.9, 1.9), k=0.1)  # helmet drum
    f.add(Ellipsoid(hc + np.array([0, 0, 1.2]), (1.9, 1.9, 1.0)), k=0.2)  # dome
    f.add(Torus(hc - np.array([0, 0, 1.3]), (0, 0, 1.0), 1.95, rf(0.3)), k=0.03)
    f.sub(Box(hc + np.array([0, -1.9, 0.1]), np.array([1.3, 0.5, 0.22]), 0.05), k=0.03)  # slot visor
    f.add(Cone(hc + np.array([0, 0, 2.1]), hc + np.array([0, 0.3, 3.4]), 0.35, rf(0.22)), k=0.05)  # plume spike
    _rivets(f, hc + np.array([0, 0, -0.7]), (0, 0, 1.0), 1.95, 10, rf)
    # winding key on the back
    kb = chest + np.array([0, 2.8, 0.2])
    f.add(Cone(kb - np.array([0, 0.3, 0]), kb + np.array([0, 2.0, 0]), 0.45, 0.45), k=0.05)
    for sx in (-1, 1):
        f.add(Torus(kb + np.array([sx * 1.4, 2.2, 0]), (0, 1.0, 0), 1.0, rf(0.36)), k=0.05)  # two bows
    # halberd (right hand), shouldered at an angle
    hr = J[("hand", -1)]
    hax = _n(np.array([0.15, 0.55, 0.82]))
    p0, p1 = hr - hax * 5.0, hr + hax * 7.5
    f.add(Cone(p0, p1, config.r_haft(0.4), config.r_haft(0.4)), k=0.05)
    bdir = _n(np.cross(hax, (1.0, 0, 0)))
    bdir = bdir if bdir[1] < 0 else -bdir
    side = np.cross(hax, bdir)
    M = np.stack([side, bdir, hax], 1)
    f.add(Box(p1 - hax * 1.0 + bdir * 1.2, np.array([0.28, 1.2, 1.1]), 0.08, M), k=0.03)  # axe blade
    f.add(Cone(p1 - hax * 1.0 - bdir * 0.3, p1 - hax * 1.0 - bdir * 1.8, 0.35, rf(0.22)), k=0.03)  # back spike
    f.add(Cone(p1, p1 + hax * 2.0, 0.4, rf(0.22)), k=0.03)  # top spike
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 2.2 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # workshop floor: loose gears, a coiled spring, a screw
    g2 = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 4.0), config.vox(0.08))
    for c, r, n in (((-7.0, -5.0), 1.4, 12), ((-5.2, -7.2), 0.9, 9), ((7.2, 5.8), 1.2, 11)):
        _gear(g2, np.array([c[0], c[1], H + 0.3]), n, (0, 0, 1.0), r, n, 0.34, rf)
    sp = [np.array([6.4 + 0.8 * math.cos(t), -6.0 + 0.8 * math.sin(t), H + 0.5 + 0.18 * t]) for t in np.linspace(0, 6 * math.pi, 40)]
    g2.add(Tube(sp, [rf(0.32)] * len(sp)), k=0.02)  # standing coil spring
    g2.add(Cone(np.array([-8.0, 3.0, H + 0.4]), np.array([-5.6, 4.2, H + 0.4]), 0.32, rf(0.2)), k=0.02)  # screw
    g2.add(Cone(np.array([-8.2, 2.9, H + 0.4]), np.array([-8.0, 3.0, H + 0.4]), 0.6, 0.6), k=0.02)
    Xg, Yg, Zg = g2.grid()
    g2.d = np.maximum(g2.d, (H - 0.6) - np.broadcast_to(Zg, g2.d.shape)).astype(np.float32)
    g2.d = np.maximum(g2.d, np.sqrt(np.broadcast_to(Xg, g2.d.shape) ** 2 + np.broadcast_to(Yg, g2.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + g2.to_manifold() + m_fig


def measure_height(m):
    """Top of the helmet dome above the base top (plume and halberd excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/clockwork_soldier.py",
#  "items": [
#   {"id": "detail:clockwork_soldier", "name": "Clockwork Soldier", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/clockwork_soldier.jpg", "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["laboratory"],
#     "features": ["ball joints", "gears", "rivets", "winding key"],
#     "gear": ["gears", "winding key"],
#     "pose": ["marching, halberd shouldered"],
#     "race": ["clockwork"],
#     "role": ["guardian"],
#     "weapons": ["halberd"]}}
#  ]}
# ///
