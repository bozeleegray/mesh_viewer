"""Drow, Medium, 25 mm base: a lithe dark-elf warrior creeping out of an Underdark cavern in a low,
predatory crouch, a curved scimitar held back in the right hand and a small hand crossbow levelled in
the left, its long white hair streaming back over a dark hooded cloak that flares behind it.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), slender (narrow
shoulders, long limbs), in a fitted leather jerkin with a belt and soft high boots (`human.boot_ops`).
Head: the naturalistic head (`bandit_kit.head_ops`) with the Elf Wizard's fine features and long leaf
ears (`elf_wizard.face_ops`), long hair falling in locks down the back. Cloak: a hooded cloak with the
hood thrown back, flaring out behind in a fold-ridged sheet. Scimitar: `bandit_captain.scimitar_ops`.
Hand crossbow: a stock, a short recurved bow with a string and a loaded bolt.

Base (rocky): a cave floor with stalagmites, strands of spider web strung between two of them, and a
small spider.

Engraved HP 13 (SRD 5.1 Drow).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.bandit_captain import scimitar_ops
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.canine import _n
from detailed.elf_wizard import face_ops
from detailed.folk import Torus
from detailed.human import arm_ops, boot_ops, fist_ops, leg_ops, solve_pose, torso_ops

META = {"name": "Drow", "diam": 25.0, "size": "M", "height": 24.0, "color": (70, 66, 84)}
TAGS = {"category": "monster", "race": "drow", "creature_type": "humanoid", "role": "skirmisher",
        "weapons": ["scimitar", "hand crossbow"], "gear": ["cloak", "belt"], "armor": "leather",
        "features": ["pointed ears", "long white hair", "hooded cloak", "dark elf"], "pose": "creeping crouch, crossbow levelled"}
HEAD_TOP = None


def build(seed=1663):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.087)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    g = H - 0.15
    za = g + 1.35
    pose = {"scale": 0.98, "pelvis": (0.0, 1.4, H + 10.2), "pelvis_rot": (14, 0, -10), "chest_rot": (12, 0, -14),
            "head_rot": (-22, 0, 16), "span_mul": 0.92, "head_scale": 1.0, "leg_mul": 1.02, "arm_mul": 1.04,
            "ankle": {-1: (-2.8, 4.0, za), 1: (2.4, -2.6, za)},
            "toe": {-1: (-0.4, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-5.8, 3.2, H + 11.6), 1: (2.6, -8.6, H + 16.4)},
            "elbow_pole": {-1: (-1.0, 0.6, -0.4), 1: (0.6, 0.2, -1.0)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops, det = [], []
    ops += torso_ops(J, belly=-0.4, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.0)
        b, d = boot_ops(J, sx, cuff=True, top=0.62, ground=g)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, ears=False, hair=None, jaw=0.9, age=0.2)
    ops += hb
    fo, eo = face_ops(J, P)
    det += hd + fo + eo
    # scimitar held back in the right hand, crossbow levelled in the left
    hr, hl = J[("hand", -1)], J[("hand", 1)]
    sax = _n(np.array([-0.3, 0.8, -0.5]))
    fb, fd = fist_ops(hr, sax, (-0.4, 0.0, 1.0), s=s, rh=config.r_haft(0.36))
    ops += fb
    det += fd
    ops += scimitar_ops(hr, sax, np.array([1.0, 0.0, 0.2]), 7.4, s)
    aim = _n(np.array([-0.1, -1.0, 0.05]))
    fb, fd = fist_ops(hl, (0.0, 0.0, 1.0), (1.0, 0.0, 0.0), s=s, rh=0.36)
    ops += fb
    det += fd
    side = _n(np.cross(aim, (0, 0, 1.0)))
    cb0 = hl + np.array([0, 0, 0.5])
    ops.append(("add", Box(cb0 + aim * 1.2, np.array([0.4, 2.4, 0.42]), 0.1, np.stack([side, aim, np.array([0, 0, 1.0])], 1)), 0.08))  # stock
    bc = cb0 + aim * 3.6
    for sg in (-1, 1):
        tip = bc + side * sg * 2.6 + aim * 0.6
        ops.append(("add", Cone(bc, bc + side * sg * 1.5 - aim * 0.2, 0.42, 0.36), 0.06))  # bow arms, recurved
        ops.append(("add", Cone(bc + side * sg * 1.5 - aim * 0.2, tip, 0.36, rf(0.3)), 0.05))
        ops.append(("add", Cone(tip, cb0 + aim * 2.0, rf(0.28), rf(0.28)), 0.03))  # string
    ops.append(("add", Cone(cb0 + aim * 0.8 + np.array([0, 0, 0.35]), bc + aim * 0.9 + np.array([0, 0, 0.35]), rf(0.28), rf(0.28)), 0.03))  # bolt
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 25.0), h)
    f.apply_ops(ops)
    for op, q, k in det:
        f.apply(q, op, k)
    # leather jerkin edge, belt
    pel = J["pelvis"]
    up = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(pel + up * 1.0, up, 2.75 * s, rf(0.36)), k=0.12)
    f.add(Box(pel + up * 1.0 + Rp @ np.array([0, -2.7, 0]) * s, np.array([0.6, 0.25, 0.45]), 0.08, Rp), k=0.05)  # buckle
    # long white hair: a mass over the crown and locks down the back
    Rh = J["Rh"]
    hs = J["hs"]
    f.add(Ellipsoid(P((0, 0.55, 0.75)), np.array([2.25, 2.5, 2.25]) * hs, Rh), k=0.3)
    for j in range(7):  # locks streaming down the back
        a = P(((j - 3) * 0.55, 1.9, 0.6))
        b = a + np.array([0.0, 2.6, -6.0]) + Rc @ np.array([(j - 3) * 0.4, 0, 0])
        f.add(Cone(a, b, 0.75, rf(0.4)), k=0.35)
    for sx in (-1, 1):  # side locks falling past the ears to the shoulders
        for j in range(2):
            a = P((sx * (1.8 + 0.2 * j), 0.2 + 0.6 * j, 0.8))
            b = a + Rh @ np.array([sx * 0.4, 0.4, -3.4]) + np.array([0, 0.6, 0])
            f.add(Cone(a, b, 0.6, rf(0.38)), k=0.3)
    for j in range(5):  # fringe over the brow
        a = P(((j - 2) * 0.55, -1.0, 2.0))
        f.add(Cone(a, a + Rh @ np.array([(j - 2) * 0.15, -0.9, -0.7]), 0.5, rf(0.36)), k=0.2)
    # hooded cloak: the hood thrown back over the shoulders, the sheet flaring behind
    nk = J["neck"]
    f.add(Torus(nk + Rc @ np.array([0, 0.6, -0.3]), Rc @ np.array([0, 0.4, 1.0]), 2.0 * s, 0.7), k=0.3)  # hood folds round the neck
    back = Rc @ np.array([0, 1.0, 0])
    for j in range(7):
        x = (j - 3) * 0.95
        top = J["chest"] + Rc @ np.array([x * 0.8, 1.9, 2.0]) * s
        bot = np.array([x * 1.5, pel[1] + 6.0 + 0.4 * abs(j - 3), H + 3.2 + 0.5 * (j % 2)])
        f.add(Cone(top, bot, 0.62, 0.5), k=0.6)  # fold-ridged cloak sheet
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
    # ---- cave floor: stalagmites, web strands, a small spider
    gops = []
    sts = [((-8.2, -3.6), 5.4), ((-6.0, -7.6), 3.2), ((8.4, 4.4), 6.2), ((7.2, -6.4), 2.6)]
    for (x, y), hh in sts:
        q = np.array([x, y, H - 0.2])
        gops.append(("add", Cone(q, q + np.array([0.2, 0.1, hh]), 1.4, rf(0.36)), 0.3))
    for t in (0.35, 0.55, 0.75):  # web strands strung between the two left stalagmites
        a = np.array([-8.2, -3.6, H + 5.4 * t])
        b = np.array([-6.0, -7.6, H + 3.2 * t + 0.4])
        gops.append(("add", Cone(a, b, rf(0.3), rf(0.3)), 0.05))
    gops.append(("add", Cone(np.array([-8.2, -3.6, H + 2.4]), np.array([-6.0, -7.6, H + 2.6]) + np.array([0.6, 0.8, 0.0]), rf(0.3), rf(0.3)), 0.05))
    sp = np.array([5.0, 8.4, H + 0.5])  # small spider
    gops.append(("add", Ellipsoid(sp, (0.8, 1.0, 0.6)), 0.2))
    gops.append(("add", Sphere(sp + np.array([0, -1.0, 0]), 0.5), 0.2))
    for sg in (-1, 1):
        for k_ in range(4):
            a = sp + np.array([sg * 0.5, -0.6 + 0.4 * k_, 0.1])
            gops.append(("add", Cone(a, a + np.array([sg * 1.0, -0.4 + 0.3 * k_, 0.5]), rf(0.3), rf(0.28)), 0.05))
            gops.append(("add", Cone(a + np.array([sg * 1.0, -0.4 + 0.3 * k_, 0.5]), a + np.array([sg * 1.6, -0.6 + 0.4 * k_, -0.5]), rf(0.28), rf(0.26)), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/drow.py",
#  "items": [
#   {"id": "detail:drow", "name": "Drow", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/drow.jpg", "hp": 13, "armor_class": 15, "challenge": 0.25, "stat_block": "Drow (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark"],
#     "features": ["dark elf", "hooded cloak", "long white hair", "pointed ears"],
#     "gear": ["belt", "cloak"],
#     "origin": ["norse", "scottish"],
#     "pose": ["creeping crouch, crossbow levelled"],
#     "race": ["drow"],
#     "role": ["skirmisher"],
#     "weapons": ["hand crossbow", "scimitar"]}}
#  ]}
# ///
