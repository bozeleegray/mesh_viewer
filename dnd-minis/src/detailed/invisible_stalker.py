"""Invisible Stalker, Medium, 25 mm base: the hunter of moving air that a wizard bound to a last errand, come back for the
wizard. It is seen only by what it carries.

Detail pass, sculpted from scratch:
- Pose: it twists up out of the floor of a study and stoops over the viewer, one great claw drawn back to strike, the
  wizard's hat crushed in the other fist.
- Body: every mass is a rope of wind. The strands run up the tail, fan out over back and breast, wind round the arms and
  part into long hooked fingers; sheaves of loose air peel off shoulders, elbows and spine.
- Head: thrust forward, howling, hollow eyes with a glint in each, the brow and crown torn back into streamers.
- Whirlwind: no legs. An S-curved tail that spins down to a point in the boards, and one broad gust round it that lifts
  the pages out of the spellbook.
- Base: floorboards burst upward round the foot of the whirlwind, the open spellbook with its leaves lifting, a toppled
  candlestick, the wizard's staff snapped in two.
In FDM the strands are fewer and shallower, and the fingers, pages and gusts thicker; the writing on the pages is left out.

Engraved HP 104 (SRD 5.1 Invisible Stalker).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise2, Prim, Sphere, rot_matrix
from detailed.abura_sumashi import _grip
from detailed.canine import _n
from detailed.folk import Inside, Torus
from detailed.loft import curve
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, cloth, finish, lay, merge, new_field, rod

META = {"name": "Invisible Stalker", "diam": 25.0, "size": "M", "height": 24.1, "color": (190, 206, 214)}
TAGS = {"category": "monster", "race": "invisible stalker", "creature_type": "elemental", "role": "hunter",
        "weapons": ["slam"], "gear": ["wizard's hat"], "armor": "none",
        "features": ["wind body", "whirlwind tail", "swirling currents", "invisible", "flying pages"],
        "pose": "stooping to strike, claw raised, a wizard's hat crushed in its fist"}
HEAD_TOP = None

FOOT = A(1.6, 4.2, 0.0)
HIP = A(-0.3, 2.6, 10.2)
CHEST = Local((0.0, -0.6, 16.4), rot_matrix(28, 0, -6), 1.0)
HEAD = Local((-0.2, -5.4, 21.0), rot_matrix(12, 6, 8), 1.45)
SH_R, EL_R, WR_R = A(-4.0, -0.6, 18.9), A(-8.3, 1.0, 20.6), A(-8.2, -2.6, 24.6)
SH_L, EL_L, WR_L = A(3.9, -1.5, 18.0), A(7.5, 0.2, 14.4), A(6.4, -4.6, 13.0)
HAT_TOP = A(6.0, -6.3, 12.0)


class Wind(Prim):
    """Rope of wind along a curve. rows: (x, y, z, half width along `up` x tangent, half depth along `up`). n strands wind
    `turns` times round it, amp deep; each is a rounded ridge with a sharp valley, and they swell and thin along the way."""

    def __init__(self, rows, n, turns, amp, up=(0, -1, 0.2), seed=0.0, m=160, cap=0.8):
        Q = curve(rows, m)
        self.C, self.r = Q[:, :3], np.maximum(Q[:, 3:], 0.12)
        T = np.gradient(self.C, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        u, U = _n(up), []
        for t in self.T:  # carry the frame along
            u = _n(u - (u @ t) * t)
            U.append(u)
        self.U = A(U)
        self.S = np.cross(self.T, self.U)
        self.n, self.turns, self.amp, self.seed, self.cap = n, turns, amp, seed, cap
        self.tree = cKDTree(self.C)
        self.s = np.linspace(0, 1, m)
        self.dl = np.linalg.norm(np.diff(self.C, axis=0), axis=1).mean()

    def bbox(self):
        e = self.r.max(1)[:, None] + self.amp
        return (self.C - e).min(0), (self.C + e).max(0)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = self.tree.query(P, workers=-1)
        q = P - self.C[i]
        a = np.sum(q * self.T[i], 1)
        fr = i + np.clip(a / self.dl, -0.5, 0.5)  # between the samples
        fr = np.clip(fr, 0, len(self.C) - 1)
        j = np.minimum(fr.astype(int), len(self.C) - 2)
        w = (fr - j)[:, None]
        L = lambda M: M[j] * (1 - w) + M[j + 1] * w  # noqa: E731
        q = P - L(self.C)
        r = L(self.r)
        x, y, z = np.sum(q * L(self.S), 1), np.sum(q * L(self.U), 1), np.sum(q * L(self.T), 1)
        t = fr / (len(self.C) - 1)
        rc = self.cap * r.min(1)
        k0 = np.sqrt((x / r[:, 0]) ** 2 + (y / r[:, 1]) ** 2 + (z / rc) ** 2)
        k1 = np.sqrt((x / r[:, 0] ** 2) ** 2 + (y / r[:, 1] ** 2) ** 2 + (z / rc ** 2) ** 2) + 1e-6
        d = np.where(k0 < 0.25, -0.75 * r.min(1), k0 * (k0 - 1) / k1)
        ph = np.arctan2(y / r[:, 1], x / r[:, 0])
        g = ph + 2 * math.pi * self.turns * t + 0.35 * np.sin(2 * ph + 5 * t + self.seed) + 0.2 * np.sin(9 * t + self.seed)
        v = np.sqrt(np.sin(0.5 * self.n * g + self.seed) ** 2 + config.fdm_pick(0.03, 0.05))
        fine = 0.0 if config.FDM else 0.16 * np.cos(2.0 * self.n * g + 3 * np.sin(6 * t))
        amp = self.amp * np.clip(r.min(1) / 1.1, 0.25, 1.0) * (0.8 + 0.3 * np.sin(4 * ph + 8 * t + self.seed))
        return ((d - amp * (v - 0.72 + fine * v)) * 0.8).reshape(X.shape)


def _gust(f, pts, r0, r1, k=0.25):
    """Sheaf of loose strands from the first point to the last, parting toward their tips."""
    pick = config.fdm_pick
    P = [A(p) for p in pts]
    d = _n(P[-1] - P[0])
    M = axes(d, (0.2, 0.3, 0.9))
    for a, ln in pick(((0.3, 1.0), (2.4, 0.78), (4.5, 0.6)), ((0.3, 1.0), (3.4, 0.7))):
        Q = []
        for j, p in enumerate(P):  # the strands wind round one another, then part
            t = a + 1.1 * j
            Q.append(P[0] + (p - P[0]) * ln + (M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)) * r0 * (0.75, 0.65, 0.8, 1.05)[j])
        f.add(rod(Q, [r0, r0 * 0.9, r0 * 0.75, max(r1, pick(0.31, 0.5))], 8), k=k * 0.6)


def _body(f):
    pick = config.fdm_pick
    C = CHEST
    am = pick(0.42, 0.34)
    # tail: S-curve from the floor to the waist, then the trunk
    f.add(Wind([(*FOOT, 2.4, 2.4), (*(FOOT + A(-0.6, 0.4, 1.3)), 1.45, 1.45), (-0.1, 5.2, 3.8, 1.5, 1.5), (-0.9, 4.4, 7.0, 1.75, 1.7),
                (*HIP, 2.0, 1.8), (*C.p((0, 0.4, -2.4)), 2.4, 1.8), (*C.p((0, 0.2, 0.6)), 3.3, 2.0), (*C.p((0, 0.6, 2.6)), 2.6, 1.5)],
               pick(9, 7), 1.7, am, seed=0.4, m=260), k=0.3)
    for s in (-1, 1):  # strands that fan out over the breast and the back
        f.add(Wind([(*C.p((s * 0.5, -0.9, -2.2)), 0.7, 0.5), (*C.p((s * 1.2, -1.55, -0.3)), 1.15, 0.75), (*C.p((s * 2.0, -1.25, 1.3)), 1.4, 0.9), (*C.p((s * 3.4, 0.0, 2.2)), 1.0, 0.9)],
                   pick(5, 4), 0.5 * s, am * 0.9, seed=1.0 + s), k=0.35)
        f.add(Wind([(*C.p((s * 0.8, 1.3, -3.0)), 0.7, 0.5), (*C.p((s * 1.9, 1.5, -0.6)), 1.2, 0.8), (*C.p((s * 2.5, 1.3, 1.4)), 1.4, 0.9), (*C.p((s * 3.6, 0.4, 2.4)), 1.0, 0.9)],
                   pick(5, 4), -0.5 * s, am * 0.9, seed=2.0 + s), k=0.35)
        # yoke from the neck to the shoulder
        sh = SH_R if s < 0 else SH_L
        f.add(Wind([(*HEAD.p((s * 0.25, 1.3, -0.6)), 0.9, 0.8), (*C.p((s * 1.5, 0.5, 2.9)), 1.2, 1.0), (*sh, 1.5, 1.4)], pick(5, 4), 0.6 * s, am * 0.9, seed=3.0 + s), k=0.4)
    f.add(Wind([(*C.p((0, 0.3, 1.8)), 1.7, 1.5), (*C.p((0, 0.0, 3.6)), 1.35, 1.25), (*HEAD.p((0, 0.9, -0.5)), 1.25, 1.2)], pick(7, 5), 0.7, am * 0.8, seed=4.0), k=0.4)
    for sh, el, wr, s in ((SH_R, EL_R, WR_R, -1), (SH_L, EL_L, WR_L, 1)):
        a, b = el - sh, wr - el
        f.add(Wind([(*(sh - a * 0.12), 1.35, 1.35), (*(sh + a * 0.2), 1.65, 1.6), (*(sh + a * 0.62), 1.25, 1.25), (*el, 0.98, 0.98)], pick(6, 5), 0.8 * s, am, seed=5.0 + s), k=0.3)
        f.add(Wind([(*(el - b * 0.08), 0.98, 0.98), (*(el + b * 0.3), 1.38, 1.25), (*(el + b * 0.7), 1.0, 0.95), (*wr, 0.78, 0.74)], pick(6, 5), 0.65 * s, am * 0.8, seed=6.0 + s), k=0.2)


def _gusts(f):
    """Wind tearing off it backward: the figure drives forward and down."""
    pick = config.fdm_pick
    C = CHEST
    f_ = (((SH_R + A(-0.3, 0.8, 0.8)), (-0.8, 2.2, 1.0), (-1.0, 4.4, 0.8), (-0.4, 7.0, 1.5), 0.55),
          ((SH_L + A(0.3, 0.8, 0.8)), (0.9, 2.2, 0.9), (1.4, 4.4, 0.5), (1.1, 7.2, 1.1), 0.55),
          ((EL_R + A(-0.2, 0.3, 0.0)), (-0.9, 1.6, -0.2), (-1.2, 3.4, 0.3), (-0.9, 5.6, 1.1), 0.48),
          ((EL_L + A(0.2, 0.2, 0.0)), (0.6, 1.6, -0.3), (0.7, 3.4, 0.2), (0.3, 5.6, 0.8), 0.48),
          (C.p((0.8, 1.6, 0.4)), (0.5, 1.8, 0.4), (0.2, 3.6, 0.2), (-0.4, 5.8, 0.6), 0.52),
          (C.p((-1.1, 1.4, -1.4)), (-0.6, 1.7, 0.1), (-1.0, 3.4, -0.2), (-0.8, 5.4, 0.2), 0.48))
    for p, a, b, c, r in f_:
        _gust(f, [p, p + A(a), p + A(b), p + A(c)], r, 0.3, 0.35)


def _head(f):
    L, pick = HEAD, config.fdm_pick
    ops = []
    strand = lambda P, rs, n: _limb(P, [max(q, pick(0.31, 0.55)) for q in rs], n)  # noqa: E731
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    ad(L.ell((0, 0.35, 0.7), (1.3, 1.7, 1.25)), 0.3)
    ad(L.ell((0, -0.75, 0.1), (1.05, 1.0, 1.05)), 0.35)
    # jaw stretched in a howl
    J = Local(L.p((0, 0.1, -0.75)), L.R @ rot_matrix(24, 0, 0), L.s)
    ad(strand([J.p((-1.0, 0.5, 0.5)), J.p((-0.82, -0.7, -0.5)), J.p((0, -1.65, -0.85)), J.p((0.82, -0.7, -0.5)), J.p((1.0, 0.5, 0.5))], [0.42, 0.42, 0.52, 0.42, 0.42], 7), 0.25)
    ad(strand([J.p((0, 0.6, -0.4)), L.p((0, 1.3, -1.2))], [0.95, 1.2], 3), 0.4)
    ad(strand([J.p((0, -1.6, -0.9)), J.p((0.1, -1.9, -1.6)), J.p((0.5, -1.7, -2.3))], [0.42, 0.38, pick(0.24, 0.45)], 5), 0.2)  # wisp off the chin
    cut(L.ell((0, -1.35, -0.95), (0.62, 1.15, pick(0.62, 0.55)), rot_matrix(14, 0, 0)), 0.12)
    for s in (-1, 1):
        # brow, cheek and temple are streams running back off the face
        ad(strand([L.p((s * 0.1, -1.75, 0.62)), L.p((s * 0.75, -1.6, 1.02)), L.p((s * 1.35, -0.4, 1.25)), L.p((s * 1.5, 1.2, 1.5)), L.p((s * 1.35, 2.6, 2.1))], [0.36, 0.42, 0.46, 0.42, pick(0.25, 0.42)], 8), 0.14)
        ad(strand([L.p((s * 0.25, -1.75, -0.2)), L.p((s * 0.95, -1.25, -0.15)), L.p((s * 1.4, 0.0, 0.2)), L.p((s * 1.6, 1.5, 0.3)), L.p((s * 1.9, 2.9, 0.6))], [0.3, 0.38, 0.42, 0.4, pick(0.25, 0.42)], 8), 0.12)
        ad(strand([J.p((s * 0.9, -0.2, -0.1)), L.p((s * 1.3, 0.9, -0.7)), L.p((s * 1.6, 2.2, -0.8))], [0.42, 0.42, pick(0.25, 0.42)], 6), 0.2)
        cut(L.ell((s * 0.6, -1.65, 0.34), (0.42, 0.62, pick(0.33, 0.33)), rot_matrix(0, s * -16, 0)), 0.08)
        ad(L.sphere((s * 0.58, -1.22, 0.3), pick(0.24, 0.32)), 0.03)
    ad(strand([L.p((0, -1.8, 0.62)), L.p((0, -1.98, 0.02))], [pick(0.24, 0.34), pick(0.3, 0.38)], 3), 0.12)
    for x, z, y1, z1 in ((0.0, 1.75, 3.6, 2.9), (-0.65, 1.7, 3.2, 2.2), (0.65, 1.7, 3.2, 2.5)):  # crown
        ad(strand([L.p((x * 0.5, -1.3, 1.25)), L.p((x, 0.2, z + 0.1)), L.p((x * 1.2, 1.8, z + 0.3)), L.p((x * 1.4, y1, z1))], [0.34, 0.5, 0.46, pick(0.25, 0.42)], 8), 0.12)
    for i, (x, z) in enumerate(((-1.0, 1.1), (-0.35, 1.45), (0.35, 1.4), (1.0, 1.05), (-0.75, 0.35), (0.0, 0.6), (0.75, 0.3))[::pick(1, 2)]):  # and down the back of it
        w = 0.35 * math.sin(2.3 * i)
        ad(strand([L.p((x * 0.7, 0.3, z + 0.35)), L.p((x, 1.75, z)), L.p((x * 1.15 + w, 2.9, z - 0.1)), L.p((x * 1.3 - w, 4.1 - 0.35 * (i % 3), z + 0.5))], [0.5, 0.56, 0.44, pick(0.23, 0.42)], 8), 0.12)
    # teeth: short barbs of air
    for a in pick((-50, -25, 0, 25, 50), (-35, 0, 35)):
        t = math.radians(a)
        q = L.p((0.68 * math.sin(t), -0.7 - 1.0 * math.cos(t), -0.42))
        ad(Cone(q, q + L.R @ A(0, 0.05, -0.62), pick(0.3, 0.42), pick(0.2, 0.4)), 0.04)
        if a and not config.FDM:
            q = J.p((0.72 * math.sin(t), -0.62 - 0.85 * math.cos(t), -0.45))
            ad(Cone(q, q + J.R @ A(0, 0.05, 0.6), 0.29, 0.2), 0.04)
    f.apply_ops(ops)


def _claw(f, wr, d, palm, side, curl, spread, s=1.0, thumb=1.0):
    """Hand of wind: the forearm's strands part into four long hooked fingers and a thumb."""
    pick = config.fdm_pick
    d, pn = _n(d), A(palm)
    pn = _n(pn - d * float(pn @ d))
    sd = np.cross(pn, d) * side
    c = wr + d * 1.0 * s
    f.add(Ellipsoid(c, (1.15 * s, 0.72 * s, 1.3 * s), np.stack([sd, pn, d], 1)), k=0.3)
    for i in range(4):
        o = (1.5 - i) * 0.62 * s
        p = c + sd * o * 1.05 + d * (0.75 - 0.12 * abs(i - 1.2)) * s
        q = _n(d + sd * spread * (1.5 - i))
        P = [wr + sd * o * 0.45 - pn * 0.35, p]
        for k, ln in enumerate((1.5, 1.3, 1.25)):
            b = math.radians(curl) * (0.12, 0.55, 1.0)[k]
            P.append(P[-1] + (q * math.cos(b) + pn * math.sin(b)) * ln * s * (1.0, 1.08, 1.0, 0.85)[i])
        f.add(rod(P, [0.45 * s, 0.56 * s, 0.52 * s, 0.44 * s, pick(0.27, 0.52)], 7), k=0.08)
        f.add(Sphere(P[2], 0.55 * s), k=0.1)
    p = wr + d * 0.5 * s + sd * 0.6 * s
    P = [p, p + (sd * 1.0 + d * 0.5 + pn * 0.4) * s * thumb, p + (sd * 1.5 + d * 1.5 + pn * 0.9) * s * thumb, p + (sd * 1.3 + d * 2.3 + pn * 1.7) * s * thumb]
    f.add(rod(P, [0.6 * s, 0.56 * s, 0.46 * s, pick(0.22, 0.5)], 7), k=0.15)


