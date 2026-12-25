"""Signed-distance voxel modelling, meshed with marching cubes into a Manifold.

Negative = inside. Primitives are evaluated only inside their own bounding box plus a blend
margin, so a field can hold hundreds of small parts. Apply a list of parts with Field.apply_ops (or
field_from_ops): it widens each part's window to the largest blend radius a later part applies to
it, so no blend ends in a step at a window edge (#99).
"""
import math

import numpy as np
from manifold3d import Manifold, Mesh, OpType
from scipy.ndimage import map_coordinates
from skimage.measure import marching_cubes

FAR = 1.0e3


def smin(a, b, k):
    """Polynomial smooth minimum (smooth union) with blend radius k."""
    if k <= 0:
        return np.minimum(a, b)
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0.0, 1.0)
    return b * (1 - h) + a * h - k * h * (1 - h)


def smax(a, b, k):
    return -smin(-a, -b, k)


def rot_matrix(rx=0.0, ry=0.0, rz=0.0):
    """Rotation matrix for X, then Y, then Z rotations in degrees."""
    x, y, z = (math.radians(t) for t in (rx, ry, rz))
    Rx = np.array([[1, 0, 0], [0, math.cos(x), -math.sin(x)], [0, math.sin(x), math.cos(x)]])
    Ry = np.array([[math.cos(y), 0, math.sin(y)], [0, 1, 0], [-math.sin(y), 0, math.cos(y)]])
    Rz = np.array([[math.cos(z), -math.sin(z), 0], [math.sin(z), math.cos(z), 0], [0, 0, 1]])
    return Rz @ Ry @ Rx


def frame(direction, up=(0, 0, 1)):
    """Orthonormal frame (u, v, w) with w along direction."""
    w = np.asarray(direction, float)
    w = w / np.linalg.norm(w)
    up = np.asarray(up, float)
    if abs(np.dot(up, w)) > 0.95:
        up = np.array([1.0, 0, 0]) if abs(w[0]) < 0.9 else np.array([0, 1.0, 0])
    u = np.cross(up, w)
    u /= np.linalg.norm(u)
    v = np.cross(w, u)
    return u, v, w


# ------------------------------------------------------------------ primitives
class Prim:
    pad = 0.0

    def bbox(self):
        raise NotImplementedError

    def __call__(self, X, Y, Z):
        raise NotImplementedError


class Sphere(Prim):
    def __init__(self, c, r):
        self.c, self.r = np.asarray(c, float), float(r)

    def bbox(self):
        return self.c - self.r, self.c + self.r

    def __call__(self, X, Y, Z):
        return np.sqrt((X - self.c[0]) ** 2 + (Y - self.c[1]) ** 2 + (Z - self.c[2]) ** 2) - self.r


class Ellipsoid(Prim):
    """Ellipsoid with radii (rx, ry, rz) in its local frame; R maps local to world."""

    def __init__(self, c, radii, R=None):
        self.c, self.rad = np.asarray(c, float), np.asarray(radii, float)
        self.R = np.eye(3) if R is None else np.asarray(R, float)

    def bbox(self):
        ext = np.abs(self.R) @ self.rad
        return self.c - ext, self.c + ext

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        a, b, c = self.rad
        k0 = np.sqrt((lx / a) ** 2 + (ly / b) ** 2 + (lz / c) ** 2)
        k1 = np.sqrt((lx / a ** 2) ** 2 + (ly / b ** 2) ** 2 + (lz / c ** 2) ** 2) + 1e-9
        return k0 * (k0 - 1.0) / k1


class Cone(Prim):
    """Round cone (tapered capsule) from a (radius ra) to b (radius rb)."""

    def __init__(self, a, b, ra, rb=None):
        self.a, self.b = np.asarray(a, float), np.asarray(b, float)
        self.ra = float(ra)
        self.rb = float(ra if rb is None else rb)

    def bbox(self):
        r = max(self.ra, self.rb)
        return np.minimum(self.a, self.b) - r, np.maximum(self.a, self.b) + r

    def __call__(self, X, Y, Z):
        ba = self.b - self.a
        L2 = float(ba @ ba) + 1e-12
        px, py, pz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        t = np.clip((px * ba[0] + py * ba[1] + pz * ba[2]) / L2, 0.0, 1.0)
        qx, qy, qz = px - ba[0] * t, py - ba[1] * t, pz - ba[2] * t
        return np.sqrt(qx * qx + qy * qy + qz * qz) - (self.ra + (self.rb - self.ra) * t)


class Box(Prim):
    """Rounded box: center c, half extents e, rounding r, local-to-world rotation R."""

    def __init__(self, c, e, r=0.0, R=None):
        self.c, self.e, self.r = np.asarray(c, float), np.asarray(e, float), float(r)
        self.R = np.eye(3) if R is None else np.asarray(R, float)

    def bbox(self):
        ext = np.abs(self.R) @ self.e
        return self.c - ext, self.c + ext

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        q = [np.abs(R[0, i] * dx + R[1, i] * dy + R[2, i] * dz) - (self.e[i] - self.r) for i in range(3)]
        out = np.sqrt(sum(np.maximum(qi, 0.0) ** 2 for qi in q))
        inside = np.minimum(np.maximum(np.maximum(q[0], q[1]), q[2]), 0.0)
        return out + inside - self.r


