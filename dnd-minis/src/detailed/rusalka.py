"""Rusalka, Medium, 25 mm base: the drowned water spirit of Slavic folklore, risen to the knees from a forest pool,
beckoning with one hand while the other draws a comb through hair that runs down into the water and spreads on it.

Detail pass:
- Figure: sculpted whole in a leaning S-curve, with her own face: hollow eyes under heavy lids, thin nose, parted lips.
- Shift: a wet linen rubakha, gathered at an embroidered neckband and tied with a knotted sash; pulled folds over the
  hips open into a skirt floating on the pool. The long, wide sleeves of the rusalka hang from both forearms.
- Hair: a combed cap with a centre parting, then separate wet locks over the back and shoulders that fan out over
  the water; one thick lock is drawn forward through a comb.
- Wreath: water lilies, buds and leaves (the wreath of Rusalka week).
- Base: a pool with ripples round her inside a mossy, stony bank; notched lily pads with veins and turned-up rims, layered
  lilies, cattails with blades, a frog, and the hand and floating hat of the last man who followed her in.
In FDM the locks are fewer and thicker, the fingers are fuller, and the comb, petals and cattails are heavier.

Folklore spirit (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import FAR, Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Prim, Sphere, frame, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.undead import RoundCone

META = {"name": "Rusalka", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 166, 160)}
TAGS = {"category": "monster", "race": "rusalka", "creature_type": "undead", "role": "lure",
        "weapons": ["drowning grasp"], "gear": ["shift", "flower wreath", "comb"], "armor": "none",
        "features": ["long hair", "pale", "wet", "rising from water"], "pose": "rising from a pool, beckoning, combing her hair"}
HEAD_TOP = None
W = 0.75  # water level above the base top


def _pc(*kv):
    return PchipInterpolator(*zip(*kv))


class Lock(Prim):
    """Smooth tapering tube. Each segment is evaluated only near itself, so a long lock of hair that crosses the
    whole figure stays cheap; farther than `near` from the tube the distance is FAR."""
    near = 1.3

    def __init__(self, pts, rs, n=6):
        Q = _curve(pts, n)
        r = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs)
        self.segs = [RoundCone(Q[i], Q[i + 1], r[i], r[i + 1]) for i in range(len(Q) - 1)]
        lo, hi = zip(*[c.bbox() for c in self.segs])
        self.lo, self.hi = np.min(lo, 0), np.max(hi, 0)

    def bbox(self):
        return self.lo, self.hi

    def __call__(self, X, Y, Z):
        ax = [X[:, 0, 0], Y[0, :, 0], Z[0, 0, :]]
        d = np.full([len(q) for q in ax], FAR, np.float32)
        for c in self.segs:
            lo, hi = c.bbox()
            i = [slice(*np.searchsorted(q, (a - self.near, b + self.near))) for q, a, b in zip(ax, lo, hi)]
            if all(w.stop > w.start for w in i):
                d[tuple(i)] = np.minimum(d[tuple(i)], c(X[i[0]], Y[:, i[1]], Z[:, :, i[2]]))
        return d


def _limb(pts, rs, n=6):
    return Lock(pts, rs, n)


# ------------------------------------------------------------------ body and shift
_RX = _pc((0, 5.6), (0.9, 5.0), (1.6, 4.1), (3.0, 3.45), (5.5, 2.95), (8.0, 2.8), (10.4, 1.95), (12.4, 2.15), (14.2, 2.4), (15.3, 2.2), (16.1, 1.3), (16.9, 0.86), (18.5, 0.85))
_RY = _pc((0, 5.2), (0.9, 4.6), (1.6, 3.7), (3.0, 3.1), (5.5, 2.55), (8.0, 2.25), (10.4, 1.5), (12.4, 1.65), (14.2, 1.7), (15.3, 1.4), (16.1, 1.05), (16.9, 0.86), (18.5, 0.85))
_CX = _pc((0, 0.5), (4, 0.6), (8.0, 0.75), (10.4, 0.35), (13.5, -0.1), (16, 0.0), (18.5, -0.1))
_CY = _pc((0, 2.4), (4, 2.3), (8.0, 2.2), (10.4, 1.9), (13.5, 1.6), (16, 1.15), (18.5, 0.45))


def _rad(a, z):
    return 1 / np.sqrt((np.sin(a) / _RX(z)) ** 2 + (np.cos(a) / _RY(z)) ** 2)


def _folds(a, z):
    """Relief of the wet cloth at azimuth a (0 = front, positive toward its left) and height z."""
    g = np.clip((9.4 - z) / 8.0, 0, 1)
    aw = a + 0.14 * np.sin(2 * a + 1.0) + 0.09 * np.sin(5 * a + 0.4) + 0.05 * np.sin(0.7 * z + 3 * a)
    main = 1.0 - np.sqrt(np.sin(5.5 * aw + 0.7 + 0.06 * z) ** 2 + config.fdm_pick(0.04, 0.12))
    fine = 0.5 + 0.5 * np.cos(19 * aw + 1.5 * np.sin(0.5 * z))
    out = config.fdm_pick(1.0, 0.8) * (0.12 * (g > 0) + 1.05 * g ** 0.9) * (main - 0.35) + config.fdm_pick(0.10, 0.03) * fine * g
    # bodice: cloth pulled diagonally to the sash, small gathers under the neckband
    b = np.clip((z - 10.2) / 1.2, 0, 1) * np.clip((15.6 - z) / 1.5, 0, 1)
    out = out + 0.14 * b * np.sin(7 * a + 1.1 * z) * np.clip((14.6 - z) / 2.5, 0.25, 1)
    k = np.exp(-((z - 15.6) / 0.75) ** 2)
    return out + config.fdm_pick(0.10, 0.05) * k * np.cos(18 * a)


def surf(a, z, lift=0.0, folds=1.0):
    r = float(_rad(a, z)) + folds * float(_folds(np.float64(a), np.float64(z))) + lift
    return np.array([float(_CX(z)) + r * math.sin(a), float(_CY(z)) - r * math.cos(a), z])


def _shift():
    def fn(X, Y, Z):
        zz = np.clip(Z, 0, 18.5)
        cx, cy = _CX(zz), _CY(zz)
        a = np.arctan2(X - cx, -(Y - cy))
        r = np.sqrt((X - cx) ** 2 + (Y - cy) ** 2)
        d = (r - _rad(a, zz) - _folds(a, zz)) * 0.75
        return smax(d, Z - 18.2, 0.2)
    return Func(fn, (-6.4, -4.6, -0.6), (7.6, 9.0, 18.4))


def _sleeve(pts, drop, seed):
    """Wide wet sleeve hanging from the line pts (shoulder side first) by drop[i] below it; open at the wrist end."""
    P = np.asarray(pts, float)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P[:, :2], axis=0), axis=1))]
    ss = np.linspace(0, 1, 700)
    Q = PchipInterpolator(L / L[-1], P)(ss)
    D = PchipInterpolator(L / L[-1], drop)(ss)
    tree = cKDTree(Q[:, :2])
    T = np.gradient(Q[:, :2], axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    fd = config.FDM

    def fn(X, Y, Z):
        XX, YY = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        _, i = tree.query(np.stack([XX.ravel(), YY.ravel()], 1))
        q, t = Q[i], T[i]
        dx, dy = XX.ravel() - q[:, 0], YY.ravel() - q[:, 1]
        sh = XX.shape
        side = (-dx * t[:, 1] + dy * t[:, 0]).reshape(sh)
        end = np.abs(dx * t[:, 0] + dy * t[:, 1]).reshape(sh)
        s, top, dr = ss[i].reshape(sh), q[:, 2].reshape(sh), D[i].reshape(sh)
        v = np.clip((top - Z) / dr, 0, 1.2)
        wave = 0.42 * np.clip(v, 0, 1) * np.sin(9 * s + 1.6 * v + seed)
        half = 0.62 + 0.42 * np.sin(np.pi * np.clip(v, 0, 1) ** 0.8) * (0.35 + 0.65 * s)
        half = half + (0.05 if fd else 0.13) * np.cos(26 * s + 3 * v + seed) * np.clip(3 * v, 0, 1)
        low = top - dr - 0.22 * np.sin(17 * s + seed)
        hz = np.abs(side - wave) - half
        d = np.sqrt(np.maximum(hz + 0.5, 0) ** 2 + end ** 2) + np.minimum(hz + 0.5, 0) - 0.5
        return smax(smax(d * 0.75, Z - top, 0.5), low - Z, 0.5)
    lo, hi = P.min(0) - 1.9, P.max(0) + 1.9
    return Func(fn, (lo[0], lo[1], P[:, 2].min() - max(drop) - 0.4), (hi[0], hi[1], hi[2]))


# ------------------------------------------------------------------ head
def _hair_cap(L):
    def loc(X, Y, Z):
        X, Y, Z = X - L.c[0], Y - L.c[1], Z - L.c[2]
        return [L.R[0, i] * X + L.R[1, i] * Y + L.R[2, i] * Z for i in range(3)]

    def fn(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        px, py, pz = x / 1.92, (y - 0.42) / 2.1, (z - 0.42) / 1.95
        n = np.sqrt(px * px + py * py + pz * pz) + 1e-6
        d = (n - 1) * 1.95
        th = np.arctan2(py + 0.15 * np.abs(px), pz + 0.75)  # strands leave the parting and run down and back
        d = d - config.fdm_pick(0.10, 0.08) * np.sin(config.fdm_pick(24, 15) * th + 1.2 * np.abs(px)) * np.clip(np.abs(px) * 4, 0, 1)
        part = config.fdm_pick(0.17, 0.2) * np.exp(-(x / 0.16) ** 2) * np.clip((z - 0.4) * 2, 0, 1)
        d = d + part
        # the face: hair opens from the parting in two swags down to the cheeks
        open_ = 1.62 - 0.82 * np.abs(x) ** 1.25
        face = smax(z - open_, (y + 0.62 + 0.25 * np.clip(-z, 0, 2)), 0.25)
        return smax(d * 0.8, -face * 0.7, 0.2)
    e = 2.6
    return Func(fn, L.c - e, L.c + e)


def _head_ops(L):
    pick = config.fdm_pick
    ops = [("add", L.ell((0, 0.3, 0.45), (1.5, 1.8, 1.6)), 0.0),
           ("add", L.ell((0, -0.45, -0.55), (1.2, 1.2, 1.5)), 0.4),
           ("add", L.sphere((0, -1.12, -1.78), 0.42), 0.5)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.78, -1.1, -0.45), (0.4, 0.38, 0.3)), 0.3),  # cheekbone
                ("sub", L.ell((s * 0.88, -1.28, -1.15), (0.3, 0.3, 0.42)), 0.4),  # sunken cheek
                ("sub", L.ell((s * 0.56, -1.72, 0.05), (0.44, 0.42, 0.33)), 0.14)]
    ops += [("add", L.cone((0, -1.5, 0.25), (0, -1.86, -0.52), 0.17, 0.23), 0.14),
            ("add", L.ell((0, -1.7, -0.62), (0.34, 0.24, 0.15)), 0.1)]
    for s in (-1, 1):
        ops += [("add", L.sphere((s * 0.56, -1.22, 0.03), 0.34), 0.0),
                ("add", L.ell((s * 0.57, -1.4, 0.3), (0.42, 0.24, 0.15), rot_matrix(0, s * 8, 0)), 0.06),  # upper lid
                ("add", L.ell((s * 0.57, -1.32, -0.27), (0.36, 0.2, 0.14)), 0.1),
                ("sub", L.sphere((s * 0.54, -1.66, 0.02), pick(0.15, 0.17)), 0.02),  # pupil
                ("add", L.ell((s * 0.6, -1.5, 0.6), (0.46, 0.2, 0.16), rot_matrix(0, -s * 12, 0)), 0.12)]  # brow, raised at the inner end
    ops += [("add", L.ell((0, -1.5, -1.03), (0.42, 0.2, 0.12)), 0.08),
            ("add", L.ell((0, -1.46, -1.36), (0.36, 0.22, 0.14)), 0.08),
            ("sub", L.ell((0, -1.72, -1.19), (0.34, 0.3, pick(0.075, 0.09))), 0.04)]
    return ops


# ------------------------------------------------------------------ hands
def _hand(wr, d, palm, curls, spread=0.12, s=1.0, thumb=1):
    """Slender hand: from the wrist along d, palm facing palm; curls = total bend (degrees) of each finger, index first.
    thumb: +1 if the thumb lies on the side cross(palm, d)."""
    d = _n(d)
    pn = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    sd = np.cross(pn, d) * thumb
    r = config.fdm_pick(0.33, 0.56) * s
    M = np.stack([sd, pn, d], 1)
    c = wr + d * 0.95 * s
    ops = [("add", Cone(wr - d * 0.6, wr + d * 0.3, 0.5 * s, 0.47 * s), 0.2),
           ("add", Ellipsoid(c, (0.92 * s, config.fdm_pick(0.46, 0.62) * s, 1.05 * s), M), 0.2)]
    ln = (0.85, 0.95, 0.88, 0.7)
    for i in range(4):
        o = (0.68 - 0.46 * i) * s
        p = c + sd * o + d * (0.72 - 0.06 * abs(i - 1)) * s
        f = _n(d + sd * spread * (1.5 - i))
        pts = [p]
        for k in range(3):
            b = math.radians(curls[i]) * (0.2, 0.55, 1.0)[k]
            pts.append(pts[-1] + (f * math.cos(b) + pn * math.sin(b)) * ln[i] * (1.0, 0.72, 0.55)[k] * s)
        ops.append(("add", _limb(pts, [r * 1.05, r, r * 0.95, r * 0.88], 3), 0.05))
    p = wr + d * 0.55 * s + sd * 0.55 * s
    ops.append(("add", _limb([p, p + (sd * 0.55 + d * 0.5 + pn * 0.25) * s, p + (sd * 0.72 + d * 1.25 + pn * 0.45) * s], [r * 1.25, r * 1.1, r * 0.92], 3), 0.1))
    return ops


# ------------------------------------------------------------------ flowers
def _lily(c, n, s=1.0, open_=1.0, seed=0):
    """Water lily: two whorls of pointed, cupped petals round a domed centre."""
    u, v, w = frame(n)
    c = np.asarray(c, float)
    t = config.fdm_pick(0.36, 0.56)
    ops = [("add", Sphere(c + w * 0.25 * s, 0.42 * s), 0.05)]
    rows = ((7, 1.35, 0.32, 0.0), (5, 0.95, 0.95, 0.4)) if not config.FDM else ((6, 1.35, 0.38, 0.0), (4, 0.85, 1.1, 0.4))
    for m, ln, rise, ph in rows:
        for i in range(m):
            a = 2 * math.pi * (i + ph) / m + seed
            o = u * math.cos(a) + v * math.sin(a)
            dr = _n(o * open_ + w * rise)
            sd = np.cross(w, o)
            q = c + o * 0.3 * s + dr * ln * 0.5 * s
            ops.append(("add", Ellipsoid(q, (max(0.52 * s, t), t, ln * 0.62 * s), np.stack([sd, np.cross(dr, sd), dr], 1)), 0.03))
    return ops


def _leaf(c, d, n, ln=1.7, w=0.62):
    """Pointed leaf with a midrib groove."""
    d = _n(d)
    n = _n(np.asarray(n, float) - d * float(np.dot(n, d)))
    M = np.stack([np.cross(n, d), n, d], 1)
    c = np.asarray(c, float) + d * ln * 0.5
    t = config.fdm_pick(0.33, 0.5)
    return [("add", Ellipsoid(c, (w, t, ln * 0.62), M), 0.04),
            ("sub", Cone(c + n * (t + 0.06) - d * ln * 0.45, c + n * (t + 0.02) + d * ln * 0.45, 0.1), 0.04)]


# ------------------------------------------------------------------ pool
PADS = [(-7.6, -2.6, 1.9, 0.3), (-7.0, 2.6, 1.5, 2.2), (1.7, -7.7, 2.1, 1.0), (8.1, -2.2, 1.6, 3.6)]
DROWNED = np.array([-3.4, -7.0])


def _pool(seed):
    n1, n2, n3 = Noise2(2.2, seed), Noise2(0.8, seed + 1), Noise2(5.0, seed + 2)

    def fn(X, Y, Z):
        a = np.arctan2(X, -Y)
        R = np.sqrt(X * X + Y * Y)
        r1 = np.sqrt(((X - 0.5) / 1.06) ** 2 + (Y - 2.4) ** 2)
        r2 = np.sqrt((X - DROWNED[0]) ** 2 + (Y - DROWNED[1]) ** 2)
        wob = 0.35 * n3(X, Y)
        h = W + 0.17 * np.cos(2 * np.pi * (r1 + wob - 5.6) / 1.5) * np.exp(-np.maximum(r1 - 5.0, 0) / 3.2)
        h = h + 0.13 * np.cos(2 * np.pi * (r2 - 0.9) / 1.05) * np.exp(-r2 / 1.5) + 0.03 * n1(X, Y)
        back = 0.5 - 0.5 * np.cos(a)  # 0 at the front, 1 at the back
        edge = 10.75 - 1.5 * back ** 1.5 + 0.35 * np.sin(3 * a + 1) + 0.25 * np.sin(7 * a)
        bank = W - 0.35 + 1.25 * np.clip((R - edge + 0.6) / 1.2, 0, 1) ** 0.8 * (0.55 + 0.6 * back) + 0.12 * n2(X, Y) + 0.1 * n1(X, Y)
        h = -smin(-h, -bank, 0.15)
        fade = np.clip((11.5 - R) / 1.2, 0, 1)
        h = (h + 0.2) * fade * fade * (3 - 2 * fade) - 0.2
        return (Z - h) * 0.6
    return Func(fn, (-11.6, -11.6, -0.7), (11.6, 11.6, 2.4))


def _pad(x, y, r, a0):
    """Lily pad: a notched disc with a turned-up rim and radiating veins."""
    t = config.fdm_pick(0.3, 0.45)

    def fn(X, Y, Z):
        dx, dy = X - x, Y - y
        q = np.sqrt(dx * dx + dy * dy)
        a = np.arctan2(dy, dx) - a0
        a = np.arctan2(np.sin(a), np.cos(a))
        R = r * (1 + 0.04 * np.sin(5 * a + a0) + 0.02 * np.sin(9 * a))
        u = np.clip(q / r, 0, 1.2)
        zc = W + 0.08 + 0.24 * np.clip((u - 0.6) / 0.4, 0, 1) ** 2 + 0.05 * np.sin(3 * a + a0)
        vein = config.fdm_pick(0.09, 0.1) * np.clip(1 - np.abs(np.sin(4.5 * a)) * u * 5.0, 0, 1) * (u > 0.12)
        d = smax((Z - zc - t * 0.5 - vein) * 0.7, q - R, 0.2)  # solid down into the water, so no thin plate is left
        notch = q * np.sin(np.clip(np.abs(a), 0, np.pi / 2) - 0.27)
        return smax(d, -notch - 0.02, 0.08)
    e = r * 1.1 + 0.2
    return Func(fn, (x - e, y - e, W - 0.5), (x + e, y + e, W + 1.3))


def _stone(c, e, rz, seed):
    nz = Noise3(1.1, seed)
    b = Ellipsoid(c, e, rot_matrix(8, -6, rz))
    lo, hi = b.bbox()
    return Func(lambda X, Y, Z: b(X, Y, Z) + 0.16 * nz(X, Y, Z), lo - 0.2, hi + 0.2)


def _cattails(rng):
    pick, rf = config.fdm_pick, config.r_feature
    ops = []
    st = pick(0.33, 0.55)
    for x, y, z, lx, ly in ((-7.4, 6.6, 11.6, -0.7, 0.3), (-8.3, 5.2, 9.0, -0.9, -0.2), (-6.0, 7.9, 8.2, 0.3, 0.6)):
        a, b = np.array([x, y, 0.3]), np.array([x + lx, y + ly, z])
        m = (a + b) / 2 + (0.15 * lx, 0.15, 0)
        ops.append(("add", _limb([a, m, b], [st * 1.15, st, st]), 0.05))
        d = _n(b - m)
        ops.append(("add", Cone(b - d * 2.6, b - d * 0.4, pick(0.66, 0.85)), 0.05))
        ops.append(("add", Cone(b, b + d * 1.0, st, rf(0.33)), 0.08))
    # strap leaves: flat blades arching outward
    for x, y, z, ox, oy in ((-7.9, 6.2, 7.4, -1.6, 0.9), (-6.7, 7.4, 6.6, 0.6, 1.5), (-8.7, 4.5, 6.0, -1.5, -1.4), (-7.2, 5.6, 5.2, 0.9, -0.9), (-5.3, 8.4, 4.8, 1.5, 0.6)):
        s = np.linspace(0, 1, 9)
        P = np.stack([x + ox * s ** 2, y + oy * s ** 2, 0.3 + z * (s - 0.18 * s ** 4)], 1)
        w = _n(np.cross((ox, oy, 0), (0, 0, 1.0)))
        r = pick(0.34, 0.55)
        for o in (-0.32, 0, 0.32):
            tp = 1 - s ** 3 * 0.7
            ops.append(("add", _limb(P + np.outer(tp * o * pick(1, 1.1), w), [r] * 9, 2), 0.12))
    return ops


def _frog(c, rz, s=1.0):
    L = Local(c, rot_matrix(0, 0, rz), s)
    ops = [("add", L.ell((0, 0.25, 0.5), (0.72, 0.95, 0.5), rot_matrix(-24, 0, 0)), 0.0),
           ("add", L.ell((0, -0.62, 0.86), (0.58, 0.55, 0.36)), 0.2)]
    r = config.fdm_pick(0.32, 0.5)
    for k in (-1, 1):
        ops += [("add", L.sphere((k * 0.36, -0.55, 1.15), 0.27), 0.05),
                ("add", L.ell((k * 0.78, 0.55, 0.42), (0.36, 0.72, 0.4), rot_matrix(0, 0, k * 18)), 0.08),
                ("add", L.cone((k * 0.95, 0.35, 0.22), (k * 1.15, -0.25, 0.12), r * 0.95), 0.08),
                ("add", L.cone((k * 0.5, -0.45, 0.55), (k * 0.68, -0.8, 0.12), r), 0.08)]
    ops.append(("sub", L.cone((-0.5, -1.16, 0.8), (0.5, -1.16, 0.8), 0.07), 0.03))
    return ops


def _drowned():
    """A man's hand clutching at the air, his sleeve cuff at the water, and his hat afloat."""
    p = np.array([DROWNED[0], DROWNED[1], W - 0.6])
    d = _n((0.18, 0.30, 1.0))
    wr = p + d * 1.9
    ops = [("add", Cone(p, p + d * 1.2, 0.95, 0.88), 0.1), ("add", Torus(p + d * 1.25, d, 0.68, 0.32), 0.05)]
    ops += _hand(wr, d, (0.35, 1.0, 0.1), (70, 55, 62, 85), spread=0.32, s=1.0, thumb=-1)
    # felt hat, tipped on the water
    c = np.array([6.3, -6.2, W + 0.2])
    R = rot_matrix(10, -12, 20)
    t = config.fdm_pick(0.45, 0.62)
    ops += [("add", Ellipsoid(c - (0, 0, 0.12), (2.15, 1.95, t), R), 0.0), ("add", Ellipsoid(c + R @ np.array([0, 0, 0.55]), (1.25, 1.1, 1.25), R), 0.12),
            ("sub", Ellipsoid(c + R @ np.array([0, 0, 1.95]), (0.36, 0.95, 0.42), R), 0.2),
            ("add", Torus(c + R @ np.array([0, 0, 0.5]), R @ np.array([0, 0, 1.0]), 1.13, 0.2), 0.04)]
    return ops


