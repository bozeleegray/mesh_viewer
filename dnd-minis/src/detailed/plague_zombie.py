"""Plague Zombie, Medium, 25 mm base: a bloated, plague-ridden corpse shambling down a deserted cobbled
street, its swollen belly and limbs studded with buboes and burst sores, a rotting burial wrap
knotted round its waist, a cracked hand-bell on a cord swinging from one fist and the other arm
reaching, its lolling head slack-jawed.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) bloated
(belly 2.2, thick limbs), lurching forward. Skin: blotchy, sagging noise; buboes (swollen domes) at
the neck and armpits and scattered over the body, some burst into craters. Head: the kit face
slack-jawed, sunken eyes, lank hair strands. Wrap: a ragged burial wrap knotted at the waist, falling in torn strips
to the knees, and a strip across the chest. Bell: a plague bell on a knotted cord.

Base (cobblestone): a deserted street with a fallen cartwheel and a painted-cross door plank.

Generic undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Plague Zombie", "diam": 25.0, "size": "M", "height": 24.0, "color": (132, 136, 104)}
TAGS = {"category": "monster", "race": "zombie", "creature_type": "undead", "role": "brute",
        "weapons": ["slam"], "gear": ["burial wrap", "plague bell"], "armor": "none",
        "features": ["bloated", "buboes", "sores", "slack jaw"], "pose": "shambling, reaching"}
HEAD_TOP = None


def build(seed=1348):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.084)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 1.2, Z(13.4)), "pelvis_rot": (10, 0, 10), "chest_rot": (18, 0, 8),
            "head_rot": (20, 0, 24), "span_mul": 1.1, "head_scale": 0.95,
            "ankle": {-1: (-2.6, 3.4, Z(1.4)), 1: (2.4, -2.0, Z(1.4))},
            "toe": {-1: (-0.4, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-5.2, -0.6, Z(11.0)), 1: (3.6, -7.0, Z(18.8))},
            "elbow_pole": {-1: (-0.8, 0.2, -1.0), 1: (1.0, 0.2, -0.6)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=2.2, chest_mul=1.15)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.25)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], Z(0.55)]) + tf * 0.8
        ops.append(("add", Cone(an, fc, 0.9, 0.85), 0.3))
        ops.append(("add", Ellipsoid(fc + tf * 0.6, (1.1, 1.8, 0.6), np.stack([np.cross(tf, (0, 0, 1.0)), tf, np.array([0, 0, 1.0])], 1)), 0.2))
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.1)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(29.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.45
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1, n2 = Noise3(1.6, seed), Noise3(0.5, seed + 1)
    f.d[band] = (f.d[band] + 0.1 * n1(Xb, Yb, Zb) + 0.03 * n2(Xb, Yb, Zb)).astype(np.float32)  # blotchy, sagging skin
    # buboes and burst sores
    chest, pel, nk = J["chest"], J["pelvis"], J["neck"]
    spots = [nk + np.array([sx * 1.0, -0.6, 0.0]) for sx in (-1, 1)] + [J[("sh", sx)] + np.array([sx * 0.2, 0.4, -1.6]) for sx in (-1, 1)]
    for q in spots:
        tp = f.surface_point(q + (q - chest) * 0.1, _n(q - chest), t_max=4.0)
        if tp is not None:
            f.add(Sphere(tp, 0.8), k=0.25)
    for _ in range(16):
        c0 = chest
        d = _n(rng.normal(size=3) + np.array([0, 0, 0.3]))
        tp = f.surface_point(c0, d, t_max=6.0)
        if tp is None:
            continue
        if rng.random() < 0.4:
            f.add(Torus(tp, d, 0.45, rf(0.24)), k=0.08)  # burst sore rim
            f.sub(Sphere(tp + d * 0.1, 0.35), k=0.06)
        else:
            f.add(Sphere(tp, rng.uniform(0.4, 0.65)), k=0.15)
    # face: slack jaw, sunken eyes, lank hair
    Rh, hs = J["Rh"], J["hs"]
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.6, -2.2, 0.0)), 0.4 * hs), k=0.08)
    f.sub(Ellipsoid(P((0, -2.1, -1.55)), np.array([0.65, 0.45, 0.45]) * hs, Rh), k=0.08)  # gaping mouth
    for j in range(8):
        a = math.pi * (0.1 + 0.8 * j / 7)
        root = P((math.cos(a) * 1.9, 0.6 - math.sin(a) * 0.4, 1.3))
        f.add(Tube([root, root + Rh @ np.array([math.cos(a) * 0.4, 0.4, -1.2]) * hs, root + Rh @ np.array([math.cos(a) * 0.6, 0.6, -2.6]) * hs], [0.38, 0.34, rf(0.3)]), k=0.08)
    # ragged burial wrap: a skirt of torn strips from the waist to the knees, and a strip over one shoulder
    upc, fwd_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    upp = Rp @ np.array([0, 0, 1.0])
    for j in range(14):
        a = 2 * math.pi * j / 14
        d = Rp @ np.array([math.cos(a), math.sin(a), 0])
        top = pel + upp * 1.2 + d * 3.0 * s
        bot = pel - upp * (4.2 + rng.uniform(-0.8, 0.6)) + d * 3.4 * s
        f.add(Cone(top, bot, 0.85, 0.7), k=0.5)
    f.add(Torus(pel + upp * 1.2, upp, 3.1 * s, rf(0.45)), k=0.15)  # knotted waist
    fw = Rp @ np.array([0, -1.0, 0])
    f.add(Box(pel + fw * 2.6 - upp * 1.4, np.array([1.6, 0.4, 2.6]), 0.3, np.stack([np.cross(upp, fw), fw, upp], 1)), k=0.3)  # front flap
    sh = J[("sh", 1)]
    for t in np.linspace(0, 1, 5):
        q = sh + (pel + upp * 1.0 + Rp @ np.array([-2.4, -2.2, 0]) - sh) * t
        tp = f.surface_point(q - fwd_c * 6.0, fwd_c, t_max=8.0)
        if tp is not None:
            f.add(Sphere(tp + fwd_c * 0.1, 0.8), k=0.35)  # strip across the chest
    # bell on a cord (right fist), reaching left hand
    hr = J[("hand", -1)]
    for op, q, k in sum(fist_ops(hr, (0, 0, 1.0), (-1.0, 0, 0), s=s, rh=0.32), []):
        f.apply(q, op, k)
    bc = hr + np.array([-0.3, 0.2, -3.0])
    f.add(Tube([hr - np.array([0, 0, 0.6]), hr + np.array([-0.1, 0.1, -1.6]), bc + np.array([0, 0, 1.2])], [rf(0.34)] * 3), k=0.04)  # cord
    f.add(Torus(hr + np.array([0, 0, -1.0]), (1.0, 0, 0), 0.3, rf(0.22)), k=0.03)  # knot
    f.add(Cone(bc + np.array([0, 0, 1.2]), bc - np.array([0, 0, 0.5]), 0.5, 1.15), k=0.1)  # bell
    f.sub(Cone(bc - np.array([0, 0, 0.4]), bc - np.array([0, 0, 1.0]), 0.45, 0.75), k=0.05)  # mouth
    f.add(Sphere(bc - np.array([0, 0, 0.55]), 0.35), k=0.02)  # clapper
    ho = OpList()
    _hand(ho, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, 0.2, -1.0]), s=1.1, spread=22.0, curl=34.0, talon=0.6)
    for op, q, k in ho.ops:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # deserted street: a fallen cartwheel, a painted-cross door plank
    gops = []
    wc = np.array([-6.6, 5.0, H + 0.4])
    gops.append(("add", Torus(wc, (0.15, 0, 1.0), 3.2, 0.45), 0.05))  # rim
    gops.append(("add", Cone(wc - np.array([0, 0, 0.3]), wc + np.array([0, 0, 0.4]), 0.8, 0.8), 0.05))  # hub
    for j in range(8):
        a = 2 * math.pi * j / 8
        gops.append(("add", Cone(wc, wc + np.array([math.cos(a) * 3.1, math.sin(a) * 3.1, -0.45 * math.cos(a)]), 0.3, 0.28), 0.03))  # spokes
    pc_ = np.array([6.6, -4.8, H + 0.35])
    Mp = rot_matrix(0, 0, 30)
    gops.append(("add", Box(pc_, np.array([1.4, 3.2, 0.35]), 0.1, Mp), 0.05))  # plank
    gops.append(("add", Box(pc_ + np.array([0, 0, 0.36]), np.array([0.25, 1.8, 0.08]), 0.02, Mp), 0.02))  # painted cross
    gops.append(("add", Box(pc_ + Mp @ np.array([0, 0.5, 0.36]), np.array([1.0, 0.25, 0.08]), 0.02, Mp), 0.02))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/plague_zombie.py",
#  "items": [
#   {"id": "detail:plague_zombie", "name": "Plague Zombie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/plague_zombie.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["bloated", "buboes", "slack jaw", "sores"],
#     "gear": ["burial wrap", "plague bell"],
#     "pose": ["shambling, reaching"],
#     "race": ["zombie"],
#     "role": ["brute"],
#     "weapons": ["slam"]}}
#  ]}
# ///
