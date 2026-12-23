"""Vectorized signed-distance modeling kernel and narrow-band mesher.

Convention: distance is negative inside, positive outside, in millimeters.
Every node carries a conservative axis-aligned bounding box of its solid
(the region where d <= 0, plus any displacement amplitude). Combinators use
the boxes to skip children that cannot affect a chunk of sample points, so a
figure built from a few thousand primitives meshes in seconds.

Values far from a node (farther than BAND) are clamped to +BAND. That keeps the
sign correct everywhere and the value exact near the surface, which is all the
mesher needs.
"""
import math

import numpy as np

BAND = 1.5  # mm; set by mesh() from the voxel size


# ------------------------------------------------------------------ node
class Node:
    __slots__ = ("f", "lo", "hi")

    def __init__(self, f, lo, hi):
        self.f = f
        self.lo = np.asarray(lo, float)
        self.hi = np.asarray(hi, float)

    def __call__(self, P):
        return self.f(P)

    def __or__(self, o):
        return union(self, o)

    def __sub__(self, o):
        return subtract(self, o)

    def __and__(self, o):
        return intersect(self, o)


def _overlap(lo, hi, plo, phi, m):
    return np.all(lo - m <= phi) and np.all(hi + m >= plo)


def _contains(lo, hi, plo, phi, m):
    return np.all(lo - m <= plo) and np.all(hi + m >= phi)


def _sub_eval(node, P, m):
    """Evaluate node on the points of P within its box (+m). Returns (idx or None, values) or None."""
    if len(P) == 0:
        return None
    plo, phi = P.min(0), P.max(0)
    if not _overlap(node.lo, node.hi, plo, phi, m):
        return None
    if _contains(node.lo, node.hi, plo, phi, m):
        return None, node.f(P)
    mask = np.all((P >= node.lo - m) & (P <= node.hi + m), axis=1)
    idx = np.nonzero(mask)[0]
    if len(idx) == 0:
        return None
    return idx, node.f(P[idx])


def _bb_union(nodes, pad=0.0):
    lo = np.min([n.lo for n in nodes], axis=0) - pad
    hi = np.max([n.hi for n in nodes], axis=0) + pad
    return lo, hi


# ------------------------------------------------------------------ combinators
def _smin(a, b, k):
    if k <= 0:
        return np.minimum(a, b)
    h = np.maximum(k - np.abs(a - b), 0.0) / k
    return np.minimum(a, b) - h * h * k * 0.25


def _smax(a, b, k):
    return -_smin(-a, -b, k)


def union(*nodes, k=0.0):
    nodes = [n for n in _flat(nodes) if n is not None]
    if not nodes:
        return None
    if len(nodes) == 1:
        return nodes[0]
    if len(nodes) > 8:  # balanced tree so box culling prunes early
        mid = len(nodes) // 2
        nodes = [union(*_spatial_sort(nodes)[:mid], k=k), union(*_spatial_sort(nodes)[mid:], k=k)]
    lo, hi = _bb_union(nodes)

    def f(P):
        d = np.full(len(P), BAND)
        m = BAND + k
        for n in nodes:
            r = _sub_eval(n, P, m)
            if r is None:
                continue
            idx, v = r
            if idx is None:
                d = _smin(d, v, k)
            else:
                d[idx] = _smin(d[idx], v, k)
        return d

    return Node(f, lo, hi)


def _flat(items):
    for it in items:
        if isinstance(it, (list, tuple)):
            yield from _flat(it)
        else:
            yield it


def _spatial_sort(nodes):
    c = np.array([(n.lo + n.hi) / 2 for n in nodes])
    ext = c.max(0) - c.min(0)
    ax = int(np.argmax(ext))
    return [nodes[i] for i in np.argsort(c[:, ax], kind="stable")]


def subtract(a, *cutters, k=0.0):
    cutters = [c for c in _flat(cutters) if c is not None]
    if not cutters:
        return a
    b = union(*cutters)

    def f(P):
        d = a.f(P)
        r = _sub_eval(b, P, BAND + k)
        if r is not None:
            idx, v = r
            if idx is None:
                d = _smax(d, -v, k)
            else:
                d[idx] = _smax(d[idx], -v, k)
        return d

    return Node(f, a.lo, a.hi)


def intersect(a, b, k=0.0):
    lo, hi = np.maximum(a.lo, b.lo), np.minimum(a.hi, b.hi)

    def f(P):
        return _smax(a.f(P), b.f(P), k)

    return Node(f, lo, hi)


