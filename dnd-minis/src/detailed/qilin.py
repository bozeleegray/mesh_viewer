"""Qilin, Large, 50 mm base: the auspicious beast of Chinese legend, which appears when a sage is born and is so
gentle that it walks on clouds rather than bend a blade of grass. It steps out of a bank of cloud over a meadow, one
fore hoof raised, head turned, beside the jade book it brought to the house of Confucius.

Body: lofted sections (`Loft`) for a deer's barrel and arched neck, with separate muscles over the shoulder, haunch
and gaskin, slender legs and cloven hooves with dewclaws.
Scales (`_scales`): centres spread evenly over the skin by repulsion, each a tilted fish scale lying along a flow
field (down the neck, back along the body, down the limbs), so they overlap and follow every muscle. Broad plates run
down the throat and under the belly.
Head: a dragon's, short and broad: open jaws with fangs and a curled tongue, a bulbous nose, flaming brows, spiral
curls on the cheeks, long whiskers, a beard and branching antlers. It is meshed on a finer grid and set into the rest.
Fire: every tongue is a flat, S-curved blade (`_lock`): the mane, the plumes at shoulder, stifle and hock, and the
tail, carried high and ending in a fan of separate flames.

Base: ruyi clouds, each a coiled volute (`_volute`), linked by streamers into one bank under the hooves; round it a
meadow of upright grass, flowers, lingzhi mushrooms and the book of jade slips.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, Mesh
from scipy.ndimage import label, map_coordinates
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree
from skimage.measure import marching_cubes

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep

META = {"name": "Qilin", "diam": 50.0, "size": "L", "height": 33.9, "color": (196, 162, 84)}
TAGS = {"category": "monster", "race": "qilin", "creature_type": "celestial", "role": "omen",
        "weapons": ["antlers", "hooves", "fire"], "gear": ["jade book"], "armor": "none",
        "features": ["antlers", "dragon head", "scales", "whiskers", "beard", "flames", "cloven hooves", "clouds", "lingzhi"],
        "pose": "stepping over clouds, fore hoof raised, head turned"}
HEAD_TOP = None
BANK = (0.0, 2.6, 6.6, 12.2)  # cloud bank: centre and radii
CLOUD = 1.9  # its height above the base top
SOLE = 3.3  # level of the planted hooves


def _curve(pts, n):
    """Catmull-Rom curve through the rows of pts (any number of columns), n samples."""
    p = np.asarray(pts, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for u in np.linspace(0, len(p) - 3 - 1e-9, n):
        i = int(u)
        t = u - i
        a, b, c, d = p[i:i + 4]
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return np.array(out)


class Loft(Prim):
    """Tube round a centreline with an egg-shaped section. rows: (x, y, z, half width, height above the line,
    depth below the line). blade: a flat section with round edges, half width = half thickness;
    strand: depth of the lengthwise strands on it, as a fraction of the thickness. `up` fixes which way 'above' points. The ends are closed by round caps."""

    def __init__(self, rows, up, n=14, cap=0.6, blade=False, strand=0.0):
        r = _curve(rows, n)
        self.c, self.r = r[:, :3], np.maximum(r[:, 3:], 0.05)
        T = np.gradient(self.c, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        if up is None:  # carry a frame along the line (round tubes)
            u, U = np.array([0.31, 0.2, 0.9]), []
            for t in self.T:
                u = _n(u - (u @ t) * t)
                U.append(u)
            U = np.array(U)
        else:
            U = np.broadcast_to(np.asarray(up, float), self.c.shape)
        U = U - np.sum(U * self.T, 1)[:, None] * self.T
        self.U = U / np.linalg.norm(U, axis=1)[:, None]
        self.S = np.cross(self.T, self.U)
        self.cap, self.blade, self.strand = cap, blade, strand

    def bbox(self):
        m = self.r.max(1)[:, None]
        return (self.c - m).min(0), (self.c + m).max(0)

    def at(self, t):
        """Interpolated (centre, tangent, up, side, radii) at t in 0..1."""
        q = np.clip(t, 0, 1) * (len(self.c) - 1)
        i = min(int(q), len(self.c) - 2)
        w = q - i
        return [A[i] * (1 - w) + A[i + 1] * w for A in (self.c, self.T, self.U, self.S, self.r)]

    def surf(self, t, ang, sx=1, out=0.0):
        """Surface point at t, `ang` degrees round from the top on the side whose x has the sign sx."""
        c, _T, U, S, r = self.at(t)
        a = math.radians(ang)
        if S[0] * sx < 0:
            S = -S
        v = r[1] if ang <= 90 else r[2]
        nrm = _n(S * math.sin(a) / r[0] + U * math.cos(a) / v)
        return c + S * math.sin(a) * r[0] + U * math.cos(a) * v + nrm * out

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        best = np.full(X.shape, 1e9, np.float32)
        P = [A.astype(np.float32) for A in (X, Y, Z)]
        T_ = np.zeros(X.shape, np.float32)
        for i in range(len(self.c) - 1):
            a, ba = self.c[i], self.c[i + 1] - self.c[i]
            t = np.clip(sum((P[k] - a[k]) * ba[k] for k in range(3)) / float(ba @ ba + 1e-12), 0, 1)
            d2 = sum((P[k] - a[k] - ba[k] * t) ** 2 for k in range(3))
            m = d2 < best
            best[m] = d2[m]
            T_[m] = i + t[m]
        i = np.minimum(T_.astype(int), len(self.c) - 2)
        w = T_ - i
        lerp = lambda A, k: (A[:, k].astype(np.float32)[i] * (1 - w) + A[:, k].astype(np.float32)[i + 1] * w)  # noqa: E731
        d = [P[k] - lerp(self.c, k) for k in range(3)]
        u = sum(d[k] * lerp(self.U, k) for k in range(3))
        s = sum(d[k] * lerp(self.S, k) for k in range(3))
        q = sum(d[k] * lerp(self.T, k) for k in range(3))
        ra = lerp(self.r, 0)
        rb = np.where(u > 0, lerp(self.r, 1), lerp(self.r, 2))
        if self.blade:
            th = ra * (1 + 0.4 * np.clip(1 - (u / rb) ** 2, 0, 1) + self.strand * np.cos(u * 2 * math.pi / 0.72) * np.clip(rb - 0.4, 0, 0.4) / 0.4)
            return np.sqrt(np.maximum(np.abs(u) - np.maximum(rb - ra, 0), 0) ** 2 + s ** 2 + q ** 2) - th
        rc = np.maximum(self.cap * np.minimum(ra, rb), 0.05)
        k0 = np.sqrt((s / ra) ** 2 + (u / rb) ** 2 + (q / rc) ** 2)
        k1 = np.sqrt((s / ra ** 2) ** 2 + (u / rb ** 2) ** 2 + (q / rc ** 2) ** 2) + 1e-6
        # on the axis k0 (k0 - 1) / k1 tends to 0: use the smaller radius there
        return np.where(k0 < 0.25, -0.75 * np.minimum(ra, rb), k0 * (k0 - 1.0) / k1)


def _cord(pts, rs):
    """One smooth round tube through pts (no beads at the joints)."""
    return Loft([(*p, a, a, a) for p, a in zip(pts, rs)], None, n=2 * len(pts), cap=1.0)


def _ell(a, b, ra, rb, k0=0.5):
    """Muscle belly between two points: an ellipsoid along a-b, ra wide and rb deep."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    w = _n(b - a)
    s = _n(np.array([1.0, 0, 0]) - w[0] * w)
    return Ellipsoid((a + b) / 2, (ra, rb, np.linalg.norm(b - a) * k0), np.stack([s, np.cross(w, s), w], 1))