def _fist(f):
    """Fist closed on the point of the hat."""
    _grip(f, WR_L, (0.12, 0.1, 1.0), HAT_TOP, 0.62, -1)


def _hat(f):
    """The wizard's hat, held by its crumpled point: the cone bends over, the brim sags."""
    pick = config.fdm_pick
    c = HAT_TOP
    H = Local(c + A(-0.1, -0.3, -5.9), rot_matrix(-14, 10, 0), 1.0)
    pts = [c + A(0.1, 0.1, 2.2), c, c + A(0.35, -0.1, -1.7), H.p((0.1, 0, 2.5)), H.p((0, 0, 0.9))]
    f.add(_limb(pts, [0.45, 0.62, 0.95, 1.6, 2.35], 8), k=0.1)
    f.sub(H.box((0, 0, -2.4), (3.0, 3.0, 2.0)), k=0.05)
    f.add(rod([c + A(0.1, 0.1, 2.0), c + A(0.6, -0.3, 2.9), c + A(1.4, -0.7, 2.6)], [0.5, 0.42, 0.36], 5), k=0.1)  # its tip flops over the fist
    for z, r, t in ((3.5, 1.3, 22), (2.3, 1.75, -20)):  # creases
        f.add(Torus(H.p((0.05, 0, z)), H.R @ rot_matrix(t, t * 0.6, 0)[:, 2], r, pick(0.26, 0.36)), k=0.3)

    def brim(X, Y, Z):
        q = [X - H.c[0], Y - H.c[1], Z - H.c[2]]
        x, y, z = (H.R[0, i] * q[0] + H.R[1, i] * q[1] + H.R[2, i] * q[2] for i in range(3))
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        z = z + 0.1 + 0.42 * np.clip(r - 2.0, 0, 3) * (0.55 + 0.75 * np.sin(2 * a + 0.6) + 0.3 * np.sin(5 * a))
        w = np.maximum(np.abs(z) - pick(0.34, 0.56), r - 4.1 - 0.15 * np.sin(5 * a))
        return w * 0.75
    f.add(Func(brim, H.c - 5.2, H.c + 5.2), k=0.12)
    f.sub(H.ell((0, 0, -1.55), (1.9, 1.9, 2.4)), k=0.15)  # empty inside
    f.add(Torus(H.p((0, 0, 0.75)), H.R[:, 2], 2.2, pick(0.36, 0.45)), k=0.05)  # band
    B = Local(H.p((-0.5, -2.45, 0.85)), H.R @ rot_matrix(0, 0, -12), 1.0)
    f.add(B.box((0, 0, 0), (0.75, 0.36, 0.72), 0.1), k=0.03)  # buckle
    if not config.FDM:
        f.sub(B.box((0, -0.4, 0), (0.4, 0.25, 0.36), 0.05), k=0.02)
        for x, z, r in ((0.75, 2.2, 0.5), (-0.8, 2.9, 0.42)):  # stars sewn on
            y = -math.sqrt(max((2.3 - 0.27 * z) ** 2 - x * x, 0.1))
            q, n = H.p((x, y, z)), H.R @ _n(A(x, y, 0.4))
            M = axes(n)
            for i in range(5):
                t = 2 * math.pi * i / 5
                f.add(Cone(q, q + (M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)) * r * 1.3, 0.27, 0.14), k=0.03)


