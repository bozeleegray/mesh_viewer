"""Headless Horseman, Large, 50 mm base: a headless rider in a long coat and billowing cape on a gaunt
black warhorse pawing at a moonlit graveyard road, a carved, grinning jack-o'-lantern held high in one
hand and a sabre levelled forward in the other.

Horse on the Horse kit (`horse.horse_ops`, as for the Nightmare): barrel, chest, hindquarters, arched
neck, long head and slim legs, the right foreleg raised pawing, ribs and hip bones showing, a crest of
mane strands and a long, flowing tail. Tack: a saddle with a raised cantle and pommel, a saddle blanket,
stirrups, and reins from the bit to the rider's sword hand.

Rider on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`) seated astride,
the knees gripping the flanks and the boots in the stirrups. No head: a cut neck stump inside a high,
turned-up coat collar. A long riding coat with skirts falling over the horse's flanks, a cape streaming
back from the shoulders. Right hand: a jack-o'-lantern held aloft (a ribbed pumpkin with carved
triangular eyes, a jagged grin and a curled stem). Left hand: a sabre (`parts.sword_ops`) levelled forward.

Base (rocky): a graveyard road with a leaning, broken headstone, a stump and loose stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.horse import horse_ops
from detailed.human import arm_ops, boot_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import sword_ops

META = {"name": "Headless Horseman", "diam": 50.0, "size": "L", "height": 44.0, "color": (60, 56, 58)}
TAGS = {"category": "monster", "race": "headless horseman", "creature_type": "undead", "role": "rider",
        "weapons": ["sabre", "jack-o'-lantern"], "gear": ["horse", "saddle", "cape", "coat"], "armor": "none",
        "features": ["headless", "mounted", "jack-o'-lantern"], "pose": "mounted, lantern raised, sabre levelled"}
HEAD_TOP = None


def build(seed=1031):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.13)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 1.6
    ops, info = horse_ops(H, raise_fore=-1, head_pitch=58.0, neck_up=1.0, s=s, y0=y0)
    for j in range(5):  # ribs and hip bones under the hide
        y = y0 + (-2.6 + 1.6 * j) * s
        for sx in (-1, 1):
            ops.append(("add", Cone(np.array([sx * 3.9 * s, y, H + 16.8 * s]), np.array([sx * 3.75 * s, y + 0.9 * s, H + 12.8 * s]), 0.5, 0.4), 0.7))
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(np.array([sx * 3.3 * s, y0 + 4.8 * s, H + 18.4 * s]), np.array([0.8, 1.2, 0.6]) * s), 0.8))
    # mane: a crest of swept strands
    crest = info["crest"]
    for i, c in enumerate(crest):
        for sx in (-0.35, 0.35):
            d = _n(np.array([sx, 1.0, -0.2 + rng.uniform(-0.2, 0.2)]))
            ops.append(("add", Cone(c + np.array([sx, 0, -0.2]), c + d * 3.0 + np.array([sx * 1.5, 0, -1.2]), 0.7, rf(0.3)), 0.2))
    # tail: a long plume flowing back and down
    tr = info["tail_root"]
    ctrl = [tr, tr + np.array([0, 2.6, 0.6]) * s, tr + np.array([0.4, 3.6, -2.6]) * s, tr + np.array([0.8, 3.6, -6.4]) * s]
    tp = [((1 - t) ** 3 * ctrl[0] + 3 * (1 - t) ** 2 * t * ctrl[1] + 3 * (1 - t) * t * t * ctrl[2] + t ** 3 * ctrl[3]) for t in np.linspace(0, 1, 10)]
    for i in range(9):
        ops.append(("add", Cone(tp[i], tp[i + 1], (1.0 - 0.05 * i) * s, (1.0 - 0.05 * (i + 1)) * s), 0.3))
    # ---- saddle, blanket
    back_z = H + 19.3 * s
    sc = np.array([0.0, y0 + 0.6 * s, back_z])
    ops.append(("add", Ellipsoid(sc + np.array([0, 0, -0.3]), np.array([4.6, 3.6, 0.8]) * s), 0.4))  # blanket over the back
    ops.append(("add", Ellipsoid(sc + np.array([0, 0, 0.4]), np.array([2.6, 3.0, 0.7]) * s), 0.3))  # seat
    ops.append(("add", Ellipsoid(sc + np.array([0, 2.6, 1.1]) * np.array([1, 1, 1]) + np.array([0, 0.6, 0]), np.array([2.4, 0.7, 1.2]) * s), 0.2))  # cantle
    ops.append(("add", Ellipsoid(sc + np.array([0, -3.4, 0.9]), np.array([1.4, 0.8, 1.0]) * s), 0.2))  # pommel
    # ---- rider
    rs = 1.3
    seat = sc + np.array([0, 0.3, 1.2 * s])
    pose = {"scale": rs, "pelvis": tuple(seat + np.array([0, 0, 0.6])), "pelvis_rot": (-6, 0, 0), "chest_rot": (-6, 0, 0),
            "head_rot": (0, 0, 0), "span_mul": 1.0, "head_scale": 1.0,
            "ankle": {-1: (-5.6 * s, y0 - 1.4 * s, H + 12.2 * s), 1: (5.6 * s, y0 - 1.4 * s, H + 12.2 * s)},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.0), 1: (0.6, -1.0, 0.0)},
            "hand": {-1: (-5.6, y0 - 3.0, seat[2] + 17.6), 1: (4.6, y0 - 9.0, seat[2] + 9.0)},
            "elbow_pole": {-1: (-1.0, 0.4, -0.4), 1: (1.0, 0.2, -0.8)}}
    J = solve_pose(pose)
    Rc = J["Rc"]
    rops = torso_ops(J, belly=0.0, chest_mul=1.05)
    det = []
    for sx in (-1, 1):
        rops += arm_ops(J, sx, sleeve=1.2)
        rops += leg_ops(J, sx, trouser=1.1)
        bb, bd = boot_ops(J, sx, cuff=True, top=0.55)
        rops += bb
        det += bd
        an = J[("ankle", sx)]
        rops.append(("add", Torus(an + np.array([0, -0.8, -1.4]), (1.0, 0, 0), 1.1, rf(0.4)), 0.05))  # stirrup
        rops.append(("add", Cone(an + np.array([0, -0.8, -0.3]), sc + np.array([sx * 3.0 * s, -0.4, -0.4]), rf(0.4), rf(0.4)), 0.05))  # leather
    ops += rops
    f = field_from_ops(ops, h, pad=6.0)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.5, seed)
    f.d[band] = (f.d[band] + 0.03 * n1(Xb, Yb, Zb)).astype(np.float32)
    for op, q, k in det:
        f.apply(q, op, k)
    up_c, fwd_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    # no head: neck stump and a high turned-up collar
    nk = J["neck"]
    f.add(Cone(nk, nk + up_c * 1.2, 1.15 * rs, 1.1 * rs), k=0.2)
    f.sub(Cone(nk + up_c * 1.2, nk + up_c * 3.0, 1.5, 1.5), k=0.05)  # cut flat
    f.add(Cone(nk - up_c * 0.4, nk + up_c * 1.9, 1.6 * rs, 2.0 * rs), k=0.2)  # high collar
    f.sub(Cone(nk + up_c * 0.9, nk + up_c * 3.2, 1.35 * rs, 1.75 * rs), k=0.08)  # its hollow round the stump
    # coat skirts over the flanks, and a streaming cape
    pel = J["pelvis"]
    for sx in (-1, 1):
        for j in range(4):
            top = pel + np.array([sx * 2.6, -1.4 + 1.3 * j, 0.6])
            bot = np.array([sx * (5.0 + 0.2 * j) * s, top[1] + 0.8, H + (14.4 - 0.6 * j) * s])
            f.add(Cone(top, bot, 0.9, 1.1), k=0.5)
    for j in range(7):
        u = -1 + 2 * j / 6
        top = J["chest"] + np.array([0, 2.2, 2.4]) + np.array([u * 3.0, 0, 0])
        bot = top + np.array([u * 2.4, 6.5 + rng.uniform(-0.8, 0.8), -9.5 + 1.5 * math.sin(j * 1.3)])
        f.add(Cone(top, bot, 0.8, 1.05), k=0.7)
    # jack-o'-lantern held aloft (right hand), sabre levelled (left hand)
    hr = J[("hand", -1)]
    for op, q, k in sum(fist_ops(hr, (0, 0, 1.0), (-1.0, 0, 0), s=rs, rh=0.6), []):
        f.apply(q, op, k)
    pc = hr + np.array([0, -0.2, 2.6])
    for j in range(8):  # ribbed pumpkin
        a = 2 * math.pi * j / 8
        f.add(Ellipsoid(pc + np.array([math.cos(a), math.sin(a), 0]) * 0.9, (1.15, 1.15, 1.6), rot_matrix(0, 0, math.degrees(a))), k=0.4)
    f.add(Cone(pc + np.array([0, 0, 1.4]), pc + np.array([0.5, 0.2, 2.4]), 0.4, rf(0.3)), k=0.1)  # stem
    for sx in (-1, 1):  # carved eyes
        e = pc + np.array([sx * 0.75, -1.9, 0.45])
        f.sub(Cone(e + np.array([0, 0, 0.35]), e - np.array([0, 0, 0.25]), 0.15, 0.45), k=0.03)
    f.sub(Box(pc + np.array([0, -1.9, -0.5]), np.array([1.2, 0.5, 0.28]), 0.1), k=0.05)  # grin
    for x in (-0.6, 0.0, 0.6):
        f.add(Cone(pc + np.array([x, -1.8, -0.25]), pc + np.array([x, -1.85, -0.55]), rf(0.26), rf(0.2)), k=0.03)  # teeth
    hl = J[("hand", 1)]
    sd = _n(np.array([-0.1, -1.0, 0.25]))  # pommel -> tip
    for op, q, k in sum(fist_ops(hl, sd, (1.0, 0, 0.2), s=rs, rh=config.r_haft(0.45)), []):
        f.apply(q, op, k)
    blade = 12.0
    tip = hl + sd * (blade + 2.2) * 1.0
    f.apply_ops(sword_ops(tip, -sd, blade_len=blade, spin=0.0))
    # reins: bit to the sword hand
    for sx in (-1, 1):
        f.add(Cone(info["poll"] + np.array([sx * 1.2, -2.0, -3.0]), hl + np.array([sx * 0.4, 0.6, -0.4]), rf(0.32), rf(0.32)), k=0.05)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(nk[2] + 2.0 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- graveyard road: a leaning broken headstone, a stump, stones
    gops = []
    hs_ = np.array([-15.0, 9.0, H])
    Mh = rot_matrix(12, -8, 20)
    gops.append(("add", Box(hs_ + Mh @ np.array([0, 0, 3.0]), np.array([2.6, 0.7, 3.0]), 0.3, Mh), 0.2))
    gops.append(("add", Ellipsoid(hs_ + Mh @ np.array([0, 0, 6.0]), np.array([2.6, 0.7, 1.4]), Mh), 0.2))  # round top
    gops.append(("sub", Box(hs_ + Mh @ np.array([1.8, 0, 6.2]), np.array([1.2, 1.0, 1.6]), 0.0, Mh @ rot_matrix(0, 30, 0)), 0.05))  # broken
    gops.append(("sub", Box(hs_ + Mh @ np.array([0, -0.72, 4.0]), np.array([1.6, 0.12, 0.12]), 0.02, Mh), 0.02))  # inscription
    gops.append(("sub", Box(hs_ + Mh @ np.array([0, -0.72, 3.2]), np.array([1.2, 0.12, 0.12]), 0.02, Mh), 0.02))
    sc2 = np.array([15.0, -10.0, H])
    gops.append(("add", Cone(sc2, sc2 + np.array([0.3, 0.2, 4.0]), 2.0, 1.4), 0.4))  # stump
    for c, r in (((-10.0, -16.0), 1.0), ((12.0, 14.0), 1.2), ((-18.0, -4.0), 0.9), ((4.0, 19.0), 0.8)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.2), (r * 1.2, r, r * 0.7)), 0.2))
    ground = field_from_ops(gops, config.vox(0.112), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the coat collar above the base top (lantern and sabre excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/headless_horseman.py",
#  "items": [
#   {"id": "detail:headless_horseman", "name": "Headless Horseman", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/headless_horseman.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["headless", "jack-o'-lantern", "mounted"],
#     "gear": ["cape", "coat", "horse", "saddle"],
#     "origin": ["germanic", "irish", "scottish"],
#     "pose": ["mounted, lantern raised, sabre levelled"],
#     "race": ["headless horseman"],
#     "role": ["rider"],
#     "weapons": ["jack-o'-lantern", "sabre"]}}
#  ]}
# ///