class Func(Prim):
    """Arbitrary distance function fn(X, Y, Z) valid inside the box lo..hi."""

    def __init__(self, fn, lo, hi):
        self.fn, self.lo, self.hi = fn, np.asarray(lo, float), np.asarray(hi, float)

    def bbox(self):
        return self.lo, self.hi

    def __call__(self, X, Y, Z):
        return self.fn(X, Y, Z)


class Displace(Prim):
    """prim + fn(X, Y, Z); amp bounds |fn|."""

    def __init__(self, prim, fn, amp):
        self.p, self.fn, self.amp = prim, fn, float(amp)

    def bbox(self):
        lo, hi = self.p.bbox()
        return lo - self.amp, hi + self.amp

    def __call__(self, X, Y, Z):
        return self.p(X, Y, Z) + self.fn(X, Y, Z)


# ------------------------------------------------------------------ noise
class Noise3:
    """Smooth value noise on a periodic random lattice (cubic interpolation)."""

    def __init__(self, cell, seed, n=48):
        self.cell, self.n = float(cell), n
        self.g = np.random.default_rng(seed).uniform(-1.0, 1.0, (n, n, n)).astype(np.float32)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        c = np.stack([X / self.cell, Y / self.cell, Z / self.cell]) % self.n
        return map_coordinates(self.g, c.reshape(3, -1), order=3, mode="grid-wrap").reshape(X.shape)


class Noise2:
    def __init__(self, cell, seed, n=64):
        self.cell, self.n = float(cell), n
        self.g = np.random.default_rng(seed).uniform(-1.0, 1.0, (n, n)).astype(np.float32)

    def __call__(self, X, Y):
        X, Y = np.broadcast_arrays(X, Y)
        c = np.stack([X / self.cell, Y / self.cell]) % self.n
        return map_coordinates(self.g, c.reshape(2, -1), order=3, mode="grid-wrap").reshape(X.shape)


