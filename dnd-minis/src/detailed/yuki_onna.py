"""Yuki-onna, Medium, 25 mm base: the snow woman of Japanese folklore, a pale spirit who appears to
travellers lost in a blizzard and breathes on them a frost that freezes them where they stand. She
drifts out of a snowdrift in a white kimono, her long straight hair streaming in the wind, one hand
raised beside her lips as she breathes out a curling plume of frost glittering with ice crystals.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), slender and upright.
- Kimono: a long, straight robe falling in folds and melting into the drift with no feet showing,
  crossed lapels, a broad obi sash with a flat bow at the back, and long hanging furisode sleeves.
- Hair: a centre parting and long straight hair falling to the knees, swept to one side by the
  wind in ropes, with a few strands across the face.
- Frost breath: a curling, noisy plume from the lips with six-pointed ice crystals along it.
- Hands: slender, the raised one palm-out beside the mouth (`ghoul._hand`).

Base: banked, wind-carved snowdrifts swirling round the hem, a snow-capped stone lantern with icicles,
and two snow-laden bamboo stalks.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Yuki-onna", "diam": 25.0, "size": "M", "height": 23.0, "color": (214, 222, 232)}
TAGS = {"category": "monster", "race": "yuki-onna", "creature_type": "fey", "role": "spirit",
        "weapons": ["frost breath"], "gear": ["kimono", "obi"], "armor": "none",
        "features": ["long hair", "frost breath", "ice crystals", "snowdrift"],
        "pose": "drifting, hand raised, breathing frost"}
HEAD_TOP = None


def build(seed=1212):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.087)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.92, "pelvis": (0.0, 0.6, Z(13.6)), "pelvis_rot": (-2, 0, 6), "chest_rot": (-4, 0, 10),
            "head_rot": (6, 0, -14), "span_mul": 0.85, "head_scale": 0.98, "arm_mul": 1.0,
            "ankle": {-1: (-1.2, 0.6, Z(1.2)), 1: (1.2, 0.6, Z(1.2))},
            "hand": {-1: (-1.6, -4.0, Z(21.2)), 1: (3.4, 0.4, Z(10.6))},
            "elbow_pole": {-1: (-1.0, 0.0, -1.0), 1: (1.0, 0.3, -0.4)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.4, chest_mul=0.9)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    # ---- kimono: straight folds from the chest to the drift
    pel, chest = J["pelvis"], J["chest"]
    for j in range(16):
        a = 2 * math.pi * j / 16
        d = np.array([math.cos(a), math.sin(a), 0])
        top = chest + d * np.array([1.9, 1.4, 0]) - np.array([0, 0, 0.6])
        bot = np.array([pel[0] + d[0] * 2.7 + 0.3, pel[1] + d[1] * 2.5 + 0.6, Z(0.8)])
        f.add(Cone(top, bot, 0.65, 0.85), k=0.5)
    fwd_c, up_c, sd_c = Rc @ np.array([0, -1.0, 0]), Rc @ np.array([0, 0, 1.0]), Rc @ np.array([1.0, 0, 0])
    nk = J["neck"]
    f.add(Ellipsoid(chest + up_c * 0.2, np.array([3.1, 2.35, 3.0]) * s, Rc), k=0.6)  # kimono bodice over the chest
    f.add(Ellipsoid(chest + up_c * 2.0, np.array([3.9, 1.9, 1.2]) * s, Rc), k=0.8)  # soft sloping shoulders
    for sx in (-1, 1):  # crossed lapels
        f.add(Tube([nk + sd_c * sx * 0.9 - up_c * 0.3 + fwd_c * 0.4, chest + fwd_c * 1.7 + sd_c * sx * 0.3 + up_c * 0.6,
                    chest + fwd_c * 1.8 - sd_c * sx * 0.6 - up_c * 1.2], [rf(0.32)] * 3), k=0.1)
    obi_c = chest - up_c * 2.0
    f.add(Ellipsoid(obi_c, np.array([2.75, 2.25, 1.05]) * s, Rc), k=0.3)  # obi
    f.add(Torus(obi_c, up_c, 2.1 * s, rf(0.22)), k=0.04)  # obi cord
    bow = obi_c - fwd_c * 2.0
    f.add(Box(bow, np.array([1.6, 0.4, 0.9]), 0.25, Rc), k=0.15)  # flat bow at the back
    f.add(Box(bow - up_c * 1.2 - fwd_c * 0.1, np.array([0.8, 0.3, 1.0]), 0.2, Rc), k=0.15)
    # ---- long hanging sleeves
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(el, wr - ax * 0.2, 1.0, 1.2), k=0.3)
        hang = (el + wr) / 2 + np.array([0, 0.3, -2.0])
        f.add(Ellipsoid(hang, (0.8, 1.6, 2.2)), k=0.7)  # furisode sleeve hanging from the forearm
        ho = OpList()
        palm = np.array([0, -0.6, 0.3]) if sx == -1 else np.array([0, 0, -1.0])
        _hand(ho, wr, ax + (np.array([0, 0, 0.8]) if sx == -1 else 0), palm, s=0.8, spread=10.0, curl=14.0, talon=0.3)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # ---- hair: centre parting, long straight ropes swept to her left by the wind
    Rh, hs = J["Rh"], J["hs"]
    f.add(Ellipsoid(P((0, 0.3, 0.6)), np.array([2.15, 2.35, 2.05]) * hs, Rh), k=0.25)
    f.sub(Cone(P((0, -2.0, 2.2)), P((0, 1.5, 2.2)), rf(0.14), rf(0.14)), k=0.04)
    for j in range(11):
        a = math.pi * (-0.1 + 1.2 * j / 10)
        root = P((math.cos(a) * 1.9, 0.6 + math.sin(a) * 1.5, 0.2))
        mid = root + np.array([0.8 + 0.1 * j, 1.6, -4.0])
        end = np.array([root[0] + 3.0 + rng.uniform(-0.4, 0.4), root[1] + 2.6, Z(6.5 + rng.uniform(-0.8, 0.8))])
        f.add(Tube([root, mid, (mid + end) / 2 + np.array([0.6, 0.2, 0]), end], [0.5, 0.46, 0.42, 0.36]), k=0.2)
    # ---- frost breath with ice crystals
    mouth = P((0, -2.3, -1.2))
    fwd_h = Rh @ np.array([0, -1.0, 0])
    nz = Noise3(0.4, seed + 3)
    wp = [mouth, mouth + fwd_h * 1.6 + np.array([0, 0, 0.3]), mouth + fwd_h * 3.4 + np.array([0.6, 0, 0.2]),
          mouth + fwd_h * 4.8 + np.array([1.2, 0, -0.6]), mouth + fwd_h * 5.6 + np.array([1.8, 0, -1.8])]
    f.add(Displace(Tube(wp, [0.35, 0.55, 0.7, 0.75, 0.6]), lambda X, Y, Z: 0.12 * nz(X, Y, Z), 0.15), k=0.2)
    for q in (wp[2] + np.array([0, 0, 0.8]), wp[3] + np.array([0, -0.6, 0.6]), wp[4] + np.array([0, -0.5, 0.2])):
        for k_ in range(3):  # six-pointed ice crystal (three crossing bars)
            a = math.pi * k_ / 3
            d = np.array([math.cos(a), 0, math.sin(a)]) * 0.75
            f.add(Cone(q - d, q + d, rf(0.2), rf(0.2)), k=0.02)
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
    # ---- snowdrifts, a snow-capped stone lantern, bamboo
    gops = []
    sn = Noise3(0.8, seed + 5)
    for (x, y, rx, ry, rz) in ((0.4, 1.0, 4.4, 3.8, 1.6), (-3.6, -3.0, 3.4, 2.4, 1.1), (4.2, 4.6, 3.6, 2.6, 1.3),
                               (-6.0, 5.0, 3.0, 2.2, 0.9), (6.4, -5.0, 2.6, 2.0, 0.8)):
        gops.append(("add", Displace(Ellipsoid((x, y, H), (rx, ry, rz)), lambda X, Y, Z: 0.12 * sn(X, Y, Z), 0.15), 0.8))
    lc = np.array([-7.0, -2.0, H])
    gops.append(("add", Box(lc + np.array([0, 0, 1.6]), np.array([0.6, 0.6, 1.6]), 0.15), 0.1))  # post
    gops.append(("add", Box(lc + np.array([0, 0, 3.7]), np.array([1.2, 1.2, 0.6]), 0.2), 0.1))  # light box
    gops.append(("sub", Box(lc + np.array([0, -1.2, 3.7]), np.array([0.5, 0.3, 0.35]), 0.05), 0.03))  # window
    gops.append(("add", Box(lc + np.array([0, 0, 4.6]), np.array([1.8, 1.8, 0.25]), 0.15), 0.1))  # roof
    gops.append(("add", Displace(Ellipsoid(lc + np.array([0, 0, 4.95]), (1.9, 1.9, 0.6)), lambda X, Y, Z: 0.08 * sn(X, Y, Z), 0.1), 0.2))  # snow cap
    for sx in (-1, 1):
        for sy in (-1, 1):
            q = lc + np.array([sx * 1.6, sy * 1.6, 4.4])
            gops.append(("add", Cone(q, q - np.array([0, 0, 1.0]), rf(0.26), rf(0.2)), 0.03))  # icicles
    for bx, by, bh in ((7.4, 2.0, 9.0), (8.4, 0.2, 7.0)):
        b = np.array([bx, by, H])
        gops.append(("add", Cone(b, b + np.array([-0.4, 0, bh]), 0.45, 0.38), 0.05))
        for z in np.arange(1.6, bh, 1.8):
            gops.append(("add", Torus(b + np.array([-0.4 * z / bh, 0, z]), (0, 0, 1.0), 0.45, rf(0.16)), 0.03))  # nodes
        gops.append(("add", Ellipsoid(b + np.array([-0.4, 0, bh + 0.2]), (0.7, 0.7, 0.4)), 0.1))  # snow
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yuki_onna.py",
#  "items": [
#   {"id": "detail:yuki_onna", "name": "Yuki-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/yuki_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic"],
#     "features": ["frost breath", "ice crystals", "long hair", "snowdrift"],
#     "gear": ["kimono", "obi"],
#     "origin": ["japanese"],
#     "pose": ["drifting, hand raised, breathing frost"],
#     "race": ["yuki-onna"],
#     "role": ["spirit"],
#     "weapons": ["frost breath"]}}
#  ]}
# ///
