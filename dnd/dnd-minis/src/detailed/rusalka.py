"""Rusalka, Medium, 25 mm base: the drowned water spirit of Slavic folklore rising from a still forest
pool among lily pads, a pale, gaunt maiden in a long, clinging wet shift, her very long hair hanging in
wet ropes down past her waist and trailing into the water, one hand beckoning, the other trailing a
garland of water flowers.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`): slender, standing thigh-deep
in the pool so the legs vanish under the water (the water surface is a rippled disc the body passes
through, with ripple rings round her). Shift: a long-sleeved, high-necked linen shift falling straight in
clinging vertical folds into the water. Hair: a centre parting and long ropes of wet hair falling over the
shoulders and down the back to the water. Face: the kit face, gaunt, eyes downcast. Garland: a loop of
small water-lily flowers hanging from the left hand.

Base (earth): the pool: a flat rippled water surface filling most of the base with ripple rings, lily
pads with notched edges, two lily flowers, and reeds at the bank.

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
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube
from detailkit.sdf import OpList

META = {"name": "Rusalka", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 166, 160)}
TAGS = {"category": "monster", "race": "rusalka", "creature_type": "undead", "role": "lure",
        "weapons": ["drowning grasp"], "gear": ["shift", "flower garland"], "armor": "none",
        "features": ["long hair", "pale", "wet", "rising from water"], "pose": "rising from a pool, beckoning"}
HEAD_TOP = None


def build(seed=1861):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 1.0  # water surface
    Z = lambda z: W + z  # noqa: E731
    pose = {"scale": 0.92, "pelvis": (0.0, 0.8, Z(5.0)), "pelvis_rot": (-4, 0, 6), "chest_rot": (-6, 0, 8),
            "head_rot": (18, 0, -10), "span_mul": 0.88, "head_scale": 0.98, "arm_mul": 1.05,
            "ankle": {-1: (-1.6, 0.8, H - 6.0), 1: (1.6, 0.8, H - 6.0)},
            "hand": {-1: (-3.0, -4.6, Z(12.6)), 1: (3.6, -2.0, Z(5.6))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.8), 1: (1.0, 0.3, -0.6)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=-0.3, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05, bare_forearm=False)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.95)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    # shift: falling straight in clinging folds into the water
    pel, chest = J["pelvis"], J["chest"]
    for j in range(14):
        a = 2 * math.pi * j / 14
        d = np.array([math.cos(a), math.sin(a), 0])
        top = chest + d * 2.1 * s - np.array([0, 0, 1.0])
        bot = np.array([pel[0] + d[0] * 2.9, pel[1] + d[1] * 2.6, W - 0.6])
        f.add(Cone(top, bot, 0.65, 0.8), k=0.5)
    nk = J["neck"]
    f.add(Torus(nk - np.array([0, 0, 0.2]), (0, 0, 1.0), 1.0, rf(0.32)), k=0.08)  # high neckline
    # hair: centre parting, long wet ropes over the shoulders and down the back
    Rh, hs = J["Rh"], J["hs"]
    up_h = Rh @ np.array([0, 0, 1.0])
    f.add(Ellipsoid(P((0, 0.3, 0.6)), np.array([2.15, 2.35, 2.05]) * hs, Rh), k=0.25)  # hair cap
    f.sub(Cone(P((0, -2.0, 2.2)), P((0, 1.5, 2.2)), rf(0.14), rf(0.14)), k=0.04)  # centre parting
    for j in range(12):
        a = math.pi * (-0.05 + 1.1 * j / 11)
        root = P((math.cos(a) * 2.0, 0.4 + math.sin(a) * 1.6, 0.4))
        front = j in (0, 1, 10, 11)
        sh = J[("sh", -1 if math.cos(a) < 0 else 1)]
        mid = (sh + np.array([0, -1.0 if front else 0.8, 0.6])) if front else root + np.array([math.cos(a) * 0.6, 1.2, -4.0])
        end = np.array([root[0] * 1.1 + rng.uniform(-0.3, 0.3), root[1] + (-1.6 if front else 1.4), W - 0.3])
        f.add(Tube([root, mid, (mid + end) / 2 + np.array([0, 0.2, 0]), end], [0.55, 0.5, 0.48, 0.42]), k=0.2)
    # hands: beckoning (right), garland of lilies (left)
    for sx in (-1, 1):
        ho = OpList()
        palm = np.array([0, -1.0, 0.3]) if sx == -1 else np.array([0, 0, -1.0])
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]) + (np.array([0, 0, 0.6]) if sx == -1 else 0),
              palm, s=0.85, spread=12.0, curl=50.0 if sx == -1 else 28.0, talon=0.4)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    hl = J[("hand", 1)]
    loop = [hl + np.array([0.8 * math.sin(t), -0.6 * math.sin(t) * 0.5, -1.8 * (1 - math.cos(t)) / 2]) for t in np.linspace(0, 2 * math.pi, 14)]
    f.add(Tube(loop, [rf(0.3)] * len(loop)), k=0.04)  # garland stem
    for t in np.linspace(0.6, 5.6, 5):
        q = hl + np.array([0.8 * math.sin(t), -0.3 * math.sin(t), -1.8 * (1 - math.cos(t)) / 2])
        for k_ in range(5):
            a = 2 * math.pi * k_ / 5
            f.add(Cone(q, q + np.array([math.cos(a) * 0.45, math.sin(a) * 0.45, 0.2]), rf(0.26), rf(0.2)), k=0.03)  # tiny lilies
    # pool surface, ripple rings round her
    wn = Noise3(0.6, seed + 7)
    f.add(Displace(Box(np.array([0, 0, (H - 0.6 + W) / 2]), np.array([R_top, R_top, (W - H + 0.6) / 2]), 0.2), lambda X, Y, Z: 0.05 * wn(X, Y, Z), 0.08), k=0.4)  # solid pool to the water line
    for r in (3.6, 5.0, 6.6):
        f.add(Torus(np.array([pel[0], pel[1], W + 0.05]), (0, 0, 1.0), r, rf(0.22)), k=0.08)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # lily pads, lily flowers, reeds at the bank
    gops = []
    for c, r in (((-6.6, -4.4), 1.9), ((6.0, -5.6), 1.6), ((7.0, 3.6), 1.4), ((-5.4, 5.6), 1.7)):
        cc = np.array([c[0], c[1], W + 0.1])
        gops.append(("add", _FlatEllipse(cc, np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), r, r, config.fdm_pick(0.22, 0.3)), 0.04))
        a0 = math.atan2(-c[1], -c[0])
        gops.append(("sub", Box(cc + np.array([math.cos(a0), math.sin(a0), 0]) * r * 0.6, np.array([r * 0.6, 0.25, 0.6]), 0.0, rot_matrix(0, 0, math.degrees(a0))), 0.02))  # notch
    for c in ((-6.0, -4.0), (7.0, 3.4)):
        q = np.array([c[0], c[1], W + 0.45])
        for k_ in range(6):
            a = 2 * math.pi * k_ / 6
            gops.append(("add", Cone(q, q + np.array([math.cos(a) * 0.8, math.sin(a) * 0.8, 0.5]), 0.35, rf(0.22)), 0.04))
    for k_ in range(6):
        b = np.array([-9.0 + rng.uniform(-0.6, 0.6), 2.0 + k_ * 0.6, W - 0.2])
        gops.append(("add", Cone(b, b + np.array([rng.uniform(-0.4, 0.4), 0, rng.uniform(4.0, 6.0)]), 0.3, rf(0.22)), 0.04))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP
