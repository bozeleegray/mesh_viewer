"""Wraith, Medium, 25 mm base: a malevolent undead shade drifting over a barrow floor, its hooded,
armoured upper body solid, its lower body unravelling into loose, tattered ribbons of shadow streaming
back as it moves, a notched longsword levelled at the viewer in the right hand, the left claw reaching
out to drain life.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`) with no legs: below the waist a
twisting trunk of shadow runs down to a pool on the floor, and nine flat, flame-like ribbons stream back
from the waist (three reach the floor and carry the figure; six end in free flickering tips).
Hood: a draped cloth shell with an irregular opening (three overlapping cuts), a sagging brow, folds
from the crown down the back and at the cheeks, and a deep void holding a skull's suggestion (`parts.
skull_ops`, with jaw) whose orbits hold burning eyes with licks of flame. Rusted, battered pauldrons:
three overlapping lames with raised rims, rivets, dents, rust pitting and a bite out of the rim. A mail
hauberk of staggered domed links over the chest and belly, a ragged mantle, tattered sleeves, a bony
clawed left hand (`ghoul._hand`). Sword: `parts.sword_ops` hilt on a crisp diamond-section blade with
flat edge bands, a straight taper to the point, and notches.

Base (flagstone): a barrow mound rising behind, kerbed with weathered leaning stones and studded with
turf; a broken grave slab; grave goods: a toppled urn spilling coins, a rusted helm with a nasal, a
broken dagger, a torc, a skull and scattered bones.

Engraved HP 67 (SRD 5.1 Wraith).

Conventions: millimetres, Z up, the wraith faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, OpList, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops, sword_ops

META = {"name": "Wraith", "diam": 25.0, "size": "M", "height": 25.0, "color": (70, 70, 84)}
TAGS = {"category": "monster", "race": "wraith", "creature_type": "undead", "role": "soldier",
        "weapons": ["longsword", "life drain"], "gear": ["longsword", "pauldrons", "hood", "grave goods"], "armor": "mail",
        "features": ["hood", "burning eyes", "shadow wisps", "tatters", "claws"], "pose": "drifting, sword levelled"}
HEAD_TOP = None


def _blade(tip, direction, blade_len, spin=0.0, hw=1.0, T=0.5, point=2.6):
    """Crisp blade from its tip along direction: a diamond section (edges at +-hw, spine thickness T)
    tapering straight to the point over the last `point` mm."""
    u, v, w = frame(direction)
    R = np.stack([u, v, w], 1) @ rot_matrix(0, 0, spin)
    tip = np.asarray(tip, float)
    a, b, c = R[:, 0], R[:, 1], R[:, 2]

    def fn(X, Y, Z_):
        dx, dy, dz = X - tip[0], Y - tip[1], Z_ - tip[2]
        lu = dx * a[0] + dy * a[1] + dz * a[2]
        lv = dx * b[0] + dy * b[1] + dz * b[2]
        lw = dx * c[0] + dy * c[1] + dz * c[2]
        wid = hw * np.clip(lw / point, 0.02, 1.0)
        th = T * np.clip(0.7 + 0.3 * lw / point, 0.7, 1.0)
        w2, t2 = wid * 1.3, th * 1.5  # diamond section with flat edge bands, so the edges are not knife-thin
        d = (np.abs(lu) * t2 + np.abs(lv) * w2 - w2 * t2) / np.sqrt(t2 * t2 + w2 * w2)
        d = np.maximum(d, np.maximum(np.abs(lu) - wid, np.abs(lv) - th))
        return np.maximum(d, np.maximum(-lw, lw - blade_len))
    e = blade_len + hw + 0.5
    return Func(fn, tip - e, tip + e)


def _ribbon(p0, p1, p2, w0, w1, th, n, k=0.18):
    """Flat tattered ribbon along a quadratic Bezier, its broad face turned outward from the funnel axis."""
    p0, p1, p2 = (np.asarray(q, float) for q in (p0, p1, p2))
    ts = np.linspace(0, 1, n)
    pts = [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 for t in ts]
    ops = []
    for i, t in enumerate(ts[:-1]):
        c = (pts[i] + pts[i + 1]) / 2
        tg = _n(pts[i + 1] - pts[i])
        rad = np.array([c[0] - p0[0], c[1] - p0[1], 0.0]) + np.array([1e-3, 0, 0])
        rad = _n(rad - tg * np.dot(rad, tg))
        wd = _n(np.cross(tg, rad))
        M = np.stack([wd, tg, rad], 1)
        L = np.linalg.norm(pts[i + 1] - pts[i])
        wt = w0 + (w1 - w0) * t
        ops.append(("add", Ellipsoid(c, (wt, L * 1.3, max(th * (1 - 0.4 * t), config.r_feature(0.36))), M), k))
    return ops


def build(seed=6767):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.09, 0.095))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 1.0, Z(13.0)), "pelvis_rot": (8, 0, -10), "chest_rot": (16, 0, -8),
            "head_rot": (-14, 0, 12), "span_mul": 1.0, "head_scale": 1.0,
            "ankle": {-1: (-2.0, 2.0, Z(5.0)), 1: (2.0, 2.0, Z(5.0))},
            "hand": {-1: (-4.2, -1.6, Z(17.6)), 1: (4.6, -7.4, Z(17.0))},
            "elbow_pole": {-1: (-1.0, 0.6, -0.4), 1: (0.6, 0.2, -1.0)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.95)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0)
    # ---- the lower body unravelling into twisting wisps of shadow down to the floor
    top_c = Pp((0, 0, 0.4))
    bot = np.array([0.6, 1.8, Z(0.5)])
    ops.append(("add", Cone(top_c, top_c + (bot - top_c) * 0.45, 2.6 * s, 1.4), 0.8))
    for j in range(14):  # the trunk twisting down to the floor
        t0, t1 = j / 14, (j + 1) / 14
        c0 = top_c + (bot - top_c) * t0 + np.array([0.6 * math.sin(5 * t0), 0.5 * math.cos(4 * t0), 0])
        c1 = top_c + (bot - top_c) * t1 + np.array([0.6 * math.sin(5 * t1), 0.5 * math.cos(4 * t1), 0])
        ops.append(("add", Cone(c0, c1, 2.2 * (1 - t0) + 0.75 * t0, 2.2 * (1 - t1) + 0.75 * t1), 0.4))
    for b in range(9):  # loose, tattered, flame-like ribbons of shadow streaming back from the waist
        a0 = math.radians(-90 + 40 * b + rng.uniform(-8, 8))
        q0 = top_c + np.array([2.0 * math.cos(a0), 2.0 * math.sin(a0), -0.6])
        if b % 3 == 0:  # three reach the floor and carry the figure
            q2 = bot + np.array([1.8 * math.cos(a0 + 1.0), 1.8 * math.sin(a0 + 1.0) + 0.8, -0.1])
            q1 = (q0 + q2) / 2 + np.array([2.2 * math.cos(a0 + 0.8), 2.2 * math.sin(a0 + 0.8) + 1.2, 0])
            ops += _ribbon(q0, q1, q2, 1.3, 0.7, 0.45, 24, k=0.3)
        else:  # the rest stream back and end in free flame tips
            back = rng.uniform(4.0, 6.0)
            zt = rng.uniform(3.0, 7.5)
            q2 = np.array([q0[0] * 1.5 + 0.6 * math.cos(a0 + 0.6), top_c[1] + back + 0.8 * math.sin(a0), Z(zt)])
            q2[:2] *= min(1.0, (R_top - 1.6) / max(np.linalg.norm(q2[:2]), 1e-6))
            q1 = (q0 + q2) / 2 + np.array([1.4 * math.cos(a0 + 0.7), -0.8, -1.6])
            ops += _ribbon(q0, q1, q2, 1.25, 0.3, 0.42, 22, k=0.3)
            tg = _n(q2 - q1)
            ops.append(("add", Cone(q2 - tg * 0.4, q2 + tg * 0.9 + np.array([0, 0, 0.5]), config.r_feature(0.32), _tip(0.1)), 0.15))  # the flickering tip
    ops.append(("add", Ellipsoid(bot + np.array([0, 0, -0.2]), (3.2, 3.0, 0.6)), 0.6))  # pooling shadow on the stones
    # ---- the right fist with the sword drawn back
    hR = J[("hand", -1)]
    bl_dir = _n(np.array([0.38, -0.88, -0.2]))  # blade levelled at the viewer across the body
    fb, fd = fist_ops(hR, -bl_dir, _n(hR - J[("elbow", -1)]), s=1.0, rh=config.r_haft(0.4))
    ops += fb
    tipS = hR + bl_dir * 10.6
    sw = [("add", _blade(tipS, -bl_dir, 9.0, spin=70.0, T=config.fdm_pick(0.5, 0.75)), 0.0)] + sword_ops(tipS, -bl_dir, blade_len=9.0, spin=70.0)[2:]
    hops = OpList()
    wl = J[("wrist", 1)]
    _hand(hops, wl, _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -0.3, -1.0]), s=1.1, spread=24.0, curl=34.0, talon=0.9)
    # ---- head under a deep cowl
    Rh = J["Rh"]
    hc = J["head"]
    P = lambda q: hc + Rh @ (np.asarray(q, float) * J["hs"])  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * J["hs"], Rh)  # noqa: E731
    ops.append(("add", Cone(P((0, 0.9, 0.6)), P((0, 3.0, -1.4)), 1.7 * J["hs"], 0.8), 0.9))  # the hood falling back in a draped tail
    ops.append(("add", Cone(P((0, 0.6, -1.4)), Pc((0, 0.6, 2.4)), 1.9 * J["hs"], 2.6 * s), 0.8))  # hood skirts over the shoulders
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(31.0)), h)
    f.apply_ops(ops + sw)
    for op, p, k in list(fd) + hops.ops:
        f.apply(p, op, k)
    # the draped hood: a cloth shell with an irregular opening, a deep void, a skull's suggestion in it
    hs = J["hs"]
    h_out = E((0, 0.3, 0.25), (2.4, 2.65, 2.55))
    o1, o2, o3 = E((0, -2.5, -0.6), (1.6, 1.75, 2.0)), E((0.4, -2.6, -1.7), (1.25, 1.5, 1.15)), E((-0.55, -2.4, 0.75), (0.85, 1.3, 0.85))
    lo, hi = h_out.bbox()
    f.add(Func(lambda X, Y, Z_: np.maximum(h_out(X, Y, Z_), -np.minimum(np.minimum(o1(X, Y, Z_), o2(X, Y, Z_)), o3(X, Y, Z_))), lo, hi), k=0.3)
    f.add(E((0.1, -1.75, 1.55), (1.75, 0.95, 0.7)), k=0.5)  # the brow of the hood sagging over the opening
    f.sub(E((0, -1.3, -0.45), (1.55, 1.7, 1.9)), k=0.35)  # the void
    fw = Rh @ np.array([0, -1.0, 0])
    yaw, pitch = math.degrees(math.atan2(fw[0], -fw[1])), -math.degrees(math.asin(np.clip(fw[2], -1, 1)))
    sc_ = 0.5 * hs
    skc = P((0, -0.15, -0.35))
    for op, pr, k in skull_ops(skc, yaw=yaw, pitch=pitch, scale=sc_, jaw=True):
        f.apply(pr, op, k)
    from detailkit.sdf import Local
    Ls = Local(skc, rot_matrix(pitch, 0, yaw), sc_)
    for sx in (-1, 1):
        f.add(Sphere(Ls.p((sx * 0.72, -1.75, -0.3)), rf(0.36)), k=0.05)  # burning eyes deep in the orbits
        f.add(Cone(Ls.p((sx * 0.72, -1.95, -0.1)), Ls.p((sx * 0.85, -2.0, 0.9)), rf(0.3), _tip(0.08)), k=0.06)  # a lick of flame off each
    for j, sx in enumerate((-1.0, -0.4, 0.3, 0.9)):  # cloth folds running from the crown down the back
        f.apply_ops(bezier_tube_ops(P((sx * 0.9, -0.9, 2.35)), P((sx * 2.0, 1.4, 2.0)), P((sx * 1.9, 2.8, -1.2 - 0.3 * j)),
                                    rf(0.42), rf(0.3), n=9, k=0.35))
    for sx in (-1, 1):  # folds gathered at the cheeks of the hood
        f.apply_ops(bezier_tube_ops(P((sx * 1.85, -1.6, 0.9)), P((sx * 2.25, -1.2, -0.6)), P((sx * 1.9, -1.0, -2.4)), rf(0.4), rf(0.32), n=7, k=0.3))
    # ---- ragged mantle over rusted pauldrons, a mail band over the chest, tattered sleeves
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        for r_ in range(3):  # three overlapping lames, the lowest smallest
            d = _n(np.array([sx * 1.0, 0.0, 1.1 - 0.45 * r_]))
            u_, v_, w_ = frame(d)
            c = sh + d * 1.0 + np.array([sx * 0.25 * r_, 0, -0.75 * r_])
            f.add(Ellipsoid(c, (1.95 - 0.2 * r_, 1.85 - 0.2 * r_, 0.62), np.stack([u_, v_, w_], 1)), k=0.08)
            f.add(Ellipsoid(c + d * 0.45, (1.6 - 0.2 * r_, 1.5 - 0.2 * r_, 0.25), np.stack([u_, v_, w_], 1)), k=0.15)  # raised rim
            for t in range(4):  # rivets along the lower edge
                ang = math.radians(-60 + 40 * t)
                q = c + (u_ * math.cos(ang) + v_ * math.sin(ang)) * (1.6 - 0.2 * r_) * 0.85 + w_ * 0.35
                f.add(Sphere(q, rf(0.24)), k=0.04)
        top = sh + _n(np.array([sx * 1.0, 0.0, 1.1])) * 1.65
        for _ in range(2):  # dents
            f.sub(Sphere(top + rng.normal(0, 0.6, 3) * np.array([1, 1, 0.4]) + np.array([0, 0, 0.75]), 0.45), k=0.15)
        for _ in range(9):  # rust pitting
            f.sub(Sphere(top + rng.normal(0, 0.9, 3) * np.array([1, 1, 0.5]) + np.array([0, 0, 0.55]), rng.uniform(0.14, 0.2)), k=0.03)
        f.sub(Box(top + np.array([sx * 1.4, -1.2, -0.6]), (0.35, 0.5, 0.9), 0.05, rot_matrix(0, 0, 30)), k=0.05)  # a bite out of the rim
        for j in range(3):
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            q = wr - (wr - el) * 0.2 + np.array([0, 0.3 * (j - 1), -0.2])
            f.apply_ops(bezier_tube_ops(q, q + np.array([0.1 * sx, 0.3, -1.4]), q + np.array([0.2 * sx, 0.8, -2.6 - 0.4 * j]), rf(0.4), rf(0.3), n=6, k=0.1))
    for j in range(14):  # mantle tatters
        a = math.radians(-170 + 340 * j / 13)
        q = Pc((3.0 * math.sin(a), 1.2 * math.cos(a) + 0.6, 2.8))
        d = _n(J["Rc"] @ np.array([math.sin(a) * 0.3, math.cos(a) * 0.3 + 0.3, -1.0]))
        f.add(Cone(q, q + d * rng.uniform(2.6, 4.6), rf(0.55), rf(0.32)), k=0.25)
    zc = J["Rc"] @ np.array([0, 0, 1.0])
    for r_ in range(12):  # mail hauberk: staggered rings of domed links over the chest and belly
        cz = Pc((0, 0.2, 1.4 - 0.46 * r_))
        for j in range(30):
            ang = 2 * math.pi * (j + 0.5 * (r_ % 2)) / 30
            dr = _n(J["Rc"] @ np.array([math.sin(ang), -math.cos(ang), 0]))
            q = f.surface_point(cz, dr, t_max=5.0)
            if q is None or np.dot(dr, (0, 1.0, 0)) > 0.55:
                continue
            f.add(Sphere(q - dr * 0.16, rf(0.3)), k=0.04)
    # notches in the sword blade
    for j in range(3):
        q = hR + bl_dir * (4.0 + 2.2 * j)
        f.sub(Sphere(q + _n(np.cross(bl_dir, (1, 0, 0))) * 0.55, 0.25), k=0.03)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- barrow floor: a broken grave slab, bones
    sc = np.array([-6.6, -5.8, Z(0.45)])
    Rs = rot_matrix(0, 0, 35)
    gops = [("add", Box(sc, np.array([1.8, 3.0, 0.45]), 0.15, Rs), 0.0),
            ("sub", Cone(sc + Rs @ np.array([-2.0, 0.6, 0.5]), sc + Rs @ np.array([2.0, -0.4, 0.5]), 0.2), 0.04),  # crack
            ("add", Box(sc + Rs @ np.array([0, 1.0, 0.5]), np.array([0.2, 1.1, 0.12]), 0.05, Rs), 0.04),  # carved cross
            ("add", Box(sc + Rs @ np.array([0, 1.5, 0.5]), np.array([0.8, 0.2, 0.12]), 0.05, Rs), 0.04)]
    # the barrow mound rising behind, kerbed with standing stones
    mc_ = np.array([0.0, 8.4, Z(-0.9)])
    gops.append(("add", Ellipsoid(mc_, (7.2, 3.0, 2.1)), 0.0))
    for j in range(6):  # kerb stones along its foot, weathered and leaning
        a = math.radians(-70 + 140 * j / 5)
        q = mc_ + np.array([7.4 * math.sin(a), -3.2 * math.cos(a), 0.9])
        hgt = 0.5 + 0.35 * rng.random()
        gops.append(("add", Ellipsoid(q + np.array([0, 0, hgt * 0.4]), (0.85, 0.55, hgt + 0.2), rot_matrix(rng.uniform(-12, 12), rng.uniform(-12, 12), math.degrees(a))), 0.25))
    for j in range(10):  # turf tufts and stones on the mound
        q = mc_ + np.array([rng.uniform(-5.5, 5.5), rng.uniform(-1.2, 2.0), 0])
        q[2] = Z(-0.9) + 2.1 * math.sqrt(max(0.0, 1 - (q[0] / 7.2) ** 2 - ((q[1] - mc_[1]) / 3.0) ** 2)) - 0.1
        gops.append(("add", Sphere(q, rng.uniform(0.35, 0.55)), 0.2))
    # grave goods: a toppled urn spilling coins, a rusted helm, a broken dagger, a torc, a skull by the slab
    uc = np.array([7.4, -2.4, Z(1.2)])
    Ru = rot_matrix(0, 80, 20)
    gops += [("add", Ellipsoid(uc, (1.3, 1.3, 1.6), Ru), 0.0), ("add", Cone(uc + Ru @ np.array([0, 0, 1.2]), uc + Ru @ np.array([0, 0, 2.2]), 0.75, 0.95), 0.3),
             ("sub", Cone(uc + Ru @ np.array([0, 0, 1.95]), uc + Ru @ np.array([0, 0, 2.4]), 0.2, config.fdm_pick(0.45, 0.3)), 0.1),  # the dark mouth
             ("add", Torus(uc + Ru @ np.array([0, 0, 0.3]), Ru @ np.array([0, 0, 1.0]), 1.3, rf(0.3)), 0.1)]
    for j in range(8):
        q = uc + Ru @ np.array([0, 0, 2.6]) + np.array([rng.uniform(-1.6, 0.6), rng.uniform(-1.8, 0.4), 0])
        q[2] = Z(-0.3)
        gops.append(("add", Cone(q, q + np.array([0, 0, 0.75]), 0.55, 0.55), 0.05))  # coins, seated in the floor
    hm = np.array([-8.2, 1.8, Z(0.9)])
    gops += [("add", Ellipsoid(hm, (1.5, 1.7, 1.3), rot_matrix(70, 0, 30)), 0.0),
             ("sub", Ellipsoid(hm + np.array([1.1, -0.9, -1.4]), (0.8, 1.0, 0.7), rot_matrix(70, 0, 30)), 0.05),
             ("add", Box(hm + np.array([-0.5, -1.0, 0.4]), (0.36, 0.32, 0.9), 0.08, rot_matrix(20, 0, 30)), 0.08),
             ("sub", Sphere(hm + np.array([-0.9, 0.6, 1.0]), 0.4), 0.05)]
    dg = np.array([2.6, -9.4, Z(0.3)])
    gops += [("add", Box(dg, (0.5, 1.7, 0.25), 0.1, rot_matrix(0, 0, -25)), 0.0),
             ("add", Box(dg + rot_matrix(0, 0, -25) @ np.array([0, 1.9, 0.05]), (1.2, 0.25, 0.3), 0.1, rot_matrix(0, 0, -25)), 0.05),
             ("add", Cone(dg + rot_matrix(0, 0, -25) @ np.array([0, 2.1, 0.05]), dg + rot_matrix(0, 0, -25) @ np.array([0, 3.5, 0.05]), 0.35, 0.3), 0.05)]
    gops.append(("add", Torus(np.array([4.4, -5.6, Z(0.2)]), (0, 0, 1.0), 0.95, 0.25), 0.05))
    gops += [(op, pr, k) for op, pr, k in skull_ops(np.array([-4.2, -8.6, Z(1.0)]), yaw=-30, pitch=20, scale=0.5, jaw=False)]
    gops += bone_ops((6.0, -7.4, Z(0.4)), (8.4, -5.0, Z(0.4)), r=0.38, knob=0.65)
    gops += bone_ops((-9.4, -2.0, Z(0.4)), (-7.0, -1.0, Z(0.4)), r=0.36, knob=0.6)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the cowl above the base top (sword excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wraith.py",
#  "items": [
#   {"id": "detail:wraith", "name": "Wraith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/wraith.jpg", "hp": 67, "armor_class": 13, "challenge": 5.0, "stat_block": "Wraith (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["underdark"],
#     "features": ["burning eyes", "claws", "hood", "shadow wisps", "tatters"],
#     "gear": ["grave goods", "hood", "longsword", "pauldrons"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["drifting, sword levelled"],
#     "race": ["wraith"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["soldier"],
#     "weapons": ["life drain", "longsword"]}}
#  ]}
# ///
