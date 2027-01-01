"""Shared shapes for the elemental figures (air, earth, fire, water; #661).

- Vortex: a solid of revolution about a (possibly bending) vertical axis whose radius is fluted by
  lobes that twist with height, with optional noise; the whirlwind, the flame column and the
  water column are built from it.
- tube_ops: a tapered tube along a Catmull-Rom curve through control points.
- flame_ops: an S-curved flame tongue tapering to a printable tip.
- rock: a cragged boulder (displaced ellipsoid).
- HexCrystal: a hexagonal crystal prism with a pyramidal tip.

Conventions: millimetres, Z up, figures face -Y, x > 0 is the figure's left side.
"""

import numpy as np

from detailkit import config
from detailkit.sdf import Displace, Ellipsoid, Noise3, Prim


def _n(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


def catmull(pts, n=8):
    """Points along a uniform Catmull-Rom spline through pts (end points repeated)."""
    P = [np.asarray(p, float) for p in pts]
    P = [P[0]] + P + [P[-1]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0, 1, n, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 +
                              (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(P[-2])
    return out


def crag(seed, cell=1.5):
    n = Noise3(cell, seed)
    return lambda X, Y, Z: 0.55 * n(X, Y, Z) - 0.25 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8))


def rock(c, radii, R=None, seed=1, amp=0.6, cell=1.5):
    """A cragged boulder."""
    return Displace(Ellipsoid(c, radii, R), crag(seed, cell), amp)


# ---------------------------------------------------------------- detail-pass shapes (#679-#682)
def _seg_frame(a, b, hint):
    """Rotation whose columns are (tangent, width axis, thickness axis) for the segment a->b;
    hint is the thickness direction (made perpendicular to the tangent)."""
    x = _n(np.asarray(b, float) - np.asarray(a, float))
    z = np.asarray(hint, float) - np.dot(hint, x) * x
    if np.linalg.norm(z) < 1e-6:
        z = np.cross(x, (0, 0, 1.0)) if abs(x[2]) < 0.9 else np.cross(x, (1.0, 0, 0))
    z = _n(z)
    y = np.cross(z, x)
    return np.stack([x, y, z], 1)


def ribbon_ops(pts, w0, w1, t0, t1, hint, n=6, k=0.3, ease=1.0, overlap=1.25):
    """Flat ribbon along a Catmull-Rom curve: half-width w0 -> w1, half-thickness t0 -> t1
    (thickness along hint, a vector or a function of the curve point)."""
    c = catmull(pts, n)
    m = len(c) - 1
    tmin = config.min_feature() / 2.0 + 0.05
    ops = []
    for i in range(m):
        s = (i + 0.5) / m
        f = (1.0 - s) ** ease
        w = w1 + (w0 - w1) * f
        t = max(t1 + (t0 - t1) * f, tmin)
        a, b = c[i], c[i + 1]
        L = np.linalg.norm(b - a)
        hv = hint((a + b) / 2) if callable(hint) else hint
        R = _seg_frame(a, b, hv)
        ops.append(("add", Ellipsoid((a + b) / 2, (L / 2 * overlap + t * 0.5, max(w, t), t), R), k))
    return ops


def blade_ops(root, direction, length, w0, sway, face, k=0.35, n=6, flat=0.45, tip=None):
    """A flame with a flattened, blade-like section: widest (half-width w0) at the root, tapering to
    a point; face is the direction the flat side faces (thickness axis)."""
    root = np.asarray(root, float)
    d = _n(direction)
    s = np.asarray(sway, float)
    pts = [root, root + d * length * 0.3 + s * 0.4, root + d * length * 0.65 - s * 0.3, root + d * length + s * 0.6]
    wt = config.min_feature() / 2.0 + 0.08 if tip is None else tip
    return ribbon_ops(pts, w0, wt, w0 * flat, wt, face, n=n, k=k, ease=1.0)


class Octa(Prim):
    """Octahedral gem (faceted), center c, radius r, rotation R."""

    def __init__(self, c, r, R=None):
        self.c, self.r = np.asarray(c, float), float(r)
        self.R = np.eye(3) if R is None else np.asarray(R, float)

    def bbox(self):
        return self.c - self.r * 1.2, self.c + self.r * 1.2

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        s = sum(np.abs(R[0, i] * dx + R[1, i] * dy + R[2, i] * dz) for i in range(3))
        return (s - self.r) * 0.57735
