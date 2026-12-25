"""Domovoi, Small, 25 mm base: the household spirit of Slavic folklore, a little old man covered head to foot
in shaggy grey hair who lives behind the stove. He guards the house and plays tricks when he is
neglected. He stands by the warm stove corner leaning on a birch broom, his long beard reaching his
knees, eyes glinting under bushy brows, in bast shoes. Beside him are the bowl of milk and heel of bread
left out for him.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), small and
stout, the whole body shaggy (`magma_mephit.crust_fn` plus layered hanging locks).
- Head: a big round head with a broad nose, bushy brows hooding small bright eyes, pointed ears poking
  out of the hair, and a long tapering beard of plaited locks to the knees.
- Hands: furry, one gripping a birch-twig broom (`human.fist_ops`), the other on his belly.
- Feet: woven bast shoes (lapti) with criss-cross binding up the shins.

Base (flagstone): the corner of a whitewashed brick stove with an arched firebox and a glow of embers,
a clay bowl of milk and a heel of bread on the floor, and a mouse.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Domovoi", "diam": 25.0, "size": "S", "height": 13.0, "color": (150, 140, 128)}
TAGS = {"category": "monster", "race": "domovoi", "creature_type": "fey", "role": "guardian",
        "weapons": ["broom"], "gear": ["broom", "bast shoes", "milk bowl", "bread"], "armor": "none",
        "features": ["long beard", "shaggy hair", "pointed ears", "bushy brows"],
        "pose": "standing, leaning on a broom"}
HEAD_TOP = None


def build(seed=1147):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    pose = {"scale": 0.62, "pelvis": (0.0, 1.4, Z(8.2)), "pelvis_rot": (0, 0, 8), "chest_rot": (6, 0, 6),
            "head_rot": (-6, 0, -10), "span_mul": 1.1, "head_scale": 1.25, "arm_mul": 1.0, "leg_mul": 0.95,
            "ankle": {-1: (-1.3, 1.6, Z(0.9)), 1: (1.3, 1.0, Z(0.9))},
            "hand": {-1: (-3.2, -1.2, Z(10.6)), 1: (1.0, -1.4, Z(10.0))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.2, -0.8)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=1.2, chest_mul=1.15)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops += leg_ops(J, sx, trouser=1.25)
        an = J[("ankle", sx)]
        ops.append(("add", Ellipsoid(np.array([an[0], an[1] - 0.7, Z(0.35)]), (0.7, 1.25, 0.5)), 0.2))  # bast shoe
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.0)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(18.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    fur = crust_fn(seed, amp=0.1, crack=0.0, cell=0.4)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + fur(Xb, Yb, Zb)).astype(np.float32)
    Rh, hs = J["Rh"], J["hs"]
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    # shaggy locks hanging all over the body
    for c0 in (J["chest"], J["pelvis"], J["head"]):
        for _ in range(26):
            d = _n(rng.normal(size=3) * np.array([1.0, 1.0, 0.5]))
            if d[1] < -0.5 and c0 is J["head"]:
                continue  # keep the face clear
            tp = f.surface_point(c0, d, t_max=6.0)
            if tp is None:
                continue
            f.add(Cone(tp - d * 0.1, tp + d * 0.25 - np.array([0, 0, rng.uniform(0.8, 1.5)]), 0.4, rf(0.24)), k=0.12)
    # face: broad nose, bushy brows, bright eyes, pointed ears
    f.add(Sphere(P((0, -2.45, -0.5)), 0.55 * hs), k=0.15)
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.7, -2.1, 0.45)), np.array([0.6, 0.35, 0.3]) * hs, Rh), k=0.1)  # bushy brows
        f.add(Cone(P((sx * 1.95, 0.0, 0.2)), P((sx * 2.55, 0.25, 0.8)), 0.4 * hs, rf(0.26)), k=0.1)  # pointed ears
    # long beard of plaited locks to the knees
    bn = Noise3(0.35, seed + 8)
    chin = P((0, -1.9, -1.8))
    tip = np.array([chin[0], chin[1] - 0.6, Z(4.6)])
    f.add(Displace(Cone(chin, tip, 1.5, 0.45), lambda X, Y, Z: 0.15 * bn(X, Y, Z), 0.2), k=0.4)  # tapering beard
    f.add(Ellipsoid(P((0, -1.9, -2.2)), np.array([1.4, 0.8, 1.2]) * hs, Rh), k=0.3)  # beard mass at the chin
    for t in np.linspace(0.2, 0.85, 4):  # plait bands
        q = chin + (tip - chin) * t
        f.sub(Torus(q, _n(tip - chin), 1.5 - 1.05 * t, rf(0.14)), k=0.03)
    for sx in (-1, 1):  # moustache sweeping into the beard
        f.add(Tube([P((0, -2.55, -0.85)), P((sx * 0.8, -2.45, -1.1)), P((sx * 1.1, -2.2, -1.7))], [0.3, 0.28, rf(0.24)]), k=0.05)
    # bast shoes' criss-cross binding up the shins
    for sx in (-1, 1):
        an, kn = J[("ankle", sx)], J[("knee", sx)]
        for t in np.linspace(0.1, 0.7, 4):
            q = an + (kn - an) * t
            f.add(Torus(q, _n(kn - an), 0.62 * s * 1.25 + 0.1, rf(0.14)), k=0.02)
    # broom in the right fist
    hr = J[("hand", -1)]
    for op, q, k in sum(fist_ops(hr, (0, 0, 1.0), (-1.0, 0, 0), s=s, rh=config.r_haft(0.35)), []):
        f.apply(q, op, k)
    b_top = hr + np.array([-0.3, -0.2, 3.0])
    b_bot = np.array([hr[0] - 1.6, hr[1] - 0.6, Z(2.6)])
    f.add(Cone(b_top, b_bot, config.r_haft(0.35), config.r_haft(0.35)), k=0.05)
    f.add(Torus(b_bot, _n(b_top - b_bot), 0.55, rf(0.2)), k=0.04)  # binding
    for j in range(9):  # twigs fanning to the floor
        a = 2 * math.pi * j / 9
        tip = np.array([b_bot[0] + math.cos(a) * 1.2 - 0.6, b_bot[1] + math.sin(a) * 1.2, Z(0.15)])
        f.add(Cone(b_bot, tip, rf(0.3), rf(0.24)), k=0.08)
    # left hand on the belly
    hl = J[("hand", 1)]
    f.add(Ellipsoid(hl, np.array([0.6, 0.45, 0.6]) * 1.0), k=0.2)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- stove corner, milk bowl, bread, mouse
    gops = []
    sc = np.array([5.0, 6.0, H])
    M = rot_matrix(0, 0, 30)
    gops.append(("add", Box(sc + M @ np.array([0, 0, 4.0]), np.array([3.6, 2.4, 4.0]), 0.3, M), 0.0))  # stove block
    gops.append(("sub", Box(sc + M @ np.array([0, -2.4, 1.6]), np.array([1.4, 0.9, 1.2]), 0.2, M), 0.1))  # firebox
    gops.append(("sub", Cone(sc + M @ np.array([0, -3.2, 2.8]), sc + M @ np.array([0, -1.4, 2.8]), 1.4, 1.4), 0.1))  # arch
    for j in range(5):  # embers in the firebox
        q = sc + M @ np.array([-0.8 + 0.4 * j, -1.8, 0.7])
        gops.append(("add", Sphere(q, 0.4), 0.1))
    for zz in np.arange(1.0, 8.0, 1.0):  # brick courses (grooves)
        gops.append(("sub", Box(sc + M @ np.array([0, -2.42, zz]), np.array([3.7, 0.1, 0.06]), 0.0, M), 0.02))
    bw = np.array([-3.4, -5.6, H + 0.5])
    gops.append(("add", Ellipsoid(bw, (1.5, 1.5, 0.8)), 0.1))  # clay bowl
    gops.append(("sub", Ellipsoid(bw + np.array([0, 0, 0.7]), (1.1, 1.1, 0.6)), 0.05))
    gops.append(("add", Cone(bw + np.array([0, 0, 0.25]), bw + np.array([0, 0, 0.35]), 1.05, 1.05), 0.05))  # milk surface
    br = np.array([-5.6, -2.6, H + 0.5])
    gops.append(("add", Ellipsoid(br, (1.3, 0.9, 0.7), rot_matrix(0, 0, 40)), 0.1))  # heel of bread
    ms = np.array([-2.0, -8.6, H + 0.4])
    gops.append(("add", Ellipsoid(ms, (0.5, 0.8, 0.45)), 0.05))  # mouse
    gops.append(("add", Sphere(ms + np.array([0, -0.8, 0.1]), 0.32), 0.1))
    for sx in (-1, 1):
        gops.append(("add", Sphere(ms + np.array([sx * 0.3, -0.7, 0.4]), rf(0.22)), 0.02))  # ears
    gops.append(("add", Tube([ms + np.array([0, 0.7, -0.1]), ms + np.array([0.6, 1.4, -0.3]), ms + np.array([1.2, 1.6, -0.3])], [rf(0.2)] * 3), 0.02))
    ground = field_from_ops(gops, config.vox(0.07), pad=0.6)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/domovoi.py",
#  "items": [
#   {"id": "detail:domovoi", "name": "Domovoi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/domovoi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["bushy brows", "long beard", "pointed ears", "shaggy hair"],
#     "gear": ["bast shoes", "bread", "broom", "milk bowl"],
#     "origin": ["slavic"],
#     "pose": ["standing, leaning on a broom"],
#     "race": ["domovoi"],
#     "role": ["guardian"],
#     "weapons": ["broom"]}}
#  ]}
# ///
