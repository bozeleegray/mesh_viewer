"""Grootslang, Large, 50 mm base: the primordial elephant-serpent of South African legend that lairs in a
bottomless cave in the Richtersveld, hoarding diamonds and luring the greedy to their deaths. It pours out of
the cave mouth, throws one heavy loop round its hoard and rears over it, ears flared, mouth open, trunk raised
to trumpet. The rest of it is still inside the hill: the tail comes out of a second hole in the rock.

Built in one signed-distance field in the 50 mm frame, except the gems:
- Body and tail (`Hide`, a tube that knows its arc length and its angle round the spine): overlapping keeled
  diamond scales on the back and flanks, broad belly plates underneath, scales that shrink with the tail. Up
  the neck the scales give way to an elephant's creased hide.
- Head (`_head`): an African elephant's, with a domed crown, hollow temples, lidded eyes under heavy brows,
  swollen tusk sockets and a dropped lower jaw with a tongue; ringed trunk with two nostrils and two "fingers".
- Ears (`Ear`): thin sheets cut to an outline, cupped and rippled, with a rolled top edge, veins and torn hems.
- Cave (`Rock`): fractured, layered boulders with a tunnel bored through them for the body.
- Hoard (`_gem`): hulls, so the facets stay sharp: brilliant-cut diamonds and rough octahedra, heaped in the
  coil, spilling out in front of it and still set in the rock round the cave mouth.
- The last visitor: a skull, a pickaxe and a split sack of diamonds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType
from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates
from scipy.spatial import cKDTree
from skimage.draw import polygon2mask

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _basis, _n, _smoothstep, _tip
from detailed.undead import Tube, spline

META = {"name": "Grootslang", "diam": 50.0, "size": "L", "height": 31.0, "color": (128, 116, 100)}
TAGS = {"category": "monster", "race": "grootslang", "creature_type": "monstrosity", "role": "hoard guardian",
        "weapons": ["tusks", "bite", "constrict"], "gear": [], "armor": "none",
        "features": ["elephant head", "serpent body", "scales", "tusks", "trunk", "gems", "cave"],
        "pose": "coiled over a gem hoard, trunk raised trumpeting"}
HEAD_TOP = None
MOUTH = np.array([-9.0, 11.0])  # where the body leaves the cave
HOLE = np.array([9.6, 15.6])  # where the tail does

SIZE = 1.18  # of the head, over the size its parts are written in


def V(*p):
    return np.array(p, float)


def _taper(pts, rs, n=6):
    """Tube along a spline through pts, its radii interpolated from rs."""
    Q = spline(pts, n)
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs))


# ------------------------------------------------------------------ hide
class Path:
    """Densely sampled centre line with arc length s, radius r and a dorsal direction at every sample."""

    def __init__(self, pts, rs, back=None, step=0.05):
        Q = np.array(spline(pts, 30))
        k = np.linspace(0, len(pts) - 1, len(Q))
        L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
        self.s = np.arange(0, L[-1], step)
        idx = np.interp(self.s, L, k)
        self.q = np.stack([np.interp(self.s, L, Q[:, i]) for i in range(3)], 1)
        self.r = np.interp(idx, np.arange(len(rs)), rs)
        t = np.gradient(self.q, axis=0)
        self.t = t / np.linalg.norm(t, axis=1)[:, None]
        # dorsal side: up while it lies on the ground, turning towards `back` as it rears
        hint = np.tile(V(0, 0, 1), (len(pts), 1)) if back is None else np.array(back, float)
        hint = np.stack([np.interp(idx, np.arange(len(pts)), hint[:, i]) for i in range(3)], 1)
        o = hint - self.t * np.sum(hint * self.t, 1)[:, None]
        self.o = o / np.linalg.norm(o, axis=1)[:, None]
        self.b = np.cross(self.t, self.o)
        # arc length in units of the local radius, so that the scales shrink with the body
        self.u = np.concatenate([[0], np.cumsum(step / np.maximum(self.r, 0.3))[:-1]])


class Hide(Func):
    """Samples i0..i1 of a path as a tube with surface relief(s, u, theta, r); theta = 0 on the back."""

    def __init__(self, path, i0, i1, relief, amp):
        self.p, self.i0, self.i1, self.relief = path, i0, i1, relief
        self.tree = cKDTree(path.q[i0:i1])
        rm = path.r[i0:i1].max() + amp
        super().__init__(self._d, path.q[i0:i1].min(0) - rm, path.q[i0:i1].max(0) + rm)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = self.tree.query(P, workers=-1)
        i = i + self.i0
        p = self.p
        w = P - p.q[i]
        a = np.sum(w * p.t[i], 1)
        end = (i == self.i0) | (i == self.i1 - 1)
        x, y = np.sum(w * p.b[i], 1), np.sum(w * p.o[i], 1)
        rad = np.sqrt(x * x + y * y + np.where(end, a * a, 0.0))
        r = p.r[i]
        d = rad - r
        m = np.abs(d) < 1.0
        d[m] -= self.relief(p.s[i[m]], p.u[i[m]] + a[m] / np.maximum(r[m], 0.3), np.arctan2(x[m], y[m]), r[m])
        return d.reshape(X.shape)


def _tube_ops(path, relief, amp, k=0.0, chunk=8.0):
    """The path cut in overlapping pieces, so that each is evaluated in a small window."""
    n = max(1, int(round(path.s[-1] / chunk)))
    c = np.linspace(0, len(path.s), n + 1).astype(int)
    return [("add", Hide(path, a, min(b + 3, len(path.s)), relief, amp), k) for a, b in zip(c[:-1], c[1:])]


def _scales(u, th, n=20, amp=None):
    """Overlapping rhombic scales, n round the body, each lifted at its tail-side corner and keeled."""
    amp = amp or config.fdm_pick(0.22, 0.17)
    uu = u * n / (2 * math.pi) / 1.25
    v = th * n / (2 * math.pi)
    fa, fb = (uu + v) % 1.0, (uu - v) % 1.0
    e = np.minimum(np.minimum(fa, 1 - fa), np.minimum(fb, 1 - fb))
    lift = 1.0 - 0.5 * (fa + fb)
    keel = np.clip(1 - np.abs(fa - fb) / 0.22, 0, 1)
    return amp * _smoothstep(0.0, 0.2, e) * (0.45 + 0.75 * lift + 0.35 * keel) - 0.5 * amp


def _belly(u, amp=0.24):
    """Broad plates across the belly, each overlapping the next towards the tail."""
    f = (u / 0.36) % 1.0
    return amp * _smoothstep(0.0, 0.16, f) * (1.25 - 0.85 * f) - 0.35 * amp


def _creases(n1, n2, a, b, c):
    """A net of folds: the zero lines of two noises, cut in as grooves."""
    g1 = np.clip(1 - np.abs(n1(a, b, c)) / 0.24, 0, 1)
    g2 = np.clip(1 - np.abs(n2(a, b, c)) / 0.20, 0, 1)
    return -0.17 * g1 - 0.11 * g2


def _body_relief(seed, L):
    n1, n2, n3 = Noise3(1.0, seed), Noise3(0.75, seed + 1), Noise3(3.0, seed + 2)

    def fn(s, u, th, r):
        x, y = np.sin(th) * r, np.cos(th) * r
        belly = _smoothstep(2.12, 2.22, np.abs(th))
        snake = _scales(u, th) * (1 - belly) + _belly(u) * belly
        # vertebral ridge
        snake = snake + 0.22 * np.exp(-(th / 0.22) ** 2) * (1 - belly)
        hide = _creases(n1, n2, s * 1.5, x * 0.55, y * 0.55) + 0.05
        w = _smoothstep(L - 11.0, L - 5.5, s + 1.6 * n3(s, x, y)) * (1 - 0.85 * belly)
        return snake * (1 - w) + hide * w

    return fn


def _trunk_relief(seed):
    n1, n2 = Noise3(1.6, seed), Noise3(0.5, seed + 1)

    def fn(s, u, th, r):
        x, y = np.sin(th) * r, np.cos(th) * r
        w = s + 0.32 * n1(s, x, y)
        pitch = 0.72
        g = np.clip(1 - np.abs((w / pitch) % 1.0 - 0.5) / 0.24, 0, 1)
        top = 0.6 + 0.4 * np.cos(th)  # folds are deepest on the outer face
        under = np.exp(-((np.abs(th) - 2.45) / 0.3) ** 2) - 1.2 * np.exp(-((np.abs(th) - math.pi) / 0.45) ** 2)
        return -0.2 * g * top + 0.12 * r * 0.6 * under + 0.04 * n2(s, x, y)

    return fn


# ------------------------------------------------------------------ head
class Ear(Func):
    """One ear. Local axes: a outwards, b up, c forwards; `sheet` bends it and `t` is half its thickness."""
    OUT = [(-1.2, 2.6), (0.9, 4.9), (3.4, 6.0), (6.2, 5.5), (8.3, 3.6), (8.9, 1.0), (8.2, -1.4), (7.0, -3.4), (5.9, -5.6),
           (4.5, -7.2), (3.1, -6.4), (1.9, -4.3), (0.4, -2.9), (-1.2, -2.2)]
    CELL = 0.05

    def __init__(self, o, A, s, seed):
        self.o, self.A, self.s = o, A, s
        self.t = config.fdm_pick(0.34, 0.54)
        P = np.array(spline([V(*p, 0) for p in self.OUT + self.OUT[:1]], 12))[:, :2]
        rng = np.random.default_rng(seed)
        self.g0 = P.min(0) - 1.5
        shape = tuple(((P.max(0) + 1.5 - self.g0) / self.CELL).astype(int))
        mask = polygon2mask(shape, (P - self.g0) / self.CELL)
        whole = distance_transform_edt(~mask) - distance_transform_edt(mask)
        # torn hem: narrow wedges and a hole
        ga, gb = np.meshgrid(*[self.g0[k] + self.CELL * np.arange(shape[k]) for k in range(2)], indexing="ij")
        for (pa, pb), ang, dep, wid in (((8.9, 0.2), 186, 1.7, 0.62), ((7.4, -3.0), 150, 1.4, 0.5), ((5.4, -6.6), 108, 1.3, 0.45))[(0 if s > 0 else 1):]:
            ca, sa = math.cos(math.radians(ang)), math.sin(math.radians(ang))
            la, lb = (ga - pa) * ca + (gb - pb) * sa, -(ga - pa) * sa + (gb - pb) * ca
            mask &= ~((la < dep) & (la > -2) & (np.abs(lb) < wid * (1 - la / dep) * 0.8 + 0.05))
        if s < 0:
            mask &= np.hypot(ga - 6.7, gb - 2.7) > 0.5
        self.g = (distance_transform_edt(~mask) - distance_transform_edt(mask)) * self.CELL
        self.gw = whole * self.CELL
        self.wr = Noise2(1.1, seed)
        self.ph = rng.uniform(0, 6)
        # veins: fans from the root, drawn as a distance map
        vd = np.full(shape, 9.0)
        for ang in (62, 38, 14, -12, -38, -62):
            q = V(0.4, 0.4)
            for step in range(14):
                a2 = math.radians(ang + 14 * math.sin(step * 0.55 + ang))
                e = q + 0.55 * V(math.cos(a2), math.sin(a2))
                ab = e - q
                tt = np.clip(((ga - q[0]) * ab[0] + (gb - q[1]) * ab[1]) / (ab @ ab), 0, 1)
                vd = np.minimum(vd, np.hypot(ga - q[0] - ab[0] * tt, gb - q[1] - ab[1] * tt) + 0.012 * step)
                q = e
        self.v = vd
        rad = 12.0 * SIZE
        super().__init__(self._d, o - rad, o + rad)

    def sheet(self, a, b):
        """Forward offset: cupped towards the front, hem rippled, top edge leaning over."""
        q = np.clip(a / 8.5, 0, 1.2)
        return 1.5 * q ** 2 - 0.9 * np.sin(math.pi * np.clip(q, 0, 1)) + 0.55 * q * np.sin(b * 0.95 + self.ph * 0.1 + 0.6) \
            + 0.03 * np.maximum(b, 0) ** 2

    def _d(self, X, Y, Z):
        d = [(X - self.o[0]) / SIZE, (Y - self.o[1]) / SIZE, (Z - self.o[2]) / SIZE]
        a, b, c = [self.A[0, i] * d[0] + self.A[1, i] * d[1] + self.A[2, i] * d[2] for i in range(3)]
        a, b, c = np.broadcast_arrays(a, b, c)
        co = np.stack([(a - self.g0[0]) / self.CELL, (b - self.g0[1]) / self.CELL]).reshape(2, -1)
        out = map_coordinates(self.g, co, order=1, mode="nearest").reshape(a.shape)
        edge = map_coordinates(self.gw, co, order=1, mode="nearest").reshape(a.shape)
        vein = map_coordinates(self.v, co, order=1, mode="nearest").reshape(a.shape)
        z = c - self.sheet(a, b)
        t = self.t + 0.55 * np.exp(-np.maximum(a, 0) / 1.6)  # thick at the root
        t = t + 0.15 * np.clip(1 - vein / 0.34, 0, 1) + 0.05 * self.wr(a * 1.3, b * 0.8)
        d1 = smax((np.abs(z) - t) * 0.85, out, 0.3)
        # rolled edge along the top and the outside
        roll = smax(np.hypot(edge + 0.35, z - 0.25) - (self.t + 0.16 - 0.3 * np.clip((1.8 - b) / 3.6, 0, 1)), out, 0.1)
        return SIZE * np.where(b > -1.8, np.minimum(d1, np.where(a > 0.4, roll, 9.0)), d1)


def _head(c, M, seed):
    """Elephant head. Local frame: face towards -y, z up, c in the middle of the skull. Returns the skin ops,
    then the ops that go on after the skin has been creased."""
    L = Local(c, M, SIZE)
    T = lambda pts, rs, n=6: _taper([L.p(q) for q in pts], [SIZE * r for r in rs], n)
    skin = [("add", L.ell((0, 0.7, 0.7), (3.3, 3.4, 3.5)), 1.4), ("add", L.ell((0, -2.2, -0.2), (2.2, 2.0, 3.0)), 1.2),
            ("add", L.ell((0, -1.6, 2.6), (2.1, 1.7, 1.7)), 1.0)]
    hard = []
    for s in (-1, 1):
        skin += [("add", L.ell((s * 1.25, 0.2, 2.9), (1.8, 2.3, 1.7)), 0.7),  # crown
                 ("add", L.ell((s * 2.3, 0.0, -1.6), (1.3, 2.2, 2.2)), 1.0),  # jowl
                 ("sub", L.ell((s * 3.35, -1.5, 2.3), (0.9, 1.2, 1.3)), 0.9),  # hollow temple
                 ("add", T([(s * 1.3, -3.6, 1.75), (s * 2.3, -3.2, 1.65), (s * 3.0, -2.1, 1.15), (s * 3.3, -0.8, 0.2)], [0.5, 0.62, 0.62, 0.6]), 0.55),
                 ("add", T([(s * 1.35, -2.4, -0.9), (s * 1.75, -3.7, -1.9), (s * 2.05, -4.7, -2.6)], [1.35, 1.2, 1.05]), 0.7)]
    # open mouth between the tusks, then the jaw below it
    skin.append(("sub", T([(0, -0.6, -2.9), (0, -3.0, -3.5), (0, -5.4, -3.8)], [0.9, 1.25, 1.6]), 0.4))
    jaw = [(0, -0.2, -3.6), (0, -2.0, -4.9), (0, -3.6, -5.8), (0, -4.9, -6.0)]
    for s in (-1, 1):
        skin.append(("add", T([(s * 1.9, 0.4, -2.6), (s * 1.65, -1.6, -4.4), (s * 1.0, -3.4, -5.5), (s * 0.25, -4.7, -5.9)], [1.15, 0.85, 0.7, 0.6]), 0.55))
    skin.append(("add", T(jaw, [1.4, 1.0, 0.75, 0.6]), 0.4))
    hard.append(("add", T([(0, -0.8, -3.5), (0, -2.2, -4.2), (0, -3.4, -4.9), (0, -4.2, -5.0)], [0.9, 0.72, 0.62, 0.5]), 0.12))  # tongue
    for s in (-1, 1):
        e = V(s * 2.42, -3.12, 0.72)
        o = _n(V(s * 0.72, -0.68, -0.05))
        E = _basis(o, V(0, 0, 1))  # columns: along the eye, up, outwards
        Q = lambda a, b, d: e + E @ V(a, b, d)
        hard += [("sub", L.sphere(Q(0, 0, 0.35), 0.62), 0.2), ("add", L.sphere(Q(0, -0.02, -0.12), 0.56), 0.0),
                 ("sub", L.cone(Q(0, 0, 0.36), Q(0, 0, 0.7), 0.15), 0.03)]
        for up, rr in ((1, 0.24), (-1, 0.2)):  # lids
            arc = [Q(0.78 * math.cos(w), up * (0.46 if up > 0 else 0.42) * math.sin(w) + 0.02, 0.18 + 0.2 * math.sin(w)) for w in np.linspace(0, math.pi, 9)]
            hard.append(("add", Tube([L.p(q) for q in arc], [rr] * 9), 0.08))
        for j in (1, 2):  # bags under the eye
            arc = [Q((0.75 + 0.1 * j) * math.cos(w), -(0.5 + 0.34 * j) * math.sin(w) - 0.05, 0.05 + 0.1 * math.sin(w)) for w in np.linspace(0.4, math.pi - 0.4, 7)]
            hard.append(("add", Tube([L.p(q) for q in arc], [0.17] * 7), 0.14))
        # tusk, out of a fold of lip
        tk = [(s * 1.75, -3.6, -1.9), (s * 2.2, -5.5, -3.2), (s * 3.0, -8.0, -4.2), (s * 3.5, -10.6, -3.8), (s * 3.3, -12.8, -2.0), (s * 2.7, -13.9, 0.2)]
        hard += [("add", T(tk, [0.95, 0.92, 0.84, 0.72, 0.56, _tip(0.24)], 8), 0.0)]
        a, b = L.p(tk[1]), L.p(tk[2])
        d, B = _n(b - a), _basis(b - a, V(0, 0, 1))
        ring = [a - d * 0.35 + SIZE * B @ V(math.cos(w), math.sin(w), 0) for w in np.linspace(0, 2 * math.pi, 15)]
        hard.append(("add", Tube(ring, [0.3] * 15), 0.16))
    return L, skin, hard


def _trunk(L, seed):
    pts = [(0, -1.9, 1.2), (0, -3.6, 0.6), (0, -5.6, -0.7), (0, -7.8, -0.9), (0, -9.6, 0.6), (0, -10.1, 3.2), (0, -9.4, 5.9), (0.1, -9.3, 8.0), (0.5, -10.7, 9.6), (0.8, -12.3, 9.5)]
    back = [L.R @ V(*q) for q in ((0, -0.6, 1), (0, -0.4, 1), (0, 0.1, 1), (0, 0.6, 1), (0, 1, 0.6), (0, 1, 0), (0, 1, 0), (0, 1, 0.5), (0, 0.5, 1), (0, 0.1, 1))]
    # the outer face of the trunk is its front, which turns under where it curls up
    back = [b if i < 3 else -_n(b) for i, b in enumerate(back)]
    back[2] = L.R @ V(0.6, -0.5, 0.5)
    back[3] = L.R @ V(0.6, -0.5, -0.6)
    path = Path([L.p(q) for q in pts], [SIZE * r for r in (1.95, 1.95, 1.75, 1.55, 1.4, 1.25, 1.1, 0.96, 0.86, 0.86)], back)
    ops = _tube_ops(path, _trunk_relief(seed), 0.35, 0.0, 6.0)
    ops[0] = (ops[0][0], ops[0][1], 0.7)
    q, t, o = path.q[-1], path.t[-1], L.R @ V(0, 0, 1)
    side = _n(np.cross(t, o))
    ops += [("add", Cone(q - t * 0.2, q + t * 0.25, 1.0, 1.02), 0.2)]
    for sg, l in ((1, 0.35), (-1, 0.1)):  # the two fingers of an African elephant's trunk
        ops.append(("add", Cone(q + o * sg * 0.62, q + t * (0.7 + l) + o * sg * 0.5, 0.45, config.r_feature(0.3)), 0.25))
        ops.append(("sub", Cone(q + side * sg * 0.42 + t * 0.6, q + side * sg * 0.4 + t * 1.6, 0.3, 0.36), 0.08))
    return ops


# ------------------------------------------------------------------ rock
class Rock(Func):
    """Fractured boulder: random planes round an ellipsoid, shared tilted bedding, rough faces."""

    def __init__(self, c, radii, seed, noise, planes=17):
        rng = np.random.default_rng(seed)
        self.c, self.rad = V(*c), V(*radii)
        i = np.arange(planes) + 0.5
        ph, th = np.arccos(1 - 2 * i / planes), math.pi * (1 + 5 ** 0.5) * i + rng.uniform(0, 6)
        N = np.stack([np.sin(ph) * np.cos(th), np.sin(ph) * np.sin(th), np.cos(ph)], 1) + rng.normal(0, 0.16, (planes, 3))
        self.N = N / np.linalg.norm(N, axis=1)[:, None]
        self.off = rng.uniform(0.76, 1.0, planes)
        self.n1, self.n2 = noise
        super().__init__(self._d, self.c - self.rad * 1.25 - 0.4, self.c + self.rad * 1.25 + 0.4)

    def _d(self, X, Y, Z):
        x, y, z = [(q - self.c[k]) / self.rad[k] for k, q in enumerate((X, Y, Z))]
        m = float(self.rad.min())
        d = None
        for n, o in zip(self.N, self.off):
            v = (n[0] * x + n[1] * y + n[2] * z - o) / math.sqrt(float(np.sum((n / self.rad) ** 2)))
            d = v if d is None else smax(d, v, 0.05 * m)
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        near = np.abs(d) < 1.2
        x, y, z = X[near], Y[near], Z[near]
        w1, w2 = self.n1(x, y, z), self.n2(x, y, z)
        # bedding: ledges of uneven depth, dipping to one side
        h = (z + 0.22 * x + 0.10 * y + 0.5 * w1) / 1.9
        f = h % 1.0
        ledge = 0.24 * f - 0.24 * np.clip(1 - np.minimum(f, 1 - f) / 0.10, 0, 1)
        crack = 0.20 * np.clip(1 - np.abs(w1) / 0.07, 0, 1)
        d = np.array(d)
        d[near] -= ledge - crack + 0.13 * w2 - 0.1
        return d


# ------------------------------------------------------------------ props
def _gem(c, r, M, rough):
    """Diamond as a convex hull: brilliant cut (table, crown, girdle, culet), or a rough octahedron."""
    if rough:
        P = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1.1), (0, 0, -1.1)]
    else:
        P = [(0, 0, -1.0)]
        for i in range(6):
            a = math.pi / 3 * i
            P += [(math.cos(a), math.sin(a), z) for z in (-0.05, 0.05)]
            P.append((0.5 * math.cos(a), 0.5 * math.sin(a), 0.56))
    P = np.array(P) * r @ np.asarray(M).T + c
    return Manifold.hull_points([tuple(map(float, p)) for p in P])


def _skull(c, M, s):
    L = Local(c, M, s)
    ops = [("add", L.ell((0, 0.25, 1.1), (0.95, 1.2, 1.0)), 0), ("add", L.ell((0, -0.65, 0.45), (0.66, 0.55, 0.75)), 0.3),
           ("add", L.cone((-0.55, -0.8, 1.05), (0.55, -0.8, 1.05), 0.27), 0.15)]
    for sx in (-1, 1):
        ops += [("add", L.cone((sx * 0.5, -0.85, 0.45), (sx * 0.95, 0.0, 0.5), 0.2), 0.12),
                ("sub", L.sphere((sx * 0.40, -1.17, 0.72), 0.31), 0.05)]
    ops.append(("sub", L.cone((0, -1.3, 0.42), (0, -1.3, 0.22), 0.13, 0.19), 0.03))
    for i in range(-2, 3):
        ops.append(("sub", L.cone((i * 0.2 + 0.1, -1.3 + 0.05 * abs(i), 0.03), (i * 0.2 + 0.1, -1.25 + 0.05 * abs(i), -0.35), 0.05), 0.02))
    return ops


def _pickaxe(a, b, n):
    """Haft from a (butt) to b (head); n is the direction of the points."""
    d = _n(b - a)
    n = _n(n - d * (n @ d))
    rh = config.r_haft(0.45)
    ops = [("add", Cone(a, b + d * 0.5, rh, rh * 1.1), 0.05), ("add", Cone(b - d * 0.35, b + d * 0.3, 0.8, 0.8), 0.08)]
    for s in (-1, 1):
        ops.append(("add", _taper([b, b + n * s * 1.8 - d * 0.12, b + n * s * 3.7 - d * 0.95], [0.66, 0.55, _tip(0.25)]), 0.1))
    return ops


def _sack(c, yaw):
    """Split canvas sack lying on its side, its mouth open towards -y local."""
    M = rot_matrix(0, 0, yaw)
    L = Local(c, M)
    ops = [("add", L.ell((0, 0.6, 1.1), (1.9, 2.2, 1.35)), 0), ("add", L.ell((0.2, -1.2, 0.9), (1.25, 1.3, 0.95)), 0.5)]
    for i in range(9):
        w = 2 * math.pi * i / 9
        ops.append(("add", L.cone((1.0 * math.cos(w), -1.9, 0.95 + 0.72 * math.sin(w)), (1.55 * math.cos(w), -3.0, 0.98 + 1.05 * math.sin(w)), 0.45, 0.42), 0.3))
        ops.append(("sub", _taper([L.p((1.15 * math.cos(w), -1.6, 0.9 + 0.9 * math.sin(w))), L.p((1.75 * math.cos(w + 0.1), -0.3, 1.05 + 1.25 * math.sin(w + 0.1))), L.p((1.95 * math.cos(w + 0.2), 0.9, 1.1 + 1.4 * math.sin(w + 0.2)))], [0.17, 0.14, 0.05]), 0.12))
    ops.append(("sub", L.cone((0.1, -1.7, 0.95), (0, -3.6, 1.0), 0.6, 0.95), 0.1))
    ring = [L.p((1.12 * math.cos(w), -1.85, 0.93 + 0.84 * math.sin(w))) for w in np.linspace(0, 2 * math.pi, 13)]
    ops.append(("add", Tube(ring, [0.26] * 13), 0.06))
    return ops


HEAPS = ((1.0, -17.6, 8.0, 3.6, 1.7), (-8.5, -2.0, 4.0, 5.5, 2.6), (5.5, 1.5, 5.5, 4.5, 2.2))


def _heap(x, y):
    """Height of the piled-up hoard above the base top."""
    h = 0.0
    for cx, cy, a, b, t in HEAPS:
        q = ((x - cx) / a) ** 2 + ((y - cy) / b) ** 2
        h = np.maximum(h, t * np.clip(1 - q, 0, 1) ** 0.7)
    return h


def build(seed=2047):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    r_out = R_top - 0.35
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 42.0), config.vox(0.125))

    # ---- course of the body: out of the cave, one loop round the base, then up
    up, bk = (0, 0, 1), (0, 1, 0.25)
    course = [((-3.0, 16.0, 4.6), 3.0, up), ((MOUTH[0], MOUTH[1], 4.2), 3.2, up), ((-14.0, 5.6, 3.3), 3.4, up), ((-16.2, -1.4, 3.0), 3.5, up),
              ((-12.6, -8.4, 3.0), 3.6, up), ((-4.6, -11.6, 3.05), 3.7, up), ((4.6, -11.2, 3.1), 3.75, up), ((12.6, -7.2, 3.1), 3.8, up),
              ((15.4, 0.6, 3.1), 3.8, up), ((10.8, 7.2, 3.3), 3.8, up), ((3.0, 8.2, 4.3), 3.75, up), ((-3.4, 4.6, 6.2), 3.7, (0.2, 0.3, 1)),
              ((-4.2, -1.4, 8.7), 3.45, (-0.8, 0.3, 0.9)), ((0.4, -3.2, 11.8), 3.2, (-0.2, -0.3, 1)), ((3.4, 0.4, 14.8), 2.95, (0.9, 0.6, 0.4)), ((2.2, 2.6, 18.6), 2.75, (0.4, 1, 0.2)),
              ((0.4, 1.4, 22.4), 2.6, bk), ((0.0, -1.2, 25.2), 2.5, bk)]
    path = Path([V(x, y, H + z) for (x, y, z), _r, _b in course], [r for _p, r, _b in course], [b for _p, _r, b in course])
    body = _tube_ops(path, _body_relief(seed, path.s[-1]), 0.45)
    tail = [((3.0, 15.8, 5.0), 2.5), ((HOLE[0], HOLE[1], 6.0), 2.2), ((14.4, 14.6, 4.4), 1.95), ((17.8, 10.6, 1.7), 1.65), ((20.2, 5.4, 1.15), 1.35),
            ((21.4, -0.6, 0.95), 1.1), ((20.6, -6.4, 0.85), 0.9), ((17.6, -11.2, 0.8), 0.72), ((14.6, -13.4, 0.9), 0.58), ((13.8, -15.6, 0.8), 0.45), ((15.6, -16.4, 0.75), config.r_feature(0.32))]
    tpath = Path([V(x, y, H + z) for (x, y, z), _r in tail], [r for _p, r in tail])
    trel = lambda s, u, th, r: (_scales(u, th, 16) + 0.12 * np.exp(-(th / 0.25) ** 2)) * np.clip(r / 2.1, 0.3, 1.0)
    tail = _tube_ops(tpath, trel, 0.4)

    # ---- cave
    noise = (Noise3(3.2, seed + 11), Noise3(0.8, seed + 12))
    rocks = [((-1.0, 16.8, H + 2.0), (8.0, 4.8, 8.0)), ((-15.0, 11.8, H + 2.2), (3.6, 4.6, 8.2)), ((-9.0, 15.6, H + 4.0), (6.4, 4.6, 9.8)),
             ((-8.8, 13.0, H + 10.2), (6.6, 4.0, 3.4)), ((-1.2, 14.4, H + 2.0), (3.6, 3.6, 8.2)), ((6.2, 16.0, H + 1.0), (6.0, 4.4, 11.4)),
             ((12.6, 14.8, H + 0.4), (3.8, 3.4, 4.4)), ((-12.8, 14.4, H + 11.6), (3.0, 2.6, 2.6)), ((-18.6, 7.2, H + 0.2), (2.2, 2.4, 2.6)),
             ((5.0, 13.2, H + 0.2), (2.6, 2.0, 3.4))]
    f.apply_ops([("add", Rock(c, r, seed + 20 + i, noise), 0.0) for i, (c, r) in enumerate(rocks)])
    # keep the back of the crag rough where it meets the edge of the base
    X, Y, Z = f.grid()
    rim = np.sqrt(X ** 2 + Y ** 2)
    m = np.nonzero((np.broadcast_to(rim, f.d.shape) > r_out - 2.6) & (f.d < 0.5))
    P = [f.lo[k] + f.h * m[k] for k in range(3)]
    edge = np.hypot(P[0], P[1]) - (r_out - 0.9 + 0.8 * noise[0](*P) - 0.12 * (P[2] - H) + 0.15 * noise[1](*P))
    f.d[m] = np.maximum(f.d[m], edge).astype(np.float32)
    bore = [path.q[i] + V(0, 0, 0.7) for i in range(50, int(len(path.s) * 0.14), 25)]
    f.sub(Tube(bore, np.linspace(4.0, 5.0, len(bore))), 0.3)
    bore = [tpath.q[i] + V(0, 0, 0.2) for i in range(95, int(len(tpath.s) * 0.36), 20)]
    f.sub(Tube(bore, np.linspace(2.5, 2.75, len(bore))), 0.25)
    lintel = np.array([f.surface_point(V(*o), V(*d)) if f.sample([o])[0] < 0 else (np.nan,) * 3 for o, d in
                       (((x, 13.8, H + z), (dx, -1, dz)) for x, z, dx, dz in
                        ((-13.6, 9.6, -0.3, 0.2), (-10.6, 10.6, 0, 0.3), (-7.2, 10.4, 0.1, 0.3), (-4.6, 9.4, 0.2, 0.1), (-15.6, 6.4, -0.1, 0), (-1.6, 6.0, 0.1, 0.2), (0.6, 4.0, 0.2, 0.3)))], float)

    # ---- the hoard's bed, then the beast on top
    bed = Noise2(1.3, seed + 5)
    f.add(Func(lambda X, Y, Z: (Z - H - _heap(X, Y) * (1 + 0.14 * bed(X, Y)) + 0.25) * 0.7, V(-R_top, -R_top, H - 1), V(R_top, 8, H + 3.2)), 0.0)
    f.apply_ops(body + tail)
    hc = path.q[-1] + V(0, -1.9, 0.6)
    Mh = rot_matrix(0, 0, -5) @ rot_matrix(-6, 0, 0)
    L, skin, hard = _head(hc, Mh, seed)
    f.apply_ops(skin)
    # creased skin on the head (the neck below has its own)
    i0, i1 = f._window(hc - V(6.5, 7.5, 8.8), hc + V(6.5, 6.0, 7.5))
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    sub = f.d[sl]
    near = np.nonzero(np.abs(sub) < 0.6)
    P = np.stack([f.lo[k] + f.h * (near[k] + i0[k]) for k in range(3)], 1)
    q = (P - hc) @ Mh / SIZE
    fade = _smoothstep(-7.0, -5.0, q[:, 2]) * (1 - _smoothstep(3.6, 5.2, q[:, 1]))
    sub[near] -= (fade * (_creases(Noise3(1.0, seed + 31), Noise3(0.7, seed + 32), q[:, 0] * 0.7, q[:, 1] * 0.8, q[:, 2] * 1.3) + 0.04)).astype(np.float32)
    f.apply_ops(_trunk(L, seed + 40) + hard)
    for s in (-1, 1):
        out = Mh @ _n(V(s * 0.90, 0.42, 0.06))
        fw = Mh @ _n(V(s * 0.42, -0.90, 0.10))
        upv = _n(np.cross(fw, out)) * s * -1.0
        upv = upv if upv[2] > 0 else -upv
        f.add(Ear(L.p((s * 2.9, 0.9, 1.0)), np.stack([out, upv, fw], 1), s, seed + 50 + s), 0.55)
    HEAD_TOP = float(L.p((0, 0.2, 4.6))[2] - H)

    # ---- the last visitor
    ops = _skull(V(10.4, -17.4, H + 0.1), rot_matrix(0, 0, 24) @ rot_matrix(-8, 14, 0), 1.35)
    ops += _pickaxe(V(-7.6, -20.4, H + 0.3), V(-9.6, -13.6, H + 6.7), V(1, 0.35, 0))
    ops += _sack(V(-13.6, -15.2, H - 0.1), 38)
    for (x, y, a, l) in ((13.0, -18.0, 60, 3.4), (7.4, -20.6, -15, 3.0)):  # long bones
        d = V(math.cos(math.radians(a)), math.sin(math.radians(a)), 0) * l / 2
        c, rb = V(x, y, H + 0.55), config.r_feature(0.36)
        w = _n(np.cross(d, V(0, 0, 1))) * 0.3
        ops.append(("add", Cone(c - d, c + d, rb, rb), 0.0))
        ops += [("add", Sphere(c + e * d + g * w, rb * 1.3), 0.1) for e in (-1, 1) for g in (-1, 1)]
    for _ in range(26):  # rubble
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(17.5, 22.6)
        x, y, r = rr * math.cos(a), rr * math.sin(a), rng.uniform(0.45, 0.95)
        ops.append(("add", Rock((x, y, H + 0.15 * r), (r * 1.2, r, r * 0.8), int(rng.integers(1 << 30)), noise, 11), 0.0))
    f.apply_ops(ops)

    X, Y, Z = f.grid()
    # take the voxel steps off the scale edges and ledges
    f.d = gaussian_filter(np.clip(f.d, -1.5, 1.5), config.fdm_pick(0.6, 0.8), truncate=2.5)
    if config.FDM:
        f.d -= 0.06
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - r_out).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    fig = f.to_manifold().simplify(config.vox(0.012))

    # ---- diamonds: seated on whatever is under them, bigger ones first
    gems, taken = [], []

    def seat(x, y, r):
        if math.hypot(x, y) + r > r_out or any(math.hypot(x - a, y - b) < 0.72 * (r + c) for a, b, c in taken):
            return
        z = H + float(_heap(x, y)) - 0.1
        if f.sample([(x, y, z + 1.1 * r + 0.5)])[0] < 0.1:  # under the coils
            return
        taken.append((x, y, r))
        rough = rng.random() < 0.5
        M = rot_matrix(rng.uniform(-50, 50), rng.uniform(-50, 50), rng.uniform(0, 90))
        gems.append(_gem(V(x, y, z + r * 0.23), r, M, rough))

    for r0, r1, n in ((1.7, 2.1, 60), (1.2, 1.6, 260), (0.85, 1.1, 700)):
        for _ in range(n):
            cx, cy, a, b, _t = HEAPS[int(rng.integers(3))]
            w, q = rng.uniform(0, 2 * math.pi), 1.12 * math.sqrt(rng.random())
            seat(cx + a * q * math.cos(w), cy + b * q * math.sin(w), rng.uniform(r0, r1))
    for x, y, r in ((-11.4, -18.6, 1.0), (-10.2, -17.4, 0.9), (-10.0, -19.6, 1.1), (15.8, -13.2, 0.9)):
        seat(x, y, r)
    for p in lintel:  # still in the rock round the cave mouth
        if np.isfinite(p).all():
            gems.append(_gem(p + V(0, 0.25, 0), rng.uniform(0.95, 1.35), rot_matrix(*rng.uniform(-40, 40, 3)), True))
    base, _ = textured_base(D, "rocky", seed=seed)
    m = Manifold.batch_boolean([base, fig] + gems, OpType.Add)
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in sorted(parts, key=lambda q: -q.volume())[1:8]])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grootslang.py",
#  "items": [
#   {"id": "detail:grootslang", "name": "Grootslang", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/grootslang.jpg", "hp_note": "Cryptid", "engraved": "Cryptid",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "desert"],
#     "features": ["cave", "elephant head", "gems", "scales", "serpent body", "trunk", "tusks"],
#     "origin": ["african"],
#     "pose": ["coiled over a gem hoard, trunk raised trumpeting"],
#     "race": ["grootslang"],
#     "region": ["south african"],
#     "role": ["hoard guardian"],
#     "weapons": ["bite", "constrict", "tusks"]}}
#  ]}
# ///
