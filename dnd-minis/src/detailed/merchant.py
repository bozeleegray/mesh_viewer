"""Merchant (#38), Medium, 25 mm base: a prosperous halfling pedlar on the road, holding a fat coin purse
out in his right hand and a ledger clamped under his left arm, his left hand under its corner, a huge
overstuffed pack on his back.

Halfling proportions (a big head, short limbs, a round belly). Head: a round, cheerful face (full cheeks,
a button nose, a broad smile with dimples, raised brows), slightly pointed ears, a mop of tight curls
(ringlets laid all over the scalp and spilling onto the neck and temples), a feathered cap (a soft,
puffed crown slouched to his left, a rolled band, a long feather swept back). Body: a fine doublet whose
buttons strain over the belly (a row of domed buttons with pull creases fanning out between them, a
standing collar, a short skirt of tabs below the waist), puffed upper sleeves slashed with panes, a belt
under the belly with a buckle; knee breeches with a cuff and a button; bare shins; bare halfling feet with
hairy tops. Pack: a sack bulging with goods (drawstring top with a flap, seams and stuffed lumps), a
striped rug rolled up and strapped across the top, a cooking pot with a bail handle and a frying pan
hanging from its sides, a lantern (cap, ring, corner posts, glass, base) swinging from a hook at the
bottom, a ladle and a rolled map poking out of the top; broad shoulder straps over the shoulders with
buckles. Purse: a drawstring pouch hanging from his fist, coin edges pressing through the cloth, string
tails. Ledger: a thick book (boards, page block with page lines, metal corner caps, a strap and buckle).
Cobblestone base (the road).

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips, human
ears) given a round, good-humoured face: plump cheeks, a soft double chin, a rounded nose tip, raised brows,
a closed smile with upturned corners and dimples, laughter lines and small pointed tips on the ears; short,
thick hair of strand clumps in place of the ringlet tori. Soft leather travelling shoes (welted soles, an
instep strap with a buckle) in place of the bare feet with blob toes; woollen stockings with knitted ribs,
tied below the knee cuffs by garters with a knot and two tails; cloth-covered cuff buttons. The egg-shaped
sack becomes a canvas pack: a boxy bag bellied out by its load, corner seams, a stitched patch, a hemmed
top flap falling down the back face, two straps with buckles and keepers; a bedroll bound by two buckled
straps replaces the striped, fringed rug; the frying pan hangs with its bottom outward. Base: a slatted
crate of wares (bundles and a bottle) and three coins dropped under the purse. FDM leaves off the laughter
lines, stocking ribs, shoe straps, garter tails, pack seams and patch, bedroll creases and spiral ends
and the crate's plank joints, closes the crate (wares on its lid) and thickens the garters, flap and
buckles.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import Dress, Torus, cloth_noise, hair_clumps
from detailed.goblin_boss import Disc
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.human import (add_strap, arm_ops, fist_ops, leg_ops, sleeve_folds, solve_pose, surface_ring,
                            torso_ops)

META = {"name": "Merchant", "diam": 25.0, "size": "M", "height": 20.0, "color": (146, 128, 108)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "merchant",
        "weapons": [], "gear": ["purse", "ledger", "backpack", "cooking pot", "frying pan", "lantern", "bedroll", "map", "crate", "coins"],
        "armor": "none", "features": ["cap", "pointed ears", "curly hair", "shoes", "stockings", "plump"],
        "pose": "holding purse"}
INFO = {}
CROWN = 20.0


def pose(H):
    s = 0.62
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "head_scale": 1.0 / s * 1.0, "pelvis": (0.0, 0.0, 0.0), "pelvis_rot": (-4, 0, 4),
         "chest_rot": (-6, 0, -6), "head_rot": (-6, -6, -10),
         "ankle": {1: (1.45, -0.6, za), -1: (-1.35, 0.25, za)},
         "toe": {1: (0.45, -0.9, 0), -1: (-0.35, -1.0, 0)},
         "knee_pole": {1: (0.25, -1.0, 0.0), -1: (-0.25, -1.0, 0.0)},
         "hand": {1: (2.0, -3.0, H + 7.5), -1: (-2.1, -5.6, H + 11.6)},
         "elbow_pole": {1: (1.0, 0.2, -0.4), -1: (-1.0, 0.3, -0.8)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ head
def face_ops(J, P):
    """Round, good-humoured face over the naturalistic head: plump cheeks and a soft double chin, a rounded
    nose tip, raised brows, a closed smile (upturned mouth corners, dimples), pointed ear tips."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Sphere(P((0, -2.62, -0.74)), 0.31 * s), 0.12),  # rounded nose tip
           ("add", E((0, -1.25, -2.05), (1.2, 0.95, 0.55)), 0.45)]  # soft double chin under the jaw
    det = []
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.02, -1.72, -1.0), (0.55, 0.45, 0.5)), 0.4))  # plump cheeks
        det.append(("add", E((sx * 0.68, -2.08, 0.62), (0.5, 0.16, 0.12)), 0.08))  # raised brows
        det.append(("sub", Sphere(P((sx * 0.6, -2.18, -1.36)), 0.07 * s), 0.04))  # upturned mouth corner
        det.append(("sub", Sphere(P((sx * 0.86, -2.02, -1.38)), 0.1 * s), 0.05))  # dimple
        if not config.FDM:
            for a in (-25, 15):  # laughter lines at the eye corners
                d = np.array([sx * math.cos(math.radians(a)), 0.35, math.sin(math.radians(a))])
                p0 = np.array([sx * 1.02, -1.85, -0.05])
                det.append(("sub", Cone(P(p0), P(p0 + d * 0.35), 0.04 * s), 0.02))
        # pointed ear tips rising from the top of the helix
        det.append(("add", Cone(P((sx * 1.86, 0.32, 0.2)), P((sx * 2.1, 0.62, 0.85)), 0.3 * s, rf(0.2 * s)), 0.14))
    return ops, det


def shoe_ops(J, sx, g, fs):
    """Soft leather travelling shoe (halfling-sized foot, scale fs): a low ankle shaft, a rounded toe, a sole
    with a welt groove, a heel. Returns (body ops, detail ops)."""
    an = J[("ankle", sx)]
    f = J[("toe", sx)]
    f = _n(np.array([f[0], f[1], 0.0]))
    M = _basis((0, 0, 1), f)  # columns: side, forward, up
    foot_c = np.array([an[0], an[1], g]) + f * 0.95 * fs
    body = [("add", Cone(an - np.array([0, 0, 0.2 * fs]), an + np.array([0, 0, 1.0 * fs]), 0.82 * fs, 0.86 * fs), 0.25),
            ("add", Ellipsoid(foot_c + np.array([0, 0, 0.68 * fs]), np.array([0.9, 1.95, 0.72]) * fs, M), 0.45),
            ("add", Ellipsoid(foot_c + f * 1.3 * fs + np.array([0, 0, 0.45 * fs]), np.array([0.86, 0.85, 0.5]) * fs, M), 0.35),
            ("add", Ellipsoid(np.array([an[0], an[1], g + 0.65 * fs]) - f * 0.3 * fs, np.array([0.82, 0.8, 0.7]) * fs, M), 0.3),
            ("add", Ellipsoid(foot_c + np.array([0, 0, 0.17 * fs]) + f * 0.15 * fs, np.array([0.95, 2.15, 0.26]) * fs, M), 0.08)]
    det = []
    if not config.FDM:
        sole = foot_c + np.array([0, 0, 0.36 * fs])
        det.append(("sub", Cone(sole + f * 2.0 * fs, sole - f * 1.4 * fs, 0.05), 0.03))  # welt groove
    return body, det


