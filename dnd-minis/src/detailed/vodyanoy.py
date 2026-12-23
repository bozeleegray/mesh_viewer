"""Vodyanoy, Medium, 25 mm base: the old man of the water from Slavic folklore sitting on a half-sunken
log in a mill-pond, fat and warty and frog-faced, his long beard and hair of green weed trailing into the
water, webbed hands resting on his knees, a pipe clenched in his wide mouth, mud and weed on his
tattered coat.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), squat and pot-bellied, seated
on the log with the feet in the water. Skin: warty (raised beads) on the head and hands. Head, built here:
a broad, flat frog face: bulging eyes high on the head, a wide lipless mouth, two nostril slits, a heavy
brow, and long hanging beard and hair strands of weed down onto the chest and into the water. Hands:
webbed (`kappa._webbed_hand`). Coat: a long, tattered coat open over the belly, with ragged hem tabs and
a few buttons. Pipe: a curved clay pipe in the mouth.

Base (earth): the mill-pond: a solid water slab with ripple rings, the sunken log, lily pads, reeds and a
broken mill-wheel paddle on the bank.

Folklore spirit (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.kappa import _webbed_hand
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Vodyanoy", "diam": 25.0, "size": "M", "height": 18.0, "color": (96, 116, 90)}
TAGS = {"category": "monster", "race": "vodyanoy", "creature_type": "fey", "role": "lure",
        "weapons": ["drowning grasp"], "gear": ["coat", "pipe"], "armor": "none",
        "features": ["frog face", "weed beard", "webbed hands", "warts"], "pose": "seated on a sunken log"}
HEAD_TOP = None


def build(seed=1702):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.088)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 1.2  # water level
    bark = crust_fn(seed, amp=0.15, crack=0.08, cell=0.7)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 22.0), h)
    wn = Noise3(0.6, seed + 7)
    f.add(Displace(Box(np.array([0, 0, (H - 0.6 + W) / 2]), np.array([R_top, R_top, (W - H + 0.6) / 2]), 0.2), lambda X, Y, Z: 0.05 * wn(X, Y, Z), 0.08), k=0.0)  # pond
    lg0, lg1 = np.array([-8.0, 2.6, W + 0.2]), np.array([7.6, 1.2, W + 1.6])
    f.add(Displace(Cone(lg0, lg1, 1.9, 1.7), bark, 0.2), k=0.4)  # sunken log
    seat = np.array([0.0, 1.9, W + 2.9])
    pose = {"scale": 0.95, "pelvis": tuple(seat + np.array([0, 0, 1.4])), "pelvis_rot": (-6, 0, 0), "chest_rot": (14, 0, 0),
            "head_rot": (-10, 0, 8), "span_mul": 1.15, "head_scale": 1.1,
            "ankle": {-1: (-2.4, -3.6, W + 0.4), 1: (2.6, -3.2, W + 0.4)},
            "knee_pole": {-1: (-0.4, -1.0, 0.4), 1: (0.4, -1.0, 0.4)},
            "hand": {-1: (-2.6, -3.6, W + 4.6), 1: (2.6, -3.4, W + 4.6)},
            "elbow_pole": {-1: (-1.0, 0.2, -0.4), 1: (1.0, 0.2, -0.4)}}
    J = solve_pose(pose)
    Rc = J["Rc"]
    ops = torso_ops(J, belly=2.0, chest_mul=1.15)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops += leg_ops(J, sx, trouser=1.2)
    f.apply_ops(ops)
    # coat: long, open over the belly, ragged hem
    chest, pel = J["chest"], J["pelvis"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    for j in range(12):
        a = math.pi * (0.25 + 1.5 * j / 11)  # round the back and sides, open at the front
        d = sdc * math.cos(a) + fwd_c * math.sin(a)
        if d @ fwd_c > 0.55:
            continue
        top = chest + upc * 1.6 + d * 2.6
        bot = pel - upc * 0.8 + d * 3.6 + np.array([0, 0, -1.2 - rng.uniform(0, 0.8)])
        f.add(Cone(top, bot, 0.7, 0.85), k=0.5)
    upp = J["Rp"] @ np.array([0, 0, 1.0])
    fwp = J["Rp"] @ np.array([0, -1.0, 0])
    f.add(Ellipsoid(pel - upp * 0.6 + fwp * 0.8, np.array([2.6, 2.0, 1.4]), J["Rp"]), k=0.6)  # baggy trouser seat
    f.add(Torus(pel + upp * 1.0, upp, 3.0, rf(0.4)), k=0.12)  # belt rope under the belly
    for j in range(3):
        f.add(Sphere(chest + fwd_c * 2.55 + sdc * 1.3 - upc * (0.4 + 0.9 * j), rf(0.3)), k=0.02)  # buttons
    # webbed hands on the knees
    for sx in (-1, 1):
        _webbed_hand(f, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]) + np.array([0, 0, -0.6]), np.array([0, 0, 1.0]), 1.05, rf, config.fdm_pick(0.55, 0.7))
    # frog head
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    f.add(E((0, -0.4, -0.2), (2.4, 2.2, 1.7)), k=0.4)  # broad flat head
    f.add(E((0, -1.0, -1.2), (2.2, 1.6, 0.9)), k=0.5)  # wide jaw
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 1.2, -1.4, 1.1)), 0.75 * hs), k=0.2)  # bulging eyes
        f.add(Torus(P((sx * 1.2, -1.5, 1.15)), _n(Rh @ np.array([0, -1.0, 0.4])), 0.65 * hs, rf(0.26)), k=0.04)  # lids
        f.sub(Sphere(P((sx * 0.35, -2.55, 0.1)), 0.14 * hs), k=0.02)  # nostril slits
    f.sub(Cone(P((-1.9, -2.3, -0.75)), P((1.9, -2.3, -0.75)), 0.12 * hs, 0.12 * hs), k=0.04)  # wide lipless mouth
    # pipe in the mouth corner
    pm = P((1.3, -2.3, -0.8))
    pb = pm + Rh @ np.array([1.6, -1.2, -0.6]) * hs
    f.add(Tube([pm, (pm + pb) / 2 - np.array([0, 0, 0.3]), pb], [rf(0.36), rf(0.36), rf(0.36)]), k=0.03)
    f.add(Cone(pb - np.array([0, 0, 0.1]), pb + np.array([0, 0, 0.9]), 0.42, 0.5), k=0.05)  # bowl
    f.sub(Cone(pb + np.array([0, 0, 0.5]), pb + np.array([0, 0, 1.2]), 0.25, 0.3), k=0.03)
    # warts
    for _ in range(18):
        d = _n(rng.normal(size=3) + Rh @ np.array([0, -0.6, 0.6]))
        tp = f.surface_point(C, d, t_max=5.0)
        if tp is not None:
            f.add(Sphere(tp, rf(0.28)), k=0.03)
    # beard and hair of weed, trailing into the water
    for j in range(7):
        x = -1.5 + 0.5 * j
        root = P((x, -1.5 + 0.15 * abs(x), -1.9))
        mid = root + np.array([x * 0.35, -0.9, -2.2])
        end = mid + np.array([x * 0.3 + rng.uniform(-0.3, 0.3), -0.3, -2.4 - rng.uniform(0, 1.2)])
        f.add(Tube([root, mid, end], [0.4, 0.34, rf(0.3)]), k=0.08)
    for j in range(9):
        a = math.pi * (0.1 + 0.8 * j / 8)
        root = P((math.cos(a) * 2.3, 0.4 + math.sin(a) * 0.8, 0.6))
        end = root + np.array([math.cos(a) * 0.6, 1.0, -4.5])
        f.add(Tube([root, root + np.array([math.cos(a) * 0.4, 0.6, -2.0]), end], [0.45, 0.4, 0.34]), k=0.12)
    # ripple rings
    for r in (4.6, 6.4):
        f.add(Torus(np.array([0, -1.6, W + 0.05]), (0, 0, 1.0), r, rf(0.22)), k=0.08)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0, 1.6))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # lily pads, reeds, a broken mill-wheel paddle
    gops = []
    for c, r in (((-6.6, -6.4), 1.7), ((6.4, -6.6), 1.4), ((-3.2, 8.4), 1.3)):
        cc = np.array([c[0], c[1], W + 0.12])
        gops.append(("add", _FlatEllipse(cc, np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), r, r, config.fdm_pick(0.24, 0.3)), 0.04))
    for k_ in range(7):
        b = np.array([8.4 + rng.uniform(-0.5, 0.5), 3.0 + k_ * 0.7, W - 0.2])
        gops.append(("add", Cone(b, b + np.array([rng.uniform(-0.4, 0.4), 0, rng.uniform(4.0, 6.0)]), 0.45, rf(0.32)), 0.04))
    pc = np.array([-7.4, 7.0, W + 0.3])
    gops.append(("add", Box(pc, np.array([2.4, 0.9, 0.3]), 0.1, rot_matrix(0, 0, 40)), 0.05))  # paddle board
    gops.append(("add", Cone(pc + np.array([1.6, 1.4, 0]), pc + np.array([3.6, 3.2, 0.2]), 0.4, 0.35), 0.05))  # spoke stub
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP
