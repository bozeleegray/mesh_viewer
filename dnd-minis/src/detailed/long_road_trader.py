"""Long-Road Trader (#1855), Medium NPC, 25 mm base: a human trader on the caravan road, unrolling a map.

He kneels on his right knee, the shin lying back along the ground, and props his left foot forward. The left knee
is raised, and a map lies spread over that thigh, weighted by his left hand on one corner while his right hand holds
the opposite corner. He wears a long foreign coat (a fitted torso, a back tail falling to the ground behind the
kneeling leg, a sash-belt), a conical felt hat with a turned-up brim, a long forked beard and a moustache.

Gear: the map (a flat sheet with road grooves, resin only), a leather purse on the belt at his right hip, and a small
perfume bottle hung at his left hip on a cord.

Base: packed earth with a carpet edge (a striped rug corner), a porcelain jar standing in straw, and a lute lying on
the ground.

Starting point: merchant.py (human kit). The SRD has no Long-Road Trader, so the base carries the Commoner stand-in
(HP 4, SRD 5.1 Commoner).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. Heights are above the base top, which is at H.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, rot_matrix
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.canine import _n
from detailed.folk import Torus, cloth_noise
from detailed.human import arm_ops, boot_ops, fist_ops, leg_ops, solve_pose, torso_ops

META = {"name": "Long-Road Trader", "diam": 25.0, "size": "M", "height": 26.0, "color": (150, 122, 86)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "trader", "armor": "none",
        "gear": ["map", "purse", "perfume bottle", "lute", "porcelain jar", "carpet"],
        "features": ["conical felt hat", "long beard", "moustache", "foreign coat", "sash"],
        "pose": "one knee down, map spread over the other"}
INFO = {}
S = 1.12  # human proportions, scaled to the Medium base


def pose(H):
    s = S
    p = {"scale": s, "head_scale": 1.0, "pelvis": (0.0, 0.0, H + 9.9), "pelvis_rot": (0, 0, 0),
         "chest_rot": (-8, 0, 0), "head_rot": (-16, 0, 0),
         # right knee down under the hip, shin lying back along the ground; left foot planted forward
         "ankle": {-1: (-1.85 * s, 7.5, H + 0.8), 1: (2.2 * s, -6.4, H + 0.9)},
         "toe": {-1: (-0.2, 1.0, 0.0), 1: (0.1, -1.0, 0.0)},
         "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.25)},
         # right hand on the far corner of the map, left hand flat on the near corner
         "hand": {-1: (-0.2, -2.6, H + 11.4), 1: (4.6, -6.6, H + 11.4)},
         "elbow_pole": {-1: (-1.0, 0.4, -0.6), 1: (1.0, 0.2, -0.6)}}
    return p


def _map_frame():
    """Map centre and rotation: flat on the raised thigh, turned a little."""
    return np.array([2.6, -4.9, 13.8]), rot_matrix(0, 0, -8)


def base_props(f, H, seed):
    """Carpet corner, a porcelain jar in straw and a lute, on the packed earth."""
    up = np.array([0, 0, 1.0])
    # carpet corner: a thin striped rug lying on the earth at the front left
    cc = np.array([-6.4, -4.2, H + 0.34])
    R = rot_matrix(0, 0, 32)
    f.add(Box(cc, (2.6, 1.5, 0.34), 0.1, R), k=0.05)
    if not config.FDM:
        for dy in (-0.7, 0.0, 0.7):  # stripes
            f.sub(Box(cc + R @ np.array([0, dy, 0.2]), (2.5, 0.07, 0.08), 0.02, R), k=0.02)
    # porcelain jar standing in straw, back right
    jc = np.array([6.8, 4.4, H])
    rng = np.random.default_rng(seed + 3)
    for i in range(8):  # straw: short stalks leaning out of the bed
        a = 2 * math.pi * i / 8 + rng.uniform(-0.2, 0.2)
        r0 = 1.5 + rng.uniform(0, 0.4)
        b = jc + np.array([r0 * math.cos(a), r0 * math.sin(a), 0.2])
        t = b + np.array([0.8 * math.cos(a), 0.8 * math.sin(a), 1.2 + rng.uniform(0, 0.5)])
        f.add(Cone(b, t, config.r_feature(0.22), config.r_feature(0.2)), k=0.05)
    f.add(Ellipsoid(jc + up * 1.5, np.array([1.15, 1.15, 1.3]), np.eye(3)), k=0.2)  # body
    f.add(Cone(jc + up * 2.6, jc + up * 3.0, 0.62, 0.55), k=0.1)  # neck
    f.add(Torus(jc + up * 3.05, up, 0.6, config.r_feature(0.14)), k=0.05)  # rim
    # lute lying on the earth, its neck pointing back toward the right
    lc = np.array([6.4, -2.0, H + 0.7])
    f.add(Ellipsoid(lc, np.array([1.9, 1.7, 0.7]), rot_matrix(0, 0, 20)), k=0.15)  # body
    f.add(Cone(lc + np.array([1.4, 1.2, 0.0]), lc + np.array([3.0, 2.8, 0.1]), config.r_feature(0.45), config.r_feature(0.38)), k=0.1)
    f.add(Box(lc + np.array([3.6, 3.3, 0.1]), (0.55, 0.6, 0.45), 0.12, rot_matrix(0, 0, 20)), k=0.05)  # pegbox
    if not config.FDM:
        f.sub(Ellipsoid(lc + np.array([-0.2, 0.1, 0.72]), np.array([0.6, 0.6, 0.2]), np.eye(3)), k=0.02)  # sound hole


def build(seed=1855):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.112)
    s = S
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    p = pose(H)
    J = solve_pose(p)
    hs = J["hs"]
    Rc, Rp, Rh = J["Rc"], J["Rp"], J["Rh"]
    pel = J["pelvis"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)
    ops, det = [], []

    # ---- torso and long coat
    ops += torso_ops(J, belly=0.5, chest_mul=1.05)
    ops.append(("add", Ellipsoid(Pc((0, 0.2, 0.9)), np.array([3.45, 2.5, 3.2]) * s, Rc), 0.8))  # coat body over the shirt
    ops.append(("add", Ellipsoid(Pp((0, 0.4, -0.2)), np.array([3.55, 3.0, 2.3]) * s, Rp), 0.9))  # coat hips
    # back tail of the coat, falling over the shin to the ground behind the kneeling leg
    tail_top, tail_end = Pp((0, 1.4, -0.9)), np.array([-0.9, 5.6, H + 0.55])
    ops.append(("add", Cone(tail_top, tail_end, 2.6 * s, 2.1 * s), 0.7))
    # sash-belt round the waist, with the purse on the right hip and the perfume bottle on the left
    ops.append(("add", Torus(Pp((0, 0, 1.4)), Rp @ np.array([0, 0, 1.0]), 3.05 * s, rf(0.36 * s)), 0.2))
    ops.append(("add", Ellipsoid(Pp((-2.9, -0.9, -0.9)), np.array([0.95, 0.85, 1.0]) * s, Rp), 0.25))  # purse
    ops.append(("add", Cone(Pp((-2.9, -0.9, 0.0)), Pp((-2.9, -0.9, -0.1)), rf(0.1 * s), rf(0.1 * s)), 0.05))  # cord
    ops.append(("add", Ellipsoid(Pp((2.9, -1.0, -1.0)), np.array([0.55, 0.55, 0.95]) * s, Rp), 0.2))  # perfume bottle
    ops.append(("add", Sphere(Pp((2.9, -1.0, -0.02)), rf(0.25 * s)), 0.1))  # stopper

    # ---- arms: coat sleeves; hands gripping the map corners
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.28)
        ops.append(("add", Ellipsoid(J[("sh", sx)] + Rc @ np.array([sx * 0.25, 0, -0.1]) * s,
                                     np.array([1.6, 1.5, 1.7]) * s, Rc), 0.4))  # coat shoulder
        ops += leg_ops(J, sx, trouser=1.12)
        b, d = boot_ops(J, sx, cuff=True, top=0.42, ground=H)
        ops += b
        det += d
    for sx, c, ax, bk in ((-1, J[("hand", -1)], (0.0, 0.5, -1.0), (0.9, 0.2, 0.0)),
                          (1, J[("hand", 1)], (0.0, 0.0, -1.0), (0.0, -1.0, 0.0))):
        fb, fd = fist_ops(c, ax, bk, s=s * 1.2, rh=0.3)
        ops += fb
        det += fd

    # ---- head: weathered face, felt hat, long forked beard
    hb, hd, _P = natural_head_ops(J, ears=True, hair=None, jaw=1.05, age=0.35)
    ops += hb
    det += hd
    # conical felt hat with a turned-up brim
    ops.append(("add", Cone(P((0, 0.2, 1.3)), P((0, 0.5, 4.0)), 2.0 * hs, 1.25 * hs), 0.3))
    ops.append(("add", Torus(P((0, 0.2, 1.45)), Rh @ np.array([0, 0, 1.0]), 2.3 * hs, rf(0.36 * hs)), 0.25))  # brim
    ops.append(("add", Ellipsoid(P((0, -1.4, -2.6)), np.array([1.0, 0.6, 1.5]) * hs, Rh), 0.3))  # beard mass
    for x in (-0.8, -0.4, 0.0, 0.4, 0.8):  # forked locks of the beard
        ops.append(("add", Cone(P((x, -1.6, -2.2)), P((x * 1.15, -1.8, -4.9 + 0.3 * abs(x))), 0.36 * hs, rf(0.2 * hs)), 0.12))
    ops.append(("add", Ellipsoid(P((0, -1.9, -0.95)), np.array([0.8, 0.22, 0.28]) * hs, Rh), 0.15))  # moustache

    # ---- the map: spread flat over the raised thigh, weighted by the hands at its corners
    mc, mR = _map_frame()
    mt = config.fdm_pick(0.34, 0.5)
    ops.append(("add", Box(mc, (2.6, 2.7, mt), 0.1, mR), 0.12))
    for dy in (-1.4, 0.2, 1.6):  # road grooves (resin only)
        det.append(("sub", Box(mc + mR @ np.array([0, dy, mt]), (2.2, 0.06, 0.08), 0.02, mR), 0.02))

    allops = ops + det
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], J["crown"][2] + 4.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.0)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    cloth_noise(f, J, seed, amp=0.03, cell=1.0,
                keep_clear=[(J["head"], 2.9 * hs)] + [(J[("ankle", sx)], 2.0) for sx in (-1, 1)])
    base_props(f, H, seed)
    f.fill_voids()
    hat_top = P((0, 0.5, 4.0))[2]
    INFO["crown"] = float(hat_top - H)
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + f.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/long_road_trader.py",
#  "items": [
#   {"id": "detail:long_road_trader", "name": "Long-Road Trader", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/long_road_trader.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["conical felt hat", "foreign coat", "long beard", "moustache", "sash"],
#     "gear": ["carpet", "lute", "map", "perfume bottle", "porcelain jar", "purse"],
#     "pose": ["one knee down, map spread over the other"],
#     "race": ["human"],
#     "role": ["trader"]}}
#  ]}
# ///
