"""Amabie, Medium, 25 mm base: the sea spirit of Japanese folklore that rose glowing from the sea off Higo in 1846,
foretold six years of good harvests and an epidemic, and told people to draw its picture and show it to the sick.

Detail pass, sculpted from scratch:
- Pose: risen on its three tails on a wet rock, beak open in mid-prophecy, while a great wave breaks behind its left shoulder.
- Head: diamond eyes in raised lids, an open hooked beak with nostrils and a tongue, webbed ear fins, and combed hair
  parted in the middle.
- Hair: a thick mantle of separate, grooved locks that reaches the ground, blown away from the wave.
- Body: overlapping fish scales, tips toward the tails, that shrink along each tail; every tail ends in a webbed, rayed fan.
- Base: a swell with foam, limpets on the rock, and the woodblock news sheet of 1846 washed up in front, with the
  Amabie's own picture and two columns of writing on it.
In FDM the scales and locks are fewer and larger, the fins are thicker, and the foam is coarser.

Folklore creature (no SRD statistics). As in the 1846 print it has no arms.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import FAR, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb

META = {"name": "Amabie", "diam": 25.0, "size": "M", "height": 20.8, "color": (150, 176, 170)}
TAGS = {"category": "monster", "race": "amabie", "creature_type": "fey", "role": "prophet",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["bird beak", "diamond eyes", "long hair", "scales", "three tails"],
        "pose": "risen on three tails on a sea rock before a breaking wave"}
HEAD_TOP = None


# ------------------------------------------------------------------ tubes with relief
class Skin(Prim):
    """Elliptic tube along a curve with relief(a, s): a = angle round the tube (0 toward `front`), s = arc length.
    rx is the half width across `front`, ry the half depth along it."""

    def __init__(self, pts, rx, ry, front, relief=None, amp=0.3):
        C = _curve(pts, 24)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
        self.s = np.linspace(0, L[-1], max(60, int(L[-1] / 0.03)))
        self.Q = np.stack([np.interp(self.s, L, C[:, k]) for k in range(3)], 1)
        u = self.s / L[-1]
        self.rx = PchipInterpolator(np.linspace(0, 1, len(rx)), rx)(u)
        self.ry = PchipInterpolator(np.linspace(0, 1, len(ry)), ry)(u)
        T = np.gradient(self.Q, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        F = np.asarray(front, float) - self.T * (self.T @ np.asarray(front, float))[:, None]
        self.F = F / np.linalg.norm(F, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.F)
        self.relief, self.amp = relief, amp
        self.tree = cKDTree(self.Q)

    def bbox(self):
        r = np.maximum(self.rx, self.ry)[:, None] + self.amp
        return (self.Q - r).min(0), (self.Q + r).max(0)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, i = self.tree.query(P, distance_upper_bound=float(max(self.rx.max(), self.ry.max())) + 1.6, workers=-1)
        out = np.full(len(P), FAR)
        ok = np.isfinite(dist)
        i, o = i[ok], P[ok] - self.Q[i[ok]]
        a = np.arctan2((o * self.S[i]).sum(1), (o * self.F[i]).sum(1))
        r = 1 / np.sqrt((np.sin(a) / self.rx[i]) ** 2 + (np.cos(a) / self.ry[i]) ** 2)
        if self.relief is not None:
            r = r + self.relief(a, self.s[i])
        out[ok] = (dist[ok] - r) * 0.85
        return out.reshape(X.shape)


def _scales(rs, length, n, amp):
    """Relief of overlapping fish scales for a Skin that runs from the tail (s = 0) to the head: n scales round the tube,
    rows spaced to the local girth, free edges toward the tail."""
    s = np.linspace(0, length, 300)
    r = PchipInterpolator(np.linspace(0, 1, len(rs)), rs)(s / length)
    v = np.r_[0, np.cumsum(np.diff(s) / (0.52 * 2 * math.pi * r[1:] / n))]

    def fn(a, q):
        vv, u = np.interp(q, s, v), a * n / (2 * math.pi)
        out, done = np.zeros_like(u), np.zeros(u.shape, bool)
        top = np.ceil(vv)
        for j in (top + 1, top):
            du = u - 0.5 * (j % 2)
            du = np.abs(du - np.round(du))
            t = (j - vv) / 1.42
            w = np.sqrt((du / 0.6) ** 2 + t * t)
            sel = ~done & (w < 1)
            h = amp * (0.15 + 0.85 * t) * np.clip((1 - w) / 0.16, 0, 1) - 0.25 * amp * np.exp(-(du / 0.07) ** 2) * (t < 0.7)
            out[sel] = h[sel]
            done |= sel
        return (out - 0.3 * amp) * np.clip(np.interp(q, s, r) / 1.35, 0.5, 1)  # finer relief where the scales are small
    return fn


def _strands(m, amp, twist, ph):
    return lambda a, s: amp * (np.sqrt(np.cos(0.5 * m * (a + twist * s) + ph) ** 2 + 0.06) - 0.65)


def _length(pts):
    return float(np.linalg.norm(np.diff(_curve(pts, 24), axis=0), axis=1).sum())


def _scaly(pts, rx, ry, front, n):
    amp = config.fdm_pick(0.2, 0.21)
    return Skin(pts, rx, ry, front, _scales(rx, _length(pts), n, amp), amp)


def _fan(c, d, up, r, half, rays, t, bend=0.0):
    """Webbed fin: a fan of radius r round c, opening along d over +-half radians, with raised rays and a scalloped edge.
    bend lifts the outer edge toward `up`."""
    d = _n(d)
    up = _n(np.asarray(up, float) - d * float(np.dot(up, d)))
    sd = np.cross(d, up)
    c = np.asarray(c, float)

    def fn(X, Y, Z):
        o = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(o[k] * w[k] for k in range(3)) for w in (sd, d, up))
        q = np.sqrt(x * x + y * y) + 1e-6
        a = np.arctan2(x, y)
        ray = np.abs(np.cos(math.pi * (rays - 1) * (a / half + 1) / 2))  # 1 on a ray, 0 between two
        z = z - bend * (q / r) ** 2 * r
        th = t * (1.12 - 0.2 * np.clip(q / r, 0, 1)) + config.fdm_pick(0.15, 0.12) * ray ** 6 - 0.03
        edge = r * (1 - config.fdm_pick(0.12, 0.07) * (1 - ray ** 1.5)) * (1 - 0.1 * (a / half) ** 2)
        side = q * np.sin(np.clip(np.abs(a) - half, -math.pi / 2, math.pi / 2)) - 0.22
        return smax(smax(np.abs(z) - th, q - edge, 0.15), side, 0.15) * 0.8
    e = r * (1.1 + abs(bend)) + t
    return Func(fn, c - e, c + e)


# ------------------------------------------------------------------ head
def _cap(L):
    """Combed hair on the skull, parted in the middle and open over the face."""
    def fn(X, Y, Z):
        o = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        x, y, z = (sum(L.R[k, i] * o[k] for k in range(3)) / L.s for i in range(3))
        px, py, pz = x / 1.95, (y - 0.42) / 2.1, (z - 0.35) / 2.0
        d = (np.sqrt(px * px + py * py + pz * pz) - 1) * 1.95
        th = np.arctan2(py + 0.15 * np.abs(px), pz + 0.75)
        d = d - config.fdm_pick(0.1, 0.09) * np.sin(config.fdm_pick(22, 13) * th + 1.2 * np.abs(px)) * np.clip(np.abs(px) * 4, 0, 1)
        d = d + 0.2 * np.exp(-(x / 0.17) ** 2) * np.clip((z - 0.4) * 2, 0, 1)
        face = smax(z - (1.72 - 0.7 * np.abs(x) ** 1.4), y + 0.55 + 0.25 * np.clip(-z, 0, 2), 0.25)
        return smax(d * 0.8, -face * 0.7, 0.2) * L.s
    return Func(fn, L.c - 2.7 * L.s, L.c + 2.7 * L.s)


def _diamond(L, q, R, a, b, t, k=0.06):
    """Rhombic plate (half width a, half height b, half thickness t) facing the local -y of R."""
    c, M, s = L.p(q), L.R @ R, L.s
    n = a * b / math.hypot(a, b)

    def fn(X, Y, Z):
        o = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(M[i, j] * o[i] for i in range(3)) / s for j in range(3))
        return smax((np.abs(x) / a + np.abs(z) / b - 1) * n, np.abs(y) - t, k) * s
    e = (max(a, b, t) + 0.1) * s * 1.2
    return Func(fn, c - e, c + e)


def _head(f, L):
    pick = config.fdm_pick
    f.add(L.ell((0, 0.2, 0.3), (1.62, 1.85, 1.75)), k=0.3)
    f.add(L.ell((0, -0.5, -0.75), (1.25, 1.2, 1.1)), k=0.5)  # face below the eyes
    for s in (-1, 1):
        f.add(L.ell((s * 0.9, -0.95, -0.55), (0.5, 0.5, 0.45)), k=0.35)  # cheeks
    # beak: high-ridged upper half with a hooked tip, dropped lower half, tongue between them
    f.add(Skin([L.p(q) for q in ((0, -0.7, -0.2), (0, -1.7, -0.25), (0, -2.7, -0.42), (0, -3.45, -0.85), (0, -3.72, -1.5))],
               [L.s * r for r in (0.95, 0.8, 0.56, 0.42, pick(0.29, 0.44))], [L.s * r for r in (0.75, 0.66, 0.54, 0.44, pick(0.29, 0.44))],
               L.R @ (0, 0, 1.0), lambda a, s: 0.12 * np.exp(-(a / 0.3) ** 2)), k=0.18)
    f.sub(L.ell((0, -2.1, -1.22), (1.5, 1.35, 0.42), rot_matrix(14, 0, 0)), k=0.1)  # open gape
    f.add(Skin([L.p(q) for q in ((0, -0.7, -1.35), (0, -1.6, -1.72), (0, -2.4, -2.02), (0, -2.95, -2.12))],
               [L.s * r for r in (0.85, 0.72, 0.5, pick(0.3, 0.45))], [L.s * r for r in (0.5, 0.42, 0.36, pick(0.29, 0.42))],
               L.R @ (0, 0, 1.0)), k=0.18)
    f.add(_limb([L.p((0, -0.9, -1.2)), L.p((0, -1.7, -1.36)), L.p((0, -2.25, -1.42))], [0.42, pick(0.36, 0.5), pick(0.31, 0.45)], 4), k=0.12)
    for s in (-1, 1):
        f.sub(L.ell((s * 0.55, -1.75, 0.1), (0.13, 0.26, 0.12), rot_matrix(-12, 0, s * 12)), k=0.04)  # nostril
        # diamond eye: a raised lid, a hollow, the ball and a slit pupil
        R = rot_matrix(-6, s * 8, s * 33)
        q = np.array([s * 0.93, -1.33, 0.42])
        o = R @ (0, -1.0, 0)
        f.add(_diamond(L, q, R, 0.95, 0.74, 0.2, 0.12), k=0.22)
        f.sub(_diamond(L, q + o * 0.3, R, 0.72, 0.54, 0.24, 0.03), k=0.05)
        f.add(L.ell(q - o * 0.02, (0.5, 0.26, 0.38), R), k=0.02)
        f.sub(L.ell(q + o * 0.3, (pick(0.13, 0.16), 0.2, 0.27), R), k=0.02)


# ------------------------------------------------------------------ sea
WD = math.radians(38)  # direction of the great wave from the centre (0 = +x)
_PRO = _curve([(8.6, -1.2), (9.2, 2.2), (9.5, 5.4), (9.0, 8.8), (7.5, 11.2), (5.6, 11.7), (4.3, 10.7), (4.0, 9.5)], 40)
_PT = PchipInterpolator((0, 0.25, 0.5, 0.72, 0.9, 1.0), (2.5, 1.75, 1.35, 1.0, 0.7, 0.5))(np.linspace(0, 1, len(_PRO)))
_P0 = np.array([9.0, 0.0])


def _env(p):
    """Size of the wave at the angle p from WD: 1 in the middle, dying into the swell at both ends."""
    return 0.03 + 0.95 * np.exp(-(np.abs(p) / 0.62) ** 2.6)


def _wave():
    tree = cKDTree(_PRO)
    u = np.linspace(0, 1, len(_PRO))
    pick = config.fdm_pick

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = np.arctan2(Y, X) - WD
        p = np.arctan2(np.sin(p), np.cos(p))
        e = _env(p)
        q = np.stack([((np.hypot(X, Y) - _P0[0]) / e + _P0[0]).ravel(), ((Z - _P0[1]) / e).ravel()], 1)
        d, i = tree.query(q, workers=-1)
        d, i = d.reshape(X.shape), i.reshape(X.shape)
        # streaks of water drawn up the face, fanning toward the lip
        g = p * (1 + 0.25 * u[i])
        streak = 0.65 * np.sqrt(np.cos(pick(12, 9) * g + 1.6 * u[i] + 0.4 * np.sin(6 * u[i])) ** 2 + 0.02) - 0.5
        streak = streak + pick(0.45, 0.2) * np.sqrt(np.sin(pick(31, 17) * g - 1.1 * u[i] + 0.8 * np.sin(5 * p)) ** 2 + 0.03)
        th = np.maximum(_PT[i] * e ** 0.6, pick(0.64, 1.1) * np.clip(e / 0.22, 0, 1)) + pick(0.2, 0.2) * streak * np.clip(3 * u[i], 0, 1) * np.clip(e * 2 - 0.3, 0, 1)
        return (d * e - th) * 0.7
    return Func(fn, (-11.6, -11.6, -0.7), (11.6, 11.6, 13.5))


def _on_wave(p, k):
    """World point of the profile's middle line at angle p from WD and fraction k of its length; and the inward direction."""
    q = _PRO[int(k * (len(_PRO) - 1))]
    e = float(_env(p))
    r, z = _P0[0] + (q[0] - _P0[0]) * e, q[1] * e
    a = p + WD
    return np.array([r * math.cos(a), r * math.sin(a), z]), np.array([-math.cos(a), -math.sin(a), 0.0]), e


