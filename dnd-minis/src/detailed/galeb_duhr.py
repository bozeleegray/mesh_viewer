"""Galeb Duhr, Medium, 25 mm base: a boulder that wakes up. It has slept on its hillside long enough for moss to cap
it and a wind-bent pine to root in its crown; now it has got to its feet, beckons with one great open hand, and rests
the other on a small boulder at its side that is just opening its eyes at the call.

Body: one squat, faceted boulder (`Facet`: smooth intersection of random planes round an ellipsoid) that is all face:
a broken slab brow, pebble eyes in deep sockets, a wedge of a nose, a wide cracked mouth with block teeth and a beard
of hanging moss. Stubby legs and heavy arms are stacks of separate faceted stones with clefts at the joints. Cracks
run over the back and sides, and moss is grown on the faces that look up (`_moss`).

Base (rocky): the waking boulder, the bed the sleeper tore itself out of, loose stones, toadstools and grass.

No SRD stat block, so the base is engraved with the name only. Size and the boulder-animating ability are from the
stat block summary at https://www.aidedd.org/monster/galeb-duhr. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.elemental import _n, catmull

META = {"name": "Galeb Duhr", "diam": 25.0, "size": "M", "height": 17.7, "color": (146, 140, 124)}
TAGS = {"category": "monster", "race": "galeb duhr", "creature_type": "elemental", "role": "stone guardian",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["boulder body", "moss beard", "pine sapling", "waking boulder"], "pose": "beckoning, hand on a waking boulder"}
HEAD_TOP = None


class Facet(Prim):
    """A faceted stone: the smooth intersection of n random planes set round an ellipsoid."""

    def __init__(self, c, radii, R=None, seed=1, n=22, k=0.35, noise=None):
        rng = np.random.default_rng(seed)
        self.c, self.rad = np.asarray(c, float), np.asarray(radii, float)
        self.R = np.eye(3) if R is None else np.asarray(R, float)
        i = np.arange(n) + 0.5  # spread the planes evenly, then shake them
        z = 1 - 2 * i / n
        a = math.pi * (1 + 5 ** 0.5) * i + rng.uniform(0, 6.28)
        q = np.stack([np.sqrt(1 - z * z) * np.cos(a), np.sqrt(1 - z * z) * np.sin(a), z], 1) + rng.normal(0, 0.22, (n, 3))
        self.nl = q / np.linalg.norm(q, axis=1, keepdims=True)
        self.off = np.linalg.norm(self.nl * self.rad, axis=1) * rng.uniform(0.80, 0.95, n)
        self.nw = self.nl @ self.R.T
        self.k, self.noise = 0.45 * k, noise
        self.ell = Ellipsoid(c, self.rad * 1.04, self.R)

    def bbox(self):
        lo, hi = self.ell.bbox()
        return lo - 0.3, hi + 0.3

    def __call__(self, X, Y, Z):
        d = self.ell(X, Y, Z)
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        for n, o in zip(self.nw, self.off):
            d = smax(d, n[0] * dx + n[1] * dy + n[2] * dz - o, self.k)
        return d if self.noise is None else d + self.noise(X, Y, Z)


def _tube(f, pts, r0, r1, k=0.1, op="add", n=6, ease=1.0):
    c = catmull(pts, n)
    m = len(c) - 1
    r = [r1 + (r0 - r1) * (1 - i / m) ** ease for i in range(m + 1)]
    for i in range(m):
        f.apply(Cone(c[i], c[i + 1], r[i], r[i + 1]), op, k)


def _crack(f, center, dirs, r, k=0.08):
    """A crack cut along the surface, through the points seen from center in the directions dirs."""
    P = []
    for a, b in zip(dirs[:-1], dirs[1:]):
        for t in np.linspace(0, 1, 7, endpoint=False):
            q = f.surface_point(center, _n(np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t), t_max=14.0)
            if q is not None:
                P.append(q)
    for i in range(len(P) - 1):
        if np.linalg.norm(P[i + 1] - P[i]) < 2.0:
            s = math.sin(math.pi * (i + 0.6) / len(P)) ** 0.5
            f.sub(Cone(P[i], P[i + 1], r * s), k=k)


def _moss(f, zlo, seed, cover, thick, skip):
    """Thicken the field with cushions of moss on the faces that look up, above height zlo, except where skip > 0."""
    n1, n2, n3 = Noise3(2.6, seed), Noise3(0.95, seed + 1), Noise3(0.55, seed + 2)
    i0 = max(int((zlo - f.lo[2]) / f.h), 0)
    d = f.d[:, :, i0:]
    # parts are only evaluated near themselves: restore true distances outside before growing the surface
    far = distance_transform_edt(d > 0) * f.h - 0.5 * f.h
    d[:] = np.where(d > 1.5 * f.h, np.minimum(d, far), d).astype(np.float32)
    s = 2  # the slope from a blurred, half-resolution copy of the solid: only the broad faces count
    b = gaussian_filter((d[::s, ::s, ::s] < 0).astype(np.float32), 0.55 / (f.h * s))
    gx, gy, gz = np.gradient(b)
    up = -gz / (np.sqrt(gx ** 2 + gy ** 2 + gz ** 2) + 1e-3)
    I = np.nonzero(np.abs(d) < 1.8)
    p = [f.lo[k] + f.h * I[k] + (i0 * f.h if k == 2 else 0) for k in range(3)]
    u = map_coordinates(up, np.stack(I) / s, order=1, mode="nearest")
    m = np.clip((u - cover + 0.3 * n1(*p)) / 0.3, 0, 1) * np.clip((p[2] - zlo) / 0.8, 0, 1) * (1 - np.clip(skip(*p), 0, 1))
    grow = np.zeros_like(d)
    grow[I] = (m * thick * (1.25 - 0.95 * np.abs(n2(*p)) - 0.5 * np.abs(n3(*p)))).astype(np.float32)
    d -= gaussian_filter(grow, 0.09 / f.h)


def _hand(f, palm, R, spread, curl, seed, s=1.0):
    """Palm stone, three blunt fingers of two stones each and a thumb. R: columns side, palm normal, finger direction."""
    f.add(Facet(palm, (1.75 * s, 1.2 * s, 1.6 * s), R, seed, n=16, k=0.25), k=0.2)
    side, nrm, up = R[:, 0], R[:, 1], R[:, 2]
    for i, (o, a, ln) in enumerate(((-1.15, -spread, 0.95), (0.0, 0.0, 1.08), (1.15, spread, 0.95), (1.5, 62, 0.8))):
        t = math.radians(a)
        d = _n(up * math.cos(t) + side * math.sin(t))
        b = palm + side * o * s + (up * 1.25 * s if i < 3 else up * -0.35 * s)
        c, sn = math.cos(curl), math.sin(curl)
        d2 = _n(d * c + nrm * sn)
        w = _n(np.cross(d, nrm))
        m1, m2 = b + d * 0.55 * s * ln, b + d * 1.25 * s * ln + d2 * 0.75 * s * ln
        f.add(Facet(m1, (0.78 * s, 0.8 * s, 1.0 * s), np.stack([w, np.cross(d, w), d], 1), seed + 3 + i, n=14, k=0.2), k=0.22)
        f.add(Facet(m2, (0.72 * s, 0.74 * s, 1.0 * s), np.stack([w, np.cross(d2, w), d2], 1), seed + 9 + i, n=20, k=0.2), k=0.14)


def build(seed=1131):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.108)
    rng = np.random.default_rng(seed)
    g = H + 0.15
    n1, n2, n3 = Noise3(2.2, seed), Noise3(0.9, seed + 1), Noise3(0.45, seed + 2)
    grain = lambda X, Y, Z: 0.10 * n1(X, Y, Z) + 0.08 * n2(X, Y, Z) + 0.06 * n3(X, Y, Z)  # noqa: E731
    fine = lambda X, Y, Z: 0.08 * n2(X, Y, Z) + 0.05 * n3(X, Y, Z)  # noqa: E731
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 28.0), h)
    # ---- the boulder
    C = np.array([-0.2, 1.4, g + 9.4])
    Rb = rot_matrix(4, -5, 0)
    f.add(Facet(C, (7.3, 6.3, 7.4), Rb, seed + 3, n=24, k=0.45, noise=grain))
    f.add(Facet(C + (0.6, 1.2, 4.2), (5.0, 4.6, 4.2), rot_matrix(0, 12, 30), seed + 4, n=20, k=0.4, noise=grain), k=0.35)  # crown
    f.add(Facet(C + (0.3, -1.6, -4.0), (5.7, 4.6, 3.1), rot_matrix(-6, 0, 10), seed + 5, n=20, k=0.4, noise=grain), k=0.35)  # jaw
    face = lambda x, z: f.surface_point(np.array([x, C[1], C[2] + z]), (0, -1, 0), t_max=12.0)  # noqa: E731
    # ---- legs: a thigh stone, and a broad foot with three toe stones
    for sx in (-1, 1):
        toe = math.radians(sx * 20)
        fd = np.array([math.sin(toe), -math.cos(toe), 0.0])
        ank = np.array([sx * 4.1, -0.6 + 0.5 * sx, g + 1.2])
        Rf = rot_matrix(0, 0, sx * 20)
        f.add(Facet(ank + (-sx * 0.2, 0.9, 1.7), (2.3, 2.2, 2.0), Rf, seed + 20 + sx, n=16, k=0.3, noise=fine), k=0.15)
        f.add(Facet(ank + fd * 0.7 - (0, 0, 0.1), (2.2, 2.7, 1.45), Rf, seed + 24 + sx, n=18, k=0.3, noise=fine), k=0.15)
        for j in (-1, 0, 1):
            q = ank + fd * (3.1 - 0.35 * abs(j)) + np.array([math.cos(toe), math.sin(toe), 0]) * j * 1.35 - (0, 0, 0.45)
            f.add(Facet(q, (0.78, 1.05, 0.85), Rf, seed + 30 + j + 4 * sx, n=14, k=0.2), k=0.15)
    # ---- right arm raised, the open hand beckoning; left arm down, the hand on the waking boulder
    B = np.array([6.3, -6.1, g + 2.2])  # the waking boulder
    arms = ((-1, np.array([-6.6, 0.4, g + 11.6]), np.array([-9.2, -1.6, g + 10.8]), np.array([-8.9, -4.0, g + 14.6])),
            (1, np.array([6.4, 0.6, g + 11.4]), np.array([9.5, 0.0, g + 9.6]), np.array([8.4, -3.0, g + 7.0])))
    for sx, s, e, w in arms:
        f.add(Facet(s, (2.4, 2.5, 2.4), rot_matrix(0, sx * 25, 0), seed + 40 + sx, n=18, k=0.3, noise=fine), k=0.2)
        for i, (a, b, r) in enumerate(((s, e, 1.6), (e, w, 1.95))):  # the forearm is the heavier stone
            d = _n(b - a)
            u = _n(np.cross(d, (0.3, 0.2, 1.0)))
            L = np.linalg.norm(b - a)
            f.add(Facet((a + b) / 2, (r, r * 0.92, L / 2 + 0.55), np.stack([u, np.cross(d, u), d], 1), seed + 44 + i + 3 * sx, n=20, k=0.3, noise=fine), k=0.12)
    w = arms[0][3]
    up = _n((0.05, -0.12, 1.0))
    nr = _n(np.array([0.35, -1.0, 0.0]) - up * (np.array([0.35, -1.0, 0.0]) @ up))
    _hand(f, w + up * 1.9 + nr * 0.1, np.stack([np.cross(up, nr), nr, up], 1), 24, 0.55, seed + 60, 1.0)
    w = arms[1][3]
    dn = _n((-0.35, -1.0, -0.3))
    nr = _n(np.array([0.0, 0.0, -1.0]) - dn * (np.array([0.0, 0.0, -1.0]) @ dn))
    _hand(f, w + dn * 1.1, np.stack([np.cross(nr, dn), nr, dn], 1), 22, 0.6, seed + 80, 0.98)
    # ---- the waking boulder: slit eyes and a yawning crack of a mouth
    f.add(Facet(B, (3.0, 2.85, 2.75), rot_matrix(0, 0, 20), seed + 91, n=20, k=0.3, noise=fine), k=0.05)
    bf = _n((0.12, -1.0, 0.0))
    bs = np.array([-bf[1], bf[0], 0.0])
    for sx in (-1, 1):
        q = f.surface_point(B + bs * sx * 0.95 + (0, 0, 0.7), bf, t_max=6.0)
        f.sub(Ellipsoid(q, (0.78, 0.6, 0.5), rot_matrix(0, sx * 10, 7)), k=0.12)
        f.add(Sphere(q - bf * -0.02 + bf * -0.35, 0.52), k=0.03)
        f.add(Ellipsoid(q + (0, 0, 0.42) - bf * 0.1, (0.95, 0.5, 0.3), rot_matrix(0, sx * 10, 7)), k=0.12)  # heavy lid
    q = f.surface_point(B + (0, 0, -0.75), bf, t_max=6.0)
    f.sub(Ellipsoid(q, (1.25, 0.8, 0.42), rot_matrix(0, 6, 7)), k=0.12)
    # ---- cracks over the back, sides and forehead
    for dirs, r in ((((-0.3, 1, 0.9), (0.1, 1, 0.45), (-0.25, 1, 0.1), (0.2, 1, -0.5)), 0.34), (((-0.25, 1, 0.1), (-0.8, 0.8, 0.0), (-1, 0.5, -0.3)), 0.26),
                    (((0.1, 1, 0.45), (0.7, 0.9, 0.4), (1, 0.6, 0.1)), 0.26), (((0.5, -1, 0.85), (0.32, -1, 0.72), (0.42, -1, 0.55)), 0.24),
                    (((-1, -0.35, -0.2), (-0.9, -0.6, -0.42), (-1, -0.4, -0.65)), 0.24)):
        _crack(f, C, dirs, config.fdm_pick(r, r + 0.08))
    # ---- the face: sockets, nose, brow
    for sx in (-1, 1):
        q = face(sx * 2.55, 1.35)
        f.sub(Ellipsoid(q + (0, 0.1, 0), (1.75, 1.7, 1.3), rot_matrix(0, sx * 12, 0)), k=0.35)
        e = q + np.array([0, 1.15, -0.05])
        f.add(Sphere(e, 1.22), k=0.05)
        look = _n((0.16, -1.0, -0.08))
        f.sub(Sphere(e + look * 1.3, 0.5), k=0.06)  # pupil
        # lower lid, a chipped ledge of stone
        f.add(Facet(q + (sx * 0.1, 0.35, -1.35), (1.7, 1.0, 0.55), rot_matrix(12, sx * 8, 0), seed + 100 + sx, n=14, k=0.2), k=0.2)
        f.add(Facet(q + (sx * 0.35, -0.15, 1.65 + 0.35 * (sx < 0)), (2.5, 1.55, 0.85), rot_matrix(14, -sx * 15, -sx * 8), seed + 104 + sx, n=16, k=0.22, noise=fine), k=0.2)
    nq = face(0.0, 0.0)
    f.add(Facet(nq + (0, -0.05, 0.9), (0.95, 1.15, 1.9), rot_matrix(-16, 0, 0), seed + 110, n=14, k=0.25, noise=fine), k=0.25)
    f.add(Facet(nq + (0.05, -0.75, -0.55), (1.65, 1.45, 1.15), rot_matrix(-8, 0, 5), seed + 111, n=16, k=0.25, noise=fine), k=0.2)
    # ---- mouth: a wide crack, higher at one end, with uneven block teeth over a jutting lip
    mz = lambda x: -3.15 + 0.022 * x * x + 0.07 * x + 0.12 * math.sin(2.3 * x)  # noqa: E731
    xs = np.linspace(-4.1, 4.1, 15)
    M = [face(x, mz(x)) for x in xs]
    for i in range(14):
        s = 0.35 + 0.65 * math.sin(math.pi * (i + 0.5) / 14)
        f.sub(Cone(M[i] + (0, 0.25, 0), M[i + 1] + (0, 0.25, 0), 0.95 * s), k=0.12)
    for i, x in enumerate((-2.7, -1.55, -0.3, 1.05, 2.3)):
        j = int(np.argmin(np.abs(xs - x)))
        lower = i % 2 == 0
        f.add(Facet(M[j] + (0, 0.45, -0.5 if lower else 0.52), (0.62, 0.62, 0.72), rot_matrix(0, rng.uniform(-10, 10), 0), seed + 120 + i, n=12, k=0.15), k=0.06)
    for i in range(2, 12, 2):  # lower lip, broken into slabs
        q = (M[i] + M[i + 1]) / 2
        f.add(Facet(q + (0, 0.1, -1.25), (0.95, 0.85, 0.5), rot_matrix(10, 0, rng.uniform(-10, 10)), seed + 130 + i, n=12, k=0.15), k=0.18)
    HEAD_TOP = float(f.surface_point(C, (0, 0, 1.0), t_max=16.0)[2] - H)
    # ---- moss on everything that looks up, but not on the hands, face or waking boulder's face
    hand = lambda X, Y, Z: np.clip((-2.6 - Y) / 1.2, 0, 1) * np.clip((g + 12.6 - Z) / 1.0, 0, 1) + np.clip((-4.6 - X) / 0.8, 0, 1) * np.clip((-2.4 - Y) / 1.0, 0, 1) * np.clip((Z - g - 13.4) / 1.0, 0, 1)  # noqa: E731
    _moss(f, g + 9.0, seed + 140, 0.5, 0.42, hand)
    # ---- the beard: locks of hanging moss from under the lip
    for row, (dz, n, ln) in enumerate(((-4.65, 12, 3.7), (-5.2, 11, 3.0), (-5.7, 8, 2.4))):
        for i in range(n):
            t = (i + 0.5 * row) / (n - 1) * 2 - 1 if row != 1 else (i + 0.5) / n * 2 - 1
            x = 3.7 * t
            q = face(x, dz + 0.5 * t * t)
            if q is None:
                continue
            L = ln * (1.1 - 0.5 * abs(t)) * rng.uniform(0.7, 1.2)
            q = q + np.array([0, 0.15 - 0.15 * (2 - row), 0])
            sw = rng.uniform(-0.35, 0.35)
            P = [q, q + (sw, -0.35, -0.35 * L), q + (-sw, -0.2, -0.7 * L), q + (0.5 * sw, -0.4, -L)]
            _tube(f, P, 0.6, config.fdm_pick(0.24, 0.5), k=0.06, n=4)
    # ---- the pine in its crown: roots gripping the stone, a wind-bent trunk, pads of needles
    tp = f.surface_point(C + (1.6, 1.8, 0), (0, 0, 1.0), t_max=16.0)
    for a in np.linspace(0.3, 0.3 + 2 * math.pi, 6)[:-1]:
        P = [tp + (0, 0, 0.9)]
        for r in (0.7, 1.5, 2.3, 3.0):
            b = a + 0.3 * math.sin(2 * r + a)
            q = f.surface_point(C + np.array([1.6 + r * math.cos(b), 1.8 + r * math.sin(b), 0]), (0, 0, 1.0), t_max=16.0)
            if q is None or q[2] < tp[2] - 3.2:
                break
            P.append(q + (0, 0, 0.08))
        if len(P) > 2:
            _tube(f, P, 0.58, config.fdm_pick(0.25, 0.52), k=0.15, n=4)
    T = [tp - (0, 0, 0.5), tp + (0.35, 0.1, 1.6), tp + (-0.25, 0.2, 3.2), tp + (0.5, 0.0, 4.7), tp + (1.7, -0.2, 6.0)]
    _tube(f, T, 0.85, config.r_haft(0.5), k=0.2)
    pads = ((T[2] + (0, 0, 0.2), T[2] + (-2.5, -0.9, 0.9), 1.7), (T[3] - (0, 0, 0.5), T[3] + (2.6, 0.9, -0.5), 1.6), (T[3], T[3] + (-1.0, 1.0, 1.1), 1.4), (T[4] - (0.3, 0, 0.3), T[4] + (0.4, -0.2, 0.5), 1.75))
    nd = Noise3(0.6, seed + 150)
    for i, (a, b, r) in enumerate(pads):
        _tube(f, [a, (a + b) / 2 + (0, 0, -0.15), b], 0.52, config.r_haft(0.45), k=0.15, n=3)
        for j in range(9):  # each pad is a flat cloud of needle tufts
            t = j * 2.4
            q = b + np.array([math.cos(t), 0.85 * math.sin(t), 0]) * r * 0.62 * math.sqrt(j / 8) + (0, 0, 0.45 - 0.35 * j / 8)
            f.add(Displace(Ellipsoid(q, (0.82, 0.82, config.fdm_pick(0.62, 0.8))), lambda X, Y, Z: 0.2 * nd(X, Y, Z), 0.22), k=0.16)
    # ---- base dressing: the torn-up bed behind, loose stones, toadstools, grass
    for i, (t, r, s) in enumerate(((30, 9.9, 0.9), (41, 9.3, 1.7), (58, 9.9, 1.2), (69, 9.2, 0.8), (96, 9.8, 1.5), (106, 8.4, 1.0), (113, 10.1, 0.9), (131, 9.3, 1.9), (149, 10.0, 1.0))):
        t = math.radians(t)
        q = np.array([r * math.cos(t), r * math.sin(t), H + 0.35])
        f.add(Facet(q, (s, s * 0.8, s * 0.85), rot_matrix(rng.uniform(-20, 20), 30, math.degrees(t)), seed + 160 + i, n=14, k=0.2, noise=fine), k=0.15)
    for i, (x, y, s) in enumerate(((-9.7, -3.2, 1.1), (-10.0, -1.0, 0.8), (-7.6, -7.4, 0.75), (1.6, -9.6, 0.9), (0.4, -10.4, 0.6), (10.4, -0.6, 1.0), (-9.8, 3.6, 1.1))):
        f.add(Facet((x, y, H + 0.3 * s), (s, s * 0.85, s * 0.8), rot_matrix(0, 0, 40 * i), seed + 180 + i, n=14, k=0.2), k=0.12)
    for x, y, L, r in ((-4.9, -8.9, 2.3, 1.15), (-3.3, -9.7, 1.5, 0.85), (-6.2, -9.1, 1.3, 0.75)):  # toadstools
        q = np.array([x, y, H])
        t = q + (0.12, 0.1, L)
        f.add(Cone(q, t, config.r_haft(0.5)), k=0.15)
        f.add(Ellipsoid(t, (r, r, 0.62 * r)), k=0.1)
        for a in (0.4, 2.3, 4.2):
            f.add(Sphere(t + np.array([0.6 * r * math.cos(a), 0.6 * r * math.sin(a), 0.44 * r]), 0.2), k=0.05)
    for x, y in ((-8.6, -5.3), (3.3, -9.3), (9.7, 2.0), (-9.7, 1.2)):  # grass tufts
        for j in range(6):
            a = 1.05 * j
            q = np.array([x + 0.4 * math.cos(a), y + 0.4 * math.sin(a), H - 0.1])
            e = q + np.array([0.55 * math.cos(a), 0.55 * math.sin(a), rng.uniform(1.3, 2.0)])
            f.add(Cone(q, e, config.fdm_pick(0.42, 0.6), config.fdm_pick(0.27, 0.54)), k=0.1)
    X, Y, Z = f.grid()
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(Z < H + 1.5, np.maximum((H - 0.6) - Z, rr - (R_top - 0.1)), rr - (R_b - 0.1))).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + f.to_manifold()


def measure_height(m):
    """Top of the boulder (without the pine) above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/galeb_duhr.py",
#  "items": [
#   {"id": "detail:galeb_duhr", "name": "Galeb Duhr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.7, "preview": "dnd-minis/previews/detail/galeb_duhr.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["hills", "mountain", "plane-of-earth"],
#     "features": ["boulder body", "moss beard", "pine sapling", "waking boulder"],
#     "pose": ["beckoning, hand on a waking boulder"],
#     "race": ["galeb duhr"],
#     "role": ["stone guardian"],
#     "weapons": ["fists"]}}
#  ]}
# ///