def _lock(p0, d0, L, w, side, bend, t=0.34, n=11, wob=0.1):
    """A lock of hair: a flat blade from p0 leaving along d0 and falling toward `bend`, L long, w its half width
    near the root. `side` is the direction it is broad in."""
    p0, d0, bend, side = np.asarray(p0, float), _n(d0), _n(bend), _n(side)
    t = max(t, config.fdm_pick(0.4, 0.5))
    tip = config.fdm_pick(0.29, 0.5)
    rows = []
    for u in np.linspace(0, 1, 8):
        p = p0 + L * (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) + side * L * wob * math.sin(2 * math.pi * u * 0.95)
        prof = (0.72 + 0.8 * u) if u < 0.35 else (1 - ((u - 0.35) / 0.65) ** 2.1)
        hw = max(tip, w * prof)
        rows.append((*p, max(tip, t * (1 - 0.45 * u * u)), hw, hw))
    return Loft(rows, side, n=n, blade=True, strand=config.fdm_pick(0.17, 0.0))


def _cloven(f, fet, toe, r=1.12, flat=False):
    """Pastern, dewclaws and a cloven hoof from the fetlock to the middle of the sole at `toe`."""
    ax = _n(toe - fet)
    side = _n(np.array([1.0, 0, 0]) - ax * ax[0])
    fwd = np.cross(side, ax)
    if fwd[1] > 0:
        fwd = -fwd
    n = np.array([0, 0, 1.0]) if flat else -ax  # normal of the flat sole
    f.add(Cone(fet, fet + (toe - fet) * 0.6, 0.8, 0.85), k=0.3)
    c = fet + (toe - fet) * 0.5
    L = float(np.linalg.norm(toe - c))

    def horn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        t, s, w = (sum(d[i] * a[i] for i in range(3)) for a in (ax, side, fwd))
        q = np.clip(t / L, 0, 1.2)
        gap = np.clip(0.02 + 0.3 * q + 0.1 * np.clip(w, 0, 2), 0.0, 0.5)  # the cleft, wider toward the toes
        a = np.abs(s) - gap - 0.62
        wall = np.sqrt((a / 0.62) ** 2 + ((w - 0.38 * q) / (r * (0.66 + 0.5 * q))) ** 2) - 1.0
        sole = -sum((v - toe[i] + c[i]) * n[i] for i, v in enumerate(d))
        return smax(smax(wall * 0.55, sole, 0.25), -t - 0.15, 0.5)
    m = 2.4
    f.add(Func(horn, np.minimum(c, toe) - m, np.maximum(c, toe) + m), k=0.08)
    f.add(Ellipsoid(c - ax * 0.05, (1.12, 1.0, 0.72), np.stack([side, fwd, ax], 1)), k=0.25)  # coronet
    for s in (-1, 1):  # dewclaws
        p = fet - fwd * 0.72 + side * 0.42 * s
        f.add(Cone(p, p - fwd * 0.45 + ax * 0.75, 0.42, config.fdm_pick(0.3, 0.45)), k=0.1)
    return ax


def _volute(c, axis, R, hand=1, turn=0.0, depth=0.62, pitch=None):
    """A cloud's curled head: a low dome round `axis`, coiled like a rope from the rim to an eye in the middle."""
    c, w = np.asarray(c, float), _n(axis)
    u = _n(np.cross((0.3, 0.9, 0.1), w))
    v = np.cross(w, u)
    pitch = pitch or max(R / 2.3, config.fdm_pick(0.95, 1.25))

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, e = (sum(d[i] * q[i] for i in range(3)) for q in (u, v, w))
        r = np.sqrt(a * a + b * b)
        ph = r / pitch - hand * (np.arctan2(b, a) + turn) / (2 * math.pi)
        fr = np.abs(ph - np.round(ph)) * 2  # 1 in the middle of the rope, 0 in the groove
        rope = np.sqrt(np.clip(1 - (1 - fr) ** 2, 0, 1))
        rope = np.where(r < 0.42 * pitch, 1.0, rope)
        k = np.sqrt((r / R) ** 2 + (e / (R * depth)) ** 2)
        s = (k - 1.0) * R * depth
        g = config.fdm_pick(0.42, 0.36) * (1 - rope) * np.clip(e / 0.4, 0, 1)
        return (s + g) * 0.72
    return Func(fn, c - R * 1.05, c + R * 1.05)