def _foam(f, rng):
    pick = config.fdm_pick
    P = np.linspace(-0.6, 0.62, pick(15, 9))
    for n, p in enumerate(P):  # the claws of the breaking crest
        c, w, e = _on_wave(p, 0.97)
        tn = np.array([-math.sin(p + WD), math.cos(p + WD), 0]) * rng.uniform(-0.35, 0.35)
        ln = (1.5 if n % 2 else 1.0) * (0.45 + 0.6 * e)
        r = pick(0.46, 0.68)
        f.add(_limb([c, c + (w * 0.55 + tn * 0.4) * ln + (0, 0, -0.25 * ln), c + (w * 0.75 + tn) * ln + (0, 0, -0.95 * ln),
                     c + (w * 0.42 + tn * 1.3) * ln + (0, 0, -1.35 * ln)], [r * 1.35, r * 1.15, r * 1.0, pick(0.4, 0.68)], 4), k=0.2)
    for _ in range(pick(70, 30)):  # froth rolling over the top of it
        p, k = rng.uniform(-0.72, 0.74), rng.uniform(0.74, 0.98)
        c, w, e = _on_wave(p, k)
        th = float(np.interp(k, np.linspace(0, 1, len(_PT)), _PT)) * e
        f.add(Sphere(c + (0, 0, th * 0.85) + w * rng.uniform(0, 0.4) * th, rng.uniform(0.32, 0.55) + pick(0, 0.12)), k=0.1)


