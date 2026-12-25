"""Puca, Large, 50 mm base: the shapeshifter of Irish folklore as the black horse it likes best, down on one knee
with its head turned and every tooth showing, offering the next traveller a ride home. The last one took it up on
that: his legs stick out of the boghole behind it.

Body: lofted sections (`Loft`) for the barrel, neck, head and jaw, pitched down into the bow, with separate
muscles over the shoulder, forearm, haunch and gaskin; the left foreleg kneels and the right reaches ahead. What it
really is shows through the horse: ringed goat horns, a hare's long ears, a goat's beard and slotted
pupils, and a grin of square human teeth. A snapped chain hangs from its neck.
The face is meshed on a finer grid than the rest and set into it.
Hair: every lock is a flat, S-curved blade (`_lock`); the mane is thrown to both sides of the crest, the tail is
carried high and falls to the ground, and the fetlocks are feathered.

Base: a hilltop bog as one height field (`_Land`): the pool with the rider's legs, his hand on the bank and his hat
beside it; a leaning ogham stone; brambles with blackberries, which the puca spoils at Samhain; grass and hoofprints.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, Mesh
from scipy.ndimage import label, map_coordinates
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep

META = {"name": "Puca", "diam": 50.0, "size": "L", "height": 29.0, "color": (122, 118, 132)}
TAGS = {"category": "monster", "race": "puca", "creature_type": "fey", "role": "trickster",
        "weapons": ["hooves", "horns"], "gear": ["broken chain"], "armor": "none",
        "features": ["black horse", "goat horns", "hare ears", "goat beard", "wild mane", "grin", "boghole", "drowned rider",
                     "ogham stone", "blackberries"],
        "pose": "bowing on one knee, head turned, grinning"}
HEAD_TOP = None
POOL = (-13.6, -7.6, 6.3, 5.6)  # boghole: centre and radii
WATER = 0.55  # bog level above the base top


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


def _hoof(f, fet, toe, r=1.25, flat=False):
    """Pastern and hoof from the fetlock to the middle of the sole at `toe`. Returns the hoof axis."""
    ax = _n(toe - fet)
    f.add(Cone(fet, fet + (toe - fet) * 0.62, 0.92, 0.95), k=0.3)
    c = fet + (toe - fet) * 0.55
    n = np.array([0, 0, 1.0]) if flat else -ax  # normal of the flat sole
    L = float(np.linalg.norm(toe - c))

    def horn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        t = sum(d[i] * ax[i] for i in range(3))
        q = np.sqrt(np.maximum(sum(v * v for v in d) - t * t, 0))
        ring = 0.05 * np.sin(np.clip(t, 0, L) * 2 * math.pi / 0.62)
        sole = -((X - toe[0]) * n[0] + (Y - toe[1]) * n[1] + (Z - toe[2]) * n[2])
        frog = config.fdm_pick(0.45, 0.2) * np.clip(1 - q / (0.62 * r), 0, 1)  # hollow under the foot
        return np.maximum(np.maximum((q - r * (0.86 + 0.4 * t / L)) * 0.93 + ring, sole + frog), -t - 0.2)
    m = r * 1.6
    f.add(Func(horn, np.minimum(c, toe) - m, np.maximum(c, toe) + m), k=0.08)
    f.add(Ellipsoid(c + ax * 0.05, (r * 0.98,) * 3), k=0.12)  # coronet
    return ax


def _lock(p0, d0, L, w, side, bend, t=0.34, n=11, wob=0.1):
    """A lock of hair: a flat blade from p0 leaving along d0 and falling toward `bend`, L long, w its half width
    near the root. `side` is the direction it is broad in."""
    p0, d0, bend, side = np.asarray(p0, float), _n(d0), _n(bend), _n(side)
    t = max(t, config.fdm_pick(0.4, 0.48))
    tip = config.fdm_pick(0.27, 0.47)
    rows = []
    for u in np.linspace(0, 1, 8):
        p = p0 + L * (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) + side * L * wob * math.sin(2 * math.pi * u * 0.95)
        prof = (0.75 + 0.75 * u) if u < 0.35 else (1 - ((u - 0.35) / 0.65) ** 1.5)
        hw = max(tip, w * prof)
        rows.append((*p, max(tip, t * (1 - 0.45 * u * u)), hw, hw))
    return Loft(rows, side, n=n, blade=True, strand=config.fdm_pick(0.17, 0.0))


class _Land:
    """The bog as height fields above the base top. level: (x, y, radius) discs kept level for hooves and knee."""

    def __init__(self, R_top, seed, level, prints):
        self.R, self.level, self.prints = R_top - 0.25, level, prints
        self.n1, self.n2, self.n3 = Noise2(4.6, seed), Noise2(1.4, seed + 1), Noise2(0.6, seed + 2)

    def pool(self, x, y):
        return np.sqrt(((x - POOL[0]) / POOL[2]) ** 2 + ((y - POOL[1]) / POOL[3]) ** 2) + 0.1 * self.n1(1.3 * x, 1.3 * y)

    def top(self, x, y):
        q, r = self.pool(x, y), np.hypot(x, y)
        h = 1.05 + 0.35 * self.n1(x, y) + 0.2 * self.n2(x, y) + 0.07 * self.n3(x, y)
        h = h + 1.3 * np.exp(-((x + 12.5) ** 2 + (y - 12.0) ** 2) / 40.0)  # knoll under the stone
        for px, py, pr in self.level:
            w = _smoothstep(pr + 1.0, pr, np.hypot(x - px, y - py))
            h = h * (1 - w) + 0.95 * w
        for px, py in self.prints:
            e = np.hypot(x - px, y - py)
            gap = _smoothstep(0.2, 0.7, np.abs(x - px) + np.maximum(py - y, 0))  # open heel of the print
            h = h - 0.42 * np.exp(-((e - 1.05) / 0.42) ** 2) * gap + 0.18 * np.exp(-((e - 1.9) / 0.35) ** 2)
        h = h + 0.75 * np.exp(-((q - 1.12) / 0.13) ** 2)  # squeezed-up lip
        s = np.hypot(x - POOL[0], y - POOL[1])
        water = WATER + 0.15 * np.cos(2 * np.pi * (s - 2.2) / 1.45) * np.exp(-s / 6.0)
        w = _smoothstep(1.06, 0.92, q)
        h = h * (1 - w) + water * w
        w = _smoothstep(self.R + 0.1, self.R - 1.6, r) ** 0.6
        return h * w - 0.15 * (1 - w)  # just under the base top at the rim

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])


def _head(f, L):
    """Head in the frame L (x its left, -y toward the muzzle, z the forehead side): lips drawn back off a grin."""
    P, up = L.p, L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(0.9, -0.5, 1.25, 1.3, 1.5), row(-1.0, 0, 1.75, 1.5, 1.7), row(-2.8, 0, 1.78, 1.4, 1.8),
                row(-5.0, 0, 1.32, 1.12, 1.5), row(-7.4, -0.1, 1.12, 0.95, 1.35), row(-9.0, -0.2, 1.2, 1.0, 1.35),
                row(-10.1, -0.4, 1.0, 0.75, 1.1)], up, n=16), k=0.8)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.15, -1.3, -1.1), (0.78, 1.85, 1.75)), k=0.5)  # round cheek
        f.add(L.cone((sx * 1.7, -2.4, -0.2), (sx * 1.15, -5.4, -0.1), 0.34, 0.24), k=0.25)  # facial crest
        f.sub(L.ell((sx * 1.62, -4.9, 0.6), (0.32, 1.4, 0.34)), k=0.3)  # hollow face above it
        f.sub(L.ell((sx * 1.3, -0.3, 1.45), (0.42, 0.7, 0.45)), k=0.3)  # temple
        f.add(L.ell((sx * 0.45, -9.7, -1.65), (0.62, 0.75, 0.42)), k=0.3)  # chin
        # nostril: raised rim round a deep comma
        f.add(L.ell((sx * 0.85, -9.3, 0.2), (0.45, 0.85, 0.6)), k=0.3)
        f.sub(L.ell((sx * 1.32, -9.4, 0.24), (config.fdm_pick(0.55, 0.42), 0.44, 0.3), rot_matrix(-25, 0, 0)), k=0.08)
    # the grin: a trench along both lips and round the muzzle, corners pulled up, with square teeth standing in it
    line = [(1.5, -4.0, 0.3), (1.42, -4.9, -0.42), (1.24, -6.3, -0.82), (1.17, -7.7, -0.9), (1.2, -9.0, -0.9), (0.92, -10.25, -0.88), (0, -10.95, -0.88)]
    line += [(-x, y, z) for x, y, z in line[-2::-1]]
    C = _curve(line, 61)
    u = np.linspace(-1, 1, 61)
    rad = 0.2 + 0.55 * _smoothstep(0, 0.22, 1 - np.abs(u))
    lip = 0.14 + 0.16 * _smoothstep(0, 0.2, 1 - np.abs(u))
    f.sub(Loft([(*P(p), 0.5, a, a) for p, a in zip(C[::3], rad[::3])], up, n=40, cap=1.0), k=0.2)
    IN = C * (0.8, 1, 1) + np.array([0, 0.28, 0])
    f.add(Loft([(*P(p), 0.4, a * 0.95, a * 0.95) for p, a in zip(IN[3:-3:3], rad[3:-3:3])], up, n=40, cap=1.0), k=0.0)  # the band of teeth
    T = np.gradient(IN, axis=0)
    O = np.stack([T[:, 1], -T[:, 0], 0 * u], 1)
    O /= np.linalg.norm(O, axis=1)[:, None]
    O *= np.sign(np.sum(O * (IN - (0, -7.0, 0)), 1))[:, None]  # outward normal of the row
    face = IN + O * 0.46
    acc = np.r_[0, np.cumsum(np.linalg.norm(np.diff(IN, axis=0), axis=1))]
    for v in np.linspace(2.0, acc[-1] - 2.0, 13):  # gaps between the teeth
        c = np.array([np.interp(v, acc, face[:, k]) for k in range(3)])
        a = 0.8 * float(np.interp(v, acc, rad))
        f.sub(L.cone(c - (0, 0, a), c + (0, 0, a), 0.21), k=0.08)
    f.sub(_cord([P(q) for q in face[4:-4:2]], [0.2] * len(face[4:-4:2])), k=0.1)  # the bite
    for sg in (-1, 1):  # lips
        f.add(Loft([(*P((p[0], p[1], p[2] + sg * (a + 0.12))), b, b, b) for p, a, b in zip(C[::3], rad[::3], lip[::3])], up, n=40), k=0.2)
    for sx in (-1, 1):
        for j in range(2):  # cheek creased by the grin
            c = [P((sx * (1.86 - 0.1 * j), -3.5 + 0.62 * j - 0.55, z + 0.1 * j)) for z in (0.5, 0.0, -0.75, -1.3)]
            f.sub(_cord(c, [0.1, 0.22, 0.22, 0.1]), k=0.25)
        # eye: big, wide open, with a goat's slot for a pupil
        e = np.array([sx * 1.4, -2.55, 0.66])
        f.sub(L.ell(e + (sx * 0.35, 0, 0), (0.5, 1.2, 1.0)), k=0.45)
        f.add(L.sphere(e, 0.86), k=0.0)
        a = _n(np.array([sx * 0.95, -0.25, 0.2]))
        v = _n(np.array([0, 0, 1.0]) - a * a[2])
        w = np.cross(a, v)
        for a0, a1, b in ((8, 172, 0.24), (188, 352, 0.2)):
            f.add(_cord([P(e + a * 0.34 + 0.86 * (w * 1.08 * math.cos(q) + v * 0.82 * math.sin(q))) for q in np.radians(np.linspace(a0, a1, 9))], [b] * 9), k=0.22)
        f.sub(L.cone(e + a * 0.87 - w * 0.36, e + a * 0.87 + w * 0.36, 0.25), k=0.08)
        f.add(L.cone((sx * 1.2, -1.5, 1.62), (sx * 0.95, -3.5, 1.05), 0.3, 0.2), k=0.5)  # raised brow
        # hare's ears, one cocked forward
        b, tip = np.array([sx * 1.05, 0.35, 1.1]), np.array([sx * 2.5, 2.6, 6.4]) if sx < 0 else np.array([3.7, 0.4, 5.9])
        ax, op = _n(tip - b), _n(np.array([sx * 0.55, -1.0, 0.2]))
        op = _n(op - ax * (op @ ax))
        wd, ln = np.cross(ax, op), np.linalg.norm(tip - b)
        th = config.fdm_pick(0.5, 0.62)
        q = lambda t, dz=0.0: b + ax * ln * t - op * (0.5 * math.sin(math.pi * t) - dz)  # noqa: B023,E731
        W = [0.55, 0.9, 1.08, 1.0, 0.72, config.fdm_pick(0.32, 0.55)]
        f.add(Loft([(*P(q(t)), th, w, w) for t, w in zip(np.linspace(0, 1, 6), W)], L.R @ wd, n=16, blade=True), k=0.2)
        f.sub(Loft([(*P(q(t, th + 0.22)), 0.38, w * 0.52, w * 0.52) for t, w in zip(np.linspace(0.14, 0.86, 5), (0.7, 1.0, 1.0, 0.9, 0.5))], L.R @ wd, n=12, blade=True), k=0.15)
        # ringed goat horns, sweeping up, back and out
        H = _curve([(sx * 0.6, -0.75, 1.1, 0.85), (sx * 0.85, -0.6, 3.0, 0.8), (sx * 1.35, 0.6, 5.0, 0.68), (sx * 2.1, 2.7, 6.2, 0.55), (sx * 3.1, 4.9, 6.0, 0.42), (sx * 3.9, 6.3, 5.0, config.fdm_pick(0.27, 0.5))], 58)
        ring = 1 + config.fdm_pick(0.13, 0.1) * np.sin(np.arange(58) * 2 * np.pi / 4.0) * np.linspace(1, 0.2, 58)
        f.add(Loft([(*P(r[:3]), r[3] * k * 0.88, r[3] * k * 1.12, r[3] * k * 1.12) for r, k in zip(H, ring)], up, n=116), k=0.12)
    f.add(L.cone((0, -1.2, 1.4), (0, -6.8, 0.78), 0.36, 0.28), k=0.35)  # nasal ridge


def _link(c, along, side, a=1.25, b=0.72, r=0.34):
    """A chain link: a stadium of wire, long along `along`, lying in the plane of along and side."""
    along = _n(along)
    side = _n(np.asarray(side, float) - along * (np.asarray(side, float) @ along))
    r = config.fdm_pick(r, 0.52)
    pts = [np.asarray(c) + along * (math.copysign(a - b, math.cos(q)) + b * math.cos(q)) + side * b * math.sin(q) for q in np.linspace(0, 2 * math.pi, 17) + 0.1]
    pts = pts[:-1] + [pts[0]]
    segs = [Cone(p, q, r) for p, q in zip(pts[:-1], pts[1:])]
    lo, hi = np.min([s.bbox()[0] for s in segs], 0), np.max([s.bbox()[1] for s in segs], 0)
    return Func(lambda X, Y, Z: np.minimum.reduce([s(X, Y, Z) for s in segs]), lo, hi)


def _chain(f, pts):
    """Links along the polyline pts [(point, outward normal)], lying flat and on edge by turns."""
    Q, N = np.array([p for p, _ in pts]), np.array([n for _, n in pts])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    at = lambda A, v: np.array([np.interp(v, s, A[:, k]) for k in range(3)])  # noqa: E731
    for i, v in enumerate(np.arange(0.9, s[-1] - 0.6, 1.72)):
        t, nr = at(Q, v + 0.3) - at(Q, v - 0.3), at(N, v)
        f.add(_link(at(Q, v), t, np.cross(t, nr) if i % 2 == 0 else nr), k=0.04)


def _rider(f, V, land):
    """The last rider: legs kicking out of the bog from the thighs up, coat-tails afloat, a hand on the bank."""
    cx, cy = POOL[0], POOL[1]
    legs = (((-1.1, 0.4, 0.2), (-2.6, 0.7, 6.0), (-4.0, 1.0, 11.6), (-0.8, -0.5, 0.45)),
            ((1.2, -0.3, 0.2), (2.3, -1.7, 5.8), (2.6, 2.6, 9.6), (0.35, 0.3, 0.9)))
    for j, (hip, kn, an, toe) in enumerate(legs):
        hip, kn, an = (V(cx + p[0], cy + p[1], p[2]) for p in (hip, kn, an))
        toe = _n(toe)
        f.add(Cone(hip, kn, 1.75, 1.3), k=0.5)
        f.add(Cone(kn, an, 1.25, 0.95), k=0.4)
        w = _n(an - kn)
        f.add(_ell(kn + w * 0.3 - toe * 0.35, an - w * 1.4 - toe * 0.35, 1.15, 1.15, 0.6), k=0.4)  # calf
        for t, r in ((0.45, 1.6), (0.7, 1.5), (0.9, 1.4)):  # trousers slipping and creasing toward the knee
            c, d = hip + (kn - hip) * t, _n(kn - hip)
            u = _n(np.cross(d, (0.3, 1.0, 0.2)))
            v = np.cross(d, u)
            q0 = 2.0 * j + 5 * t
            f.add(_cord([c + (u * math.cos(q) + v * math.sin(q)) * r * 0.93 + d * 0.35 * math.sin(q) for q in np.linspace(q0, q0 + 4.0, 9)], [0.1, 0.2, 0.28, 0.3, 0.3, 0.3, 0.26, 0.2, 0.1]), k=0.25)
        # boot: turned-down top, ankle, foot with welt, heel and hobnails; w points out of the sole
        s = np.cross(w, toe)
        toe = _n(toe - w * (toe @ w))
        M = np.stack([_n(np.cross(toe, w)), toe, w], 1)
        c = an + w * 0.7
        f.add(Cone(an - w * 2.6, an + w * 0.3, 1.32, 1.08), k=0.12)
        f.add(_cord([an - w * 2.6 + 1.32 * (M[:, 0] * math.cos(q) + M[:, 1] * math.sin(q)) for q in np.linspace(0, 2 * math.pi, 13)], [0.34] * 13), k=0.1)
        f.add(Ellipsoid(c + toe * 0.9 + w * 0.05, (1.02, 2.3, 0.95), M), k=0.35)
        f.add(Ellipsoid(c + toe * 2.2 + w * 0.15, (1.0, 1.15, 0.78), M), k=0.3)

        def sole(X, Y, Z, c=c + toe * 1.0 + w * 0.85, M=M):
            d = [X - c[0], Y - c[1], Z - c[2]]
            a, b, e = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
            wd = 0.98 + 0.22 * np.clip(b, -2, 2) / 2 - 0.12 * np.exp(-((b + 0.4) / 0.6) ** 2)
            heel = 0.5 * _smoothstep(-0.95, -1.15, b)
            return smax(np.sqrt((a / wd) ** 2 + (np.maximum(np.abs(b) - 1.35, 0) / 1.05) ** 2) - 1.0, np.maximum(e - 0.32 - heel, -e - 0.32), 0.1) * 0.8
        f.add(Func(sole, c - 4.2, c + 4.2), k=0.04)
        if not config.FDM:
            for a, b in ((-0.45, 0.6), (0.45, 0.6), (-0.55, 1.5), (0.55, 1.5), (0, 2.1), (0, 1.0), (-0.4, -1.1), (0.4, -1.1)):
                f.add(Sphere(c + M[:, 0] * a + toe * (1.0 + b) + w * (1.2 if b > -1 else 1.68), 0.2), k=0.05)
    for a, L in ((2.5, 4.0), (3.5, 3.4), (0.4, 3.2)):  # coat-tails spread on the water
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(_lock(V(cx, cy, WATER + 0.25) + d * 0.8, d, L, 1.5, np.cross(d, (0, 0, 1.0)), d + np.array([0, 0, 0.04]), t=0.42, wob=0.04), k=0.25)
    # splash collar round the thighs
    f.add(_cord([V(cx + 2.9 * math.cos(q), cy + 2.4 * math.sin(q), WATER + 0.15 + 0.12 * math.sin(3 * q)) for q in np.linspace(0, 2 * math.pi, 25)], [0.42] * 25), k=0.4)
    # hand clutching the bank, sleeve awash
    hx, hy = POOL[0] + 6.0, POOL[1] - 2.6
    g = np.array([0.9, -0.42, 0])
    z = land.at(hx, hy)
    h = V(hx, hy, z + 0.6)
    f.add(Cone(V(hx - 3.2, hy + 1.6, WATER), h - g * 0.6 + (0, 0, 0.1), 1.05, 0.72), k=0.3)
    f.add(Ellipsoid(h, (1.0, 0.85, 0.5), rot_matrix(0, 0, -25)), k=0.25)
    s = np.array([-g[1], g[0], 0]) / 0.99
    for i in range(4):
        p = h + g * 0.7 + s * (i - 1.5) * config.fdm_pick(0.56, 0.62)
        e = p + g * (1.5 - 0.15 * abs(i - 1.3)) + s * (i - 1.5) * 0.12
        e[2] = V(0, 0, land.at(e[0], e[1]))[2] + 0.12
        f.add(_cord([p, (p + e) / 2 + (0, 0, 0.42), e], [0.32, 0.32, 0.29]), k=0.05)
    f.add(_cord([h - s * 0.7, h - s * 1.3 + g * 0.6, h - s * 1.5 + g * 1.2 - (0, 0, 0.35)], [0.36, 0.33, 0.3]), k=0.08)


def _stone(f, V, land):
    """Leaning ogham stone: strokes in groups across a scored stem line, lichen, a hollow of weather in the top."""
    x, y = -13.6, 11.6
    M, c = rot_matrix(-7, 6, -14), V(x, y, land.at(x, y) + 7.2)
    n1, n2 = Noise3(2.4, 5), Noise3(0.7, 6)
    strokes, z = [], -4.6
    for cnt, side in ((3, 1), (1, 0), (5, 1), (2, -1), (4, 0), (2, 1), (3, -1)):
        for _ in range(cnt):
            strokes.append((z, side))
            z += config.fdm_pick(0.5, 0.56)
        z += 0.42

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        t = np.clip((w + 8.5) / 17.0, 0, 1)
        ha, hb = 2.7 - 0.8 * t ** 2, 1.75 - 0.45 * t
        q = smax(smax(np.abs(a) - ha, np.abs(b) - hb, 0.7), w - 8.3 + 0.5 * np.abs(a + 0.6) + 0.25 * b, 0.6)
        q = q + 0.3 * n1(X, Y, Z) + 0.08 * n2(X, Y, Z)
        # carved on the face turned to the front (b = -hb)
        front = _smoothstep(0.7, 0.2, np.abs(b + hb))
        cut = np.exp(-(a / 0.17) ** 2) * (np.abs(w - 0.2) < 6.2)
        for zs, sd in strokes:
            lo, hi = ((-1.25, 0.05), (-0.6, 0.6), (-0.05, 1.25))[sd + 1]
            cut = np.maximum(cut, np.exp(-((w - zs - 0.12 * a) / 0.15) ** 2) * (a > lo) * (a < hi))
        return (q + 0.36 * cut * front) * 0.8
    f.add(Func(fn, c - 10.2, c + 10.2), k=0.3)
    for a, b, s in ((3.2, -1.6, 1.3), (-3.0, -1.2, 1.0), (1.0, 2.6, 1.2)):  # packing stones round its foot
        p = V(x + a, y + b, 0)
        f.add(Box(p + (0, 0, land.at(p[0], p[1])), (s, s * 0.8, s * 0.6), 0.25, rot_matrix(20 * a, 12 * b, 40 * a)), k=0.15)


def _bramble(f, V, land, rng, x, y, canes):
    """Arching canes, rooted at both ends, with leaves in threes, thorns and blackberries."""
    r0 = config.fdm_pick(0.42, 0.58)
    root = V(x, y, land.at(x, y))
    f.add(Ellipsoid(root, (1.5, 1.5, 0.8)), k=0.5)
    for i, (a, L, h) in enumerate(canes):
        d = np.array([math.cos(a), math.sin(a), 0])
        e = root + d * L
        e[2] = V(0, 0, land.at(e[0], e[1]))[2] - 0.2
        C = _curve([root + d * 0.3, root + d * L * 0.22 + (0, 0, h * 0.8), root + d * L * 0.55 + (0, 0, h), root + d * L * 0.86 + (0, 0, h * 0.5), e], 15)
        f.add(_cord(C, np.linspace(r0 * 1.15, r0 * 0.9, 15)), k=0.1)
        side = np.cross(d, (0, 0, 1.0))
        for j in range(2, 14, 3):  # leaves in threes, by turns to each side
            s = side * (1 if (j + i) % 2 else -1)
            for t, l in ((0.0, 2.5), (1.25, 1.8), (-1.25, 1.8)):
                q = _n(s + d * t * 0.9 + np.array([0, 0, 0.25]))
                f.add(_lock(C[j] + s * 0.25, q, l, 0.78, np.cross(q, (0, 0, 1.0)), q - np.array([0, 0, 0.6]), t=0.26, n=6, wob=0.0), k=0.06)
        for j in (4, 7, 10):  # berries: drupelets round a core
            c = C[j] + np.array([0, 0, 0.75]) - side * 0.35 * (1 if (j + i) % 2 else -1)
            f.add(Sphere(c, 0.72), k=0.1)
            for k in range(11):
                z = 1 - 2 * (k + 0.5) / 11
                q = 2.4 * k + j
                o = np.array([math.sqrt(1 - z * z) * math.cos(q), math.sqrt(1 - z * z) * math.sin(q), z])
                f.add(Sphere(c + o * 0.64, 0.34), k=0.02)


def _hat(f, V, land, x, y):
    """The rider's felt hat, blown off, crown up on the grass."""
    c, M = V(x, y, land.at(x, y) + 0.15), rot_matrix(9, -7, 35)
    t = config.fdm_pick(0.34, 0.52)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r = np.sqrt((u / 1.12) ** 2 + v * v)
        brim = 0.4 + 0.1 * np.sin(3 * np.arctan2(v, u)) + 0.035 * r * r
        disc = smax(r - 3.0, np.abs(w - brim) - t, 0.25)
        band = 0.16 * (np.abs(w - 1.1) < 0.35)
        crown = smax(r - 1.75 + 0.12 * w - band, w - 2.9 + 0.7 * np.exp(-(v / 0.55) ** 2) * (np.abs(u) < 2.4), 0.4)
        return np.minimum(disc, np.maximum(crown, -w - 0.6)) * 0.72
    f.add(Func(fn, c - 4.2, c + 4.2), k=0.12)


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


