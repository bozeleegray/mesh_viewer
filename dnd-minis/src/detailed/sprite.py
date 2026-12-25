"""Sprite, Tiny (on a 25 mm base), a fierce little fey warrior perched on the cap of a great spotted
toadstool, its shortbow drawn to the cheek with an arrow nocked, four dragonfly wings spread wide behind it,
a leaf cap on its head and a leaf tunic, a quiver of thorn-arrows on its back, in a ring of smaller
mushrooms on a mossy forest floor.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) at a small
scale: slimmer and longer-limbed, with the limbs still thick enough to print, standing braced on the
toadstool. The pose is solved twice so the draw hand lands at the cheek and the bow arm pushes out along
the aim. Bow: the Folk kit's strung shortbow (`folk.bow_ops`), nearly the sprite's height, drawn, with a
long thorn arrow and fletching. Wings: four dragonfly wings (`membrane_ops`) spread wide and nearly flat,
each with a leading vein, a middle longitudinal vein, cross veins dividing the panels and a pterostigma.
Face: long pointed ears, fierce brows slanting down to the nose, a gritted snarl. Clothes: a leaf cap with a
stem, a tunic of rows of pointed, ribbed leaves overlapping like scales, a belt and a quiver.

Base (earth): a mossy forest floor. The great toadstool has raised wart-spots on its cap (placed with
`bugbear.first_hit`), gills under the cap that hug its underside, and a frilly ring hanging in scallops on
its stem. Around it are a fairy ring of mushrooms of different kinds (round caps with rims, conical caps,
flat parasols with small companions), a tiny sword dropped at the toadstool's foot, dewdrops, an acorn
and a fern.

Engraved HP 2 (SRD 5.1 Sprite).

Conventions: millimetres, Z up, the sprite faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _frame_z
from detailed.bugbear import first_hit
from detailed.canine import _n
from detailed.folk import Torus, bow_ops
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline

META = {"name": "Sprite", "diam": 25.0, "size": "S", "height": 12.0, "color": (120, 160, 100)}
TAGS = {"category": "monster", "race": "sprite", "creature_type": "fey", "role": "archer",
        "weapons": ["shortbow", "longsword"], "gear": ["shortbow", "quiver", "leaf cap"], "armor": "leather",
        "features": ["dragonfly wings", "pointed ears", "leaf clothes", "tiny"], "pose": "bow drawn on a toadstool"}
HEAD_TOP = None


def build(seed=1002):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.082, 0.088))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    cap_top = Z(8.4)
    s0 = 0.6
    pose = {"scale": s0, "pelvis": (0.0, 0.2, cap_top + 14.0 * s0), "pelvis_rot": (0, 0, -30), "chest_rot": (0, 0, -40),
            "head_rot": (0, 0, 30), "span_mul": 1.0, "head_scale": 1.15, "leg_mul": 1.08,
            "ankle": {-1: (-1.1, -0.6, cap_top + 0.9), 1: (1.1, 1.0, cap_top + 0.9)},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-1.8, -5.4, cap_top + 12.8), 1: (0.9, -0.6, cap_top + 13.2)},
            "elbow_pole": {-1: (-0.6, 0.4, -0.6), 1: (1.0, 0.6, 0.0)}}
    J0 = solve_pose(pose)
    # the draw hand pulled right back to the cheek, the bow arm pushed out straight along the aim
    cheek = J0["head"] + J0["Rh"] @ np.array([0.95, -0.6, -0.55]) * J0["hs"]
    pose["hand"] = {1: tuple(cheek), -1: tuple(cheek + _n(np.array([-0.55, -1.0, -0.05])) * 7.0)}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.98)  # slimmer
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.25, bare_forearm=False)  # slimmer limbs, still thick enough to print
        ops += leg_ops(J, sx, trouser=1.12)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ops.append(("add", Ellipsoid(np.array([an[0], an[1], cap_top + 0.35]) + tf * 0.5, (0.45, 0.85, 0.35),
                                     np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.25))
    hb, hd, P = head_ops(J, ears=False, hair="short", jaw=0.95)
    ops += hb
    det += hd
    # ---- the drawn bow: held in the right fist, pointing forward-left, string to the left hand
    G = J[("hand", -1)]
    aim = _n(J[("hand", -1)] - J[("hand", 1)])
    up = _n(np.cross(aim, np.cross((0, 0, 1), aim)))
    bo, (t0, t1, mid) = bow_ops(G, up, -aim, 9.0, s=0.85, string_to=J[("hand", 1)])  # a bow nearly the sprite's height
    ops += bo
    for sx in (-1, 1):
        fb, fd = fist_ops(J[("hand", sx)], up if sx == -1 else _n(np.cross(aim, up)), -aim if sx == -1 else _n(np.array([0.5, 0.5, 0.2])),
                          s=0.6, rh=0.36)
        ops += fb
        det += fd
    ops.append(("add", Cone(J[("hand", 1)] - aim * 0.4, G + aim * 2.2, rf(0.3), rf(0.3)), 0.05))  # arrow shaft
    ops.append(("add", Cone(G + aim * 2.2, G + aim * 3.2, 0.42, rf(0.28)), 0.05))  # thorn head
    fl = _n(np.cross(aim, up))
    for sg in (-1, 1):  # fletching at the nock, past the cheek
        q = J[("hand", 1)] - aim * 0.3
        ops.append(("add", Box(q - aim * 0.4 + up * sg * 0.3, np.array([0.12 + config.fdm_pick(0.08, 0.2), 0.32, 0.5]), 0.1,
                               np.stack([fl, up * sg, aim], 1)), 0.05))
    # ---- the great toadstool
    stem_b = np.array([0.0, 0.6, Z(-0.2)])
    ops += [("add", Cone(stem_b, np.array([0.0, 0.4, cap_top - 1.2]), 2.0, 1.4), 0.4),
            ("add", Ellipsoid(stem_b + np.array([0, 0, 0.6]), (2.6, 2.6, 1.0)), 0.5),  # bulb
            ("add", Ellipsoid(np.array([0.0, 0.4, cap_top - 1.0]), (5.6, 5.6, 1.6)), 0.4),  # cap
            ("add", Torus(np.array([0.0, 0.4, cap_top - 3.4]), (0, 0, 1), 1.65, 0.42), 0.2)]  # ring on the stem
    for j in range(14):  # the ring's frilly skirt, hanging in scallops
        a = 2 * math.pi * j / 14
        dv = np.array([math.cos(a), math.sin(a), 0.0])
        q = np.array([0.0, 0.4, cap_top - 3.65]) + dv * 1.75
        ops.append(("add", Ellipsoid(q + np.array([0, 0, -0.35 - 0.12 * (j % 2)]), (0.5, config.fdm_pick(0.32, 0.5), 0.55),
                                     np.stack([np.cross((0, 0, 1), dv), dv, np.array([0, 0, 1.0])], 1)), 0.12))
    tg = config.fdm_pick(0.3, 0.5)
    cc_ = np.array([0.0, 0.4, cap_top - 1.0])
    for j in range(28):  # gills under the cap, radiating from the stem to the rim, each hugging the cap's underside
        a = 2 * math.pi * j / 28
        dv = np.array([math.cos(a), math.sin(a), 0.0])
        Rg_ = np.stack([np.cross((0, 0, 1), dv), dv, np.array([0, 0, 1.0])], 1)
        for r0, r1 in ((1.5, 2.6), (2.6, 3.5), (3.5, 4.4)):
            rm = (r0 + r1) / 2
            zu = -1.6 * math.sqrt(max(0.0, 1 - (rm / 5.6) ** 2))  # the cap's underside at this radius
            ops.append(("add", Box(cc_ + dv * rm + np.array([0, 0, zu - 0.12]), np.array([tg, (r1 - r0) / 2 + 0.1, config.fdm_pick(0.32, 0.5)]), tg * 0.9, Rg_), 0.04))
    # ---- dragonfly wings: four long veined membranes in an X
    root = J["chest"] + Rc @ np.array([0, 1.2, 1.0]) * s
    wings = []
    for sx in (-1, 1):
        for up_, ln in ((1, 7.6), (-1, 6.6)):  # spread wide and nearly flat, so they read clear of the body
            d = _n(Rc @ np.array([sx * 1.0, 0.55, 0.2 * up_]))
            tip = root + d * ln
            side = _n(np.cross(d, Rc @ np.array([0, 1.0, 0])))
            if side @ np.array([0, 0, 1.0]) < 0:
                side = -side
            side = side * up_
            A = polyline([root, root + d * ln * 0.3 + side * 0.9, root + d * ln * 0.7 + side * 1.25, tip])  # leading edge
            B = polyline([root, root + d * ln * 0.35 - side * 0.5, root + d * ln * 0.75 - side * 0.7, tip])  # trailing edge
            wings += membrane_ops(A, B, config.fdm_pick(0.62, 0.85), nu=10, nv=2, sag=0.0, hint=(0, 1.0, 0), closed=True)
            wings.append(("add", Cone(root, root + d * ln * 0.7 + side * 1.2, 0.42, rf(0.32)), 0.05))  # costa (leading vein)
            wings.append(("add", Cone(root + d * ln * 0.7 + side * 1.2, tip, rf(0.32), rf(0.3)), 0.03))
            wings.append(("add", Cone(root, tip - side * 0.1, rf(0.3), rf(0.3)), 0.03))  # middle longitudinal vein
            for t in (0.22, 0.38, 0.54, 0.7, 0.84):  # cross veins dividing the panels
                q = root + d * ln * t
                wd = 1.25 * math.sin(math.pi * min(t * 1.15, 0.98)) + 0.1
                wings.append(("add", Cone(q + side * wd, q - side * wd * 0.6, rf(0.27), rf(0.27)), 0.03))
            wings.append(("add", Ellipsoid(root + d * ln * 0.88 + side * 0.65, (0.45, 0.22, config.fdm_pick(0.34, 0.45)),
                                           np.stack([d, side, np.cross(d, side)], 1)), 0.05))  # pterostigma
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(32.0)), h)
    f.apply_ops(ops + wings)
    for op, p, k in det:
        f.apply(p, op, k)
    # white spots on the toadstool cap
    for _ in range(13):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(1.6, 4.8)
        q = np.array([r * math.cos(a), 0.4 + r * math.sin(a), cap_top - 1.0])  # inside the cap
        tp = first_hit(f, q, (0, 0, 1.0), t_max=3.0)
        if tp is not None and np.hypot(tp[0] - J["pelvis"][0], tp[1] - J["pelvis"][1]) > 1.6:
            f.add(Ellipsoid(tp + np.array([0, 0, 0.12]), (0.7, 0.7, 0.38)), k=0.05)  # raised wart-spot
    hs, Rh = J["hs"], J["Rh"]
    # ---- leaf cap, pointed ears, leaf tunic, belt, quiver
    f.add(Ellipsoid(P((0, 0.4, 1.0)), np.array([2.3, 2.6, 1.6]) * hs, Rh), k=0.2)
    f.add(Cone(P((0, 0.6, 2.4)), P((0.6, 1.8, 4.4)), 0.35, rf(0.3)), k=0.05)  # leaf-cap stem
    for sx in (-1, 1):
        f.add(Cone(P((sx * 1.85, 0.2, -0.1)), P((sx * 3.8, 1.3, 1.3)), 0.48, rf(0.3)), k=0.08)  # long pointed ears
        f.add(Cone(P((sx * 0.25, -2.1, 0.6)), P((sx * 1.05, -1.95, 0.95)), rf(0.3), rf(0.3)), k=0.08)  # fierce brows slanting down to the nose
    f.sub(Ellipsoid(P((0, -2.2, -1.35)), np.array([0.6, 0.3, 0.14]) * hs, Rh), k=0.05)  # gritted snarl
    lt = config.fdm_pick(0.3, 0.45)
    for row, zz in enumerate((1.0, -0.4, -1.8, -3.2)):  # rows of pointed leaves overlapping like scales, tips down
        nl = 7
        for j in range(nl):
            a = -math.pi + (j + 0.5 * (row % 2)) * 2 * math.pi / nl
            d = Rc @ np.array([math.sin(a), -math.cos(a), 0])
            tp = f.surface_point(J["chest"] + Rc @ np.array([0, 0, zz]) * s, d, t_max=4.0)
            if tp is None:
                continue
            dn = _n(np.array([0, 0, -1.0]) - d * (-d[2]) + d * 0.25)
            Rl_ = np.stack([_n(np.cross(dn, d)), dn, _n(np.cross(_n(np.cross(dn, d)), dn))], 1)
            ln = 1.05 if row < 3 else 1.35
            f.add(Ellipsoid(tp + d * 0.12 + dn * 0.35, (0.55, ln, lt), Rl_), k=0.06)  # leaf blade
            f.add(Cone(tp + d * 0.2 - dn * 0.4, tp + d * 0.25 + dn * (ln + 0.25), rf(0.27), rf(0.27)), k=0.04)  # midrib to the tip
    pel = J["pelvis"]
    f.add(Torus(pel + np.array([0, 0, 0.6]), J["Rp"] @ np.array([0, 0, 1.0]), 1.85 * s + 0.3, rf(0.3)), k=0.08)
    qb = J["chest"] + Rc @ np.array([0.6, 2.0, 0.0]) * s
    qa = _n(Rc @ np.array([0.4, 0.2, 1.0]))
    f.add(Cone(qb - qa * 2.0, qb + qa * 2.0, 0.6, 0.7), k=0.2)  # quiver
    for j in range(3):
        q = qb + qa * 2.2 + Rc @ np.array([0.25 * (j - 1), 0, 0])
        f.add(Cone(q, q + qa * 1.2, rf(0.3), rf(0.3)), k=0.03)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=3.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- forest floor: a fairy ring of small mushrooms, an acorn, a fern, moss
    gops = []
    for j in range(11):  # the fairy ring: mushrooms of different kinds, leaning, some in clusters
        a = 2 * math.pi * j / 11 + rng.uniform(-0.12, 0.12)
        c = np.array([8.7 * math.cos(a), 8.7 * math.sin(a), Z(0.0)])
        hh = rng.uniform(1.0, 2.2)
        lean = np.array([rng.uniform(-0.35, 0.35), rng.uniform(-0.35, 0.35), 1.0])
        top_ = c + _n(lean) * hh
        kind = j % 3
        gops.append(("add", Cone(c, top_, config.fdm_pick(0.42, 0.58), config.fdm_pick(0.34, 0.52)), 0.05))
        if kind == 0:  # round cap with a raised rim
            gops += [("add", Ellipsoid(top_, (0.95, 0.95, config.fdm_pick(0.5, 0.6))), 0.12), ("add", Torus(top_ - np.array([0, 0, 0.15]), (0, 0, 1.0), 0.8, config.fdm_pick(0.25, 0.4)), 0.05)]
        elif kind == 1:  # conical cap
            gops.append(("add", Cone(top_ - np.array([0, 0, 0.1]), top_ + np.array([0, 0, 1.0]), 0.85, rf(0.3)), 0.1))
        else:  # flat parasol cap with a central boss and a pair of small companions
            gops += [("add", Ellipsoid(top_, (1.1, 1.1, config.fdm_pick(0.36, 0.55))), 0.12), ("add", Sphere(top_ + np.array([0, 0, 0.3]), 0.35), 0.05)]
            for sg in (-1, 1):
                c2 = c + np.array([sg * 0.9, 0.5, 0])
                gops += [("add", Cone(c2, c2 + np.array([0, 0, 0.8]), config.fdm_pick(0.32, 0.52), config.fdm_pick(0.3, 0.5)), 0.05), ("add", Ellipsoid(c2 + np.array([0, 0, 0.8]), (0.6, 0.6, config.fdm_pick(0.32, 0.52))), 0.08)]
    # a tiny sword dropped at the toadstool's foot, and dewdrops on the moss and the fairy-ring caps
    sw0 = np.array([2.6, -3.4, Z(0.35)])
    swd = _n(np.array([1.0, -0.35, 0.0]))
    swn = np.array([-swd[1], swd[0], 0.0])
    gops += [("add", Box(sw0 + swd * 2.2, np.array([2.0, config.fdm_pick(0.32, 0.5), config.fdm_pick(0.28, 0.5)]), 0.1, np.stack([swd, swn, np.array([0, 0, 1.0])], 1)), 0.05),  # blade
             ("add", Cone(sw0 + swd * 4.2, sw0 + swd * 4.7, 0.3, rf(0.28)), 0.04),  # point
             ("add", Box(sw0, np.array([0.25, 0.95, 0.3]), 0.1, np.stack([swd, swn, np.array([0, 0, 1.0])], 1)), 0.04),  # crossguard
             ("add", Cone(sw0 - swd * 0.2, sw0 - swd * 1.2, 0.32, 0.32), 0.04),  # grip
             ("add", Sphere(sw0 - swd * 1.4, 0.42), 0.04)]  # pommel
    for q in ((-3.6, -4.4), (4.4, 2.6), (-2.2, 5.0), (6.0, -2.0), (-6.4, 1.4)):
        gops.append(("add", Sphere(np.array([q[0], q[1], Z(0.25)]), config.fdm_pick(0.42, 0.55)), 0.05))  # dewdrop
    ac = np.array([-5.5, -6.0, Z(0.6)])
    gops += [("add", Ellipsoid(ac, (0.9, 0.7, 0.7), rot_matrix(0, 70, 20)), 0.1),
             ("add", Ellipsoid(ac + rot_matrix(0, 70, 20) @ np.array([0, 0, 0.6]), (0.85, 0.85, 0.45), rot_matrix(0, 70, 20)), 0.1)]
    fc = np.array([5.0, -6.5, Z(0.2)])
    for j in range(7):  # fern frond
        q = fc + np.array([0.6 * j, 0.3 * j, 0.12 * j])
        gops += [("add", Cone(q, q + np.array([0.6, 0.3, 0.12]), rf(0.3), rf(0.3)), 0.03),
                 ("add", Ellipsoid(q + np.array([0.2, 0.8, 0]), (0.38, 0.6, config.fdm_pick(0.36, 0.52))), 0.05),
                 ("add", Ellipsoid(q + np.array([0.2, -0.6, 0]), (0.38, 0.6, config.fdm_pick(0.36, 0.52))), 0.05)]
    for _ in range(4):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.5, 7.5)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(-0.1)), (1.8, 1.4, 0.45)), 0.4))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (on its toadstool)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sprite.py",
#  "items": [
#   {"id": "detail:sprite", "name": "Sprite", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/sprite.jpg", "hp": 2, "armor_class": 15, "challenge": 0.25, "stat_block": "Sprite (SRD 5.1)", "engraved": "HP 2",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "swamp"],
#     "features": ["dragonfly wings", "leaf clothes", "pointed ears", "tiny"],
#     "gear": ["leaf cap", "quiver", "shortbow"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["bow drawn on a toadstool"],
#     "race": ["sprite"],
#     "role": ["archer"],
#     "weapons": ["longsword", "shortbow"]}}
#  ]}
# ///
