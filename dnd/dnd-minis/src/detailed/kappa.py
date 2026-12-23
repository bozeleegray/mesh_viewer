"""Kappa, Small, 25 mm base: the river imp of Japanese folklore crouched on a riverbank stone, beaked,
turtle-shelled and web-fingered, the water-filled dish on the crown of its head ringed with lank hair,
one hand clutching a stolen cucumber and the other reaching out with webbed claws.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) at a squat, frog-like
scale: a rounded belly with a plastron of plates, a domed carapace on the back (scutes as raised
polygon plates and a rolled rim), skinny arms and long-toed, webbed feet. Head: a round head with a short
hooked beak, round eyes under a ridge, and on the crown the sara, a shallow water-holding dish with a
raised rim, filled with a pool, ringed by a fringe of lank hair strands. Hands: three long webbed fingers
with claws; one holds a cucumber.

Base (rocky): a riverbank: the stone it crouches on, a flat ripple of water lapping one side with
reeds, and a pebble shore.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.membrane import Slab

META = {"name": "Kappa", "diam": 25.0, "size": "S", "height": 13.0, "color": (96, 128, 96)}
TAGS = {"category": "monster", "race": "kappa", "creature_type": "monstrosity", "role": "trickster",
        "weapons": ["claws", "beak"], "gear": ["cucumber"], "armor": "none",
        "features": ["turtle shell", "beak", "head dish", "webbed hands", "webbed feet"], "pose": "crouching, reaching"}
HEAD_TOP = None


def _webbed_hand(f, wrist, fwd, palm_n, s, rf, t):
    """Three long fingers fanning from the wrist with webbing between them and claws at the tips."""
    fwd, palm_n = _n(fwd), _n(palm_n)
    side = _n(np.cross(palm_n, fwd))
    base = wrist + fwd * 0.6 * s
    f.add(Ellipsoid(base, np.array([0.7, 0.75, 0.35]) * s, np.stack([side, fwd, palm_n], 1)), k=0.2)
    tips = []
    for a in (-30, 0, 30):
        d = _n(fwd * math.cos(math.radians(a)) + side * math.sin(math.radians(a)) - palm_n * 0.25)
        tip = base + d * 1.9 * s
        f.add(Cone(base, tip, 0.26 * s, rf(0.2)), k=0.05)
        f.add(Cone(tip, tip + d * 0.4 - palm_n * 0.3, rf(0.22), rf(0.18)), k=0.02)  # claw
        tips.append(tip)
    for p0, p1 in zip(tips[:-1], tips[1:]):
        m = (p0 + p1) / 2
        f.add(Slab(base, p0 + (m - p0) * 0.15 - (p0 - base) * 0.15, p1 + (m - p1) * 0.15 - (p1 - base) * 0.15, t), k=0.04)  # webbing


def build(seed=1713):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock = crust_fn(seed, amp=0.2, crack=0.08, cell=1.3)
    T = H + 2.6  # top of the crouching stone
    S = 0.72
    Z = lambda z: T + z  # noqa: E731
    pose = {"scale": S, "pelvis": (0.0, 1.4, Z(4.0)), "pelvis_rot": (30, 0, 0), "chest_rot": (24, 0, 8),
            "head_rot": (-36, 0, -10), "span_mul": 1.05, "head_scale": 1.25, "arm_mul": 1.1, "leg_mul": 0.95,
            "ankle": {-1: (-2.6, 0.6, Z(0.9)), 1: (2.6, 0.4, Z(0.9))},
            "toe": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "knee_pole": {-1: (-0.8, -1.0, 0.6), 1: (0.8, -1.0, 0.6)},
            "hand": {-1: (-3.0, -3.6, Z(6.0)), 1: (3.6, -5.4, Z(5.6))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.6), 1: (1.0, 0.2, -0.4)}}
    J = solve_pose(pose)
    Rc, Rp = J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=0.8, chest_mul=1.05)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.75, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.95)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), h)
    f.apply_ops(ops)
    skin = Noise3(1.2, seed)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.035 * skin(Xb, Yb, Zb)).astype(np.float32)
    t = config.fdm_pick(0.5, 0.65)
    # webbed feet
    for sx in (-1, 1):
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        _webbed_hand(f, an, tf + np.array([0, 0, -0.3]), np.array([0, 0, 1.0]), 1.05, rf, t)
    # carapace on the back, plastron on the belly
    chest, pel = J["chest"], J["pelvis"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    cc = (chest + pel) / 2 - fwd_c * 2.6 * S
    Mc = np.stack([sdc, fwd_c, upc], 1)
    f.add(Ellipsoid(cc, np.array([3.8, 2.4, 4.4]) * S, Mc), k=0.4)  # domed shell
    f.add(Torus(cc + fwd_c * 0.9 * S, fwd_c, 3.6 * S, rf(0.45)), k=0.1)  # rolled rim
    for i in range(3):  # scutes along the spine and the flanks
        for j in (-1, 0, 1):
            q = cc + upc * (2.4 - 2.4 * i) * S + sdc * j * 1.8 * S
            tp = f.surface_point(q + fwd_c * 2.0, -fwd_c, t_max=6.0)
            if tp is not None:
                f.add(_FlatEllipse(tp - fwd_c * 0.05, sdc, upc, -fwd_c, 0.85, 0.85, config.fdm_pick(0.22, 0.3)), k=0.08)
    pc = (chest + pel) / 2 + fwd_c * 1.4 * S
    for i in range(4):  # plastron plates
        q = pc + upc * (2.0 - 1.3 * i) * S
        tp = f.surface_point(q - fwd_c * 2.0, fwd_c, t_max=6.0)
        if tp is not None:
            f.add(_FlatEllipse(tp, sdc, upc, fwd_c, 1.2, 0.5, config.fdm_pick(0.2, 0.28)), k=0.08)
    # head: beak, eyes, the sara dish and its hair fringe
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    f.add(Ellipsoid(P((0, 0, 0)), np.array([2.0, 2.0, 1.9]) * hs, Rh), k=0.3)
    f.add(Cone(P((0, -1.6, -0.5)), P((0, -2.9, -0.9)), 0.75 * hs, 0.3 * hs), k=0.2)  # upper beak
    f.add(Cone(P((0, -2.8, -0.9)), P((0, -2.95, -1.35)), 0.3 * hs, rf(0.22)), k=0.05)  # hooked tip
    f.add(Cone(P((0, -1.5, -1.1)), P((0, -2.5, -1.25)), 0.55 * hs, 0.28 * hs), k=0.15)  # lower beak
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.95, -1.5, 0.35)), 0.5 * hs), k=0.08)  # round eyes
        f.add(Cone(P((sx * 0.3, -1.85, 0.85)), P((sx * 1.4, -1.3, 0.85)), rf(0.28), rf(0.26)), k=0.08)
    dish = P((0, 0.3, 1.7))
    f.add(Torus(dish + up_h * 0.2, up_h, 1.2 * hs, rf(0.38)), k=0.12)  # dish rim
    f.sub(Ellipsoid(dish + up_h * 0.4, np.array([1.05, 1.05, 0.4]) * hs, Rh), k=0.06)  # hollow
    f.add(Ellipsoid(dish + up_h * 0.15, np.array([0.95, 0.95, 0.12]) * hs, Rh), k=0.04)  # water pool
    for j in range(14):  # lank hair fringe round the dish
        a = 2 * math.pi * j / 14
        d = Rh @ np.array([math.cos(a), math.sin(a), 0])
        root = dish + d * 1.5 * hs - up_h * 0.2
        f.add(Cone(root, root + d * 0.5 - up_h * 1.8, rf(0.3), rf(0.22)), k=0.08)
    # hands: cucumber (right), reaching webbed claw (left)
    hr = J[("hand", -1)]
    _webbed_hand(f, J[("wrist", -1)], _n(hr - J[("elbow", -1)]), np.array([0.3, 0, 1.0]), 0.85, rf, t)
    cu0 = hr + np.array([-0.6, -0.4, 0.6])
    f.add(Cone(cu0 - np.array([0.4, 1.4, -0.4]), cu0 + np.array([0.4, 1.4, 0.2]), 0.65, 0.6), k=0.1)  # cucumber
    for j in range(5):
        q = cu0 + np.array([0.4, 1.4, 0.2]) * (-0.8 + 0.4 * j) + np.array([0, 0, 0.6])
        f.add(Sphere(q, rf(0.22)), k=0.02)  # bumps
    _webbed_hand(f, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, 0.3, -1.0]), 0.95, rf, t)
    # the stone it crouches on
    f.add(Displace(Ellipsoid((0.2, 0.8, H + 1.3), (5.6, 4.6, 2.0)), rock, 0.25), k=0.6)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(dish[2] + 0.4 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # river edge with ripples and reeds, pebble shore
    gops = []
    water = Noise3(0.6, seed + 9)
    gops.append(("add", Displace(Ellipsoid((-3.0, -8.0, H + 0.05), (9.0, 4.0, 0.45)), lambda X, Y, Z: 0.08 * water(X, Y, Z), 0.1), 0.6))
    for j in range(3):
        gops.append(("add", Torus(np.array([-3.0 + 2.0 * j, -8.4, H + 0.3]), (0, 0, 1.0), 1.0 + 0.6 * j, rf(0.22)), 0.03))  # ripples
    for c in ((-8.6, -3.4), (-7.6, -4.6), (-9.2, -1.6), (7.6, -6.0), (8.4, -4.4)):
        b = np.array([c[0], c[1], H])
        for k_ in range(2):
            tip = b + np.array([rng.uniform(-0.6, 0.6), rng.uniform(-0.6, 0.6), rng.uniform(4.0, 6.0)])
            gops.append(("add", Cone(b, tip, 0.32, rf(0.22)), 0.05))  # reeds
    for c, r in (((6.0, 7.0), 0.8), ((-6.4, 6.6), 0.7), ((8.4, 2.0), 0.6), ((2.6, 9.4), 0.55)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.15), (r * 1.2, r, r * 0.7)), 0.15))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head dish above the base top."""
    return HEAD_TOP
