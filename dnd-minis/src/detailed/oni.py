"""Oni, Large, 50 mm base: an ogre-mage, a towering horned brute in lacquered lamellar armour, taking a
wide guard stance on a shrine's stone path, a great glaive held across the body in both fists, its face
twisted in a fanged scowl under a wild mane bound in a topknot.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) scaled to Large,
broad and muscular, bare-armed (biceps, triceps, forearms). Head: brows crushed down into a scowl, bulging glaring
eyes, a broad flat nose, a wide jaw with two lower tusks and fangs, two long curved horns, pointed ears, a corded
topknot and a mane of thick wild locks. Armour: a cuirass of crisp stepped plate rows (an offset of the torso)
laced with vertical cords, a skirt of six laced lamellar panels split at the front, sides and back, large sode of
stacked lames, a wide sash. Bracers, greaves, knee cops, sandals with straps. Naginata: a long haft with a binding,
a guard ring, a habaki collar and a crisp curved blade with a shinogi ridge and a back spike.

Base (flagstone): a shrine path with a tall carved stone lantern, moss between the stones and fallen leaves.

Engraved HP 110 (SRD 5.1 Oni).

Conventions: millimetres, Z up, the oni faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.membrane import Slab
from detailed.bodyfur import LockFur
from detailed.canine import FurRegion, fur_pass
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.mummy import Band
from detailed.parts import bezier_tube_ops

META = {"name": "Oni", "diam": 50.0, "size": "L", "height": 50.0, "color": (120, 66, 70)}
TAGS = {"category": "monster", "race": "oni", "creature_type": "giant", "role": "spellcaster",
        "weapons": ["glaive", "claws"], "gear": ["glaive", "sash", "bracers", "greaves", "stone lantern"],
        "armor": "plate", "features": ["horns", "tusks", "fangs", "topknot", "mane"], "pose": "wide guard stance, glaive across"}
HEAD_TOP = None


def _fz(ax):
    """Rotation whose local Z axis is ax."""
    z = _n(ax)
    x = _n(np.cross((0, 0, 1) if abs(z[2]) < 0.9 else (1, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def _strip(f, pts_top, pts_bot, t, k=0.03):
    """A curved plate strip of slab quads between two matching point rows."""
    for i in range(len(pts_top) - 1):
        f.add(Slab(pts_top[i], pts_bot[i], pts_bot[i + 1], t), k=k)
        f.add(Slab(pts_top[i], pts_bot[i + 1], pts_top[i + 1], t), k=k)


def build(seed=4242):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.72, "pelvis": (0.0, 1.0, Z(21.0)), "pelvis_rot": (4, 0, -10), "chest_rot": (6, 0, -8),
            "head_rot": (-6, 0, 14), "span_mul": 1.1, "head_scale": 1.05,
            "ankle": {-1: (-7.4, 4.0, Z(2.6)), 1: (6.8, -3.6, Z(2.6))},
            "toe": {-1: (-0.5, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.0), 1: (0.6, -1.0, 0.0)},
            "hand": {-1: (-5.0, -8.0, Z(27.0)), 1: (6.0, -7.0, Z(19.0))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.4, -0.5)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=0.2, chest_mul=1.15)
    det = []
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12, bare_forearm=False)
        sh_, el_, wr_ = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ua = _n(el_ - sh_)
        ops += [("add", Ellipsoid(sh_ + (el_ - sh_) * 0.45 + _n(np.cross(ua, (1, 0, 0))) * 0.4 * s, np.array([0.8, 0.8, 1.4]) * s, _fz(ua)), 0.4),  # biceps
                ("add", Ellipsoid(sh_ + (el_ - sh_) * 0.4 - _n(np.cross(ua, (1, 0, 0))) * 0.45 * s, np.array([0.75, 0.75, 1.5]) * s, _fz(ua)), 0.4),  # triceps
                ("add", Ellipsoid(el_ + (wr_ - el_) * 0.25, np.array([0.85, 0.8, 1.35]) * s, _fz(wr_ - el_)), 0.35)]  # forearm
        ops += leg_ops(J, sx, trouser=1.1)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], Z(1.1)]) + tf * 2.2
        Mf = np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)
        ops += [("add", Ellipsoid(fc, np.array([1.25, 2.6, 0.8]) * s, Mf), 0.8), ("add", Box(fc + np.array([0, 0, -0.75]), np.array([1.4, 2.9, 0.3]) * s, 0.15, Mf), 0.1)]  # foot on a sandal
        straps = [(fc + Mf @ np.array([0, 1.2, 0.0]) * s, Mf[:, 1]), (fc + Mf @ np.array([0, -0.6, 0.15]) * s, Mf[:, 1]), (an + np.array([0, 0, -0.3]), np.array([0, 0, 1.0]))]
        for c_, n_ in straps:  # sandal straps over the instep and round the ankle
            ops.append(("add", Torus(c_, n_, 1.15 * s if n_[2] < 0.5 else 0.85 * s, rf(0.32)), 0.08))
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.2)
    ops += hb
    det += hd
    # ---- the glaive across the body, in both fists
    hR, hL = J[("hand", -1)], J[("hand", 1)]
    ax = _n(hR - hL)
    butt, top = hL - ax * 9.0, hR + ax * 10.0
    rh = config.r_haft(0.75)
    ops.append(("add", Cone(butt, top, rh, rh * 0.95), 0.0))
    for sx, c in ((-1, hR), (1, hL)):
        fb, fd = fist_ops(c, ax, _n(c - J[("elbow", sx)] + np.array([0, 0, 0.5])), s=1.75, rh=rh)
        ops += fb
        det += fd
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(54.0)), h)
    f.apply_ops(ops)
    d0 = f.d.copy()
    for op, p, k in det:
        f.apply(p, op, k)
    hs = J["hs"]
    Rh = J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- face: a wild scowl (brows crushed down into a furrow), bulging glaring eyes, broad nose, tusks, fangs,
    # horns, ears, topknot, and a mane of thick wild locks
    for sx in (-1, 1):
        f.add(E((sx * 0.62, -2.0, 0.55), (0.75, 0.38, 0.3)), k=0.25)
        f.add(Ellipsoid(P((sx * 0.6, -2.05, 0.5)), np.array([0.7, 0.32, 0.26]) * hs, Rh @ rot_matrix(0, -sx * 28, 0)), k=0.2)  # scowl
        ec = P((sx * 0.55, -2.1, 0.12))
        f.sub(Sphere(ec, 0.34 * hs), k=0.06)
        f.add(Sphere(ec + Rh @ np.array([0, -0.08, 0]) * hs, 0.29 * hs), k=0.02)  # bulging glaring eye
        if not config.FDM:
            f.sub(Sphere(ec + Rh @ np.array([0, -0.36, 0]) * hs, 0.1 * hs), k=0.02)  # pupil
        f.sub(Cone(P((sx * 0.16, -2.25, 0.4)), P((sx * 0.26, -2.15, 0.95)), 0.07 * hs), k=0.04)  # furrow
    f.add(E((0, -2.4, -0.55), (0.65, 0.42, 0.45)), k=0.25)  # broad flat nose
    f.sub(E((0, -2.2, -1.45), (0.95, 0.34, 0.3)), k=0.08)  # snarling mouth
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.7, -2.05, -1.75)), P((sx * 0.9, -2.35, -0.85)), rf(0.26 * hs), _tip(0.12)), k=0.05)  # tusks
        f.add(Cone(P((sx * 0.35, -2.2, -1.28)), P((sx * 0.33, -2.25, -1.68)), rf(0.15 * hs), _tip(0.08)), k=0.02)  # fangs
        f.apply_ops(bezier_tube_ops(P((sx * 0.85, -1.4, 1.5)), P((sx * 1.6, -1.0, 3.2)), P((sx * 1.3, 0.4, 4.4)),
                                    rf(0.6 * hs), _tip(0.2), n=10, k=0.2))  # curved horns
        f.add(Cone(P((sx * 1.9, 0.2, -0.3)), P((sx * 2.9, 0.8, 0.4)), rf(0.45 * hs), _tip(0.15)), k=0.2)  # pointed ears
    tk = P((0, 0.9, 2.4))
    f.add(Ellipsoid(tk, np.array([0.7, 0.7, 1.1]) * hs, Rh), k=0.3)  # topknot
    f.add(Torus(P((0, 0.7, 1.9)), Rh @ np.array([0, 0.3, 1.0]), 0.65 * hs, rf(0.24)), k=0.05)  # its cord
    mane = []
    for j in range(22):  # thick, wild, spiky locks flaring out behind and round the head
        a = math.radians(-140 + 280 * j / 21) + rng.uniform(-0.08, 0.08)
        q0 = P((1.75 * math.sin(a), 0.5 + 1.25 * math.cos(a) * 0.55, rng.uniform(0.3, 1.5)))
        out = _n(Rh @ np.array([math.sin(a) * 0.9, 0.7 + 0.3 * math.cos(a), rng.uniform(-0.6, 0.3)]))
        ln = rng.uniform(3.0, 5.5)
        c1 = q0 + out * ln * 0.5 + np.array([0, 0, -ln * 0.15])
        c2 = q0 + out * ln + np.array([0, 0, -ln * rng.uniform(0.2, 0.6)])
        mane.append((q0, c1, c2))
        f.apply_ops(bezier_tube_ops(q0, c1, c2, rf(1.0), rf(0.35), n=8, k=0.3))
    fur_pass(f, [LockFur([(q0, c2, 1.2)], _n(c2 - q0), 0.4, 0.7, 0.12, seed + 30 + i) for i, (q0, c1, c2) in enumerate(mane)],
             FurRegion([], (0, 0, -1), 0.3, 2.0, 0.0, seed + 60))  # strands combed along each lock
    # ---- lamellar cuirass: crisp, flat, overlapping plate rows (an offset of the torso, each row stepping out
    # over the one below) laced in vertical cords
    Rc = J["Rc"]
    idx = np.nonzero(np.abs(d0) < 0.8)
    Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    ql = ((Pq - J["chest"]) @ Rc) / s
    e = np.maximum(ql[:, 2] - 2.5, -3.1 - ql[:, 2])  # > 0 outside the cuirass's height
    for sx in (-1, 1):
        sh_, el_ = J[("sh", sx)], J[("elbow", sx)]
        dv = Pq - sh_
        t_ = np.clip(dv @ (el_ - sh_) / np.dot(el_ - sh_, el_ - sh_), 0, 1)
        da = np.linalg.norm(dv - np.outer(t_, el_ - sh_), axis=1)
        e = np.maximum(e, (1.55 * s - da))  # not on the arms
        el2, hd2 = J[("elbow", sx)], J[("hand", sx)]
        dv = Pq - el2
        t_ = np.clip(dv @ (hd2 - el2) / np.dot(hd2 - el2, hd2 - el2), 0, 1.25)
        e = np.maximum(e, 1.5 * s - np.linalg.norm(dv - np.outer(t_, hd2 - el2), axis=1))  # nor the forearms and fists
    dv = Pq - butt
    t_ = np.clip(dv @ (top - butt) / np.dot(top - butt, top - butt), 0, 1)
    e = np.maximum(e, rh + 0.9 - np.linalg.norm(dv - np.outer(t_, top - butt), axis=1))  # nor the haft
    row = (2.5 - ql[:, 2]) / 0.9
    fr = row - np.floor(row)
    off = 0.3 + 0.22 * fr  # each row thickens downwards, so its bottom edge stands proud over the next
    cl = d0[idx] - off + np.clip(e / 0.12, 0.0, 1.0)
    f.d[idx] = np.minimum(f.d[idx], cl).astype(np.float32)
    if not config.FDM:
        for xc in np.linspace(-2.6, 2.6, 7):  # vertical lacing cords: a stitch over each row
            for r_ in range(6):
                z = 2.5 - 0.9 * (r_ + 0.5)
                o = J["chest"] + Rc @ np.array([0, 0, z]) * s
                tp = f.surface_point(o, Rc @ _n(np.array([xc, -2.3 + 0.3 * abs(xc), 0.0])), t_max=10.0)
                if tp is not None and np.linalg.norm(tp - o) < 3.8 * s:
                    f.add(Cone(tp + Rc @ np.array([0, 0, 0.3]), tp - Rc @ np.array([0, 0, 0.3]), 0.17), k=0.03)
    # skirt: six hanging lamellar panels (split at the front, sides and back), four lames each, laced
    T = config.fdm_pick(0.9, 1.0)
    for j in range(6):
        a0 = 2 * math.pi * j / 6 + 0.12
        a1 = a0 + 2 * math.pi / 6 - 0.24
        angs = np.linspace(a0, a1, 6)
        for r_ in range(4):
            rr0, rr1 = 3.25 + 0.18 * r_, 3.45 + 0.18 * r_
            z0, z1 = 1.9 - 1.45 * r_, 1.9 - 1.45 * r_ - 1.75
            top_ = [Pp((rr0 * math.cos(a), rr0 * 0.75 * math.sin(a), z0)) for a in angs]
            bot_ = [Pp((rr1 * math.cos(a), rr1 * 0.75 * math.sin(a), z1)) for a in angs]
            _strip(f, top_, bot_, T)
        if not config.FDM:
            for a in (a0 + 0.25, a1 - 0.25):  # lacing down each panel
                pts = [Pp(((3.4 + 0.18 * r_) * math.cos(a), (3.4 + 0.18 * r_) * 0.75 * math.sin(a), 1.9 - 1.45 * r_ - 0.8)) for r_ in range(4)]
                for q0, q1 in zip(pts[:-1], pts[1:]):
                    nrm = _n(np.array([math.cos(a), math.sin(a), 0.0]))
                    f.add(Cone(q0 + nrm * 0.5, q1 + nrm * 0.5, rf(0.3)), k=0.05)
    # sode: large, flat shoulder guards of five stacked lames hanging over each upper arm, laced
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        out = _n(Rc @ np.array([sx * 1.0, 0, 0]))
        for r_ in range(5):
            w = 3.6
            z0 = 1.8 - 1.25 * r_
            ys = np.linspace(-w, w, 6)
            top_ = [sh + out * (1.9 + 0.2 * r_) + Rc @ np.array([0, y, z0]) - out * 0.05 * y * y for y in ys]
            bot_ = [sh + out * (2.2 + 0.2 * r_) + Rc @ np.array([0, y, z0 - 1.6]) - out * 0.05 * y * y for y in ys]
            _strip(f, top_, bot_, T)
        if not config.FDM:
            for y in (-2.0, 0.0, 2.0):
                pts = [sh + out * (2.6 + 0.2 * r_) + Rc @ np.array([0, y, 1.0 - 1.25 * r_]) - out * 0.05 * y * y for r_ in range(5)]
                for q0, q1 in zip(pts[:-1], pts[1:]):
                    f.add(Cone(q0, q1, rf(0.3)), k=0.05)
    f.add(Torus(Pp((0, 0, 2.6)), J["Rp"] @ np.array([0, 0, 1.0]), 3.0 * s, rf(0.8)), k=0.3)  # sash
    for sx in (-1, 1):  # bracers and greaves
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(el + (wr - el) * 0.35, wr - (wr - el) * 0.05, 0.95 * s, 0.85 * s), k=0.15)
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        f.add(Cone(kn + (an - kn) * 0.15, an + (kn - an) * 0.12, 1.2 * s, 0.95 * s), k=0.2)
        f.add(Ellipsoid(kn + np.array([0, -0.7, 0.2]) * s, np.array([1.0, 0.5, 1.0]) * s), k=0.2)  # knee cop
    # ---- glaive: binding, guard ring, broad curved blade with a back spike, butt cap
    for j in range(6):
        f.add(Torus(top - ax * (1.2 + 0.4 * j), ax, rh + 0.08, rf(0.22)), k=0.03)
    f.add(Torus(top, ax, rh + 0.35, rf(0.38)), k=0.06)
    side = _n(np.cross(ax, (0, 0, 1)))
    if side[2] < 0:
        side = -side
    up_ = _n(np.cross(side, ax))
    if up_[2] < 0:
        up_ = -up_
    Tb = config.fdm_pick(0.7, 1.0)
    B = lambda a_, b_: top + ax * a_ + up_ * b_  # noqa: E731  the blade's plane
    spine = [(0.3, 0.55), (2.5, 0.75), (5.0, 1.15), (7.2, 1.9), (8.9, 3.1)]
    edge = [(8.9, 3.1), (7.6, 1.6), (5.6, 0.2), (3.0, -0.65), (0.3, -0.7)]
    outline = spine + edge[1:]
    cen = B(4.0, 0.6)
    for (a0, b0), (a1, b1) in zip(outline, outline[1:] + outline[:1]):
        f.add(Slab(cen, B(a0, b0), B(a1, b1), Tb), k=0.02)
    f.add(Cone(B(0.6, 0.25), B(6.5, 1.2), rf(0.38), rf(0.32)), k=0.08)  # the shinogi ridge
    f.add(Cone(top - ax * 0.3, top + ax * 0.6, rh * 1.4, rh * 1.35), k=0.06)  # habaki collar
    f.add(Cone(top + ax * 1.5 - up_ * 0.6, top + ax * 1.0 - up_ * 2.4, rf(0.5), _tip(0.2)), k=0.1)  # back spike
    f.add(Sphere(butt, rh * 1.6), k=0.1)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- shrine path: a tall carved stone lantern, moss between the flagstones, fallen leaves
    lc = np.array([-14.5, -9.0, Z(0.0)])
    Rl = rot_matrix(0, 0, 20)
    gops = [("add", Cone(lc, lc + np.array([0, 0, 1.2]), 2.6, 2.3), 0.1),  # base
            ("add", Cone(lc + np.array([0, 0, 1.2]), lc + np.array([0, 0, 6.2]), 1.0, 0.9), 0.2),  # pillar
            ("add", Torus(lc + np.array([0, 0, 3.0]), (0, 0, 1), 1.0, 0.25), 0.05), ("add", Torus(lc + np.array([0, 0, 4.4]), (0, 0, 1), 0.95, 0.25), 0.05),  # carved rings
            ("add", Cone(lc + np.array([0, 0, 6.2]), lc + np.array([0, 0, 6.8]), 1.9, 2.1), 0.1),  # middle platform
            ("add", Box(lc + np.array([0, 0, 7.9]), np.array([1.9, 1.9, 1.1]), 0.2, Rl), 0.1)]  # firebox
    for k_ in range(2):  # light windows through the firebox, both ways
        gops.append(("sub", Box(lc + np.array([0, 0, 7.9]), np.array([0.75, 2.2, 0.65]), 0.1, Rl @ rot_matrix(0, 0, 90 * k_)), 0.05))
    gops += [("add", Cone(lc + np.array([0, 0, 9.0]), lc + np.array([0, 0, 10.4]), 3.0, 0.6), 0.1)]  # roof
    for k_ in range(4):  # upturned roof corners
        c_ = lc + np.array([0, 0, 9.1]) + Rl @ np.array([2.4 * math.cos(math.pi / 4 + k_ * math.pi / 2), 2.4 * math.sin(math.pi / 4 + k_ * math.pi / 2), 0])
        gops.append(("add", Cone(c_, c_ + (c_ - lc - np.array([0, 0, 9.1])) * 0.25 + np.array([0, 0, 0.6]), 0.4, 0.3), 0.15))
    gops += [("add", Sphere(lc + np.array([0, 0, 10.8]), 0.6), 0.1), ("add", Cone(lc + np.array([0, 0, 11.2]), lc + np.array([0, 0, 11.9]), 0.35, rf(0.25)), 0.05)]  # hoju finial
    nm = Noise3(0.6, seed + 9)
    for _ in range(16):  # moss creeping between the stones
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(9.0, 22.0)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(0.05)])
        rr = rng.uniform(0.9, 1.7)
        gops.append(("add", Displace(Ellipsoid(c, (rr * 1.6, rr, 0.35), rot_matrix(0, 0, rng.uniform(0, 180))), lambda X, Y, Z_: 0.12 * nm(X, Y, Z_), 0.12), 0.2))
    for _ in range(12):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(12.0, 21.0)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(0.12)])
        gops.append(("add", Band(c, (0, 0, 1), 0.95, 0.5, 0.14, side=(math.cos(a * 3), math.sin(a * 3), 0)), 0.05))
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns, topknot and glaive excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/oni.py",
#  "items": [
#   {"id": "detail:oni", "name": "Oni", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/oni.jpg", "hp": 110, "armor_class": 16, "challenge": 7.0, "stat_block": "Oni (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["giant"],
#     "damage": ["slashing"],
#     "environment": ["forest", "urban"],
#     "features": ["fangs", "horns", "mane", "topknot", "tusks"],
#     "gear": ["bracers", "glaive", "greaves", "sash", "stone lantern"],
#     "pose": ["wide guard stance, glaive across"],
#     "race": ["oni"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "glaive"]}}
#  ]}
# ///
