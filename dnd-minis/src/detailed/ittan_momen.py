"""Ittan-momen, Medium, 25 mm base: the flying strip of cotton of Japanese folklore (Kagoshima), a bolt of
white cloth about ten metres long that flutters through the night sky and wraps itself round the faces and
necks of people walking home late. Here it has coiled once round a wooden field post and rears up from it
like a cobra, its free end reaching out towards the viewer and splitting into three cloth fingers, with two
narrow, deep-set eyes in a face draped in the cloth; its tail trails along the ground behind and ends in a
frayed hem. A traveller's straw hat lies dropped on the path.

Built directly as one signed-distance field in the 25 mm frame: the cloth is a swept ribbon (a rounded-
rectangle section along a spline) whose frame turns gradually from "width along the post" (where it wraps)
to "width across" (where it rises), with a gentle flutter, a fine plain-weave texture, soft wrinkles where it
bends over the arch and splayed threads of varied length at the hem; the eyes are lidded slits with pupils
cut into a face-shaped swelling of the cloth. A capped field post holds the coil; a toppled stave bucket
(oke) with a pair of handle staves and a crossbar spills its water across the path into a rippling puddle;
and a conical kasa lies with its chin cord trailing.

Base (earth): a country path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Ittan-momen", "diam": 25.0, "size": "M", "height": 18.0, "color": (236, 232, 222)}
TAGS = {"category": "monster", "race": "ittan-momen", "creature_type": "fey", "role": "strangler",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["living cloth", "flying", "coils", "narrow eyes", "tsukumogami"],
        "pose": "coiled round a field post, rearing up with its free end curled over"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


class _Cloth(Func):
    """Ribbon of cloth swept through the points Q: a rounded-rectangle section of half-width W[i] along the
    side vector S[i] and half-thickness t along N[i], interpolated linearly along each segment so that the
    joints are seamless; the ends are rounded. A[i] is the arc length at Q[i]. weave=(amp, pitch) raises a
    plain-weave checker of bumps on both faces; wrinkle=(amp, pitch, a0, spread) shifts the section along N in
    soft diagonal folds round the arc length a0."""

    def __init__(self, Q, S, N, W, A, t, weave=None, wrinkle=None):
        self.Q = [np.asarray(q, float) for q in Q]
        self.S, self.N = [np.asarray(v, float) for v in S], [np.asarray(v, float) for v in N]
        self.W, self.A, self.t, self.weave, self.wrinkle = list(W), list(A), float(t), weave, wrinkle
        m = max(self.W) + self.t + (wrinkle[0] if wrinkle else 0.0) + 0.3
        super().__init__(self._d, np.min(self.Q, 0) - m, np.max(self.Q, 0) + m)

    def _d(self, X, Y, Z):
        d = None
        t = self.t
        rr = 0.8 * t
        for i in range(len(self.Q) - 1):
            a, b = self.Q[i], self.Q[i + 1]
            ba = b - a
            L = math.sqrt(float(ba @ ba)) + 1e-9
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            s_raw = (px * ba[0] + py * ba[1] + pz * ba[2]) / (L * L)
            s = np.clip(s_raw, 0.0, 1.0)
            sd = np.multiply.outer(self.S[i], 1 - s) + np.multiply.outer(self.S[i + 1], s)
            nd = np.multiply.outer(self.N[i], 1 - s) + np.multiply.outer(self.N[i + 1], s)
            w = self.W[i] * (1 - s) + self.W[i + 1] * s
            al = self.A[i] + s_raw * L
            qx, qy, qz = px - ba[0] * s, py - ba[1] * s, pz - ba[2] * s
            u = qx * sd[0] + qy * sd[1] + qz * sd[2]
            v = qx * nd[0] + qy * nd[1] + qz * nd[2]
            if self.wrinkle:
                wa, wp, a0, sp = self.wrinkle
                v = v - wa * np.exp(-((al - a0) / sp) ** 2) * np.sin(2 * math.pi * (al - a0) / wp + 3.2 * u + 0.6 * u * u)
            eu, ev = np.abs(u) - (w - rr), np.abs(v) - (t - rr)
            dd = np.sqrt(np.maximum(eu, 0.0) ** 2 + np.maximum(ev, 0.0) ** 2) + np.minimum(np.maximum(eu, ev), 0.0) - rr
            over = np.abs(s_raw - s) * L
            dd = np.sqrt(np.maximum(dd, 0.0) ** 2 + over ** 2) + np.minimum(dd, 0.0)
            if self.weave:
                amp, pw = self.weave
                dd = dd - amp * np.cos(2 * math.pi * u / pw) * np.cos(2 * math.pi * al / pw)
            d = dd if d is None else np.minimum(d, dd)
        return d


def _frames(Q, hints):
    """Side and normal vectors along Q from per-point side hints, orthogonalised against the tangent."""
    n = len(Q)
    T, S, N = [], [], []
    for i in range(n):
        tg = _n(Q[min(i + 1, n - 1)] - Q[max(i - 1, 0)])
        h = np.asarray(hints[i], float)
        sd = _n(h - (h @ tg) * tg)
        if S and sd @ S[-1] < 0:
            sd = -sd
        T.append(tg)
        S.append(sd)
        N.append(_n(np.cross(sd, tg)))
    return T, S, N


def _arc(Q):
    A = [0.0]
    for i in range(1, len(Q)):
        A.append(A[-1] + float(np.linalg.norm(Q[i] - Q[i - 1])))
    return A


def cloth(Q, S, N, W, A, t, weave=None, wrinkle=None, n=6):
    """_Cloth in overlapping chunks of n points, so each chunk is evaluated only near itself."""
    return [_Cloth(Q[j:j + n], S[j:j + n], N[j:j + n], W[j:j + n], A[j:j + n], t, weave, wrinkle)
            for j in range(0, len(Q) - 1, n - 1)]


class _CappedCone(Func):
    """Truncated cone with flat ends along the unit axis ax through c: radius r0 at -hl, r1 at +hl,
    edge rounding e."""

    def __init__(self, c, ax, r0, r1, hl, e=0.08):
        c, ax = np.asarray(c, float), _n(ax)
        k = (r1 - r0) / (2.0 * hl)
        cs = 1.0 / math.sqrt(1.0 + k * k)

        def fn(X, Y, Z):
            dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
            h = dx * ax[0] + dy * ax[1] + dz * ax[2]
            r = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - h * h, 0.0))
            ds = (r - (r0 + k * (h + hl) - e)) * cs
            dc = np.abs(h) - (hl - e)
            return (np.minimum(np.maximum(ds, dc), 0.0)
                    + np.sqrt(np.maximum(ds, 0.0) ** 2 + np.maximum(dc, 0.0) ** 2) - e)
        m = max(r0, r1) + hl + 0.2
        super().__init__(fn, c - m, c + m)


def build(seed=5131):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.07))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    t = fp(0.4, 0.52)  # cloth half-thickness
    # ---- field post, split at the top
    pc = np.array([2.6, 3.4])
    post = lambda X, Y, Z: 0.06 * nz(X, Y, Z)
    f.add(Displace(Cone(np.array([pc[0], pc[1], G - 0.5]), np.array([pc[0], pc[1], G + 9.4]), 1.0, 0.85), post, 0.07), k=0.2)
    f.add(Cone(np.array([pc[0], pc[1], G + 9.3]), np.array([pc[0], pc[1], G + 9.9]), 0.95, 0.5), k=0.15)  # weathered cap
    for a in (20, 140, 260):  # weathered grain grooves
        r = np.array([math.cos(math.radians(a)), math.sin(math.radians(a))]) * 0.98
        f.sub(Cone(np.array([pc[0] + r[0], pc[1] + r[1], G + 0.8]), np.array([pc[0] + r[0] * 0.86, pc[1] + r[1] * 0.86, G + 8.8]), 0.09), k=0.03)
    # ---- the cloth: tail on the ground, one coil round the post, rearing body, the free end reaching out
    rw = 0.95 + t - 0.08  # wrap radius: the coil hugs the post
    pts, widths = [], []
    for p in ([-6.6, 6.6, G + 0.2], [-4.6, 7.3, G + 0.22], [-2.2, 6.6, G + 0.3], [-0.1, 5.5, G + 0.9]):
        pts.append(np.array(p)); widths.append(1.35)
    for j in range(13):  # coil: angle 150 -> 510 degrees, rising
        a = math.radians(150 + 30 * j)
        pts.append(np.array([pc[0] + rw * math.cos(a), pc[1] + rw * math.sin(a), G + 1.9 + 0.42 * j])); widths.append(1.35)
    rise = [[pc[0] - 0.4, pc[1] - 2.4, G + 8.4], [1.2, -0.2, G + 11.6], [0.4, -1.6, G + 14.6], [0.0, -3.0, G + 16.7],
            [-0.1, -4.8, G + 17.3], [-0.2, -6.4, G + 16.2], [-0.3, -7.3, G + 14.7]]
    for i, p in enumerate(rise):
        pts.append(np.array(p)); widths.append(1.4 + 0.25 * i / 6)
    n_tail, n_coil = 4, 13

    def hint(u):
        """Side hint at fractional control index u: across the path on the ground, along the post in the coil,
        then turned gradually (over the last coils and the first rise) to lie across the rearing body."""
        if u <= n_tail - 1:
            return np.array([0.3, 1.0, 0.0])
        if u < n_tail:
            w = u - (n_tail - 1)
            return _n((1 - w) * np.array([0.3, 1.0, 0.0]) + w * np.array([0, 0, 1.0]))
        w = float(np.clip((u - (n_tail + 9)) / 5.0, 0.0, 1.0))
        w = w * w * (3 - 2 * w)  # smoothstep from the 10th coil point to the 2nd rise point
        r_i = max(0.0, u - (n_tail + n_coil))
        rh = np.array([1.0, 0, 0.2 * (1 - min(r_i, 6) / 6)])
        return _n((1 - w) * np.array([0, 0, 1.0]) + w * rh)
    S0 = spline(pts, 4)
    m = len(S0)
    idx = np.linspace(0, len(pts) - 1, m)
    Ws = [float(np.interp(u, range(len(pts)), widths)) for u in idx]
    Ws[0] *= 0.9
    T, S, N = _frames([np.asarray(q) for q in S0], [hint(u) for u in idx])
    Q = [np.asarray(S0[i]) + N[i] * 0.12 * math.sin(i * 0.8 + seed) * (1.0 if idx[i] > n_tail else 0.3) for i in range(m)]
    T, S, N = _frames(Q, S)
    A = _arc(Q)
    i_top = int(np.argmax([q[2] for q in Q]))
    weave = (0.022, 0.32) if not config.FDM else None
    wrinkle = (fp(0.1, 0.09), 1.15, A[i_top] + 0.3, 1.4)
    for ch in cloth(Q, S, N, Ws, A, t, weave, wrinkle):
        f.add(ch, k=0.02)
    f.add(Ellipsoid(np.array([-1.0, 6.1, G + 0.3]), (1.3, 0.85, 0.42), rot_matrix(0, 0, -25)), k=0.3)  # cloth bunched where it lifts
    # ---- the free end splits into three cloth fingers that curl out towards the viewer
    e, Te, Se, Ne = Q[-1], T[-1], S[-1], N[-1]
    F = -Ne if Ne[1] > 0 else Ne  # the face of the free end, looking at the viewer
    for o, lk in ((-1.1, 0.85), (0.0, 1.0), (1.1, 0.9)):
        fq = spline([e - Te * 0.55 + Se * o, e + Te * 0.7 + Se * o * 1.12, e + Te * 1.5 * lk + Se * o * 1.22 + F * 0.2,
                     e + Te * 1.95 * lk + Se * o * 1.25 + F * 0.95], 3)
        fq = [np.asarray(q) for q in fq]
        fT, fS, fN = _frames(fq, [Se] * len(fq))
        fW = list(np.interp(np.linspace(0, 1, len(fq)), [0, 0.4, 1.0], [0.58, 0.56, fp(0.44, 0.52)]))
        for ch in cloth(fq, fS, fN, fW, _arc(fq), t, weave=(0.022, 0.32) if not config.FDM else None):
            f.add(ch, k=0.04)
    # ---- the eyes: two narrow, deep-set lidded slits in a draped face just behind the split
    iE = int(np.argmin([abs(a - (A[-1] - 1.9)) for a in A]))
    c, sE, dE = Q[iE], S[iE], T[iE]
    fE = N[iE] if N[iE] @ F > 0 else -N[iE]
    ME = np.column_stack([sE, dE, fE])
    f.add(Ellipsoid(c - dE * 0.2 + fE * 0.05, (1.6, 1.0, t + 0.2), ME), k=0.35)  # the cloth draped over a face
    for sx in (-1, 1):
        ep = c + sE * sx * 0.7 + fE * (t + 0.2)
        Rm = ME @ rot_matrix(0, 0, sx * 15)
        f.add(Ellipsoid(ep, (0.8, fp(0.3, 0.4), fp(0.26, 0.34)), Rm), k=0.08)  # lid ridge
        f.sub(Ellipsoid(ep + fE * fp(0.2, 0.3), (0.64, fp(0.17, 0.3), fp(0.42, 0.22)), Rm), k=0.04)  # deep slit
        if not config.FDM:
            f.add(Sphere(ep - fE * 0.1, 0.26), k=0.02)  # pupil glinting in the slit
        if not config.FDM:
            f.sub(Cone(ep + sE * sx * 0.1 + dE * 0.62 + fE * 0.33, ep - sE * sx * 0.55 + dE * 0.35 + fE * 0.4, 0.1),
                  k=0.03)  # furrow over each eye
    HEAD_TOP = float(max(q[2] for q in Q) + t - H)
    # ---- frayed threads at the tail hem: varied lengths, splayed and curling
    e0, t0, s0, w0 = Q[0], T[0], S[0], Ws[0]
    for j in range(8):
        u = -w0 + 0.25 + (2 * w0 - 0.5) * (j + rng.uniform(-0.3, 0.3)) / 7
        L = rng.uniform(0.45, 1.3)
        ph = math.radians(rng.uniform(-25, 25))
        dr = _n(-t0 * math.cos(ph) + s0 * math.sin(ph))
        p0 = e0 + s0 * u + t0 * 0.15
        p1 = p0 + dr * L * 0.55 + s0 * rng.uniform(-0.15, 0.15)
        p2 = p0 + dr * L + s0 * rng.uniform(-0.3, 0.3) + np.array([0, 0, -0.08])
        f.add(Tube(spline([p0, p1, p2], 3), [rf(0.26)] * 4 + [rf(0.22)] * 3), k=0.04)
    # ---- a toppled stave bucket, its water spilling across the path
    bc = np.array([-5.0, -3.9, G + 1.22])
    ax = _n(np.array([1.0, -0.45, 0.075]))  # lying on its side, mouth to the front right
    e1 = _n(np.cross(ax, np.array([0, 0, 1.0])))
    e2 = np.cross(e1, ax)
    r0, r1, hl = 1.25, 1.45, 1.45
    wall = fp(0.72, 1.0)
    f.add(_CappedCone(bc, ax, r0, r1, hl), k=0.1)
    if not config.FDM:
        for kk in range(16):  # staves
            th = 2 * math.pi * kk / 16 + 0.1
            rd = math.cos(th) * e1 + math.sin(th) * e2
            f.sub(Cone(bc - ax * (hl - 0.12) + rd * (r0 + 0.01), bc + ax * (hl - 0.12) + rd * (r1 + 0.01), 0.085), k=0.02)
    kz = (r1 - r0) / (2 * hl)
    for h in (-0.85, 0.9):  # iron hoops
        f.add(Torus(bc + ax * h, ax, r0 + kz * (h + hl) + 0.02, fp(0.14, 0.25)), k=0.04)
    zin = 0.5 * (wall + 0.6)
    f.sub(_CappedCone(bc + ax * zin, ax, r0 - wall + kz * wall, r1 - wall + kz * 0.6, hl - zin + 0.6, 0.05), k=0.06)  # hollow
    if not config.FDM:
        f.sub(Cone(bc - ax * (hl + 0.3), bc - ax * (hl - 0.1), r0 - 0.4), k=0.05)  # bottom recessed in the chime
    zw = G + 0.75  # water left inside, and its level
    inner = _CappedCone(bc + ax * zin, ax, r0 - wall + kz * wall, r1 - wall + kz * 0.6, hl - zin + 0.6, 0.05)
    f.add(Func(lambda X, Y, Z: np.maximum(inner(X, Y, Z), Z - zw), *inner.bbox()), k=fp(0.05, 0.3))
    lip = bc + ax * (hl - 0.1)
    lip = np.array([lip[0], lip[1], zw - 0.12])
    flow = [lip, lip + ax * 0.55 + np.array([0, 0, -0.3]), lip + ax * 1.2 + e1 * 0.15 + np.array([0, 0, -0.5]),
            lip + ax * 2.0 - e1 * 0.1 + np.array([0, 0, -0.6]), lip + ax * 2.9 + e1 * 0.2 + np.array([0, 0, -0.62])]
    for k, (q, wd) in enumerate(zip(flow, (0.55, 0.75, 1.0, 1.3, 1.6))):
        hz = fp(0.26, 0.4)
        f.add(Ellipsoid(q, (wd, 0.75, hz), np.column_stack([e1, ax, [0, 0, 1.0]])), k=0.35)  # spilled water
    pud = lip + ax * 3.4 + e1 * 0.3
    pud = np.array([pud[0], pud[1], G - 0.1])
    f.add(Ellipsoid(pud, (2.1, 1.5, 0.22), rot_matrix(0, 0, -20)), k=0.4)  # puddle
    for rr_, tz in ((0.55, fp(0.08, 0.14)), (1.05, fp(0.08, 0.14))):  # ripple rings round a drip
        f.add(Torus(pud + np.array([0.4, -0.2, 0.12]), (0, 0, 1.0), rr_, tz), k=0.05)
    for dpos in ((-0.9, 0.9), (1.6, -0.8), (-1.6, -0.6)):  # splashed drops
        f.add(Sphere(pud + np.array([dpos[0], dpos[1], 0.05]), fp(0.25, 0.4)), k=0.08)
    Mb = np.column_stack([e1, e2, ax])
    for sgn in (-1, 1):  # teoke handle: two tall staves standing proud of the rim, joined by a crossbar
        f.add(Box(bc + ax * (hl + 0.45) + e1 * sgn * (r1 - wall / 2), np.array([wall / 2, 0.42, 0.8]), 0.12, Mb), k=0.06)
    f.add(Cone(bc + ax * (hl + 0.9) + e1 * (r1 - wall / 2), bc + ax * (hl + 0.9) - e1 * (r1 - wall / 2), fp(0.32, 0.5)), k=0.06)
    # ---- the victim's dropped straw hat (kasa), with its chin cord trailing
    kc = np.array([5.1, -4.3, G - 0.05])  # ground level under the hat
    Rk = rot_matrix(2, -1.5, 20)
    bh = fp(0.32, 0.55)  # height of the brim edge
    RK, HK = 2.45, 1.15

    def kasa(X, Y, Z):
        dx, dy, dz = X - kc[0], Y - kc[1], Z - kc[2]
        u = Rk[0, 0] * dx + Rk[1, 0] * dy + Rk[2, 0] * dz
        v = Rk[0, 1] * dx + Rk[1, 1] * dy + Rk[2, 1] * dz
        w = Rk[0, 2] * dx + Rk[1, 2] * dy + Rk[2, 2] * dz
        r = np.sqrt(u * u + v * v)
        top = (w - bh - (HK - bh) * (1.0 - r / RK)) * RK / math.hypot(HK - bh, RK)  # conical crown
        return np.maximum(top, np.maximum(-0.6 - w, r - RK))  # solid down into the ground, upright brim edge
    f.add(Func(kasa, kc - RK - 0.3, kc + RK + 0.3), k=0.12)
    apex = kc + Rk @ np.array([0, 0, HK])
    f.add(Sphere(apex, rf(0.32)), k=0.1)  # finial
    on_hat = lambda r, a: kc + Rk @ np.array([r * math.cos(a), r * math.sin(a), bh + (HK - bh) * (1 - r / RK)])  # noqa: E731
    if not config.FDM:
        for kk in range(22):  # radial straw lines
            a = 2 * math.pi * kk / 22
            f.sub(Cone(on_hat(0.45, a), on_hat(RK - 0.15, a), 0.09), k=0.02)
    for rr_ in (0.9, 1.6, 2.15):  # concentric binding rings
        f.sub(Torus(kc + Rk @ np.array([0, 0, bh + (HK - bh) * (1 - rr_ / RK)]), Rk @ np.array([0, 0, 1.0]), rr_, fp(0.09, 0.16)), k=0.03)
    for sgn in (-1, 1):
        c0 = on_hat(RK - 0.1, math.radians(250 + sgn * 25))
        f.add(Tube(spline([c0, np.array([c0[0] - 0.4 + sgn * 0.3, c0[1] - 0.9, G - 0.05]),
                           np.array([c0[0] - 0.2 + sgn * 0.9, c0[1] - 1.9, G - 0.08])], 3), [rf(0.22)] * 7), k=0.05)  # chin cord
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    mm = f.to_manifold()
    parts = mm.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        mm = big[0]
        for p in big[1:]:
            mm = mm + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + mm


def measure_height(m):
    """Top of the rearing cloth above the base top."""
    return HEAD_TOP
