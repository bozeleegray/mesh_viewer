"""Mari Lwyd, Medium, 25 mm base: the "grey mare" of the Welsh midwinter wassailing custom, a horse's skull on a
pole carried by a bearer hidden under a white sheet, going from door to door at night to trade insults in verse.
Here it is the monster of the tale: what holds the lantern under the sheet has no flesh on its hand.

Detail pass:
- Skull: a horse's, built from its side and plan outlines: flat forehead and long nasal bones ending in a free
  spike over the open nose, deep cheeks with facial crests, bony cheek arches standing off the temples, cheek teeth
  and incisors with the toothless gap between them, and a hinged lower jaw with deep rounded angles, dropped open.
  Glass-bauble eyes with drilled pupils bulge in rimmed orbits.
- Sheet: one hanging cloth. Folds start at the bell collar, spread and deepen to an uneven, wind-blown hem, and the
  cloth hangs in a curtain from the raised right arm. The bearer's boots show under the hem.
- Trimmings: cupped cloth ears, a holly crown with berries, a bridle with rosettes, a collar of bells, and long
  ribbons lying over the folds of the back.
- Base (cobbles): the doorstep of the house it is calling at, with the wassail bowl knocked over, apples, and snow
  drifted against the step and the hem.
In FDM the folds are shallower, the upper cheek teeth are a grooved bar and the lower ones are left out, and the straps, ribbons, rims, ears and lantern are thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Prim, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _limb

META = {"name": "Mari Lwyd", "diam": 25.0, "size": "M", "height": 22.0, "color": (210, 206, 196)}
TAGS = {"category": "monster", "race": "mari lwyd", "creature_type": "undead", "role": "night visitor",
        "weapons": ["bite"], "gear": ["sheet", "ribbons", "bells", "holly", "lantern"], "armor": "none",
        "features": ["horse skull", "bauble eyes", "sheet", "ribbons", "snapping jaw", "skeletal hand"],
        "pose": "looming at a doorstep, jaw open, lantern raised"}
HEAD_TOP = None

# ------------------------------------------------------------------ the sheet
_ZS = [0.0, 3.0, 7.0, 10.5, 13.0, 14.6, 16.0, 17.6, 19.5, 21.5]
_RX = PchipInterpolator(_ZS, [6.0, 5.4, 4.7, 4.35, 4.0, 3.3, 2.35, 1.85, 1.75, 1.6])
_RY = PchipInterpolator(_ZS, [5.7, 5.0, 4.2, 3.7, 3.2, 2.7, 2.1, 1.8, 1.75, 1.6])
_CX = PchipInterpolator(_ZS, [0.75, 0.45, 0.15, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])  # blown toward its left at the hem
_CY = PchipInterpolator(_ZS, [2.3, 2.1, 1.9, 1.8, 1.7, 1.5, 1.2, 0.8, 0.3, -0.3])
Z_COLLAR = 16.6


def _relief(a, z):
    """Outward relief of the folds at azimuth a (0 = front, positive toward its left) and height z."""
    g = np.clip((Z_COLLAR - 0.4 - z) / 13.0, 0, 1)  # 0 at the collar, 1 near the hem
    aw = a + 0.16 * np.sin(2 * a + 0.8) + 0.10 * np.sin(5 * a + 2.0) + 0.07 * np.sin(0.42 * z + 2 * a)
    main = 1.12 - np.sqrt(np.sin(4.5 * aw + 0.4 + 0.05 * z) ** 2 + config.fdm_pick(0.07, 0.22))  # nine deep folds: soft crests, wide hollows
    fine = 0.5 + 0.5 * np.cos(17 * aw + 1.3 * np.sin(0.3 * z))
    amp = (0.32 + 1.65 * g ** 0.8) * config.fdm_pick(1.0, 0.72)
    lee = 1 + 0.3 * np.sin(a)
    neck = np.clip((z - Z_COLLAR - 0.2) / 0.8, 0, 1)
    gather = 0.16 * np.cos(13 * a) * np.exp(-((z - Z_COLLAR) / 1.5) ** 2)
    return (1 - neck) * (amp * lee * (main - 0.35) + config.fdm_pick(0.22, 0.06) * fine * (0.3 + g)) + gather


def _hem(a):
    return 1.0 + 0.4 * np.sin(2 * a + 2.2) + 0.28 * np.sin(5 * a + 0.5) + 0.45 * np.clip(np.sin(11 * a + 1.0) - 0.45, 0, 1)


def _rad(a, z):
    rx, ry = _RX(z), _RY(z)
    return 1 / np.sqrt((np.sin(a) / rx) ** 2 + (np.cos(a) / ry) ** 2)


def surf(a, z, lift=0.0):
    """Point on the sheet at azimuth a and height z above the base top."""
    r = float(_rad(a, z) + _relief(np.float64(a), np.float64(z))) + lift
    return np.array([float(_CX(z)) + r * math.sin(a), float(_CY(z)) - r * math.cos(a), z])


def _sheet(H):
    def fn(X, Y, Z):
        zz = np.clip(Z - H, 0, 21.5)
        cx, cy = _CX(zz), _CY(zz)
        a = np.arctan2(X - cx, -(Y - cy))
        r = np.sqrt((X - cx) ** 2 + (Y - cy) ** 2)
        d = (r - _rad(a, zz) - _relief(a, zz)) * 0.72
        d = smax(d, (Z - H) - 20.6, 0.8)
        return smax(d, _hem(a) - (Z - H), 0.3)
    return Func(fn, (-9.5, -7.5, H), (10.5, 10.8, H + 21.0))


def _curtain(H, sh, el, wr):
    """The sheet hanging from the raised arm: a pleated wall under the line shoulder-elbow-wrist."""
    P = np.array([sh, el, wr])
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P[:, :2], axis=0), axis=1))]
    pts = PchipInterpolator(L, P)(np.linspace(0, L[-1], 900))
    ss = np.linspace(0, 1, 900)
    tree = cKDTree(pts[:, :2])
    tn = np.gradient(pts[:, :2], axis=0)
    tn /= np.linalg.norm(tn, axis=1, keepdims=True)

    def fn(X, Y, Z):
        XX, YY = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        _, i = tree.query(np.stack([XX.ravel(), YY.ravel()], 1))
        q, t = pts[i], tn[i]
        dx, dy = XX.ravel() - q[:, 0], YY.ravel() - q[:, 1]
        side = (dx * -t[:, 1] + dy * t[:, 0]).reshape(XX.shape)
        end = np.abs(dx * t[:, 0] + dy * t[:, 1]).reshape(XX.shape)
        s = ss[i].reshape(XX.shape)
        top = q[:, 2].reshape(XX.shape)
        low = H + 3.0 + 5.2 * s ** 1.6 + 0.35 * np.sin(14 * s)
        drop = np.clip((top - Z) / 6.0, 0, 1)
        wave = drop * 0.55 * np.sin(15 * s + 0.25 * Z)
        half = config.fdm_pick(0.5, 0.62) + 0.22 * drop
        d = np.sqrt(np.maximum(np.abs(side - wave) - half, 0) ** 2 + end ** 2) + np.minimum(np.abs(side - wave) - half, 0)
        return smax(smax(d * 0.75, Z - top, 0.3), low - Z, 0.3)
    lo, hi = P.min(0) - 1.6, P.max(0) + 1.6
    return Func(fn, (lo[0], lo[1], H + 2.0), (hi[0], hi[1], hi[2]))


class Strip(Prim):
    """Flat ribbon of half width w and half thickness t along a smooth line; nrm are its face normals."""

    def __init__(self, pts, nrm, w, t):
        self.P, self.w, self.t = np.asarray(pts, float), np.asarray(w, float), float(t)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        N = np.asarray(nrm, float)
        N = N - self.T * (N * self.T).sum(1, keepdims=True)
        self.N = N / np.linalg.norm(N, axis=1, keepdims=True)
        self.B = np.cross(self.T, self.N)
        self.tree = cKDTree(self.P)

    def bbox(self):
        e = self.w.max() + self.t
        return self.P.min(0) - e, self.P.max(0) + e

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        Q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = self.tree.query(Q)
        d = Q - self.P[i]
        r = self.t * 0.6
        qb = np.abs((d * self.B[i]).sum(1)) - (self.w[i] - r)
        qn = np.abs((d * self.N[i]).sum(1)) - (self.t - r)
        qt = np.abs((d * self.T[i]).sum(1))
        out = np.sqrt(np.maximum(qb, 0) ** 2 + np.maximum(qn, 0) ** 2 + np.maximum(qt - 0.15, 0) ** 2)
        return (out + np.minimum(np.maximum(qb, qn), 0) - r).reshape(X.shape)


def _smooth(pts, n=140):
    pts = np.asarray(pts, float)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
    return PchipInterpolator(s, pts)(np.linspace(0, s[-1], n))


def _ribbon(H, a0, a1, z0, z1, ph, w=0.55):
    """A ribbon lying down the sheet from azimuth a0 to a1, rippling."""
    t = config.fdm_pick(0.34, 0.66)
    w = config.fdm_pick(w, max(w, 0.8))
    n = 26
    zs = np.linspace(z0, z1, n)
    P, N = [], []
    for i, z in enumerate(zs):
        s = i / (n - 1)
        a = a0 + (a1 - a0) * s + 0.10 * math.sin(6 * s + ph)
        r = max(float(_relief(np.float64(a + d), np.float64(z))) for d in (-0.12, 0, 0.12))  # it bridges narrow hollows
        r += float(_rad(a, z)) + 0.16 + 0.22 * s * (1 + math.sin(11 * s + ph))
        P.append((float(_CX(z)) + r * math.sin(a), float(_CY(z)) - r * math.cos(a), H + z))
        tw = 0.5 * s * math.sin(7 * s + ph)
        N.append((math.sin(a + tw), -math.cos(a + tw), 0.2))
    P = np.array(P)
    P[1:-1] = (P[:-2] + 2 * P[1:-1] + P[2:]) / 4
    Q = _smooth(P)
    M = _smooth(np.asarray(N) + np.linspace(0, 1e-3, n)[:, None])
    return Strip(Q, M, w * np.linspace(0.8, 1.15, len(Q)), t)


# ------------------------------------------------------------------ the skull
def _pc(*kv):
    return PchipInterpolator(*zip(*kv))


# u runs from the poll (0) to the muzzle; heights are above the line of the poll
_TOP = _pc((0, 0.55), (1.2, 1.2), (2.8, 1.5), (4.2, 1.25), (5.6, 0.85), (7.0, 0.5), (8.0, 0.22), (8.5, -0.5), (9.4, -0.95), (10.5, -1.45))
_BOT = _pc((0, -1.0), (1.6, -1.1), (2.7, -1.7), (3.6, -2.3), (5.6, -2.3), (6.9, -2.1), (8.3, -1.95), (9.7, -2.15), (10.5, -2.15))
_WID = _pc((0, 0.95), (1.2, 1.35), (2.4, 1.6), (3.3, 1.75), (4.4, 1.5), (5.8, 1.2), (7.2, 0.98), (8.4, 0.88), (9.6, 0.98), (10.5, 0.88))
_JT = _pc((0.8, -0.35), (1.6, -0.3), (2.4, -1.2), (3.4, -2.75), (4.2, -2.95), (6.6, -2.85), (8.0, -2.65), (10.1, -2.7))
_JB = _pc((0.8, -1.3), (1.5, -3.1), (2.4, -4.35), (3.6, -4.55), (5.0, -4.2), (7.0, -3.65), (8.6, -3.55), (10.1, -3.4))
_JX = _pc((0.8, 1.35), (3.0, 1.3), (5.0, 1.05), (7.0, 0.72), (8.4, 0.5), (10.1, 0.42))


def _skull_ops(L, L2):
    """Horse skull in the frame L (x left, y back, z up; the poll at the origin, muzzle toward -y) and its lower
    jaw in the frame L2 (L turned about the hinge)."""
    rf, pick, fdm = config.r_feature, config.fdm_pick, config.FDM

    def loc(fr, X, Y, Z):
        X, Y, Z = X - fr.c[0], Y - fr.c[1], Z - fr.c[2]
        return [(fr.R[0, i] * X + fr.R[1, i] * Y + fr.R[2, i] * Z) / fr.s for i in range(3)]

    def cranium(X, Y, Z):
        x, y, z = loc(L, X, Y, Z)
        u = np.clip(-y, 0, 10.5)
        t, b, w = _TOP(u), _BOT(u), _WID(u)
        m, hh = (t + b) / 2, (t - b) / 2
        v = np.clip((z - m) / hh, -1, 1)
        w = w * (1 - 0.16 * np.clip(-v, 0, 1) - 0.12 * np.clip(v, 0, 1))
        p = 2.7
        k = (np.abs(x / w) ** p + np.abs((z - m) / hh) ** p + 1e-9) ** (1 / p)
        d = (k - 1) * np.minimum(w, hh)
        return smax(d * 0.8, np.abs(y + 5.25) - 5.25, 0.5) * L.s

    def jaw(X, Y, Z):
        x, y, z = loc(L2, X, Y, Z)
        u = np.clip(-y, 0.8, 10.1)
        t, b = _JT(u), _JB(u)
        th = pick(0.36, 0.6) + 0.1 * np.clip((u - 3) / 4, 0, 1)
        d = smax(np.abs(np.abs(x) - _JX(u)) - th, np.abs(z - (t + b) / 2) - (t - b) / 2, 0.35)
        d = smax(d, np.abs(x) - _JX(u) - th, 0.1)
        return smax(d * 0.7, np.abs(y + 5.45) - 4.65, 0.4) * L2.s

    def box(fr):
        c = np.array([[x, y, z] for x in (-2.2, 2.2) for y in (-10.8, 0.4) for z in (-4.9, 1.8)])
        q = np.array([fr.p(v) for v in c])
        return q.min(0), q.max(0)
    ops = [("add", Func(cranium, *box(L)), 0.5)]
    for s in (-1, 1):
        ops += [
            ("sub", L.ell((s * 1.75, -1.75, 0.35), (0.62, 0.95, 0.75)), 0.25),  # temple hollow behind the orbit
            ("sub", L.ell((s * 1.0, -8.0, -0.72), (0.9, 1.45, 0.55), rot_matrix(16, 0, 0)), 0.08),  # open nose
            ("sub", L.ell((s * 1.5, -5.6, 0.0), (0.45, 1.5, 0.45), rot_matrix(8, 0, s * 14)), 0.4),  # hollow under the nasal bone
            ("add", L.cone((s * 1.72, -3.9, -0.62), (s * 1.3, -6.0, -1.0), 0.3, 0.2), 0.2),  # facial crest
            ("add", L.cone((s * 1.85, -3.5, -0.35), (s * 1.98, -2.2, -0.35), 0.34, 0.33), 0.12),  # cheek arch
            ("add", L.cone((s * 1.98, -2.2, -0.35), (s * 1.6, -0.9, -0.4), 0.33, 0.36), 0.12),
            ("add", L.cone((s * 1.35, -2.2, 1.0), (s * 1.95, -2.15, 0.35), 0.34, 0.33), 0.12),  # bar behind the orbit
            ("add", L.cone((s * 1.95, -2.15, 0.35), (s * 1.98, -2.2, -0.35), 0.33, 0.33), 0.1),
            ("sub", L.sphere((s * 1.95, -3.1, 0.42), 0.82), 0.08),  # orbit
            ("add", Torus(L.p((s * 1.62, -3.1, 0.42)), L.R @ _n((s, -0.22, 0.12)), 0.93 * L.s, rf(pick(0.3, 0.42))), 0.08),
            ("add", L.sphere((s * 1.42, -3.1, 0.42), 0.78), 0.0),  # bauble eye
            ("sub", L.sphere((s * 2.2, -3.27, 0.5), pick(0.34, 0.4)), 0.03),
        ]
    ops.append(("sub", L.cone((0, -8.6, 0.0), (0, -10.4, -0.75), 0.22, 0.2), 0.12))  # split between the front bones
    ops.append(("add", Func(jaw, *box(L2)), 0.12))
    ops.append(("add", L2.ell((0, -9.2, -3.1), (0.72, 1.05, 0.5)), 0.25))  # the chin
    for s in (-1, 1):
        ops.append(("add", L.sphere((s * 1.45, -1.25, -0.65), 0.5), 0.2))  # hinge
        ux, lx = 1.18, 1.0
        if fdm:
            ops.append(("add", L.box((s * (ux - 0.18), -5.0, -2.1), (0.55, 1.8, 0.65), 0.15, rot_matrix(0, 0, s * 11)), 0.05))
        for i in range(5):
            y = -3.75 - 0.72 * i
            if fdm:
                if i:
                    ops.append(("sub", L.cone((s * 2.0, y + 0.36, -2.75), (s * 1.3 , y + 0.36, -2.75), 0.14), 0.02))
                continue
            x = np.interp(-y, [3.7, 6.7], [ux - 0.02, ux - 0.32])
            ops.append(("add", L.box((s * x, y, -2.2), (0.36, 0.33, 0.55), 0.12), 0.03))
            x = float(_JX(-y))
            ops.append(("add", L2.box((s * x, y, float(_JT(-y)) - 0.05), (0.38, 0.33, 0.5), 0.12), 0.03))
    for i in range(4):  # incisors
        a = math.radians(-54 + 36 * i)
        for fr, z, tilt in ((L, -2.2, 14), (L2, -2.6, -14)):
            q = (pick(0.72, 0.6) * math.sin(a), -9.85 - pick(0.55, 0.35) * math.cos(a), z)
            e = (pick(0.27, 0.4), pick(0.3, 0.5), pick(0.62, 0.55))
            ops.append(("add", fr.box(q, e, 0.12, rot_matrix(tilt, 0, 0) @ rot_matrix(0, 0, math.degrees(a))), 0.03))
    return ops


def _leaf(c, d, up, s=1.0):
    """Holly leaf: a pointed blade with three spines a side and a midrib."""
    d = _n(d)
    side = _n(np.cross(up, d))
    n = np.cross(d, side)
    M = np.stack([side, d, n], 1)
    t = config.fdm_pick(0.32, 0.6)

    def fn(X, Y, Z):
        X, Y, Z = X - c[0], Y - c[1], Z - c[2]
        x, y, z = [M[0, i] * X + M[1, i] * Y + M[2, i] * Z for i in range(3)]
        q = np.clip(y / (2.5 * s), 0, 1)
        w = s * (0.85 * np.sin(np.pi * q ** 0.8) ** 0.7 * (0.9 + 0.24 * np.cos(6 * np.pi * q + np.pi)) + 0.08)
        z = z - 0.25 * np.abs(x) + 0.1 * y * q  # folded along the midrib, tip drooping
        rib = 0.13 * np.clip(1 - np.abs(x) / 0.16, 0, 1)
        return smax(smax(np.abs(x) - w, np.abs(z) - t - rib, 0.12) * 0.75, np.abs(y - 1.25 * s) - 1.25 * s, 0.1)
    e = 2.6 * s + 0.4
    return Func(fn, np.asarray(c) - e, np.asarray(c) + e)


def _ring_pt(a, z, lift):
    """Like surf, but on the mean surface: straps bridge the folds."""
    r = float(_rad(a, z)) + lift
    return np.array([float(_CX(z)) + r * math.sin(a), float(_CY(z)) - r * math.cos(a), z])


def _rosette(c, n, s=1.0):
    u, v, w = frame(n)
    ops = []
    r = config.r_feature(0.33 * s)
    for i in range(7):
        a = 2 * math.pi * i / 7
        ops.append(("add", Sphere(c + (u * math.cos(a) + v * math.sin(a)) * 0.62 * s, r * 1.05), 0.05))
    ops.append(("add", Sphere(c + w * 0.18, 0.42 * s), 0.03))
    return ops


def _lantern(ring, H):
    """A horn lantern hanging from the point ring: loop, domed top, four posts round a candle, a foot."""
    pick, rf = config.fdm_pick, config.r_feature
    p = np.asarray(ring, float)
    r = rf(pick(0.33, 0.52))
    ops = [("add", Torus(p + (0, 0, -0.75), (0, 1.0, 0), 0.75, r), 0.0)]
    t = p + (0, 0, -1.75)
    ops += [("add", Cone(t + (0, 0, 0.2), t + (0, 0, -0.25), 0.42, 0.5), 0.05),
            ("add", Cone(t + (0, 0, -0.2), t + (0, 0, -0.85), 0.5, 1.0), 0.05),
            ("add", Box(t + (0, 0, -1.35), (1.3, 1.3, pick(0.3, 0.4)), 0.12), 0.05)]
    b = t + (0, 0, -4.3)
    ops.append(("add", Box(b, (1.3, 1.3, pick(0.34, 0.42)), 0.12), 0.0))
    ops.append(("add", Box((t + b) / 2 + (0, 0, -0.65), (0.74, 0.74, 1.5), 0.1), 0.0))  # the panes, glowing solid
    for sx in (-1, 1):
        for sy in (-1, 1):
            q = np.array([sx * 0.95, sy * 0.95, 0])
            ops.append(("add", Cone(t + q + (0, 0, -1.3), b + q, rf(pick(0.3, 0.45))), 0.0))
    for a in range(4):  # a candle flame in relief on each pane
        d = np.array([math.cos(a * math.pi / 2), math.sin(a * math.pi / 2), 0]) * 0.74
        m = (t + b) / 2 + d
        ops.append(("add", Ellipsoid(m + (0, 0, -0.65), (0.3, 0.3, 0.62)), 0.08))
    return ops


def _hand(wr, d, bar):
    """A fleshless fist closed over the lantern's loop at bar: wrist bones, knuckles and four curled fingers."""
    rf = config.r_feature
    d = _n(d)
    r = rf(config.fdm_pick(0.31, 0.56))
    ops = [("add", Cone(wr - d * 1.6 + (0, 0, 0.32), bar - d * 1.0 + (0, 0, 0.45), r * 1.15), 0.05),
           ("add", Cone(wr - d * 1.6 - (0, 0, 0.32), bar - d * 1.0 + (0, 0, 0.05), r * 1.15), 0.05),
           ("add", Ellipsoid(bar - d * 0.85 + (0, 0, 0.35), (0.72, 0.72, 0.6)), 0.15)]
    side = _n(np.cross((0, 0, 1.0), d))
    for i in range(4):
        o = side * (i - 1.5) * 0.52
        k = bar + o + d * 0.15 + (0, 0, 0.75)
        ops += [("add", Cone(bar + o * 0.8 - d * 0.75 + (0, 0, 0.5), k, r, r), 0.05), ("add", Sphere(k, r * 1.22), 0.04),
                ("add", Cone(k, k + d * 0.62 - (0, 0, 0.6), r, r), 0.04),
                ("add", Cone(k + d * 0.62 - (0, 0, 0.6), k + d * 0.1 - (0, 0, 1.3), r, r * 0.95), 0.04)]
    return ops


def _doorstep(f, H, seed):
    """Two worn slate slabs at the front, a wassail bowl on its side, apples and drifted snow."""
    pick = config.fdm_pick
    nz = Noise3(1.1, seed)

    def slab(c, e, rz):
        b = Box(c, e, 0.2, rot_matrix(0, 0, rz))
        lam = lambda X, Y, Z: b(X, Y, Z) + 0.09 * nz(X, Y, Z * 2.2)
        lo, hi = b.bbox()
        return Func(lam, lo - 0.2, hi + 0.2)
    f.add(slab((3.6, -7.3, H + 0.5), (4.6, 2.6, 0.75), 24))
    f.add(slab((4.5, -8.3, H + 1.5), (3.6, 1.8, 0.62), 24), k=0.03)
    # the bowl, tipped over, two-handled, on the ground at its right
    ax = _n((-0.55, -0.72, 0.28))
    c = np.array([-3.4, -7.0, H + 1.45])
    f.add(Ellipsoid(c, (1.75, 1.75, 1.75)))
    u, v, w = frame(ax)
    M = np.stack([u, v, w], 1)
    f.sub(Box(c + ax * 2.3, (2.6, 2.6, 1.6), 0.0, M))
    f.sub(Ellipsoid(c + ax * 0.75, (pick(1.15, 0.8), pick(1.15, 0.8), pick(1.4, 1.2)), M), k=0.06)
    f.add(Torus(c + ax * 0.68, ax, pick(1.52, 1.35), pick(0.34, 0.62)), k=0.05)
    f.add(Torus(c - ax * 1.6, ax, 0.62, pick(0.36, 0.5)), k=0.08)
    f.add(Torus(c + u * 1.75 + ax * 0.1, v, 0.58, pick(0.33, 0.52)), k=0.06)
    f.add(Ellipsoid(c + ax * 2.0 + (0, 0, -1.45), (1.7, 1.2, pick(0.35, 0.5))), k=0.3)  # spilt ale
    for x, y, r in ((-5.6, -8.0, 0.72), (-2.2, -9.7, 0.7), (-0.8, -8.5, 0.66)):
        p = np.array([x, y, H + 0.25 + r])
        f.add(Sphere(p, r), k=0.08)
        f.sub(Sphere(p + (0.1, -0.1, r + 0.08), 0.24), k=0.12)

    n2 = Noise2(2.6, seed + 3)

    def snow(X, Y, Z):
        a = np.arctan2(X - 0.7, -(Y - 2.2))
        r = np.sqrt((X - 0.7) ** 2 + (Y - 2.2) ** 2)
        R0 = np.sqrt(X * X + Y * Y)
        back = np.clip((np.cos(a - 2.5) + 0.75) / 1.2, 0, 1)
        hgt = back * (1.35 * np.exp(-((r - 6.3) / 2.1) ** 2) + 0.3) * (1 + 0.45 * n2(X, Y))
        hgt = hgt + 0.95 * np.exp(-(((X - 8.0) / 1.7) ** 2 + ((Y + 3.6) / 1.6) ** 2)) + 0.7 * np.exp(-(((X + 8.6) / 1.8) ** 2 + ((Y + 2.2) / 2.0) ** 2))
        hgt = hgt * np.clip((11.1 - R0) / 1.2, 0, 1) - 0.12
        return (Z - H - 0.15 - hgt) * 0.8
    f.add(Func(snow, (-11.3, -11.3, H - 0.7), (11.3, 11.3, H + 2.4)), k=0.25)