def _spiral(n=60):
    """The gust round the tail: from the spellbook, once round and more, and into the belly."""
    out = []
    for u in np.linspace(0, 1, n):
        a = math.radians(-125 + 450 * u)
        r = 5.6 - 2.4 * u ** 1.5
        c = A(0.6 - 1.0 * u, 2.4 + 1.0 * math.sin(math.pi * u), 0.9 + 11.5 * u ** 1.05)
        w = np.clip((u - 0.8) / 0.2, 0, 1) ** 1.5
        out.append((c + A(r * math.cos(a), r * math.sin(a), 0)) * (1 - w) + CHEST.p((0.6, -0.9, -2.2)) * w)
    return out


def _page(f, p, d, n, w=1.35, h=1.75, curl=0.6, seed=0.0):
    """Loose leaf: centre p, upper edge along d, facing n; curled, with lines of writing."""
    pick = config.fdm_pick
    d = _n(d)
    n = _n(A(n) - d * float(A(n) @ d))
    e = np.cross(n, d)
    T = [p + d * x * w + e * h + n * curl * (x * x - 0.3) for x in (-1, -0.33, 0.33, 1)]
    B = [p + d * x * w - e * h + n * curl * (0.6 * x * x - 0.2 + 0.7 * x) for x in (-1, -0.33, 0.33, 1)]
    half = pick(0.31, 0.54)
    f.add(cloth(T, B, 0.12, 1.0, half, 0.0, seed, curl * 0.5, n, 5), k=0.08)
    if not config.FDM:
        for v in (-0.62, -0.2, 0.22, 0.64):
            P = []
            for x in (-0.72, -0.2, 0.3, 0.7 if v < 0.6 else 0.35):
                q = p + d * x * w + e * v * h
                g = f.surface_point(q - n * 0.4 + n * curl * 0.2, n, 2.0)
                if g is not None:
                    P.append(g)
            if len(P) > 2:
                f.sub(_limb(P, [0.1, 0.1], 3), k=0.03)


