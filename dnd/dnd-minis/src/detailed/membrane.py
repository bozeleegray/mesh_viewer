"""Thin curved membranes (bat and dragon wings) built from rounded triangle slabs.

A membrane panel spans two edge curves A(u) and B(u), u in [0, 1], that start together (at the
wrist or shoulder). The panel is sampled on a (u, v) grid, v running from A to B, and each grid
quad is split into two slabs: triangles thickened to t with rounded edges. The free (trailing)
edge u = 1 can be scalloped inward, and the panel billows along its normal by up to `sag`.

Conventions: millimetres, Z up.
"""
import math

import numpy as np

from detailkit.sdf import Func


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


class Slab(Func):
    """Triangle abc thickened to t (distance to the triangle minus t / 2): flat faces, rounded rims."""

    def __init__(self, a, b, c, t):
        self.a, self.b, self.c = (np.asarray(p, float) for p in (a, b, c))
        self.t = float(t)
        pts = np.stack([self.a, self.b, self.c])
        super().__init__(self._d, pts.min(0) - self.t, pts.max(0) + self.t)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        a, b, c = self.a, self.b, self.c
        ba, cb, ac = b - a, c - b, a - c
        nor = np.cross(ba, ac)
        pa = (X - a[0], Y - a[1], Z - a[2])
        pb = (X - b[0], Y - b[1], Z - b[2])
        pc = (X - c[0], Y - c[1], Z - c[2])
        dot = lambda v, q: v[0] * q[0] + v[1] * q[1] + v[2] * q[2]
        s = (np.sign(dot(np.cross(ba, nor), pa)) + np.sign(dot(np.cross(cb, nor), pb))
             + np.sign(dot(np.cross(ac, nor), pc)))

        def edge2(e, pe):
            t = np.clip(dot(e, pe) / float(e @ e), 0.0, 1.0)
            return (e[0] * t - pe[0]) ** 2 + (e[1] * t - pe[1]) ** 2 + (e[2] * t - pe[2]) ** 2

        e2 = np.minimum(np.minimum(edge2(ba, pa), edge2(cb, pb)), edge2(ac, pc))
        f2 = dot(nor, pa) ** 2 / float(nor @ nor)
        return np.sqrt(np.where(s < 2.0, e2, f2)) - self.t / 2


def polyline(pts):
    """Arc-length parametrized polyline: returns u -> point, u in [0, 1]."""
    P = np.asarray(pts, float)
    L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    L /= L[-1]

    def f(u):
        return np.array([np.interp(u, L, P[:, k]) for k in range(3)])
    return f


def bezier(p0, p1, p2):
    """Quadratic Bezier: returns u -> point."""
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return lambda u: (1 - u) ** 2 * p0 + 2 * (1 - u) * u * p1 + u * u * p2


def membrane_ops(A, B, t, nu=8, nv=4, scallop=0.0, sag=0.0, hint=(0, 0, 1), closed=False, k=0.04):
    """Slab ops for the panel between edge curves A and B.
    scallop: inward depth of the free edge u = 1 at its middle, as a fraction of u.
    sag: billow (mm) along the panel normal, oriented toward `hint`.
    closed: both edges also meet at u = 1 (a lens-shaped panel such as a propatagium)."""
    n = np.cross(A(0.6) - A(0.0), B(0.6) - A(0.0))
    n = _n(n) if np.linalg.norm(n) > 1e-9 else np.array([0, 0, 1.0])
    if n @ np.asarray(hint, float) < 0:
        n = -n
    Q = np.zeros((nu + 1, nv + 1, 3))
    for j in range(nv + 1):
        v = j / nv
        umax = 1.0 - scallop * math.sin(math.pi * v)
        for i in range(nu + 1):
            u = umax * i / nu
            prof = math.sin(math.pi * u) if closed else math.sin(0.5 * math.pi * min(1.0, u * 1.3))
            Q[i, j] = (1 - v) * A(u) + v * B(u) + n * sag * math.sin(math.pi * v) * prof
    ops = []
    for i in range(nu):
        for j in range(nv):
            for tri in ((Q[i, j], Q[i + 1, j], Q[i + 1, j + 1]), (Q[i, j], Q[i + 1, j + 1], Q[i, j + 1])):
                if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                    ops.append(("add", Slab(*tri, t), k))
    return ops
