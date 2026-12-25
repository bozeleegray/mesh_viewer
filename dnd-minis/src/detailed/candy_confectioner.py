"""Master Confectioner, Medium, 25 mm base: the stout, floury master of the realm's great kitchen, and the one who
knows which cupboard the trouble came out of. He holds up a dripping ladle like a scepter and balances a tray of the
morning's sweets on his other hand.

Body on the human kit (`human.py`) under a flared smock. Built here with the confectionery kit (`candy.py`, #481):
a pleated toque, an apron with a pocket, a curled moustache, ladle, tray and sweets.

Base: piped frosting with a spilled sack of sugar cubes and sprinkles. Original design. Stand-in stat block: Commoner.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, rot_matrix
from detailed import candy as cd
from detailed.canine import _basis, _n, _tip
from detailed.folk import Dress, apron_ops
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, open_hand_ops, solve_pose, torso_ops
from detailed.undead import Tube
from detailed.young_dragon import catmull

META = {"name": "Master Confectioner", "diam": 25.0, "size": "M", "height": 28.0, "color": (214, 196, 176)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "confectioner",
        "weapons": [], "gear": ["ladle", "tray of sweets", "apron", "toque"], "armor": "none",
        "features": ["stout", "curled moustache", "tall pleated hat"], "pose": "raising a ladle, tray balanced on one hand"}
INFO = {}


def build(seed=4823):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    s = 0.94
    g = H + 0.35
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0, 0.8, g + 15.0 * s), "pelvis_rot": (-4, 0, 0), "chest_rot": (-6, 0, 6), "head_rot": (2, 0, 6), "head_scale": 1.18,
         "ankle": {-1: (-2.6, 0.0, za), 1: (2.6, 1.2, za)}, "toe": {-1: (-0.35, -1.0, 0), 1: (0.45, -1.0, 0)},
         "hand": {-1: (-7.0, -3.4, H + 23.6), 1: (5.8, -4.3, H + 19.4)}, "elbow_pole": {-1: (-1.0, 0.2, -0.7), 1: (0.7, 0.2, -1.0)}}
    J = solve_pose(p)
    ops = torso_ops(J, belly=1.6, chest_mul=1.08)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.28, bare_forearm=True) + leg_ops(J, sx, trouser=1.15)
        b, d = boot_ops(J, sx, cuff=False, ground=g)
        ops += b
        det += d
        w = J[("elbow", sx)] + (J[("wrist", sx)] - J[("elbow", sx)]) * 0.35
        det.append(("add", cd.Ring(w, J[("wrist", sx)] - J[("elbow", sx)], 1.0 * s, 0.42), 0.12))  # rolled sleeve
    pel = J["pelvis"]
    ops.append(("add", Ellipsoid(pel + cd.V(0, -1.4, 2.4), (4.4, 3.9, 3.9)), 1.2))
    dr = Dress((0, 0.4, 0), 4.2, 3.7, pel[2] + 1.6, H + 6.8, flare=0.13, folds=(0.22, 12), hem_amp=0.2, bead=config.fdm_pick(0.32, 0.56), seed=seed)
    ops.append(("add", dr, 0.5))
    ops += apron_ops(dr, 2.9, pel[2] + 1.4, H + 7.6, -0.8, t=0.42)
    bib = pel + cd.V(0, -1.4, 2.4)
    ops += [("add", cd.Ring(pel + cd.V(0, -0.5, 1.2), (0, 0.12, 1.0), 4.35, config.fdm_pick(0.42, 0.6)), 0.12)]  # apron string
    M = _basis((0, 0, 1), (0, -1, 0))
    ops += [("add", Box((0, -4.9, H + 10.6), (1.6, 0.55, 1.2), 0.25), 0.1), ("sub", Cone((-1.3, -5.5, H + 11.5), (1.3, -5.5, H + 11.5), 0.17), 0.05)]
    for z in (0.4, 2.2, 4.0):  # double row of buttons on the belly
        for sx in (-1, 1):
            q = bib + cd.V(sx * 1.25, 0, z - 0.6)
            yb = 3.9 * math.sqrt(max(0.05, 1 - (1.25 / 4.4) ** 2 - ((z - 0.6) / 3.9) ** 2))
            det.append(("add", Sphere(q - cd.V(0, yb - 0.05, 0), 0.42), 0.05))
    hb, hd, P = head_ops(J, hair="short", jaw=1.12)
    R, hs = J["Rh"], J["hs"]
    ops += hb
    det += hd
    det += [("add", Ellipsoid(P((0, -1.1, -2.2)), np.array([1.35, 1.2, 0.75]) * hs, R), 0.5), ("add", Sphere(P((0, -2.65, -0.7)), 0.44 * hs), 0.15)]
    for sx in (-1, 1):  # moustache, round cheeks
        c = [P((sx * 0.1, -2.6, -1.15)), P((sx * 0.8, -2.55, -1.45)), P((sx * 1.6, -2.2, -1.2)), P((sx * 2.0, -2.0, -0.6)), P((sx * 1.65, -2.2, -0.3))]
        det += [("add", Tube(catmull(c, 5), np.linspace(0.5, 0.32, 21)), 0.08), ("add", Sphere(P((sx * 1.05, -1.7, -0.8)), 0.62 * hs), 0.35),
                ("add", Cone(P((sx * 0.3, -2.2, 0.55)), P((sx * 1.15, -1.95, 0.75)), 0.33, 0.3), 0.08)]
    # toque: band and a puffed, pleated crown leaning back
    up = _n(R @ np.array([0.12, 0.2, 1.0]))
    B = _basis(up, R @ np.array([0, -1.0, 0]))
    b0 = P((0, 0.3, 1.0))
    ops.append(("add", Cone(b0, b0 + up * 2.8, 2.5 * hs, 2.45 * hs), 0.05))
    det.append(("add", cd.Ring(b0 + up * 0.2, up, 2.42 * hs, 0.46), 0.08))
    for j in range(11):
        a = j * 2 * math.pi / 11
        d = B[:, 0] * math.cos(a) + B[:, 1] * math.sin(a)
        q = b0 + up * 2.6
        det.append(("add", Tube(catmull([q + d * 1.9, q + d * 3.0 + up * 1.9, q + d * 2.5 + up * 3.7, q + d * 0.5 + up * 4.3], 5), np.interp(np.linspace(0, 1, 16), (0, 0.4, 1), (0.6, 1.15, 0.9))), 0.18))
    det.append(("add", Ellipsoid(b0 + up * 4.6, (2.7, 2.7, 2.1), B), 0.3))
    # ladle in the right hand
    n0 = len(det)
    hr = J[("hand", -1)]
    ax = _n((-0.1, -0.16, 1.0))
    fb, fd = fist_ops(hr, ax, (-1.0, 0.3, 0), s=s, rh=0.5)
    det += fb + fd
    e = hr + ax * 6.4
    det += [("add", Cone(hr - ax * 4.4, e, config.r_haft(0.5)), 0.05), ("add", Sphere(hr - ax * 4.6, 0.75), 0.08)]
    bc = e + cd.V(1.0, -1.3, 0.0)
    det += [("add", Sphere(bc, 2.0), 0.2), ("sub", Ellipsoid(bc + cd.UP * 1.9, (config.fdm_pick(1.75, 1.3),) * 2 + (1.5,)), 0.08), ("add", Ellipsoid(bc + cd.UP * 0.55, (1.55, 1.55, 0.6)), 0.1)]
    for a, L in ((-2.2, 3.0), (-1.1, 1.8), (2.6, 1.5)):  # caramel running over the lip
        q = bc + cd.V(1.85 * math.cos(a), 1.85 * math.sin(a), 0.5)
        det += [("add", Tube([q - cd.V(0.5 * math.cos(a), 0.5 * math.sin(a), -0.1), q, q - cd.UP * L], [0.55, 0.52, 0.38]), 0.15), ("add", Sphere(q - cd.UP * L, 0.56), 0.12)]
    # tray on the left hand
    hl = J[("hand", 1)]
    det += open_hand_ops(hl, (0.25, -1.0, 0.1), (0, 0, 1.0), s=s)
    tc = hl + cd.V(-0.1, -0.3, 1.0)
    det += [("add", cd.Marshmallow(tc, (0.03, 0.03, 1.0), 3.9, 0.5, 0.25), 0.2), ("add", cd.Ring(tc + cd.UP * 0.4, (0.03, 0.03, 1.0), 3.65, 0.42), 0.08)]
    t = tc + cd.UP * 0.4
    det += [cd.gumdrop(t + cd.V(-1.7, -1.0, 0), 0.95, seed=1), cd.gumdrop(t + cd.V(1.9, 0.8, 0), 0.95, seed=2), ("add", Box(t + cd.V(-1.4, 1.6, 0.6), (0.85, 0.85, 0.8), 0.2), 0.05),
            ("add", Sphere(t + cd.V(1.4, -1.6, 0.7), 1.0), 0.05), ("add", cd.TwistTube([t + cd.V(1.2, -1.4, 1.3), t + cd.V(1.3, -1.3, 2.1), t + cd.V(1.0, -1.0, 2.7)], config.fdm_pick(0.4, 0.62), n=3, amp=0.1, pitch=2.0), 0.05),
            ("add", Cone(t + cd.V(0.1, 0.2, 0), t + cd.V(0.1, 0.2, 1.1), 1.0, 1.25), 0.05), ("add", Ellipsoid(t + cd.V(0.1, 0.2, 1.5), (1.4, 1.4, 0.8)), 0.05), ("add", Sphere(t + cd.V(0.1, 0.2, 2.5), 0.55), 0.08)]
    INFO["crown"] = float(J["crown"][2] - H)
    cd.stout(det[n0:])
    f = cd.figure_field(ops + det, H, 0.106)
    # sack of sugar cubes
    G = H + 0.4
    ground = [cd.frosting(H, R_top, seed), ("add", Ellipsoid((7.0, 5.4, G + 1.7), (2.5, 2.3, 2.7)), 0.0), ("add", Cone((7.0, 5.4, G + 3.8), (7.2, 5.5, G + 5.4), 1.0, 1.6), 0.3), ("add", cd.Ring((7.0, 5.4, G + 4.1), (0.1, 0, 1), 1.15, 0.36), 0.05),
              ("sub", Sphere((7.3, 5.5, G + config.fdm_pick(6.4, 7.5)), 1.3), 0.1)]
    for x, y, a in ((8.6, 1.6, 20), (7.0, 0.2, 55), (9.4, -0.6, 70)):
        ground.append(("add", Box((x, y, G + 0.85), (0.72, 0.72, 0.72), 0.12, rot_matrix(0, 0, a)), 0.04))
    ground += cd.sprinkle_ops(H, R_top, 24, seed, [(-2.8, -1, 2.8), (2.8, 0.4, 2.8), (7, 5.4, 3.3), (8.2, 0.4, 2.4)])
    return cd.assemble(D, seed, [f], ground, 0.109)


def measure_height(m):
    """Crown of the head above the base top (hat excluded)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_confectioner.py",
#  "items": [
#   {"id": "detail:candy_confectioner", "name": "Master Confectioner", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/candy_confectioner.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "urban"],
#     "features": ["curled moustache", "stout", "tall pleated hat"],
#     "gear": ["apron", "ladle", "toque", "tray of sweets"],
#     "pose": ["raising a ladle, tray balanced on one hand"],
#     "race": ["human"],
#     "role": ["confectioner"],
#     "theme": ["candy"]}}
#  ]}
# ///
