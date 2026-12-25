"""Bandit Captain (#58), Medium, 25 mm base: the bandit leader in a swaggering stance, weight on the
right leg, the left boot planted on a strongbox, chest out and chin up, a scimitar resting on the
right shoulder and a parrying dagger held low and forward in the left hand.

Three-cornered hat (brim turned up on three sides) with a hat band and an ostrich plume tucked in at
the left, its tip curling down behind; a scar from the brow across the left eye to the cheek; moustache and short beard; hair gathered
in a queue at the nape. Long coat with a turned-down collar, wide lapels, buttons along both front
edges, a split back vent and deep turned-back cuffs with buttons; under it, banded leather armour
with stitched plates; a wide sash and a belt with a large buckle; a baldric to an empty scabbard on
the left hip; trousers; turned-down boots. The strongbox has a domed lid, iron bands and a lock plate.

Conventions: millimetres, Z up, the captain faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _basis, _n, _tip
from detailed.human import (Blade, Inter, Plane, Skirt, TricornBrim, Union, add_ring, add_strap, dagger_ops, sleeve_folds,
                            solve_pose, surface_ring, torso_ops, tube_ops)
from detailed import bandit_kit as bk

META = {"name": "Bandit Captain", "diam": 25.0, "size": "M", "height": 31.0, "color": (140, 130, 116)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "bandit captain",
        "weapons": ["scimitar", "dagger"], "gear": ["strongbox", "baldric", "scabbard", "sash", "belt"],
        "armor": "leather", "features": ["hat", "moustache", "beard", "scar", "coat", "boots"], "pose": "swaggering"}
INFO = {}
CROWN = 30.9  # skull crown above the base top; the hat rises above it
CHEST_C = np.array([3.0, -3.9])
CHEST_YAW = 18.0


def pose(H):
    s = 1.04
    g = H - 0.15
    za = g + 1.35 * s
    lid_top = H + 2.3 + 1.5
    p = {"scale": s, "pelvis": (-0.5, 1.0, 0.0), "pelvis_rot": (-2, -5, 14), "chest_rot": (-8, 3, -6),
         "head_rot": (-6, 4, -14),
         "ankle": {-1: (-1.9, 1.6, za), 1: (CHEST_C[0] - 0.1, CHEST_C[1] + 0.35, lid_top + 1.25 * s)},
         "toe": {-1: (-0.55, -0.85, 0), 1: (0.35, -1.0, 0)},
         "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.4, -1.0, 0.3)},
         "hand": {-1: (-4, -3, H + 22), 1: (3.5, -5, H + 15)},
         "elbow_pole": {-1: (-0.85, 0.0, -0.8), 1: (0.9, 0.6, -0.3)}}
    J0 = solve_pose(p)
    p["pelvis"] = (-0.5, 1.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J0 = solve_pose(p)
    p["hand"] = {-1: J0[("sh", -1)] + np.array([-0.4, -3.2, -1.7]) * s, 1: np.array([3.7, -4.6, H + 15.4])}
    return p, g, lid_top


# ------------------------------------------------------------------ props
def strongbox_ops(H, lid_top, s=1.0):
    c = np.array([CHEST_C[0], CHEST_C[1], 0.0])
    R = rot_matrix(0, 0, CHEST_YAW)
    ex, ey, ez = R[:, 0], R[:, 1], R[:, 2]
    zb = H - 0.3
    LR, LX, LY = 1.5, 2.6, 1.7  # lid radius, half length, half depth
    hz = (lid_top - LR - zb) / 2
    body_c = c + ez * (zb + hz)
    ops = [("add", Box(body_c, (LX, LY, hz), 0.15, R), 0.0)]
    lid_ax0, lid_ax1 = c + ez * (lid_top - LR) - ex * (LX - 0.02), c + ez * (lid_top - LR) + ex * (LX - 0.02)
    lid = Inter(Union([Cone(lid_ax0, lid_ax1, LR)]), Plane(c + ez * (lid_top - LR - 0.05), -ez), 0.05)
    ops.append(("add", lid, 0.1))
    det = [] if config.FDM else [("sub", Box(c + ez * (lid_top - LR), (LX + 0.2, LY + 0.1, 0.07), 0.0, R), 0.03)]  # lid seam
    for x in (-1.75, 0.0, 1.75):  # iron bands over the lid and down the front and back
        det.append(("add", Inter(Cone(lid_ax0 + ex * (LX + x - 0.2), lid_ax0 + ex * (LX + x + 0.2), LR + 0.06),
                                 Plane(c + ez * (lid_top - LR - 0.05), -ez), 0.03), 0.04))
        det.append(("add", Box(body_c + ex * x, (0.2, LY + 0.1, hz), 0.06, R), 0.04))
    lock = c + ez * (lid_top - LR - 0.25) - ey * (LY + 0.08)
    det.append(("add", Box(lock, (0.6, config.fdm_min(0.3, 0.5), 0.7), 0.1, R), 0.04))
    det.append(("sub", Cone(lock - ey * 0.36 + ez * 0.18, lock - ey * 0.36 - ez * 0.22, 0.13), 0.02))  # keyhole
    for x in (-LX + 0.3, LX - 0.3):  # corner studs
        for z in (zb + 0.55, lid_top - LR - 0.4):
            det.append(("add", Sphere(c + ez * z + ex * x - ey * (LY - 0.05), config.fdm_pick(0.32, 0.55)), 0.04))  # FDM: studs >= 1 mm
    return ops, det


def scimitar_ops(c, ax, flat, length, s):
    """Scimitar with its grip centre at c, blade along ax (curving away from `flat` x ax), flat face normal flat."""
    ax = _n(ax)
    n = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    v = np.cross(n, ax)  # edge side (the blade curves toward -v: the convex edge leads)
    rh = config.r_haft(0.45)
    t = config.fdm_pick(0.68, 1.15)
    g0 = c + ax * 1.15 * s
    pts, hw = [], []
    for i, u in enumerate(np.linspace(0, 1, 10)):
        pts.append(g0 + ax * length * u * s - v * 1.3 * u * u * s)
        hw.append(max((0.45 + 0.25 * math.sin(math.pi * min(1.0, u / 0.8) * 0.85)) * (1 - u ** 6), config.fdm_pick(0.34, 0.55)) * s)
    ops = [("add", Cone(c - ax * 1.1 * s, g0, rh * 0.95, rh), 0.0),
           ("add", Blade(pts, hw, t, n), 0.05)]
    rq = config.r_feature(0.34) * s
    ops += tube_ops([g0 + v * 1.3 * s - ax * 0.35 * s, g0 + v * 0.6 * s, g0 - v * 0.6 * s, g0 - v * 1.2 * s - ax * 0.4 * s], rq, k=0.06)  # S-quillons
    ops.append(("add", Ellipsoid(c - ax * 1.25 * s, np.array([0.48, 0.48, 0.62]) * s, _basis(ax, v)), 0.08))  # pommel
    # back ridge (false edge line)
    for sg in (-1, 1):
        ops.append(("add", Cone(pts[1] + n * sg * (0.5 * t - 0.05) - v * 0.1 * s, pts[6] + n * sg * (0.5 * t - 0.05) - v * 0.15 * s,
                                0.08 * s), 0.04))
    return ops


def tricorn_ops(J):
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    crown = Ellipsoid(P((0, 0.25, 1.55)), np.array([2.15, 2.35, 1.5]) * s, R)
    t = config.fdm_pick(0.8, 1.15)
    brim = TricornBrim(P((0, 0.25, 0.95)), R, 2.0 * s, 3.25 * s, t, up=1.75 * s, corner=0.22)
    ops = [("add", crown, 0.0), ("add", brim, 0.25 * s)]
    det = []
    band = [P((2.2 * math.sin(a), 0.25 - 2.4 * math.cos(a), 1.12)) for a in np.linspace(0, 2 * math.pi, 25)]
    det += tube_ops(band, config.r_feature(0.22 * s), k=0.06 * s)
    det.append(("sub", Ellipsoid(P((0, 0.25, 3.05)), np.array([1.1, 1.4, 0.35]) * s, R), 0.3 * s))  # pinched crown top
    # ostrich plume tucked into the band at the left: a bare quill rises from the band, the vane widens
    # as it sweeps up and back over the crown, and the soft tip droops and curls down past the back of
    # the brim (the old vane was as wide at the root as at the middle and stood up like a ribbon)
    root = P((1.75, 0.15, 1.55))
    pts = [root + R @ (np.array([0.45 * u - 0.15 * u ** 3, 3.9 * u, 2.4 * math.sin(math.pi * u * 0.8) - 0.6 * u ** 3]) * s)
           for u in np.linspace(0, 1, 11)]
    hw = [max(config.fdm_pick(0.16, 0.58), (0.95 * math.sin(math.pi * min(1.0, u * 1.12)) ** 0.8) * (1 - 0.6 * u ** 4)) * s
          for u in np.linspace(0, 1, 11)]
    nrm = R @ _n(np.array([1.0, 0.0, 0.1]))
    tp = config.fdm_pick(0.76, 1.15)
    det.append(("add", Blade(pts, hw, tp, nrm), 0.06 * s))
    det += tube_ops(pts[:7], [config.r_feature(q) * s for q in np.linspace(0.24, 0.14, 7)], k=0.03)  # quill, tapering
    for i in (range(2, 10) if not config.FDM else ()):  # barb grooves (dropped in FDM mode: lands under 1 mm)
        a = pts[i]
        d = _n(pts[i + 1] - pts[i - 1])
        up = _n(np.cross(nrm, d))
        for sg in (-1, 1):
            for face in (-1, 1):  # grooves on both faces (centred on the face, never inside the vane)
                o = nrm * face * (0.5 * tp + 0.02)
                det.append(("sub", Cone(a + up * sg * 0.2 * s + o, a + up * sg * hw[i] * 1.1 - d * 0.35 * s + o, 0.06 * s), 0.03))
    return ops, det


def face_ops(J, P):
    """Moustache, short beard, scar, hair queue."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Union([E((0, -1.55, -1.85), (1.2, 0.8, 0.95)), E((0, -1.15, -1.4), (1.36, 1.05, 0.82))], k=0.3 * s), 0.25 * s)]
    det = []
    for sx in (-1, 1):  # moustache: from under the nose, drooping past the mouth corners
        det += tube_ops([P((sx * 0.1, -2.45, -0.98)), P((sx * 0.55, -2.4, -1.15)), P((sx * 0.85, -2.2, -1.6))],
                        [config.r_feature(0.26 * s), config.r_feature(0.24 * s), config.r_feature(0.17 * s)], k=0.08 * s)
    det.append(("sub", Cone(P((-0.42, -2.42, -1.48)), P((0.42, -2.42, -1.48)), 0.08 * s), 0.04 * s))  # mouth line
    for x in np.linspace(-1.0, 1.0, 7):  # beard strands
        det.append(("sub", Cone(P((x * 1.1, -1.9 + 0.5 * abs(x), -1.35)), P((x * 0.85, -2.15 + 0.35 * abs(x), -2.2)), 0.06 * s), 0.04 * s))
    # scar: brow, across the left eye, onto the cheek
    det += [("sub",) + d[1:] for d in tube_ops([P((0.45, -2.15, 0.85)), P((0.62, -2.28, 0.1)), P((0.8, -2.18, -0.55)),
                                                 P((1.05, -1.95, -1.05))], 0.075 * s, k=0.03 * s)]
    # hair queue at the nape with a ribbon tie
    q0, q1 = P((0, 1.9, -0.75)), P((0, 1.95, -2.45))  # hangs close to the nape
    ops.append(("add", Cone(q0, q1, 0.48 * s, 0.24 * s), 0.25 * s))
    det.append(("add", Cone(q0 + (q1 - q0) * 0.22, q0 + (q1 - q0) * 0.36, 0.52 * s + config.fdm_pick(0.0, 0.15)), 0.06 * s))  # ribbon wrap
    return ops, det


