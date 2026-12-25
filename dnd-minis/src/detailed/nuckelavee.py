"""Nuckelavee, Large, 50 mm base: the skinless sea-demon of Orkney folklore, horse and rider grown into one body. It
comes up out of the breakers in a rage because someone is burning kelp on its beach, and reaches for the fire.

Detail pass: a flayed body built muscle by muscle in place of the stock horse and human kits.
- Muscles: each one is its own bundle (`Muscle`), a flattened spindle along a spline whose fibres run from tendon to
  tendon, laid over a bony core; ribs, spine, hip bones and tendons stand free between them, and veins are projected
  onto the finished surface (`_vein`).
- Horse: neck thrust forward, jaws wide, one huge eye in the forehead, a foreleg raised, fins on the legs.
- Rider: no legs; its flanks run down into the horse's shoulders in strands. Arms long enough to reach the ground, and
  an oversized skull-like head that lolls on a thin neck, jaw hanging.
- Kelp: straps that hang by their own weight over the body (`_drape`) for the mane, and a tail trailing in the surf.

Base: a shingle beach, one height field (`_Shore`), with a breaking wave behind, a kelp-burner's stone kiln alight in
front of the reaching hand, the burner's dropped rake, and wrack.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import binary_fill_holes, distance_transform_edt

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Ellipsoid, Field, Func, Noise2, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _basis, _n, _smoothstep
from detailed.folk import Torus
from detailed.nemean_lion import _limb
from detailed.undead import Tube, spline

META = {"name": "Nuckelavee", "diam": 50.0, "size": "L", "height": 41.0, "color": (150, 80, 76)}
TAGS = {"category": "monster", "race": "nuckelavee", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["skinless", "one eye", "fused rider", "long arms", "kelp mane", "fins", "breaking wave", "kelp kiln"],
        "pose": "stalking out of the surf, reaching down"}
HEAD_TOP = None
LIFT = 1.0  # level of the beach above the base top


class Muscle(Func):
    """A muscle: an elliptical bundle along a spline. w: half widths along it, flat: thickness / width, nrm: the
    outward direction (its thin axis). Fibres are grooves at a constant angle, so they converge on the tendons."""

    def __init__(self, pts, w, flat=0.6, nrm=(1, 0, 0), amp=0.17, pitch=0.85, n=5):
        Q = np.array(spline([np.asarray(p, float) for p in pts], n))
        self.w = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(w)), w)
        self.Q, self.flat = Q, float(flat)
        self.amp = config.fdm_pick(amp, amp * 1.15)
        self.N = max(4, round(4.6 * float(np.max(w)) * (0.5 + 0.5 * flat) * 1.3 / config.fdm_pick(pitch, pitch * 1.45)))
        r = float(self.w.max()) + 0.1
        super().__init__(self._d, Q.min(0) - r, Q.max(0) + r)
        self.nrm = np.asarray(nrm, float)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        best = np.full(X.shape, 1e9)
        u, v, e, w = (np.zeros(X.shape) for _ in range(4))
        for a, b, wa, wb in zip(self.Q[:-1], self.Q[1:], self.w[:-1], self.w[1:]):
            ab = b - a
            L2 = float(ab @ ab) + 1e-9
            t = np.clip(((X - a[0]) * ab[0] + (Y - a[1]) * ab[1] + (Z - a[2]) * ab[2]) / L2, 0, 1)
            o = [X - a[0] - t * ab[0], Y - a[1] - t * ab[1], Z - a[2] - t * ab[2]]
            d2 = o[0] ** 2 + o[1] ** 2 + o[2] ** 2
            m = d2 < best
            T = ab / math.sqrt(L2)
            nn = _n(self.nrm - T * (self.nrm @ T))
            sd = np.cross(T, nn)
            best = np.where(m, d2, best)
            v = np.where(m, o[0] * nn[0] + o[1] * nn[1] + o[2] * nn[2], v)
            u = np.where(m, o[0] * sd[0] + o[1] * sd[1] + o[2] * sd[2], u)
            w = np.where(m, wa + (wb - wa) * t, w)
        e2 = np.maximum(best - v * v, 1e-10)  # in-plane distance, end caps included
        k0 = np.sqrt(e2 / w ** 2 + (v / (self.flat * w)) ** 2)
        k1 = np.sqrt(e2 / w ** 4 + (v / (self.flat * w) ** 2) ** 2) + 1e-9
        d = k0 * (k0 - 1.0) / k1
        if self.amp:
            ph = np.arctan2(v / self.flat, u)
            d = d + self.amp * np.clip(w / 1.0, 0, 1) * (0.5 - 0.5 * np.cos(self.N * ph)) ** 1.5
        return d * 0.9


class Tri(Func):
    """A flat triangle of thickness 2 r (a fin membrane between two spines)."""

    def __init__(self, a, b, c, r):
        a, b, c = (np.asarray(p, float) for p in (a, b, c))
        self.p, self.r = (a, b, c), r
        P = np.stack([a, b, c])
        super().__init__(self._d, P.min(0) - r, P.max(0) + r)

    def _d(self, X, Y, Z):
        a, b, c = self.p
        nn = _n(np.cross(b - a, c - a))
        inside, edge = True, 1e9
        for p, q in ((a, b), (b, c), (c, a)):
            e = q - p
            o = [X - p[0], Y - p[1], Z - p[2]]
            t = np.clip((o[0] * e[0] + o[1] * e[1] + o[2] * e[2]) / (e @ e), 0, 1)
            edge = np.minimum(edge, sum((o[i] - t * e[i]) ** 2 for i in range(3)))
            m = np.cross(nn, e)
            inside = inside & (o[0] * m[0] + o[1] * m[1] + o[2] * m[2] >= 0)
        h = (X - a[0]) * nn[0] + (Y - a[1]) * nn[1] + (Z - a[2]) * nn[2]
        return np.where(inside, np.abs(h), np.sqrt(edge)) - self.r


# ------------------------------------------------------------------ surface helpers
def _tidy(f):
    """Close the hairline crevices between overlapping muscles, fill sealed pockets and trim slivers thinner than the
    print target can hold (a morphological closing, then an opening). Only what these change by more than about half a
    voxel is touched, so the sculpted surface keeps its smooth field."""
    h, rc, ro = f.h, config.fdm_pick(0.22, 0.3), config.fdm_pick(0.22, 0.34)
    s = binary_fill_holes(f.d < 0)
    f.d = np.where(s & (f.d >= 0), -0.5 * h, f.d).astype(np.float32)
    d = distance_transform_edt(distance_transform_edt(~s) * h < rc) * h
    f.d = np.minimum(f.d, rc - d + 0.6 * h).astype(np.float32)
    s = binary_fill_holes(f.d < 0)
    f.d = np.where(s & (f.d >= 0), -0.5 * h, f.d).astype(np.float32)
    d = distance_transform_edt(~(distance_transform_edt(s) * h > ro)) * h
    f.d = np.maximum(f.d, d - ro - 0.6 * h).astype(np.float32)


def _grad(f, p, e=0.3):
    q = np.array([p + s * e * np.eye(3)[i] for i in range(3) for s in (1, -1)])
    v = f.sample(q)
    g = np.array([v[0] - v[1], v[2] - v[3], v[4] - v[5]])
    n = np.linalg.norm(g)
    return g / n if n > 1e-6 else np.array([0, 0, 1.0])


def _project(f, p, off=0.0, it=6):
    p = np.asarray(p, float).copy()
    for _ in range(it):
        d = float(f.sample(p[None])[0])
        if d > 5:
            return None
        p -= _grad(f, p) * np.clip(d - off, -0.8, 0.8)
    return p


def _vein(f, pts, r=0.3, wob=0.35, rng=None):
    """A vein along pts, laid on the surface, wandering a little."""
    r = config.fdm_pick(r, r + 0.16)
    Q = np.array(spline([np.asarray(p, float) for p in pts], 6))
    out = []
    for i, p in enumerate(Q):
        j = rng.uniform(-wob, wob, 3) if 0 < i < len(Q) - 1 and i % 2 else 0
        q = _project(f, p + j, off=0.04)
        if q is not None and (not out or np.linalg.norm(q - out[-1]) < 2.5):
            out.append(q)
    if len(out) > 2:
        f.add(Tube(out, np.linspace(r, r * 0.75, len(out))), k=0.1)


def _drape(f, p, out, n, r, step=0.75, g=0.16):
    """Path of a wet strap thrown from p along `out` that falls and lies on whatever is below it."""
    p, v = np.asarray(p, float), _n(out) * step
    P = [p.copy()]
    for _ in range(n):
        v = v + np.array([0, 0, -g])
        v = v / np.linalg.norm(v) * step
        p = p + v
        for _k in range(4):
            d = float(f.sample(p[None])[0])
            if d >= r:
                break
            gr = _grad(f, p)
            p = p + gr * min(r - d + 0.02, 0.6)
            v = v - gr * min(0.0, v @ gr)
        P.append(p.copy())
    return P


def _strap(P, w, rng, flat=0.42):
    """Kelp blade along a path: narrow at the holdfast, ruffled, blunt-tipped."""
    n = len(P)
    ph = rng.uniform(0, 6)
    ws = [w * (0.7 + 0.3 * math.sin(math.pi * min(1, i / n * 1.3))) * (1 + 0.16 * math.sin(1.9 * i + ph)) for i in range(n)]
    ws[-1] = max(ws[-1] * 0.7, config.r_feature(0.4))
    d = P[-1] - P[0]
    side = np.cross(d, (0, 0, 1.0))
    nn = np.cross(side, d) if np.linalg.norm(side) > 0.4 * np.linalg.norm(d) else np.array([d[0], d[1], 0.05])
    return Muscle(P, ws, config.fdm_pick(flat, flat + 0.25), nn, amp=0.1, pitch=0.9, n=2)


def _spines_fin(roots, tips, r):
    out = [_limb([a, (a + b) / 2, b], [r * 1.35, r * 1.2, r], 3) for a, b in zip(roots, tips)]
    for i in range(len(roots) - 1):
        a, b, c, d = roots[i], roots[i + 1], tips[i], tips[i + 1]
        m = (c + d) / 2 * 0.72 + (a + b) / 2 * 0.28  # scalloped edge
        out += [Tri(a, b, m, r * 0.8), Tri(a, c, m, r * 0.8), Tri(b, d, m, r * 0.8)]
    return out


# ------------------------------------------------------------------ the beach
class _Shore:
    def __init__(self, R_top, seed):
        self.R = R_top - 0.25
        self.n1, self.n2, self.n3 = Noise2(5.5, seed), Noise2(1.7, seed + 1), Noise2(0.7, seed + 2)

    def edge(self, x):
        return 7.0 + 2.2 * np.sin(0.24 * x + 0.6) + 1.0 * np.sin(0.62 * x)

    def top(self, x, y):
        r = np.sqrt(x * x + y * y)
        land = LIFT - 0.1 + 0.28 * self.n1(x, y) + 0.1 * self.n2(x, y) + 0.05 * self.n3(x, y)
        s = y - self.edge(x) + 0.5 * self.n2(x, y)  # > 0: in the water
        sea = LIFT - 0.1 + 0.5 * np.exp(-((s - 0.35) / 0.42) ** 2) + 0.14 * np.sin(2.4 * s + self.n1(x, y)) \
            + 0.3 * np.exp(-((s - 3.1 - 0.7 * np.sin(0.7 * x)) / 0.4) ** 2)
        h = np.where(s > -0.3, np.maximum(sea, land - 0.5 * np.clip(s, 0, 1)), land)
        # the breaker: a steep concave face toward the beach, a long back
        yc = 18.2 - 0.012 * x * x + 0.5 * np.sin(0.5 * x)
        q = y - yc
        A = (5.6 + 1.0 * np.sin(0.42 * x + 1.0)) * _smoothstep(21.5, 9.0, np.abs(x))
        w = np.where(q < 0, np.exp(-(np.abs(q) / 1.9) ** 1.35), np.exp(-(q / 4.2) ** 2))
        streak = 0.2 * np.sin(2.6 * x + 1.5 * self.n1(x, y)) * w * (q < 0.3)
        h = h + A * w + streak * np.clip(A / 3, 0, 1)
        return h * _smoothstep(self.R + 0.3, self.R - 2.0, r) ** 0.6

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])


def _scene(H, R_top, land, seed):
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 12.0), config.vox(0.17))
    g.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.75, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 9.0)))
    P = lambda x, y, z=0.0: np.array([x, y, H + land.at(x, y) + z], float)  # noqa: E731
    kx, ky = 11.4, -13.8
    # shingle: rounded, flattened stones packed over the beach, larger toward the front
    placed = []
    for _ in range(6000):
        a, rr = rng.uniform(0, 2 * math.pi), R_top * math.sqrt(rng.uniform(0, 0.93))
        x, y = rr * math.cos(a), rr * math.sin(a)
        s = rng.choice([0.62, 0.85, 1.15, 1.6], p=[0.2, 0.36, 0.3, 0.14])
        if y > land.edge(x) - 0.6 or (x - kx) ** 2 + (y - ky) ** 2 < 5.0 ** 2 or rr + s > R_top - 0.5:
            continue
        if any((x - u) ** 2 + (y - v) ** 2 < (0.8 * (s + t)) ** 2 for u, v, t in placed):
            continue
        placed.append((x, y, s))
        g.add(Ellipsoid(P(x, y, 0.16 * s), s * np.array([rng.uniform(0.95, 1.2), rng.uniform(0.75, 0.95), rng.uniform(0.45, 0.6)]),
                        rot_matrix(*rng.uniform(-14, 14, 2), rng.uniform(0, 180))), k=0.08)
    # breaker: lip thrown forward in tongues, foam clots along it and down the face
    for i, x in enumerate(np.linspace(-15.5, 15.5, 19) + rng.uniform(-0.5, 0.5, 19)):
        yc = 18.2 - 0.012 * x * x + 0.5 * math.sin(0.5 * x)
        A = land.at(x, yc)
        if A < 2.0:
            continue
        c = np.array([x, yc - 0.2, H + A - 0.35])
        ln = rng.uniform(0.7, 1.9) * min(1, A / 5)
        g.add(_limb([c + (0, 0.7, -0.2), c + (0, -0.5 * ln, 0.55), c + (rng.uniform(-.4, .4), -1.15 * ln, 0.15), c + (rng.uniform(-.5, .5), -1.45 * ln, -0.5)],
                    [1.25, 1.1, 0.9, rf(0.5)], 4), k=0.6)
        for _ in range(9):
            q = rng.uniform(-1.5 * ln, 1.6)
            g.add(Sphere(c + (rng.uniform(-0.9, 0.9), q, 0.75 - 0.25 * abs(q) + rng.uniform(-0.35, 0.3)), rng.uniform(0.35, 0.72)), k=0.12)
    for _ in range(90):  # clots of foam on the swash lines
        x = rng.uniform(-20, 20)
        y = land.edge(x) + rng.choice([0.4, 3.2 + 0.7 * math.sin(0.7 * x)]) + rng.normal(0, 0.35)
        if x * x + y * y < (R_top - 1.6) ** 2:
            g.add(Sphere(P(x, y, 0.0), rng.uniform(0.35, 0.65)), k=0.15)
    # wrack: kelp left along the tide line and among the stones
    for x, y, a, n in ((-17.6, 3.4, 0.4, 6), (16.8, 1.2, 2.6, 6), (-19.0, -7.2, 1.7, 4), (3.2, -20.2, 0.2, 4)):
        o = P(x, y, 0.4)
        g.add(Ellipsoid(o, (1.1, 1.0, 0.7)), k=0.3)
        for j in range(n):
            q, L = a + (j - n / 2) * 0.75, rng.uniform(3.0, 5.2)
            pts = []
            for t in np.linspace(0, 1, 7):
                qq = q + 0.6 * math.sin(3 * t + j)
                u, v = x + L * t * math.cos(qq), y + L * t * math.sin(qq)
                m = math.hypot(u, v) / (R_top - 1.4)
                u, v = (u / m, v / m) if m > 1 else (u, v)
                pts.append(P(u, v, 0.45))
            g.add(_strap(pts, 0.72, rng, 0.5), k=0.1)
            g.add(Sphere(pts[4] + (0, 0, 0.3), 0.5), k=0.12)  # air bladder
    # the kelp kiln: a ring of stones, tangled stalks and tongues of flame
    for j in range(10):
        a = 2 * math.pi * j / 10 + 0.1
        x, y = kx + 3.7 * math.cos(a), ky + 3.7 * math.sin(a)
        g.add(Ellipsoid(P(x, y, 0.55), (1.0 * rng.uniform(0.9, 1.1), 1.25, 1.05 * rng.uniform(0.8, 1.15)), rot_matrix(rng.uniform(-8, 8), rng.uniform(-8, 8), math.degrees(a))), k=0.1)
    c = P(kx, ky)
    g.add(Ellipsoid(c, (3.2, 3.2, 1.3)), k=0.3)
    for j in range(11):
        a, b = rng.uniform(0, 2 * math.pi), rng.uniform(2.2, 3.0)
        d, o = np.array([math.cos(a), math.sin(a), 0]), rng.uniform(-1.1, 1.1, 2)
        g.add(_limb([c + (o[0], o[1], 0.75) - d * b, c + (o[0], o[1], 1.55), c + (o[0], o[1], 0.75) + d * b], [0.42, 0.5, 0.4], 4), k=0.08)
    for x, y, h, b in ((0, 0.1, 5.6, 0.7), (-1.5, 0.8, 4.2, -0.7), (1.5, 0.5, 4.6, 0.8), (0.4, -1.5, 4.0, -0.7), (-1.1, -1.1, 3.2, 0.6)):
        o = c + (x, y, 0.9)
        g.add(_limb([o, o + (b, 0.1, 0.34 * h), o + (-0.5 * b, 0.2, 0.7 * h), o + (0.45 * b, 0.3, h)], [1.0, 1.05, 0.7, rf(0.32)], 6), k=0.2)
    # the burner's rake, dropped
    a, b = P(-10.6, -19.0, 0.75), P(4.6, -17.4, 0.75)
    b[2] = a[2] = max(a[2], b[2])
    d, sd = _n(b - a), _n(np.cross((0, 0, 1.0), b - a))
    rh = config.r_haft(0.5)
    g.add(_limb([a, (a + b) / 2, b], [rh, rh, rh * 1.1], 2), k=0.06)
    g.add(_limb([a - sd * 2.5, a + sd * 2.5], [0.62, 0.62], 2), k=0.08)
    for j in range(5):
        o = a + sd * (-2.2 + 1.1 * j)
        g.add(_limb([o, o - d * 0.9 - (0, 0, 0.1), o - d * 1.5 - (0, 0, 0.8)], [0.4, 0.4, rf(0.3)], 3), k=0.05)
    X, Y, Z = g.grid()
    lim = np.maximum((H - 0.5) - np.broadcast_to(Z, g.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25))
    g.d = np.maximum(g.d, lim).astype(np.float32)
    _tidy(g)
    return g.to_manifold()


# ------------------------------------------------------------------ heads
def _teeth(f, pts, dirs, ln, r):
    for p, d, L in zip(pts, dirs, ln):
        f.add(_limb([p - d * 0.35, p + d * L], [r, config.fdm_pick(r * 0.72, max(r * 0.85, 0.5))], 2), k=0.04)


def _horse_head(f, c, M, s, rng):
    """Flayed horse head, jaws wide, one eye. Local frame: -y forward, z up."""
    P = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, r, R=None: Ellipsoid(P(*q), np.array(r) * s, M if R is None else M @ R)  # noqa: E731
    D = lambda x, y, z: M @ np.array([x, y, z], float)  # noqa: E731
    g = 0.62
    hy, hz = -0.05, -0.45
    jaw = lambda x, y, z: P(x, hy + math.cos(g) * (y - hy) - math.sin(g) * (z - hz), hz + math.sin(g) * (y - hy) + math.cos(g) * (z - hz))  # noqa: E731
    JR = M @ rot_matrix(math.degrees(g), 0, 0)
    ops = [("add", E((0, 0.05, 0.1), (0.82, 0.95, 0.82)), 0.6),
           ("add", _limb([P(0, -0.3, 0.3), P(0, -1.4, 0.2), P(0, -2.5, -0.02)], [0.72 * s, 0.55 * s, 0.42 * s], 4), 0.6),
           ("add", E((0, -2.62, -0.06), (0.5, 0.45, 0.4)), 0.4),
           ("add", _limb([jaw(0, 0.0, -0.55), jaw(0, -1.1, -0.72), jaw(0, -2.25, -0.66)], [0.58 * s, 0.44 * s, 0.36 * s], 4), 0.5),
           ("add", Ellipsoid(jaw(0, -2.35, -0.62), np.array([0.44, 0.36, 0.3]) * s, JR), 0.3)]
    f.apply_ops(ops)
    f.sub(Ellipsoid(P(0, -1.75, -0.62), np.array([0.34, 1.35, 0.36]) * s, M @ rot_matrix(14, 0, 0)), k=0.3)  # palate
    f.sub(Ellipsoid(jaw(0, -1.45, -0.25), np.array([0.3, 1.0, 0.24]) * s, JR), k=0.25)
    f.add(_limb([jaw(0, -0.5, -0.45), jaw(0, -1.4, -0.3), jaw(0.05, -2.1, -0.18), jaw(0.24, -2.7, -0.34), jaw(0.34, -2.9, -0.75)], [0.28 * s, 0.27 * s, 0.24 * s, 0.2 * s, 0.14 * s], 5), k=0.15)  # tongue
    for sx in (-1, 1):
        nn = D(sx, 0, 0)
        for pts, w, fl in ((((0.62, -0.95, 0.16), (0.8, -0.45, -0.3), (0.72, 0.1, -0.95)), (0.3, 0.52, 0.3), 0.5),  # masseter
                           (((0.6, -0.95, 0.0), (0.72, -0.6, -0.5), (0.58, -0.45, -1.1)), (0.22, 0.32, 0.2), 0.6),
                           (((0.5, 0.1, 0.75), (0.8, 0.05, 0.4), (0.8, -0.05, -0.15)), (0.3, 0.45, 0.25), 0.5),  # temporal
                           (((0.5, -0.95, 0.3), (0.5, -1.7, 0.12), (0.42, -2.45, 0.1)), (0.16, 0.24, 0.14), 0.7),  # lip lifter
                           (((0.62, -0.9, -0.05), (0.54, -1.6, -0.14), (0.46, -2.2, -0.2)), (0.14, 0.19, 0.12), 0.8)):
            f.add(Muscle([P(sx * a, b, z) for a, b, z in pts], [q * s for q in w], fl, nn, pitch=0.7, amp=0.14), k=0.14)
        f.add(_limb([P(sx * 0.6, -1.25, 0.12), P(sx * 0.86, -0.6, 0.18), P(sx * 0.82, 0.0, 0.2)], [0.1 * s, 0.13 * s, 0.1 * s], 4), k=0.12)  # cheekbone
        f.add(Muscle([P(sx * 0.2, -1.05, 0.68), P(sx * 0.22, -1.8, 0.5), P(sx * 0.24, -2.6, 0.3)], [0.16 * s, 0.2 * s, 0.12 * s], 0.5, D(sx * 0.3, 0, 1), pitch=0.7, amp=0.14), k=0.14)
        f.sub(E((sx * 0.4, -2.85, 0.14), (0.2, 0.26, 0.18), rot_matrix(25, 0, sx * 25)), k=0.12)  # nostril
        f.add(Tube([P(sx * 0.3, -2.8, 0.12) + D(0.16 * math.cos(q), 0.0, 0.18 * math.sin(q)) * s for q in np.linspace(-1.3 + (sx < 0) * math.pi, 1.6 + (sx < 0) * math.pi, 6)], [0.08 * s] * 6), k=0.12)
        t = config.fdm_pick(0.8, 1.15)  # ears, laid back and ragged
        b0, tip = P(sx * 0.56, 0.3, 0.66), P(sx * 1.02, 1.22, 0.78)
        op = D(sx * 0.6, -0.4, 0.7)
        f.add(FlatCone(b0 + (tip - b0) * 0.25, tip, 0.33 * s, 0.13 * s, t, side=np.cross(op, tip - b0), rr=0.25), k=0.2)
        f.sub(_limb([b0 + op * 0.5 + (tip - b0) * 0.25, b0 + op * 0.45 + (tip - b0) * 0.75], [0.36, 0.2], 2), k=0.12)
        _teeth(f, [P(sx * 0.4, y, -0.32) for y in (-1.0, -1.32, -1.64)], [D(0, 0, -1)] * 3, [0.85] * 3, 0.42)
        _teeth(f, [jaw(sx * 0.34, y, -0.42) for y in (-1.1, -1.42, -1.74)], [JR @ np.array([0, 0, 1.0])] * 3, [0.85] * 3, 0.42)
    for a in np.linspace(-1.15, 1.15, 5):  # incisors, long and bared
        _teeth(f, [P(0.31 * math.sin(a), -2.58 - 0.31 * math.cos(a), -0.24)], [_n(D(0.1 * math.sin(a), -0.25, -1))], [1.4], 0.42)
        _teeth(f, [jaw(0.32 * math.sin(a), -2.3 - 0.32 * math.cos(a), -0.45)], [_n(JR @ np.array([0.1 * math.sin(a), -0.25, 1]))], [1.2], 0.4)
    # the eye: a huge ball in a raised socket in the middle of the forehead
    ax = _n(D(0, -0.72, 0.7))
    o = P(0, -0.52, 0.66)
    f.add(Sphere(o - ax * 0.1 * s, 0.6 * s), k=0.4)
    f.sub(Sphere(o + ax * 0.52 * s, 0.47 * s), k=0.12)
    f.add(Sphere(o + ax * 0.2 * s, 0.45 * s), k=0.04)
    f.add(Torus(o + ax * 0.36 * s, ax, 0.5 * s, 0.13 * s), k=0.12)
    f.sub(Torus(o + ax * 0.6 * s, ax, 0.24 * s, 0.045 * s), k=0.08)  # iris
    f.sub(Sphere(o + ax * 0.69 * s, 0.13 * s), k=0.06)
    B = _basis(ax, M[:, 0])
    for a in (0.5, 1.4, 2.5, 3.6, 5.7):
        e = B[:, 0] * math.cos(a) + B[:, 1] * math.sin(a)
        _vein(f, [o + e * 0.62 * s + ax * 0.2 * s, o + e * 0.95 * s - ax * 0.05 * s, o + e * 1.25 * s - ax * 0.4 * s], 0.26, 0.2, rng)
    return P, jaw


def _rider_head(f, c, M, s, rng):
    """Oversized flayed human head, wide snout of a mouth hanging open. Local frame: -y forward, z up."""
    P = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, r, R=None: Ellipsoid(P(*q), np.array(r) * s, M if R is None else M @ R)  # noqa: E731
    D = lambda x, y, z: M @ np.array([x, y, z], float)  # noqa: E731
    g = 0.5
    hy, hz = -0.1, -0.35
    jaw = lambda x, y, z: P(x, hy + math.cos(g) * (y - hy) - math.sin(g) * (z - hz), hz + math.sin(g) * (y - hy) + math.cos(g) * (z - hz))  # noqa: E731
    JR = M @ rot_matrix(math.degrees(g), 0, 0)
    f.apply_ops([("add", E((0, 0.15, 0.3), (0.98, 1.12, 0.92)), 0.6),
                 ("add", E((0, -0.45, -0.1), (0.78, 0.6, 0.62)), 0.6),
                 ("add", E((0, -0.85, -0.36), (0.64, 0.5, 0.3)), 0.5),  # projecting upper jaw
                 ("add", E((0, 0.2, -0.45), (0.5, 0.6, 0.45)), 0.5),
                 ("add", E((0, -0.2, -0.5), (0.74, 0.5, 0.5)), 0.5),  # cheeks
                 ("add", _limb([jaw(-0.62, 0.0, -0.4), jaw(-0.56, -0.5, -0.78), jaw(-0.3, -1.05, -0.82), jaw(0.3, -1.05, -0.82), jaw(0.56, -0.5, -0.78), jaw(0.62, 0.0, -0.4)],
                               [0.25 * s, 0.25 * s, 0.23 * s, 0.23 * s, 0.25 * s, 0.25 * s], 5), 0.9),
                 ("add", Ellipsoid(jaw(0, -0.6, -0.92), np.array([0.6, 0.62, 0.17]) * s, JR), 0.4)])
    f.sub(E((0, -0.95, -0.74), (0.5, 0.62, 0.22)), k=0.2)
    f.sub(Ellipsoid(jaw(0, -0.7, -0.56), np.array([0.46, 0.5, 0.22]) * s, JR), k=0.2)
    f.add(_limb([jaw(0, -0.2, -0.75), jaw(0.03, -0.75, -0.62), jaw(0.14, -1.2, -0.56), jaw(0.24, -1.42, -0.85), jaw(0.27, -1.45, -1.25)], [0.27 * s, 0.26 * s, 0.22 * s, 0.18 * s, 0.13 * s], 5), k=0.12)
    for sx in (-1, 1):
        f.add(_limb([P(sx * 0.1, -1.0, 0.4), P(sx * 0.42, -0.94, 0.47), P(sx * 0.76, -0.66, 0.38), P(sx * 0.84, -0.45, 0.1)], [0.1 * s, 0.13 * s, 0.11 * s, 0.08 * s], 4), k=0.9)  # brow
        f.add(_limb([P(sx * 0.35, -1.0, -0.18), P(sx * 0.7, -0.78, -0.14), P(sx * 0.92, -0.3, 0.0), P(sx * 0.92, 0.1, 0.06)], [0.13 * s, 0.15 * s, 0.11 * s, 0.08 * s], 4), k=0.7)  # cheekbone
        nn = D(sx, -0.2, 0)
        for j in range(3):  # temporal fan
            a = -0.45 + 0.55 * j
            f.add(Muscle([P(sx * 0.68, a * 1.0 - 0.02, 0.98 - 0.25 * abs(a - 0.1)), P(sx * 0.96, a * 0.6 - 0.12, 0.52), P(sx * 0.92, -0.3, 0.05)], [0.2 * s, 0.24 * s, 0.12 * s], 0.45, nn, pitch=0.65, amp=0.14), k=0.12)
        f.add(Muscle([P(sx * 0.88, -0.5, -0.08), P(sx * 0.92, -0.35, -0.5), jaw(sx * 0.68, -0.25, -0.72)], [0.2 * s, 0.33 * s, 0.22 * s], 0.6, nn, pitch=0.65, amp=0.14), k=0.12)
        for y0, y1 in ((-0.75, -0.72), (-0.55, -0.5)):  # cheek strands across the corner of the gape
            f.add(Muscle([P(sx * 0.66, y0, -0.25), P(sx * 0.66, y0 + 0.02, -0.6), jaw(sx * 0.58, y1, -0.72)], [0.13 * s, 0.12 * s, 0.13 * s], 0.7, nn, pitch=0.6, amp=0.1), k=0.12)
        for q in ((0.6, -0.98, -0.12), (0.34, -1.14, -0.1)):  # lip lifters down to the teeth
            f.add(Muscle([P(sx * q[0], q[1] + 0.05, q[2]), P(sx * (q[0] - 0.03), q[1] - 0.12, -0.4)], [0.12 * s, 0.1 * s], 0.7, D(sx * 0.4, -1, 0), pitch=0.6, amp=0.1), k=0.1)
        f.sub(E((sx * 0.4, -1.0, 0.15), (0.27, 0.36, 0.23), rot_matrix(0, sx * 12, sx * 14)), k=0.12)  # socket
        eo = P(sx * 0.4, -0.86, 0.14)
        f.add(Sphere(eo, 0.2 * s), k=0.04)  # lidless eye
        f.sub(Sphere(eo + D(sx * 0.05, -0.2, -0.03) * s, 0.065 * s), k=0.04)
        f.sub(_limb([P(sx * 0.09, -1.2, 0.08), P(sx * 0.14, -1.28, -0.16)], [0.06 * s, 0.09 * s], 2), k=0.06)  # nose hole
        f.sub(E((sx * 1.0, 0.18, 0.0), (0.12, 0.1, 0.12)), k=0.1)  # ear hole
        f.add(Torus(P(sx * 0.97, 0.18, 0.0), nn, 0.15 * s, 0.06 * s), k=0.1)
    n = 9
    for i in range(n):  # wide rows of teeth
        a = (i / (n - 1) - 0.5) * 2.5
        _teeth(f, [P(0.56 * math.sin(a), -0.78 - 0.44 * math.cos(a), -0.5)], [_n(D(0.08 * math.sin(a), -0.1, -1))], [0.75 + 0.35 * (i in (2, 6))], 0.36)
        _teeth(f, [jaw(0.54 * math.sin(a), -0.72 - 0.42 * math.cos(a), -0.7)], [_n(JR @ np.array([0.05 * math.sin(a), -0.1, 1]))], [0.65 + 0.35 * (i in (1, 7))], 0.35)
    for sx in (-1, 1):
        _vein(f, [P(sx * 0.5, -0.8, 0.75), P(sx * 0.55, -0.4, 1.05), P(sx * 0.35, 0.1, 1.25), P(sx * 0.5, 0.7, 1.05)], 0.21, 0.12, rng)
        _vein(f, [P(sx * 0.4, -0.2, 1.15), P(sx * 0.1, 0.1, 1.25), P(-sx * 0.05, 0.6, 1.2)], 0.2, 0.12, rng)
        for a in (0.25, 0.6):  # muscles of the nape, spreading over the back of the skull
            f.add(Muscle([P(sx * a * 1.1, 1.0, 0.62), P(sx * a * 1.1, 1.1, 0.15), P(sx * a * 0.8, 0.85, -0.35)], [0.12 * s, 0.2 * s, 0.15 * s], 0.5, D(0, 1, 0), pitch=0.65, amp=0.14), k=0.14)
    return P


def _hand(f, W, d, back, L, sx, spread, curls, claw=2.0):
    """Clawed hand: wrist W, fingers along d, `back` the back of the hand; curls: bend per joint for the 4 fingers."""
    d = _n(d)
    back = _n(back - d * (back @ d))
    side = np.cross(d, back) * sx
    r0 = config.fdm_pick(0.6, 0.68)
    palm = W + d * 0.34 * L
    f.add(Ellipsoid(palm, (0.24 * L, 0.36 * L, 0.15 * L), np.stack([_n(np.cross(d, back)), d, back], 1)), k=0.5)
    fingers = [(j - 1.5) * spread for j in range(4)]
    for j, a in enumerate(fingers + [None]):
        if a is None:  # thumb
            u, p, ln, cu = _n(d * 0.55 - side * 0.85), W + d * 0.18 * L - side * 0.16 * L, 0.27 * L, curls[0] * 0.7
        else:
            u = _n(d * math.cos(a) + side * math.sin(a))
            p, ln, cu = W + d * 0.5 * L + side * 0.12 * L * (j - 1.5), L * (0.34, 0.38, 0.36, 0.29)[j], curls[j]
            f.add(_limb([W + d * 0.12 * L + back * 0.12 * L, p + back * 0.12 * L], [0.36, 0.42], 2), k=0.12)  # tendon
        pts, b = [p], back - u * (back @ u)
        for i in range(3):
            q = cu * (i + 0.35)
            pts.append(pts[-1] + (u * math.cos(q) - b * math.sin(q)) * ln * (1.0, 0.8, 0.6)[i])
        for i in range(3):
            f.add(_limb([pts[i], pts[i + 1]], [r0 * (1.0 - 0.06 * i), r0 * (0.9 - 0.06 * i)], 2), k=0.08)
            f.add(Sphere(pts[i] + b * 0.1, r0 * 1.24), k=0.12)
        q = cu * 3.1
        t = u * math.cos(q) - b * math.sin(q)
        t2 = u * math.cos(q + 0.5) - b * math.sin(q + 0.5)
        f.add(_limb([pts[-1] - t * 0.3, pts[-1] + t * claw * 0.5, pts[-1] + t * claw * 0.5 + t2 * claw * 0.5], [r0 * 0.92, r0 * 0.78, config.fdm_pick(0.24, 0.5)], 4), k=0.06)


def _hoof(c, ax, fwd, r=1.5, hgt=1.7):
    """Hoof with a flat sole at c, axis `ax` up into the pastern."""
    M = _basis(ax, fwd)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.sqrt(a * a + (b * 0.92 + 0.12 * w) ** 2)
        ring = 0.07 * np.cos(2 * np.pi * w / 0.62)
        return smax(q - (r - 0.24 * w) - ring, np.maximum(-w, w - hgt), 0.18) * 0.9
    return Func(fn, c - 2.9, c + 2.9)


# ------------------------------------------------------------------ the figure
def build(seed=2207):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    land = _Shore(R_top, seed)
    A = lambda x, y, z: np.array([x, y, H + LIFT + z], float)  # noqa: E731
    f = Field((-18.5, -22.5, H + 0.2), (18.5, 22.0, H + 44.5), config.vox(0.16))
    ops = []
    add = lambda p, k=0.3: ops.append(("add", p, k))  # noqa: E731
    mus = lambda pts, w, flat, nrm, k=0.16, **kw: add(Muscle(pts, w, flat, nrm, **kw), k)  # noqa: E731
    # ---- horse: bony core
    trunk = [A(0, -6.4, 15.4), A(0, -2, 15.0), A(0, 3.4, 15.4), A(0, 8, 17.0), A(0, 12.4, 17.2)]
    tw = [4.0, 5.1, 4.7, 3.4, 3.2]
    add(Muscle(trunk, tw, 0.72, (1, 0, 0), amp=0), 0)
    add(Muscle([A(0, -5.0, 17.4), A(0, -9.0, 20.4), A(0, -12.6, 23.2)], [4.0, 2.7, 2.1], 0.58, (1, 0, 0), amp=0), 1.2)
    for sx in (-1, 1):
        X = lambda x, y, z: A(sx * x, y, z)  # noqa: E731,B023
        out = np.array([sx, 0.0, 0.0])
        for j in range(8):  # ribs
            y = -3.2 + 1.32 * j
            cz = float(np.interp(y, [-6.4, -2, 3.4, 8], [15.4, 15.0, 15.4, 17.0]))
            w = float(np.interp(y, [-6.4, -2, 3.4, 8], tw[:4])) + 0.14
            pts = [X(0.72 * w * math.cos(q), y + 1.1 * (1 - math.sin(q)) * 0.7, cz + w * math.sin(q)) for q in np.radians(np.linspace(78, -52 + 5 * j, 9))]
            add(Tube(pts, [0.5] * 9), 0.22)
        # neck
        mus([X(1.4, -12.2, 23.6), X(2.4, -8.6, 21.3), X(2.7, -4.0, 19.4)], [0.7, 1.45, 1.1], 0.55, out)
        mus([X(1.6, -12.0, 21.8), X(2.4, -9.6, 18.4), X(3.2, -8.0, 13.8)], [0.7, 1.2, 1.1], 0.7, out)
        mus([X(1.9, -10.8, 21.6), X(2.7, -7.6, 18.6), X(3.3, -5.2, 16.0)], [0.6, 1.15, 0.8], 0.55, out)
        mus([X(0.8, -11.6, 20.9), X(1.4, -10.4, 17.6), X(1.1, -9.0, 13.8)], [0.6, 0.85, 0.7], 0.8, (sx * 0.6, -1, 0))
        # shoulder blade and breast
        mus([X(2.6, -3.6, 20.6), X(3.7, -6.0, 17.4), X(3.7, -8.2, 13.6)], [0.7, 1.35, 1.0], 0.65, out)
        mus([X(2.9, -1.8, 20.2), X(4.0, -4.0, 17.0), X(4.1, -6.8, 13.6)], [0.8, 1.45, 0.9], 0.6, out)
        mus([X(3.1, -0.2, 18.8), X(4.2, -1.9, 15.4), X(4.0, -4.6, 11.8)], [0.9, 1.9, 0.9], 0.62, out)
        mus([X(1.0, -9.6, 14.6), X(2.1, -9.2, 12.6), X(3.0, -7.0, 10.8)], [1.1, 1.5, 0.8], 0.75, (sx * 0.5, -1, 0))
        mus([X(2.0, 4.6, 19.6), X(3.6, 1.6, 17.6), X(4.1, -1.6, 14.4)], [0.9, 1.5, 0.8], 0.3, out)  # latissimus
        for j in range(4):  # serratus: fingers between the ribs
            mus([X(3.6, -1.4 + 1.3 * j, 11.4 + 0.2 * j), X(3.9, -2.4 + 1.3 * j, 13.2)], [0.55, 0.45], 0.6, out, k=0.12)
        mus([X(1.0, -6.5, 10.6), X(1.4, 0, 10.0), X(1.2, 5.5, 12.2), X(1.0, 10.0, 14.4)], [0.8, 1.2, 1.1, 0.7], 0.6, (sx * 0.3, 0, -1))
        mus([X(3.3, 3.6, 12.6), X(3.2, 6.2, 14.6), X(3.0, 8.8, 17.0)], [0.8, 1.4, 0.8], 0.4, out)
        # back and croup
        mus([X(1.3, 1.0, 20.0), X(1.5, 5.0, 20.3), X(1.4, 9.0, 20.4)], [0.8, 1.0, 0.9], 0.6, (sx * 0.4, 0, 1))
        add(_limb([X(1.6, 8.2, 20.6), X(3.7, 7.4, 19.8)], [0.8, 0.95], 3), 0.5)  # hip bone
    for i, q in enumerate(np.linspace(0, 1, 9)):  # spine behind the rider
        add(Ellipsoid(A(0, 3.4 + 10.6 * q, 20.7 + 0.5 * math.sin(math.pi * q) - 1.6 * q ** 3), (0.55, 0.62, 0.95), rot_matrix(-20, 0, 0)), 0.2)
    add(Tube([A(0, -11.6 + 0.35 * i, 20.6 - 0.95 * i) + np.array([0, -0.75 + 0.05 * i, 0]) for i in range(9)], [0.95] * 9), 0.3)  # windpipe
    for i in range(8):
        add(Torus(A(0, -12.2 + 0.38 * i, 20.2 - 0.95 * i), (0, 0.35, -1), 0.82, 0.3), 0.1)
    # ---- legs
    fins, hooves = [], []
    fore = {-1: (None, A(-3.7, -5.6, 11.4), A(-4.0, -9.2, 6.8), A(-4.2, -10.6, 2.7), A(-4.2, -11.9, 0)),
            1: (None, A(3.8, -6.0, 11.4), A(4.3, -11.0, 9.8), A(4.4, -9.8, 5.4), A(4.4, -8.3, 3.9))}
    hind = {-1: (A(-3.0, 9.6, 17.2), A(-4.2, 4.6, 11.6), A(-4.0, 9.4, 7.0), A(-4.2, 7.6, 2.6), A(-4.2, 6.3, 0)),
            1: (A(3.0, 9.8, 17.2), A(4.4, 6.8, 11.2), A(4.2, 14.0, 7.6), A(4.4, 14.8, 2.8), A(4.4, 13.7, 0))}
    for sx in (-1, 1):
        out = np.array([sx, 0.0, 0.0])
        _, el, kn, ft, hf = fore[sx]
        fw = _n(np.cross(np.cross(kn - el, (0, -1.0, 0.3)), kn - el))
        m = (el + kn) / 2
        add(_limb([A(sx * 3.4, -7.4, 13.4), el, kn], [1.5, 1.1, 0.95], 3), 0.5)
        mus([el + fw * 0.8 + (0, 0, 0.8), m + fw * 0.75 + out * 0.2, kn + fw * 0.45], [0.9, 1.05, 0.42], 0.75, out)
        mus([el + out * 0.6, m + out * 0.75 - fw * 0.1, kn + out * 0.55], [0.8, 0.85, 0.38], 0.75, out)
        mus([el - fw * 0.7 + (0, 0, 0.5), m - fw * 0.75, kn - fw * 0.6], [1.0, 1.05, 0.42], 0.75, out)
        mus([el - out * 0.5, m - out * 0.7, kn - out * 0.5], [0.8, 0.8, 0.38], 0.75, out)
        add(Ellipsoid(kn, (1.15, 1.1, 1.3), _basis(ft - kn, fw)), 0.3)
        lower = [(kn, ft, hf, fw)]
        hp, st, hk, ft2, hf2 = hind[sx]
        # thigh
        m = (hp + st) / 2
        add(_limb([hp, m, st], [2.2, 2.0, 1.3], 4), 0.6)
        mus([A(sx * 1.9, 6.4, 20.4), A(sx * 3.4, 9.6, 19.4), hp + out * 1.2 + (0, 1.2, -1.0)], [0.9, 1.9, 1.2], 0.55, (sx, 0, 0.7))
        mus([A(sx * 3.5, 7.4, 19.4), m + out * 1.4 + (0, -1.6, 0.6), st + (0, -0.7, 0.5)], [0.7, 1.4, 0.8], 0.65, out)
        mus([A(sx * 2.4, 12.2, 19.2), hp + out * 1.6 + (0, 1.0, -3.0), st + out * 0.8 + (0, 0.8, -0.4)], [1.0, 1.9, 0.8], 0.6, out)
        mus([A(sx * 2.0, 13.6, 18.6), hp + out * 1.0 + (0, 3.2, -4.0), (st + hk) / 2 + (0, 0.9, 0.6)], [0.9, 1.45, 0.7], 0.7, out)
        mus([A(sx * 1.2, 13.4, 18.0), hp - out * 1.0 + (0, 2.4, -4.0), st - out * 0.7 + (0, 0.8, -0.3)], [0.9, 1.5, 0.8], 0.7, -out)
        add(Sphere(st + (0, -0.3, 0), 1.05), 0.3)
        # gaskin
        bk = _n(np.cross(np.cross(hk - st, (0, 1.0, -0.2)), hk - st))
        if bk[2] > 0:
            bk = bk if bk[1] > 0 else -bk
        m = (st + hk) / 2
        point = hk + (0, 0.9, 0.7)
        add(_limb([st, m, hk], [1.2, 0.95, 0.85], 3), 0.3)
        mus([st + (0, 0.9, 0.3), st + (hk - st) * 0.35 + bk * 1.0, point], [0.9, 1.35, 0.42], 0.75, out)
        mus([st + out * 0.7, st + (hk - st) * 0.4 + out * 0.8, hk + out * 0.6], [0.7, 0.9, 0.36], 0.7, out)
        mus([st + (0, -0.4, -0.5), st + (hk - st) * 0.4 - bk * 0.8, hk - bk * 0.5], [0.8, 0.95, 0.38], 0.75, out)
        add(_limb([point, hk], [0.75, 1.05], 2), 0.3)
        lower.append((hk, ft2, hf2, _n(np.array([0, -1.0, 0.0]))))
        for i, (a, b, c, fd) in enumerate(lower):
            ax = _n(b - a)
            fd = _n(fd - ax * (fd @ ax))
            add(_limb([a, (a + b) / 2, b], [0.92, 0.78, 0.88], 3), 0.2)
            add(_limb([a - fd * 0.8, (a + b) / 2 - fd * 0.95, b - fd * 0.75], [0.48, 0.46, 0.55], 3), 0.08)  # tendons
            add(_limb([a + out * 0.55, (a + b) / 2 + out * 0.6, b + out * 0.5], [0.34, 0.34, 0.36], 3), 0.08)
            add(Ellipsoid(b, (1.05, 1.1, 1.0)), 0.25)
            raised = i == 0 and sx == 1
            if raised:
                up = _n(b - c)
                sole = c - up * 0.5
                fh = _n(np.array([0, -1.0, -0.9]))
            else:
                up, sole = _n((b - c) * (1, 0.75, 1)), c - (0, 0, 0.35)
                fh = np.array([0, -1.0, 0])
            top = sole + up * 1.6
            add(_limb([b, top], [0.85, 1.05], 3), 0.25)
            hooves.append(_hoof(sole, up, fh))
            # fins on the back of the shank
            roots, tips = [], []
            for j in range(4):
                q = 0.05 + 0.27 * j
                p = a + (b - a) * q - fd * 0.7
                e = _n(-fd * 0.9 + out * 0.6 - ax * (0.75 - 0.42 * j))
                roots.append(p)
                tips.append(p + e * (2.4, 3.1, 2.9, 2.0)[j])
            fins.append((roots, tips))
    # ---- rider: core, then strands running down into the horse
    body = [A(0, -0.8, 19.0), A(0, -1.0, 23.6), A(0, -2.6, 28.6), A(0.2, -3.8, 32.0)]
    add(Muscle(body, [3.6, 2.7, 3.7, 2.3], 0.68, (0, 1, 0), amp=0), 1.0)
    sh = {-1: A(-5.5, -3.6, 31.0), 1: A(5.5, -3.8, 31.4)}
    elb = {-1: A(-12.6, -1.4, 21.0), 1: A(14.6, -2.6, 23.6)}
    wr = {-1: A(-14.6, -10.0, 5.4), 1: A(12.2, -12.6, 14.4)}
    for sx in (-1, 1):
        X = lambda x, y, z: A(sx * x, y, z)  # noqa: E731,B023
        out = np.array([sx, 0.0, 0.0])
        for j, (y0, y1, x1, z1) in enumerate(((-2.4, -6.8, 2.5, 19.2), (-1.8, -4.6, 3.3, 17.8), (-0.8, -1.8, 3.7, 17.0), (0.2, 1.4, 3.6, 17.2), (0.9, 4.2, 2.8, 18.8))):
            mus([X(2.0 + 0.3 * (j in (1, 2, 3)), y0, 25.4), X(2.7, (y0 + y1) / 2, 21.6), X(x1, y1, z1)], [0.55, 0.95, 0.45], 0.7, (sx, 0, 0.3), k=0.14)
        for j in range(4):  # belly blocks
            add(Ellipsoid(X(0.85, -3.0 - 0.27 * j + (0.5 if j == 0 else 0), 21.8 + 1.65 * j), (0.86, 0.6, 0.84), rot_matrix(14, 0, 0)), 0.12)
        for j in range(5):  # ribs of the rider
            z = 25.0 + 1.15 * j
            wd = float(np.interp(z, [23.6, 28.6, 32], [2.7, 3.7, 2.3])) + 0.1
            yc = float(np.interp(z, [23.6, 28.6, 32], [-1.0, -2.6, -3.8]))
            add(Tube([X(wd * math.cos(q), yc - 0.68 * wd * math.sin(q), z - 0.55 * math.sin(q)) for q in np.radians(np.linspace(-70, 62, 9))], [0.42] * 9), 0.15)
        mus([X(0.4, -5.1, 28.2), X(2.6, -5.8, 29.0), X(5.0, -4.6, 30.4)], [1.1, 1.65, 0.7], 0.55, (sx * 0.3, -1, 0))  # breast
        mus([X(0.4, -5.4, 30.4), X(2.6, -5.8, 30.9), X(5.0, -4.6, 31.4)], [0.8, 1.05, 0.6], 0.6, (sx * 0.3, -1, 0.3))
        add(_limb([X(0.5, -5.6, 31.9), X(3.0, -5.2, 32.5), sh[sx] + (0, 0, 1.2)], [0.42, 0.46, 0.5], 3), 0.15)  # collar bone
        mus([X(0.9, 1.0, 22.6), X(2.7, 0.3, 26.4), X(4.8, -2.4, 29.8)], [0.8, 1.5, 0.7], 0.5, (sx * 0.5, 1, 0))
        mus([X(0.7, -0.9, 27.0), X(2.0, -1.0, 29.4), sh[sx] + (0, 1.2, 0.9)], [0.6, 1.3, 0.7], 0.55, (0, 1, 0.3))
        mus([X(0.8, -4.0, 34.0), X(2.4, -3.3, 32.9), sh[sx] + (0, 0.3, 1.3)], [0.7, 1.05, 0.6], 0.7, (0, 0.5, 1))
        # arms
        S, E, W = sh[sx], elb[sx], wr[sx]
        u, v = _n(E - S), _n(W - E)
        pole = _n(np.cross(np.cross(u, v), u))  # toward the inside of the elbow
        lat = _n(np.cross(u, pole)) * (1 if np.cross(u, pole) @ out > 0 else -1)
        add(_limb([S, E], [1.2, 0.95], 3), 0.4)
        add(Sphere(S, 1.7), 0.5)
        for o in (pole * 1.0, lat * 1.0 + (0, 0, 0.5), -pole * 1.0):  # deltoid
            mus([S + (0, 0, 1.2) + o * 0.5, S + u * 1.6 + o * 1.35, S + u * 5.0 + lat * 0.5 + o * 0.25], [0.8, 1.2, 0.45], 0.65, o)
        mus([S + u * 1.6 + pole * 0.6, S + u * 6.2 + pole * 1.1, E + pole * 0.7], [0.6, 1.3, 0.42], 0.8, pole)
        mus([S + u * 1.6 - pole * 0.6, S + u * 5.4 - pole * 1.0 + lat * 0.3, E - pole * 0.75], [0.7, 1.35, 0.48], 0.8, -pole)
        mus([S + u * 5.0 + lat * 0.6, S + u * 8.0 + lat * 0.8, E + v * 1.4 + lat * 0.7], [0.4, 0.75, 0.5], 0.8, lat)
        add(Sphere(E - pole * 0.35, 1.05), 0.25)
        L = np.linalg.norm(W - E)
        inn = _n(np.cross(v, lat))
        add(_limb([E, E + v * L * 0.5, W], [0.95, 0.85, 0.78], 3), 0.3)
        for o, w, r in ((lat, 1.15, 0.3), (inn, 1.0, 0.36), (-inn, 1.05, 0.32), (-lat, 0.95, 0.38)):
            mus([E + o * 0.55 - v * 0.3, E + v * L * r + o * 0.85, E + v * L * 0.68 + o * 0.62, W + o * 0.4], [0.6, w, 0.46, 0.34], 0.75, o)
        add(Ellipsoid(W, (0.95, 0.95, 0.9)), 0.3)
    for q in np.linspace(0, 1, 9):  # spine of the rider
        c = np.array([np.interp(q, [0, .33, .72, 1], [p[i] for p in body]) for i in range(3)])
        w = np.interp(q, [0, .33, .72, 1], [3.6, 2.7, 3.7, 2.3]) * 0.68
        add(Ellipsoid(c + (0, w + 0.05, 0), (0.5, 0.75, 0.6), rot_matrix(-15, 0, 0)), 0.15)
    # neck of the rider: thin, strained over by the weight of the head
    hc, HM = A(3.3, -7.2, 36.6), rot_matrix(10, 26, 16)
    s = 3.75
    nk = [A(0.2, -3.8, 31.6), A(0.8, -4.3, 34.0), hc + HM @ np.array([0, 0.35, -0.4]) * s]
    add(_limb(nk, [1.6, 1.25, 1.3], 4), 0.6)
    for sx in (-1, 1):
        mus([A(sx * 0.6, -5.6, 31.9), nk[1] + (sx * 1.15, -0.9, 0.1), hc + HM @ np.array([sx * 0.72, 0.3, -0.25]) * s], [0.45, 0.62, 0.5], 0.85, (sx, -0.6, 0), k=0.1)
        mus([A(sx * 1.4, -2.6, 32.6), nk[1] + (sx * 0.9, 0.9, 0.2), hc + HM @ np.array([sx * 0.4, 0.85, -0.2]) * s], [0.6, 0.75, 0.6], 0.8, (sx, 0.8, 0), k=0.1)
    f.apply_ops(ops)
    fr = config.fdm_pick(0.36, 0.56)
    for h in hooves:
        f.add(h, k=0.1)
    # ---- heads
    hs, HC, HHM = 2.75, A(0.5, -13.4, 23.4), rot_matrix(16, 4, 14)
    hp, _hj = _horse_head(f, HC, HHM, hs, rng)
    rp = _rider_head(f, hc, HM, s, rng)
    for roots, tips in fins:
        for p in _spines_fin(roots, tips, fr):
            f.add(p, k=0.08)
    # ---- hands
    _hand(f, wr[-1], np.array([0.12, -0.75, -0.72]), np.array([-0.2, -0.7, 0.75]), 5.4, -1, 0.3, (0.32, 0.28, 0.28, 0.32))
    _hand(f, wr[1], np.array([-0.05, -0.62, -0.72]), np.array([0.25, -0.75, 0.6]), 5.6, 1, 0.36, (0.28, 0.24, 0.26, 0.32))
    # ---- veins
    for sx in (-1, 1):
        X = lambda x, y, z: A(sx * x, y, z)  # noqa: E731,B023
        S, E, W = sh[sx], elb[sx], wr[sx]
        o = np.array([sx * 0.8, -0.6, 0.3])
        V = [[X(3.9, -7.6, 15), X(4.6, -4.4, 14.6), X(4.8, -2.0, 13), X(4.0, 1.6, 12.0), X(3.6, 5, 13.2)],
             [X(4.6, -3.4, 15.4), X(4.4, -1.6, 17.6), X(3.6, 0.8, 18.8)],
             [X(4.2, 7.8, 18), X(5.0, 9.4, 15.6), X(5.0, 8.6, 12.8), X(4.8, 8.4, 10.2)],
             [X(5.0, 9.4, 15.6), X(4.6, 11.8, 14.8), X(3.6, 13.6, 14.0)],
             [X(2.4, -12, 21), X(3.0, -9.8, 18.2), X(3.2, -8.8, 15.4)],
             [S + o * 1.8, (S * 2 + E) / 3 + o * 1.6, (S + 2 * E) / 3 + o * 1.4, E + o * 1.2, (3 * E + W) / 4 + o * 1.4, (E + W) / 2 + o * 1.0, (E + 3 * W) / 4 + o],
             [(3 * E + W) / 4 + o * 1.4, (E + W) / 2 + np.array([sx, 0.6, 0]), (E + 3 * W) / 4 + np.array([sx, 0.3, 0])],
             [X(3.0, -6.4, 31), X(2.4, -6.6, 28.8), X(1.8, -5.4, 26.4), X(2.0, -4.2, 23.6)]]
        for p in V:
            _vein(f, p, 0.3, 0.3, rng)
    # ---- kelp: mane, a strand over the rider, and the tail
    rk = 0.3
    kelp = []
    for i, q in enumerate(np.linspace(0.04, 0.96, 10)):
        c = A(0, -12.0 + 8.2 * q, 25.2 - 3.6 * q)
        for sx in (-1, 1):
            c2 = f.surface_point(c - np.array([0, 0, 3.0]), (sx * 0.12, 0, 1.0), t_max=6)
            if c2 is None or c2[2] > c[2] + 1.6:
                continue
            kelp.append((_drape(f, c2, (sx * 1.0, 0.25 + rng.uniform(-0.3, 0.3), 0.0), int(rng.integers(6, 11)), rk, g=0.42), rng.uniform(0.9, 1.2)))
    for p, d, n in ((A(-2.6, -2.8, 33.6), (-0.6, -0.7, 0.1), 12), (A(-3.6, -2.4, 33.2), (-0.5, 0.9, 0.1), 15), (A(-1.8, -2.4, 33.8), (-0.1, 1, 0.1), 14), (A(3.4, -2.2, 33.2), (0.3, 1, 0.1), 12)):
        q = _project(f, p, 0.2)
        if q is not None:
            kelp.append((_drape(f, q, d, n, rk, g=0.36), 1.1))
    for p, d, n in ((A(0.8, 6.4, 21.4), (1, 0.2, 0.1), 11), (A(-0.8, 8.4, 21.4), (-1, 0.1, 0.1), 13)):
        kelp.append((_drape(f, p, d, n, rk, g=0.36), 1.15))
    for P_, w in kelp:
        f.add(_strap(P_, w, rng), k=0.08)
        if rng.random() < 0.6:
            f.add(Ellipsoid(P_[len(P_) // 2] + _grad(f, P_[len(P_) // 2]) * 0.25, (0.5, 0.5, 0.6)), k=0.12)
    dock = A(0, 13.6, 18.8)
    f.add(_limb([A(0, 12.6, 18.8), dock + (0, 0.9, 0.0)], [1.4, 1.0], 3), k=0.5)
    for j in range(8):
        a = (j - 3.5) / 3.5
        tz = land.at(4.2 * a, 18.6)
        pts = [dock + (0.35 * a, 0.4, 0.2), dock + (1.2 * a, 2.4 + 0.3 * math.cos(3 * j), -1.6), dock + (2.4 * a + 0.5 * math.sin(2 * j), 3.8 + 0.6 * math.cos(2 * j), -6.6),
               np.array([4.4 * a, 18.4 + 0.5 * math.sin(j), H + max(tz, 2.0) - 0.4])]
        f.add(Muscle(pts, [0.6, 0.85, 0.95, 0.75], config.fdm_pick(0.55, 0.75), (0.5 * a, 1, 0), amp=0.12, pitch=0.8), k=0.12)
    if config.FDM:
        f.d -= 0.05
    _tidy(f)
    HEAD_TOP = float(rp(0, 0.15, 1.22)[2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    m = base + _scene(H, R_top, land, seed) + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the rider's head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nuckelavee.py",
#  "items": [
#   {"id": "detail:nuckelavee", "name": "Nuckelavee", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 41.0, "preview": "dnd-minis/previews/detail/nuckelavee.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["coast", "water"],
#     "features": ["breaking wave", "fins", "fused rider", "kelp kiln", "kelp mane", "long arms", "one eye", "skinless"],
#     "origin": ["scottish"],
#     "pose": ["stalking out of the surf, reaching down"],
#     "race": ["nuckelavee"],
#     "region": ["orkney"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
