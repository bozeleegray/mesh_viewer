"""Selkie, Medium, 25 mm base: the seal-woman of Scottish and Irish folklore, who sheds her sealskin to walk
ashore as a woman and must return to the sea if she finds it again. She stands waist-deep in a
rock pool at the shore, newly risen, her long wet hair hanging down. She clutches her recovered
sealskin about her shoulders like a hooded mantle, the seal's head forming its hood and its
flippers and tail trailing down her back into the water. She beckons with one hand.

Body, wet shift, long hair and pool from the Rusalka (`rusalka.py`: human kit, clinging shift falling
into the water, centre-parted hair in long wet ropes, beckoning hand, solid pool slab with ripple
rings). Changes:
- Sealskin: a heavy, sleek, spotted pelt draped over her shoulders and back as a mantle, with the
  seal's head (rounded skull, big dark eyes, whiskered muzzle) forming a hood over her head, and its
  fore-flippers hanging at her shoulders. The hind flippers and tail fan out on the water behind her.
- The left hand holds the mantle closed at her chest instead of a garland.

Base (earth): the rock pool with ripple rings, seaweed-draped stones at the edge, a few shells and a
starfish.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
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

META = {"name": "Selkie", "diam": 25.0, "size": "M", "height": 22.0, "color": (120, 130, 136)}
TAGS = {"category": "monster", "race": "selkie", "creature_type": "fey", "role": "shapeshifter",
        "weapons": [], "gear": ["sealskin", "shift"], "armor": "none",
        "features": ["sealskin hood", "long hair", "flippers", "pool"], "pose": "waist-deep in a rock pool, beckoning, sealskin about her"}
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
            "hand": {-1: (-3.0, -4.6, Z(12.6)), 1: (1.0, -2.4, Z(11.6))},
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
    # ---- the sealskin: mantle over shoulders and back, seal-head hood, fore-flippers, tail on the water
    sn = Noise3(0.45, seed + 11)
    chest, up_c = J["chest"], J["Rc"] @ np.array([0, 0, 1.0])
    f.add(Displace(Ellipsoid(chest + up_c * 1.6 + J["Rc"] @ np.array([0, 0.9, 0]), np.array([3.4, 2.4, 1.8]) * s, J["Rc"]),
                   lambda X, Y, Z: 0.06 * sn(X, Y, Z), 0.08), k=0.5)  # over the shoulders
    back = [chest + J["Rc"] @ np.array([0, 2.0, 1.4]), chest + J["Rc"] @ np.array([0, 2.6, -2.4]), np.array([pel[0], pel[1] + 3.4, W + 0.8]),
            np.array([pel[0] + 0.6, pel[1] + 6.4, W + 0.3])]
    f.add(Displace(Tube(back, [2.6, 2.4, 2.0, 1.2]), lambda X, Y, Z: 0.06 * sn(X, Y, Z), 0.08), k=0.6)  # pelt down the back
    tl = back[-1]
    for sg in (-1, 1):
        f.add(Ellipsoid(tl + np.array([sg * 1.2, 1.2, 0]), (1.3, 0.8, 0.35), rot_matrix(0, 0, sg * 30)), k=0.3)  # hind flippers on the water
    for sx in (-1, 1):
        fl0 = J[("sh", sx)] + up_c * 0.4
        f.add(Ellipsoid(fl0 + np.array([sx * 0.4, -0.6, -1.4]), (0.5, 0.35, 1.5), rot_matrix(10, sx * 10, 0)), k=0.3)  # fore-flippers hanging
    hh = P((0, 0.6, 1.4))  # seal-head hood
    Rh = J["Rh"]
    f.add(Ellipsoid(hh, np.array([2.2, 2.4, 1.5]) * hs, Rh), k=0.4)
    snout = P((0, -1.6, 2.2))
    f.add(Ellipsoid(snout, np.array([0.9, 0.8, 0.6]) * hs, Rh), k=0.3)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 1.0, -1.0, 2.6)), 0.32), k=0.04)  # seal eyes
        for j in range(3):
            q = snout + Rh @ np.array([sx * 0.5, -0.4, -0.1 * j])
            f.add(Cone(q, q + Rh @ np.array([sx * 0.8, -0.3, -0.1 * j]), rf(0.2), rf(0.18)), k=0.02)  # whiskers
    for j in range(14):  # pelt spots
        a = rng.uniform(0, 2 * math.pi)
        d = _n(np.array([math.cos(a), 0.6 + 0.4 * math.sin(a), rng.uniform(-0.6, 0.6)]))
        q = f.surface_point(chest + J["Rc"] @ np.array([0, 1.6, 0]), d, t_max=6.0)
        if q is not None:
            f.sub(Sphere(q + d * 0.1, 0.32), k=0.04)
    # left hand clutching the mantle closed at the chest
    hl = J[("hand", 1)]
    f.add(Ellipsoid(hl, (0.55, 0.45, 0.6)), k=0.2)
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
    # seaweed-draped stones, shells, a starfish
    gops = []
    cn = Noise3(0.6, seed + 13)
    for (x, y, r) in ((-7.4, -3.0, 2.0), (7.0, -4.6, 1.8), (6.6, 4.6, 1.6), (-6.0, 6.0, 1.9)):
        c = np.array([x, y, W - 0.1])
        gops.append(("add", Displace(Ellipsoid(c, (r, r * 0.85, r * 0.7)), lambda X, Y, Z: 0.15 * cn(X, Y, Z), 0.2), 0.2))
        for j in range(3):
            a = 2 * math.pi * j / 3 + x
            p0 = c + np.array([math.cos(a) * r * 0.6, math.sin(a) * r * 0.6, r * 0.55])
            gops.append(("add", Tube([p0, p0 + np.array([math.cos(a) * 0.8, math.sin(a) * 0.8, -0.4]), p0 + np.array([math.cos(a) * 1.4, math.sin(a) * 1.4, -1.4])],
                                     [rf(0.3), rf(0.28), rf(0.26)]), 0.04))  # seaweed
    sc = np.array([-3.4, -8.4, W + 0.2])
    for j in range(5):
        a = 2 * math.pi * j / 5
        gops.append(("add", Cone(sc, sc + np.array([math.cos(a) * 1.1, math.sin(a) * 1.1, 0]), 0.38, rf(0.22)), 0.1))  # starfish
    for q in (np.array([3.0, -8.6, W + 0.2]), np.array([-8.6, 1.6, W + 0.2])):
        gops.append(("add", Ellipsoid(q, (0.6, 0.5, 0.35)), 0.05))  # shells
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
# {"path": "dnd-minis/src/detailed/selkie.py",
#  "items": [
#   {"id": "detail:selkie", "name": "Selkie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/selkie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["flippers", "long hair", "pool", "sealskin hood"],
#     "gear": ["sealskin", "shift"],
#     "origin": ["irish", "scottish"],
#     "pose": ["waist-deep in a rock pool, beckoning, sealskin about her"],
#     "race": ["selkie"],
#     "role": ["shapeshifter"]}}
#  ]}
# ///