def cap_ops(J, P, seed):
    """Feathered cap slouched to his left: puffed crown, rolled band, a long feather swept back."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    up = _n(R @ np.array([0.35, 0.15, 1.0]))
    c = P((0.15, 0.2, 1.35))
    M = _basis(up, R @ np.array([0, -1.0, 0]))
    ops = [("add", Ellipsoid(c + up * 0.55 * s + R @ np.array([0.6, 0.2, 0]) * s, np.array([2.45, 2.4, 1.15]) * s, M), 0.3),
           ("add", Torus(c, up, 2.05 * s, 0.38 * s), 0.2)]
    for kk in range(8):  # gathers in the crown
        a = 2 * math.pi * kk / 8
        d = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        ops.append(("sub", Cone(c + up * 0.4 * s + d * 2.3 * s, c + up * 1.25 * s + d * 1.1 * s, 0.09 * s, 0.06 * s), 0.06))
    # feather: from the band on his right side, sweeping up and back
    q0 = c + R @ np.array([-1.9, 0.4, 0.1]) * s
    pts = [q0 + R @ np.array([-0.6 * t, 5.0 * t, 2.6 * math.sin(t * 2.2) - 0.5 * t]) * s for t in np.linspace(0, 1, 9)]
    tv = config.fdm_pick(0.6, 1.2)
    for i in range(len(pts) - 1):
        t0, t1 = i / 8, (i + 1) / 8
        w0, w1 = 0.62 * math.sin(math.pi * min(0.12 + t0, 1.0)) + 0.12, 0.62 * math.sin(math.pi * min(0.12 + t1, 1.0)) + 0.12
        side = _n(np.cross(pts[i + 1] - pts[i], R @ np.array([1.0, 0, 0])))
        ops.append(("add", FlatCone(pts[i], pts[i + 1], w0 * s, w1 * s, tv, side=side, rr=0.22), 0.08))
        ops.append(("add", Cone(pts[i], pts[i + 1], rf(0.18 * s), rf(0.15 * s)), 0.04))
        if not config.FDM and 0 < i < 7:
            for sg in (-1, 1):
                d = _n(pts[i + 1] - pts[i])
                m = lerp(pts[i], pts[i + 1], 0.5)
                ops.append(("sub", Cone(m + side * sg * 0.2 * s, m + side * sg * w0 * 1.05 * s + d * 0.4 * s, 0.06), 0.03))
    return ops


# ------------------------------------------------------------------ pack
def pack(f, J, seed):
    """Overstuffed pack: sack, rolled rug, pot, pan, lantern, ladle and map, shoulder straps."""
    s, Rc = J["s"], J["Rc"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    up = Rc @ np.array([0, 0, 1.0])
    bk = Rc @ np.array([0, 1.0, 0])
    sd = Rc @ np.array([1.0, 0, 0])
    Pk = lambda x, y, z: J["chest"] + Rc @ (np.array([x, y, z]))
    sc = Pk(0, 4.3, 0.6)  # pack centre (mm, not scaled)
    Mc = Rc
    # canvas pack: a boxy bag, rounded at the edges, the back face bellied out by its load
    f.add(Box(sc, (3.0, 1.85, 3.3), 1.1, Mc), k=0.3)
    f.add(Ellipsoid(sc + bk * 0.9 - up * 0.3, np.array([2.6, 1.4, 2.8]), Mc), k=0.8)
    for (x, z, r) in ((-1.3, -1.6, 1.1), (1.2, -0.5, 1.15)):  # goods pressing out low on the back face
        f.add(Sphere(sc + sd * x + bk * 1.2 + up * z, r), k=1.0)
    if not config.FDM:
        # corner seams down the sides and a seam round the bottom
        for x in (-1, 1):
            for y in (-1, 1):
                pts = []
                for z in np.linspace(2.2, -2.6, 7):
                    q = f.surface_point(sc + up * z, _n(sd * x * 1.6 + bk * y), t_max=5.0)
                    if q is not None:
                        pts.append(q)
                for a_, b_ in zip(pts[:-1], pts[1:]):
                    if np.linalg.norm(b_ - a_) < 1.6:
                        f.sub(Cone(a_, b_, 0.06), k=0.03)
        # stitched patch low on the back
        q = f.surface_point(sc - up * 2.1 + sd * 1.2, bk, t_max=5.0)
        if q is not None:
            nq = grad(f, q)
            uu = _n(np.cross(up, nq))
            Mq = np.stack([uu, np.cross(nq, uu), nq], 1)
            f.add(Box(q, (0.75, 0.6, 0.1), 0.06, Mq), k=0.06)
            for t in np.linspace(-0.6, 0.6, 6):
                for sv in (-1, 1):
                    f.sub(Sphere(q + nq * 0.1 + uu * t + np.cross(nq, uu) * sv * 0.5, 0.045), k=0.0)
    # top flap: a thick canvas lid over the top, falling down the back face with a hemmed edge
    top = sc + up * 3.3
    ft = config.fdm_pick(0.62, 1.0)
    f.add(Box(top - up * 0.15 + bk * 0.1, (3.15, 2.0, ft), 0.25, Mc), k=0.25)
    fp = []
    for z in np.linspace(3.1, 0.6, 14):
        q = f.surface_point(sc + up * z + sd * 0.0, bk, t_max=6.0)
        if q is not None:
            fp.append(q)
    if fp:
        add_strap(f, fp, sc - bk * 1.5, 5.6, ft, closed=False, k=0.2, max_gap=1.6)  # flap down the back face
        hem = fp[-1] + grad(f, fp[-1]) * 0.15
        f.add(Cone(hem - sd * 2.75, hem + sd * 2.75, config.fdm_pick(0.3, 0.45)), k=0.12)  # rolled hem
    # two straps from the base, up the back face, over the flap, with buckles at the hem
    for x in (-1.5, 1.5):
        sp = []
        for z in np.linspace(3.35, -3.0, 12):
            qq = f.surface_point(sc + sd * x + up * z, _n(bk + up * max(0.0, z - 2.6) * 1.5), t_max=6.0)
            if qq is not None:
                sp.append(qq)
        add_strap(f, sp, sc + sd * x, config.fdm_min(0.6, 1.1), config.fdm_pick(0.45, 0.6), closed=False, k=0.08, max_gap=1.5)
        if len(sp) > 6:
            qb = sp[6]
            nq = grad(f, qb)
            uu = _n(np.cross(up, nq))
            Mq = np.stack([uu, np.cross(nq, uu), nq], 1)
            f.add(Box(qb + nq * 0.2, (0.5, 0.42, config.fdm_pick(0.32, 0.42)), 0.08, Mq), k=0.04)  # buckle frame
            if not config.FDM:
                f.sub(Box(qb + nq * 0.55, (0.28, 0.2, 0.08), 0.03, Mq), k=0.01)
                f.add(Box(qb + nq * 0.05 - up * 0.9, (0.36, 0.25, 0.3), 0.08, Mq), k=0.03)  # keeper
    # bedroll on top: a blanket rolled tight and bound with two straps
    rc_ = top + up * 1.15 + bk * 0.1
    L, rr = 5.6, 0.95
    a, b = rc_ - sd * L / 2, rc_ + sd * L / 2
    f.add(Cone(a, b, rr), k=0.15)
    for e, sg in ((a, -1), (b, 1)):
        f.add(Sphere(e, rr * 0.92), k=0.3)  # slightly domed, soft ends
        if not config.FDM:  # the spiral of the roll on each end
            pts = [e + sd * sg * 0.8 + (bk * math.cos(t) + up * math.sin(t)) * (0.12 + 0.075 * t) for t in np.linspace(0, 10.0, 24)]
            tube(f, pts, 0.06, k=0.02, op="sub")
    if not config.FDM:
        for x in np.linspace(-2.4, 2.4, 7):  # creases along the roll
            if abs(abs(x) - 1.5) < 0.45:
                continue
            q0 = rc_ + sd * x
            f.sub(Torus(q0, _n(sd + bk * 0.25), rr + 0.02, 0.05), k=0.03)
    for x in (-1.5, 1.5):  # binding straps, flat leather bands with buckles at the front
        f.add(Cone(rc_ + sd * (x - 0.3), rc_ + sd * (x + 0.3), rr + config.fdm_pick(0.16, 0.3)), k=0.04)
        qb = rc_ + sd * x - bk * (rr + 0.25)
        f.add(Box(qb + bk * 0.1, (0.38, config.fdm_pick(0.32, 0.42), 0.42), 0.08, Mc), k=0.03)
    # cooking pot hanging on the right side, frying pan on the left
    pc = sc - sd * 4.05 - up * 0.9 + bk * 0.3
    f.add(Ellipsoid(pc, (1.15, 1.15, 0.95), _basis(sd, up)), k=0.15)
    f.add(Cone(pc + up * 0.1, pc + up * 0.75, 1.2, 1.2), k=0.12)
    f.add(Torus(pc + up * 0.8, up, 1.15, rf(0.17)), k=0.04)  # rim
    hp = [pc + up * 0.8 + bk * 1.15 * math.cos(t) + up * 1.0 * math.sin(t) for t in np.linspace(0, math.pi, 9)]
    tube(f, hp, rf(0.13), k=0.03)  # bail handle
    tube(f, [hp[4], hp[4] + sd * 0.9 + up * 0.25], rf(0.15), k=0.04)  # tied to the sack
    pan_c = sc + sd * 3.75 - up * 1.2 + bk * 0.25
    pn = _n(sd * 1.0 + bk * 0.15)
    f.add(Disc(pan_c, pn, 1.35, config.fdm_pick(0.68, 1.05), rr=0.15), k=0.15)
    f.add(Torus(pan_c - pn * 0.35, pn, 1.28, rf(0.16)), k=0.04)  # rim toward the pack, its bottom facing out
    ph = pan_c + up * 1.25
    tube(f, [ph, ph + up * 2.3 - pn * 0.3], config.r_haft(0.32), k=0.08)  # handle tucked behind the rug strap
    f.add(Torus(ph + up * 2.3 - pn * 0.3, pn, 0.32, rf(0.13)), k=0.04)
    # lantern hanging from a hook at the bottom right of the sack
    hook = sc - up * 3.1 - sd * 1.3 + bk * 0.6
    tube(f, [hook + up * 0.3, hook - up * 0.3, hook - up * 0.55 + bk * 0.25], rf(0.15), k=0.04)
    lc = hook - up * 2.2 + bk * 0.25
    f.add(Torus(lc + up * 1.4, sd, 0.35, rf(0.13)), k=0.04)  # ring
    f.add(Cone(lc + up * 0.75, lc + up * 1.3, 0.75, 0.22), k=0.06)  # cap
    f.add(Disc(lc + up * 0.72, up, 0.72, config.fdm_pick(0.6, 1.0), rr=0.1), k=0.04)
    f.add(Cone(lc - up * 0.75, lc + up * 0.72, 0.5), k=0.04)  # glass
    for a in np.radians((45, 135, 225, 315)):  # corner posts
        d = sd * math.cos(a) + bk * math.sin(a)
        f.add(Cone(lc - up * 0.8 + d * 0.62, lc + up * 0.72 + d * 0.62, rf(0.12)), k=0.03)
    f.add(Disc(lc - up * 0.85, up, 0.75, config.fdm_pick(0.6, 1.0), rr=0.1), k=0.04)  # base
    # ladle and rolled map poking out of the top
    top2 = top + up * 0.6
    tube(f, [top2 - up * 1.0 - sd * 0.9, top2 + up * 2.0 - sd * 2.3 + bk * 0.5], config.r_haft(0.3), k=0.05)
    f.add(Ellipsoid(top2 + up * 2.35 - sd * 2.45 + bk * 0.55, (0.55, 0.55, 0.42), Rc), k=0.08)
    mp0 = top2 - up * 0.8 + sd * 0.9
    mp1 = top2 + up * 1.6 + sd * 2.3 + bk * 0.4
    f.add(Cone(mp0, mp1, 0.48), k=0.06)
    f.add(Torus(lerp(mp0, mp1, 0.75), _n(mp1 - mp0), 0.5, rf(0.13)), k=0.03)
    if not config.FDM:
        f.sub(Cone(mp1 - _n(mp1 - mp0) * 0.05, mp1 + _n(mp1 - mp0) * 0.2, 0.25), k=0.03)
    return sc


def build(seed=38):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.074)
    p, g = pose(H)
    J = solve_pose(p)
    s, hs = J["s"], J["hs"]
    Rc, Rp = J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    ops, det = [], []
    ops += torso_ops(J, belly=1.4, chest_mul=1.05)
    ops.append(("add", Ellipsoid(Pp((0, -1.6, 2.4)), np.array([3.1, 3.0, 2.8]) * s, Rp), 1.0 * s))  # round belly
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops.append(("add", Ellipsoid(J[("sh", sx)] + Rc @ np.array([sx * 0.25, 0, -0.1]), np.array([1.55, 1.45, 1.6]) * s, Rc), 0.4))  # puffed sleeve
        ops += leg_ops(J, sx, trouser=1.12)
        b, d = shoe_ops(J, sx, g + 0.05, s * 1.4)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=1.12, age=0.25)
    fo, fd = face_ops(J, P)
    # short, thick curly hair: tight clumps lifting off the scalp, curling at the temples and nape under the cap
    hair = hair_clumps(P, hs, rng, n=config.fdm_pick(70, 50), whorl=(0.3, 0.8, 2.3), fringe=False,
                       length=(0.9, 1.4), r0=0.34, lift=0.22)
    cap = cap_ops(J, P, seed)
    # doublet skirt of tabs below the waist
    wz = Pp((0, 0, 1.25))[2]
    skirt = Dress((pel[0], pel[1] - 0.45, 0), 3.35 * s, 3.1 * s, wz + 0.6, wz - 2.0, flare=0.32, folds=(0.06, 10),
                  hem_amp=0.05, bead=config.fdm_pick(0.36, 0.55), seed=seed)
    # ---- hands: right fist holding the purse out, left hand under the ledger
    rh = J[("hand", -1)]
    fb_r, fd_r = fist_ops(rh, (0.15, -0.2, 1.0), (-0.85, -0.3, 0.2), s=s * 1.25, rh=0.32)
    lh = J[("hand", 1)]
    fb_l, fd_l = fist_ops(lh, (0.0, 1.0, 0.25), (0.6, 0.0, -0.8), s=s * 1.25, rh=0.35)
    allops = ops + det + hb + hd + fo + fd + hair + cap + fb_r + fb_l + [("add", skirt, 0)]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], J["chest"][2] + 9.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.0)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.25)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    cloth_noise(f, J, seed, amp=0.03, cell=1.0, keep_clear=[(J["head"], 2.9 * hs)] + [(J[("ankle", sx)], 2.0) for sx in (-1, 1)])
    # ---- tabs: cuts up into the doublet skirt
    if not config.FDM:
        for a in np.radians(np.arange(-180, 180, 30) + 15):
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            q0 = f.surface_point(np.array([pel[0], pel[1] - 0.45, skirt.zb + 0.1]), d, t_max=6.0)
            if q0 is not None:
                f.sub(Box(q0 + up_c * 0.5, (0.06, 0.35, 0.55), 0.03, _basis(d, (0, 0, 1.0))), k=0.03)
    # ---- breeches: knee cuffs with a cloth-covered button; woollen stockings tied with a garter below
    for sx in (-1, 1):
        kn, an, hp = J[("knee", sx)], J[("ankle", sx)], J[("hip", sx)]
        ax = _n(an - kn)
        cuff = kn + ax * 0.7 * s
        f.add(Torus(cuff, ax, 0.92 * s, rf(0.3 * s)), k=0.1)
        q = f.surface_point(cuff, Rp @ np.array([sx * 1.0, -0.2, 0]), t_max=3.0)
        if q is not None:
            nq = grad(f, q)
            f.add(Disc(q - nq * 0.02, nq, config.fdm_pick(0.22, 0.4), config.fdm_pick(0.25, 0.45), rr=0.08), k=0.03)
        sleeve_folds(f, kn, hp, 1.3 * s, n=2, s=s * 1.2, side=an - kn)
        # garter: a band round the stocking just below the cuff, tied on the outside with two short tails
        gc = kn + ax * 1.35 * s
        ring = surface_ring(f, gc, ax, Rp @ np.array([sx * 1.0, 0, 0]), 0.0, n=22, t_max=3.0)
        for a_, b_ in zip(ring, ring[1:] + ring[:1]):
            if np.linalg.norm(b_ - a_) < 1.0:
                f.add(Cone(a_, b_, config.fdm_pick(0.22, 0.52)), k=0.06)
        q = f.surface_point(gc, Rp @ _n(np.array([sx * 1.0, -0.35, 0])), t_max=3.0)
        if q is not None:
            nq = grad(f, q)
            f.add(Sphere(q + nq * 0.1, config.fdm_pick(0.26, 0.55)), k=0.04)  # knot
            for sg in ((-0.4, 0.4) if not config.FDM else ()):
                e = q + nq * 0.05 + ax * 0.75 + Rp @ np.array([0, sg, 0])
                f.add(Cone(q + nq * 0.05, e, config.fdm_pick(0.24, 0.42), config.fdm_pick(0.2, 0.42)), k=0.06)
        if not config.FDM:  # knitted ribs down the stocking
            ref = Rp @ np.array([sx * 1.0, 0, 0])
            for a in np.radians(np.arange(0, 360, 40)):
                d = _n(ref * math.cos(a) + np.cross(ax, ref) * math.sin(a))
                q0 = f.surface_point(kn + ax * 1.7 * s, d, t_max=3.0)
                q1 = f.surface_point(an - ax * 0.1, d, t_max=3.0)
                if q0 is not None and q1 is not None:
                    f.sub(Cone(q0, q1, 0.045), k=0.02)
        if config.FDM:
            continue
        # shoe: a strap over the instep with a small buckle (resin only, below 1 mm)
        fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        lat = np.cross(fw, (0, 0, 1.0))
        o = np.array([an[0], an[1], g]) + fw * 0.55 * s * 1.4
        pts = []
        for t in np.linspace(-1, 1, 7):
            d = _n(np.array([0, 0, 1.0]) * math.cos(t * 1.25) + lat * math.sin(t * 1.25))
            qq = f.surface_point(o + np.array([0, 0, 0.4]), d, t_max=3.0)
            if qq is not None:
                pts.append(qq)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            L = float(np.linalg.norm(b_ - a_))
            if 1e-6 < L < 1.2:
                m = (a_ + b_) / 2
                nm = grad(f, m)
                f.add(Box(m + nm * 0.04, np.array([config.fdm_min(0.3, 0.55), config.fdm_min(0.12, 0.3), L / 2 + 0.05]), 0.05,
                          _basis(b_ - a_, nm)), k=0.03)
        if pts:
            qb = pts[len(pts) // 2 + (1 if sx > 0 else -1)] if len(pts) > 4 else pts[len(pts) // 2]
            nb = grad(f, qb)
            uu = _n(np.cross(nb, fw))
            Mq = np.stack([uu, np.cross(nb, uu), nb], 1)
            f.add(Box(qb + nb * 0.12, (0.3, 0.26, config.fdm_min(0.1, 0.35)), 0.05, Mq), k=0.02)
            if not config.FDM:
                f.sub(Box(qb + nb * 0.24, (0.15, 0.12, 0.1), 0.02, Mq), k=0.01)
    # ---- doublet: buttons straining over the belly, pull creases between them, collar, belt
    btn = []
    for t in np.linspace(0, 1, 7):
        o = lerp(Pc((0, -0.2, 1.6)), Pp((0, -0.8, 1.9)), t)
        q = f.surface_point(o, _n(fwd_c + Rp @ np.array([0, -1.0, 0])), t_max=8.0)
        if q is not None:
            btn.append(q)
    for q in btn:
        nq = grad(f, q)
        f.add(Sphere(q - nq * 0.05, max(rf(0.3), 0.36)), k=0.05)  # domed button
    if not config.FDM:
        for q0, q1 in zip(btn[:-1], btn[1:]):
            m = lerp(q0, q1, 0.5)
            nq = grad(f, m)
            uu = _n(np.cross(nq, q1 - q0))
            for sg in (-1, 1):  # pull creases fanning out between the buttons
                for dz in (-0.18, 0.18):
                    a0 = m + uu * sg * 0.25 + _n(q1 - q0) * dz
                    a1 = m + uu * sg * 1.2 + _n(q1 - q0) * dz * 2.2
                    f.sub(Cone(a0 + nq * 0.02, a1 + nq * 0.02, 0.06), k=0.03)
            f.sub(Cone(m + nq * 0.04 - _n(q1 - q0) * 0.2, m + nq * 0.04 + _n(q1 - q0) * 0.2, 0.08, 0.06), k=0.03)  # gap at the placket
    collar = surface_ring(f, J["neck"] - up_c * 0.45 * s, up_c, fwd_c, 0.3, n=26, out=0.0, t_max=4.0)
    for a_, b_ in zip(collar, collar[1:] + collar[:1]):
        if np.linalg.norm(b_ - a_) < 1.3:
            f.add(Cone(a_, b_ + up_c * 0.15, rf(0.3)), k=0.12)
    wc = np.array([pel[0], pel[1] - 0.2, wz + 0.45])
    belt = surface_ring(f, wc, Rp @ _n(np.array([0, 0.3, 1.0])), (0, -1.0, 0), 0.4, n=40, out=0.08, t_max=4.2)
    add_strap(f, belt, wc, config.fdm_min(0.65, 1.2), config.fdm_min(0.3, 1.0), k=0.08)
    if belt:
        front = min(belt, key=lambda q_: q_[1])
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        # resin buckle 0.7 mm thick: its upper half stands clear of the belly, and at 0.32 mm it was a thin plate (#382)
        f.add(Box(front + nq * 0.2, (0.5, 0.45, config.fdm_min(0.35, 0.5)), 0.1, Mb), k=0.04)
        # resin: recess 0.1 mm deep in the thicker buckle, leaving a 0.6 mm floor (#382)
        f.sub(Box(front + nq * config.fdm_pick(0.63, 0.38), (0.28, 0.24, 0.18), 0.04, Mb), k=0.02)
    # slashed panes on the puffed sleeves
    if not config.FDM:
        for sx in (-1, 1):
            c0 = J[("sh", sx)] + Rc @ np.array([sx * 0.25, 0, -0.1])
            for a in np.radians(np.arange(0, 360, 45)):
                d = _n(Rc @ np.array([sx * 0.6 + 0.0, math.cos(a), math.sin(a)]))
                q = f.surface_point(c0, d, t_max=3.0)
                if q is not None:
                    f.sub(Cone(q + up_c * 0.45, q - up_c * 0.45, 0.07), k=0.03)
    # ---- pack and its shoulder straps
    sc = pack(f, J, seed + 4)
    for sx in (-1, 1):
        # front run: down the chest just inside the shoulder to the armpit, then round the side to the sack
        pts = []
        for z in np.linspace(3.3, -1.4, 9):
            x = sx * (2.0 + 0.35 * max(0.0, -z))
            q = f.surface_point(Pc((x, 0.6, z)), _n(fwd_c + up_c * max(0.0, z - 2.0) * 0.6), t_max=6.0)
            if q is not None:
                pts.append(q)
        for t in np.linspace(0.2, 1.0, 5):
            d = _n(Rc @ np.array([sx * 1.0, -0.6 + 1.6 * t, 0.0]))
            q = f.surface_point(Pc((sx * 1.2, 0.6, -1.6)), d, t_max=6.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            L = float(np.linalg.norm(b_ - a_))
            if 1e-6 < L < 2.0:
                m = (a_ + b_) / 2
                nrm = grad(f, m)
                f.add(Box(m + nrm * 0.05, np.array([config.fdm_min(0.42, 0.55), config.fdm_min(0.24, 0.4), L / 2 + 0.06]), 0.08,
                          _basis(b_ - a_, nrm)), k=0.05)
        if len(pts) > 5:  # buckle on the chest
            q = pts[4]
            nq = grad(f, q)
            uu = _n(np.cross(nq, pts[5] - pts[3]))
            Mq = np.stack([uu, np.cross(nq, uu), nq], 1)
            f.add(Box(q + nq * 0.22, (0.45, 0.38, config.fdm_min(0.13, 0.45)), 0.06, Mq), k=0.03)
            f.sub(Box(q + nq * 0.35, (0.24, 0.18, 0.15), 0.03, Mq), k=0.02)
    # ---- head, hair, cap
    for op, q_, k in hb + hd:
        q_.pad = max(q_.pad, 0.5)
        f.apply(q_, op, k)
    for op, q_, k in fo + fd + hair + cap:
        f.apply(q_, op, k)
    # ---- ledger under the left arm, hand under its front corner
    lb_c = Pc((3.55, -0.4, -2.0))
    lb_u = _n(Rc @ np.array([0.0, -1.0, -0.25]))  # long edge (spine at the back, foredge forward)
    lb_n = _n(Rc @ np.array([1.0, 0.0, 0.0]))
    lb_v = np.cross(lb_n, lb_u)
    Mb = np.stack([lb_u, lb_v, lb_n], 1)
    bw, bh, bt = 2.0, 1.45, 0.75
    f.add(Box(lb_c, (bw, bh, bt), 0.12, Mb), k=0.05)  # boards
    if not config.FDM:
        for sn in (-1, 1):  # board edges: a groove where each board meets the page block
            f.sub(Box(lb_c + lb_u * (bw + 0.02) + lb_n * sn * (bt - 0.28), (0.08, bh - 0.1, 0.05), 0.02, Mb), k=0.02)
            for sv in (-1, 1):
                f.sub(Box(lb_c + lb_v * sv * (bh + 0.02) + lb_n * sn * (bt - 0.28), (bw - 0.1, 0.08, 0.05), 0.02, Mb), k=0.02)
        for z in np.linspace(-bt + 0.48, bt - 0.48, 3):
            f.sub(Box(lb_c + lb_u * (bw + 0.02) + lb_n * z, (0.06, bh - 0.3, 0.035), 0.01, Mb), k=0.01)  # page lines
    tube(f, [lb_c - lb_u * bw + lb_n * sg * bt for sg in (-1, 1)], rf(0.3), k=0.1)  # rounded spine
    for su in (-1, 1):  # metal corner caps on the foredge corners
        for sv in (-1, 1):
            for sn in (-1, 1):
                if su < 0:
                    continue
                f.add(Sphere(lb_c + lb_u * (bw - 0.15) + lb_v * sv * (bh - 0.15) + lb_n * sn * (bt - 0.02), rf(0.22)), k=0.03)
    strap = [lb_c + lb_n * (bt + 0.05) + lb_v * 0.0 + lb_u * x for x in np.linspace(-bw + 0.2, bw + 0.1, 5)]
    strap += [lb_c + lb_u * (bw + 0.12) - lb_n * bt * 0.5]
    tube(f, strap, rf(0.17), k=0.03)
    f.add(Box(lb_c + lb_n * (bt + 0.12) + lb_u * (bw - 0.4), (0.24, 0.24, 0.08), 0.04, Mb), k=0.02)
    for op, q_, k in fb_l + fd_l:
        f.apply(q_, op, k)
    # ---- purse in the right fist
    for op, q_, k in fb_r + fd_r:
        f.apply(q_, op, k)
    neck = rh - np.array([0, 0, 0.75])
    f.add(Cone(neck + np.array([0, 0, 0.45]), neck - np.array([0, 0, 0.35]), 0.35, 0.42), k=0.08)
    pc = neck - np.array([0, 0, 1.45])
    f.add(Ellipsoid(pc, (1.15, 1.05, 1.15)), k=0.25)
    f.add(Torus(neck, (0, 0, 1.0), 0.45, rf(0.13)), k=0.03)  # drawstring
    for sg in (-1, 1):  # string tails
        f.add(Cone(neck + np.array([sg * 0.3, -0.3, 0]), neck + np.array([sg * 0.55, -0.5, -0.95]), max(rf(0.12), 0.34)), k=0.06)
    if not config.FDM:
        for a in np.radians(np.arange(0, 360, 45)):
            d = np.array([math.cos(a), math.sin(a), 0.0])
            f.sub(Cone(neck + d * 0.35 - np.array([0, 0, 0.1]), pc + d * 0.95 + np.array([0, 0, 0.35]), 0.06), k=0.03)
        for (a, z) in ((0.4, -0.2), (2.1, 0.15), (3.6, -0.35), (5.0, 0.1)):  # coin edges pressing through
            d = np.array([math.cos(a), math.sin(a), 0.0])
            q = f.surface_point(pc + np.array([0, 0, z]), d, t_max=3.0)
            if q is not None:
                f.add(Disc(q - d * 0.3, _n(d + np.array([0, 0, 0.6])), 0.5, 0.45, rr=0.12), k=0.12)
    base_props(f, H, seed)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def base_props(f, H, seed):
    """A small slatted crate of wares behind him and three coins dropped on the cobbles under the purse."""
    rng = np.random.default_rng(seed + 9)
    up = np.array([0, 0, 1.0])
    a = math.radians(24)
    M = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])
    c = np.array([-6.2, 4.6, H + 1.25])
    f.add(Box(c, (1.7, 1.4, 1.35), 0.1, M), k=0.1)  # crate
    wt = config.fdm_pick(0.8, 1.05)
    if not config.FDM:  # FDM: a closed crate with the wares on its lid
        f.sub(Box(c + up * 0.55, (1.7 - wt, 1.4 - wt, 1.2), 0.05, M), k=0.03)  # open top
    for x in (-1.0, 0.0, 1.0):  # wares: rounded bundles and a bottle inside
        f.add(Sphere(c + M @ np.array([x * 0.75, rng.uniform(-0.3, 0.3), 0.75]), 0.62), k=0.15)
    f.add(Cone(c + M @ np.array([0.4, 0.35, 0.6]), c + M @ np.array([0.65, 0.5, 2.0]), 0.45, 0.4), k=0.1)
    f.add(Cone(c + M @ np.array([0.65, 0.5, 2.0]), c + M @ np.array([0.72, 0.55, 2.6]), config.fdm_pick(0.2, 0.5), config.fdm_pick(0.18, 0.5)), k=0.05)
    if not config.FDM:
        for i in (-1, 1):  # plank joints round the sides
            for sx in (-1, 1):
                f.sub(Box(c + M @ np.array([sx * 1.72, 0, i * 0.45]), (0.06, 1.45, 0.05), 0.02, M), k=0.02)
                f.sub(Box(c + M @ np.array([0, sx * 1.42, i * 0.45]), (1.75, 0.06, 0.05), 0.02, M), k=0.02)
    for sx in (-1, 1):  # corner battens
        for sy in (-1, 1):
            f.add(Box(c + M @ np.array([sx * 1.55, sy * 1.25, 0]), (config.fdm_pick(0.28, 0.5), config.fdm_pick(0.28, 0.5), 1.35), 0.06, M), k=0.03)
    for (x, y, t) in ((-3.1, -7.4, 0.0), (-2.1, -8.3, 0.25), (-4.0, -8.0, 0.1)):  # coins
        n = _n(np.array([rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1.0]))
        f.add(Disc(np.array([x, y, H + 0.4 + t]), n, 0.62, config.fdm_pick(0.6, 0.9), rr=0.12), k=0.04)


def measure_height(m):
    """Crown of the skull above the base top (the curls and cap rise above it, the pack higher still)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merchant.py",
#  "items": [
#   {"id": "detail:merchant", "name": "Merchant", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/merchant.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cap", "curly hair", "plump", "pointed ears", "shoes", "stockings"],
#     "gear": ["backpack", "bedroll", "coins", "cooking pot", "crate", "frying pan", "lantern", "ledger", "map", "purse"],
#     "pose": ["holding purse"],
#     "race": ["halfling"],
#     "role": ["merchant"]}}
#  ]}
# ///
