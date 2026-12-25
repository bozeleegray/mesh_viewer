"""Needle Blight, Medium, 25 mm base: a gaunt, stooped figure of dead conifer wood stalking out of a
blighted pine wood, its long arms hanging low and its back and shoulders bristling with clusters of
stiff needles ready to fling, a knotted stump of a head with two hollow knothole eyes, its feet
splaying into roots in the needle litter.

Body on the human kit's pose (`human.solve_pose`) with bark-wood limbs. Each segment is a tapering
tube with furrowed bark noise, bent into a stoop with the arms hanging past the knees. Needles: tufts of
stiff, tapering spines fanning out of the shoulders, back, upper arms and crown, thickest over the back
like a porcupine. Head: a knotted stump with a split crown, two hollow knothole eyes and a jagged mouth.
Hands: three long twig claws each. Feet: splayed root toes.

Base (earth): needle litter with fallen pine cones, a snapped sapling and a stump.

Engraved HP 11 (SRD 5.1 Needle Blight).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.human import solve_pose
from detailed.magma_mephit import crust_fn

META = {"name": "Needle Blight", "diam": 25.0, "size": "M", "height": 22.0, "color": (104, 92, 70)}
TAGS = {"category": "monster", "race": "needle blight", "creature_type": "plant", "role": "skirmisher",
        "weapons": ["claws", "needles"], "gear": [], "armor": "none",
        "features": ["needles", "bark", "knothole eyes", "root feet"], "pose": "stooped stalk, arms hanging"}
HEAD_TOP = None


def build(seed=1679):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    bark = crust_fn(seed, amp=0.14, crack=0.12, cell=0.7)
    pose = {"scale": 1.0, "pelvis": (0.0, 1.0, H + 10.6), "pelvis_rot": (14, 0, 6), "chest_rot": (24, 0, 4),
            "head_rot": (-26, 0, -8), "span_mul": 0.95, "head_scale": 1.0, "arm_mul": 1.25, "leg_mul": 0.95,
            "ankle": {-1: (-2.2, -2.4, H + 1.6), 1: (2.4, 3.0, H + 1.6)},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-4.2, -4.6, H + 5.0), 1: (4.0, -3.2, H + 6.0)},
            "elbow_pole": {-1: (-1.0, 0.3, 0.0), 1: (1.0, 0.3, 0.0)}}
    J = solve_pose(pose)
    ops = []
    W = lambda a, b, r0, r1, k=0.4: ops.append(("add", Displace(Cone(a, b, r0, r1), bark, 0.25), k))  # noqa: E731
    pel, chest, neck, head = J["pelvis"], J["chest"], J["neck"], J["head"]
    W(pel, chest, 1.6, 2.0, 0.6)
    W(chest, neck, 2.0, 0.9, 0.6)
    ops.append(("add", Displace(Ellipsoid(chest + J["Rc"] @ np.array([0, 0.9, 0.6]), (2.2, 1.6, 2.0), J["Rc"]), bark, 0.25), 0.8))  # hunched back
    for sx in (-1, 1):
        sh, el, wr, hd = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        W(neck, sh, 0.9, 0.85)
        W(sh, el, 0.8, 0.6)
        W(el, wr, 0.6, 0.45, 0.3)
        fwd = _n(hd - wr)
        sd = _n(np.cross(fwd, (0, 0, 1.0)))
        for k_ in (-1, 0, 1):  # three long twig claws
            a = wr + fwd * 0.4
            b = a + fwd * 1.6 + sd * k_ * 0.6
            c = b + fwd * 1.0 + sd * k_ * 0.3 + np.array([0, 0, -0.5])
            ops.append(("add", Cone(a, b, 0.42, 0.38), 0.1))
            ops.append(("add", Sphere(b, 0.42), 0.06))
            ops.append(("add", Cone(b, c, 0.38, rf(0.3)), 0.06))
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        W(hp, kn, 1.0, 0.75)
        W(kn, an, 0.75, 0.55, 0.3)
        tf = J[("toe", sx)]
        for k_ in range(4):  # splayed root toes
            a = 2 * math.pi * k_ / 4 + math.atan2(tf[1], tf[0]) - math.pi / 4
            d = np.array([math.cos(a), math.sin(a), 0.0])
            ft = np.array([an[0], an[1], H + 0.3]) + d * (1.8 if k_ in (0, 1) else 1.1)
            ops.append(("add", Cone(an, ft, 0.55, 0.38), 0.2))
    # head: a knotted stump with a split crown
    Rh = J["Rh"]
    ops.append(("add", Displace(Ellipsoid(head, (1.5, 1.6, 1.9), Rh), bark, 0.25), 0.5))
    for sx in (-1, 1):
        ops.append(("add", Cone(head + Rh @ np.array([sx * 0.6, 0.2, 1.4]), head + Rh @ np.array([sx * 1.0, 0.6, 2.9]), 0.7, rf(0.36)), 0.3))  # split crown lobes
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.0), h)
    f.apply_ops(ops)
    for sx in (-1, 1):
        f.sub(Sphere(head + Rh @ np.array([sx * 0.55, -1.35, 0.3]), 0.42), k=0.12)  # knothole eyes
    f.sub(Ellipsoid(head + Rh @ np.array([0, -1.5, -0.8]), (0.7, 0.4, 0.25), Rh), k=0.06)  # jagged mouth
    # needle clusters: back, shoulders, upper arms, crown
    nops = []
    anchors = []
    for j in range(14):
        t = rng.uniform(0.15, 1.0)
        o = pel + (neck - pel) * t
        d = J["Rc"] @ _n(np.array([rng.uniform(-0.9, 0.9), 1.0, rng.uniform(0.0, 0.8)]))
        anchors.append((o, d, 1.0))
    for sx in (-1, 1):
        anchors.append((J[("sh", sx)], _n(np.array([sx * 0.8, 0.4, 0.8])), 1.0))
        anchors.append((J[("sh", sx)] + (J[("elbow", sx)] - J[("sh", sx)]) * 0.5, _n(np.array([sx * 1.0, 0.5, 0.3])), 0.8))
    anchors.append((head, Rh @ np.array([0, 0.5, 1.0]), 0.7))
    for o, d, sc in anchors:
        tp = f.surface_point(o, d, t_max=6.0)
        if tp is None:
            continue
        for k_ in range(5):
            dd = _n(d + rng.normal(size=3) * 0.35)
            nops.append(("add", Cone(tp - dd * 0.2, tp + dd * rng.uniform(1.6, 2.5) * sc, 0.36, rf(0.3)), 0.05))
    for op, q, k in nops:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(head[2] + 1.9 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- needle litter, pine cones, a snapped sapling, a stump
    gops = []
    for _ in range(40):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.0, 10.8)
        c = np.array([r * math.cos(a), r * math.sin(a), H + 0.05])
        b = rng.uniform(0, 2 * math.pi)
        gops.append(("add", Cone(c, c + np.array([math.cos(b), math.sin(b), 0.05]) * 1.4, 0.32, 0.3), 0.03))  # fallen needles
    for c in ((7.8, -5.0), (-8.2, 3.2), (3.0, 9.4)):
        q = np.array([c[0], c[1], H + 0.4])
        M = rot_matrix(0, 80, rng.uniform(0, 180))
        gops.append(("add", Ellipsoid(q, (0.55, 0.55, 0.9), M), 0.05))
        for k_ in range(3):
            gops.append(("add", Ellipsoid(q + M @ np.array([0, 0, -0.55 + 0.55 * k_]), (0.7, 0.7, 0.22), M), 0.05))
    sp = np.array([-6.6, -6.6, H])
    gops.append(("add", Cone(sp, sp + np.array([0.3, 0.2, 3.4]), 0.6, 0.45), 0.2))  # snapped sapling
    gops.append(("add", Cone(sp + np.array([0.3, 0.2, 3.4]), sp + np.array([3.2, 1.6, 2.6]), 0.45, 0.36), 0.1))  # broken top hanging
    st = np.array([7.2, 6.4, H])
    gops.append(("add", Displace(Cone(st, st + np.array([0, 0, 2.2]), 1.8, 1.5), bark, 0.25), 0.3))  # stump
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head stump above the base top (crown lobes and needles excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/needle_blight.py",
#  "items": [
#   {"id": "detail:needle_blight", "name": "Needle Blight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/needle_blight.jpg", "hp": 11, "armor_class": 12, "challenge": 0.25, "stat_block": "Needle Blight (Monster Manual 2014)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["piercing"],
#     "environment": ["forest"],
#     "features": ["bark", "knothole eyes", "needles", "root feet"],
#     "pose": ["stooped stalk, arms hanging"],
#     "race": ["needle blight"],
#     "role": ["skirmisher"],
#     "weapons": ["claws", "needles"]}}
#  ]}
# ///
