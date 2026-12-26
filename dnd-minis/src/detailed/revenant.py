"""Revenant, Medium, 25 mm base: a murdered man who has climbed out of his grave to find his killer.

Pose: a stride out of the burst coffin, the left foot planted on his own toppled headstone, the right still in the
grave. The right arm is levelled, one finger pointing at the murderer; the left fist grips the cut end of the
rope he was hanged with, whose noose is still round his neck. The sword that finished him is still through his
chest: the point stands out in front, the hilt behind.

Anatomy: the swept-section kit of the Ghoul (`ghoul._Seg`, `_foot`, `_head`) and the arm of the Ghast Gravecaller on
an upright human stance, with human ears in place of the pointed ones and lank hair to the shoulders. He wears what he
was buried in: a long coat torn to rags and trousers rotted away below the knee.

Base (earth): a coffin in the ground with a heaped rim of soil, two boards of its broken lid, the fallen
headstone and the gravedigger's spade.

No SRD stat block: the base carries the name only.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.ghast_gravecaller import _arm, _left_hand, _sturdy
from detailed.ghoul import _bend_out, _digit, _flap, _foot, _frame, _head, _headstone_sdf, _Seg
from detailed.imp import _n, _perp, rot_axis
from detailed.kobold import catmull
from detailed.undead import Garment, Tube

META = {"name": "Revenant", "diam": 25.0, "size": "M", "height": 24.0, "color": (142, 148, 150)}
TAGS = {"category": "monster", "race": "revenant", "creature_type": "undead", "role": "monster", "weapons": ["claws"],
        "gear": ["noose", "sword through the chest", "coffin", "headstone", "spade"], "armor": "none",
        "features": ["long hair", "open mouth", "rot", "bared ribs", "torn coat", "torn trousers", "barefoot"],
        "pose": "striding out of the grave, pointing"}
HEAD_TOP = None


def _point_hand(ops, wrist, fwd, palm_n, s=1.0):
    """Right hand with the index finger levelled, the other fingers folded into the palm and the thumb over them."""
    f = _n(fwd)
    pn = _perp(palm_n, f)
    sd = _n(np.cross(pn, f))
    bk = -pn
    M = np.stack([sd, pn, f], 1)
    pc = wrist + f * 0.75 * s
    ops.add(Ellipsoid(pc, np.array([0.7, config.fdm_pick(0.36, 0.5), 0.88]) * s, M), 0.22)
    r = config.fdm_pick(0.31, 0.5) * s
    tr = config.fdm_pick(0.12, 0.42)
    for a, spread, curl, ln in ((-1.5, 3.0, 5.0, 1.08), (-0.5, 3.0, 82.0, 0.88), (0.5, 3.0, 84.0, 0.84), (1.5, 3.0, 86.0, 0.74)):
        d = rot_axis(f, pn, a * spread)
        if curl > 50:
            d = rot_axis(d, -sd, 38.0)
        knk = pc + f * 0.7 * s + sd * a * 0.34 * s
        ops.add(Cone(wrist + f * 0.15 * s + sd * a * 0.12 * s + bk * 0.2 * s, knk + bk * 0.2 * s, tr, tr), 0.1)
        ops.add(Ellipsoid(knk + bk * 0.12 * s, np.array([0.24, 0.22, 0.26]) * s, M), 0.08)
        _digit(ops, knk, d, -sd, [ln * s, ln * 0.74 * s, ln * 0.55 * s], r, curl, (0.6 if a < -1 else 0.25) * s,
               t_curl=14.0 if a < -1 else 40.0, dorsal=bk)
    tb = pc - sd * 0.55 * s - f * 0.2 * s + pn * 0.25 * s
    _digit(ops, tb, _n(f * 0.7 - sd * 0.1 + pn * 0.6), sd, [0.7 * s, 0.5 * s], r, 30.0, 0.3 * s)


def _rope(ops, pts, r, k=0.06):
    """Laid rope along a dense point list: a core with beads spiralling round it."""
    ops.add(Tube(pts, [r] * len(pts)), k)
    for i in range(len(pts) - 1):
        t = _n(pts[i + 1] - pts[i])
        o = _perp(np.array([0.3, 0.5, 0.8]), t)
        a = 1.9 * i
        ops.add(Sphere(0.5 * (pts[i] + pts[i + 1]) + (o * math.cos(a) + np.cross(t, o) * math.sin(a)) * r * 0.45, r * 0.85), 0.05)


def build(seed=1074):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    _, H, R_top = base_dims(D)
    T = H
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 26.0), config.vox(fp(0.085, 0.092)))
    n1, n2, n3 = Noise3(0.32, seed + 1), Noise3(1.4, seed + 2), Noise3(0.16, seed + 3)

    def skin(X, Y, Z):
        return 0.025 * n3(X, Y, Z) + 0.03 * n1(X, Y, Z)

    def soil(X, Y, Z):
        return 0.14 * n2(X, Y, Z) + 0.05 * n3(X, Y, Z)

    def cloth(X, Y, Z):
        return 0.03 * n1(X, Y, Z)

    def wood(X, Y, Z):
        return 0.035 * n3(X * 0.9, Y * 0.12, Z * 0.9)

    V = lambda x, y, z: np.array([x, y, T + z], float)  # noqa: E731
    xa, za = np.array([1.0, 0, 0]), np.array([0, 0, 1.0])

    # --------------------------------------------------------------- the grave: soil heap, coffin, lid boards
    gx = -2.2
    rim = [(-1.7, 0.6), (-2.6, 5.9), (-1.6, 8.7), (1.6, 8.7), (2.6, 5.9), (1.7, 0.6)]  # coffin outline, head end at the back
    ops = OpList()
    path = catmull([np.array([gx + x * 1.42, y + (0.45 if y > 8 else 0.0), 0.0]) for x, y in rim], 5)
    for q in path:
        r = rng.uniform(0.75, 1.1)
        ops.add(Displace(Ellipsoid(V(q[0] + rng.uniform(-0.2, 0.2), q[1], 0.15), (r * 1.15, r * 1.1, r * 0.95), rot_matrix(*rng.uniform(-25, 25, 3))),
                         soil, 0.2), 0.3)
    f.apply_ops(ops.ops)
    cw = fp(0.36, 0.52)
    inner = [V(gx + x, y, 0) for x, y in rim]
    # clear the inside of the coffin, then set its sides
    f.sub(Box(V(gx, 4.7, 1.25), (1.75, 3.8, 1.2), 0.1), k=0.1)
    f.sub(Box(V(gx, 5.9, 1.25), (2.3, 1.6, 1.2), 0.1), k=0.1)
    ops = OpList()
    for a, b in zip(inner[:-1], inner[1:]):
        d = b - a
        L = float(np.linalg.norm(d))
        yaw = math.degrees(math.atan2(d[1], d[0]))
        ops.add(Displace(Box(0.5 * (a + b) + za * 0.6, (L / 2 + cw * 0.6, cw, 0.95), 0.08, rot_matrix(0, 0, yaw)), wood, 0.05), 0.03)
    f.apply_ops(ops.ops)
    # two boards of the lid thrown aside, one leaning over the rim on each side
    ops, cuts = OpList(), []
    bt = fp(0.36, 0.52)
    for c, e, R in ((V(2.75, 6.0, 1.15), (1.15, 3.3), rot_matrix(12, 42, -20)), (V(-6.6, 4.4, 1.55), (1.0, 2.6), rot_matrix(-14, -40, 16))):
        ops.add(Displace(Box(c, (e[0], e[1], bt), 0.08, R), wood, 0.05), 0.05)
        for u_ in (-0.45, 0.5):  # splintered end
            cuts.append(("sub", Box(c + R @ np.array([u_ * e[0], -e[1] - 0.2, 0]), (0.42, 0.42, 1.2), 0.0,
                                    R @ rot_matrix(0, 0, 45)), 0.03))
        ops.add(Displace(Box(c + R @ np.array([0, e[1] * 0.55, bt]), (e[0], 0.36, bt * 0.8), 0.08, R), wood, 0.05), 0.04)  # batten
        for u_ in (-0.55, 0.55):
            ops.add(Sphere(c + R @ np.array([u_ * e[0], e[1] * 0.55, bt * 1.75]), fp(0.2, 0.32)), 0.04)
    f.apply_ops(ops.ops)
    f.apply_ops(cuts)

    # --------------------------------------------------------------- his headstone, toppled forward
    SR = rot_matrix(90, 0, 0) @ rot_matrix(0, 6, 0)
    sc = V(2.3, -2.7, 0.5)
    st = 0.75
    f.add(Displace(_headstone_sdf(sc, SR, 2.7, st, 4.4), lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), k=0.15)
    S = lambda x, h, d=0.0: sc + SR @ np.array([x, 0, h]) + za * (st + d)  # noqa: E731
    if not config.FDM:
        for a, b in (((-0.0, 6.3), (0.0, 4.9)), ((-0.6, 5.9), (0.6, 5.9))):  # cross at its head
            f.sub(Cone(S(*a, 0.05), S(*b, 0.05), 0.17), k=0.05)
    f.sub(Cone(S(-2.8, 2.9, 0.12), S(-0.9, 2.2, 0.12), 0.2), k=0.05)  # crack under the heel
    f.sub(Cone(S(-0.9, 2.2, 0.12), S(-0.2, 0.2, 0.12), 0.18), k=0.05)
    ops = OpList()
    for x, y, r in ((5.0, -2.6, 0.8), (3.8, -1.7, 1.0), (1.6, -1.6, 0.9), (0.2, -2.6, 0.7), (-6.2, -4.6, 0.6), (-3.2, -7.8, 0.75), (7.6, 1.6, 0.7),
                    (-9.2, -0.4, 0.6), (-1.6, -5.0, 0.5), (8.3, -4.0, 0.5)):
        ops.add(Displace(Ellipsoid(V(x, y, 0.15), (r * 1.2, r, r * 0.8), rot_matrix(0, 0, rng.uniform(0, 180))), soil, 0.15), 0.25)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- spade, stood in the heap
    s0, s1 = V(7.3, 4.6, 0.6), V(8.1, 5.6, 10.2)
    sx_ = _n(s1 - s0)
    sR = _frame(sx_, np.array([-0.45, -1.0, 0]))
    ops = OpList()
    ops.add(Displace(Ellipsoid(V(7.3, 4.6, 0.0), (1.9, 1.7, 1.0)), soil, 0.18), 0.3)
    ops.add(Box(s0 + sx_ * 1.2, (1.15, fp(0.34, 0.52), 1.5), 0.15, sR), 0.08)
    ops.add(Cone(s0 + sx_ * 2.0, s0 + sx_ * 3.9, 0.62, 0.5), 0.12)
    ops.add(Cone(s0, s1, config.r_haft(0.45)), 0.05)
    g0, g1 = s1 - sR[:, 0] * 1.05, s1 + sR[:, 0] * 1.05
    ops.add(Cone(g0, g1, fp(0.44, 0.52)), 0.12)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- trunk
    P0, P1, P2, P3, P4 = V(0, 1.6, 12.0), V(0, 1.25, 14.2), V(0, 0.7, 16.5), V(0, 0.0, 18.7), V(0, -0.5, 19.6)
    u = _n(P3 - P1)
    b = _n(np.cross(xa, u))  # b points forward
    b = b if b[1] < 0 else -b
    M = np.stack([xa, -b, u], 1)
    ops = OpList()
    rib_c = 0.5 * (P2 + P3) + b * 0.25
    ops.add(Displace(Ellipsoid(rib_c, (2.3, 1.6, 2.45), M), skin, 0.07), 0.0)
    ops.add(Displace(Ellipsoid(P1 + b * 0.05, (1.5, 1.05, 1.8), M), skin, 0.07), 0.6)
    ops.add(Displace(Ellipsoid(P0, (1.9, 1.4, 1.35), M), skin, 0.07), 0.6)
    ops.add(Ellipsoid(P3 - u * 0.2, (2.3, 0.75, 0.6), M), 0.5)  # trapezius
    f.apply_ops(ops.ops)
    ops = OpList()
    rr = fp(0.3, 0.45)
    for z in (1.2, 0.45, -0.3, -1.05):
        s_ = math.sqrt(1 - (z / 2.5) ** 2)
        for sx in (-1, 1):
            pts = []
            for phi in np.linspace(-20, 66, 10):
                ph = math.radians(phi)
                pts.append(rib_c + xa * sx * 2.32 * s_ * math.cos(ph) + b * 1.62 * s_ * math.sin(ph) + u * (z - 0.5 * (phi + 20) / 86))
            ops.add(Tube(pts, np.linspace(rr, rr * 0.85, 10)), 0.16)
    st0, st1 = rib_c + b * 1.55 + u * 1.3, rib_c + b * 1.5 - u * 1.1
    ops.add(Cone(st0, st1, fp(0.27, 0.4)), 0.2)
    sh = {}
    for sx in (-1, 1):
        sh[sx] = P3 + xa * sx * 2.4 + b * 0.1
        ops.add(Cone(st0 + u * 0.2, sh[sx] + b * 0.2 + u * 0.15, fp(0.28, 0.42), 0.34), 0.18)
        ops.add(Ellipsoid(sh[sx] + u * 0.1, (0.65, 0.65, 0.55), M), 0.3)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- legs, trousers
    ops, segs = OpList(), []
    step = 2 * st - 0.25
    legs = {1: ((2.1, -3.1, 8.6), (2.2, -3.4, step + 1.35), (2.3, -5.4, step + 0.45), (0.12, -1.0)),
            -1: ((-1.9, 0.9, 6.4), (-2.1, 4.6, 2.1), (-2.2, 2.9, 0.45), (-0.1, -1.0))}
    for sx, (k_, a_, b_, fw) in legs.items():
        hip = P0 + xa * sx * 1.1 - u * 0.3
        knee, ankle, ball = V(*k_), V(*a_), V(*b_)
        out = _bend_out(hip, knee, ankle)
        th, sd = _n(knee - hip), _n(ankle - knee)
        rmin = fp(0.34, 0.56)
        A = _Seg(hip, knee, out, [(0.0, 1.0, 1.0, -0.05), (0.3, 0.92, 0.95, 0.06), (0.65, 0.7, 0.72, 0.04), (1.0, 0.6, 0.55, -0.02)], rmin=rmin)
        B = _Seg(knee, ankle, out, [(0.0, 0.6, 0.56, 0.0), (0.34, 0.56, 0.68, -0.18), (0.65, 0.44, 0.48, -0.08), (1.0, 0.38, 0.38, 0.0)], rmin=rmin)
        ops.add(Displace(A, skin, 0.06), 0.35)
        ops.add(Displace(B, skin, 0.05), 0.25)
        ops.add(Ellipsoid(knee + out * 0.38, (0.38, 0.24, 0.45), _frame(_n(th - sd), out)), 0.12)
        g = float(ball[2]) - 0.45
        _foot(ops, ankle, ball, (fw[0], fw[1], 0), g, -sx)
        zc = float(knee[2]) - (2.0 if sx > 0 else 1.4)

        def keep(X, Y, Z, zc=zc, kx=knee, sx=sx):
            a = np.arctan2(Y - kx[1], X - kx[0])
            return (zc + 0.42 * np.sin(4 * a + sx) + 0.18 * np.sin(7 * a) - Z) * 0.75
        segs.append(Garment([A, B], fp(0.36, 0.42), k=0.4, keep=keep))
    _sturdy(ops.ops, fp(0.2, 0.5))
    f.apply_ops(ops.ops)
    for g_ in segs:
        f.add(Displace(g_, lambda X, Y, Z: 0.1 * n2(X, Y, Z) + 0.03 * n1(X, Y, Z), 0.12), k=0.1)

    # --------------------------------------------------------------- coat: yoke, back, skirts, lapels, belt
    ops = OpList()
    ct = fp(1.1, 1.5)
    back = np.array([0, 1.0, 0])
    ctop = P3 - b * 0.95 - u * 0.2
    ops.add(Displace(_flap(ctop, xa, back, ctop[2] - (T + 4.6), 2.2, 3.6, ct, fp(0.45, 0.4), 3.2, seed + 5, cup=0.1, lean=0.2,
                           jag=fp(0.95, 0.5)), cloth, 0.03), 0.3)
    for sx in (-1, 1):
        ops.add(Displace(_flap(P0 + xa * sx * 1.75 + u * 0.3 + back * 0.3, back, xa * sx, 5.2 + 0.7 * sx, 1.2, 2.0, ct, fp(0.3, 0.25), 1.8,
                               seed + 7 + sx, cup=0.08, lean=0.2, jag=fp(0.7, 0.4)), cloth, 0.03), 0.3)
        lp = catmull([P3 + xa * sx * 1.5 - b * 0.7 + u * 0.35, P3 + xa * sx * 1.55 + b * 0.35 + u * 0.55, rib_c + xa * sx * 1.55 + b * 1.35 + u * 0.8,
                      rib_c + xa * sx * 1.75 + b * 1.15 - u * 1.1, P1 + xa * sx * 1.45 + b * 0.75 - u * 0.4, P0 + xa * sx * 1.5 + b * 0.95 + u * 0.3], 16)
        for q0, q1 in zip(lp[:-1], lp[1:]):  # open front edge of the coat
            nr = _n(0.5 * (q0 + q1) - (rib_c - b * 0.6))
            ops.add(Box(0.5 * (q0 + q1), (0.72, fp(0.3, 0.5), np.linalg.norm(q1 - q0) / 2 + 0.15), 0.12, _frame(q1 - q0, nr)), 0.1)
    belt = [P0 + u * (0.55 + 0.08 * math.sin(a)) - b * 1.5 * math.sin(a) + xa * 2.05 * math.cos(a) for a in np.linspace(0, 2 * math.pi, 97)]
    for q0, q1 in zip(belt[:-1], belt[1:]):
        ops.add(Box(0.5 * (q0 + q1), (0.5, fp(0.3, 0.5), np.linalg.norm(q1 - q0) / 2 + 0.12), 0.1, _frame(q1 - q0, 0.5 * (q0 + q1) - P0)), 0.05)
    bk_ = P0 + u * 0.55 + b * 1.72
    f.apply_ops(ops.ops)
    f.add(Box(bk_, (0.75, 0.3, 0.68), 0.12, M), k=0.05)
    f.sub(Box(bk_ + b * 0.3, (0.42, 0.18, 0.35), 0.05, M), k=0.04)

    # --------------------------------------------------------------- arms
    ops = OpList()
    eR, wR = V(-4.8, -0.9, 17.2), V(-5.6, -4.8, 19.2)
    eL, wL = V(4.7, 1.3, 15.6), V(5.2, -2.1, 13.9)
    for sx, e, w in ((-1, eR, wR), (1, eL, wL)):
        _arm(ops, sh[sx], e, w, skin, xa * sx + u * 0.6, s=1.08)
    _point_hand(ops, wR, np.array([-0.3, -1.0, 0.12]), np.array([0.25, 0, -1.0]), s=1.12)
    gf, gp = _n(np.array([0.05, -1.0, -0.25])), np.array([-1.0, 0.0, 0.0])
    _left_hand(ops, wL, gf, gp, s=1.1, spread=4.0, curl=60.0, talon=0.4, thumb_curl=40.0)
    _sturdy(ops.ops, fp(0.26, 0.5))
    f.apply_ops(ops.ops)
    for sx, e, cut in ((-1, eR, 0.72), (1, eL, 0.95)):  # torn sleeves
        ax = _n(e - sh[sx])
        L = float(np.linalg.norm(e - sh[sx])) * cut
        o1 = _perp(za, ax)
        o2 = np.cross(ax, o1)
        s_ = sh[sx]

        def keep(X, Y, Z, s_=s_, ax=ax, o1=o1, o2=o2, L=L):
            x, y, z = X - s_[0], Y - s_[1], Z - s_[2]
            a = np.arctan2(x * o2[0] + y * o2[1] + z * o2[2], x * o1[0] + y * o1[1] + z * o1[2])
            return (x * ax[0] + y * ax[1] + z * ax[2] - L - 0.28 * np.sin(3 * a + sx) - 0.1 * np.sin(6 * a)) * 0.75
        f.add(Displace(Garment([Cone(s_ - ax * 0.3, e, 0.72, 0.62)], fp(0.3, 0.38), keep=keep), lambda X, Y, Z: 0.1 * n2(X, Y, Z), 0.1), k=0.12)

    # --------------------------------------------------------------- the sword through his chest
    dv = _n(np.array([-0.38, -1.0, -0.34]))
    wv = _perp(np.array([1.0, 0, 0.7]), dv)
    bR = np.stack([wv, np.cross(dv, wv), dv], 1)
    c0 = rib_c - xa * 0.3 - u * 0.1
    pt, gd = c0 + dv * 6.6, c0 - dv * 4.1
    bw, bh = 0.78, fp(0.33, 0.52)
    L = float(np.linalg.norm(pt - gd))
    ops = OpList()
    ops.add(Box(gd + dv * (L - 2.3) / 2, (bw, bh, (L - 2.3) / 2), 0.12, bR), 0.0)
    for t0 in np.linspace(0, 1, 26)[:-1]:  # point
        ops.add(Box(pt - dv * 2.3 * (1 - t0), (max(bw * (1 - t0) ** 0.8, fp(0.3, 0.45)), bh, 0.1), 0.08, bR), 0.03)
    ops.add(Cone(gd - wv * 1.75, gd + wv * 1.75, fp(0.42, 0.52)), 0.08)
    for sg in (-1, 1):
        ops.add(Sphere(gd + wv * sg * 1.8, fp(0.54, 0.6)), 0.08)
    ge = gd - dv * 2.5
    ops.add(Cone(gd, ge, fp(0.42, 0.52)), 0.05)
    for z in np.arange(0.5, 2.3, 0.45):
        ops.add(Torus(gd - dv * z, dv, fp(0.38, 0.46), 0.14), 0.05)
    ops.add(Sphere(ge - dv * 0.35, 0.72), 0.08)
    f.apply_ops(ops.ops)
    if not config.FDM:
        for sg in (-1, 1):  # fuller on the length that stands out
            f.sub(Cone(c0 + dv * 1.9 + bR[:, 1] * sg * 0.42, pt - dv * 2.4 + bR[:, 1] * sg * 0.42, 0.18), k=0.04)

    # --------------------------------------------------------------- neck, head, hair
    hc = V(-0.15, -1.75, 22.1)
    hf = _n(np.array([-0.24, -1.0, -0.06]))
    hu = _perp(np.array([-0.07, 0, 1.0]), hf)
    hs = _n(np.cross(hf, hu))
    hs = hs if hs[0] > 0 else -hs
    Q = lambda x, y, z: hc + hs * x + hf * y + hu * z  # noqa: E731
    ops = OpList()
    ops.add(Displace(_Seg(P4 - u * 0.6, hc - hu * 0.9 - hf * 0.6, -b, [(0.0, 1.05, 0.95, 0.0), (0.5, 0.8, 0.8, 0.0), (1.0, 0.78, 0.78, 0.0)]),
                     skin, 0.05), 0.4)
    ops.add(Cone(hc - hu * 1.9, st0, 0.6, 0.5), 0.3)
    f.apply_ops(ops.ops)
    hadd, hcut, hdet = _head(hc, hf, hu, skin)
    ear = [(Q(sx * 1.25, -0.25, 0.0), Q(sx * 2.25, -1.75, 0.85)) for sx in (-1, 1)]

    def is_ear(p):
        lo, hi = p.bbox()
        c = 0.5 * (np.asarray(lo) + np.asarray(hi))
        for a, z in ear:
            t = np.clip((c - a) @ (z - a) / ((z - a) @ (z - a)), 0, 1)
            if np.linalg.norm(c - a - t * (z - a)) < 0.06:
                return True
        return False
    f.apply_ops([o for o in hadd.ops if not is_ear(o[1])])
    f.apply_ops([("sub", p, k) for _o, p, k in hcut.ops[2:]])
    if config.FDM:  # eyes, nasal bridge and tongue: a row of teeth would close the mouth
        hdet.ops = [hdet.ops[i] for i in (0, 1, 2, 13)]
    f.apply_ops(hdet.ops)
    ops = OpList()
    ops.add(Displace(Ellipsoid(Q(0, -0.78, 0.62), (1.5, 1.78, 1.5), np.stack([hs, hf, hu], 1)), cloth, 0.03), 0.12)
    n = fp(19, 12)
    wind = hs * 1.0 - hf * 0.5  # the ends stream to his left and back
    for i in range(n):  # wet locks from the parting over the temples and the back of the head, blown aside at the ends
        a = math.radians(-128 + 256 * (i + rng.uniform(-0.25, 0.25)) / (n - 1))
        sa, ca = math.sin(a), math.cos(a)
        ln = rng.uniform(2.6, 5.2)
        g = rng.uniform(0.5, 1.5) * (1.0 if sa > -0.3 else 0.45)
        j = rng.uniform(-0.3, 0.3)
        hr = fp(rng.uniform(0.3, 0.44), 0.52)
        lift = rng.uniform(0.0, 0.14)
        pts = [Q(0.45 * sa, -0.75 - 0.55 * ca, 1.92), Q((1.42 + lift) * sa, -0.72 - (1.66 + lift) * ca, 1.0),
               Q((1.56 + lift) * sa, -0.75 - (1.8 + lift) * ca, -0.6),
               Q(1.75 * sa + 0.5 * j, -0.8 - 1.95 * ca - 0.4 * j, -0.6 - 0.5 * ln) + wind * 0.25 * g,
               Q(1.8 * sa - 0.4 * j, -0.8 - 2.05 * ca + 0.5 * j, -0.6 - 0.8 * ln) + wind * 0.8 * g,
               Q(1.85 * sa + 0.6 * j, -0.85 - 2.1 * ca, -0.6 - ln) + wind * 1.7 * g]
        c = catmull(pts, 5)
        rs = [hr * (0.8 + 0.45 * math.sin(math.pi * min(t * 1.2, 1.0))) if t < 0.6 else max(hr * (1.2 - 0.6 * (t - 0.6) / 0.4), fp(0.27, 0.48))
              for t in np.linspace(0, 1, len(c))]
        ops.add(Tube(c, rs), 0.05)
    f.apply_ops(ops.ops)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 2.1 - H)

    # --------------------------------------------------------------- noose and its cut end
    ops = OpList()
    r = fp(0.34, 0.52)
    nc = P4 + u * 0.15 + b * 0.75
    ring = [nc + xa * 1.35 * math.cos(a) + b * 1.3 * math.sin(a) - u * 0.35 * math.sin(a) for a in np.linspace(0, 2 * math.pi, 30)]
    _rope(ops, ring, r)
    k0 = nc + xa * 0.85 + b * 1.25 - u * 0.3
    kd = _n(np.array([0.5, -0.45, -0.8]))
    for z in np.arange(0, 1.9, 0.44):  # hangman's coils
        ops.add(Torus(k0 + kd * z, kd, 0.36, fp(0.29, 0.4)), 0.06)
    ops.add(Cone(k0, k0 + kd * 1.8, 0.36), 0.05)
    grip = wL + gf * (1.45 * 1.1 + 0.2) + _perp(gp, gf) * 0.7
    k1 = k0 + kd * 1.8
    tail = catmull([k1, k1 + np.array([0.7, -0.5, -1.3]), grip + np.array([-0.35, 0.0, 1.5]), grip, grip + np.array([0.1, -0.1, -1.6]),
                    grip + np.array([0.35, 0.15, -3.4]), grip + np.array([0.15, 0.3, -4.8])], 7)
    _rope(ops, tail, r)
    e_ = tail[-1]
    for a in (0.3, 2.3, 4.4):  # frayed strands
        ops.add(Cone(e_, e_ + np.array([0.55 * math.cos(a), 0.55 * math.sin(a), -1.0]), fp(0.3, 0.48), fp(0.24, 0.46)), 0.05)
    f.apply_ops(ops.ops)

    f.d -= fp(0.035, 0.06)  # grow the skin a little: margin for the thinnest edges
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + f.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/revenant.py",
#  "items": [
#   {"id": "detail:revenant", "name": "Revenant", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/revenant.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["forest", "ruins", "shadowfell", "swamp", "tomb", "urban"],
#     "features": ["bared ribs", "barefoot", "long hair", "open mouth", "rot", "torn coat", "torn trousers"],
#     "gear": ["coffin", "headstone", "noose", "spade", "sword through the chest"],
#     "pose": ["striding out of the grave, pointing"],
#     "race": ["revenant"],
#     "role": ["monster"],
#     "weapons": ["claws"]}}
#  ]}
# ///