def offset(a, r):
    """Grow (r > 0) or shrink (r < 0) a solid."""
    return Node(lambda P: a.f(P) - r, a.lo - max(r, 0), a.hi + max(r, 0))


def shell(a, t):
    return Node(lambda P: np.abs(a.f(P)) - t / 2, a.lo - t, a.hi + t)


def displace(a, fn, amp):
    """Move the surface outward by fn(P) (mm, |fn| <= amp). fn is only evaluated near the surface."""
    def f(P):
        d = a.f(P)
        near = np.abs(d) < amp * 2.0 + 0.05
        if near.any():
            d[near] = d[near] - fn(P[near])
        return d

    return Node(f, a.lo - amp, a.hi + amp)


def translate(a, t):
    t = np.asarray(t, float)
    return Node(lambda P: a.f(P - t), a.lo + t, a.hi + t)


def scale(a, s):
    s = float(s)
    return Node(lambda P: a.f(P / s) * s, a.lo * s, a.hi * s)


def transform(a, R, t=(0, 0, 0)):
    """World = R @ local + t (R is a rotation matrix)."""
    R = np.asarray(R, float)
    t = np.asarray(t, float)
    lo, hi = _xform_box(a.lo, a.hi, R, t)
    return Node(lambda P: a.f((P - t) @ R), lo, hi)


def mirror_x(a):
    flip = np.array([-1.0, 1.0, 1.0])
    return Node(lambda P: a.f(P * flip), np.array([-a.hi[0], a.lo[1], a.lo[2]]),
                np.array([-a.lo[0], a.hi[1], a.hi[2]]))


def sym(a, k=0.0):
    return union(a, mirror_x(a), k=k)


def warp(a, fn, pad):
    """General domain warp: d(P) = a(fn(P)). pad enlarges the box."""
    return Node(lambda P: a.f(fn(P)), a.lo - pad, a.hi + pad)