ROCK = (0.0, 0.2)
PAPER = np.array([-0.2, -7.75])


def _sea(seed):
    n1, n2, n3 = Noise2(1.1, seed), Noise2(3.4, seed + 1), Noise2(0.55, seed + 2)
    pick = config.fdm_pick

    def fn(X, Y, Z):
        R = np.hypot(X, Y)
        rr = np.hypot(X - ROCK[0], (Y - ROCK[1]) * 1.05)
        ph = 1.25 * (X * math.cos(WD) + Y * math.sin(WD)) + 1.1 * n2(X, Y)
        h = 0.45 + 0.3 * (1 - np.sqrt(np.sin(0.5 * ph) ** 2 + 0.03) * 2 + 0.5) * 0.8 + 0.07 * n1(X, Y)
        ring = np.exp(-((rr - 5.9 - 0.5 * n2(X, Y)) / 0.5) ** 2)  # wash round the rock
        h = h + ring * (0.28 + pick(0.16, 0.08) * n3(X, Y))
        fade = np.clip((11.55 - R) / 1.1, 0, 1)
        h = (h + 0.25) * fade * fade * (3 - 2 * fade) - 0.25
        return (Z - h) * 0.6
    return Func(fn, (-11.6, -11.6, -0.7), (11.6, 11.6, 2.4))