def _scales(f, spine, rad, up, H, seed):
    """Fish scales over the skin of f, and plates down the throat and belly. spine: dense centreline from the rump to
    the poll; rad: radius there; up: the dorsal direction there."""
    rng = np.random.default_rng(seed)
    v, _, nr, _ = marching_cubes(f.d, 0.0, spacing=(f.h,) * 3)
    v = v + f.lo
    T = _n_rows(np.gradient(spine, axis=0))
    tree = cKDTree(spine)
    arc = np.r_[0, np.cumsum(np.linalg.norm(np.diff(spine, axis=0), axis=1))]

    def frame(p):
        """Belly weight, limb weight and scale weight at the points p, with the nearest spine sample."""
        r, i = tree.query(p)
        dl = p - spine[i]
        down = -np.sum(dl * up[i], 1) / (r + 1e-6)
        z = p[:, 2] - H
        belly = _smoothstep(0.80, 0.86, down) * _smoothstep(1.75, 1.5, r / rad[i]) * np.where(p[:, 1] < -8.0, 1.0, _smoothstep(3.0, 2.3, np.abs(dl[:, 0])))
        belly = belly * np.where(p[:, 1] > 6.5, 0.0, 1.0)
        limb = _smoothstep(15.0, 11.5, z)
        w = _smoothstep(8.6, 10.4, z)
        w = w * np.where((p[:, 1] < -8.6) & (z < 15.4) & (p[:, 0] > 1.6), _smoothstep(-10.8, -8.8, p[:, 1]), 1.0)  # raised fore leg
        return belly, limb, w, i

    b, limb, w, i = frame(v)
    ok = (w > 0.25) & (b < 0.6)
    P, I, lm = v[ok], i[ok], limb[ok]
    pitch = config.fdm_pick(1.28, 1.6) * (1 - 0.18 * lm) * (1 - 0.2 * _smoothstep(0.62, 0.95, arc[I] / arc[-1]))
    kd = cKDTree(P)
    free, take = np.ones(len(P), bool), []
    for j in rng.permutation(len(P)):
        if free[j]:
            take.append(j)
            free[kd.query_ball_point(P[j], 0.86 * pitch[j])] = False
    C = np.array(take)
    for _ in range(30):  # push the centres apart until they pack evenly
        q, r = P[C], pitch[C]
        dd, nn = cKDTree(q).query(q, k=8)
        e = (q[:, None] - q[nn[:, 1:]]) / np.maximum(dd[:, 1:, None], 1e-6)
        push = np.sum(e * np.clip(1.25 * r[:, None] - dd[:, 1:], 0, None)[..., None], 1)
        C = kd.query(q + 0.32 * push)[1]
    C = np.unique(C)
    c, r = P[C], pitch[C]
    n = _n_rows(np.stack([(f.sample(c + e) - f.sample(c - e)) for e in np.eye(3) * 0.4], 1))
    fl = -T[I[C]] * (1 - lm[C])[:, None] + np.array([0, 0.3, -1.0]) * lm[C][:, None]
    fl = _n_rows(fl - np.sum(fl * n, 1)[:, None] * n)
    sd = np.cross(n, fl)
    near = np.argwhere((f.d > -0.25) & (f.d < 0.6))
    q = f.lo + near * f.h
    b, _, w, i = frame(q)
    dist, k = cKDTree(c).query(q, k=9)
    hgt = np.zeros(len(q))
    amp = config.fdm_pick(0.34, 0.3)
    for j in range(9):
        o, m = q - c[k[:, j]], k[:, j]
        s, t = np.sum(o * fl[m], 1) / (0.92 * r[m]), np.sum(o * sd[m], 1) / (0.66 * r[m])
        out = np.sqrt(t ** 2 + np.maximum(s, 0) ** 2)
        a = amp * (0.25 + 0.75 * np.clip((s + 0.9) / 1.75, 0, 1)) - 0.09 * t * t
        a = a * _smoothstep(1.04, 0.86, out) * (s > -1.1)
        hgt = np.maximum(hgt, a)
    # belly plates: overlapping, the free edge toward the tail
    pl = (arc[i] + np.sum((q - spine[i]) * T[i], 1)) / config.fdm_pick(1.35, 1.7)
    saw = 1 - (pl - np.floor(pl))
    plate = amp * (0.15 + 0.85 * saw * _smoothstep(1.0, 0.9, saw))
    hgt = hgt * w * (1 - b) + plate * b
    f.d[tuple(near.T)] -= hgt.astype(np.float32)


def _n_rows(a):
    return a / (np.linalg.norm(a, axis=1)[:, None] + 1e-9)


def _flames(f, o, d, side, rng, n=5, L=5.0, w=0.8, spread=0.5, bend=(0, 0.7, 0.75), k=0.16):
    """A plume: n tongues of fire from o along d, fanned out in the plane of d and side, the middle ones longest."""
    d, side = _n(d), _n(side)
    for i in range(n):
        a = (i - (n - 1) / 2) / max(1, (n - 1) / 2)
        e = _n(d + side * a * spread)
        f.add(_lock(o + side * a * w * 0.9, e, L * (1.05 - 0.4 * abs(a)) * rng.uniform(0.9, 1.1), w, np.cross(e, np.cross(side, d)) + 1e-6,
                    _n(np.asarray(bend, float) + side * a * 0.5), wob=0.13 * (1 if i % 2 else -1)), k=k)


