"""Mapinguari, Large, 50 mm base: the giant one-eyed beast of Amazonian folklore, a shaggy, ground-sloth
-like monster that stands upright among the forest roots, with huge hooked claws, a single great eye in
the middle of its face, a gaping fanged mouth in its belly, and backward-turned feet. It towers with
both arms raised and claws spread, roaring from its belly.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and pot-bellied, in a
broad stance, covered in long, shaggy, layered hair (`magma_mephit.crust_fn` plus hanging locks).
- Head: a small, low, bear-like head with one great round eye centred over a short snout and small
  round ears.
- Belly mouth: a wide vertical maw in the belly, ringed by lips and rows of conical fangs.
- Hands: three huge hooked sloth claws on each hand (`ghoul._hand` with long talons).
- Feet: broad, flat and turned backward, heels forward and claws pointing behind.

Base (earth): rainforest floor with arching buttress roots, big fallen leaves and a toppled log.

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

META = {"name": "Mapinguari", "diam": 50.0, "size": "L", "height": 32.0, "color": (96, 72, 52)}
TAGS = {"category": "monster", "race": "mapinguari", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["one eye", "belly mouth", "shaggy hair", "huge claws", "backward feet"],
        "pose": "standing upright, arms raised"}
HEAD_TOP = None


def build(seed=1540):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.11)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    pose = {"scale": 1.45, "pelvis": (0.0, 1.0, Z(15.6)), "pelvis_rot": (-4, 0, 0), "chest_rot": (4, 0, 0),
            "head_rot": (6, 0, 0), "span_mul": 1.15, "head_scale": 0.8, "arm_mul": 1.1, "leg_mul": 0.8,
            "ankle": {-1: (-4.6, 1.6, Z(1.8)), 1: (4.6, 0.6, Z(1.8))},
            "knee_pole": {-1: (-0.5, -1.0, 0.0), 1: (0.5, -1.0, 0.0)},
            "hand": {-1: (-11.0, -3.6, Z(33.0)), 1: (11.0, -4.6, Z(31.0))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.6), 1: (1.0, 0.2, -0.6)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=2.0, chest_mul=1.2)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.3, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.45)
        an = J[("ankle", sx)]
        ft = np.array([an[0], an[1] + 1.6, Z(0.6)])  # backward-turned foot
        ops.append(("add", Ellipsoid(ft, (1.5, 2.6, 0.8)), 0.5))
        for o in (-0.8, 0.0, 0.8):
            c0 = ft + np.array([o, 2.2, 0])
            ops.append(("add", Cone(c0, c0 + np.array([o * 0.3, 1.4, -0.4]), 0.45, rf(0.26)), 0.08))  # claws behind
    hc, Rh = J["head"], J["Rh"]
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, 0.0, 0.0)), (2.6, 2.6, 2.3), Rh), 0.8),  # small low head
            ("add", Ellipsoid(P((0, -2.0, -0.6)), (1.4, 1.4, 1.1), Rh), 0.6)]  # short snout
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(40.0)), h)
    f.apply_ops(ops)
    fur = crust_fn(seed, amp=0.22, crack=0.0, cell=0.9)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + fur(Xb, Yb, Zb)).astype(np.float32)
    # shaggy hanging locks
    chest, pel = J["chest"], J["pelvis"]
    for _ in range(70):
        c0 = [chest, pel, hc][rng.integers(0, 3)]
        d = _n(rng.normal(size=3) * np.array([1.0, 1.0, 0.5]))
        if d[1] < -0.6 and c0 is not hc:
            continue  # keep the belly mouth clear
        tp = f.surface_point(c0, d, t_max=10.0)
        if tp is None:
            continue
        f.add(Cone(tp - d * 0.2, tp + d * 0.5 - np.array([0, 0, rng.uniform(1.8, 3.2)]), 0.8, rf(0.32)), k=0.25)
    # one great eye, small ears
    ec = P((0, -2.0, 1.0))
    f.sub(Sphere(ec, 1.3), k=0.2)
    f.add(Sphere(ec + Rh @ np.array([0, 0.3, 0]), 1.1), k=0.05)
    f.add(Torus(ec + Rh @ np.array([0, -0.2, 0]), Rh @ np.array([0, -1.0, 0]), 1.25, rf(0.3)), k=0.05)  # lid ring
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 2.2, 0.4, 1.6)), 0.8), k=0.2)  # small round ears
        f.sub(Sphere(P((sx * 0.5, -3.3, -0.5)), 0.32), k=0.05)  # nostrils
    # belly mouth: a wide vertical maw ringed by lips and fangs
    fwd_c = Rc @ np.array([0, -1.0, 0])
    bm = pel + np.array([0, 0, 4.0]) + fwd_c * 4.2 * s / 1.45 * 1.2
    surf = f.surface_point(pel + np.array([0, 0, 4.2]), fwd_c, t_max=12.0)
    if surf is not None:
        bm = surf
    Mrot = np.stack([np.array([1.0, 0, 0]), -fwd_c, np.array([0, 0, 1.0])], 1)
    f.sub(Ellipsoid(bm + fwd_c * 0.4, (2.0, 1.6, 3.4), Mrot), k=0.2)  # the maw
    f.add(Displace(Torus(bm - fwd_c * 0.2, fwd_c, 2.2, 0.6), lambda X, Y, Z: 0.1 * np.sin(X * 3), 0.12), k=0.15)  # lips (ring, stretched below)
    for j in range(14):
        a = 2 * math.pi * j / 14
        q = bm + np.array([math.cos(a) * 1.9, 0, math.sin(a) * 3.0]) - fwd_c * 0.3
        tip = bm + np.array([math.cos(a) * 1.0, 0, math.sin(a) * 1.6]) - fwd_c * 0.1
        f.add(Cone(q, tip, 0.42, rf(0.22)), k=0.03)  # fangs pointing inward
    # hands with huge hooked claws
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, -1.0, 0.2]), s=1.8, spread=30.0, curl=40.0, talon=2.6)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0, 2.3))[2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- buttress roots, leaves, a toppled log
    gops = []
    rn = crust_fn(seed + 3, amp=0.2, crack=0.06, cell=1.2)
    for (a0, a1, hg) in ((0.6, 1.6, 3.0), (2.0, 2.9, 2.4), (3.6, 4.4, 3.2)):
        pts = []
        for t in np.linspace(0, 1, 7):
            a = a0 + (a1 - a0) * t
            r = 20.0 - 3.0 * math.sin(t * math.pi)
            pts.append(np.array([math.cos(a) * r, math.sin(a) * r, H + 0.4 + hg * math.sin(t * math.pi)]))
        gops.append(("add", Displace(Tube(pts, [1.4, 1.3, 1.2, 1.2, 1.2, 1.3, 1.4]), rn, 0.25), 0.4))
    for _ in range(10):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(9.0, 20.0)
        p = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.2])
        gops.append(("add", Ellipsoid(p, (2.0, 0.9, 0.22), rot_matrix(0, 0, rng.uniform(0, 180))), 0.05))  # big leaves
    lg = np.array([-12.0, -11.0, H + 1.4])
    gops.append(("add", Displace(Cone(lg - np.array([4.0, -1.6, 0]), lg + np.array([4.0, -1.6, 0]), 1.5, 1.3), rn, 0.25), 0.1))  # log
    gf = field_from_ops(gops, config.vox(0.11), pad=0.6)
    Xg, Yg, Zg2 = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg2, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP
