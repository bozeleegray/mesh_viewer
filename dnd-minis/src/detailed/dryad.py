"""Dryad, Medium, 25 mm base: a fey spirit of an ancient oak stepping half out of its trunk, her body
still part bark where it meets the tree, one hand resting on the trunk and the other reaching out to
beckon, her hair a crown of leafy twigs, a gown of overlapping leaves, on a mossy forest floor with roots,
mushrooms and fallen leaves.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), slender, the
left leg and hip merging into the trunk. Face: only the kit's cranium and face are used (its brow ridge,
cheekbones and jaw angles read old and male); soft full cheeks, large almond eyes, fine arched brows, a
small rounded chin, and long pointed ears swept back. Hair: a centre parting, hair swept over the temples,
locks framing the face and long locks down her back, and a crown of leafy twigs (`treant.branch`).
Bark: tendrils of bark climbing from the trunk round her leg, hip and pelvis and creeping over the hand
that rests on the trunk; vertical furrows broken into plates over the tree. Gown (`oak_leaf_ops`): lobed
oak leaves of even thickness, each with a stalk (and a pressed midrib and side veins on the larger ones),
in overlapping rows on the bodice and falling as a skirt of long leaves. Tree: a gnarled trunk with
burls, flaring roots, a hollow and a knothole with rolled lips, and branches spreading into a canopy of
oak-leaf sprays.

Base (earth): a mossy forest floor with roots, mushrooms, acorns in their cups, three ferns of arching
fronds, and a carpet of fallen oak leaves.

FDM: thicker leaves, twigs and tendrils, unforked crown twigs, fewer canopy leaves and no fallen leaves.

Engraved HP 22 (SRD 5.1 Dryad).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.canine import _n
from detailed.human import arm_ops, head_ops, leg_ops, open_hand_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops
from detailed.treant import branch, limb

META = {"name": "Dryad", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 140, 90)}
TAGS = {"category": "monster", "race": "dryad", "creature_type": "fey", "role": "enchanter",
        "weapons": ["club", "charm"], "gear": [], "armor": "none",
        "features": ["bark skin", "leaf gown", "leafy hair", "tree"], "pose": "stepping from a tree, beckoning"}
HEAD_TOP = None


def leaf(f, c, along, nrm, ln, w, k=0.08):
    """A flat pointed leaf centred at c, pointing along `along`, its face normal nrm, with a midrib."""
    rf = config.r_feature
    a = _n(along)
    nn = _n(np.asarray(nrm, float) - a * (np.asarray(nrm, float) @ a))
    sd = np.cross(nn, a)
    R = np.stack([sd, a, nn], 1)
    f.add(Ellipsoid(c, (w, ln, rf(0.4)), R), k=k)
    f.add(Cone(c + a * ln * 0.6, c + a * ln * 1.0, rf(0.38), rf(0.3)), k=0.04)  # pointed tip


def oak_leaf_ops(c, along, nrm, ln, w, t=None, k=0.06, veins=True):
    """A lobed oak leaf centred at c (half-length ln, half-width w), pointing along `along`, face normal nrm:
    a blade of even thickness with two rounded lobes down each side and a rounded tip lobe, a short stalk,
    and a midrib and side veins pressed into its upper face."""
    rf = config.r_feature
    t = config.fdm_pick(0.4, 0.78) if t is None else t
    a = _n(along)
    nn = _n(np.asarray(nrm, float) - a * (np.asarray(nrm, float) @ a))
    sd = np.cross(nn, a)
    R = np.stack([sd, a, nn], 1)
    ops = [("add", Box(c, (w * 0.55, ln * 0.92, t), t * 0.95, R), k)]
    for y, sc in ((-0.35, 1.0), (0.3, 0.9)):
        for sg in (-1, 1):
            ops.append(("add", Box(c + a * y * ln + sd * sg * w * 0.45, (w * 0.55 * sc, ln * 0.24, t), t * 0.95, R), 0.04))
    ops.append(("add", Box(c + a * ln * 0.8, (w * 0.42, ln * 0.25, t), t * 0.95, R), 0.04))  # tip lobe
    ops.append(("add", Cone(c - a * ln * 0.9, c - a * ln * 1.25, rf(0.3), rf(0.3)), 0.04))  # stalk
    if veins and ln > 0.95 and not config.FDM:
        top = nn * (t + 0.03)
        ops.append(("sub", Cone(c - a * ln * 0.8 + top, c + a * ln * 0.8 + top, 0.09, 0.07), 0.02))  # midrib
        for y in (-0.35, 0.3):
            for sg in (-1, 1):
                ops.append(("sub", Cone(c + a * (y - 0.18) * ln + top, c + a * y * ln + sd * sg * w * 0.75 + top, 0.07, 0.06), 0.02))
    return ops


def build(seed=1022):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.126, 0.13))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.92, "pelvis": (-0.6, -0.4, Z(12.8)), "pelvis_rot": (0, 0, 14), "chest_rot": (-4, 0, 18),
            "head_rot": (-6, 0, -20), "span_mul": 0.86, "head_scale": 1.02,
            "ankle": {-1: (-2.8, -3.6, Z(1.5)), 1: (1.6, 1.8, Z(1.5))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-6.6, -5.0, Z(16.0)), 1: (5.0, 2.6, Z(20.0))},
            "elbow_pole": {-1: (-0.8, 0.4, -0.6), 1: (1.0, -0.2, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    ops = torso_ops(J, belly=-0.5, chest_mul=0.88)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.82)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], Z(0.5)]) + tf * 1.0
        ops.append(("add", Ellipsoid(fc, np.array([0.6, 1.5, 0.45]), np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.4))
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.78)
    ops += hb[:2]  # cranium and face only: no heavy brow ridge, cheekbones or jaw angles (they read old and male)
    det += hd
    ops += open_hand_ops(J[("hand", -1)], _n(np.array([-0.4, -1.0, 0.4])), np.array([0, -0.2, 1.0]), s=0.9, spread=1.2)
    ops += open_hand_ops(J[("hand", 1)], _n(np.array([0.3, 1.0, 0.2])), np.array([0.6, 1.0, 0.0]), s=0.9, spread=1.0)
    # ---- the tree behind her to her left, the hip and leg merging into it
    tops = []
    tb = np.array([3.2, 4.0, Z(-0.5)])
    trunk, trs = limb(tops, [tb, tb + np.array([0.6, 0.4, 12.0]), tb + np.array([-0.4, 0.8, 23.0])], 3.6, 2.2, n=20, k=0.3)
    for j in range(6):  # flaring roots
        a = 2 * math.pi * j / 6 + 0.3
        d = np.array([math.cos(a), math.sin(a), 0])
        if (tb[:2] + d[:2] * 7.0) @ (tb[:2] + d[:2] * 7.0) > (R_top - 1.0) ** 2:
            continue
        limb(tops, [tb + np.array([0, 0, 2.5]) + d * 1.5, tb + d * 4.0 + np.array([0, 0, 0.8]), tb + d * 6.5 + np.array([0, 0, 0.4])], 1.6, 0.6, n=10, k=0.6)
    tips = []
    for d, ln, z in ((np.array([0.8, -0.5, 0.7]), 6.0, 19.5), (np.array([-0.7, 0.6, 0.8]), 5.0, 20.5), (np.array([0.1, 0.3, 1.0]), 4.5, 22.5)):
        z = z + rng.uniform(-0.5, 0.5)
        base_ = tb + np.array([0, 0, z])
        branch(tops, base_ + np.array([-0.4 * z / 23, 0.8 * z / 23, 0]), d, ln, config.fdm_pick(1.4, 2.2), rng, depth=2, tips=tips)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(33.0)), h)
    f.apply_ops(ops + tops)
    f.add(Ellipsoid(J[("hip", 1)] + np.array([1.2, 1.3, 0.2]), (1.5, 1.3, 2.6)), k=0.8)  # hip grown into the trunk
    # bark growing over her skin: tendrils of bark climbing from the trunk up round the leg, hip and arm
    tw = []
    tdir = _n(np.array([tb[0], tb[1], 0.0]) - np.array([J[("knee", 1)][0], J[("knee", 1)][1], 0.0]))
    for j, (a0, z0, z1, tgt) in enumerate(((0.0, 1.0, 9.5, J[("knee", 1)]), (1.2, 3.0, 12.0, J[("hip", 1)]),
                                           (-0.9, 6.0, 13.5, J["pelvis"]), (2.2, 0.5, 5.0, J[("ankle", 1)]))):
        start = tb + np.array([-2.6 * tdir[0] * 1.0, -2.6 * tdir[1] * 1.0, z0]) + np.array([0.6 * math.cos(a0), 0.6 * math.sin(a0), 0])
        end = tgt + np.array([0.5 * math.cos(a0 + 2.0), -0.6, z1 - z0 - 3.0]) * 0.35
        mid = (start + end) / 2 + np.array([-0.8, -0.8, 0.5])
        tw += bezier_tube_ops(start, mid, end, config.fdm_pick(rf(0.6), 0.75), config.fdm_pick(rf(0.35), 0.6), n=9, k=0.25)
    tw = tw[:1] + [(o, p_, min(k_, 0.06)) for o, p_, k_ in tw[1:]]
    f.apply_ops(tw)
    wr = J[("wrist", 1)]
    for a0 in (0.0, 2.1, 4.2):  # bark creeping from the trunk over the resting hand and wrist
        q0 = J[("hand", 1)] + np.array([0.9, 1.2, -0.6 + 0.5 * math.sin(a0)])
        q2 = wr + (J[("elbow", 1)] - wr) * 0.35 + np.array([0.4 * math.cos(a0), 0.4 * math.sin(a0), 0])
        f.apply_ops(bezier_tube_ops(q0, (q0 + q2) / 2 + np.array([0.3 * math.cos(a0), 0.3 * math.sin(a0), 0.4]), q2, config.fdm_pick(rf(0.45), 0.7), config.fdm_pick(rf(0.38), 0.6), n=6, k=0.2))
    # the oak: gnarls and burls, a knothole with a rolled lip, a hollow
    for z, a, r in ((5.5, 2.4, 1.2), (10.5, 0.6, 0.9), (14.0, 3.6, 1.0), (17.5, 1.5, 0.8)):
        q = tb + np.array([0.6 * z / 23, 0.4 * z / 23, z]) + np.array([math.cos(a), math.sin(a), 0]) * (3.4 - 1.2 * z / 23)
        f.add(Ellipsoid(q, (r, r, r * 1.3)), k=0.6)
    kh = tb + np.array([0.6, 3.0, 8.0])
    f.sub(Ellipsoid(kh, (1.3, 1.1, 2.2)), k=0.3)  # hollow in the trunk
    f.add(Torus_(kh + np.array([0, -0.6, 0]), (0, 1.0, 0.0), 1.15, 0.45), k=0.2)  # its rolled lip
    k2 = tb + np.array([3.0, -0.6, 13.0])
    f.sub(Sphere(k2, 0.8), k=0.2)  # a knothole
    f.add(Torus_(k2 - np.array([0.25, 0, 0]), (1.0, -0.2, 0.0), 0.85, 0.35), k=0.15)
    # ---- bark texture: vertical furrows over the tree and her bark-clad leg and left side
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(1.4, seed)
    barky = (np.hypot(Xb - tb[0], Yb - tb[1]) < 4.4) | ((Xb > 0.4) & (Zb < Z(12.5)) & (Yb > -3.0))
    ang = np.arctan2(Yb - tb[1], Xb - tb[0])
    furrow = (0.14 * np.abs(np.sin(9.0 * ang + 1.3 * n1(Xb, Yb, Zb * 0.25)))  # vertical furrows
              + 0.08 * (np.abs(np.sin(1.6 * Zb + 2.5 * n1(Xb * 0.7, Yb * 0.7, Zb * 0.4) + 3.0 * ang)) > 0.9))  # broken into plates
    f.d[band] = (f.d[band] + np.where(barky, furrow + 0.05 * n1(Xb * 2, Yb * 2, Zb), 0.0)).astype(np.float32)
    for op, p, k in det:
        f.apply(p, op, k)
    # ---- a youthful fey face: smooth full cheeks, large eyes, small nose and chin, long pointed ears
    Rh, hs = J["Rh"], J["hs"]
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.85, -1.4, -0.75)), np.array([0.65, 0.6, 0.65]) * hs, Rh), k=0.5)  # soft, full cheeks
        f.sub(Ellipsoid(P((sx * 0.62, -2.15, -0.05)), np.array([0.46, 0.25, 0.36]) * hs, Rh), k=0.12)  # large almond eyes
        f.add(Ellipsoid(P((sx * 0.62, -1.98, -0.05)), np.array([0.34, 0.2, 0.28]) * hs, Rh), k=0.04)
        f.add(Cone(P((sx * 0.3, -2.1, 0.42)), P((sx * 1.0, -1.9, 0.5)), 0.08, 0.06), k=0.05)  # fine arched brows
        e0 = P((sx * 1.85, 0.1, -0.3))
        f.add(Ellipsoid(e0, np.array([0.25, 0.5, 0.7]) * hs, Rh @ _ry(-sx * 25)), k=0.12)  # the ear
        f.add(Cone(e0 + Rh @ np.array([sx * 0.1, 0.2, 0.5]) * hs, P((sx * 2.6, 1.0, 1.4)), rf(0.36), rf(0.3)), k=0.1)  # its long point, swept back
    f.add(Ellipsoid(P((0, -1.65, -1.8)), np.array([0.48, 0.45, 0.42]) * hs, Rh), k=0.35)  # small rounded chin
    # ---- leaf gown: overlapping scales on the torso, long leaves for the skirt
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    for row, zz in enumerate((1.5, -0.4, -2.3)):  # bodice: rows of oak leaves, each row overlapping the one below
        for j in range(6):
            a = -math.pi * 0.9 + j * math.pi * 1.8 / 5 + 0.3 * (row % 2)
            d = Rc @ np.array([math.sin(a), -math.cos(a), 0])
            tp = f.surface_point(Pc((0, 0, zz)), d, t_max=6.0)
            if tp is not None:
                f.apply_ops(oak_leaf_ops(tp + d * 0.12 - Rc @ np.array([0, 0, 0.7]), -Rc @ np.array([0, 0, 1.0]) + d * 0.25, d, 1.3, 1.15, veins=False))
    pel = J["pelvis"]
    for ring, (zo, rr, ln) in enumerate(((0.2, 2.6, 1.6), (-1.6, 2.9, 1.9), (-3.4, 3.1, 2.1))):
        for j in range(9):
            a = -math.pi + j * 2 * math.pi / 9 + 0.35 * ring
            d = np.array([math.sin(a), -math.cos(a), 0])
            if d[0] > 0.6 and d[1] > 0.2:
                continue  # where she merges with the tree
            c = pel + np.array([0, 0, zo]) + d * rr * s
            f.apply_ops(oak_leaf_ops(c, np.array([0, 0, -1.0]) + d * 0.35, d, ln, 1.45))
    # ---- hair: long locks and a crown of leafy twigs
    f.add(Ellipsoid(P((0, 0.25, 0.75)), np.array([2.08, 2.3, 2.0]) * hs, Rh), k=0.3)  # hair over the crown
    for sx in (-1, 1):  # swept down from a centre parting over the temples
        f.add(Ellipsoid(P((sx * 0.95, -1.35, 1.15)), np.array([1.05, 0.7, 0.55]) * hs, Rh @ _ry(sx * 28)), k=0.3)
    f.sub(Cone(P((0, -2.0, 1.9)), P((0, 1.2, 2.3)), 0.12, 0.1), k=0.04)  # the parting
    for sx in (-1, 1):  # locks framing the face, falling past the ears to the shoulders
        for j in range(2):
            r0 = P((sx * (1.55 + 0.2 * j), -1.0 + 0.6 * j, 0.7))
            r2 = r0 + Rh @ np.array([sx * 0.4, 0.4 + 0.3 * j, -3.6])
            ops_l = bezier_tube_ops(r0, r0 + Rh @ np.array([sx * 0.5, 0.1, -1.6]), r2, rf(0.42), rf(0.3), n=8, k=0.15)
            f.apply_ops(ops_l[:1] + [(o, p_, 0.04) for o, p_, _ in ops_l[1:]])
    for j in range(11):  # long hair: locks framing the face and falling down her back
        a = -1.5 + 3.0 * j / 10
        root = P((1.75 * math.sin(a), 0.3 + 0.8 * math.cos(a) * 0.5, 1.2 - 0.4 * abs(a)))
        end = root + np.array([0.6 * math.sin(a), 1.2 + 0.4 * math.cos(a), -5.0 - rng.uniform(0, 1.2)])
        ops_l = bezier_tube_ops(root, root + np.array([0.5 * math.sin(a), 1.0, -1.6]), end, rf(0.42), rf(0.3), n=9, k=0.15)
        f.apply_ops(ops_l[:1] + [(o, p_, 0.04) for o, p_, _ in ops_l[1:]])
    twig_ops, ttips = [], []
    for j in range(5):
        a = -1.2 + 2.4 * j / 4
        root = P((1.4 * math.sin(a), 0.2, 1.8))
        branch(twig_ops, root, Rh @ np.array([1.2 * math.sin(a), 0.4, 1.0]), 1.8, config.fdm_pick(rf(0.5), 0.85), rng, depth=config.fdm_pick(1, 0), tips=ttips)
    f.apply_ops([(op, p, min(k, 0.08)) for op, p, k in twig_ops])
    for t in ttips:  # little oak leaves on the twigs of her crown
        for _ in range(3):
            d = _n(rng.normal(size=3) + np.array([0, 0, 0.6]))
            f.apply_ops(oak_leaf_ops(t + d * 0.7, d, _n(np.cross(d, rng.normal(size=3))), 0.85, 0.85, t=config.fdm_pick(0.45, 0.65), veins=False))
    for t in tips:  # a spreading canopy: sprays of oak leaves fanning out from every branch tip
        nl = config.fdm_pick(5, 3)
        for j in range(nl):
            a = 2 * math.pi * j / nl + rng.uniform(-0.3, 0.3)
            d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(-0.1, 0.5)]))
            q = t + d * 1.3
            if np.hypot(q[0], q[1]) < R_top - 1.6:
                f.apply_ops(oak_leaf_ops(q, d, _n(np.array([0, 0, 1.0]) - d * d[2] + rng.normal(size=3) * 0.2), 1.2, 1.1, veins=False))
        f.add(Sphere(t, 0.6), k=0.2)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- forest floor: moss, mushrooms, acorns, ferns and a carpet of fallen oak leaves
    gops = []
    for _ in range(5):
        a, r = rng.uniform(math.pi * 0.9, math.pi * 2.1), rng.uniform(6.0, 10.0)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(0.0)])
        hh = rng.uniform(0.9, 1.6)
        gops += [("add", Cone(c, c + np.array([0, 0, hh]), config.fdm_pick(0.36, 0.55), config.fdm_pick(0.3, 0.5)), 0.05),
                 ("add", Ellipsoid(c + np.array([0, 0, hh]), (0.75, 0.75, config.fdm_pick(0.4, 0.6))), 0.15)]
    for _ in range(4):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.0, 9.0)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(-0.1)), (2.0, 1.6, 0.5)), 0.4))  # moss
    for _ in range(config.fdm_pick(12, 0)):  # fallen oak leaves lying flat, overlapping (FDM: their edges are too thin)
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(3.5, 10.6)
        yaw = rng.uniform(0, 2 * math.pi)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(0.4)])
        gops += oak_leaf_ops(c, np.array([math.cos(yaw), math.sin(yaw), rng.uniform(-0.1, 0.1)]), (0, 0, 1.0), rng.uniform(0.9, 1.3), 1.0)
    for c in ((-6.5, -6.0), (-7.4, -5.0), (6.8, -6.8), (-3.0, -9.2)):  # acorns with scaly cups
        q = np.array([c[0], c[1], Z(0.45)])
        yaw = rng.uniform(0, math.pi)
        dv = np.array([math.cos(yaw), math.sin(yaw), 0.15])
        gops += [("add", Ellipsoid(q, (0.45, 0.45, 0.65), _fz(dv)), 0.05),
                 ("add", Ellipsoid(q - _n(dv) * 0.42, (0.55, 0.55, 0.35), _fz(dv)), 0.05),  # cup
                 ("add", Cone(q - _n(dv) * 0.7, q - _n(dv) * 1.0, 0.3, 0.3), 0.03)]  # stem
    for fc, yaw0 in (((-8.6, 2.5), 0.3), ((7.6, 6.0), 2.4), ((-4.5, 9.0), 1.6)):  # ferns: arching fronds of paired leaflets
        base_ = np.array([fc[0], fc[1], Z(0.1)])
        for fr_i in range(4):
            yaw = yaw0 + fr_i * 1.4
            dv = np.array([math.cos(yaw), math.sin(yaw), 0])
            pts_f = [base_ + dv * 3.2 * t + np.array([0, 0, 2.2 * t * (1.1 - t)]) for t in np.linspace(0, 1, 7)]
            for q0, q1 in zip(pts_f[:-1], pts_f[1:]):
                gops.append(("add", Cone(q0, q1, rf(0.36), rf(0.36)), 0.03))
            sdv = np.array([-dv[1], dv[0], 0])
            for i, q in enumerate(pts_f[1:-1]):
                for sg in (-1, 1):
                    L = 0.9 * (1 - i / 6)
                    gops.append(("add", Ellipsoid(q + sdv * sg * L * 0.55 + dv * 0.1, (config.fdm_pick(0.32, 0.45), L * 0.6, config.fdm_pick(0.38, 0.62)), np.stack([dv, sdv * sg, np.array([0, 0, 1.0])], 1)), 0.04))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def Torus_(c, n, R, r):
    from detailed.folk import Torus
    return Torus(c, n, R, r)


def _fz(z):
    z = _n(z)
    x = _n(np.cross((0.3, 0.1, 1.0) if abs(z[2]) < 0.9 else (1.0, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def _ry(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), 0, math.sin(a)], [0, 1.0, 0], [-math.sin(a), 0, math.cos(a)]])


def _rz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def measure_height(m):
    """Crown of the head above the base top (tree and twig crown excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dryad.py",
#  "items": [
#   {"id": "detail:dryad", "name": "Dryad", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/dryad.jpg", "hp": 22, "armor_class": 11, "challenge": 1.0, "stat_block": "Dryad (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle"],
#     "features": ["bark skin", "leaf gown", "leafy hair", "tree"],
#     "origin": ["greek"],
#     "pose": ["stepping from a tree, beckoning"],
#     "race": ["dryad"],
#     "role": ["enchanter"],
#     "weapons": ["charm", "club"]}}
#  ]}
# ///
