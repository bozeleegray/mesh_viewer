"""Awakened Tree (#1101), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old, leafless oak that
has torn itself out of the ground to go after the woodcutter whose axe still stands in its trunk.

- It stays a tree, unlike the walking, man-shaped Treant: no legs, no head. Seven roots arch out of the trunk and crawl
  over the ground, and the same seven strands wind up round the core as the twisted, fluted trunk.
- Face: a rotten hollow with a rolled callus rim and splinters for teeth, under two slanting knotholes with a dull
  ember of an eye in each.
- Boughs: two long ones serve as arms, one flung up to strike, one reaching low, both ending in crooked twigs. A
  bare crown forks above, with a bird's nest and its eggs left in it.
- Bark: ridges and fissures that follow the grain of every strand and bough, twisting with it; bracket fungus.
- Ground: broken turf, the stump of a felled neighbour with its growth rings, cut logs and stones.

Statistics: name, size and hit points (HP 59) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.undead import Tube, tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Awakened Tree", "diam": 50.0, "size": "L", "height": 44.0, "color": (122, 100, 76)}
TAGS = {"category": "monster", "race": "awakened tree", "creature_type": "plant", "role": "vengeful old oak",
        "weapons": ["slam", "boughs"], "gear": [], "armor": "none",
        "features": ["twisted trunk", "crawling roots", "hollow mouth with splinter teeth", "knothole eyes",
                     "bare crown", "axe stuck in the trunk", "bird's nest", "bracket fungus", "stump", "cut logs"],
        "pose": "crawling forward on its roots, one bough raised to strike, the other reaching low"}


class Wood:
    """Round limbs of wood and the skeleton they follow, which the bark is laid out on."""

    def __init__(self):
        self.ops, self.P, self.T, self.U, self.r, self.s = [], [], [], [], [], []

    def limb(self, pts, rs, k=0.5, n=6):
        Q = catmull(pts, n)
        r = np.interp(np.linspace(0, len(rs) - 1, len(Q)), np.arange(len(rs)), rs)
        for i, q in enumerate(tube_chunks(Q, list(r), 10, exact=True)):
            self.ops.append(("add", q, k if i == 0 else min(k, 0.3)))
        T = np.gradient(Q, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        u = _n(np.cross(T[0], (0.31, 0.52, 0.8)))
        for t in T:  # carry one side direction along the limb, so the bark does not jump
            u = _n(u - (u @ t) * t)
            self.U.append(u)
        self.P += list(Q)
        self.T += list(T)
        self.r += list(r)
        self.s += list(np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]) + 37.0 * len(self.ops))
        return Q, T, r

    def bark(self, f, seed, hollows):
        """Ridged bark in the band round the surface: grooves run along the grain and wind slowly round it."""
        idx = np.nonzero(np.abs(f.d) < 1.0)
        X = f.lo + f.h * np.stack(idx, 1).astype(float)
        P, T, U, r, s = (np.array(a) for a in (self.P, self.T, self.U, self.r, self.s))
        d, i = cKDTree(P).query(X, k=10, workers=-1)
        i = i[np.arange(len(X)), np.argmin(d - r[i], 1)]
        rel = X - P[i]
        al = (rel * T[i]).sum(1)
        V = np.cross(T[i], U[i])
        a = np.arctan2((rel * V).sum(1), (rel * U[i]).sum(1))
        L = s[i] + al
        c = config.fdm_pick(0.85, 1.25)
        rr = r[i]
        n1, n2 = Noise3(1.0, seed, n=96), Noise3(1.0, seed + 1, n=64)
        tw = a + 0.05 * L + 0.5 * n2(L / 5.0, 0 * L, rr)
        x, y, z = rr * np.cos(tw) / c, rr * np.sin(tw) / c, L / (5.5 * c)
        ridge = np.clip(1 - np.abs(n1(x, y, z)) / 0.30, 0, 1)
        cross = np.clip(1 - np.abs(n1(x * 0.7 + 9, y * 0.7, z * 4.0)) / 0.10, 0, 1)
        amp = np.clip((rr - 0.55) / 1.4, 0, 1) * config.fdm_pick(0.42, 0.34)
        v = amp * (ridge + 0.35 * cross - 0.35)
        w = np.ones(len(X))
        for h, q in hollows:
            w *= np.clip((np.linalg.norm(X - h, axis=1) - q) / 0.8, 0, 1)
        f.d[idx] += (v * w).astype(np.float32)


def twig_hand(W, p, d, up, rng, r, reach):
    """A bough's end: crooked twigs spread like fingers, each with a bent joint."""
    tip = config.fdm_pick(0.42, 0.58)
    side = _n(np.cross(d, up))
    for a, ln in ((-1.0, 0.8), (-0.45, 1.05), (0.05, 1.15), (0.55, 0.95), (1.5, 0.6)):
        o = _n(d * math.cos(a) + side * math.sin(a) + 0.25 * up)
        b = p + o * reach * ln * 0.5
        c = b + _n(o - 0.45 * up + 0.15 * rng.normal(size=3)) * reach * ln * 0.42
        e = c + _n(o - 1.1 * up) * reach * ln * 0.34
        W.limb([p - d * 0.4, b, c, e], [r * 0.75, r * 0.62, r * 0.5, tip], 0.3, 5)
        if ln > 0.9:  # a side twig from the knuckle
            W.limb([b, b + _n(up + 0.4 * o) * 1.7], [r * 0.45, tip], 0.2, 4)


