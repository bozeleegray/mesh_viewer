"""Ittan-momen, Medium, 25 mm base: the flying strip of cotton of Japanese folklore (Kagoshima), a bolt of
white cloth about ten metres long that flutters through the night sky and wraps itself round the faces and
necks of people walking home late. It has coiled once round a wooden
field post and rears over the path, the wide cloth billowing, its face hanging down to look at the traveller
whose bucket and hat lie dropped below.

Detail pass:
- Cloth (`_Drape`): one smooth, wide, rippling length of cotton with lengthwise folds and rolled hems (it was a narrow
  strap, stepped along its length by a ripple put on point by point).
- Face: pushed through the cloth from behind, with a heavy brow, long narrow eyes with pupils, bags and the crease
  of a grin; it was a few millimetres of slits.
- The free end is torn into four curling strips; the end on the ground is frayed.

A capped field post holds the coil; a toppled stave bucket (oke) spills its water across the path into a rippling
puddle; a conical kasa lies with its chin cord trailing.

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
from detailed.gray_ooze import _curve, _limb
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


class _Drape(Func):
    """Cloth swept through the points Q: half-width W[i] along the side vector S[i], half-thickness t along N[i],
    both interpolated along each segment. free[i] (0 to 1) lets lengthwise folds ripple the section where nothing
    holds the cloth; both edges carry a rolled hem."""

    def __init__(self, Q, S, N, W, A, free, t):
        self.Q, self.S, self.N = (np.asarray(v, float) for v in (Q, S, N))
        self.W, self.A, self.fr, self.t = list(W), list(A), list(free), float(t)
        m = max(self.W) + self.t + 0.9
        super().__init__(self._d, np.min(self.Q, 0) - m, np.max(self.Q, 0) + m)

    def _d(self, X, Y, Z):
        d, t = None, self.t
        for i in range(len(self.Q) - 1):
            a, ba = self.Q[i], self.Q[i + 1] - self.Q[i]
            L = math.sqrt(float(ba @ ba)) + 1e-9
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            raw = (px * ba[0] + py * ba[1] + pz * ba[2]) / (L * L)
            s = np.clip(raw, 0.0, 1.0)
            sd = [self.S[i][k] * (1 - s) + self.S[i + 1][k] * s for k in range(3)]
            nd = [self.N[i][k] * (1 - s) + self.N[i + 1][k] * s for k in range(3)]
            w = self.W[i] * (1 - s) + self.W[i + 1] * s
            fr = self.fr[i] * (1 - s) + self.fr[i + 1] * s
            al = self.A[i] + s * L
            qx, qy, qz = px - ba[0] * s, py - ba[1] * s, pz - ba[2] * s
            u = qx * sd[0] + qy * sd[1] + qz * sd[2]
            v = qx * nd[0] + qy * nd[1] + qz * nd[2]
            v = v - fr * (0.34 * np.sin(1.9 * u + 0.5 * np.sin(0.55 * al)) + 0.12 * np.sin(4.1 * u + 0.8 * al))
            hem = 0.13 * np.clip(1 - np.abs(np.abs(u) - (w - 0.15)) / 0.3, 0, 1)
            eu, ev = np.abs(u) - (w - t), np.abs(v)
            dd = np.sqrt(np.maximum(eu, 0.0) ** 2 + ev ** 2) - t - hem
            over = np.abs(raw - s) * L
            dd = np.sqrt(np.maximum(dd + t, 0.0) ** 2 + over ** 2) - t
            d = dd if d is None else np.minimum(d, dd)
        return d * 0.85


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
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.5), config.vox(0.07))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    t = fp(0.4, 0.66)  # cloth half-thickness
    # ---- field post, split at the top
    pc = np.array([2.6, 3.4])
    post = lambda X, Y, Z: 0.06 * nz(X, Y, Z)
    f.add(Displace(Cone(np.array([pc[0], pc[1], G - 0.5]), np.array([pc[0], pc[1], G + 9.4]), 1.0, 0.85), post, 0.07), k=0.2)
    f.add(Cone(np.array([pc[0], pc[1], G + 9.3]), np.array([pc[0], pc[1], G + 9.9]), 0.95, 0.5), k=0.15)  # weathered cap
    for a in (20, 140, 260):  # weathered grain grooves
        r = np.array([math.cos(math.radians(a)), math.sin(math.radians(a))]) * 0.98
        f.sub(Cone(np.array([pc[0] + r[0], pc[1] + r[1], G + 0.8]), np.array([pc[0] + r[0] * 0.86, pc[1] + r[1] * 0.86, G + 8.8]), 0.09), k=0.03)
    # ---- the cloth: hem on the ground, one coil round the post, a wide billowing body, the head hanging over
    rw = 0.95 + t + 0.02  # the coil hugs the post
    ctrl = [([-8.6, 4.4, G + 0.35], 1.5, (0.3, 1.0, 0.1)), ([-6.2, 6.6, G + 0.5], 1.6, (0.4, 1.0, 0.1)), ([-3.2, 7.6, G + 0.65], 1.65, (0.1, 1.0, 0.3)),
            ([-0.2, 6.6, G + 1.4], 1.6, (0, 0.6, 1.0))]
    for k in range(13):  # coil: 150 to 510 degrees, rising
        a = math.radians(150 + 30 * k)
        ctrl.append(([pc[0] + rw * math.cos(a), pc[1] + rw * math.sin(a), G + 2.2 + 0.4 * k], 1.55 + 0.02 * k, (0, 0, 1.0)))
    ctrl += [([0.9, 2.9, G + 8.4], 1.9, (0.6, -0.3, 1.0)), ([-0.6, 3.4, G + 10.8], 2.3, (1.0, -0.1, 0.45)), ([-0.9, 2.8, G + 13.6], 2.6, (1.0, 0, 0.1)),
             ([-0.6, 0.9, G + 16.2], 2.75, (1.0, 0, 0)), ([-0.3, -1.9, G + 17.0], 2.8, (1.0, 0, 0)), ([-0.1, -4.4, G + 15.7], 2.8, (1.0, 0, 0)),
             ([0.0, -5.7, G + 13.2], 2.75, (1.0, 0, 0)), ([0.0, -5.9, G + 10.9], 2.5, (1.0, 0, 0))]
    n_sub = 12
    Q = _curve([c[0] for c in ctrl], n_sub)
    u = np.linspace(0, len(ctrl) - 1, len(Q))
    Ws = [float(np.interp(x, range(len(ctrl)), [c[1] for c in ctrl])) for x in u]
    hints = np.stack([np.interp(u, range(len(ctrl)), [c[2][k] for c in ctrl]) for k in range(3)], 1)
    T, S, N = _frames(list(Q), hints)
    A = np.array(_arc(Q))
    free = np.clip((A - A[17 * n_sub]) / 3.0, 0, 1)  # off the post, the cloth ripples along its length
    Q = np.array([Q[i] + N[i] * 0.4 * free[i] * math.sin(1.05 * (A[i] - A[17 * n_sub])) for i in range(len(Q))])
    T, S, N = _frames(list(Q), S)
    A = _arc(Q)
    for a0 in range(0, len(Q) - 1, 8):
        b0 = min(a0 + 9, len(Q))
        f.add(_Drape(Q[a0:b0], S[a0:b0], N[a0:b0], Ws[a0:b0], A[a0:b0], free[a0:b0], t), k=0.0)
    # ---- the free end tears into ragged strips that curl up toward the viewer
    e, Te, Se, Ne = Q[-1], T[-1], S[-1], N[-1]
    F = -Ne if Ne[1] > 0 else Ne  # the face of the free end, looking at the viewer
    for o, w, ln, cu in ((-1.85, 0.62, 2.6, 0.9), (-0.65, 0.58, 3.6, 0.5), (0.6, 0.6, 3.0, 1.1), (1.85, 0.62, 3.4, 0.7)):
        fq = _curve([e - Te * 0.8 + Se * o * 0.98, e + Te * ln * 0.35 + Se * o * 1.04 + F * 0.1, e + Te * ln * 0.75 + Se * o * 1.12 + F * 0.35 * cu, e + Te * ln * 0.95 + Se * o * 1.16 + F * 1.3 * cu], 5)
        fT, fS, fN = _frames(list(fq), [Se] * len(fq))
        fW = list(np.interp(np.linspace(0, 1, len(fq)), [0, 0.5, 1.0], [w, w * 0.95, fp(0.36, 0.52)]))
        f.add(_Drape(fq, fS, fN, fW, _arc(fq), np.zeros(len(fq)), t), k=0.08)
    # ---- the face: brow and cheeks pushing through the cloth, two long narrow eyes, a mouth-like crease
    iE = int(np.argmin([abs(a - (A[-1] - 3.7)) for a in A]))
    c, sE, dE = Q[iE], S[iE], T[iE]
    fE = N[iE] if N[iE] @ F > 0 else -N[iE]
    ME = np.column_stack([sE, dE, fE])
    if np.linalg.det(ME) < 0:
        ME[:, 0] *= -1
    f.add(Ellipsoid(c + fE * 0.1, (2.2, 2.2, t + 0.75), ME), k=0.7)
    for sx in (-1, 1):
        def L(x, y, z, sx=sx):
            return c + sE * sx * x + dE * y + fE * z
        z0 = t + 0.55
        f.add(Ellipsoid(L(1.05, 0.1, z0 - 0.15), (1.0, 0.62, 0.5), ME @ rot_matrix(0, 0, sx * 14 * np.sign(np.dot(ME[:, 0], sE)))), k=0.2)  # eye mound
        f.add(_limb([L(0.2, 0.15, z0 + 0.1), L(1.0, -0.5, z0 + 0.3), L(2.0, -0.95, z0 - 0.35)], [fp(0.32, 0.45), fp(0.42, 0.5), 0.34]), k=0.15)  # heavy brow fold
        f.sub(_limb([L(0.4, 0.22, z0 + 0.42), L(1.1, 0.02, z0 + 0.48), L(1.8, -0.32, z0 + 0.15)], [fp(0.14, 0.18), fp(0.27, 0.27), fp(0.13, 0.17)]), k=0.05)  # narrow eye
        if not config.FDM:
            f.add(Sphere(L(0.95, 0.08, z0 + 0.12), 0.24), k=0.02)  # pupil
        f.add(_limb([L(0.45, 0.6, z0 - 0.05), L(1.2, 0.5, z0 + 0.02), L(1.95, 0.1, z0 - 0.3)], [fp(0.26, 0.4), fp(0.3, 0.42), 0.26]), k=0.12)  # bag under the eye
        f.sub(_limb([L(0.0, 1.55, z0 + 0.2), L(0.65, 1.5, z0 + 0.12), L(1.3, 1.15, z0 - 0.1)], [fp(0.18, 0.2), fp(0.16, 0.18), 0.1]), k=0.12)  # crease of a grin
    HEAD_TOP = float(max(q[2] for q in Q) + t - H)
    # ---- frayed threads at the hem on the ground
    e0, t0, s0, w0 = Q[0], T[0], S[0], Ws[0]
    for k in range(8):
        v = -w0 + 0.25 + (2 * w0 - 0.5) * (k + rng.uniform(-0.3, 0.3)) / 7
        ln = rng.uniform(0.7, 1.4)
        dr = _n(-t0 + s0 * rng.uniform(-0.45, 0.45))
        p0 = e0 + s0 * v + t0 * 0.2
        f.add(_limb([p0, p0 + dr * ln * 0.55, p0 + dr * ln + s0 * rng.uniform(-0.3, 0.3) - (0, 0, 0.12)], [fp(0.33, 0.5), rf(fp(0.31, 0.5)), rf(fp(0.3, 0.5))], 4), k=0.05)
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


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ittan_momen.py",
#  "items": [
#   {"id": "detail:ittan_momen", "name": "Ittan-momen", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/ittan_momen.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland"],
#     "features": ["coils", "flying", "living cloth", "narrow eyes", "tsukumogami"],
#     "origin": ["japanese"],
#     "pose": ["coiled round a field post, rearing up with its free end curled over"],
#     "race": ["ittan-momen"],
#     "role": ["strangler"]}}
#  ]}
# ///
