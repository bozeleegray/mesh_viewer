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
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Prim, frame


def _n(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


class Vortex(Prim):
    """Fluted, twisting solid about a vertical axis from z0 to z1.

    radius(Z) -> radius array; axis(Z) -> (cx, cy) arrays (axis offset, may bend); lobes: number of
    flutes; amp: relative flute depth, or amp_fn(theta, Z) for a varying depth; twist: radians of
    flute rotation per mm of height; noise/namp: added surface noise; rmax: largest radius + axis
    offset, for the bounding box; lip: distance scale (< 1 because the field is not an exact
    distance where the flutes and the profile slope)."""

    def __init__(self, z0, z1, radius, axis=None, lobes=6, amp=0.1, twist=0.12, amp_fn=None,
                 noise=None, namp=0.0, rmax=15.0, lip=0.6):
        self.z0, self.z1 = float(z0), float(z1)
        self.radius, self.axis = radius, axis
        self.lobes, self.amp, self.twist, self.amp_fn = lobes, amp, twist, amp_fn
        self.noise, self.namp, self.rmax, self.lip = noise, float(namp), float(rmax), lip

    def bbox(self):
        r = self.rmax + self.namp
        return np.array([-r, -r, self.z0 - self.namp]), np.array([r, r, self.z1 + self.namp])

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        if self.axis is not None:
            cx, cy = self.axis(Z)
            dx, dy = X - cx, Y - cy
        else:
            dx, dy = X, Y
        rho = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx)
        a = self.amp_fn(th, Z) if self.amp_fn is not None else self.amp
        rs = self.radius(Z) * (1.0 + a * np.sin(self.lobes * (th - self.twist * Z)))
        d = (rho - rs) * self.lip
        d = np.maximum(d, np.maximum(Z - self.z1, self.z0 - Z))
        if self.noise is not None:
            d = d + self.namp * self.noise(X, Y, Z)
        return d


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


def tube_ops(pts, r0, r1, n=8, k=0.1, op="add", ease=1.0):
    """Tapered tube through control points pts, radius r0 at the start to r1 at the end
    (radius follows (1 - t) ** ease between them)."""
    c = catmull(pts, n)
    m = len(c) - 1
    rs = [r1 + (r0 - r1) * (1.0 - i / m) ** ease for i in range(m + 1)]
    return [(op, Cone(c[i], c[i + 1], rs[i], rs[i + 1]), k) for i in range(m)]


def flame_ops(root, direction, length, r0, sway, k=0.4, tip=None, n=7):
    """An S-curved flame tongue from root along direction, swaying sideways by the vector sway
    (mm), tapering from r0 to a printable tip."""
    root = np.asarray(root, float)
    d = _n(direction)
    s = np.asarray(sway, float)
    pts = [root, root + d * length * 0.33 + s * 0.45, root + d * length * 0.68 - s * 0.35,
           root + d * length + s * 0.6]
    rt = config.r_haft(0.45) if tip is None else tip
    return tube_ops(pts, r0, rt, n=n, k=k, ease=1.6)


def crag(seed, cell=1.5):
    n = Noise3(cell, seed)
    return lambda X, Y, Z: 0.55 * n(X, Y, Z) - 0.25 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8))


def rock(c, radii, R=None, seed=1, amp=0.6, cell=1.5):
    """A cragged boulder."""
    return Displace(Ellipsoid(c, radii, R), crag(seed, cell), amp)


class HexCrystal(Prim):
    """Hexagonal prism from base along direction, apothem r, total length L, tip pyramid of length
    tip (a fraction of L taken by the point)."""

    def __init__(self, base, direction, L, r, tip=0.3, spin=0.0):
        self.b = np.asarray(base, float)
        self.u, self.v, self.w = frame(direction)
        self.L, self.r, self.tip = float(L), float(r), float(tip) * float(L)
        self.spin = math.radians(spin)

    def bbox(self):
        e = self.r * 1.2
        pts = [self.b + s * e * self.u + t * e * self.v + z * self.w for s in (-1, 1) for t in (-1, 1) for z in (0, self.L)]
        return np.min(pts, 0), np.max(pts, 0)

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.b[0], Y - self.b[1], Z - self.b[2]
        lu = self.u[0] * dx + self.u[1] * dy + self.u[2] * dz
        lv = self.v[0] * dx + self.v[1] * dy + self.v[2] * dz
        lw = self.w[0] * dx + self.w[1] * dy + self.w[2] * dz
        rad = None
        for i in range(3):
            a = self.spin + i * math.pi / 3
            q = np.abs(math.cos(a) * lu + math.sin(a) * lv)
            rad = q if rad is None else np.maximum(rad, q)
        s = self.tip / self.r
        d_side = rad - self.r
        d_tip = (lw - self.L + s * rad) / math.sqrt(1 + s * s)
        return np.maximum(np.maximum(d_side, d_tip), -lw)


