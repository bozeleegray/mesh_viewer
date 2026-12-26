"""Shared parts for the yokai second detail passes (tsurube_otoshi, yanari, ushi_oni): limbs from two bone lengths,
pine bark laid out along a bent trunk, straw hats, grass, and the trim to the round base.

Conventions: millimetres, z = 0 at the base top. Not a figure: it has no META."""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Func, Sphere, smax
from detailed.canine import _n
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb


def A(v):
    return np.asarray(v, float)


def ik(a, b, l1, l2, hint):
    """Middle joint of a two-bone limb from a to b, bent toward hint. The bones stretch if b is out of reach."""
    a, b = A(a), A(b)
    d = b - a
    L = float(np.linalg.norm(d))
    d = d / L
    if L > 0.985 * (l1 + l2):
        s = L / (0.985 * (l1 + l2))
        l1, l2 = l1 * s, l2 * s
    x = (l1 * l1 - l2 * l2 + L * L) / (2 * L)
    h = A(hint) - d * float(np.dot(hint, d))
    return a + d * x + _n(h) * math.sqrt(max(l1 * l1 - x * x, 0.0))


def axes(d, up=(0.31, 0.9, 0.2)):
    """Rotation whose third column is d."""
    d = _n(d)
    u = _n(np.cross(d, up))
    return np.stack([u, np.cross(d, u), d], 1)


class _Path:
    """Arc length, angle and radius of points in the frame of a smooth curve."""

    def __init__(self, pts, rs, n=14):
        Q = _curve(A(pts), n)
        self.Q = Q
        k = np.linspace(0, 1, len(Q))
        self.r = np.interp(k, np.linspace(0, 1, len(rs)), rs)
        self.T = np.gradient(Q, axis=0)
        self.T /= np.linalg.norm(self.T, axis=1)[:, None]
        self.s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
        u = _n(np.cross(self.T[0], (0.2, 1.0, 0.13)))
        U = [u]
        for t in self.T[1:]:
            u = _n(u - t * float(np.dot(u, t)))
            U.append(u)
        self.U = A(U)
        self.V = np.cross(self.T, self.U)
        self.tree = cKDTree(Q)

    def coords(self, X, Y, Z):
        XX, YY, ZZ = np.broadcast_arrays(X, Y, Z)
        P = np.stack([XX.ravel(), YY.ravel(), ZZ.ravel()], 1)
        i = self.tree.query(P, workers=-1)[1]
        q = P - self.Q[i]
        w = np.einsum("ij,ij->i", q, self.T[i])
        a = np.arctan2(np.einsum("ij,ij->i", q, self.V[i]), np.einsum("ij,ij->i", q, self.U[i]))
        return (v.reshape(XX.shape) for v in (self.s[i] + w, a, self.r[i]))


def bark(pts, rs, seed, depth=0.24, cell=(1.35, 2.3), gap=0.42):
    """Trunk or bough with pine bark: long, staggered plates split by fissures."""
    base, path = _limb(pts, rs, 8), _Path(pts, rs)
    base.near = 2.5
    rng = np.random.default_rng(seed)
    nc = max(4, int(round(2 * math.pi * float(np.mean(rs)) / cell[0])))
    rows = np.arange(-2, path.s[-1] / cell[1] + 3)
    pt = A([((c + 0.5 * (r % 2) + rng.uniform(-0.3, 0.3)) / nc * 2 * math.pi, (r + rng.uniform(-0.35, 0.35)) * cell[1]) for r in rows for c in range(nc)])
    pt = np.concatenate([pt + [k * 2 * math.pi, 0] for k in (-1, 0, 1)])
    sc = A([nc * cell[0] / (2 * math.pi), cell[0] / cell[1]])
    tree = cKDTree(pt * sc)

    def fn(X, Y, Z):
        s, a, _r = path.coords(X, Y, Z)
        d = tree.query(np.stack([a.ravel(), s.ravel()], 1) * sc, k=2, workers=-1)[0]
        g = np.clip(1 - (d[:, 1] - d[:, 0]) / gap, 0, 1).reshape(s.shape)
        return base(X, Y, Z) + depth * g * g
    lo, hi = base.bbox()
    return Func(fn, lo, hi)