def _whirl(f):
    pick = config.fdm_pick
    S = _spiral()
    r = pick(0.5, 0.62)
    f.add(rod(S[::3], [0.4, r, r, r, r, 0.6], 6), k=0.25)
    for o, a, b, q in ((A(0, 0, 0.75), 6, 40, 0.36), (A(0, 0, -0.7), 16, 54, 0.36)):  # thinner strands running with it
        P = [S[i] + o * math.sin(math.pi * (i - a) / (b - a)) ** 0.6 for i in range(a, b + 1, 3)]
        f.add(rod(P, [pick(q, 0.55)] * 4, 5), k=0.12)
    for i, t, cu, sd in ((9, 0.5, 0.5, 0.0), (17, -0.4, 0.6, 1.0), (26, 0.35, -0.5, 2.0), (34, -0.5, 0.6, 3.0), (43, 0.4, 0.5, 4.0)):
        p = S[i]
        ax = A(0.0, 3.6, p[2])
        o = _n(p - ax)
        d = _n(S[i + 1] - S[i - 1])
        _page(f, p + o * 0.55 + A(0, 0, 0.5), d + A(0, 0, t), o + A(0, 0, 0.35), curl=cu, seed=sd)


# ------------------------------------------------------------------ the study
def _boards(R, seed):
    """Floorboards along x, with butt joints, nails and grain."""
    rng = np.random.default_rng(seed)
    W = 2.75
    off, tilt, jt = rng.uniform(-0.08, 0.1, 16), rng.uniform(-0.04, 0.04, 16), rng.uniform(-7, 7, 16)
    n1, n2 = Noise2(1.0, seed + 1), Noise2(1.0, seed + 2)

    def fn(X, Y, Z):
        x, y = X[:, :, :1], Y[:, :, :1]
        x, y = np.broadcast_arrays(x, y)
        i = np.floor((y + 14) / W).astype(int).clip(0, 15)
        v = (y + 14) / W - i
        e = np.minimum(v, 1 - v) * W
        e = np.minimum(e, np.abs(x - jt[i]))
        g = np.clip(e / 0.3, 0, 1)
        h = 0.3 * np.sqrt(g) + off[i] + tilt[i] * x * 0.3
        ring = np.sin(9 * v + 2.2 * n1(x / 5 + 3 * i, y / 1.4) + 1.5 * n2(x / 2.5, y / 0.7 + i))
        h = h + config.fdm_pick(0.075, 0.04) * ring * g
        for s in (-0.55, 0.55):
            for u in (0.25, 0.75):
                rr = np.sqrt((x - jt[i] - s) ** 2 + ((v - u) * W) ** 2)
                h = h - 0.14 * np.clip(1.4 - rr / 0.2, 0, 1)
        q = np.clip((R - 0.2 - np.sqrt(X * X + Y * Y)) / 0.9, 0, 1)
        return (Z - h * q) * 0.7
    return Func(fn, (-R, -R, -0.7), (R, R, 1.4))


def _splinters(g):
    """Boards burst upward round the foot of the whirlwind."""
    pick = config.fdm_pick
    g.sub(Ellipsoid(FOOT + A(0, 0, 0.3), (3.6, 3.1, 0.75)), k=0.1)
    for a, ln, w, el, r in ((15, 3.2, 1.1, 42, 2.9), (75, 2.6, 0.9, 50, 2.8), (128, 3.4, 1.1, 38, 3.0), (182, 2.8, 1.0, 46, 3.0), (238, 2.2, 0.9, 34, 3.1), (300, 2.7, 1.0, 40, 3.1)):
        t = math.radians(a)
        o = A(math.cos(t), math.sin(t), 0)
        d = _n(o * math.cos(math.radians(el)) * -0.35 + o * 0.9 + A(0, 0, math.tan(math.radians(el))))
        s = _n(np.cross(d, o))
        M = np.stack([s, np.cross(d, s), d], 1)
        p = FOOT + o * r
        g.add(Box(p + d * ln * 0.25, (w, pick(0.4, 0.6), ln * 0.75), 0.1, M), k=0.1)
        for x, e in ((-0.62, 0.9), (0.05, 1.5), (0.6, 0.6)):  # splintered end
            q = p + d * ln * 0.9 + s * x * w
            g.add(Cone(q, q + d * e, pick(0.42, 0.58), pick(0.27, 0.52)), k=0.08)