def _head(f, L):
    """Dragon's head in the frame L (x its left, -y toward the muzzle, z up)."""
    P, up = L.p, L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    fd = config.fdm_pick
    f.add(Loft([row(1.4, -0.3, 1.5, 1.6, 1.7), row(-0.6, 0.2, 2.05, 1.7, 1.7), row(-2.6, 0.2, 2.0, 1.35, 1.35), row(-4.4, 0.0, 1.62, 0.95, 0.85),
                row(-6.0, 0.05, 1.55, 0.9, 0.8), row(-7.4, 0.1, 1.4, 0.8, 0.8)], up, n=18), k=0.7)
    # lower jaw, dropped open
    f.add(Loft([row(0.0, -1.7, 1.45, 1.1, 1.0), row(-1.8, -2.5, 1.5, 0.75, 0.85), row(-3.8, -3.35, 1.25, 0.5, 0.75), row(-5.4, -3.9, 1.12, 0.45, 0.7),
                row(-6.5, -4.1, 0.9, 0.4, 0.6)], up, n=16), k=0.5)
    f.sub(L.ell((0, -4.6, -2.95), (0.72, 2.3, 0.42), rot_matrix(22, 0, 0)), k=0.2)  # trough of the jaw
    # tongue: lying in the jaw, tip curled up out of the mouth
    f.add(Loft([(*P(q), a * L.s, b * L.s, b * L.s) for q, a, b in (((0, -2.0, -2.0), 0.7, 0.42), ((0, -4.0, -2.75), 0.72, 0.36), ((0, -5.8, -3.2), 0.68, 0.33),
                                                                  ((0.1, -7.2, -3.1), 0.55, 0.32), ((0.2, -7.9, -2.4), 0.36, 0.32))], up, n=14), k=0.1)
    for sx in (-1, 1):
        # lips: a rolled edge along each jaw, meeting at the corner
        lip = [(1.75, -1.7, -1.35), (1.72, -2.8, -0.85), (1.6, -4.2, -0.62), (1.62, -5.6, -0.72), (1.42, -7.0, -0.62), (0.75, -8.0, -0.4), (0, -8.15, -0.35)]
        f.add(_cord([P((sx * x, y, z)) for x, y, z in _curve(lip, 14)], [0.34 * L.s] * 14), k=0.18)
        low = [(1.75, -1.7, -1.45), (1.6, -2.6, -2.25), (1.32, -4.0, -2.95), (1.15, -5.4, -3.5), (0.8, -6.7, -3.75), (0, -7.05, -3.8)]
        f.add(_cord([P((sx * x, y, z)) for x, y, z in _curve(low, 13)], [0.3 * L.s] * 13), k=0.16)
        # fangs and cheek teeth
        t = fd(0.24, 0.4)
        f.add(L.cone((sx * 1.2, -6.7, -0.7), (sx * 1.25, -6.95, -2.25), 0.42, t), k=0.05)
        f.add(L.cone((sx * 0.92, -5.95, -3.55), (sx * 1.05, -6.0, -2.2), 0.38, t), k=0.05)
        for y in fd((-2.9, -3.7, -4.5, -5.3), (-3.2, -4.6)):
            f.add(L.cone((sx * 1.42, y, -0.7), (sx * 1.38, y - 0.05, -1.38), 0.34, t * 0.9), k=0.04)
            f.add(L.cone((sx * (1.42 + 0.07 * (y + 2.9)), y - 0.3, -2.62 + 0.38 * (y + 3.2)), (sx * (1.38 + 0.07 * (y + 2.9)), y - 0.35, -2.0 + 0.38 * (y + 3.2)), 0.32, t * 0.9), k=0.04)
        f.add(L.cone((sx * 0.42, -7.75, -0.5), (sx * 0.42, -7.85, -1.15), 0.32, t), k=0.04)
        # nose: broad bulb with flared, curled nostrils; snarl wrinkles behind it
        f.add(L.ell((sx * 0.62, -7.3, 0.95), (0.85, 0.95, 0.72)), k=0.3)
        f.add(_cord([P((sx * x, y, z)) for x, y, z in ((0.75, -8.05, 0.75), (1.35, -7.85, 1.0), (1.75, -7.2, 1.1), (1.7, -6.5, 0.75), (1.35, -6.3, 0.3))], [0.28 * L.s, 0.36 * L.s, 0.38 * L.s, 0.34 * L.s, 0.24 * L.s]), k=0.14)
        f.sub(L.ell((sx * 1.2, -7.5, 0.62), (0.42, 0.42, 0.3)), k=0.08)
        for j in range(3):
            y = -5.5 + 0.78 * j
            f.add(_cord([P((sx * x, y + dy, z)) for x, dy, z in ((0.15, 0.0, 1.0 + 0.12 * j), (0.8, -0.15, 0.85 + 0.14 * j), (1.45, 0.25, 0.35 + 0.1 * j))], [0.2 * L.s, 0.27 * L.s, 0.17 * L.s]), k=0.22)
        # eye: a bulging ball under a heavy lid, slit pupil
        e = np.array([sx * 1.55, -2.95, 0.95])
        f.sub(L.ell(e + (sx * 0.25, -0.1, 0), (0.75, 1.05, 0.9)), k=0.3)
        f.add(L.sphere(e, 0.82), k=0.0)
        a = _n(np.array([sx * 0.85, -0.5, 0.15]))
        v = _n(np.array([0, 0, 1.0]) - a * a[2])
        h = np.cross(a, v)
        for q0, q1, b in ((185, 355, 0.22),):
            f.add(_cord([P(e + a * 0.3 + 0.84 * (h * 1.12 * math.cos(q) + v * 0.86 * math.sin(q))) for q in np.radians(np.linspace(q0, q1, 9))], [b * L.s] * 9), k=0.14)
        f.sub(L.cone(e + a * 0.92 - v * 0.3, e + a * 0.92 + v * 0.1, 0.2), k=0.06)
        c, m = P(e), L.R @ _n(v * 0.95 + a * 0.12 + np.array([-sx * 0.1, 0.42, 0.0]))  # upper lid, slanting down to the nose

        def lid(X, Y, Z, c=c, m=m, r=1.0 * L.s):
            d = [X - c[0], Y - c[1], Z - c[2]]
            return np.maximum(np.sqrt(sum(u * u for u in d)) - r, 0.2 * L.s - sum(u * w for u, w in zip(d, m)))
        f.add(Func(lid, c - 1.2, c + 1.2), k=0.08)
        # brow: a ridge breaking into three flames
        f.add(L.cone((sx * 0.7, -4.0, 1.2), (sx * 1.9, -1.7, 1.95), 0.42, 0.5), k=0.25)
        for j, (dx, dz, ln) in enumerate(((0.35, 0.75, 2.7), (0.75, 0.42, 3.1), (1.0, 0.05, 2.6))):
            d = np.array([sx * dx, 0.85, dz])
            f.add(_lock(P((sx * (1.5 + 0.22 * j), -2.1 + 0.25 * j, 1.95 - 0.35 * j)), L.R @ d, ln * L.s, 0.62, L.R @ np.cross(d, (sx * 1.0, 0, 0.3)),
                        L.R @ np.array([sx * 0.2, 0.7, 0.9]), wob=0.12, t=0.36), k=0.12)
        # ear, laid back and out below the antler
        b, tip = np.array([sx * 1.75, 0.2, 0.75]), np.array([sx * 4.6, 2.6, 1.6])
        ax, op = _n(tip - b), _n(np.array([sx * 0.3, -1.0, 0.1]))
        op = _n(op - ax * (op @ ax))
        wd, ln = np.cross(ax, op), np.linalg.norm(tip - b)
        th = fd(0.42, 0.58)
        f.add(Loft([(*P(b + ax * ln * q), th, w, w) for q, w in zip(np.linspace(0, 1, 5), (0.6, 1.0, 1.05, 0.7, fd(0.3, 0.55)))], L.R @ wd, n=14, blade=True), k=0.15)
        f.sub(Loft([(*P(b + ax * ln * q + op * (th + 0.2)), 0.36, w, w) for q, w in zip(np.linspace(0.12, 0.82, 4), (0.4, 0.6, 0.55, 0.3))], L.R @ wd, n=10, blade=True), k=0.12)
        # cheek mane: spiral curls, each with a tongue of hair trailing back
        for j, (y, z, r, hd) in enumerate(((-0.15, -0.55, 1.3, 1), (0.35, -2.75, 1.25, -1), (-1.7, -3.75, 1.0, -1))):
            x = (2.1, 1.85, 1.3)[j]
            c = P((sx * x, y, z))
            f.add(_volute(c, L.R @ np.array([sx * 1.0, -0.12, -0.12 * j]), r * L.s * 1.1, hand=hd * sx, turn=1.0 + j, depth=0.62, pitch=fd(0.66, 1.0)), k=0.06)
            for m in range(2):
                d = np.array([sx * 0.45, 0.9, -0.25 - 0.4 * j + 0.5 * m])
                f.add(_lock(P((sx * (x - 0.3), y + 0.4, z - 0.3 + 0.5 * m)), L.R @ d, (3.8 - 0.3 * j) * L.s, 0.72, L.R @ np.cross(d, (sx * 1.0, 0, 0)),
                            L.R @ np.array([sx * 0.3, 0.7, -0.25 + 0.5 * m]), wob=0.13 * (1 if m else -1)), k=0.12)
        # whisker: from beside the nose, out and back in a long S
        wk = _curve([(sx * 1.35, -6.7, -0.2), (sx * 2.7, -7.2, -0.7), (sx * 3.8, -6.3, -1.6), (sx * 4.4, -4.6, -2.3), (sx * 4.8, -2.7, -2.3), (sx * 5.3, -0.9, -1.6), (sx * 6.0, 0.7, -1.0), (sx * 6.9, 1.9, -1.2)], 24)
        f.add(_cord([P(q) for q in wk], np.linspace(fd(0.5, 0.62), fd(0.35, 0.52), 24)), k=0.12)
        # antler: beam swept back and out, three tines and a forked top
        A = _curve([(sx * 0.95, -0.4, 1.4, 0.72), (sx * 1.5, 0.5, 3.3, 0.62), (sx * 2.6, 1.8, 4.6, 0.56), (sx * 3.5, 2.3, 6.1, 0.5), (sx * 3.6, 1.8, 7.6, fd(0.36, 0.5))], 17)
        f.add(_cord([P(q[:3]) for q in A], A[:, 3] * L.s), k=0.15)
        f.add(_cord([P((sx * 0.95 + 0.72 * math.cos(q), -0.35 + 0.72 * math.sin(q), 1.72)) for q in np.linspace(0, 2 * math.pi, 11)], [0.3] * 11), k=0.08)  # burr
        for j, d, ln in ((3, (0.1, -1.0, 0.55), 2.6), (8, (0.75, 0.1, 0.9), 2.4), (11, (-0.35, 0.95, 0.75), 2.5)):
            o = A[j, :3]
            d = _n(np.array([sx * d[0], d[1], d[2]]))
            q = _curve([(*o, 0.48), (*(o + d * ln * 0.55), 0.42), (*(o + d * ln + (0, 0, 0.7)), fd(0.32, 0.5))], 6)
            f.add(_cord([P(k[:3]) for k in q], q[:, 3] * L.s), k=0.18)
    f.add(L.cone((0, -1.0, 1.7), (0, -6.2, 0.9), 0.5, 0.34), k=0.35)  # ridge of the nose
    f.add(L.sphere((0, -2.4, 1.85), 0.62), k=0.2)  # pearl on the brow
    for i in range(7):  # beard
        a = i - 3
        o = P((0.24 * a, -6.2 + 0.32 * abs(a), -4.45 + 0.05 * abs(a)))
        f.add(_lock(o, L.R @ np.array([0.1 * a, 0.15, -1.0]), (5.4 - 0.75 * abs(a)) * L.s, 0.62, L.R[:, 0], L.R @ np.array([0.12 * a, -0.35 + 0.25 * (i % 2), -1.0]), t=0.36,
                    wob=0.09 * (1 if i % 2 else -1)), k=0.12)


