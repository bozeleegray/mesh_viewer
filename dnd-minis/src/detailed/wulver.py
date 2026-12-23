"""Wulver, Medium, 25 mm base: the wolf-headed man of Shetland folklore, a solitary, peaceable creature
with a man's body covered in short brown hair and the head of a wolf. He sits fishing from a rock above
the sea and leaves his catch on the windowsills of poor families. He stands on a sea rock with a fishing
line cast from a rough wooden rod, a string of caught fish hanging from his other hand, wearing a
woollen kilt-wrap and a belt.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), broad and calm, covered
in short hair (`magma_mephit.crust_fn`). Head: the Wolf's head (`wolf.head_ops`, mouth closed) with
upright ears (`wolf.ear_ops`) and a ruff of fur at the neck. Hands: one gripping the rod
(`human.fist_ops`), the other holding a string of three fish. Clothing: a wrapped woollen kilt with a
belt and a pouch. Feet: bare, with clawed toes.

Base (rocky): a sea rock he stands on rising from a solid water slab across the front, with the line
running down into a ripple ring and a creel basket on the rock.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube
from detailed.wolf import ear_ops, head_ops as wolf_head_ops

META = {"name": "Wulver", "diam": 25.0, "size": "M", "height": 24.0, "color": (120, 92, 66)}
TAGS = {"category": "monster", "race": "wulver", "creature_type": "fey", "role": "hermit",
        "weapons": ["claws"], "gear": ["fishing rod", "fish", "kilt", "creel"], "armor": "none",
        "features": ["wolf head", "fur", "pointed ears", "clawed feet"], "pose": "standing on a sea rock, fishing"}
HEAD_TOP = None


def build(seed=1880):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.083)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    RK = H + 3.0  # top of the sea rock
    Z = lambda z: RK + z  # noqa: E731
    W = H + 0.9
    pose = {"scale": 0.92, "pelvis": (0.0, 2.4, Z(12.6)), "pelvis_rot": (0, 0, 0), "chest_rot": (4, 0, 6),
            "head_rot": (16, 0, -6), "span_mul": 1.05, "head_scale": 0.95, "arm_mul": 1.0, "leg_mul": 0.95,
            "ankle": {-1: (-1.8, 3.2, Z(1.2)), 1: (1.8, 1.6, Z(1.2))},
            "hand": {-1: (-3.2, -1.0, Z(15.0)), 1: (5.0, 0.6, Z(11.6))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.8), 1: (1.0, 0.3, -0.6)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=0.2, chest_mul=1.1)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.05)
        an = J[("ankle", sx)]
        ft = np.array([an[0], an[1] - 0.9, Z(0.4)])
        ops.append(("add", Ellipsoid(ft, (0.7, 1.4, 0.45)), 0.3))
        for o in (-0.4, 0.0, 0.4):
            ops.append(("add", Cone(ft + np.array([o, -1.2, 0]), ft + np.array([o * 1.2, -1.8, -0.3]), 0.24, rf(0.18)), 0.04))  # clawed toes
    hc = J["head"] + J["Rh"] @ np.array([0, -0.6, -0.4])
    hR = J["Rh"]
    hb, hd, info = wolf_head_ops(hc, hR, s=0.95, jaw_open=0.0)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), h)
    f.apply_ops(ops)
    fur = crust_fn(seed, amp=0.08, crack=0.0, cell=0.4)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.3
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + fur(Xb, Yb, Zb)).astype(np.float32)
    for op, q, k in hd + ear_ops(hc, hR, s=0.95):
        f.apply(q, op, k)
    # neck ruff
    nz = Noise3(0.4, seed + 3)
    f.add(Displace(Torus(J["neck"] + np.array([0, 0, 0.2]), (0, 0.2, 1.0), 1.5, 0.7), lambda X, Y, Z: 0.12 * nz(X, Y, Z), 0.15), k=0.3)
    # woollen kilt-wrap, belt, pouch
    pel, Rp = J["pelvis"], J["Rp"]
    for j in range(14):
        a = 2 * math.pi * j / 14
        d = Rp @ np.array([math.cos(a), math.sin(a), 0])
        f.add(Cone(pel + Rp @ np.array([0, 0, 0.9]) + d * 2.6, pel + Rp @ np.array([0, 0, -3.4]) + d * 3.1, 0.6, 0.55), k=0.4)
    f.add(Torus(pel + Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, 0, 1.0]), 2.75, rf(0.36)), k=0.1)
    f.add(Ellipsoid(pel + Rp @ np.array([2.4, -1.4, 0.2]), (0.6, 0.45, 0.75)), k=0.15)
    # rod in the right fist, line down to the water
    hr = J[("hand", -1)]
    for op, q, k in sum(fist_ops(hr, (0, -0.6, 1.0), (-1.0, 0, 0), s=s, rh=config.r_haft(0.32)), []):
        f.apply(q, op, k)
    butt = hr + np.array([0.3, 1.6, -2.6])
    tip = hr + np.array([-1.6, -7.4, 5.0])
    f.add(Tube([butt, hr, (hr + tip) / 2 + np.array([0, 0, 0.6]), tip], [config.r_haft(0.36), config.r_haft(0.32), rf(0.28), rf(0.24)]), k=0.05)
    lw = np.array([tip[0] - 0.4, tip[1] - 0.4, W + 0.1])
    f.add(Cone(tip, lw, rf(0.2), rf(0.2)), k=0.02)  # line
    f.add(Torus(lw, (0, 0, 1.0), 1.0, rf(0.22)), k=0.04)  # ripple ring
    # string of fish from the left hand
    hl = J[("hand", 1)]
    f.add(Ellipsoid(hl, np.array([0.55, 0.5, 0.65])), k=0.2)
    f.add(Cone(hl, hl - np.array([0, 0, 1.0]), rf(0.2), rf(0.2)), k=0.02)
    for j in range(3):
        fc = hl + np.array([0.2 * (j - 1), 0.1 * j, -2.2 - 0.3 * j])
        f.add(Ellipsoid(fc, (0.35, 0.75, 1.1)), k=0.05)  # fish body
        f.add(Ellipsoid(fc - np.array([0, 0, 1.4]), (0.3, 0.8, 0.35)), k=0.08)  # tail fin
    # ---- the sea rock (part of the field) and water slab across the front
    rn = crust_fn(seed + 2, amp=0.25, crack=0.1, cell=1.2)
    f.add(Displace(Ellipsoid(np.array([0.0, 2.6, H + 1.0]), (6.6, 5.2, 2.0)), rn, 0.3), k=0.4)
    from detailed.faerie_dragon import _FlatEllipse
    f.add(_FlatEllipse(np.array([0.0, 2.6, (H + RK) / 2 - 0.2]), (1.0, 0, 0), (0, 1.0, 0), (0, 0, 1.0), 5.0, 4.0, (RK - H) / 2 + 0.2), k=0.6)
    wn = Noise3(0.6, seed + 7)
    f.add(Displace(Box(np.array([0, -7.5, (H - 0.6 + W) / 2]), np.array([R_top, 5.0, (W - H + 0.6) / 2]), 0.3),
                   lambda X, Y, Z: 0.05 * wn(X, Y, Z), 0.08), k=0.3)
    cr = np.array([4.6, 5.2, RK + 0.9])
    f.add(Cone(cr - np.array([0, 0, 1.0]), cr + np.array([0, 0, 1.0]), 1.2, 1.4), k=0.1)  # creel
    for z in (-0.5, 0.0, 0.5):
        f.add(Torus(cr + np.array([0, 0, z]), (0, 0, 1.0), 1.3 + 0.1 * z, rf(0.14)), k=0.02)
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
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return HEAD_TOP
