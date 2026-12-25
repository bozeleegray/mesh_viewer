"""Hezrou, Large, 50 mm base: a squat, toad-like demon of the Abyss wading out of a fetid bog, hunched
forward on bowed legs, its great clawed hands spread wide, its huge wide-mouthed frog head thrust out
with the jaws gaping on rows of teeth, a stench of slime dripping off it.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) scaled to Large: a fat, sagging
belly with a roll of skin, a hunched, humped back with a ridge of bony plates flanked by irregular spines, thick
bowed legs with webbed, clawed toes, and long arms with big clawed hands (`ghoul._hand`, scaled up) webbed between
the fingers. Head: a broad, flat-topped toad head with no neck, bulging eyes with slit pupils under overhanging
brows, a mouth splitting it ear to ear on irregular fangs with slime strands between the jaws, a fat tongue,
nostril slits, and a pouch of skin under the jaw. Hide: slick and lumpy, warts of varied size and pustules, slime
drips hanging from the jaw and the belly.

Base (earth): a bog with a raised scum puddle (muck, bubbles, scum), reeds and a half-sunk skull.

Engraved HP 136 (SRD 5.1 Hezrou).

Conventions: millimetres, Z up, the hezrou faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.mummy import Band
from detailed.folk import Torus
from detailed.canine import FlatCone
from detailed.canine import _n, _tip
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, skull_ops

META = {"name": "Hezrou", "diam": 50.0, "size": "L", "height": 50.0, "color": (96, 110, 70)}
TAGS = {"category": "monster", "race": "hezrou", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["toad head", "spines", "warts", "slime", "webbed claws", "gaping jaws"], "pose": "hunched, claws spread"}
HEAD_TOP = None


def build(seed=1366):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.7, "pelvis": (0.0, 2.6, Z(17.0)), "pelvis_rot": (16, 0, 0), "chest_rot": (30, 0, -6),
            "head_rot": (-30, 0, 4), "span_mul": 1.15, "leg_mul": 0.85, "arm_mul": 1.2, "torso_mul": 0.95,
            "ankle": {-1: (-7.0, 4.6, Z(2.6)), 1: (7.0, 0.6, Z(2.6))},
            "toe": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "knee_pole": {-1: (-1.0, -0.8, 0.0), 1: (1.0, -0.8, 0.0)},
            "hand": {-1: (-15.0, -8.0, Z(18.0)), 1: (14.0, -10.0, Z(14.0))},
            "elbow_pole": {-1: (-0.6, 0.6, -0.4), 1: (0.6, 0.6, -0.4)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=1.0, chest_mul=1.2)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops.append(("add", Ellipsoid(Pp((0, -1.4, 1.6)), np.array([3.6, 2.8, 3.0]) * s, J["Rp"]), 1.2))  # sagging belly
    ops.append(("add", Ellipsoid(Pc((0, 1.6, 1.0)), np.array([3.8, 2.2, 2.8]) * s, J["Rc"]), 1.2))  # humped back
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.25)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        ball = np.array([an[0], an[1], Z(0.8)]) + tf * 2.6
        ops += [("add", Cone(an, ball, 1.3, 1.0), 0.6)]
        for a in (-1, 0, 1):
            d = _n(tf + sd * a * 0.5)
            t = ball + d * 2.6 + np.array([0, 0, -0.2])
            ops += [("add", Cone(ball, t, 0.6, 0.45), 0.2),
                    ("add", Cone(t, t + d * 1.0 + np.array([0, 0, -0.5]), 0.42, _tip(0.18)), 0.08)]  # toe claws
        ops.append(("add", Ellipsoid(ball + tf * 1.6, (2.2, 1.6, 0.35)), 0.5))  # webbing
    # ---- the toad head: broad, flat, no neck
    Rh = J["Rh"]
    hc = J["neck"] + Rh @ np.array([0, -2.4, 1.6])
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), r, Rh)  # noqa: E731
    ops += [("add", E((0, 0.4, 0.6), (4.6, 4.2, 2.6)), 1.4),  # broad skull
            ("add", E((0, -1.8, -1.6), (4.2, 3.4, 1.4)), 0.8),  # dropped lower jaw
            ("add", E((0, -0.4, -2.8), (3.0, 2.4, 1.4)), 0.8)]  # throat pouch
    for sx in (-1, 1):
        ops.append(("add", Sphere(P((sx * 2.2, -1.2, 2.6)), 1.25), 0.4))  # eye bulge
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)] + np.array([0, -0.4, 0])), np.array([0, -0.3, -1.0]),
              s=s * 1.25, spread=28.0, curl=28.0, talon=1.0)
    webs = []
    for sx in (-1, 1):  # webbing spanning the fingers' first joints
        wr = J[("wrist", sx)]
        fwd = _n(J[("hand", sx)] - J[("elbow", sx)] + np.array([0, -0.4, 0]))
        pn = _n(np.array([0, -0.3, -1.0]) - fwd * (np.array([0, -0.3, -1.0]) @ fwd))
        sdh = _n(np.cross(pn, fwd))
        webs.append(("add", FlatCone(wr + fwd * 0.8 * s, wr + fwd * 2.6 * s, 0.8 * s, 1.2 * s, config.fdm_pick(0.9, 1.0), side=sdh, rr=0.3), 0.3))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(40.0)), h)
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 0.6)  # a slick, lumpy hide
    Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    n1, n2 = Noise3(1.8, seed + 1), Noise3(0.6, seed + 2)
    f.d[idx] = (f.d[idx] - 0.16 * np.maximum(n1(Pq[:, 0], Pq[:, 1], Pq[:, 2]), 0.0) + 0.04 * n2(Pq[:, 0], Pq[:, 1], Pq[:, 2])).astype(np.float32)
    for op, p, k in hops.ops + webs:
        f.apply(p, op, k)
    # ---- the mouth: ear to ear, gaping on rows of peg teeth, a fat tongue
    f.sub(E((0, -2.6, -0.65), (3.9, 2.7, 0.75)), k=0.25)
    for j in range(13):  # irregular fangs: crooked, of uneven length, big ones at the front corners
        a = math.radians(-72 + 144 * j / 12) + rng.uniform(-0.05, 0.05)
        big = j in (2, 4, 8, 10)
        for row, (z0, dz) in enumerate(((-0.05, -1.0), (-1.3, 0.9))):
            if rng.uniform() < 0.15 and not big:
                continue  # a gap where a tooth is missing
            q = P((3.5 * math.sin(a), -2.6 - 2.3 * math.cos(a) + 0.4, z0))
            ln = (1.7 if big else rng.uniform(0.7, 1.2)) * (1 if row == 0 else 0.9)
            lean = Rh @ np.array([rng.uniform(-0.25, 0.25), rng.uniform(-0.3, 0.1), 0.0])
            f.add(Cone(q, q + Rh @ np.array([0, 0, dz * ln]) + lean, rf(0.55 if big else 0.42), _tip(0.12)), k=0.06)
    for j in range(5):  # strings of slime stretched between the jaws
        x = -2.6 + 1.3 * j + rng.uniform(-0.2, 0.2)
        y = -2.6 - 2.0 * math.cos(math.asin(min(0.99, abs(x) / 3.6))) + 0.6
        q0, q1 = P((x, y, -0.15)), P((x * 0.95, y + 0.1, -1.25))
        mid = (q0 + q1) / 2 + Rh @ np.array([0, -0.25, -0.15])
        f.add(Cone(q0, mid, rf(0.4), rf(0.34)), k=0.1)
        f.add(Cone(mid, q1, rf(0.34), rf(0.4)), k=0.1)
    f.apply_ops(bezier_tube_ops(P((0, -0.8, -1.2)), P((0.4, -3.6, -1.1)), P((0.2, -5.0, -1.9)), 1.1, 0.75, n=8, k=0.4))  # tongue
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 2.2, -1.9, 2.8)), 0.8), k=0.05)  # eyes in the bulges
        f.add(Ellipsoid(P((sx * 2.2, -1.6, 3.4)), (1.0, 0.7, 0.35), Rh), k=0.2)  # heavy lid
        f.add(Ellipsoid(P((sx * 1.8, -2.15, 3.55)), (1.35, 0.6, 0.45), Rh @ rot_matrix(0, -sx * 22, 0)), k=0.3)  # overhanging brow, scowling
        if not config.FDM:
            f.sub(Cone(P((sx * 2.2, -2.68, 2.45)), P((sx * 2.2, -2.68, 3.15)), 0.12), k=0.03)  # slit pupil
        f.sub(Cone(P((sx * 0.6, -3.7, 0.6)), P((sx * 0.9, -3.5, 0.75)), rf(0.16)), k=0.03)  # nostril slits
    # ---- a ridge of bony plates down the spine, flanked by irregular spines
    Rc = J["Rc"]
    for j in range(8):
        q = J["chest"] + Rc @ (np.array([0, 0.8, 3.0 - 0.95 * j]) * s)
        tp = f.surface_point(q, _n(Rc @ np.array([0, 1.0, 0.35])), t_max=10.0)
        if tp is not None:
            d = _n(Rc @ np.array([0, 1.0, 0.6]))
            hgt = (1.5 - 0.1 * j) * rng.uniform(0.8, 1.15)
            f.add(Band(tp + d * hgt * 0.4, Rc @ np.array([1.0, 0, 0]), hgt, 1.3, 0.6, side=d), k=0.3)  # a bony plate
    for sx in (-1, 1):
        for j in range(7):
            q = J["chest"] + Rc @ (np.array([sx * rng.uniform(1.2, 2.2), 0.6, 2.8 - 1.0 * j + rng.uniform(-0.3, 0.3)]) * s)
            tp = f.surface_point(q, _n(Rc @ np.array([sx * 0.5, 1.0, 0.4])), t_max=10.0)
            if tp is not None:
                d = _n(Rc @ np.array([sx * rng.uniform(0.1, 0.7), 1.0, rng.uniform(0.4, 1.2)]))
                f.add(Cone(tp - d * 0.3, tp + d * rng.uniform(1.0, 2.4), rf(rng.uniform(0.55, 0.8)), _tip(0.22)), k=0.15)
    # ---- warts and pustules, slime drips
    origins = [J["chest"], J["pelvis"]] + [J[(a, sx)] * 0.5 + J[(b, sx)] * 0.5 for sx in (-1, 1)
                                           for a, b in (("sh", "elbow"), ("elbow", "wrist"), ("hip", "knee"), ("knee", "ankle"))]
    for n_ in range(110):  # warts of varied size, in clusters, and pustules with pits (resin)
        o = origins[rng.integers(len(origins))]
        d = _n(rng.normal(size=3))
        tp = f.surface_point(o, d, t_max=8.0)
        if tp is None or tp[2] < Z(3.0):
            continue
        if n_ % 6 == 0:
            f.add(Sphere(tp - d * 0.15, rf(0.85)), k=0.25)  # a swollen pustule
            if not config.FDM:
                f.sub(Sphere(tp + d * 0.62, 0.22), k=0.05)
        else:
            r_ = rf(rng.uniform(0.3, 0.6))
            for _c in range(1 + (n_ % 3 == 0) * 2):
                f.add(Sphere(tp - d * 0.12 + rng.normal(size=3) * 0.35 * _c, r_ * (1 - 0.25 * _c)), k=0.12)
    f.add(Ellipsoid(Pp((0, -3.1, 0.35)), np.array([3.0, 1.4, 1.1]) * s, J["Rp"] @ rot_matrix(-20, 0, 0)), k=0.9)  # a sagging roll of belly skin
    if not config.FDM:
        f.sub(Ellipsoid(Pp((0, -3.85, 0.95)), np.array([2.3, 0.22, 0.12]) * s, J["Rp"] @ rot_matrix(-20, 0, 0)), k=0.25)  # the crease over it
    for p0, ln in ((P((-2.0, -4.0, -1.8)), 2.6), (P((1.6, -3.8, -2.1)), 3.4), (Pp((0.8, -3.6, -0.4)), 2.4), (Pp((-1.4, -3.4, -0.2)), 1.8)):
        f.add(Cone(p0, p0 - np.array([0, 0, ln]), rf(0.45), rf(0.32)), k=0.2)
        f.add(Sphere(p0 - np.array([0, 0, ln + 0.1]), rf(0.48)), k=0.1)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=8.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- bog: a scum puddle, reeds, a half-sunk skull
    pc = np.array([-6.0, -14.0, Z(0.0)])  # the bog-scum puddle, raised clear of the earth texture: muck rim, scum, bubbles
    ns = Noise3(1.2, seed + 7)
    gops = [("add", Displace(Ellipsoid(pc + np.array([0, 0, 0.15]), (6.5, 4.5, 0.55)), lambda X, Y, Z_: 0.08 * ns(X, Y, Z_), 0.08), 0.0)]
    for j in range(16):
        a = 2 * math.pi * j / 16 + rng.uniform(-0.1, 0.1)
        q = pc + np.array([6.7 * math.cos(a), 4.7 * math.sin(a), 0.3])
        gops.append(("add", Ellipsoid(q, np.array([1.1, 0.8, 0.5]) * rng.uniform(0.7, 1.3)), 0.4))  # muck banked round it
    for j in range(7):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0.5, 4.0)
        q = pc + np.array([r * math.cos(a) * 1.3, r * math.sin(a) * 0.9, 0.6])
        gops.append(("add", Sphere(q, rng.uniform(0.35, 0.7)), 0.08))  # bubbles
    gops.append(("add", Torus(pc + np.array([1.5, 0.8, 0.68]), (0, 0, 1), 0.7, 0.12), 0.04))  # a burst ring
    for j in range(5):  # floating scum clots
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(1.0, 4.5)
        gops.append(("add", Ellipsoid(pc + np.array([r * math.cos(a) * 1.2, r * math.sin(a) * 0.8, 0.65]), (0.9, 0.6, 0.18)), 0.15))
    for _ in range(14):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 2.0)
        c = np.array([13.0 + r * math.cos(a), 12.0 + r * math.sin(a), Z(-0.2)])
        lean = _n(np.array([rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), 1.0]))
        ln = rng.uniform(4.0, 7.0)
        gops.append(("add", Cone(c, c + lean * ln, rf(0.4), rf(0.28)), 0.05))
        if rng.uniform() < 0.4:
            gops.append(("add", Ellipsoid(c + lean * (ln - 0.6), (0.45, 0.45, 0.9)), 0.1))  # bulrush head
    gops += skull_ops((-13.5, 8.0, Z(0.6)), yaw=50, pitch=-20, scale=1.0)
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hezrou.py",
#  "items": [
#   {"id": "detail:hezrou", "name": "Hezrou", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/hezrou.jpg", "hp": 136, "armor_class": 16, "challenge": 8.0, "stat_block": "Hezrou (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["gaping jaws", "slime", "spines", "toad head", "warts", "webbed claws"],
#     "immunity": ["poison"],
#     "pose": ["hunched, claws spread"],
#     "race": ["hezrou"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
