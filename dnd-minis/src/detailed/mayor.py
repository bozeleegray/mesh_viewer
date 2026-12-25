"""Mayor (#46), Medium, 25 mm base: a pompous village mayor standing chest-out and leaning back, his left fist
planted on his hip and a sealed proclamation scroll raised in his right hand.

Head: a fleshy face with full cheeks, a double chin, raised brows, a big nose and a waxed moustache whose
tips curl up into spirals; short hair at the sides under a soft cap (a puffed crown, a rolled band, a
jewelled brooch) with a long plume sweeping back from it (quill and vane with barb grooves). Body: a
round belly under an embroidered waistcoat (scrollwork panels, a row of buttons, pocket flaps); a
knee-length coat open at the front, with a deep fur collar, fur facings down both front edges, fur at the
hem and fur cuffs on wide sleeves, all with directional fur clumps; a belt with a buckle low under the
belly and a purse hanging from it. Chain of office: alternating links laid over the collar and down the
chest to a large medallion (beaded rim, tower emblem). Hose and buckled shoes. Scroll: a rolled sheet
with the end edge showing, a ribbon and a hanging wax seal. Flagstone base.

Realism pass: a naturalistic, aged head (open eyes under lids, crow's feet, nasolabial folds, ears,
short hair under the cap) keeps the fleshy cheeks, double chin and curled moustache, with a bulbous
nose tip, two forehead lines under the raised brows and a crease between the jowls and the cheeks.
Hose over modelled legs (kneecaps, calves, slim ankles) with garters tied below the knee in a bow;
the coat has flapped hip pockets with three buttons each, a seam up the back, two waist buttons over
a centre-back vent and two buttons on each cuff. Base: an inkwell with a quill standing in it and two
coins. FDM keeps the earlier head and an unvented coat, and drops the cuff buttons, the back seam and
the face's extra cuts, which fall below 1 mm.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import Torus, cloth_noise, fur_region_pass
from detailed.goblin_boss import Disc
from detailed.bandit_kit import head_ops as natural_head_ops, leg_ops as natural_leg_ops
from detailed.human import (Skirt, add_strap, arm_ops, boot_ops, fist_ops, head_ops, sleeve_folds, solve_pose, surface_ring,
                            torso_ops)

META = {"name": "Mayor", "diam": 25.0, "size": "M", "height": 31.0, "color": (140, 120, 110)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "mayor",
        "weapons": [], "gear": ["scroll", "purse", "chain of office", "belt", "inkwell", "quill"], "armor": "none",
        "features": ["cap", "short hair", "moustache", "coat", "fur", "plump", "garters", "wrinkles"], "pose": "standing"}
INFO = {}
CROWN = 31.1


def pose(H):
    s = 1.12
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.6, 0.0), "pelvis_rot": (-6, 0, 6), "chest_rot": (-10, 0, -4),
         "head_rot": (-10, 0, -8),
         "ankle": {1: (2.1, 0.6, za), -1: (-1.9, -1.4, za)},
         "toe": {1: (0.5, -0.9, 0), -1: (-0.45, -0.95, 0)},
         "knee_pole": {1: (0.3, -1.0, 0.0), -1: (-0.3, -1.0, 0.0)},
         "hand": {1: (5.0, 0.4, H + 15.6), -1: (-4.6, -5.0, H + 21.0)},
         "elbow_pole": {1: (1.0, 0.6, 0.0), -1: (-1.0, 0.2, -0.8)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def face_ops(J, P):
    """Fleshy face, double chin, raised brows, moustache with curled tips. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Sphere(P((0, -2.58, -0.8)) if not config.FDM else P((0, -2.62, -0.8)), config.fdm_pick(0.38, 0.48) * s), 0.2),  # bulbous nose tip
           ("add", E((0, -1.2, -2.35), (1.35, 1.2, 0.75)), 0.55),  # double chin
           ("add", E((0, -0.3, -2.4), (1.6, 1.4, 0.9)), 0.6)]  # jowls into the neck
    for sx in (-1, 1):
        ops.append(("add", Sphere(P((sx * 1.05, -1.7, -0.95)), 0.55 * s), 0.45))  # full cheeks
        if not config.FDM:
            ops.append(("sub", Cone(P((sx * 1.05, -1.85, -1.55)), P((sx * 1.35, -1.35, -2.1)), 0.06 * s), 0.04))  # jowl crease
        ops.append(("add", Cone(P((sx * 0.25, -2.12, 0.6)), P((sx * 1.15, -1.85, 0.78)), config.fdm_pick(rf(0.16 * s), 0.6), config.fdm_pick(rf(0.12 * s), 0.6)), config.fdm_pick(0.08, 0.2)))  # raised brows
        # moustache: a thick sweep from under the nose, out and up into a spiral curl
        pts = [P((sx * 0.05, -2.65, -1.2)), P((sx * 0.55, -2.55, -1.35)), P((sx * 1.05, -2.3, -1.3)), P((sx * 1.45, -2.05, -1.0))]
        c0 = P((sx * 1.55, -2.0, -0.7))
        u = R @ np.array([sx * 1.0, 0, 0])
        w = R @ np.array([0, 0, 1.0])
        for a in np.linspace(-0.5 * math.pi, 1.2 * math.pi, 9):
            r = 0.32 * s * (1 - 0.35 * (a + 0.5 * math.pi) / (1.7 * math.pi))
            pts.append(c0 + (u * math.cos(a) + w * math.sin(a)) * r + R @ np.array([0, 0.08 * a, 0]) * s)
        rr = [0.3 * s, 0.32 * s, 0.26 * s, 0.2 * s] + [config.fdm_pick(rf(0.16 * s), 0.6)] * 9
        ops += [("add", Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.06) for i in range(len(pts) - 1)]
        ops.append(("add", E((sx * 1.85, -0.45, -0.25), (0.32, 0.6, 0.85)), 0.25))  # sideburns
        ops.append(("add", E((sx * 1.55, 1.0, -0.2), (0.55, 1.0, 0.75)), 0.35))  # hair above the ears
    pts = [P((x, -2.3 + 0.1 * x * x, -1.75 + 0.05 * x * x)) for x in np.linspace(-0.45, 0.45, 5)]
    if not config.FDM:  # FDM: the head's own mouth line is enough; a second cut leaves a thin lip
        ops += [("sub", Cone(a, b, 0.07 * s), 0.04) for a, b in zip(pts[:-1], pts[1:])]  # mouth under the moustache
    if not config.FDM:  # forehead lines under the raised brows (hidden by the cap above about z = 1.4)
        for z in (0.98, 1.16):
            pts = [P((x, -2.06 + 0.2 * x * x, z + 0.06 * math.cos(x * 2.2))) for x in np.linspace(-0.85, 0.85, 7)]
            ops += [("sub", Cone(a, b, 0.045 * s), 0.025) for a, b in zip(pts[:-1], pts[1:])]
    return ops


