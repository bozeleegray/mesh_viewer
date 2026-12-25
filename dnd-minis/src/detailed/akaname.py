"""Akaname, Small, 25 mm base: the "filth-licker" yokai of Japanese folklore, a small, red-skinned, sticky
imp that creeps into bathhouses at night to lick the grime from dirty tubs. It squats on the rim of a
wooden bathtub, clinging with clawed toes, leaning in with its enormous tongue lolling out and down
into the tub. Its wild hair stands on end, it has big gleeful eyes and one clawed hand on the rim.

Body on the human kit as for the Gremlin (`gremlin.py`: small, pot-bellied and spindly in a squat,
oversized head, pebbly skin), changed:
- Head: a wild shock of spiky hair instead of ears and goggles, big round eyes, a wide open grin with
  a single fang, and a huge long tongue lolling out and curling down over the tub rim.
- Hands: one hand on the rim and one raised gleefully.
- Tub: a round wooden bathtub of vertical staves bound with two hoops, partly filled with scummy
  water, which it squats on. There is also a wooden bucket and a ladle on the floor.

Base (flagstone): the bathhouse floor.

Folklore creature (no SRD statistics).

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
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Akaname", "diam": 25.0, "size": "S", "height": 14.0, "color": (176, 70, 56)}
TAGS = {"category": "monster", "race": "akaname", "creature_type": "fey", "role": "pest",
        "weapons": ["claws"], "gear": ["bathtub", "bucket", "ladle"], "armor": "none",
        "features": ["long tongue", "spiky hair", "claws", "big eyes"], "pose": "squatting on a tub rim, tongue out"}
HEAD_TOP = None


def build(seed=1942):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    CT = H + 4.4  # top of the tub rim it squats on
    Z = lambda z: CT + z  # noqa: E731
    pose = {"scale": 0.6, "pelvis": (0.0, 1.6, Z(4.2)), "pelvis_rot": (14, 0, 0), "chest_rot": (26, 0, 0),
            "head_rot": (-16, 0, -10), "span_mul": 1.0, "head_scale": 1.6, "arm_mul": 1.25, "leg_mul": 1.05,
            "ankle": {-1: (-1.8, 0.4, Z(0.9)), 1: (1.8, 0.4, Z(0.9))},
            "knee_pole": {-1: (-0.6, -1.0, 0.3), 1: (0.6, -1.0, 0.3)},
            "hand": {-1: (-3.6, -2.6, Z(9.4)), 1: (3.0, -3.0, Z(5.6))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.3, -0.6)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=1.4, chest_mul=0.8)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.65, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.7)
        an = J[("ankle", sx)]
        ball = np.array([an[0], an[1] - 0.6, Z(0.3)])
        ops.append(("add", Cone(an, ball, 0.35, 0.3), 0.15))
        for a in (-25, 0, 25):
            d = rot_matrix(0, 0, a) @ np.array([sx * 0.15, -1.0, 0])
            tip = ball + d * 1.1
            ops.append(("add", Cone(ball, tip, 0.26, rf(0.2)), 0.05))
            ops.append(("add", Cone(tip, tip + d * 0.3 - np.array([0, 0, 0.5]), rf(0.2), rf(0.16)), 0.03))  # claws over the fin
    # head
    hc, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: hc + Rh @ (np.asarray(q, float) * hs * 0.85)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs * 0.85, Rh)  # noqa: E731
    ops += [("add", E((0, 0.3, 0.4), (2.0, 2.1, 1.9)), 0.6), ("add", E((0, -1.2, -0.9), (1.7, 1.3, 1.2)), 0.6)]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(16.0)), h)
    f.apply_ops(ops)
    skin = crust_fn(seed, amp=0.06, crack=0.0, cell=0.35)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.3
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + skin(Xb, Yb, Zb)).astype(np.float32)
    # face
    f.add(Cone(P((0, -2.2, -0.1)), P((0, -3.7, -0.7)), 0.45 * hs * 0.85, rf(0.22)), k=0.1)  # long pointed nose
    for sx in (-1, 1):
        ec = P((sx * 0.85, -1.85, 0.2))
        f.sub(Sphere(ec, 0.7 * hs * 0.85), k=0.05)
        f.add(Sphere(ec + Rh @ np.array([0, 0.1, 0]), 0.6 * hs * 0.85), k=0.02)  # big round eyes
    f.sub(Ellipsoid(P((0, -2.1, -1.2)), np.array([1.5, 0.5, 0.35]) * hs * 0.85, Rh), k=0.05)  # wide grin
    for j in range(9):
        x = -1.2 + 0.3 * j
        q = P((x, -2.3 + abs(x) * 0.35, -1.05))
        f.add(Cone(q, q - Rh @ np.array([0, 0, 0.3]), rf(0.16), rf(0.12)), k=0.01)  # needle teeth
    # wild spiky hair standing on end
    rng2 = np.random.default_rng(seed + 3)
    for j in range(16):
        a = 2 * math.pi * j / 16
        root = P((math.cos(a) * 1.4, 0.4 + math.sin(a) * 1.2, 1.4))
        d = _n(Rh @ np.array([math.cos(a) * 0.7, math.sin(a) * 0.6 + 0.2, 1.0]) + rng2.normal(size=3) * 0.15)
        f.add(Cone(root, root + d * rng2.uniform(1.6, 2.4), 0.45, rf(0.22)), k=0.1)
    # huge tongue lolling out and down over the rim into the tub
    m0 = P((0, -2.3, -1.3))
    tng = [m0, m0 + np.array([-0.6, -1.4, -0.1]), m0 + np.array([-2.0, -2.6, -0.8]), m0 + np.array([-3.2, -3.4, -2.4])]
    f.add(Tube(tng, [0.5, 0.55, 0.52, 0.45]), k=0.1)
    # fundoshi loincloth
    pel, Rp = J["pelvis"], J["Rp"]
    f.add(Torus(pel + Rp @ np.array([0, 0, 0.6]) * s, Rp @ np.array([0, 0, 1.0]), 1.75 * s * 1.4, rf(0.28)), k=0.08)
    f.add(Box(pel + Rp @ np.array([0, -1.7, -0.8]) * s, np.array([0.9, 0.25, 1.2]), 0.15, Rp), k=0.2)
    f.add(Box(pel + Rp @ np.array([0, 1.6, -0.6]) * s, np.array([0.9, 0.25, 1.0]), 0.15, Rp), k=0.2)
    # hands: one on the rim, one raised
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, 0, -1.0]) if sx == 1 else np.array([1.0, 0, 0]),
              s=0.65, spread=14.0, curl=45.0, talon=0.8)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # ---- the wooden tub it squats on (part of the figure field)
    tc = np.array([0.0, -5.2, H])
    TR = 5.4
    from detailed.faerie_dragon import _FlatEllipse
    f.add(_FlatEllipse(tc + np.array([0, 0, (CT - H) / 2 - 0.3]), (1.0, 0, 0), (0, 1.0, 0), (0, 0, 1.0), TR, TR, (CT - H) / 2 + 0.3), k=0.05)  # tub body
    f.sub(_FlatEllipse(tc + np.array([0, 0, CT - H - 0.4]), (1.0, 0, 0), (0, 1.0, 0), (0, 0, 1.0), TR - 0.9, TR - 0.9, 0.9), k=0.05)  # hollow down to the scummy water
    for j in range(20):  # stave grooves
        a = 2 * math.pi * j / 20
        q = tc + np.array([math.cos(a) * TR, math.sin(a) * TR, (CT - H) / 2])
        f.sub(Box(q, np.array([0.08, 0.08, (CT - H) / 2 + 0.2]), 0.0), k=0.01)
    for z in (1.0, CT - H - 1.2):
        f.add(Torus(tc + np.array([0, 0, z]), (0, 0, 1.0), TR + 0.05, 0.3), k=0.03)  # hoops
    sn = Noise3(0.5, seed + 4)
    from detailkit.sdf import Displace
    for _ in range(6):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(1.0, 4.0)
        f.add(Displace(Ellipsoid(tc + np.array([math.cos(a) * r, math.sin(a) * r, CT - H - 1.25]), (1.0, 0.8, 0.18)), lambda X, Y, Z: 0.05 * sn(X, Y, Z), 0.06), k=0.1)  # scum
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.3, 2.3))[2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- bucket and ladle
    gops = []
    bk = np.array([-8.6, 4.0, H])
    gops.append(("add", Cone(bk, bk + np.array([0, 0, 2.2]), 1.4, 1.6), 0.05))
    gops.append(("sub", Cone(bk + np.array([0, 0, 0.6]), bk + np.array([0, 0, 2.6]), 0.55, 0.7), 0.05))
    gops.append(("add", Torus(bk + np.array([0, 0, 1.6]), (0, 0, 1.0), 1.55, 0.22), 0.02))
    ld = np.array([8.0, -7.0, H + 0.4])
    gops.append(("add", Cone(ld, ld + np.array([-3.4, 1.6, 0.2]), 0.28, 0.26), 0.02))  # ladle handle
    gops.append(("add", Cone(ld - np.array([0, 0, 0.3]), ld + np.array([0, 0, 0.5]), 0.9, 0.9), 0.05))  # cup
    gops.append(("sub", Cone(ld, ld + np.array([0, 0, 0.8]), 0.3, 0.3), 0.03))
    ground = field_from_ops(gops, config.vox(0.07), pad=0.6)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top (hair excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/akaname.py",
#  "items": [
#   {"id": "detail:akaname", "name": "Akaname", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/akaname.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["big eyes", "claws", "long tongue", "spiky hair"],
#     "gear": ["bathtub", "bucket", "ladle"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a tub rim, tongue out"],
#     "race": ["akaname"],
#     "role": ["pest"],
#     "weapons": ["claws"]}}
#  ]}
# ///
