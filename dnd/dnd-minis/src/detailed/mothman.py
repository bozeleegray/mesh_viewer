"""Mothman, Large, 50 mm base: the winged cryptid of Point Pleasant, a tall, dark, man-shaped figure with
no neck, huge glowing red eyes set in its shoulders, and enormous moth wings spread wide. It stands
perched on the rail of a rusting steel truss bridge.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), tall and gaunt, the head
sunk into the shoulders under a shaggy ruff of fur (`magma_mephit.crust_fn`). There is no face, just
two big glowing domed eyes in sunken sockets. It has long arms with spindly clawed fingers
(`ghoul._hand`), and thin legs ending in clawed bird-like feet that grip the rail.
- Wings: two pairs of broad, flat moth wings (`faerie_dragon._FlatEllipse` plates): large rounded
  forewings raised high and smaller hindwings below. They carry raised veins radiating from the root,
  a scalloped trailing edge and a ringed eyespot on each forewing.
- Antennae: two feathery antennae sweeping up and back from the brow.

Base (rocky): a section of rusting steel truss-bridge rail, made of riveted I-beam posts and a top rail
it grips, with a diagonal brace and a scatter of rubble.

Cryptid (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Mothman", "diam": 50.0, "size": "L", "height": 32.0, "color": (62, 58, 60)}
TAGS = {"category": "monster", "race": "mothman", "creature_type": "monstrosity", "role": "omen",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["moth wings", "glowing eyes", "antennae", "fur ruff", "talons"],
        "pose": "perched on a bridge rail, wings spread"}
HEAD_TOP = None


def build(seed=1966):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.105)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    RT = H + 8.0  # top of the bridge rail
    Z = lambda z: RT + z  # noqa: E731
    pose = {"scale": 1.15, "pelvis": (0.0, 0.6, Z(14.6)), "pelvis_rot": (6, 0, 0), "chest_rot": (8, 0, 0),
            "head_rot": (0, 0, 0), "span_mul": 1.1, "head_scale": 0.95, "arm_mul": 1.25, "leg_mul": 1.0,
            "ankle": {-1: (-2.0, 0.6, Z(1.6)), 1: (2.0, 0.6, Z(1.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-7.0, -3.0, Z(14.0)), 1: (7.0, -3.0, Z(14.0))},
            "elbow_pole": {-1: (-1.0, 0.3, 0.2), 1: (1.0, 0.3, 0.2)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.5, chest_mul=1.0)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.85)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ball = np.array([an[0], an[1], Z(0.4)])
        ops.append(("add", Cone(an, ball, 0.55, 0.5), 0.2))
        for a in (-35, 0, 35):  # three talons forward over the rail
            d = rot_matrix(0, 0, a) @ tf
            tip = ball + d * 1.4
            ops.append(("add", Cone(ball, tip, 0.42, 0.34), 0.08))
            ops.append(("add", Cone(tip, tip + d * 0.4 - np.array([0, 0, 0.9]), 0.32, rf(0.24)), 0.05))  # hooked over
        ops.append(("add", Cone(ball, ball + np.array([0, 1.5, -0.6]), 0.4, rf(0.28)), 0.05))  # hind talon
    chest, up_c, fwd_c = J["chest"], Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    # head sunk into the shoulders: a broad hump with the eyes in it
    hump = J["neck"] + up_c * 0.4
    ops.append(("add", Ellipsoid(hump, np.array([3.2, 2.4, 2.0]) * s, Rc), 0.8))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(36.0)), h)
    f.apply_ops(ops)
    fur = crust_fn(seed, amp=0.16, crack=0.0, cell=0.6)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.45
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + fur(Xb, Yb, Zb)).astype(np.float32)
    # shaggy ruff over the shoulders
    for _ in range(36):
        d = _n(rng.normal(size=3) * np.array([1.0, 0.8, 0.5]) + np.array([0, 0.3, 0.3]))
        tp = f.surface_point(hump, d, t_max=6.0)
        if tp is None:
            continue
        f.add(Cone(tp - d * 0.2, tp + d * 0.4 - up_c * 1.4, 0.55, rf(0.26)), k=0.15)
    # glowing eyes
    for sx in (-1, 1):
        ec = hump + fwd_c * 2.1 * s + Rc @ np.array([sx * 1.25, 0, 0.5]) * s
        f.sub(Sphere(ec, 0.95), k=0.1)
        f.add(Ellipsoid(ec - fwd_c * 0.25, (0.85, 0.6, 0.7), Rc), k=0.05)
        a0 = ec + up_c * 0.8 - fwd_c * 0.4
        f.add(Tube([a0, a0 + up_c * 2.4 - fwd_c * 0.8 + Rc @ np.array([sx * 1.4, 0, 0]), a0 + up_c * 4.4 - fwd_c * 2.6 + Rc @ np.array([sx * 2.6, 0, 0])],
                   [rf(0.3), rf(0.28), rf(0.24)]), k=0.05)  # antenna
        for t in np.linspace(0.3, 0.9, 5):
            q = a0 + (up_c * 4.4 - fwd_c * 2.6 + Rc @ np.array([sx * 2.6, 0, 0])) * t
            f.add(Ellipsoid(q, (0.45, 0.45, 0.25)), k=0.03)  # feathery barbs
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, -1.0, 0]), s=1.15, spread=22.0, curl=30.0, talon=1.1)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # ---- wings: forewing and hindwing per side, veins, scalloped edge, eyespot
    t_w = config.fdm_pick(0.48, 0.42)
    root = chest + fwd_c * -1.6 * s + up_c * 1.0
    for sx in (-1, 1):
        for (ang, a_len, b_wid, off, spot) in ((52, 9.4, 5.4, 0.0, True), (-18, 6.6, 4.2, -1.6, False)):
            u = _n(np.array([sx * math.cos(math.radians(ang)), 0.35, math.sin(math.radians(ang))]))
            n = _n(np.array([0, 1.0, 0.0]) - u * u[1])
            v = _n(np.cross(n, u))
            r0 = root + up_c * off
            c = r0 + u * (a_len - 0.4)
            f.add(_FlatEllipse(c, u, v, n, a_len, b_wid, t_w), k=0.4)
            for k_ in range(5):  # veins radiating from the root
                va = math.radians(-50 + 25 * k_)
                tip = c + u * a_len * 0.85 * math.cos(va) + v * b_wid * 0.85 * math.sin(va)
                f.add(Cone(r0, tip - n * 0.0, rf(0.38), rf(0.28)), k=0.05)
            for k_ in range(7):  # scalloped trailing edge
                ea = math.radians(-120 + 40 * k_)
                q = c + u * a_len * math.cos(ea) + v * b_wid * math.sin(ea)
                f.sub(Sphere(q, 0.7), k=0.1)
            if spot:
                ec2 = c + u * a_len * 0.3 + v * b_wid * 0.15
                for sg in (-1, 1):
                    f.add(Torus(ec2 + n * sg * t_w, n, 1.5, rf(0.24)), k=0.03)  # ringed eyespot
                    f.add(Sphere(ec2 + n * sg * t_w * 0.8, 0.6), k=0.03)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hump[2] + 2.0 * s - H)
    # ---- bridge rail: riveted I-beam posts, top rail it grips, diagonal brace (part of the figure field so it fuses)
    rail_y = 0.6
    bops = []
    bops.append(("add", Box(np.array([0, rail_y, RT - 0.6]), np.array([14.0, 0.9, 0.6]), 0.1), 0.0))  # top rail
    for x in (-11.0, 0.0, 11.0):
        bops.append(("add", Box(np.array([x, rail_y, (H + RT) / 2]), np.array([0.5, 0.5, (RT - H) / 2]), 0.08), 0.05))  # web
        for sg in (-1, 1):
            bops.append(("add", Box(np.array([x, rail_y + sg * 0.75, (H + RT) / 2]), np.array([1.1, 0.25, (RT - H) / 2]), 0.06), 0.03))  # flanges
        for z in np.linspace(H + 1.0, RT - 1.6, 4):
            for sg in (-1, 1):
                bops.append(("add", Sphere(np.array([x + sg * 0.7, rail_y - 1.05, z]), rf(0.28)), 0.02))  # rivets
    bops.append(("add", Box(np.array([0, rail_y, H + 1.2]), np.array([14.0, 0.7, 0.5]), 0.1), 0.05))  # bottom rail
    for x0, x1 in ((-11.0, 0.0), (0.0, 11.0)):
        a, b = np.array([x0, rail_y, H + 1.4]), np.array([x1, rail_y, RT - 1.2])
        ax = _n(b - a)
        M = np.stack([ax, np.array([0, 1.0, 0]), np.cross(ax, (0, 1.0, 0))], 1)
        bops.append(("add", Box((a + b) / 2, np.array([np.linalg.norm(b - a) / 2, 0.35, 0.45]), 0.08, M), 0.05))  # diagonal brace
    for x in np.linspace(-13, 13, 14):
        bops.append(("add", Sphere(np.array([x, rail_y - 0.92, RT - 0.6]), rf(0.26)), 0.02))  # rail rivets
    f.apply_ops(bops)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    gops = []
    for _ in range(12):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6, 21)
        p = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.1])
        if abs(p[1] - rail_y) < 2.0:
            continue
        sz = rng.uniform(0.6, 1.4)
        gops.append(("add", Ellipsoid(p, (sz, sz * 0.8, sz * 0.6), rot_matrix(0, 0, rng.uniform(0, 180))), 0.1))  # rubble
    gf = field_from_ops(gops, config.vox(0.1), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the shoulder hump above the base top."""
    return HEAD_TOP
