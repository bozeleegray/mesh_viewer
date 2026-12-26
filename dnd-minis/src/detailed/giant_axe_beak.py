"""Giant Axe Beak, Huge, on the 50 mm Large base like the other Huge figures: the axe beak grown to the height of a
house, one foot up on the tree trunk it has just chopped through, head high and turned over the next target.

Kept distinct from the Axe Beak (a lean bird pitched forward, striking down at an egg thief): this one stands tall and heavy on two
thick legs, neck in an S, wings half raised, with a beak that is a whole broad axe head.

Beak: the outline of an axe head as a 2-D polygon (`_Axe`), thickest along the top and at the root and thinning to a
cutting edge down the front, with a bevel line behind the edge and old nicks in it. The lower mandible hangs open.
Plumage: overlapping shingles (`roc.Feather`, `roc._plumage`) down the neck and body, longer hackles at the throat,
breeches on the thighs, a crest, a fan tail and short wings of one row of quills under two of coverts.
Legs: bare shanks with scutes down the front, and the Roc's four-toed gripping feet (`roc._foot`).

Base: packed earth, a felled trunk with bark and growth rings, a wedge chopped out of it under the beak, chips, a
sapling stump cut through at a slant, and a round shield split in two.

No SRD stat block, so the base carries the name only. The size (Huge) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.loft import Loft, cord, muscle
from detailed.roc import Feather, _foot, _plumage
from detailed.undead import spline

META = {"name": "Giant Axe Beak", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 116, 80)}
TAGS = {"category": "monster", "race": "axe beak", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["beak", "talons"], "gear": [], "armor": "none",
        "features": ["axe beak", "flightless bird", "vestigial wings", "feather crest", "talons", "chopped tree trunk",
                     "split shield"],
        "pose": "standing tall, one foot on a chopped trunk, beak open"}
HEAD_TOP = None
LOG = np.array([[-20.0, -8.4, 2.7], [16.0, -13.4, 2.5]])      # axis of the trunk
CUT = 0.66                                                    # where along it the beak went through


def _outline(pts, n=8, sharp=()):
    """Closed smooth outline through pts; the corners listed in `sharp` stay corners."""
    p = np.asarray(pts, float)
    m, out = len(p), []
    for i in range(m):
        a, b, c, d = p[i - 1], p[i], p[(i + 1) % m], p[(i + 2) % m]
        ta = (c - b) if i in sharp else (c - a) / 2
        tb = (c - b) if (i + 1) % m in sharp else (d - b) / 2
        for t in np.arange(n) / n:
            out.append((2 * t ** 3 - 3 * t ** 2 + 1) * b + (t ** 3 - 2 * t ** 2 + t) * ta + (3 * t ** 2 - 2 * t ** 3) * c + (t ** 3 - t ** 2) * tb)
    return np.array(out)


class _Axe(Prim):
    """A plate in the head's (y, z) plane. poly: its outline; edge: (first, last) outline points of the cutting edge;
    root: half thickness at the root; the plate thins toward the edge."""

    def __init__(self, K, poly, edge, root, thin, slope):
        self.K, self.p, self.root, self.thin, self.slope = K, poly, root, thin, slope
        self.e = poly[edge[0]:edge[1] + 1]

    def bbox(self):
        q = np.array([self.K.p((x, y, z)) for x in (-self.root, self.root) for y, z in self.p])
        return q.min(0) - 0.3, q.max(0) + 0.3

    @staticmethod
    def _dist(y, z, p, closed):
        d, inside = np.full(y.shape, 1e9), np.zeros(y.shape, bool)
        q = np.roll(p, -1, 0) if closed else p[1:]
        for a, b in zip(p, q):
            e = b - a
            t = np.clip(((y - a[0]) * e[0] + (z - a[1]) * e[1]) / (e @ e + 1e-12), 0, 1)
            d = np.minimum(d, (y - a[0] - e[0] * t) ** 2 + (z - a[1] - e[1] * t) ** 2)
            if closed:
                c = (a[1] > z) != (b[1] > z)
                inside ^= c & (y < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1] + 1e-12) + a[0])
        return np.sqrt(d), inside

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        K = self.K
        w = [(A - K.c[i]) / K.s for i, A in enumerate((X, Y, Z))]
        x, y, z = (sum(K.R[i, j] * w[i] for i in range(3)) for j in range(3))
        d, ins = self._dist(y, z, self.p, True)
        d = np.where(ins, -d, d)
        c, _ = self._dist(y, z, self.e, False)
        bevel = 0.13 * np.exp(-((c - 2.1) / 0.16) ** 2)       # the line where the edge was honed
        th = np.minimum(self.root, self.thin + self.slope * c) - bevel
        return smax(d, np.abs(x) - th, 0.35) * K.s * 0.95


def _trunk(H, seed):
    """Felled trunk with ridged bark, rings on its ends and a wedge chopped out of it."""
    a, b = (q + [0, 0, H] for q in LOG)
    ax = _n(b - a)
    L = float(np.linalg.norm(b - a))
    sd = _n(np.cross((0, 0, 1.0), ax))
    up = np.cross(ax, sd)
    n1, n2 = Noise3(1.0, seed, n=64), Noise3(3.0, seed + 1)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = [X - a[0], Y - a[1], Z - a[2]]
        t, s, u = (sum(e[i] * d[i] for i in range(3)) for e in (ax, sd, up))
        r = np.hypot(s, u)
        bark = np.abs(n1(t / 4.2, s / 0.8, u / 0.8))
        body = r - 3.15 + 0.012 * t + 0.3 * n2(X, Y, Z) + config.fdm_pick(0.42, 0.26) * np.clip(1 - bark / config.fdm_pick(0.3, 0.42), 0, 1)
        ring = config.fdm_pick(0.13, 0.07) * np.cos(2 * math.pi * r / 0.8) + 0.12 * n1(s, u, t * 0.1)
        ends = np.maximum(-t, t - L) + ring
        c = t - CUT * L
        q = np.maximum((u + 1.9) * 0.66 - np.abs(c) * 0.70, -9)        # V-shaped cut, open at the top
        chop = -(q + config.fdm_pick(0.2, 0.08) * n1(X * 1.6, Y * 1.6, Z * 1.6))
        return smax(smax(body, ends, 0.2), -chop, config.fdm_pick(0.1, 0.4)) * 0.8
    m = 3.9
    return Func(fn, np.minimum(a, b) - m, np.maximum(a, b) + m), a, ax, sd, up, L


def _wing(f, sx, sh):
    """Short wing, half raised: the arm, a row of quills and two rows of coverts on each face."""
    fp = config.fdm_pick
    s = _n([sx * 0.9, 0.12, 0.42])
    c = np.array([sx * 0.12, 0.8, -0.6])
    c = _n(c - s * float(c @ s))
    n = np.cross(s, c) * sx
    W = lambda a, b, o=0.0: sh + s * a + c * b + n * o  # noqa: E731
    D = lambda deg: s * math.cos(math.radians(deg)) + c * math.sin(math.radians(deg))  # noqa: E731
    f.add(Cone(W(-1.5, 0.6), W(3.4, 1.2), 1.9, 1.25), k=1.0)
    f.add(Cone(W(3.4, 1.2), W(8.2, 0.0), 1.25, 0.75), k=0.5)
    f.add(Ellipsoid(W(3.6, 1.7), (4.4, 1.9, 0.7), np.stack([s, c, n], 1)), k=0.6)
    bar = fp(0.06, 0.0)
    for i in range(10):
        u = i / 9
        f.add(Feather(W(8.2 - 7.4 * u, 0.4, -0.1 + 0.2 * (i % 2)), D(8 + 84 * u ** 0.85), n, 8.8 - 1.6 * u, 0.95 + 0.1 * u, fp(0.36, 0.52),
                      bend=-0.07, point=0.35, barbs=bar), k=0.06)
    for face in (1, -1):
        for L, o, m, b0 in ((4.0, 0.5, 9, 0.4), (2.5, 0.85, 9, -0.3)):
            for i in range(m):
                u = i / (m - 1)
                f.add(Feather(W(8.0 - 7.6 * u, b0 + 0.5 * math.sin(math.pi * u), face * o), D(24 + 68 * u), n * face, L, 0.85, fp(0.34, 0.48),
                              bend=-0.03, point=0.2, barbs=bar), k=0.08)


def build(seed=8415):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fp = config.fdm_pick
    h = config.vox(0.16)
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    # ---- the bird, trunk of the body and neck first so the plumage probes meet nothing else
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 57.0), h)
    up = (0, -0.3, 1.0)
    body = Loft([(*P(0, 13.0, 25.4), 1.7, 1.5, 1.5), (*P(0, 9.6, 25.0), 3.9, 3.2, 3.6), (*P(0, 5.0, 24.8), 5.6, 4.8, 5.2),
                 (*P(0, 0.4, 25.8), 5.9, 5.2, 5.6), (*P(0, -3.6, 28.0), 4.6, 4.2, 4.6), (*P(0, -6.0, 31.0), 3.3, 3.2, 3.4)], up, n=30)
    f.add(body)
    nk = [P(0, -2.6, 28.4), P(0, -6.4, 32.4), P(0.1, -7.0, 37.0), P(0.5, -5.6, 41.4), P(1.2, -6.2, 45.4)]
    f.add(Loft([(*q, r, r, r) for q, r in zip(nk, (4.0, 3.35, 2.7, 2.35, 2.3))], None, n=26, cap=1.0), k=1.6)
    K = Local(P(1.6, -7.8, 47.2), rot_matrix(0, 0, 20) @ rot_matrix(16, 0, 0), 1.12)
    f.add(K.ell((0, 0.1, 0.2), (2.35, 3.0, 2.35)), k=0.9)
    axis = spline([P(1.0, -5.9, 44.6), nk[3], nk[2], nk[1], P(0, -2.2, 28.6), P(0, 1.6, 25.8), P(0, 6.0, 24.9), P(0, 12.4, 25.2)], 5)
    rows = [(0.02 + 0.045 * i, 11 + i, 2.7, 0.8, 0.75, 0.16) for i in range(11)]
    rows += [(0.515 + 0.05 * i, 23 - 2 * max(0, i - 5), 3.6, 1.15, 0.35, 0.17) for i in range(10)]
    _plumage(f, axis, rows, seed + 3, t_max=12.0)
    # mantle: the rows above fan out over the bend of the neck and leave the nape and the back bare
    spots = [(P(0, -6.2 + 0.5 * abs(z - 37) / 5, z), (0.75 * math.sin(a), 0.9 * math.cos(a), 0.25), (0, 0.25, -1.0)) for i, z in enumerate(np.arange(43.0, 31.0, -1.5))
             for a in np.radians(np.arange(-70, 71, 28) + 14 * (i % 2))]
    spots += [(P(0.5 * x, y, 24.0), (0.5 * x / 6, 0, 1.0), (0, 1.0, -0.2)) for i, y in enumerate(np.arange(-2.4, 12.0, 1.55)) for x in np.arange(-7.0, 7.1, 2.0) + (i % 2)]
    vanes = []
    for o, d, fl in spots:
        q = f.surface_point(o, d, t_max=16.0)
        if q is not None:
            nr = _n([float(f.sample([q + 0.3 * e])[0] - f.sample([q - 0.3 * e])[0]) for e in np.eye(3)])
            d = _n(np.asarray(fl, float) - nr * float(np.dot(fl, nr)))
            vanes.append(Feather(q - nr * 0.05 - d * 0.7, d + nr * 0.17, nr, 3.5 * rng.uniform(0.9, 1.1), 1.1, fp(0.34, 0.45), bend=-0.02, point=0.4))
    for v in vanes:
        f.add(v, k=0.1)
    # legs: hip, knee, heel, ankle; the right foot is up on the trunk
    legs = {1: [P(3.4, 3.4, 22.6), P(5.0, -1.0, 17.8), P(5.2, 6.2, 11.4), P(5.4, 2.6, 2.7)],
            -1: [P(-3.4, 2.4, 23.0), P(-5.2, -5.2, 19.6), P(-5.8, -1.6, 13.2), P(-6.6, -9.8, 7.9)]}
    for sx, (hp, kn, hk, an) in legs.items():
        f.add(muscle(hp + [0, 1.0, 1.2], kn, 3.0, 3.7, 0.72), k=1.1)
        f.add(Cone(kn, hk, 2.5, 1.35), k=0.8)
        f.add(muscle(kn, kn + (hk - kn) * 0.75, 2.2, 2.5, 0.6), k=0.6)
        _plumage(f, [hp + [sx * 0.4, 0, 0], (hp + kn) / 2 + [sx * 0.4, 0, 0], kn], [(0.35, 10, 3.0, 1.0, 0.4, 0.13), (0.62, 10, 3.0, 0.95, 0.4, 0.13)], seed + 9 + sx, t_max=4.2)
        _plumage(f, [kn, (kn + hk) / 2, hk], [(0.12, 11, 3.0, 0.95, 0.5, 0.12), (0.4, 10, 2.9, 0.85, 0.6, 0.12), (0.66, 9, 2.9, 0.75, 0.8, 0.14)], seed + 19 + sx, t_max=3.4)
        fwd = _n((kn - hp) * 0.5 + (kn - hk) * 0.9 + [0, -1.0, 0])       # the front of the knee, where the rows above miss
        sd = _n(np.cross(fwd, hk - kn))
        dn = _n(np.cross(sd, fwd))
        dn = dn if dn @ (hk - kn) > 0 else -dn
        for j in range(4):
            for i in range(5):
                a, b = (i - 2 + 0.5 * (j % 2)) * 0.4, 0.75 - 0.5 * j
                nr = _n(fwd * math.cos(b) * math.cos(a) + sd * math.sin(a) - dn * math.sin(b) * math.cos(a))
                q = f.surface_point(kn, nr, t_max=4.6)
                if q is not None:
                    d = _n(dn - nr * float(dn @ nr))
                    f.add(Feather(q - nr * 0.05 - d * 0.7, d + nr * 0.13, nr, 2.9 * rng.uniform(0.9, 1.1), 0.95, fp(0.34, 0.45), bend=-0.03, point=0.45), k=0.1)
    for sx in (-1, 1):
        _wing(f, sx, P(sx * 4.6, -0.6, 29.0))
    tail = P(0, 12.0, 25.6)
    for row, (n, L, w, el) in enumerate(((9, 8.6, 1.2, 0.42), (8, 6.0, 1.1, 0.62))):
        for i in range(n):
            a = math.radians((i - (n - 1) / 2) * 11.5)
            f.add(Feather(tail + [0.3 * (i - (n - 1) / 2), -1.4, 0.18 * (i % 2) + 0.55 * row], _n([math.sin(a), math.cos(a), el]), (0, -0.45, 1), L, w, fp(0.38, 0.54),
                          bend=-0.05, point=0.3, barbs=fp(0.06, 0)), k=0.08)
    for row, (n, z, L) in enumerate(((7, -2.2, 4.6), (6, -1.1, 5.2), (5, -0.1, 5.6))):       # coverts under the tail, closing the end of the rump
        for i in range(n):
            a = math.radians((i - (n - 1) / 2) * 17)
            f.add(Feather(tail + [2.6 * math.sin(a), -2.2, z + 0.5 * math.cos(a)], _n([0.8 * math.sin(a), 1.0, 0.05 + 0.1 * row]), (0.6 * math.sin(a), 0.1, -1.0), L, 1.15, fp(0.36, 0.5),
                          bend=-0.04, point=0.35), k=0.12)
    # ---- the head: brow, eye, nostril and the axe
    lo_ = _outline([(1.0, -0.9), (-2.4, -2.0), (-5.4, -4.2), (-7.4, -6.2), (-6.4, -6.9), (-3.4, -5.6), (-0.6, -3.6), (1.4, -2.2)], sharp=(3,))
    f.add(_Axe(K, lo_, (16, 25), 1.2, fp(0.34, 0.5), 0.35), k=0.35)
    for a, b, r in (((0, -0.6, -1.3), (0, -3.2, -2.3), 0.6), ((0, -3.2, -2.3), (0, -5.2, -3.4), 0.45)):
        f.add(K.cone(a, b, r, r * 0.85), k=0.1)     # tongue
    pts = [(0.8, 2.3), (-2.6, 3.0), (-5.6, 3.0), (-8.6, 4.4), (-10.4, 1.4), (-11.0, -2.0), (-10.0, -6.6), (-8.4, -3.4), (-5.6, -1.2), (-2.6, -0.7), (0.8, -0.6)]
    ax_ = _outline(pts, sharp=(3, 6))
    f.add(_Axe(K, ax_, (24, 48), 1.55, fp(0.3, 0.5), 0.3), k=0.35)
    for t, r in ((0.3, 0.42), (0.52, 0.55), (0.8, 0.36)):       # nicks in the edge
        y, z = ax_[24 + int(24 * t)]
        f.sub(K.cone((-1, y - 0.1, z), (1, y - 0.1, z), r), k=0.05)
    f.add(K.ell((0, -1.6, 1.7), (1.35, 2.2, 1.25)), k=0.5)      # the horny shield where the beak meets the skull
    for sx in (-1, 1):
        f.sub(K.ell((sx * 2.1, -0.9, 0.7), (0.7, 1.0, 0.85)), k=0.15)
        f.add(K.sphere((sx * 1.72, -0.95, 0.65), 0.82), k=0.02)
        f.sub(K.sphere((sx * 2.55, -1.2, 0.65), 0.26), k=0.03)
        f.add(cord([K.p(q) for q in ((sx * 1.0, -3.2, 1.25), (sx * 1.9, -1.7, 1.75), (sx * 2.2, 0.4, 1.95), (sx * 1.9, 1.8, 2.3))], [0.4, 0.55, 0.55, 0.4]), k=0.15)
        f.sub(K.ell((sx * 1.35, -3.5, 1.3), (0.5, 0.7, 0.28), rot_matrix(20, 0, 0)), k=0.05)
        for i in range(4):      # whiskers of feathers behind the gape
            f.add(Feather(K.p((sx * 1.7, 0.2 + 0.3 * i, -0.2 - 0.6 * i)), K.R @ _n([sx * 0.3, 0.9, -0.55]), K.R @ _n([sx * 1.0, 0, 0.1]), 3.2, 0.7, fp(0.34, 0.5), point=0.8), k=0.12)
    for z, n in ((1.4, 4), (0.4, 5), (-0.7, 6), (-1.8, 6)):      # the back of the skull, running into the hackles
        for i in range(n):
            a = math.radians((i - (n - 1) / 2) * 34)
            nr = _n([math.sin(a), 0.9 * math.cos(a), 0.25 + 0.2 * z])
            q = f.surface_point(K.p((0, 0.3, z * 0.8)), K.R @ nr, t_max=4.5)
            if q is not None:
                nr = K.R @ nr
                d = _n(np.array([0, 0, -1.0]) + nr * nr[2])
                f.add(Feather(q - nr * 0.05 - d * 0.6, d + nr * 0.2, nr, 3.0, 0.95, fp(0.34, 0.45), point=0.6), k=0.1)
    for i, (x, z, L, el) in enumerate(((0, 2.2, 7.6, 48), (-0.8, 2.1, 6.8, 38), (0.8, 2.1, 6.8, 38), (-1.4, 1.6, 5.8, 24), (1.4, 1.6, 5.8, 24),
                                       (0, 1.9, 6.4, 22), (-1.9, 0.8, 4.8, 8), (1.9, 0.8, 4.8, 8))):
        d = K.R @ _n([x * 0.32, math.cos(math.radians(el)), math.sin(math.radians(el))])
        f.add(Feather(K.p((x, 0.4 + 0.8 * (i == 5), z - 0.5)), d, K.R @ _n([x * 0.6, -0.6, 1]), L, 0.9, fp(0.38, 0.52), bend=-0.12, point=0.6), k=0.15)
    HEAD_TOP = float(K.p((0, 0.2, 2.55))[2] - H)
    # ---- the trunk, chips, a cut sapling and a split shield
    log, a0, lax, lsd, lup, L = _trunk(H, seed)
    f.add(log, k=0.12)
    cut = a0 + lax * CUT * L
    for i in range(6):      # splinters standing in the cut
        s_ = rng.choice((-1, 1))
        o = cut + lax * s_ * rng.uniform(0.9, 2.4) + lsd * rng.uniform(-2.0, 2.0)
        o = o + lup * (0.5 * abs((o - cut) @ lax) - 1.7)
        f.add(Cone(o - lup * 0.6, o + _n(lup + lax * s_ * -0.35 + lsd * rng.uniform(-0.4, 0.4)) * rng.uniform(1.0, 2.0), fp(0.45, 0.6), fp(0.24, 0.55)), k=0.08)
    for x, y, yaw in ((8.6, -19.0, 20), (3.0, -18.6, 70), (12.0, -6.4, -30), (6.4, -5.6, 10), (16.6, -4.4, 60), (-1.0, -17.4, -45)):       # chips
        f.add(Box(P(x, y, 0.6), (1.6, 0.85, 0.5), 0.12, rot_matrix(rng.uniform(-12, 12), rng.uniform(-10, 10), yaw)), k=0.15)
    f.add(Cone(P(-15.0, -1.0, 6.4), P(-15.6, -2.4, 0.4), 0.9, 1.25), k=0.1)      # sapling, sliced at a slant
    f.sub(Box(P(-14.6, -0.8, 7.4), (3, 3, 1.5), 0.0, rot_matrix(28, 24, 0)), k=0.04)
    for t in range(4):
        a = 1.4 * t + 0.4
        f.add(Cone(P(-15.6, -2.4, 0.9), P(-15.6 + 2.6 * math.cos(a), -2.4 + 2.6 * math.sin(a), 0.2), 0.75, 0.45), k=0.3)
    f.add(Cone(P(-15.2, -1.6, 4.0), P(-17.8, -0.6, 6.4), 0.55, fp(0.36, 0.5)), k=0.15)
    for s_, c, R in ((-1, P(12.6, 13.0, 1.4), rot_matrix(9, -10, 24)), (1, P(16.6, 10.0, 1.2), rot_matrix(-6, 12, 40))):      # split shield
        Q = Local(c, R)
        half = lambda X, Y, Z, Q=Q, s_=s_: _shield(X, Y, Z, Q, s_)  # noqa: E731
        f.add(Func(half, c - 5.2, c + 5.2), k=0.06)
    for x, y, r in ((-12.0, 14.6, 1.5), (-9.2, 17.2, 1.0), (1.0, 19.6, 1.2), (20.4, -1.0, 1.0), (-19.6, 6.4, 1.2), (-1.0, 11.6, 0.9)):
        f.add(Ellipsoid(P(x, y, 0.5), (r * 1.2, r, r * 0.75), rot_matrix(0, 8, 31 * x)), k=0.15)
    # ---- shanks and feet, on whatever lies below them
    for sx, (_hp, _kn, hk, an) in legs.items():
        f.add(Sphere(hk, 1.55), k=0.4)
        f.add(Cone(hk, an, 1.45, 1.2), k=0.4)
        fr = _n(np.cross(np.cross(an - hk, (0, -1.0, 0)), an - hk))
        m = fp(9, 6)
        for j in range(m):
            q = hk + (an - hk) * (0.12 + 0.8 * j / (m - 1))
            f.add(Ellipsoid(q + fr * 0.72, (1.0, 0.8, 0.5)), k=0.08)
        f.apply_ops(_foot(f, an, -8 if sx < 0 else 10, 5.0, an[2] - 0.3))
    # ---- keep to the base
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(Z < H + 0.4, rad - (R_top - 0.2), rad - (R_b - 0.1))).astype(np.float32)
    f.d -= fp(0.02, 0.05)
    f.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def _shield(X, Y, Z, Q, side):
    """One half of a round plank shield with an iron rim, split along a ragged line."""
    X, Y, Z = np.broadcast_arrays(X, Y, Z)
    d = [X - Q.c[0], Y - Q.c[1], Z - Q.c[2]]
    x, y, z = (sum(Q.R[i, j] * d[i] for i in range(3)) for j in range(3))
    r = np.hypot(x, y)
    face = np.maximum(r - 4.6, np.abs(z) - config.fdm_pick(0.42, 0.55) + 0.14 * np.clip(1 - np.abs(np.mod(x, 1.5) - 0.75) / 0.14, 0, 1))
    rim = np.maximum(np.abs(r - 4.3) - 0.42, np.abs(z) - 0.68)
    boss = np.sqrt(x ** 2 + y ** 2 + (z * 1.4) ** 2) - 1.35
    d = np.minimum(np.minimum(face, rim), boss)
    return np.maximum(d, -side * (x + 0.35 * np.sin(2.3 * y) + 0.2 * np.sin(5.9 * y)) + 0.25) * 0.8


def measure_height(m):
    """Top of the skull, without the crest, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_axe_beak.py",
#  "items": [
#   {"id": "detail:giant_axe_beak", "name": "Giant Axe Beak", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/giant_axe_beak.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland", "hills", "jungle", "swamp"],
#     "features": ["axe beak", "chopped tree trunk", "feather crest", "flightless bird", "split shield", "talons", "vestigial wings"],
#     "pose": ["standing tall, one foot on a chopped trunk, beak open"],
#     "race": ["axe beak"],
#     "role": ["brute"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