def build(seed=2053):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    pick, rf = config.fdm_pick, config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 27.5), config.vox(0.082))
    up = np.array([0, 0, H])
    # ---- the sheet and the bearer
    f.add(_sheet(H))
    f.sub(Ellipsoid((0.7, 2.2, H - 0.3), (4.6, 4.4, 2.0)), k=0.3)  # hollow under the hem
    for sx, y in ((-1, -2.2), (1, -3.3)):  # boots
        x = 0.5 + sx * 1.75
        f.add(Ellipsoid((x + sx * 0.1, y - 1.0, H + 0.75), (0.85, 1.5, 0.62)), k=0.0)
        f.add(Ellipsoid((x + sx * 0.05, y + 0.1, H + 1.1), (0.88, 0.95, 0.9)), k=0.3)
        f.add(Box((x + sx * 0.1, y - 0.8, H + 0.28), (0.9, 1.6, 0.25), 0.2), k=0.05)
        f.add(Cone((x, y + 0.6, H + 1.0), (x * 0.8, y + 3.4, H + 3.6), 0.85, 0.85), k=0.3)
    sh, el, wr = np.array([-2.6, 0.9, 14.3]), np.array([-5.6, -0.8, 13.5]), np.array([-7.1, -3.6, 14.4])
    f.add(_curtain(H, sh + up, el + up, wr + up), k=0.8)
    f.add(_limb([sh + up, el + up, wr + up], [1.35, 1.1, 1.05]), k=0.7)
    dv = _n(wr - el)
    f.sub(Ellipsoid(wr + up + dv * 1.15, (0.62, 0.62, 0.62)), k=0.1)
    bar = wr + up + dv * 2.1
    f.apply_ops(_hand(wr + up, dv, bar))
    f.apply_ops(_lantern(bar + (0, 0, 0.35), H))
    # ---- ribbons down the back and sides
    for a0, a1, z0, z1, ph in ((2.75, 2.45, 19.4, 4.6, 0.0), (3.35, 3.6, 19.2, 6.4, 2.0), (2.1, 1.75, 18.6, 7.4, 4.0), (4.0, 4.35, 18.6, 8.2, 1.0)):
        f.add(_ribbon(H, a0, a1, z0, z1, ph), k=0.04)
    for a, z, s in ((math.pi - 0.09, 19.5, 1.25), (2.1, 18.7, 0.85), (4.0, 18.7, 0.85)):
        f.apply_ops(_rosette(_ring_pt(a, z, 0.35) + up, (math.sin(a), -math.cos(a), 0.15), s))
    # ---- the skull
    head = Local(np.array([0.0, 0.7, 20.9]) + up, rot_matrix(0, 0, 12) @ rot_matrix(17, 0, 0), 1.0)
    hinge = np.array([0, -1.25, -0.65])
    Rj = rot_matrix(20, 0, 0)
    jaw = Local(head.p(hinge - Rj @ hinge), head.R @ Rj, 1.0)
    f.add(Ellipsoid(head.p((0, 0.35, -1.0)), (1.6, 1.25, 1.9)), k=0.8)  # the sheet drawn up behind the skull
    f.apply_ops(_skull_ops(head, jaw))
    # ---- bridle: a strap over the nose and one over the brow, with rosettes at the cheeks
    r = rf(pick(0.24, 0.5))
    for u, lo in ((4.75, -1.3), (1.15, -0.55)):
        t, b, w = float(_TOP(u)), float(_BOT(u)), float(_WID(u))
        m, hh = (t + b) / 2, (t - b) / 2
        pts = []
        for g in np.linspace(-1, 1, 25):
            th = g * math.pi * 0.62
            ex = 2 / 2.7
            x = w * 1.0 * math.copysign(abs(math.sin(th)) ** ex, th)
            z = m + hh * math.copysign(abs(math.cos(th)) ** ex, math.cos(th))
            pts.append(head.p((x, -u, z)))
        f.add(_limb(pts, [r] * 25, 2), k=0.05)
    for s in (-1, 1):
        f.apply_ops(_rosette(head.p((s * 1.72, -4.75, -0.85)), head.R @ _n((s, -0.15, 0)), 0.85))
        f.apply_ops(_rosette(head.p((s * 1.62, -0.6, 0.35)), head.R @ _n((s, 0.2, 0.2)), 1.0))
        # ears: stuffed cloth, cupped, turned a little outward
        e0, e1 = head.p((s * 0.95, -0.35, 0.75)), head.p((s * 1.75, 0.25, 4.5))
        d = _n(e1 - e0)
        side = _n(np.cross(d, head.R @ np.array([s * 0.35, -1.0, 0.2])))
        M = np.stack([side, np.cross(d, side), d], 1)
        fr = M[:, 1] if (M[:, 1] @ (head.R @ np.array([0, -1.0, 0]))) > 0 else -M[:, 1]
        mid = e0 + (e1 - e0) * 0.42
        f.add(Ellipsoid(mid, (1.0, 0.68, 2.0), M), k=0.2)
        f.add(Cone(mid, e1, 0.72, rf(pick(0.32, 0.6))), k=0.35)
        f.sub(Ellipsoid(mid + fr * 0.62 + d * 0.1, (0.56, pick(0.5, 0.36), 1.5), M), k=0.12)
    # ---- holly between the ears
    hc = head.p((0, -1.75, 1.45))
    for x, y, z, s in ((-1.0, -0.55, 0.25, 0.95), (1.0, -0.5, 0.25, 0.95), (0.15, -1.0, 0.12, 0.9), (-0.45, 0.75, 0.75, 0.85), (0.55, 0.7, 0.75, 0.85)):
        f.add(_leaf(hc + head.R @ np.array([x, y, 0]) * 0.2, head.R @ np.array([x, y, z]), head.R @ np.array([0, 0, 1.0]), s), k=0.05)
    for x, y in ((-0.38, 0.05), (0.38, 0.0), (0.0, -0.42), (0.02, 0.42)):
        f.add(Sphere(hc + head.R @ np.array([x, y, 0.5]), pick(0.4, 0.5)), k=0.03)
    # ---- collar of bells
    zc = Z_COLLAR
    ring = [_ring_pt(a, zc, 0.12) + up for a in np.linspace(0, 2 * math.pi, 49)]
    f.add(_limb(ring, [pick(0.42, 0.55)] * 49, 2), k=0.05)
    for a in np.linspace(-2.2, 2.2, 7):
        p = _ring_pt(a, zc, 0.5) + up + (0, 0, -0.75)
        o = np.array([math.sin(a), -math.cos(a), 0])
        rb = pick(0.68, 0.75)
        f.add(Sphere(p, rb), k=0.06)
        f.add(Torus(p, (0, 0, 1.0), rb, 0.16), k=0.05)
        if not config.FDM:
            f.sub(Cone(p + o * rb - (0, 0, 0.15), p + o * 0.3 - (0, 0, rb), 0.13), k=0.02)
    _doorstep(f, H, seed)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15)).astype(np.float32)
    m = f.to_manifold()
    HEAD_TOP = m.bounding_box()[5] - H
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    m = base + m
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda q: q.volume())
    return m.simplify(config.vox(0.004))  # merges the triangles of flat areas


def measure_height(m):
    """Top of the ears above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mari_lwyd.py",
#  "items": [
#   {"id": "detail:mari_lwyd", "name": "Mari Lwyd", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/mari_lwyd.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["arctic", "urban"],
#     "features": ["bauble eyes", "horse skull", "ribbons", "sheet", "skeletal hand", "snapping jaw"],
#     "gear": ["bells", "holly", "lantern", "ribbons", "sheet"],
#     "origin": ["britannic"],
#     "pose": ["looming at a doorstep, jaw open, lantern raised"],
#     "race": ["mari lwyd"],
#     "role": ["night visitor"],
#     "weapons": ["bite"]}}
#  ]}
# ///
