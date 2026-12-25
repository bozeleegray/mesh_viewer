"""Giant Lizard (new monster), Large, 50 mm base: a horse-sized monitor lizard climbing over a
boulder, forelegs up on the rock and head raised past its front edge, tongue flicking, body and
hind legs still on the ground behind and the long tail curving round the base.

Body: one seamless form swept along a Catmull-Rom spline with a section that changes along it
(the Crocodile's technique with a monitor's proportions): a narrow pointed head with a long neck,
a deep body, narrow hips and a long whip tail. Head: a lidded eye on each side under a brow ridge,
an ear opening behind, raised nostril rims near the snout tip, the mouth hanging slightly open (the
lower jaw turned down about the gape corner; shut on FDM), a loose throat with a fold, and a forked
tongue out of the mouth. Skin: beaded scales (a fine noise), a low dorsal crest of small conical scales
along the spine, ocelli (a raised ring round a dot) in bands across the back and tail, and a double crest
along the tail root. A heavy belly, lateral skin folds along the flanks, hip bones and a flattened tail tip.

Legs: sprawling, muscular, each an upper leg held out sideways, a bent elbow or knee with a bony
point and wrinkled skin either side (resin), and a short lower leg to a foot with five long splayed
toes and hooked claws; the forefeet grip the boulder, each toe arched to a raised knuckle and its
last joint curled down over the edge with the claw hooked into the stone; the hind feet are flat on the ground.

Base (rocky): the bedded boulder, a raided nest (two whole eggs and a broken one) and pebbles.

Engraved HP 19 (SRD 5.1 Giant Lizard).

Conventions: millimetres, Z up, the lizard faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.spinefur import spine_coords

META = {"name": "Giant Lizard", "diam": 50.0, "size": "L", "height": 14.0, "color": (126, 120, 92)}
TAGS = {"category": "monster", "race": "giant lizard", "creature_type": "beast", "role": "mount",
        "weapons": ["bite"], "gear": ["boulder"], "armor": "none",
        "features": ["beaded scales", "forked tongue", "dorsal crest", "claws", "long tail"], "pose": "climbing a boulder"}
ROCK = ((-1.0, -10.0, -1.6), (9.0, 7.8, 8.3))
CTRL = [(-2.0, -19.8, 8.0), (-1.6, -15.8, 9.0), (-1.0, -12.2, 9.6), (-0.5, -8.4, 9.3), (0.0, -3.4, 7.2),
        (0.5, 1.6, 3.8), (0.0, 5.6, 2.2), (-3.6, 10.4, 1.45), (-9.0, 12.4, 1.15), (-14.0, 10.0, 1.0),
        (-17.4, 5.0, 0.9), (-18.0, 0.0, 0.85)]
TOP = None


def catmull(ctrl, n=420):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def profile(u):
    """Half-width and half-height at u (0 snout tip, 1 tail tip)."""
    # realism pass: a blunter, deeper monitor snout (no pencil tip), the jowls swelling behind the eye
    # and a thick neck that runs straight into the shoulders
    k = np.array([(0.0, 1.05, 0.78), (0.03, 1.55, 1.1), (0.07, 2.1, 1.6), (0.1, 2.35, 1.8), (0.13, 2.0, 1.7), (0.19, 2.25, 1.8),
                  (0.28, 3.4, 2.45), (0.36, 3.55, 2.5), (0.45, 2.6, 2.0), (0.52, 2.0, 1.65), (0.7, 1.2, 1.2),
                  (0.86, 0.6, 0.85), (1.0, 0.3, 0.5)])  # detail pass: heavier jaw, deeper belly, flattened tail tip
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def frame_at(t):
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))
    z = np.cross(x, t)
    return np.stack([x, t, z], 1)


def ground_z(x, y, H):
    (cx, cy, cz), (rx, ry, rz) = ROCK
    q = 1 - ((x - cx) / rx) ** 2 - ((y - cy) / ry) ** 2
    return max(H, H + cz + rz * math.sqrt(q)) if q > 0 else H


def build(seed=19):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.12))
    rh, rf = config.r_haft, config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL])
    tang = np.gradient(pts, axis=0)
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ln = np.linalg.norm(tang[i]) * 1.8 + 0.3
        ops.append(("add", Ellipsoid(pts[i] - Rm[:, 2] * 0.2 * hh, (w, ln, hh), Rm), 0.55))
    # throat: a loose fold under the neck
    ith = int(0.12 * (len(pts) - 1))
    ops.append(("add", Ellipsoid(pts[ith] - frame_at(tang[ith])[:, 2] * 1.3, (1.3, 2.0, 0.9), frame_at(tang[ith])), 0.6))
    # belly resting low and heavy between the legs
    for ub in (0.3, 0.36, 0.42):
        ib = int(ub * (len(pts) - 1))
        Rb = frame_at(tang[ib])
        wb, hb = profile(ub)
        ops.append(("add", Ellipsoid(pts[ib] - Rb[:, 2] * hb * 0.55, (wb * 0.85, 2.4, hb * 0.6), Rb), 0.9))
    # lateral skin folds along the flanks between the legs, and the hip line
    for sx in (-1, 1):
        fold = []
        for uf in np.linspace(0.25, 0.43, 7):
            i_ = int(uf * (len(pts) - 1))
            Rf = frame_at(tang[i_])
            wf, hf = profile(uf)
            fold.append(pts[i_] + Rf[:, 0] * sx * wf * 0.93 - Rf[:, 2] * hf * 0.25)
        for a_, b_ in zip(fold[:-1], fold[1:]):
            ops.append(("add", Cone(a_, b_, 0.42), 0.35))
        ih = int(0.46 * (len(pts) - 1))
        Rhp = frame_at(tang[ih])
        ops.append(("add", Ellipsoid(pts[ih] + Rhp[:, 0] * sx * 1.4 + Rhp[:, 2] * 0.9, (1.0, 1.6, 0.8), Rhp), 0.8))  # hip bone
    # ---- legs
    legs = []
    joints = []
    for ui, front in ((0.23, True), (0.44, False)):
        i = int(ui * (len(pts) - 1))
        Rm = frame_at(tang[i])
        side_x, fwd = Rm[:, 0], Rm[:, 1]
        for sx in (-1, 1):
            hip = pts[i] + side_x * sx * profile(ui)[0] * 0.7 - Rm[:, 2] * 0.4
            foot_xy = hip + side_x * sx * (3.4 if front else 5.4) + fwd * (-1.2 if front else 1.4)
            gz = ground_z(foot_xy[0], foot_xy[1], H)
            knee = hip + side_x * sx * (2.8 if front else 3.4) + fwd * (-0.6 if front else 0.8) + np.array([0, 0, 0.8])
            ankle = np.array([foot_xy[0], foot_xy[1], gz + 0.95])
            # realism pass: heavy, muscled sprawling limbs instead of thin pipes with ball joints.
            # A shoulder or thigh mass bulges out of the body wall, the upper limb tapers to a
            # rounded elbow or knee and the forearm or shank swells with muscle before narrowing
            # to the wrist or ankle.
            r0 = 1.9 if front else 2.35
            out = _n(knee - hip)
            ops.append(("add", Ellipsoid(hip + out * r0 * 0.5 + np.array([0, 0, 0.35]), (r0 * 1.35, r0 * 1.15, r0 * 1.0),
                                         frame_at(np.array([out[1], -out[0], 0.0]) * sx + 1e-6)), 1.2))
            ops.append(("add", Cone(hip, knee, r0, r0 * 0.66), 0.9))
            ops.append(("add", Sphere(knee + np.array([0, 0, 0.1]), r0 * 0.64), 0.35))
            # detail pass: a clear elbow (pointing back) or knee (pointing forward): a bony point
            # standing out of the joint instead of a ball blended smooth
            pt_dir = _n(fwd * (1.0 if front else -1.0) + np.array([0, 0, 0.35]) + side_x * sx * 0.2)
            ops.append(("add", Ellipsoid(knee + pt_dir * r0 * 0.5, (r0 * 0.36, r0 * 0.36, r0 * 0.3)), 0.25))
            ops.append(("add", Cone(knee, ankle, r0 * 0.64, r0 * 0.4), 0.6))
            mid = knee + (ankle - knee) * 0.3
            ops.append(("add", Ellipsoid(mid, (r0 * 0.62, r0 * 0.62, r0 * 0.75), frame_at(ankle - knee)), 0.6))  # forearm / calf
            legs.append((ankle, gz, sx, front, side_x, fwd))
            joints.append((hip, knee, ankle, r0))
    tip = pts[0] - _n(tang[0]) * 0.0
    td = -_n(tang[0])  # forward out of the mouth
    f = field_from_ops(ops, h, pad=3.4)  # pad covers the tongue
    # ---- detail pass: the mouth hangs slightly open. Everything below the lip plane in front of
    # the gape corner is turned down 14 degrees about a hinge through the corner (the field is
    # resampled at the rotated points), so both jaws keep their full thickness and the gap opens
    # toward the snout tip.
    ig = int(0.095 * (len(pts) - 1))
    Rg = frame_at(tang[ig])
    gx, gfw, gz_ = Rg[:, 0], -Rg[:, 1], Rg[:, 2]  # side, forward (toward the snout), up
    pg = pts[ig] - gz_ * 0.3 * profile(u[ig])[1]
    Lh = float(np.dot(pts[0] - pg, gfw)) + 1.2
    gape = math.radians(config.fdm_pick(14.0, 0.0))  # FDM: jaws split at the lip go under 1 mm, so it stays shut
    w0 = f._window(pg - Lh - 1.0, pg + Lh + 1.0)
    i0, i1 = w0
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    X, Y, Z = np.broadcast_arrays(*f.grid(i0, i1))
    Q = np.stack([X - pg[0], Y - pg[1], Z - pg[2]], -1)
    lf, lz = Q @ gfw, Q @ gz_
    d0 = f.d[sl].copy()
    upper = np.where(lf > 0, np.maximum(d0, -lz), d0)
    sf = lf * math.cos(gape) - lz * math.sin(gape)  # the rotated-back (source) point
    sz = lf * math.sin(gape) + lz * math.cos(gape)
    src = pg + sf[..., None] * gfw + sz[..., None] * gz_ + (Q @ gx)[..., None] * gx
    dl = f.sample(src.reshape(-1, 3)).reshape(sf.shape)
    lower = np.maximum(np.maximum(dl, sz), -sf)
    f.d[sl] = np.minimum(upper, lower).astype(np.float32)
    # ---- skin (realism pass): beaded scales laid out in rows that follow the body (bumps on a grid of
    # arc-round-the-body by length-along-the-body coordinates, offset every other row), finer on
    # the head and toward the tail tip, with a faint noise so no two beads match
    n1 = Noise3(0.45, seed)
    if config.FDM:
        X, Y, Z = f.grid()
        band = np.abs(f.d) < 0.8
        f.d[band] = (f.d[band] + 0.09 * np.broadcast_to(n1(X, Y, Z), f.d.shape)[band]).astype(np.float32)
    else:
        band, j, P, arc, along, ang, r = spine_coords(f, pts, tang, 0.6)
        uu = j / (len(pts) - 1)
        p = np.interp(uu, [0.0, 0.12, 0.2, 0.5, 1.0], [0.42, 0.5, 0.62, 0.6, 0.4])  # scale pitch, mm
        row = np.floor(along / p)
        off = 0.5 * (row % 2)
        fa = along / p - row - 0.5  # -0.5..0.5 within the row
        fc = arc / p + off
        fc = fc - np.round(fc)
        bead = np.clip(1.0 - (fa * fa + fc * fc) * 3.2, 0.0, 1.0)  # domed bead, a groove between
        nz = n1(P[:, 0], P[:, 1], P[:, 2])
        f.d[band] = (f.d[band] - 0.05 * bead + 0.025 + 0.03 * nz).astype(np.float32)
    # ---- detail pass: wrinkled skin at the elbows and knees: shallow grooves ringing the limb
    # either side of the joint, each laid on the limb's measured surface radius
    for hip, knee, ankle, r0 in ([] if config.FDM else joints):  # FDM: the ridges between grooves fall under 1 mm
        for a_, b_, ts in ((hip, knee, (0.72, 0.84)), (knee, ankle, (0.12, 0.22, 0.32))):
            ax = _n(b_ - a_)
            perp = _n(np.cross(ax, (0, 0, 1.0)))
            for t_ in ts:
                c = a_ + (b_ - a_) * t_
                rs = []
                for v in (perp, -perp, _n(np.cross(ax, perp))):
                    sp = f.surface_point(c, v, t_max=r0 * 1.6)
                    if sp is not None:
                        rs.append(float(np.dot(sp - c, v)))
                if not rs:
                    continue
                f.sub(Torus(c, ax, float(np.median(rs)) + 0.05, config.fdm_pick(0.12, 0.16)), k=0.05)
    # ---- feet: five long splayed toes with hooked claws
    for ankle, gz, sx, front, side_x, fwd in legs:
        sole = np.array([ankle[0], ankle[1], gz + 0.4])
        f.add(Ellipsoid(sole, (1.2, 1.2, 0.5)), k=0.4)
        base_dir = _n(side_x * sx * 0.5 - fwd * (0.9 if front else 0.3))
        for k in range(5):
            a = math.radians(-60 + 120 * k / 4)
            d = _n(np.array([base_dir[0] * math.cos(a) - base_dir[1] * math.sin(a), base_dir[0] * math.sin(a) + base_dir[1] * math.cos(a), 0]))
            tl = 1.6 + 0.9 * math.sin(math.pi * k / 4)
            if front:
                # detail pass: the forefeet grip the rock. Each toe arches up to a raised knuckle,
                # then the last joint curls down over the edge and the claw hooks into the stone.
                p1 = sole + d * tl * 0.8
                p1[2] = ground_z(p1[0], p1[1], H) + 0.6
                f.add(Cone(sole, p1, rh(0.45), rh(0.36)), k=0.2)
                f.add(Sphere(p1, rh(0.38)), k=0.1)  # knuckle
                p2 = p1 + d * 0.7
                p2[2] = ground_z(p2[0], p2[1], H) + 0.15
                f.add(Cone(p1, p2, rh(0.34), rh(0.28)), k=0.08)
                p3 = p2 + d * 0.25
                p3[2] = ground_z(p3[0], p3[1], H) - 0.45
                f.add(Cone(p2, p3, rh(0.26), rf(0.14)), k=0.05)  # claw hooked into the rock
                continue
            p1 = sole + d * tl
            p1[2] = ground_z(p1[0], p1[1], H) + 0.3
            f.add(Cone(sole, p1, rh(0.45), rh(0.32)), k=0.2)
            p2 = p1 + d * 0.8
            p2[2] = ground_z(p2[0], p2[1], H) + 0.05
            f.add(Cone(p1, p2, rh(0.3), rf(0.14)), k=0.05)  # claw
    # ---- head: eyes under brow ridges, ear openings, nostrils, lip line, forked tongue
    ie = int(0.075 * (len(pts) - 1))
    Rh = frame_at(tang[ie])
    hx, hz = Rh[:, 0], Rh[:, 2]
    w, hh = profile(u[ie])
    for sx in (-1, 1):
        e = pts[ie] + hx * sx * (w - 0.25) + hz * 0.35
        f.add(Sphere(e, 0.55), k=0.15)  # eye
        f.add(Ellipsoid(e + hz * 0.45, (0.6, 0.8, 0.3), Rh), k=0.2)  # brow ridge
        f.sub(Sphere(e + hx * sx * 0.45, config.fdm_pick(0.18, 0.25)), k=0.02)  # pupil
        ia = int(0.11 * (len(pts) - 1))
        ra = frame_at(tang[ia])
        f.sub(Ellipsoid(pts[ia] + ra[:, 0] * sx * (profile(u[ia])[0] - 0.1), (0.3, 0.5, 0.45), ra), k=0.05)  # ear
    # tongue (realism pass): shorter and drooping in a curve, the two fork tines tapering to points.
    # Detail pass: it now comes out of the open mouth, rooted inside the gape.
    mid = gfw * math.cos(gape / 2) - gz_ * math.sin(gape / 2)
    t0 = pg + mid * (Lh * 0.55) - gz_ * 0.1
    tm = pg + mid * (Lh - 0.6) - gz_ * 0.15
    t1 = tm + td * 1.0 - hz * 0.4
    f.add(Cone(t0, tm, rh(0.32), rh(0.3)), k=0.1)
    f.add(Cone(tm, t1, rh(0.28), rh(0.26)), k=0.1)
    for sx in (-1, 1):
        f.add(Cone(t1, t1 + td * 0.55 + hx * sx * 0.35 - hz * 0.2, rh(0.24), rf(0.1)), k=0.06)
    # raised nostril rims near the snout tip (cut nostrils left islands in resin)
    i_n = int(0.012 * (len(pts) - 1))
    Rn = frame_at(tang[i_n])
    wn, hn = profile(u[i_n])
    for sx in (-1, 1):
        nc = pts[i_n] + Rn[:, 0] * sx * wn * 0.55 + Rn[:, 2] * hn * 0.7
        f.add(Torus(nc, _n(Rn[:, 0] * sx * 0.6 + Rn[:, 2] - Rn[:, 1] * 0.3), 0.32, config.fdm_pick(0.17, 0.25)), k=0.06)
    # ---- dorsal crest, double crest on the tail root, and ocelli bands
    for i in range(int(0.13 * len(pts)), int(0.7 * len(pts)), 4):
        Rm = frame_at(tang[i])
        o = pts[i]
        p = f.surface_point(o, Rm[:, 2], t_max=8.0)
        if p is None:
            continue
        ht = 0.6 * (1.0 - abs(u[i] - 0.33) * 1.4)
        if ht > 0.15:
            f.add(Cone(p - Rm[:, 2] * 0.1, p + Rm[:, 2] * ht - Rm[:, 1] * 0.1, config.fdm_pick(0.32, 0.5), rf(0.12)), k=0.08)
    for i in range(int(0.5 * len(pts)), int(0.66 * len(pts)), 4):  # double crest near the tail root
        Rm = frame_at(tang[i])
        for sx in (-1, 1):
            o = pts[i] + Rm[:, 0] * sx * 0.45
            p = f.surface_point(o, Rm[:, 2], t_max=8.0)
            if p is None:
                continue
            ht = 1.2 * (1.0 - (u[i] - 0.5) / 0.2)
            f.add(Cone(p - Rm[:, 2] * 0.1, p + (Rm[:, 2] + Rm[:, 0] * sx * 0.25) * ht - Rm[:, 1] * 0.15, config.fdm_pick(0.34, 0.5), rf(0.12)), k=0.08)
    for i in range(int(0.25 * len(pts)), int(0.82 * len(pts)), 24):  # ocelli: a raised ring round a dot, in bands across back and tail
        Rm = frame_at(tang[i])
        w, hh = profile(u[i])
        nb = 3 if u[i] < 0.5 else 2
        for x in np.linspace(-w * 0.72, w * 0.72, nb):
            o = pts[i] + Rm[:, 0] * x * 0.8
            p = f.surface_point(o, Rm[:, 2], t_max=8.0)
            if p is None:
                continue
            nrm = _n(p - (pts[i] - Rm[:, 2] * 0.2 * hh))
            rr = config.fdm_pick(0.6, 0.7) * (1.0 if u[i] < 0.6 else 0.75)
            f.add(Torus(p - nrm * 0.12, nrm, rr, config.fdm_pick(0.3, 0.34)), k=0.1)
            f.add(Sphere(p - nrm * 0.1, config.fdm_pick(0.36, 0.4)), k=0.1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    TOP = float(f.surface_point(pts[int(0.2 * len(pts))], (0, 0, 1), t_max=6.0)[2] - H)
    m_body = f.to_manifold()
    # ---- boulder, raided nest, pebbles
    (cx, cy, cz), rad = ROCK
    nrock = Noise3(2.2, seed)
    strata = lambda X, Y, Z: 0.35 * nrock(X, Y, Z) + 0.28 * np.clip(np.sin((Z + 0.35 * nrock(X * 0.5, Y * 0.5, Z)) * 2.4) * 2.0 - 0.4, -1, 1)
    gops = [("add", Displace(Ellipsoid((cx, cy, H + cz), rad), strata, 0.65), 0.0)]  # bedded boulder: ledges between strata
    # a raided nest of eggs: a ring of twigs, two whole eggs and a broken one with its shell halves
    nc = np.array([14.0, -7.0, H + 0.35])
    twig = (lambda n: (lambda X, Y, Z: 0.18 * n(X * 3, Y * 3, Z * 3)))(Noise3(0.8, seed + 3))
    gops.append(("add", Displace(Torus(nc, (0, 0, 1.0), 2.4, 0.75), twig, 0.2), 0.3))
    gops.append(("add", Ellipsoid(nc + np.array([0, 0, -0.1]), (2.2, 2.2, 0.45)), 0.3))  # nest floor
    for (dx, dy, rz) in ((-0.8, 0.5, 20), (0.7, 0.4, -30)):
        gops.append(("add", Ellipsoid(nc + np.array([dx, dy, 0.85]), (0.85, 1.2, 0.8), rot_matrix(70, 0, rz)), 0.1))  # whole eggs
    sh = nc + np.array([0.1, -1.0, 0.7])
    gops.append(("add", Ellipsoid(sh, (0.95, 0.95, 0.75)), 0.05))  # broken egg: a cup of shell
    gops.append(("sub", Ellipsoid(sh + np.array([0, 0, 0.75]), (0.7, 0.7, 0.85)), 0.05))
    gops.append(("add", Ellipsoid(sh + np.array([2.6, -1.5, -0.25]), (0.85, 0.85, 0.55), rot_matrix(160, 0, 0)), 0.05))  # cast-off cap
    gops.append(("sub", Ellipsoid(sh + np.array([2.6, -1.5, 0.35]), (0.6, 0.6, 0.6)), 0.05))
    for (x, y, r) in [(16.0, 6.0, 0.9), (-15.0, -10.0, 0.8), (6.0, 18.0, 0.7), (-5.0, 19.0, 0.6)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.11), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the shoulders above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_lizard.py",
#  "items": [
#   {"id": "detail:giant_lizard", "name": "Giant Lizard", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/giant_lizard.jpg", "hp": 19, "armor_class": 12, "challenge": 0.25, "stat_block": "Giant Lizard (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "grassland", "jungle", "ruins", "swamp", "underdark"],
#     "features": ["beaded scales", "claws", "dorsal crest", "forked tongue", "long tail"],
#     "gear": ["boulder"],
#     "pose": ["climbing a boulder"],
#     "race": ["giant lizard"],
#     "role": ["mount"],
#     "weapons": ["bite"]}}
#  ]}
# ///
