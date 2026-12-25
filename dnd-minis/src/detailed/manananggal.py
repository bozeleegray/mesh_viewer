"""Manananggal, Medium, 25 mm base: the self-segmenting night vampire of Philippine (Visayan) folklore.
By night she severs her body at the waist; the upper half sprouts great bat wings and flies off to hunt,
trailing her entrails, while the lower half is left standing in the field. She hovers just above her own
standing legs, wings raised in a V, long hair streaming down her back, clawed hands reaching forward and
her long, thread-like tongue hanging from her open mouth, with coils of entrails hanging from her waist
down to the severed stump of her lower half below.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) at a small
scale, built twice: once standing (only the hips and legs kept, cut flat at the waist, with a wrap skirt
to the knee and bare feet) and once hovering above it (only the torso, arms and head kept, cut at the
waist). Wings: bat wings on a forearm, wrist and three finger bones with membranes between them
(`membrane.membrane_ops`), sized to stay inside the 25 mm base. Hands: the Ghoul's long clawed hands.
The entrails (four wandering tubes) join the two halves, so the model prints as one body.

Base (earth): packed earth with a few stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline
from detailed.undead import Tube, spline

META = {"name": "Manananggal", "diam": 25.0, "size": "M", "height": 22.0, "color": (120, 98, 96)}
TAGS = {"category": "monster", "race": "manananggal", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["claws", "tongue"], "gear": ["wrap skirt"], "armor": "none",
        "features": ["bat wings", "severed torso", "entrails", "long hair", "long tongue", "standing lower half"],
        "pose": "hovering above her own severed legs, wings raised, claws reaching"}
HEAD_TOP = None
S = 0.58


def _wing(sx, root, t_mem, rf):
    """Small raised bat wing: forearm, wrist, three finger bones, membranes; spans about 8.5 mm in x."""
    v = lambda x, y, z: root + np.array([sx * x, y, z])  # noqa: E731
    el = v(2.6, 1.8, 2.6)
    wr = v(4.6, 2.2, 5.8)
    tips = [v(5.6, 0.8, 9.0), v(8.2, 2.2, 6.0), v(8.4, 3.0, 2.0), v(5.6, 2.8, -2.6)]
    ops = [("add", Tube([root, el, wr], [0.62, 0.48, 0.4]), 0.25), ("add", Sphere(wr, 0.48), 0.1)]
    ops.append(("add", Cone(wr, wr + np.array([sx * 0.3, -0.7, 0.8]), 0.36, rf(0.3)), 0.06))  # thumb claw
    lines = []
    for tp in tips[:3]:
        mid = (wr + tp) / 2 + np.array([0, 0.5, 0.3])
        pts = [(1 - u) ** 2 * wr + 2 * (1 - u) * u * mid + u * u * tp for u in np.linspace(0, 1, 8)]
        ops.append(("add", Tube(pts, list(np.linspace(0.38, rf(0.32), len(pts)))), 0.06))
        lines.append(pts)
    lines.append([root + np.array([sx * 0.3, 0.6, -1.6]), root + np.array([sx * 1.2, 1.4, -2.8]), tips[3]])
    for a in range(3):
        ops += membrane_ops(polyline(lines[a]), polyline(lines[a + 1]), t_mem, nu=8, nv=3, scallop=0.24, sag=0.5,
                            hint=(0, 1.0, 0))
    ops += membrane_ops(polyline([root, el, wr]), polyline([root, (root + wr) / 2 + np.array([0, -0.2, 0.4]), wr]),
                        t_mem, nu=5, nv=2, sag=0.1, hint=(0, 1.0, 0), closed=True)
    return ops


def _clip(f, lo=None, hi=None):
    Zg = f.grid()[2]
    Zb = np.broadcast_to(Zg, f.d.shape)
    if lo is not None:
        f.d = np.maximum(f.d, lo - Zb).astype(np.float32)
    if hi is not None:
        f.d = np.maximum(f.d, Zb - hi).astype(np.float32)


def build(seed=2207):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.072)
    rf = config.r_feature
    G = H + 0.3
    sn = Noise3(0.5, seed)
    # ---------------------------------------------------------------- lower half: standing legs and hips
    pl = {"scale": S, "pelvis": (0.0, 1.6, G + 9.0), "pelvis_rot": (0, 0, 4), "span_mul": 0.9,
          "ankle": {-1: (-1.3, 1.4, G + 0.75), 1: (1.3, 2.0, G + 0.75)},
          "hand": {-1: (-3, 0, G + 8), 1: (3, 0, G + 8)}}
    JL = solve_pose(pl)
    ops = torso_ops(JL)
    for sx in (-1, 1):
        ops += leg_ops(JL, sx, trouser=0.95)
        an = JL[("ankle", sx)]
        ft = np.array([an[0], an[1] - 0.7, G + 0.35])
        ops.append(("add", Ellipsoid(ft, (0.6, 1.25, 0.42)), 0.35))  # bare foot
        for o in (-0.36, -0.12, 0.12, 0.36):
            ops.append(("add", Sphere(ft + np.array([o, -1.15, -0.02]), 0.24 if o else 0.3), 0.08))  # toes
    WL = JL["pelvis"][2] + 1.3  # waist cut of the lower half
    lo_f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, WL + 1.0), h)
    lo_f.apply_ops(ops)
    pel = JL["pelvis"]
    for j in range(12):  # wrap skirt to the knee, in folds
        a = 2 * math.pi * j / 12
        d = np.array([math.cos(a), math.sin(a), 0])
        top = pel + np.array([d[0] * 1.7, d[1] * 1.2, 1.2])
        bot = pel + np.array([d[0] * 2.4, d[1] * 1.9, -4.6])
        lo_f.add(Cone(top, bot, 0.6, 0.55), k=0.4)
    lo_f.add(Torus(pel + np.array([0, 0, 1.0]), (0, 0, 1.0), 1.85, rf(0.32)), k=0.1)  # waist sash
    _clip(lo_f, hi=WL)
    lo_f.sub(Ellipsoid(np.array([pel[0], pel[1], WL + 0.1]), (1.2, 0.9, 0.35)), k=0.15)  # hollow of the stump
    lo_f.add(Torus(np.array([pel[0], pel[1], WL - 0.05]), (0, 0, 1.0), 1.45, 0.3), k=0.15)  # torn rim
    # ---------------------------------------------------------------- upper half: hovering, winged
    pu = {"scale": S, "pelvis": (0.0, 1.0, WL + 3.6), "pelvis_rot": (14, 0, -4), "chest_rot": (10, 0, -4),
          "head_rot": (-16, 0, 6), "span_mul": 0.9, "head_scale": 1.1, "arm_mul": 1.05,
          "ankle": {-1: (-1, 0, WL), 1: (1, 0, WL)},
          "hand": {-1: (-3.0, -5.6, WL + 8.6), 1: (3.2, -5.2, WL + 7.4)},
          "elbow_pole": {-1: (-1.0, 0.4, -0.4), 1: (1.0, 0.4, -0.6)}}
    J = solve_pose(pu)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.3, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.9, bare_forearm=True)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.92)
    ops += hb
    WU = J["pelvis"][2] + 1.2  # waist cut of the upper half
    up_f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, G + 31.0), h)
    up_f.apply_ops(ops)
    for op, q, k in hd:
        up_f.apply(q, op, k)
    _clip(up_f, lo=WU)
    # open mouth and the long thread-like tongue
    up_f.sub(Ellipsoid(P((0, -2.2, -1.5)), np.array([0.42, 0.35, 0.3]) * J["hs"], J["Rh"]), k=0.06)
    m0 = P((0, -2.2, -1.55))
    up_f.add(Tube([m0, m0 + np.array([0.1, -0.8, -1.2]), m0 + np.array([-0.2, -1.1, -2.8]), m0 + np.array([0.2, -0.9, -4.2])],
                  [0.34, 0.33, 0.32, 0.36]), k=0.08)
    for sx in (-1, 1):
        fa = P((sx * 0.32, -2.15, -1.35))
        up_f.add(Cone(fa, fa + np.array([0, -0.1, -0.55]), 0.2, rf(0.3)), k=0.04)  # fangs
    # hair: a cap and long locks streaming down the back
    Rh, hs = J["Rh"], J["hs"]
    up_f.add(Ellipsoid(P((0, 0.35, 0.55)), np.array([2.1, 2.3, 2.05]) * hs, Rh), k=0.25)
    rng = np.random.default_rng(seed)
    for j in range(11):
        a = math.pi * (-0.1 + 1.2 * j / 10)
        root = P((math.cos(a) * 1.9, 0.5 + math.sin(a) * 1.5, 0.2))
        mid = root + np.array([math.cos(a) * 0.4, 1.6, -3.0])
        end = np.array([root[0] * 0.8 + rng.uniform(-0.4, 0.4), J["chest"][1] + 3.2 + rng.uniform(-0.4, 0.4), WU + rng.uniform(0.4, 2.0)])
        up_f.add(Tube(spline([root, mid, end], 4), [0.55] * 2 + [0.5] * 6 + [0.42] * 10), k=0.2)
    # clawed hands
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], J[("hand", sx)] - J[("elbow", sx)], np.array([0, 0.2, -1.0]), s=0.62,
              spread=16.0, curl=30.0, talon=1.0)
        for op, q, k in ho.ops:
            up_f.apply(q, op, k)
    # wings from the shoulder blades
    t_mem = config.fdm_pick(0.7, 1.05)
    wops = []
    for sx in (-1, 1):
        wops += _wing(sx, J["chest"] + Rc @ (np.array([sx * 1.5, 1.6, 1.3]) * s), t_mem, rf)
    up_f.apply_ops(wops)
    # entrails hanging from the waist down into the stump of the lower half
    top_c = np.array([J["pelvis"][0], J["pelvis"][1], WU + 0.3])
    bot_c = np.array([pel[0], pel[1], WL - 0.6])
    for j, (ox, oy, sw) in enumerate(((-0.7, -0.3, 1.0), (0.6, -0.4, -1.0), (0.1, 0.5, 0.8), (-0.3, 0.1, -0.6))):
        a0 = top_c + np.array([ox, oy, 0])
        a3 = bot_c + np.array([ox * 0.8, oy * 0.6, 0])
        pts = [a0 + (a3 - a0) * t + np.array([sw * 0.9 * math.sin(math.pi * (t * 2.2 + j * 0.4)),
                                              0.5 * math.sin(math.pi * (t * 1.7 + j)), 0]) for t in np.linspace(0, 1, 9)]
        up_f.add(Displace(Tube(pts, [0.55 + 0.05 * (j % 2)] * 9), lambda X, Y, Z: 0.05 * sn(X, Y, Z), 0.06), k=0.15)
    _clip(up_f, lo=WL - 1.0)
    HEAD_TOP = float(J["crown"][2] - H)
    m = None
    for f in (lo_f, up_f):
        X, Y, _ = f.grid()
        Zg = f.grid()[2]
        f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
        f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
        f.d[f.d == 0] = 1e-4
        part = f.to_manifold()
        pieces = part.decompose()
        if len(pieces) > 1:
            print("pieces", len(pieces), sorted(round(p.volume(), 2) for p in pieces)[-4:])
            part = max(pieces, key=lambda q: q.volume())
        m = part if m is None else m + part
    # a few stones on the ground
    gf = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 1.5), config.vox(0.08))
    cn = lambda X, Y, Z: 0.2 * sn(X, Y, Z)
    for (x, y, a, b, c) in ((-7.0, -4.0, 1.6, 1.3, 0.8), (6.8, -5.2, 1.3, 1.1, 0.7), (6.0, 5.6, 1.8, 1.4, 0.9), (-5.6, 6.4, 1.1, 1.0, 0.6)):
        gf.add(Displace(Ellipsoid(np.array([x, y, H + 0.1]), (a, b, c)), cn, 0.25), k=0.3)
    _clip(gf, lo=H - 0.6)
    gf.d[gf.d == 0] = 1e-4
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m + gf.to_manifold()


def measure_height(m):
    """Crown of the hovering head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/manananggal.py",
#  "items": [
#   {"id": "detail:manananggal", "name": "Manananggal", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/manananggal.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland"],
#     "features": ["bat wings", "entrails", "long hair", "long tongue", "severed torso", "standing lower half"],
#     "gear": ["wrap skirt"],
#     "origin": ["philippine"],
#     "pose": ["hovering above her own severed legs, wings raised, claws reaching"],
#     "race": ["manananggal"],
#     "role": ["predator"],
#     "weapons": ["claws", "tongue"]}}
#  ]}
# ///
