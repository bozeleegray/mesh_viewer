"""Azer, Medium, 25 mm base: a stocky dwarf-like being of living bronze striding across a forge floor of
cracked basalt, a heavy warhammer raised over its right shoulder and a round bronze shield on its left
arm. Its hair and beard are a mane of flames, its body is smooth, plated metal with riveted seams, and
it wears only a short kilt of bronze scales and a wide belt.

Body on the human kit with the Dwarf proportions (`dwarf.DWARF`: short, broad, a large head) and the
dwarven face (`dwarf.dwarf_face_ops`: heavy brow, bulbous nose, broad cheekbones). Metal: plate seams cut
round the chest, upper arms and thighs with rivets along them. Fire: the Flameskull's licking flames
(`flameskull.lick`) as a mane streaming up and back off the scalp and a forked beard of flames. Kilt: a
skirt of overlapping scale rows below the wide belt (`dwarf.wide_belt`). Warhammer: a long haft with a
squared, flanged head and a back spike. Shield: the Human Fighter's round shield (`human_fighter.shield`).

Base (rocky): a forge floor of cracked basalt slabs with glowing seams (raised rims), an anvil and a
scatter of hammered ingots.

Engraved HP 39 (SRD 5.1 Azer).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.canine import _n
from detailed.dwarf import DWARF, dwarf_face_ops, wide_belt
from detailed.flameskull import lick
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.human_fighter import shield

META = {"name": "Azer", "diam": 25.0, "size": "M", "height": 22.0, "color": (176, 120, 64)}
TAGS = {"category": "monster", "race": "azer", "creature_type": "elemental", "role": "warrior",
        "weapons": ["warhammer"], "gear": ["shield", "belt", "anvil"], "armor": "scale",
        "features": ["bronze body", "flaming hair", "flaming beard", "riveted seams"], "pose": "striding, hammer raised"}
HEAD_TOP = None
CROWN = 21.5


def build(seed=1583):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.085)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    g = H - 0.15
    za = g + 1.35
    p = dict(DWARF, pelvis=(0.0, 0.0, 0.0), pelvis_rot=(-4, 0, 12), chest_rot=(6, 0, 8), head_rot=(-6, 0, -10),
             ankle={1: (2.6, 2.2, za), -1: (-2.6, -2.6, za)},
             toe={1: (0.3, -1.0, 0), -1: (-0.3, -1.0, 0)},
             knee_pole={1: (0.3, -1.0, 0.0), -1: (-0.3, -1.0, 0.0)},
             hand={-1: (-4.2, 0.6, H + CROWN - 2.4), 1: (4.6, -2.6, H + CROWN - 9.0)},
             elbow_pole={-1: (-1.0, 0.3, -0.4), 1: (1.0, 0.2, -0.6)})
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J = solve_pose(p)
    s, hs, Rc, Rp = J["s"], J["hs"], J["Rc"], J["Rp"]
    ops, det = [], []
    ops += torso_ops(J, belly=0.5, chest_mul=1.3)
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ (np.array([0, -0.9, 0.3]) * s), np.array([3.6, 1.6, 2.8]) * s, Rc), 1.2))
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.15)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], g + 0.55]) + tf * 0.7
        ops.append(("add", Cone(an, fc, 0.85, 0.8), 0.3))
        ops.append(("add", Ellipsoid(fc + tf * 0.5, (1.0, 1.55, 0.6), np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.2))  # metal foot
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=1.15, age=0.6)
    ops += hb
    det += hd + dwarf_face_ops(J, P)
    # fists: the right (-1) on the hammer haft, the left (+1) gripping the shield straps
    hand_r, hand_l = J[("hand", -1)], J[("hand", 1)]
    hax = _n(np.array([-0.6, 0.45, 0.7]))  # haft runs up, back and out over the right shoulder
    fb, fd = fist_ops(hand_r, hax, (-0.8, 0.1, 0.3), s=s * 1.05, rh=config.r_haft(0.48))
    ops += fb
    det += fd
    fb, fd = fist_ops(hand_l, (0.0, 0.2, 1.0), (1.0, 0.0, 0.0), s=s * 1.05, rh=0.4)
    ops += fb
    det += fd
    # warhammer
    butt = hand_r - hax * 2.2
    top = hand_r + hax * 7.6
    rh = config.r_haft(0.48)
    ops.append(("add", Cone(butt, top, rh, rh), 0.0))
    hd_ax = _n(np.cross(hax, (1.0, 0, 0)))  # striking direction: forward
    if hd_ax[1] > 0:
        hd_ax = -hd_ax
    Rhm = np.stack([np.cross(hd_ax, hax), hd_ax, hax], 1)
    hc = top - hax * 0.4
    ops.append(("add", Box(hc + hd_ax * 0.5, np.array([0.9, 1.3, 0.9]), 0.15, Rhm), 0.1))  # squared head
    ops.append(("add", Box(hc + hd_ax * 1.75, np.array([1.1, 0.3, 1.1]), 0.08, Rhm), 0.05))  # striking face flange
    ops.append(("add", Cone(hc - hd_ax * 0.6, hc - hd_ax * 2.2, 0.55, rf(0.24)), 0.1))  # back spike
    ops.append(("add", Cone(top, top + hax * 0.9, 0.4, rf(0.24)), 0.08))  # top spike
    # ---- field
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + CROWN + 6.5), h)
    f.apply_ops(ops)
    for op, q, k in det:
        f.apply(q, op, k)
    wide_belt(f, J)
    # metal plate seams with rivets
    cc = J["chest"]
    up_c = Rc @ np.array([0, 0, 1.0])
    for z in (-1.0, 1.2):
        ring = cc + up_c * z * s
        f.sub(Torus(ring, up_c, 3.15 * s, 0.1), k=0.04)
    for sx in (-1, 1):
        for a, b, rr in ((J[("sh", sx)], J[("elbow", sx)], 1.05), (J[("hip", sx)], J[("knee", sx)], 1.55)):
            ax = _n(b - a)
            m = a + (b - a) * 0.5
            f.sub(Torus(m, ax, rr * s * 1.1, 0.09), k=0.03)
            nrm = _n(np.cross(ax, (0, 0, 1.0)) + np.array([0, 1e-3, 0]))
            for j in range(4):
                ang = 2 * math.pi * j / 4
                dd = _n(nrm * math.cos(ang) + np.cross(ax, nrm) * math.sin(ang))
                tp = f.surface_point(m + ax * 0.4, dd, t_max=4.0)
                if tp is not None:
                    f.add(Sphere(tp, rf(0.32)), k=0.1)
    # scale kilt below the belt
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    for row in range(3):
        z = 0.6 - 1.0 * row
        n_ = 12
        for j in range(n_):
            a = 2 * math.pi * (j + 0.5 * (row % 2)) / n_
            d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
            c = pel + upp * z * s + d * (3.1 + 0.25 * row) * s
            f.add(Ellipsoid(c, np.array([0.75, 0.45, 0.7]) * s, np.stack([_n(np.cross(upp, d)), d, upp], 1) @ rot_matrix(-12, 0, 0)), k=0.1)
    # round bronze shield on the left forearm
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    sc = el + (wr - el) * 0.55 + _n(np.array([0.6, -1.0, 0.05])) * 1.2
    shield(f, sc, _n(np.array([0.6, -1.0, 0.05])), (0, 0, 1.0), seed)
    # ---- fire: mane off the scalp and a forked beard of flames
    fops = []
    Rh = J["Rh"]
    for j in range(11):  # mane: flames streaming up and back off the scalp
        a = math.pi * (0.05 + 0.9 * j / 10)
        root = P((1.3 * math.cos(a), 0.4 + 0.9 * math.sin(a), 1.6 + 0.6 * math.sin(a)))
        d = Rh @ _n(np.array([0.35 * math.cos(a), 0.45, 1.0]))
        lick(fops, root, d, rng.uniform(3.4, 4.6), rf(0.95), rng, curl=Rh @ np.array([0, 1.0, 0.6]), fork=j % 3 == 0, n=8)
    fops.append(("add", Ellipsoid(P((0, -1.7, -2.3)), np.array([1.3, 0.8, 0.9]) * hs, Rh), 0.4))  # beard mass
    for sx in (-1, 0, 1):  # beard flames licking forward and up
        root = P((sx * 0.7, -2.3, -2.6))
        d = Rh @ _n(np.array([sx * 0.35, -1.0, 0.15]))
        lick(fops, root, d, 2.2 - 0.3 * abs(sx), rf(0.75), rng, curl=(0, 0, 1.0), fork=False, n=7)
    for op, q, k in fops:
        f.apply(q, op, k)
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
    # ---- forge floor: glowing seams between basalt slabs, an anvil, ingots
    gops = []
    for _ in range(5):
        a0 = rng.uniform(0, 2 * math.pi)
        q0 = np.array([rng.uniform(-9, 9), rng.uniform(-9, 9), H])
        for k_ in range(3):
            a0 += rng.uniform(-0.7, 0.7)
            q1 = q0 + np.array([math.cos(a0), math.sin(a0), 0]) * rng.uniform(2.0, 3.2)
            gops.append(("add", Cone(q0 + np.array([0, 0, 0.05]), q1 + np.array([0, 0, 0.05]), 0.38, 0.36), 0.15))
            q0 = q1
    av = np.array([6.6, 5.6, H])  # anvil
    gops += [("add", Box(av + np.array([0, 0, 0.6]), np.array([1.0, 0.8, 0.6]), 0.1), 0.2),
             ("add", Box(av + np.array([0, 0, 1.6]), np.array([0.6, 0.5, 0.5]), 0.08), 0.15),
             ("add", Box(av + np.array([0, -0.3, 2.35]), np.array([0.8, 1.6, 0.35]), 0.08), 0.1),
             ("add", Cone(av + np.array([0, -1.9, 2.4]), av + np.array([0, -3.0, 2.3]), 0.4, rf(0.24)), 0.08)]  # horn
    for c, a in (((-7.0, 5.0), 20), ((-6.0, 6.6), -15), ((8.4, -5.0), 60)):
        gops.append(("add", Box(np.array([c[0], c[1], H + 0.3]), np.array([1.0, 0.45, 0.3]), 0.1, rot_matrix(0, 0, a)), 0.05))  # ingots
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (flames excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/azer.py",
#  "items": [
#   {"id": "detail:azer", "name": "Azer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/azer.jpg", "hp": 39, "armor_class": 15, "challenge": 2.0, "stat_block": "Azer (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning", "fire"],
#     "environment": ["caves", "plane-of-fire"],
#     "features": ["bronze body", "flaming beard", "flaming hair", "riveted seams"],
#     "gear": ["anvil", "belt", "shield"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, hammer raised"],
#     "race": ["azer"],
#     "role": ["warrior"],
#     "weapons": ["warhammer"]}}
#  ]}
# ///
