"""Brownie, Small, 25 mm base: the household spirit of Scottish folklore (the broonie, and the
bodach of the Highlands), a little shaggy brown man who comes out at night while the family sleeps to
churn the butter, thresh the corn and sweep the floor, asking nothing but a bowl of cream or porridge.
Offer him clothes as payment and he takes offence and leaves the house for ever. He is shown hunched over
a plunge churn, both hands on the dasher, grinning, with the forbidden gift of a folded coat and hood on
the floor behind him.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), small, thin
limbed and pot-bellied, the whole body shaggy (`magma_mephit.crust_fn` plus hanging locks).
- Head: big and wrinkled, a flat face with only two nostril holes for a nose (as some tellings give
  him), a wide grin, deep-set eyes under a creased brow, broad flapping ears, a wild mop of hair and a
  scrubby beard.
- Clothes: a ragged sack tunic with a tattered hem, belted with a twist of straw rope.
- Hands: both gripping the churn dasher (`human.fist_ops`); feet bare, big, with long toes.

Base (flagstone): a staved plunge churn bound with three hoops, its lid round the dasher, splashes of
cream; a bowl of cream with a horn spoon; a bannock scored in quarters; a sheaf of barley tied at the
waist; and the little coat folded with the hood laid on top.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Brownie", "diam": 25.0, "size": "S", "height": 13.0, "color": (128, 96, 66)}
TAGS = {"category": "monster", "race": "brownie", "creature_type": "fey", "role": "helper",
        "weapons": [], "gear": ["butter churn", "straw rope belt", "cream bowl", "bannock", "barley sheaf"],
        "armor": "none", "features": ["shaggy hair", "noseless face", "wide grin", "broad ears", "bare feet"],
        "pose": "hunched, churning butter"}
HEAD_TOP = None

CHURN = np.array([-3.4, -3.6])  # churn axis (x, y) on the floor, to his right front
CHURN_TOP = 6.4                 # height of the churn lid above the base top


def build(seed=1171):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    dx, dy = CHURN
    # dasher grip points: the upper hand (his left) above the lower (his right), both on the shaft
    g_hi = np.array([dx + 0.15, dy + 0.1, Z(11.0)])
    g_lo = np.array([dx + 0.08, dy + 0.05, Z(9.0)])
    pose = {"scale": 0.6, "pelvis": (0.2, 1.2, Z(7.4)), "pelvis_rot": (10, 0, -28), "chest_rot": (24, 0, -6),
            "head_rot": (-26, 0, 8), "span_mul": 1.0, "head_scale": 1.35, "arm_mul": 1.12, "leg_mul": 0.9,
            "ankle": {-1: (-1.8, 0.4, Z(0.9)), 1: (1.9, 2.6, Z(0.9))},
            "toe": {-1: (-0.5, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.0), 1: (0.5, -1.0, 0.0)},
            "hand": {-1: tuple(g_lo + np.array([0.55, 0.0, 0.0])), 1: tuple(g_hi + np.array([0.55, 0.15, 0.0]))},
            "elbow_pole": {-1: (-0.6, 0.4, -0.8), 1: (1.0, 0.6, -0.3)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=1.6, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=config.fdm_pick(0.92, 1.05), bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.88)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.05)
    hd = hd[1:]  # no nose: the brownie's face has only nostril holes
    hd = [d for d in hd if not (d[0] == "add" and isinstance(d[1], Sphere) and abs(d[1].r - 0.22 * J["hs"]) < 1e-9)]
    ops += hb
    # ragged sack tunic: a flared skirt from the waist to mid-thigh
    pel, Rp = J["pelvis"], J["Rp"]
    up_p = Rp @ np.array([0, 0, 1.0])
    ops.append(("add", Cone(pel + up_p * 2.2 * s, pel - up_p * 2.6 * s, 3.0 * s, 3.55 * s), 0.6))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(17.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    Rh, hs = J["Rh"], J["hs"]
    # face: flat nose pad with two nostril holes, wide grin, creased brow and cheeks, broad ears
    f.add(Ellipsoid(P((0, -2.3, -0.62)), np.array([0.6, 0.3, 0.38]) * hs, Rh), k=0.2)
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.22, -2.55, -0.72)), 0.14 * hs), k=0.04)  # nostril holes
    grin = [P((a * 0.95, -2.2 + 0.25 * abs(a) ** 1.6, -1.45 + 0.35 * abs(a) ** 1.5)) for a in np.linspace(-1, 1, 7)]
    f.sub(Tube(grin, [0.1 * hs] * len(grin)), k=0.06)  # wide grin
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.95, -1.95, -1.0)), np.array([0.5, 0.35, 0.4]) * hs, Rh), k=0.15)  # apple cheeks
        for j in range(3):  # crow's-feet creases
            a = P((sx * 1.15, -1.9, -0.05 + 0.18 * (j - 1)))
            f.sub(Cone(a, a + Rh @ np.array([sx * 0.55, 0.35, 0.12 * (j - 1)]) * hs, 0.06 * hs), k=0.03)
        # broad ears flapping out sideways
        e0, e1 = P((sx * 1.85, 0.2, -0.3)), P((sx * 2.95, 0.55, 0.15))
        f.add(Ellipsoid((e0 + e1) / 2, np.array([0.75, config.fdm_pick(0.3, 0.5), 0.9]) * hs,
                        Rh @ rot_matrix(0, 0, -sx * 25)), k=0.12)
        if not config.FDM:
            f.sub(Sphere((e0 + e1) / 2 + Rh @ np.array([0, -0.32, 0]) * hs, 0.42 * hs), k=0.1)  # ear hollow
    for j in range(3):  # creased brow
        a, b = P((-0.9, -2.08, 0.5 + 0.2 * j)), P((0.9, -2.08, 0.5 + 0.2 * j))
        f.sub(Tube([a, P((0, -2.2, 0.55 + 0.2 * j)), b], [0.06 * hs] * 3), k=0.03)
    # wild mop of hair and a scrubby beard
    f.add(Ellipsoid(P((0, 0.5, 0.75)), np.array([2.15, 2.3, 1.95]) * hs, Rh), k=0.35)
    fur = crust_fn(seed, amp=0.12, crack=0.0, cell=0.4)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    face_c = P((0, -2.3, -0.6))
    face = (Xb - face_c[0]) ** 2 + (Yb - face_c[1]) ** 2 + (Zb - face_c[2]) ** 2 < (1.7 * hs) ** 2
    f.d[band] = (f.d[band] + np.where(face, 0.0, fur(Xb, Yb, Zb))).astype(np.float32)
    back_h = Rh @ np.array([0, 1.0, 0])
    for _ in range(config.fdm_pick(48, 16)):  # tufts of hair swept back and drooping out of the mop
        d = _n(rng.normal(size=3) + np.array([0, 0.4, 0.6]))
        if (Rh.T @ d)[1] < -0.35:
            continue  # keep the face clear
        tp = f.surface_point(J["head"], d, t_max=6.0)
        if tp is None:
            continue
        ln = rng.uniform(0.5, 0.9)
        mid = tp + d * ln * 0.5 + back_h * 0.2
        end = tp + d * ln * 0.6 + back_h * 0.5 - np.array([0, 0, 0.45])
        f.add(Tube([tp - d * 0.15, mid, end], [config.fdm_pick(0.34, 0.6), config.fdm_pick(0.27, 0.52), config.fdm_pick(rf(0.2), 0.46)]), k=config.fdm_pick(0.12, 0.08))
    for j in range(9):  # scrubby beard round the jaw
        a = -1.0 + 2.0 * j / 8
        q = P((a * 1.25, -1.7 + 0.5 * abs(a), -2.0 + 0.3 * abs(a)))
        f.add(Cone(q, q + Rh @ np.array([a * 0.25, -0.25, -0.9]) * hs + rng.normal(size=3) * 0.1, config.fdm_pick(0.36, 0.5), config.fdm_pick(rf(0.22), 0.44)), k=0.12)
    # shaggy locks over shoulders, arms and shins
    nl = config.fdm_pick(1.0, 0.7)
    for c0, n in ((J["chest"], 26), (J[("elbow", -1)], 6), (J[("elbow", 1)], 6), (J[("knee", -1)], 7), (J[("knee", 1)], 7)):
        n = int(round(n * nl)) if (c0 is J["chest"] or not config.FDM) else 0  # FDM: no locks on the thin limbs
        for _ in range(n):
            d = _n(rng.normal(size=3) * np.array([1.0, 1.0, 0.4]))
            tp = f.surface_point(c0, d, t_max=5.0)
            if tp is None:
                continue
            f.add(Cone(tp - d * 0.1, tp + d * 0.12 - np.array([0, 0, rng.uniform(0.4, 0.75)]), config.fdm_pick(0.27, 0.36), config.fdm_pick(rf(0.2), 0.32)), k=0.08)
    # tattered tunic hem: hanging rags round the skirt's lower edge
    hem_c = pel - up_p * 2.6 * s
    fwd_p, side_p = Rp @ np.array([0, -1.0, 0]), Rp @ np.array([1.0, 0, 0])
    for j in range(14):
        a = 2 * math.pi * j / 14 + rng.uniform(-0.1, 0.1)
        rad = 3.4 * s
        q = hem_c + (side_p * math.cos(a) + fwd_p * math.sin(a)) * rad
        out = _n(q - hem_c)
        ln = rng.uniform(0.6, 1.3)
        f.add(Cone(q + up_p * 0.4, q - up_p * ln + out * 0.25, config.fdm_pick(0.42, 0.62), config.fdm_pick(rf(0.24), 0.55)), k=config.fdm_pick(0.12, 0.06))
    # straw rope belt: a twisted cord round the waist
    wc = pel + up_p * 1.9 * s
    for ph in (0.0, math.pi):
        pts = []
        for t in np.linspace(0, 2 * math.pi, 25):
            rr = 3.25 * s * (1 + 0.15 * 1.6 * max(0.0, -math.sin(t)))
            pts.append(wc + (side_p * math.cos(t) + fwd_p * math.sin(t)) * rr + up_p * 0.12 * math.sin(3 * t + ph))
        f.add(Tube(pts, [rf(0.2)] * len(pts)), k=0.06)
    # big bare feet with long toes
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        t = J[("toe", sx)]
        t = _n(np.array([t[0], t[1], 0.0]))
        sd = np.cross(t, (0, 0, 1.0))
        fc = np.array([an[0], an[1], Z(0.5)]) + t * 0.8
        f.add(Ellipsoid(fc, np.array([0.8, 1.6, 0.5]), np.stack([sd, t, (0, 0, 1.0)], 1)), k=0.3)
        for i in range(5):
            o = (i - 2) * 0.32
            a = fc + t * 1.3 + sd * o
            f.add(Cone(a + np.array([0, 0, 0.1]), a + t * (0.7 - 0.08 * abs(i - 2)) + sd * o * 0.25 + np.array([0, 0, -0.2]),
                       rf(0.22), rf(0.2)), k=0.08)
    # hands on the churn dasher
    ax = _n(g_hi - g_lo)
    for sx, g in ((-1, g_lo), (1, g_hi)):
        hnd = J[("hand", sx)]
        back = (1.0, 0.3, 0.0) if sx == 1 else (1.0, -0.4, 0.0)
        for op, q, k in sum(fist_ops(g, ax, back, s=s * config.fdm_pick(1.1, 1.25), rh=config.fdm_pick(config.r_haft(0.32), 0.62)), []):
            f.apply(q, op, k)
        f.add(Cone(J[("wrist", sx)], g + _n(np.asarray(back)) * 0.3, config.fdm_pick(0.42, 0.56), config.fdm_pick(0.38, 0.52)), k=0.2)  # wrist into the fist
        if config.FDM:  # thicker forearm for the 0.4 mm nozzle
            f.add(Cone(J[("elbow", sx)], J[("wrist", sx)], 0.6, 0.55), k=0.2)
        del hnd
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- churn, cream bowl, bannock, barley sheaf, folded coat and hood
    gops = []
    cb = np.array([dx, dy, H])
    ct = cb + np.array([0, 0, CHURN_TOP])
    gops.append(("add", Cone(cb + np.array([0, 0, 0.1]), ct, 2.45, 1.85), 0.1))  # staved churn
    for j in range(12):  # stave joints
        a = 2 * math.pi * j / 12
        u = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("sub", Cone(cb + u * 2.5 + np.array([0, 0, 0.3]), ct + u * 1.9, 0.07), 0.03))
    for zz in (0.9, 3.4, 5.6):  # hoops
        r = 2.45 + (1.85 - 2.45) * zz / CHURN_TOP
        gops.append(("add", Torus(cb + np.array([0, 0, zz]), (0, 0, 1.0), r + 0.05, rf(0.22)), 0.04))
    gops.append(("add", Cone(ct - np.array([0, 0, 0.15]), ct + np.array([0, 0, 0.35]), 2.0, 1.75), 0.06))  # lid
    for j, a in enumerate((0.6, 2.4, 4.1)):  # cream splashed on the lid and down the side
        u = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("add", Ellipsoid(ct + u * 0.9 + np.array([0, 0, 0.35]), (0.5, 0.4, 0.18)), 0.15))
    u = np.array([math.cos(3.6), math.sin(3.6), 0.0])
    gops.append(("add", Tube([ct + u * 1.8 + np.array([0, 0, 0.2]), ct + u * 1.95 - np.array([0, 0, 1.2]),
                              ct + u * 2.0 - np.array([0, 0, 2.0])], [rf(0.3), rf(0.26), rf(0.3)]), 0.1))
    # dasher shaft through the lid, up through both fists, with a knob on top
    d_top = g_hi + ax * 2.0
    gops.append(("add", Cone(ct, d_top, config.fdm_pick(config.r_haft(0.32), 0.62)), 0.05))
    gops.append(("add", Sphere(d_top, 0.55), 0.1))
    # bowl of cream with a horn spoon
    bw = np.array([2.6, -6.4, H + 0.45])
    gops.append(("add", Ellipsoid(bw, (1.55, 1.55, 0.8)), 0.1))
    gops.append(("sub", Ellipsoid(bw + np.array([0, 0, 0.7]), (1.15, 1.15, 0.62)), 0.05))
    gops.append(("add", Cone(bw + np.array([0, 0, 0.22]), bw + np.array([0, 0, 0.34]), 1.1, 1.1), 0.05))  # cream
    gops.append(("add", Tube([bw + np.array([0.5, 0.2, 0.45]), bw + np.array([1.4, 0.8, 0.75]), bw + np.array([2.3, 1.1, 0.6])],
                             [rf(0.24)] * 3), 0.04))  # spoon handle
    gops.append(("add", Ellipsoid(bw + np.array([0.3, 0.05, 0.42]), (0.45, 0.32, 0.14)), 0.05))  # spoon bowl
    # bannock, scored in quarters
    bn = np.array([5.8, -3.4, H + 0.3])
    gops.append(("add", Ellipsoid(bn, (1.55, 1.55, 0.42)), 0.1))
    for a in (0.3, 0.3 + math.pi / 2):
        u = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("sub", Cone(bn - u * 1.7 + np.array([0, 0, 0.42]), bn + u * 1.7 + np.array([0, 0, 0.42]), 0.1), 0.04))
    # sheaf of barley leaning against the churn, tied at the waist
    sb = np.array([-7.4, -1.2, H + 0.1])
    st = np.array([-6.6, -2.2, H + 6.6])
    sax = _n(st - sb)
    sside = _n(np.cross(sax, (0, 0, 1.0)))
    sfw = np.cross(sside, sax)
    waist = sb + (st - sb) * 0.42
    ns = config.fdm_pick(13, 9)
    for j in range(ns):
        a = 2 * math.pi * j / ns + rng.uniform(-0.15, 0.15)
        rr = 0.35 + 0.5 * (j % 3) / 2
        u = sside * math.cos(a) + sfw * math.sin(a)
        p0 = sb + u * rr * 2.2
        p1 = waist + u * rr * 0.9
        p2 = st + u * rr * 2.0 + sax * rng.uniform(-0.6, 0.3)
        gops.append(("add", Tube([p0, p1, p2], [config.fdm_pick(rf(0.22), 0.62)] * 3), 0.05))
        er = config.fdm_pick(0.3, 0.6)
        gops.append(("add", Ellipsoid(p2 + sax * 0.45, (er, er, 0.65), np.stack([sside, sfw, sax], 1)), 0.08))  # ear
    gops.append(("add", Torus(waist, sax, 1.05, rf(0.25)), 0.05))  # straw band
    # the forbidden gift: a little coat folded on the floor with the hood laid on top
    cf = np.array([4.6, 5.6, H])
    Mc = rot_matrix(0, 0, -25)
    gops.append(("add", Box(cf + Mc @ np.array([0, 0, 0.45]), np.array([2.4, 1.7, 0.45]), 0.25, Mc), 0.05))  # lower fold
    gops.append(("add", Box(cf + Mc @ np.array([0.1, 0.05, 1.15]), np.array([2.2, 1.55, 0.35]), 0.25, Mc), 0.05))  # upper fold
    for x in (-1.0, 0.2, 1.4):  # buttons along the front edge
        gops.append(("add", Sphere(cf + Mc @ np.array([x, -1.55, 1.15]), rf(0.24)), 0.02))
    gops.append(("sub", Box(cf + Mc @ np.array([0, -1.72, 0.8]), np.array([2.5, 0.05, 0.05]), 0.0, Mc), 0.02))  # fold line
    hd_c = cf + Mc @ np.array([0.3, 0.3, 1.9])
    gops.append(("add", Ellipsoid(hd_c, (1.15, 1.0, 0.55), Mc), 0.2))  # hood
    gops.append(("sub", Ellipsoid(hd_c + Mc @ np.array([0, -0.55, 0.25]), (0.8, 0.65, 0.4), Mc), 0.1))  # hood opening
    gops.append(("add", Cone(hd_c + Mc @ np.array([0, 0.8, 0.0]), hd_c + Mc @ np.array([0.3, 2.0, -0.35]), 0.42, rf(0.25)), 0.1))  # liripipe tail
    ground = field_from_ops(gops, config.vox(0.07), pad=0.6)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/brownie.py",
#  "items": [
#   {"id": "detail:brownie", "name": "Brownie", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/brownie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "hills", "urban"],
#     "features": ["bare feet", "broad ears", "noseless face", "shaggy hair", "wide grin"],
#     "gear": ["bannock", "barley sheaf", "butter churn", "cream bowl", "straw rope belt"],
#     "origin": ["scottish"],
#     "pose": ["hunched, churning butter"],
#     "race": ["brownie"],
#     "role": ["helper"]}}
#  ]}
# ///
