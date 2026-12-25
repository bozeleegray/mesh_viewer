"""Gremlin, Small, 25 mm base: the mischievous machine-wrecking imp of early aviators' folklore, squatting
gleefully on a dismantled engine cylinder with a stolen spanner in one claw and a fistful of loose bolts
in the other. It has huge bat-like ears, goggles pushed up on its brow, a wide grin of needle teeth and
a long thin tail.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), small, pot-bellied and
spindly-limbed, in a squat. Bare skin with a pebbly texture (`magma_mephit.crust_fn`).
- Head: oversized, with a bald dome, enormous ribbed bat ears flaring out, big round eyes, a long
  pointed nose, a wide grin with needle teeth, and riveted flying goggles (twin lens rings on a
  strap) pushed up on the brow.
- Hands: long clawed fingers (`ghoul._hand`), one gripping an open-ended spanner, the other cupping
  bolts.
- Feet: long, clawed, gripping the cylinder's cooling fins.
- Tail: long and whip-thin, ending in an arrowhead tuft.

Base (flagstone): a toppled radial-engine cylinder with cooling fins and a broken connecting rod,
scattered nuts and bolts, and a bent propeller blade.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Gremlin", "diam": 25.0, "size": "S", "height": 12.0, "color": (106, 128, 90)}
TAGS = {"category": "monster", "race": "gremlin", "creature_type": "fey", "role": "saboteur",
        "weapons": ["spanner", "claws"], "gear": ["goggles", "spanner", "bolts"], "armor": "none",
        "features": ["bat ears", "goggles", "grin", "needle teeth", "tail", "claws"],
        "pose": "squatting on an engine cylinder"}
HEAD_TOP = None


def build(seed=1942):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    CT = H + 3.4  # top of the cylinder it squats on
    Z = lambda z: CT + z  # noqa: E731
    pose = {"scale": 0.6, "pelvis": (0.0, 1.6, Z(4.2)), "pelvis_rot": (10, 0, 0), "chest_rot": (14, 0, 0),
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
    # tail
    pel = J["pelvis"]
    tail = [pel + np.array([0, 1.4, -0.4]), pel + np.array([1.0, 3.4, -1.6]), np.array([3.4, 5.4, CT - 0.2]),
            np.array([6.0, 5.0, H + 0.6]), np.array([7.6, 2.6, H + 0.5])]
    ops.append(("add", Tube(tail, [0.5, 0.45, 0.42, 0.4, 0.38]), 0.2))
    td = _n(tail[-1] - tail[-2])
    sd = np.cross(td, (0, 0, 1.0))
    ops.append(("add", Cone(tail[-1], tail[-1] + td * 1.0, 0.55, rf(0.24)), 0.05))  # arrowhead
    for sg in (-1, 1):
        ops.append(("add", Cone(tail[-1] + td * 0.2, tail[-1] - td * 0.3 + sd * sg * 0.6, 0.35, rf(0.22)), 0.04))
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
        # enormous ribbed bat ears flaring out
        e0 = P((sx * 1.7, 0.3, 0.6))
        tip = P((sx * 5.0, 0.9, 2.4))
        mid = (e0 + tip) / 2
        f.add(Ellipsoid(mid, (np.linalg.norm(tip - e0) / 2, 0.38, 1.3 * hs * 0.85),
                        np.stack([_n(tip - e0), _n(np.cross((0, 0, 1.0), tip - e0)), np.cross(_n(tip - e0), _n(np.cross((0, 0, 1.0), tip - e0)))], 1)), k=0.2)
        for t in (0.3, 0.6):
            q = e0 + (tip - e0) * t
            f.add(Cone(q - np.array([0, 0, 0.6]), q + np.array([0, 0, 0.6]), rf(0.22), rf(0.2)), k=0.02)  # ear ribs
    f.sub(Ellipsoid(P((0, -2.1, -1.2)), np.array([1.5, 0.5, 0.35]) * hs * 0.85, Rh), k=0.05)  # wide grin
    for j in range(9):
        x = -1.2 + 0.3 * j
        q = P((x, -2.3 + abs(x) * 0.35, -1.05))
        f.add(Cone(q, q - Rh @ np.array([0, 0, 0.3]), rf(0.16), rf(0.12)), k=0.01)  # needle teeth
    # goggles pushed up on the brow
    up_h = Rh @ np.array([0, 0, 1.0])
    for sx in (-1, 1):
        gc = P((sx * 0.85, -1.6, 1.4))
        nrm = _n(Rh @ np.array([0, -1.0, 0.6]))
        f.add(Torus(gc, nrm, 0.55, rf(0.24)), k=0.03)
        f.add(Cone(gc - nrm * 0.1, gc + nrm * 0.25, 0.5, 0.5), k=0.02)  # lens
    f.add(Torus(P((0, 0.2, 1.2)), _n(Rh @ np.array([0, 0.5, 1.0])), 1.95 * hs * 0.85, rf(0.2)), k=0.03)  # strap
    # hands: spanner and bolts
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, 0, -1.0]) if sx == 1 else np.array([1.0, 0, 0]),
              s=0.65, spread=14.0, curl=45.0, talon=0.8)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    hr = J[("hand", -1)]
    sa, sb = hr - np.array([0, 0, 1.6]), hr + np.array([0.2, -0.2, 2.6])
    f.add(Box((sa + sb) / 2, np.array([0.36, 0.32, np.linalg.norm(sb - sa) / 2]), 0.1,
              np.stack([np.array([1.0, 0, 0]), np.cross(_n(sb - sa), (1.0, 0, 0)), _n(sb - sa)], 1)), k=0.05)  # spanner shank
    jc = sb + _n(sb - sa) * 0.5
    f.add(Torus(jc, (0, 1.0, 0), 0.62, rf(0.32)), k=0.04)  # open jaw
    f.sub(Box(jc + np.array([0, 0, 0.6]), np.array([0.32, 0.6, 0.45]), 0.03), k=0.02)
    hl = J[("hand", 1)]
    for j in range(3):  # bolts
        q = hl + np.array([0.2 * j - 0.2, -0.3, 0.4 + 0.1 * j])
        f.add(Cone(q, q + np.array([0, 0, 0.6]), rf(0.2), rf(0.2)), k=0.02)
        f.add(Cone(q + np.array([0, 0, 0.6]), q + np.array([0, 0, 0.8]), 0.32, 0.32), k=0.02)
    # ---- engine cylinder, part of the figure field (feet grip the fins)
    cc = np.array([0.0, 0.8, H + 1.7])
    ax = np.array([1.0, 0, 0])
    f.add(Cone(cc - ax * 3.2, cc + ax * 3.2, 1.7, 1.7), k=0.05)
    for x in np.linspace(-2.5, 2.5, 6):
        f.add(Torus(cc + ax * x, ax, 1.95, 0.4), k=0.02)  # cooling fins
    f.add(Cone(cc + ax * 3.2, cc + ax * 4.0, 1.2, 1.2), k=0.05)  # head
    f.add(Box(cc + ax * 5.6 + np.array([0, -1.0, -1.0]), np.array([1.6, 0.35, 0.25]), 0.1, rot_matrix(0, 0, -30)), k=0.05)  # broken rod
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
    # ---- nuts, bolts, a bent propeller blade
    gops = []
    for _ in range(9):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(5.5, 10.0)
        p = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.2])
        gops.append(("add", Torus(p, (0, 0, 1.0), 0.38, rf(0.22)), 0.02))  # nut
    pb = np.array([-7.0, -4.0, H + 0.35])
    M = rot_matrix(0, 6, 60)
    gops.append(("add", Ellipsoid(pb, (4.2, 0.9, 0.5), M), 0.0))  # propeller blade
    gops.append(("add", Cone(pb + M @ np.array([-4.0, 0, 0]), pb + M @ np.array([-4.6, 0, 0.2]), 0.8, 0.8), 0.1))  # hub stub
    ground = field_from_ops(gops, config.vox(0.07), pad=0.6)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gremlin.py",
#  "items": [
#   {"id": "detail:gremlin", "name": "Gremlin", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/gremlin.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["laboratory"],
#     "features": ["bat ears", "claws", "goggles", "grin", "needle teeth", "tail"],
#     "gear": ["bolts", "goggles", "spanner"],
#     "origin": ["britannic"],
#     "pose": ["squatting on an engine cylinder"],
#     "race": ["gremlin"],
#     "role": ["saboteur"],
#     "weapons": ["claws", "spanner"]}}
#  ]}
# ///
