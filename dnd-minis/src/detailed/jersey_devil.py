"""Jersey Devil, Large, 50 mm base: the winged devil of the New Jersey Pine Barrens legend, shrieking
from a pine stump in the night. It has the long head of a horse with curled horns, great bat wings
half spread, clawed arms, goat legs on cloven hooves, and a long forked tail.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), lean and hunched, with
the Krampus's goat legs (digitigrade shanks to cloven hooves) and wiry fur. Wings from the Bone Devil
(`bone_devil._wing`: arm, finger bones and membranes, untorn). Head: a horse's long skull and muzzle,
flared nostrils, the jaw open in a shriek with blunt teeth and fangs, glowing eyes, pricked ears and
a pair of ram-curled horns. Hands: long, hooked claws (`ghoul._hand`). Tail: long and whip-thin,
ending in a forked tip.

Base (earth): a broken pine stump it crouches on, with fallen pine cones and needles, a fern, and a
dropped, dented lantern.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops
from detailed.bone_devil import _wing
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Jersey Devil", "diam": 50.0, "size": "L", "height": 30.0, "color": (78, 66, 58)}
TAGS = {"category": "monster", "race": "jersey devil", "creature_type": "fiend", "role": "skulker",
        "weapons": ["claws", "hooves", "bite"], "gear": ["lantern"], "armor": "none",
        "features": ["horse head", "bat wings", "horns", "goat legs", "forked tail", "hooves"],
        "pose": "crouched on a stump, wings spread, shrieking"}
HEAD_TOP = None


def build(seed=1735):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.1)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    ST = H + 4.0  # top of the stump
    Z = lambda z: ST + z  # noqa: E731
    pose = {"scale": 1.0, "pelvis": (0.0, 1.6, Z(11.0)), "pelvis_rot": (16, 0, 0), "chest_rot": (22, 0, 0),
            "head_rot": (-40, 0, 0), "span_mul": 1.0, "head_scale": 1.0, "arm_mul": 1.1, "leg_mul": 1.0,
            "ankle": {-1: (-2.4, 2.8, Z(3.2)), 1: (2.4, 0.6, Z(3.2))},
            "toe": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-6.0, -6.4, Z(17.4)), 1: (6.0, -6.0, Z(15.6))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.3), 1: (1.0, 0.4, -0.4)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.4, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.9, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.05)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        hoof = np.array([an[0], an[1], Z(0.55)]) + tf * 1.3
        ops.append(("add", Cone(an, hoof, 0.58, 0.5), 0.2))
        for sg in (-1, 1):
            side = np.cross(tf, (0, 0, 1.0)) * sg * 0.32
            ops.append(("add", Cone(hoof + side, hoof + side + tf * 0.85 - np.array([0, 0, 0.15]), 0.42, 0.3), 0.08))
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    t_mem = config.fdm_pick(0.85, 1.1)
    for sx in (-1, 1):
        w, _ = _wing(sx, Pc((sx * 2.2, 1.8, 1.8)), rng, t_mem, torn=False)
        ops += w
    # tail: long and whip-thin, curling behind and down the stump, forked tip
    pel = J["pelvis"]
    tail = [pel + np.array([0, 2.0, -0.6]), pel + np.array([0.6, 5.0, -2.6]), pel + np.array([2.6, 8.0, -6.0]),
            np.array([5.0, 9.6, ST - 1.0]), np.array([8.0, 8.0, H + 0.8]), np.array([10.6, 5.4, H + 0.6])]
    ops.append(("add", Tube(tail, [0.85, 0.7, 0.55, 0.48, 0.42, 0.4]), 0.3))
    tip, td = tail[-1], _n(tail[-1] - tail[-2])
    sd = _n(np.cross(td, (0, 0, 1.0)))
    for sg in (-1, 1):
        ops.append(("add", Cone(tip, tip + td * 1.6 + sd * sg * 0.9 + np.array([0, 0, 0.4]), 0.45, rf(0.26)), 0.1))  # fork
    # horse head
    hc, Rh = J["head"], J["Rh"]
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float), Rh)  # noqa: E731
    ops += [("add", E((0, 0.2, 0.3), (1.5, 1.8, 1.5)), 0.6),  # cranium
            ("add", Cone(P((0, -1.0, -0.2)), P((0, -4.2, -1.2)), 1.2, 0.85), 0.6),  # long muzzle
            ("add", E((0, -4.0, -1.0), (0.95, 0.8, 0.8)), 0.3)]  # nose
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.9, -0.9, -0.4), (0.5, 1.2, 0.7)), 0.4))  # cheeks
    piv = P((0, -0.6, -1.0))
    jaw_d = Rh @ np.array([0, -1.0, -0.9])
    ops.append(("add", Cone(piv, piv + _n(jaw_d) * 3.4, 0.7, 0.5), 0.3))  # dropped lower jaw
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, ST + 34.0), h)
    f.apply_ops(ops)
    fur = crust_fn(seed, amp=0.12, crack=0.0, cell=0.6)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + fur(Xb, Yb, Zb)).astype(np.float32)
    f.sub(Ellipsoid(P((0, -3.0, -1.55)), (0.55, 1.4, 0.35), Rh), k=0.1)  # open mouth
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.45, -4.75, -0.75)), 0.3), k=0.08)  # flared nostrils
        f.add(Sphere(P((sx * 1.05, -1.0, 0.45)), rf(0.42)), k=0.05)  # glowing eyes
        f.add(E((sx * 1.05, -1.1, 0.75), (0.5, 0.35, 0.18)), k=0.1)  # brow
        f.add(Cone(P((sx * 0.55, -4.0, -1.4)), P((sx * 0.55, -4.0, -2.1)), rf(0.24), rf(0.14)), k=0.03)  # fangs
        f.add(Cone(P((sx * 0.9, 0.6, 1.2)), P((sx * 1.4, 1.0, 2.8)), 0.45, rf(0.22)), k=0.1)  # pricked ears
        h0 = P((sx * 0.7, -0.2, 1.4))
        f.add(Tube([h0, h0 + Rh @ np.array([sx * 1.2, 1.0, 1.0]), h0 + Rh @ np.array([sx * 2.4, 1.6, -0.4]),
                    h0 + Rh @ np.array([sx * 2.6, 0.4, -1.4]), h0 + Rh @ np.array([sx * 2.2, -0.6, -1.0])],
                   [0.55, 0.5, 0.42, 0.34, rf(0.24)]), k=0.15)  # ram-curled horns
    for j in range(6):  # bristly mane down the neck
        q = P((0, 1.6 + 0.6 * j, 0.8 - 0.6 * j))
        f.add(Cone(q, q + Rh @ np.array([0, 1.0, 0.8]), 0.4, rf(0.24)), k=0.1)
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, -0.5, -1.0]), s=1.0, spread=24.0,
              curl=34.0, talon=1.2)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # ---- the pine stump, part of the figure so the hooves fuse to it
    sn = crust_fn(seed + 2, amp=0.2, crack=0.08, cell=1.0)
    from detailkit.sdf import Displace
    sc = np.array([0.0, 1.6, H])
    from detailed.faerie_dragon import _FlatEllipse
    stump = _FlatEllipse(np.array([sc[0], sc[1], (H - 0.5 + ST) / 2 + 0.25]), (1.0, 0, 0), (0, 1.0, 0), (0, 0, 1.0), 4.4, 4.4, (ST - H + 0.5) / 2 + 0.25)
    f.add(Displace(stump, sn, 0.3), k=0.4)
    for j in range(5):
        a = 2 * math.pi * j / 5 + 0.3
        f.add(Cone(sc + np.array([math.cos(a) * 3.4, math.sin(a) * 3.4, 1.4]), sc + np.array([math.cos(a) * 6.6, math.sin(a) * 6.6, 0.0]),
                   1.0, 0.5), k=0.4)  # roots
    for sx in (-1, 1):  # hooves planted into the cut top
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        hf = np.array([an[0], an[1], Z(0.55)]) + tf * 1.3
        f.add(Ellipsoid(np.array([hf[0], hf[1], ST + 0.4]), (0.9, 1.2, 0.6)), k=0.2)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    for t in range(9):  # growth rings on the cut top (clear of the hooves)
        if 1.9 < 0.5 + 0.45 * t < 3.3:
            continue
        f.sub(Torus(np.array([sc[0], sc[1], ST + 0.52]), (0, 0, 1.0), 0.5 + 0.45 * t, rf(0.12)), k=0.02)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- ground: pine cones, needles, a fern, a dented lantern
    gops = []
    for (x, y) in ((-9.0, -6.0), (-12.0, 4.0), (8.0, -10.0), (13.0, 9.0), (-4.0, 13.0)):
        c = np.array([x, y, H + 0.6])
        gops.append(("add", Ellipsoid(c, (1.4, 0.75, 0.75)), 0.1))  # pine cone
        for t in np.linspace(-1.0, 1.0, 5):
            gops.append(("add", Torus(c + np.array([t, 0, 0]), (1.0, 0, 0), 0.65 * math.sqrt(1 - t * t * 0.8), rf(0.16)), 0.02))
    for _ in range(26):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(8, 21)
        p = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.15])
        d = np.array([math.cos(a * 3.0), math.sin(a * 3.0), 0])
        gops.append(("add", Cone(p - d * 1.0, p + d * 1.0, rf(0.2), rf(0.18)), 0.02))  # needles
    fc = np.array([-14.0, -2.0, H])
    for j in range(5):  # fern fronds
        a = 2 * math.pi * j / 5
        d = np.array([math.cos(a), math.sin(a), 0])
        pts = [fc, fc + d * 2.0 + np.array([0, 0, 2.4]), fc + d * 4.0 + np.array([0, 0, 2.0])]
        gops.append(("add", Tube(pts, [rf(0.3)] * 3), 0.05))
        for t in np.linspace(0.25, 0.9, 5):
            q = pts[0] + (pts[2] - pts[0]) * t + np.array([0, 0, 2.2 * math.sin(t * math.pi) * 0.9])
            sd2 = np.cross(d, (0, 0, 1.0))
            gops.append(("add", Ellipsoid(q, (0.55, 0.55, 0.22)), 0.03))
            for sg in (-1, 1):
                gops.append(("add", Cone(q, q + sd2 * sg * 0.9 * (1.1 - t), rf(0.24), rf(0.18)), 0.03))
    lc = np.array([10.0, -3.0, H + 1.2])
    gops.append(("add", Box(lc, np.array([1.0, 1.0, 1.2]), 0.2), 0.0))  # lantern body lying
    gops.append(("add", Cone(lc + np.array([0, 0, 1.2]), lc + np.array([0, 0, 2.0]), 0.9, 0.4), 0.1))  # cap
    gops.append(("add", Torus(lc + np.array([0, 0, 2.5]), (1.0, 0, 0), 0.5, rf(0.18)), 0.03))  # ring
    gops.append(("sub", Box(lc + np.array([0, -1.0, 0]), np.array([0.6, 0.2, 0.7]), 0.1), 0.03))  # window
    gf = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg2 = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg2, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jersey_devil.py",
#  "items": [
#   {"id": "detail:jersey_devil", "name": "Jersey Devil", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/jersey_devil.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["forest"],
#     "features": ["bat wings", "forked tail", "goat legs", "hooves", "horns", "horse head"],
#     "gear": ["lantern"],
#     "origin": ["american"],
#     "pose": ["crouched on a stump, wings spread, shrieking"],
#     "race": ["jersey devil"],
#     "role": ["skulker"],
#     "weapons": ["bite", "claws", "hooves"]}}
#  ]}
# ///