def _book(g):
    """Spellbook open on the floor, its leaves lifting toward the whirlwind."""
    pick = config.fdm_pick
    B = Local(lay(g, -3.6, -6.6, 0.45), rot_matrix(0, 0, 24), 1.0)
    for s in (-1, 1):
        g.add(B.box((s * 1.95, 0, 0.0), (1.95, 2.55, pick(0.36, 0.5)), 0.08, rot_matrix(0, s * -5, 0)), k=0.04)  # covers
        g.add(B.box((s * 1.75, 0, 0.62), (1.65, 2.25, 0.5), 0.25, rot_matrix(0, s * 9, 0)), k=0.1)
        if not config.FDM:
            for y in (-1.5, -0.95, -0.4, 0.15, 0.7, 1.25):
                P = [B.p((s * 1.75 + x, y, 1.12 - 0.155 * abs(s * 1.75 + x) + 0.27)) for x in (-1.05, 0, 0.6 + 0.4 * math.sin(7 * y))]
                g.sub(_limb(P, [0.1, 0.1], 2), k=0.03)
        for y in (-2.25, 2.25):  # corner pieces
            g.add(B.box((s * 3.55, y, 0.08), (0.45, 0.42, 0.42), 0.12), k=0.04)
    g.sub(_limb([B.p((0, -2.6, 1.3)), B.p((0, 2.6, 1.3))], [0.2, 0.2], 2), k=0.15)
    half = pick(0.31, 0.54)
    for a, seed in pick(((62, 0.0), (100, 1.5)), ((80, 0.0),)):  # leaves standing up
        t = math.radians(a)
        o = B.R @ A(math.cos(t), 0, math.sin(t))
        b0, b1 = B.p((0, -2.1, 0.85)), B.p((0, 2.1, 0.85))
        g.add(cloth([b0, (b0 + b1) / 2, b1], [b0 + o * 2.6 + A(0.3, 0.2, 0), (b0 + b1) / 2 + o * 3.1, b1 + o * 2.9 + A(0.6, 0.3, 0)], 0.25, 0.8, half, 0.25, seed, 0.6, B.R[:, 0], 7), k=0.1)
    return B