class _Land:
    """Meadow and the floor of the cloud bank as one height field above the base top."""

    def __init__(self, R_top, seed):
        self.R = R_top - 0.25
        self.n1, self.n2, self.n3 = Noise2(4.6, seed), Noise2(1.3, seed + 1), Noise2(0.6, seed + 2)

    def bank(self, x, y):
        return np.sqrt(((x - BANK[0]) / BANK[2]) ** 2 + ((y - BANK[1]) / BANK[3]) ** 2)

    def top(self, x, y):
        q, r = self.bank(x, y), np.hypot(x, y)
        h = 0.55 + 0.25 * self.n1(x, y) + 0.14 * self.n2(x, y) + 0.06 * self.n3(x, y)
        w = _smoothstep(1.12, 0.96, q)
        h = h * (1 - w) + (CLOUD + 0.12 * self.n1(x, y)) * w
        w = _smoothstep(self.R + 0.1, self.R - 1.6, r) ** 0.6
        return h * w - 0.15 * (1 - w)  # just under the base top at the rim

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])


def _clouds(f, V, land, rng):
    """Ruyi clouds round the edge of the bank, their streamers sweeping out over the meadow."""
    for x, y, R, hd in ((0.2, 0.6, 3.3, 1), (-0.6, 6.2, 2.7, -1), (3.6, 3.6, 2.4, -1), (-3.9, 2.6, 2.5, 1), (0.6, -4.6, 2.5, -1), (3.9, -1.6, 2.3, 1), (-0.2, 11.0, 2.4, 1), (4.0, -6.4, 2.6, 1)):
        f.add(_volute(V(x, y, CLOUD - 0.55), (0.05 * x, 0.02 * y, 1.0), R, hand=hd, turn=x + y, depth=0.55), k=0.1)
    n = 13
    for i in range(n):
        a = 2 * math.pi * i / n + 0.12
        e = np.array([math.cos(a), math.sin(a), 0])
        big = i % 2 == 0
        R = 3.7 if big else 2.8
        p = V(BANK[0] + e[0] * (BANK[2] + 0.5), BANK[1] + e[1] * (BANK[3] + 0.3), 1.6 if big else 1.0)
        hd = 1 if i % 4 < 2 else -1
        f.add(_volute(p, e * 0.85 + (0, 0, 0.7), R, hand=hd, turn=a, depth=0.66), k=0.12)
        if big:  # a smaller head budding from its shoulder
            s = np.cross(e, (0, 0, 1.0)) * hd
            f.add(_volute(p + s * 2.8 + e * 1.1 + (0, 0, -0.5), e * 0.8 + s * 0.4 + (0, 0, 0.6), 1.95, hand=-hd, turn=a + 1), k=0.08)
    # streamers: parallel ropes that leave the bank and taper out along the ground, each ending in a curl
    for x, y, a0, da, ln, hd in ((6.6, -5.5, -0.25, 1.15, 10.5, 1), (-6.0, -6.0, 3.5, -1.0, 10.0, -1), (7.4, 9.5, 0.3, 1.1, 10.0, 1), (-7.4, 8.5, 2.9, -1.1, 10.5, -1)):
        for j in range(3):
            pts, q = [], np.array([x, y]) + 0.85 * (j - 1) * np.array([-math.sin(a0), math.cos(a0)])
            m, Lj = 10, ln * (1.0 - 0.17 * abs(j - 1))
            for k in range(m):
                a = a0 + da * (k / (m - 1)) ** 1.3
                pts.append(q.copy())
                q = q + Lj / m * np.array([math.cos(a), math.sin(a)])
            t = np.linspace(0, 1, m)
            f.add(_cord([V(p[0], p[1], land.at(p[0], p[1]) + 0.28 + 0.75 * (1 - u) ** 2) for p, u in zip(pts, t)], 0.82 - 0.36 * t), k=0.08)
            if j == 1:
                p = pts[-1]
                f.add(_volute(V(p[0], p[1], land.at(p[0], p[1]) + 0.25), (0.12 * p[0] / 20, 0.12 * p[1] / 20, 1.0), 1.75, hand=hd, turn=a, depth=0.7), k=0.08)


