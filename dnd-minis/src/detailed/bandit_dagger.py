"""Bandit (daggers) (#56), Medium, 25 mm base: a masked bandit in a low knife-fighter's crouch, left
foot forward, a dagger raised in the right hand and a second dagger held reversed, low, in the left.

Deep hood with a ragged peak and the face visible inside it; a cloth mask over the nose and lower face
with draping folds. Leather jerkin with a laced front, stitched seams and a split skirt; a belt with a
buckle and three belt pouches (flaps, buttons); a bandolier from the right shoulder to the left hip
carrying three sheathed throwing knives; laced leather bracers; trousers; turned-down boots.

Conventions: millimetres, Z up, the bandit faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _basis, _n
from detailed.human import (Diff, Skirt, Union, add_ring, add_strap, sleeve_folds, dagger_ops, grip_wrap, solve_pose,
                            surface_ring, torso_ops)
from detailed import bandit_kit as bk

META = {"name": "Bandit (daggers)", "diam": 25.0, "size": "M", "height": 31.0, "color": (150, 136, 118)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "bandit",
        "weapons": ["dagger", "throwing knife"], "gear": ["bandolier", "belt pouches", "belt"], "armor": "leather",
        "features": ["hood", "mask", "boots"], "pose": "crouching"}
INFO = {}
CROWN = 30.6  # skull crown above the base top; the hood peak rises about 1 mm higher


def pose(H):
    s = 1.17
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.9, 0.0), "pelvis_rot": (13, 0, -8), "chest_rot": (8, 0, 10),
         "head_rot": (-31, 4, -6),
         "ankle": {1: (3.4, -3.0, za), -1: (-3.5, 3.6, za)},
         "toe": {1: (0.3, -1.0, 0), -1: (-0.55, -0.85, 0)},
         "knee_pole": {1: (0.35, -1.0, 0.1), -1: (-0.45, -1.0, 0.0)},
         "hand": {-1: (-3.2, -6.0, H + 19.6), 1: (3.9, -4.4, H + 14.6)},
         "elbow_pole": {-1: (-0.7, 0.5, -0.6), 1: (0.8, 0.5, -0.2)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.9, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def hood_ops(J):
    """Cloth hood: two panels sewn along a centre-back seam, sitting close over the skull and sagging
    behind it into a soft, drooping peak; a rolled hem round the face opening; a cowl that drapes over
    the shoulders and dips to a point on the chest and the back; folds radiating from the opening and
    hanging from the peak."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up_w = np.array([0, 0, 1.0])
    Rc, sc = J["Rc"], J["s"]
    fw = R @ np.array([0, -1.0, 0])
    fw = _n(fw - up_w * (fw @ up_w))  # facing direction, horizontal
    hc = J["head"]
    # slack cloth gathers into a soft point that falls back over the crown and lies down the back of the
    # hood under its own weight, rather than standing off the skull as a stub
    peak_mid = hc - fw * 2.45 * s + up_w * 0.45 * s
    peak_tip = hc - fw * 2.75 * s - up_w * 1.25 * s
    outer = Union([E((0, 0.45, 0.15), (2.3, 2.4, 2.3)),  # loose over the skull, rounder and shallower (not an egg)
                   Cone(hc - fw * 1.2 * s + up_w * 1.2 * s, peak_mid, 1.3 * s, 0.75 * s),  # gathered cloth behind the crown
                   Cone(peak_mid, peak_tip, 0.75 * s, config.fdm_pick(0.34, 0.5) * s),  # the point, draped down the back
                   Cone(hc - fw * 0.55 * s + up_w * 0.2 * s, J["neck"] - fw * 0.35 * s - up_w * 1.2 * sc, 2.2 * s, 2.42 * sc),  # sides fall to the shoulders (no egg-shaped column)
                   Ellipsoid(J["neck"] + Rc @ (np.array([0, 0.35, 0.2]) * sc), np.array([3.35, 2.75, 1.25]) * sc, Rc)],  # cowl on the shoulders
                  k=0.9 * s)
    opening = Union([E((0, -2.4, -0.62), (1.6, 1.9, 1.95)),
                     Cone(P((0, -2.7, -1.6)), P((0, -3.4, -4.2)), 1.3 * s, 1.7 * s)], k=0.4 * s)  # open at the throat
    ops = [("add", Diff(outer, opening, 0.18 * s), 0.3)]
    det = []
    # rolled hem round the face opening
    # the rim lies where the opening ellipsoid meets the outer shell: sample it by bisection along y
    rim = []
    for a in np.radians(np.arange(-100, 101, 10)):
        x, z = 1.5 * math.sin(a), -0.62 + 1.85 * math.cos(a)
        lo_, hi_ = -4.0, 2.0
        for _ in range(30):  # find y where the opening surface is
            m = 0.5 * (lo_ + hi_)
            v = (x / 1.6) ** 2 + ((m + 2.4) / 1.9) ** 2 + ((z + 0.62) / 1.95) ** 2 - 1.0
            if v < 0:
                lo_ = m
            else:
                hi_ = m
        rim.append(P((x * 1.02, lo_ + 0.05, z)))
    for a, b in zip(rim[:-1], rim[1:]):
        det.append(("add", Cone(a, b, config.fdm_pick(config.r_feature(0.14 * s), 0.6)), 0.1 * s))
    # centre-back seam over the crown to the peak
    seam = [P((0, 0.45 + 2.38 * math.sin(t), 0.15 + 2.28 * math.cos(t))) for t in np.linspace(0.1, 0.75, 6)] + [hc - fw * 1.6 * s + up_w * 1.85 * s, peak_mid - fw * 0.7 * s, peak_tip - fw * 0.28 * s]
    for a, b in zip(seam[:-1], seam[1:]):
        det.append(("add", Cone(a, b, config.r_feature(0.13 * s)), 0.06 * s))
    # hanging folds round the cowl
    for k, ang in enumerate(range(-150, 181, 30)):
        ar = math.radians(ang)
        d = Rc @ np.array([math.sin(ar), -math.cos(ar), 0.0])
        c0 = J["neck"] + Rc @ (np.array([0, 0.35, 0.2]) * sc)
        ridge = k % 2
        p0 = c0 + d * (2.55 if ridge else 2.3) * sc + Rc @ np.array([0, 0, 0.35 if ridge else 0.9]) * sc  # ridges start on the cowl, not as knobs on the hood
        p1 = c0 + d * 3.2 * sc - Rc @ np.array([0, 0, 0.6]) * sc
        det.append(("add" if ridge else "sub", Cone(p0, p1, 0.06 * s if ridge else 0.08 * s, 0.13 * s if ridge else 0.15 * s), 0.12 * s))
    # folds sagging from the peak
    # (projected onto the skull shell so they run along the cloth instead of tunnelling into it)
    def shell(w, out=0.03):
        q = R.T @ (np.asarray(w, float) - hc) / s - np.array([0, 0.45, 0.15])
        q = q / np.linalg.norm(q / np.array([2.3, 2.4, 2.3]))
        return P(q * (1 + out / 2.4) + np.array([0, 0.45, 0.15]))
    side = np.cross(fw, up_w)
    for sx in ((-1, 1) if not config.FDM else ()):  # resin only: narrow grooves measure as thin walls at FDM size
        a = [shell(hc + up_w * 1.9 * s - fw * 0.4 * s + side * sx * 0.9 * s), shell(hc + up_w * 1.2 * s - fw * 1.6 * s + side * sx * 1.1 * s),
             peak_mid + side * sx * 0.6 * s + up_w * 0.2 * s]
        for p0, p1 in zip(a[:-1], a[1:]):
            det.append(("sub", Cone(p0, p1, 0.1 * s, 0.07 * s), 0.06 * s))
        b = [shell(hc - fw * 0.9 * s + side * sx * 2.2 * s + up_w * 0.4 * s), shell(hc - fw * 1.4 * s + side * sx * 2.2 * s - up_w * 0.9 * s)]
        det.append(("sub", Cone(b[0], b[1], 0.11 * s, 0.08 * s), 0.08 * s))
    return ops, det