def _candlestick(g):
    """Brass candlestick knocked flat, the candle broken from it and a pool of wax."""
    pick = config.fdm_pick
    p = lay(g, 4.1, -5.9, 0.0)
    C = Local(p + A(0, 0, 1.15), axes(_n(A(-0.5, 0.86, 0.05)), (0, 0, 1)), 1.0)
    stem = _limb([C.p((0, 0, z)) for z in (-3.1, -2.7, -2.1, -0.4, 0.4, 1.4)], [1.3, 1.1, 0.5, 0.5, 0.62, 0.5], 4)
    g.add(Inside(stem, C.box((0, 0, 7.0), (12.0, 12.0, 10.4))), k=0.05)  # flat foot
    for z, r in ((-1.5, 0.55), (-0.2, 0.62), (1.4, 0.75)):
        g.add(Torus(C.p((0, 0, z)), C.R[:, 2], r, pick(0.28, 0.4)), k=0.06)
    g.add(C.cone((0, 0, 1.3), (0, 0, 3.3), 0.55, 0.52), k=0.03)
    g.add(rod([C.p((0, 0, 3.3)), C.p((0.1, 0.1, 3.9))], [0.31, 0.31], 3), k=0.05)
    q = C.p((0, 0, 3.4))
    g.add(Ellipsoid(A(q[0] - 0.1, q[1], 0.3), (1.3, 0.95, 0.34)), k=0.15)  # wax