# ------------------------------------------------------------------ hair
def _back_lock(b, head, rng, reach, lift, out0=0.0, zend=W + 0.05):
    """Path of a lock at back angle b (0 = straight behind, positive toward its left): cap, back, skirt, water."""
    r0 = head.p(((1.6 + out0 * 0.3) * math.sin(b), 0.45 + (1.75 + out0 * 0.3) * math.cos(b), 0.75))
    r1 = head.p(((1.75 + out0) * math.sin(b), 0.5 + (1.75 + out0) * math.cos(b), -0.9))
    pts = [r0, r1]
    ph, am = rng.uniform(0, 6.28), rng.uniform(0.05, 0.1)
    for z in (16.2, 14.4, 12.0, 9.6, 7.2, 4.8, 2.8, 1.6):
        a = math.pi - b * (0.78 + 0.22 * (1 - z / 17)) + am * math.sin(0.75 * z + ph)
        q = surf(a, z, lift, 0.35)
        if z > 14:
            c = np.array([float(_CX(z)), float(_CY(z)), z])
            v = q - c
            n = np.linalg.norm(v)
            q = c + v / n * max(n, 1.75 + lift + (16.2 - z) * 0.12)
        pts.append(q)
    out = _n((math.sin(b), math.cos(b), 0))
    sd = np.array([-out[1], out[0], 0])
    e = pts[-1]
    wv = rng.uniform(-0.5, 0.5)
    for k in (0.35, 0.7, 1.0):
        q = e + out * reach * k + sd * wv * math.sin(4.0 * k + ph)
        q[2] = zend + 0.12 * (1 - k)
        pts.append(q)
    return pts