def hood_folds(f, J):
    """Soft folds radiating back from the face opening over the crown and down the sides. Traced on the
    built hood surface (outermost crossing), so each groove has an even shallow depth along its length
    instead of tunnelling in and out of the cloth. Resin only: they would thin the hood below the FDM
    minimum beside the opening."""
    if config.FDM:
        return
    s, R = J["hs"], J["Rh"]
    C = J["head"] + R @ (np.array([0, 0.45, 0.15]) * s)
    for a in (-72, -46, -20, 8, 34, 60):
        ar = math.radians(a)
        pts = []
        for u in np.linspace(0.28, 1.0, 5):
            dl = np.array([math.sin(ar) * 0.95, -0.6 + 1.25 * u, math.cos(ar) * 0.95])
            q = f.surface_point(C, R @ dl, t_max=5.0 * s)
            if q is not None:
                pts.append(q + R @ _n(dl) * 0.03)
        for i, (p0, p1) in enumerate(zip(pts[:-1], pts[1:])):
            r = (0.12 - 0.02 * i) * s
            f.sub(Cone(p0, p1, r, max(r - 0.02 * s, 0.05 * s)), k=0.1 * s)


def build(seed=56):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.095)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    ops, det = [], []
    ops += torso_ops(J)
    ops += bk.torso_extra_ops(J)
    ops += bk.garment_ops(J)
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=1.12)
        ops += bk.leg_ops(J, sx)
        b, d = bk.boot_ops(J, sx, ground=g, top=0.42, sole_fdm=0.3)
        ops += b
        det += d
    hb, hd, P = bk.head_ops(J, masked=True)
    ops += hb
    det += hd
    mo, md = bk.mask_ops(J, P)
    hood, hood_det = hood_ops(J)
    # jerkin skirt: flared, split at the front
    pel = J["pelvis"]
    skirt = Skirt((pel[0], pel[1] - 0.15, 0), 3.2 * s, 2.35 * s, pel[2] + 0.9, pel[2] - 2.9 * s, config.fdm_pick(0.85, 1.1),
                  flare=0.16, open0=0.05, open1=0.16, folds=(0.12, 12), hem_amp=0.12, vent=0.0, yaw=-8)
    # hands and daggers
    rh_c = J[("hand", -1)]
    r_ax = _n((-0.1, -0.72, 0.68))
    fb_r, fd_r = bk.grip_ops(rh_c, r_ax, (-0.8, 0.1, 0.5), config.r_haft(0.45), s=s, thumb_end=1), []
    dag_r = dagger_ops(rh_c, r_ax, (-0.9, 0.0, 0.3), blade=3.9, s=s)
    lh_c = J[("hand", 1)]
    l_ax = _n((0.15, 0.05, -1.0))  # reverse grip: blade points down along the forearm side
    fb_l, fd_l = bk.grip_ops(lh_c, l_ax, (0.85, 0.2, 0.2), config.r_haft(0.45), s=s, thumb_end=-1), []
    dag_l = dagger_ops(lh_c, l_ax, (0.2, -1.0, 0.0), blade=3.6, s=s)
    allops = ops + det + mo + md + hood + [("add", skirt, 0)] + fb_r + fb_l + dag_r + dag_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.25)
    # cloth texture: soft low-frequency undulation in a band round the surface (not on the face)
    idx = np.nonzero(np.abs(f.d) < 0.5)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(1.4, seed)
    wface = np.clip((np.linalg.norm(Pk - J["head"], axis=1) - 2.9 * s) / 0.8, 0.0, 1.0)
    f.d[idx] = (f.d[idx] + 0.05 * wface * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, q, k in det:
        f.apply(q, op, k)
    for op, q, k in mo + md:
        f.apply(q, op, k)
    for op, q, k in hood + hood_det:
        f.apply(q, op, k)
    hood_folds(f, J)
    bk.garment_details(f, J)
    jerkin_details(f, J, seed)
    for op, q, k in fb_r + fd_r + fb_l + fd_l + dag_r + dag_l:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    top = f.surface_point(J["head"], (0, 0, 1))
    INFO["top"] = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def jerkin_details(f, J, seed):
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # belt at the waist, buckle at the front
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.35]) * s)
    belt = surface_ring(f, wc, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4 * s, n=40, out=0.12)
    add_strap(f, belt, wc, 0.85 * s, config.fdm_min(0.4 * s, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        fp = Rp @ np.array([0, -1.0, 0])
        f.add(Box(front + fp * 0.25 * s, np.array([0.62 * s, config.fdm_min(0.22 * s, 0.5), 0.55 * s]), 0.12 * s, _basis(fp, Rp @ np.array([0, 0, 1.0]))[:, [0, 2, 1]]), k=0.08)
        f.sub(Box(front + fp * 0.45 * s, np.array([0.36, 0.2, 0.3]) * s, 0.06 * s, _basis(fp, Rp @ np.array([0, 0, 1.0]))[:, [0, 2, 1]]), k=0.04)
        f.add(Cone(front + fp * 0.4 * s - Rp @ np.array([0.3, 0, 0]) * s, front + fp * 0.4 * s + Rp @ np.array([0.1, 0, 0]) * s, 0.09 * s), k=0.03)
    # belt pouches: left hip, right hip, back
    for ang in (62, -70, 160):
        a = math.radians(ang)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(wc - Rp @ np.array([0, 0, 0.9]) * s, d, t_max=8.0)
        if q is None:
            continue
        M = _basis(d, Rp @ np.array([0, 0, 1.0]))  # columns: side, up, out
        c = q + d * 0.45 * s
        f.add(Box(c, np.array([0.78, 0.95, 0.55]) * s, 0.35 * s, M), k=0.15)  # pouch body
        f.add(Box(c + M[:, 1] * 0.55 * s + d * 0.12 * s, np.array([0.85, 0.42, 0.5]) * s, 0.25 * s, M), k=0.06)  # flap
        f.sub(Cone(c + M[:, 1] * 0.13 * s + d * 0.62 * s - M[:, 0] * 0.8 * s, c + M[:, 1] * 0.13 * s + d * 0.62 * s + M[:, 0] * 0.8 * s, 0.06 * s), k=0.04)
        f.add(Sphere(c + M[:, 1] * 0.25 * s + d * 0.62 * s, config.r_feature(0.17 * s)), k=0.04)  # button
    # bandolier: right shoulder to left hip, front and back
    ax = Rc @ _n((0.72, 0.0, 0.7))
    strap = surface_ring(f, J["chest"] - up_c * 0.6 * s, ax, Rc @ np.array([0, -1.0, 0]), 0.3, n=48, out=0.05, t_max=10.0)
    add_strap(f, strap, J["chest"], 1.1 * s, config.fdm_min(0.36 * s, 1.0), k=0.1)
    # three sheathed throwing knives on the front of the strap, hilts up
    fr = [q for q in strap if (q - J["chest"]) @ fwd_c > 0.8 * s]
    fr.sort(key=lambda q: q @ up_c)
    if len(fr) >= 6:
        for q in (fr[len(fr) // 4], fr[len(fr) // 2], fr[3 * len(fr) // 4]):
            out = _n(q - J["chest"] - up_c * ((q - J["chest"]) @ up_c))
            dirv = _n(up_c * 0.9 - Rc @ np.array([0.5, 0, 0]))
            c = q + out * 0.3 * s
            f.add(Box(c - dirv * 0.4 * s, np.array([0.3 * s, config.fdm_min(0.22 * s, 0.5), 0.8 * s]), 0.12 * s, _basis(dirv, out)), k=0.06)  # sheath
            f.add(Cone(c + dirv * 0.45 * s, c + dirv * 1.35 * s, config.r_feature(0.22) * s), k=0.05)  # hilt
            f.add(Sphere(c + dirv * 1.45 * s, config.r_feature(0.27) * s), k=0.04)  # pommel
    # laced front: crossing laces up the chest
    lc = [J["chest"] + Rc @ (np.array([0, 0, z]) * s) for z in (-2.2, -1.4, -0.6, 0.2, 1.0)]
    pts = []
    for i, c0 in enumerate(lc):
        q = f.surface_point(c0, fwd_c, t_max=6.0)
        if q is not None:
            pts.append(q)
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        sd = Rc @ np.array([0.38, 0, 0]) * s
        f.add(Cone(a - sd, b + sd, config.r_feature(0.13 * s)), k=0.04)
        f.add(Cone(a + sd, b - sd, config.r_feature(0.13 * s)), k=0.04)
    # jerkin collar and the edges of its front opening
    collar = surface_ring(f, J["neck"] - up_c * 0.2 * s, up_c, fwd_c, 0.3, n=28, out=0.0, t_max=4.0)
    add_ring(f, collar, config.r_feature(0.3 * s), k=0.15)
    for sx in (-1, 1):
        pts = []
        for z in np.linspace(-3.4, 2.2, 9):
            c0 = J["chest"] + Rc @ (np.array([sx * 0.75 * (1 - 0.1 * z), 0, z]) * s)
            q = f.surface_point(c0, fwd_c, t_max=6.0)
            if q is not None:
                pts.append(q)
        for a, b in zip(pts[:-1], pts[1:]):
            f.add(Cone(a, b, config.r_feature(0.17 * s)), k=0.1)
    # sleeve folds at the elbows, trouser folds behind the knees and at the hips
    for sx in (-1, 1):
        sleeve_folds(f, J[("elbow", sx)], J[("sh", sx)], 0.98 * s, n=2, s=s, side=J[("wrist", sx)] - J[("elbow", sx)])
        sleeve_folds(f, J[("knee", sx)], J[("hip", sx)], 1.2 * s, n=2, s=s, side=J[("ankle", sx)] - J[("knee", sx)])
    # stitched seams down the sides of the jerkin
    for sx in (-1, 1):
        for z in np.linspace(-2.4, 1.6, 9):
            c0 = J["chest"] + Rc @ (np.array([0, 0.2, z]) * s)
            q = f.surface_point(c0, Rc @ np.array([sx, 0.15, 0]), t_max=6.0)
            if q is not None:
                f.sub(Sphere(q, 0.1 * s), k=0.03)
    # bracers: laced leather cuffs on both forearms
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        a, b = wr + (el - wr) * 0.08, wr + (el - wr) * 0.62
        f.add(Cone(a, b, 0.86 * s, 0.98 * s), k=0.06)
        u, v, w = (_basis(b - a, (0, 0, 1))[:, i] for i in range(3))
        for t in np.linspace(0.15, 0.85, 4):
            c0 = a + (b - a) * t
            f.sub(Cone(c0 + v * 0.95 * s - u * 0.25 * s, c0 + v * 0.95 * s + u * 0.25 * s, 0.07 * s), k=0.03)
        for t in (0.02, 0.98):
            f.add(Cone(a + (b - a) * (t - 0.02), a + (b - a) * (t + 0.02), (0.92 + 0.12 * t) * s), k=0.04)


def measure_height(m):
    """Crown of the skull above the base top (the hood peak rises about 1 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bandit_dagger.py",
#  "items": [
#   {"id": "detail:bandit_dagger", "name": "Bandit (daggers)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/bandit_dagger.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)", "engraved": "HP 11 (Bandit)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["boots", "hood", "mask"],
#     "gear": ["bandolier", "belt", "belt pouches"],
#     "pose": ["crouching"],
#     "race": ["human"],
#     "role": ["bandit"],
#     "weapons": ["dagger", "throwing knife"]}}
#  ]}
# ///