def grow(W, p, d, ln, r, depth, rng, H, R_in):
    """Bare fork of the crown: a crooked limb that splits, kept inside the base and under the height limit."""
    tip = config.fdm_pick(0.42, 0.58)
    lift = np.array([0, 0, 0.18])
    q = [p]
    for _ in range(3):
        d = _n(d + 0.28 * rng.normal(size=3) + lift)
        n = q[-1] + d * ln / 3
        rad = math.hypot(n[0], n[1])
        if rad > R_in:
            d = _n(d - 0.9 * np.array([n[0], n[1], 0]) / rad)
            n = q[-1] + d * ln / 3
        q.append(n)
    r1 = max(tip, r * 0.68)
    W.limb(q, [r, (r + r1) / 2, r1 * 1.03, r1], 0.35, 5)
    if depth == 0:
        return
    side = _n(np.cross(d, rng.normal(size=3)))
    for s in ((-1, 1) if depth < 3 else (-1, 1, 0.1)):
        grow(W, q[-1], _n(d + s * side * rng.uniform(0.6, 0.85)), ln * rng.uniform(0.68, 0.85), r1 * 0.92, depth - 1, rng, H, R_in)
    if depth >= 2:
        s2 = np.cross(side, d)
        W.limb([q[1], q[1] + _n(s2 + 0.6 * d) * 2.0, q[1] + _n(s2 + d) * 3.8], [r1 * 0.7, r1 * 0.5, tip], 0.25, 5)


