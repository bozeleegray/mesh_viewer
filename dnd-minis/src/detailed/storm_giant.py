"""Storm Giant, Huge, on the 50 mm Large base (#1163): a sea-king standing on a rock in the surf, calling down the
lightning he is about to throw, his greatsword planted beside him and a fishing boat tossed at his feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), broad, heavily muscled.
- Head: stern brow, crown of wave-shaped points, long hair and beard streaming downwind (to his left) in locks.
- Bare muscled chest and arms, stepped shoulder plates, a belt with a round clasp,
  two rows of studded straps over a pleated kilt, bracers, greaves with knee caps.
- Cape held by two brooches, filled by the same wind as the hair.
- Right hand raised round a jagged thunderbolt with side forks; left hand on the grip of a planted greatsword with a
  fuller.

Base: ledged rock, a choppy sea, a wave curling over behind his right leg with claws of foam, and the lapstrake boat
of `umibozu` with its boatman, for scale.

FDM: thicker bolt, blade, cape and lock tips, surfaces grown by 0.12 mm, fewer foam claws; strand grooves left out.

Name, size, hit points, sword and thunderbolt from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.arms import Plate
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.frost_giant import _hull
from detailed.ghoul import _flap
from detailed.human import arm_ops, boot_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.thunderbird import _bolt
from detailed.umibozu import _boat
from detailed.undead import Tube, spline

META = {"name": "Storm Giant", "diam": 50.0, "size": "L", "height": 46.0, "color": (96, 122, 150)}
TAGS = {"category": "monster", "race": "storm giant", "creature_type": "giant", "role": "sea king",
        "weapons": ["greatsword", "thunderbolt"], "gear": ["crown", "cape", "belt", "shoulder plates", "bracers", "greaves"],
        "armor": "mixed",
        "features": ["streaming beard", "streaming hair", "lightning", "breaking wave", "sea rock", "fishing boat"],
        "pose": "standing on a rock, thunderbolt raised in the right hand, left hand on a planted greatsword"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])
WIND = _n(np.array([1.0, 0.32, 0.0]))


def _cape(top, w0, w1, L, t, amp, sweep, lift, lean):
    """Cape hanging from `top`, blown toward +x: the sheet shifts sideways with depth, its lee edge rides up, and
    the pipe folds run down along the direction it streams in."""
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        v = top[2] - Z
        vv = np.clip(v / L, 0, 1.1)
        u = X - top[0] - sweep * vv ** 1.6
        hw = w0 + (w1 - w0) * vv
        q = u / hw
        a = amp * (0.15 + 0.85 * vv)
        ph = 7.6 * q + 1.4 * np.sin(1.7 * vv + 0.6) + 0.4
        surf = lean * v + 3.0 * vv ** 2 * np.clip(q + 0.3, 0, 2) + a * (np.sin(ph) + 0.3 * np.sin(2.3 * ph + 1)) - 0.02 * u * u * (1 - vv)
        slope = np.sqrt(1 + (a * 7.6 / hw * np.cos(ph)) ** 2 + (1.6 * sweep / L * vv ** 0.6 * a * 7.6 / hw * np.cos(ph)) ** 2 + 0.1)
        slab = np.abs(Y - top[1] - surf) / slope - t * 0.5
        hem = L - lift * np.clip(q * 0.5 + 0.5, 0, 1) ** 1.5 + 0.5 * np.sin(5 * q + 1)
        side = (np.abs(u) - hw) / math.sqrt(1 + (1.6 * sweep / L) ** 2)
        r = t * 0.45
        q1, q2 = slab + r, np.maximum(side, np.maximum(-v, (v - hem) * 0.9)) + r
        d = np.sqrt(np.maximum(q1, 0) ** 2 + np.maximum(q2, 0) ** 2) + np.minimum(np.maximum(q1, q2), 0) - r
        return d * 0.85
    lo = np.array([top[0] - w1 - 1, top[1] - 4, top[2] - L - 2])
    hi = np.array([top[0] + w1 + sweep + 2, top[1] + lean * L + 9, top[2] + 1])
    return Func(fn, lo, hi)


def build(seed=1163):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(0.165)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)
    gR, gL = 4.2, 6.0  # rock under the right and left foot
    pose = dict(scale=1.5, pelvis=(0.0, 1.8, Z(25.2)), pelvis_rot=(2, 0, 4), chest_rot=(-3, 5, -8),
                head_rot=(8, -3, 0), head_scale=1.08, span_mul=1.2, arm_mul=1.1, leg_mul=1.02,
                ankle={-1: (-6.2, 4.4, Z(gR + 2.1)), 1: (5.6, -3.4, Z(gL + 2.1))},
                knee_pole={-1: (-0.4, -1.0, 0.0), 1: (0.3, -1.0, 0.1)}, toe={-1: (-0.55, -1, 0), 1: (0.25, -1, 0)},
                hand={-1: (-15.6, -3.0, Z(47.0)), 1: (14.6, -8.4, Z(27.0))},
                elbow_pole={-1: (-1.0, 0.2, -0.7), 1: (1.0, 0.7, -0.2)})
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    Ec = lambda q, r, M=None: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc if M is None else Rc @ M)  # noqa: E731

    f = Field((-R - 0.5, -R - 0.5, H - 0.7), (R + 0.5, R + 0.5, Z(68.0)), h)

    # ---- torso, bare-chested
    ops = torso_ops(J, belly=0.1, chest_mul=1.2)
    for sx in (-1, 1):
        ops += leg_ops(J, sx, trouser=1.12)
    ops.append(("add", Ec((0, 0.9, 2.6), (2.6, 1.6, 1.6)), 1.0))
    for sx in (-1, 1):
        ops += [("add", Ec((sx * 1.6, -1.62, 0.95), (1.75, 0.85, 1.25), rot_matrix(0, sx * 12, 0)), 0.6),
                ("add", Ec((sx * 3.1, -0.2, -0.6), (0.9, 1.6, 2.2)), 0.6)]
        for i, (z, rz) in enumerate(((-0.95, 0.62), (-2.05, 0.6), (-3.1, 0.6))):
            ops.append(("add", Ec((sx * 0.8, -1.88 + 0.05 * i, z), (0.8, 0.55, rz)), 0.35))
        for i in range(3):  # serratus
            ops.append(("add", Ec((sx * (2.55 - 0.1 * i), -1.45, -0.6 - 0.85 * i), (0.75, 0.45, 0.36), rot_matrix(0, sx * 28, 0)), 0.4))
    f.apply_ops(ops)
    f.sub(Tube([Pc((0, -3.2, 2.1)), Pc((0, -3.05, -0.1)), Pc((0, -2.75, -3.6))], [0.45, 0.55, 0.35]), k=0.4)


    # ---- bare arms
    ao = OpList()
    ao.ops += arm_ops(J, -1, sleeve=1.16) + arm_ops(J, 1, sleeve=1.16)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        fr = _n(np.cross(np.cross(ax, _n(wr - el)), ax))
        M = np.stack([np.cross(fr, ax), fr, ax], 1)
        ln = float(np.linalg.norm(el - sh))
        ao.add(Ellipsoid(sh + ax * ln * 0.56 + fr * 0.95, (1.4, 1.4, 2.7), M), 0.22)
        ao.add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.95 + M[:, 0] * 0.55, (1.1, 1.1, 2.9), M), 0.22)
        ao.add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.95 - M[:, 0] * 0.6, (1.1, 1.1, 2.6), M), 0.22)
        ao.add(Sphere(el - fr * 0.55 + ax * 0.2, 1.05), 0.3)
        fa = _n(wr - el)
        Mf = np.stack([_n(np.cross(fr, fa)), _n(fr - fa * (fr @ fa)), fa], 1)
        for o in (-0.75, 0.75):
            ao.add(Ellipsoid(el + fa * 2.6 + Mf[:, 0] * o, (1.05, 1.35, 2.5), Mf), 0.25)
    f.apply_ops(ao.ops)

    # ---- shoulder plates: three lames stepping down the arm
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(np.array([sx * 0.8, 0.0, 1.0]))
        cx = _n(ax * 0.55 + np.array([sx * 0.5, 0, -0.25]))
        M = _basis(cx, out)
        for i in range(3):
            c = sh + out * 0.3 + cx * (2.5 - 1.55 * i)
            f.add(Ellipsoid(c, (2.7 + 0.42 * i, 2.45 + 0.5 * i, 1.7 + 0.25 * i), M), k=0.03)
            rim = [c + M @ np.array([(2.68 + 0.42 * i) * math.cos(a), (2.43 + 0.5 * i) * math.sin(a), 0.3]) for a in np.linspace(-0.35, math.pi + 0.35, 24)]
            f.add(Tube(rim, [fp(0.24, 0.4)] * 24), k=0.05)

    # ---- kilt and two rows of straps
    zb = Pp((0, 0, 0.6))
    for row, (n, L_, w, off, th) in enumerate(((13, 9.6, 1.7, -0.35, 1.2), (15, 6.6, 0.98, 0.35, 1.05), (15, 3.6, 0.98, 0.85, 1.0))):
        for k in range(n):
            a = 2 * math.pi * (k + 0.5 * (row != 1)) / n + math.radians(4)
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            p = f.surface_point(zb, d, t_max=6.0) if row == 0 else None
            if row == 0:
                if p is None:
                    continue
                f.add(_flap(p + d * off, np.cross(d, UP), d, L_, w, 2.35, fp(th, 1.35), 0.28, 2.0, seed + k,
                            lean=0.2 + 0.16 * max(0, -d[1]), jag=0.15), k=0.2)
                continue
            r0 = 1.0 / math.hypot(math.sin(a) / 4.75, math.cos(a) / 3.75) + off
            lean = 0.27 + 0.16 * max(0, -d[1])
            dn = _n(-UP + d * lean)
            top = np.array([zb[0], zb[1], zb[2] + 0.6]) + d * r0
            M = _basis(dn, d)
            f.add(Box(top + dn * L_ * 0.5, (w, fp(0.55, 0.7), L_ * 0.5), 0.25, M), k=0.03)
            for q in ((L_ - 0.95, 0.5), (L_ * 0.5, 0.36)) if row == 1 else ((L_ - 0.9, 0.46),):
                f.add(Sphere(top + dn * q[0] + d * fp(0.55, 0.7), q[1]), k=0.05)

    # ---- greaves over boots
    for sx, g in ((-1, gR), (1, gL)):
        bo, bd = boot_ops({**J, "s": 1.2 * s}, sx, cuff=False, top=0.8, ground=Z(g - 0.05))
        f.apply_ops(bo)
        if not fdm:
            f.apply_ops(bd[:1])
        an, kn = J[("ankle", sx)], J[("knee", sx)]
        ax = _n(kn - an)
        t = _n(J[("toe", sx)])
        t = _n(t - ax * (t @ ax))
        ln = float(np.linalg.norm(kn - an))
        f.add(Cone(an + ax * 1.2, an + ax * ln * 0.74, 1.62, 2.12), k=0.1)
        f.add(Cone(an + ax * 1.0 + t * 1.2, an + ax * ln * 0.78 + t * 1.45, 0.75, 1.0), k=0.35)  # shin ridge
        f.add(Torus(an + ax * 0.9, ax, 1.62, 0.42), k=0.08)
        f.add(Torus(an + ax * ln * 0.78, ax, 2.15, 0.45), k=0.08)
        f.add(Ellipsoid(kn + t * 0.75, np.array([1.85, 1.35, 1.95]), _basis(ax, t)), k=0.08)
        f.add(Cone(kn + t * 1.75 - ax * 1.3, kn + t * 1.75 + ax * 1.3, 0.5), k=0.3)
        hp = J[("hip", sx)]  # thigh muscles
        tx = _n(hp - kn)
        tf = _n(t - tx * (t @ tx))
        ts = np.cross(tx, tf)
        for a, b, z, l_ in ((0.75, 1.15, 0.3, 3.0), (0.85, -1.1, 0.26, 2.6), (1.35, 0.0, 0.5, 4.2)):
            f.add(Ellipsoid(kn + (hp - kn) * z + tf * a + ts * b, (1.05, 1.0, l_), _basis(tx, tf)), k=0.35)

    # ---- belt and clasp
    bc = Pp((0, 0, 1.15))
    ring = [bc + Rp @ np.array([4.55 * math.sin(a), -3.7 * math.cos(a), 0]) for a in np.linspace(0, 2 * math.pi, 49)]
    for dz, r_ in ((-0.7, 0.62), (0.0, 0.8), (0.7, 0.62)):
        f.add(Tube([p + UP * dz for p in ring], [r_] * 49), k=0.08)
    f.add(Ellipsoid(bc, (4.7, 3.85, 1.5), Rp), k=0.3)
    fw = _n(Rp @ np.array([0, -1.0, 0]))
    bp = ring[0]
    f.add(Cone(bp - fw * 0.3, bp + fw * 0.35, 1.6), k=0.05)
    f.add(Torus(bp + fw * 1.7, fw, 1.55, 0.4), k=0.08)
    sd = np.cross(fw, UP)
    Q = [bp + fw * 1.95 + (sd * math.cos(a) + UP * math.sin(a)) * (0.95 - 0.12 * a) for a in np.linspace(0, 7.5, 30)]
    f.add(Tube(Q, [0.33] * 30), k=0.05)

    # ---- bracers
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        ln = float(np.linalg.norm(wr - el))
        a_, b_ = el + ax * ln * 0.4, el + ax * ln * 0.92
        f.add(Cone(a_, b_, 1.85, 1.45), k=0.0)
        for t, r_ in ((0.0, 1.95), (0.5, 1.72), (1.0, 1.52)):
            f.add(Torus(a_ + (b_ - a_) * t, ax, r_, 0.4), k=0.08)
        e1 = _n(np.cross(ax, (0.2, 0.3, 1.0)))
        e2 = np.cross(ax, e1)
        for t, r_ in ((0.25, 1.85), (0.75, 1.62)):
            for i in range(8):
                a = 2 * math.pi * i / 8
                f.add(Sphere(a_ + (b_ - a_) * t + (e1 * math.cos(a) + e2 * math.sin(a)) * r_, 0.34), k=0.04)

    # ---- cape and brooches
    ct = Pc((0, 2.0, 2.7))
    f.add(_cape(ct, 5.4, 7.6, 25.5, fp(1.4, 2.1), 0.85, 6.5, 6.5, 0.16), k=0.35)
    for sx in (-1, 1):
        a, b = Pc((sx * 2.6, -1.0, 2.75)), ct + np.array([sx * 3.8, 0.1, -0.7])
        f.add(Tube(spline([a, Pc((sx * 2.9, 0.4, 3.45)), b], 6), [0.95] * 13), k=0.4)
        d = _n(Rc @ np.array([sx * 0.25, -1.0, 0.35]))
        f.add(Cone(a, a + d * 0.6, 1.25, 1.15), k=0.06)
        f.add(Torus(a + d * 1.45, d, 0.95, 0.32), k=0.06)
        f.add(Sphere(a + d * 1.35, 0.6), k=0.06)

    # ---- greatsword, point in the rock, the left hand round its grip
    hl = J[("hand", 1)]
    tip = np.array([12.4, -11.2, Z(2.0)])
    ax = _n(hl - tip)
    Lg = float(np.linalg.norm(hl - tip))
    nn = _n(np.array([-0.25, -1.0, 0]) - ax * (np.array([-0.25, -1.0, 0]) @ ax))
    wd = np.cross(nn, ax)
    Lb = Lg - 3.4
    poly = [(0, 0), (3.0, -1.35), (Lb * 0.6, -1.5), (Lb, -1.75), (Lb, 1.75), (Lb * 0.6, 1.5), (3.0, 1.35)]
    f.add(Plate(tip, ax, wd, poly, fp(1.2, 1.6), te=fp(0.4, 1.1), bevel=1.0, edge_mask=[True, True, True, False, True, True, True], rr=0.06), k=0.0)
    g = tip + ax * Lb
    if not fdm:
        for sg in (-1, 1):
            o = nn * sg * 0.72
            f.sub(Cone(g + o - ax * 1.2, tip + o + ax * 9.0, 0.3, 0.2), k=0.05)
    q = [g + ax * 0.5 + wd * x - ax * 0.05 * x * x for x in np.linspace(-3.9, 3.9, 13)]
    f.add(Tube(q, [0.72] + [0.6] * 11 + [0.72]), k=0.06)
    for e in (q[0], q[-1]):
        f.add(Sphere(e, 0.95), k=0.08)
    f.add(Ellipsoid(g + ax * 0.45, (1.5, 1.05, 1.05), np.stack([wd, nn, ax], 1)), k=0.1)
    pm = hl + ax * 3.4
    f.add(Cone(g, pm, 0.75), k=0.05)
    f.add(Sphere(pm + ax * 0.4, 1.25), k=0.12)
    f.add(Torus(pm - ax * 0.7, ax, 0.85, 0.35), k=0.06)
    f.add(Cone(pm + ax * 1.3, pm + ax * 1.9, 0.6, 0.45), k=0.1)
    f.add(Cone(J[("wrist", 1)], hl + _n(J[("wrist", 1)] - hl) * 0.8, 0.85 * s, 0.72 * s), k=0.4)
    fb, fd = fist_ops(hl, ax, _n(J[("elbow", 1)] - hl) * -0.4 + np.array([1.0, 0.1, 0.2]), s=1.62, rh=0.8)
    f.apply_ops(fb + fd)

    # ---- thunderbolt in the raised right hand
    hr = J[("hand", -1)]
    bx = _n(np.array([0.16, -0.12, 1.0]))
    sdw = _n(np.array([1.0, 0.0, -0.16]))
    flat = _n(np.cross(sdw, bx))
    B = lambda a, b: hr + bx * a + sdw * b  # noqa: E731
    up_ = [B(-1.5, 0), B(3.6, 0.2), B(7.0, 2.6), B(8.6, -0.9), B(13.0, 2.0), B(14.4, -0.6), B(19.0, 1.4)]
    dn_ = [B(1.5, 0), B(-3.4, -0.2), B(-6.2, -2.3), B(-7.6, 0.7), B(-11.0, -1.4), B(-12.2, 0.6), B(-16.0, -0.8)]
    wmin = fp(0.36, 0.62)
    f.add(_bolt(up_, [1.0, 1.35, 1.35, 1.25, 1.05, 0.9, wmin], flat, flare=(1.1, 0.9)), k=0.04)
    f.add(_bolt(dn_, [1.0, 1.3, 1.3, 1.15, 0.95, 0.8, wmin], flat, flare=(1.1, 0.9)), k=0.04)
    for a, b, w in ((B(6.8, 2.3), [B(9.2, 4.6), B(9.6, 3.5), B(12.4, 5.8)], 0.85), (B(9.0, -0.6), [B(11.0, -3.0), B(11.6, -1.9), B(14.6, -4.0)], 0.8),
                    (B(-6.0, -2.1), [B(-8.4, -4.2), B(-8.8, -3.1), B(-11.0, -4.8)], 0.8)):
        f.add(_bolt([a] + b, [w, w * 0.95, w * 0.8, wmin], flat, flare=(1.1, 0.9)), k=0.04)
    f.add(Cone(B(-1.6, 0), B(1.6, 0), 0.85), k=0.1)
    f.add(Cone(J[("wrist", -1)], hr + _n(J[("wrist", -1)] - hr) * 0.8, 0.85 * s, 0.72 * s), k=0.4)
    fb, fd = fist_ops(hr, bx, _n(hr - J[("elbow", -1)]) * 0.3 + np.array([-1.0, 0.25, 0.1]), s=1.62, rh=0.85)
    f.apply_ops(fb + fd)

    # ---- head
    f.apply_ops([("add", E((0, 0.2, 0.1), (1.95, 2.2, 2.2)), 0.35), ("add", E((0, -0.75, -1.15), (1.62, 1.5, 1.6)), 0.7),
                 ("add", E((0, -1.75, 0.5), (1.45, 0.6, 0.4)), 0.35)])
    for sx in (-1, 1):
        f.add(E((sx * 1.05, -1.72, -0.55), (0.6, 0.6, 0.4)), k=0.3)
        f.sub(E((sx * 0.74, -2.34, 0.0), (0.5, 0.5, 0.34)), k=0.14)
        f.add(Sphere(P((sx * 0.72, -1.84, -0.02)), 0.34 * hs), k=0.03)
        f.add(E((sx * 0.72, -2.08, 0.26), (0.52, 0.22, 0.14), rot_matrix(0, sx * 14, 0)), k=0.07)
        f.add(E((sx * 0.72, -2.06, -0.3), (0.46, 0.2, 0.12)), k=0.07)
        f.add(Tube(spline([P((sx * 0.28, -2.42, 0.42)), P((sx * 0.85, -2.4, 0.72)), P((sx * 1.6, -1.85, 0.66))], 4), np.linspace(0.46, 0.32, 9).tolist()), k=0.1)
    f.add(Cone(P((0, -2.1, 0.25)), P((0, -2.78, -0.65)), 0.3 * hs, 0.4 * hs), k=0.16)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.4, -2.42, -0.75)), 0.3 * hs), k=0.12)
    f.add(E((0, -2.15, -1.72), (0.66, 0.35, 0.22)), k=0.1)
    f.sub(Cone(P((-0.55, -2.5, -1.47)), P((0.55, -2.5, -1.47)), 0.15 * hs), k=0.08)

    strand = lambda X, Y, Zz: 0.1 * nz(X * 0.7, Y * 2.0, Zz * 2.0)  # noqa: E731

    def lock(pts, r0, r1, r2, k=0.08):
        Q = spline(pts, 5)
        w = np.interp(np.linspace(0, 1, len(Q)), [0, 0.35, 1], [r0, r1, fp(r2, max(r2, 0.52))])
        f.add(Displace(Tube(Q, w.tolist(), exact=True), strand, 0.12), k=k)

    # hair: a cap combed back from the crown, then locks streaming downwind
    f.add(Displace(E((0, 0.5, 0.45), (2.15, 2.25, 2.15)), lambda X, Y, Zz: 0.12 * np.sin(4.2 * (X - J["head"][0])), 0.15), k=0.1)
    for j in range(24):
        a = math.radians(-118 + 236 * (j % 12 + 0.5 * (j // 12)) / 11.5)
        c, sn = math.cos(a), math.sin(a)
        z0 = 0.5 - 1.3 * (j // 12)
        r1 = P((2.05 * sn, 0.4 + 2.15 * c, z0))
        o = _n(np.array([sn, c, 0.0]))
        ln = rng.uniform(6.0, 8.5) + 1.5 * max(0, sn)
        w = _n(WIND * (0.75 + 0.25 * sn) + o * 0.35 + np.array([0, 0.25, 0]))
        wav = rng.uniform(-0.6, 0.6)
        lock([r1, r1 + o * 0.75 + w * ln * 0.18 - UP * ln * 0.2, r1 + o * 0.7 + w * ln * 0.48 - UP * (ln * 0.46 + wav),
              r1 + o * 0.6 + w * ln * 0.78 - UP * (ln * 0.5 - wav), r1 + o * 0.6 + w * ln * 1.05 - UP * (ln * 0.62 - 1.2)], 0.72, 0.85, 0.32)
    # beard in three layers, blown the same way and curling at the ends
    for row, (nb, y0, z0, ln0) in enumerate(((11, -1.15, -1.35, 6.0), (9, -1.6, -1.95, 8.2), (6, -1.85, -2.4, 9.4))):
        locks = []
        for j in range(nb):
            u = -1 + 2 * j / (nb - 1)
            p = P((1.7 * u * (1 - 0.22 * row), y0 + 0.95 * u * u, z0 + 0.85 * u * u))
            o = _n(Rh @ np.array([u * 0.7, -1.0, -0.2]))
            ln = ln0 * rng.uniform(0.85, 1.12)
            bow = rng.uniform(-0.3, 0.3)
            pts = [p, p + o * 0.8 - UP * ln * 0.25 + WIND * 0.1, p + o * 1.0 - UP * ln * 0.55 + WIND * (ln * 0.12 + bow),
                   p + o * 0.9 - UP * ln * 0.82 + WIND * ln * 0.34, p + o * 1.0 - UP * ln * 0.9 + WIND * ln * 0.6]
            for i in range(1, 5):  # lies on whatever is under it: the chest, or the layer before
                q = f.surface_point((pts[i][0], J["chest"][1], pts[i][2]), (0, -1.0, 0), t_max=12.0)
                if q is not None:
                    pts[i][1] = min(pts[i][1], q[1] - (0.3 if i < 4 else 0.7))
            locks.append(pts)
        for pts in locks:
            lock(pts, 0.7, 0.92, 0.32, k=0.04)
            if not fdm:  # strand grooves down the front of each lock
                Q = np.array(spline(pts[1:], 6))
                for x in (-0.38, 0.32):
                    G = [q + np.array([x, 0, 0]) for q in Q[:-3]]
                    G = [q for q in (f.surface_point(g + np.array([0, 0.4, 0]), (0, -1.0, 0), t_max=2.5) for g in G) if q is not None]
                    if len(G) > 4:
                        y = np.convolve(np.pad([q[1] for q in G], 2, mode="edge"), np.ones(5) / 5, "valid")  # even depth
                        G = [np.array([q[0], y_, q[2]]) for q, y_ in zip(G, y)]
                        f.sub(Tube(G, [0.17] * len(G)), k=0.08)
    for sx in (-1, 1):  # moustache
        lock([P((sx * 0.12, -2.5, -1.12)), P((sx * 0.85, -2.45, -1.4)), P((sx * 1.4, -2.2, -2.1)), P((sx * 1.5 + 0.35, -2.25, -3.0))], 0.42, 0.56, 0.3, k=0.06)

    # ---- crown: a band and nine points that curl like wave crests
    cn = Rh @ _n(np.array([0, 0.12, 1.0]))
    e1, e2 = Rh @ np.array([1.0, 0, 0]), np.cross(cn, Rh @ np.array([1.0, 0, 0]))
    cc = P((0, 0.3, 1.15))
    rr_ = lambda a, k_=1.0: (e1 * 2.2 * math.sin(a) - e2 * 2.42 * math.cos(a)) * hs * k_  # noqa: E731
    band = [cc + rr_(a) for a in np.linspace(0, 2 * math.pi, 41)]
    for dz, r_ in ((-0.45, 0.36), (0, 0.5), (0.45, 0.36)):
        f.add(Tube([p + cn * dz for p in band], [r_] * 41), k=0.06)
    for i in range(9):
        a = 2 * math.pi * i / 9
        d = _n(rr_(a))
        tn = _n(np.cross(cn, d))
        L_ = 4.3 if i == 0 else 3.2 + 0.4 * (i % 2)
        b = cc + rr_(a) + cn * 0.3
        f.add(Tube(spline([b, b + cn * L_ * 0.5 + d * 0.35, b + cn * L_ + d * 0.55 + tn * 0.45], 4), np.linspace(0.85, fp(0.32, 0.52), 9).tolist(), exact=True), k=0.12)
        f.add(Sphere(b + d * 0.42, 0.42 if i else 0.62), k=0.04)
    HEAD_TOP = float((cc + cn * 4.6)[2] - H)

    # ---- rock
    crag = lambda X, Y, Zz: 0.2 * nz(X * 0.7, Y * 0.7, Zz * 0.9) + 0.07 * nz(X * 2.2, Y * 2.2, Zz * 2.2)  # noqa: E731
    for (x, y, rx, ry, zt, n) in ((-6.8, 2.2, 6.0, 8.2, gR, 11), (6.6, -5.8, 6.2, 8.4, gL, 12), (12.8, -10.6, 4.4, 4.6, 4.0, 9),
                                  (1.0, 5.0, 8.0, 7.0, 3.0, 10), (15.6, 2.5, 4.2, 5.0, 3.4, 9), (9.5, 11.5, 4.5, 3.8, 2.8, 8), (18.6, -3.8, 2.3, 2.6, 2.3, 8)):
        ns, ds = [UP, (0.12, -0.3, 1.0), (-0.25, 0.15, 1.0)], [zt, zt * 1.0 + 0.7, zt + 0.8]
        for i in range(n):
            a = 2 * math.pi * i / n + rng.uniform(-0.2, 0.2)
            ns.append((math.cos(a), math.sin(a), rng.uniform(0.1, 0.6)))
            ds.append(1.0 / math.hypot(math.cos(a) / rx, math.sin(a) / ry) * rng.uniform(0.92, 1.08))
        f.add(Displace(_hull((x, y, Z(0)), ns, ds, max(rx, ry) + 4), crag, 0.3), k=0.15)

    # ---- boat, heeling on the swell
    u_ = _n(np.array([0.8, -0.42, 0.2]))
    w_ = _n(np.array([-0.2, 0.28, 1.0]) - u_ * (np.array([-0.2, 0.28, 1.0]) @ u_))
    M = np.stack([u_, np.cross(w_, u_), w_], 1)
    f.apply_ops(_boat(np.array([-7.2, -14.4, Z(3.3)]), M))

    # ---- sea
    n1, n2 = Noise2(7.0, seed + 1), Noise2(2.2, seed + 2)

    def sea_z(X, Y):
        w = 2.6 * n1(X, Y)
        c1 = 1 - np.abs(np.sin(0.36 * X + 0.2 * Y + w))
        c2 = 1 - np.abs(np.sin(-0.24 * X + 0.47 * Y + 0.8 * w + 1.0))
        rim = np.clip((np.sqrt(X * X + Y * Y) - 20.0) / 4.0, 0, 1)
        return Z(0.7) + fp(1.0, 0.7) * (1.0 * c1 ** fp(2, 1) + 0.65 * c2 ** fp(2, 1) + 0.16 * n2(X, Y)) * (1 - 0.45 * rim) - 1.0 * rim
    f.add(Func(lambda X, Y, Zz: (Zz - sea_z(X, Y)) * 0.72, (-R, -R, H - 0.6), (R, R, Z(3.2))), k=0.3)

    # breaking wave round the back right of the rock: a sheet that leans in and curls over at the crest
    th0, half = math.radians(158), math.radians(58)
    R0, HW = 19.6, 12.5

    def prof(th):  # peak toward the front, a long shoulder falling away behind him
        q = ((th - th0 + np.pi) % (2 * np.pi) - np.pi) / half
        q = np.where(q > 0.25, (q - 0.25) / 0.75, (q - 0.25) / 1.25)
        return np.clip(1 - np.abs(q) ** 1.7, 0, 1) * (1 + 0.07 * np.sin(11 * th) + 0.05 * np.sin(23 * th + 1))

    curl = lambda hh: np.clip(hh / 10.0, 0.12, 1.0)  # noqa: E731  (the lip reaches in less where the wave is low)
    cen = lambda q, hh: -5.4 * curl(hh) * q ** 2.6 + 0.4  # noqa: E731

    nb = Noise2(1.6, seed + 9)

    def wave(X, Y, Zz):
        X, Y, Zz = np.broadcast_arrays(X, Y, Zz)
        th, r = np.arctan2(Y, X), np.sqrt(X * X + Y * Y)
        hh = 0.5 + HW * prof(th)
        b = Zz - Z(0.5)
        q = np.clip(b / hh, 0, 1)
        t = 2.9 * (1 - q) ** 0.8 + fp(0.8, 1.15)
        sk = 21 * th + 5.0 * q + 2.2 * nb(th * 9, q * 2.0)
        rib = (0.26 * np.sin(sk) + 0.16 * np.sin(2.3 * sk + 2)) * np.clip(hh / 4, 0, 1) * (0.35 + 0.65 * q)
        sl = np.sqrt(1 + (14.0 * curl(hh) * q ** 1.6 / np.maximum(hh, 1)) ** 2)
        d = (np.abs(r - R0 - cen(q, hh)) - t - rib) / sl
        return smax(d, (b - hh), 0.8) * 0.75
    f.add(Func(wave, (-R, -R, H - 0.6), (R, R, Z(HW + 2))), k=0.6)
    foam = OpList()  # the lip breaks into forked claws of foam of uneven length
    for i, th in enumerate(np.linspace(th0 - half * 0.9, th0 + half * 0.9, 27)):
        th = th + rng.uniform(-0.02, 0.02)
        pr = float(prof(th))
        e_ = np.array([math.cos(th), math.sin(th), 0])
        if pr < fp(0.18, 0.62):
            continue
        sc = 0.4 + 0.6 * pr
        c = e_ * (R0 + float(cen(1.0, 0.5 + HW * pr)) + 0.7) + UP * Z(0.1 + HW * pr)
        tn = np.array([-e_[1], e_[0], 0])
        ln = rng.uniform(1.4, 4.4) * sc
        for sg in (-1, 1) if not fdm else (1,):
            t_ = tn * (sg * rng.uniform(0.2, 0.75) * ln * 0.5)
            k_ = ln * (1.0 if sg > 0 else rng.uniform(0.5, 0.85))
            Q = spline([c + e_ * 1.0 - UP * 0.4, c - e_ * k_ * 0.35 + UP * 0.25 + t_ * 0.3, c - e_ * k_ * 0.8 - UP * k_ * 0.15 + t_ * 0.7,
                        c - e_ * k_ * 0.95 - UP * k_ * 0.55 + t_, c - e_ * k_ * 0.7 - UP * k_ * 0.85 + t_ * 1.1], 4)
            foam.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 1], [0.95 * sc, 0.8 * sc + 0.05, fp(0.32, 0.62)]).tolist(), exact=True), 0.3)
    f.apply_ops(foam.ops)
    # foam where the sea meets rock
    for (x, y, rx, ry) in ((-6.8, 2.2, 6.6, 8.8), (6.6, -5.8, 6.6, 8.8), (12.8, -10.6, 5.0, 5.2), (15.6, 2.5, 4.8, 5.6)):
        for a in np.arange(0, 2 * math.pi, 0.2):
            c = np.array([x + rx * math.cos(a), y + ry * math.sin(a), 0])
            if np.hypot(c[0], c[1]) < R_top - 1.5:
                c[2] = float(sea_z(c[0], c[1])) - 0.05
                f.add(Sphere(c + rng.uniform(-0.3, 0.3, 3), rng.uniform(0.6, 0.95)), k=0.45)

    if fdm:  # every surface a little fuller, as the catalog's FDM builds do (humanoid.FDM_GROW)
        f.d -= 0.12

    # ---- clip to the base
    X, Y, Zg = f.grid()
    low = np.clip((Zg - Z(6.0)) / 6.0, 0, 1)
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.3) - 0.6 * low).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        keep = [p_ for p_ in parts if p_.volume() > 0.5 and p_.bounding_box()[2] < H]
        print("dropped", [(round(p_.volume(), 2), [round(v, 1) for v in p_.bounding_box()]) for p_ in parts if p_ not in keep])
        m = keep[0]
        for p_ in keep[1:]:
            m = m + p_
    return bevel_base(D) + m


def measure_height(m):
    """Top of the crown above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/storm_giant.py",
#  "items": [
#   {"id": "detail:storm_giant", "name": "Storm Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/storm_giant.jpg", "hp": 230, "armor_class": 16, "challenge": 13.0, "stat_block": "Storm Giant (SRD 5.1)", "engraved": "HP 230",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning", "lightning", "slashing"],
#     "environment": ["coast", "water"],
#     "features": ["breaking wave", "fishing boat", "lightning", "sea rock", "streaming beard", "streaming hair"],
#     "gear": ["belt", "bracers", "cape", "crown", "greaves", "shoulder plates"],
#     "immunity": ["lightning", "thunder"],
#     "pose": ["standing on a rock, thunderbolt raised in the right hand, left hand on a planted greatsword"],
#     "race": ["storm giant"],
#     "resistance": ["cold"],
#     "role": ["sea king"],
#     "weapons": ["greatsword", "thunderbolt"]}}
#  ]}
# ///