def build(seed=1031):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.161, 0.165))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -24.6, H - 0.6), (R_top, 24.6, H + 36.5), h)

    # ---- barrel pitched down into the bow; neck lifted, arched and turned to its left
    dors = _n((0, -0.36, 1.0))
    barrel = Loft([(*V(0, 14.4, 17.6), 2.2, 2.3, 2.6), (*V(0, 11.4, 18.0), 3.8, 3.4, 3.6), (*V(0, 7.2, 17.2), 4.2, 2.9, 4.0),
                   (*V(0, 2.8, 15.9), 4.8, 2.9, 4.7), (*V(0, -1.8, 14.3), 4.7, 3.2, 4.9), (*V(0, -5.8, 13.0), 3.9, 3.9, 4.7),
                   (*V(0, -9.0, 12.6), 2.7, 3.3, 3.6)], dors, n=34)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -4.6, 14.6), 2.7, 3.7, 4.4), (*V(0.1, -8.4, 17.6), 2.3, 3.3, 3.9), (*V(0.9, -11.6, 21.2), 1.85, 2.8, 2.9),
                 (*V(1.9, -12.8, 24.6), 1.6, 2.3, 2.1), (*V(2.6, -13.7, 26.4), 1.45, 1.8, 1.6)], _n((-0.25, 1.0, 0.8)), n=34)
    f.add(neck, k=1.6)
    # ---- legs. Joints: (x, y, z) above the base top; the ground is at 0.95 under each foot
    q = lambda sx, *a: [V(sx * x, y, z) for x, y, z in a]  # noqa: E731
    hind = {1: q(1, (2.8, 11.2, 18.0), (3.9, 6.2, 13.0), (3.3, 13.0, 8.8), (3.3, 11.4, 3.7), (3.4, 9.6, 1.0)),
            -1: q(-1, (2.8, 11.6, 18.0), (3.9, 7.8, 12.8), (3.5, 15.6, 9.2), (3.6, 15.4, 3.8), (3.7, 13.7, 1.0))}
    fore = {1: q(1, (2.8, -8.8, 11.4), (3.3, -5.6, 8.4), (3.4, -11.3, 2.0), (3.4, -5.7, 2.0), (3.5, -3.1, 1.8)),
            -1: q(-1, (2.8, -9.2, 11.6), (3.2, -7.0, 8.9), (3.3, -14.2, 6.1), (3.3, -18.0, 3.4), (3.4, -19.4, 1.0))}
    feet = []  # fetlock, hoof axis, how the feather falls
    for sx in (-1, 1):
        hip, st, ho, fe, to = hind[sx]
        f.add(_ell(hip + np.array([0, 1.4, 1.8]), st + np.array([0, 0.6, 0.4]), 2.4, 3.5, 0.62), k=0.9)  # thigh
        f.add(_ell(hip + np.array([0, 2.8, 0.4]), ho + (st - ho) * 0.55 + np.array([0, 1.2, 0]), 1.7, 1.9, 0.6), k=0.7)  # hamstring
        f.add(Sphere(st, 1.5), k=0.7)
        f.add(_ell(barrel.surf(0.42, 118, sx, -1.0), st + np.array([-sx * 0.9, 0.2, 0.4]), 1.1, 1.7, 0.6), k=1.1)  # flank fold
        f.add(Ellipsoid(V(sx * 3.4, 5.6, 15.2), (1.3, 1.9, 2.6)), k=1.4)
        f.add(Cone(st, ho, 1.55, 0.95), k=0.5)
        f.add(_ell(st + np.array([sx * 0.25, 0.3, 0.2]), st + (ho - st) * 0.62, 1.4, 1.7, 0.6), k=0.5)  # gaskin
        f.add(Cone(ho + (st - ho) * 0.55 + np.array([0, 1.7, 0.6]), ho + np.array([0, 0.95, 0.75]), 0.5, 0.55), k=0.3)  # Achilles tendon
        f.add(Ellipsoid(ho, (0.98, 1.18, 1.22)), k=0.25)
        f.add(Sphere(ho + np.array([0, 0.95, 0.65]), 0.62), k=0.2)  # point of the hock
        f.add(Cone(ho, fe, 0.9, 0.8), k=0.3)
        bk = np.array([0, 0.64, -0.05])
        f.add(Cone(ho + bk, fe + bk * 0.8, 0.45, 0.45), k=0.12)
        f.add(Sphere(fe, 1.05), k=0.25)
        feet.append((fe, _hoof(f, fe, to, 1.35, flat=True), np.array([0, 0.45, -0.9])))
        sh, el, kn, fe, to = fore[sx]
        f.add(_ell(barrel.surf(0.76, 26, sx, -0.9), sh, 1.25, 2.2, 0.58), k=0.7)  # shoulder blade
        f.add(_ell(sh + np.array([0, -0.4, 0.6]), el, 1.6, 1.9, 0.75), k=0.6)  # upper arm
        f.add(Ellipsoid(V(sx * 1.3, -9.8, 11.4), (1.5, 1.35, 2.8), rot_matrix(12, 0, 0)), k=0.9)  # breast
        f.add(Sphere(el + np.array([0, 0.5, 0.3]), 1.0), k=0.5)
        f.add(Cone(el, kn, 1.3, 0.92), k=0.5)
        f.add(_ell(el, el + (kn - el) * 0.62, 1.4, 1.65, 0.6), k=0.5)
        f.add(Ellipsoid(kn, (1.08, 1.15, 1.15)), k=0.25)
        f.add(Cone(kn, fe, 0.88, 0.8), k=0.25)
        w = _n(fe - kn)
        bk = np.array([0, 0.25, 0.6]) if sx > 0 else _n(np.cross((-1.0, 0, 0), w)) * -0.6
        if sx < 0 and bk[2] > 0:
            bk = -bk
        f.add(Cone(kn + bk, fe + bk * 0.8, 0.45, 0.45), k=0.12)
        f.add(Sphere(fe, 1.05), k=0.25)
        feet.append((fe, _hoof(f, fe, to, 1.35, flat=sx < 0), np.array([0, 0.45, -0.7]) if sx > 0 else np.array([0, 0.7, -0.7])))
    # ---- modelling on the lofts: a trace of ribs, hip bones, muscle edges and veins
    for sx in (-1, 1):
        for j in range(3):
            t0 = 0.42 + 0.06 * j
            pts = [barrel.surf(t0 + 0.028 - 0.045 * math.sin(math.radians(a)), a, sx, 0.3) for a in range(55, 135, 13)]
            f.sub(_cord(pts, [0.1 + 0.25 * math.sin(math.pi * (i + 1) / (len(pts) + 1)) for i in range(len(pts))]), k=0.9)
        p = barrel.surf(0.27, 48, sx, -0.35)
        f.add(_ell(p + np.array([0, -1.3, 0.1]), p + np.array([0, 1.7, -0.1]), 0.8, 0.9), k=0.6)
        f.add(_cord([neck.surf(t, 118 - 25 * t, sx, 0.0) for t in np.linspace(0.12, 0.88, 8)], [0.45] * 8), k=0.5)
        f.add(_cord([neck.surf(t, 150 - 10 * t, sx, -0.02) for t in np.linspace(0.2, 0.85, 7)], [0.28] * 7), k=0.2)
        sh, el = fore[sx][0], fore[sx][1]
        a = barrel.surf(0.72, 45, sx, 0.15)
        X1 = lambda p, x: np.array([sx * x, p[1], p[2]])  # noqa: E731
        f.sub(_cord([a, X1((a + el) / 2 + np.array([0, 1.0, 0]), 5.2), X1(el + np.array([0, 1.6, 1.6]), 4.9)], [0.25, 0.4, 0.25]), k=1.0)
    f.sub(_cord([barrel.surf(t, 0, 1, 0.2) for t in np.linspace(0.06, 0.3, 6)], [0.2, 0.4, 0.45, 0.45, 0.35, 0.15]), k=0.6)  # double rump
    # ---- head
    HL = Local(V(3.0, -14.2, 27.0), rot_matrix(0, 0, 40) @ rot_matrix(34, 0, 0) @ rot_matrix(0, 8, 0), 1.12)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    f.d[band] += (0.02 * Noise3(0.6, seed)(*Q) + 0.03 * Noise3(1.7, seed + 5)(*Q)).astype(np.float32)

    # ---- chain: round the base of the neck, a loose end hanging down the breast to the ground
    ring = []
    for a in np.linspace(-0.93 * math.pi, 0.93 * math.pi, 41):
        p = neck.surf(0.30, abs(math.degrees(a)), 1 if a > 0 else -1, 0.22)
        c = neck.at(0.30)[0]
        ring.append((p, _n(p - c)))
    _chain(f, ring)
    e = ring[-1][0]
    drop = [e, e + (0.7, -1.4, -2.0), V(1.2, -12.6, 6.5), V(1.0, -13.4, 2.6), V(1.6, -15.0, 1.45), V(4.0, -16.6, 1.4), V(7.2, -16.0, 1.4), V(9.0, -17.4, 1.4)]
    _chain(f, [(p, np.array([0, 0, 1.0]) if p[2] < H + 2.0 else np.array([0, -1.0, 0.01])) for p in _curve(drop, 40)])

    # ---- mane
    wind = np.array([0.0, 1.0, 0.1])
    for k, (off, n, sp) in enumerate(((0.75, 13, 0.75), (-0.75, 13, -0.75), (0.35, 12, 0.4), (-0.3, 12, -0.35), (0.0, 12, 0.08))):
        for i, t in enumerate(np.linspace(0.02, 0.97, n)):
            c, T, U, S, r = neck.at(t)
            S = S if S[0] > 0 else -S
            o = c + U * (r[1] - 0.45) + S * off
            L = (8.2 if k < 2 else 7.0) * (0.72 + 0.4 * math.sin(math.pi * min(1, t + 0.1))) * rng.uniform(0.85, 1.15)
            d = _n(U * (0.55 + 0.12 * k) + S * sp + wind * 0.55 + rng.uniform(-0.12, 0.12, 3))
            b = _n(S * sp * 0.9 + wind * 0.75 + np.array([0, 0, -0.95 + 0.28 * k + rng.uniform(-0.15, 0.15)]))
            f.add(_lock(o, d, L, rng.uniform(0.75, 1.05), T, b, wob=rng.uniform(0.05, 0.1) * (1 if (i + k) % 2 else -1)), k=0.16)
    # ---- tail: carried high, then falling in long locks
    dock = V(0, 15.0, 17.6)
    f.add(Cone(V(0, 13.2, 17.8), dock, 1.5, 1.15), k=0.7)
    tl = Loft([(*dock, 1.0, 1.0, 1.0), (*V(0.1, 17.0, 19.0), 1.0, 1.1, 1.1), (*V(0.5, 19.0, 18.4), 1.1, 1.2, 1.2), (*V(0.9, 20.2, 15.2), 1.2, 1.2, 1.2),
               (*V(1.1, 20.5, 10.6), 1.0, 1.1, 1.1), (*V(1.0, 20.3, 6.6), 0.7, 0.8, 0.8)], (1.0, 0, 0), n=16)
    f.add(tl, k=0.4)
    for i in range(34):
        t = 0.10 + 0.86 * (i / 33) ** 1.05
        c, T, U, S, r = tl.at(t)
        a = 2.4 * i
        e = U * math.cos(a) + S * math.sin(a)
        L = (8.4 - 3.4 * t) * rng.uniform(0.85, 1.12)
        d = _n(T + e * 0.55)
        b = _n(np.array([0.3 * e[0] + rng.uniform(-0.12, 0.12), 0.12 * e[1] - 0.1 * t, -1.0]))
        f.add(_lock(c + e * r[0] * 0.55, d, L, rng.uniform(0.8, 1.1), np.cross(d, e), b, wob=0.08 * (1 if i % 2 else -1)), k=0.16)
    # ---- feathered fetlocks
    for fe, ax, fall in feet:
        s1 = np.array([1.0, 0, 0])
        fwd = _n(np.cross(s1, ax))
        rear = fwd if fwd[1] + fwd[2] > 0 else -fwd  # the palmar side: behind, or on top where the foot is folded
        for ring in range(2):
            for i in range(9):
                a = math.radians(-128 + 32 * i + 16 * ring)
                e = rear * math.cos(a) + s1 * math.sin(a)
                L = (2.4 if ring else 1.7) * (0.8 + 0.3 * max(0.0, math.cos(a)))
                d = _n(e * 0.6 + ax * 0.85)
                f.add(_lock(fe + ax * (0.45 - 0.75 * ring) + e * 0.65, d, L, 0.75, np.cross(d, e), _n(ax * 0.8 + fall * 0.4 + e * 0.3), t=0.28, n=7, wob=0.05), k=0.12)

    # ---- the hill
    level = [(sx * abs(p[-1][0]), p[-1][1], 1.9) for legs in (hind, fore) for sx, p in legs.items()] + [(3.4, -11.3, 1.6), (3.4, -6.5, 1.8)]
    land = _Land(R_top, seed, level, [(9.6, 10.6), (12.6, 15.6), (-9.2, 3.0), (8.6, -9.4)])
    f.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.8, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 3.6)), k=0.12)
    _rider(f, V, land)
    _stone(f, V, land)
    _bramble(f, V, land, rng, 15.6, 2.0, ((1.8, 7.6, 5.4), (2.9, 6.0, 4.2), (4.5, 7.2, 5.0), (0.2, 5.4, 4.0)))
    _bramble(f, V, land, rng, -6.6, 18.4, ((0.1, 6.0, 4.4), (2.7, 6.0, 4.6), (4.6, 5.0, 3.4)))
    _hat(f, V, land, 13.4, -12.4)
    for x, y, s in ((-7.2, -17.6, 1.1), (-19.6, 1.8, 1.0), (-16.0, -15.6, 0.9), (18.8, -7.4, 1.1), (19.6, 9.2, 1.0), (11.0, 19.0, 1.0),
                    (-8.8, 7.2, 0.9), (-18.4, 7.8, 0.9), (6.6, 4.6, 0.8), (-6.6, -3.4, 0.7)):  # grass
        c = V(x, y, land.at(x, y) - 0.25)
        for j in range(config.fdm_pick(10, 6)):
            q0, w = 2.4 * j + x, math.sqrt((j + 0.3) / config.fdm_pick(10, 6))
            d = np.array([math.cos(q0), math.sin(q0), 0]) * w
            if math.hypot(x, y) > 19.5:  # near the rim: lean in, not over the edge
                o = np.array([x, y, 0]) / math.hypot(x, y)
                d = d - 0.85 * o * max(0.0, float(d @ o))
            f.add(_lock(c + d * 0.8 * s, d * 0.3 + (0, 0, 1.0), s * rng.uniform(3.8, 5.4) * (1.1 - 0.3 * w), 0.5, (-math.sin(q0), math.cos(q0), 0), d * 1.3 + (0, 0, 0.45), t=0.28, n=7, wob=0.0), k=0.06)
    for _ in range(14):  # stones
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(8, 22)
        x, y = r * math.cos(a), r * math.sin(a)
        if land.pool(np.array([x]), np.array([y]))[0] > 1.2:
            s = rng.uniform(0.5, 1.0)
            f.add(Ellipsoid(V(x, y, land.at(x, y) + 0.1), (s, s * 0.75, s * 0.6), rot_matrix(*rng.uniform(-20, 20, 2), rng.uniform(0, 180))), k=0.1)
    # ---- the face, on this grid and once more on a finer one
    def face(g):
        _head(g, HL)
        for x, L in ((-0.75, 3.6), (-0.25, 4.6), (0.3, 4.2), (0.8, 3.4)):  # forelock, falling between the eyes
            g.add(_lock(HL.p((x * 0.6, 0.1, 1.5)), HL.R @ np.array([x * 0.4, -0.5, 0.75]), L, 0.6, HL.R @ np.array([1.0, 0, 0]), HL.R @ np.array([x * 0.45, -1.0, -0.12])), k=0.15)
        for i in range(9):  # goat's beard
            a = i - 4
            o = HL.p((0.16 * a, -9.0 + 0.28 * abs(a), -1.75))
            g.add(_lock(o, (0.12 * a * 0.8, 0.12 * a * -0.3, -1.0), 4.9 - 0.62 * abs(a) - 0.5 * (i % 2), 0.55, HL.R[:, 0], (0.1 + 0.07 * a, 0.45, -1.0), t=0.34), k=0.1)

    lo, hi = np.array([-3.4, -12.6, -7.6]), np.array([3.4, -1.5, 3.2])  # the box (head frame) taken from the fine grid
    cor = np.array([HL.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
    g = Field(cor.min(0) - 0.4, cor.max(0) + 0.4, config.vox(0.1))
    ax = [np.clip((a - f.lo[k]) / f.h, 0, f.n[k] - 1) for k, a in enumerate(g.axes())]
    g.d = map_coordinates(np.minimum(f.d, 5.0), np.stack(np.meshgrid(*ax, indexing="ij")).astype(np.float32), order=1).astype(np.float32)
    face(f)
    face(g)

    if config.FDM:
        f.d -= 0.04
        g.d -= 0.04
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 1.5, np.hypot(Xg, Yg) - (R_top - 0.2), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(Xg, Yg) - (R - 0.25)).astype(np.float32)
    for q in (f, g):  # fill the air pockets left where locks and muscles overlap: air not joined to the outside
        air, _ = label(np.pad(q.d >= 0, 1, constant_values=q is f))
        rim = np.unique(np.r_[air[1].ravel(), air[-2].ravel(), air[:, 1].ravel(), air[:, -2].ravel(), air[:, :, 1].ravel(), air[:, :, -2].ravel(), air[0, 0, 0]])
        q.d[~np.isin(air[1:-1, 1:-1, 1:-1], rim) & (q.d >= 0)] = -0.5 * q.h
    HEAD_TOP = float(HL.p((0, -1.0, 1.5))[2] - H)
    box = lambda e: Manifold.cube([float(v) for v in (hi - lo) * HL.s + 2 * e], True).transform(np.column_stack([HL.R, HL.p((lo + hi) / 2)]))  # noqa: E731
    m = (f.to_manifold() - box(-0.03)) + (g.to_manifold() ^ box(0.0))
    m = _no_specks(m)
    parts = m.decompose()
    if len(parts) > 1:
        print("puca: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (horns and ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/puca.py",
#  "items": [
#   {"id": "detail:puca", "name": "Puca", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/puca.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "hills"],
#     "features": ["black horse", "blackberries", "boghole", "drowned rider", "goat beard", "goat horns", "grin", "hare ears", "ogham stone", "wild mane"],
#     "gear": ["broken chain"],
#     "origin": ["britannic", "irish"],
#     "pose": ["bowing on one knee, head turned, grinning"],
#     "race": ["puca"],
#     "role": ["trickster"],
#     "weapons": ["hooves", "horns"]}}
#  ]}
# ///