def _staff(g):
    """The wizard's staff, snapped: the head with its crystal by the book, the butt under the splinters."""
    pick = config.fdm_pick
    r = pick(0.45, 0.6)
    a, b = lay(g, -10.4, -0.8, 0.35), lay(g, -4.6, 1.6, 0.4)
    g.add(rod([a, a * 0.6 + b * 0.4 + A(0, 0, 0.05), b], [r, r, r], 5), k=0.05)
    d = _n(b - a)
    for x, z in ((0.25, 0.1), (-0.2, 0.25)):
        g.add(Cone(b, b + d * 1.2 + A(x * 0.8, -x, z), 0.38, pick(0.28, 0.5)), k=0.05)
    M = axes(-d)
    c = a - d * 0.9
    c = c * min(1.0, 10.6 / np.linalg.norm(c[:2])) + A(0, 0, 0.55)
    for i in range(3):  # claw round the crystal
        t = 2 * math.pi * i / 3 + 0.5
        o = M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)
        g.add(rod([a, a + o * 0.95 + A(0, 0, 0.2), c + o * 0.8 - d * 0.6], [0.36, 0.36, 0.33], 5), k=0.06)
    g.add(Ellipsoid(c, (0.8, 0.8, 1.05), M), k=0.02)


def build(seed=1651):
    global HEAD_TOP
    R_top = base_dims(META["diam"])[2]
    f = new_field(META["diam"], 31.0)
    g = new_field(META["diam"], 9.0)
    g.add(_boards(R_top, seed))
    _splinters(g)
    _staff(g)
    _candlestick(g)
    _book(g)
    _body(f)
    _gusts(f)
    _head(f)
    _claw(f, WR_R, (0.25, -0.62, 0.74), (0.2, -0.75, -0.63), 1, 100, config.fdm_pick(0.3, 0.42))
    _hat(f)
    _fist(f)
    _whirl(f)
    merge(f, g)
    m = finish(f, META["diam"])
    HEAD_TOP = float(HEAD.p((0, 0.3, 2.1))[2])
    return m


def measure_height(m):
    """Crown of the head above the base top (raised claw excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/invisible_stalker.py",
#  "items": [
#   {"id": "detail:invisible_stalker", "name": "Invisible Stalker", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.1, "preview": "dnd-minis/previews/detail/invisible_stalker.jpg", "hp": 104, "armor_class": 14, "challenge": 6.0, "stat_block": "Invisible Stalker (SRD 5.1)", "engraved": "HP 104",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "laboratory", "plane-of-air", "swamp", "temple", "urban"],
#     "features": ["flying pages", "invisible", "swirling currents", "whirlwind tail", "wind body"],
#     "gear": ["wizard's hat"],
#     "immunity": ["poison"],
#     "pose": ["stooping to strike, claw raised, a wizard's hat crushed in its fist"],
#     "race": ["invisible stalker"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["hunter"],
#     "weapons": ["slam"]}}
#  ]}
# ///
