"""Glabrezu, Large, 50 mm base: a towering four-armed demon of the Abyss, its two huge arms ending in
great serrated pincers raised wide and open, its two smaller arms held low before its chest weaving a
spell, its horned, dog-like head lowered in a fanged snarl.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`) scaled to Large: a massive barrel
chest with pectorals and a ridged six-pack, hunched shoulders, demon hide plates staggered over the back.
Legs are goat-like and digitigrade: a muscled thigh forward to the knee, a calf back to a raised hock,
a cannon down to the fetlock, shaggy fur at the fetlocks and behind the hocks, cloven clawed hooves.
The great arms rise from the top of the shoulders: thick and knobbed, in plated segments (a raised
joint ring and an overlapping plate per segment), ending in the Giant Crab's pincers
(`giant_crab._chela`) scaled up, with saw teeth along each cutting edge. The small arms (deltoids, biceps,
forearms) come from under the great ones, with clawed hands (`ghoul._hand`) round an orb wrapped in
crackle and throwing jagged bolts, three arcing to the fingers. Head, enlarged 1.4x: a long canine muzzle
wrinkled in a snarl, the lip drawn back off long fangs, flared nostrils, brows knotted in a scowl, small
eyes, a dropped jaw, two thick ridged curving horns. Hide: a rough, warty texture; a ridge of spines
down the back.

Base (rocky): a ritual circle (two raised rings, twenty runes between them, a five-pointed star within)
on the floor, clusters of jagged, leaning Abyssal stone shards at the rim, bones and a skull.

Engraved HP 157 (SRD 5.1 Glabrezu).

Conventions: millimetres, Z up, the glabrezu faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.giant_crab import _chela
from detailed.human import arm_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Glabrezu", "diam": 50.0, "size": "L", "height": 50.0, "color": (140, 80, 70)}
TAGS = {"category": "monster", "race": "glabrezu", "creature_type": "fiend", "role": "brute",
        "weapons": ["pincers", "claws", "spells"], "gear": [], "armor": "none",
        "features": ["four arms", "serrated pincers", "horns", "canine head", "fangs", "spines", "hide plates", "digitigrade legs"], "pose": "pincers raised, small hands casting"}
HEAD_TOP = None


def _shard(c, size, rng, lean=(0.0, 0.0)):
    """Jagged stone: a convex polyhedron cut by nine random planes, taller than wide, leaning."""
    c = np.asarray(c, float)
    ns, ds = [], []
    for _ in range(9):
        n = _n(rng.normal(size=3) * np.array([1.0, 1.0, 0.55]))
        ns.append(n)
        ds.append(size * rng.uniform(0.75, 1.05) * (1.0 + 0.9 * max(n[2], 0.0)))
    R = rot_matrix(lean[0], lean[1], rng.uniform(0, 360))
    ns = [R @ n for n in ns]

    def fn(X, Y, Z_):
        d = Z_ - 1e6 * 0 - (c[2] + 3.0 * size)
        for n, dd in zip(ns, ds):
            p = (X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z_ - c[2]) * n[2] - dd
            d = smax(d, p, 0.7) if config.FDM else np.maximum(d, p)  # FDM: blunt edges, sharp ones are under 1 mm thick
        return d - config.fdm_pick(0.0, 0.2)
    e = 3.2 * size
    return Func(fn, c - e, c + e)


def build(seed=1577):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.6, "pelvis": (0.0, 2.0, Z(18.0)), "pelvis_rot": (10, 0, 0), "chest_rot": (16, 0, 0),
            "head_rot": (-18, 0, 0), "span_mul": 1.1, "head_scale": 1.0, "leg_mul": 0.95,
            "ankle": {-1: (-5.6, 5.0, Z(3.0)), 1: (5.6, 0.0, Z(3.0))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.5, -1.0, 0.0), 1: (0.5, -1.0, 0.0)},
            "hand": {-1: (-3.0, -8.0, Z(24.0)), 1: (3.0, -8.0, Z(24.0))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.8), 1: (1.0, 0.2, -0.8)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=0.2, chest_mul=1.3)
    LEG = []
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops.append(("add", Ellipsoid(Pc((0, 1.0, 1.6)), np.array([4.0, 2.2, 2.4]) * s, J["Rc"]), 1.0))  # hunched shoulders
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.85, bare_forearm=True)  # the small arms
        # goat-like digitigrade leg: thigh forward to the knee, shin back to a raised hock, cannon down to the fetlock
        an, tf = J[("ankle", sx)], _n(J[("toe", sx)])
        sd = np.cross(tf, (0, 0, 1))
        hip = J[("hip", sx)]
        g = np.array([an[0], an[1], Z(0.0)])
        hock = g - tf * 2.8 + np.array([0, 0, 6.6])
        fet = g + tf * 0.2 + np.array([0, 0, 1.6])
        knee = hip + (hock - hip) * 0.42 + tf * 4.2 + np.array([sx * 0.6, 0, 0.8])
        ops += [("add", Cone(hip, knee, 3.1, 2.2), 0.8), ("add", Cone(knee, hock, 2.1, 1.25), 0.5),
                ("add", Cone(hock, fet, 1.2, 1.0), 0.4), ("add", Sphere(hock, 1.35), 0.4), ("add", Sphere(knee, 2.1), 0.5)]
        ta = _n(knee - hip)
        ops.append(("add", Ellipsoid(hip + (knee - hip) * 0.45 + tf * 0.8, (2.7, 2.6, 4.2), np.stack([np.cross(ta, sd), sd, ta], 1)), 0.8))  # quadriceps
        sa = _n(hock - knee)
        ops.append(("add", Ellipsoid(knee + (hock - knee) * 0.35 - tf * 0.9, (1.6, 1.7, 2.6), np.stack([np.cross(sa, sd), sd, sa], 1)), 0.6))  # calf
        LEG.append((sx, fet, hock, tf))
        fc = np.array([fet[0], fet[1], Z(0.9)]) + tf * 1.0
        ops += [("add", Cone(fet, fc, 1.1, 1.15), 0.5)]
        for a in (-1, 1):  # cloven, clawed hoof
            d = _n(tf + sd * a * 0.25)
            ops += [("add", Ellipsoid(fc + d * 1.2 + sd * a * 0.5, (0.8, 1.3, 0.75), np.stack([np.cross(d, (0, 0, 1)), d, np.array([0, 0, 1.0])], 1)), 0.3),
                    ("add", Cone(fc + d * 2.2 + sd * a * 0.5, fc + d * 3.0 + sd * a * 0.6 + np.array([0, 0, -0.5]), 0.45, _tip(0.18)), 0.08)]
    # ---- the great arms rising from the shoulders, ending in huge pincers
    great = []
    for sx in (-1, 1):
        sh = Pc((sx * 3.4, 0.8, 3.0))
        el = sh + np.array([sx * 7.0, -1.5, 3.4])
        wr = el + np.array([sx * 0.4, -6.5, 5.0])
        ops += [("add", Sphere(sh, 2.6), 0.8), ("add", Cone(sh, el, 2.2, 1.8), 0.5), ("add", Sphere(el, 1.9), 0.4),
                ("add", Cone(el, wr, 1.8, 1.5), 0.4), ("add", Sphere(wr, 1.6), 0.3)]
        great.append((sx, sh, el, wr))
    gops = OpList()
    det = []
    PINCERS = []
    for sx, sh, el, wr in great:
        d = _n(np.array([-sx * 0.2, -0.7, 0.75]))
        up = _n(np.array([-sx * 1.0, 0.0, 0.3]))
        PINCERS.append(_chela(gops, det, wr, d, up, 6.0, 3.2, 5.2, 40, rng))
    # ---- the head: a long canine muzzle, heavy brow, open fanged jaw, thick curving horns
    Rh = J["Rh"]
    hc = J["head"] + Rh @ np.array([0, -0.6, -0.4])
    gS = 1.4  # the head enlarged against the body
    hc = hc + Rh @ np.array([0, -0.5, 0.9])
    P = lambda q: hc + Rh @ (np.asarray(q, float) * gS)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * gS, Rh)  # noqa: E731
    ops += [("add", E((0, 0.3, 0.3), (2.6, 2.8, 2.5)), 0.6), ("add", E((0, -2.8, -0.6), (1.6, 2.6, 1.3)), 0.8),  # skull, muzzle
            ("add", E((0, -2.6, -2.1), (1.4, 2.2, 0.7)), 0.5)]  # dropped jaw
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([sx * -1.0, 0, 0.3]), s=s * 1.0, spread=24.0, curl=36.0, talon=0.9)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(56.0)), h)
    f.apply_ops(ops + gops.ops)
    # ---- rough, warty hide texture
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.6
    n1 = Noise3(0.9, seed)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.08 * np.abs(n1(Xb, Yb, Zb))).astype(np.float32)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    f.sub(E((0, -3.6, -1.3), (1.2, 2.0, 0.42)), k=0.15)  # the gape
    f.add(E((0, -1.9, 1.2), (2.2, 0.7, 0.6)), k=0.3)  # heavy brow
    for j in range(4):  # the snarl: skin wrinkled up across the top of the muzzle
        y = -2.7 - 0.55 * j
        f.add(Cone(P((-0.95 + 0.1 * j, y, 0.45 - 0.08 * j)), P((0.95 - 0.1 * j, y - 0.15, 0.45 - 0.08 * j)), rf(0.28), rf(0.28)), k=0.15)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 1.2, -2.1, 0.6)), 0.6), k=0.05)  # small eyes
        f.add(E((sx * 0.62, -5.2, -0.3), (0.42, 0.35, 0.3)), k=0.12)  # flared nostril wings
        f.sub(Sphere(P((sx * 0.6, -5.3, -0.4)), rf(0.25)), k=0.03)  # nostrils
        for j in range(4):
            y = -5.0 + 0.85 * j
            ln = 1.0 if j == 3 else 0.7
            f.add(Cone(P((sx * 1.1, y, -0.95)), P((sx * 1.05, y, -0.95 - ln)), rf(0.42), _tip(0.16)), k=0.04)  # upper fangs
            f.add(Cone(P((sx * 1.0, y + 0.3, -1.75)), P((sx * 0.98, y + 0.3, -1.75 + ln * 0.85)), rf(0.38), _tip(0.16)), k=0.04)  # lower fangs
        f.add(E((sx * 1.3, -3.7, -0.7), (0.32, 1.7, 0.3)), k=0.2)  # the upper lip drawn back off the fangs
        f.add(Cone(P((sx * 1.05, -1.6, 1.25)), P((sx * 0.3, -2.25, 0.85)), rf(0.45), rf(0.38)), k=0.2)  # brows knotted in a scowl
        f.apply_ops(bezier_tube_ops(P((sx * 1.4, -1.0, 2.0)), P((sx * 4.2, 0.0, 4.0)), P((sx * 3.4, 2.6, 6.0)),
                                    rf(1.0 * gS), _tip(0.3), n=12, k=0.25))  # thick curving horns
        for t in np.linspace(0.12, 0.7, 6):  # their ridges
            p0, p1, p2 = P((sx * 1.4, -1.0, 2.0)), P((sx * 4.2, 0.0, 4.0)), P((sx * 3.4, 2.6, 6.0))
            c = (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2
            dv = _n(2 * (1 - t) * (p1 - p0) + 2 * t * (p2 - p1))
            f.add(Torus(c, dv, rf(1.0 * gS) * (1 - t) + 0.3 * t, rf(0.22)), k=0.08)
        f.add(Cone(P((sx * 2.4, 0.4, 0.4)), P((sx * 3.6, 1.2, 1.4)), rf(0.7), _tip(0.2)), k=0.2)  # pointed ears
    # ---- a crackling orb between the small hands, spines down the back
    oc = (J[("hand", -1)] + J[("hand", 1)]) / 2 + np.array([0, -1.0, 1.2])
    f.add(Sphere(oc, 1.6), k=0.3)
    for j in range(9):  # jagged bolts of crackling energy, three arcing to the fingers
        d = _n(rng.normal(size=3))
        q = oc + d * 1.5
        tgt = J[("hand", (-1, 1)[j % 2])] if j < 3 else oc + d * 3.4
        for kk in range(4):
            nq = q + (tgt - q) / (4 - kk) + _n(rng.normal(size=3)) * 0.45
            f.add(Cone(q, nq, rf(0.36), rf(0.32)), k=0.05)
            q = nq
    for j in range(6):  # crackle hugging the orb
        a0 = rng.uniform(0, 2 * math.pi)
        ax_ = _n(rng.normal(size=3))
        u_, v_, _w = frame(ax_)
        pts = [oc + (u_ * math.cos(a0 + 0.5 * i) + v_ * math.sin(a0 + 0.5 * i)) * 1.62 + ax_ * (0.3 if i % 2 else -0.3) for i in range(4)]
        for q0, q1 in zip(pts, pts[1:]):
            f.add(Cone(q0, q1, rf(0.3)), k=0.04)
    for sx in (-1, 1):  # muscle on the small arms
        sh_, el_, wr_ = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        a1, a2 = _n(el_ - sh_), _n(wr_ - el_)
        f.add(Ellipsoid(sh_ + (el_ - sh_) * 0.5 + np.array([0, -0.5, 0.3]), (1.45, 1.45, 2.4), np.stack([frame(a1)[0], frame(a1)[1], a1], 1)), k=0.6)  # biceps
        f.add(Ellipsoid(sh_ + (el_ - sh_) * 0.18, (1.9, 1.9, 1.7), np.stack([frame(a1)[0], frame(a1)[1], a1], 1)), k=0.6)  # deltoid
        f.add(Ellipsoid(el_ + (wr_ - el_) * 0.3, (1.15, 1.15, 2.0), np.stack([frame(a2)[0], frame(a2)[1], a2], 1)), k=0.5)  # forearm
    # a massive chest and abdomen: pectorals over the breastbone, a ridged six-pack
    fwd = _n(J["Rc"] @ np.array([0, -1.0, 0.0]))
    for sx in (-1, 1):
        q = f.surface_point(J["chest"], _n(fwd + J["Rc"] @ np.array([sx * 0.5, 0, 0.25])), t_max=12.0)
        if q is not None:
            f.add(Ellipsoid(q - fwd * 0.9, np.array([2.6, 1.3, 1.9]) * 1.0, np.stack([J["Rc"][:, 0], fwd, J["Rc"][:, 2]], 1) @ rot_matrix(0, sx * 12, 0)), k=0.8)
    for r_ in range(3):
        for sx in (-1, 1):
            o = J["chest"] + (J["pelvis"] - J["chest"]) * (0.42 + 0.17 * r_) + J["Rc"][:, 0] * sx * 1.05
            q = f.surface_point(o, fwd, t_max=10.0)
            if q is not None:
                f.add(Ellipsoid(q - fwd * 0.35, (1.0, 0.55, 0.8), np.stack([J["Rc"][:, 0], fwd, J["Rc"][:, 2]], 1)), k=0.35)
    # demon hide plates over the back and shoulders
    bk = -fwd
    for r_ in range(4):
        for cx in ((-2.7, -1.4, 1.4, 2.7) if r_ % 2 == 0 else (-2.05, 2.05)):
            o = J["chest"] + (J["pelvis"] - J["chest"]) * (0.05 + 0.2 * r_) + J["Rc"][:, 0] * cx * 1.1
            q = f.surface_point(o, bk, t_max=12.0)
            if q is None:
                continue
            nrm = _n(q - o)
            u_, v_, _w = frame(nrm)
            f.add(Ellipsoid(q - nrm * 0.2, (1.9, 1.7, 0.55), np.stack([J["Rc"][:, 0], _n(np.cross(nrm, J["Rc"][:, 0])), nrm], 1)), k=0.15)
    for sx, sh, el, wr in great:  # plated segments down the great arms
        for a_, b_, ra, rb in ((sh, el, 2.2, 1.8), (el, wr, 1.8, 1.5)):
            ax_ = _n(b_ - a_)
            for t in np.linspace(0.22, 0.8, 3):
                c = a_ + (b_ - a_) * t
                f.add(Torus(c - ax_ * 0.5, ax_, (ra + (rb - ra) * t) + 0.1, rf(0.45)), k=0.15)  # segment joint
                u_, v_, _w = frame(ax_)
                top = _n(np.array([0, 0, 1.0]) - ax_ * ax_[2])
                f.add(Ellipsoid(c + ax_ * 0.6 + top * (ra + (rb - ra) * t) * 0.75, (1.9, 1.6, 0.6), np.stack([np.cross(top, ax_), ax_, top], 1)), k=0.3)  # its plate
    for fixed, dact in PINCERS:  # serrated cutting edges, sharp saw teeth along each finger
        for pts, other in ((fixed, dact), (dact, fixed)):
            for i, q in enumerate(pts[:-1]):
                tgt = min(other, key=lambda o: np.linalg.norm(o - q))
                dv = _n(tgt - q)
                f.add(Cone(q + dv * 0.5, q + dv * (1.35 - 0.06 * i) + _n(pts[i + 1] - q) * 0.25, rf(0.42), _tip(0.12)), k=0.05)
    for sx, fet, hock, tf in LEG:  # shaggy goat fur at the fetlocks and hocks
        for j in range(9):
            a = 2 * math.pi * j / 9
            dv = np.array([math.cos(a), math.sin(a), 0.0])
            f.add(Cone(fet + dv * 0.9 + np.array([0, 0, 0.6]), fet + dv * 1.5 + np.array([0, 0, -0.9]), rf(0.4), _tip(0.15)), k=0.15)
        for j in range(4):
            q = hock - tf * 1.0 + np.array([0, 0, -0.6 * j])
            f.add(Cone(q, q - tf * 1.2 + np.array([0, 0, -0.8]), rf(0.45), _tip(0.15)), k=0.15)
    Rc = J["Rc"]
    for j in range(8):
        q = J["chest"] + Rc @ (np.array([0, 0.8, 2.8 - 0.9 * j]) * s)
        tp = f.surface_point(q, _n(Rc @ np.array([0, 1.0, 0.25])), t_max=8.0)
        if tp is not None:
            d = _n(Rc @ np.array([0, 1.0, 0.8]))
            f.add(Cone(tp - d * 0.3, tp + d * (2.0 - 0.15 * j), rf(0.7), _tip(0.2)), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- broken Abyssal stone, bones, a skull
    gops2 = []
    for c, r in (((-17.0, -11.0), 2.4), ((16.5, -12.5), 2.0), ((-19.0, 4.0), 2.0), ((17.5, 9.0), 2.3), ((-6.0, 19.0), 2.0)):
        for kk in range(3):  # jagged Abyssal stone: clusters of leaning shards
            off = np.array([rng.uniform(-1.6, 1.6), rng.uniform(-1.6, 1.6), 0.0]) if kk else np.zeros(3)
            sz = r * (1.0 - 0.28 * kk)
            gops2.append(("add", _shard(np.array([c[0], c[1], Z(-0.3)]) + off, sz * 0.7, rng, lean=(rng.uniform(-18, 18), rng.uniform(-18, 18))), 0.15))
    # a ritual circle on the floor: two raised rings, runes between them, and a five-pointed star within
    for rr in (15.2, 16.8):
        gops2.append(("add", Torus(np.array([0, 0, Z(0.05)]), (0, 0, 1.0), rr, config.fdm_pick(0.35, 0.5)), 0.1))
    for j in range(20):
        a = 2 * math.pi * (j + 0.5) / 20
        q = np.array([16.0 * math.cos(a), 16.0 * math.sin(a), Z(0.1)])
        tg, rd = np.array([-math.sin(a), math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
        g = j % 4
        strokes = [(-rd * 0.5, rd * 0.5), (-rd * 0.5 - tg * 0.35, rd * 0.5 + tg * 0.35) if g == 0 else (rd * 0.1 - tg * 0.4, rd * 0.4 + tg * 0.3),
                   (rd * 0.2 + tg * 0.45, -rd * 0.4 + tg * 0.1) if g in (1, 3) else (-rd * 0.3 - tg * 0.4, -rd * 0.3 + tg * 0.4)]
        for a0, a1 in strokes:
            gops2.append(("add", Cone(q + a0, q + a1, config.fdm_pick(0.3, 0.5)), 0.05))
    star = [np.array([15.2 * math.cos(math.radians(-90 + 144 * j)), 15.2 * math.sin(math.radians(-90 + 144 * j)), Z(0.05)]) for j in range(6)]
    for q0, q1 in zip(star, star[1:]):
        gops2.append(("add", Cone(q0, q1, config.fdm_pick(0.3, 0.5)), 0.05))
    gops2 += bone_ops((-5.0, -11.0, Z(0.6)), (-1.0, -13.5, Z(0.6)), r=0.7, knob=1.2)
    gops2 += skull_ops((6.5, -12.0, Z(1.8)), yaw=-30, pitch=-10, scale=1.0)
    ground = field_from_ops(gops2, config.vox(0.12), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (horns and pincers excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/glabrezu.py",
#  "items": [
#   {"id": "detail:glabrezu", "name": "Glabrezu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/glabrezu.jpg", "hp": 157, "armor_class": 17, "challenge": 9.0, "stat_block": "Glabrezu (SRD 5.1)", "engraved": "HP 157",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning"],
#     "environment": ["abyss"],
#     "features": ["canine head", "digitigrade legs", "fangs", "four arms", "hide plates", "horns", "serrated pincers", "spines"],
#     "immunity": ["poison"],
#     "pose": ["pincers raised, small hands casting"],
#     "race": ["glabrezu"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["claws", "pincers", "spells"]}}
#  ]}
# ///