def build(seed=1861):
    global HEAD_TOP
    _, H, R_top = base_dims(META["diam"])
    pick, fdm = config.fdm_pick, config.FDM
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 24.5), config.vox(0.08))
    A = np.array
    f.add(_shift())
    # ---- chest under the cloth, shoulders, arms
    for s in (-1, 1):
        f.add(Ellipsoid((float(_CX(13.4)) + s * 1.0, 0.45, 13.2), (0.95, 0.85, 1.05)), k=0.7)
    sh = {-1: A([-2.3, 1.35, 14.9]), 1: A([2.25, 1.35, 14.9])}
    el = {-1: A([-4.7, -0.3, 11.9]), 1: A([5.0, 0.9, 11.6])}
    wr = {-1: A([-4.5, -4.3, 13.5]), 1: A([4.0, -1.9, 14.0])}
    for s in (-1, 1):
        f.add(Displace(_limb([sh[s], (sh[s] + el[s]) / 2 + (s * 0.1, 0.1, 0), el[s]], [1.18, 1.04, 0.98]),
                       lambda X, Y, Z: 0.09 * np.sin(4.2 * Z + 1.7 * X * s + 1.2 * np.sin(1.8 * Y)), 0.09), k=0.55)
        f.add(_limb([el[s], (el[s] + wr[s]) / 2, wr[s]], [0.9, 0.78, 0.6]), k=0.3)
        m = el[s] + (wr[s] - el[s]) * 0.82
        f.add(_sleeve([sh[s] * 0.35 + el[s] * 0.65, el[s], el[s] * 0.5 + m * 0.5, m], (1.4, 2.6, 4.6, 6.4) if s < 0 else (1.4, 3.2, 5.2, 7.2), 1.0 + s), k=0.35)
        ax = _n((wr[s] - el[s]) * (1, 1, 0))  # the open mouth of the sleeve below the wrist
        dp = 6.4 if s < 0 else 7.2
        f.sub(Ellipsoid(m + ax * 0.75 - (0, 0, dp * 0.52), (pick(0.85, 0.6), pick(0.36, 0.24), dp * 0.32), np.stack([ax, np.cross((0, 0, 1.0), ax), (0, 0, 1.0)], 1)), k=0.12)
        # embroidered cuff round the arm end of the sleeve
        f.add(Torus(m, _n(wr[s] - el[s]), 0.72, pick(0.32, 0.45)), k=0.12)
    # ---- neckband, sash
    f.add(_limb([surf(a, 15.95 - 0.15 * math.cos(a), 0.08, 0) for a in np.linspace(0, 2 * math.pi, 41)], [pick(0.32, 0.45)] * 41, 2), k=0.06)
    zs = lambda a: 10.1 - 0.35 * math.sin(a) - 0.25 * math.cos(a)
    for o in (-0.36, 0.36):
        f.add(_limb([surf(a, zs(a) + o + 0.12 * math.sin(6 * a + o), 0.12, 0) for a in np.linspace(0, 2 * math.pi, 49)], [pick(0.38, 0.48)] * 49, 2), k=0.05)
    kn = surf(0.75, zs(0.75), 0.45, 0)
    f.add(Ellipsoid(kn, (0.62, 0.55, 0.62)), k=0.08)
    for a1, z1, r in ((0.55, 4.4, 0.42), (0.98, 5.6, 0.42)):
        P = [kn] + [surf(0.75 + (a1 - 0.75) * t, zs(0.75) + (z1 - zs(0.75)) * t, 0.32 + 0.1 * math.sin(9 * t), 0.8) for t in (0.2, 0.4, 0.6, 0.8, 1.0)]
        f.add(_limb(P, [pick(r, 0.5)] * 5 + [pick(0.46, 0.6)]), k=0.04)
    # ---- head
    head = Local((-0.15, 0.15, 19.2), rot_matrix(0, 0, -14) @ rot_matrix(3, 8, 0), 1.0)
    f.add(Cone(surf(0, 15.8, -0.9, 0) + (0, 0.2, 0), head.p((0, 0.5, -0.8)), 0.86, 0.84), k=0.35)
    hf = Field(head.c - 3.2, head.c + 3.2, f.h)
    hf.apply_ops(_head_ops(head))
    f.apply(Func(lambda X, Y, Z: hf.sample(np.stack([q.ravel() for q in np.broadcast_arrays(X, Y, Z)], 1)).reshape(np.broadcast_shapes(X.shape, Y.shape, Z.shape)), head.c - 2.9, head.c + 2.9), k=0.15)
    f.add(_hair_cap(head), k=0.03)
    for s in (-1, 1):  # hair over the ears
        f.add(head.ell((s * 1.42, 0.1, -0.6), (0.52, 1.0, 1.35)), k=0.2)
    # ---- hair down the back: broad locks under finer ones
    under = np.linspace(-1.05, 1.05, 6)
    for b in under:
        P = _back_lock(b, head, rng, 1.8, 0.3)
        f.add(_limb(P, [0.62, 0.72] + [0.8] * 5 + [0.75, 0.7, 0.6, 0.5, 0.45, 0.4], 4), k=0.35)
    n = pick(17, 10)
    for i, b in enumerate(np.linspace(-1.25, 1.25, n)):
        P = _back_lock(b + rng.uniform(-0.05, 0.05), head, rng, rng.uniform(1.6, 3.3), 0.85 + 0.25 * (i % 2), 0.62 + 0.14 * (i % 2))
        r = pick(rng.uniform(0.36, 0.5), 0.6)
        f.add(_limb(P, [r] * 11 + [pick(0.36, 0.55), pick(0.31, 0.52)], 5), k=0.06)
    # ---- the lock drawn forward over its left shoulder and through the comb, and two over the right
    cb = A([2.9, -2.6, 14.6])
    fr = [[head.p((1.25, -0.1, 1.35)), head.p((1.72, -0.25, 0.3)), head.p((1.95, -0.3, -1.4)), A([2.0, -1.0, 16.0]), cb, A([2.7, -2.5, 12.2]), A([2.5, -1.9, 9.6]), A([2.9, -1.9, 6.6]), A([2.6, -2.4, 3.6]), A([2.9, -3.6, 1.5]), A([3.7, -5.2, W + 0.1])]]
    for j, o in enumerate((-0.55, -0.15, 0.25, 0.62) if not fdm else (-0.45, 0.35)):
        P = [p + A([o * min(1, 0.3 + 0.11 * i), -0.18 * math.cos(3 * o), 0]) + 0.13 * A([math.sin(1.3 * i + 2 * j), math.cos(1.7 * i + j), 0]) * (i > 2) for i, p in enumerate(fr[0])]
        P.append(P[-1] + A([0.9 + 0.5 * o, -0.5 + 0.8 * o, -0.12]))
        P[-2] = P[-2] + A([o * 0.7, 0.1 * j, 0])
        f.add(_limb(P, [pick(0.42, 0.62)] * 8 + [pick(0.38, 0.55), pick(0.33, 0.52), pick(0.31, 0.5)], 5), k=0.08)
    for j in range(pick(3, 2)):
        o = 0.42 * j
        P = [head.p((-1.25, -0.1 + 0.2 * j, 1.35)), head.p((-1.72, -0.15 + 0.2 * j, 0.3)), head.p((-1.95, -0.25 + 0.3 * j, -1.4)), A([-1.9 + 0.2 * o, -0.35 + o * 0.4, 16.2])]
        P += [surf(-0.95 + 0.42 * o + 0.08 * math.sin(1.1 * z + 2 * j), z, 0.42, 0.6) for z in (14.4, 12.6, 10.8, 9.0 + 0.9 * j, 7.0 + 1.6 * j)]
        f.add(_limb(P, [pick(0.4, 0.58)] * 6 + [pick(0.36, 0.55), pick(0.31, 0.5)], 5), k=0.08)
    # ---- wreath
    ring = lambda a, lift=0.0: head.p(((1.66 + lift) * math.sin(a), 0.5 - (1.72 + lift) * math.cos(a), 1.5 + 0.22 * math.cos(a)))
    f.add(_limb([ring(a) for a in np.linspace(0, 2 * math.pi, 33)], [pick(0.36, 0.5)] * 33, 2), k=0.05)
    zup = head.R @ A([0, 0, 1.0])
    outd = lambda a: head.R @ A([math.sin(a), -math.cos(a), 0])
    for i in range(pick(16, 10)):
        a = 2 * math.pi * (i + 0.5) / pick(16, 10)
        t = head.R @ A([math.cos(a), math.sin(a), 0]) * (1 if i % 2 else -1)
        f.apply_ops(_leaf(ring(a, 0.1), t + zup * (0.6 if i % 3 else 0.1) + outd(a) * 0.3, outd(a), 1.2, pick(0.46, 0.58)))
    for a, s in ((-0.85, 0.7), (0.28, 0.82), (1.6, 0.75), (-2.1, 0.72), (math.pi - 0.3, 0.82)):
        f.apply_ops(_lily(ring(a, 0.22), outd(a) + zup * 0.9, s, 1.0, a))
    # ---- hands
    f.apply_ops(_hand(wr[-1], (0.12, -1.0, 0.42), (0.15, 0.35, 1.0), (118, 62, 48, 40), spread=0.13, thumb=-1))
    dh = _n(wr[1] - el[1])
    f.apply_ops(_hand(wr[1], (-0.35, -0.72, 0.6), (-1.0, 0.1, -0.45), (75, 82, 88, 92), spread=0.03, thumb=1))
    # ---- comb: a bar with teeth, laid through the lock
    M = rot_matrix(-8, 6, 12)
    t = pick(0.36, 0.55)
    c = A([2.75, -3.25, 13.05])
    f.add(Box(c - M @ A([0, 0, 0.35]), (1.3, t, 0.95), 0.12, M), k=0.03)
    f.add(Ellipsoid(c + M @ A([0, 0, 0.45]), (1.3, t * 1.15, 0.55), M), k=0.06)  # arched back
    nt = pick(6, 3)
    for i in range(nt):  # gaps between the teeth
        x = ((i + 0.5) / nt - 0.5) * 2.3
        f.sub(Cone(c + M @ A([x, -t - 0.04, 0.05]), c + M @ A([x, -t - 0.04, -1.5]), pick(0.12, 0.17)), k=0.02)
    # ---- the pool
    pool = Field((-R_top, -R_top, -0.7), (R_top, R_top, 14.5), f.h)
    pool.add(_pool(seed + 5))
    for x, y, r, a0 in PADS:
        pool.add(_pad(x, y, r, a0), k=0.02)
    pool.apply_ops(_lily((-7.5, -2.3, W + 0.44), (0.1, -0.1, 1), 1.15, 1.0, 0.3))
    pool.apply_ops(_lily((8.1, -2.1, W + 0.42), (-0.1, 0, 1), 1.0, 0.8, 0.9))
    pool.apply_ops(_frog(A([1.7, -7.5, W + 0.2]), 30, 1.35))
    for c, e, rz in (((7.5, 4.7, 0.9), (1.9, 1.4, 1.2), 30), ((8.9, 2.2, 0.7), (1.1, 0.9, 0.8), 80), ((6.0, 7.2, 0.8), (1.3, 1.0, 0.85), -40), ((-9.2, 0.6, 0.7), (1.1, 0.9, 0.8), 0), ((-2.9, 9.4, 0.7), (1.2, 0.8, 0.7), 10)):
        pool.add(_stone(c, e, rz, seed + int(10 * c[0])), k=0.12)
    pool.apply_ops(_cattails(rng))
    pool.apply_ops(_drowned())
    sl = (slice(None), slice(None), slice(0, pool.d.shape[2]))
    f.d[sl] = smin(f.d[sl], pool.d, 0.12)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    m = f.to_manifold()
    HEAD_TOP = m.bounding_box()[5]
    m = bevel_base(META["diam"]) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda q: q.volume())
    return m.simplify(config.vox(0.004))


def measure_height(m):
    """Top of the wreath above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rusalka.py",
#  "items": [
#   {"id": "detail:rusalka", "name": "Rusalka", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/rusalka.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["forest", "water"],
#     "features": ["long hair", "pale", "rising from water", "wet"],
#     "gear": ["comb", "flower wreath", "shift"],
#     "origin": ["slavic"],
#     "pose": ["rising from a pool, beckoning, combing her hair"],
#     "race": ["rusalka"],
#     "role": ["lure"],
#     "weapons": ["drowning grasp"]}}
#  ]}
# ///
