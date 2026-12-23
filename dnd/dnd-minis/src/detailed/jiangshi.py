"""Jiangshi, Medium, 25 mm base: the hopping corpse of Chinese folklore, a stiff revenant in the robes and
hat of an old court official. It hops between the graves with its feet together, arms held rigid
straight out before it, and long nails on its hands. A paper talisman inked with a binding spell hangs
from the brim of its hat over its face.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `boot_ops`, `head_ops`), held stiff and
upright with the feet together and the arms level and straight ahead.
- Robe: an ankle-length official's robe of straight, heavy folds with a wide hem band, a square rank badge
  on the chest, a sash, and wide hanging sleeves with turned-back cuffs.
- Hands: long and bony, the fingers spread and ending in long, hooked nails (`ghoul._hand`).
- Head: a gaunt face with sunken cheeks and a long braided queue down the back.
- Hat: a round official's cap with an upturned brim, a domed crown and a knob finial.
- Talisman: a paper slip hanging from the brim with raised spell strokes.

Base (earth): a leaning stone grave marker, a paper lantern on a short post, and scattered paper
grave-money.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, boot_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Jiangshi", "diam": 25.0, "size": "M", "height": 24.0, "color": (88, 112, 104)}
TAGS = {"category": "monster", "race": "jiangshi", "creature_type": "undead", "role": "revenant",
        "weapons": ["claws"], "gear": ["talisman", "official's hat", "robe"], "armor": "none",
        "features": ["long nails", "paper talisman", "queue braid", "outstretched arms"],
        "pose": "hopping, feet together, arms held straight out"}
HEAD_TOP = None


def build(seed=2828):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    Z = lambda z: H + z  # noqa: E731
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 0.6, Z(14.4)), "pelvis_rot": (0, 0, 0), "chest_rot": (-3, 0, 0),
            "head_rot": (0, 0, 0), "span_mul": 0.95, "head_scale": 0.95, "arm_mul": 1.0,
            "ankle": {-1: (-1.15, 0.6, Z(1.4)), 1: (1.15, 0.6, Z(1.4))},
            "knee_pole": {-1: (0.0, -1.0, 0.0), 1: (0.0, -1.0, 0.0)},
            "hand": {-1: (-2.0, -7.4, Z(20.6)), 1: (2.0, -7.4, Z(20.6))},
            "elbow_pole": {-1: (-1.0, 0.0, -0.4), 1: (1.0, 0.0, -0.4)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=0.0, chest_mul=1.0)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0)
        bb, bd = boot_ops(J, sx, cuff=False, top=0.3, ground=H)
        ops += bb
        det += bd
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=0.9)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd + det:
        f.apply(q, op, k)
    hs, Rh = J["hs"], J["Rh"]
    for sx in (-1, 1):  # sunken cheeks
        f.sub(Sphere(P((sx * 1.35, -1.75, -1.0)), 0.45 * hs), k=0.15)
    # ---- robe: heavy straight folds from the chest to the ankles, hem band, sash, rank badge
    pel, chest = J["pelvis"], J["chest"]
    nf = 16
    for j in range(nf):
        a = 2 * math.pi * j / nf
        d = np.array([math.cos(a), math.sin(a), 0])
        top = chest + d * np.array([2.1, 1.5, 0]) - np.array([0, 0, 0.5])
        bot = np.array([pel[0] + d[0] * 3.0, pel[1] + d[1] * 2.6, Z(2.2)])
        f.add(Cone(top, bot, 0.7, 0.85), k=0.5)
    f.add(Torus(np.array([pel[0], pel[1], Z(2.5)]), (0, 0, 1.0), 2.85, rf(0.5)), k=0.3)  # hem band
    f.add(Torus(pel + np.array([0, 0, 1.3]), (0, 0, 1.0), 2.45, rf(0.45)), k=0.2)  # sash
    f.add(Torus(J["neck"] - np.array([0, 0, 0.4]), (0, 0, 1.0), 1.05, rf(0.36)), k=0.1)  # collar
    fwd_c = Rc @ np.array([0, -1.0, 0])
    bc = chest + fwd_c * 1.55 + np.array([0, 0, 0.1])
    f.add(Box(bc, np.array([1.2, 0.3, 1.2]), 0.12, Rc), k=0.1)  # rank badge
    for t in np.linspace(-0.7, 0.7, 3):  # badge: a crane in raised strokes
        f.add(Tube([bc + fwd_c * 0.3 + Rc @ np.array([-0.7, 0, t]), bc + fwd_c * 0.35 + Rc @ np.array([0, 0, t + 0.25]),
                    bc + fwd_c * 0.3 + Rc @ np.array([0.7, 0, t])], [rf(0.14)] * 3), k=0.02)
    # ---- wide hanging sleeves with turned-back cuffs
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(el, wr - ax * 0.3, 1.2, 1.45), k=0.3)
        f.add(Ellipsoid((el + wr) / 2 + np.array([0, 0, -1.4]), (1.0, 1.9, 1.3)), k=0.6)  # hanging sleeve
        f.add(Torus(wr - ax * 0.3, ax, 1.25, rf(0.42)), k=0.1)  # cuff
        ho = OpList()
        _hand(ho, wr, ax, np.array([0, 0, -1.0]), s=0.95, spread=10.0, curl=8.0, talon=1.5)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # ---- queue braid down the back
    bk = P((0, 1.9, -0.6))
    pts = [bk, bk + np.array([0, 0.5, -2.0]), chest + np.array([0, 2.0, -0.8]), chest + np.array([0.3, 2.1, -3.4])]
    f.add(Tube(pts, [0.45, 0.4, 0.38, 0.32]), k=0.2)
    for t in np.linspace(0.15, 0.95, 8):
        q = pts[1] + (pts[3] - pts[1]) * t
        f.add(Sphere(q, 0.43), k=0.05)  # braid plaits
    # ---- official's hat: upturned brim, domed crown, finial
    up_h = Rh @ np.array([0, 0, 1.0])
    hat0 = P((0, 0.1, 1.2))
    f.add(Torus(hat0, up_h, 2.15 * hs, rf(0.5)), k=0.15)  # upturned brim
    f.add(Ellipsoid(hat0 + up_h * 0.3, np.array([2.15, 2.25, 0.5]) * hs, Rh), k=0.2)  # brim plate
    f.add(Ellipsoid(hat0 + up_h * 0.9, np.array([1.8, 1.9, 1.35]) * hs, Rh), k=0.3)  # domed crown
    f.add(Sphere(hat0 + up_h * 2.45, 0.42), k=0.12)  # knob finial
    # ---- paper talisman hanging from the front of the brim over the face
    fwd_h = Rh @ np.array([0, -1.0, 0])
    tal = P((0, -2.6, -0.2))
    f.add(Box(tal + up_h * 0.6, np.array([0.7, 0.2, 1.6]), 0.08, Rh), k=0.05)
    f.add(Cone(tal + up_h * 2.1, P((0, -2.0, 1.25)), rf(0.24), rf(0.24)), k=0.08)  # tie to the brim
    for zz in (-0.5, 0.2, 0.9, 1.6):  # inked spell strokes, raised
        f.add(Cone(tal + fwd_h * 0.22 + up_h * zz + Rh @ np.array([-0.4, 0, 0]),
                   tal + fwd_h * 0.22 + up_h * (zz + 0.15) + Rh @ np.array([0.4, 0, 0]), rf(0.12), rf(0.12)), k=0.02)
    f.add(Cone(tal + fwd_h * 0.22 + up_h * -0.8, tal + fwd_h * 0.22 + up_h * 1.9, rf(0.12), rf(0.12)), k=0.02)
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
    # ---- grave marker, lantern on a post, paper money
    gops = []
    gm = np.array([-6.6, 5.6, H])
    M = rot_matrix(-8, 10, 25)
    gops.append(("add", Box(gm + M @ np.array([0, 0, 3.0]), np.array([1.9, 0.6, 3.0]), 0.3, M), 0.1))
    gops.append(("add", Box(gm + M @ np.array([0, 0, 6.1]), np.array([2.2, 0.75, 0.3]), 0.15, M), 0.1))  # cap stone
    for zz in (4.6, 3.6, 2.6, 1.6):  # carved characters
        gops.append(("sub", Box(gm + M @ np.array([0, -0.62, zz]), np.array([0.5, 0.12, 0.3]), 0.05, M), 0.03))
    lp = np.array([6.8, 4.6, H])
    gops.append(("add", Cone(lp, lp + np.array([0, 0, 5.2]), 0.35, 0.3), 0.1))  # post
    gops.append(("add", Cone(lp + np.array([0, 0, 5.0]), lp + np.array([0, -1.4, 5.0]), 0.25, 0.25), 0.05))  # arm
    lc = lp + np.array([0, -1.4, 3.6])
    gops.append(("add", Cone(lp + np.array([0, -1.4, 5.0]), lc + np.array([0, 0, 1.1]), 0.18, 0.18), 0.03))  # cord
    gops.append(("add", Ellipsoid(lc, (1.0, 1.0, 1.15)), 0.0))  # paper lantern
    for zz in (-0.6, 0.0, 0.6):
        gops.append(("add", Torus(lc + np.array([0, 0, zz]), (0, 0, 1.0), math.sqrt(max(1.0 - (zz / 1.15) ** 2, 0.1)) * 1.0, rf(0.14)), 0.02))  # ribs
    rng = np.random.default_rng(seed)
    for j in range(7):
        x, y = rng.uniform(-9, 9), rng.uniform(-9, 3)
        if math.hypot(x, y) > 9.5 or math.hypot(x, y - 0.6) < 4.0:
            continue
        Mm = rot_matrix(rng.uniform(-8, 8), rng.uniform(-8, 8), rng.uniform(0, 180))
        gops.append(("add", Box(np.array([x, y, H + 0.1]), np.array([0.6, 0.6, 0.18]), 0.05, Mm), 0.05))  # grave money
        gops.append(("sub", Box(np.array([x, y, H + 0.3]), np.array([0.18, 0.18, 0.2]), 0.02, Mm), 0.02))  # square hole
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (hat excluded)."""
    return HEAD_TOP