# ------------------------------------------------------------------ model
def build(seed=58):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.1)
    p, g, lid_top = pose(H)
    J = solve_pose(p)
    s = J["s"]
    INFO["leg_reach"] = {sx: float(np.linalg.norm(J[("ankle", sx)] - np.asarray(p["ankle"][sx]))) for sx in (-1, 1)}
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.08)
    ops += bk.torso_extra_ops(J)
    ops += bk.garment_ops(J, chest=1.05)
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=1.12)
        ops += bk.leg_ops(J, sx)
        b, d = bk.boot_ops(J, sx, ground=(g if sx < 0 else lid_top - 0.4), top=0.5, sole_fdm=0.3)  # left sole pressed onto the curved lid, not floating on it
        ops += b
        det += d
    hb, hd, P = bk.head_ops(J, age=1.0, jaw=1.06)
    ops += hb
    det += hd
    fo, fd = face_ops(J, P)
    to, td = tricorn_ops(J)
    pel = J["pelvis"]
    coat = Skirt((pel[0], pel[1] + 0.05, 0), 2.75 * s, 1.95 * s, pel[2] + 0.7, pel[2] - 7.6 * s, config.fdm_pick(1.0, 1.2),
                 flare=0.33, open0=0.22, open1=1.12, folds=(0.2, 9), hem_amp=0.25, vent=0.0, yaw=14)
    so, sd = strongbox_ops(H, lid_top, s)
    # weapons
    rc = J[("hand", -1)]
    tgt = J[("sh", -1)] + np.array([-1.35, 0.4, 2.3]) * s  # blade laid back over the shoulder, clear of the hat brim
    r_ax = _n(tgt - (rc + _n(tgt - rc) * 1.2 * s))
    fb_r, fd_r = bk.grip_ops(rc, r_ax, (-1.0, -0.4, 0.0), config.r_haft(0.42), s=s, thumb_end=1), []
    sci = []  # the forged scimitar is applied straight to the field (goblin_scimitar.scimitar)
    lc = J[("hand", 1)]
    l_ax = _n((0.15, -0.8, 0.55))
    fb_l, fd_l = bk.grip_ops(lc, l_ax, (0.9, 0.1, 0.3), config.r_haft(0.45), s=s, thumb_end=1), []
    dag = dagger_ops(lc, l_ax, (0.95, 0.0, 0.3), blade=4.2, s=s)
    wd = np.cross(_n(np.array([0.95, 0.0, 0.3]) - l_ax * (np.array([0.95, 0.0, 0.3]) @ l_ax)), l_ax)
    g0 = lc + l_ax * 1.0 * s
    dag += tube_ops([g0 - wd * 1.7 * s + l_ax * 0.45 * s, g0 - wd * 0.6 * s, g0 + wd * 0.6 * s, g0 + wd * 1.7 * s + l_ax * 0.45 * s],
                    config.r_feature(0.3) * s, k=0.06)  # long quillons of the main-gauche
    ring_c = g0 + _n(np.cross(l_ax, wd)) * 0.9 * s
    ring = [ring_c + 0.75 * s * (math.cos(a) * _n(np.cross(l_ax, wd)) + math.sin(a) * l_ax) for a in np.linspace(0, 2 * math.pi, 11)]
    dag += tube_ops(ring, config.r_feature(0.26) * s, k=0.05)  # side ring guard
    reach = [("add", Sphere(rc + r_ax * u * s, 2.0), 0) for u in (-3.6, 4.0, 9.8)]  # room for the scimitar in the field
    allops = ops + det + fo + to + td + [("add", coat, 0)] + so + sci + dag + fb_r + fb_l + reach
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in fo:
        f.apply(q, op, k)
    f.apply(coat, "add", 0.3)
    idx = np.nonzero(np.abs(f.d) < 0.5)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(1.4, seed)
    wface = np.clip((np.linalg.norm(Pk - J["head"], axis=1) - 2.9 * s) / 0.8, 0.0, 1.0)
    f.d[idx] = (f.d[idx] + 0.05 * wface * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, q, k in det + fd:
        f.apply(q, op, k)
    bk.garment_details(f, J, back_folds=0)
    coat_details(f, J)
    from detailed.goblin_scimitar import scimitar
    scimitar(f, rc, r_ax, bk._perp(np.array([-1.0, 0.3, 0.2]), r_ax), seed, L=8.0)  # edge turned outward, flat toward the viewer
    for op, q, k in to + td + so + sd + sci + fb_r + fd_r + dag + fb_l + fd_l:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    top = f.surface_point(J["head"], (0, 0, 1))
    INFO["top"] = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def coat_details(f, J):
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    up_c, fwd_c, side_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    ch = J["chest"]
    # banded leather armour between the lapels: horizontal plate edges and stitching
    for z in np.linspace(-3.0, 1.0, 6):
        pts = surface_ring(f, ch + up_c * z * s, up_c, fwd_c, 0.0, n=7, arc=(-0.5, 0.5), t_max=6.0)
        if len(pts) > 2:
            for a, b in zip(pts[:-1], pts[1:]):
                f.add(Cone(a, b, config.r_feature(0.16 * s)), k=0.1 * s)
            for q in pts[1:-1]:
                f.sub(Sphere(q - up_c * 0.32 * s, 0.09 * s), k=0.03)
    # lapels and front edges of the coat, with buttons
    for sx in (-1, 1):
        edge = []
        for z in np.linspace(-3.8, 2.6, 11):
            w = 1.25 + 0.35 * max(0.0, z - 0.4)
            q = f.surface_point(ch + up_c * z * s + side_c * sx * w * s, fwd_c + side_c * sx * 0.35, t_max=6.0)
            if q is not None:
                edge.append((z, q))
        for (z0, a), (z1, b) in zip(edge[:-1], edge[1:]):
            wid = (0.75 if z0 < 0.4 else 1.0 + 0.5 * (z0 - 0.4)) * s
            m = (a + b) / 2
            f.add(Box(m + side_c * sx * 0.3 * wid - _n(m - ch) * 0.1 * s, np.array([0.5 * wid, config.fdm_min(0.32 * s, 0.5), 0.5 * np.linalg.norm(b - a) + 0.05]), 0.15 * s,
                      _basis(b - a, m - ch)), k=0.08 * s)
        for z, q in edge[1:7:2]:
            f.add(Sphere(q + side_c * sx * 0.55 * s + _n(q - ch) * 0.2 * s, config.r_feature(0.24 * s)), k=0.05)
    # turned-down collar behind the neck
    col = surface_ring(f, J["neck"] - up_c * 0.35 * s, up_c, -fwd_c, 0.0, n=11, arc=(-1.9, 1.9), t_max=4.5)
    add_strap(f, [q + up_c * 0.15 * s for q in col], J["neck"], 1.3 * s, config.fdm_min(0.5 * s, 1.0), closed=False, k=0.15 * s)
    # sash and belt with a large buckle
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.3]) * s)
    zp, fp = Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0])
    sash = surface_ring(f, wc + zp * 0.35 * s, zp, fp, 0.0, n=40, out=0.12)
    add_strap(f, sash, wc, 1.5 * s, config.fdm_min(0.62 * s, 1.0), k=0.15)
    belt = surface_ring(f, wc - zp * 0.55 * s, zp, fp, 0.0, n=40, out=0.1)
    add_strap(f, belt, wc, 0.7 * s, config.fdm_min(0.62 * s, 1.0), k=0.08)
    q = f.surface_point(wc - zp * 0.55 * s, fp, t_max=6.0)
    if q is not None:
        M = _basis(fp, zp)[:, [0, 2, 1]]
        f.add(Box(q + fp * 0.35 * s, np.array([0.8 * s, config.fdm_min(0.3 * s, 0.5), 0.65 * s]), 0.15 * s, M), k=0.06)  # (side, out, up)
        f.sub(Box(q + fp * 0.75 * s, np.array([0.48, 0.2, 0.34]) * s, 0.08 * s, M), k=0.04)
    # sash knot and hanging ends at the right hip
    q = f.surface_point(wc + zp * 0.35 * s, Rp @ _n((-1.0, -0.5, 0)), t_max=6.0)
    if q is not None:
        f.add(Sphere(q, 0.6 * s), k=0.2 * s)
        tt = config.fdm_pick(0.7, 1.05)
        f.add(Blade([q, q + np.array([-0.25, -0.2, -1.6]) * s, q + np.array([-0.35, -0.1, -3.0]) * s], [max(w * s, config.fdm_pick(0.0, 0.6)) for w in (0.5, 0.45, 0.4)], tt,  # FDM: ends >= 1.2 mm wide
                    Rp @ _n((-1.0, -0.5, 0))), k=0.1 * s)
    # baldric from the right shoulder to the left hip, scabbard hanging behind the left hip
    ax = Rc @ _n((0.75, 0.0, 0.66))
    bal = surface_ring(f, ch - up_c * 0.8 * s, ax, fwd_c, 0.0, n=44, out=0.15, t_max=10.0)
    add_strap(f, bal, ch, 0.85 * s, config.fdm_min(0.45 * s, 1.0), k=0.1)
    hipL = J["pelvis"] + Rp @ (np.array([3.1, 0.6, -0.3]) * s)
    sc0 = hipL + Rp @ (np.array([0.5, 0.6, 0.0]) * s)
    pts = [sc0 + np.array([0.2 * u, 1.2 * u + 1.5 * u * u, -6.5 * u]) * s for u in np.linspace(0, 1, 7)]
    for a, b in zip(pts[:-1], pts[1:]):
        f.add(Cone(a, b, config.r_haft(0.62) * s, config.r_haft(0.58) * s), k=0.05)
    f.add(Cone(pts[0] - (pts[1] - pts[0]) * 0.1, pts[0] + (pts[1] - pts[0]) * 0.7, 0.8 * s), k=0.08)  # throat
    f.add(Sphere(pts[-1], 0.7 * s), k=0.1)  # chape
    # deep cuffs with buttons; sleeve folds
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        # turned-back cuff: a band flaring a little off the sleeve toward the elbow, open at the wrist,
        # with the slit at the back (resin only) and three buttons along it
        a, b = wr + (el - wr) * 0.04, wr + (el - wr) * 0.38
        f.add(Cone(a, b, 0.86 * s, 1.06 * s), k=0.1 * s)
        u = _basis(b - a, (0, 0, 1))[:, 1]
        if not config.FDM:
            f.sub(Cone(a - (b - a) * 0.05 + u * 0.95 * s, b - (b - a) * 0.1 + u * 1.08 * s, 0.07 * s), k=0.03)  # slit
        for t in (0.25, 0.5, 0.75):
            f.add(Sphere(a + (b - a) * t + u * (0.9 + 0.16 * t) * s - _basis(b - a, (0, 0, 1))[:, 0] * 0.25 * s, config.r_feature(0.16 * s)), k=0.03)
        sleeve_folds(f, el, J[("sh", sx)], 1.1 * s, n=config.fdm_pick(2, 1), s=s, side=wr - el)  # FDM: one fold (two leave a thin ridge in the crook)
        sleeve_folds(f, J[("knee", sx)], J[("hip", sx)], 1.2 * s, n=2, s=s, side=J[("ankle", sx)] - J[("knee", sx)])


def measure_height(m):
    """Crown of the skull above the base top (the hat and plume rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bandit_captain.py",
#  "items": [
#   {"id": "detail:bandit_captain", "name": "Bandit Captain", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/bandit_captain.jpg", "hp": 65, "armor_class": 15, "challenge": 2.0, "stat_block": "Bandit Captain (SRD 5.1)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["beard", "boots", "coat", "hat", "moustache", "scar"],
#     "gear": ["baldric", "belt", "sash", "scabbard", "strongbox"],
#     "pose": ["swaggering"],
#     "race": ["human"],
#     "role": ["bandit captain"],
#     "weapons": ["dagger", "scimitar"]}}
#  ]}
# ///
