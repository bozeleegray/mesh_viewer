"""Stirge, Small, 25 mm base: a blood-drinking cross of bat and mosquito, clamped to a dead stump with its wings up and
its proboscis sunk in a drained rat.

Detail pass:
- Pose: crouched on the stump on bent, gripping legs, feeding. It stood on stilts over a smooth boulder.
- Body (`Swept`): a shaggy thorax with a ruff, and an abdomen swollen with blood until its bands stand apart and the
  veins show.
- Head: faceted eyes, swept ears, palps, and a ringed proboscis that ends in a bare needle.
- Wings (`Sheet`): arms, thumb hooks and three fingers with billowed skin between them, folded, veined, hemmed and
  scalloped, running back to the flank.
- Base: a splintered stump with bark and roots, the rat with its ribs showing, a pool of blood, grass and stones.

`_membrane` is the earlier wing skin, still used by the Darkmantle.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.folk import Torus
from detailed.membrane import Slab, polyline
from detailed.undead import Tube, spline

META = {"name": "Stirge", "diam": 25.0, "size": "S", "height": 20.1, "color": (150, 104, 96)}
TAGS = {"category": "monster", "race": "stirge", "creature_type": "beast", "role": "predator",
        "weapons": ["proboscis"], "gear": ["tree stump", "dead rat", "blood pool"], "armor": "none",
        "features": ["bat wings", "proboscis", "compound eyes", "swollen abdomen", "six legs"], "pose": "perched, feeding"}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rf(r):
    return config.r_feature(r)


def _fib(n):
    """n roughly uniform unit directions (Fibonacci sphere)."""
    i = np.arange(n) + 0.5
    phi = np.arccos(1 - 2 * i / n)
    th = math.pi * (1 + 5 ** 0.5) * i
    return np.stack([np.cos(th) * np.sin(phi), np.sin(th) * np.sin(phi), np.cos(phi)], 1)


def _tube_ops(pts, rs, k=0.05):
    """Seamless tube (one primitive) through pts with per-point radii."""
    return ("add", Tube(np.asarray(pts, float), list(rs)), k)


# ------------------------------------------------------------------ wing membrane (local copy, with a hem)
def _membrane(A, B, t, nu=10, nv=5, scallop=0.0, sag=0.0, hint=(0, 0, 1), closed=False, k=0.04, hem=None):
    """Slab ops for the panel between edge curves A and B (both start at the same point).
    scallop: inward depth of the free edge u = 1 (fraction of u) between the two edges; the scallop is
    cusped at the edges and round in the middle. sag: billow (mm) along the panel normal toward `hint`,
    peaking toward the middle of the panel. hem: radius of a rolled rim along the free edge (or None)."""
    n = np.cross(A(0.6) - A(0.0), B(0.6) - A(0.0))
    n = _n(n) if np.linalg.norm(n) > 1e-9 else np.array([0, 0, 1.0])
    if n @ np.asarray(hint, float) < 0:
        n = -n
    Q = np.zeros((nu + 1, nv + 1, 3))
    for j in range(nv + 1):
        v = j / nv
        umax = 1.0 - scallop * math.sin(math.pi * v) ** 0.7
        for i in range(nu + 1):
            u = umax * i / nu
            prof = math.sin(math.pi * u) if closed else math.sin(0.5 * math.pi * min(1.0, u * 1.25))
            Q[i, j] = (1 - v) * A(u) + v * B(u) + n * sag * math.sin(math.pi * v) * prof
    ops = []
    for i in range(nu):
        for j in range(nv):
            for tri in ((Q[i, j], Q[i + 1, j], Q[i + 1, j + 1]), (Q[i, j], Q[i + 1, j + 1], Q[i, j + 1])):
                if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                    ops.append(("add", Slab(*tri, t), k))
    if hem is not None and not closed:
        # rolled rim, thinning toward the bone tips so it does not end in a knob there
        ops.append(_tube_ops(Q[nu, :], [_rf(hem * 0.62) + (hem - _rf(hem * 0.62)) * math.sin(math.pi * j / nv) ** 0.6
                                        for j in range(nv + 1)], 0.05))
    return ops


# ------------------------------------------------------------------ the Stirge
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


def _wings(ops, H):
    """Raised bat wings: arm, thumb hook, three fingers, and skin back to the flank."""
    th = config.fdm_pick(0.37, 0.56)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    tip = config.fdm_pick(0.31, 0.54)
    for sx in (-1, 1):
        lift = 0.0 if sx > 0 else -0.5  # not quite a mirror image
        M = np.array([sx, 1, 1])
        sh, el, wr = V(1.2, 0.8, 11.6) * M, V(4.0, 2.6, 13.0 + lift) * M, V(6.2, 1.4, 16.6 + lift) * M
        f1 = [wr, V(8.6, 1.6, 19.0 + lift) * M, V(10.6, 2.8, 19.6 + lift) * M]
        f2 = [wr, V(9.0, 2.6, 16.4 + lift) * M, V(11.2, 4.0, 14.2 + lift) * M]
        f3 = [wr, V(7.6, 3.6, 14.0 + lift) * M, V(8.4, 5.2, 10.6 + lift) * M]
        fl = [sh, V(2.0, 3.0, 11.0) * M, V(2.4, 5.4, 8.9) * M]
        ops.add(_limb([sh - (0.4 * sx, 0, 0.5), sh, (sh + el) / 2 + (0, 0.1, 0.35), el], [1.0, 0.85, 0.6, 0.55]), 0.25)
        ops.add(_limb([el, (el + wr) / 2 + (0.15 * sx, 0.15, 0), wr], [0.55, 0.5, 0.52]), 0.08)
        ops.add(Sphere(el, 0.62), 0.08)
        ops.add(Sphere(wr, 0.6), 0.08)
        ops.add(_limb([wr, wr + (0.1 * sx, -0.8, 0.9), wr + (0.35 * sx, -1.8, 0.8), wr + (0.5 * sx, -2.2, 0.1)], [0.44, 0.42, 0.36, tip]), 0.08)  # thumb
        for f in (f1, f2, f3):
            ops.add(_limb(f, [0.46, 0.4, tip], 8), 0.06)
            ops.add(Sphere(f[1], 0.45), 0.08)
        pl = lambda f: polyline(spline([np.asarray(p, float) for p in f], 10))  # noqa: E731
        for i, (a, b, sag, sc) in enumerate(((f1, f2, 0.45, 0.30), (f2, f3, 0.5, 0.28))):
            ops.add(Sheet(pl(a), pl(b), th, sag, (0, 1, 0.2), sc, 10 * i + (sx > 0)), 0.05)
        # inner panel: elbow to wrist and third finger on one side, the flank on the other
        arm = polyline(spline([el, wr, np.asarray(f3[1]), np.asarray(f3[2])], 10))
        body = polyline(spline([el, (el + fl[1]) / 2, np.asarray(fl[1]) * (1, 1, 1), np.asarray(fl[2])], 10))
        ops.add(Sheet(arm, body, th, 0.45, (0, 1, 0.2), 0.16, 31 + (sx > 0)), 0.05)
        ops.add(Sheet(polyline(spline([el, sh], 10)), polyline(spline([el, np.asarray(fl[1]), np.asarray(fl[1]) + (-0.6 * sx, -0.4, 0)], 10)), th, 0.1, (0, 1, 0), 0.0, 5), 0.08)


def _body(ops, det, H, seed):
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    n1, n2 = Noise3(0.9, seed), Noise3(0.4, seed + 1)

    def fur(t, s, phi, r, q):  # overlapping locks, longest on the ruff
        a = n1(*q.T)
        row = (s / 1.05 + 0.5 * (np.floor(phi * 3.2 + 0.5 * a) % 2)) % 1.0
        lock = np.abs(np.sin(phi * 5.0 * 1.0 + 1.3 * a))
        return 0.26 * row * (0.45 + 0.55 * lock) - 0.10 + 0.05 * np.sin(phi * 26 + 5 * a) + 0.04 * n2(*q.T)

    # thorax, from the waist forward to the neck
    ops.add(Swept([V(0, 2.9, 10.4), V(0, 1.4, 11.2), V(0, -0.4, 11.4), V(0, -1.9, 10.8)], [1.35, 2.15, 2.1, 1.25], fur), 0.0)

    def belly(t, s, phi, r, q):  # bands stretched apart by the blood, veins between them
        n = 7.0
        ph = (t * n) % 1.0
        top = _step(2.5, 1.7, np.abs(phi))
        plate = 0.30 * ph ** 2 * _step(1.0, 0.86, ph) * top
        fold = 0.12 * np.exp(-(((ph + 0.5) % 1 - 0.5) / 0.1) ** 2) * (1 - top)
        a = n1(*(q * 0.8).T)
        vein = 0.13 * np.exp(-(np.abs(a + 0.35 * np.sin(phi * 2 + s)) / 0.13) ** 2) * _step(0.1, 0.25, t)
        return plate - fold + vein * (1 - 0.6 * top) + 0.02 * n2(*q.T)
    ops.add(Swept([V(0, 2.4, 10.3), V(0, 4.0, 9.9), V(0, 5.9, 8.2), V(0, 6.6, 5.9), V(0, 6.2, 4.0), V(0, 5.6, 3.0)], [1.0, 2.0, 2.65, 2.45, 1.35, 0.55], belly), 0.12)
    # ruff of long tufts round the neck
    for a in np.linspace(-2.3, 2.3, 13):
        d = np.array([math.sin(a), 0.0, math.cos(a)])
        p = V(0, -1.2, 11.0) + d * 1.5
        ops.add(_limb([p, p + d * 0.75 + (0, -0.35, 0), p + d * 1.15 + (0, 0.45, 0)], [0.5, 0.42, config.fdm_pick(0.25, 0.5)], 3), 0.12)


def _head(f, H, tip, seed):
    c = np.array([0, -3.0, H + 10.6])
    M = rot_matrix(24, 0, 0)
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda x, y, z, r, Q=None: Ellipsoid(L(x, y, z), r, M if Q is None else M @ Q)  # noqa: E731
    ops = OpList()
    ops.add(E(0, 0.2, 0.1, (1.15, 1.35, 1.05)), 0.3)
    ops.add(E(0, -1.1, -0.2, (0.8, 1.0, 0.72)), 0.3)
    ops.add(_limb([L(0, 0.6, 0.95), L(0, -0.6, 0.98), L(0, -1.6, 0.4)], [0.3, 0.34, 0.26]), 0.15)
    b, m = L(0, -1.8, -0.35), None
    m = (b + tip) / 2 + np.array([0, -1.15, 0.9])
    Q = np.array(spline([b, m, tip], 20))  # proboscis: a ringed sheath, then a bare needle
    k = np.linspace(0, 1, len(Q))
    r = np.maximum(0.62 - 0.36 * k, config.fdm_pick(0.31, 0.56)) + 0.06 * (k < 0.55) * (np.arange(len(Q)) % 3 == 0)
    ops.add(Tube(Q, r, exact=True), 0.15)
    ops.add(Torus(L(0, -1.95, -0.45), _n(m - b), 0.52, 0.24), 0.08)
    for sx in (-1, 1):
        ops.add(E(sx * 0.95, -0.35, 0.25, (0.85, 0.95, 0.9)), 0.05)  # compound eye
        ops.add(_limb([L(sx * 0.6, 0.7, 0.7), L(sx * 1.2, 1.2, 1.7), L(sx * 1.5, 2.0, 2.5)], [0.62, 0.55, config.fdm_pick(0.29, 0.52)]), 0.15)  # ear
        ops.sub(_limb([L(sx * 0.85, 0.65, 1.15), L(sx * 1.2, 1.0, 1.8)], [0.2, 0.16], 3), 0.08)
        rt = config.fdm_pick(0.29, 0.53)
        ops.add(_limb([L(sx * 0.6, -1.5, -0.5), L(sx * 0.95, -2.5, -0.85), L(sx * 0.7, -3.2, -1.6)], [0.38, 0.36, rt]), 0.08)  # palp
    f.apply_ops(ops.ops)
    ops = OpList()
    q = config.fdm_pick(0.19, 0.4)
    for sx in (-1, 1):  # facets
        o = L(sx * 0.95, -0.35, 0.25)
        for v in _fib(150 if not config.FDM else 34):
            if v[0] * sx < 0.15 or v[1] > 0.55:
                continue
            hit = o + M @ (v * np.array([0.85, 0.95, 0.9]))
            ops.add(Sphere(hit - (M @ v) * q * 0.35, q), 0.03)
    f.apply_ops(ops.ops)


def _leg(ops, pts, seed):
    """Insect leg: swelling femur with a row of bristles, slender shin with a spur, foot of two hooks."""
    a, k, h, e = (np.asarray(p, float) for p in pts)
    ops.add(_limb([a, a + (k - a) * 0.45 + (0, 0, 0.25), k], [0.72, 0.78, 0.5]), 0.25)
    ops.add(_limb([k, (k + h) / 2, h], [0.52, 0.45, 0.42]), 0.06)
    ops.add(Sphere(k, 0.56), 0.06)
    ops.add(_limb([h, (h + e) / 2 + _n(h - k) * 0.12, e], [0.44, 0.4, 0.42]), 0.06)
    out = _n((k - a) * (1, 1, 0))
    rt = config.fdm_pick(0.26, 0.5)
    ops.add(_limb([h - (h - k) * 0.12, h - (h - k) * 0.02 + out * 0.75], [0.34, rt], 2), 0.06)
    if not config.FDM:
        for t in (0.35, 0.6, 0.85):
            p = a + (k - a) * t + (0, 0, 0.6)
            ops.add(_limb([p, p + out * 0.25 + (0, 0, 0.62)], [0.32, 0.24], 2), 0.08)
    d = _n((e - h) * (1, 1, 0.35))
    s = _n(np.cross(d, (0, 0, 1.0)))
    for sg in (-1, 1):
        ops.add(_limb([e, e + d * 0.45 + s * sg * 0.45 + (0, 0, 0.12), e + d * 0.75 + s * sg * 0.62 - (0, 0, 0.55)], [0.38, 0.34, rt], 4), 0.06)


def _stump(H, seed):
    """Dead stump: spreading roots, furrowed bark, a splintered crown round a sunken, ringed heart."""
    c = np.array([0.0, 1.5, H])
    n1, n2 = Noise3(1.3, seed + 3), Noise3(0.5, seed + 4)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        n, m = n1(X, Y, Z * 0.6), n2(X, Y, Z * 0.5)
        flare = np.exp(-np.clip(z, 0, None) / 1.0) * (0.9 + 2.0 * np.clip(np.cos(2.5 * a + 0.7), 0, 1) ** 2)
        fur = 0.36 * (1 - np.abs(np.sin(7 * a + 0.35 * z + 1.0 * n))) ** 1.4
        crk = 0.08 * np.clip(1 - np.abs(np.sin(1.7 * z + 2.0 * np.floor((7 * a + 0.35 * z + n) / np.pi))) / 0.15, 0, 1)
        side = r - 2.55 + 0.05 * z - flare + fur + crk + 0.06 * m
        rim = 0.75 * _step(1.5, 1.9, r) * np.clip(np.sin(4 * a + 1.2) + 0.6 * np.sin(9 * a), 0, 1.2)
        top = 5.0 + 0.10 * y + 0.10 * n + rim + 0.09 * np.sin(8.5 * r) * (r < 1.6) - 0.35 * _step(1.6, 0.4, r)
        return smax(side, z - top, 0.10) * 0.62
    return Func(fn, c - (5.4, 5.4, 0.4), c + (5.4, 5.4, 7.4))


def _rat(ops, det, c, seed):
    """The drained victim: a rat on its side, ribs showing, legs stiff, tail trailing."""
    M = rot_matrix(0, 0, 14)
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    n1 = Noise3(0.6, seed + 8)

    def hide(t, s, phi, r, q):
        rib = 0.11 * np.sin(s * 7.5) * _step(0.3, 0.42, t) * _step(0.78, 0.66, t) * _step(2.4, 1.6, np.abs(phi))
        return rib + 0.07 * np.sin(phi * 9 + 3 * n1(*q.T) + s * 1.2)
    ops.add(Swept([L(3.0, 0.1, 0.5), L(1.9, 0.1, 0.75), L(0.2, 0.15, 0.7), L(-1.5, 0, 0.75), L(-2.4, 0, 0.6)], [0.85, 1.45, 1.15, 1.3, 0.9], hide), 0.1)
    ops.add(Ellipsoid(L(-3.0, -0.15, 0.6), (1.1, 0.86, 0.82), M), 0.25)
    ops.add(_limb([L(-3.2, -0.15, 0.58), L(-4.3, -0.4, 0.42)], [0.55, 0.32], 3), 0.15)
    rt = config.fdm_pick(0.3, 0.52)
    for y in (0.55, -0.75):
        ops.add(Ellipsoid(L(-2.6, y, 1.05), (0.5, 0.3, 0.52), M @ rot_matrix(y * 40, 0, 0)), 0.08)  # ears
    det.sub(Sphere(L(-3.45, -0.55, 0.95), 0.17), 0.04)
    for x, dx, ln in ((-1.7, -0.7, 1.35), (-1.2, 0.1, 1.45), (1.9, 0.2, 1.7), (2.5, 0.8, 1.6)):
        a = L(x, -1.0, 0.55)
        b = L(x + dx * 0.4, -1.0 - ln * 0.6, 0.6)
        e = L(x + dx, -1.0 - ln, 0.42)
        ops.add(_limb([a, b, e], [0.5, 0.36, rt], 3), 0.12)
        for s in (-0.25, 0.25):
            ops.add(_limb([e, e + M @ np.array([s, -0.45, 0.05])], [rt, rt * 0.9], 2), 0.04)
    ops.add(_limb([L(3.4, 0.1, 0.45), L(4.7, 0.6, 0.4), L(5.6, 1.7, 0.4), L(5.5, 3.0, 0.42), L(6.3, 3.9, 0.4)], [0.46, 0.4, 0.36, 0.33, rt], 6), 0.1)


def _ground(H, R_top, seed, pool):
    nz, fine = Noise3(2.6, seed + 5), Noise3(0.5, seed + 6)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        n = nz(X, Y, Z * 0)
        h = 0.42 + 0.2 * n + 0.07 * fine(X, Y, Z * 0)
        q = np.sqrt(((X - pool[0]) / 3.0) ** 2 + ((Y - pool[1]) / 1.7) ** 2) + 0.16 * n
        w = _step(0.92, 1.12, q)
        h = h * w + (0.36 + 0.05 * _step(1.0, 0.86, q)) * (1 - w)  # blood pooled in a hollow
        return (Z - H - h * np.clip((R_top - 0.25 - np.sqrt(X * X + Y * Y)) / 1.1, 0, 1) ** 0.6) * 0.75
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 1.6))


def build(seed=73):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R + 0.1, -R + 0.1, H - 0.7), (R - 0.1, R - 0.1, H + 21.5), config.vox(0.101))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    ops, det = OpList(), OpList()
    _body(ops, det, H, seed)
    _wings(ops, H)
    for sx in (-1, 1):
        M = np.array([sx, 1, 1])
        _leg(ops, [V(1.1, -1.0, 10.0) * M, V(4.3, -3.6, 11.5) * M, V(3.7, -2.9, 7.6) * M, V(2.0, -1.4, 5.0) * M], 1)
        _leg(ops, [V(1.3, 0.6, 9.8) * M, V(5.8, 0.0, 12.0) * M, V(4.8, 0.8, 7.4) * M, V(2.75, 1.4, 4.4) * M], 2)
        _leg(ops, [V(1.2, 2.0, 9.6) * M, V(5.4, 4.4, 11.2) * M, V(4.4, 4.2, 6.8) * M, V(2.5, 3.1, 3.7) * M], 3)
    f.apply_ops(ops.ops)
    rat = np.array([0.2, -7.3, H + 0.65])
    _head(f, H, rat + np.array([0.3, 0.2, 1.35]), seed)
    ops = OpList()
    ops.add(_stump(H, seed), 0.05)
    ops.add(_ground(H, R_top, seed, (-3.0, -8.2)), 0.1)
    _rat(ops, det, rat, seed)
    for x, y, q in ((-8.6, 2.0, 0.8), (-9.4, 3.3, 0.5), (8.8, -3.6, 0.7), (6.0, 7.8, 0.75), (7.2, 7.0, 0.45), (-6.6, -5.2, 0.55)):
        ops.add(Ellipsoid((x, y, H + 0.55), (q * 1.25, q, q * 0.85), rot_matrix(6, 0, x * 25)), 0.06)
    rng = np.random.default_rng(seed)
    for bx, by in ((-6.4, 7.2), (8.6, 1.6), (-8.6, -1.8)):  # grass
        for _ in range(6):
            p = np.array([bx + rng.normal(0, 0.45), by + rng.normal(0, 0.45), H + 0.2])
            d = np.array([rng.normal(0, 0.9), rng.normal(0, 0.9), rng.uniform(2.2, 3.6)])
            ops.add(_limb([p, p + d * 0.55, p + d + d * (0.45, 0.45, -0.08)], [0.46, 0.38, config.fdm_pick(0.24, 0.5)], 4), 0.06)
    f.apply_ops(ops.ops + det.ops)
    f.d -= config.fdm_pick(0.03, 0.085)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.where(Z < H + 1.0, np.maximum(f.d, rr - (R_top - 0.2)), np.maximum(f.d, rr - (R - 0.05))).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + f.to_manifold()
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/stirge.py",
#  "items": [
#   {"id": "detail:stirge", "name": "Stirge", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.1, "preview": "dnd-minis/previews/detail/stirge.jpg", "hp": 2, "armor_class": 14, "challenge": 0.125, "stat_block": "Stirge (SRD 5.1)", "engraved": "HP 2",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "swamp", "underdark", "urban"],
#     "features": ["bat wings", "compound eyes", "proboscis", "six legs", "swollen abdomen"],
#     "gear": ["blood pool", "dead rat", "tree stump"],
#     "origin": ["greek", "roman"],
#     "pose": ["perched, feeding"],
#     "race": ["stirge"],
#     "role": ["predator"],
#     "weapons": ["proboscis"]}}
#  ]}
# ///