def _xform_box(lo, hi, R, t):
    c = np.array([[x, y, z] for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
    w = c @ R.T + t
    return w.min(0), w.max(0)


# ------------------------------------------------------------------ frames
def rot(axis, deg):
    axis = np.asarray(axis, float)
    axis = axis / np.linalg.norm(axis)
    a = math.radians(deg)
    x, y, z = axis
    c, s, C = math.cos(a), math.sin(a), 1 - math.cos(a)
    return np.array([[c + x * x * C, x * y * C - z * s, x * z * C + y * s],
                     [y * x * C + z * s, c + y * y * C, y * z * C - x * s],
                     [z * x * C - y * s, z * y * C + x * s, c + z * z * C]])


def rot_xyz(rx=0.0, ry=0.0, rz=0.0):
    return rot((0, 0, 1), rz) @ rot((0, 1, 0), ry) @ rot((1, 0, 0), rx)


def frame_z(z, x_hint=(1, 0, 0)):
    """Rotation whose local Z is z and local X is as close as possible to x_hint."""
    z = np.asarray(z, float)
    z = z / np.linalg.norm(z)
    x = np.asarray(x_hint, float)
    x = x - z * (x @ z)
    if np.linalg.norm(x) < 1e-6:
        x = np.array([0, 1.0, 0]) - z * z[1]
        if np.linalg.norm(x) < 1e-6:
            x = np.array([1.0, 0, 0]) - z * z[0]
    x = x / np.linalg.norm(x)
    y = np.cross(z, x)
    return np.stack([x, y, z], axis=1)


def unit(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


# ------------------------------------------------------------------ primitives
def sphere(c, r):
    c = np.asarray(c, float)
    return Node(lambda P: np.linalg.norm(P - c, axis=1) - r, c - r, c + r)


def ellipsoid(c, radii, R=None):
    c = np.asarray(c, float)
    r = np.asarray(radii, float)
    if R is None:
        def f(P):
            q = (P - c) / r
            k0 = np.linalg.norm(q, axis=1)
            k1 = np.linalg.norm(q / r, axis=1) + 1e-12
            return k0 * (k0 - 1.0) / k1
        return Node(f, c - r, c + r)
    R = np.asarray(R, float)
    base = ellipsoid((0, 0, 0), r)
    return transform(base, R, c)


def round_cone(a, b, ra, rb):
    """Exact SDF of the convex hull of two spheres (capsule when ra == rb)."""
    a = np.asarray(a, float)
    b = np.asarray(b, float)
    ba = b - a
    l2 = float(ba @ ba)
    if l2 < 1e-12:
        return sphere(a, max(ra, rb))
    if abs(ra - rb) >= math.sqrt(l2) * 0.999:
        return sphere(a, ra) if ra > rb else sphere(b, rb)
    rr = ra - rb
    a2 = l2 - rr * rr
    il2 = 1.0 / l2

    def f(P):
        pa = P - a
        y = pa @ ba
        z = y - l2
        x2 = np.sum((pa * l2 - np.outer(y, ba)) ** 2, axis=1)
        y2 = y * y * l2
        z2 = z * z * l2
        k = math.copysign(1.0, rr) * rr * rr * x2
        d = (np.sqrt(np.maximum(x2 * a2 * il2, 0)) + y * rr) * il2 - ra
        c1 = np.sign(z) * a2 * z2 > k
        c2 = (~c1) & (np.sign(y) * a2 * y2 < k)
        d[c1] = np.sqrt(x2[c1] + z2[c1]) * il2 - rb
        d[c2] = np.sqrt(x2[c2] + y2[c2]) * il2 - ra
        return d

    lo = np.minimum(a - ra, b - rb)
    hi = np.maximum(a + ra, b + rb)
    return Node(f, lo, hi)


capsule = round_cone


def catmull(points, n=6):
    """Centripetal-ish Catmull-Rom resampling through points (uniform parametrization)."""
    P = np.asarray(points, float)
    if len(P) < 3:
        t = np.linspace(0, 1, n + 1)[:, None]
        return P[0] + (P[-1] - P[0]) * t
    ext = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(ext) - 2):
        p0, p1, p2, p3 = ext[i - 1], ext[i], ext[i + 1], ext[i + 2]
        for t in np.linspace(0, 1, n, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 +
                              (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(P[-1])
    return np.array(out)


def tube(points, radii, n=6, k=0.0, smooth=True):
    """Continuous tapered tube along a smooth curve through points.

    radii: scalar, one radius per control point, or a callable r(t) with t in [0, 1]
    along the curve (used for muscle profiles).
    """
    P = catmull(points, n) if smooth else np.asarray(points, float)
    m = len(P)
    t = np.linspace(0, 1, m)
    if callable(radii):
        r = np.array([radii(x) for x in t])
    elif np.isscalar(radii):
        r = np.full(m, float(radii))
    else:
        rc = np.asarray(radii, float)
        r = np.interp(t, np.linspace(0, 1, len(rc)), rc)
    segs = [round_cone(P[i], P[i + 1], r[i], r[i + 1]) for i in range(m - 1)]
    return union(*segs, k=k)


def box(c, half, R=None, round=0.0):
    """Rounded box; half = half extents (before rounding is subtracted)."""
    c = np.asarray(c, float)
    hb = np.asarray(half, float) - round

    def f0(P):
        q = np.abs(P) - hb
        return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - round

    h = np.asarray(half, float)
    base = Node(f0, -h, h)
    if R is None:
        return translate(base, c)
    return transform(base, R, c)


def cylinder(a, b, r, round=0.0):
    """Capped cylinder between points a and b."""
    a = np.asarray(a, float)
    b = np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    hh = L / 2

    def f0(P):
        d0 = np.sqrt(P[:, 0] ** 2 + P[:, 1] ** 2) - (r - round)
        d1 = np.abs(P[:, 2]) - (hh - round)
        return np.minimum(np.maximum(d0, d1), 0) + np.sqrt(np.maximum(d0, 0) ** 2 + np.maximum(d1, 0) ** 2) - round

    base = Node(f0, np.array([-r, -r, -hh]), np.array([r, r, hh]))
    return transform(base, frame_z(b - a), (a + b) / 2)


def cone_frustum(a, b, ra, rb):
    """Capped cone (sharp edges) between a (radius ra) and b (radius rb)."""
    a = np.asarray(a, float)
    b = np.asarray(b, float)
    h = float(np.linalg.norm(b - a))

    def f0(P):
        q = np.stack([np.sqrt(P[:, 0] ** 2 + P[:, 1] ** 2), P[:, 2]], 1)
        return _sd_poly2(q, np.array([[0, 0], [ra, 0], [rb, h], [0, h]], float))

    rm = max(ra, rb)
    base = Node(f0, np.array([-rm, -rm, 0]), np.array([rm, rm, h]))
    return transform(base, frame_z(b - a), a)


def torus(c, R_major, r_minor, axis=(0, 0, 1)):
    def f0(P):
        q = np.sqrt(P[:, 0] ** 2 + P[:, 1] ** 2) - R_major
        return np.sqrt(q * q + P[:, 2] ** 2) - r_minor

    e = R_major + r_minor
    base = Node(f0, np.array([-e, -e, -r_minor]), np.array([e, e, r_minor]))
    return transform(base, frame_z(axis), c)


def plane(point, normal):
    """Half-space behind the plane (solid where (P - point) . n < 0). Unbounded box."""
    n = unit(normal)
    p0 = np.asarray(point, float)
    big = 1e3
    return Node(lambda P: (P - p0) @ n, np.full(3, -big), np.full(3, big))


# ------------------------------------------------------------------ 2D
def _sd_poly2(q, V):
    """Exact signed distance from 2D points q (N,2) to polygon V (M,2)."""
    d = np.sum((q - V[0]) ** 2, axis=1)
    s = np.ones(len(q))
    M = len(V)
    for i in range(M):
        j = i - 1
        e = V[j] - V[i]
        w = q - V[i]
        t = np.clip((w @ e) / (e @ e), 0, 1)
        b = w - np.outer(t, e)
        d = np.minimum(d, np.sum(b * b, axis=1))
        c1 = q[:, 1] >= V[i, 1]
        c2 = q[:, 1] < V[j, 1]
        c3 = e[0] * w[:, 1] > e[1] * w[:, 0]
        flip = (c1 & c2 & c3) | (~c1 & ~c2 & ~c3)
        s[flip] *= -1
    return s * np.sqrt(d)


def prism(poly2, thickness, R=None, c=(0, 0, 0), round=0.0):
    """Polygon (x, y) extruded symmetrically along local z by thickness, edge-rounded by `round`."""
    V = np.asarray(poly2, float)
    hz = thickness / 2 - round

    def f0(P):
        d2 = _sd_poly2(P[:, :2], V) + round
        dz = np.abs(P[:, 2]) - hz
        return np.minimum(np.maximum(d2, dz), 0) + np.sqrt(np.maximum(d2, 0) ** 2 + np.maximum(dz, 0) ** 2) - round

    lo = np.array([V[:, 0].min(), V[:, 1].min(), -thickness / 2])
    hi = np.array([V[:, 0].max(), V[:, 1].max(), thickness / 2])
    base = Node(f0, lo, hi)
    R = np.eye(3) if R is None else R
    return transform(base, R, c)


def prism_xz(poly_xz, thickness, y=0.0, round=0.0):
    """Polygon in the XZ plane, extruded along Y (centered on y)."""
    R = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float).T  # local x->X, local y->Z, local z->Y
    R = np.stack([[1, 0, 0], [0, 0, 1], [0, 1, 0]], axis=1).astype(float)
    return prism(poly_xz, thickness, R, (0, y, 0), round)


def revolve(profile_rz, c=(0, 0, 0), axis=(0, 0, 1)):
    """Solid of revolution of a closed (r, z) profile (r >= 0)."""
    V = np.asarray(profile_rz, float)

    def f0(P):
        q = np.stack([np.sqrt(P[:, 0] ** 2 + P[:, 1] ** 2), P[:, 2]], 1)
        return _sd_poly2(q, V)

    rm = V[:, 0].max()
    base = Node(f0, np.array([-rm, -rm, V[:, 1].min()]), np.array([rm, rm, V[:, 1].max()]))
    return transform(base, frame_z(axis), c)


def bitmap_relief(mask, px_mm, depth, origin, round=0.0):
    """Engrave/emboss shape from a 2D boolean bitmap (rows = +y downward), extruded along z.

    origin: world (x, y, z) of the bitmap's center on its bottom face; extrudes +z by depth.
    """
    from scipy import ndimage
    inside = ndimage.distance_transform_edt(mask)
    outside = ndimage.distance_transform_edt(~mask)
    sd = (outside - inside) * px_mm  # signed distance in mm, negative inside
    H, W = mask.shape
    ox, oy, oz = origin

    def f(P):
        u = (P[:, 0] - ox) / px_mm + W / 2
        v = (oy - P[:, 1]) / px_mm + H / 2
        ui = np.clip(u, 0, W - 1.001)
        vi = np.clip(v, 0, H - 1.001)
        i0, j0 = vi.astype(int), ui.astype(int)
        fu, fv = ui - j0, vi - i0
        d2 = (sd[i0, j0] * (1 - fu) * (1 - fv) + sd[i0, j0 + 1] * fu * (1 - fv) +
              sd[i0 + 1, j0] * (1 - fu) * fv + sd[i0 + 1, j0 + 1] * fu * fv)
        out = np.maximum(np.abs(u - ui), np.abs(v - vi)) * px_mm
        d2 = d2 + out
        dz = np.abs(P[:, 2] - (oz + depth / 2)) - depth / 2
        return np.minimum(np.maximum(d2, dz), 0) + np.sqrt(np.maximum(d2, 0) ** 2 + np.maximum(dz, 0) ** 2)

    lo = np.array([ox - W * px_mm / 2, oy - H * px_mm / 2, oz])
    hi = np.array([ox + W * px_mm / 2, oy + H * px_mm / 2, oz + depth])
    return Node(f, lo, hi)


# ------------------------------------------------------------------ noise
def _hash3(ix, iy, iz, seed):
    h = (ix * 73856093) ^ (iy * 19349663) ^ (iz * 83492791) ^ (seed * 2654435761)
    h = h & 0xFFFFFFFF
    h = ((h ^ (h >> 15)) * 2246822519) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 3266489917) & 0xFFFFFFFF
    h = h ^ (h >> 16)
    return (h & 0xFFFFFF) / float(0xFFFFFF)


def vnoise(P, seed=0):
    """Smooth value noise in [0, 1] with unit lattice spacing."""
    fl = np.floor(P)
    i = fl.astype(np.int64)
    f = P - fl
    u = f * f * (3 - 2 * f)
    out = np.zeros(len(P))
    for dx in (0, 1):
        wx = u[:, 0] if dx else 1 - u[:, 0]
        for dy in (0, 1):
            wy = u[:, 1] if dy else 1 - u[:, 1]
            for dz in (0, 1):
                wz = u[:, 2] if dz else 1 - u[:, 2]
                out += wx * wy * wz * _hash3(i[:, 0] + dx, i[:, 1] + dy, i[:, 2] + dz, seed)
    return out


def fbm(P, octaves=3, seed=0):
    tot, amp, norm = np.zeros(len(P)), 1.0, 0.0
    for o in range(octaves):
        tot += amp * vnoise(P * (2 ** o), seed + o * 17)
        norm += amp
        amp *= 0.5
    return tot / norm


def cells(P, seed=0):
    """Voronoi (F1, F2, cell id) for 3D points on a unit lattice with jittered feature points."""
    fl = np.floor(P).astype(np.int64)
    best1 = np.full(len(P), 1e9)
    best2 = np.full(len(P), 1e9)
    cid = np.zeros(len(P))
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                gx, gy, gz = fl[:, 0] + dx, fl[:, 1] + dy, fl[:, 2] + dz
                jx = _hash3(gx, gy, gz, seed)
                jy = _hash3(gx, gy, gz, seed + 1)
                jz = _hash3(gx, gy, gz, seed + 2)
                fp = np.stack([gx + jx, gy + jy, gz + jz], 1)
                d = np.linalg.norm(P - fp, axis=1)
                c2 = d < best2
                new1 = d < best1
                best2 = np.where(new1, best1, np.where(c2, d, best2))
                cid = np.where(new1, jx * 7.0 + jy * 3.0 + jz, cid)
                best1 = np.where(new1, d, best1)
    return best1, best2, cid


# ------------------------------------------------------------------ mesher
def mesh(node, voxel=0.1, block=8, bounds=None, verbose=False, frag_min=0.05, _retry=0):
    """Mesh an SDF node to a manifold3d.Manifold with narrow-band marching cubes."""
    global BAND
    from manifold3d import Manifold, Mesh
    from skimage.measure import marching_cubes

    lo, hi = (node.lo, node.hi) if bounds is None else (np.asarray(bounds[0]), np.asarray(bounds[1]))
    lo = lo - 3 * voxel
    hi = hi + 3 * voxel
    n = np.ceil((hi - lo) / voxel).astype(int) + 1
    B = block
    halfdiag = (B - 1) / 2 * voxel * math.sqrt(3)
    BAND = max(1.0, 2.2 * halfdiag + 3 * voxel)
    thr = 1.7 * halfdiag + 2 * voxel
    nb = np.ceil(n / B).astype(int)
    bi = np.stack(np.meshgrid(np.arange(nb[0]), np.arange(nb[1]), np.arange(nb[2]), indexing="ij"), -1).reshape(-1, 3)
    centers = lo + (bi * B + (B - 1) / 2) * voxel
    dc = _eval_chunked(node, centers)
    active = np.abs(dc) < thr
    # fill: inside blocks -BAND, outside +BAND
    coarse = np.where(dc < 0, -BAND, BAND).astype(np.float32).reshape(nb)
    vol = np.repeat(np.repeat(np.repeat(coarse, B, 0), B, 1), B, 2)[:n[0], :n[1], :n[2]].copy()
    act3 = active.reshape(nb)
    # evaluate active blocks grouped in 4x4x4 superblocks for spatial coherence
    off = np.stack(np.meshgrid(np.arange(B), np.arange(B), np.arange(B), indexing="ij"), -1).reshape(-1, 3)
    act_idx = bi[active]
    if verbose:
        print(f"  grid {tuple(n)}  blocks {len(bi)}  active {len(act_idx)}  band {BAND:.2f}")
    sb = act_idx // 4
    order = np.lexsort((sb[:, 0], sb[:, 1], sb[:, 2]))
    act_idx = act_idx[order]
    sb = sb[order]
    keys = sb[:, 0] * 1_000_000 + sb[:, 1] * 1000 + sb[:, 2]
    splits = np.nonzero(np.diff(keys))[0] + 1
    for grp in np.split(act_idx, splits):
        g = (grp[:, None, :] * B + off[None, :, :]).reshape(-1, 3)
        ok = np.all(g < n, axis=1)
        g = g[ok]
        P = lo + g * voxel
        vol[g[:, 0], g[:, 1], g[:, 2]] = node.f(P).astype(np.float32)
    vol[vol == 0.0] = 1e-6  # exact zeros make marching cubes emit duplicate (pinched) vertices
    vol[0, :, :] = vol[-1, :, :] = BAND
    vol[:, 0, :] = vol[:, -1, :] = BAND
    vol[:, :, 0] = vol[:, :, -1] = BAND
    mask = np.repeat(np.repeat(np.repeat(act3, B, 0), B, 1), B, 2)[:n[0], :n[1], :n[2]]
    verts, faces, _, _ = marching_cubes(vol, 0.0, spacing=(voxel,) * 3, mask=mask, allow_degenerate=False)
    del vol, mask
    verts = verts + lo

    def build(f):
        # manifold3d 4 raises ManifoldError on a non-manifold mesh; older versions return an error
        # status instead. Either way the result is treated as "not manifold" and the grid is shifted.
        try:
            return Manifold(Mesh(vert_properties=np.ascontiguousarray(verts, np.float32),
                                 tri_verts=np.ascontiguousarray(f, np.uint32)))
        except Exception:
            return None

    m = build(faces)
    if m is not None and (m.volume() < 0 or (m.status().name == "NoError" and m.volume() == 0)):
        m = build(faces[:, ::-1])
    if (m is None or m.status().name != "NoError") and _retry < 3:
        # rare non-manifold marching-cubes configuration: resample on a slightly shifted grid
        return mesh(node, voxel * 1.031, block, bounds, verbose, frag_min, _retry + 1)
    if m is None:
        raise RuntimeError("sdf.mesh: marching cubes stayed non-manifold after 3 shifted-grid retries")
    return clean(m, frag_min)


def clean(m, frag_min=0.05):
    """Fill enclosed voids and drop loose fragments smaller than frag_min mm^3 (unprintable specks)."""
    from manifold3d import Manifold, OpType
    parts = m.decompose()
    if len(parts) <= 1:
        return m
    keep = [p for p in parts if p.volume() > frag_min]
    if not keep:
        return m
    if hasattr(Manifold, "compose"):  # manifold3d < 4
        return Manifold.compose(keep)
    return Manifold.batch_boolean(keep, OpType.Add)  # parts are disjoint, so the union is the same


def _eval_chunked(node, P, chunk=400_000):
    out = np.empty(len(P))
    for i in range(0, len(P), chunk):
        out[i:i + chunk] = node.f(P[i:i + chunk])
    return out
