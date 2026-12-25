"""Scarecrow, Medium, 25 mm base: a malevolent animated scarecrow stepping down off its crooked pole in a
blighted cornfield, a sackcloth body stuffed with straw that bursts from every seam, a carved pumpkin
head with a jagged grin under a battered, wide-brimmed hat, its arms ending in rusted sickle-blade
claws, one raised to slash, a crow perched on its shoulder.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), thin and gangling, the
joints lumpy where the stuffing bunches. Clothes: a patched, ragged coat with a rope belt, baggy
trousers tied at the ankles with twine. Straw: tufts bursting from the collar, cuffs, ankles and the
torn seams. Head: a carved pumpkin with ribs, a stem, triangular eyes and a jagged grin, under a wide,
torn-brimmed hat. Hands: three curved sickle blades each. Crow: perched on the left shoulder.

Base (earth): furrowed soil with broken corn stalks and the crooked crossbar pole it climbed down from.

Engraved HP 36 (Scarecrow).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Scarecrow", "diam": 25.0, "size": "M", "height": 25.0, "color": (170, 140, 90)}
TAGS = {"category": "monster", "race": "scarecrow", "creature_type": "construct", "role": "horror",
        "weapons": ["sickle claws"], "gear": ["hat", "pole"], "armor": "none",
        "features": ["pumpkin head", "straw", "sickle claws", "crow", "patched coat"], "pose": "stepping off its pole, claw raised"}
HEAD_TOP = None


def build(seed=1036):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.086)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 0.6, Z(13.0)), "pelvis_rot": (6, 0, 10), "chest_rot": (12, 0, 14),
            "head_rot": (-6, 0, -18), "span_mul": 0.95, "head_scale": 1.0,
            "ankle": {-1: (-2.2, -3.0, Z(1.6)), 1: (2.0, 3.4, Z(1.6))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-5.6, -3.8, Z(22.4)), 1: (5.8, -3.4, Z(12.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.3), 1: (1.0, 0.4, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.6, chest_mul=0.85)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.1, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.2)
        ops.append(("add", Sphere(J[("elbow", sx)], 0.95 * s), 0.3))  # lumpy stuffed joints
        ops.append(("add", Sphere(J[("knee", sx)], 1.15 * s), 0.3))
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ops.append(("add", Ellipsoid(np.array([an[0], an[1], Z(0.6)]) + tf * 0.9, (0.75, 1.5, 0.55),
                                     np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.3))  # sack-wrapped feet
    # head: a carved pumpkin on the neck
    Rh = J["Rh"]
    hc = J["head"] + Rh @ np.array([0, 0, -0.3])
    ops.append(("add", Ellipsoid(hc, (2.6, 2.4, 2.1), Rh), 0.5))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    for j in range(10):  # pumpkin ribs
        a = 2 * math.pi * j / 10
        f.sub(Cone(P((2.65 * math.cos(a), 2.45 * math.sin(a), 1.6)), P((2.65 * math.cos(a), 2.45 * math.sin(a), -1.6)), 0.2, 0.2), k=0.1)
    f.add(Cone(P((0, 0, 1.9)), P((0.4, 0.3, 3.0)), 0.45, 0.35), k=0.1)  # stem
    for sx in (-1, 1):  # triangular eyes
        q = P((sx * 0.9, -2.3, 0.5))
        f.sub(Box(q, np.array([0.45, 0.6, 0.35]), 0.05, Rh @ rot_matrix(0, sx * 20, 0)), k=0.04)
    f.sub(Box(P((0, -2.3, -0.2)), np.array([0.25, 0.6, 0.3]), 0.05, Rh @ rot_matrix(0, 45, 0)), k=0.03)  # nose
    f.sub(Ellipsoid(P((0, -2.35, -1.0)), (1.5, 0.6, 0.35), Rh), k=0.05)  # grin
    for j in range(4):  # jagged teeth in the grin
        x = -0.9 + 0.6 * j
        f.add(Cone(P((x, -2.15, -0.7 if j % 2 else -1.3)), P((x, -2.2, -1.0)), 0.38, rf(0.36)), k=0.03)
    # ---- battered wide-brimmed hat
    hat = P((0, 0.1, 1.5))
    hn = Rh @ _n(np.array([0.1, 0.15, 1.0]))
    from detailed.bone_devil import _frame_z
    f.add(Ellipsoid(hat, (4.2, 4.0, 0.6), _frame_z(hn)), k=0.15)  # brim
    f.sub(Ellipsoid(hat + Rh @ np.array([3.6, -1.2, 0.0]), (1.0, 0.8, 1.0), Rh), k=0.3)  # torn notch
    f.add(Ellipsoid(hat + hn * 1.4 + Rh @ np.array([0.3, 0.3, 0]), (2.0, 2.0, 1.6), _frame_z(hn)), k=0.3)  # crown, slumped
    f.add(Torus(hat + hn * 0.6, hn, 2.0, 0.4), k=0.1)  # band
    # ---- patched, ragged coat with a rope belt, tied trousers
    f.add(Ellipsoid(Pc((0, 0.1, 0.0)), np.array([2.8, 2.15, 3.2]) * s, Rc), k=0.4)
    for j in range(4):
        tp = f.surface_point(Pc((rng.uniform(-1.6, 1.6), 0, rng.uniform(-1.8, 1.8))), _n(Rc @ np.array([rng.uniform(-0.5, 0.5), -1.0, 0])), t_max=6.0)
        if tp is not None:
            d = _n(tp - J["chest"])
            f.add(Box(tp, np.array([0.9, 0.9, 0.22]), 0.1, np.stack([_n(np.cross(d, (0, 0, 1))), _n(np.cross(d, np.cross(d, (0, 0, 1)))), d], 1)), k=0.05)  # patch
    pel = J["pelvis"]
    up = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(pel + up * 1.0, up, 2.5 * s, rf(0.36)), k=0.12)  # rope belt
    for j in range(12):  # ragged coat skirt
        a = 2 * math.pi * j / 12
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
        q = pel + up * 0.6 + d * 2.3 * s
        f.add(Cone(q, q + d * 0.6 - up * rng.uniform(2.4, 3.6), 0.6, 0.45), k=0.25)
    # ---- straw bursting from the collar, cuffs, ankles and seams
    spots = [(J["neck"], 1.8, 8), (J[("ankle", -1)] + np.array([0, 0, 1.0]), 1.2, 6), (J[("ankle", 1)] + np.array([0, 0, 1.0]), 1.2, 6)]
    for sx in (-1, 1):
        spots.append((J[("wrist", sx)], 1.0, 6))
    spots += [(Pc((1.6, -1.6, -0.8)), 0.8, 5), (Pc((-1.4, 1.8, 0.8)), 0.8, 5)]
    for c, rr, nn in spots:
        for _ in range(nn):
            d = _n(rng.normal(size=3))
            a = c + d * rr * 0.6
            f.add(Cone(a, a + _n(d + np.array([0, 0, -0.2])) * rng.uniform(1.0, 1.8), 0.38, rf(0.34)), k=0.05)
    # ---- sickle-blade claws
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        fd = _n(J[("hand", sx)] - J[("elbow", sx)])
        side = _n(np.cross(fd, (0, 0, 1)) + np.array([0, 0, 1e-3]))
        bend = _n(np.cross(side, fd))
        for j in range(3):
            o = wr + side * (j - 1) * 0.45
            pts = [o + fd * (3.4 * t) + bend * (1.4 * t * t) for t in np.linspace(0, 1, 8)]
            for i in range(len(pts) - 1):
                w = 0.42 - 0.12 * i / 7
                f.add(Cone(pts[i], pts[i + 1], max(w, rf(0.3)), max(w - 0.02, rf(0.3))), k=0.05)
    # ---- a crow perched on the left shoulder
    sh = J[("sh", 1)] + np.array([0.2, 0.4, 1.1])
    f.add(Ellipsoid(sh + np.array([0, 0, 0.6]), (0.7, 1.2, 0.8), rot_matrix(-20, 0, 0)), k=0.2)
    f.add(Sphere(sh + np.array([0, -1.0, 1.3]), 0.55), k=0.15)
    f.add(Cone(sh + np.array([0, -1.4, 1.3]), sh + np.array([0, -2.2, 1.1]), 0.36, rf(0.34)), k=0.05)  # beak
    f.add(Ellipsoid(sh + np.array([0, 1.4, 0.4]), (0.5, 1.0, 0.25), rot_matrix(25, 0, 0)), k=0.1)  # tail
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 2.1 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- furrowed field: broken corn stalks, the crooked crossbar pole
    gops = []
    for j in range(4):
        y = -8.0 + 5.0 * j
        gops.append(("add", Cone((-10.0, y, Z(-0.2)), (10.0, y + 1.0, Z(-0.2)), 0.7, 0.7), 0.3))
    for _ in range(6):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.5, 10.5)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(0.0)])
        d = _n(np.array([rng.normal() * 0.3, rng.normal() * 0.3, 1.0]))
        ln = rng.uniform(3.0, 6.0)
        gops.append(("add", Cone(c, c + d * ln, 0.42, 0.36), 0.05))
        gops.append(("add", Ellipsoid(c + d * ln * 0.6 + np.array([0.6, 0, 0]), (0.9, 0.38, 0.38), rot_matrix(0, -30, rng.uniform(0, 180))), 0.03))  # a leaf
    pc = np.array([5.6, 6.6, Z(0.0)])
    gops += [("add", Cone(pc, pc + np.array([0.6, 0.3, 14.0]), 0.6, 0.5), 0.0),
             ("add", Cone(pc + np.array([-3.4, 0.6, 11.0]), pc + np.array([4.0, 0.0, 12.0]), 0.42, 0.42), 0.1)]
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the pumpkin head above the base top (hat excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/scarecrow.py",
#  "items": [
#   {"id": "detail:scarecrow", "name": "Scarecrow", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/scarecrow.jpg", "hp": 36, "armor_class": 11, "challenge": 1.0, "stat_block": "Scarecrow (Monster Manual 2014)", "engraved": "HP 36",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["slashing"],
#     "environment": ["grassland", "ruins"],
#     "features": ["crow", "patched coat", "pumpkin head", "sickle claws", "straw"],
#     "gear": ["hat", "pole"],
#     "immunity": ["poison"],
#     "pose": ["stepping off its pole, claw raised"],
#     "race": ["scarecrow"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["horror"],
#     "vulnerability": ["fire"],
#     "weapons": ["sickle claws"]}}
#  ]}
# ///
