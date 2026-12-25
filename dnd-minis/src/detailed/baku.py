"""Baku, Medium, 25 mm base: the dream-eater of Japanese and Chinese legend, made from the pieces left over when the
other animals were finished: the trunk and tusks of an elephant, the eyes of a rhinoceros, the tail of an ox and the
legs and paws of a tiger. A sleeper who wakes from a bad dream calls it three times, and it comes and eats the dream.
Here it has come into the bedroom, set a paw on the quilt, and is drawing the nightmare out of the pillow.

Body: sculpted from scratch after the baku carved on temple beams, from lofted sections (`loft.Loft`) with separate
muscles; tiger stripes cut into the coat, spiral curls on shoulder and haunch, flame-shaped tufts behind the joints, a
mane of overlapping locks (`loft.lock`) and a flaming tuft on the raised ox tail.
Nightmare: a horned, wailing face in a twist of smoke, its top already going into the trunk.

Base: tatami mats, woven, with patterned cloth borders; the corner of a rumpled quilt; the tasselled pillow; a
candle stand, the candle just gone out; a folding fan.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import label

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, curve, muscle, no_specks

META = {"name": "Baku", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 132, 112)}
TAGS = {"category": "monster", "race": "baku", "creature_type": "celestial", "role": "guardian",
        "weapons": ["tusks", "claws"], "gear": ["pillow", "quilt", "candle stand", "folding fan"], "armor": "none",
        "features": ["trunk", "tusks", "fan ears", "tiger stripes", "curled mane", "flame tufts", "ox tail",
                     "nightmare spirit", "tatami"],
        "pose": "one paw on the quilt, drawing a nightmare out of a pillow with its trunk"}
HEAD_TOP = None
MAT = 0.45  # top of the tatami above the base top
UP = np.array([0, 0, 1.0])
PILLOW = (5.3, -6.9, 24.0)  # centre and yaw


def _floor(R):
    """Tatami: one mat along x < SX, others across; rush weave and patterned cloth borders."""
    SX, SY = -3.9, 2.6

    def top(x, y):
        left = x < SX
        u, v = np.where(left, y, x), np.where(left, x, y)  # u runs along the rushes' cross threads
        p, q = 0.62, 0.95
        row = np.floor(v / p)
        w = 0.5 + 0.5 * np.cos(2 * math.pi * (v / p - row - 0.5))
        b = 0.5 + 0.5 * np.cos(2 * math.pi * (u / q + 0.5 * np.mod(row, 2)))
        z = MAT - 0.16 + 0.17 * np.sqrt(w) * (0.45 + 0.55 * b)
        # borders: both sides of the long seam and of the cross seam
        d1 = np.abs(x - SX)
        d2 = np.where(left, 9.0, np.abs(y - SY))
        for d, along in ((d2, x), (d1, y)):
            m = np.abs(np.mod(along, 1.5) - 0.75) + np.abs(d - 0.72)
            hem = MAT + 0.1 - 0.13 * np.exp(-((m - 0.42) / 0.1) ** 2)
            z = np.where(d < 1.35, hem, z)
            z = z - 0.26 * np.exp(-(d / 0.18) ** 2)
        return z
    return top


def _quilt(x, y, n1):
    """(signed distance to the outline, height) of the quilt."""
    a = math.radians(16)
    u, v = (x - 1.1) * math.cos(a) + (y + 1.6) * math.sin(a), -(x - 1.1) * math.sin(a) + (y + 1.6) * math.cos(a)
    e = np.maximum(-u, v) + 0.22 * n1(x * 0.7, y * 0.7)
    puff = np.abs(np.sin(math.pi * u / 2.5) * np.sin(math.pi * v / 2.5)) ** 0.5
    fold = 0.32 * np.exp(-((u - 1.9 - 0.35 * np.sin(0.8 * v)) / 0.42) ** 2) * (v < -2.6) + 0.35 * np.exp(-((u + 0.6 * v - 4.6) / 0.5) ** 2)
    return e, MAT + 0.42 + 0.3 * puff + fold + 0.12 * n1(x, y)


def _skin(f, o, d, tmax=4.0):
    """First surface point walking from o (inside) along d."""
    d = _n(d)
    ts = np.arange(0, tmax, f.h * 0.5)
    i = np.nonzero(f.sample(np.asarray(o, float) + ts[:, None] * d) >= 0)[0]
    return np.asarray(o, float) + d * ts[i[0] if len(i) else 0]


def _rod(pts, rs):
    """A free-standing cord: never thinner than the print target allows."""
    return cord(pts, np.maximum(rs, config.fdm_pick(0.31, 0.51)))


def lock(p0, d0, L, w, side, bend, t=0.3, n=11, wob=0.1):
    """A flame-shaped lock, as `loft.lock` but with the finer point that a figure of this size needs."""
    p0, d0, bend, side = np.asarray(p0, float), _n(d0), _n(bend), _n(side)
    t, tip = max(t, config.fdm_pick(0.34, 0.5)), config.fdm_pick(0.31, 0.51)
    rows = []
    for u in np.linspace(0, 1, 8):
        p = p0 + L * (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) + side * L * wob * math.sin(2 * math.pi * u * 0.95)
        prof = (0.8 + 0.6 * u) if u < 0.33 else (1 - ((u - 0.33) / 0.67) ** 0.95)
        rows.append((*p, max(tip, t * (1 - 0.6 * u ** 2.5)), max(tip, w * prof), max(tip, w * prof)))
    return Loft(rows, side, n=n, blade=True)


def _paw(f, wr, c, yaw, s):
    """Tiger paw: c is the middle of the sole."""
    a = math.radians(yaw)
    F, S = np.array([math.sin(a), -math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
    f.add(Cone(wr, c + UP * 1.1 * s - F * 0.3 * s, 1.15 * s, 1.35 * s), k=0.4)
    f.add(Ellipsoid(c + UP * 0.85 * s, (1.75 * s, 1.7 * s, 0.95 * s), rot_matrix(0, 0, yaw)), k=0.35)
    for k, spread, L in ((-1.5, -0.3, 1.2), (-0.5, -0.09, 1.65), (0.5, 0.09, 1.65), (1.5, 0.3, 1.2)):
        d = _n(F + S * spread)
        r = c + S * k * 1.0 * s + F * 0.4 * s
        kn, tip = r + d * L * 0.45 * s + UP * 1.3 * s, r + d * L * s + UP * 0.66 * s
        f.add(Cone(r + UP * s, kn, 0.8 * s, 0.86 * s), k=0.12)
        f.add(Cone(kn, tip, 0.85 * s, 0.76 * s), k=0.08)
        cl = tip + d * 0.4 * s + UP * 0.2 * s
        rt = config.fdm_pick(0.3, 0.49)
        f.add(cord([cl, cl + d * 0.7 * s + UP * 0.08, cl + d * 1.2 * s - UP * 0.6 * s], [max(rt, 0.36), max(rt, 0.33), rt]), k=0.05)


def _head(f, L):
    """Elephant head in the frame L (x its left, -y forward)."""
    tr = config.fdm_pick(0.31, 0.51)
    f.add(L.ell((0, 0.2, 0.2), (1.75, 1.9, 1.75)), k=0.5)
    for sx in (-1, 1):
        f.add(L.ell((sx * 0.72, -0.25, 1.05), (0.95, 1.1, 1.0)), k=0.3)  # the two domes of the forehead
        f.add(L.ell((sx * 1.25, -0.2, -0.75), (0.7, 1.15, 1.0)), k=0.4)  # cheek
        f.add(L.cone((sx * 1.45, -0.1, -0.1), (sx * 1.0, -1.6, -0.55), 0.42, 0.42), k=0.3)
    # ---- trunk: down from the brow, forward and up to the nightmare
    tk = Loft([(*L.p(p), r, r * 0.95, r) for p, r in (((0, -1.0, 0.35), 1.12), ((0, -1.95, -0.6), 1.05), ((0, -2.65, -1.9), 0.94), ((0.05, -3.25, -3.1), 0.84),
                                                       ((0.2, -4.25, -3.75), 0.74), ((0.45, -5.25, -3.35), 0.66), ((0.75, -5.65, -2.3), 0.6), ((0.95, -5.6, -1.35), 0.62), ((1.0, -5.65, -0.85), 0.72))],
              L.R @ np.array([0, -1.0, 0.45]), n=54, cap=0.35)
    f.add(tk, k=0.45)
    n = 25
    for i in range(n):  # wrinkles, deepest on the outer face
        t = 0.09 + 0.83 * i / (n - 1)
        w = config.fdm_pick(0.12, 0.13)
        pts = [tk.surf(t + 0.006 * math.sin(a * 0.05 + i), abs(a), 1 if a >= 0 else -1, 0.04) for a in range(-125, 126, 14)]
        f.sub(cord(pts, [w * (0.35 + 0.65 * math.cos(math.radians(a * 0.68))) for a in range(-125, 126, 14)]), k=0.1)
    c, T, U, S, r = tk.at(1.0)
    for sx in (-1, 1):
        f.sub(Ellipsoid(c + T * 0.35 + S * sx * 0.25, (0.17, 0.27, 0.6), np.stack([S, np.cross(T, S), T], 1)), k=0.05)  # nostrils
    f.add(Cone(c + U * 0.45 + T * 0.1, c + U * 0.62 + T * 0.55, 0.34, tr), k=0.12)  # the finger at the tip
    # ---- mouth, open under the trunk
    f.add(Loft([(*L.p((0, 0.2, -1.5)), 1.15, 0.6, 0.7), (*L.p((0, -0.9, -2.1)), 0.95, 0.42, 0.6), (*L.p((0, -1.75, -2.75)), 0.62, 0.35, 0.45), (*L.p((0, -2.15, -3.15)), 0.35, 0.3, 0.32)], L.R[:, 2], n=14), k=0.35)
    f.sub(L.ell((0, -1.2, -1.75), (0.62, 0.95, 0.42), rot_matrix(32, 0, 0)), k=0.12)
    f.add(L.ell((0, -1.25, -2.05), (0.4, 0.8, 0.26), rot_matrix(32, 0, 0)), k=0.08)  # tongue
    for sx in (-1, 1):
        # lips and tusks
        f.add(cord([L.p(q) for q in ((sx * 1.05, -0.4, -1.75), (sx * 0.92, -1.1, -2.15), (sx * 0.62, -1.75, -2.6), (sx * 0.2, -2.1, -2.95))], [0.2, 0.24, 0.24, 0.22]), k=0.12)
        f.add(cord([L.p(q) for q in ((sx * 0.95, -1.1, -1.05), (sx * 1.2, -1.85, -1.6), (sx * 1.5, -2.8, -1.85), (sx * 1.65, -3.75, -1.45), (sx * 1.6, -4.35, -0.75))], [max(tr, q) for q in (0.44, 0.44, 0.4, 0.35, 0)]), k=0.08)
        # small eye under a wrinkled lid
        e = np.array([sx * 1.28, -1.15, 0.22])
        a = _n(np.array([sx * 0.85, -0.75, 0.1]))
        f.sub(L.ell(e + a * 0.35, (0.55, 0.55, 0.42)), k=0.18)
        f.add(L.sphere(e + a * 0.02, 0.4), k=0.0)
        w = np.cross(UP, a) * sx
        v = np.cross(a, w) * sx
        q = lambda x, y, d: L.p(e + a * d + w * x * sx + v * y)  # noqa: B023,E731
        f.sub(L.sphere(e + a * 0.47, 0.13), k=0.03)
        for y0, bow, rr, d in ((0.12, 0.26, 0.17, 0.3), (-0.2, -0.16, 0.14, 0.28)):
            f.add(cord([q(x, y0 + bow * (1 - (x / 0.55) ** 2), d - 0.35 * x * x) for x in (-0.55, -0.28, 0, 0.28, 0.55)], [rr * 0.8, rr, rr, rr, rr * 0.8]), k=0.05)
        for j in range(2):  # bags under it
            f.sub(cord([q(x, -0.62 - 0.27 * j + 0.3 * x * x, 0.3) for x in (-0.5, -0.2, 0.15, 0.5)], [0.06, 0.13, 0.13, 0.06]), k=0.08)
        f.add(cord([L.p(p) for p in ((sx * 1.55, -0.45, 0.95), (sx * 1.2, -1.15, 1.05), (sx * 0.62, -1.62, 0.7))], [0.26, 0.36, 0.28]), k=0.25)  # brow
        # fan ear, cupped, with a rolled rim, ribs and a scalloped edge
        b, ax = np.array([sx * 1.35, 0.55, 0.55]), _n(np.array([sx * 1.0, 0.62, -0.12]))
        nr = _n(np.array([sx * 0.45, -1.0, 0.0]))
        nr = _n(nr - ax * (nr @ ax))
        wd = np.cross(ax, nr)
        wd = wd * np.sign(wd[2])
        th = config.fdm_pick(0.4, 0.62)
        E = lambda t, h, d=0.0: L.p(b + ax * t + wd * h + nr * (d + 0.32 * (h / 1.7) ** 2 + 0.1 * t))  # noqa: B023,E731
        edge = [(0.1, 1.05), (0.9, 1.65), (1.9, 1.7), (2.75, 1.15), (2.9, 0.3), (2.55, -0.55), (1.95, -1.35), (1.3, -2.05), (0.75, -1.75), (0.3, -1.0)]
        for h0 in np.linspace(-0.95, 1.05, 7):  # overlapping ribs of membrane, from root to rim
            i = int(round((1.05 - h0) / 2.0 * 8)) + 1
            t1, h1 = edge[min(i, 9)]
            f.add(cord([E(0.0, h0 * 0.55), E(t1 * 0.5, h0 * 0.3 + h1 * 0.5), E(t1, h1)], [th + 0.08, th, th]), k=0.28)
        poly = np.array([(-0.2, 0.7)] + edge + [(-0.2, -0.7)])
        O, A, W, N = L.p(b), L.R @ ax, L.R @ wd, L.R @ nr

        def sheet(X, Y, Z, O=O, A=A, W=W, N=N):
            d = [X - O[0], Y - O[1], Z - O[2]]
            t, h, z = (sum(d[i] * a[i] for i in range(3)) for a in (A, W, N))
            z = z - (0.32 * (h / 1.7) ** 2 + 0.1 * t)
            ang, rad = np.arctan2(h, t - 0.9), np.hypot(h, t - 0.9)
            pa = np.arctan2(poly[:, 1], poly[:, 0] - 0.9)
            o = np.argsort(pa)
            Rr = np.interp(ang, pa[o], np.hypot(poly[:, 1], poly[:, 0] - 0.9)[o], period=2 * math.pi)
            return smax((rad - Rr) * 0.8, np.abs(z) - th * 0.85, 0.12)
        f.add(Func(sheet, O - 3.4, O + 3.4), k=0.12)
        rim = [E(t, h, 0.1) for t, h in edge]
        f.add(cord(rim, [th * 0.95] * len(rim)), k=0.1)


def _nightmare(f, V, tip, dirn):
    """The bad dream: smoke twisting up from the pillow, a horned face wailing in it, its crown drawn into the trunk."""
    tr = config.fdm_pick(0.31, 0.51)
    c = V(6.3, -7.7, 6.9)
    L = Local(c, rot_matrix(0, 0, 22) @ rot_matrix(-6, 8, 0), 1.22)
    # tail of smoke
    a, b = V(PILLOW[0] + 0.1, PILLOW[1] - 0.1, 2.0), L.p((0, 0.3, -1.6))
    ts = np.linspace(0, 1, 9)
    for j in range(3):
        ph = 2 * math.pi * j / 3
        pts = [a + (b - a) * t + 0.62 * (0.45 + 0.75 * math.sin(math.pi * min(1, t * 0.9 + 0.1))) * np.array([math.cos(ph + 4.6 * t), math.sin(ph + 4.6 * t), 0]) for t in ts]
        f.add(_rod(pts, [0.42 + 0.2 * t for t in ts]), k=0.16)
    for sg in (-1, 1):  # curls thrown off it, over the pillow
        d = np.array([math.cos(math.radians(PILLOW[2])), math.sin(math.radians(PILLOW[2])), 0]) * sg
        o = a + UP * 0.1
        f.add(_rod([o, o + d * 0.9 + UP * 0.25, o + d * 1.55 + UP * 0.75, o + d * 1.4 + UP * 1.4, o + d * 0.9 + UP * 1.3, o + d * 0.95 + UP * 0.95], [0.45, 0.42, 0.39, 0.36, 0.33, 0.31]), k=0.15)
    # face
    f.add(L.ell((0, 0.2, 0.2), (1.35, 1.2, 1.55)), k=0.3)
    f.add(L.ell((0, -0.25, -1.1), (0.95, 0.9, 0.95)), k=0.35)
    for sx in (-1, 1):
        f.add(L.cone((sx * 1.05, -0.45, 0.55), (sx * 0.3, -0.92, 0.98), 0.3, 0.3), k=0.3)  # brows, lifted in the middle
        f.add(L.cone((sx * 1.0, -0.45, -0.3), (sx * 0.62, -0.8, -0.42), 0.36, 0.3), k=0.3)  # cheekbones
        f.sub(L.ell((sx * 1.15, -0.55, -1.05), (0.35, 0.5, 0.5)), k=0.3)  # sunken cheeks
    f.add(L.cone((0, -0.85, 0.55), (0, -1.05, -0.15), 0.17, 0.23), k=0.2)  # nose
    f.sub(L.ell((0, -1.0, -1.12), (0.55, 0.8, 0.72)), k=0.08)  # mouth, wailing
    for sx in (-1, 1):
        f.sub(L.ell((sx * 0.56, -1.05, 0.2), (0.37, 0.6, 0.4), rot_matrix(0, sx * 32, 0)), k=0.07)  # empty eyes
        f.add(L.cone((sx * 0.36, -0.72, -0.5), (sx * 0.33, -0.78, -0.92), 0.21, 0.15), k=0.03)  # fangs
        f.add(_rod([L.p(q) for q in ((sx * 0.75, 0.0, 1.3), (sx * 1.15, -0.25, 1.95), (sx * 1.25, -0.55, 2.7), (sx * 1.05, -0.8, 3.2))], [0.42, 0.37, 0.3, tr]), k=0.1)
        # an arm clutching back toward the pillow
        h = L.p((sx * 1.7, -0.6, -2.5))
        f.add(_rod([L.p((sx * 0.7, 0.3, -1.3)), L.p((sx * 1.9, 0.1, -1.2)), h], [0.42, 0.38, 0.36]), k=0.2)
        for y in (-0.5, 0, 0.5):
            f.add(_rod([h, h + L.R @ np.array([sx * 0.15 + y * 0.4 * sx, y - 0.2, -0.45]), h + L.R @ np.array([y * 0.5 * sx, y * 1.2 - 0.25, -0.95])], [tr, tr, tr]), k=0.05)
    # the crown, drawn out thin and twisted, and into the trunk
    e = tip + dirn * 0.05
    s0 = L.p((0, 0.35, 0.8))
    mid = np.array([*(s0[:2] * 0.62 + e[:2] * 0.38), max(e[2], s0[2]) + 0.6])
    axis = curve([(*s0, 1.05), (*(s0 * 0.55 + mid * 0.45 + UP * 0.35), 0.78), (*mid, 0.5), (*(e + dirn * 1.0 + (mid - e) * np.array([0.3, 0.3, 0])), 0.38), (*e, 0.34), (*(e - dirn * 0.6), 0.3)], 26)
    f.add(_rod(axis[:, :3], np.maximum(axis[:, 3] * 0.8, 0.3)), k=0.2)
    T = np.gradient(axis[:, :3], axis=0)
    for j in range(4):
        pts = []
        for i, (q, t) in enumerate(zip(axis, T)):
            u = _n(np.cross(t, (0.3, 1.0, 0.1)))
            v = np.cross(_n(t), u)
            ph = 2 * math.pi * j / 4 + 0.17 * i
            pts.append(q[:3] + (u * math.cos(ph) + v * math.sin(ph)) * q[3] * 0.85)
        f.add(_rod(pts[::3], [0.42 - 0.2 * i / 8 for i in range(len(pts[::3]))]), k=0.07)


def _props(f, V):
    n1 = Noise3(1.1, 21)
    # ---- pillow: puffed, piped, with a tassel at each corner
    M = rot_matrix(0, 0, PILLOW[2])
    L = Local(V(PILLOW[0], PILLOW[1], 1.75), M)

    def fn(X, Y, Z):
        d = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        a, b = np.abs(u) / 2.45, np.abs(v) / 1.6
        th = 0.95 * np.sqrt(np.clip(1 - a ** 3.2, 0, 1) * np.clip(1 - b ** 3.2, 0, 1)) + config.fdm_pick(0.05, 0.3) - 0.3 * np.exp(-(u * u + v * v) / 0.9) * (w > 0)
        crease = 0.09 * np.sin(9 * np.arctan2(v, u)) * np.exp(-((np.hypot(a, b) - 0.75) / 0.25) ** 2)
        return np.maximum((np.abs(w) - th + crease) * 0.6, np.maximum(np.abs(u) - 2.45, np.abs(v) - 1.6)) + 0.03 * n1(X, Y, Z)
    f.add(Func(fn, L.c - 3.2, L.c + 3.2), k=0.12)
    cs = [(-2.4, -1.55), (2.4, -1.55), (2.4, 1.55), (-2.4, 1.55)]
    seam = []
    for (x0, y0), (x1, y1) in zip(cs, cs[1:] + cs[:1]):
        for t in (0.0, 0.25, 0.5, 0.75):
            k = 1 - 0.09 * math.sin(math.pi * t)
            seam.append(L.p(((x0 + (x1 - x0) * t) * k, (y0 + (y1 - y0) * t) * k, 0)))
    f.add(cord(seam + seam[:1], [0.28] * (len(seam) + 1)), k=0.06)
    for x, y in cs:
        d = _n(np.array([x, y * 1.2, 0]))
        o = np.array([x, y, 0]) + d * 0.2
        f.add(L.sphere(o, 0.34), k=0.06)
        for j in (-1, 0, 1):
            e = _n(d + np.array([-d[1], d[0], 0]) * 0.42 * j)
            f.add(L.cone(o, o + e * 0.85 + np.array([0, 0, -0.5]), config.fdm_pick(0.31, 0.5), config.fdm_pick(0.34, 0.52)), k=0.04)
    # ---- candle stand
    c = V(-7.0, -5.8, MAT)
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.5
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(_rod([c + UP * 0.95, c + d * 0.75 + UP * 0.95, c + d * 1.25 + UP * 0.45, c + d * 1.6 + UP * 0.2], [0.34, 0.32, 0.3, 0.36]), k=0.08)
    prof = [(0.4, 0.55), (0.9, 0.95), (1.25, 1.62), (2.15, 1.75)] if not config.FDM else [(0.2, 0.7), (0.7, 1.2), (0.95, 1.7), (2.15, 1.78)]
    z, r = np.array(prof).T
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum((np.hypot(X - c[0], Y - c[1]) - np.interp(Z - c[2], z, r)) * 0.7, c[2] + 0.3 - Z), np.minimum(Z - c[2] - 2.15, np.maximum(Z - c[2] - 1.9, np.hypot(X - c[0], Y - c[1]) - 1.35))),
               c - 2.2, c + np.array([2.2, 2.2, 2.4])), k=0.06)
    f.add(Cone(c + UP * 1.5, c + UP * 4.1, 0.66, 0.8), k=0.05)  # a Japanese candle, wider at the top
    f.sub(Ellipsoid(c + UP * 4.95, (0.5, 0.5, 0.3)), k=0.08)
    for a, l in ((0.3, 1.6), (1.5, 0.9), (2.7, 2.0), (3.9, 1.1), (5.2, 1.5)):  # wax
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Cone(c + d * 0.66 + UP * 4.4, c + d * 0.62 + UP * (4.4 - l), 0.2, 0.27), k=0.08)
    f.add(_rod([c + UP * 4.5, c + UP * 4.95, c + UP * 5.25 + np.array([0.2, 0, 0])], [0.3, 0.3, 0.3]), k=0.05)
    # ---- folding fan, open on the mat
    p, yaw = V(-9.2, 2.6, 0), math.radians(38)

    def fan(X, Y, Z):
        x, y = X - p[0], Y - p[1]
        r, th = np.hypot(x, y), np.arctan2(y, x) - yaw
        n = 8
        s = th / 1.15 * n / 2
        pleat = 0.5 + 0.5 * np.cos(2 * math.pi * s)
        leaf = np.maximum(np.maximum(np.abs(th) - 1.15, 0) * r + np.maximum(r - 5.0, 1.9 - r), -9)
        rib = np.maximum(np.maximum((np.abs(np.mod(s, 1.0) - 0.5) - 0.24) * r * 2.3 / n, (np.abs(th) - 1.15) * r), np.maximum(r - 2.2, -r))
        g = np.maximum(leaf, Z - p[2] - MAT - 0.26 - 0.2 * pleat)
        q = np.maximum(rib, Z - p[2] - MAT - 0.28)
        return np.maximum(np.minimum(g, q), p[2] - Z) * 0.75
    f.add(Func(fan, p + np.array([-1, -5.5, 0]), p + np.array([5.6, 5.6, 1.2])), k=0.03)
    f.add(Cone(p, p + UP * (MAT + 0.3), 0.42, 0.42), k=0.05)


def build(seed=8181):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.085, 0.09))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R, -R, H - 0.6), (R, R, H + 20.5), h)

    # ---- body
    barrel = Loft([(*V(0, 8.9, 9.7), 1.3, 1.1, 1.5), (*V(0, 7.4, 10.1), 2.3, 1.8, 2.4), (*V(0, 4.8, 9.8), 2.35, 1.6, 2.5), (*V(0, 1.8, 9.5), 2.75, 1.75, 3.2),
                   (*V(0, -1.2, 9.8), 2.85, 2.35, 3.4), (*V(0, -3.2, 10.2), 2.2, 2.2, 2.7)], UP, n=34)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -0.8, 10.6), 2.4, 2.3, 2.9), (*V(0.15, -2.9, 11.6), 2.05, 1.9, 2.3), (*V(0.4, -4.5, 12.6), 1.75, 1.5, 1.9)], UP, n=20)
    f.add(neck, k=0.9)
    zq = MAT + 0.45
    J = lambda sx, *a: [V(sx * x, y, z) for x, y, z in a]  # noqa: E731
    fore = {1: J(1, (1.9, -2.6, 9.0), (2.75, -1.4, 6.3), (2.8, -3.9, 3.4), (2.7, -4.7, zq)), -1: J(-1, (1.9, -1.9, 8.8), (2.75, 0.2, 6.2), (2.75, -0.9, 3.0), (2.8, -1.7, MAT - 0.1))}
    hind = {1: J(1, (1.7, 7.0, 9.6), (2.75, 3.9, 6.5), (2.6, 7.0, 4.0), (2.7, 5.9, MAT - 0.1)), -1: J(-1, (1.7, 7.4, 9.6), (2.75, 5.4, 6.0), (2.6, 9.0, 4.2), (2.6, 8.4, MAT - 0.1))}
    for sx in (-1, 1):
        sh, el, wr, pa = fore[sx]
        f.add(muscle(barrel.surf(0.78, 25, sx, -0.6), sh + np.array([sx * 0.3, 0, -0.4]), 0.9, 1.6, 0.62), k=0.5)
        f.add(muscle(sh + np.array([0, -0.5, 0.4]), el, 1.15, 1.45, 0.75), k=0.45)
        f.add(muscle(barrel.surf(0.66, 82, sx, -0.4), el + np.array([0, 0.5, 0.2]), 0.85, 1.15, 0.6), k=0.45)
        f.add(Cone(el, wr, 1.08, 0.82), k=0.35)
        f.add(muscle(el, el + (wr - el) * 0.75, 1.15, 1.25, 0.55), k=0.3)
        _paw(f, wr, pa, sx * 5 + 4, 0.74)
        hp, st, ho, pa = hind[sx]
        f.add(muscle(hp + np.array([0, 0.5, 0.9]), st + np.array([0, 0.3, 0.1]), 1.45, 2.1, 0.62), k=0.6)
        f.add(muscle(hp + np.array([0, 1.2, 0]), st + (ho - st) * 0.45 + np.array([0, 0.5, 0.3]), 1.0, 1.2, 0.6), k=0.5)
        f.add(Sphere(st, 1.0), k=0.4)
        f.add(muscle(barrel.surf(0.42, 112, sx, -0.7), st + np.array([-sx * 0.5, 0.1, 0.3]), 0.6, 1.0, 0.6), k=0.7)
        f.add(Cone(st, ho, 1.05, 0.68), k=0.35)
        f.add(muscle(st, st + (ho - st) * 0.65, 1.0, 1.15, 0.6), k=0.35)
        f.add(Ellipsoid(ho, (0.7, 0.85, 0.85)), k=0.2)
        w = pa + np.array([0, 0.4, 1.5])
        f.add(Cone(ho, w, 0.72, 0.74), k=0.2)
        _paw(f, w, pa, sx * 5, 0.72)

    X, Y, Zg = f.grid()  # short coat
    band = np.abs(f.d) < 0.3
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    al, ac = 0.8 * Q[1] - 0.6 * Q[2], 0.6 * Q[1] + 0.8 * Q[2]
    f.d[band] += (config.fdm_pick(0.07, 0.04) * Noise3(0.4, seed)(Q[0], 0.2 * al, ac)).astype(np.float32)

    # ---- tiger stripes: tapered grooves over the back and round the legs
    g = config.fdm_pick(0.21, 0.22)

    def groove(pts, w):
        n = len(pts)
        f.sub(cord(pts, [w * (0.25 + 0.75 * math.sin(math.pi * (0.12 + 0.76 * i / (n - 1)))) for i in range(n)]), k=0.1)
    for sx in (-1, 1):
        for i, t in enumerate(np.linspace(0.2, 0.62, 7)):
            for a0, a1, dt in ((8, 62, 0.0), (48, 112, 0.028)):
                a0, a1 = a0 + rng.uniform(-3, 6), a1 + rng.uniform(-8, 8)
                pts = []
                for a in np.linspace(a0, a1, 8):
                    c = barrel.at(t + dt + 0.014 * math.sin(a * 0.07 + i))[0]
                    pts.append(_skin(f, c, np.array([sx * math.sin(math.radians(a)), 0, math.cos(math.radians(a))])))
                hc = hind[sx][0] * 0.62 + hind[sx][1] * 0.38
                pts = [q for q in pts if math.hypot(q[1] - hc[1], q[2] - hc[2]) > 2.05]
                if len(pts) > 3 and max(np.linalg.norm(np.diff(pts, axis=0), axis=1)) < 1.3:
                    groove(pts, g)
        for (a, b, ts) in ((fore[sx][0], fore[sx][1], (0.45, 0.8)), (fore[sx][1], fore[sx][2], (0.15, 0.4, 0.65, 0.9)),
                           (hind[sx][0], hind[sx][1], (0.68, 0.9)), (hind[sx][1], hind[sx][2], (0.3, 0.55, 0.8))):
            for i, t in enumerate(ts):
                for q0, q1 in ((-75, 20), (45, 130)):
                    pts = []
                    for q in np.linspace(q0, q1, 7):
                        qr = math.radians(q)
                        pts.append(_skin(f, a + (b - a) * (t + 0.05 * math.sin(qr * 2)), np.array([sx * math.cos(qr), math.sin(qr), 0.15]), 3.0))
                    if max(np.linalg.norm(np.diff(pts, axis=0), axis=1)) < 1.1:
                        groove(pts, g)
    # ---- spiral curls on shoulder and haunch, as the carvers cut them
    for sx in (-1, 1):
        for c, r0, sp in ((barrel.at(0.74)[0] + np.array([0, -0.1, -0.7]), 1.45, 1), (hind[sx][0] * 0.62 + hind[sx][1] * 0.38, 1.5, -1)):
            pts = []
            for q in np.linspace(0, 3.3 * math.pi, 34):
                r = r0 * (1 - q / (3.3 * math.pi)) ** 0.8 + 0.12
                o = np.array([0.0, c[1] + sp * r * math.cos(q), c[2] + r * math.sin(q)])
                pts.append(_skin(f, o + np.array([sx * 1.2, 0, 0]), np.array([sx * 1.0, 0, 0])) - np.array([sx * 0.02, 0, 0]))
            f.add(cord(pts, [config.fdm_pick(0.22, 0.26)] * len(pts)), k=0.06)

    # ---- mane, flame tufts, tail
    def tuft(o, nrm, flow, L, w, lift=0.45, k=0.09, t=0.3, bend=None):
        nrm = _n(nrm)
        for _ in range(3):
            o = o - nrm * float(np.clip(f.sample([o])[0], -0.2, 0.8))
        flow = _n(flow - nrm * (flow @ nrm))
        d = _n(flow + nrm * lift + rng.uniform(-0.08, 0.08, 3))
        b = _n(flow - nrm * 0.1 + rng.uniform(-0.1, 0.1, 3)) if bend is None else _n(bend)
        f.add(lock(o - nrm * 0.2, d, L * rng.uniform(0.88, 1.12), w, np.cross(d, nrm), b, t=t, n=9, wob=rng.uniform(0.07, 0.13) * rng.choice((-1, 1))), k=k)
    for i, t in enumerate(np.linspace(0.06, 0.93, 7)):
        for sx in (-1, 1):
            for j in range(6):
                ang = 10 + (j + 0.5 * (i % 2)) * 160 / 6
                o = neck.surf(t, ang, sx)
                nr, T = _n(neck.surf(t, ang, sx, 0.5) - o), neck.at(t)[1]
                tuft(o, nr, -T - UP * (0.2 + 0.6 * math.sin(math.radians(ang))), 2.1 + 0.6 * (ang > 120), 0.6, 0.5)
    for i, t in enumerate(np.linspace(0.14, 0.72, 11)):  # crest down the back
        o = barrel.surf(t, 0, 1)
        tuft(o, UP, np.array([0.12 * (-1) ** i, 1.0, 0]), 1.7, 0.45, 0.8)
    for sx in (-1, 1):  # flames, swept back and curling up
        for j, (o, L) in enumerate(((fore[sx][1], 2.3), (fore[sx][2], 1.6), (hind[sx][2], 2.0))):
            for m in range(4):
                p = o + np.array([sx * (0.75 - 0.5 * m), 0.75, 0.75 - 0.45 * m])
                tuft(p, np.array([sx * (0.5 - 0.3 * m), 1.0, 0.0]), np.array([sx * 0.15, 0.4, -0.5]), L * (1 - 0.12 * m), 0.55, 0.9, bend=(sx * 0.15, 1.0, 0.75 - 0.35 * m))
        for m in range(4):  # belly fringe
            o = barrel.surf(0.36 + 0.09 * m, 165, sx)
            tuft(o, np.array([sx * 0.3, 0, -1.0]), np.array([0, 1.0, -0.3]), 1.6, 0.5, 0.5)
    tl = Loft([(*V(*p), r, r, r) for p, r in (((0, 8.3, 10.6), 1.0), ((0.1, 9.6, 11.4), 0.8), ((0.3, 10.2, 13.0), 0.68), ((0.1, 9.6, 14.6), 0.55), ((-0.3, 8.7, 15.7), 0.55), ((-0.5, 8.4, 16.9), 0.5))], None, n=22)
    f.add(tl, k=0.4)
    for i in range(5):
        c, T, U, S, r = tl.at(0.2 + 0.08 * i)
        groove([c + (U * math.cos(q) + S * math.sin(q)) * r[0] for q in np.linspace(0, 2 * math.pi, 9)], 0.08)
    for i in range(20):
        t = 0.58 + 0.42 * i / 19
        c, T, U, S, r = tl.at(t)
        a = 2.4 * i
        e = U * math.cos(a) + S * math.sin(a)
        d = _n(T * 0.8 + e * (0.95 - 0.5 * (i / 19)))
        f.add(lock(c + e * 0.25, d, (2.1 + 0.9 * i / 19), 0.6, np.cross(d, e), _n(T + UP * 0.6 - e * 0.15), t=0.32, n=9, wob=0.13 * (1 if i % 2 else -1)), k=0.09)

    # ---- head
    HL = Local(V(0.55, -4.9, 13.1), rot_matrix(0, 0, 20) @ rot_matrix(-4, 0, 0), 1.0)
    _head(f, HL)
    for sx in (-1, 1):  # beard along the jaw, curls between the ears
        for j in range(4):
            o = HL.p((sx * (1.35 - 0.15 * j), 0.5 - 0.5 * j, -1.3 - 0.3 * j))
            tuft(o, HL.R @ np.array([sx * 0.8, 0, -0.6]), HL.R @ np.array([sx * 0.1, 0.8, -0.7]), 1.7, 0.45, 0.5)
    for i, y in enumerate((-0.5, 0.2, 0.9, 1.5)):
        for x in ((-0.45, 0.45) if i % 2 == 0 else (-0.85, 0.0, 0.85)):
            tuft(HL.p((x, y, 1.75 - 0.12 * y)), HL.R @ np.array([x * 0.4, -0.2, 1.0]), HL.R @ np.array([x * 0.3, 1.0, 0]), 1.9, 0.5, 0.85)

    # ---- the nightmare, the room
    tp = HL.p((1.0, -5.65, -0.75))
    _nightmare(f, V, tp, _n(HL.R @ np.array([0.1, -0.15, 1.0])))
    top = _floor(R_top)
    f.add(Func(lambda X, Y, Z: (Z - H - top(X, Y)) * 0.7, (-R, -R, H - 0.6), (R, R, H + 1.0)), k=0.0)
    n1 = Noise2(1.5, seed + 3)

    def quilt(X, Y, Z):
        e, z = _quilt(X, Y, n1)
        return smax(e, (Z - H - z) * 0.75, 0.55)
    f.add(Func(quilt, V(-1, -R, -0.4), V(R, 4, 2.0)), k=0.05)
    _props(f, V)

    if config.FDM:
        f.d -= 0.03
    Xg, Yg, Zg = f.grid()
    rr = np.hypot(Xg, Yg)
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 3.0, rr - (R_top - 0.12), rr - (R - 0.15)))).astype(np.float32)
    air, _ = label(np.pad(f.d >= 0, 1, constant_values=True))  # fill sealed air pockets between locks
    f.d[(air[1:-1, 1:-1, 1:-1] != air[0, 0, 0]) & (f.d >= 0)] = -0.5 * f.h
    HEAD_TOP = float(HL.p((0, -0.2, 2.0))[2] - H)
    m = no_specks(f.to_manifold()).simplify(config.vox(0.004))
    parts = m.decompose()
    if len(parts) > 1:
        print("baku: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (mane and tail excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baku.py",
#  "items": [
#   {"id": "detail:baku", "name": "Baku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/baku.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["urban"],
#     "features": ["curled mane", "fan ears", "flame tufts", "nightmare spirit", "ox tail", "tatami", "tiger stripes", "trunk", "tusks"],
#     "gear": ["candle stand", "folding fan", "pillow", "quilt"],
#     "origin": ["chinese", "japanese"],
#     "pose": ["one paw on the quilt, drawing a nightmare out of a pillow with its trunk"],
#     "race": ["baku"],
#     "role": ["guardian"],
#     "weapons": ["claws", "tusks"]}}
#  ]}
# ///