def cap_ops(J, P, seed):
    """Soft cap tilted to his right with a rolled band, a brooch and a long plume. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    up = _n(R @ np.array([-0.25, 0.08, 1.0]))
    c = P((0, 0.15, 1.15))
    M = _basis(up, R @ np.array([0, -1.0, 0]))
    ops = [("add", Ellipsoid(c + up * 0.8 * s - R @ np.array([0.5, 0, 0]) * s, np.array([2.75, 2.6, 1.35]) * s, M), 0.3),  # puffed crown
           ("add", Torus(c, up, 2.15 * s, 0.48 * s), 0.25)]  # rolled band
    # pleats round the puffed crown
    for k in range(10):
        a = 2 * math.pi * k / 10
        d = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        ops.append(("sub", Cone(c + up * 0.55 * s + d * 2.55 * s, c + up * 1.6 * s + d * 1.4 * s, 0.11 * s, 0.07 * s), 0.08))
    # brooch on the band at the left front
    bp = c + (R @ _n(np.array([0.75, -1.0, 0.1]))) * 2.55 * s
    ops.append(("add", Disc(bp, R @ _n(np.array([0.6, -1.0, 0.1])), 0.55 * s, config.fdm_pick(0.45, 0.7), rr=0.12), 0.06))
    ops.append(("add", Sphere(bp + R @ _n(np.array([0.6, -1.0, 0.1])) * 0.25, rf(0.3 * s)), 0.04))
    # plume: quill rising from the brooch, arching back and down, a vane on it
    q0 = bp + up * 0.2
    pts = []
    for t in np.linspace(0, 1, 10):
        pts.append(q0 + up * (5.0 * math.sin(t * 1.9)) + R @ np.array([1.2 * t, 7.5 * t ** 1.2, 0.0]) - up * 2.2 * t ** 2.5)
    tv = config.fdm_pick(0.62, 1.25)
    for i in range(len(pts) - 1):
        t0, t1 = i / 9, (i + 1) / 9
        w0, w1 = 0.9 * math.sin(math.pi * min(0.15 + t0, 1.0)) + 0.2, 0.9 * math.sin(math.pi * min(0.15 + t1, 1.0)) + 0.2
        side = _n(np.cross(pts[i + 1] - pts[i], R @ np.array([1.0, 0, 0])))
        ops.append(("add", FlatCone(pts[i], pts[i + 1], w0 * s * 1.15, w1 * s * 1.15, tv, side=side, rr=0.25), 0.1))
        ops.append(("add", Cone(pts[i], pts[i + 1], rf(0.22 * s), rf(0.19 * s)), 0.05))  # quill
        if not config.FDM and 0 < i < 8:  # barb grooves angled back from the quill
            for sg in (-1, 1):
                d = _n(pts[i + 1] - pts[i])
                m = lerp(pts[i], pts[i + 1], 0.5)
                ops.append(("sub", Cone(m + side * sg * 0.25 * s, m + side * sg * w0 * 1.05 * s + d * 0.55 * s, 0.07 * s), 0.03))
    return ops


def chain(f, J, seed):
    """Chain of office over the shoulders and down the chest to a medallion."""
    s, Rc = J["s"], J["Rc"]
    rf = config.r_feature
    fwd = Rc @ np.array([0, -1.0, 0])
    up = Rc @ np.array([0, 0, 1.0])
    pts = []
    for a in np.linspace(-1.0, 1.0, 21):
        # a U over the collar: high at the shoulders, lowest at the middle of the chest
        x = 2.35 * math.sin(a * 1.35)
        z = 0.9 - 3.3 * math.cos(a * math.pi / 2) ** 1.4
        o = J["chest"] + Rc @ (np.array([x, 0.6, z]) * s)
        q = f.surface_point(o, _n(fwd + Rc @ np.array([x * 0.12, 0, 0.35 - 0.2 * abs(a)])), t_max=8.0)
        if q is not None:
            pts.append(q + grad(f, q) * 0.15)
    seq = []
    for a_, b_ in zip(pts[:-1], pts[1:]):
        d = float(np.linalg.norm(b_ - a_))
        for t in np.arange(0, d, 0.7):
            seq.append(a_ + (b_ - a_) * t / d)
    for i in range(len(seq) - 1):
        p0, p1 = seq[i], seq[i + 1]
        ax = _n(p1 - p0)
        nrm = _n(p0 - (J["chest"] + Rc @ np.array([0, 1.5, 0.0]) * s))
        nrm = _n(nrm - ax * (nrm @ ax))
        if i % 2 == 0:  # links alternately flat on the chest and on edge
            f.add(Torus(p0, nrm, 0.36, rf(0.15)), k=0.04)
        else:
            f.add(Torus(p0, np.cross(ax, nrm), 0.33, rf(0.15)), k=0.04)
    # medallion at the bottom of the U
    mid = pts[len(pts) // 2]
    nrm = grad(f, mid)
    mc = mid - up * 1.85 + nrm * 0.25
    q = f.surface_point(mc - nrm * 2.0, nrm, t_max=5.0)
    if q is not None:
        mc = q + nrm * 0.15
    t = config.fdm_pick(0.5, 1.15)  # FDM: at least 1 mm thick (0.8 mm measured as a thin plate)
    f.add(Disc(mc, nrm, 1.55, t, rr=0.18), k=0.08)
    f.add(Torus(mc + nrm * t * 0.5, nrm, 1.38, rf(0.16)), k=0.04)  # rim
    u = _n(np.cross(up, nrm))
    v = np.cross(nrm, u)
    if not config.FDM:
        for a in np.radians(np.arange(0, 360, 30)):
            f.add(Sphere(mc + nrm * t * 0.5 + (u * math.cos(a) + v * math.sin(a)) * 1.38, 0.15), k=0.03)  # beads
    # tower emblem: a keep with three merlons and a door
    e = mc + nrm * t * 0.5
    f.add(Box(e - v * 0.1, (0.4, 0.5, config.fdm_min(0.12, 0.45)), 0.05, np.stack([u, v, nrm], 1)), k=0.03)
    for x in (-0.3, 0.0, 0.3):
        f.add(Box(e + v * 0.5 + u * x, (0.1, 0.13, config.fdm_min(0.12, 0.45)), 0.03, np.stack([u, v, nrm], 1)), k=0.03)
    f.sub(Box(e - v * 0.42 + nrm * 0.12, (0.12, 0.2, 0.1), 0.05, np.stack([u, v, nrm], 1)), k=0.02)
    f.add(Torus(mid, np.cross(_n(pts[len(pts) // 2 + 1] - pts[len(pts) // 2 - 1]), nrm), 0.36, rf(0.14)), k=0.04)  # bail
    tube(f, [mid, mc + v * 1.5], rf(0.16), k=0.04)


def scroll(f, c, ax, up_hint, seed):
    """Rolled proclamation: the roll along ax, the end edge of the sheet, a ribbon and a hanging seal."""
    ax = _n(ax)
    u = _n(np.cross(ax, up_hint))
    v = np.cross(ax, u)
    rf = config.r_feature
    L, r = 5.0, 0.85
    a, b = c - ax * L / 2, c + ax * L / 2
    f.add(Cone(a, b, r), k=0.0)
    for e in (a, b):  # spiral end: the rolled layers as a groove
        sg = 1 if e is b else -1
        pts = [e + ax * sg * 0.02 + (u * math.cos(t) + v * math.sin(t)) * (0.12 + 0.07 * t) for t in np.linspace(0, 6.5, 14)]
        if not config.FDM:
            tube(f, pts, 0.05, k=0.02, op="sub")
    # the free edge of the sheet lying along the roll
    f.add(Box(c + u * (r * 0.75) + v * (r * 0.3), (0.35, config.fdm_min(0.14, 0.5), L / 2 - 0.05), 0.08, np.stack([v, u, ax], 1)), k=0.06)
    # ribbon tied round the middle, its ends hanging to the seal
    f.add(Torus(c + ax * 0.6, ax, r + 0.06, rf(0.14)), k=0.04)
    dn = np.array([0, 0, -1.0])
    out = _n(dn - ax * (dn @ ax))
    side = _n(np.cross(ax, out))
    t0 = c + ax * 0.6 + out * r
    tail = [t0, t0 + out * 0.2 + dn * 1.0 + side * 0.15, t0 + out * 0.25 + dn * 2.0 + side * 0.25]
    tube(f, tail, rf(0.2), k=0.05)
    f.add(Disc(tail[-1] + dn * 0.55, side, config.fdm_pick(0.62, 0.75), config.fdm_pick(0.4, 1.1), rr=0.15), k=0.08)  # wax seal
    if not config.FDM:
        f.add(Sphere(tail[-1] + dn * 0.55 + side * 0.22, 0.25), k=0.03)


def build(seed=46):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.115)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rc, Rp = J["hs"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    ops, det = [], []
    ops += torso_ops(J, belly=1.25, chest_mul=1.0)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    ops.append(("add", Ellipsoid(Pp((0, -1.5, 2.2)), np.array([3.0, 2.9, 2.6]) * s, Rp), 0.9))  # the belly
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.25)
        ops += natural_leg_ops(J, sx, trouser=1.0)
        b, d = boot_ops(J, sx, cuff=False, top=0.18, ground=g)
        ops += b
        det += d
    if config.FDM:  # FDM: the simpler head; the naturalistic one's lids, ears and folds fall below 1 mm
        hb, hd, P = head_ops(J, hair=None, jaw=1.08)
    else:
        hb, hd, P = natural_head_ops(J, hair="short", jaw=1.08, age=1.0)
    face = face_ops(J, P)
    cap = cap_ops(J, P, seed)
    zt = pel[2] + 1.9 * s
    coat = Skirt((pel[0], pel[1] + 0.1, 0), 3.3 * s, 2.7 * s, zt, J[("knee", 1)][2] - 1.0, config.fdm_pick(0.85, 1.5),
                 flare=0.2, open0=0.62, open1=0.8, folds=(0.22, 12), hem_amp=0.15, vent=config.fdm_pick(0.12, 0.0), yaw=0)
    # ---- hands: left fist on the hip, right hand raising the scroll
    lh = J[("hand", 1)]
    fb_l, fd_l = fist_ops(lh, (0, 0, 1.0), (0.6, 0.8, 0.0), s=s, rh=0.35)
    rh = J[("hand", -1)]
    s_ax = _n((-0.45, -0.55, 0.75))
    fb_r, fd_r = fist_ops(rh, s_ax, (-0.85, 0.3, 0.2), s=s, rh=0.62)
    props = base_props(H, seed)
    allops = ops + det + hb + hd + face + cap + [("add", coat, 0)] + fb_l + fb_r + props
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    cloth_noise(f, J, seed, amp=0.035, cell=1.3, keep_clear=[(J["head"], 3.0 * hs)])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    up_c = Rc @ np.array([0, 0, 1.0])
    # ---- waistcoat: buttons, scrollwork embroidery, pocket flaps
    for z in np.linspace(1.4, -4.6, 7):
        q = f.surface_point(J["chest"] + Rc @ (np.array([0, -0.2, z]) * s), fwd_c, t_max=8.0)
        if q is not None:
            nq = grad(f, q)
            f.add(Disc(q + nq * 0.08, nq, config.fdm_pick(0.32, 0.45), config.fdm_pick(0.32, 1.0), rr=0.1), k=config.fdm_pick(0.04, 0.12))
    if not config.FDM:
        for sx in (-1, 1):
            for z in np.linspace(1.0, -4.2, 5):
                # an S-curl of embroidery on each panel
                pts = []
                for t in np.linspace(0, 2 * math.pi, 10):
                    x = sx * (1.15 + 0.35 * math.sin(t))
                    zz = z + 0.45 * math.cos(t) * (1 if t < math.pi else -1) - 0.12 * t
                    q = f.surface_point(J["chest"] + Rc @ (np.array([x, -0.2, zz]) * s), fwd_c, t_max=8.0)
                    if q is not None:
                        pts.append(q - grad(f, q) * 0.04)
                if len(pts) > 3:
                    tube(f, pts, 0.11, k=0.04)
    for sx in (-1, 1):  # pocket flaps low on the belly
        q = f.surface_point(Pp((sx * 1.7, 0, 1.6)), Rp @ _n(np.array([sx * 0.35, -1.0, 0])), t_max=8.0)
        if q is not None:
            nq = grad(f, q)
            uu = _n(np.cross((0, 0, 1.0), nq))
            f.add(Box(q + nq * 0.05, (0.75, 0.3, config.fdm_min(0.18, 0.5)), 0.1, np.stack([uu, np.cross(nq, uu), nq], 1)), k=0.05)
    # ---- belt low under the belly, buckle, purse at the right hip
    wc = Pp((0, -0.2, 1.1))
    belt = surface_ring(f, wc, Rp @ _n(np.array([0, 0.25, 1.0])), Rp @ np.array([0, -1.0, 0]), 0.4, n=44, out=0.1)
    add_strap(f, belt, wc, 0.8 * s, config.fdm_min(0.38 * s, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.2, (0.7, 0.6, config.fdm_min(0.2, 0.5)), 0.12, Mb), k=0.06)
        if not config.FDM:
            f.sub(Box(front + nq * 0.42, (0.42, 0.33, 0.2), 0.06, Mb), k=0.04)
        side = max(belt, key=lambda q: q @ (Rp @ _n(np.array([-1.0, -0.6, 0]))))
        nq = grad(f, side)
        pc = side + nq * 0.75 - np.array([0, 0, 1.3])
        f.add(Ellipsoid(pc, (0.95, 0.75, 1.2), _basis((0, 0, 1), nq)), k=0.2)  # purse
        f.add(Torus(pc + np.array([0, 0, 0.75]), (0, 0, 1.0), 0.55, config.r_feature(0.15)), k=0.05)  # drawstring
        tube(f, [pc + np.array([0, 0, 0.8]), side + nq * 0.2], config.r_feature(0.2), k=0.05)
        f.add(Sphere(pc + np.array([0.3, 0, 0.75]) + nq * 0.5, config.r_feature(0.18)), k=0.03)
        if not config.FDM:
            for a in np.linspace(-1.2, 1.2, 5):  # gathered folds below the string
                d = _n(nq * math.cos(a) + np.cross((0, 0, 1.0), nq) * math.sin(a))
                f.sub(Cone(pc + np.array([0, 0, 0.6]) + d * 0.7, pc - np.array([0, 0, 0.4]) + d * 0.95, 0.07), k=0.03)
    # ---- coat
    f.apply(coat, "add", 0.25)
    for sx in (-1, 1):  # coat sleeves widening to the cuff
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(sh + up_c * 0.3, el, 1.55 * s, 1.15 * s), k=0.5)
        f.add(Cone(el, wr - _n(wr - el) * 0.3, 1.15 * s, 1.3 * s), k=0.3)
        sleeve_folds(f, el, sh, 1.2 * s, n=2, s=s, side=wr - el)
    # coat body above the skirt: a layer over the chest and back, open at the front
    f.add(Ellipsoid(J["chest"] + Rc @ (np.array([0, 1.0, 0.2]) * s), np.array([3.1, 1.6, 2.9]) * s, Rc), k=0.8)
    f.add(Ellipsoid(pel + Rp @ (np.array([0, 1.05, 2.4]) * s), np.array([3.2, 1.9, 3.2]) * s, Rp), k=0.9)  # coat back over the waist
    # fur: collar round the shoulders, facings down the front edges, hem, cuffs
    fur = []
    # shawl collar: lying round the base of the neck over the shoulders, its ends running down into the facings
    cc = J["neck"] - up_c * 0.95 * s + Rc @ np.array([0, 0.25, 0]) * s
    collar_pts = []
    for a in np.linspace(-2.45, 2.45, 19):
        ry = 2.0 if math.cos(a) < 0 else 2.2
        q = cc + Rc @ (np.array([2.55 * math.sin(a), -ry * math.cos(a), -0.9 * max(0.0, -math.cos(a)) ** 1.5]) * s)
        collar_pts.append(q)
    for a_, b_ in zip(collar_pts[:-1], collar_pts[1:]):
        f.add(Cone(a_, b_, 0.95 * s), k=0.45)
    for a_, b_ in zip(collar_pts[:-1], collar_pts[1:]):
        fur.append((a_, b_, 1.35 * s))
    for sx in (-1, 1):  # facings down the coat's front edges
        th = sx * (coat.o0 + 0.05)
        pts = []
        for z in np.linspace(zt + 2.0, J[("knee", 1)][2] - 0.6, 10):
            frac = np.clip((zt - z) / max(zt - coat.zb, 1e-6), 0, 1)
            th = sx * (coat.o0 + (coat.o1 - coat.o0) * frac)
            d = np.array([math.sin(th), -math.cos(th), 0.0])
            q = f.surface_point(np.array([pel[0], pel[1] + 0.1, z]), d, t_max=9.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            f.add(Cone(a_, b_, 0.58 * s), k=0.3)
        if len(pts) > 1:
            fur.append((pts[0], pts[-1], 1.3 * s))
    hem = []
    for a in np.radians(np.arange(-180, 181, 12)):
        if abs(a) < coat.o1 - 0.05:
            continue
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(np.array([pel[0], pel[1] + 0.1, coat.zb + 0.5]), d, t_max=9.0)
        if q is not None:
            hem.append(q)
    for q in hem:
        f.add(Sphere(q - np.array([0, 0, 0.1]), 0.6 * s), k=0.4)
    for a_, b_ in zip(hem[:-1], hem[1:]):
        if np.linalg.norm(b_ - a_) < 3.0:
            fur.append((a_, b_, 1.0 * s))
    # waist of the coat: blend the skirt's top edge into the body
    f.add(Ellipsoid(pel + Rp @ (np.array([0, 0.55, 2.0]) * s), np.array([3.45, 2.85, 1.5]) * s, Rp), k=0.7)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(wr - ax * 1.4, wr - ax * 0.2, 1.5 * s, 1.55 * s), k=0.3)
        if not config.FDM:
            f.sub(Cone(wr - ax * 0.25, wr + ax * 1.5, 0.95 * s, 1.0 * s), k=0.15)  # hollow cuff
        f.add(Cone(wr - ax * 0.8, wr + ax * 0.5, 0.6 * s), k=0.15)  # wrist
        fur.append((wr - ax * 1.4, wr - ax * 0.2, 1.75 * s))
    quiet = [(J["head"], J["head"], 2.6 * hs)]
    fur_region_pass(f, fur, -up_c, seed + 7, cell=0.36, stretch=2.6, amp=config.fdm_pick(0.17, 0.22), quiet=quiet)
    # ---- head and cap
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face:
        f.apply(q, op, k)
    for op, q, k in cap:
        f.apply(q, op, k)
    chain(f, J, seed)
    # ---- hands, scroll
    for op, q, k in fb_l + fd_l + fb_r + fd_r:
        f.apply(q, op, k)
    scroll(f, rh + s_ax * 0.1 + Rc @ np.array([0.15, -0.1, 0]), s_ax, (-1.0, -0.3, 0.0), seed)
    mayor_extras(f, J, coat, seed)
    for op, q, k in props:
        f.apply(q, op, k)
    # shoe buckles
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        tdir = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        q = f.surface_point(np.array([an[0], an[1], g + 0.9]) + tdir * 1.4, (0, 0, 1.0), t_max=4.0)
        if q is not None:
            M = np.stack([np.cross(tdir, (0, 0, 1.0)), tdir, np.array([0, 0, 1.0])], 1)
            f.add(Box(q, (0.6, 0.45, config.fdm_min(0.16, 0.5)), 0.08, M), k=0.04)
            f.sub(Box(q + np.array([0, 0, 0.18]), (0.36, 0.22, 0.15), 0.05, M), k=0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def _coat_point(f, J, coat, ang, z, t_max=9.0):
    """Surface point of the coat at angle `ang` (degrees, 0 = front, 90 = his left) and height z."""
    pel = J["pelvis"]
    a = math.radians(ang)
    d = np.array([math.sin(a), -math.cos(a), 0.0])
    return f.surface_point(np.array([pel[0], pel[1] + 0.1, z]), d, t_max=t_max), d


def _button(f, q, nq, r=0.27):
    r = config.fdm_pick(r, max(r, 0.45))
    f.add(Disc(q + nq * 0.06, nq, r, config.fdm_pick(0.3, 0.6), rr=0.1), k=config.fdm_pick(0.04, 0.12))


def mayor_extras(f, J, coat, seed):
    s, Rp = J["s"], J["Rp"]
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    pel = J["pelvis"]
    # ---- hose: garters tied below the knee, the bow and its tails on the outside of the leg
    for sx in (-1, 1):
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        ax = _n(kn - an)
        c0 = an + (kn - an) * 0.8
        ring = surface_ring(f, c0, ax, (0, -1.0, 0), 0.0, n=22, t_max=3.5)
        for a_, b_ in zip(ring, ring[1:] + ring[:1]):
            if np.linalg.norm(b_ - a_) < 1.2:
                f.add(Cone(a_, b_, config.fdm_pick(0.2, 0.5)), k=0.08)
        q = f.surface_point(c0, Rp @ np.array([sx * 1.0, -0.25, 0]), t_max=3.5)
        if q is not None:
            o = _n(Rp @ np.array([sx * 1.0, -0.25, 0]))
            tg = _n(np.cross(ax, o))
            f.add(Sphere(q + o * 0.12, 0.3), k=0.05)  # knot
            for sg in (-1, 1):  # two loops and two tails
                f.add(Ellipsoid(q + o * 0.2 + tg * sg * 0.55 + ax * 0.12, np.array([0.5, config.fdm_pick(0.26, 0.5), config.fdm_pick(0.16, 0.5)]),
                                np.stack([tg, ax, o], 1)), k=0.06)
                f.add(Cone(q + o * 0.15, q + o * 0.2 - ax * 1.1 + tg * sg * 0.3, config.fdm_pick(0.17, 0.5), config.fdm_pick(0.12, 0.5)), k=0.06)
    # ---- flapped hip pockets on the coat skirt, three buttons on each flap
    zf = pel[2] + 0.2 * s
    for sx in (-1, 1):
        q, d = _coat_point(f, J, coat, sx * 72, zf)
        if q is None:
            continue
        nq = grad(f, q)
        tg = _n(np.cross(up, nq))
        M = np.stack([tg, np.cross(nq, tg), nq], 1)
        f.add(Box(q + nq * 0.12, (1.3, 0.48, config.fdm_min(0.16, 0.5)), 0.14, M), k=0.06)
        for x in (-0.75, 0.0, 0.75):
            _button(f, q + nq * 0.3 + tg * x - up * 0.15, nq, 0.22)
        if not config.FDM:
            f.sub(Cone(q - tg * 1.2 + up * 0.55 + nq * 0.05, q + tg * 1.2 + up * 0.55 + nq * 0.05, 0.06), k=0.03)  # pocket slit
    # ---- back of the coat: a seam up the back, two waist buttons, a vent below them
    zw = pel[2] + 1.7 * s
    seam = []
    for z in np.linspace(J["chest"][2] + 1.5 * s, zw, 9):
        q = f.surface_point(np.array([pel[0], pel[1] + 0.6, z]), (0, 1.0, 0), t_max=8.0)
        if q is not None:
            seam.append(q - grad(f, q) * 0.03)
    for a_, b_ in zip(seam[:-1], seam[1:]):
        if not config.FDM:  # a broad, soft seam line (a fine one leaves thin lips)
            f.sub(Cone(a_, b_, 0.16), k=0.08)
    for sx in (-1, 1):
        q = f.surface_point(np.array([pel[0] + sx * 0.75, pel[1] + 0.6, zw - 0.2]), (0, 1.0, 0), t_max=8.0)
        if q is not None:
            _button(f, q, grad(f, q), 0.3)
    vent = []
    for z in np.linspace(zw - 1.0, coat.zb + 0.2, 10):
        q = f.surface_point(np.array([pel[0], pel[1] + 0.6, z]), (0, 1.0, 0), t_max=8.0)
        if q is not None:
            vent.append(q)
    for a_, b_ in zip(vent[:-1], vent[1:]):  # overlapping vent: a groove with a lapped edge beside it
        if config.FDM:  # FDM: the coat is too thin for the vent; the seam and buttons stay
            break
        f.sub(Cone(a_, b_, 0.16), k=0.08)
    # ---- cuff buttons: two on the outside of each sleeve above the fur (resin only, like the ring)
    for sx in ((-1, 1) if not config.FDM else ()):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        for t in (1.75, 2.3):
            c0 = wr - ax * t
            o = _n(np.cross(ax, (0, 0, 1.0)) * -sx + np.array([0, 0, 0.3]))
            q = f.surface_point(c0, o, t_max=3.5)
            if q is not None:
                _button(f, q, grad(f, q), 0.2)

def base_props(H, seed):
    """An inkwell with a quill standing in it and two coins on the flagstones."""
    rf = config.r_feature
    ops = []
    c = np.array([5.9, -5.9, H])
    ops.append(("add", Cone(c, c + np.array([0, 0, 1.7]), 1.4, 1.05), 0.3))  # squat glass well
    ops.append(("add", Cone(c + np.array([0, 0, 1.6]), c + np.array([0, 0, 2.05]), 0.72, 0.68), 0.15))  # neck
    ops.append(("add", Torus(c + np.array([0, 0, 2.05]), (0, 0, 1.0), 0.7, rf(0.22)), 0.06))  # lip
    ops.append(("sub", Cone(c + np.array([0, 0, 1.5]), c + np.array([0, 0, 2.5]), 0.26), 0.05))  # mouth
    d = _n(np.array([-0.35, 0.3, 1.0]))
    q0 = c + np.array([0, 0, 1.3])
    ops.append(("add", Cone(q0, q0 + d * 5.4, config.r_haft(0.17), config.r_haft(0.14)), 0.04))  # quill shaft
    side = _n(np.cross(d, (1.0, 0.4, 0)))
    nrm = np.cross(d, side)
    t = config.fdm_pick(0.5, 0.9)
    ops.append(("add", FlatCone(q0 + d * 2.0, q0 + d * 5.4, 0.62, 0.2, t, side=side, rr=0.18), 0.12))  # vane
    if not config.FDM:
        for i in range(6):  # barbs: slanted grooves on both halves of the vane
            a = q0 + d * (2.4 + 0.45 * i)
            for sg in (-1, 1):
                ops.append(("sub", Cone(a + side * sg * 0.1 + nrm * t * 0.5, a + side * sg * 0.55 + d * 0.3 + nrm * t * 0.5, 0.05), 0.02))
    for (x, y), tilt in (((7.8, -2.3), 0.0), ((7.0, -3.6), 0.18)):
        cc = np.array([x, y, H + 0.18])
        nrm = _n(np.array([tilt, 0, 1.0]))
        ops.append(("add", Disc(cc, nrm, 0.75, config.fdm_pick(0.36, 0.6), rr=0.1), 0.04))
        ops.append(("sub", Sphere(cc + nrm * 0.45, 0.28), 0.04))  # stamped face
    return ops


def measure_height(m):
    """Crown of the skull above the base top (the cap and plume rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mayor.py",
#  "items": [
#   {"id": "detail:mayor", "name": "Mayor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/mayor.jpg", "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["cap", "coat", "fur", "garters", "moustache", "plump", "short hair", "wrinkles"],
#     "gear": ["belt", "chain of office", "inkwell", "purse", "quill", "scroll"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["mayor"]}}
#  ]}
# ///
