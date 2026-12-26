"""Tengu, Medium, 25 mm base: the crow-headed mountain spirit (karasu-tengu) of Japanese folklore, in the dress of the
yamabushi, the ascetics of the mountains. It raises storms with a feather fan and humbles the proud.

Second detail pass, sculpted from scratch:
- Pose: striding up onto a crag, one tall clog on its top and one on the ledge behind, leaning into the wind. The ringed
  staff is planted at its right; the left hand sweeps the fan forward, and a gust curls off the rock below it.
- Head: a crow's, with a heavy arched beak wide open, tongue out, glaring eyes under feathered brows, a throat ruff and
  a crest blown back; the small black cap (tokin) sits on the forehead, tied under the chin.
- Wings: raised behind the shoulders, each with an arm, primaries, secondaries, tertials and two rows of coverts on both
  faces, every feather with its own shaft.
- Dress: crossed collars, the pompom stole (yuigesa), wide sleeves blown back, a knotted sash with flying ends, baggy
  breeches gathered under the knee, wrapped gaiters, one-toothed clogs gripped by clawed toes; a conch-shell trumpet at
  the right hip and a short sword at the left.
- Base: a split crag bound with a sacred rope and folded paper streamers, a wind-bent pine, curls of wind and maple leaves.
In FDM the feathers are fewer and thicker, and the barbs, the bindings and the small wrinkles are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb

META = {"name": "Tengu", "diam": 25.0, "size": "M", "height": 26.5, "color": (136, 140, 162)}
TAGS = {"category": "monster", "race": "tengu", "creature_type": "fey", "role": "trickster",
        "weapons": ["ringed staff", "feather fan", "short sword"], "gear": ["robes", "geta", "cap", "conch shell", "pompom stole"],
        "armor": "padded",
        "features": ["crow head", "beak", "feathered wings", "clawed bird feet", "wind", "pine tree", "sacred rope"],
        "pose": "striding onto a crag, wings raised, fan sweeping up a gust, staff planted"}
HEAD_TOP = None
A = np.array
PELVIS = A([-0.3, 1.3, 14.4])
CHEST = A([-0.1, -0.3, 19.2])
TORSO = Local(CHEST, rot_matrix(16, 0, 10))
HEAD = Local((0.1, -2.5, 24.4), rot_matrix(4, 0, -16), 1.12)
PILLAR = A([3.3, -3.2, 1.6])
TOP_L, TOP_R = 5.2, 2.0  # rock under the left and the right clog
STAFF = (A([-7.0, -3.9, 0.3]), A([-9.3, -2.4, 30.0]))
HAND_R = STAFF[0] + (STAFF[1] - STAFF[0]) * 0.6
HAND_L = A([5.5, -6.5, 16.0])
FAN = _n(A([0.55, -0.1, 0.83]))


# ------------------------------------------------------------------ shapes
class Sheet(Prim):
    """Cloth: the surface fn(u, v) -> (x, y, z), u and v in 0..1, given the half thickness `half`."""

    def __init__(self, fn, half, size=8.0):
        n = int(size / 0.07)
        u, v = np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, n), indexing="ij")
        self.P = np.stack(np.broadcast_arrays(*fn(u, v)), -1).reshape(-1, 3)
        self.half = half
        self.tree = cKDTree(self.P)

    def bbox(self):
        return self.P.min(0) - self.half, self.P.max(0) + self.half

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d, _ = self.tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=self.half + 1.2, workers=-1)
        return np.minimum(d, self.half + 1.2).reshape(X.shape) - self.half


def _feather(root, d, n, L, w, t, bend=0.0, ridge=0.13, barb=0.0):
    """Feather from root along d, blade normal n: half width w, half thickness t, bending toward n at the tip."""
    root, d = A(root, float), _n(d)
    n = _n(A(n, float) - d * float(np.dot(n, d)))
    s = np.cross(n, d)
    barb = 0.0 if config.FDM else barb

    def fn(X, Y, Z):
        q = (X - root[0], Y - root[1], Z - root[2])
        a, b, c = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (d, s, n))
        u = np.clip(a / L, 0, 1)
        c = c - bend * u * u
        W = w * (0.6 + 0.4 * np.sin(math.pi / 2 * np.clip(u / 0.45, 0, 1))) * np.sqrt(1 - 0.92 * np.clip((u - 0.68) / 0.32, 0, 1) ** 2)
        half = t + ridge * np.exp(-(b / 0.17) ** 2) + barb * np.sin(2 * math.pi * (a - 1.1 * np.abs(b)) / 0.75)
        g = smax(np.abs(b) - W, np.maximum(a - L, -a - 0.2), 0.2)
        return smax(g * 0.8, (np.abs(c) - half) * 0.85, 0.1)
    e = root + d * L
    m = w + t + 0.3
    lo, hi = np.minimum(root, e), np.maximum(root, e)
    return Func(fn, np.minimum(lo, lo + n * bend) - m, np.maximum(hi, hi + n * bend) + m)


def _rock(c, rad, seed, n=16):
    """Split block of stone: a convex polyhedron with a level top, bedding planes and a rough skin."""
    rng = np.random.default_rng(seed)
    c, rad = A(c, float), A(rad, float)
    N = rng.normal(size=(n, 3)) * A([1, 1, 0.45])
    N /= np.linalg.norm(N, axis=1)[:, None]
    off = np.linalg.norm(N * rad, axis=1) * rng.uniform(0.8, 0.98, n)
    noise, fine = Noise3(1.7, seed), Noise3(0.6, seed + 1)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        g = q[2] - rad[2]
        for v, o in zip(N, off):
            g = smax(g, v[0] * q[0] + v[1] * q[1] + v[2] * q[2] - o, 0.12)
        side = np.clip((rad[2] - 0.35 - q[2]) / 0.4, 0, 1)
        nz = noise(X, Y, Z)
        bed = np.exp(-((((q[2] + 0.18 * q[0] + 0.35 * nz) / 1.15) % 1 - 0.5) / 0.1) ** 2)
        return (g + side * (0.2 * bed + 0.13 * nz) + 0.05 * fine(X, Y, Z)) * 0.85
    return Func(fn, c - rad - 0.3, c + rad + 0.3)


def _folded(pts, rs, amp, n, twist=0.0, seed=0, m=8, soft=0.0):
    """Baggy cloth over a limb: a tube of radii rs with n lengthwise folds of depth amp (a list along it). soft > 0
    rounds the valleys."""
    Q = _curve(pts, 80)
    r = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs)
    am = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(amp)), amp)
    base = _limb(pts, rs, m)
    d0 = _n(Q[-1] - Q[0])
    u = _n(np.cross(d0, (0.3, 1.0, 0.1)))
    v = np.cross(d0, u)
    tree = cKDTree(Q)

    def fn(X, Y, Z):
        g = base(X, Y, Z)
        XX, YY, ZZ = np.broadcast_arrays(X, Y, Z)
        P = np.stack([XX.ravel(), YY.ravel(), ZZ.ravel()], 1)
        i = tree.query(P, workers=-1)[1]
        q = P - Q[i]
        t = (i / (len(Q) - 1.0))
        a = np.arctan2(q @ v, q @ u) + twist * t
        w = np.hypot(np.sin(0.5 * n * a + 0.6 * np.sin(2 * a + seed) + 0.8 * np.sin(3 * t + seed)), soft)
        return g + (am[i] * (0.75 - 1.5 * np.sqrt(w))).reshape(XX.shape)
    pad = max(r) + max(amp)
    return Func(fn, Q.min(0) - pad, Q.max(0) + pad)


# ------------------------------------------------------------------ body
def _torso(f):
    pick = config.fdm_pick
    T = TORSO
    f.add(Ellipsoid(PELVIS + A([0, 0, -0.1]), (2.35, 1.85, 1.6)), k=0.0)
    f.add(_limb([PELVIS, PELVIS * 0.5 + CHEST * 0.5 + A([0, 0.35, 0]), CHEST], [2.05, 1.95, 2.2]), k=0.5)
    f.add(T.ell((0, 0.1, 0.3), (2.85, 1.95, 2.7)), k=0.6)
    f.add(T.ell((0, 0.45, 2.1), (2.9, 1.25, 1.05)), k=0.6)  # shoulders
    f.add(_limb([T.p((0, 0.1, 2.2)), T.p((0, -0.5, 3.6)), HEAD.p((0, 0.5, -0.4))], [1.45, 1.25, 1.3]), k=0.5)
    for i in range(pick(6, 0)):  # wrinkles of the jacket pulled toward the sash
        a = -1.2 + 0.48 * i
        f.sub(_limb([T.p((2.9 * math.sin(a), -2.1 * math.cos(a), 0.2)), T.p((2.5 * math.sin(a * 0.9), -2.05 * math.cos(a), -1.3)), T.p((2.2 * math.sin(a * 0.75), -2.1 * math.cos(a), -2.6))], [0.08, 0.16, 0.1]), k=0.12)
    # crossed collar, left side over right
    for s in (1, -1):
        P = [T.p((s * 0.75, 1.35, 3.1)), T.p((s * 1.45, 0.1, 3.0)), T.p((s * 1.2, -1.5, 1.7)), T.p((s * 0.1, -2.05, 0.1)), T.p((-s * 1.25, -1.95, -1.9))]
        f.add(_limb(P, [0.4, 0.42, 0.44, 0.44, 0.4]), k=0.08)
        f.add(_limb([p + T.R @ A([s * 0.45, -0.12, 0.1]) for p in P[1:]], [pick(0.3, 0.42)] * 4), k=0.05)
    # stole over the shoulders with its pompoms
    for s in (-1, 1):
        P = [T.p((0, 2.0, -3.4)), T.p((s * 0.12, 2.15, -1.5)), T.p((s * 0.5, 1.95, 0.4)), T.p((s * 1.5, 1.7, 2.3)), T.p((s * 2.05, 0.4, 3.1)), T.p((s * 2.0, -1.4, 1.7)), T.p((s * 1.75, -1.95, 0.0)), T.p((s * 1.2, -2.15, -2.2))]
        f.add(_limb(P, [pick(0.36, 0.5)] * 8), k=0.05)
        for q in ((s * 1.98, -1.75, 1.15), (s * 1.62, -2.25, -0.75)):
            _pompom(f, T.p(q), pick(0.78, 0.85))
    _pompom(f, T.p((0, 2.3, -1.2)), pick(0.85, 0.95))
    for i in range(pick(3, 0)):  # creases down the back
        for s in (-1, 1):
            f.sub(_limb([T.p((s * (2.5 - 0.1 * i), 1.0, 0.6 - 0.9 * i)), T.p((s * 1.6, 1.85, -0.6 - 0.8 * i)), T.p((s * 0.8, 2.05, -2.2 - 0.4 * i))], [0.08, 0.18, 0.1]), k=0.14)
    # sash, knotted in front
    R = rot_matrix(6, 0, 4)
    for z in (-0.38, 0.38):
        c = PELVIS + A([0, -0.05, 1.55 + z])
        ring = [c + R @ A([2.3 * math.sin(a), -2.02 * math.cos(a), 0.07 * math.sin(4 * a + z)]) for a in np.linspace(0, 2 * math.pi, 41)]
        f.add(_limb(ring, [0.44] * 41, 2), k=0.06)


def _pompom(f, c, r):
    n = config.fdm_pick(26, 0)
    f.add(Sphere(c, r * (0.86 if n else 1.0)), k=0.03)
    for i in range(n):
        z = 1 - 2 * (i + 0.5) / n
        a = i * 2.39996
        q = math.sqrt(1 - z * z)
        f.add(Sphere(c + A([q * math.cos(a), q * math.sin(a), z]) * r * 0.82, 0.22), k=0.03)


def _sash_ends(f):
    """Knot at the left front, and two long ends streaming back in the wind."""
    pick = config.fdm_pick
    c = PELVIS + A([1.0, -2.15, 1.55])
    f.add(Ellipsoid(c, (0.62, 0.45, 0.62)), k=0.05)
    for s in (-1, 1):
        f.add(Ellipsoid(c + A([s * 0.85, 0.05, 0.12]), (0.75, 0.36, 0.48), rot_matrix(0, s * 20, 0)), k=0.04)
    for i, (x, dx, dz, w) in enumerate(((-1.2, -2.6, -3.6, 0.8), (0.7, 1.4, -4.6, 0.8))):
        p0 = PELVIS + A([x, 1.75, 1.5])

        def fn(u, v, p0=p0, dx=dx, dz=dz, w=w, i=i):
            b = (v - 0.5) * 2 * w * (0.7 + 0.5 * u)
            y = 0.2 + 4.6 * u ** 0.8 + 0.45 * np.sin(5.5 * u + 1.5 * i) * u
            return p0[0] + dx * u + b, p0[1] + y + 0.22 * np.cos(4 * b), p0[2] + dz * u ** 1.1 + 0.55 * np.sin(6.5 * u + i) + 0.35 * np.abs(b) * u
        f.add(Sheet(fn, pick(0.33, 0.54), 7.0), k=0.12)


def _leg(f, s, hip, kn, an, yaw, top):
    """Baggy breeches gathered under the knee, wrapped gaiter, clawed foot on a one-toothed clog."""
    pick = config.fdm_pick
    mid = hip * 0.5 + kn * 0.5
    d = _n(an - kn)
    g = kn + d * 1.7
    f.add(_folded([hip, mid + A([0, 0, -0.2]), kn + A([0, 0, -0.1]), g], [1.75, 2.05, 2.05, 1.15], [0.03, 0.26, 0.34, 0.2], 11, 0.8, s, 10), k=0.45)
    f.add(Torus(g + d * 0.05, d, pick(1.02, 1.0), pick(0.27, 0.36)), k=0.06)  # tie
    e = np.cross(d, (0, 1.0, 0))
    for q in (-1, 1):  # its bow
        f.add(_limb([g + A([0, -1.1, 0]), g + A([0, -1.35, 0]) + e * q * 0.55 - d * 0.2, g + A([0, -1.2, 0]) + e * q * 0.65 + d * 0.65], [0.28, pick(0.3, 0.42), pick(0.28, 0.42)], 4), k=0.05)
    f.add(_limb([g, kn * 0.35 + an * 0.65, an], [0.98, 1.0, 0.72]), k=0.1)
    L = float(np.linalg.norm(an - g))
    if not config.FDM:
        for q in np.arange(0.75, L - 0.2, 0.62):  # wrapped cloth
            f.sub(Torus(g + _n(an - g) * q, _n(an - g + A([0.35 * s, 0, 0]) * L * 0.4), 1.13 - 0.26 * (q / L) ** 2, 0.1), k=0.08)
    # clog
    r = math.radians(yaw)
    F = Local((an[0] + 0.75 * math.sin(r), an[1] - 0.75 * math.cos(r), top), rot_matrix(0, 0, yaw))
    f.add(F.box((0, -0.1, 1.72), (1.12, 2.15, pick(0.36, 0.5)), 0.2), k=0.0)
    f.add(F.box((0, 0.1, 0.6), (1.02, pick(0.42, 0.62), 1.15), 0.1), k=0.12)
    # foot: three toes over the front edge and a spur behind
    f.add(_limb([an, F.p((0, 0.35, 2.75)), F.p((0, -0.1, 2.45))], [0.72, 0.72, 0.62], 4), k=0.15)
    for a, ln in ((-0.62, 1.95), (0.0, 2.2), (0.62, 1.95)):
        P = [F.p((0, 0.0, 2.45)), F.p((a * 0.8, -ln * 0.55, 2.6)), F.p((a * 1.15, -ln, 2.3)), F.p((a * 1.2, -ln - 0.42, 1.75))]
        f.add(_limb(P, [0.5, pick(0.42, 0.5), pick(0.38, 0.5), pick(0.27, 0.46)], 5), k=0.05)
        f.add(Sphere(F.p((a * 0.9, -ln * 0.62, 2.62)), pick(0.45, 0.5)), k=0.05)
    f.add(_limb([F.p((0, 0.3, 2.5)), F.p((0, 1.35, 2.4)), F.p((0, 1.95, 1.95))], [0.5, 0.42, pick(0.3, 0.48)], 4), k=0.06)
    f.add(_limb([F.p((-0.95, 0.35, 2.05)), F.p((-0.5, -0.1, 2.85)), F.p((0, -1.0, 2.75))], [pick(0.26, 0.4)] * 3, 4), k=0.04)  # thong
    f.add(_limb([F.p((0.95, 0.35, 2.05)), F.p((0.5, -0.1, 2.85)), F.p((0, -1.0, 2.75))], [pick(0.26, 0.4)] * 3, 4), k=0.04)


def _fist(f, c, ax, out, rh, thumb=1):
    """Hand closed round a shaft of radius rh along ax; out points from the shaft to the back of the hand."""
    pick = config.fdm_pick
    ax = _n(ax)
    out = _n(A(out, float) - ax * float(np.dot(out, ax)))
    t = np.cross(ax, out)
    f.add(Ellipsoid(c + out * (rh + 0.42), (0.55, 0.85, 1.0), np.stack([out, t, ax], 1)), k=0.12)
    r = pick(0.3, 0.4)
    for i in range(pick(4, 3)):
        z = (i - pick(1.5, 1.0)) * pick(0.5, 0.66)
        P = [c + ax * z + (out * math.cos(b) + t * math.sin(b)) * (rh + q) for b, q in ((0.4, 0.5), (1.3, 0.42), (2.3, 0.28), (3.2, 0.24), (3.9, 0.2))]
        f.add(_limb(P, [r, r * 1.08, r, r * 0.95, pick(0.27, 0.4)], 4), k=0.03)
    P = [c + ax * 0.75 * thumb + (out * math.cos(b) + t * math.sin(b)) * (rh + q) for b, q in ((-0.4, 0.45), (-1.4, 0.38), (-2.4, 0.26))]
    f.add(_limb(P, [r * 1.2, r * 1.15, pick(0.27, 0.4)], 4), k=0.05)


def _arm(f, s, sh, el, hd, blow):
    """Arm in a wide sleeve whose bag hangs from the forearm and streams with the wind (blow)."""
    pick = config.fdm_pick
    d = _n(hd - el)
    wr = hd - d * 1.15
    cuff = hd - d * 1.75
    f.add(_folded([sh, sh * 0.5 + el * 0.5, el], [1.45, 1.4, 1.35], [0.05, 0.16, 0.2], 7, 1.0, s + 2), k=0.5)
    f.add(_folded([el, el * 0.5 + cuff * 0.5, cuff], [1.35, 1.35, 1.3], [0.2, 0.14, 0.06], 7, -0.8, s), k=0.3)
    f.add(_limb([el, wr, hd - d * 0.4], [0.7, pick(0.55, 0.62), 0.6]), k=0.1)
    # bag of the sleeve
    dn = A([0, 0, -1.0])

    def fn(u, v):
        p = [el[k] * (1 - u) + (cuff[k] + d[k] * 0.1) * u for k in range(3)]
        h = (2.6 + 1.9 * u ** 0.8 - 1.0 * np.clip(0.25 - u, 0, 1) * 4 * 0.6) * v
        w = 0.32 * v * np.sin(9 * u + 2.0 * v + s)
        side = np.cross(d, dn)
        return tuple(p[k] + dn[k] * h + blow[k] * v ** 1.5 + side[k] * w + d[k] * 0.35 * v for k in range(3))
    f.add(Sheet(fn, pick(0.62, 0.72), 7.0), k=0.3)
    f.add(_limb([A([float(q) for q in fn(A(1.0), A(v))]) for v in np.linspace(0.05, 1, 6)], [pick(0.7, 0.74)] * 6, 4), k=0.08)  # cuff band
    # opening
    f.sub(Cone(cuff + d * 0.75, cuff + d * 1.6, pick(0.72, 0.62), pick(0.95, 0.7)), k=0.12)
    f.add(_limb([el, wr, hd - d * 0.4], [0.7, pick(0.55, 0.62), 0.6]), k=0.05)
    if not config.FDM:  # beads round the wrist
        u = _n(np.cross(d, (0.2, 0.3, 1.0)))
        for a in np.linspace(0, 2 * math.pi, 10, endpoint=False):
            f.add(Sphere(wr + d * 0.1 + (u * math.cos(a) + np.cross(d, u) * math.sin(a)) * 0.6, 0.27), k=0.02)


# ------------------------------------------------------------------ head
def _head(f, rng):
    L, pick = HEAD, config.fdm_pick
    ops = [("add", L.ell((0, 0.25, 0.35), (1.55, 1.95, 1.55)), 0.3), ("add", L.ell((0, -0.95, 0.0), (1.2, 1.1, 1.05)), 0.35)]
    up = [L.p(q) for q in ((0, -1.3, 0.3), (0, -2.6, 0.55), (0, -3.9, 0.3), (0, -4.9, -0.3), (0, -5.35, -1.0))]
    lo = [L.p(q) for q in ((0, -1.0, -0.8), (0, -2.2, -1.5), (0, -3.3, -2.05), (0, -4.1, -2.35))]
    ops += [("add", _limb(up, [1.0, 0.86, 0.68, 0.48, pick(0.32, 0.54)]), 0.15), ("add", _limb(lo, [0.8, 0.66, 0.52, pick(0.36, 0.55)]), 0.12)]
    ops.append(("add", _limb([q + L.R @ A([0, 0, z]) for q, z in zip(up, (0.85, 0.8, 0.6, 0.35, 0.05))], [pick(0.26, 0.38)] * 4 + [pick(0.2, 0.36)]), 0.1))
    # gape, tongue
    ops.append(("sub", _limb([L.p(q) for q in ((0, -1.7, -0.5), (0, -2.9, -0.68), (0, -4.4, -1.35), (0, -5.6, -2.0))], [pick(0.3, 0.2), pick(0.42, 0.26), pick(0.5, 0.36), pick(0.6, 0.45)]), 0.06))
    ops.append(("add", _limb([L.p(q) for q in ((0, -1.6, -0.85), (0, -2.5, -1.05), (0, -3.4, -1.3), (0, -3.9, -1.2))], [0.4, pick(0.38, 0.52), pick(0.35, 0.54), pick(0.32, 0.54)]), 0.04))
    for s in (-1, 1):
        ops += [("add", _limb([L.p((s * 0.9, -1.0, -0.2)), L.p((s * 0.7, -2.5, -0.05)), L.p((s * 0.42, -3.9, -0.28)), L.p((s * 0.15, -4.9, -0.75))], [0.27, 0.26, 0.24, 0.2]), 0.08),
                ("sub", L.ell((s * 1.28, -0.85, 0.62), (0.45, 0.62, 0.52)), 0.12),
                ("add", L.sphere((s * 1.1, -0.82, 0.6), 0.56), 0.03),
                ("sub", L.sphere((s * 1.6, -1.18, 0.6), pick(0.2, 0.24)), 0.03),
                ("add", _limb([L.p((s * 0.5, -1.75, 0.8)), L.p((s * 1.05, -1.35, 1.1)), L.p((s * 1.6, -0.55, 1.35)), L.p((s * 1.75, 0.5, 1.7))], [pick(0.3, 0.42), pick(0.36, 0.5), pick(0.36, 0.52), pick(0.31, 0.52)]), 0.08),
                ("add", _limb([L.p((s * 0.85, -1.4, 0.15)), L.p((s * 1.4, -0.95, -0.02)), L.p((s * 1.6, -0.2, 0.2))], [pick(0.2, 0.34), pick(0.23, 0.36), pick(0.2, 0.34)]), 0.08)]
        if not config.FDM:
            ops.append(("sub", L.ell((s * 0.72, -2.35, 0.55), (0.24, 0.4, 0.14), rot_matrix(-8, 0, 0)), 0.05))
        for i in range(pick(4, 2)):  # bristles over the nostrils
            z = 0.95 - 0.3 * i
            ops.append(("add", _limb([L.p((s * (0.45 + 0.13 * i), -1.45, z)), L.p((s * (0.5 + 0.14 * i), -2.0, z + 0.03)), L.p((s * (0.44 + 0.12 * i), -2.5, z - 0.08))], [0.28, pick(0.29, 0.42), pick(0.26, 0.42)], 3), 0.04))
    f.apply_ops(ops)
    # crest and nape: pointed locks blown back
    for row, n in enumerate((pick(7, 4), pick(9, 5), pick(9, 5), pick(8, 5))):
        for i in range(n):
            b = (i / (n - 1) - 0.5) * (1.7, 2.7, 3.3, 3.2)[row] + rng.uniform(-0.05, 0.05)
            sb, cb = math.sin(b), math.cos(b)
            y0 = (-0.1, 0.7, 1.3, 1.6)[row]
            ln = rng.uniform(*((2.4, 3.1), (2.7, 3.4), (2.6, 3.2), (2.2, 2.8))[row])
            p0 = A([1.35 * sb, y0, 0.35 + (1.4, 1.3, 0.9, 0.0)[row] * cb])
            u = _n(A([0.6 * sb, 1.0, (0.75, 0.35, -0.1, -0.7)[row]]))
            P = [p0, p0 + u * ln * 0.5 + A([0.1 * sb, 0, 0.18]), p0 + u * ln + A([0, 0, 0.35 if row < 2 else -0.2])]
            f.add(_limb([L.p(q) for q in P], [0.42, pick(0.44, 0.58), pick(0.32, 0.54)], 5), k=0.05)
    # cheeks and throat ruff
    for row, (n, zz, rr, ln) in enumerate(((pick(13, 8), -0.9, 1.35, 1.9), (pick(15, 9), -1.9, 1.45, 2.1))):
        for i in range(n):
            a = -2.75 + 5.5 * i / (n - 1) + 0.12 * row
            if row == 0 and abs(a) < 0.75:
                continue  # clear of the open bill
            o = A([math.sin(a), -math.cos(a) * 0.9, 0])
            p0 = A([0, 0.35 + 0.25 * row, zz]) + o * rr * 0.85
            l1 = ln * rng.uniform(0.85, 1.15)
            P = [p0, p0 + o * 0.5 + A([0, 0.25, -l1 * 0.5]), p0 + o * 0.75 + A([0, 0.6, -l1])]
            f.add(_limb([L.p(q) for q in P], [0.42, pick(0.44, 0.58), pick(0.32, 0.54)], 4), k=0.05)
    # the cap: a small pleated box high on the forehead, with its cord
    C = Local(L.p((0, -0.75, 1.75)), L.R @ rot_matrix(18, 0, 0), L.s)
    f.add(C.cone((0, 0, -0.2), (0, 0, 0.25), 0.95, 0.95), k=0.05)

    def cap(X, Y, Z):
        q = (X - C.c[0], Y - C.c[1], Z - C.c[2])
        x, y, z = (C.R[0, i] * q[0] + C.R[1, i] * q[1] + C.R[2, i] * q[2] for i in range(3))
        a = np.arctan2(x, y)
        r = np.sqrt(x * x + y * y) + pick(0.11, 0.0) * np.abs(np.sin(3 * a))
        return smax((r - 1.02 - 0.1 * z) * 0.9, smax(z - 1.25 + 0.25 * r, -z - 0.3, 0.05), 0.1)
    f.add(Func(cap, C.c - 1.7, C.c + 1.7), k=0.03)
    for s in (-1, 1):
        f.add(_limb([C.p((s * 0.95, 0.0, 0.0)), L.p((s * 1.68, 0.05, 0.85)), L.p((s * 1.72, -0.1, -0.3)), L.p((s * 1.05, -0.75, -1.4))], [pick(0.3, 0.42)] * 4, 5), k=0.05)


# ------------------------------------------------------------------ wings
def _wing(f, s):
    """Raised wing: laid out in a plane (a outward, z up) that is cupped forward toward its edge."""
    pick = config.fdm_pick
    root = TORSO.p((s * 1.25, 1.75, 1.6))
    ph = math.radians(17)
    e1, e2 = A([s * math.cos(ph), math.sin(ph), 0]), _n(A([0, 0.16, 1.0]))
    nb = _n(np.cross(e1, e2)) * -s  # toward the back
    nb = nb if nb[1] > 0 else -nb
    W = lambda a, z: root + e1 * a + e2 * z + nb * (0.6 * math.sin(min(a, 9) / 9 * math.pi))  # noqa: E731
    sh, el, wr, tip = (0.0, 0.0), (2.0, 1.1), (3.0, 7.0), (4.1, 9.6)
    f.add(_limb([W(*sh) - nb * 0.6, W(*sh), W(*el), W(2.3, 4.0), W(*wr), W(*tip)], [1.15, 1.1, 0.95, 0.85, 0.8, pick(0.5, 0.6)], 6), k=0.35)
    lerp = lambda p, q, t: (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t)  # noqa: E731

    def feather(p, ang, L, w, t, off, tilt, bend, barb=0.028):
        a = math.radians(ang)
        r = W(*p)
        d = _n(W(p[0] + 0.7 * L * math.cos(a), p[1] + 0.7 * L * math.sin(a)) - r)
        side = np.cross(nb, d)
        n = nb * math.cos(math.radians(tilt)) + side * math.sin(math.radians(tilt)) * s
        f.add(_feather(r + nb * off, d, n, L, w, t, bend, barb=barb), k=0.02)
    t = pick(0.33, 0.52)
    m = pick(8, 6)
    for i in range(m):  # primaries, from the leading edge out
        q = i / (m - 1)
        feather(lerp(tip, wr, q), 82 - 48 * q, (7.9, 8.6, 8.2, 7.4)[min(int(q * 3.99), 3)] - 0.7 * q, pick(0.8, 0.95), t, -0.12, 9, -0.5, 0.0)
    m = pick(9, 6)
    for i in range(m):  # secondaries
        q = i / (m - 1)
        feather(lerp(wr, el, q), 28 - 68 * q, 6.7 - 1.3 * q, pick(0.85, 1.05), t, 0.0, 9, -0.35)
    m = pick(4, 3)
    for i in range(m):  # tertials
        q = i / (m - 1)
        feather(lerp(el, (0.5, 0.2), q), -50 - 32 * q, 5.0 - 0.8 * q, pick(0.85, 1.05), t, 0.1, 9, 0.0)
    for face in (-1, 1):  # coverts, two rows on either face
        for row, (ln, o) in enumerate(((3.7, 0.5), (2.2, 0.82))):
            for (p, q0), a0, a1, m in (((tip, wr), 78, 34, pick(6, 4)), ((wr, el), 26, -42, pick(9, 6)), ((el, sh), -48, -80, pick(3, 2))):
                for i in range(m):
                    q = (i + 0.5 * (row % 2)) / (m - 0.5)
                    pt = lerp(p, q0, q)
                    feather(pt, a0 + (a1 - a0) * q, ln * (1.0 if p is not tip else 1.12), pick(0.72, 0.95), pick(0.3, 0.45), face * o, 7, -face * 0.25, 0.0)


# ------------------------------------------------------------------ gear
def _staff(f):
    """Shakujo: round shaft with bands, a lobed bronze loop holding a little stupa and four loose rings."""
    pick = config.fdm_pick
    a, b = STAFF
    r = config.r_haft(0.46)
    d = _n(b - a)
    f.add(Cone(a, b, r, r), k=0.03)
    f.add(Cone(a, a + d * 1.4, r + 0.22, r + 0.14), k=0.03)
    for q in (0.72, 0.9, 0.955):
        p = a + (b - a) * q
        f.add(Cone(p, p + d * 0.35, r + 0.17), k=0.05)
    x = _n(np.cross(A([0.0, -1.0, 0]), d))
    P = [b + x * u + d * v for u, v in ((0, 0), (0.95, 0.45), (1.42, 1.5), (1.05, 2.6), (0, 3.5), (-1.05, 2.6), (-1.42, 1.5), (-0.95, 0.45), (0, 0))]
    f.add(_limb(P, [pick(0.36, 0.6)] * 9, 6), k=0.05)
    f.add(_limb([b, b + d * 0.7, b + d * 1.25, b + d * 2.1], [0.45, 0.32, 0.5, pick(0.3, 0.46)], 5), k=0.05)
    f.add(_limb([b + d * 3.3, b + d * 4.0, b + d * 4.7], [0.42, 0.5, pick(0.28, 0.46)], 4), k=0.05)
    y = np.cross(d, x)
    for s in (-1, 1):
        for i in range(pick(2, 1)):
            c = b + x * s * (1.38 + 0.08 * i) + d * (0.75 - 0.05 * i + 0.95 * i)
            n = _n(d * 0.35 + y * (0.9 - 0.5 * i) + x * s * 0.35)
            f.add(Torus(c + x * s * 0.42 - d * 0.35, n, pick(0.68, 0.9), pick(0.33, 0.6)), k=0.02)


def _fan(f):
    """Hauchiwa: a wrapped handle and nine broad feathers spread from it, bound with a cord and tassel."""
    pick = config.fdm_pick
    d = FAN
    x = _n(A([0.86, 0.45, 0]) - d * float(np.dot(A([0.86, 0.45, 0]), d)))
    n = np.cross(x, d)
    c = HAND_L
    f.add(Cone(c - d * 1.7, c + d * 2.2, config.r_haft(0.42)), k=0.03)
    f.add(Sphere(c - d * 1.8, 0.58), k=0.05)
    hub = c + d * 1.7
    m = pick(9, 7)
    order = sorted(range(m), key=lambda i: -abs(i - (m - 1) / 2))
    for i in order:
        q = 2 * i / (m - 1) - 1
        a = math.radians(64 * q)
        v = d * math.cos(a) + x * math.sin(a)
        f.add(_feather(hub - v * 0.1, v, n * math.cos(0.14) + np.cross(n, v) * 0.14, 5.0 - 0.9 * q * q, pick(0.72, 0.85), pick(0.34, 0.5), 0.25, barb=0.028), k=0.03)
    f.add(Ellipsoid(hub + d * 0.15, (1.15, 0.62, 0.7), np.stack([x, n, d], 1)), k=0.06)
    for i in range(pick(5, 3)):  # small feathers over the root of the fan
        a = math.radians(-46 + 92 * i / (pick(5, 3) - 1))
        for face in (-1, 1):
            v = d * math.cos(a) + x * math.sin(a)
            f.add(_feather(hub + n * face * 0.42, v, n, 1.9, 0.52, pick(0.28, 0.42), 0.0), k=0.03)
    e = c - d * 1.9
    f.add(_limb([e, e + A([0.25, -0.2, -0.8]), e + A([0.1, 0.25, -1.6])], [pick(0.3, 0.46)] * 3, 4), k=0.04)
    f.add(_limb([e + A([0.1, 0.25, -1.5]), e + A([0.0, 0.5, -2.2]), e + A([-0.15, 0.95, -3.1])], [0.38, 0.5, pick(0.48, 0.55)], 4), k=0.04)


def _conch(f):
    """Horagai: the shell trumpet, slung at the right hip in a cord net."""
    pick = config.fdm_pick
    L = Local(PELVIS + A([-3.35, -1.1, -0.35]), rot_matrix(0, 28, 28))
    f.add(L.ell((0, 0, 0.0), (1.05, 1.0, 1.55)), k=0.05)
    z, r = 0.75, 0.98
    for i in range(5):  # whorls of the spire
        f.add(L.ell((0.04 * i, 0, z), (r, r, 0.42)), k=0.05)
        z += 0.48 - 0.03 * i
        r *= 0.8
    f.add(L.cone((0, 0, z - 0.3), (0, 0, z + 0.45), pick(0.36, 0.5), pick(0.42, 0.52)), k=0.03)  # mouthpiece
    for i in range(6):  # knobs on the shoulder
        a = 2 * math.pi * i / 6
        f.add(L.sphere((0.98 * math.cos(a), 0.94 * math.sin(a), 0.55), 0.27), k=0.08)
    f.add(_limb([L.p(q) for q in ((-0.3, -0.75, 0.6), (-0.75, -0.95, -0.3), (-0.45, -0.8, -1.3), (0.1, -0.5, -1.75))], [0.35, 0.42, 0.4, 0.3], 5), k=0.05)  # lip
    f.sub(L.ell((0.1, -1.05, -0.4), (0.3, 0.45, 0.85), rot_matrix(0, 8, 0)), k=0.08)
    f.add(_limb([L.p((0, 0.2, 1.4)), PELVIS + A([-2.5, -0.6, 1.4])], [pick(0.33, 0.5)] * 2), k=0.05)


def _sword(f):
    """Short sword thrust through the sash at the left hip, hilt forward."""
    pick = config.fdm_pick
    d = _n(A([0.34, 0.88, -0.36]))
    c = PELVIS + A([2.55, -0.6, 1.5])
    R = np.stack([_n(np.cross(d, (0, 0, 1.0))), np.cross(_n(np.cross(d, (0, 0, 1.0))), d) * -1, d], 1)
    R[:, 1] = np.cross(R[:, 2], R[:, 0])
    L = Local(c, R)
    f.add(_limb([L.p((0, 0, -1.6)), L.p((0, 0.12, 2.0)), L.p((0, -0.05, 6.3))], [0.55, 0.55, 0.48]), k=0.04)
    f.add(L.cone((0, 0, 6.0), (0, -0.02, 6.5), 0.62, 0.58), k=0.03)

    def guard(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3))
        return smax(np.sqrt(x * x + y * y) - 1.0, np.abs(z + 1.75) - pick(0.32, 0.5), 0.08)
    f.add(Func(guard, L.p((0, 0, -1.75)) - 1.4, L.p((0, 0, -1.75)) + 1.4), k=0.02)
    f.add(_limb([L.p((0, 0, -1.9)), L.p((0, -0.1, -4.6))], [0.48, 0.5]), k=0.03)
    for i in range(pick(5, 0)):  # hilt wrap
        for s in (-1, 1):
            f.sub(L.sphere((s * 0.52, -0.05, -2.45 - 0.45 * i), 0.15), k=0.04)
    f.add(L.sphere((0, -0.1, -4.65), 0.57), k=0.04)


# ------------------------------------------------------------------ mountain
def _ground(R, seed):
    def fn(X, Y, Z):
        h = heightfield("rocky", X, Y, seed)
        q = np.clip((R - 0.25 - np.sqrt(X * X + Y * Y)) / 0.8, 0, 1)
        return (Z - 0.05 - h * q) * 0.8
    return Func(fn, (-R, -R, -0.7), (R, R, 1.0))


def _rope(f):
    """Sacred rope twisted round the crag, with folded paper streamers."""
    pick = config.fdm_pick
    ring = []
    for a in np.linspace(0, 2 * math.pi, 40, endpoint=False):
        o = A([math.cos(a), math.sin(a), 0])
        z = 3.95 + 0.22 * math.sin(a * 2 + 1.2)
        p = f.surface_point(A([PILLAR[0], PILLAR[1], z]), o, 6.0)
        ring.append(p if p is not None else PILLAR + o * 4.6 + A([0, 0, z - PILLAR[2]]))
    ring = A(ring)
    for _ in range(3):  # pulled taut over the hollows
        ring[:, :2] = (np.roll(ring, 1, 0) + ring * 2 + np.roll(ring, -1, 0))[:, :2] / 4
    Q = _curve(np.vstack([ring, ring[:1]]), 5)
    turns = 26
    for ph in (0, math.pi):
        pts = []
        for i, p in enumerate(Q):
            t = _n(Q[(i + 1) % (len(Q) - 1)] - Q[i - 1 if i else -2])
            o = _n(np.cross(t, (0, 0, 1.0)))
            w = 2 * math.pi * turns * i / (len(Q) - 1) + ph
            pts.append(p + (o * math.cos(w) + A([0, 0, 1.0]) * math.sin(w)) * 0.3)
        f.add(_limb(pts, [pick(0.4, 0.48)] * len(pts), 1), k=0.04)
    for a in (-128, -84, -42):  # streamers
        r = math.radians(a)
        o = A([math.cos(r), math.sin(r), 0])
        x = A([-o[1], o[0], 0])
        c = Q[int(np.argmin(np.linalg.norm(_n(o)[None, :2] - (Q[:, :2] - PILLAR[:2]) / np.linalg.norm(Q[:, :2] - PILLAR[:2], axis=1)[:, None], axis=1)))]
        R3 = np.stack([x, o, A([0, 0, 1.0])], 1)
        for i in range(3):  # zigzag of folded paper
            q = c + x * 0.36 * (-1) ** i + A([0, 0, -0.75 - 0.82 * i]) + o * 0.6
            f.add(Box(q, (0.68, pick(0.36, 0.52), 0.5), 0.04, R3 @ rot_matrix(0, 14 * (-1) ** i, 0)), k=0.0)
            f.add(Box(q - o * 0.8, (0.5, 0.8, 0.45), 0.04, R3), k=0.0)  # backed by the stone


def _pine(f, rng):
    """Old pine rooted in a cleft and bent by the wind, its needles in flat pads."""
    pick = config.fdm_pick
    P = [A(q) for q in ((6.3, 6.0, 2.4), (7.6, 6.2, 4.4), (6.6, 7.4, 6.4), (8.0, 7.3, 8.4), (7.4, 7.6, 10.4))]
    f.add(_limb(P, [1.05, 0.85, 0.75, 0.62, 0.5]), k=0.15)
    for a in range(5):  # roots
        t = a * 1.26 + 0.3
        f.add(_limb([P[0] + A([0, 0, 0.6]), P[0] + A([1.1 * math.cos(t), 1.1 * math.sin(t), 0.55]), P[0] + A([2.2 * math.cos(t), 2.2 * math.sin(t), -0.4])], [0.55, 0.45, 0.4], 4), k=0.12)
    for (b, c, r) in ((P[1], (9.4, 4.6, 5.3), 1.7), (P[2], (4.3, 9.2, 7.0), 1.9), (P[3], (9.5, 5.9, 9.0), 1.6), (P[4], (6.6, 8.0, 11.2), 2.1)):
        c = A(c, float)
        f.add(_limb([b, b * 0.5 + c * 0.5 + A([0, 0, -0.1]), c], [0.55, 0.48, 0.45], 4), k=0.1)
        f.add(Ellipsoid(c + A([0, 0, 0.25]), (r * 0.85, r * 0.75, 0.62)), k=0.1)
        n = pick(26, 12)
        for i in range(n):  # tufts of needles
            q = math.sqrt((i + 0.5) / n)
            a = i * 2.39996
            o = A([math.cos(a), math.sin(a), 0])
            p = c + A([o[0] * r * 0.85 * q, o[1] * r * 0.75 * q, 0.35 + 0.35 * (1 - q * q)])
            f.add(Cone(p, p + _n(o * q * 1.0 + A([0, 0, 1.15 - 0.6 * q])) * rng.uniform(0.6, 0.85), pick(0.42, 0.58), pick(0.33, 0.54)), k=0.04)


def _leaf(f, c, n, ang, r):
    """Five-lobed maple leaf, slightly cupped, lying on whatever is below it."""
    pick = config.fdm_pick
    n = _n(n)
    u = _n(np.cross((0.0, 1.0, 0.1), n))
    v = np.cross(n, u)
    c = A(c, float)
    for a, l1 in ((0, 1.0), (52, 0.88), (-52, 0.88), (108, 0.6), (-108, 0.6)):
        t = math.radians(a + ang)
        d = u * math.cos(t) + v * math.sin(t)
        f.add(_limb([c, c + d * r * l1 * 0.55 + n * 0.05, c + d * r * l1 + n * 0.16], [pick(0.36, 0.55), pick(0.36, 0.55), pick(0.29, 0.52)], 3), k=0.05)
    t = math.radians(ang + 180)
    d = u * math.cos(t) + v * math.sin(t)
    f.add(_limb([c, c + d * r * 0.8 + n * 0.12], [0.3, pick(0.3, 0.52)], 3), k=0.03)


def _gust(f):
    """The gust: tapering streams of air that climb off the rock and end in curls, as in the old prints."""
    pick = config.fdm_pick
    for z0, a0, a1, r0, dz, cr, w in ((0.6, -178, -112, 9.9, 0.7, 1.45, 0.5), (0.5, -160, -128, 8.6, 0.5, 1.0, 0.44),
                                      (0.6, -66, -10, 10.6, 1.5, 1.6, 0.5), (0.5, -52, -28, 9.7, 0.4, 1.05, 0.44)):
        P = []
        for t in np.linspace(0, 1, 8):
            a = math.radians(a0 + (a1 - a0) * t)
            P.append(A([r0 * math.cos(a), r0 * math.sin(a), z0 - 0.45 + dz * t ** 1.5]))
        e = P[-1]
        a = math.radians(a1)
        tg, up = A([-math.sin(a), math.cos(a), 0]), A([0, 0, 1.0])
        for q in np.linspace(0.08, 1.0, 14):  # curl, winding inward
            b = 2 * math.pi * 1.35 * q
            P.append(e + up * cr + (tg * math.sin(b) - up * math.cos(b)) * cr * (1 - 0.72 * q))
        f.add(_limb(P, [pick(0.34, 0.55), pick(w, 0.56), pick(w, 0.56), pick(w, 0.56), pick(w, 0.55), pick(0.36, 0.54)], 5), k=0.08)


def build(seed=4447):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 40.5), config.vox(0.095))
    # ---- the mountain
    g = Field((-R, -R, -0.7), (R, R, 14.0), f.h)
    g.add(_ground(R_top, seed))
    g.add(_rock((-0.6, 0.6, 0.2), (7.6, 7.0, 1.1), seed + 1, 18), k=0.1)
    g.add(_rock((-4.6, 4.2, 0.4), (4.4, 4.2, TOP_R - 0.4), seed + 2), k=0.08)
    g.add(_rock((6.3, 6.0, 0.6), (3.9, 3.7, 2.3), seed + 3), k=0.08)
    g.add(_rock((0.2, 0.6, 1.0), (3.4, 3.0, 2.6), seed + 5), k=0.08)
    g.add(_rock(PILLAR, (4.4, 4.0, TOP_L - PILLAR[2]), seed + 4, 14), k=0.08)
    for i, (x, y, r) in enumerate(((-9.2, 0.2, 1.3), (-4.2, -8.6, 1.2), (-6.0, -1.8, 1.0), (0.2, 9.6, 1.3))):
        g.add(_rock((x, y, 0.3), (r, r * 0.85, r * 0.6), seed + 10 + i, 10), k=0.06)
    _rope(g)
    _pine(g, rng)
    _gust(g)
    for x, y, a, r in ((-2.2, -9.4, 30, 1.35), (-8.6, -5.0, 100, 1.25), (-7.6, 1.6, 200, 1.2), (-1.6, 7.9, 60, 1.3), (-0.9, -5.6, 330, 1.2), (3.4, 9.4, 140, 1.1)):
        q = g.surface_point(A([x, y, -0.4]), (0, 0, 1.0), 6.0)
        if q is not None:
            _leaf(g, q + A([0, 0, 0.14]), (0.15, -0.15, 1.0), a, r)
    # ---- the tengu
    _torso(f)
    _leg(f, 1, PELVIS + A([1.35, -0.2, -0.5]), A([4.3, -4.0, 13.2]), A([3.1, -2.5, 8.35]), 12, TOP_L)
    _leg(f, -1, PELVIS + A([-1.35, 0.1, -0.5]), A([-3.9, 1.9, 9.9]), A([-4.4, 4.6, 5.2]), -28, TOP_R)
    _sash_ends(f)
    _wing(f, -1)
    _wing(f, 1)
    _conch(f)
    _sword(f)
    _arm(f, -1, TORSO.p((-2.75, 0.3, 1.9)), A([-6.5, 1.7, 18.7]), HAND_R, A([0.5, 1.7, 0]))
    _arm(f, 1, TORSO.p((2.75, 0.3, 1.9)), A([6.0, -1.9, 17.9]), HAND_L, A([0.3, 2.3, 0.5]))
    _head(f, rng)
    _staff(f)
    _fan(f)
    _fist(f, HAND_R, STAFF[1] - STAFF[0], A([-0.75, 0.75, 0]), config.r_haft(0.46), 1)
    _fist(f, HAND_L, FAN, A([0.1, 1.0, -0.2]), config.r_haft(0.42), 1)
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 0.25, 1.9))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the head above the base top (cap, wings and staff excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tengu.py",
#  "items": [
#   {"id": "detail:tengu", "name": "Tengu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.5, "preview": "dnd-minis/previews/detail/tengu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["beak", "clawed bird feet", "crow head", "feathered wings", "pine tree", "sacred rope", "wind"],
#     "gear": ["cap", "conch shell", "geta", "pompom stole", "robes"],
#     "origin": ["japanese"],
#     "pose": ["striding onto a crag, wings raised, fan sweeping up a gust, staff planted"],
#     "race": ["tengu"],
#     "role": ["trickster"],
#     "weapons": ["feather fan", "ringed staff", "short sword"]}}
#  ]}
# ///
