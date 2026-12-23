"""Tikbalang, Medium, 25 mm base: the tall, horse-headed trickster spirit of Philippine folklore that leads
travellers astray in the forest. Gaunt and impossibly long-limbed, it squats on its haunches with its
bony knees jutting up past its long horse head. It has a mane of thick spines down its neck, and holds a
smouldering cigar in its long fingers. It sits among the roots of a great balete tree, on hooves for
feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), thin and very long-legged
(leg and arm multipliers well above human), in a deep squat with the knees raised high. Skin: a wiry,
bristly texture (`magma_mephit.crust_fn`).
- Head: a long horse head (as on the Jersey Devil) with flared nostrils, a grin of big flat teeth, deep
  eyes and pointed ears.
- Mane: three thick spines (the folklore's charm-hairs) standing out of a shaggy crest down the neck
  and back.
- Hands: long and bony (`ghoul._hand`), one dangling a cigar with a curl of smoke, the other resting on
  a knee.
- Feet: horse hooves.

Base (earth): the twisting buttress roots of a balete (strangler fig) tree arching across the ground,
fallen leaves and a stone.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Tikbalang", "diam": 25.0, "size": "M", "height": 18.0, "color": (92, 70, 54)}
TAGS = {"category": "monster", "race": "tikbalang", "creature_type": "fey", "role": "trickster",
        "weapons": ["hooves", "claws"], "gear": ["cigar"], "armor": "none",
        "features": ["horse head", "long limbs", "mane spines", "hooves", "smoke"],
        "pose": "squatting, knees above its head"}
HEAD_TOP = None


def build(seed=1521):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    pose = {"scale": 0.72, "pelvis": (0.0, 2.2, Z(3.6)), "pelvis_rot": (-30, 0, 0), "chest_rot": (40, 0, 0),
            "head_rot": (-30, 0, 8), "span_mul": 0.85, "head_scale": 0.9, "arm_mul": 1.5, "leg_mul": 1.45,
            "ankle": {-1: (-2.4, 0.4, Z(1.4)), 1: (2.4, 0.2, Z(1.4))},
            "knee_pole": {-1: (-0.5, -0.6, 1.0), 1: (0.5, -0.6, 1.0)},
            "hand": {-1: (-4.4, -4.4, Z(9.6)), 1: (3.2, -5.4, Z(13.0))},
            "elbow_pole": {-1: (-1.0, 0.0, -0.4), 1: (1.0, 0.3, -0.5)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.8)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.7, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.7)
        an = J[("ankle", sx)]
        hf = np.array([an[0], an[1] - 0.6, Z(0.5)])
        ops.append(("add", Cone(an, hf, 0.42, 0.55), 0.15))
        ops.append(("add", Cone(hf + np.array([0, 0, -0.2]), hf + np.array([0, -0.2, 0.4]), 0.62, 0.5), 0.05))  # hoof
    hc, Rh = J["head"], J["Rh"]
    P = lambda q: hc + Rh @ (np.asarray(q, float) * 0.8)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * 0.8, Rh)  # noqa: E731
    ops += [("add", E((0, 0.2, 0.3), (1.4, 1.7, 1.4)), 0.6),
            ("add", Cone(P((0, -1.0, -0.2)), P((0, -4.4, -1.3)), 1.15 * 0.8, 0.8 * 0.8), 0.5),
            ("add", E((0, -4.2, -1.1), (0.9, 0.8, 0.8)), 0.3)]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(22.0)), h)
    f.apply_ops(ops)
    skin = crust_fn(seed, amp=0.09, crack=0.0, cell=0.45)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + skin(Xb, Yb, Zb)).astype(np.float32)
    # face
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.45, -4.95, -0.9)), 0.28 * 0.8), k=0.06)  # flared nostrils
        f.sub(Sphere(P((sx * 1.05, -0.9, 0.45)), 0.4 * 0.8), k=0.08)  # deep eye sockets
        f.add(Sphere(P((sx * 1.0, -0.95, 0.42)), 0.3 * 0.8), k=0.03)
        f.add(Cone(P((sx * 0.8, 0.6, 1.2)), P((sx * 1.4, 1.2, 2.6)), 0.4, rf(0.22)), k=0.08)  # pointed ears
    f.sub(Ellipsoid(P((0, -3.2, -1.75)), np.array([0.75, 1.6, 0.25]) * 0.8, Rh), k=0.05)  # grin
    for j in range(5):
        x = -0.48 + 0.24 * j
        q = P((x, -4.5 + abs(x) * 0.6, -1.65))
        from detailkit.sdf import Box
        f.add(Box(q, np.array([0.12, 0.08, 0.22]), 0.04, Rh), k=0.02)  # big flat teeth
    # shaggy crest and three thick spines
    for j in range(8):
        q = P((0, 1.4 + 0.5 * j, 1.0 - 0.5 * j)) if j < 3 else J["neck"] + Rc @ np.array([0, 1.0 + 0.2 * j, 0.6 - 0.8 * (j - 3)])
        f.add(Cone(q, q + _n(Rc @ np.array([0, 1.0, 0.6])) * 1.0, 0.45, rf(0.24)), k=0.1)
    for j in range(3):
        q = P((0, 1.8 + 0.5 * j, 0.9 - 0.4 * j))
        f.add(Cone(q, q + _n(Rh @ np.array([0.2 * (j - 1), 1.0, 1.2])) * 2.6, 0.32, rf(0.22)), k=0.04)  # charm spines
    # hands: cigar and resting hand
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, 0, -1.0]), s=0.8, spread=12.0,
              curl=40.0 if sx == 1 else 15.0, talon=0.6)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    hl = J[("hand", 1)]
    cg0 = hl + np.array([0.2, -0.6, 0.2])
    cg1 = cg0 + np.array([0.6, -1.4, 0.3])
    f.add(Cone(cg0, cg1, 0.3, 0.28), k=0.03)  # cigar
    f.add(Sphere(cg1, 0.36), k=0.05)  # glowing tip
    # loincloth of bark-cloth with a front and back flap
    from detailkit.sdf import Box
    pel, Rp = J["pelvis"], J["Rp"]
    f.add(Torus(pel + Rp @ np.array([0, 0, 0.9]) * s, Rp @ np.array([0, 0, 1.0]), 2.3 * s, rf(0.3)), k=0.1)
    for sg in (-1, 1):
        f.add(Box(pel + Rp @ np.array([0, sg * 1.9, -0.6]) * s, np.array([1.3, 0.3, 1.6]) * s, 0.2, Rp), k=0.3)
    # ---- balete roots (part of the field, the hooves rest on them)
    rn = crust_fn(seed + 7, amp=0.14, crack=0.06, cell=0.9)
    for (a0, a1, hgt) in ((-2.6, 0.4, 2.0), (0.6, 2.2, 1.6), (2.8, 4.6, 2.4)):
        pts = []
        for t in np.linspace(0, 1, 7):
            a = a0 + (a1 - a0) * t
            r = 9.6 - 2.0 * math.sin(t * math.pi)
            pts.append(np.array([math.cos(a) * r, math.sin(a) * r + 2.0, H + 0.2 + hgt * math.sin(t * math.pi)]))
        f.add(Displace(Tube(pts, [1.0, 0.9, 0.85, 0.85, 0.85, 0.9, 1.0]), rn, 0.2), k=0.4)
    f.add(Displace(Ellipsoid(np.array([0.0, 9.6, H + 0.8]), (3.4, 1.4, 1.8)), rn, 0.25), k=0.5)  # trunk foot at the rim
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(max(P((0, 0.2, 1.4))[2], J[("knee", 1)][2]) - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        from manifold3d import Manifold
        m = Manifold()
        for q in parts:
            if q.volume() > 2.0:  # figure and roots both sit on the base; drop only crumbs
                m = m + q
    gops = []
    for _ in range(12):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(5.0, 10.5)
        p = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.12])
        gops.append(("add", Ellipsoid(p, (0.8, 0.45, 0.15), rot_matrix(0, 0, rng.uniform(0, 180))), 0.02))  # leaves
    gops.append(("add", Ellipsoid((-7.0, -5.0, H + 0.4), (1.3, 1.1, 0.8)), 0.2))  # stone
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the head or knees above the base top."""
    return HEAD_TOP
