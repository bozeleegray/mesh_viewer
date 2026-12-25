"""Nopperabo, Medium, 25 mm base: the faceless ghost of Japanese folklore, who appears to a lone night
traveller as an ordinary person turned away. When they turn, a hand wipes down their face to reveal
blank, smooth skin like an egg. The figure stands by a roadside noodle stall's paper lantern in a plain
kimono, one hand raised as if it has just wiped away its face, the other held out.

Body and kimono as for the Yuki-onna (`yuki_onna.py`: human kit, straight-fold kimono, obi with a flat
bow, hanging sleeves, bodice). The head (`human.head_ops` masses only) is left smooth: no eyes, nose or
mouth, just a polished egg-shaped face under a neat topknot of hair. The right hand is raised
before its chest as if just drawn down from the face.

Base (flagstone): a roadside noodle stall's tall paper lantern on a pole, a bench, and a dropped bowl
with chopsticks, and a zori sandal kicked off on the stones.

Detail pass: the lantern hangs from a tassel, and the base gains a dropped zori sandal. The face and hair stay
smooth, as the legend requires (swept hair strands were tried and read as a crest, so they were left out).

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Nopperabo", "diam": 25.0, "size": "M", "height": 23.0, "color": (200, 196, 184)}
TAGS = {"category": "monster", "race": "nopperabo", "creature_type": "fey", "role": "spirit",
        "weapons": [], "gear": ["kimono", "obi", "lantern"], "armor": "none",
        "features": ["faceless", "topknot", "lantern"], "pose": "standing, hand raised, blank face"}
HEAD_TOP = None


def build(seed=1212):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.087)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.92, "pelvis": (0.0, 0.6, Z(13.6)), "pelvis_rot": (-2, 0, 6), "chest_rot": (-4, 0, 10),
            "head_rot": (6, 0, -14), "span_mul": 0.85, "head_scale": 0.98, "arm_mul": 1.0,
            "ankle": {-1: (-1.2, 0.6, Z(1.2)), 1: (1.2, 0.6, Z(1.2))},
            "hand": {-1: (-0.8, -3.2, Z(19.4)), 1: (3.6, -3.4, Z(13.4))},
            "elbow_pole": {-1: (-1.0, 0.0, -1.0), 1: (1.0, 0.3, -0.4)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.4, chest_mul=0.9)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    # ---- kimono: straight folds from the chest to the drift
    pel, chest = J["pelvis"], J["chest"]
    for j in range(16):
        a = 2 * math.pi * j / 16
        d = np.array([math.cos(a), math.sin(a), 0])
        top = chest + d * np.array([1.9, 1.4, 0]) - np.array([0, 0, 0.6])
        bot = np.array([pel[0] + d[0] * 2.7 + 0.3, pel[1] + d[1] * 2.5 + 0.6, Z(0.8)])
        f.add(Cone(top, bot, 0.65, 0.85), k=0.5)
    fwd_c, up_c, sd_c = Rc @ np.array([0, -1.0, 0]), Rc @ np.array([0, 0, 1.0]), Rc @ np.array([1.0, 0, 0])
    nk = J["neck"]
    f.add(Ellipsoid(chest + up_c * 0.2, np.array([3.1, 2.35, 3.0]) * s, Rc), k=0.6)  # kimono bodice over the chest
    f.add(Ellipsoid(chest + up_c * 2.0, np.array([3.9, 1.9, 1.2]) * s, Rc), k=0.8)  # soft sloping shoulders
    for sx in (-1, 1):  # crossed lapels
        f.add(Tube([nk + sd_c * sx * 0.9 - up_c * 0.3 + fwd_c * 0.4, chest + fwd_c * 1.7 + sd_c * sx * 0.3 + up_c * 0.6,
                    chest + fwd_c * 1.8 - sd_c * sx * 0.6 - up_c * 1.2], [rf(0.32)] * 3), k=0.1)
    obi_c = chest - up_c * 2.0
    f.add(Ellipsoid(obi_c, np.array([2.75, 2.25, 1.05]) * s, Rc), k=0.3)  # obi
    f.add(Torus(obi_c, up_c, 2.1 * s, rf(0.22)), k=0.04)  # obi cord
    bow = obi_c - fwd_c * 2.0
    f.add(Box(bow, np.array([1.6, 0.4, 0.9]), 0.25, Rc), k=0.15)  # flat bow at the back
    f.add(Box(bow - up_c * 1.2 - fwd_c * 0.1, np.array([0.8, 0.3, 1.0]), 0.2, Rc), k=0.15)
    # ---- long hanging sleeves
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(el, wr - ax * 0.2, 1.0, 1.2), k=0.3)
        hang = (el + wr) / 2 + np.array([0, 0.3, -2.0])
        f.add(Ellipsoid(hang, (0.8, 1.6, 2.2)), k=0.7)  # furisode sleeve hanging from the forearm
        ho = OpList()
        palm = np.array([0, -0.6, 0.3]) if sx == -1 else np.array([0, 0, -1.0])
        _hand(ho, wr, ax + (np.array([0, 0, 0.8]) if sx == -1 else 0), palm, s=0.8, spread=10.0, curl=14.0, talon=0.3)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # ---- smooth egg face, neat hair with a topknot
    Rh, hs = J["Rh"], J["hs"]
    f.add(Ellipsoid(P((0, -0.6, -0.4)), np.array([1.85, 1.95, 2.35]) * hs, Rh), k=0.5)  # smooth the face into an egg
    f.add(Ellipsoid(P((0, 0.6, 0.7)), np.array([2.1, 2.1, 2.0]) * hs, Rh), k=0.25)  # hair cap, back and top
    f.add(Ellipsoid(P((0, 0.8, 2.6)), np.array([0.6, 1.2, 0.55]) * hs, Rh), k=0.2)  # topknot
    f.add(Torus(P((0, 0.4, 2.4)), Rh @ np.array([0, 1.0, 0.3]), 0.45 * hs, rf(0.2)), k=0.03)  # tie
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- noodle-stall lantern on a pole, bench, dropped bowl and chopsticks
    gops = []
    lp = np.array([7.0, 2.0, H])
    gops.append(("add", Cone(lp, lp + np.array([0, 0, 8.6]), 0.4, 0.35), 0.05))  # pole
    gops.append(("add", Cone(lp + np.array([0, 0, 8.4]), lp + np.array([0, -1.8, 8.4]), 0.3, 0.3), 0.05))  # arm
    lc = lp + np.array([0, -1.8, 6.2])
    gops.append(("add", Cone(lp + np.array([0, -1.8, 8.4]), lc + np.array([0, 0, 1.4]), 0.22, 0.22), 0.03))
    gops.append(("add", Ellipsoid(lc, (1.1, 1.1, 1.5)), 0.0))  # paper lantern
    for t in (-0.8, 0.0, 0.8):
        gops.append(("add", Torus(lc + np.array([0, 0, t]), (0, 0, 1.0), 1.1 * math.sqrt(max(0.15, 1 - (t / 1.5) ** 2)), rf(0.14)), 0.02))
    gops.append(("add", Cone(lc - np.array([0, 0, 1.4]), lc - np.array([0, 0, 2.6]), 0.2, 0.12), 0.03))  # tassel cord
    gops.append(("add", Ellipsoid(lc - np.array([0, 0, 2.9]), (0.3, 0.3, 0.45)), 0.03))  # tassel bead
    gops.append(("add", Box(np.array([-6.0, 3.0, H + 2.2]), np.array([3.0, 1.1, 0.35]), 0.1, rot_matrix(0, 0, 15)), 0.05))  # bench top
    for sx in (-1, 1):
        q = np.array([-6.0, 3.0, H]) + rot_matrix(0, 0, 15) @ np.array([sx * 2.4, 0, 0])
        gops.append(("add", Box(q + np.array([0, 0, 1.0]), np.array([0.4, 0.9, 1.0]), 0.05, rot_matrix(0, 0, 15)), 0.05))  # legs
    bw = np.array([-2.0, -7.6, H + 0.55])
    gops.append(("add", Ellipsoid(bw, (1.2, 1.2, 0.6), rot_matrix(60, 0, 0)), 0.05))  # bowl on its side
    gops.append(("sub", Ellipsoid(bw + np.array([0, -0.4, 0.3]), (0.9, 0.9, 0.45), rot_matrix(60, 0, 0)), 0.05))
    for o in (-0.3, 0.3):
        gops.append(("add", Cone(np.array([0.6 + o, -6.4, H + 0.25]), np.array([3.4 + o, -8.2, H + 0.25]), 0.24, 0.2), 0.02))  # chopsticks
    zo = np.array([-4.6, -5.4, H])  # dropped zori: flat sole, strap loop
    gops.append(("add", Box(zo + np.array([0, 0, 0.35]), np.array([1.4, 0.55, 0.3]), 0.15, rot_matrix(0, 0, 25)), 0.05))
    gops.append(("add", Torus(zo + np.array([0.2, 0.3, 0.8]), (0.4, 0.2, 1.0), 0.5, rf(0.12)), 0.03))  # thong
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nopperabo.py",
#  "items": [
#   {"id": "detail:nopperabo", "name": "Nopperabo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/nopperabo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["faceless", "lantern", "topknot"],
#     "gear": ["kimono", "lantern", "obi"],
#     "origin": ["japanese"],
#     "pose": ["standing, hand raised, blank face"],
#     "race": ["nopperabo"],
#     "role": ["spirit"]}}
#  ]}
# ///
