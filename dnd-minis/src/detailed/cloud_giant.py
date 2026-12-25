"""Cloud Giant, Huge, on the 50 mm Large base (#1114): a noble of the high peaks coming down the broken marble stair of
a castle in the clouds, thunderous mace in the right hand, a small thundercloud gathering over the open left palm.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), tall and long-limbed.
- Head: clean-shaven, brows drawn, a rayed circlet with a gem, earrings, long hair streaming in the wind.
- Dress: a pleated tunic with short sleeves, a long robe open over the left leg with cords and a running wave along the
  hem, a broad jewelled collar, a sash with a scroll buckle and two flying tails, a cape held by round brooches with a
  cloud and bolt embroidered on the back.
- Bare arms with armbands and chased bracers; sandals with crossed thongs.
- Mace: seven flanges with waisted edges, collars, a spike, a bound grip and a ball pommel.
- Thundercloud: billows with scrolled curls; lightning runs from it to the bracer and forks out over the fingers.

Base: two curved marble steps, cracked and chipped, a broken fluted column, and a bank of cloud that rolls over the
rim and up to meet the hem of the cape, which rests in it.

FDM: thicker cloth, lightning, flanges and lock tips; the finest grooves left out.

Name, size, hit points, mace and thundercloud from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, the giant faces -Y, x > 0 is the left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed import bandit_kit as bk
from detailed.assassin import Sheet
from detailed.canine import _basis, _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import Blade, add_strap, arm_ops, fist_ops, leg_ops, solve_pose, surface_ring, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Cloud Giant", "diam": 50.0, "size": "L", "height": 48.0, "color": (176, 186, 204)}
TAGS = {"category": "monster", "race": "cloud giant", "creature_type": "giant", "role": "brute",
        "weapons": ["mace"], "gear": ["circlet", "cape", "robe", "jewelled collar", "bracers", "sandals"],
        "armor": "none",
        "features": ["thundercloud", "lightning", "cloud bank", "marble steps", "broken column", "flowing hair"],
        "pose": "coming down marble steps, mace raised at the right side, a thundercloud over the open left hand"}
INFO = {}
UP = np.array([0, 0, 1.0])
V = lambda *a: np.array(a, float)  # noqa: E731
STEP1, STEP2 = 2.8, 5.6  # tops of the two steps above the base


def _curl(c, r, axis, up, a0, turns, w, spread=1.05):
    """A scroll on a billow: a spiral that lies on the sphere (c, r) round `axis`, tapering to its eye."""
    M = _basis(axis, up)
    Q, W = [], []
    for t in np.linspace(0, 1, int(16 * turns) + 2):
        rho = spread * (1 - t) ** 0.85 + 0.12
        a = a0 + 2 * math.pi * turns * t
        d = M[:, 2] * math.cos(rho) + (M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)) * math.sin(rho)
        Q.append(np.asarray(c, float) + d * (r + 0.05))
        W.append(w * (0.75 + 0.35 * math.sin(math.pi * min(1.0, t * 1.3))))
    return Tube(Q, W)


def _strip(path, side, w0, w1, wave, n=60, m=26):
    """Grid for a ribbon of cloth along `path`, half width w0 -> w1 along `side`, with a lengthwise fold."""
    Q = np.array(spline(path, n // (len(path) - 1)))
    v = np.linspace(0, 1, len(Q))[:, None, None]
    u = np.linspace(-1, 1, m)[None, :, None]
    T = np.gradient(Q, axis=0)
    N = np.cross(T, side)
    N /= np.linalg.norm(N, axis=1, keepdims=True) + 1e-9
    return Q[:, None] + side * u * (w0 + (w1 - w0) * v) + N[:, None] * wave * np.sin(2.6 * u + 5.0 * v)


def build(seed=1114):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(0.18)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)
    sole = 0.5
    pose = dict(scale=1.56, pelvis=(0.2, 0.2, Z(27.7)), pelvis_rot=(-2, 0, 8), chest_rot=(-3, 3, -14), head_rot=(9, 0, 14),
                head_scale=1.06, span_mul=1.1, arm_mul=1.08, leg_mul=1.02,
                ankle={-1: (-3.7, 5.4, Z(STEP2 + sole + 1.9)), 1: (4.4, -4.8, Z(STEP1 + sole + 1.9))},
                knee_pole={-1: (-0.3, -1.0, 0.0), 1: (0.25, -1.0, 0.1)}, toe={-1: (-0.55, -1, 0), 1: (0.2, -1, 0)},
                hand={-1: (-13.4, -6.0, Z(28.6)), 1: (12.2, -9.6, Z(34.4))},
                elbow_pole={-1: (-0.8, 0.6, -0.7), 1: (0.9, 0.3, -1.0)})
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    INFO["reach"] = {str(k): round(float(np.linalg.norm(J[k] - np.asarray(pose[k[0]][k[1]]))), 2) for k in (("ankle", 1), ("ankle", -1), ("hand", 1), ("hand", -1))}
    INFO["crown"] = float(J["crown"][2] - H)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    fwd_c, up_c = Rc @ V(0, -1, 0), Rc @ UP
    f = Field((-R - 0.5, -R - 0.5, H - 0.7), (R + 0.5, R + 0.5, Z(57.0)), h)

    # ---- torso in a pleated tunic, legs
    ops = torso_ops(J, chest_mul=1.08)
    ops.append(("add", Ellipsoid(Pc((0, -0.3, -0.4)), V(3.1, 2.4, 3.0) * s, Rc), 1.2))  # cloth over the hollows
    for sx in (-1, 1):
        ops += leg_ops(J, sx, trouser=1.04)
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 0.9)
    W = f.lo + f.h * np.stack(idx, 1)
    q = (W - J["chest"]) @ Rc / s
    qp = (W - J["pelvis"]) @ Rp / s
    nk = np.linalg.norm(W - (J["neck"] - up_c * 0.35 * s), axis=1) / s
    ph = np.arctan2(q[:, 0], -q[:, 1]) * 17 + 0.5 * np.sin(1.3 * q[:, 2])  # pleats from the collar to the sash
    pl = 0.34 * (np.abs(np.sin(0.5 * ph)) ** 0.7 - 0.6)
    m = np.clip((qp[:, 2] - 1.2) / 0.5, 0, 1) * np.clip((nk - 3.4) / 0.2, 0, 1) * np.clip((4.6 - np.abs(q[:, 0])) / 0.4, 0, 1)
    collar = np.clip((3.35 - nk) / 0.1, 0, 1) * np.clip((nk - 1.55) / 0.1, 0, 1)  # broad collar: three raised bands
    band = np.maximum.reduce([np.clip(1.6 - np.abs(nk - c) / 0.13, 0, 1) for c in (1.75, 2.45, 3.2)])
    ray = np.clip(1.4 - np.abs(((np.arctan2(q[:, 0], -q[:, 1]) * 11 / math.pi) % 1.0) - 0.5) * 6.0, 0, 1)
    rel = collar * (0.45 + 0.35 * np.maximum(band, fp(0.75, 0.0) * ray))
    f.d[idx] = (f.d[idx] - pl * m * fp(1.0, 0.8) - rel).astype(np.float32)

    # ---- bare arms, armbands, bracers
    ao = OpList()
    for sx in (-1, 1):
        ao.ops += arm_ops(J, sx, sleeve=1.05)
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        fr = _n(np.cross(np.cross(ax, _n(wr - el)), ax))
        M = np.stack([np.cross(fr, ax), fr, ax], 1)
        ln = float(np.linalg.norm(el - sh))
        ao.add(Ellipsoid(sh + ax * ln * 0.56 + fr * 0.75, (1.25, 1.2, 2.7), M), 0.3)
        ao.add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.8, (1.35, 1.0, 2.9), M), 0.3)
        ao.add(Sphere(el - fr * 0.5 + ax * 0.2, 1.0), 0.3)
    f.apply_ops(ao.ops)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        out = _n(UP + V(sx * 0.5, 0, 0) - ax * ((UP + V(sx * 0.5, 0, 0)) @ ax))
        Ms = _basis(ax, out)

        def cap(X, Y, Zz, sh=sh, Ms=Ms):  # short pleated sleeve over the shoulder
            a_, b_, c_ = ((X - sh[0]) * Ms[0, i] + (Y - sh[1]) * Ms[1, i] + (Zz - sh[2]) * Ms[2, i] for i in range(3))
            th = np.arctan2(a_, b_)
            w = np.clip(c_ / 3.4, 0, 1)
            e = np.sqrt(a_ * a_ + b_ * b_ + np.minimum(c_, 0) ** 2) - (2.42 + 0.42 * w + 0.2 * w * np.sin(11 * th))
            return np.maximum(e, c_ - 3.5 - 0.25 * np.sin(5 * th)) * 0.92

        f.add(Func(cap, sh - 4.6, sh + 4.6), k=0.35)
        f.add(Tube([sh + ax * (3.3 + 0.25 * math.sin(5 * a)) + (Ms[:, 0] * math.sin(a) + Ms[:, 1] * math.cos(a)) * (2.8 + 0.2 * math.sin(11 * a)) for a in np.linspace(0, 2 * math.pi, 67)], [0.42] * 67), k=0.06)
        for t, r_ in ((0.64, 0.42), (0.72, 0.36), (0.80, 0.42)):  # armband
            ring = surface_ring(f, sh + (el - sh) * t, ax, UP, 0.3, n=26, t_max=3.6)
            f.add(Tube(ring + ring[:1], [r_] * (len(ring) + 1)), k=0.12)
        ax = _n(wr - el)
        ln = float(np.linalg.norm(wr - el))
        a_, b_ = el + ax * ln * 0.32, el + ax * ln * 0.98
        f.add(Cone(a_, b_, 1.72, 1.32), k=0.0)
        f.add(Torus(a_, ax, 1.72, 0.42), k=0.1)
        f.add(Torus(b_, ax, 1.36, 0.42), k=0.1)
        B = _basis(ax, UP)
        for j in range(fp(5, 4)):  # chased scrolls round the bracer
            a = 2 * math.pi * j / fp(5, 4) + 0.4
            d = B[:, 0] * math.cos(a) + B[:, 1] * math.sin(a)
            sd = np.cross(ax, d)
            Q = []
            for t in np.linspace(0, 1, 15):
                rr, th = 0.85 * (1 - t) + 0.12, 0.4 + 2 * math.pi * 1.25 * t
                x, y = rr * math.cos(th), rr * math.sin(th)
                rad = 1.72 - 0.4 * (0.5 + x / (ln * 0.66)) + 0.05
                Q.append(a_ + (b_ - a_) * 0.5 + ax * x + (d * math.cos(y / rad) + sd * math.sin(y / rad)) * rad)
            f.add(Tube(Q, [fp(0.24, 0.36)] * len(Q)), k=0.05)

    # ---- sandals and crossed thongs
    for sx in (-1, 1):
        g = Z((STEP2 if sx < 0 else STEP1) + sole)
        t_ = J[("toe", sx)]
        A, kn = J[("ankle", sx)], J[("knee", sx)]
        b, d = bare_foot_ops(A, t_, g - 0.1, s=1.5)
        f.apply_ops(b + d)
        c = V(A[0], A[1], g - 0.22)
        f.add(Blade([c - t_ * 1.55, c + t_ * 1.6, c + t_ * 3.6, c + t_ * 5.2], [1.25, 1.35, 1.75, 1.2], 0.75, UP), k=0.05)
        sd = np.cross(t_, UP)
        for x0, x1 in ((3.9, 2.3), (2.2, 0.8)):  # straps over the instep
            Q = [f.surface_point(c + t_ * (x0 + (x1 - x0) * abs(u)) * 0.95 + UP * 0.6, UP * math.cos(u * 1.25) + sd * math.sin(u * 1.25), t_max=4.0) for u in np.linspace(-1, 1, 13)]
            Q = [p for p in Q if p is not None]
            f.add(Tube(Q, [fp(0.34, 0.5)] * len(Q)), k=0.06)
        ax = _n(kn - A)
        for ph_ in (0.0, math.pi):
            Q = []
            for t in np.linspace(0.02, 0.55, 40):
                a = ph_ + t * 2 * math.pi * 2.6
                e = V(math.cos(a), math.sin(a), 0.0)
                p = f.surface_point(A + (kn - A) * t, e - ax * (ax @ e), t_max=3.4)
                if p is not None:
                    Q.append(p)
            f.add(Tube(Q, [fp(0.34, 0.5)] * len(Q)), k=0.06)

    # ---- robe: a sheet round the hips, open over the left leg, blown a little back and to the right
    wz = Pp((0, 0, 1.45))[2]
    hem = Z(STEP2 - 0.1)
    op_ = 0.52  # middle of the opening

    def robe(u, v):  # u 0..1 round the body from one edge of the opening to the other, v 0..1 down
        half = 0.04 + 0.50 * v ** 0.8
        th = op_ + half + u * (2 * math.pi - 2 * half)
        hip = 1 - np.exp(-7.0 * v)
        rx, ry = 4.25 + 1.0 * hip + 4.0 * v, 3.35 + 1.15 * hip + 4.6 * v
        r0 = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        amp = 0.95 * v ** 0.75
        fold = 0.62 * np.sin(11 * th + 0.8 * v) + 0.38 * np.sin(17 * th - 1.1 * v + 1.0)
        r = r0 + amp * fold + 0.25
        x = J["pelvis"][0] + r * np.sin(th) - 1.3 * v ** 1.6
        y = J["pelvis"][1] - r * np.cos(th) + 1.2 * v ** 1.6
        z = wz + (hem - wz) * v + 0.35 * v * np.sin(5 * th + 0.5)
        return np.stack([x, y, z], -1)

    uu, vv = np.meshgrid(np.linspace(0, 1, 460), np.linspace(0, 1, 160), indexing="ij")
    tr = fp(1.05, 1.35)
    f.add(Sheet(robe(uu, vv), tr), k=0.35)
    for v0, r_ in ((0.985, 0.62), (0.80, 0.42)):  # cords along the hem and above the border
        f.add(Tube(list(robe(np.linspace(0, 1, 170), np.full(170, v0))), [r_ + 0.12] * 170), k=0.05)
    for u0 in (0.0, 1.0):  # facings
        f.add(Tube(list(robe(np.full(50, u0), np.linspace(0.04, 1, 50))), [0.66] * 50), k=0.05)
    nw = fp(17, 13)
    for i in range(nw):  # running wave between them
        uc = (i + 0.5) / nw
        Q = []
        for t in np.linspace(0, 1, 20):
            rr, a = 1.0 - 0.86 * t, -0.2 + 2 * math.pi * 1.2 * t
            du, dv = rr * math.cos(a) * 0.40 / nw, rr * math.sin(a) * 0.055
            p, pu = robe(uc + du, 0.89 + dv), robe(uc + du + 1e-3, 0.89 + dv)
            n_ = _n(np.cross(pu - p, UP))
            c_ = p - V(J["pelvis"][0], J["pelvis"][1], p[2])
            Q.append(p + (n_ if n_ @ c_ > 0 else -n_) * (0.5 * tr + 0.02))
        f.add(Tube(Q, [fp(0.26, 0.42)] * len(Q)), k=0.05)

    # ---- sash, buckle, flying tails
    wc = Pp((0, 0, 1.55))
    up_p = Rp @ UP
    fw = _n(Rp @ V(0, -1, 0))
    rings = {dz: surface_ring(f, wc + up_p * dz, up_p, fw, 0.4, n=48, out=0.15, t_max=7.0) for dz in (-1.2, -0.4, 0.4, 1.2, 0.0)}
    ring = rings[0.0]
    for dz, r_ in ((-1.2, 0.62), (-0.4, 0.72), (0.4, 0.72), (1.2, 0.6)):
        f.add(Tube(rings[dz] + rings[dz][:1], [r_] * (len(rings[dz]) + 1)), k=0.2)
    bp = ring[0] + fw * 0.35
    Mb = np.stack([np.cross(fw, up_p), fw, up_p], 1)
    f.add(Ellipsoid(bp, (2.3, 0.95, 1.75), Mb), k=0.08)
    f.add(Tube([bp + fw * 0.35 + Mb[:, 0] * 2.05 * math.cos(a) + up_p * 1.55 * math.sin(a) for a in np.linspace(0, 2 * math.pi, 33)], [0.38] * 33), k=0.06)
    for sg in (-1, 1):  # a pair of scrolls on the buckle
        Q = [bp + fw * (0.92 - 0.16 * abs(sg * 0.92 + 0.75 * (1 - 0.85 * t) * math.cos(a))) + Mb[:, 0] * (sg * 0.92 + sg * 0.75 * (1 - 0.85 * t) * math.cos(a)) + up_p * 0.8 * (1 - 0.85 * t) * math.sin(a)
             for t, a in zip(np.linspace(0, 1, 18), np.linspace(-0.5, 7.5, 18))]
        f.add(Tube(Q, [fp(0.24, 0.36)] * 18), k=0.05)
    kq = ring[int(len(ring) * 0.80)]  # knot on the right hip
    kd = _n((kq - wc) * V(1, 1, 0))
    f.add(Ellipsoid(kq + kd * 0.5, (1.1, 1.1, 1.25)), k=0.2)
    f.add(Torus(kq + kd * 0.6, _n(UP + kd * 0.4), 0.95, 0.4), k=0.08)
    sd = _n(np.cross(kd, UP))
    for o, L_, dv in ((-0.8, 13.5, 0.0), (0.9, 11.0, 1.3)):
        p0 = kq + kd * 0.4 + sd * o * 0.4
        path = [p0, p0 + kd * 1.5 + sd * o - UP * L_ * 0.3, p0 + kd * (1.9 + 0.3 * dv) + sd * (o * 1.6 + 0.6) - UP * L_ * 0.65, p0 + kd * (3.0 + 0.4 * dv) + sd * (o * 2.0 + 1.6) - UP * L_]
        f.add(Sheet(_strip(path, sd, 0.6, 1.35, 0.28), fp(0.95, 1.25)), k=0.1)
        for x in (-1.0, 0.0, 1.0):  # tassels
            e = path[-1] + sd * x
            f.add(Cone(e + UP * 0.2, e - UP * 1.2, fp(0.42, 0.55), fp(0.32, 0.5)), k=0.08)

    # ---- cape
    nu, nv = 330, 270
    u = np.linspace(-1, 1, nu)[:, None]
    v = np.linspace(0, 1, nv)[None, :]
    top = np.stack([4.75 * u[:, 0], 1.7 - 3.1 * np.abs(u[:, 0]) ** 2.4, 3.15 + 0.55 * u[:, 0] ** 2], 1) * s
    top = J["chest"] + top @ Rc.T
    e = V(-2.6, 15.8, Z(3.4))
    wide = _n(V(1.0, 0.10, 0.0))
    low = e + wide * (u * 14.5) - V(0, 1, 0) * (5.2 * u ** 2)
    mid = 0.5 * (top + low) + V(-0.9, 0.6, -2.5) - wide * (u * 2.4)
    B0, B1, B2 = ((1 - v) ** 2)[..., None], (2 * v * (1 - v))[..., None], (v ** 2)[..., None]
    S = B0 * top[:, None] + B1 * mid[:, None] + B2 * low[:, None]
    fold = v ** 0.8 * (1.35 * np.sin(10.5 * u + 0.9 * v + 0.3) + 0.45 * np.sin(18.0 * u - 1.4 * v + 1.0))
    S = S + fold[..., None] * _n(V(-0.15, 1.0, 0.25))
    f.add(Sheet(S, fp(1.1, 1.4)), k=0.25)
    for side in (0, -1):
        f.add(Tube(S[side, ::8], [fp(0.66, 0.78)] * len(S[side, ::8])), k=0.08)
    def cape(a, b):  # point on the cape, bilinear on the grid
        x, y = (np.clip(a, -1, 1) + 1) / 2 * (nu - 1.001), np.clip(b, 0, 1) * (nv - 1.001)
        i0, j0 = int(x), int(y)
        fx, fy = x - i0, y - j0
        return (S[i0, j0] * (1 - fx) + S[i0 + 1, j0] * fx) * (1 - fy) + (S[i0, j0 + 1] * (1 - fx) + S[i0 + 1, j0 + 1] * fx) * fy

    def embroider(pts, rad):
        Q = []
        for x, y in pts:
            p = cape(x, y)
            n_ = _n(np.cross(cape(x + 0.03, y) - cape(x - 0.03, y), cape(x, y + 0.02) - cape(x, y - 0.02)))
            Q.append(p + (n_ if n_[1] > 0 else -n_) * (fp(0.55, 0.7) + 0.12))
        f.add(Tube(Q, rad), k=0.08)

    for sg in (-1, 1):  # device on the back: a cloud of two scrolls with a bolt under it
        embroider([(sg * (0.33 + 0.33 * (1 - 0.88 * t) * math.cos(-0.8 * math.pi + 3.4 * math.pi * t)), 0.45 + 0.105 * (1 - 0.88 * t) * math.sin(-0.8 * math.pi + 3.4 * math.pi * t)) for t in np.linspace(0, 1, 64)],
                  [fp(0.45, 0.52)] * 64)
    zz = np.array([(0.0, 0.42), (0.10, 0.52), (-0.09, 0.565), (0.08, 0.65), (-0.07, 0.69), (0.02, 0.80)])
    tt = np.linspace(0, 5, 46)
    embroider(np.stack([np.interp(tt, range(6), zz[:, k]) for k in (0, 1)], 1), np.linspace(0.68, fp(0.36, 0.52), 46).tolist())
    f.add(Tube(S[::9, 1] + up_c * 0.1, [0.85] * len(S[::9, 1])), k=0.4)  # rolled neck edge
    for sx, i in ((-1, 14), (1, nu - 15)):  # brooches
        c = S[i, 0] + fwd_c * 0.3 - up_c * 0.3
        d = _n(fwd_c + Rc @ V(sx * 0.35, 0, 0.35))
        f.add(Ellipsoid(c, (1.75, 1.75, 0.95), _basis(d, UP)), k=0.1)
        f.add(Torus(c + d * 0.35, d, 1.5, 0.36), k=0.06)
        f.add(_curl(c - d * 0.55, 1.55, d, UP, 0.0, 1.4, fp(0.24, 0.36), spread=0.75), k=0.05)

    # ---- jewels along the edge of the collar, and a pendant
    near = np.nonzero(np.abs(f.d) < h * 0.8)
    Wn = f.lo + f.h * np.stack(near, 1)
    qn = (Wn - J["chest"]) @ Rc / s
    kn_ = np.linalg.norm(Wn - (J["neck"] - up_c * 0.35 * s), axis=1) / s
    a_n = np.arctan2(qn[:, 0], -qn[:, 1])
    for j, a in enumerate(np.linspace(-1.05, 1.05, 9)):
        c_ = np.nonzero((np.abs(kn_ - 3.3) < 0.08) & (np.abs(a_n - a) < 0.05) & (qn[:, 1] < 0))[0]
        if len(c_):
            p = Wn[c_].mean(0)
            r_ = 0.62 if j % 2 == 0 else 0.48
            f.add(Sphere(p + fwd_c * 0.15, r_), k=0.06)
            if j == 4:
                f.add(Ellipsoid(p + fwd_c * 0.3 - up_c * 1.3, (0.72, 0.6, 1.05), Rc), k=0.08)

    # ---- head: face, hair in the wind, circlet, earrings
    hb, hd, P = bk.head_ops(J, hair="none", jaw=1.08)
    hb = [(o, q_, 2.0 * k) for o, q_, k in hb]  # the kit's blends are for a head of scale 1
    f.apply_ops(hb + [("add", Ellipsoid(P((0, 0.45, 0.5)), V(2.12, 2.5, 2.28) * hs, Rh), 0.3),
                      ("add", Ellipsoid(P((0, 1.0, -1.7)), V(1.75, 1.6, 1.7) * hs, Rh), 0.5)] + hd)
    for sx in (-1, 1):
        f.add(Tube([P((sx * 0.22, -2.3, 0.24)), P((sx * 0.65, -2.26, 0.44)), P((sx * 1.2, -1.92, 0.6))], [fp(0.3, 0.42), fp(0.34, 0.45), fp(0.26, 0.4)]), k=0.1)
    strand = lambda X, Y, Zz: 0.07 * nz(2.2 * (0.92 * X - 0.39 * Y), 0.35 * (0.39 * X + 0.92 * Y), 2.2 * Zz)  # noqa: E731
    hang = lambda X, Y, Zz: 0.07 * nz(X * 2.2, Y * 2.2, Zz * 0.35)  # noqa: E731
    wind = _n(V(0.42, 1.0, -0.12))

    def lock(Q, r0, r1, r2, tex=strand):
        w = np.interp(np.linspace(0, 1, len(Q)), [0, 0.35, 1], [r0, r1, fp(r2, max(r2, 0.52))])
        return Displace(Tube(Q, w.tolist(), exact=True), tex, 0.12)

    hr = OpList()
    skull = lambda a, t, o=0.0: P((  # noqa: E731  point over the hair: a from the brow round to the nape, t elevation
        (2.02 + o) * math.sin(a) * math.cos(t), 0.45 - (2.38 + o) * math.cos(a) * math.cos(t), 0.5 + (2.2 + o) * math.sin(t)))
    for j in range(21):  # combed back from the hairline over the crown
        a = -1.9 + 3.8 * j / 20
        Q = [skull(a, 0.42 + 0.3 * math.cos(a), 0.02), skull(a, 0.95 + 0.1 * math.cos(a), 0.1), skull(math.pi - a * 0.55, 1.05, 0.12), skull(math.pi - a * 0.62, 0.45, 0.16), skull(math.pi - a * 0.62, -0.15, 0.3)]
        hr.add(lock(spline(Q, 4), 0.42, 0.62, 0.5), 0.1)
    for lay, (nn, t0, L_, dz) in enumerate(((11, -0.1, 11.0, 1.5), (10, -0.45, 9.0, 3.6), (8, -0.75, 6.5, 5.2))):  # and out behind
        for j in range(nn):
            w_ = -1 + 2 * j / (nn - 1)
            a = math.pi + w_ * (1.75 - 0.25 * lay)
            r1 = skull(a, t0 + 0.25, 0.05)
            o = _n(r1 - J["head"])
            ln = L_ * rng.uniform(0.85, 1.1) * (1 - 0.18 * abs(w_))
            sw = rng.uniform(-0.6, 0.6)
            r2 = r1 + o * 1.0 - UP * (1.2 + 0.4 * lay)
            r3 = r2 + wind * ln * 0.45 - UP * dz * 0.6 + np.cross(wind, UP) * (sw - w_ * 0.5)
            r4 = r3 + wind * ln * 0.55 - UP * (dz * 0.4 - 0.9) + np.cross(wind, UP) * (-0.8 * sw - w_ * 0.6)
            hr.add(lock(spline([r1 - o * 0.4, r2, r3, r4], 5), 0.85, 1.12, 0.3), 0.22)
    for sx in (-1, 1):  # locks beside the face, over the shoulders
        for y0, ln in ((-0.55, 6.6), (-0.05, 7.6)):
            r1 = P((sx * 1.85, y0, 0.45))
            Q = [r1, P((sx * 2.12, y0 + 0.15, -0.9)), P((sx * 2.2, y0 + 0.5, -2.1)) + wind * 0.4, P((sx * 2.3, y0 + 0.8, -2.2)) + wind * 1.3 - UP * ln * 0.38]
            hr.add(lock(spline(Q, 5), 0.6, 0.78, 0.4, hang), 0.1)
    f.apply_ops(hr.ops)
    circ = lambda a, z, o=0.0: P(((2.12 + o) * math.sin(a), 0.42 - (2.5 + o) * math.cos(a), z + 0.16 * math.cos(a)))  # noqa: E731
    for z in (0.92, 1.2):
        f.add(Tube([circ(a, z) for a in np.linspace(0, 2 * math.pi, 41)], [0.42] * 41), k=0.05)
    for j in range(-4, 5):  # rays, tallest over the brow
        a = j * 0.3
        hgt = 1.55 - 0.23 * abs(j)
        f.add(Cone(circ(a, 1.2), circ(a, 1.2 + hgt, 0.12), fp(0.46, 0.55), fp(0.28, 0.5)), k=0.06)
        f.add(Sphere(circ(a, 1.2 + hgt, 0.12), fp(0.36, 0.52)), k=0.04)
    f.add(Ellipsoid(circ(0, 1.02, 0.12), V(0.5, 0.36, 0.62) * hs, Rh), k=0.05)
    for sx in (-1, 1):
        c = P((sx * 1.98, 0.32, -1.35))
        f.add(Sphere(c, 0.46), k=0.06)
        f.add(Ellipsoid(c - UP * 0.95, (0.48, 0.48, 0.85)), k=0.08)

    # ---- thunderous mace
    hand = J[("hand", -1)]
    ax = _n(V(-0.20, -0.06, 1.0))
    rs = 0.85
    butt, hc = hand - ax * 8.6, hand + ax * 14.6
    f.add(Cone(butt, hc, rs), k=0.0)
    f.add(Sphere(butt - ax * 0.6, 1.45), k=0.12)
    f.add(Torus(butt + ax * 0.9, ax, rs + 0.12, 0.4), k=0.06)
    f.add(Cone(butt - ax * 1.6, butt - ax * 2.7, 0.75, 0.5), k=0.12)
    for z0, z1 in ((-6.6, -2.4), (2.5, 5.0)):
        for zz in np.arange(z0, z1, fp(0.64, 1.1)):
            f.add(Torus(hand + ax * zz, _n(ax + V(1, 0, 0) * 0.18), rs + 0.02, fp(0.27, 0.36)), k=0.05)
    for zz in (6.4, 7.0):
        f.add(Torus(hand + ax * zz, ax, rs + 0.15, 0.42), k=0.06)
    Mm = _basis(ax, V(0, -1, 0))
    nf = 7

    def flanges(X, Y, Zz):
        dx, dy, dz = X - hc[0], Y - hc[1], Zz - hc[2]
        a_, b_, c_ = (dx * Mm[0, i] + dy * Mm[1, i] + dz * Mm[2, i] for i in range(3))
        r_ = np.sqrt(a_ * a_ + b_ * b_) + 1e-9
        ang = np.arctan2(a_, b_) * nf / (2 * math.pi)
        dl = (ang - np.round(ang)) * 2 * math.pi / nf
        prof = np.interp(c_, [-4.9, -3.6, -1.6, 0.2, 1.8, 3.4, 5.0], [1.5, 2.5, 3.1, 4.6, 3.3, 3.5, 1.4])  # waisted, one great point
        t_ = fp(0.62, 0.72) - fp(0.2, 0.1) * np.clip((r_ - prof + 1.3) / 1.3, 0, 1)
        side = np.where(np.abs(dl) < 1.2, r_ * np.abs(np.sin(dl)), r_)
        return np.maximum(np.maximum(side - t_, (r_ - prof) * 0.72), np.abs(c_) - 4.9)

    f.add(Func(flanges, hc - 7.2, hc + 7.2), k=0.12)
    f.add(Cone(hc - ax * 4.8, hc + ax * 4.8, 1.65, 1.55), k=0.12)
    f.add(Ellipsoid(hc + ax * 0.1, (2.35, 2.35, 3.0), Mm), k=0.15)
    for zz, r_ in ((-5.0, 1.55), (4.9, 1.5)):
        f.add(Torus(hc + ax * zz, ax, r_, 0.5), k=0.08)
    f.add(Cone(hc + ax * 5.0, hc + ax * 7.9, 1.25, fp(0.32, 0.52)), k=0.12)
    f.add(Cone(J[("wrist", -1)], hand, 0.8 * s, 0.7 * s), k=0.4)
    fb, fd = fist_ops(hand, ax, _n(hand - J[("elbow", -1)]) * 0.6 + V(-0.8, -0.35, 0.1), s=1.62, rh=rs)
    f.apply_ops(fb + fd)

    # ---- open left hand and the thundercloud over it
    hl, wl = J[("hand", 1)], J[("wrist", 1)]
    fa = _n((hl - J[("elbow", 1)]) * V(1, 1, 0.35))
    f.add(Cone(wl, hl - fa * 0.4, 0.78 * s, 0.7 * s), k=0.4)
    f.apply_ops(bk.open_hand_ops(hl + fa * 0.7, fa, UP, s=1.72, curl=0.42, spread=0.3))
    cc = hl + fa * 1.2 + UP * 4.6
    side = _n(np.cross(fa, UP))
    puffs = [(0, 0, -0.6, 2.7), (2.6, 0.5, -0.3, 2.1), (-2.7, 0.2, -0.2, 2.2), (0.6, 2.2, -0.2, 2.0), (-0.4, -2.2, -0.1, 2.0), (1.5, -0.4, 1.7, 2.1),
             (-1.4, 0.5, 1.8, 2.2), (0.2, 0.2, 3.3, 1.7), (4.3, 0.2, -0.7, 1.25), (-4.5, -0.3, -0.7, 1.3), (2.3, 2.1, 0.6, 1.4), (-2.4, -1.8, 0.9, 1.35), (2.2, -1.9, 0.5, 1.4), (-2.2, 2.0, 0.7, 1.4)]
    Pq = lambda x, y, z: cc + side * x + fa * y + UP * z  # noqa: E731
    for x, y, z, r in puffs:
        f.add(Ellipsoid(Pq(x, y, z), (r, r, r * 0.92)), k=0.22)
    f.add(Cone(hl + fa * 0.9 + UP * 0.3, cc - UP * 1.5, 1.5, 2.1), k=0.4)  # it wells up out of the palm
    for (x, y, z, r), d, a0 in ((puffs[4], fa * -1 + UP * 0.2, 0.0), (puffs[3], fa + UP * 0.3, 0.5), (puffs[1], side + UP * 0.3 - fa * 0.3, 1.0), (puffs[2], -side + UP * 0.25, 2.0),
                                (puffs[5], side + UP * 0.8 + fa * 0.3, 0.3), (puffs[6], -side + UP * 0.6 + fa * 0.5, 3.0)):
        f.add(_curl(Pq(x, y, z), r, _n(d), UP, a0, 1.35, fp(0.32, 0.5), spread=0.85), k=0.06)
    tb = fp(0.95, 1.3)

    def bolt(P0, P1, zig, nrm, w0, w1, n=5):
        """Lightning: a zigzag blade from P0 to P1, each leg kinked across nrm."""
        P0, P1 = np.asarray(P0, float), np.asarray(P1, float)
        nrm = _n(nrm - _n(P1 - P0) * (_n(P1 - P0) @ nrm))
        c_ = _n(np.cross(P1 - P0, nrm))
        t = np.linspace(0, 1, n + 1)
        Q = [P0 + (P1 - P0) * a + c_ * zig * ((-1) ** i if 0 < i < n else 0) for i, a in enumerate(t)]
        f.add(Blade(Q, list(np.linspace(w0, w1, n + 1)), tb, nrm), k=0.05)

    el = J[("elbow", 1)]
    bx = _n(wl - el)
    bolt(Pq(-2.6, -1.0, -1.2), el + bx * 3.3 + UP * 1.2, 0.75, side, 0.8, fp(0.45, 0.62))
    bolt(Pq(2.9, 0.2, -1.4), hl + fa * 0.3 + side * 2.4 - UP * 5.6, 0.95, fa, 0.85, fp(0.34, 0.56), n=6)
    bolt(Pq(0.6, 2.6, -1.0), hl + fa * 6.0 - UP * 5.0, 0.95, side, 0.85, fp(0.34, 0.56), n=6)
    bolt(Pq(-3.4, 1.0, -0.9), hl + fa * 2.2 - side * 4.6 - UP * 3.4, 0.8, fa, 0.75, fp(0.34, 0.56))

    # ---- marble steps
    chip = Noise3(1.7, seed + 1)

    def steps(X, Y, Zz):
        X, Y, Zz = np.broadcast_arrays(X, Y, Zz)
        d = None
        z = Zz - H
        for cx, cy, rad, z0, z1, n, ph_ in ((0.4, 0.2, 15.6, -1.0, STEP1, 13, 0.1), (-0.6, 3.6, 10.8, STEP1 - 0.6, STEP2, 9, 0.35)):
            x, y = X - cx, Y - cy
            r_ = np.sqrt(x * x + y * y)
            th = np.arctan2(x, -y)
            nose = 0.45 * np.clip((z - z1 + 1.0) / 0.12, 0, 1)  # the tread stands out over the riser
            q_ = th * n / (2 * math.pi) + ph_
            jt = np.abs(q_ - np.round(q_)) * 2 * math.pi / n * r_
            rj = np.abs(r_ - rad * 0.62)
            jt = np.where(r_ > rad * 0.62, np.minimum(jt, rj), rj)
            gr = np.clip(1 - jt / fp(0.24, 0.32), 0, 1) * fp(0.3, 0.26)
            wear = 0.35 * np.clip(chip(x * 0.7, y * 0.7, z * 0.7) - 0.35, 0, 1) + 0.03 * nz(x, y, z)
            side = r_ - rad + 0.45 - nose + gr + wear * 1.5
            top_ = z - z1 + gr + wear
            e = np.maximum(side + 0.25, 0) ** 2 + np.maximum(top_ + 0.25, 0) ** 2  # softened arris
            v_ = np.maximum(np.sqrt(e) - 0.25 + np.minimum(np.maximum(side, top_) + 0.25, 0), z0 - z)
            d = v_ if d is None else np.minimum(d, v_)
        return d * 0.85

    f.add(Func(steps, (-R, -R, H - 0.8), (R, R, Z(STEP2 + 0.4))), k=0.08)
    for x, y, z, r in ((-9.6, -12.0, STEP1, 2.3), (8.6, -3.4, STEP2, 1.9), (13.0, -8.8, STEP1, 1.6)):  # broken edges
        f.sub(Displace(Ellipsoid(V(x, y, Z(z + 0.3)), (r, r, r * 0.8)), lambda X, Y, Zz: 0.55 * chip(X, Y, Zz), 0.6), k=0.05)
    for Q in ([(-3.0, -15.4), (-2.0, -12.6), (-3.6, -10.6), (-2.4, -8.0)], [(6.4, -13.6), (7.6, -11.6), (6.9, -9.2)]):  # cracks
        f.sub(Tube([V(x, y, Z(STEP1 + 0.05)) for x, y in Q], [fp(0.26, 0.4)] * len(Q)), k=0.04)

    # ---- broken column
    co = V(16.0, -9.6, Z(0.0))
    Mc = rot_matrix(4, 5, 0)
    n2 = V(-0.22, -0.28, 1.0)

    def column(X, Y, Zz):
        X, Y, Zz = np.broadcast_arrays(X, Y, Zz)
        dx, dy, dz = X - co[0], Y - co[1], Zz - co[2]
        a_, b_, c_ = (dx * Mc[0, i] + dy * Mc[1, i] + dz * Mc[2, i] for i in range(3))
        r_, th = np.sqrt(a_ * a_ + b_ * b_), np.arctan2(a_, b_)
        fl = fp(0.55, 0.42) * np.sqrt(np.abs(np.cos(6 * th)))
        shaft = r_ - 3.3 + fl
        plinth = np.maximum(np.maximum(np.abs(a_), np.abs(b_)) - 4.1, c_ - 1.5)
        torus = np.sqrt((r_ - 3.1) ** 2 + (c_ - 2.2) ** 2) - 0.85
        brk = ((a_ * n2[0] + b_ * n2[1] + (c_ - 9.6) * n2[2]) / np.linalg.norm(n2)) + 0.75 * chip(a_ * 0.9, b_ * 0.9, c_ * 0.4) + 0.12 * nz(a_ * 1.6, b_ * 1.6, c_ * 1.6)
        return np.minimum(np.maximum(shaft, brk), np.minimum(plinth, torus)) * 0.85

    f.add(Func(column, co + V(-6.2, -6.2, -0.6), co + V(6.2, 6.2, 13.0)), k=0.1)

    # ---- cloud bank: billows round the steps, low in front, heaped behind where the cape comes down
    cl = OpList()
    big = []
    lim = R_top - 0.35
    for i in range(170):
        a = rng.uniform(-math.pi, math.pi)  # 0 at the back
        b = 0.5 + 0.5 * math.cos(a)
        r = rng.uniform(1.3, 2.3) + 1.9 * b * rng.uniform(0.1, 1)
        rho = rng.uniform(16.4 - 4.0 * b, max(lim - r, 16.6 - 4.0 * b))
        z = rng.uniform(-1.0, 0.1) + b * rng.uniform(0.0, 1.6) + b ** 3 * rng.uniform(0.0, 3.4)
        c = V(min(rho, lim - r) * math.sin(a), min(rho, lim - r) * math.cos(a), Z(z))
        if np.hypot(c[0] - co[0], c[1] - co[1]) < r + 2.2 or np.hypot(c[0] - 4.8, c[1] + 9.0) < r + 3.6:
            continue
        cl.add(Ellipsoid(c, (r, r, r * 0.9)), 0.16)
        big.append((c, r))
    for i in range(40):  # an unbroken row along the rim
        a = 2 * math.pi * i / 40
        r = rng.uniform(1.6, 2.3)
        c = V((lim - r) * math.sin(a), (lim - r) * math.cos(a), Z(rng.uniform(-0.5, 0.2)))
        cl.add(Ellipsoid(c, (r, r, r * 0.9)), 0.16)

    def floor(X, Y, Zz):  # cloud between the billows, falling away inside the rim so that no flat edge shows
        rr_ = np.sqrt(X * X + Y * Y)
        return (Zz - Z(0.8) - 0.25 * nz(X * 0.5, Y * 0.5, 0 * X) + 1.6 * np.clip((rr_ - lim + 2.4) / 1.6, 0, 1)) * 0.75

    cl.add(Func(floor, (-R, -R, H - 0.7), (R, R, Z(1.5))), 0.3)
    f.apply_ops(cl.ops)
    big.sort(key=lambda t: -t[1] - 0.15 * (t[0][2] - H))
    used = []
    for c, r in big:  # scrolls on the largest billows that stand clear
        o = _n(V(c[0], c[1], 0) / 22.0 + UP * 0.75)
        if len(used) >= 13 or any(np.linalg.norm(c - q_) < 6.0 for q_ in used) or float(f.sample((c + o * (r + 0.7))[None])[0]) < 0.35:
            continue
        used.append(c)
        f.add(_curl(c, r, o, UP, rng.uniform(0, 6.28), 1.7, fp(0.36, 0.56), spread=0.9), k=fp(0.06, 0.12))
    INFO["curls"] = len(used)

    # ---- clip to the base
    X, Y, Zg = f.grid()
    lo_ = np.clip((Zg - Z(6.0)) / 6.0, 0, 1)
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.15) - 0.6 * lo_).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids filled"] = f.fill_voids()
    parts = sorted(f.to_manifold().decompose(), key=lambda q_: -q_.volume())
    INFO["dropped"] = [(round(q_.volume(), 3), [round(b, 1) for b in q_.bounding_box()]) for q_ in parts[1:]]
    if INFO["dropped"]:
        print("dropped", INFO["dropped"])
    return bevel_base(D) + parts[0].simplify(0.006)  # large smooth folds and billows: merges triangles, moves the surface under 0.01 mm


def measure_height(m):
    """Crown of the head above the base top (the circlet and the mace rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cloud_giant.py",
#  "items": [
#   {"id": "detail:cloud_giant", "name": "Cloud Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "preview": "dnd-minis/previews/detail/cloud_giant.jpg", "hp": 200, "armor_class": 14, "challenge": 9.0, "stat_block": "Cloud Giant (SRD 5.1)", "engraved": "HP 200",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["mountain", "plane-of-air"],
#     "features": ["broken column", "cloud bank", "flowing hair", "lightning", "marble steps", "thundercloud"],
#     "gear": ["bracers", "cape", "circlet", "jewelled collar", "robe", "sandals"],
#     "pose": ["coming down marble steps, mace raised at the right side, a thundercloud over the open left hand"],
#     "race": ["cloud giant"],
#     "role": ["brute"],
#     "weapons": ["mace"]}}
#  ]}
# ///
