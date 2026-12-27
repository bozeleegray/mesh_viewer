"""Basilisk, Medium, 25 mm base: it eats what it has turned to stone.

Detail pass, sculpted from scratch:
- Pose: hauled up over a crag on its eight legs, body in one long S from the raised head to the tail that sweeps round the
  base. One foreleg is braced behind its victim's shoulder, the other claws at whoever comes next.
- Head: a heavy crocodilian wedge under a crown of swept horns (the "little king"), big slit-pupilled eyes set forward
  under ridged brows, cheek and chin spikes, uneven fangs. Between the jaws a stone arm, bitten off at the shoulder,
  its fist still round a broken sword.
- Hide: overlapping keeled scales in rows that follow the spine and shrink toward the tail, cross-banded belly plates,
  pebbled legs and head, a crest of plates and two rows of knobs.
- Victim: a knight in plate, turned to stone as he slid down the crag, mouth open, a hand up before his eyes; right arm
  gone, right leg snapped at the knee, cracks running through him.
- Base: the crag, his shield, his lower leg, chips of stone, and the worn head of an earlier meal at the back.
In FDM the scales are coarser and shallower, the spikes and claws thicker, and there are no cracks.

Engraved HP 52 (SRD 5.1 Basilisk).

Conventions: millimetres, Z up, the basilisk faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Inside, Torus
from detailed.hezrou import Tri, _loc
from detailed.loft import curve
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, ground, lay, merge, new_field, rod

META = {"name": "Basilisk", "diam": 25.0, "size": "M", "height": 20.0, "color": (128, 142, 100)}
TAGS = {"category": "monster", "race": "basilisk", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "petrifying gaze"], "gear": ["petrified knight", "petrified shield"], "armor": "none",
        "features": ["eight legs", "horn crown", "spine crest", "bulging eyes", "keeled scales", "fangs", "long tail"],
        "pose": "climbing over a crag and a petrified knight, his stone arm in its jaws"}
TOP = None
FEET = []  # added after the hide, so that toes and claws stay clean

# spine: x, y, z, half width, half height, from the skull to the tip of the tail
SPINE = [(0.3, -4.0, 17.3, 2.2, 2.1), (0.4, -1.6, 16.4, 2.25, 2.2), (0.2, 0.9, 14.4, 2.8, 2.6), (-0.4, 3.2, 11.9, 3.3, 2.9), (-1.0, 5.3, 9.0, 3.4, 2.9),
         (-0.9, 7.2, 6.2, 3.2, 2.7), (0.9, 8.3, 4.2, 2.7, 2.3), (4.2, 8.0, 2.9, 1.95, 1.75), (7.6, 5.7, 1.9, 1.45, 1.35), (9.8, 2.2, 1.4, 1.1, 1.05),
         (10.4, -1.6, 1.15, 0.85, 0.8), (9.9, -4.6, 1.2, 0.62, 0.6), (8.4, -5.6, 2.2, 0.42, 0.42)]
HR = rot_matrix(9, 0, 9)
HEAD = Local((0.3, -4.2, 17.3), HR, 1.0)
UP = Local(HEAD.c, HR @ rot_matrix(-9, 0, 0))
LO = Local(HEAD.c, HR @ rot_matrix(21, 0, 0))

# the knight: z toward his head, -y his front, x his left
_az = _n(A(-0.62, 0.28, 0.74))
_ay = -_n(A(-0.05, -0.92, 0.36) - _az * (A(-0.05, -0.92, 0.36) @ _az))
KN = Local((2.7, -6.0, 2.2), np.stack([np.cross(_ay, _az), _ay, _az], 1), 0.94)


def _rows(n):
    C = curve(SPINE, n)
    return C[:, :3], np.maximum(C[:, 3:], config.fdm_pick(0.3, 0.55))


class Spine:
    """The body as a tube with scales: coordinates along and round the spine for every point near it."""

    def __init__(self, n=900):
        self.c, self.r = _rows(n)
        T = np.gradient(self.c, axis=0)
        self.ds = np.linalg.norm(T, axis=1)
        self.T = T / self.ds[:, None]
        ref = np.zeros((n, 3))  # what "up the back" means along the line: behind the neck, on top of the tail
        q = np.linspace(0, 1, n)
        ref[:] = np.stack([0 * q, np.interp(q, (0, 0.1, 0.45, 0.6), (0.2, 0.7, 0.8, 0.0)), np.ones(n)], 1)
        U = ref - (ref * self.T).sum(1)[:, None] * self.T
        self.U = U / np.linalg.norm(U, axis=1)[:, None]
        self.S = np.cross(self.T, self.U)
        self.tree = cKDTree(self.c)
        self.around = config.fdm_pick(24, 16)
        self.row = np.cumsum(self.ds * self.around / (2 * math.pi * self.r.mean(1)) / 1.05)
        self.arc = np.cumsum(self.ds)

    def coords(self, P):
        """distance to the smooth tube, angle from the back (+ on its left), index along the spine; far points give 9."""
        d, i = self.tree.query(P, distance_upper_bound=4.6, workers=-1)
        far = ~np.isfinite(d)
        i = np.where(far, 0, i)
        w = P - self.c[i]
        t = np.clip((w * self.T[i]).sum(1) / self.ds[i], -1, 1)
        u, s = (w * self.U[i]).sum(1), (w * self.S[i]).sum(1)
        a = np.arctan2(-s, u)
        ax = (w * self.T[i]).sum(1)
        e = np.where((i == 0) | (i == len(self.c) - 1), ax, 0.0)
        k = np.sqrt((s / self.r[i, 0]) ** 2 + (u / self.r[i, 1]) ** 2)
        g = np.sqrt((s / self.r[i, 0] ** 2) ** 2 + (u / self.r[i, 1] ** 2) ** 2) + 1e-6
        v = np.where(k < 0.3, (k - 1) * self.r[i].min(1), k * (k - 1) / g)
        v = np.where(e == 0, v, np.sqrt(np.maximum(v + self.r[i].min(1), 0) ** 2 + e ** 2) - self.r[i].min(1))
        return np.where(far, 9.0, v), a, np.clip(i + t, 0, len(self.c) - 1)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        return self.coords(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1))[0].reshape(X.shape) * 0.9

    def prim(self):
        return Func(self, (self.c - 3.5).min(0), (self.c + 3.5).max(0))

    def relief(self, P):
        """Height of the scales at P (mm, outward), and the distance to the smooth tube."""
        v, a, i = self.coords(P)
        row = np.interp(i, np.arange(len(self.c)), self.row)
        j = np.floor(row)
        w = row - j
        q = (a / (2 * math.pi) * self.around + 0.5 * (j % 2)) % 1.0
        e = np.abs(2 * q - 1)
        tip = np.clip(1.0 - e ** 2.2, 0, 1)  # scale: domed across, rising toward the tail
        scale = tip * (0.35 + 0.65 * w) * np.clip((1 - w) / 0.16, 0, 1) + 0.3 * np.clip(1 - e / 0.22, 0, 1) * np.clip((1 - w) / 0.25, 0, 1)
        arc = np.interp(i, np.arange(len(self.c)), self.arc) / config.fdm_pick(1.05, 1.5)
        b = arc - np.floor(arc)
        plate = (0.25 + 0.75 * b) * np.clip((1 - b) / 0.15, 0, 1)
        m = np.clip((np.abs(a) - 2.1) / 0.12, 0, 1)
        return scale * (1 - m) + plate * m, v


# ------------------------------------------------------------------ ground and crag
def _crag(c, size, planes, seed, top=None):
    """Broken boulder: a convex block of `planes` random faces, bedded and pitted."""
    rng = np.random.default_rng(seed)
    N = rng.normal(size=(planes, 3)) * (1, 1, 0.7)
    N /= np.linalg.norm(N, axis=1)[:, None]
    c, size = A(c), A(size)
    D = np.linalg.norm(N * size, axis=1) * rng.uniform(0.78, 0.95, planes)
    n1, n2 = Noise3(1.7, seed + 1), Noise3(0.6, seed + 2)

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        d = None
        for n, q in zip(N, D):
            v = n[0] * x + n[1] * y + n[2] * z - q
            d = v if d is None else smax(d, v, 0.25)
        if top is not None:
            d = smax(d, Z - top, 0.3)
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        a = n1(X, Y, Z)
        bed = np.abs(((Z + 0.25 * X + 0.5 * a) / 1.5) % 1.0 - 0.5) * 2
        return d + 0.3 * a + 0.1 * n2(X, Y, Z) + 0.3 * np.clip(1 - bed / 0.25, 0, 1)
    return Func(fn, c - size * 1.15 - 0.4, c + size * 1.15 + 0.4)


def _ground(f, R, rng, seed):
    f.add(ground(R, "rocky", seed, 0.15))
    f.add(_crag((-0.6, 3.9, 1.8), (7.4, 6.0, 7.6), 26, seed + 3), k=0.15)
    f.add(_crag((-5.9, 1.6, 1.6), (4.2, 4.0, 5.6), 18, seed + 8), k=0.15)
    f.add(_crag((5.0, 1.6, 1.4), (3.7, 4.0, 5.4), 18, seed + 13), k=0.15)
    for x, y, r in ((-10.6, -1.2, 0.95), (-0.9, 10.6, 0.7), (11.2, 4.6, 0.55), (5.6, -10.6, 0.5), (-9.9, 3.4, 0.7)):
        g = lay(f, x, y)
        f.add(_crag(g + A(0, 0, r * 0.3), (r * 1.25, r, r * 0.95), 10, int(rng.integers(1e6))), k=0.08)


# ------------------------------------------------------------------ stone people
def _break(f, p, d, r, seed):
    """Snaps a limb off at p, square to d, with a rough face; everything beyond within r goes."""
    n1 = Noise3(0.85, seed)
    d = _n(d)

    def fn(X, Y, Z):
        x, y, z = X - p[0], Y - p[1], Z - p[2]
        h = x * d[0] + y * d[1] + z * d[2]
        q = np.sqrt(np.maximum(x * x + y * y + z * z - h * h, 0))
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        return np.maximum(np.maximum(0.45 - Z, -h + 0.42 * n1(X, Y, Z) * config.fdm_pick(1, 0.6)), np.maximum(q - r, h - 3.0))
    b = math.hypot(r, 3.0) + 0.3
    f.sub(Func(fn, p - b, p + b), k=0.06)


def _crack(f, L, pts, d, r=0.17):
    """Jagged crack in the surface seen from direction d (both in the frame L)."""
    if config.FDM:
        return
    rng = np.random.default_rng(int(abs(pts[0][0]) * 100) + 5)
    Q = []
    for a, b in zip(pts, pts[1:]):
        for t in (0, 0.33, 0.66):
            Q.append(A(a) * (1 - t) + A(b) * t + rng.uniform(-0.16, 0.16, 3))
    Q.append(A(pts[-1]))
    W = [f.surface_point(L.p(q), L.R @ _n(A(d)), 5.0) for q in Q]
    W = [w for w in W if w is not None]
    for a, b in zip(W, W[1:]):
        if np.linalg.norm(a - b) < 1.6:
            f.sub(Cone(a, b, r, r), k=0.03)


def _hand(f, wr, fwd, side, curl, s=0.94, spread=1.0):
    """Open or clenched human hand in a gauntlet; the palm faces fwd x side."""
    pick = config.fdm_pick
    fwd = _n(fwd)
    side = _n(side - fwd * (side @ fwd))
    pn = np.cross(fwd, side)
    M = np.stack([side, fwd, pn], 1)
    c = wr + fwd * 1.1 * s
    f.add(Ellipsoid(c, A(1.05, 1.15, 0.6) * s, M), k=0.2)
    r = pick(0.36, 0.52)
    for i, x in enumerate((-0.78, -0.27, 0.27, 0.78)):
        a = 0.28 * x * spread
        b = c + side * x * s + fwd * 0.75 * s
        q = _n(fwd * math.cos(a) + side * math.sin(a) * 1.8)
        ln = (1.0, 1.2, 1.15, 0.9)[i] * s
        m = b + q * ln
        e = m + _n(q * (1 - curl) + pn * curl) * ln * 0.95
        f.add(_limb([b, m, e], [r * 1.12, r * 1.05, r * 0.95], 3), k=0.05)
    b = c - side * 0.85 * s - fwd * 0.2 * s
    f.add(_limb([b, b - side * 0.75 * s + fwd * 0.5 * s + pn * 0.2, b - side * 0.95 * s + fwd * 1.3 * s + pn * 0.4], [r * 1.25, r * 1.1, r], 4), k=0.08)


def _plate_arm(f, el, wr, s=0.94):
    """Elbow cop, vambrace and cuff."""
    pick = config.fdm_pick
    d = _n(wr - el)
    f.add(_limb([el, el * 0.6 + wr * 0.4, wr], [1.0 * s, 1.18 * s, 0.82 * s], 5), k=0.1)
    f.add(Sphere(el, 1.22 * s), k=0.06)
    f.add(Torus(el, _n(np.cross(d, (0.2, 0.9, 0.3))), 1.15 * s, pick(0.3, 0.4)), k=0.06)
    f.add(Cone(el * 0.25 + wr * 0.75, wr + d * 0.1, 0.92 * s, 1.18 * s), k=0.05)  # flared cuff
    f.add(Torus(wr + d * 0.1, d, 1.05 * s, pick(0.26, 0.36)), k=0.05)


def _knight(f):
    pick = config.fdm_pick
    K = KN
    lm = lambda q, r, n=6, k=0.12: f.add(_limb([K.p(x) for x in q], [x * K.s for x in r], n), k=k)  # noqa: E731
    # breastplate with a medial ridge, over a waist of lames
    f.add(K.ell((0, 0, 0.2), (2.35, 1.9, 1.7)), k=0.1)
    f.add(K.ell((0, 0, 2.0), (2.15, 1.75, 2.2)), k=0.3)
    f.add(K.ell((0, -0.15, 4.3), (2.95, 2.25, 2.5)), k=0.25)
    lm([(0, -1.75, 1.9), (0, -2.55, 3.7), (0, -2.1, 5.8)], [0.25, 0.4, 0.25], 5, 0.4)
    for z, a, b in ((1.75, 2.15, 1.85), (0.9, 2.35, 2.0), (0.05, 2.6, 2.2), (-0.85, 2.85, 2.45)):  # fauld
        pts = [(a * math.sin(t), -b * math.cos(t), z - 0.25 * math.cos(t)) for t in np.linspace(-1.75, 1.75, 11)]
        lm(pts, [0.5, 0.55, 0.5], 2, 0.06)
    lm([(1.75 * math.sin(t), -1.75 * math.cos(t) - 0.1, 6.2 - 0.35 * math.cos(t)) for t in np.linspace(-1.6, 1.6, 9)], [pick(0.33, 0.45)] * 2, 2, 0.08)  # neck roll
    f.add(K.cone((0, 0.1, 5.8), (0, -0.05, 7.6), 1.35, 1.2), k=0.15)  # gorget
    # sword belt, thrown up askew
    lm([(2.5 * math.sin(t), -2.35 * math.cos(t), -0.5 + 0.55 * math.sin(t)) for t in np.linspace(-1.4, 1.4, 9)], [0.32, 0.36, 0.32], 2, 0.05)
    f.add(K.box((0.3, -2.75, -0.45), (0.6, 0.3, 0.5), 0.12), k=0.04)
    # left arm up before his eyes
    sh, el, wr = K.p((2.9, -0.1, 5.4)), A(5.0, -7.0, 7.6), A(4.7, -9.0, 9.9)
    f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.2, 1.12, 0.98], 5), k=0.15)
    _plate_arm(f, el, wr)
    fwd = _n(A(0.12, -0.3, 1.0))
    _hand(f, wr + fwd * 0.15, fwd, A(-0.95, -0.35, 0), 0.22, 1.0, 1.35)
    for s in (-1, 1):  # pauldrons of three lames
        for i, (x, z, r) in enumerate(((2.75, 5.85, 1.55), (3.15, 5.25, 1.45), (3.4, 4.65, 1.3))):
            if s < 0 and i == 2:
                continue
            f.add(K.ell((s * x, 0, z), (r, 1.62 - 0.1 * i, r * 0.72), rot_matrix(0, s * 40, 0)), k=0.05)
    _break(f, K.p((-3.55, -0.1, 4.7)), K.R @ A(-0.85, -0.25, -0.35), 2.3, 71)
    f.add(K.ell((-3.0, -0.1, 4.9), (0.8, 0.8, 0.8)), k=0.1)
    # legs: the left knee drawn up, the right snapped at the knee
    hp, kn, an = K.p((1.3, -0.4, -0.6)), A(6.8, -7.8, 5.4), A(7.1, -6.7, 1.5)
    f.add(_limb([hp, hp * 0.5 + kn * 0.5, kn], [1.6, 1.5, 1.15], 5), k=0.2)
    f.add(_limb([hp * 0.55 + kn * 0.45, kn * 0.9 + hp * 0.1], [1.66, 1.36], 3), k=0.05)  # cuisse
    _greave(f, kn, an, _n(A(0.1, -1.0, 0)))
    hp, kn = K.p((-1.2, -0.6, -0.9)), A(3.6, -10.0, 1.6)
    f.add(_limb([hp, hp * 0.4 + kn * 0.6, kn * 1.1 - hp * 0.1], [1.6, 1.5, 1.35], 5), k=0.2)
    d = _n(kn - hp)
    f.add(Torus(kn - d * 1.1, d, 1.42, pick(0.28, 0.38)), k=0.05)
    _break(f, kn, d, 2.4, 72)
    _knight_head(f)
    _crack(f, K, [(-2.2, 0, 5.2), (-1.0, 0, 4.4), (-0.5, 0, 3.2), (0.9, 0, 2.6), (1.4, 0, 1.4)], (0, -1, 0))
    _crack(f, K, [(-1.0, 0, 4.4), (-1.9, 0, 3.4), (-1.6, 0, 2.4)], (0, -1, 0))
    _crack(f, K, [(1.9, 0, 5.6), (1.2, 0, 4.7), (1.6, 0, 3.9)], (0, -1, 0))


def _greave(f, kn, an, toe):
    pick = config.fdm_pick
    d = _n(an - kn)
    f.add(_limb([kn, kn * 0.6 + an * 0.4, an], [1.15, 1.28, 0.92], 5), k=0.08)
    f.add(Sphere(kn, 1.42), k=0.06)
    side = _n(np.cross(d, toe))
    front = _n(toe - d * (toe @ d))
    f.add(Torus(kn, side, 1.35, pick(0.28, 0.38)), k=0.06)
    f.add(_limb([kn + front * 0.9 + d * 0.8, an + front * 0.72 - d * 0.4], [0.42, 0.34], 3), k=0.15)  # ridge of the greave
    f.add(Torus(kn * 0.72 + an * 0.28, d, 1.22, pick(0.24, 0.34)), k=0.05)
    b = an + d * 0.55
    M = np.stack([_n(np.cross(front, -d)), front, -d], 1)
    f.add(Ellipsoid(b + front * 0.95, (1.0, 2.05, 0.85), M), k=0.12)  # sabaton
    for i in range(3):
        f.add(Ellipsoid(b + front * (0.9 + 0.65 * i) - d * 0.05, (1.05 - 0.1 * i, 0.4, 0.93 - 0.14 * i), M), k=0.05)


def _knight_head(f):
    pick = config.fdm_pick
    G = Local(KN.p((0, -0.25, 9.0)), KN.R @ rot_matrix(4, 32, -8), 1.0)
    lm = lambda q, r, n=5, k=0.1: f.add(_limb([G.p(x) for x in q], [max(x, pick(0.0, 0.42)) for x in r], n), k=k)  # noqa: E731
    f.add(G.ell((0, 0.25, 0.5), (1.6, 1.85, 1.75)), k=0.15)
    f.add(G.ell((0, -0.55, -0.7), (1.2, 1.15, 1.5)), k=0.3)  # jaw dropped
    for s in (-1, 1):
        f.sub(G.ell((s * 0.65, -1.62, 0.35), (0.5, 0.42, 0.42)), k=0.15)
        f.add(G.sphere((s * 0.64, -1.32, 0.35), pick(0.4, 0.46)), k=0.04)
        lm([(s * 0.15, -1.68, 0.95), (s * 0.7, -1.72, 1.18), (s * 1.3, -1.25, 0.85)], [0.24, 0.3, 0.22], 4, 0.1)  # brows up
        f.add(G.ell((s * 0.95, -1.15, -0.2), (0.45, 0.5, 0.4)), k=0.2)
        f.add(G.ell((s * 1.6, 0.15, 0.15), (0.28, 0.45, 0.6)), k=0.08)
        lm([(s * 0.35, -1.6, -0.35), (s * 0.8, -1.45, -0.8), (s * 0.72, -1.25, -1.6)], [0.2, 0.22, 0.18], 4, 0.12)
    lm([(0, -1.6, 0.8), (0, -1.95, 0.2), (0, -2.1, -0.12)], [0.24, 0.3, 0.38], 4, 0.12)
    f.sub(G.ell((0, -1.7, -1.05), (0.5, 0.75, 0.68)), k=0.1)
    rng = np.random.default_rng(4)
    for a in np.linspace(-150, 150, pick(17, 11)):  # hair, blown back
        t = math.radians(a)
        o = A(math.sin(t), -math.cos(t), 0)
        y = 0.25 + 0.45 * rng.uniform(-1, 1)
        lm([(0.5 * o[0], 0.3 + 0.5 * o[1], 2.2), (1.35 * o[0], 0.3 + 1.45 * o[1], 1.75), (1.72 * o[0], 0.7 + 1.6 * o[1] + 0.3, 0.95 + 0.2 * y), (1.8 * o[0] + 0.2 * y, 1.3 + 1.35 * o[1] + 0.4, 0.1 + 0.5 * y)],
           [0.35, 0.42, 0.42, 0.24], 4, 0.06)
    _crack(f, G, [(0.9, 0, 1.4), (0.75, 0, 0.6), (1.05, 0, -0.5), (0.7, 0, -1.4)], (0.1, -1, 0), 0.15)


def _relics(f):
    """His shield and shin, and the head of somebody who was here long before him."""
    pick = config.fdm_pick
    n = _n(A(-0.62, -0.62, 0.48))
    M = axes(n, (0, 0, 1.0))
    L = Local((-7.9, -4.9, 3.1), M)
    Rr = 3.25

    def board(X, Y, Z):
        x, y, z = _loc(L, X, Y, Z)
        r = np.sqrt(x * x + y * y)
        return np.maximum(np.abs(z + 0.07 * r * r - 0.3) - pick(0.42, 0.62), r - Rr) * 0.8
    f.add(Func(board, L.c - 3.8, L.c + 3.8), k=0.06)
    f.add(Torus(L.p((0, 0, -0.4)), n, Rr - 0.1, pick(0.42, 0.56)), k=0.06)
    f.add(L.ell((0, 0, 0.45), (0.95, 0.95, 0.75)), k=0.08)
    f.add(Torus(L.p((0, 0, 0.5)), n, 1.1, pick(0.26, 0.36)), k=0.05)
    for i in range(8):
        a = 2 * math.pi * i / 8 + 0.2
        f.add(L.sphere((2.55 * math.cos(a), 2.55 * math.sin(a), 0.2), pick(0.3, 0.42)), k=0.04)
    if not config.FDM:
        _crack(f, L, [(0.8, 0.4, -0.4), (1.6, 0.9, -0.4), (2.2, 2.0, -0.4)], (0, 0, 1), 0.2)
        _crack(f, L, [(-0.7, -0.7, -0.4), (-1.4, -1.0, -0.4), (-1.8, -2.4, -0.4)], (0, 0, 1), 0.2)
    # shin and foot, on its side
    g = lay(f, -4.3, -9.6)
    a, b = A(-1.2, -9.9, 1.35), A(-5.0, -9.5, 1.15)
    _greave(f, a, b, _n(A(-0.1, -0.5, 0.75)))
    _break(f, a, _n(a - b), 2.2, 74)
    f.add(Ellipsoid(g, (2.2, 0.9, 0.5)), k=0.3)
    # the older head, worn nearly smooth
    G = Local(lay(f, -8.5, 5.3) + A(0, 0, 0.5), rot_matrix(-8, 10, -125), 1.0)
    f.add(G.ell((0, 0.2, 0.3), (1.45, 1.7, 1.7)), k=0.15)
    f.add(G.ell((0, -0.5, -0.8), (1.05, 1.0, 1.1)), k=0.25)
    for s in (-1, 1):
        f.sub(G.ell((s * 0.6, -1.5, 0.25), (0.42, 0.4, 0.32)), k=0.15)
        f.add(_limb([G.p((s * 0.15, -1.45, 0.7)), G.p((s * 1.2, -1.05, 0.65))], [0.26, 0.24], 3), k=0.15)
    f.add(_limb([G.p((0, -1.45, 0.5)), G.p((0, -1.75, -0.1))], [0.25, 0.34], 3), k=0.15)
    f.sub(G.ell((0, -1.45, -0.85), (0.5, 0.45, 0.25)), k=0.1)
    f.add(Torus(G.p((0, 0.2, 0.95)), G.R[:, 2], 1.5, pick(0.26, 0.4)), k=0.1)


# ------------------------------------------------------------------ the basilisk
def _foot(g, f, an, fwd, r, up=None):
    """Four clawed toes and a spur. They lie on whatever is in f below them; with `up` the foot is in the air."""
    pick = config.fdm_pick
    fwd = _n(fwd)
    n = A(0, 0, 1.0) if up is None else _n(up)
    fwd = _n(fwd - n * (fwd @ n)) if up is not None else _n(A(fwd[0], fwd[1], 0))
    sd = np.cross(n, fwd)

    def drop(p, lift):
        if up is not None:
            return p
        z = lay(f, p[0], p[1])[2]
        return A(p[0], p[1], min(max(z, an[2] - 2.0 * r - 0.2), an[2] + 0.4) + lift)
    pc = drop(an + fwd * 0.9 * r, r * 0.55)
    g.add(Cone(an, pc, r * 0.95, r * 0.9), k=0.3)
    lo = pick(0.4, 0.56)
    for a, ln in ((-52, 1.7), (-18, 2.15), (15, 2.15), (50, 1.75), (155, 1.1)):
        t = math.radians(a)
        d = fwd * math.cos(t) + sd * math.sin(t)
        ln *= r / 0.85
        q = [pc + d * r * 0.4, drop(pc + d * ln * 0.55, r * 0.5) + n * 0.28, drop(pc + d * ln, r * 0.38)]
        if up is not None:
            q = [q[0], q[1] + n * 0.2, q[2] - n * 0.35]
        g.add(_limb(q, [max(r * 0.62, lo), max(r * 0.58, lo), max(r * 0.52, lo)], 5), k=0.12)
        e = drop(pc + d * (ln + 0.95), 0.12) if up is None else q[2] + d * 0.75 - n * 0.75
        m = q[2] * 0.5 + e * 0.5 + n * 0.28
        g.add(_limb([q[2] + n * 0.1, m, e], [r * 0.42, max(0.3, r * 0.34), pick(0.29, 0.5)], 4), k=0.04)


def _leg(g, f, hip, kn, xy, fwd, r=0.95, air=None):
    if air is None:
        an = lay(f, *xy) + A(0, 0, 1.25 * r)
    else:
        an = A(xy)
    s = np.sign(hip[0]) or 1
    d = _n(kn - hip)
    g.add(_limb([hip, (hip + kn) / 2, kn], [1.95 * r, 1.65 * r, 1.12 * r], 6), k=0.7)
    g.add(Ellipsoid(hip * 0.55 + kn * 0.45 + A(0, 0, 0.35), A(1.35, 1.35, 1.9) * r, axes(d)), k=0.4)
    g.add(Sphere(kn, 1.18 * r), k=0.25)
    g.add(_limb([kn, kn * 0.62 + an * 0.38 + A(s * 0.15, 0.2, 0), an], [1.08 * r, 1.2 * r, 0.8 * r], 6), k=0.25)
    FEET.append((an, fwd, r * 0.9, air))
    e = _n(kn * 2 - hip - an)
    for k in (-0.5, 0.35):  # spurs on the elbow
        p = kn + d * k * 0.9
        g.add(_limb([p + e * 0.7 * r, p + e * (1.95 + 0.3 * k) * r], [0.55 * r, config.fdm_pick(0.29, 0.5)], 3), k=0.12)


def _legs(g, f):
    FEET.clear()
    L = lambda *a, **k: _leg(g, f, *a, **k)  # noqa: E731
    _leg(g, f, A(-1.7, 0.2, 14.0), A(-5.6, -0.6, 14.4), A(-6.9, -5.0, 15.4), A(-0.35, -1.0, 0.25), 0.92, air=A(-0.2, 0.45, 1.0))
    p = KN.p((2.4, 0.2, 7.0))
    L(A(2.2, 0.0, 14.0), A(5.3, -0.4, 12.6), (p[0] + 0.3, p[1]), A(0.25, -1.0, 0), 0.92)
    L(A(-2.6, 2.9, 11.4), A(-6.2, 1.8, 11.0), (-5.5, -0.4), A(-0.35, -1.0, 0), 0.95)
    L(A(2.3, 2.7, 11.2), A(5.9, 2.6, 10.8), (5.6, 0.6), A(0.5, -1.0, 0), 0.95)
    L(A(-3.2, 5.6, 8.0), A(-7.0, 5.8, 8.0), (-7.0, 3.4), A(-0.9, -0.7, 0), 0.98)
    L(A(1.6, 5.6, 8.2), A(5.4, 6.0, 8.6), (5.7, 3.8), A(0.9, -0.5, 0), 0.98)
    L(A(-2.6, 8.0, 5.2), A(-6.0, 8.6, 5.6), (-4.7, 7.3), A(0.2, 1.0, 0), 1.0)
    L(A(1.6, 9.0, 4.2), A(3.6, 10.4, 4.8), (3.7, 9.3), A(0.75, 0.3, 0), 0.95)


def _skull(g):
    U, J, H = UP, LO, HEAD
    pick = config.fdm_pick
    top = lambda X, Y, Z: -_loc(U, X, Y, Z)[2]  # noqa: E731
    low = lambda X, Y, Z: _loc(J, X, Y, Z)[2]  # noqa: E731
    g.add(Inside(U.ell((0, -0.4, 0.5), (3.0, 3.4, 2.7)), top, 0.35), k=0.6)
    g.add(Inside(U.ell((0, -3.6, 0.35), (2.35, 4.4, 1.85)), top, 0.35), k=0.7)
    g.add(Inside(U.ell((0, -6.4, 0.35), (1.8, 1.6, 1.6)), top, 0.35), k=0.6)
    g.add(Inside(J.ell((0, -2.6, -0.1), (2.35, 4.9, 1.45)), low, 0.3), k=0.35)
    g.add(Inside(J.ell((0, -5.8, -0.1), (1.6, 1.5, 1.3)), low, 0.3), k=0.4)
    for s in (-1, 1):
        g.add(H.ell((s * 2.45, 0.2, -0.5), (1.15, 1.9, 1.9)), k=0.5)  # jaw muscle
        g.add(U.ell((s * 1.75, -2.3, 1.75), (1.15, 1.4, 1.0)), k=0.4)
    g.add(H.ell((0, 0.6, -0.8), (2.2, 2.4, 2.3)), k=0.6)
    # inside of the mouth
    g.sub(U.ell((0, -3.6, -0.15), (1.65, 3.7, 0.85)), k=0.15)
    g.sub(J.ell((0, -3.4, 0.15), (1.6, 3.6, 0.65)), k=0.15)
    g.sub(H.ell((0, -1.3, -0.25), (1.6, 1.6, 0.9)), k=0.2)
    if not config.FDM:
        for y in (-5.6, -4.6, -3.6, -2.6):
            g.add(_limb([U.p((-1.3, y + 0.25, 0.1)), U.p((0, y, 0.6)), U.p((1.3, y + 0.25, 0.1))], [0.2, 0.2], 4), k=0.1)
    # keel of the muzzle, lips
    g.add(_limb([U.p((0, -6.9, 1.65)), U.p((0, -4.8, 2.1)), U.p((0, -2.6, 2.75))], [0.3, 0.42, 0.4], 4), k=0.3)
    for L, w, y0, l, z in ((U, 2.3, -2.6, 5.15, 0.12), (J, 2.15, -2.4, 4.75, -0.12)):
        pts = [L.p((w * math.copysign(abs(math.sin(t)) ** 0.8, t), y0 - l * math.cos(t), z)) for t in np.linspace(-1.5, 1.5, 15)]
        g.add(_limb(pts, [pick(0.36, 0.5)] * 2, 3), k=0.12)


def _face(g):
    """Teeth, eyes and horns: after the skin, so that they stay smooth."""
    U, J, H = UP, LO, HEAD
    pick = config.fdm_pick
    rng = np.random.default_rng(12)
    n = pick(12, 7)
    for L, w, y0, l, sg in ((U, 2.12, -2.6, 4.95, -1), (J, 1.95, -2.4, 4.55, 1)):
        for j in range(n):
            t = -1.25 + 2.5 * (j + (0.5 if sg > 0 else 0)) / (n - 1)
            if t > 1.26:
                continue
            q = A(w * math.copysign(abs(math.sin(t)) ** 0.8, t), y0 - l * math.cos(t), 0.0)
            ln = (1.55 if j % 4 == 1 else rng.uniform(0.6, 1.05)) * pick(1, 0.85)
            o = A(0.1 * math.sin(t), 0.15, sg)
            g.add(_limb([L.p(q), L.p(q + o * ln * 0.6), L.p(q + o * ln + A(0, 0.12, 0))], [pick(0.44, 0.58), pick(0.34, 0.5), pick(0.2, 0.42)], 3), k=0.05)
    for s in (-1, 1):
        # eye: set forward, wide open, slit pupil
        e = A(s * 1.75, -3.05, 1.95)
        look = _n(A(s * 0.62, -1.0, 0.12))
        sx = _n(np.cross(look, (0, 0, 1)))
        M = U.R @ np.stack([sx, np.cross(sx, look), look], 1)
        c = U.p(e)
        g.sub(Sphere(c + M[:, 2] * 0.45, 1.16), k=0.12)
        g.add(Sphere(c, 1.05), k=0.03)
        g.sub(Ellipsoid(c + M[:, 2] * 1.08, (pick(0.2, 0.26), 0.68, 0.36), M), k=0.04)
        for up in (1, -1):
            pts = []
            for t in np.linspace(-1, 1, 9):
                p = A(1.15 * t, up * 0.88 * math.sqrt(max(0, 1 - t * t)), 0)
                p[2] = math.sqrt(max(0.04, 1.2 ** 2 - p[0] ** 2 - p[1] ** 2))
                pts.append(c + M @ p)
            g.add(_limb(pts, [pick(0.24, 0.4), pick(0.33, 0.44), pick(0.24, 0.4)], 3), k=0.07)
        # ridged brow, ending in the first horn of the crown
        g.add(_limb([U.p((s * 0.75, -4.7, 2.0)), U.p((s * 1.25, -3.7, 3.1)), U.p((s * 2.35, -2.4, 3.35)), U.p((s * 3.05, -0.9, 3.3)), U.p((s * 3.7, 0.9, 3.9))],
                    [0.4, 0.55, 0.62, 0.55, pick(0.29, 0.5)], 5), k=0.15)
        for i in range(3):  # bumps on the brow
            g.add(U.sphere((s * (1.45 + 0.6 * i), -3.5 + 0.75 * i, 3.75 + 0.05 * i), pick(0.3, 0.42)), k=0.08)
        # nostril
        g.add(U.ell((s * 0.8, -7.0, 1.45), (0.55, 0.7, 0.45)), k=0.15)
        g.sub(U.ell((s * 0.95, -7.45, 1.5), (0.25, 0.35, 0.22), rot_matrix(0, 0, s * 30)), k=0.05)
        # cheek and chin spikes
        for a, b in (((2.9, -0.6, -0.3), (4.6, 0.8, -0.2)), ((3.0, 0.4, -1.4), (4.6, 2.0, -1.8)), ((2.5, 0.3, 1.4), (4.6, 1.8, 1.9))):
            a, b = A(a) * (s, 1, 1), A(b) * (s, 1, 1)
            g.add(_limb([H.p(a), H.p((a + b) / 2 + A(0, -0.12, 0)), H.p(b)], [0.68, 0.48, pick(0.29, 0.5)], 4), k=0.15)
        for y, ln in ((-5.6, 1.0), (-4.0, 1.25), (-2.3, 1.4)):
            g.add(_limb([J.p((s * 0.85, y, -1.1)), J.p((s * 1.05, y + 0.35, -1.5 - ln * 0.5)), J.p((s * 1.1, y + 0.9, -1.3 - ln))], [0.5, 0.38, pick(0.29, 0.5)], 4), k=0.12)
        # the crown
        for x0, x1, z1, y1 in ((0.75, 1.0, 7.0, 1.7), (1.65, 2.7, 6.2, 2.1)):
            g.add(_limb([U.p((s * x0, -0.6, 2.7)), U.p((s * (x0 * 0.5 + x1 * 0.5), 0.0, 4.6)), U.p((s * x1, y1, z1))], [0.78, 0.58, pick(0.27, 0.44)], 6), k=0.18)
            if not config.FDM:
                for t in (0.25, 0.42, 0.58):
                    p = U.p((s * (x0 * (1 - t) + x1 * t), -0.6 + 0.6 * t * 1.4, 2.7 + 3.4 * t))
                    g.add(Torus(p, U.R @ _n(A(s * 0.15, 0.4, 1)), 0.62 - 0.4 * t, 0.17), k=0.12)
    g.add(_limb([U.p((0, -1.7, 2.8)), U.p((0, -1.3, 4.2)), U.p((0, -0.2, 5.6))], [0.62, 0.46, pick(0.27, 0.44)], 5), k=0.18)


def _hide(g, sp, seed):
    """Scales on the trunk and tail, pebbles on the limbs and head."""
    amp, peb = config.fdm_pick(0.3, 0.2), config.fdm_pick(0.17, 0.12)
    cell = config.fdm_pick(0.72, 1.05)
    rng = np.random.default_rng(seed)
    lo, hi = A(-13, -13, 0), A(13, 13, 27)
    n = ((hi - lo) / cell).astype(int)
    G = np.stack(np.meshgrid(*[np.arange(k) for k in n], indexing="ij"), -1).reshape(-1, 3)
    tree = cKDTree(lo + (G + rng.uniform(0.12, 0.88, G.shape)) * cell)
    ix = np.nonzero(np.abs(g.d) < 0.8)
    P = np.stack([g.lo[k] + g.h * ix[k] for k in range(3)], 1)
    rel, v = sp.relief(P)
    d = tree.query(P, k=2, workers=-1)[0]
    peb = peb * np.clip((d[:, 1] - d[:, 0]) / (0.45 * cell), 0, 1)
    m = np.clip((0.85 - np.abs(v)) / 0.35, 0, 1)  # on the tube itself
    m *= np.clip((np.linalg.norm(P - HEAD.c, axis=1) - 3.2) / 0.8, 0, 1)
    size = np.clip(np.interp(sp.tree.query(P, workers=-1)[1], np.arange(len(sp.c)), sp.r.mean(1)) / 2.6, 0.45, 1.0)
    g.d[ix] -= (m * amp * size * rel + (1 - m) * peb).astype(np.float32)


def _crest(g, sp):
    pick = config.fdm_pick
    n = len(sp.c)
    t = 40
    while t < 0.93 * n:
        q = sp.c[t]
        r = sp.r[t]
        d, T = sp.U[t], sp.T[t]
        k = r[1] / 2.9
        h = np.interp(t / n, (0, 0.2, 0.5, 0.9), (1.7, 2.5, 1.7, 0.55))
        s = q + d * (r[1] - 0.15)
        w = 0.35 + 0.62 * k
        g.add(Tri(s - T * w - d * 0.2, s + T * w - d * 0.2, s + d * h + T * (w + 0.35), pick(0.27, 0.5)), k=0.1)
        g.add(_limb([s - T * w * 0.4, s + d * h * 0.5 + T * 0.1, s + d * h + T * (w + 0.35)], [0.46 * max(k, 0.7), 0.38, pick(0.3, 0.52)], 4), k=0.1)
        if k > 0.42 and not config.FDM:
            for sd in (-1, 1):
                for a, hh in ((0.72, 0.62), (1.3, 0.45)):
                    o = d * math.cos(a) * r[1] + sp.S[t] * sd * math.sin(a) * r[0]
                    u = _n(o)
                    p = q + o + T * w * 0.8
                    g.add(_limb([p - u * 0.2, p + u * hh + T * 0.5], [0.52 * max(k, 0.6), pick(0.3, 0.5)], 3), k=0.12)
        step = max(1.0, 1.75 * w + 0.35)
        a0 = sp.arc[t]
        while t < n - 1 and sp.arc[t] < a0 + step:
            t += 1


def _bitten_arm(f):
    """The knight's right arm, crosswise in the jaws, with what is left of his sword."""
    pick = config.fdm_pick
    H = HEAD
    a, b = H.p((-4.6, -4.7, -1.0)), H.p((3.7, -4.9, -0.75))
    f.add(_limb([a, (a + b) / 2, b], [1.12, 1.12, 1.0], 5), k=0.08)
    f.add(_limb([a + (b - a) * 0.06, a + (b - a) * 0.2], [1.36, 1.3], 3), k=0.05)
    f.add(Torus(a + (b - a) * 0.22, _n(b - a), 1.2, pick(0.26, 0.38)), k=0.05)
    _break(f, a + (b - a) * 0.03, a - b, 2.0, 75)
    wr = b + A(2.6, 0.8, 1.3)
    _plate_arm(f, b, wr, 0.92)
    d = _n(wr - b)
    s = _n(A(0, 0.3, 0.95) - d * (A(0, 0.3, 0.95) @ d))  # the blade
    c = wr + d * 1.15
    n = np.cross(d, s)
    M = np.stack([d, n, s], 1)
    f.add(Ellipsoid(c, (0.95, 0.85, 1.12), M), k=0.12)
    for i in range(4):
        z = 0.8 - 0.53 * i
        f.add(_limb([c + M @ A(-0.35, 0.75, z), c + M @ A(0.8, 0.7, z), c + M @ A(0.95, -0.5, z), c + M @ A(0.1, -0.85, z)], [pick(0.33, 0.42)] * 2, 4), k=0.04)
    f.add(Cone(c - s * 2.0, c + s * 1.5, pick(0.42, 0.55)), k=0.05)
    f.add(Sphere(c - s * 2.1, 0.72), k=0.06)
    f.add(_limb([c + s * 1.5 - n * 1.9 + s * 0.25, c + s * 1.45, c + s * 1.5 + n * 1.9 + s * 0.25], [pick(0.42, 0.52), pick(0.4, 0.52), pick(0.42, 0.52)], 4), k=0.05)
    L = Local(c + s * 4.0, M)
    t, w = pick(0.42, 0.56), 0.92

    def blade(X, Y, Z):  # a flat diamond, snapped off on the slant
        x, y, z = _loc(L, X, Y, Z)
        e = np.maximum(np.abs(x) - t * (1 - 0.35 * np.abs(y) / w) + pick(0.1, 0.0) * np.clip(1 - np.abs(y) / 0.22, 0, 1) * (z < 1.5), np.abs(y) - w)
        return np.maximum(np.maximum(e, -2.6 - z), z - 2.6 - 0.55 * y - 0.18 * np.sin(6 * y)) * 0.85
    f.add(Func(blade, L.c - 3.9, L.c + 3.9), k=0.06)


