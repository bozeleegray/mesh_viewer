"""Weretiger, Medium, 25 mm base: a lycanthrope in its hybrid form, a powerful tiger-headed hunter
crouched to spring in a jungle ruin, both clawed hands spread low, the tail lashing, the jaws snarling,
the tatters of its human clothes still hanging from the waist.

Body on the human kit (`human.solve_pose`, `torso_ops` minus its round deltoids, `arm_ops`, `leg_ops`): a high
trapezius hump, deltoids drawn down the arms, lats tapering to a lean waist, heavy cat forearms; digitigrade feet with a
raised hock, a long instep and padded clawed toes; a long striped tail. Head: the Lion's snarling cat head
(`lion.head_ops`) scaled up, with swept cheek-ruff tufts, eyes opened into a glare under a furrowed brow and whiskers
lying along the cheeks. Hands: knuckled, clawed (`ghoul._hand`). Fur: `bodyfur` lock fur, longer on the ruff, chest
and forearms. Stripes (resin): a soft-edged displacement band along skeleton polylines (`_stripes`), not cut
primitives. Breeches: an offset of the bare body over the hips and thighs, with a rolled waistband, creases, a tail
hole and a hem torn into tatters; a knotted, frayed sash.

Base (earth): a jungle ruin with a chipped carved block, a fluted column drum, ferns with leaflets and a broken bow.

Engraved HP 120 (SRD 5.1 Weretiger).

Conventions: millimetres, Z up, the weretiger faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.bodyfur import LockFur, limb_regions
from detailed.canine import FlatCone, FurRegion, _n, fur_pass
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.lion import head_ops as cat_head_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Weretiger", "diam": 25.0, "size": "M", "height": 25.0, "color": (196, 132, 64)}
TAGS = {"category": "monster", "race": "weretiger", "creature_type": "humanoid", "role": "hunter",
        "weapons": ["claws", "bite"], "gear": ["torn sash", "breeches", "broken bow"], "armor": "none",
        "features": ["tiger head", "stripes", "tail", "claws", "fangs", "lycanthrope"], "pose": "crouched to spring"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _ss(x):
    x = np.clip(x, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


def _chain(P, pts):
    """Distance from points P (N, 3) to the polyline pts, the arc length of the nearest point, the unit
    radial vector from the polyline to the point, and the polyline's total length."""
    best = np.full(len(P), np.inf)
    L = np.zeros(len(P))
    rad = np.zeros_like(P)
    L0 = 0.0
    for a, b in zip(pts[:-1], pts[1:]):
        a, b = np.asarray(a, float), np.asarray(b, float)
        ba = b - a
        ln = float(np.linalg.norm(ba))
        t = np.clip(((P - a) @ ba) / (ln * ln), 0.0, 1.0)
        v = P - (a + t[:, None] * ba)
        d = np.linalg.norm(v, axis=1)
        m = d < best
        best[m], L[m], rad[m] = d[m], L0 + t[m] * ln, v[m]
        L0 += ln
    rad /= np.maximum(np.linalg.norm(rad, axis=1), 1e-9)[:, None]
    return best, L, rad, L0


