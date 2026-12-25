"""Death Knight, Medium, 25 mm base: a fallen knight risen in blackened plate, standing over a broken
grave with both gauntlets folded on the pommel of a greatsword planted point-down before it, a ragged
cape hanging from its shoulders, and two embers burning in the eye slit of its spiked great helm.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`): a heavy, upright
stance. Plate: a breastplate with a central ridge and a rim, a fauld of three lames, domed pauldrons
with rolled rims and raised spikes, couters, vambraces, poleyns and greaves. Helm: a flat-topped great
helm with a T-shaped eye slit and breaths, a crown of short spikes, and two burning eyes inside the slit.
Sword: a greatsword (`parts.sword_ops`) planted point-down, the fists stacked on the grip. Cape: a hanging
sheet from the shoulders to the calves with vertical folds and a ragged, torn hem.

Base (flagstone): a cracked flagstone floor with a toppled, broken gravestone and a skull.

Generic undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, boot_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import skull_ops, sword_ops

META = {"name": "Death Knight", "diam": 25.0, "size": "M", "height": 24.0, "color": (78, 76, 84)}
TAGS = {"category": "monster", "race": "death knight", "creature_type": "undead", "role": "warrior",
        "weapons": ["greatsword"], "gear": ["cape", "great helm"], "armor": "plate",
        "features": ["burning eyes", "spiked helm", "tattered cape"], "pose": "standing, hands on planted sword"}
HEAD_TOP = None


def build(seed=4013):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.09)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    grip = np.array([0.0, -4.2, Z(15.4)])
    pose = {"scale": 1.0, "pelvis": (0.0, 0.6, Z(15.0)), "pelvis_rot": (0, 0, 0), "chest_rot": (-2, 0, 0),
            "head_rot": (6, 0, 0), "span_mul": 1.15, "head_scale": 0.95, "arm_mul": 1.0, "leg_mul": 1.0,
            "ankle": {-1: (-2.4, 1.4, Z(1.4)), 1: (2.4, 1.0, Z(1.4))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: grip + np.array([-0.2, 0, 0.7]), 1: grip + np.array([0.2, 0, -0.5])},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.3, -0.6)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=0.0, chest_mul=1.15)
    det = []
    chest = J["chest"]
    fwd_c, up_c = Rc @ np.array([0, -1.0, 0]), Rc @ np.array([0, 0, 1.0])
    ops.append(("add", Ellipsoid(chest + fwd_c * 0.6 * s - up_c * 0.2, np.array([2.9, 2.35, 2.65]) * s, Rc), 0.4))  # breastplate
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops += leg_ops(J, sx, trouser=1.15)
        bb, bd = boot_ops(J, sx, cuff=False, top=0.5, ground=H)
        ops += bb
        det += bd
    # fists stacked on the grip, the sword planted point-down
    ax = np.array([0, 0, 1.0])
    for sx in (-1, 1):
        fb, fd = fist_ops(J[("hand", sx)], ax, (sx * 0.2, -1.0, 0.0), s=s * 1.15, rh=config.r_haft(0.5))
        ops += fb
        det += fd
    tip = np.array([0.0, -4.2, H + 0.1])
    sw = sword_ops(tip, ax, blade_len=13.2, spin=90.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(31.0)), h)
    f.apply_ops(ops)
    for op, q, k in det:
        f.apply(q, op, k)
    f.apply_ops(sw)
    # plate details
    f.add(Cone(chest + fwd_c * 2.75 * s + up_c * 1.6, chest + fwd_c * 2.8 * s - up_c * 1.9, rf(0.36), rf(0.36)), k=0.15)  # ridge
    f.add(Torus(chest - up_c * 2.35 * s + fwd_c * 0.4 * s, up_c, 2.65 * s, rf(0.42)), k=0.15)  # breastplate rim
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    for j in range(3):
        f.add(Torus(pel + upp * (0.8 - 0.95 * j), upp, (2.8 + 0.25 * j) * s, rf(0.48)), k=0.2)  # fauld lames
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        out = _n(sh - chest)
        pc = sh + out * 0.35 + up_c * 0.4
        f.add(Ellipsoid(pc, np.array([1.7, 1.7, 1.25]) * s, Rc), k=0.25)  # pauldron
        f.add(Torus(sh + out * 0.35 - up_c * 0.4, _n(out + up_c), 1.62 * s, rf(0.34)), k=0.1)
        for j in range(3):  # pauldron spikes
            d = _n(up_c + out * (0.4 + 0.3 * j) + fwd_c * (j - 1) * 0.4)
            q = pc + d * 1.4 * s
            f.add(Cone(q - d * 0.2, q + d * 1.1, 0.42, rf(0.22)), k=0.08)
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Sphere(el, 1.0 * s), k=0.2)  # couter
        f.add(Cone(el + (wr - el) * 0.25, wr - (wr - el) * 0.05, 0.95 * s, 0.9 * s), k=0.15)  # vambrace
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        f.add(Ellipsoid(kn + np.array([0, -0.4, 0]), np.array([1.1, 0.85, 1.05]) * s), k=0.2)  # poleyn
        f.add(Cone(kn + (an - kn) * 0.2, an + (kn - an) * 0.4, 1.25 * s, 1.05 * s), k=0.15)  # greave
    # great helm: flat-topped barrel, T-slit, breaths, spiked crown, burning eyes
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    up_h, fwd_h, sd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0]), Rh @ np.array([1.0, 0, 0])
    f.add(Cone(P((0, 0, -2.2)), P((0, 0, 2.0)), 2.45 * hs, 2.35 * hs), k=0.3)  # helm barrel
    f.add(Torus(P((0, 0, 1.9)), up_h, 2.3 * hs, rf(0.34)), k=0.08)  # top rim
    f.add(Cone(P((0, -2.45, 1.0)), P((0, -2.45, -2.0)), rf(0.36), rf(0.36)), k=0.1)  # front ridge
    f.sub(Box(P((0, -2.4, 0.45)), np.array([1.7 * hs, 0.6, 0.22 * hs]), 0.05, Rh), k=0.04)  # eye slit
    f.sub(Box(P((0, -2.4, -0.4)), np.array([0.2 * hs, 0.6, 0.9 * hs]), 0.05, Rh), k=0.04)  # T stem
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.7, -2.0, 0.45)), 0.3 * hs), k=0.03)  # burning eyes
        for j in range(3):  # breaths
            f.sub(Sphere(P((sx * (0.9 + 0.35 * j), -2.25, -1.0 - 0.15 * j)), 0.2 * hs), k=0.03)
    for j in range(8):  # crown spikes
        a = 2 * math.pi * j / 8
        q = P((2.1 * math.cos(a), 2.1 * math.sin(a), 2.0))
        ln = 1.4 if j % 2 == 0 else 0.9
        f.add(Cone(q, q + up_h * ln + (q - P((0, 0, 2.0))) * 0.1, 0.45, rf(0.22)), k=0.06)
    # cape: a hanging sheet from the shoulders with folds and a torn hem
    back = -fwd_c
    t = config.fdm_pick(0.45, 0.55)
    for j in range(9):
        u = -1 + 2 * j / 8
        top = chest + back * 2.2 * s + up_c * 1.9 * s + J["Rc"] @ np.array([u * 2.6, 0, 0]) * s
        hem_z = Z(5.4 + rng.uniform(-1.2, 1.2))
        bot = np.array([top[0] * 1.25, top[1] + 2.0 + 0.6 * abs(u), hem_z])
        f.add(Cone(top, bot, 0.6 + t, 0.75 + t), k=0.5)  # vertical folds blend into the sheet
        if j % 2 == 0:
            f.sub(Sphere(bot + np.array([0, 0, -0.4]), 0.75), k=0.1)  # torn notches
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0, 2.0))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # toppled, broken gravestone and a skull
    gops = []
    gs = np.array([-6.6, 4.8, H + 0.7])
    Mg = rot_matrix(0, 0, 30)
    gops.append(("add", Box(gs, np.array([2.4, 1.6, 0.7]), 0.25, Mg), 0.1))  # slab lying down
    gops.append(("add", Ellipsoid(gs + Mg @ np.array([0, 1.6, 0.0]), np.array([2.4, 1.2, 0.7]), Mg), 0.2))  # round top
    gops.append(("sub", Box(gs + Mg @ np.array([-1.2, -1.2, 0.0]), np.array([1.0, 0.6, 1.0]), 0.0, Mg @ rot_matrix(0, 0, 35)), 0.05))  # broken corner
    gops.append(("sub", Box(gs + Mg @ np.array([0, 0.3, 0.72]), np.array([1.4, 0.12, 0.08]), 0.02, Mg), 0.02))  # inscription line
    gops.append(("sub", Box(gs + Mg @ np.array([0, -0.4, 0.72]), np.array([1.0, 0.12, 0.08]), 0.02, Mg), 0.02))
    gops += skull_ops(np.array([6.4, -5.8, H + 0.9]), yaw=30.0, pitch=-8.0, scale=0.65)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the helm above the base top (crown spikes excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_knight.py",
#  "items": [
#   {"id": "detail:death_knight", "name": "Death Knight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/death_knight.jpg", "hp_note": "Undead knight", "engraved": "Undead knight",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb"],
#     "features": ["burning eyes", "spiked helm", "tattered cape"],
#     "gear": ["cape", "great helm"],
#     "pose": ["standing, hands on planted sword"],
#     "race": ["death knight"],
#     "role": ["warrior"],
#     "weapons": ["greatsword"]}}
#  ]}
# ///