# ------------------------------------------------------------------ field
class Field:
    def __init__(self, lo, hi, h):
        self.h = float(h)
        self.lo = np.asarray(lo, float)
        hi = np.asarray(hi, float)
        self.n = (np.ceil((hi - self.lo) / self.h).astype(int) + 1)
        self.d = np.full(tuple(self.n), FAR, np.float32)

    def axes(self, i0=None, i1=None):
        i0 = np.zeros(3, int) if i0 is None else i0
        i1 = self.n if i1 is None else i1
        return [self.lo[k] + self.h * np.arange(i0[k], i1[k]) for k in range(3)]

    def grid(self, i0=None, i1=None):
        return np.meshgrid(*self.axes(i0, i1), indexing="ij", sparse=True)

    def _window(self, lo, hi):
        i0 = np.clip(np.floor((lo - self.lo) / self.h).astype(int), 0, self.n)
        i1 = np.clip(np.ceil((hi - self.lo) / self.h).astype(int) + 1, 0, self.n)
        if np.any(i1 <= i0):
            return None
        return i0, i1

    def apply(self, prim, op="add", k=0.0, reach=0.0):
        """op: add (smooth union), sub (smooth subtraction).

        The primitive is evaluated inside its bounding box plus 1.5 * max(k, reach) + 2 h + prim.pad.
        `reach` is the largest blend radius that a later operation will apply to this part (see
        apply_ops): without it, a part added with a small k has no margin, and a later part blending
        with it over a larger k stops at this part's window edge, leaving a step (#99)."""
        lo, hi = prim.bbox()
        m = 1.5 * max(k, reach) + 2.0 * self.h + prim.pad
        w = self._window(lo - m, hi + m)
        if w is None:
            return
        i0, i1 = w
        sl = tuple(slice(a, b) for a, b in zip(i0, i1))
        X, Y, Z = self.grid(i0, i1)
        v = np.broadcast_to(prim(X, Y, Z), tuple(i1 - i0)).astype(np.float32)
        cur = self.d[sl]
        if op == "add":
            self.d[sl] = smin(cur, v, k)
        elif op == "sub":
            self.d[sl] = smax(cur, -v, k)
        else:
            raise ValueError(op)

    def blend_reach(self, ops):
        """For each op [(op, prim, k), ...], the largest blend radius k_j of any later op j whose
        window reaches within 1.5 k_j of this op's bounding box (0 if none)."""
        n = len(ops)
        reach = np.zeros(n)
        if n == 0:
            return reach
        boxes = [p.bbox() for _op, p, _k in ops]
        lo = np.array([np.asarray(b[0], float) for b in boxes])
        hi = np.array([np.asarray(b[1], float) for b in boxes])
        for j in range(1, n):
            kj = float(ops[j][2])
            if kj <= 0:
                continue
            e = 1.5 * kj
            w = e + 2.0 * self.h + ops[j][1].pad  # half-margin of op j's own window
            touch = np.all(lo[:j] - e <= hi[j] + w, 1) & np.all(hi[:j] + e >= lo[j] - w, 1)
            reach[:j][touch] = np.maximum(reach[:j][touch], kj)
        return reach

    def apply_ops(self, ops):
        """Apply [(op, prim, k), ...] in order, each evaluated over a window wide enough for every
        later blend that touches it (#99)."""
        for (op, p, k), r in zip(ops, self.blend_reach(ops)):
            self.apply(p, op, k, reach=r)

    def add(self, prim, k=0.0):
        self.apply(prim, "add", k)

    def sub(self, prim, k=0.0):
        self.apply(prim, "sub", k)

    def clip(self, prim):
        """Intersection with prim over the whole field (hard)."""
        X, Y, Z = self.grid()
        self.d = np.maximum(self.d, np.broadcast_to(prim(X, Y, Z), self.d.shape).astype(np.float32))

    def sample(self, pts):
        """Trilinear sample of the field at world points (N, 3)."""
        c = ((np.asarray(pts, float) - self.lo) / self.h).T
        return map_coordinates(self.d, c, order=1, mode="nearest")

    def surface_point(self, origin, direction, t_max=40.0):
        """Last zero crossing from inside to outside within t_max, walking from origin (inside) along direction: the
        outermost surface, so a feature already added to the field is hit in place of the body under it. None if there is none."""
        d = np.asarray(direction, float)
        d /= np.linalg.norm(d)
        ts = np.arange(0.0, t_max, self.h * 0.5)
        vals = self.sample(np.asarray(origin, float) + ts[:, None] * d)
        idx = np.nonzero((vals[:-1] < 0) & (vals[1:] >= 0))[0]
        if len(idx) == 0:
            return None
        i = idx[-1]
        t = ts[i] + (ts[i + 1] - ts[i]) * vals[i] / (vals[i] - vals[i + 1])
        return np.asarray(origin, float) + t * d

    def fill_voids(self):
        """Make every pocket of outside space that does not reach the edge of the grid solid (a sealed void traps
        resin and prints as a thin skin over a hole). Returns the number of pockets filled."""
        from scipy.ndimage import label
        lab, n = label(self.d > 0)
        edge = np.unique(np.concatenate([lab[i].ravel() for i in (0, -1)] + [lab[:, i].ravel() for i in (0, -1)] + [lab[:, :, i].ravel() for i in (0, -1)]))
        inner = (lab > 0) & ~np.isin(lab, edge)
        self.d[inner] = -0.5 * self.h
        return n - int((edge > 0).sum())

    def to_manifold(self):
        d = np.pad(self.d, 1, constant_values=FAR)
        if d.min() >= 0:
            return Manifold()
        v, f, _, _ = marching_cubes(d, 0.0, spacing=(self.h,) * 3, allow_degenerate=False)
        v = v + (self.lo - self.h)
        f = f[:, ::-1].copy()  # outward normals for a field that is negative inside
        m = Manifold(Mesh(vert_properties=np.ascontiguousarray(v, np.float32),
                          tri_verts=np.ascontiguousarray(f, np.uint32)))
        if m.volume() < 0:
            f = f[:, ::-1].copy()
            m = Manifold(Mesh(vert_properties=np.ascontiguousarray(v, np.float32),
                              tri_verts=np.ascontiguousarray(f, np.uint32)))
        # drop sub-voxel slivers that marching cubes leaves at the tips of fine relief
        parts = m.decompose()
        if len(parts) > 1:
            m = Manifold.batch_boolean([p for p in parts if p.volume() > 20 * self.h ** 3] or parts[:1],
                                       OpType.Add)
        return m


class OpList:
    """Records add/sub calls with the Field signature, for a later Field.apply_ops(rec.ops)."""

    def __init__(self):
        self.ops = []

    def add(self, prim, k=0.0):
        self.ops.append(("add", prim, k))

    def sub(self, prim, k=0.0):
        self.ops.append(("sub", prim, k))


def field_from_ops(ops, h, pad=0.5):
    """Build a field sized to the bounding box of ops [(op, prim, k), ...] and mesh it."""
    los, his = zip(*[p.bbox() for op, p, _k in ops if op == "add"])
    lo, hi = np.min(los, 0) - pad, np.max(his, 0) + pad
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    return f


class Local:
    """Places primitives given in a local frame: world = c + s * R @ local (R a rotation)."""

    def __init__(self, c, R, s=1.0):
        self.c, self.R, self.s = np.asarray(c, float), np.asarray(R, float), float(s)

    def p(self, q):
        return self.c + self.s * (self.R @ np.asarray(q, float))

    def sphere(self, q, r):
        return Sphere(self.p(q), r * self.s)

    def ell(self, q, radii, R=None):
        return Ellipsoid(self.p(q), np.asarray(radii, float) * self.s, self.R if R is None else self.R @ R)

    def cone(self, a, b, ra, rb=None):
        return Cone(self.p(a), self.p(b), ra * self.s, (ra if rb is None else rb) * self.s)

    def box(self, q, e, r=0.0, R=None):
        return Box(self.p(q), np.asarray(e, float) * self.s, r * self.s, self.R if R is None else self.R @ R)