def _stripes(f, chains, head, seed, depth):
    """Tiger stripes as a soft-edged displacement of the surface band (no cut primitives, so no spiky
    artifacts). chains: [(polyline, period, front, side, fade, L0, L1, chevron)]: each stripe runs round
    its limb or the body at a phase along the polyline, bowed by `chevron` towards `side`, warped by noise,
    and narrowing to nothing on the `front` (pale) side; L0..L1 is the striped stretch of the polyline.
    head: (centre, R, scale) of the cat head, whose brow and cheeks get their own markings."""
    idx = np.nonzero(np.abs(f.d) < 0.5)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    warp, brk = Noise3(0.9, seed + 7), Noise3(1.6, seed + 9)
    nw = warp(P[:, 0], P[:, 1], P[:, 2])
    nb = brk(P[:, 0], P[:, 1], P[:, 2])
    ds, vals = [], []
    for pts, period, front, side, fade, L0, L1, chev in chains:
        d, L, r, Lt = _chain(P, pts)
        ph = 2 * math.pi * L / period + 1.5 * nw + chev * np.abs(r @ np.asarray(side, float))
        thr = 0.38 + fade * _ss((r @ np.asarray(front, float) + 0.2) / 0.8) + 0.35 * nb
        on = _ss((L - L0) / 0.6) * _ss((min(L1, Lt) - L) / 0.6)
        vals.append(_ss((np.sin(ph) - thr) / 0.45) * on)
        ds.append(d)
    ds = np.stack(ds)
    w = np.exp(-(ds - ds.min(0)) / 0.35)
    st = (w * np.stack(vals)).sum(0) / w.sum(0)
    hc, Rh, sh = head
    q = ((P - hc) @ Rh) / sh  # head-local coordinates, -Y forward
    st *= _ss((np.linalg.norm(q, axis=1) - 2.05) / 0.35)  # no body stripes on the head
    brow = _ss((q[:, 2] - 0.45) / 0.3) * _ss((q[:, 1] + 1.15) / 0.3) * _ss((0.7 - q[:, 1]) / 0.4)
    ph_b = 4.6 * q[:, 0] * (1.0 + 0.3 * (q[:, 1] + 1.0)) + 0.5 * nw
    cheek = _ss((np.abs(q[:, 0]) - 1.0) / 0.25) * _ss((q[:, 1] + 0.9) / 0.3) * _ss((0.45 - q[:, 2]) / 0.3)
    ph_c = 7.5 * (0.75 * q[:, 2] - 0.65 * q[:, 1]) + 0.8 * nw
    near = _ss((2.3 - np.linalg.norm(q, axis=1)) / 0.3)
    st = st + near * (brow * _ss((np.abs(np.sin(ph_b)) - 0.62) / 0.3) + cheek * _ss((np.sin(ph_c) - 0.35) / 0.45))
    f.d[idx] = (f.d[idx] + depth * np.minimum(st, 1.0)).astype(np.float32)


def _ragged_cuff(a, b, ra, rb, notches):
    """A cloth cuff (round cone a -> b) whose hem at b is torn into tatters: the notch prims are cut
    from the cloth only, so the leg shows through the tears."""
    cone = Cone(a, b, ra, rb)

    def fn(X, Y, Z):
        d = cone(X, Y, Z)
        for n_ in notches:
            d = np.maximum(d, -n_(X, Y, Z))
        return d
    lo, hi = cone.bbox()
    return Func(fn, lo, hi)