def crystal_cluster(base, normal, rng, n=4, L=(3.0, 5.5), r=(0.7, 1.1), spread=28.0, embed=0.8):
    """A few crystals splaying out from base around normal; returned as ("add", prim, k) ops."""
    nrm = _n(normal)
    u, v, _w = frame(nrm)
    ops = []
    for i in range(n):
        a = 2 * math.pi * (i / n) + rng.uniform(-0.4, 0.4)
        tilt = math.radians(spread * (0.3 if i == 0 else rng.uniform(0.6, 1.0)))
        d = _n(nrm * math.cos(tilt) + (u * math.cos(a) + v * math.sin(a)) * math.sin(tilt))
        ln = rng.uniform(*L) * (1.25 if i == 0 else 1.0)
        rr = max(rng.uniform(*r), config.min_feature() * 0.8)
        b = np.asarray(base, float) - d * embed
        ops.append(("add", HexCrystal(b, d, ln + embed, rr, tip=0.28, spin=rng.uniform(0, 60)), 0.15))
    return ops


def groove_cutter(segs, seg_n=24):
    """Union of capsules [(p0, p1, r0, r1), ...] as a Manifold (hull of two spheres each), for
    cutting cracks into a base."""
    from manifold3d import Manifold, OpType
    parts = []
    for p0, p1, r0, r1 in segs:
        s0 = Manifold.sphere(r0, seg_n).translate(tuple(float(x) for x in p0))
        s1 = Manifold.sphere(r1, seg_n).translate(tuple(float(x) for x in p1))
        parts.append(Manifold.batch_hull([s0, s1]))
    return Manifold.batch_boolean(parts, OpType.Add) if len(parts) > 1 else parts[0]


def droplets(f, pts, r, k=0.25):
    """Add spheres (spray, bubbles) at world points pts with radius r (or radii)."""
    rs = np.broadcast_to(np.asarray(r, float), (len(pts),))
    from detailkit.sdf import Sphere
    for p, ri in zip(pts, rs):
        f.add(Sphere(p, max(float(ri), config.min_feature() * 0.6)), k=k)


def ground_manifold(gops, h, zfloor, pad=0.8):
    """Mesh ground ops clipped below zfloor; on a non-manifold marching-cubes result, retry on a
    slightly different grid (as sdf.mesh does for the baseline kit)."""
    from detailkit.sdf import field_from_ops
    last = None
    for s in (1.0, 1.037, 0.963, 1.071):
        g = field_from_ops(gops, h * s, pad=pad + 0.11 * (s - 1.0) * 10)
        g.d = np.maximum(g.d, zfloor - np.broadcast_to(g.grid()[2], g.d.shape)).astype(np.float32)
        try:
            return g.to_manifold()
        except Exception as e:  # manifold3d.ManifoldError
            last = e
    raise last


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


class CurlSheet(Prim):
    """A sheet swept across X along a 2D profile in the (Y, Z) plane: profile [(y, z), ...] with
    half-thickness th[i] at each point, half-width halfw(u) across X (u = 0..1 along the profile),
    and the profile dropping by sag * X**2 toward the sides."""

    def __init__(self, prof, th, halfw, sag=0.0, x0=0.0, R=0.8):
        self.p = np.asarray(prof, float)
        self.th = np.asarray(th, float)
        self.halfw, self.sag, self.x0, self.Rr = halfw, float(sag), float(x0), float(R)
        L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(self.p, axis=0), axis=1))]
        self.u = L / L[-1]
        self.wmax = float(np.max(halfw(np.linspace(0, 1, 41))))

    def bbox(self):
        t = self.th.max()
        lo = np.array([self.x0 - self.wmax - 1, self.p[:, 0].min() - t - 1, self.p[:, 1].min() - t - self.sag * self.wmax ** 2 - 1])
        hi = np.array([self.x0 + self.wmax + 1, self.p[:, 0].max() + t + 1, self.p[:, 1].max() + t + 1])
        return lo, hi

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        xx = X - self.x0
        Zs = Z + self.sag * xx * xx
        best = np.full(X.shape, 1e9, np.float32)
        bu = np.zeros(X.shape, np.float32)
        for i in range(len(self.p) - 1):
            a, b = self.p[i], self.p[i + 1]
            ab = b - a
            L2 = float(ab @ ab) + 1e-12
            t = np.clip(((Y - a[0]) * ab[0] + (Zs - a[1]) * ab[1]) / L2, 0.0, 1.0)
            dy, dz = Y - (a[0] + ab[0] * t), Zs - (a[1] + ab[1] * t)
            d = np.sqrt(dy * dy + dz * dz) - (self.th[i] + (self.th[i + 1] - self.th[i]) * t)
            better = d < best
            best = np.where(better, d, best)
            bu = np.where(better, self.u[i] + (self.u[i + 1] - self.u[i]) * t, bu)
        hw = self.halfw(bu)  # halfw must accept arrays
        dx = np.abs(xx) - hw
        r = self.Rr
        a = np.maximum(best + r, 0.0)
        b = np.maximum(dx + r, 0.0)
        return np.where((best + r > 0) & (dx + r > 0), np.sqrt(a * a + b * b) - r, np.maximum(best, dx)) * 0.9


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
