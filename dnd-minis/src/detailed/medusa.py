"""Medusa, Medium, 25 mm base: the snake-haired cursed one standing among the ruins of her temple,
turned half toward the viewer with her chin lowered and her stare levelled, her left hand raised
palm-out as if to command the onlooker to look, a strung shortbow held low in her right; a mass of
writhing snakes in place of hair rises and coils round her head, some striking outward, fangs bared.
Behind her stands what is left of the last hero who met her eyes: a pair of stone legs on a plinth,
broken off at the waist, and a cracked stone shield at their feet.

Body: a slender feminine torso built here (narrow waist, sloping shoulders, a bust, a slender neck) on
the human kit's skeleton (`human.solve_pose`, `arm_ops`, `head_ops`, `open_hand_ops`, `fist_ops`), with no
legs under the dress, only sandalled feet peeping out at the hem; the bow is the folk kit's shortbow
(`folk.bow_ops`). Dress: a belted chiton hanging to the ankles in pipe folds, a shawl over the shoulders
with a rolled hem (placed on the surface by probing) and ends falling down the front with short fringes,
a quiver of fletched arrows slung on the back with its strap across the chest. Hair: twenty snakes of
varied thickness, each a tapering S-curved tube rooted on the scalp, with a wedge head, eyes and, on the
striking ones, an open mouth with fangs; scale bands ring the larger ones (resin); two more snakes wind
round the throat (`coil_snake`).

Base (flagstone): the cracked temple floor, a fallen column drum, rubble and the broken statue (stone legs
with knees, cracks and a stone tunic hem, broken off on a jagged, chipped break).

Engraved HP 127 (SRD 5.1 Medusa).

Conventions: millimetres, Z up, the medusa faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus, bow_ops
from detailed.human import arm_ops, fist_ops, head_ops, open_hand_ops, solve_pose
from detailed.mummy import Band
from detailed.otyugh import bezier
from detailed.membrane import membrane_ops, polyline

META = {"name": "Medusa", "diam": 25.0, "size": "M", "height": 31.0, "color": (126, 132, 112)}
TAGS = {"category": "monster", "race": "medusa", "creature_type": "monstrosity", "role": "spellcaster",
        "weapons": ["shortbow", "petrifying gaze", "snake bites"], "gear": ["chiton", "shawl", "petrified statue"],
        "armor": "none", "features": ["snake hair", "petrifying gaze", "fangs", "raised hand"],
        "pose": "standing, hand raised, bow held low"}
HEAD_TOP = None


def snake_ops(f, root, d0, length, r0, rng, strike=False):
    """One snake of the hair: an S-curved tapering tube from the scalp, a wedge head, eyes, fangs if striking."""
    rf = config.r_feature
    d0 = _n(d0)
    u, v, _w = frame(d0)
    a = rng.uniform(0, 2 * math.pi)
    side = math.cos(a) * u + math.sin(a) * v
    p1 = root + d0 * length * 0.35 + side * length * 0.25
    p2 = root + d0 * length * 0.7 - side * length * 0.2
    end = root + _n(d0 + side * 0.3) * length
    C = [bezier([root, p1, p2, end], t) for t in np.linspace(0, 1, 14)]
    rs = [max(rf(0.24), config.fdm_pick(0.0, 0.56), r0 * (1 - 0.45 * t)) for t in np.linspace(0, 1, 14)]
    for i in range(13):
        f.add(Cone(C[i], C[i + 1], rs[i], rs[i + 1]), k=0.1 if i == 0 else 0.05)
    if not config.FDM and r0 > 0.38:  # scale bands ringing the bigger snakes
        for i in range(2, 12, 2):
            f.sub(Torus(C[i], _n(C[i + 1] - C[i - 1]), rs[i] + 0.06, 0.09), k=0.02)
    hd = _n(C[-1] - C[-3])
    hu, hv, _w2 = frame(hd)
    M = np.stack([hu, hv, hd], 1)
    hc = C[-1] + hd * 0.35
    f.add(Ellipsoid(hc, (rs[-1] * 1.5, rs[-1] * 1.0, rs[-1] * 2.0), M), k=0.08)  # wedge head
    for e in (-1, 1):
        f.add(Sphere(hc + hu * e * rs[-1] * 1.1 + hd * rs[-1] * 0.5 + hv * rs[-1] * 0.4, rf(0.14)), k=0.02)  # eyes
    if strike:  # gaping mouth with two fangs
        f.sub(Ellipsoid(hc + hd * rs[-1] * 1.6, (rs[-1] * 1.0, rs[-1] * 0.5, rs[-1] * 0.9), M), k=0.03)
        for e in (-1, 1):
            q = hc + hd * rs[-1] * 1.5 + hu * e * rs[-1] * 0.6 + hv * rs[-1] * 0.4
            f.add(Cone(q, q - hv * rs[-1] * 0.9 + hd * 0.1, rf(0.14), _tip(0.07)), k=0.02)


def coil_snake(f, neck, axis, r_neck, phi0, turn, rng, sgn=1):
    """A snake wound round the neck: a helix from the nape round to the throat, its head lifting off forward."""
    rf = config.r_feature
    a = _n(axis)
    u, v, _w = frame(a)
    pts = []
    for t in np.linspace(0, 1, 18):
        ph = phi0 + sgn * turn * t
        pts.append(neck + (u * math.cos(ph) + v * math.sin(ph)) * (r_neck + 0.35) + a * (0.5 - 1.1 * t))
    r0 = max(rf(0.42), config.fdm_pick(0.0, 0.62))
    for i in range(len(pts) - 1):
        f.add(Cone(pts[i], pts[i + 1], r0 * (1 - 0.25 * i / 17), r0 * (1 - 0.25 * (i + 1) / 17)), k=0.06)
    hd = _n(pts[-1] - pts[-3] + a * 0.4)
    hu, hv, _w2 = frame(hd)
    hc = pts[-1] + hd * 0.4
    f.add(Ellipsoid(hc, (r0 * 1.3, r0 * 0.9, r0 * 1.7), np.stack([hu, hv, hd], 1)), k=0.06)
    for e in (-1, 1):
        f.add(Sphere(hc + hu * e * r0 * 0.9 + hd * r0 * 0.4 + hv * r0 * 0.3, rf(0.14)), k=0.02)


def build(seed=1270):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.106))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rr = lambda r: max(rf(r), config.fdm_pick(0.0, 0.56))  # noqa: E731  FDM: clear of the 1 mm wall
    pose = {"scale": 0.95, "pelvis": (0.0, 0.4, Z(15.4)), "pelvis_rot": (0, 0, 10), "chest_rot": (2, 0, -16),
            "head_rot": (10, 0, -8), "span_mul": 0.78, "head_scale": 1.12,
            "ankle": {-1: (-1.6, 0.9, Z(1.7)), 1: (1.6, -0.5, Z(1.7))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-4.6, -1.4, Z(14.8)), 1: (7.0, -5.6, Z(24.2))},
            "elbow_pole": {-1: (-0.6, 0.4, -0.4), 1: (0.8, 0.3, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    ops, det = [], []
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    Ep = lambda q, r, k: ("add", Ellipsoid(Pp(q), np.asarray(r, float) * s, J["Rp"]), k)  # noqa: E731
    Ec = lambda q, r, k: ("add", Ellipsoid(Pc(q), np.asarray(r, float) * s, J["Rc"]), k)  # noqa: E731
    ops += [Ep((0, 0.15, 0.1), (3.1, 2.2, 2.0), 0.0),  # hips
            Ep((0, 0.0, 2.6), (2.3, 1.7, 2.2), 1.1),  # a narrow waist
            Ec((0, 0.05, 0.0), (2.65, 1.95, 2.8), 1.2),  # ribcage
            Ec((0, 0.3, 1.9), (3.0, 1.6, 1.2), 0.9),  # slim, sloping shoulders
            Ec((0, 0.6, 0.6), (2.1, 1.45, 2.0), 0.9)]  # upper back
    for sx in (-1, 1):
        ops.append(Ec((sx * 1.1, -1.4, 0.45), (1.1, 1.0, 1.05), 0.6))  # bust, under the chiton
        ops.append(("add", Sphere(J[("sh", sx)], 1.02 * s), 0.8))  # slight shoulders
        ops += arm_ops(J, sx, sleeve=0.74, bare_forearm=True)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ops.append(("add", Ellipsoid(np.array([an[0], an[1], Z(0.35)]) + tf * 1.0, np.array([0.62, 1.15, 0.38]),
                                     np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.2))  # sandalled feet peeping out
    ops.append(("add", Cone(Pc((0, 0.35, 2.3)), J["neck"] + J["Rh"] @ (np.array([0, 0.05, 1.1]) * s), 0.78 * s, 0.7 * s), 0.5))  # a slender neck
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    det += hd
    # ---- chiton: a belted dress to the ankles in pipe folds, and a shawl over the shoulders
    belt_z = Pp((0, 0, 1.4))[2]
    for j in range(16):  # pipe folds hanging from the belt
        a = 2 * math.pi * j / 16
        top = Pp((2.9 * math.cos(a), 2.1 * math.sin(a), 1.4))
        bot = np.array([top[0] * 1.45 + (0.4 if math.sin(a) > 0 else 0.0), top[1] * 1.5 + 0.3, Z(1.0)])
        ops.append(("add", Cone(top, bot, 0.7 * s, 1.0 * s), 0.25))
    ops.append(("add", Cone(Pp((0, 0, 1.4)), np.array([0.0, 0.6, Z(1.0)]), 2.6 * s, 3.4 * s), 0.4))  # the skirt's body, inside the folds
    ops.append(("add", Ellipsoid(Pc((0, 0.15, 1.6)), np.array([3.4, 2.3, 1.2]) * s, J["Rc"]), 0.5))  # shawl over the shoulders
    # the shawl's panel draped down the back to the waist (ported from #1482)
    shl, shr = J[("sh", 1)], J[("sh", -1)]
    back = J["Rc"] @ np.array([0, 1.0, 0])
    A_ = polyline([shl + back * 0.9, Pc((2.4, 2.4, -1.5)), Pp((2.6, 2.4, 1.0))])
    B_ = polyline([shr + back * 0.9, Pc((-2.4, 2.4, -1.5)), Pp((-2.4, 2.5, 1.0))])
    ops += membrane_ops(A_, B_, config.fdm_pick(0.8, 1.1), nu=10, nv=6, scallop=-0.15, sag=0.6, hint=(0, 1.0, 0))
    # ---- hands: the left raised palm-out, the right holding the bow low
    hl_ops = open_hand_ops(J[("hand", 1)], _n(np.array([0.1, -0.3, 1.0])), np.array([0.0, -1.0, 0.1]), s=1.0, spread=1.4)
    hl_ops = hl_ops[0] + hl_ops[1] if isinstance(hl_ops, tuple) else hl_ops
    gR = J[("hand", -1)]
    fb, fd = fist_ops(gR, (0, 0.15, 1.0), (-1.0, 0.0, 0.0), s=1.0, rh=0.55)
    bops, _tips = bow_ops(gR, (0.05, 0.2, 1.0), (0.2, -1.0, 0.0), 14.0, s=1.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(34.0)), h)
    f.apply_ops(ops + fb + bops)
    for op, p, k in det + fd + hl_ops:
        f.apply(p, op, k)
    # belt and the chiton's neckline
    belt = [f.surface_point(np.array([J["pelvis"][0], J["pelvis"][1], belt_z]), np.array([math.cos(a), math.sin(a), 0.0]), t_max=8.0)
            for a in np.linspace(0, 2 * math.pi, 37)]
    belt = [q for q in belt if q is not None]
    for q0, q1 in zip(belt[:-1], belt[1:]):
        if np.linalg.norm(q1 - q0) < 2.0:
            f.add(Cone(q0, q1, rr(0.32)), k=0.1)
    # ---- the shawl's rolled hem round the shoulders, and its ends hanging down the front
    prev = None
    c0 = Pc((0, 0.2, 1.0))
    for j in range(25):
        a = 2 * math.pi * j / 24
        tp = f.surface_point(c0, J["Rc"] @ np.array([math.cos(a), math.sin(a), 0.0]), t_max=6.0)
        if tp is None:
            prev = None
            continue
        if prev is not None and np.linalg.norm(tp - prev) < 2.0:
            f.add(Cone(prev, tp, rr(0.34), rr(0.34)), k=0.1)
        prev = tp
    for sx in (-1, 1):
        prev = None
        for t_ in np.linspace(0, 1, 7):
            q = Pc((sx * (1.5 - 0.3 * t_), 0, 1.4 - 3.2 * t_))
            tp = f.surface_point(Pc((sx * (1.5 - 0.3 * t_), 0.2, 1.4 - 3.2 * t_)), J["Rc"] @ np.array([0, -1.0, 0]), t_max=6.0)
            if tp is None:
                continue
            q = tp + J["Rc"] @ np.array([0, -0.12, 0])
            if prev is not None and np.linalg.norm(q - prev) < 1.6:
                f.add(Cone(prev, q, rf(0.42), rf(0.42)), k=0.15)  # the hanging end, a smooth fall of cloth
            prev = q
        if prev is not None:
            for dx in (-0.35, 0.0, 0.35):  # a short fringe
                f.add(Cone(prev, prev + J["Rc"] @ np.array([dx, -0.05, -0.8]), rr(0.3), rr(0.28)), k=0.06)
    # ---- a quiver of arrows slung on the back, its strap across the chest
    qb, qt = Pc((-1.5, 2.3, -1.9)), Pc((1.3, 2.55, 2.3))
    qa = _n(qt - qb)
    f.add(Cone(qb, qt, 0.62, 0.72), k=0.15)
    f.add(Torus(qt, qa, 0.72, rr(0.3)), k=0.05)
    qu, qv, _q = frame(qa)
    for j in range(5):
        o = (qu * math.cos(j * 1.25) + qv * math.sin(j * 1.25)) * 0.35
        tip_ = qt + o * 1.4 + qa * (1.4 + 0.2 * (j % 2))
        f.add(Cone(qt + o, tip_, rr(0.3)), k=0.03)  # arrow shafts
        f.add(Ellipsoid(tip_ - qa * 0.35, np.array([0.42, config.fdm_pick(0.3, 0.56), 0.55]), np.stack([qu, qv, qa], 1) @ rot_matrix(0, 0, 70 * j)), k=0.04)  # fletching
    sp = []
    for t_ in np.linspace(0, 1, 9):  # the strap, laid over the shoulder and across the chest to the hip
        x_, z_ = 1.6 - 3.4 * t_, 2.4 - 4.4 * t_
        tp = f.surface_point(Pc((x_ * 0.6, 0.2, z_)), J["Rc"] @ _n(np.array([x_ * 0.25, -1.0, 0.25 if t_ < 0.15 else 0.0])), t_max=6.0)
        if tp is not None:
            sp.append(tp)
    for q0, q1 in zip(sp[:-1], sp[1:]):
        if np.linalg.norm(q1 - q0) < 2.5:
            f.add(Cone(q0, q1, rr(0.32)), k=0.06)
    # ---- two snakes wound round the throat
    nk = J["neck"] + J["Rh"] @ np.array([0, 0.05, 0.6]) * s
    nax = J["Rc"] @ np.array([0, 0, 1.0])
    coil_snake(f, nk, nax, 0.78 * s, math.pi * 0.5, math.pi * 1.4, rng, sgn=1)
    coil_snake(f, nk - nax * 0.35, nax, 0.78 * s, math.pi * 0.6, math.pi * 1.3, rng, sgn=-1)
    # ---- the face: a levelled stare under heavy lids, a thin mouth
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.6, -2.05, 0.2)), np.array([0.42, 0.18, 0.12]) * J["hs"], J["Rh"]), k=0.06)  # heavy lids
    # ---- the snakes: twenty, rooted over the scalp, writhing up and out, some striking
    rootsP = []
    for j in range(20):
        th = rng.uniform(-math.pi, math.pi)
        ph = rng.uniform(0.15, 1.35)
        q = np.array([math.sin(th) * math.cos(ph) * 2.0, 0.3 + math.cos(th) * math.cos(ph) * 2.1, 0.2 + math.sin(ph) * 2.1])
        p = f.surface_point(J["head"], _n(J["Rh"] @ q), t_max=5.0)
        if p is not None:
            rootsP.append((p, _n(J["Rh"] @ q), j))
    for p, nrm, j in rootsP:
        strike = j % 4 == 0
        d = _n(nrm + np.array([0, 0, 0.5]) + (J["Rh"] @ np.array([0, -1.0, 0]) * 0.8 if strike else 0.0))
        ln = rng.uniform(3.2, 5.0) * (1.15 if strike else 1.0)
        snake_ops(f, p - nrm * 0.25, d, ln, rf(rng.uniform(0.36, 0.7) * (1.1 if strike else 1.0)), rng, strike=strike)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=3.2)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- temple floor: a broken statue (stone legs on a plinth), a cracked shield, a column drum, rubble
    gops = [("add", Box((5.6, 6.4, Z(0.8)), (2.4, 2.0, 0.8), 0.15, rot_matrix(0, 0, 20)), 0.0)]  # plinth
    for sx in (-1, 1):
        a = np.array([5.6 + sx * 0.9, 6.4 + sx * 0.3, Z(1.6)])
        k_ = a + np.array([sx * 0.1, -0.6 if sx > 0 else 0.4, 4.2])
        top = k_ + np.array([0, 0.3, 3.4])
        gops += [("add", Cone(a, k_, 0.75, 0.85), 0.3), ("add", Cone(k_, top, 0.85, 1.15), 0.3)]
        gops.append(("add", Ellipsoid(a + np.array([0, -0.6, -0.1]), (0.65, 1.2, 0.45)), 0.2))  # stone foot
    for sx in (-1, 1):
        a = np.array([5.6 + sx * 0.9, 6.4 + sx * 0.3, Z(1.6)])
        k_ = a + np.array([sx * 0.1, -0.6 if sx > 0 else 0.4, 4.2])
        gops.append(("add", Sphere(k_ + np.array([0, -0.25, 0]), 0.9), 0.3))  # knees
        gops.append(("add", Ellipsoid(a + np.array([0, 0.15, 1.6]), (0.85, 0.95, 1.4)), 0.4))  # calves
        gops.append(("sub", Cone(a + np.array([sx * 0.6, -0.5, 1.0]), k_ + np.array([sx * 0.3, -0.7, 0.8]), 0.12), 0.03))  # a crack
    gops.append(("add", Ellipsoid((5.6, 6.5, Z(9.4)), (2.1, 1.4, 0.9)), 0.6))  # the broken hips
    for j in range(12):  # a stone tunic hem in pipe folds round the thighs
        a = 2 * math.pi * j / 12
        t0 = np.array([5.6 + 1.9 * math.cos(a), 6.5 + 1.4 * math.sin(a), Z(9.4)])
        t1 = np.array([5.6 + 2.3 * math.cos(a), 6.5 + 1.75 * math.sin(a), Z(6.9 + 0.25 * (j % 2))])
        gops.append(("add", Cone(t0, t1, 0.55, 0.65), 0.25))
    gops.append(("sub", Box((5.6, 6.5, Z(10.6)), (3.0, 2.0, 0.9), 0.0, rot_matrix(12, -8, 0)), 0.1))  # the break
    for j in range(7):  # a jagged, chipped break surface
        a = 2 * math.pi * j / 7 + 0.3
        gops.append(("sub", Sphere((5.6 + 2.0 * math.cos(a), 6.5 + 1.5 * math.sin(a), Z(9.9 + 0.4 * math.sin(3 * a))), 0.65 + 0.2 * (j % 2)), 0.1))
    for j in range(3):  # cracks across the break
        a = math.pi * j / 3 + 0.4
        gops.append(("sub", Cone((5.6 - 1.6 * math.cos(a), 6.5 - 1.2 * math.sin(a), Z(9.85)), (5.6 + 1.6 * math.cos(a), 6.5 + 1.2 * math.sin(a), Z(9.6)), 0.12), 0.03))
    gops.append(("add", Band((8.6, 2.0, Z(0.9)), _n(np.array([0.6, -0.3, 1.0])), 2.4, 2.4, config.fdm_pick(0.45, 0.58), rr=0.15), 0.0))  # stone shield
    gops.append(("sub", Cone((6.6, 1.0, Z(1.5)), (10.4, 3.2, Z(1.0)), 0.16), 0.03))  # its crack
    gops.append(("add", Cone((-7.0, 6.0, Z(1.4)), (-4.0, 8.6, Z(1.4)), 1.4), 0.0))  # fallen column drum
    for j in range(8 if not config.FDM else 0):
        a = 2 * math.pi * j / 8
        gops.append(("sub", Cone((-7.0 + 1.5 * math.cos(a) * 0.6, 6.0 + 1.5 * math.sin(a) * 0.6, Z(1.4) + 1.45 * math.sin(a)),
                                 (-4.0 + 1.5 * math.cos(a) * 0.6, 8.6 + 1.5 * math.sin(a) * 0.6, Z(1.4) + 1.45 * math.sin(a)), 0.2), 0.05))  # flutes
    for c, r in (((-6.0, -6.5), 0.8), ((7.0, -6.0), 0.7), ((-8.8, 0.5), 0.6)):
        gops.append(("add", Ellipsoid((c[0], c[1], Z(0.3)), (r * 1.3, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), 0.2))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (snakes excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/medusa.py",
#  "items": [
#   {"id": "detail:medusa", "name": "Medusa", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/medusa.jpg", "hp": 127, "armor_class": 15, "challenge": 6.0, "stat_block": "Medusa (SRD 5.1)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison"],
#     "environment": ["arctic", "caves", "desert", "forest", "jungle", "mountain", "plane-of-earth", "urban"],
#     "features": ["fangs", "petrifying gaze", "raised hand", "snake hair"],
#     "gear": ["chiton", "petrified statue", "shawl"],
#     "origin": ["greek", "roman"],
#     "pose": ["standing, hand raised, bow held low"],
#     "race": ["medusa"],
#     "role": ["spellcaster"],
#     "weapons": ["petrifying gaze", "shortbow", "snake bites"]}}
#  ]}
# ///
