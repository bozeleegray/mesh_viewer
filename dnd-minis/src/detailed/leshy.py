"""Leshy, Large, 50 mm base: the lord of the forest from Slavic folklore, a towering, gaunt shape of bark
and moss striding through his wood, leaning on a gnarled branch staff, a long beard of hanging moss on a
wooden face with deep, glowing knothole eyes, and branching antlers sprouting leaves from his brow, a
little owl perched on one shoulder.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) at scale 1.5, drawn long
and thin, covered in ridged bark (a cracked crust texture) with strands of moss hanging from the
shoulders and forearms. Feet are spreading roots. Hands: long twig fingers (`ghoul._hand`). Head: a broad
wooden mask: a heavy brow, a long nose like a broken branch stub, deep knothole eyes with glowing points,
and a beard of hanging moss locks; antlers (main beam and tines, as the Wendigo's) with leaf clusters
(`vine_blight._leaf`). Staff: a crooked branch with a knotted head. Owl: a small round owl with ear tufts
and folded wings on the left shoulder.

Base (earth): forest floor: a mossy fallen log, ferns, a ring of mushrooms and leaf litter.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube
from detailed.vine_blight import _leaf

META = {"name": "Leshy", "diam": 50.0, "size": "L", "height": 44.0, "color": (104, 92, 70)}
TAGS = {"category": "monster", "race": "leshy", "creature_type": "fey", "role": "guardian",
        "weapons": ["branch staff", "claws"], "gear": ["owl"], "armor": "none",
        "features": ["bark skin", "antlers", "moss beard", "root feet", "glowing eyes", "leaves"], "pose": "striding, leaning on staff"}
HEAD_TOP = None


def build(seed=5151):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.12)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    S = 1.5
    pose = {"scale": S, "pelvis": (0.0, 1.6, Z(22.0)), "pelvis_rot": (6, 0, 6), "chest_rot": (16, 0, 8),
            "head_rot": (-10, 0, -12), "span_mul": 0.95, "head_scale": 0.95, "arm_mul": 1.25, "leg_mul": 1.05,
            "ankle": {-1: (-4.0, 6.0, Z(2.6)), 1: (4.0, -4.6, Z(2.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-9.0, -6.0, Z(24.0)), 1: (10.0, -1.0, Z(18.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.6), 1: (1.0, 0.4, -0.4)}}
    J = solve_pose(pose)
    Rc = J["Rc"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.85)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        for a in (-60, -25, 5, 35, 160):  # spreading root feet
            d = rot_matrix(0, 0, a) @ tf
            p1 = np.array([an[0], an[1], H + 0.6]) + d * 3.0
            ops.append(("add", Cone(an, p1, 1.0, 0.65), 0.3))
            ops.append(("add", Cone(p1, p1 + d * 2.0 + np.array([0, 0, -0.4]), 0.65, 0.42), 0.15))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(54.0)), h)
    bark = crust_fn(seed, amp=0.22, crack=0.1, cell=0.9)
    f.apply_ops([(op, Displace(q, bark, 0.3), k) for op, q, k in ops])
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    # hanging moss strands on the shoulders and forearms
    for _ in range(26):
        sx = rng.choice([-1, 1])
        if rng.random() < 0.5:
            q = J[("sh", sx)] + rng.normal(size=3) * 0.8
        else:
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            q = el + (wr - el) * rng.uniform(0.1, 0.8)
        tp = f.surface_point(q + np.array([0, 0, 3.0]), (0, 0, -1.0), t_max=6.0)
        if tp is None:
            continue
        ln = rng.uniform(2.0, 4.0)
        f.add(Tube([tp, tp + np.array([rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), -ln * 0.5]), tp + np.array([0, 0, -ln])], [0.55, 0.45, rf(0.3)]), k=0.2)
    # twig hands
    for sx in (-1, 1):
        if sx == -1:
            continue
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, -0.3, -1.0]), s=2.1, spread=22.0, curl=26.0, talon=1.0)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # staff (right hand): a crooked branch planted on the ground, knotted head
    hr = J[("hand", -1)]
    for op, q, k in sum(fist_ops(hr, (0.1, 0.1, 1.0), (-1.0, 0, 0), s=S, rh=config.r_haft(0.9)), []):
        f.apply(q, op, k)
    st = [np.array([hr[0] - 1.0, hr[1] - 0.6, H + 0.4]), np.array([hr[0] + 0.8, hr[1] - 0.2, H + 12.0]), hr, hr + np.array([0.4, 0.2, 6.0])]
    f.add(Displace(Tube(st, [0.95, 0.9, 0.85, 0.8]), bark, 0.2), k=0.1)
    f.add(Displace(Sphere(st[-1] + np.array([0, 0, 0.6]), 1.5), bark, 0.2), k=0.3)  # knotted head
    for j in range(3):
        a = 2 * math.pi * j / 3
        d = np.array([math.cos(a), math.sin(a), 1.0])
        f.add(Cone(st[-1] + np.array([0, 0, 0.8]), st[-1] + d * 2.2, 0.5, rf(0.3)), k=0.1)  # twigs
    # wooden face, moss beard, antlers with leaves
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    f.add(Displace(Ellipsoid(P((0, -0.6, -0.2)), np.array([1.9, 1.4, 2.4]) * hs, Rh), bark, 0.2), k=0.3)  # mask
    f.add(Cone(P((0, -1.9, 0.6)), P((0, -2.7, 0.2)), 0.5 * hs, 0.42 * hs), k=0.1)  # branch-stub nose
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.2, -1.8, 1.25)), P((sx * 1.5, -1.3, 1.1)), 0.45, 0.4), k=0.15)  # heavy brow
        f.sub(Sphere(P((sx * 0.75, -1.85, 0.65)), 0.48 * hs), k=0.08)  # knothole eyes
        f.add(Sphere(P((sx * 0.75, -1.6, 0.65)), 0.2 * hs), k=0.02)  # glowing points
    for j in range(11):  # moss beard
        x = -1.2 + 0.24 * j
        root = P((x, -1.6 + 0.2 * abs(x), -1.0))
        ln = 6.0 - abs(x) * 2.5 + rng.uniform(-0.6, 0.6)
        f.add(Tube([root, root + np.array([x * 0.2, -0.4, -ln * 0.5]), root + np.array([x * 0.3, -0.2, -ln])], [0.6, 0.5, rf(0.3)]), k=0.2)
    lops = []
    for sx in (-1, 1):
        beam = [P((sx * 1.0, 0.0, 1.6)), P((sx * 2.4, 0.4, 3.4)), P((sx * 3.8, 1.2, 4.8)), P((sx * 4.6, 2.4, 6.6)), P((sx * 4.4, 2.8, 8.4))]
        f.add(Tube(beam, [0.85, 0.75, 0.62, 0.5, rf(0.34)]), k=0.15)
        for i, ln in ((1, 2.8), (2, 3.2), (3, 2.2)):
            p = beam[i]
            d = _n(beam[i + 1] - beam[i - 1])
            tine = _n(np.array([0, 0, 1.0]) - d * 0.3 + np.array([sx * 0.2, -0.2, 0]))
            tip = p + tine * ln
            f.add(Tube([p, p + tine * ln * 0.55 + d * 0.2, tip], [0.55, 0.45, rf(0.3)]), k=0.08)
            for _ in range(3):  # leaf clusters on the tines
                n_ = _n(rng.normal(size=3) + np.array([0, 0, 0.5]))
                _leaf(lops, tip - tine * rng.uniform(0, 0.8), n_, _n(rng.normal(size=3)), 1.1)
    for op, q, k in lops:
        f.apply(q, op, k)
    # a little owl on the left shoulder
    oc = J[("sh", 1)] + upc * 2.0 + fwd_c * 0.3
    f.add(Ellipsoid(oc, (1.2, 1.1, 1.5)), k=0.3)
    hc = oc + np.array([0, 0, 1.6])
    f.add(Sphere(hc, 1.0), k=0.4)
    for sx in (-1, 1):
        f.add(Cone(hc + np.array([sx * 0.55, 0, 0.6]), hc + np.array([sx * 0.8, 0.1, 1.4]), 0.35, rf(0.24)), k=0.06)  # ear tufts
        f.sub(Sphere(hc + np.array([sx * 0.42, -0.85, 0.1]), 0.32), k=0.05)  # facial discs
        f.add(Sphere(hc + np.array([sx * 0.42, -0.7, 0.1]), 0.2), k=0.02)  # eyes
    f.add(Cone(hc + np.array([0, -0.85, -0.1]), hc + np.array([0, -1.2, -0.4]), 0.22, rf(0.18)), k=0.03)  # beak
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0, 2.2))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # forest floor: mossy log, ferns, mushroom ring, leaf litter
    gops = []
    lc = np.array([12.0, 12.0, H + 1.8])
    ld = _n(np.array([1.0, -0.6, 0.0]))
    gops.append(("add", Displace(Cone(lc - ld * 7.0, lc + ld * 5.0, 2.0, 1.8), bark, 0.25), 0.2))  # log
    for j in range(5):  # ferns
        b = np.array([-15.0 + rng.uniform(-3, 3), -8.0 + rng.uniform(-6, 6), H])
        for k_ in range(5):
            a = 2 * math.pi * k_ / 5 + rng.uniform(-0.3, 0.3)
            d = np.array([math.cos(a), math.sin(a), 0.9])
            gops.append(("add", Tube([b, b + d * 1.6, b + d * 3.0 + np.array([0, 0, -1.0])], [0.4, 0.35, rf(0.3)]), 0.05))
    for j in range(7):  # mushroom ring
        a = 2 * math.pi * j / 7
        b = np.array([-12.0 + math.cos(a) * 4.0, 12.0 + math.sin(a) * 4.0, H])
        hh = rng.uniform(1.0, 1.8)
        gops.append(("add", Cone(b, b + np.array([0, 0, hh]), 0.45, 0.4), 0.05))
        gops.append(("add", Ellipsoid(b + np.array([0, 0, hh + 0.2]), (1.0, 1.0, 0.5)), 0.08))
    for _ in range(14):  # leaf litter
        b = np.array([rng.uniform(-20, 20), rng.uniform(-20, 20), H + 0.2])
        if np.hypot(b[0], b[1]) > 21:
            continue
        _leaf(gops, b, np.array([0, 0, 1.0]), _n(rng.normal(size=3) * np.array([1, 1, 0])), 1.3)
    ground = field_from_ops(gops, config.vox(0.11), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (antlers excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/leshy.py",
#  "items": [
#   {"id": "detail:leshy", "name": "Leshy", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/leshy.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest"],
#     "features": ["antlers", "bark skin", "glowing eyes", "leaves", "moss beard", "root feet"],
#     "gear": ["owl"],
#     "origin": ["slavic"],
#     "pose": ["striding, leaning on staff"],
#     "race": ["leshy"],
#     "role": ["guardian"],
#     "weapons": ["branch staff", "claws"]}}
#  ]}
# ///