def _rock(seed):
    nz, nf = Noise3(2.0, seed + 5), Noise3(0.7, seed + 6)
    rng = np.random.default_rng(seed)
    planes = []
    for i in range(11):  # facets
        a = 2 * math.pi * i / 11 + rng.uniform(-0.2, 0.2)
        planes.append((_n((math.cos(a), math.sin(a), rng.uniform(0.35, 1.0))), rng.uniform(4.3, 5.0)))

    def fn(X, Y, Z):
        x, y = X - ROCK[0], Y - ROCK[1]
        d = Z - 2.35 - 0.06 * x + 0.05 * y
        for n, r in planes:
            d = smax(d, x * n[0] + y * n[1] + Z * n[2] - r, 0.25)
        return (d + 0.28 * nz(X, Y, Z) + 0.15 * nf(X, Y, Z) + 0.18 * np.abs(np.sin(2.6 * Z + 0.5 * x)) ** 6) * 0.8
    return Func(fn, (-6.4, -6.4, -0.7), (6.4, 6.6, 3.0))


def _paper():
    """The news sheet: a limp sheet on the water, solid beneath, with the picture and the writing in relief."""
    c, s = math.cos(math.radians(7)), math.sin(math.radians(7))
    hw, hh = 2.75, 2.0
    ink = config.fdm_pick(0.17, 0.18)
    w = config.fdm_pick(0.17, 0.27)

    def seg(u, v, a, b, r):
        dx, dy = b[0] - a[0], b[1] - a[1]
        t = np.clip(((u - a[0]) * dx + (v - a[1]) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1)
        return np.hypot(u - a[0] - dx * t, v - a[1] - dy * t) - r

    def art(u, v):
        d = np.hypot(u + 1.1, v - 0.95) - 0.47  # head
        d = np.minimum(d, seg(u, v, (-1.4, 0.9), (-2.1, 0.66), w * 0.9))  # beak
        d = np.minimum(d, seg(u, v, (-1.1, 0.15), (-1.1, -0.4), 0.3))  # body
        for x in (-1.85, -1.1, -0.35):  # three tails
            d = np.minimum(d, seg(u, v, (-1.1, -0.4), (x, -1.35), w))
        d = np.minimum(d, seg(u, v, (-0.62, 0.95), (-0.25, -1.0), w))  # hair
        d = np.maximum(d, 0.13 - np.hypot(u + 1.27, v - 1.0))  # eye
        for x, ends in ((0.75, (1.5, -1.45)), (1.75, (1.5, -0.9))):  # columns of characters
            y = ends[0]
            k = 0
            step = config.fdm_pick(0.85, 1.1)
            while y > ends[1] + 0.3:
                d = np.minimum(d, seg(u, v, (x - 0.28, y), (x + 0.28, y - 0.05), w * 0.65))
                d = np.minimum(d, seg(u, v, (x + (-0.12 if k % 2 else 0.1), y + 0.12), (x + (0.16 if k % 2 else -0.16), y - 0.32), w * 0.65))
                y -= step
                k += 1
        return d

    def fn(X, Y, Z):
        x, y = X - PAPER[0], Y - PAPER[1]
        u, v = c * x + s * y, -s * x + c * y
        curl = config.fdm_pick(0.5, 0.25) * np.clip((np.abs(u) + np.abs(v) - 3.5) / 1.2, 0, 1) ** 2 * (u * v > 0)
        top = 1.42 + 0.13 * np.sin(1.3 * u + 0.6) + 0.1 * np.sin(1.7 * v + u) + 0.12 * v + curl
        top = top + ink * np.clip(0.5 - art(u, v) / 0.12, 0, 1)
        e = smax(np.abs(u) - hw - 0.05 * np.sin(5 * v), np.abs(v) - hh - 0.05 * np.sin(4 * u), 0.05)
        return smax((Z - top) * 0.75, e + 0.35 * np.clip(top - 0.55 - Z, 0, 1), 0.06)
    return Func(fn, (PAPER[0] - 3.2, PAPER[1] - 2.7, 0.0), (PAPER[0] + 3.2, PAPER[1] + 2.7, 2.7))


# ------------------------------------------------------------------ hair
def _hair(f, rng, L):
    pick = config.fdm_pick
    # the mantle under the locks
    M = [(0.1, 0.9, 18.2), (-0.1, 1.9, 15.2), (-0.35, 2.5, 11.5), (-0.9, 3.1, 7.5), (-1.7, 3.8, 3.8), (-2.4, 4.3, 0.9)]
    f.add(Skin(M, [1.5, 2.2, 2.6, 2.8, 3.1, 3.4], [1.0, 1.05, 1.0, 0.95, 0.9, 0.7], (0, 1.0, 0),
               _strands(pick(26, 14), 0.2, 0.03, 0.0)), k=0.3)
    f.add(_cap(L), k=0.12)
    n = pick(15, 10)
    for j in range(n):  # locks over the mantle, from the parting round the back
        t = 2 * j / (n - 1) - 1  # -1 on its right, +1 on its left
        a = t * 1.75
        out = 1.0 + 0.25 * (j % 2)
        sweep = 2.6 + 1.2 * (1 - t) / 2 + rng.uniform(-0.5, 0.5)
        ends = (0.8 if j % 3 else rng.uniform(1.4, 2.4))
        pts = [L.p((1.0 * math.sin(a), 0.5 + 0.9 * math.cos(a), 1.75))]
        for z, rx, ry in ((17.0, 2.35, 2.1), (14.0, 2.75, 1.5), (10.5, 3.1, 1.25), (6.8, 3.3, 1.2), (3.4, 3.9, 1.3), (ends, 4.7, 1.6)):
            q = (18.2 - z) / 17.4
            cx = np.interp(z, [m[2] for m in M[::-1]], [m[0] for m in M[::-1]])
            cy = np.interp(z, [m[2] for m in M[::-1]], [m[1] for m in M[::-1]])
            wob = 0.45 * math.sin(6.5 * q + 1.7 * j) * q
            pts.append(np.array([cx - (sweep - 2.4) * q * q + rx * math.sin(a) + wob, cy + ry * math.cos(a) * out - 0.2 + 0.5 * q * q, z]))
        r = pick(0.64, 0.84) * rng.uniform(0.92, 1.12)
        f.add(Skin(pts, [r * 0.8, r * 1.1, r * 1.2, r * 1.2, r * 1.1, r * 0.9, pick(0.44, 0.64)],
                   [r * 0.6, r * 0.8, r * 0.85, r * 0.85, r * 0.8, r * 0.7, pick(0.42, 0.62)], (math.sin(a), math.cos(a), 0),
                   _strands(pick(8, 5), pick(0.15, 0.13), 0.12, j)), k=0.1)
    # side locks falling in front of the shoulders
    for s, pts in ((-1, [(-1.5, -0.4, 18.6), (-2.35, -0.9, 16.6), (-2.6, -1.5, 14.0), (-2.75, -1.6, 11.0), (-3.4, -1.2, 7.6), (-4.7, -0.9, 5.2), (-5.6, -1.3, 4.0)]),
                   (-1, [(-1.7, 0.1, 18.4), (-2.6, 0.0, 16.0), (-3.0, -0.4, 13.0), (-3.3, -0.2, 9.5), (-4.3, 0.5, 6.0), (-5.6, 0.9, 3.2), (-6.4, 0.7, 1.2)]),
                   (1, [(1.5, -0.5, 18.6), (2.4, -1.0, 16.6), (2.55, -1.6, 14.0), (2.5, -1.75, 11.2), (2.45, -1.6, 8.6), (2.9, -1.7, 6.6), (2.6, -2.3, 5.5)]),
                   (1, [(1.7, 0.1, 18.4), (2.65, 0.0, 16.0), (2.95, -0.3, 13.0), (2.95, 0.0, 9.5), (3.1, 0.7, 6.0), (3.4, 1.4, 3.6), (3.2, 2.0, 1.6)])):
        r = pick(0.62, 0.8)
        f.add(Skin(pts, [r * 0.8, r * 1.1, r * 1.15, r * 1.1, r, r * 0.8, pick(0.44, 0.64)], [r * 0.7, r * 0.8, r * 0.8, r * 0.8, r * 0.75, r * 0.7, pick(0.42, 0.62)],
                   (s * 0.8, -0.6, 0), _strands(pick(8, 5), pick(0.15, 0.13), 0.15, 0.4)), k=0.1)


# ------------------------------------------------------------------ build
def build(seed=1846):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    pick = config.fdm_pick
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 22.5), config.vox(0.085))
    rng = np.random.default_rng(seed)
    f.add(_sea(seed))
    f.add(_rock(seed), k=0.12)
    f.add(_wave(), k=0.6)
    _foam(f, rng)
    f.add(_paper(), k=0.05)
    for a, r in ((-1.55, 4.3), (-1.2, 4.7), (-1.9, 4.75), (2.75, 4.5), (3.05, 4.9), (-0.15, 4.4), (0.15, 4.8)):  # limpets
        c = np.array([ROCK[0] + r * math.cos(a), ROCK[1] + r * math.sin(a), 1.0])
        s = f.surface_point(c - (0, 0, 0.8), (0, 0, 1.0), 4.0)
        if s is not None:
            o = _n((math.cos(a), math.sin(a), 1.0))
            f.add(Cone(s - o * 0.1, s + o * 0.42, pick(0.52, 0.72), pick(0.16, 0.45)), k=0.03)
    # tails, from the tip up into the hips
    hip = (0.0, 0.8, 5.6)
    for pts in ([(-4.5, -4.0, 2.55), (-3.7, -3.1, 2.5), (-2.7, -1.9, 2.9), (-1.4, -0.5, 4.1), hip],
                [(4.6, -3.8, 2.55), (3.8, -2.9, 2.5), (2.8, -1.8, 2.9), (1.4, -0.5, 4.1), hip],
                [(-0.1, 6.4, 3.2), (-0.1, 5.2, 2.6), (0.0, 3.6, 2.8), (0.0, 2.0, 4.0), hip]):
        d = np.array(pts[0]) - np.array(pts[1])
        rr = [pick(0.55, 0.65), 0.8, 1.15, 1.6, 1.8]
        f.add(_scaly(pts, rr, rr, (0, 0, 1.0), pick(11, 8)), k=0.15)
        f.add(_fan(np.array(pts[0]) - _n(d) * 0.35, d + (0, 0, 0.1), (0, 0, 1.0), pick(2.7, 2.7), 1.0, pick(7, 5), pick(0.43, 0.62), 0.12), k=0.15)
    # body
    P = [(0.0, 0.9, 4.4), (0.25, 0.6, 6.6), (0.4, 0.45, 9.2), (0.1, 0.1, 11.8), (-0.1, 0.1, 13.8), (0.0, -0.1, 15.4), (0.0, -0.2, 16.6)]
    f.add(_scaly(P, [1.7, 2.45, 2.15, 2.4, 2.05, 1.35, 1.3], [1.5, 2.05, 1.8, 2.0, 1.75, 1.3, 1.3], (0, -1.0, 0), pick(17, 12)), k=0.2)
    # head
    L = Local((0.05, -0.6, 17.9), rot_matrix(-4, 3, 10), 1.25)
    _hair(f, rng, L)
    _head(f, L)
    for s in (-1, 1):  # ear fins through the hair
        f.add(_fan(L.p((s * 1.75, -0.15, 0.1)), L.R @ (s * 1.0, 0.45, 0.45), L.R @ (s * 0.3, -1.0, 0.2), 2.0, 0.75, pick(5, 4), pick(0.43, 0.62), 0.1), k=0.12)
    HEAD_TOP = float(L.p((0, 0.4, 2.35))[2])
    # ---- keep it on the plate, then seat it
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, np.broadcast_to(np.hypot(X, Y) - (R_top - 0.15), f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(-0.6 - Z, f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[np.abs(f.d) < 1e-4] = 1e-4
    m = f.to_manifold()
    parts = sorted(m.decompose(), key=lambda p: -p.volume())
    if len(parts) > 1:
        print("loose pieces dropped:", [(round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts[1:]])
    return bevel_base(META["diam"]) + parts[0].simplify(0.005).translate((0, 0, H))  # merges the flat facets of the water


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/amabie.py",
#  "items": [
#   {"id": "detail:amabie", "name": "Amabie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.8, "preview": "dnd-minis/previews/detail/amabie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["bird beak", "diamond eyes", "long hair", "scales", "three tails"],
#     "origin": ["japanese"],
#     "pose": ["risen on three tails on a sea rock before a breaking wave"],
#     "race": ["amabie"],
#     "role": ["prophet"]}}
#  ]}
# ///