def build(seed=1202):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.085, 0.092))  # coarser on FDM: its 1 mm floor hides nothing finer
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 2.0, Z(10.0)), "pelvis_rot": (22, 0, 4), "chest_rot": (24, 0, 6),
            "head_rot": (-36, 0, -6), "span_mul": 1.05, "head_scale": 1.0, "leg_mul": 0.95,
            "ankle": {-1: (-3.0, 4.6, Z(3.3)), 1: (2.8, -0.5, Z(3.1))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.5, -1.0, 0.0), 1: (0.5, -1.0, 0.0)},
            "hand": {-1: (-6.0, -6.0, Z(5.0)), 1: (5.6, -7.0, Z(6.5))},
            "elbow_pole": {-1: (-1.0, 0.4, 0.2), 1: (1.0, 0.4, 0.2)}}
    J = solve_pose(pose)
    s = J["s"]
    Rp, Rc = J["Rp"], J["Rc"]
    ops = [o for o in torso_ops(J, belly=-0.9, chest_mul=1.18) if not isinstance(o[1], Sphere)]  # minus the round deltoids
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    # ---- a tiger's shoulders: a high trapezius hump into the neck, heavy deltoids, lats tapering to the waist
    ops.append(("add", Ellipsoid(Pc((0, 0.75, 2.55)), np.array([2.7, 1.45, 1.05]) * s, Rc), 0.8))
    for sx in (-1, 1):
        sh_p = J[("sh", sx)]
        ops.append(("add", Ellipsoid(sh_p + (J[("elbow", sx)] - sh_p) * 0.12, np.array([1.3, 1.3, 1.75]) * s,
                                     _basis_z(J[("elbow", sx)] - sh_p)), 0.8))  # deltoid down the arm
        ops.append(("add", Ellipsoid(Pc((sx * 2.35, 0.95, 0.1)), np.array([1.1, 1.25, 2.3]) * s,
                                     Rc @ rot_matrix(0, -sx * 14, 0)), 0.8))  # latissimus
        ops.append(("add", Ellipsoid(Pc((sx * 2.1, -1.0, -0.6)), np.array([0.8, 0.7, 1.4]) * s,
                                     Rc @ rot_matrix(0, sx * 18, 0)), 0.6))  # serratus
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12)
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        ops.append(("add", Ellipsoid(el + (wr - el) * 0.32 + _n(np.cross(ax, (0, 0, 1))) * sx * 0.15,
                                     np.array([1.0, 0.95, 1.55]) * s, _basis_z(ax)), 0.4))  # heavy cat forearm
        ops += leg_ops(J, sx, trouser=1.1)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = _n(np.cross(tf, (0, 0, 1)))
        ball = np.array([an[0], an[1], Z(0.75)]) + tf * 1.75
        # digitigrade foot: the heel raised high as a hock, a long sloping instep, the weight on padded toes
        ops += [("add", Ellipsoid(an - tf * 0.45 + np.array([0, 0, 0.1]), np.array([0.55, 0.6, 0.75]) * s), 0.3),  # hock point
                ("add", Cone(an, ball, 0.82, 0.82), 0.3), ("add", Ellipsoid(ball, (1.15, 1.05, 0.68)), 0.3)]
        for a in (-1.5, -0.5, 0.5, 1.5):
            d = _n(tf + sd * a * 0.3)
            t0 = ball + d * 0.8 + sd * a * 0.25
            t0[2] = Z(0.45)
            ops += [("add", Ellipsoid(t0, (0.45, 0.5, 0.4)), 0.15),
                    ("add", Cone(t0 + d * 0.3, t0 + d * 0.75 + np.array([0, 0, -0.35]), 0.26, rf(0.25)), 0.04)]
    # ---- the striped tail, lashing up behind
    tc = [Pp((0, 1.6, -0.6)), Pp((0, 5.0, -1.5)), np.array([-6.0, 9.5, Z(6.0)]), np.array([-7.6, 6.0, Z(10.0)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 26)]
    for i in range(25):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], 0.8 - 0.32 * i / 25, 0.8 - 0.32 * (i + 1) / 25), 0.2 if i else 0.5))
    # ---- the cat head with a swept cheek ruff
    Rh = J["Rh"]
    sh_ = 1.7
    hc = J["head"] + Rh @ np.array([0, -0.3, -0.6])
    hb, hd, he, info = cat_head_ops(hc, Rh, s=sh_, jaw_open=32.0)
    ops += hb
    P = lambda q: hc + Rh @ (np.asarray(q, float) * sh_)  # noqa: E731
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 0.95, 0.05, -0.45)), np.array([0.6, 0.75, 0.75]) * sh_, Rh), 0.5))
        for j, dz in enumerate((0.2, -0.15, -0.5)):  # ruff tufts swept back and out from the cheeks
            a0 = P((sx * 1.05, 0.0, -0.4 + dz))
            a1 = P((sx * (1.62 - 0.05 * j), 0.85 + 0.1 * j, -0.62 + dz * 1.25))
            ops.append(("add", Cone(a0, a1, 0.42 * sh_, rf(0.32)), 0.35))
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, 0.0, -1.0]), s=1.25, spread=26.0, curl=40.0, talon=0.75)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(22.0)), h)
    f.apply_ops(ops)
    d0 = f.d.copy()  # the bare body, for the breeches fitted over it
    # ---- fur: longer locks on the cheek ruff, chest and forearms, short directional fur elsewhere
    neck, pel, ch = J["neck"], J["pelvis"], J["chest"]
    regs = []
    for sx in (-1, 1):
        regs.append(LockFur([(P((sx * 0.9, -0.1, -0.4)), P((sx * 1.5, 0.8, -0.75)), 1.0)],
                            Rh @ _n(np.array([sx * 0.45, 1.0, -0.45])), 0.3, 0.5, 0.08, seed + 10 + sx))
    regs.append(LockFur([(Pc((0, -1.7, 1.8)), Pc((0, -2.0, -1.1)), 1.7)], Rc @ _n(np.array([0, -0.2, -1.0])),
                        0.34, 0.6, 0.075, seed + 20))
    regs.append(LockFur([(neck, pel, 3.0)], _n(pel - neck + Rc @ np.array([0, 0.6, 0])), 0.28, 0.4, 0.035, seed + 21))
    segs_long, segs_short = [], []
    for sx in (-1, 1):
        segs_long.append((J[("elbow", sx)], J[("wrist", sx)], 1.15))
        segs_short += [(J[("sh", sx)], J[("elbow", sx)], 1.3), (J[("hip", sx)], J[("knee", sx)], 1.8),
                       (J[("knee", sx)], J[("ankle", sx)], 1.2)]
    regs += limb_regions(segs_long, seed + 30, 0.3, 0.55, 0.055)
    regs += limb_regions(segs_short, seed + 40, 0.27, 0.38, 0.035)
    regs += [LockFur([(tpts[i], tpts[i + 5], 0.9)], _n(tpts[i + 5] - tpts[i]), 0.26, 0.35, 0.03, seed + 50 + i)
             for i in range(0, 20, 5)]
    short = FurRegion([], (0, 0, -1), 0.25, 3.0, config.fdm_pick(0.025, 0.02), seed + 60)
    quiet = [(P((0, -1.9, -0.35)), P((0, -2.45, -0.2)), 0.75 * sh_)]  # muzzle and nose stay smooth
    fur_pass(f, regs, short, quiet=quiet)
    # ---- tiger stripes: soft bands round the body, limbs and tail, fading out on the pale belly and inner limbs
    if not config.FDM:
        chains = [([Pp((0, 0, -0.6)), pel, ch, neck], 1.35, Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0]),
                   0.75, 0.3, 8.6, 2.4)]
        for sx in (-1, 1):
            out = Rc @ np.array([-sx * 1.0, 0, 0])
            chains.append(([J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]], 1.2, out, np.array([0, 0, 1.0]), 0.55, 0.9, 8.5, 1.2))
            chains.append(([J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]], 1.3, out, Rp @ np.array([0, 1.0, 0]), 0.55, 0.0, 12.4, 1.6))
        chains.append((tpts, 1.15, np.array([0, 0, -1.0]), np.array([1.0, 0, 0]), 0.25, 1.2, 40.0, 0.6))
        _stripes(f, chains, (hc, Rh, sh_), seed, 0.075)
    for op, p, k in list(hd) + hops.ops:
        f.apply(p, op, k)
    for sx in (-1, 1):  # solid rounded ears (the Lion's thin ear shells do not survive the scale-up)
        e0 = P((sx * 0.75, 0.25, 0.85))
        Re = Rh @ rot_matrix(0, sx * 25, 0)
        f.add(Ellipsoid(e0 + Re @ np.array([0, 0, 0.55]) * sh_, np.array([0.55, config.fdm_pick(0.3, 0.42), 0.7]) * sh_, Re), k=0.25)  # rounded ear flap
        if not config.FDM:  # its hollow (on FDM the flap would be left under the 1 mm floor)
            f.sub(Ellipsoid(e0 + Re @ np.array([0, -0.25, 0.6]) * sh_, np.array([0.32, 0.12, 0.45]) * sh_, Re), k=0.06)  # its hollow
    # ---- the face: eyes opened into a glare under a furrowed brow, the snarl, whiskers along the cheeks
    for sx, ec in zip((-1, 1), info["eyes"]):
        sl = Rh @ rot_matrix(0, -sx * 22, 0)
        ql = (Rh.T @ (ec - hc)) / sh_
        f.sub(Ellipsoid(P((ql[0], ql[1] - 0.22, ql[2] + 0.02)), np.array([0.38, 0.2, 0.2]) * sh_, sl), k=0.05)  # open the lids
        f.add(Sphere(ec + Rh @ np.array([0, -0.04, 0]) * sh_, 0.3 * sh_), k=0.02)  # the eyeball
        f.add(Ellipsoid(P((ql[0] - sx * 0.05, ql[1] - 0.12, ql[2] + 0.33)), np.array([0.46, 0.2, 0.1]) * sh_, sl), k=0.06)  # glaring lid
        f.add(Ellipsoid(P((ql[0] - sx * 0.08, ql[1] - 0.05, ql[2] + 0.5)), np.array([0.42, 0.2, 0.1]) * sh_, sl), k=0.18)  # brow
        if not config.FDM:
            f.sub(Cone(P((ql[0], ql[1] - 0.33, ql[2] - 0.16)), P((ql[0], ql[1] - 0.33, ql[2] + 0.16)), 0.045 * sh_), k=0.02)  # slit pupil
    if not config.FDM:
        for sx in (-0.13, 0.13):  # frown furrows between the brows
            f.sub(Cone(P((sx, -1.42, 0.45)), P((sx * 1.6, -1.05, 0.85)), 0.05 * sh_), k=0.03)
        for sx in (-1, 1):  # whiskers: raised strands lying back along the cheek and over the ruff
            for dz, rise in ((0.08, 0.1), (-0.08, 0.0), (-0.24, -0.12)):
                o = P((sx * 0.35, -1.9, -0.45))
                pts = []
                for t in np.linspace(0.0, 1.0, 7):
                    q = P((sx * (0.75 + 0.95 * t), -2.15 + 1.25 * t, -0.42 + dz + rise * t))
                    sp = f.surface_point(o, q - o, t_max=6.0)
                    if sp is not None:
                        pts.append(sp)
                for a, b in zip(pts[:-1], pts[1:]):
                    f.add(Cone(a, b, 0.09, 0.08), k=0.02)
    # ---- breeches fitted over the hips and thighs (an offset of the bare body), torn into a ragged hem
    idx = np.nonzero(np.abs(d0) < 0.9)
    Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    ql = ((Pq - pel) @ Rp) / s
    e = ql[:, 2] - (1.15 - 0.2 * ql[:, 1])  # > 0 above the waistline
    band_w = _ss((e + 0.4) / 0.1) * _ss(-e / 0.05)  # rolled waistband just under the line
    ncl = Noise3(0.9, seed + 70)
    crease = ncl(Pq[:, 0], Pq[:, 1], Pq[:, 2])
    nh = Noise3(1.2, seed + 71)(Pq[:, 0], Pq[:, 1], Pq[:, 2])
    legs = []
    for sx in (-1, 1):
        hp, kn = J[("hip", sx)], J[("knee", sx)]
        ax = kn - hp
        Lx = float(np.linalg.norm(ax))
        axn = ax / Lx
        u = _n(np.cross(axn, (0, 0, 1)))
        v = np.cross(axn, u)
        legs.append((hp, axn, u, v))
        t = ((Pq - hp) @ axn) / Lx
        rv = (Pq - hp) - np.outer(t * Lx, axn)
        dist = np.linalg.norm(rv, axis=1)
        ang = np.arctan2(rv @ v, rv @ u)
        x = 9.0 * ang / (2 * math.pi) + 0.35 * nh + (0.3 if sx > 0 else 0.0)
        teeth = np.abs(x - np.floor(x) - 0.5) * 2.0  # 0 at the tips of the tatters, 1 in the tears
        t_hem = 0.56 + 0.05 * np.sin(ang * 2.0 + sx) - 0.16 * teeth
        on_leg = (dist < 2.6) & (t > 0.05)
        e = np.where(on_leg, np.maximum(e, (t - t_hem) * Lx), e)
    dt, _, _, _ = _chain(Pq, tpts)
    e = np.maximum(e, 1.45 - dt)  # the tail comes out through a hole in the seat
    for sx in (-1, 1):  # no cloth on the arms, shins or feet where they pass below the waistline
        da, _, _, _ = _chain(Pq, [J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]])
        an = J[("ankle", sx)]
        dl, _, _, _ = _chain(Pq, [J[("knee", sx)], an, np.array([an[0], an[1], Z(0.75)]) + J[("toe", sx)] * 1.75])
        e = np.maximum(e, np.maximum(1.7 - da, 2.0 - dl))
    off = config.fdm_pick(0.2, 0.25) + 0.08 * band_w
    if not config.FDM:
        off = off + 0.1 * (0.3 - np.abs(crease))  # crumpled creases
    cloth = d0[idx] - off + np.clip(e / 0.25, 0.0, 1.0)  # a bevelled cloth edge
    f.d[idx] = np.minimum(f.d[idx], cloth).astype(np.float32)
    for sx, (hp, axn, u, v) in zip((-1, 1), legs):
        hm = hp + axn * float(np.linalg.norm(J[("knee", sx)] - hp)) * 0.5
        ax = axn
        for j in range(0 if config.FDM else 2):  # torn strips hanging below the hem, flat against the thigh (resin)
            a = 2 * math.pi * (0.1 + 0.45 * j + 0.2 * (sx > 0))
            rd = u * math.cos(a) + v * math.sin(a)
            p0 = f.surface_point(hm - ax * 0.4, rd, t_max=4.0)
            p1 = f.surface_point(hm + ax * (1.1 + 0.4 * j), rd, t_max=4.0)
            if p0 is not None and p1 is not None:
                tang = np.cross(ax, rd)
                f.add(FlatCone(p0 + rd * 0.05, p1 + rd * 0.08, 0.42, 0.14, config.fdm_pick(0.6, 1.0), side=tang, rr=0.2), k=0.08)
    q = Pp((1.6, -2.1, 1.0))
    f.add(Ellipsoid(q + np.array([0, -0.1, 0.25]), (0.55, 0.4, 0.45)), k=0.15)  # sash knot
    f.apply_ops(bezier_tube_ops(q, q + np.array([0.4, -0.6, -1.8]), q + np.array([0.2, -0.2, -3.6]), rf(0.5), rf(0.4), n=6, k=0.15))  # sash end
    q2 = q + np.array([0.2, -0.2, -3.6])
    for dx in (-0.25, 0.25):  # frayed into two points
        f.add(Cone(q2, q2 + np.array([dx, -0.15, -0.5]), rf(0.36), rf(0.3)), k=0.06)
    Zg = f.grid()[2]
    X, Y = f.grid()[:2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- jungle ruin: a fallen carved block, a fluted column drum, ferns with leaflets, a broken bow
    bc = np.array([-7.6, -5.4, Z(1.0)])
    Rb = rot_matrix(0, 6, 30)
    gops = [("add", Box(bc, np.array([2.2, 1.4, 1.1]), 0.2, Rb), 0.0)]
    for j in range(3):
        gops.append(("sub", Box(bc + Rb @ np.array([-1.4 + 1.4 * j, -1.42, 0.2]), np.array([0.45, 0.1, 0.45]), 0.0, Rb), 0.03))  # carved glyphs
        gops.append(("sub", Sphere(bc + Rb @ np.array([-1.4 + 1.4 * j, -1.5, 0.2]), 0.22), 0.03))  # glyph eye
    for c_, r_ in (((2.2, -1.4, 1.1), 0.5), ((-2.2, 1.4, 1.1), 0.45), ((2.2, 1.4, -0.2), 0.4)):  # chipped corners
        gops.append(("sub", Sphere(bc + Rb @ np.array(c_), r_), 0.1))
    gops.append(("sub", Cone(bc + Rb @ np.array([0.6, -1.5, 1.15]), bc + Rb @ np.array([0.2, 0.4, 1.15]), 0.08), 0.03))  # crack
    dc = np.array([8.4, -1.4, Z(0.0)])
    gops.append(("add", Func(lambda X, Y, Z: np.maximum(np.sqrt((X - dc[0]) ** 2 + (Y - dc[1]) ** 2) - 1.25, np.abs(Z - dc[2] - 0.7) - 0.7),
                              dc - 1.4, dc + 1.6), 0.0))  # column drum
    for j in range(10):
        a = 2 * math.pi * j / 10
        e = np.array([math.cos(a), math.sin(a), 0.0]) * 1.32
        gops.append(("sub", Cone(dc + e + np.array([0, 0, 0.15]), dc + e + np.array([0, 0, 1.6]), 0.2), 0.04))  # flutes
    gops.append(("sub", Sphere(dc + np.array([0.7, 0.5, 1.6]), 0.7), 0.15))  # broken top edge
    for c in ((7.6, 4.6), (6.6, -6.8), (-6.0, 7.8)):
        for j in range(6):
            a = 2 * math.pi * j / 6 + rng.uniform(-0.2, 0.2)
            d = np.array([math.cos(a), math.sin(a), 0.0])
            b0 = np.array([c[0], c[1], Z(0.1)])
            p1, p2 = b0 + d * 1.4 + np.array([0, 0, 2.0]), b0 + d * 3.1 + np.array([0, 0, 0.5])
            gops += bezier_tube_ops(b0, p1, p2, rf(0.33), rf(0.27), n=6, k=0.06)  # fern frond
            sdv = _n(np.cross(d, (0, 0, 1)))
            for t in (() if config.FDM else (0.34, 0.52, 0.69, 0.85)):  # paired leaflets along the frond, smaller towards the tip
                pt = (1 - t) ** 2 * b0 + 2 * (1 - t) * t * p1 + t * t * p2
                tg = _n(2 * (1 - t) * (p1 - b0) + 2 * t * (p2 - p1))
                ln = 0.62 * (1.2 - t)
                for sgn in (-1, 1):
                    dirl = _n(sdv * sgn + tg * 0.6 + np.array([0, 0, -0.25]))
                    gops.append(("add", Ellipsoid(pt + dirl * ln * 0.95, (ln, rf(0.34), rf(0.34)),
                                                  _basis_x(dirl)), 0.08))
    bw = np.array([3.4, -8.6, Z(0.35)])
    gops += bezier_tube_ops(bw, bw + np.array([1.8, 0.6, 0.0]), bw + np.array([3.6, 0.0, 0.0]), rf(0.36), rf(0.3), n=6, k=0.04)  # broken bow
    gops += bezier_tube_ops(bw + np.array([-0.6, -0.4, 0.0]), bw + np.array([-1.8, -1.2, 0.0]), bw + np.array([-3.0, -1.0, 0.0]), rf(0.36), rf(0.3), n=6, k=0.04)
    for e_ in (bw + np.array([-0.25, -0.18, 0.05]), bw + np.array([-0.35, -0.2, 0.05])):  # splintered ends
        gops.append(("add", Cone(e_, e_ + np.array([0.5, 0.1, 0.0]), rf(0.3), rf(0.3)), 0.03))
    ground = field_from_ops(gops, config.vox(0.095), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def _basis_z(ax):
    """Rotation whose local Z axis is ax."""
    z = _n(ax)
    x = _n(np.cross((0, 0, 1) if abs(z[2]) < 0.9 else (1, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def _basis_x(ax):
    """Rotation whose local X axis is ax (Z kept near world up)."""
    x = _n(ax)
    y = _n(np.cross((0, 0, 1), x))
    return np.stack([x, y, np.cross(x, y)], 1)


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/weretiger.py",
#  "items": [
#   {"id": "detail:weretiger", "name": "Weretiger", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/weretiger.jpg", "hp": 120, "armor_class": 12, "challenge": 4.0, "stat_block": "Weretiger (SRD 5.1)", "engraved": "HP 120",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland", "jungle"],
#     "features": ["claws", "fangs", "lycanthrope", "stripes", "tail", "tiger head"],
#     "gear": ["breeches", "broken bow", "torn sash"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["crouched to spring"],
#     "race": ["weretiger"],
#     "role": ["hunter"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