def _lingzhi(f, V, land, x, y, caps):
    """Lingzhi, the mushroom of immortality: kidney-shaped caps with growth rings on lacquered stalks."""
    for dx, dy, z, r, a in caps:
        p0 = V(x + 0.3 * dx, y + 0.3 * dy, land.at(x, y) - 0.2)
        c = V(x + dx, y + dy, z)
        f.add(_cord([p0, (p0 + c) / 2 + np.array([0.3, -0.25, 0]), c], [0.62, 0.52, 0.58]), k=0.15)
        u = np.array([math.cos(a), math.sin(a)])

        def cap(X, Y, Z, c=c, r=r, u=u):
            A = (X - c[0]) * u[0] + (Y - c[1]) * u[1]
            B = -(X - c[0]) * u[1] + (Y - c[1]) * u[0]
            C = Z - c[2] - 0.12 * A
            q = np.sqrt(A * A + B * B)
            th = np.arctan2(B, -A)
            rr = r * (1 - 0.42 * np.exp(-(th / 0.5) ** 2))  # notch at the stalk
            t = q / rr
            top = 0.75 * np.sqrt(np.clip(1 - t * t, 0, 1)) + 0.09 * np.cos(q * 2 * math.pi / 0.85)
            return np.maximum(np.maximum((q - rr) * 0.8, C - top), -C - config.fdm_pick(0.35, 0.5)) * 0.75
        f.add(Func(cap, c - (r * 1.1, r * 1.1, 1.0), c + (r * 1.1, r * 1.1, 1.3)), k=0.05)


def _book(f, V, land, x, y, ang):
    """The jade book: slips laced side by side, one end still rolled up."""
    M = rot_matrix(0, 0, ang)
    z = land.at(x, y) + 0.45
    n, w = 8, config.fdm_pick(1.0, 1.15)
    for i in range(n):
        c = V(x, y, z + (0.12 if i % 2 else 0.0)) + M @ np.array([(i - n / 2) * w, 0, 0])
        f.add(Box(c, (w * 0.47, 3.1, 0.42), 0.15, M), k=0.03)
        if not config.FDM:  # characters down each slip
            for yy in np.arange(-1.35, 1.6, 0.68):
                p = c + M @ np.array([0, yy, 0.44])
                f.sub(Box(p, (0.2, 0.11 if (i + int(yy * 3)) % 2 else 0.2, 0.14), 0.05, M), k=0.03)
    c = V(x, y, z + 0.95) + M @ np.array([(n / 2 + 0.35) * w, 0, 0])
    q = np.linspace(-0.6, 4.4 * math.pi, 15)
    for a in q:  # the roll: slips on a spiral
        r = 1.35 - 0.055 * a
        p = c + M @ np.array([-r * math.sin(a), 0, -r * math.cos(a)])
        f.add(Box(p, (0.46, 3.1, 0.34), 0.12, M @ rot_matrix(0, math.degrees(a), 0)), k=0.05)
    f.add(Cone(c - M @ np.array([0, 2.9, 0]), c + M @ np.array([0, 2.9, 0]), 0.7), k=0.0)
    for yy in (-2.1, 2.1):  # lacing
        a = V(x, y, z + 0.5) + M @ np.array([-(n / 2 + 0.3) * w, yy, 0])
        f.add(_cord([a, a + M @ np.array([n * w * 0.5, 0, 0.08]), a + M @ np.array([n * w * 0.96, 0, 0])], [config.fdm_pick(0.27, 0.4)] * 3), k=0.06)
        f.add(_cord([c + M @ np.array([1.42 * math.cos(b), yy, 1.42 * math.sin(b)]) for b in np.linspace(-0.6, 3.4, 9)], [config.fdm_pick(0.27, 0.4)] * 9), k=0.06)


def _flower(f, p, r, tilt):
    """Five-petalled flower on a short stem; p is its heart."""
    M = rot_matrix(*tilt, 0)
    f.add(Cone(p - np.array([0, 0, 2.6]), p, config.fdm_pick(0.36, 0.52)), k=0.1)
    for j in range(5):
        a = 2 * math.pi * j / 5
        f.add(Ellipsoid(p + M @ np.array([math.cos(a) * r * 0.62, math.sin(a) * r * 0.62, 0.12]), (r * 0.5, r * 0.42, config.fdm_pick(0.32, 0.5)), M @ rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(0, -18, 0)), k=0.03)
    f.add(Sphere(p + M @ np.array([0, 0, 0.32]), 0.42), k=0.05)


def _no_specks(m, n=60):
    """m without the closed shells of fewer than n triangles that the cut between the two grids can leave inside it."""
    q = m.to_mesh()
    v, t = np.asarray(q.vert_properties)[:, :3], np.asarray(q.tri_verts).astype(np.int64)
    e = np.r_[t[:, :2], t[:, 1:]]
    _, lab = connected_components(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(len(v),) * 2), directed=False)
    keep = np.bincount(lab[t[:, 0]], minlength=lab.max() + 1) >= n
    if keep[lab[t[:, 0]]].all():
        return m
    return Manifold(Mesh(vert_properties=np.ascontiguousarray(v, np.float32), tri_verts=np.ascontiguousarray(t[keep[lab[t[:, 0]]]], np.uint32)))


