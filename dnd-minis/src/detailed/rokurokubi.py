"""Rokurokubi, Medium, 25 mm base: the long-necked woman of Japanese folklore, who by day seems an
ordinary woman but by night stretches her neck to impossible lengths to spy on, frighten and lap the
lamp oil of sleepers. She kneels-stands in her kimono by a paper floor lantern, and her neck snakes up,
loops over itself and curls down so that her face peers out from beside the lantern.

Body and kimono as for the Yuki-onna (`yuki_onna.py`: human kit, straight-fold kimono with an obi bow,
hanging furisode sleeves, bodice), one hand raised to her cheek and the other at her side. The head
(`human.head_ops`) is moved to the end of a long neck: a smooth spline tube rising from the collar,
looping once and descending. It has a geisha-style bun with combs and pins, and a calm, sly face with a
long tongue lapping toward the lamp.

Base (flagstone): a tall paper andon floor lantern on a wooden frame with an oil dish, and a folded futon.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Rokurokubi", "diam": 25.0, "size": "M", "height": 24.0, "color": (196, 170, 160)}
TAGS = {"category": "monster", "race": "rokurokubi", "creature_type": "monstrosity", "role": "spirit",
        "weapons": [], "gear": ["kimono", "obi", "hair pins", "lantern"], "armor": "none",
        "features": ["long neck", "hair bun", "long tongue", "lantern"],
        "pose": "standing, neck looping round to the lantern"}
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
            "hand": {-1: (-2.6, -3.0, Z(16.2)), 1: (3.4, 0.4, Z(10.6))},
            "elbow_pole": {-1: (-1.0, 0.0, -1.0), 1: (1.0, 0.3, -0.4)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=-0.4, chest_mul=0.9)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05)
    # the long neck: up from the collar, a loop, and down to the face beside the lantern
    nk0 = J["neck"] + np.array([0, 0.1, 0.6])
    ctrl = [nk0, nk0 + np.array([0.2, 0.6, 3.0]), np.array([0.8, 1.6, Z(24.5)]), np.array([3.2, 2.4, Z(26.0)]),
            np.array([4.6, 0.2, Z(24.0)]), np.array([2.6, -1.4, Z(22.4)]), np.array([3.4, -3.0, Z(19.5)]), np.array([5.0, -3.6, Z(16.2)])]
    neck = spline(ctrl, 8)
    J = dict(J)
    J["head"] = neck[-1] + np.array([0.3, -0.6, -1.4])
    J["Rh"] = rot_matrix(18, 0, 30)
    J["crown"] = J["head"] + J["Rh"] @ (np.array([0, 0.2, 2.35]) * J["hs"])
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(31.0)), h)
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
    # ---- the neck itself, smooth and slender, with a soft collar where it leaves the kimono
    f.add(Tube(neck, [0.62] * len(neck)), k=0.3)
    f.add(Torus(nk0, (0, 0, 1.0), 0.75, rf(0.28)), k=0.08)
    # ---- hair: smooth cap with a geisha-style bun, combs and pins
    Rh, hs = J["Rh"], J["hs"]
    f.add(Ellipsoid(P((0, 0.4, 0.6)), np.array([2.15, 2.3, 2.1]) * hs, Rh), k=0.25)
    f.add(Ellipsoid(P((0, 1.0, 2.4)), np.array([1.6, 1.2, 1.1]) * hs, Rh), k=0.3)  # bun
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 1.6, 0.6, 1.6)), np.array([0.7, 1.0, 0.8]) * hs, Rh), k=0.3)  # side wings
        q = P((sx * 0.6, 1.2, 3.2))
        f.add(Cone(q, q + Rh @ np.array([sx * 1.6, -0.2, 0.6]), rf(0.22), rf(0.2)), k=0.02)  # pins
        f.add(Sphere(q + Rh @ np.array([sx * 1.7, -0.2, 0.65]), rf(0.3)), k=0.02)
    f.add(Box(P((0, 0.0, 2.9)), np.array([1.1, 0.15, 0.4]) * hs, 0.1, Rh), k=0.05)  # comb
    # ---- long tongue lapping toward the lamp
    fwd_h = Rh @ np.array([0, -1.0, 0])
    mouth = P((0, -2.3, -1.25))
    f.add(Tube([mouth, mouth + fwd_h * 1.0 - np.array([0, 0, 0.3]), mouth + fwd_h * 1.6 + np.array([0.4, 0, -1.0])], [0.36, 0.34, 0.32]), k=0.05)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(max(q[2] for q in neck) + 0.6 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- andon floor lantern, oil dish, futon
    gops = []
    lc = np.array([6.4, -1.0, H])
    for sx in (-1, 1):
        for sy in (-1, 1):
            gops.append(("add", Box(lc + np.array([sx * 1.4, sy * 1.4, 4.8]), np.array([0.36, 0.36, 4.8]), 0.08), 0.02))  # frame posts
    for z in (1.0, 4.4, 9.4):
        gops.append(("add", Box(lc + np.array([0, 0, z]), np.array([1.7, 1.7, 0.32]), 0.08), 0.02))  # frame rails
    gops.append(("add", Box(lc + np.array([0, 0, 6.9]), np.array([1.45, 1.45, 2.4]), 0.15), 0.02))  # paper shade
    for z in (5.6, 6.9, 8.2):
        gops.append(("sub", Box(lc + np.array([0, -1.5, z]), np.array([1.2, 0.1, 0.05]), 0.0), 0.01))  # paper seams
    gops.append(("add", Cone(lc + np.array([0, 0, 4.6]), lc + np.array([0, 0, 5.1]), 0.9, 0.9), 0.02))  # oil dish
    gops.append(("add", Box(np.array([-6.0, 5.0, H + 0.6]), np.array([3.4, 2.6, 0.6]), 0.5, rot_matrix(0, 0, 20)), 0.1))  # folded futon
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the neck loop above the base top."""
    return HEAD_TOP
