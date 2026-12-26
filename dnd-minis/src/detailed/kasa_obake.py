"""Kasa-obake, Small, 25 mm base: the haunted paper umbrella of Japanese folklore, a parasol thrown away after long
service that has come to life. It hides among ordinary umbrellas on wet nights, springs out on its one leg, and gives
whoever is passing a great wet lick.

Detail pass, sculpted from scratch:
- Pose: coming down from a leap in a puddle, pitched forward with its paper billowing. The traveller has fled, so it
  licks the next best thing: the little stone Jizo beside the path.
- Umbrella: sixteen ribs with oil-paper panels sagging between them, a raised ring (the "snake eye" pattern), a hem laced with thread,
  two tears that show the hollow inside, a stitched patch, a snapped rib, and a tied paper cap on the crown. Shaft, runner
  and spreaders show underneath.
- Face: one bulging eye under a heavy, creased lid, and a wide grin with worn teeth, pushed out of the paper. The tongue is a broad,
  grooved ribbon that lies over the statue's head.
- Leg: thigh, kneecap, shin and calf, hairy, with a bare foot in a high two-toothed geta tipped on to its front tooth.
- Base: wet flagstones, the splash standing up round the clog, the Jizo with its bib and jewel on a lotus seat, and what the
  traveller dropped: a paper lantern and one straw sandal. Maple leaves.
In FDM the thin parts are thicker, and the tears, lower teeth, leg hair, wood grain, threads and paper creases are left out.

Folklore yokai (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.rusalka import _limb

META = {"name": "Kasa-obake", "diam": 25.0, "size": "S", "height": 22.5, "color": (176, 80, 64)}
TAGS = {"category": "monster", "race": "kasa-obake", "creature_type": "fey", "role": "trickster",
        "weapons": ["tongue"], "gear": ["geta"], "armor": "none",
        "features": ["one eye", "long tongue", "umbrella", "one leg", "grin", "torn paper", "stone statue", "paper lantern"],
        "pose": "landing from a leap in a puddle, licking a stone jizo"}
HEAD_TOP = None
A = lambda v: np.asarray(v, float)  # noqa: E731

NRIB, HC = 16, 10.2  # ribs; canopy height above the hem
# canopy frame: x to its left, y forward, z up the shaft; origin at the centre of the hem
M = rot_matrix(20, -9, 12) @ np.diag([1.0, -1.0, 1.0])
C0 = A([-0.7, 1.3, 10.6])
JIZO = A([6.7, -5.7, 0.0])


def P(x, y, z):
    return C0 + M @ A([x, y, z])


def _prof(w):
    """Canopy radius at height w above the hem: a shallow bell that flares at the hem."""
    t = np.clip(w / HC, 0.0, 1.0)
    return 0.8 + 5.4 * (1 - t) ** 0.86 + 0.8 * (1 - t) ** 5


def _on(a, w, out=0.0):
    """Point on the canopy at angle a from straight ahead (positive to its left), height w, moved out along the normal."""
    r = float(_prof(w))
    s = (float(_prof(w + 0.05)) - float(_prof(w - 0.05))) / 0.1
    n = _n(A([math.sin(a), math.cos(a), -s]))
    return P(r * math.sin(a), r * math.cos(a), w) + M @ n * out


def _nrm(a, w):
    return _n(_on(a, w, 1.0) - _on(a, w))


# ------------------------------------------------------------------ umbrella
def _local(X, Y, Z):
    d = (X - C0[0], Y - C0[1], Z - C0[2])
    return tuple(M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))


def _canopy(f):
    pick = config.fdm_pick
    wall = pick(1.05, 1.7)
    nz = Noise3(1.3, 5)

    def fn(X, Y, Z):
        x, y, w = _local(X, Y, Z)
        r, a = np.sqrt(x * x + y * y), np.arctan2(x, y)
        t = np.clip(w / HC, 0, 1)
        mid = np.abs(np.sin(NRIB * a / 2))  # 0 on a rib, 1 between
        face = np.exp(-(a / 0.62) ** 4)
        R = _prof(w) * (1 - (0.035 + 0.055 * (1 - t)) * mid * (1 - 0.8 * face))
        R = R + 0.35 * (1 - t) ** 4 * np.sin(2 * a + 0.9)  # billowing hem
        ring = pick(0.13, 0.2) * np.clip((0.95 - np.abs(w - 5.4)) / 0.12, 0, 1) * (1 - face)
        crease = pick(0.05, 0.0) * nz(X, Y, Z)
        zz = np.abs((NRIB * a / math.pi) % 2 - 1)  # thread laced to and fro through the hem
        for q in (zz, 1 - zz):
            crease = crease + pick(0.13, 0) * np.exp(-((w - 1.25 - 0.75 * q) / 0.13) ** 2) * (1 - face)
        out = np.maximum((r - R - ring - crease) * 0.8, w - HC)
        hem = (0.75 * mid ** 1.6 + 0.3 * np.sin(3 * a + 1.0) - w) * 0.8
        inn = smax((r - R + wall) * 0.8, w - 5.6 + 0.4 * r, 0.3)
        inn = smax(inn, y - 0.4 * _prof(w), 0.5)  # solid behind the face
        return smax(smax(out, hem, pick(0.25, 0.4)), -inn, pick(0.25, 0.4))
    f.add(Func(fn, C0 - 11.5, C0 + 11.5))


def _ribs(f):
    pick = config.fdm_pick
    for j in range(NRIB):
        a = 2 * math.pi * j / NRIB
        c = (a + math.pi) % (2 * math.pi) - math.pi
        lo = 3.4 if j == 11 else (2.6 if abs(c) < 0.3 else -0.35)  # one snapped rib; the middle ones end above the mouth
        ws = np.linspace(lo, HC - 0.5, 9)
        rr = lambda w: float(_prof(w)) + 0.35 * (1 - np.clip(w / HC, 0, 1)) ** 4 * math.sin(2 * a + 0.9) - 0.06  # noqa: E731
        if abs(c) > 0.3:
            f.add(_limb([P(rr(w) * math.sin(a), rr(w) * math.cos(a), w) for w in ws], [pick(0.33, 0.52)] * 9, 3), k=0.08)
        if j == 11:  # snapped, its lower half sticking out
            p = _on(a, 3.5)
            f.add(_limb([p, p + _nrm(a, 3.5) * 0.9 - M[:, 2] * 0.9, p + _nrm(a, 3.5) * 2.0 - M[:, 2] * 1.5], [pick(0.4, 0.58), pick(0.38, 0.56), pick(0.31, 0.54)], 5), k=0.08)
        if j % 2 == 1 and abs(c) > 0.5:  # spreaders
            f.add(Cone(P(0, 0, 2.2), P(4.6 * math.sin(a), 4.6 * math.cos(a), 1.5), pick(0.36, 0.55)), k=0.12)
    f.add(Cone(P(0, 0, 5), P(0, 0, 0), 0.8), k=0.3)  # shaft
    f.add(Cone(P(0, 0, 2.7), P(0, 0, 1.7), 1.15), k=0.12)  # runner
    # paper cap tied over the crown
    f.add(Cone(P(0, 0, HC - 1.9), P(0, 0, HC + 0.3), 1.75, 1.05), k=0.1)
    for j in range(8):
        a = 2 * math.pi * (j + 0.3) / 8
        d = A([math.sin(a), math.cos(a), 0])
        f.add(_limb([C0 + M @ (d * 1.0 + A([0, 0, HC - 0.2])), C0 + M @ (d * 1.75 + A([0, 0, HC - 1.5])), C0 + M @ (d * 2.35 + A([0, 0, HC - 2.45 - 0.25 * (j % 2)]))], [0.42, 0.55, pick(0.42, 0.55)], 5), k=0.22)
    up = M[:, 2]
    f.add(Torus(P(0, 0, HC + 0.1), up, 1.0, pick(0.32, 0.5)), k=0.05)
    f.add(_limb([P(0, 0, HC), P(0.0, 0, HC + 1.0), P(0.05, -0.05, HC + 2.0)], [0.85, 0.7, 0.62], 5), k=0.15)
    f.add(Ellipsoid(P(0.5, 0.95, HC + 0.1), (0.5, 0.42, 0.42), M), k=0.12)  # knot


def _tears(f):
    """Two rents in the paper (left flank and back) with curling edges, and a stitched patch."""
    pick = config.fdm_pick
    rents = ((2 * math.pi * 4.5 / NRIB, 2.9, 1.5, 0.58), (2 * math.pi * 8.5 / NRIB, 2.6, 1.7, 0.62))
    for a, w, ln, wd in pick(rents, ()):
        n, u = _nrm(a, w), _n(_on(a, w + 0.5) - _on(a, w - 0.5))
        s = np.cross(n, u)
        c = _on(a, w)
        R = np.stack([s, n, u], 1)
        for q, e, z in (((0, 0.3), ln * 0.62, 8), ((0.12, -0.75), ln * 0.55, -14)):
            f.sub(Ellipsoid(c + s * q[0] + u * q[1], (wd, 1.7, e), R @ rot_matrix(0, z, 0)), k=0.14)
        for sg, z in ((1, 0.3), (-1, -0.45)):  # curled flaps
            b = c + s * sg * (wd + 0.05) + u * z - n * 0.35
            f.add(_limb([b - u * 0.5, b + n * 0.42 + s * sg * 0.05, b + n * 0.5 + u * 0.4 + s * sg * 0.3], [pick(0.32, 0.5), pick(0.36, 0.52), pick(0.31, 0.5)], 5), k=0.12)
    a, w = 2 * math.pi * 6.5 / NRIB, 3.0
    n, u = _nrm(a, w), _n(_on(a, w + 0.5) - _on(a, w - 0.5))
    R = np.stack([np.cross(n, u), n, u], 1) @ rot_matrix(0, 9, 0)
    L = Local(_on(a, w, -0.12), R)
    f.add(L.box((0, 0, 0), (0.95, 0.38, 1.0), 0.12), k=0.05)
    if not config.FDM:
        for x, z in ((-0.95, 0.5), (-0.95, -0.4), (0.95, 0.4), (0.95, -0.5), (-0.4, 1.0), (0.45, 1.0), (0.4, -1.0), (-0.45, -1.0)):
            e = A([0.32, 0, 0]) if abs(x) > 0.9 else A([0, 0, 0.32])
            q = A([x, 0.28, z])
            f.add(L.cone(q - e, q + e, 0.16), k=0.05)


# ------------------------------------------------------------------ face
class Ribbon(Prim):
    """Flat tongue along points Q with side vectors S, half widths w and half thicknesses h; grooved down the middle."""

    def __init__(self, Q, S, w, h, groove=0.0, n=160):
        k = np.linspace(0, 1, len(Q))
        t = np.linspace(0, 1, n)
        c = CubicSpline(k, A(Q))
        self.Q = c(t)
        T = c(t, 1)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        s = CubicSpline(k, A(S))(t)
        s = s - self.T * (s * self.T).sum(1)[:, None]
        self.S = s / np.linalg.norm(s, axis=1)[:, None]
        self.N = np.cross(self.T, self.S)
        kk = lambda v: np.interp(t, np.linspace(0, 1, len(v)), v)  # noqa: E731
        self.w, self.h, self.g = kk(w), kk(h), groove
        self.tree = cKDTree(self.Q)

    def bbox(self):
        m = self.w.max()
        return self.Q.min(0) - m, self.Q.max(0) + m

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        i = self.tree.query(p, workers=-1)[1]
        q = p - self.Q[i]
        a, b, n = ((q * V[i]).sum(1) for V in (self.T, self.S, self.N))
        w, h = self.w[i], self.h[i]
        end = np.where((i == 0) | (i == len(self.Q) - 1), a, 0)
        n = np.abs(n) + self.g * np.exp(-(b / 0.22) ** 2) * (n > 0)
        # rounded slab: distance to a flat strip of half width w - h, less h
        e = np.maximum(np.abs(b) - (w - h), 0)
        return ((np.sqrt(e * e + n * n + end * end) - h) * 0.85).reshape(X.shape)


EA, EW, ER = 0.0, 5.75, 2.2  # eye: angle, height on the canopy, radius
MW, MA = 2.0, 0.60  # mouth: height, half angle


def _lip(s, sg):
    """Outline of the mouth: s from -1 to 1 across it, sg 1 the upper lip, -1 the lower. Returns (a, w)."""
    b = math.sqrt(max(1 - s * s, 0.0))
    return s * MA, MW + 1.0 * s * s + (0.68 if sg > 0 else -1.4) * b


def _face(f):
    pick = config.fdm_pick
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    # flesh under the paper: muzzle, cheeks, brow
    n = _nrm(0, MW)
    F = np.stack([M[:, 0], n, np.cross(M[:, 0], n)], 1)
    ad(Ellipsoid(_on(0, MW + 0.15, -0.75), (3.3, 1.55, 1.9), F), 0.6)
    for s in (-1, 1):
        ad(Ellipsoid(_on(s * 0.62, MW + 1.35, -0.25), (0.95, 0.8, 0.8), F), 0.5)
    # ---- eye
    look = _n(_nrm(0, EW) + A([0.24, -0.35, -0.22]))  # rolls down toward the statue
    c = _on(EA, EW, 0.15)
    en = _nrm(0, EW)
    side = M[:, 0]
    upv = np.cross(side, en)
    upv = upv if upv @ M[:, 2] > 0 else -upv
    ad(Ellipsoid(c - en * 0.75, (2.75, 1.6, 2.6), np.stack([side, en, upv], 1)), 0.7)
    cut(Sphere(c + en * 0.5, ER + 0.05), 0.25)
    ad(Sphere(c, ER), 0.12)
    f.apply_ops(ops)
    ops.clear()

    def lid(ax, r, cutoff, k):
        ax = _n(ax)

        def fn(X, Y, Z):
            x, y, z = X - c[0], Y - c[1], Z - c[2]
            d = np.sqrt(x * x + y * y + z * z)
            v = x * ax[0] + y * ax[1] + z * ax[2]
            b = x * side[0] + y * side[1] + z * side[2]
            rr = r + pick(0.07, 0.0) * np.sin(5.5 * v) * np.clip(v, 0, 1)
            return smax(d - rr, (cutoff + 0.07 * b * b - v) * 0.9, 0.34)
        ops.append(("add", Func(fn, c - r - 0.2, c + r + 0.2), k))
    lid(upv + en * 0.42 + side * 0.10, ER + pick(0.42, 0.6), 1.18, 0.16)
    lid(-upv + en * 0.10, ER + pick(0.36, 0.55), 1.66, 0.16)
    u1 = _n(np.cross(look, upv))
    u2 = np.cross(u1, look)
    LR = np.stack([u1, u2, look], 1)
    ad(Torus(c + look * (ER * 0.84), look, ER * 0.5, pick(0.17, 0.26)), 0.05)  # iris
    cut(Ellipsoid(c + look * (ER + 0.02), (0.6, 0.6, 0.5), LR), 0.05)  # pupil
    ad(Sphere(c + look * (ER - 0.1) + u2 * 0.42 - u1 * 0.4, pick(0.27, 0.0001)), 0.03)  # glint
    # brow: heavy folds over the lid, meeting in a frown
    for s in (-1, 1):
        q = [c + side * s * x + upv * z + en * y for x, z, y in ((0.0, 2.35, 0.3), (1.0, 2.85, 0.1), (2.2, 2.35, -0.6), (2.9, 1.1, -1.25))]
        ad(_limb(q, [0.6, 0.72, 0.6, 0.45], 6), 0.6)
        if not config.FDM:
            for i in range(3):  # crow's feet
                d = math.radians(25 - 24 * i)
                b = c + side * s * 2.35 - en * 0.62 + upv * (0.2 - 0.45 * i)
                ad(_limb([b, b + side * s * 0.7 * math.cos(d) - en * 0.45 + upv * 0.7 * math.sin(d)], [0.2, 0.16], 3), 0.1)
    # ---- mouth
    for s in np.linspace(-0.93, 0.93, 13):
        (a, w1), (_, w0) = _lip(s, 1), _lip(s, -1)
        h = (w1 - w0) / 2
        nn = _nrm(a, (w0 + w1) / 2)
        t = _n(_on(a + 0.05, 2) - _on(a - 0.05, 2))
        cut(Ellipsoid(_on(a, (w0 + w1) / 2, 0.55), (0.55, pick(1.6, 1.2), h * pick(1.12, 1.0)), np.stack([t, nn, np.cross(t, nn)], 1)), 0.08)
    for sg in (1, -1):
        L = [_lip(s, sg) for s in np.linspace(-1, 1, 15)]
        rr = 0.33 + 0.16 * np.sin(np.linspace(0, math.pi, 15))
        ad(_limb([_on(a, w, 0.72 + (0.1 if sg < 0 else 0)) for a, w in L], list(np.maximum(rr, pick(0, 0.6))), 3), pick(0.18, 0.3))
    for s, ln, r in ((-0.74, 0.55, 0.36), (-0.47, 0.8, 0.42), (-0.17, 0.6, 0.4), (0.15, 0.85, 0.43), (0.46, 0.62, 0.4), (0.74, 0.5, 0.35)):
        a, w = _lip(s, 1)
        t = _n(_on(a + 0.05, w) - _on(a - 0.05, w))
        q = _on(a, w - 0.2 - ln / 2, 0.65)
        nn = _nrm(a, w)
        ad(Box(q, (r, pick(0.32, 0.55), ln / 2 + 0.3), 0.14, np.stack([t, nn, np.cross(t, nn)], 1)), pick(0.08, 0.2))
    for s, ln in pick(((-0.62, 0.5), (-0.36, 0.42)), ()):  # two left below
        a, w = _lip(s, -1)
        q = _on(a, w + 0.2, 0.5)
        ad(Cone(q, q + M[:, 2] * ln, pick(0.42, 0.6), pick(0.36, 0.55)), 0.15)
    f.apply_ops(ops)


def _tongue(f):
    pick = config.fdm_pick
    h = JIZO + A([0, 0, 6.35])  # centre of the statue's head
    a = _on(0.08, MW - 0.35, -0.9)
    b = _on(0.1, MW - 0.45, 0.8)
    Q = [a, b, b * 0.6 + h * 0.4 + A([0.0, -1.5, 0.35]), h + A([-1.35, -0.75, 1.3]), h + A([0.15, -0.35, 1.85]), h + A([1.55, -0.25, 0.75]), h + A([1.95, -0.5, -0.75]), h + A([2.75, -0.75, -1.35])]
    S = [M[:, 0], M[:, 0], (0.55, 0.75, 0.0), (0.1, 1, -0.05), (0.0, 1, 0.0), (0, 1, 0), (0, 1, 0.05), (0.1, 1, 0.1)]
    f.add(Ribbon(Q, S, [1.15, 1.3, 1.3, 1.25, 1.25, 1.15, 0.95, 0.62], [pick(0.5, 0.65)] * 7 + [pick(0.42, 0.6)], groove=0.2), k=0.12)


# ------------------------------------------------------------------ leg
class Posed(Prim):
    """A primitive built round the origin, turned by R and moved to c."""

    def __init__(self, prim, R, c):
        self.q, self.R, self.c = prim, A(R), A(c)

    def bbox(self):
        lo, hi = self.q.bbox()
        m, e = (A(lo) + A(hi)) / 2, (A(hi) - A(lo)) / 2
        m, e = self.c + self.R @ m, np.abs(self.R) @ e
        return m - e, m + e

    def __call__(self, X, Y, Z):
        d = (X - self.c[0], Y - self.c[1], Z - self.c[2])
        return self.q(*(self.R[0, i] * d[0] + self.R[1, i] * d[1] + self.R[2, i] * d[2] for i in range(3)))


FR = rot_matrix(11, 0, 6)  # foot and geta, toes down
ANK = A([-0.25, 1.75, 4.75])
KNEE = A([0.25, -1.75, 8.1])
FS = 1.22


def _leg(f, rng):
    pick = config.fdm_pick
    hip = P(0, -0.1, 0.9)
    d = _n(ANK - KNEE)
    th = _n(KNEE - hip)
    ops = [("add", _limb([hip, hip * 0.5 + KNEE * 0.5 + A([0, 0.1, 0.05]), KNEE], [1.65, 1.6, 1.08], 6), 0.3),
           ("add", _limb([KNEE, KNEE * 0.62 + ANK * 0.38, ANK + d * -0.5, ANK], [1.08, 1.12, 0.74, 0.74], 6), 0.35)]
    back = _n(A([0, 1.0, 0.75]))
    m = KNEE * 0.62 + ANK * 0.38
    x = _n(np.cross(d, back))
    for s in (-1, 1):  # calf heads, thigh muscles
        ops.append(("add", Ellipsoid(m + back * 0.5 + x * s * 0.45, (0.7, 0.75, 1.55), np.stack([x, np.cross(d, x), d], 1)), 0.25))
        t = hip * 0.35 + KNEE * 0.65
        ops.append(("add", Ellipsoid(t + x * s * 0.62 - _n(np.cross(th, x)) * -0.3, (0.62, 0.7, 1.35), np.stack([x, np.cross(th, x), th], 1)), 0.25))
    ops += [("add", Ellipsoid(KNEE + A([0, -0.72, -0.05]), (0.72, 0.5, 0.78), rot_matrix(-12, 0, 0)), 0.18),  # kneecap
            ("add", _limb([KNEE + A([0, -0.6, -0.8]), m - back * 0.95], [0.4, 0.3], 4), 0.25),  # shin
            ("add", _limb([m + back * 0.7 + d * 0.9, ANK + A([0, 0.55, 0.3])], [0.42, 0.36], 4), 0.25)]  # Achilles tendon
    o = A([0, 0, 0])
    body, det = bare_foot_ops(o, (0, -1.0, 0), -1.5 * FS + 0.12, s=FS)
    if config.FDM:
        det = [q for q in det if q[0] == "add"]
    ops += [(q, Posed(p, FR, ANK), k) for q, p, k in body + det]
    f.apply_ops(ops)
    # hair combed down the shin and calf
    if not config.FDM:
        for i in range(40):
            t = 0.3 + 0.5 * ((i * 0.618) % 1)
            a = rng.uniform(0, 2 * math.pi)
            q = KNEE + (ANK - KNEE) * t
            e = _n(np.cross(d, (0.2, 1, 0.3)))
            n = e * math.cos(a) + np.cross(d, e) * math.sin(a)
            p = f.surface_point(q, n, 2.6)
            if p is not None:
                j = n * 0.02 + _n(np.cross(d, n)) * rng.uniform(-0.2, 0.2)
                f.add(_limb([p - n * 0.16 - d * 0.25, p + d * 0.1 + j - n * 0.08, p + d * 0.5 + j * 2 - n * 0.06], [0.12, 0.17, 0.12], 4), k=0.06)
    # ---- geta
    G = Local(ANK + FR @ A([0, -1.35 * FS, -1.5 * FS]), FR)
    ht = pick(0.4, 0.55)

    def board(X, Y, Z):
        d_ = (X - G.c[0], Y - G.c[1], Z - G.c[2])
        x_, y_, z_ = (FR[0, i] * d_[0] + FR[1, i] * d_[1] + FR[2, i] * d_[2] for i in range(3))
        grain = pick(0.045, 0) * np.sin(9 * x_ + 0.9 * np.sin(0.9 * y_))
        w = 1.42 - 0.02 * y_ ** 2
        return smax(smax(np.abs(x_) - w, np.abs(y_) - 3.15, 0.55), np.abs(z_ + ht) - ht + grain, 0.12) * 0.9
    f.add(Func(board, G.c - 4.2, G.c + 4.2), k=0.05)
    for y in (-1.35, 1.45):
        f.add(G.box((0, y, -2 * ht - 0.75), (1.3, pick(0.42, 0.58), 0.95), 0.08), k=0.08)
    v = A([0.2, -1.62 * FS + 0.4, 0.55])
    f.add(G.cone(v - A([0, 0, 0.7]), v + A([0, 0, 0.35]), pick(0.32, 0.5)), k=0.05)
    for s in (-1, 1):
        f.add(_limb([G.p(v + A([0, 0, 0.35])), G.p((s * 0.85, -0.7, 1.28)), G.p((s * 1.22, 0.6, 0.75)), G.p((s * 1.12, 1.25, -0.1))], [pick(0.33, 0.52), pick(0.4, 0.55), pick(0.4, 0.55), pick(0.36, 0.52)], 6), k=0.06)


# ------------------------------------------------------------------ base
PC = A([0.05, -0.5])  # centre of the puddle


def _ground(f, R_top, seed):
    pick = config.fdm_pick

    def fn(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        hf = heightfield("flagstone", X, Y, seed)
        top = -0.15 + (hf + 0.15) * np.clip((R_top - 0.15 - r) / 0.9, 0, 1)
        x, y = X - PC[0], (Y - PC[1]) * 0.8
        q, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        edge = 5.3 + 0.55 * np.sin(2 * a + 0.4) + 0.35 * np.sin(5 * a) + 0.2 * np.sin(9 * a + 1)
        water = 0.42 + pick(0.12, 0.1) * np.sin(4.6 * q) * np.clip(1.25 - q / 6, 0, 1)
        g = np.minimum(Z - top, smax(Z - water, (q - edge) * 0.6, 0.35))
        return np.broadcast_to(g * 0.8, np.broadcast_shapes(X.shape, Y.shape, Z.shape))
    f.add(Func(fn, (-12.5, -12.5, -0.7), (12.5, 12.5, 1.0)))


def _splash(f):
    """Crown of water thrown up round the clog."""
    pick = config.fdm_pick
    th = pick(0.38, 0.62)

    def crown(X, Y, Z):
        x, y = X - PC[0] + 0.1, (Y - PC[1]) * 0.68
        q, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        lean = 2.6 + 0.42 * np.clip(Z, 0, 3) + 0.10 * Z * Z
        top = 1.45 + 0.35 * np.sin(2 * a + 2.2) + 0.5 * np.cos(9 * a + 0.7 * np.sin(2 * a))
        return smax((np.abs(q - lean) - th * (1.25 - 0.18 * Z)) * 0.75, (Z - top) * 0.6, 0.25)
    f.add(Func(crown, (PC[0] - 5, PC[1] - 7, 0), (PC[0] + 5, PC[1] + 7, 2.6)), k=0.35)
    for i in range(9):  # beads on the points
        a0 = 2 * math.pi * i / 9
        a = a0
        for _ in range(8):
            a = a0 - 0.7 * math.sin(2 * a) / 9
        z = 1.75 + 0.35 * math.sin(2 * a + 2.2)
        q = 2.6 + 0.42 * z + 0.1 * z * z
        p = A([PC[0] - 0.1 + q * math.cos(a), PC[1] + q * math.sin(a) / 0.68, z])
        o = _n(A([math.cos(a), math.sin(a), 0]))
        f.add(_limb([p - A([0, 0, 0.5]) - o * 0.2, p + o * 0.12, p + o * 0.3 + A([0, 0, 0.3])], [pick(0.4, 0.68), pick(0.34, 0.62), pick(0.38, 0.6)], 5), k=0.2)


def _jizo(f):
    """Stone Jizo: lotus seat, robe, a jewel held in both hands, cloth bib, a calm round face."""
    pick = config.fdm_pick
    L = Local(JIZO, rot_matrix(0, 0, 10), 1.0)
    nz = Noise3(0.8, 9)

    def seat(X, Y, Z):
        x, y = X - JIZO[0], Y - JIZO[1]
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        pet = np.abs(np.cos(5 * a))
        return smax(r - 1.95 - 0.28 * pet * np.clip(Z / 1.2, 0, 1), Z - 1.25 - 0.1 * pet, 0.25) * 0.8
    f.add(Func(seat, JIZO - A([2.5, 2.5, 0.5]), JIZO + A([2.5, 2.5, 1.6])), k=0.1)

    def robe(X, Y, Z):
        x, y = X - JIZO[0], Y - JIZO[1]
        r, a = np.sqrt(x * x + (y * 1.12) ** 2), np.arctan2(y, x)
        t = np.clip((Z - 1.0) / 4.2, 0, 1)
        R = 1.72 - 0.3 * t - 0.75 * t ** 5 + pick(0.09, 0) * np.sin(9 * a) * (1 - t)
        return smax(r - R - 0.04 * nz(X, Y, Z), Z - 5.15, 0.5) * 0.85
    f.add(Func(robe, JIZO + A([-2.2, -2.2, 0.8]), JIZO + A([2.2, 2.2, 5.4])), k=0.08)
    for s in (-1, 1):  # sleeves to the joined hands
        f.add(_limb([L.p((s * 1.25, 0.0, 4.4)), L.p((s * 1.45, -0.5, 3.2)), L.p((s * 0.5, -1.75, 3.05))], [0.55, 0.62, 0.46], 6), k=0.12)
        f.add(_limb([L.p((s * 0.95, -1.05, 2.6)), L.p((s * 0.9, -1.3, 1.7))], [0.5, 0.42], 4), k=0.12)
    h = A([0, -0.1, 6.35])
    f.add(L.ell(h, (1.42, 1.42, 1.5)), k=0.12)
    f.add(L.ell(h + A([0, -0.45, -0.55]), (1.12, 0.95, 0.85)), k=0.3)
    for s in (-1, 1):
        f.add(L.ell(h + A([s * 1.38, 0.05, -0.2]), (0.26, 0.36, 0.62)), k=0.08)  # ears
    # bib
    def bib(X, Y, Z):
        q = (X - JIZO[0], Y - JIZO[1], Z)
        R = L.R
        x, y = R[0, 0] * q[0] + R[1, 0] * q[1], R[0, 1] * q[0] + R[1, 1] * q[1]
        r = np.sqrt(x * x + y * y)
        z = Z - 4.95 + 0.25 * r
        sh = 1.3 + 0.62 * np.clip(-z, -0.5, 2)
        return smax(smax(np.abs(r - sh) - pick(0.32, 0.5), np.sqrt(x * x + (z * 1.05) ** 2) - 1.45, 0.12), y - 0.2, 0.1) * 0.75
    f.add(Func(bib, JIZO + A([-2.4, -2.8, 2.6]), JIZO + A([2.4, 1, 5.4])), k=0.05)
    f.add(L.sphere((0, -2.05, 3.62), 0.72), k=0.05)  # wish-granting jewel in both hands
    for s in (-1, 1):
        f.add(L.ell((s * 0.58, -2.05, 3.3), (0.36, 0.5, 0.42), rot_matrix(0, s * 35, 0)), k=0.08)
    f.add(Torus(L.p((0, -0.05, 5.0)), (0, 0.12, 1), 1.05, pick(0.33, 0.52)), k=0.06)
    # face
    e = h + A([0, -0.1, 0])
    for s in (-1, 1):
        f.sub(_limb([L.p(e + A(q)) for q in ((s * 0.22, -1.42, -0.2), (s * 0.52, -1.33, -0.3), (s * 0.85, -1.12, -0.17))], [pick(0.09, 0.14), pick(0.14, 0.18), pick(0.09, 0.14)], 5), k=0.05)
    if not config.FDM:
        f.add(L.ell(e + A([0, -1.34, -0.5]), (0.2, 0.17, 0.3)), k=0.1)
    f.sub(_limb([L.p(e + A(q)) for q in ((-0.36, -1.33, -0.88), (0, -1.45, -1.0), (0.36, -1.33, -0.88))], [pick(0.09, 0.14)] * 3, 5), k=0.05)


def _lantern(f):
    """Collapsible paper lantern (chochin) lying where the traveller dropped it, its carrying stick beside it."""
    pick = config.fdm_pick
    R = rot_matrix(0, 86, -36)  # its axis lies along local z
    c = A([-5.7, -6.1, 1.7])

    def body(X, Y, Z):
        d = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * d[0] + R[1, i] * d[1] + R[2, i] * d[2] for i in range(3))
        r = np.sqrt(x * x + y * y)
        t = np.clip(np.abs(z) / 2.0, 0, 1)
        s = 1.62 * np.sqrt(1 - 0.62 * t ** 2.4) - pick(0.16, 0.14) * np.abs(np.sin(math.pi * z / pick(0.62, 1.0))) ** 1.5 * -1 - 0.16
        return smax(r - s, np.abs(z) - 2.0, 0.08) * 0.8
    f.add(Func(body, c - 2.8, c + 2.8), k=0.05)
    w = R[:, 2]
    for s in (-1, 1):
        f.add(Cone(c + w * s * 1.9, c + w * s * 2.2, 0.98), k=0.08)
    f.sub(Sphere(c + w * 3.45, 0.75), k=0.15)  # dished end
    e = c - w * 2.2
    f.add(_limb([e + A([0, 0, 0.7]), e - w * 0.95, e - A([0, 0, 0.75])], [pick(0.32, 0.52)] * 3, 6), k=0.06)
    f.add(Cone(A([-8.9, -2.6, 0.55]), A([-4.9, -2.2, 0.55]), pick(0.36, 0.52)), k=0.06)


def _sandal(f):
    """Straw sandal (waraji), lost in flight."""
    pick = config.fdm_pick
    c, R = A([7.7, 3.4, 0.62]), rot_matrix(5, 0, -28)
    L = Local(c, R)

    def sole(X, Y, Z):
        d = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * d[0] + R[1, i] * d[1] + R[2, i] * d[2] for i in range(3))
        w = 1.12 - 0.12 * np.cos(1.5 * y)
        weave = pick(0.09, 0) * np.cos(6.5 * y) * np.cos(5.6 * x)
        return smax(smax(np.abs(x) - w, np.abs(y) - 2.35, 0.8), np.abs(z) - pick(0.36, 0.5) - weave, 0.15) * 0.75
    f.add(Func(sole, c - 2.9, c + 2.9), k=0.05)
    for s in (-1, 1):
        f.add(_limb([L.p((0, -1.45, 0.2)), L.p((s * 0.55, -0.6, 0.85)), L.p((s * 1.0, 0.5, 0.75)), L.p((s * 0.95, 1.0, 0.1))], [pick(0.32, 0.52)] * 4, 6), k=0.08)


def _leaf(f, c, rot, s):
    """Maple leaf lying on the wet stone: five pointed lobes, veins and a stem."""
    pick = config.fdm_pick
    c = A(c)
    lobes = [(math.radians(a) + rot, L * s) for a, L in ((0, 1.75), (48, 1.5), (-48, 1.5), (100, 1.05), (-100, 1.05))]

    def fn(X, Y, Z):
        x, y = X - c[0], Y - c[1]
        g = None
        for a, L in lobes:
            u, v = x * math.cos(a) + y * math.sin(a), np.abs(-x * math.sin(a) + y * math.cos(a))
            t = np.clip(u / L, 0, 1)
            d = np.maximum(v - 0.40 * s * np.sqrt(t * (1 - t) * 4) * (1.25 - 0.5 * t) - pick(0.12, 0.2), np.maximum(u - L, -u))
            vein = np.exp(-(v / 0.11) ** 2) * (u > 0) * (1 - t)
            g = (d, vein) if g is None else (np.minimum(g[0], d), np.maximum(g[1], vein))
        r2 = x * x + y * y
        return smax(g[0] * 0.7, Z - c[2] - 0.06 * r2 / s - pick(0.1, 0) * g[1], 0.08) * 0.85
    f.add(Func(fn, c - A([1.9 * s, 1.9 * s, 0.9]), c + A([1.9 * s, 1.9 * s, 0.5])), k=0.04)
    e = -A([math.cos(rot), math.sin(rot), 0])
    f.add(_limb([c - A([0, 0, 0.1]), c + e * 0.8 * s, c + e * 1.4 * s + A([-e[1], e[0], 0]) * 0.3], [pick(0.28, 0.54)] * 3, 4), k=0.15)


def build(seed=100):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 24.0), config.vox(0.085))
    _canopy(f)
    _ribs(f)
    _tears(f)
    _face(f)
    _leg(f, rng)
    g = Field((-R, -R, -0.7), (R, R, 24.0), f.h)
    _ground(g, R_top, seed)
    _splash(g)
    _jizo(g)
    _lantern(g)
    _sandal(g)
    for c, a, s in (((-9.3, 1.6, 0.5), 0.6, 1.0), ((-4.6, 8.6, 0.5), 2.2, 1.15), ((3.6, 9.0, 0.5), -0.5, 0.95), ((1.2, -10.0, 0.5), 1.9, 0.9)):
        _leaf(g, c, a, s)
    _tongue(g)
    f.d = -smax(-f.d, -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(P(0, 0, HC + 2.6)[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:], [tuple(round(v, 1) for v in p.bounding_box()) for p in parts if p.volume() < 300][:8])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Tip of the umbrella above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kasa_obake.py",
#  "items": [
#   {"id": "detail:kasa_obake", "name": "Kasa-obake", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.5, "preview": "dnd-minis/previews/detail/kasa_obake.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple"],
#     "features": ["grin", "long tongue", "one eye", "one leg", "paper lantern", "stone statue", "torn paper", "umbrella"],
#     "gear": ["geta"],
#     "origin": ["japanese"],
#     "pose": ["landing from a leap in a puddle, licking a stone jizo"],
#     "race": ["kasa-obake"],
#     "role": ["trickster"],
#     "weapons": ["tongue"]}}
#  ]}
# ///