def build(seed=7171):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.161, 0.165))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -24.6, H - 0.6), (R_top, 24.6, H + 43.0), h)

    # ---- legs. Joints: (x, y, z) above the base top; hooves stand on the cloud
    q = lambda sx, *a: [V(sx * x, y, z) for x, y, z in a]  # noqa: E731
    hind = {1: q(1, (2.4, 10.0, 19.0), (3.4, 5.8, 14.0), (3.0, 11.6, 9.6), (3.0, 10.1, 5.3), (3.1, 9.0, SOLE)),
            -1: q(-1, (2.4, 10.2, 19.0), (3.4, 7.2, 13.8), (3.1, 14.2, 10.0), (3.1, 13.6, 5.5), (3.2, 12.4, SOLE))}
    fore = {1: q(1, (2.5, -7.8, 17.4), (3.0, -6.4, 14.6), (3.2, -12.6, 14.2), (3.3, -11.9, 9.1), (3.4, -10.2, 7.3)),
            -1: q(-1, (2.5, -7.4, 17.2), (2.9, -5.0, 13.8), (2.9, -6.4, 8.8), (2.9, -6.0, 5.4), (3.0, -7.0, SOLE))}
    # ---- the ground and the clouds, with a hollow round each planted hoof
    land = _Land(R_top, seed)
    f.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.8, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 3.6)), k=0.1)
    _clouds(f, V, land, rng)
    for p in (hind[1][-1], hind[-1][-1], fore[-1][-1]):
        f.add(Ellipsoid(p - np.array([0, 0, 0.9]), (2.3, 2.6, 1.3)), k=0.3)
        f.sub(Func(lambda X, Y, Z, p=p: np.maximum(np.hypot((X - p[0]) / 2.0, (Y - p[1] - 0.2) / 2.2) * 2 - 2, p[2] - 0.12 - Z), p - 2.4, p + 3.0), k=0.25)

    # ---- barrel: deep chest, tucked waist; neck arched up and turned to its left
    barrel = Loft([(*V(0, 12.2, 19.0), 1.8, 1.8, 2.3), (*V(0, 9.8, 19.2), 3.2, 2.5, 3.3), (*V(0, 5.8, 18.6), 3.2, 2.2, 3.1), (*V(0, 1.6, 18.2), 3.6, 2.3, 3.8),
                   (*V(0, -2.6, 18.4), 3.8, 2.7, 4.6), (*V(0, -6.2, 19.0), 3.3, 3.0, 4.5), (*V(0, -8.8, 19.4), 2.2, 2.5, 3.2)], (0, -0.1, 1.0), n=34)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -4.8, 20.0), 2.7, 3.0, 4.2), (*V(0.1, -8.4, 22.8), 2.2, 2.7, 3.3), (*V(0.5, -10.2, 26.0), 1.85, 2.2, 2.5), (*V(1.1, -10.6, 29.0), 1.7, 1.9, 1.9),
                 (*V(1.7, -11.2, 30.8), 1.6, 1.6, 1.6)], _n((-0.2, 1.0, 0.75)), n=34)
    f.add(neck, k=1.7)
    for sx in (-1, 1):
        hip, st, ho, fe, to = hind[sx]
        f.add(_ell(hip + np.array([0, 1.0, 1.4]), st + np.array([0, 0.6, 0.4]), 2.1, 3.1, 0.62), k=0.9)  # thigh
        f.add(_ell(hip + np.array([0, 2.2, 0.0]), ho + (st - ho) * 0.55 + np.array([0, 1.0, 0]), 1.45, 1.7, 0.6), k=0.7)  # hamstring
        f.add(Sphere(st, 1.35), k=0.7)
        f.add(_ell(barrel.surf(0.40, 118, sx, -1.0), st + np.array([-sx * 0.8, 0.2, 0.4]), 1.0, 1.5, 0.6), k=1.1)  # flank fold
        f.add(Cone(st, ho, 1.35, 0.8), k=0.5)
        f.add(_ell(st + np.array([sx * 0.2, 0.3, 0.2]), st + (ho - st) * 0.62, 1.2, 1.5, 0.6), k=0.5)  # gaskin
        f.add(Cone(ho + (st - ho) * 0.55 + np.array([0, 1.4, 0.6]), ho + np.array([0, 0.85, 0.75]), 0.45, 0.5), k=0.3)  # Achilles tendon
        f.add(Ellipsoid(ho, (0.85, 1.05, 1.1)), k=0.25)
        f.add(Sphere(ho + np.array([0, 0.85, 0.6]), 0.55), k=0.2)  # point of the hock
        f.add(Cone(ho, fe, 0.76, 0.68), k=0.3)
        bk = np.array([0, 0.52, -0.05])
        f.add(Cone(ho + bk, fe + bk * 0.8, 0.42, 0.42), k=0.12)
        f.add(Sphere(fe, 0.88), k=0.25)
        _cloven(f, fe, to, flat=True)
        sh, el, kn, fe, to = fore[sx]
        f.add(_ell(barrel.surf(0.74, 28, sx, -0.9), sh, 1.1, 2.0, 0.58), k=0.7)  # shoulder blade
        f.add(_ell(sh + np.array([0, -0.4, 0.6]), el, 1.45, 1.75, 0.75), k=0.6)  # upper arm
        f.add(Ellipsoid(V(sx * 1.15, -9.4, 18.0), (1.35, 1.3, 2.6), rot_matrix(12, 0, 0)), k=0.9)  # breast
        f.add(Sphere(el + np.array([0, 0.5, 0.2]), 0.9), k=0.5)
        f.add(Cone(el, kn, 1.15, 0.8), k=0.5)
        f.add(_ell(el, el + (kn - el) * 0.62, 1.25, 1.45, 0.6), k=0.5)
        f.add(Ellipsoid(kn, (0.95, 1.02, 1.02)), k=0.25)
        f.add(Cone(kn, fe, 0.74, 0.68), k=0.25)
        bk = np.array([0, 0.55, 0])
        f.add(Cone(kn + bk, fe + bk * 0.8, 0.42, 0.42), k=0.12)
        f.add(Sphere(fe, 0.88), k=0.25)
        _cloven(f, fe, to, flat=sx < 0)
    # ---- scales
    dense = lambda L, a, b: np.array([[np.r_[x] for x in L.at(t)] for t in np.linspace(a, b, 90)], dtype=object)  # noqa: E731
    rows = np.vstack([dense(barrel, 0.0, 0.74), dense(neck, 0.22, 1.0)])
    S = np.array([np.r_[r[0], r[2], r[4].max()] for r in rows], float)
    ker = np.ones(15) / 15
    S = np.stack([np.convolve(np.pad(c, 7, mode="edge"), ker, "valid") for c in S.T], 1)  # round off the join
    _scales(f, S[:, :3], S[:, 6], _n_rows(S[:, 3:6]), H, seed)

    # ---- mane: five rows of tongues streaming back from the crest
    HL = Local(V(2.1, -11.9, 32.2), rot_matrix(0, 0, 34) @ rot_matrix(14, 0, 0) @ rot_matrix(0, 6, 0), 1.08)
    wind = np.array([-0.1, 1.0, 0.2])
    for k, (off, n, sp) in enumerate(((0.7, 10, 0.7), (-0.7, 10, -0.7), (0.32, 10, 0.32), (-0.32, 10, -0.32), (0.0, 10, 0.05))):
        for i, t in enumerate(np.linspace(0.06, 0.97, n)):
            c, T, U, W, r = neck.at(t)
            W = W if W[0] > 0 else -W
            o = c + U * (r[1] - 0.35) + W * off
            L = (5.4 if k < 2 else 6.2) * (0.75 + 0.4 * t) * rng.uniform(0.85, 1.15)
            d = _n(U * (0.6 + 0.1 * k) + W * sp + wind * 0.5 - T * 0.2 + rng.uniform(-0.1, 0.1, 3))
            b = _n(W * sp * 0.7 + wind * 0.8 + np.array([0, 0, (-0.55 if k < 2 else 0.35) + rng.uniform(-0.15, 0.15)]))
            f.add(_lock(o, d, L, rng.uniform(0.8, 1.05), T, b, wob=0.12 * (1 if (i + k) % 2 else -1)), k=0.15)
    # ---- crest of small flames down the back
    for i, t in enumerate(np.linspace(0.05, 0.78, 15)):
        c, T, U, W, r = barrel.at(t)
        f.add(_lock(c + U * (r[1] - 0.2), U * 0.8 - T * 0.5, 2.7 + 0.5 * (i % 2), 0.85, T, -T * 0.8 + U * 0.45, t=0.4, n=8, wob=0.08), k=0.15)
    # ---- plumes at the shoulders, stifles and hocks
    for sx in (-1, 1):
        out = np.array([sx * 1.0, 0, 0])
        el, st, ho = fore[sx][1], hind[sx][1], hind[sx][2]
        _flames(f, el + np.array([sx * 0.9, 0.9, 0.6]), np.array([sx * 0.42, 1.0, 0.45]), (0, -0.4, 1.0), rng, n=5, L=6.2, w=0.85, bend=(sx * 0.12, 0.7, 0.7))
        _flames(f, ho + np.array([sx * 0.1, 0.7, 0.9]), np.array([sx * 0.15, 1.0, 0.6]), (0, -0.5, 1.0), rng, n=3, L=4.4, w=0.72, bend=(0, 0.35, 0.95))
        _flames(f, st + np.array([sx * 1.0, 0.8, 1.6]), np.array([sx * 0.4, 1.0, 0.6]), (0, -0.5, 1.0), rng, n=3, L=4.6, w=0.75, bend=(sx * 0.1, 0.6, 0.8))
        kn = fore[sx][2]
        _flames(f, kn + np.array([0, 0.6, 0.0]), out * 0.1 + np.array([0, 1.0, 0.3]), (0, -0.3, 1.0), rng, n=3, L=3.2, w=0.62, bend=(0, 0.6, 0.7))
    # ---- tail: an ox's, carried up in an S, ending in a fan of separate flames
    tl = Loft([(*V(0, 11.8, 19.6), 1.3, 1.3, 1.3), (*V(0, 14.6, 20.6), 1.0, 1.0, 1.0), (*V(0.3, 16.8, 22.6), 0.85, 0.85, 0.85), (*V(0.5, 17.2, 25.0), 0.85, 0.85, 0.85),
               (*V(0.4, 16.6, 26.6), 1.0, 1.0, 1.0), (*V(0.3, 15.8, 28.2), 0.9, 0.9, 0.9)], None, n=22)
    f.add(tl, k=0.5)
    for i in range(24):
        t = 0.5 + 0.5 * i / 23
        c, T, U, W, r = tl.at(t)
        a = 2.4 * i
        e = _n(np.array([0.95 * math.cos(a), math.sin(a), 0]))
        d = _n(T * 0.75 + e * (0.72 - 0.5 * (i / 23)))
        b = _n(np.array([0.35 * e[0], 0.3 * e[1] - 0.1, 1.0]))
        f.add(_lock(c + e * r[0] * 0.4, d, (5.0 + 2.4 * i / 23) * rng.uniform(0.88, 1.1), rng.uniform(1.15, 1.45), np.cross(d, np.cross(b, d) + 0.01), b, wob=0.13 * (1 if i % 2 else -1), t=0.42), k=0.15)

    # ---- the meadow
    _book(f, V, land, 11.6, -15.2, 28)
    _lingzhi(f, V, land, -14.8, -11.0, ((0, 0, 4.6, 2.3, 0.6), (-2.0, 1.6, 3.2, 1.7, 2.4), (1.6, -2.4, 2.8, 1.6, -0.9)))
    spots = [(x, y) for x, y in ((2.6, -18.6), (-4.6, -19.4), (-11.0, -17.8), (19.2, -7.6), (19.6, 4.2), (13.2, 17.2), (3.0, 21.2), (-12.8, 17.0), (-20.4, 5.8),
                                  (-13.6, 1.4), (-20.4, -4.2), (13.6, 2.2), (1.4, -13.6))]
    for x, y in spots:
        s = rng.uniform(0.85, 1.15)
        c = V(x, y, land.at(x, y) - 0.25)
        m = config.fdm_pick(8, 5)
        for j in range(m):
            q0, w = 2.4 * j + x, math.sqrt((j + 0.3) / m)
            d = np.array([math.cos(q0), math.sin(q0), 0]) * w
            if math.hypot(x, y) > 18.5:  # near the rim: lean in, not over the edge
                o = np.array([x, y, 0]) / math.hypot(x, y)
                d = d - 0.85 * o * max(0.0, float(d @ o))
            f.add(_lock(c + d * 0.8 * s, d * 0.3 + (0, 0, 1.0), s * rng.uniform(2.4, 3.6) * (1.1 - 0.3 * w), 0.68, (-math.sin(q0), math.cos(q0), 0), d * 1.2 + (0, 0, 0.6), t=0.28, n=7, wob=0.0), k=0.06)
    for x, y, r in ((6.2, -17.8, 1.35), (-7.4, -16.2, 1.45), (16.6, -2.6, 1.3), (17.0, 9.6, 1.45), (-17.4, 9.8, 1.4), (-8.6, 18.8, 1.3), (8.6, 18.6, 1.35), (-17.4, -5.6, 1.3)):
        _flower(f, V(x, y, land.at(x, y) + 1.8), r, (rng.uniform(-22, 22), rng.uniform(-22, 22)))

    # ---- the face, on this grid and once more on a finer one
    lo, hi = np.array([-3.2, -9.2, -5.1]), np.array([3.2, 0.9, 2.9])  # the box (head frame) taken from the fine grid
    cor = np.array([HL.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
    g = Field(cor.min(0) - 0.4, cor.max(0) + 0.4, config.vox(0.1))
    ax = [np.clip((a - f.lo[k]) / f.h, 0, f.n[k] - 1) for k, a in enumerate(g.axes())]
    g.d = map_coordinates(np.minimum(f.d, 5.0), np.stack(np.meshgrid(*ax, indexing="ij")).astype(np.float32), order=1).astype(np.float32)
    _head(f, HL)
    _head(g, HL)

    if config.FDM:
        f.d -= 0.06
        g.d -= 0.06
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 1.5, np.hypot(Xg, Yg) - (R_top - 0.2), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(Xg, Yg) - (R - 0.25)).astype(np.float32)
    for q in (f, g):  # fill the air pockets left where locks and muscles overlap: air not joined to the outside
        air, _ = label(np.pad(q.d >= 0, 1, constant_values=q is f))
        rim = np.unique(np.r_[air[1].ravel(), air[-2].ravel(), air[:, 1].ravel(), air[:, -2].ravel(), air[:, :, 1].ravel(), air[:, :, -2].ravel(), air[0, 0, 0]])
        q.d[~np.isin(air[1:-1, 1:-1, 1:-1], rim) & (q.d >= 0)] = -0.5 * q.h
    HEAD_TOP = float(HL.p((0, -1.0, 1.9))[2] - H)
    box = lambda e: Manifold.cube([float(v) for v in (hi - lo) * HL.s + 2 * e], True).transform(np.column_stack([HL.R, HL.p((lo + hi) / 2)]))  # noqa: E731
    m = (f.to_manifold() - box(-0.03)) + (g.to_manifold() ^ box(0.0))
    m = _no_specks(m)
    parts = m.decompose()
    if len(parts) > 1:
        print("qilin: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (antlers and mane excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/qilin.py",
#  "items": [
#   {"id": "detail:qilin", "name": "Qilin", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.9, "preview": "dnd-minis/previews/detail/qilin.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["grassland"],
#     "features": ["antlers", "beard", "clouds", "cloven hooves", "dragon head", "flames", "lingzhi", "scales", "whiskers"],
#     "gear": ["jade book"],
#     "origin": ["chinese"],
#     "pose": ["stepping over clouds, fore hoof raised, head turned"],
#     "race": ["qilin"],
#     "role": ["omen"],
#     "weapons": ["antlers", "fire", "hooves"]}}
#  ]}
# ///
