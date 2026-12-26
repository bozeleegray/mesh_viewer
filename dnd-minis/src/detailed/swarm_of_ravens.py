"""Swarm of Ravens (#1095), Medium, 25 mm base: a knight's grave on a battlefield. The comrades piled a cairn, drove the
greatsword into it and hung the great helm on the pommel. The ravens have found it: nine of them, true to scale.

- Marker: a cairn of field stones, the notched greatsword, the great helm with its cross-shaped breaths, a torn cloak tied
  to the crossguard and the heater shield leaning in front.
- Ravens: the leader croaks from the top of the helm; one picks at the eye slit, one flaps on the other end of the
  crossguard, one leaves with the lady's ribbon in its claws, one lands on the shield, one jumps off the stones, one climbs
  away from the cloak and one tears at its hem. The one in front has the knight's signet ring in its beak.
- Each raven comes from one parametric bird (`raven`): wedge tail, shaggy throat, heavy hooked beak, contour feathers in
  rows, and wings of single feathers: coverts, secondaries and spread primaries, each tilted over the next one.

FDM: fewer, thicker feathers, closed coverts, thicker beaks, legs and toes.
The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, the front is -Y, x > 0 is the left side of a figure facing -Y.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Swarm of Ravens", "diam": 25.0, "size": "M", "height": 34.9, "color": (128, 134, 156)}
TAGS = {"category": "monster", "race": "raven", "creature_type": "beast", "role": "swarm",
        "weapons": ["beak"], "gear": ["greatsword", "great helm", "shield", "cloak", "signet ring"], "armor": "none",
        "features": ["swarm", "wings", "feathers", "cairn", "grave marker"],
        "pose": "nine ravens mobbing a knight's grave, the leader croaking on top of the helm"}
FIG_TOP = None
UP = np.array([0, 0, 1.0])


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _feather(root, d, nrm, L, w, th, tilt=0.0, droop=0.0):
    """One vane: rounded tip, a raised shaft, turned about its own axis by `tilt` degrees so that it shingles."""
    d = _n(d)
    nrm = _n(nrm - d * (nrm @ d))
    s = np.cross(nrm, d)
    t = math.radians(tilt)
    s, nrm = s * math.cos(t) + nrm * math.sin(t), nrm * math.cos(t) - s * math.sin(t)
    root = np.asarray(root, float)

    def fn(X, Y, Z):
        q = (X - root[0], Y - root[1], Z - root[2])
        x, y, z = (sum(m[k] * q[k] for k in range(3)) for m in (d, s, nrm))
        u = np.clip(x / L, 0, 1)
        z = z + droop * u * u * L
        hw = w * (0.62 + 0.38 * np.minimum(u / 0.45, 1.0))
        e = np.hypot(np.maximum(np.maximum(x - (L - w), -x), 0), y) - hw
        shaft = 0.09 * np.clip(1.4 - np.abs(y) / 0.13, 0, 1) if not config.FDM else 0.0
        r = min(th, 0.3)  # rounded rim
        a, b = e + r, np.abs(z) - shaft - th + r
        return (np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - r) * 0.9
    mid = root + d * L / 2
    ex = np.abs(d) * (L / 2 + w) + np.abs(s) * w + np.abs(nrm) * (th + 0.15 + abs(droop) * L) + 0.05
    return Func(fn, mid - ex, mid + ex)


def _plumage(c, M, s, cell):
    """Relief of overlapping contour feathers, in rows round the long axis (local y points to the head)."""
    amp = config.fdm_pick(0.21, 0.14)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (sum(M[k, i] * q[k] for k in range(3)) / s for i in range(3))
        n = 11
        a = np.arctan2(x, z) / (2 * math.pi) * n
        u = -y / cell
        best = np.zeros(np.broadcast(x, y, z).shape)
        for dr in (0, 1):
            row = np.floor(u) - dr
            t = u - row  # 0 at the quill, up to 2 at the tip
            v = (a + 0.5 * (row % 2)) % 1 - 0.5
            inside = 1.55 - t - 2.4 * v * v * 1.3
            best = np.maximum(best, np.clip(inside / 0.25, 0, 1) * (0.35 + 0.42 * t))
        return -amp * s * best
    return fn, amp * s * 1.25


def _foot(o, ft, fwd, nrm, s, curl=0.25):
    """Three toes forward, one back, on the plane through ft with normal nrm."""
    fp = config.fdm_pick
    nrm = _n(nrm)
    fwd = _n(fwd - nrm * (fwd @ nrm))
    sd = np.cross(fwd, nrm)
    r = fp(0.36, 0.6)
    for a, L in ((-38, 1.25), (0, 1.45), (38, 1.25), (180, 1.05)):
        t = math.radians(a)
        d = fwd * math.cos(t) + sd * math.sin(t)
        o.add(Tube([ft + nrm * 0.25, ft + d * L * 0.6 * s + nrm * 0.3, ft + d * L * s - nrm * curl], [r, r, r * 0.9]), 0.08)


def raven(o, c, fwd, up=UP, s=0.92, wings=(45, 60, 10), feet=(), gape=0, look=None, tail=1.0, hold=None):
    """A raven round body centre c. wings: (rise of the arm, rise of the hand, sweep forward) in degrees, one tuple or
    one for each side, or "folded". feet: [(point, normal)] for right and left. look: direction of the beak."""
    fp = config.fdm_pick
    c = np.asarray(c, float)
    F = _n(fwd)
    U = _n(np.asarray(up, float) - F * (np.asarray(up, float) @ F))
    S = np.cross(F, U)
    M = np.stack([S, F, U], 1)
    P = lambda x, y, z: c + M @ (np.array([x, y, z], float) * s)  # noqa: E731
    rel, amp = _plumage(c, M, s, fp(0.8, 1.15))
    # ---- trunk
    o.add(Displace(Ellipsoid(c, np.array([1.45, 2.65, 1.45]) * s, M), rel, amp), 0.0)
    o.add(Displace(Ellipsoid(P(0, 0.9, -0.1), np.array([1.42, 1.5, 1.5]) * s, M), rel, amp), 0.35)
    o.add(Cone(P(0, -1.6, 0.05), P(0, -3.2, 0.0), 1.05 * s, 0.6 * s), 0.4)
    # ---- wedge tail
    nt, tw = fp(7, 5), fp(0.36, 0.66)
    for j in sorted(range(nt), key=lambda j: -abs(j - (nt - 1) / 2)):
        q = (j - (nt - 1) / 2) / ((nt - 1) / 2)
        a = math.radians(24 * q * tail)
        d = M @ np.array([math.sin(a), -math.cos(a), -0.08])
        o.add(_feather(P(0.45 * q, -2.3, 0.1 - 0.12 * abs(q)), d, U, (4.1 - 0.95 * abs(q)) * s, fp(0.5, 0.68), tw, 10 * q), 0.05)
    # ---- neck and head
    hd = _n(F + 0.05 * U if look is None else look)
    hu = _n(U + 0.35 * F - hd * ((U + 0.35 * F) @ hd))
    hs = np.cross(hd, hu)
    hc = P(0, 2.35, 1.35) + hd * 0.55 * s
    Q = lambda x, y, z: hc + (hs * x + hd * y + hu * z) * s  # noqa: E731
    o.add(Displace(Cone(P(0, 1.2, 0.4), hc - hd * 0.3 * s, 1.35 * s, 1.0 * s), rel, amp), 0.45)
    o.add(Ellipsoid(hc, np.array([1.02, 1.25, 1.0]) * s, np.stack([hs, hd, hu], 1)), 0.25)
    for i, (x, y, z) in enumerate(((0, 0.1, -0.95), (-0.55, -0.15, -0.95), (0.55, -0.15, -0.95), (-0.3, -0.7, -1.35), (0.3, -0.7, -1.35))):  # shaggy throat
        o.add(Cone(Q(x, y, z), Q(x * 1.15, y - 0.25, z - 0.75), fp(0.42, 0.5) * s, fp(0.26, 0.5)), fp(0.1, 0.25))
    # beak: deep at the base, the ridge curves down to a hook
    g = math.radians(gape)
    rb = fp(0.34, 0.58)
    lo = lambda y, z: Q(0, 0.7 + (y - 0.7) * math.cos(g) + z * math.sin(g), -0.12 - (y - 0.7) * math.sin(g) + z * math.cos(g))  # noqa: E731
    o.add(Tube([Q(0, 0.75, 0.2), Q(0, 1.7, 0.24), Q(0, 2.55, 0.08), Q(0, 3.05, -0.28)], [0.66 * s, 0.56 * s, max(0.44 * s, rb), rb]), fp(0.12, 0.2))
    o.add(Tube([lo(0.7, -0.25), lo(1.8, -0.28), lo(2.6, -0.2)], [0.5 * s, max(0.4 * s, rb), rb]), 0.1)
    if gape:
        o.sub(Cone(Q(0, 1.1, -0.18), lo(2.6, 0.35), 0.16, 0.3), 0.04)
    else:
        for sx in (-1, 1):  # line of the mouth
            o.sub(Tube([Q(sx * 0.72, 0.75, -0.18), Q(sx * 0.55, 1.6, -0.12), Q(sx * 0.42, 2.5, -0.16)], [0.13, 0.13, 0.1]), 0.03)
    for sx in (-1, 1):
        o.add(Cone(Q(sx * 0.3, 0.85, 0.6), Q(sx * 0.33, 1.6, 0.5), 0.3 * s, 0.22), 0.06)  # bristles over the nostrils
        e = Q(sx * 0.83, 0.5, 0.3)
        o.sub(Sphere(e + hs * sx * 0.15, 0.42 * s), 0.05)
        o.add(Sphere(e - hs * sx * 0.05, 0.34 * s), 0.0)
        o.add(Tube([Q(sx * 0.72, 0.05, 0.62), Q(sx * 0.84, 0.5, 0.74), Q(sx * 0.62, 0.95, 0.55)], [0.18, 0.2, 0.18]), 0.06)  # brow
    if hold is not None:
        hold(Q(0, 2.95, -0.75), hs, hd, hu)
    # ---- wings
    for i, sx in enumerate((-1, 1)):
        if isinstance(wings, str):
            _folded(o, P, M, s, sx)
        else:
            _wing(o, P, M, s, sx, *(wings if np.isscalar(wings[0]) else wings[i]))
    # ---- legs
    for i, (ft, nr) in enumerate(feet):
        sx = (-1, 1)[i]
        ft, nr = np.asarray(ft, float), _n(nr)
        hip = P(sx * 0.75, -0.5, -0.7)
        ank = ft + nr * 0.25
        knee = hip + (ank - hip) * 0.45 - F * 0.35 * s
        o.add(Tube([hip, knee], [0.95 * s, fp(0.56, 0.62)]), 0.3)
        o.add(Tube([knee, ank], [fp(0.46, 0.62), fp(0.42, 0.6)]), 0.1)
        _foot(o, ft, F, nr, s)


def _wing(o, P, M, s, sx, rise, hand, sweep):
    fp = config.fdm_pick
    S, F, U = M[:, 0] * sx, M[:, 1], M[:, 2]
    a, b, w = (math.radians(q) for q in (rise, hand, sweep))
    e1 = S * math.cos(a) + U * math.sin(a)
    e2 = S * math.cos(b) + U * math.sin(b)
    n1, n2 = U * math.cos(a) - S * math.sin(a), U * math.cos(b) - S * math.sin(b)
    sh = P(sx * 0.85, 1.05, 0.65)
    el = sh + (e1 * 1.6 - F * 0.35) * s
    wr = sh + (e1 * math.cos(w) + F * math.sin(w)) * 3.3 * s
    tip = wr + (e2 * 0.93 + F * 0.05) * 1.5 * s
    th = fp(0.36, 0.66)
    np_, ns = fp(7, 5), fp(6, 4)
    # secondaries, then primaries from the innermost out: each one lies over the last
    for i in range(ns):
        t = (i + 0.5) / ns
        r = sh + (wr - sh) * (0.05 + 0.93 * t)
        o.add(_feather(r, -F + e1 * (0.12 + 0.18 * t), n1, (3.1 + 0.25 * t) * s, fp(0.52, 0.8), th, -sx * 14, 0.05), 0.04)
    for j in range(np_):
        t = j / (np_ - 1)
        an = math.radians(72 - 74 * t)
        d = e2 * math.cos(an) - F * math.sin(an)
        r = wr + (tip - wr) * t * 0.8
        nn = _n(n1 * (1 - t) + n2 * t) if j < 3 else n2
        o.add(_feather(r, d, nn, (3.5 + 1.35 * math.sin(math.pi * (0.12 + 0.7 * t))) * s, fp(0.44, 0.68), th, -sx * 12, -0.05), 0.04)
    # arm, then coverts on the upper side
    o.add(Tube([sh - e1 * 0.5 * s, el, wr, tip], [0.95 * s, 0.68 * s, max(0.56 * s, fp(0.42, 0.55)), fp(0.4, 0.64)]), 0.25)
    if config.FDM:
        o.add(Ellipsoid((sh + wr) / 2 - F * 0.9 * s, np.array([1.9, 1.5, 0.75]) * s, np.stack([e1, F, n1], 1)), 0.25)
    for row, (off, n, L) in enumerate(((0.75, 6, 1.5), (0.1, 5, 1.3)) if not config.FDM else ()):
        for i in range(n):
            t = (i + 0.5) / n
            r = sh + (wr - sh) * t + (n1 * (0.2 + 0.14 * row) - F * off) * s
            for q in (1, -1):  # above and below the arm
                o.add(_feather(r - n1 * (0 if q > 0 else 0.62 + 0.2 * row) * s, -F + e1 * 0.2 * t - n1 * 0.06 * q, n1, L * s, 0.42, 0.3, -sx * 12), 0.05)
    for i in range(fp(4, 0)):  # primary coverts
        an = math.radians(62 - 17 * i)
        d = e2 * math.cos(an) - F * math.sin(an)
        o.add(_feather(wr + (tip - wr) * i * 0.2 + n2 * 0.22 * s, d, n2, 1.75 * s, 0.36, 0.3, -sx * 12), 0.05)


def _folded(o, P, M, s, sx):
    fp = config.fdm_pick
    S, F, U = M[:, 0] * sx, M[:, 1], M[:, 2]
    o.add(Ellipsoid(P(sx * 1.2, 0.3, 0.35), np.array([0.62, 1.75, 1.1]) * s, M @ rot_matrix(-12, 0, 0)), 0.15)
    for row, (y, L, n) in enumerate(((0.1, 5.0, 4), (0.7, 2.6, 4), (1.4, 1.7, 3))):
        for i in range(n):
            z = 0.95 - 0.52 * i
            out = 1.28 + 0.14 * row - 0.1 * abs(i - 1.2)
            d = -F * 1.0 - U * (0.12 - 0.09 * i) - S * (0.2 if row == 0 else 0.04)
            o.add(_feather(P(sx * out, y - 0.12 * i, z), d, S + U * (0.35 - 0.25 * i), (L - 0.45 * i * (row == 0)) * s, fp(0.44, 0.58), fp(0.36, 0.62), 8 * sx), 0.05)


# ------------------------------------------------------------------ the grave
def _stone(o, c, rad, rng, k=0.12):
    """Field stone: an ellipsoid with flats knocked off it."""
    c, rad = np.asarray(c, float), np.asarray(rad, float)
    R = rot_matrix(*rng.uniform(-18, 18, 2), rng.uniform(0, 180))
    nz = Noise3(1.1, int(rng.integers(1 << 30)), 24)
    pl = [(_n(rng.normal(size=3)), rng.uniform(0.72, 0.9)) for _ in range(9)]

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        l = [sum(R[k_, i] * q[k_] for k_ in range(3)) / rad[i] for i in range(3)]
        d = np.sqrt(l[0] ** 2 + l[1] ** 2 + l[2] ** 2) - 1
        for p, h in pl:
            d = np.maximum(d, p[0] * l[0] + p[1] * l[1] + p[2] * l[2] - h)
        return d * rad.min() * 0.9 + 0.07 * nz(X, Y, Z)
    e = np.abs(R) @ rad + 0.1
    o.add(Func(fn, c - e, c + e), k)


def _helm(o, c, M):
    """Great helm: flat-topped, a ridge down the front, eye slits under a riveted cross, breaths; open below."""
    fp = config.fdm_pick
    rx, ry, h = 2.75, 3.1, 3.3

    def loc(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        return [sum(M[k, i] * q[k] for k in range(3)) for i in range(3)]

    def fn(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        tp = 1 - 0.13 * np.clip(z / h, -0.2, 1) ** 2 - 0.05 * (z < -0.4)
        yf = np.where(y < 0, y * 0.93 + 0.28 * np.abs(x) * (y < 0), y)  # drawn to a ridge in front
        r = np.hypot(x / rx, yf / ry) / tp
        d = (r - 1) * 2.75
        a = np.abs(x)
        band = (np.abs(z - 0.75) < 0.42) | ((a < 0.42) & (y < 0)) | (np.abs(z - h + 0.35) < 0.3) | (np.abs(z + h - 0.35) < 0.35)
        d = d - fp(0.2, 0.15) * band
        slit = (np.abs(z - 0.75) < fp(0.2, 0.28)) & (a > 0.5) & (a < 2.1) & (y < 0)
        d = np.where(slit, d + 0.7, d)
        for bx in fp((0.95, 1.75), (1.4,)):
            for bz in fp((-0.55, -1.3, -2.05), (-0.6, -1.95)):
                d = np.maximum(d, np.where(y < 0, np.minimum(fp(0.24, 0.4) - np.hypot(a - bx, z - bz), d + 0.7), -9))
        cap = z - h - 0.25 * (1 - np.clip(r, 0, 1) ** 2)
        body = np.maximum(d, np.maximum(cap, -z - h))
        return body * 0.8
    e = np.array([4.0, 4.0, 4.4])
    o.add(Func(fn, c - e, c + e), 0.0)
    for x, z in ((0, 0.75), (-2.3, 0.75), (2.3, 0.75), (0, 2.4), (0, -2.3)):  # rivets
        y = -3.15 + 0.1 * z * (z > 1) + (0.95 if x else 0)
        o.add(Sphere(c + M @ np.array([x, y, z]), 0.3), 0.04)


def _sheet(mid, us, vs, th):
    """Cloth: the surface mid(u, v) sampled as overlapping spheres on a grid, evaluated by nearest point."""
    from scipy.spatial import cKDTree
    u, v = np.meshgrid(us, vs, indexing="ij")
    pts = mid(u.ravel(), v.ravel())
    pts = pts[~np.isnan(pts[:, 0])]
    tree = cKDTree(pts)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d, _ = tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=3.0)
        return np.minimum(d, 3.0).reshape(X.shape) - th
    return Func(fn, pts.min(0) - th, pts.max(0) + th)


def _shield(o, c, M, w, h):
    fp = config.fdm_pick
    th = fp(0.5, 0.72)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (sum(M[k, i] * q[k] for k in range(3)) for i in range(3))
        y = y - 0.07 * x * x
        t = np.clip((h * 0.35 - z) / (h * 1.35), 0, 1)
        half = w * np.sqrt(np.clip(1 - t ** 2.2, 0, 1))
        e = np.maximum((np.abs(x) - half) * 0.8, z - h)
        rim = 0.2 * (e > -0.6)
        cross = 0.22 * ((np.abs(x) < 0.55) | (np.abs(z - h * 0.35) < 0.55)) * (y < 0)
        gash = np.abs(x * 0.8 + z * 0.6 - 2.4) < fp(0.17, 0.0)
        return np.maximum(e, np.abs(y) - th - np.maximum(rim, cross) + 0.32 * gash * (y < 0)) * 0.85
    e = np.abs(M) @ np.array([w + 0.3, 1.8, h * 1.05])
    o.add(Func(fn, c - e, c + e), 0.0)


def build(seed=1095):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    W = R + 0.2
    f = Field((-W, -W, H - 0.7), (W, W, H + 38.0), config.vox(0.145))
    o = OpList()

    # ---- cairn
    o.add(Ellipsoid(V(0, 1.0, 0.0), (6.3, 5.6, 5.0)), 0.0)
    for n, r, z, q in ((13, 7.0, 0.9, 1.9), (10, 5.3, 2.7, 1.8), (7, 3.4, 4.4, 1.7), (3, 1.3, 5.3, 1.6)):
        for i in range(n):
            a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / n + r
            _stone(o, V(r * math.cos(a), 1.0 + r * 0.9 * math.sin(a), z), rng.uniform(0.85, 1.15, 3) * (q, q * 0.85, q * 0.68), rng, 0.06)
    # ---- greatsword, point down
    B = rot_matrix(0, 4, -10)
    s0 = V(0, 1.2, 4.0)
    J = lambda x, y, z: s0 + B @ np.array([x, y, z], float)  # noqa: E731

    def blade(X, Y, Z):
        q = (X - s0[0], Y - s0[1], Z - s0[2])
        x, y, z = (sum(B[k, i] * q[k] for k in range(3)) for i in range(3))
        w = 1.45 - 0.35 * (np.abs(z - 4.4 - 0.4 * x) < 0.25) * (x > 0) - 0.3 * (np.abs(z - 7.1 + 0.4 * x) < 0.22) * (x < 0)
        t = fp(0.75, 0.95) - 0.24 * np.clip((np.abs(x) - 0.5) / 0.9, 0, 1) - 0.2 * (np.abs(x) < 0.33)
        return np.maximum(np.maximum(np.abs(x) - w, np.abs(y) - t) * 0.85, np.abs(z - 5) - 6.5)
    o.add(Func(blade, s0 + (-2.6, -2.6, -2), s0 + (2.6, 2.6, 12)), 0.0)
    o.add(Tube([J(-5.4, 0, 10.6), J(-2.5, 0, 11.1), J(0, 0, 11.2), J(2.5, 0, 11.1), J(5.4, 0, 10.6)], [0.85, 0.68, 0.8, 0.68, 0.85]), 0.1)
    o.add(Cone(J(0, 0, 11), J(0, 0, 14), 0.8), 0.1)
    hc = J(0, -0.2, 15.6)
    HM = B @ rot_matrix(7, -5, 12)
    _helm(o, hc, HM)
    # ---- cloak tied to the crossguard, blown to the back
    ph = rng.uniform(0, 6.28, 3)

    def cloth(u, v):  # u across -1..1, v down 0..1
        wd = 4.2 + 2.0 * v
        x = u * wd + 0.8 * v
        y = 1.0 + 0.6 * np.minimum(v * 6, 1) + 4.4 * v ** 1.2 + (0.25 + 0.7 * v) * np.sin(6.5 * u + ph[0] + 0.8 * v) + 0.25 * np.sin(14 * u + 2 * v)
        z = 14.9 - 0.7 * u * u * (1 - v) - 10.8 * v
        end = 0.9 + 0.1 * np.sin(9 * u + ph[1]) + 0.05 * np.sin(23 * u + ph[2])
        hole = np.hypot((u - 0.45) * 5, (v - 0.62) * 9) < 0.75
        p = np.stack([x, y, H + z], 1)
        p[(v > end) | hole] = np.nan
        return p
    o.add(_sheet(cloth, np.linspace(-1, 1, 110), np.linspace(0, 1, 110), fp(0.48, 0.78)), 0.15)
    for sx in (-1, 1):
        for q in (-0.35, 0.35):
            t = np.linspace(0, 2 * math.pi, 10)
            o.add(Tube([J(sx * 3.7 + q, 0.98 * math.cos(k), 10.95 + 0.98 * math.sin(k)) for k in t], [fp(0.36, 0.55)] * 10), 0.08)
    # ---- shield
    SM = rot_matrix(-24, 0, 34) @ rot_matrix(0, 8, 0)
    sc = V(5.0, -4.7, 3.9)
    _shield(o, sc, SM, 2.9, 3.5)
    st = sc + SM @ np.array([0.0, 0.1, 3.5])

    # ---- ravens
    top = hc + HM @ np.array([0, 0, 3.5])
    hx, hy, hz = HM[:, 0], HM[:, 1], HM[:, 2]
    raven(o, top + (0, 0.35, 3.6), (-0.12, -0.85, 0.42), s=1.05, wings=((44, 66, 8), (40, 62, 8)), gape=30, look=(-0.2, -0.9, 0.5),
          feet=((top - hx * 1.05 - hy * 0.2, hz), (top + hx * 1.05 - hy * 0.2, hz)))
    g = J(5.2, 0, 11.5)
    raven(o, g + (0.7, -0.7, 3.2), (0.75, -0.6, 0.12), wings=((62, 78, 0), (24, 48, 6)), look=(0.45, -0.9, -0.15), gape=24,
          feet=((g + (-0.3, -0.2, 0), UP), (g + (0.5, 0.0, -0.1), UP)))
    g = J(-5.0, 0, 11.5)
    raven(o, g + (-1.3, -1.7, 3.0), (0.62, -0.3, 0.42), wings=((58, 74, 0), (34, 58, 0)), look=(0.93, 0.12, 0.32),
          feet=((g + (0.3, -0.2, 0), UP), (g + (-0.5, 0.0, -0.1), UP)))
    raven(o, st + (0.5, -0.3, 3.0), (0.45, -0.85, -0.1), up=(0.1, 0.1, 1), wings=((42, 66, 14), (30, 56, 14)), look=(0.1, -0.9, -0.35),
          feet=((st - SM[:, 0] * 0.8, UP), (st + SM[:, 0] * 0.8, UP)))
    raven(o, V(-6.6, -2.4, 9.6), (-0.5, -0.75, 0.45), wings=((30, 50, 10), (48, 66, 10)), look=(-0.5, -0.85, 0.15), gape=20,
          feet=((V(-6.0, -1.7, 5.3), (-0.5, -0.5, 0.7)), (V(-4.6, -2.8, 5.1), (-0.5, -0.5, 0.7))))
    raven(o, V(-2.8, 7.0, 13.0), (-0.45, 0.75, 0.5), wings=((34, 56, 10), (26, 50, 10)), look=(-0.3, 0.95, 0.2), gape=22,
          feet=((V(-1.6, 5.2, 10.6), (-0.1, 0.9, 0.3)), (V(-3.4, 5.2, 10.6), (-0.1, 0.9, 0.3))))
    raven(o, V(2.8, 7.6, 4.6), (-0.85, -0.12, 0.42), wings=((58, 74, 0), (76, 96, 0)), look=(-0.75, -0.6, 0.45),
          feet=((V(3.3, 7.0, 1.6), UP), (V(3.5, 8.8, 1.0), UP)))
    tie = hc + HM @ np.array([1.9, 2.0, 1.6])
    rb = V(4.6, 5.0, 22.6)
    rib = np.array(spline([tie, tie + (1.4, 1.2, 0.6), (tie + rb) / 2 + (0.3, 1.3, -0.2), rb + (0, 0, -0.1), rb + (0.6, 1.3, -1.4), rb + (0.0, 1.9, -3.2)], 12))

    def ribbon(u, v):
        i = np.clip((v * (len(rib) - 1)).astype(int), 0, len(rib) - 1)
        a = 5.0 * v
        return rib[i] + u[:, None] * 0.75 * np.stack([0.4 * np.sin(a), -0.3 * np.sin(a), np.cos(a) * 0.9 + 0.2], 1)
    o.add(_sheet(ribbon, np.linspace(-1, 1, 14), np.linspace(0, 1, 160), fp(0.4, 0.66)), 0.08)
    raven(o, rb + (0.3, 0.5, 2.8), (0.62, 0.2, 0.62), wings=((30, 55, 6), (46, 66, 6)), look=(0.75, -0.25, 0.3),
          feet=((rb + (0.1, 0.2, 0.2), UP), (rb + (-0.4, -0.2, 0.2), UP)))

    def ring(c, hs, hd, hu):
        t = np.linspace(0, 2 * math.pi, 18)
        q = c - hu * 0.55
        r = fp(0.9, 1.15)
        o.add(Tube([q + (hs * math.cos(k) + hu * math.sin(k)) * r for k in t], [fp(0.36, 0.6)] * 18), 0.05)
        o.add(Ellipsoid(q - hu * (r + 0.15), (0.75, 0.75, 0.5)), 0.05)
    fr = V(-1.9, -7.0, 0)
    raven(o, fr + (0, 0, 5.2), (-0.8, -0.42, 0.34), wings="folded", look=(-0.35, -0.9, 0.0), hold=ring,
          feet=((fr + (0.2, 0.7, 2.0), UP), (fr + (-0.3, -0.8, 2.0), UP)))
    _stone(o, V(-2.6, -7.8, 0.8), (3.0, 2.3, 1.5), rng)
    f.apply_ops(o.ops)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    rq = np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2) - 0.95 * np.clip((Zg - H - 1.0) / 3.0, 0, 1)
    print("clipped at the rim (voxels):", int(((f.d < 0) & (np.broadcast_to(rq, f.d.shape) > 0)).sum()))
    f.d = np.maximum(f.d, np.broadcast_to(rq, f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    zz = np.nonzero((f.d < 0).any(axis=(0, 1)))[0]
    FIG_TOP = float(f.lo[2] + f.h * zz[-1] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda p: -p.volume())
    for p in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if p.volume() > 0.05:
            raise RuntimeError(f"detached piece of {p.volume():.2f} mm3 at {p.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Highest wing tip above the base top."""
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_ravens.py",
#  "items": [
#   {"id": "detail:swarm_of_ravens", "name": "Swarm of Ravens", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.9, "preview": "dnd-minis/previews/detail/swarm_of_ravens.jpg", "hp": 11, "armor_class": 12, "challenge": 0.25, "stat_block": "Swarm of Ravens (SRD 5.2)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills", "ruins", "shadowfell", "swamp", "tomb", "urban"],
#     "features": ["cairn", "feathers", "grave marker", "swarm", "wings"],
#     "gear": ["cloak", "great helm", "greatsword", "shield", "signet ring"],
#     "pose": ["nine ravens mobbing a knight's grave, the leader croaking on top of the helm"],
#     "race": ["raven"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["beak"]}}
#  ]}
# ///