def cut_wood(p, d, r, L):
    """A cut length of wood from p along d: rough round, growth rings on both ends. Returns ops."""
    u, v, w = frame(d)
    p = np.asarray(p, float)
    nz = Noise3(1.0, 5)
    dp = config.fdm_pick(0.13, 0.2)
    pitch = config.fdm_pick(0.72, 1.1)

    def fn(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        x, y, z = (dx * e[0] + dy * e[1] + dz * e[2] for e in (u, v, w))
        a = np.arctan2(y, x)
        q = np.sqrt(x * x + y * y)
        rr = r * (1 + 0.05 * np.sin(3 * a + 1) + 0.03 * np.sin(5 * a))
        bark = 0.16 * np.clip(1 - np.abs(nz(np.cos(a) * r * 1.2, np.sin(a) * r * 1.2, z / 4)) / 0.3, 0, 1)
        ring = dp * np.clip(np.cos(2 * math.pi * q / (rr / r) / pitch), 0, 1) ** 3 * (q < rr - 0.5)
        crack = 0.3 * np.clip(1 - np.abs(y) / 0.2, 0, 1) * (x > 0.2) * (x < r * 0.8)
        return np.maximum(q - rr + bark, np.maximum(-z, z - L) + ring + crack) * 0.9

    c, e = p + w * L / 2, np.abs(w) * L / 2 + r * 1.15
    return [("add", Func(fn, c - e, c + e), 0.05)]


def axe(p, d, edge):
    """Woodcutter's axe with its bit buried at p; the haft leaves along d, the blade edge lies along edge."""
    fp = config.fdm_pick
    d, edge = _n(d), np.asarray(edge, float)
    edge = _n(edge - (edge @ d) * d)
    t = np.cross(d, edge)
    R = np.column_stack([t, edge, d])  # blade: thin along t, edge along d (the haft), bit towards edge
    head = p - edge * 2.3
    ops = [("add", Box(head, (fp(0.75, 0.85), 1.1, 1.15), 0.15, R), 0.05)]
    ops.append(("add", Cone(head, p + edge * 0.8, fp(0.7, 0.8), fp(0.45, 0.58)), 0.1))
    for s in (-1, 1):
        ops.append(("add", Cone(head + d * s * 0.6, p + edge * 0.6 + d * s * 1.5, fp(0.62, 0.7), fp(0.42, 0.56)), 0.2))
    Q = catmull([head - d * 1.7, head + d * 1.5, head + d * 5.0 - edge * 0.12, head + d * 8.0, head + d * 9.2 + edge * 0.3], 5)
    ops.append(("add", Tube(Q, list(np.interp(np.linspace(0, 1, len(Q)), [0, 0.7, 1], [0.55, 0.55, 0.75])), exact=True), 0.05))
    return ops


def build(seed=1101):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    fp = config.fdm_pick
    h = config.vox(0.17)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 50.0), h)

    # ---- trunk: a core, and seven strands that come in as roots and wind up round it
    axis = [(0.2, 3.0, 5.0), (0.0, 2.6, 10.0), (-0.7, 1.4, 15.0), (-0.8, 0.2, 20.0), (0.0, -0.2, 25.0), (0.8, 0.4, 29.5)]
    ax_at = lambda z: np.array([np.interp(z, [p[2] for p in axis], [p[k] for p in axis]) for k in (0, 1)])  # noqa: E731
    W = Wood()
    W.limb([V(*p) for p in axis], [3.9, 3.6, 3.4, 3.4, 3.2, 2.4], 0)
    tops = []
    tip = fp(0.5, 0.62)
    roots = ((-100, 20.0, 1.2), (-150, 21.5, 0.9), (165, 19.0, 1.1), (112, 18.5, 1.0), (62, 18.0, 1.05), (8, 21.0, 1.0), (-52, 13.5, 0.95))
    for i, (deg, reach, fat) in enumerate(roots):
        a = math.radians(deg)
        w = 0.24 * (-1) ** i
        P = []
        for t, z, da in ((1.0, 0.2, 1.9 * w), (0.82, 0.8, -0.2 * w), (0.62, 1.5 + 0.7 * (i % 3), 1.2 * w), (0.42, 4.6 + 0.5 * (i % 2), 0.0)):
            q = np.array([math.cos(a + da), math.sin(a + da)]) * reach * t + np.array([0, 2.2]) * (1 - t)
            P.append(V(q[0], q[1], z))
        for z, da, rr in ((8.2, 0.15, 3.7), (13.0, 0.5, 2.7), (18.0, 0.9, 2.5), (23.0, 1.35, 2.5), (27.5, 1.75, 2.4), (30.0, 2.0, 2.3)):
            q = ax_at(z) + rr * np.array([math.cos(a + da), math.sin(a + da)])
            P.append(V(q[0], q[1], z))
        Q, T, r = W.limb(P, [tip, 0.95 * fat, 1.35 * fat, 1.9 * fat, 2.1, 1.95, 1.9, 1.85, 1.6, 1.3], 0.45, 7)
        tops.append((Q[-1], a + 2.0))
        # side rootlets
        for j, s in ((9, 1), (15, -1)):
            b = Q[j]
            o = _n(np.cross(T[j], (0, 0, 1))) * s
            e = b - T[j] * 2.6 + o * 2.6
            e2 = b - T[j] * 4.4 + o * 3.6
            for q in (e, e2):
                m = math.hypot(q[0], q[1])
                q[:2] *= min(1, 21.5 / m)
            e[2], e2[2] = H + 0.7, H + 0.1
            W.limb([b, e, e2], [r[j] * 0.7, r[j] * 0.55, tip], 0.35, 5)

    # ---- the two arm boughs
    A = [V(-2.5, 0.5, 21.5), V(-7.6, 0.6, 24.6), V(-12.4, -0.6, 25.0), V(-14.6, -3.4, 29.6), V(-13.6, -6.8, 33.4)]
    W.limb(A, [2.7, 2.3, 1.95, 1.6, 1.3], 1.2)
    twig_hand(W, A[-1], _n((0.1, -0.8, 0.55)), _n((0.0, 0.55, 0.8)), rng, 1.25, 7.0)
    W.limb([V(-12.3, -0.3, 25.2), V(-15.2, 2.0, 27.2), V(-16.6, 2.6, 30.6)], [1.1, 0.85, tip], 0.5)
    B = [V(2.5, 0.0, 20.5), V(8.0, -0.6, 21.6), V(12.6, -3.2, 19.6), V(13.6, -8.0, 16.4), V(12.0, -11.8, 14.6)]
    W.limb(B, [2.7, 2.3, 1.95, 1.6, 1.3], 1.2)
    twig_hand(W, B[-1], _n((-0.25, -0.9, -0.15)), _n((0.1, -0.1, 1.0)), rng, 1.25, 6.4)
    W.limb([V(12.2, -2.9, 19.9), V(15.6, -1.6, 21.6), V(17.0, -1.8, 24.8)], [1.1, 0.85, tip], 0.5)
    W.limb([V(8.0, -0.4, 22.0), V(9.2, 1.8, 25.0), V(11.6, 2.4, 27.6)], [1.1, 0.8, tip], 0.5)

    # ---- crown
    for i, (p, a) in enumerate(tops):
        if i in (2, 4, 6):
            continue
        d = _n((math.cos(a) * 0.95, math.sin(a) * 0.95 + 0.15, 0.85))
        grow(W, p - d * 0.8, d, 7.4, 1.75, 2, rng, H, 17.5)
    grow(W, V(0.8, 0.5, 29.5), _n((0.1, 0.3, 1.0)), 7.0, 2.1, 3, rng, H, 15.0)
    f.apply_ops(W.ops)

    # ---- face, cut before the bark so the bark fades out round it
    def skin(z, x):
        c = ax_at(z)
        p = f.surface_point(V(c[0], c[1], z), (x, -1.0, 0.0), t_max=8.0)
        return p

    mouth = skin(14.6, 0.02)
    eyes = [skin(20.0, s * 0.52) for s in (-1, 1)]
    W.bark(f, seed, [(mouth, 3.0), (eyes[0], 1.7), (eyes[1], 1.7)])
    fc = [("sub", Ellipsoid(mouth + (0, 0.9, 0), (2.5, 3.6, 3.0)), 0.35)]
    ring = []
    for t in np.linspace(0, 2 * math.pi, 29):
        x, z = 2.75 * math.cos(t) * (1 + 0.16 * math.sin(t)), 3.15 * math.sin(t) + 0.5 * math.cos(t) ** 2
        q = f.surface_point(V(*ax_at(14.6), 14.6) + (x, 0, z), (0, -1.0, 0), t_max=9.0)
        ring.append(q if q is not None else mouth + (x, 0, z))
    ring = np.array(ring)
    ring[:, 1] = np.convolve(np.r_[ring[-3:-1, 1], ring[:, 1], ring[1:3, 1]], np.ones(5) / 5, "valid")
    fc.append(("add", Tube(ring, [0.62] * len(ring), exact=True), 0.7))
    for i, (t, ln) in enumerate(((0.62, 1.9), (0.98, 2.5), (1.36, 1.8), (1.72, 2.7), (2.14, 2.1), (2.55, 1.7),
                                 (-0.7, 1.7), (-1.1, 2.4), (-1.55, 1.7), (-2.0, 2.3), (-2.45, 1.6))):
        q = mouth + (2.6 * math.cos(t) * (1 + 0.16 * math.sin(t)), 0, 3.05 * math.sin(t) + 0.5 * math.cos(t) ** 2)
        q[1] = np.interp(t % (2 * math.pi), np.linspace(0, 2 * math.pi, 29), ring[:, 1]) + 0.35
        e = q + _n((-0.35 * math.cos(t), 0.12, -math.sin(t))) * ln
        fc.append(("add", Cone(q, e, 0.72, fp(0.34, 0.54)), 0.12))
    for s, e in zip((-1, 1), eyes):
        o = _n((s * 0.42, -1.0, 0))
        Rz = rot_matrix(0, 0, 23 * s) @ rot_matrix(0, -26 * s, 0)  # slanted down to the middle
        fc.append(("sub", Ellipsoid(e - o * 0.1, (1.55, 1.7, 0.95), Rz), 0.2))
        Q = [e + o * 0.15 + Rz @ np.array([1.75 * math.cos(t), 0, 1.15 * math.sin(t)]) for t in np.linspace(0, 2 * math.pi, 21)]
        fc.append(("add", Tube(Q, [0.42] * 21, exact=True), 0.45))
        fc.append(("add", Sphere(e - o * 0.85, 0.85), 0.05))
        b = [e + o * 0.2 + Rz @ np.array([x, 0, z]) for x, z in ((-s * 1.9, 0.75), (0, 1.35), (s * 2.4, 1.2))]
        fc.append(("add", Tube(catmull(b, 5), list(np.interp(np.arange(11), [0, 5, 10], [0.85, 0.8, 0.45])), exact=True), 0.6))  # brow
    f.apply_ops(fc)

    # ---- axe, bracket fungus, nest
    ex = []
    p = f.surface_point(V(*ax_at(11.0), 11.0), (-0.9, -0.55, 0.0), t_max=9.0)
    n = _n((-0.9, -0.55, 0.0))
    ex += axe(p, _n((-0.55, -0.55, 0.6)), -n + np.array([0, 0, -0.35]))
    for z, x, y, q in ((9.8, 1.0, -0.5, 1.7), (11.9, 1.0, -0.25, 1.4), (13.6, 1.0, -0.6, 1.15), (16.0, 0.4, 1.0, 1.6), (18.2, 0.7, 1.0, 1.3), (9.0, 0.3, 1.0, 1.5)):
        s = f.surface_point(V(*ax_at(z), z), (x, y, 0), t_max=9.0)
        if s is not None:
            shelf = Ellipsoid(s, (q, q, fp(0.62, 0.72)))
            ex.append(("add", Func(lambda X, Y, Z, e=shelf, c=s: np.maximum(e(X, Y, Z), c[2] - 0.32 - Z), *shelf.bbox()), 0.1))
    f.apply_ops(ex)
    nest = V(3.9, 4.3, 32.6)  # in the fork beside the middle limb, so its hollow does not cut into it
    nd = [("add", Ellipsoid(nest, (2.9, 2.9, 1.7)), 0.3), ("sub", Ellipsoid(nest + (0, 0, 1.5), (2.0, 2.0, 1.5)), 0.1)]
    for i in range(20):
        a = i * 2.4
        z = -0.7 + 1.9 * ((i * 0.618) % 1)
        q = [nest + (2.65 * math.cos(a + t), 2.65 * math.sin(a + t), z + 0.5 * t) for t in np.linspace(-0.7, 0.7, 6)]
        nd.append(("add", Tube(q, [fp(0.34, 0.5)] * 6), 0.05))
    for a in (0.4, 2.5, 4.6):
        nd.append(("add", Ellipsoid(nest + (0.85 * math.cos(a), 0.85 * math.sin(a), 0.55), (0.72, 0.72, 0.95)), 0.05))
    f.apply_ops(nd)

    # ---- ground
    g = []
    g += cut_wood((13.6, -13.6, H - 0.3), (0.05, -0.04, 1.0), 3.3, 3.9)
    for t in (0.5, 2.0, 3.3, 4.7):  # stump roots
        o = np.array([math.cos(t), math.sin(t), 0])
        g.append(("add", Cone(V(13.6, -13.6, 0.9) + o * 2.8, V(13.6, -13.6, 0.0) + o * 4.6, 1.0, 0.55), 0.4))
    g += cut_wood((-4.4, -18.2, H + 1.45), (1.0, 0.12, 0.0), 1.45, 6.4)
    g += cut_wood((-3.6, -14.9, H + 1.35), (1.0, -0.1, 0.0), 1.35, 5.6)
    nz = Noise3(1.0, seed + 3)
    for x, y, q in ((-13.0, -15.5, 1.8), (-15.6, -13.8, 1.2), (17.6, 9.4, 1.7), (-10.5, 18.0, 1.4), (6.4, -19.8, 1.1)):
        e = Ellipsoid(V(x, y, 0.25), (q, q * 0.8, q * 0.75), rot_matrix(0, 0, x * 17))
        g.append(("add", Func(lambda X, Y, Z, e=e: e(X, Y, Z) + 0.2 * nz(X * 0.9, Y * 0.9, Z * 0.9), *(np.array(e.bbox()) + [[-0.2], [0.2]])), 0.1))
    f.apply_ops(g)
    n2, n3 = Noise2(3.2, seed + 5), Noise2(0.9, seed + 6)
    RT = np.array([p for p in W.P if p[2] < H + 2.6])
    tr = cKDTree(RT[:, :2])

    def soil(X, Y, Z):
        XX, YY = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        q = tr.query(np.stack([XX.ravel(), YY.ravel()], 1), workers=-1)[0].reshape(XX.shape)
        t = 0.35 + 0.28 * n2(XX, YY) + 0.12 * n3(XX, YY)
        t = t + 0.75 * np.exp(-((q - 1.5) / 0.9) ** 2) * (1 + 0.5 * n3(XX, YY))  # earth thrown up along the roots
        r = np.sqrt(XX ** 2 + YY ** 2)
        return (Z - H - t + 2.4 * np.clip((r - R_top + 3.0) / 3.0, 0, 1) ** 2) * 0.75

    f.add(Func(soil, (-R, -R, H - 0.8), (R, R, H + 2.4)), k=0.3)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    man = f.to_manifold()
    base, _ = textured_base(D, "earth", seed=seed)
    parts = sorted((base + man).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/awakened_tree.py",
#  "items": [
#   {"id": "detail:awakened_tree", "name": "Awakened Tree", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/awakened_tree.jpg", "hp": 59, "armor_class": 13, "challenge": 2.0, "stat_block": "Awakened Tree (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["axe stuck in the trunk", "bare crown", "bird's nest", "bracket fungus", "crawling roots", "cut logs", "hollow mouth with splinter teeth", "knothole eyes", "stump", "twisted trunk"],
#     "pose": ["crawling forward on its roots, one bough raised to strike, the other reaching low"],
#     "race": ["awakened tree"],
#     "resistance": ["bludgeoning", "piercing"],
#     "role": ["vengeful old oak"],
#     "vulnerability": ["fire"],
#     "weapons": ["boughs", "slam"]}}
#  ]}
# ///