def straw_hat(f, c, R, r=2.7, h=1.5, k=0.1):
    """Conical straw hat, solid: R turns the local frame (z = the hat's point)."""
    c, R = A(c), A(R)
    fdm = config.FDM

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3))
        p, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        top = h * (1 - (p / r) ** 1.15)
        g = 0.0 if fdm else 0.07 * np.cos(2 * math.pi * p / 0.48) + 0.05 * np.cos(22 * a) * np.clip(p / r, 0, 1)
        return smax(smax((z - top - g) * 0.8, p - r - 0.06 * np.cos(11 * a), 0.12), -z - 0.7, 0.1)
    f.add(Func(fn, c - r - 0.6, c + r + 0.6), k=k)
    f.add(Sphere(c + R @ A([0, 0, h]), 0.42), k=0.12)


def top_at(f, x, y, z0=-0.5, reach=12.0):
    p = f.surface_point(A([x, y, z0]), (0, 0, 1.0), reach)
    return p if p is not None else A([x, y, 0.2])


def grass(f, rng, x, y, n=6, h=1.8):
    r = config.fdm_pick(0.31, 0.57)
    p = top_at(f, x, y)
    for i in range(config.fdm_pick(n, max(3, n - 3))):
        a = 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / n
        o = A([math.cos(a), math.sin(a), 0])
        ln = h * rng.uniform(0.7, 1.1)
        f.add(_limb([p - A([0, 0, 0.35]) + o * 0.3, p + o * 0.75 + A([0, 0, ln * 0.45]), p + o * (0.8 + 0.4 * ln) + A([0, 0, ln * 0.95])], [r * 1.2, r * 1.1, r * 0.97], 4), k=0.0)


def sandal_foot(ankle, fwd, up, s=1.0):
    """Bare foot in a straw sandal: ops. ankle = the joint, fwd = heel to toe, up = away from the sole."""
    fwd = _n(fwd)
    up = _n(A(up) - fwd * float(np.dot(up, fwd)))
    sd = np.cross(fwd, up)
    M = np.stack([fwd, sd, up], 1)
    p = lambda q: A(ankle) + s * (M @ A(q))  # noqa: E731
    r = config.fdm_pick(0.31, 0.57)
    ops = [("add", Ellipsoid(p((0.1, 0, -0.35)), A([0.72, 0.6, 0.6]) * s, M), 0.2),
           ("add", Cone(p((0.2, 0, -0.4)), p((1.7, 0, -0.75)), 0.6 * s, 0.45 * s), 0.2)]
    for i in range(config.fdm_pick(4, 3)):
        y = (i - config.fdm_pick(1.5, 1)) * config.fdm_pick(0.36, 0.57)
        ops.append(("add", Cone(p((1.75, y, -0.82)), p((2.25 - 0.12 * abs(i - 1), y * 1.05, -0.86)), r * s, r * 0.95 * s), 0.05))
    ops.append(("add", Ellipsoid(p((0.8, 0, -1.12)), A([1.85, 0.85, 0.36]) * s, M), 0.06))  # sole
    for x in config.fdm_pick((0.0, 1.0), ()):  # straw cords
        ops.append(("add", _limb([p((x + 0.3, -0.75, -1.0)), p((x + 0.05, -0.45, -0.1 - 0.3 * x)), p((x + 0.05, 0.45, -0.1 - 0.3 * x)), p((x + 0.3, 0.75, -1.0))], [r * 0.9 * s] * 4, 4), 0.04))
    return ops


def finish(f, diam, tag, tol):
    """Trim the field to the round base, seal voids, mesh, join it to the bevelled base and simplify within tol mm."""
    R, H, R_top = base_dims(diam)
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(diam) + f.to_manifold().translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        parts.sort(key=lambda p: -p.volume())
        big = [(round(p.volume(), 2), tuple(round(v, 1) for v in p.bounding_box())) for p in parts[1:] if p.volume() > 0.02]
        if big:
            print(tag, "loose pieces dropped:", big[:8])
        m = parts[0]
    return m.simplify(tol).trim_by_plane((0, 0, 1.0), 0.0)  # simplifying can move the underside by a micron
