"""Duergar, Medium, 25 mm base: a grim, gaunt gray dwarf of the deep tunnels advancing out of a
mine shaft, a heavy war pick raised over its right shoulder and a spiked iron shield on its left arm,
clad in scale mail and a spiked iron skullcap, its long beard bound in iron rings and its sunken eyes
glaring from under a heavy brow.

Body on the human kit with the Dwarf proportions (`dwarf.DWARF`) and the dwarven face
(`dwarf.dwarf_face_ops`), leaner than the Azer's. Armour: a scale-mail coat of shingled scale rows from
the chest to the knees, under a wide belt (`dwarf.wide_belt`), and heavy boots. Head: the riveted dwarf
skull cap (`dwarf.skull_cap`) with three iron spikes, and a long beard (`dwarf.beard_mass`) gathered into a
braid with iron rings (`dwarf.braid`). War pick: a long haft with a curved, downswept spike and a hammer
back. Shield: the Human Fighter's round shield with an iron spike on its boss.

Base (rocky): a mine floor with rail sleepers and a rail, a pick-marked rock face, and ore chunks.

Engraved HP 26 (SRD 5.1 Duergar).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.canine import _n
from detailed.dwarf import DWARF, beard_mass, braid, dwarf_face_ops, skull_cap, wide_belt
from detailed.magma_mephit import crust_fn
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.human_fighter import shield

META = {"name": "Duergar", "diam": 25.0, "size": "M", "height": 22.0, "color": (120, 120, 124)}
TAGS = {"category": "monster", "race": "duergar", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["war pick"], "gear": ["spiked shield", "skullcap", "belt"], "armor": "scale",
        "features": ["gray dwarf", "long braided beard", "spiked skullcap", "sunken eyes"], "pose": "advancing, pick raised"}
HEAD_TOP = None
CROWN = 21.5


def build(seed=1637):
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
    ops += torso_ops(J, belly=0.0, chest_mul=1.15)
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
    det += hd + dwarf_face_ops(J, P) + skull_cap(J, P)
    # fists: the right (-1) on the pick haft, the left (+1) gripping the shield straps
    hand_r, hand_l = J[("hand", -1)], J[("hand", 1)]
    hax = _n(np.array([-0.6, 0.45, 0.7]))  # haft runs up, back and out over the right shoulder
    fb, fd = fist_ops(hand_r, hax, (-0.8, 0.1, 0.3), s=s * 1.05, rh=config.r_haft(0.48))
    ops += fb
    det += fd
    fb, fd = fist_ops(hand_l, (0.0, 0.2, 1.0), (1.0, 0.0, 0.0), s=s * 1.05, rh=0.4)
    ops += fb
    det += fd
    # war pick
    butt = hand_r - hax * 2.2
    top = hand_r + hax * 7.6
    rh = config.r_haft(0.48)
    ops.append(("add", Cone(butt, top, rh, rh), 0.0))
    hd_ax = _n(np.cross(hax, (1.0, 0, 0)))  # striking direction: forward
    if hd_ax[1] > 0:
        hd_ax = -hd_ax
    Rhm = np.stack([np.cross(hd_ax, hax), hd_ax, hax], 1)
    hc = top - hax * 0.4
    ops.append(("add", Box(hc, np.array([0.7, 0.8, 0.9]), 0.15, Rhm), 0.1))  # socket
    p1 = hc + hd_ax * 1.6 - hax * 0.2
    ops.append(("add", Cone(hc + hd_ax * 0.4, p1, 0.6, 0.45), 0.1))  # curved, downswept pick spike
    ops.append(("add", Cone(p1, p1 + hd_ax * 1.4 - hax * 1.0, 0.45, rf(0.26)), 0.08))
    ops.append(("add", Box(hc - hd_ax * 0.9, np.array([0.6, 0.6, 0.6]), 0.1, Rhm), 0.08))  # hammer back
    # ---- field
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + CROWN + 6.5), h)
    f.apply_ops(ops)
    for op, q, k in det:
        f.apply(q, op, k)
    wide_belt(f, J)
    # scale-mail coat: a solid coat to the knees, shingled with rows of flat scales
    f.add(Cone(J['pelvis'] + Rp @ np.array([0, 0, 3.6]) * s, J['pelvis'] + Rp @ np.array([0, 0, -2.0]) * s, 3.2 * s, 3.4 * s), k=0.5)
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    for row in range(7):
        z = 6.0 - 1.0 * row
        n_ = 12
        for j in range(n_):
            a = 2 * math.pi * (j + 0.5 * (row % 2)) / n_
            d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
            c = pel + upp * z * s + d * (3.35 + 0.06 * max(0, 3 - row) + 0.06 * max(0, row - 5)) * s
            f.add(Ellipsoid(c, np.array([0.8, 0.32, 0.68]) * s, np.stack([_n(np.cross(upp, d)), d, upp], 1) @ rot_matrix(-12, 0, 0)), k=0.1)
    # round bronze shield on the left forearm
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    sc = el + (wr - el) * 0.55 + _n(np.array([0.6, -1.0, 0.05])) * 1.2
    snrm = _n(np.array([0.6, -1.0, 0.05]))
    shield(f, sc, snrm, (0, 0, 1.0), seed)
    f.add(Cone(sc + snrm * 1.4, sc + snrm * 3.0, 0.6, rf(0.26)), k=0.08)  # iron spike on the boss
    # ---- long beard bound into an iron-ringed braid; three spikes on the skullcap
    Rh = J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    beard_mass(f, P, E, hs, seed=seed)
    pts = [P((0, -2.0, -3.6)), P((0.1, -2.1, -4.6)), P((0.2, -2.0, -5.6)), P((0.25, -1.8, -6.4))]
    braid(f, pts, 0.42 * hs, Rh @ np.array([0, -1.0, 0]), rings=(0.35, 0.75))
    for j in (-1, 0, 1):
        q = P((j * 1.0, 0.3, 2.7 - 0.4 * abs(j)))
        d = Rh @ _n(np.array([j * 0.5, 0.1, 1.0]))
        f.add(Cone(q, q + d * 1.4 * hs, 0.42, rf(0.24)), k=0.08)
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
    # ---- mine floor: rail sleepers and a rail, a pick-marked rock face, ore chunks
    rock = crust_fn(seed + 2, amp=0.2, crack=0.08, cell=1.3)
    gops = []
    for j in range(4):  # sleepers
        y = -9.0 + 2.6 * j
        gops.append(("add", Box(np.array([7.4, y, H + 0.3]), np.array([2.6, 0.55, 0.3]), 0.08), 0.05))
    for x in (6.0, 8.8):  # rails
        gops.append(("add", Box(np.array([x, -5.2, H + 0.75]), np.array([0.25, 4.8, 0.25]), 0.05), 0.05))
    gops.append(("add", Displace(Ellipsoid((-5.8, 5.8, H + 1.4), (3.6, 2.4, 2.8), rot_matrix(0, 0, 40)), rock, 0.3), 0.3))  # rock face
    for j in range(5):  # pick marks
        q = np.array([-4.6 + 0.5 * j, 3.6 + 0.4 * j, H + 1.6 + 0.4 * (j % 2)])
        gops.append(("sub", Cone(q, q + np.array([0.6, -0.6, -0.4]), 0.22), 0.04))
    for c in ((-8.6, -3.0), (-2.0, -9.4), (3.4, 9.0)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.4), (0.9, 0.7, 0.6)), rock, 0.2), 0.1))  # ore chunks
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (cap spikes excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/duergar.py",
#  "items": [
#   {"id": "detail:duergar", "name": "Duergar", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/duergar.jpg", "hp": 26, "armor_class": 16, "challenge": 1.0, "stat_block": "Duergar (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark"],
#     "features": ["gray dwarf", "long braided beard", "spiked skullcap", "sunken eyes"],
#     "gear": ["belt", "skullcap", "spiked shield"],
#     "origin": ["germanic", "norse"],
#     "pose": ["advancing, pick raised"],
#     "race": ["duergar"],
#     "resistance": ["poison"],
#     "role": ["warrior"],
#     "weapons": ["war pick"]}}
#  ]}
# ///
