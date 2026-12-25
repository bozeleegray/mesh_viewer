"""Darkmantle, Small, 25 mm base: a cave hunter flung open like an umbrella, beak and suckers towards its prey, clinging
to a broken stone spire. Folded up, its mantle passes for a stalactite.

Detail pass:
- Pose: the webbed arms spread round a mouth that faces the viewer, the upper ones curling in, the lower ones wound
  down the spire. It was a plain cone squatting on a smooth boulder.
- Mantle (`Swept`): ribs of flowstone, growth bands and a drip-stone point, with a pair of side fins.
- Arms: two rows of dished suckers that shrink towards the tips.
- Webbing (`Sheet`): billowed skin with folds, veins, a hem and a scalloped edge.
- Face: heavy-lidded eyes with bar pupils over the rim, a hooked beak in a ring of folded lips.
- Base: the spire, stalagmites with lapped drip rings, a pool rippling under a falling drop, a dropped torch still
  burning, mushrooms and stones.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.membrane import polyline
from detailed.undead import HardUnion, Tube, spline

META = {"name": "Darkmantle", "diam": 25.0, "size": "S", "height": 23.3, "color": (96, 92, 112)}
TAGS = {"category": "monster", "race": "darkmantle", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["beak", "tentacles"], "gear": ["stone spire", "stalagmites", "torch", "mushrooms"], "armor": "none",
        "features": ["beak", "webbed tentacles", "suckers", "stalactite mantle"], "pose": "flared open, clinging to a spire"}


def _step(a, b, x):
    q = np.clip((x - a) / (b - a), 0, 1)
    return q * q * (3 - 2 * q)


def _limb(pts, rs, n=5):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class Swept(Func):
    """Round body swept through pts with radii rs. relief(t, s, phi, r, q) returns a height added to the surface at
    the place t (0..1) and s (mm) along the spine and the angle phi round it (0 at the back, +-pi at the belly)."""

    def __init__(self, pts, rs, relief, back=(0, 0, 1.0), amp=0.4):
        P = np.array(spline([np.asarray(p, float) for p in pts], 14))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.s = np.linspace(0, s[-1], max(10, int(s[-1] / 0.1)))
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        k = np.linspace(0, 1, len(P))
        r = np.interp(self.s, s, np.interp(k, np.linspace(0, 1, len(rs)), rs))
        ker = np.hanning(17)
        self.r = np.convolve(np.pad(r, 8, mode="edge"), ker / ker.sum(), mode="valid")
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = np.asarray(back, float) - self.T * (self.T @ np.asarray(back, float))[:, None]
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.U)
        self.tree, self.relief = cKDTree(self.P), relief
        m = self.r.max() + amp + 0.3
        super().__init__(self._d, self.P.min(0) - m, self.P.max(0) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        Q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, j = self.tree.query(Q)
        d = dist - self.r[j]
        m = np.abs(d) < 0.9
        if m.any():
            q, i = Q[m], j[m]
            v = q - self.P[i]
            phi = np.arctan2(np.einsum("ij,ij->i", v, self.S[i]), np.einsum("ij,ij->i", v, self.U[i]))
            sv = self.s[i] + np.einsum("ij,ij->i", v, self.T[i])
            d[m] -= self.relief(sv / self.s[-1], sv, phi, self.r[i], q)
        return d.reshape(X.shape) * 0.82


class Sheet(Func):
    """Skin stretched between the edge curves A and B (functions of u, 0..1), billowed by sag towards hint, its free
    edge cut in a scallop. The surface is a dense cloud of points, each with its own half-thickness, so veins and
    folds are simply thicker lines in it."""

    def __init__(self, A, B, th, sag=0.0, hint=(0, 1.0, 0), scallop=0.0, seed=0):
        a, b = np.array([A(u) for u in np.linspace(0, 1, 60)]), np.array([B(u) for u in np.linspace(0, 1, 60)])
        L = max(np.linalg.norm(np.diff(a, axis=0), axis=1).sum(), np.linalg.norm(np.diff(b, axis=0), axis=1).sum())
        W = np.linalg.norm(a - b, axis=1).max()
        nu, nv = int(L / 0.12) + 2, int(W / 0.12) + 2
        U, V = np.meshgrid(np.linspace(0, 1, nu), np.linspace(0, 1, nv), indexing="ij")
        uu = U * (1 - scallop * np.sin(np.pi * V) ** 0.7)
        g = np.linspace(0, 1, 60)
        PA = np.stack([np.interp(uu, g, a[:, i]) for i in range(3)], -1)
        PB = np.stack([np.interp(uu, g, b[:, i]) for i in range(3)], -1)
        n = _n(np.cross(a[35] - a[0], b[35] - a[0]))
        n = -n if n @ np.asarray(hint, float) < 0 else n
        P = PA * (1 - V[..., None]) + PB * V[..., None] + n * (sag * np.sin(np.pi * V) * np.sin(0.5 * np.pi * np.minimum(1, uu * 1.3)))[..., None]
        w = np.linalg.norm(PA - PB, axis=-1)
        rng = np.random.default_rng(seed)
        t = np.full(U.shape, th)
        t += 0.055 * np.sin(2 * np.pi * V * np.maximum(w, 0.5) / 0.95 + 2.0 * np.sin(4 * uu)) * _step(0.6, 1.6, w)  # tension folds
        for _ in range(3):  # wandering veins
            v0, k = rng.uniform(0.2, 0.8), rng.uniform(-0.25, 0.25)
            c = v0 + k * uu + 0.05 * np.sin(9 * uu + v0 * 20)
            t += 0.10 * np.exp(-((V - c) * w / 0.16) ** 2) * _step(0.12, 0.3, uu)
        t += 0.12 * _step(1 - 0.5 / L, 1.0, U)  # rolled hem
        self.tree, self.t = cKDTree(P.reshape(-1, 3)), t.ravel()
        m = t.max() + 0.2
        super().__init__(self._d, P.reshape(-1, 3).min(0) - m, P.reshape(-1, 3).max(0) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d, j = self.tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=2.0)
        far = ~np.isfinite(d)
        d[far], j[far] = 2.0, 0
        return (d - self.t[j]).reshape(X.shape)


# ------------------------------------------------------------------ the creature
def _bend(pts, n=14):
    return np.array(spline([np.asarray(p, float) for p in pts], n))


class _Arms:
    """The umbrella: a hub with its mouth facing out along `ax`, and eight arms round it. Angles run from the top."""

    def __init__(self, H):
        self.hub = np.array([0.0, -0.4, H + 10.6])
        self.ax = _n((0, -0.93, -0.36))
        self.e1 = _n(np.array([0, 0, 1.0]) - self.ax * self.ax[2])
        self.e2 = np.cross(self.e1, self.ax)
        if self.e2[0] < 0:
            self.e2 = -self.e2
        P = self.at
        W = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
        self.paths = {}
        for sx in (-1, 1):
            k = 0.45 if sx > 0 else 0.0  # the two sides are not mirror images
            self.paths[sx * 38] = _bend([P(sx * 38, 1.3, 0.2), P(sx * 42, 3.8, 0.5), P(sx * 45, 6.8, 1.0 + k), P(sx * 46, 9.0, 2.4 + k), P(sx * 40, 9.9, 4.2)])
            self.paths[sx * 78] = _bend([P(sx * 78, 1.3, 0.2), P(sx * 80, 3.9, 0.6), P(sx * 82, 6.8, 1.4), P(sx * 81 + 4 * k, 9.3, 2.6), P(sx * 74, 10.4 - k, 4.0)])
            self.paths[sx * 120] = _bend([P(sx * 120, 1.3, 0.2), P(sx * 119, 3.6, 0.9), P(sx * 117, 6.2, 2.2), P(sx * 113, 8.2, 3.4 - k), W(sx * 9.2, -5.6 - k, 4.6)])
            self.paths[sx * 160] = _bend([P(sx * 160, 1.3, 0.2), P(sx * 158, 3.2, 1.0), W(sx * 2.9, -3.2, 5.4), W(sx * 3.4, -2.8 + k, 2.9), W(sx * 4.8, -4.4, 1.2), W(sx * 6.4, -4.4 - k, 1.0)])

    def at(self, deg, rho, h):
        a = math.radians(deg)
        return self.hub + (self.e1 * math.cos(a) + self.e2 * math.sin(a)) * rho + self.ax * h


def _arms(ops, arms, H):
    """Arms, webbing and suckers. Returns the suckers, which go on last."""
    late = []
    tip = config.fdm_pick(0.32, 0.55)
    order = [38, 78, 120, 160, -160, -120, -78, -38]
    for a in order:
        Q = arms.paths[a]
        k = np.linspace(0, 1, len(Q))
        r = np.maximum(1.08 - 0.86 * k ** 0.8, tip)
        for i in range(0, len(Q) - 1, 8):
            ops.add(Tube(Q[i:i + 9], r[i:i + 9], exact=True), 0.25 if i == 0 else 0.04)
        # two staggered rows of suckers on the inner face
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
        x, j = 1.3, 0
        while x < s[-1] - 0.35:
            i = int(np.clip(np.searchsorted(s, x), 1, len(Q) - 2))
            t = _n(Q[i + 1] - Q[i - 1])
            inn = arms.ax * 1.0 - _n(Q[i] - arms.hub) * 0.25
            inn = _n(inn - t * (inn @ t))
            sd = np.cross(t, inn)
            d = _n(inn + sd * (0.62 if j % 2 else -0.62))
            q = max(0.60 * r[i], config.fdm_pick(0.27, 0.46))
            late.append((Q[i] + d * r[i] * 0.92, d, q))
            x += q * config.fdm_pick(1.75, 2.1)
            j += 1
    th = config.fdm_pick(0.40, 0.58)
    for i in range(7):
        a, b = order[i], order[i + 1]
        if (a, b) == (160, -160):
            f = 0.30
        else:
            f = 0.66 if 160 not in (abs(a), abs(b)) else 0.52
        A, B = arms.paths[a], arms.paths[b]
        cut = lambda Q: polyline(np.vstack([arms.hub + arms.ax * 0.2, Q[:max(4, int(len(Q) * f))]]))  # noqa: E731
        ops.add(Sheet(cut(A), cut(B), th, 0.75, -arms.ax, 0.22, 40 + i), 0.12)
    return late


def _mantle(ops, det, arms, H, seed):
    """Mantle: a stalactite. Runs of flowstone down its length, growth bands and hanging drips."""
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    n1, n2 = Noise3(1.5, seed), Noise3(0.5, seed + 1)

    def stone(t, s, phi, r, q):
        a = n1(*(q * (1, 1, 0.45)).T)
        run = np.abs(np.sin(3.5 * phi + 1.5 * a))  # flowstone ribs
        band = 0.5 + 0.5 * np.sin(4.2 * s + 1.6 * np.sin(2 * phi) + 1.2 * a)
        fade = _step(0.10, 0.25, t)
        return (0.32 * run ** 1.5 - 0.13 + 0.13 * band ** 3) * np.clip(r / 1.6, 0.3, 1.1) * fade + 0.05 * n2(*q.T)
    ops.add(Swept([arms.hub - arms.ax * 0.2, V(0, 1.2, 11.7), V(0, 2.7, 13.6), V(0.1, 3.9, 16.2), V(0.35, 4.6, 18.8), V(0.3, 4.9, 21.0), V(0.0, 4.7, 22.8)],
                  [2.1, 2.75, 3.0, 2.35, 1.4, 0.8, config.fdm_pick(0.36, 0.55)], stone, back=(0, 1.0, 0.3)), 0.35)
    for sx in (-1, 1):  # side fins, laid back along the mantle
        M = np.array([sx, 1, 1])
        A = polyline(_bend([V(1.6, 3.4, 15.0) * M, V(3.1, 4.4, 16.4) * M, V(3.9, 5.7, 19.2) * M]))
        B = polyline(_bend([V(1.6, 3.4, 15.0) * M, V(1.6, 4.4, 17.6) * M, V(1.0, 5.0, 20.2) * M]))
        ops.add(Sheet(A, B, config.fdm_pick(0.44, 0.6), 0.3, (0, 1, 0), 0.2, 60 + sx), 0.2)
        ops.add(Tube(_bend([V(1.6, 3.4, 15.0) * M, V(3.1, 4.4, 16.4) * M, V(3.9, 5.7, 19.2) * M]), np.linspace(0.62, config.fdm_pick(0.36, 0.55), 29), exact=True), 0.1)


def _face(f, arms, H):
    """Eyes over the rim of the umbrella, and the beak in its ring of lips at the hub."""
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    ops = OpList()
    for sx in (-1, 1):
        c = V(sx * 1.55, -0.75, 13.4)
        d = _n((sx * 0.42, -1.0, 0.18))
        M = _basis(d, (0, 0, 1.0))
        ops.add(Ellipsoid(c - d * 0.35, (1.2, 1.2, 1.15)), 0.45)
        ops.sub(Sphere(c + d * 0.85, 0.72), 0.12)
        ops.add(Sphere(c + d * 0.28, 0.82), 0.03)
        rr = config.fdm_pick(0.27, 0.42)
        L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731,B023
        ops.add(_limb([L(-1.0, 0.05, 0.45), L(-0.55, 0.72, 0.75), L(0.25, 0.85, 0.75), L(1.0, 0.25, 0.4)], [rr, rr * 1.7, rr * 1.7, rr]), 0.1)  # heavy upper lid
        ops.add(_limb([L(-0.95, -0.1, 0.5), L(-0.3, -0.78, 0.72), L(0.55, -0.72, 0.68), L(1.0, 0.1, 0.4)], [rr, rr, rr, rr]), 0.08)
        if not config.FDM:
            ops.sub(HardUnion([Ellipsoid(L(x, -0.02, 1.08), (0.16, 0.15 - 0.09 * abs(x), 0.2), M) for x in (-0.4, -0.2, 0, 0.2, 0.4)]), 0.03)  # bar pupil
    h, a = arms.hub, arms.ax
    ops.sub(Ellipsoid(h + a * 1.6, (1.35, 1.35, 1.35)), 0.2)
    for i in range(12):  # folded lips
        g = 2 * math.pi * i / 12
        d = arms.e1 * math.cos(g) + arms.e2 * math.sin(g)
        ops.add(_limb([h + d * 1.75 + a * 0.2, h + d * 1.5 + a * 1.05, h + d * 1.0 + a * 1.25], [0.42, 0.44, 0.32], 3), 0.10)
    tip = config.fdm_pick(0.24, 0.5)
    for sg, ln, w in ((1, 2.3, 0.85), (-1, 1.75, 0.7)):  # beak: the upper half hooks over the lower
        b = h + arms.e1 * sg * 0.55 + a * 0.2
        ops.add(_limb([b, b + a * ln * 0.55 + arms.e1 * sg * 0.12, b + a * ln - arms.e1 * sg * 0.42, b + a * (ln + 0.22) - arms.e1 * sg * 0.85], [w, w * 0.82, w * 0.5, tip]), 0.06)
    f.apply_ops(ops.ops)


def _spike(ops, x, y, h, r, H, seed):
    """Stalagmite: stacked drip rings, each lapped over the last, on a splayed foot."""
    n1 = Noise3(0.9, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, z = X - x - 0.05 * (Z - H) * np.sin(seed), Y - y, Z - H
        a = np.arctan2(dy, dx)
        t = np.clip(z / h, 0, 1)
        n = n1(X, Y, Z)
        ring = ((z + 0.18 * np.sin(3 * a + seed) + 0.12 * n) / 0.85) % 1.0
        R = r * (1 - t) ** 0.8 * 0.86 + config.fdm_pick(0.34, 0.55) + 0.10 * np.sin(np.pi * ring) ** 0.8 + 0.5 * r * np.exp(-np.clip(z, 0, None) / 0.5)
        R = R + 0.09 * np.sin(6 * a + 2 * n) * (1 - t)
        return np.maximum(np.sqrt(dx * dx + dy * dy) - R, z - h) * 0.7
    m = r * 1.7 + 0.8
    ops.add(Func(fn, (x - m, y - m, H - 0.4), (x + m, y + m, H + h + 0.4)), 0.15)


def _spire(H, seed):
    """The broken spire it clings to: flowstone curtains, ledges and a snapped top."""
    c = np.array([0.0, 1.6, H])
    n1, n2 = Noise3(1.6, seed + 3), Noise3(0.5, seed + 4)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        n, m = n1(X, Y, Z * 0.6), n2(X, Y, Z)
        lap = ((z + 0.3 * n + 0.2 * np.sin(3 * a)) / 1.7) % 1.0
        R = 2.0 + 1.9 * np.exp(-np.clip(z, 0, None) / 1.8) + 0.26 * np.sin(np.pi * lap ** 0.7) ** 0.9
        R = R + 0.36 * np.abs(np.sin(5 * a + 1.2 * n)) ** 1.2 - 0.1 + 0.05 * m
        return smax(r - R, z - 9.3 - 0.25 * x + 0.3 * n, 0.15) * 0.7
    return Func(fn, c - (5.4, 5.4, 0.4), c + (5.4, 5.4, 10.6))


def _floor(H, R_top, seed, pool):
    nz, fine, big = Noise3(2.2, seed + 5), Noise3(0.5, seed + 6), Noise3(4.5, seed + 7)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        n = nz(X, Y, Z * 0)
        h = 0.5 + 0.22 * n + 0.06 * fine(X, Y, Z * 0) - 0.3 * np.clip(1 - np.abs(big(X, Y, Z * 0)) / 0.05, 0, 1)
        q = np.sqrt(((X - pool[0]) / 3.1) ** 2 + ((Y - pool[1]) / 2.1) ** 2) + 0.14 * n
        w = _step(0.95, 1.12, q)
        ring = 0.07 * np.sin(11 * q) * _step(1.0, 0.7, q)  # rings from a falling drop
        h = h * w + (0.30 + ring) * (1 - w) + 0.12 * np.exp(-((q - 1.15) / 0.1) ** 2)
        return (Z - H - h * np.clip((R_top - 0.25 - np.sqrt(X * X + Y * Y)) / 1.1, 0, 1) ** 0.6) * 0.75
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 1.6))


def _litter(ops, H, seed):
    """Smaller stalagmites, a dropped torch still burning, cave mushrooms, stones."""
    for i, (x, y, h, r) in enumerate(((-7.6, 4.4, 5.6, 1.35), (-9.3, 1.6, 2.7, 0.85), (-5.4, 7.6, 3.4, 1.0), (7.9, 4.6, 4.2, 1.15), (6.0, 7.4, 2.4, 0.8))):
        _spike(ops, x, y, h, r, H, seed + 20 + i)
    a, b = np.array([-1.0, -10.0, H + 0.85]), np.array([-6.6, -7.6, H + 1.15])  # torch
    e = _n(b - a)
    ops.add(_limb([a, b], [0.44, 0.54], 3), 0.05)
    for t in (0.72, 0.80, 0.88, 0.96):
        ops.add(Torus(a + (b - a) * t, _n(e + (0, 0, 0.25)), 0.55, 0.24), 0.06)
    rt = config.fdm_pick(0.27, 0.5)
    for d, ln, r in (((-0.55, 0.15, 1.0), 2.5, 0.62), ((-1.0, 0.3, 0.75), 2.0, 0.52), ((-0.35, -0.55, 0.8), 1.7, 0.46), ((-0.6, 0.8, 0.6), 1.6, 0.46)):
        d = _n(d)
        p = b + e * 0.2
        ops.add(_limb([p, p + d * ln * 0.45 + (0.18, 0, 0), p + d * ln + (-0.1, 0, 0.25)], [r, r * 0.95, rt], 5), 0.12)
    for x, y, h, r in ((9.0, -0.6, 1.7, 0.95), (8.6, 0.9, 1.1, 0.65)):  # mushrooms
        p = np.array([x, y, H + 0.1])
        ops.add(_limb([p, p + (0.1, 0, h)], [0.5, 0.42], 3), 0.1)
        ops.add(Ellipsoid(p + (0.1, 0, h + 0.15), (r, r, r * 0.66)), 0.05)
        ops.sub(Ellipsoid(p + (0.1, 0, h - r * 0.6), (r * 0.88, r * 0.88, r * 0.55)), 0.06)
        ops.add(_limb([p, p + (0.1, 0, h)], [0.5, 0.42], 3), 0.05)
    for x, y, q in ((9.4, -3.0, 0.6), (-9.8, -2.6, 0.7), (-9.2, -4.0, 0.42), (1.6, 9.8, 0.7), (0.2, 10.3, 0.42)):
        ops.add(Ellipsoid((x, y, H + 0.6), (q * 1.25, q, q * 0.85), rot_matrix(6, 0, x * 25)), 0.06)


def build(seed=2077):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R + 0.1, -R + 0.1, H - 0.7), (R - 0.1, R - 0.1, H + 24.5), config.vox(0.1))
    arms = _Arms(H)
    ops, det = OpList(), OpList()
    ops.add(Ellipsoid(arms.hub, (2.2, 1.7, 2.2)), 0.0)
    _mantle(ops, det, arms, H, seed)
    late = _arms(ops, arms, H)
    f.apply_ops(ops.ops)
    _face(f, arms, H)
    ops = OpList()
    for p, d, q in late:  # suckers: a low stub with a dished face
        ops.add(Cone(p - d * q * 0.5, p + d * q * 0.35, q * 0.85, q), 0.05)
    if not config.FDM:
        for p, d, q in late:
            if q > 0.3:
                ops.sub(Sphere(p + d * q * 1.62, q * 0.72), 0.04)
    f.apply_ops(ops.ops)
    ops = OpList()
    ops.add(_spire(H, seed), 0.12)
    ops.add(_floor(H, R_top, seed, (4.2, -8.0)), 0.12)
    _litter(ops, H, seed)
    f.apply_ops(ops.ops)
    f.d -= config.fdm_pick(0.02, 0.07)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.where(Z < H + 1.0, np.maximum(f.d, rr - (R_top - 0.2)), np.maximum(f.d, rr - (R - 0.05))).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + f.to_manifold()
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/darkmantle.py",
#  "items": [
#   {"id": "detail:darkmantle", "name": "Darkmantle", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.3, "preview": "dnd-minis/previews/detail/darkmantle.jpg", "hp": 22, "armor_class": 11, "challenge": 0.5, "stat_block": "Darkmantle (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "shadowfell", "underdark"],
#     "features": ["beak", "stalactite mantle", "suckers", "webbed tentacles"],
#     "gear": ["mushrooms", "stalagmites", "stone spire", "torch"],
#     "pose": ["flared open, clinging to a spire"],
#     "race": ["darkmantle"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
