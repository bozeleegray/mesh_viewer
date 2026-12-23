"""Giant Lizard (new monster), Large, 50 mm base: a horse-sized monitor lizard climbing over a
boulder, forelegs up on the rock and head raised past its front edge, tongue flicking, body and
hind legs still on the ground behind and the long tail curving round the base.

Body: one seamless form swept along a Catmull-Rom spline with a section that changes along it
(the Crocodile's technique with a monitor's proportions): a narrow pointed head with a long neck,
a deep body, narrow hips and a long whip tail. Head: a lidded eye on each side under a brow ridge,
an ear opening behind, nostrils near the snout tip, a lip line, a loose throat with a fold, and a
long forked tongue. Skin: beaded scales (a fine noise), a low dorsal crest of small conical scales
along the spine, and rows of raised rosettes across the back (the banded pattern).

Legs: sprawling, muscular, each an upper leg held out sideways, a bent elbow or knee and a short
lower leg to a foot with five long splayed toes and hooked claws; the forefeet grip the top of the
boulder, the hind feet the ground.

Base (rocky): the boulder, a dead bird (feathered wing and legs) and pebbles.

Engraved HP 19 (SRD 5.1 Giant Lizard).

Conventions: millimetres, Z up, the lizard faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.spinefur import spine_coords

META = {"name": "Giant Lizard", "diam": 50.0, "size": "L", "height": 14.0, "color": (126, 120, 92)}
TAGS = {"category": "monster", "race": "giant lizard", "creature_type": "beast", "role": "mount",
        "weapons": ["bite"], "gear": ["boulder"], "armor": "none",
        "features": ["beaded scales", "forked tongue", "dorsal crest", "claws", "long tail"], "pose": "climbing a boulder"}
ROCK = ((-1.0, -10.0, -1.4), (8.4, 7.2, 8.0))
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
    k = np.array([(0.0, 1.0, 0.72), (0.03, 1.45, 1.0), (0.07, 1.95, 1.4), (0.1, 2.15, 1.55), (0.13, 1.85, 1.5), (0.19, 2.2, 1.75),
                  (0.28, 3.4, 2.3), (0.36, 3.5, 2.3), (0.45, 2.6, 1.9), (0.52, 2.0, 1.6), (0.7, 1.3, 1.15),
                  (0.86, 0.8, 0.75), (1.0, 0.36, 0.36)])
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
    # ---- legs
    legs = []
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
            ops.append(("add", Sphere(knee + np.array([0, 0, 0.1]), r0 * 0.64), 0.6))
            ops.append(("add", Cone(knee, ankle, r0 * 0.64, r0 * 0.4), 0.6))
            mid = knee + (ankle - knee) * 0.3
            ops.append(("add", Ellipsoid(mid, (r0 * 0.62, r0 * 0.62, r0 * 0.75), frame_at(ankle - knee)), 0.6))  # forearm / calf
            legs.append((ankle, gz, sx, front, side_x, fwd))
    tip = pts[0] - _n(tang[0]) * 0.0
    td = -_n(tang[0])  # forward out of the mouth
    f = field_from_ops(ops, h, pad=3.4)  # pad covers the tongue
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
    # ---- feet: five long splayed toes with hooked claws
    for ankle, gz, sx, front, side_x, fwd in legs:
        sole = np.array([ankle[0], ankle[1], gz + 0.4])
        f.add(Ellipsoid(sole, (1.2, 1.2, 0.5)), k=0.4)
        base_dir = _n(side_x * sx * 0.5 - fwd * (0.9 if front else 0.3))
        for k in range(5):
            a = math.radians(-60 + 120 * k / 4)
            d = _n(np.array([base_dir[0] * math.cos(a) - base_dir[1] * math.sin(a), base_dir[0] * math.sin(a) + base_dir[1] * math.cos(a), 0]))
            tl = 1.6 + 0.9 * math.sin(math.pi * k / 4)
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
        lip = []
        for i in range(1, int(0.085 * (len(pts) - 1)), 2):
            Ri = frame_at(tang[i])
            wi, hi = profile(u[i])
            lip.append(pts[i] + Ri[:, 0] * sx * (wi - 0.05) - Ri[:, 2] * 0.35 * hi)
        for p0, p1 in zip(lip[:-1], lip[1:]):
            f.sub(Cone(p0, p1, config.fdm_pick(0.12, 0.2)), k=0.02)
    t0 = pts[0] + td * 0.2 - hz * 0.2
    # tongue (realism pass): shorter and drooping in a curve, the two fork tines tapering to points
    # (it read as a straight rod with knobbed ends, lengthening the snout into a pencil)
    t1 = t0 + td * 1.0 - hz * 0.45
    tm = t0 + td * 0.55 - hz * 0.1
    f.add(Cone(t0, tm, rh(0.3), rh(0.28)), k=0.1)
    f.add(Cone(tm, t1, rh(0.28), rh(0.26)), k=0.1)
    for sx in (-1, 1):
        f.add(Cone(t1, t1 + td * 0.55 + hx * sx * 0.35 - hz * 0.2, rh(0.24), rf(0.1)), k=0.06)
    # ---- dorsal crest and rosette bands
    for i in range(int(0.13 * len(pts)), int(0.7 * len(pts)), 4):
        Rm = frame_at(tang[i])
        o = pts[i] + Rm[:, 2] * 6.0
        p = f.surface_point(o, -Rm[:, 2], t_max=8.0)
        if p is None:
            continue
        ht = 0.6 * (1.0 - abs(u[i] - 0.33) * 1.4)
        if ht > 0.15:
            f.add(Cone(p - Rm[:, 2] * 0.1, p + Rm[:, 2] * ht - Rm[:, 1] * 0.1, config.fdm_pick(0.32, 0.5), rf(0.12)), k=0.08)
    for i in range(int(0.2 * len(pts)), int(0.62 * len(pts)), 14):
        Rm = frame_at(tang[i])
        w, hh = profile(u[i])
        for x in np.linspace(-w * 0.7, w * 0.7, 4):
            o = pts[i] + Rm[:, 0] * x + Rm[:, 2] * 6.0
            p = f.surface_point(o, -Rm[:, 2], t_max=8.0)
            if p is not None:
                f.add(Ellipsoid(p, (0.5, 0.5, config.fdm_pick(0.18, 0.3)), Rm), k=0.1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    TOP = float(f.surface_point(pts[int(0.2 * len(pts))], (0, 0, 1), t_max=6.0)[2] - H)
    m_body = f.to_manifold()
    # ---- boulder, dead bird, pebbles
    (cx, cy, cz), rad = ROCK
    gops = [("add", Displace(Ellipsoid((cx, cy, H + cz), rad), (lambda n: (lambda X, Y, Z: 0.4 * n(X, Y, Z)))(Noise3(2.2, seed)), 0.5), 0.0)]
    bc = np.array([14.0, -8.0, H + 0.9])  # dead bird: body, folded wing with feather ridges, legs
    gops.append(("add", Ellipsoid(bc, (1.6, 2.4, 1.0), rot_matrix(0, 0, 30)), 0.0))
    gops.append(("add", Sphere(bc + rot_matrix(0, 0, 30) @ np.array([0, -2.6, 0.2]), 0.9), 0.3))  # head
    gops.append(("add", Cone(bc + rot_matrix(0, 0, 30) @ np.array([0, -3.4, 0.2]), bc + rot_matrix(0, 0, 30) @ np.array([0, -4.4, 0.0]), 0.35, 0.12), 0.05))  # beak
    for k in range(5):  # spread wing feathers
        a = math.radians(-20 + 14 * k)
        d = rot_matrix(0, 0, 30) @ np.array([math.cos(a), math.sin(a), 0])
        gops.append(("add", Ellipsoid(bc + d * 2.6 + np.array([0, 0, -0.3]), (2.0, 0.45, config.fdm_pick(0.3, 0.5)), rot_matrix(0, 0, 30 + math.degrees(a))), 0.2))
    for sx in (-1, 1):
        lp = bc + rot_matrix(0, 0, 30) @ np.array([sx * 0.6, 2.0, 0.4])
        gops.append(("add", Cone(lp, lp + rot_matrix(0, 0, 30) @ np.array([sx * 0.4, 1.8, 0.6]), rh(0.25)), 0.05))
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