def build(seed=1312):
    global TOP
    rng = np.random.default_rng(seed)
    f = new_field(META["diam"], 28.5, 0.088)
    g = new_field(META["diam"], 28.5, 0.088)
    R = base_dims(META["diam"])[2]
    _ground(f, R, rng, seed)
    _knight(f)
    _relics(f)
    sp = Spine()
    g.add(sp.prim())
    _legs(g, f)
    _skull(g)
    _hide(g, sp, seed)
    for q in FEET:
        _foot(g, f, *q)
    _crest(g, sp)
    _face(g)
    TOP = float(g.surface_point(UP.p((0.9, -1.5, 1.0)), (0, 0, 1), 3.2)[2])
    merge(f, g, 0.05)
    _bitten_arm(f)
    f.d -= config.fdm_pick(0.02, 0.09)  # a hair of thickness for every tip and edge
    return finish(f, META["diam"], config.fdm_pick(0.011, 0.014))


def measure_height(m):
    """Top of the skull above the base top (horns and sword excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/basilisk.py",
#  "items": [
#   {"id": "detail:basilisk", "name": "Basilisk", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/basilisk.jpg", "hp": 52, "armor_class": 12, "challenge": 3.0, "stat_block": "Basilisk (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison"],
#     "environment": ["caves", "desert", "forest", "hills", "jungle", "mountain", "plane-of-earth", "ruins"],
#     "features": ["bulging eyes", "eight legs", "fangs", "horn crown", "keeled scales", "long tail", "spine crest"],
#     "gear": ["petrified knight", "petrified shield"],
#     "origin": ["greek", "roman"],
#     "pose": ["climbing over a crag and a petrified knight, his stone arm in its jaws"],
#     "race": ["basilisk"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "petrifying gaze"]}}
#  ]}
# ///
