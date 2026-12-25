"""Bake-kujira, Large, 50 mm base: the ghost whale of Japanese folklore, the bleached skeleton of a great
baleen whale that swims up near the shore on rainy nights with a train of eerie birds and fish, and brings
plague and fire to the villages that see it. Here it breaches over a fishing boat: it comes up out of the
sea at the back of the base in one long diagonal, jaws open over the front edge, one flipper slapping the
water, while its tail flukes break the surface behind it.

Whale (every bone is modelled here, in one field):
- Skull (`_skull`): a right whale's, broad at the back, with sockets under heavy brow beams, blowholes and
  a narrow, arched beak; torn curtains of baleen hang from the beak, and the lower jawbones bow outwards.
- Spine (`_spine`): a vertebra every 2 mm, each a disc with a bladed dorsal process and side processes.
- Ribcage: nine pairs of curved, swept-back ribs, two of them snapped; a harpoon is stuck between them.
- Flippers (`_flipper`): shoulder blade, short arm bones and four long jointed fingers.
- Flukes (`_flukes`): tapering tail vertebrae and two fans of bone rays joined by torn skin.

Sea (`Sea`, a height function that also seats every prop): swells, with rings and a surge of water where
each part of the whale breaks the surface, splashes and foam.
Props: a small wooden fishing boat for scale, leaping fish, and two dead-eyed crows riding on the bones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _basis, _n, _tip
from detailed.undead import Tube, spline

META = {"name": "Bake-kujira", "diam": 50.0, "size": "L", "height": 30.0, "color": (214, 208, 190)}
TAGS = {"category": "monster", "race": "bake-kujira", "creature_type": "undead", "role": "omen",
        "weapons": ["bite", "slam"], "gear": [], "armor": "none",
        "features": ["whale skeleton", "ribcage", "gaping jaws", "sea"],
        "pose": "breaching from the sea"}
HEAD_TOP = None
BREACH = np.array([0.0, 15.6])  # where the spine leaves the water
FLUKE = np.array([14.1, 10.8])  # where the tail comes back out of it
SLAP = np.array([16.4, -4.6])  # where the left flipper hits it


def V(*p):
    return np.array(p, float)


def _taper(pts, rs, n=6):
    """Tube along a spline through pts, its radii interpolated from rs."""
    Q = spline(pts, n)
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs))


# ------------------------------------------------------------------ sea
class Sea:
    """Height of the water above the base top (H) at (x, y)."""

    def __init__(self, seed, r_out):
        self.r_out = r_out
        self.n1, self.n2, self.n3 = Noise2(7.0, seed), Noise2(2.2, seed + 1), Noise2(0.9, seed + 2)

    def __call__(self, x, y):
        x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
        w = self.n1(x, y)
        n2 = self.n2(x, y)
        # swells with sharp crests and round troughs
        ph = 0.50 * y + 0.24 * x + 1.7 * w
        h = 1.75 + 1.15 * ((1.04 - np.sqrt(np.sin(ph) ** 2 + 0.02)) ** 1.4 - 0.4)
        ph2 = 1.15 * x - 0.55 * y + 2.4 * w + 0.8 * n2
        h = h + 0.34 * ((1.04 - np.sqrt(np.sin(ph2) ** 2 + 0.03)) ** 1.6 - 0.35) + 0.12 * n2 + 0.07 * self.n3(x, y)
        for c, rad, surge in ((BREACH, 5.0, 2.0), (FLUKE, 2.6, 1.1), (SLAP, 3.0, 0.5)):
            d = np.hypot(x - c[0], y - c[1]) + 0.35 * n2
            h = h + surge * np.exp(-(d / rad) ** 4)
            h = h + 0.34 * np.cos(2 * math.pi * (d - rad) / 2.3) * np.exp(-((d - rad - 1.6) / 2.8) ** 2)
        r = np.hypot(x, y)
        fade = np.clip((self.r_out - r) / 1.7, 0.0, 1.0) ** 0.6
        return np.maximum(h, 0.45) * fade - 0.15 * (1 - fade)

    def z(self, x, y):
        return float(self(np.array([x]), np.array([y]))[0])


# ------------------------------------------------------------------ bones
def _long_bone(a, b, r, bow=(0, 0, 0), ends=1.35, k=0.2):
    """Shaft with a waist and swollen ends."""
    a, b, bow = V(*a), V(*b), V(*bow)
    t = np.linspace(0, 1, 11)
    return [("add", Tube([a + (b - a) * u + bow * math.sin(math.pi * u) for u in t],
                         [r * (1.0 + (ends - 1.0) * abs(2 * u - 1) ** 3) for u in t]), k)]


def _skull(c, M, gape, rng):
    """Right whale skull, about 17 mm long. Local frame: beak towards -y, z up, c at the neck joint."""
    P = lambda *p: c + M @ V(*p)
    T = lambda pts, rs, n=6: _taper([P(*q) for q in pts], rs, n)
    E = lambda p, r, R=None: Ellipsoid(P(*p), r, M if R is None else M @ R)
    beak = lambda u: V(0, -3.0 - 13.4 * u, 1.9 + 3.0 * math.sin(math.pi * min(1.0, 0.18 + 0.74 * u)) - 3.4 * u ** 2)
    half = lambda u: 2.5 * (1 - u) ** 0.75 + 0.55
    ops = [("add", E((0, -0.9, 0.7), (3.7, 2.6, 2.7)), 0), ("add", E((0, 0.5, -0.6), (2.0, 1.4, 1.6)), 0.6),
           ("add", E((0, -2.6, 1.9), (3.0, 2.4, 1.9)), 1.0)]
    # occipital shield: a raised crest round the back of the skull
    ops.append(("add", T([(-3.6, -0.2, 0.2), (-2.7, 0.0, 2.6), (0, -0.7, 3.8), (2.7, 0.0, 2.6), (3.6, -0.2, 0.2)], [0.6, 0.65, 0.75, 0.65, 0.6]), 0.4))
    for s in (-1, 1):
        # brow beam out to the socket, cheek bone below it, and the hinge of the jaw
        ops += [("add", T([(s * 1.8, -2.6, 2.2), (s * 4.0, -3.4, 1.4), (s * 5.7, -3.9, -0.4)], [1.2, 0.95, 0.85]), 0.6),
                ("add", T([(s * 5.7, -3.9, -0.4), (s * 5.9, -2.4, -1.9), (s * 5.0, -0.2, -2.0)], [0.8, 0.6, 0.95]), 0.3),
                ("add", T([(s * 2.6, -0.4, 0.2), (s * 4.3, 0.1, -0.7), (s * 5.0, -0.2, -2.0)], [1.5, 1.15, 1.05]), 0.6),
                ("sub", E((s * 4.7, -2.3, -0.4), (1.25, 1.15, 1.0)), 0.25)]
    us = np.linspace(0, 1, 15)
    ops.append(("add", Tube([P(*beak(u)) for u in us], [0.95 - 0.35 * u for u in us]), 0.8))
    for s in (-1, 1):  # upper jaw: two bones, a groove between them
        edge = [beak(u) + V(s * half(u), 0, -0.55) for u in us]
        mid = [beak(u) + V(s * half(u) * 0.5, 0, -0.1) for u in us]
        ops += [("add", Tube([P(*q) for q in mid], [0.85 - 0.25 * u for u in us]), 0.45),
                ("add", Tube([P(*q) for q in edge], [0.75 - 0.2 * u for u in us]), 0.4)]
        ops.append(("sub", Tube([P(*(beak(u) + V(s * half(u) * 0.36, 0, 0.92 - 0.3 * u))) for u in us[1:-2]], [0.2] * 12), 0.08))
        ops.append(("sub", E((s * 0.75, -4.1, 4.75), (0.5, 1.35, 1.0), rot_matrix(0, 0, s * 12)), 0.12))  # blowhole
    # baleen: overlapping plates hung from the edge of the beak, frayed, with torn gaps
    n = config.fdm_pick(17, 12)
    rb = config.fdm_pick(0.40, 0.54)
    for s in (-1, 1):
        for i, u in enumerate(np.linspace(0.13, 0.86, n)):
            torn = (s, i) in config.fdm_pick(((1, 5), (1, 6), (-1, 10), (-1, 3)), ((1, 4), (-1, 7)))
            L = (4.6 * math.sin(math.pi * min(1, 0.25 + 0.7 * u)) + rng.uniform(-0.45, 0.35)) * (0.35 if torn else 1.0)
            a = beak(u) + V(s * half(u), 0, -0.7)
            b = a + V(s * 0.30, 0.25, -L * 0.6)
            e = a + V(s * 0.05 + rng.uniform(-0.12, 0.12), 0.7, -L)
            ops.append(("add", Tube([P(*a), P(*b), P(*e)], [rb * 1.15, rb, _tip(0.3)]), 0.1))
            ops.append(("add", Cone(P(*(a + V(-s * 0.6, 0, 0))), P(*(b + V(-s * 0.5, 0, 0))), rb, rb * 0.8), 0.1))
    # lower jaw, swung open about the hinge
    piv = V(0, -0.2, -2.4)
    Rj = rot_matrix(gape, 0, 0)
    J = lambda *p: P(*(piv + Rj @ (V(*p) - piv)))
    for s in (-1, 1):
        path = [(s * 5.0, 0.0, -2.7), (s * 6.2, -4.2, -3.2), (s * 5.9, -9.0, -3.5), (s * 3.7, -13.6, -3.1), (s * 0.7, -16.4, -2.5)]
        up = [(x, y, z + dz) for (x, y, z), dz in zip(path, (0.3, 0.9, 0.8, 0.6, 0.4))]
        ops += [("add", _taper([J(*q) for q in path], [1.25, 0.95, 0.9, 0.85, 0.8], 7), 0.3),
                ("add", _taper([J(*q) for q in up], [1.0, 0.75, 0.7, 0.65, 0.65], 7), 0.4),
                ("add", Cone(J(s * 5.8, -2.8, -2.6), J(s * 5.5, -2.7, -1.0), 0.75, 0.5), 0.5)]
        for u in (0.36, 0.5, 0.64, 0.78):  # nerve openings along the outside
            Q = spline(path, 7)
            q = Q[int(u * (len(Q) - 1))]
            ops.append(("sub", Sphere(J(q[0] + s * 0.95, q[1] - 0.25, q[2] + 0.5), 0.3), 0.1))
    ops.append(("add", Sphere(J(0, -16.5, -2.3), 0.85), 0.5))
    return ops


def _spine(H):
    """Backbone, ribs. Returns ops, the head joint and its direction, and the shoulder vertebra."""
    ops = []
    dense = np.array(spline([V(BREACH[0] + 1.6, BREACH[1] + 2.4, H - 1.5), V(0.6, 14.2, H + 5.4), V(-0.4, 9.6, H + 11.6),
                             V(-0.7, 3.8, H + 16.4), V(-0.3, -1.6, H + 19.6), V(0.0, -5.4, H + 21.2)], 24))
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(dense, axis=0), axis=1))])
    at = lambda u: np.array([np.interp(u, s, dense[:, i]) for i in range(3)])
    pitch = 2.0
    n = int(s[-1] / pitch)
    ops.append(("add", Tube(list(dense[::3]), [0.95] * len(dense[::3])), 0.1))
    vert = []
    for i in range(n + 1):  # vertebrae, counted from the head
        u = s[-1] - i * pitch
        q, t = at(u), _n(at(u + 0.5) - at(u - 0.5))
        side = _n(V(1, 0, 0) - t * t[0])
        vert.append((q, t, side, np.cross(t, side)))
    for i, (q, t, side, dor) in enumerate(vert):
        M = np.stack([side, np.cross(t, side), t], 1)
        r = 1.3 if i < 3 else 1.6
        for e in (-0.42, 0.42):  # two raised rims with a waist between them
            ops.append(("add", Ellipsoid(q + t * e, (r, r * 0.95, 0.46), M), 0.12))
        L = (0.9, 1.2, 1.9, 2.8, 3.3, 3.5, 3.6, 3.6, 3.5, 3.4, 3.2, 3.0)[min(i, 11)]
        root = q + dor * 0.8
        for e in (-0.35, 0.0, 0.35):  # bladed dorsal process, leaning back
            ops.append(("add", Cone(root + t * e, root + dor * L - t * (0.85 - e), 0.45, config.r_feature(0.4)), 0.12))
        if i > 1:
            W = 1.5 if i < 11 else 3.0
            for sx in (-1, 1):
                ops.append(("add", Cone(q, q + side * sx * (r + W * 0.8) - t * 0.35 + dor * 0.1, 0.62, config.r_feature(0.46)), 0.15))
    # ribs hang in near-parallel planes, so they stay apart although the spine curves
    down = _n(V(0, -0.60, -0.80))
    W = (4.9, 6.2, 7.1, 7.6, 7.8, 7.7, 7.3, 6.7, 5.9)
    Dp = (6.6, 9.2, 10.8, 11.6, 11.8, 11.4, 10.6, 9.6, 8.4)
    snapped = {(1, 5): 0.62, (-1, 2): 0.70}
    for j, (w, d) in enumerate(zip(W, Dp)):
        q, t, side, dor = vert[j + 2]
        for sx in (-1, 1):
            g = lambda x, dn, bk: q + side * sx * x + down * dn - t * bk
            Q = spline([g(0.9, -0.5, 0), g(w * 0.52, -0.55, 0.2), g(w * 0.92, d * 0.20, 0.7), g(w * 1.02, d * 0.46, 1.4), g(w * 0.88, d * 0.75, 2.1), g(w * 0.52, d, 2.7)], 7)
            f = snapped.get((sx, j))
            if f:
                Q = Q[:int(len(Q) * f)]
            m = len(Q)
            r = config.r_feature(0.5)
            rs = list(np.interp(np.linspace(0, 1, m), [0, 0.2, 0.8, 1], [r * 1.15, r, r, r * 1.2]))
            if f:
                rs[-1] = _tip(0.22)
            for e in (-0.2, 0.2):  # flattened, wider along the body
                ops.append(("add", Tube([p + t * e for p in Q], rs), 0.1))
    return ops, dense[-1], vert


def _flipper(sh, el, wr, tips, blade, nrm):
    """Shoulder blade, arm bones and a hand of four long jointed fingers ending at `tips`."""
    ops = []
    rr = config.r_feature(0.42)
    a, b = blade
    for u in np.linspace(0, 1, 9):  # fan-shaped shoulder blade
        ops.append(("add", Cone(sh, a + (b - a) * u + _n(sh - (a + b) / 2) * -0.9 * math.sin(math.pi * u), rr * 1.5, rr), 0.25))
    ops.append(("add", Sphere(sh, 1.15), 0.3))
    ops += _long_bone(sh, el, 0.95, ends=1.3)
    across = _n(np.cross(wr - el, nrm))
    for e in (-0.85, 0.85):
        ops += _long_bone(el + across * e * 0.7, wr + across * e, 0.66, bow=across * e * 0.3)
    f = _n(wr - el)
    for (u, v) in ((-1.3, 0.3), (0, 0.45), (1.3, 0.3), (-0.65, 1.2), (0.65, 1.2)):  # wrist
        ops.append(("add", Sphere(wr + across * u + f * v, 0.72), 0.15))
    order = sorted(tips, key=lambda p: (p - wr) @ across)
    r = config.r_feature(0.5)
    for i, tip in enumerate(order):
        p0 = wr + across * (-1.35 + 0.9 * i) + f * 1.5
        bow = f * 0.12 * np.linalg.norm(tip - p0)
        path = [p0 + (tip - p0) * u + bow * math.sin(math.pi * u) for u in (0, 0.34, 0.63, 0.85, 1.0)]
        for j in range(4):
            a_, b_ = path[j], path[j + 1]
            s = 1.0 - 0.09 * j
            ts = np.linspace(0, 1, 7)
            ops.append(("add", Tube([a_ + (b_ - a_) * z for z in ts], [r * s * (0.95 + 0.4 * abs(2 * z - 1) ** 3) for z in ts]), 0.08))
            if j < 3:
                ops.append(("add", Sphere(b_, r * s * 1.42), 0.08))
    return ops


def _flukes(H):
    """The end of the tail, standing out of the water, and its two flukes."""
    ops = []
    base = V(FLUKE[0], FLUKE[1], H - 0.5)
    yaw = rot_matrix(0, 0, -28)
    G = lambda x, y, z: base + yaw @ V(x, y, z)
    stem = spline([G(0, -1.2, 0), G(0, -0.5, 3.5), G(0, 0.3, 6.6), G(0, 1.4, 9.2)], 8)
    ops.append(("add", Tube(stem, np.linspace(0.95, 0.75, len(stem))), 0.1))
    for i in range(6):
        u = 0.12 + 0.16 * i
        k = int(u * (len(stem) - 1))
        q, t = stem[k], _n(stem[k + 1] - stem[k - 1])
        M = _basis(t, yaw @ V(0, 1, 0))
        r = 1.45 - 0.1 * i
        for e in (-0.32, 0.32):
            ops.append(("add", Ellipsoid(q + t * e, (r, r * 0.9, 0.4), M), 0.1))
        if i < 4:
            ops.append(("add", Cone(q, q + yaw @ V(0, 1.9 - 0.2 * i, 0.2), 0.6, config.r_feature(0.42)), 0.12))
    rr = config.r_feature(0.44)
    th = config.fdm_pick(0.34, 0.52)
    for s in (-1, 1):
        root = [G(s * 0.4, 0.5 + 0.18 * i, 7.0 + 0.45 * i) for i in range(5)]
        lead = [(7.4, 2.9, 10.6), (6.3, 3.3, 12.1), (4.7, 3.4, 12.6), (3.0, 3.2, 12.4), (1.3, 2.7, 11.6)]
        rays = []
        for i, (x, y, z) in enumerate(lead):
            b = G(s * x, y, z)
            m = root[i] + (b - root[i]) * 0.5 + V(0, 0, -0.55 + 0.1 * i)
            Q = spline([root[i], m, b], 7)
            rays.append(Q)
            ops.append(("add", Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [rr * (1.6 if i == 0 else 1.15), rr * (1.35 if i == 0 else 1.0), _tip(0.3)])), 0.12))
        for i in range(4):  # torn skin between the rays: it stops short of the tips in ragged bays
            A, B = rays[i], rays[i + 1]
            m = len(A)
            for v in np.linspace(0.12, 0.88, 6):
                stop = 0.97 - 0.17 * math.sin(math.pi * v) - (0.20 if (i + (s > 0)) % 3 == 1 and 0.2 < v < 0.7 else 0)
                Q = [A[k] * (1 - v) + B[k] * v for k in range(max(3, int(stop * m)))]
                ops.append(("add", Tube(Q, [th] * len(Q)), 0.12))
    return ops


# ------------------------------------------------------------------ props
class Boat(Func):
    """Planked skiff, pointed at the bow (+y local) and square at the stern, hollow."""

    def __init__(self, c, R, L=5.6, W=2.3, Ht=2.1, t=0.45):
        self.c, self.R, self.L, self.W, self.Ht, self.t = V(*c), R, L, W, Ht, t
        super().__init__(self._d, self.c - (L + 1.2), self.c + (L + 1.2))

    def _d(self, X, Y, Z):
        d = [X - self.c[0], Y - self.c[1], Z - self.c[2]]
        x, y, z = [self.R[0, i] * d[0] + self.R[1, i] * d[1] + self.R[2, i] * d[2] for i in range(3)]
        u = np.clip(y / self.L, -1, 1)
        w = self.W * (1.0 - np.maximum(u, 0.0) ** 2.3) - 0.35 * np.maximum(-u, 0) ** 2
        sheer = self.Ht + 0.9 * np.maximum(u, 0) ** 2 + 0.25 * np.maximum(-u, 0) ** 2
        zz = np.clip(z / self.Ht, 0, 1.4)
        lap = 0.09 * np.abs(((z / 0.62) % 1.0) - 0.5)  # lapped planks
        side = (np.abs(x) - w * (0.62 + 0.38 * zz)) * 0.85 + lap
        ends = np.maximum(y - self.L * (0.86 + 0.12 * zz), -self.L - y)
        out = smax(np.maximum(np.maximum(side, ends), -z), z - sheer, 0.2)
        inn = np.maximum(np.maximum(side - lap, ends) + self.t * 1.15, self.t - z)
        return smax(out, -inn, 0.15)


def _crow(c, M, s, wings):
    """A gaunt crow, about 4 mm long. Local frame: beak towards -y. wings: raised (True) or folded."""
    P = lambda *p: c + M @ (s * V(*p))
    E = lambda p, r, R=np.eye(3): Ellipsoid(P(*p), s * V(*r), M @ R)
    rf = config.r_feature
    ops = [("add", E((0, 0, 1.6), (0.85, 1.45, 0.9), rot_matrix(-24, 0, 0)), 0.1),
           ("add", Cone(P(0, -0.9, 2.1), P(0, -1.35, 2.9), 0.6 * s, 0.5 * s), 0.3), ("add", Sphere(P(0, -1.45, 3.05), 0.68 * s), 0.15),
           ("add", Cone(P(0, -1.8, 3.0), P(0, -3.0, 2.6), 0.44 * s, _tip(0.2)), 0.1)]
    for sx in (-1, 1):
        ops += [("sub", Sphere(P(sx * 0.62, -1.75, 3.2), 0.27 * s), 0.05),
                ("add", Cone(P(sx * 0.4, 0.0, 1.0), P(sx * 0.45, -0.1, -0.35), rf(0.34), rf(0.34)), 0.12),
                ("add", Cone(P(sx * 0.25, 1.1, 1.2), P(sx * 0.4, 2.9, 0.65), 0.5 * s, rf(0.3)), 0.2)]
        if wings:
            for i in range(5):
                a = math.radians(66 - 19 * i)
                tip = V(sx * (0.7 + 3.5 * math.cos(a)), 0.5 + 0.38 * i, 2.0 + (3.6 - 0.35 * i) * math.sin(a))
                ops.append(("add", Tube([P(sx * 0.5, -0.4 + 0.3 * i, 2.0), P(*(V(sx * 0.6, 0, 2.0) * 0.4 + tip * 0.6 + V(0, 0, 0.25))), P(*tip)], [rf(0.46), rf(0.46), _tip(0.34)]), 0.22))
        else:
            for i in range(3):
                ops.append(("add", Cone(P(sx * 0.72, -0.7 + 0.2 * i, 2.1 - 0.35 * i), P(sx * (0.6 - 0.12 * i), 2.3 - 0.35 * i, 0.95 - 0.1 * i), 0.4 * s, rf(0.26)), 0.08))
    return ops


def _fish(c, yaw, pitch, s, sea_z):
    """A gaping fish with a spined back fin leaping on a rope of water. Local frame: head towards -y."""
    M = rot_matrix(0, 0, yaw) @ rot_matrix(pitch, 0, 0)
    P = lambda *p: c + M @ (s * V(*p))
    rf = config.r_feature
    bend = lambda y: -0.10 * y * y
    ops = []
    ys = np.linspace(-2.2, 2.6, 10)
    prof = np.interp(ys, [-2.2, -1.2, 0, 1.5, 2.6], [0.55, 1.0, 1.05, 0.6, 0.36])
    for e in (-0.35, 0.35):  # deep, narrow body
        ops.append(("add", Tube([P(0, y, bend(y) + e * p) for y, p in zip(ys, prof)], [max(p * 0.75 * s, rf(0.3)) for p in prof]), 0.2))
    ops += [("sub", Cone(P(-1.0, -2.75, bend(-2.4) - 0.05), P(1.0, -2.75, bend(-2.4) - 0.05), 0.42 * s, 0.42 * s), 0.05)]
    for sx in (-1, 1):
        ops += [("sub", Sphere(P(sx * 0.78, -1.45, bend(-1.45) + 0.4), 0.33 * s), 0.05),
                ("add", Sphere(P(sx * 0.55, -1.45, bend(-1.45) + 0.4), 0.26 * s), 0.0),
                ("sub", Tube([P(sx * 0.95, -0.75, bend(-0.7) + 0.75), P(sx * 1.0, -0.5, bend(-0.5)), P(sx * 0.95, -0.75, bend(-0.7) - 0.75)], [0.16] * 3), 0.05),
                ("add", Cone(P(sx * 0.6, -0.3, bend(0) - 0.3), P(sx * 1.6, 0.9, bend(0.6) - 0.7), rf(0.42), rf(0.28)), 0.12),
                ("add", Cone(P(0, 2.4, bend(2.4)), P(0, 3.9, bend(3.6) + sx * 1.15), rf(0.42), rf(0.28)), 0.15)]
    for i, y in enumerate((-0.6, 0.1, 0.8, 1.4)):
        ops.append(("add", Cone(P(0, y, bend(y) + 0.8), P(0, y + 0.55, bend(y) + 2.0 - 0.22 * i), rf(0.36), _tip(0.22)), 0.15))
    a = P(0, 0.9, bend(0.9) - 0.4)
    g = V(a[0] + 0.3, a[1] + 0.5, sea_z(a[0], a[1]) - 0.4)
    ops.append(("add", Tube([a, a * 0.5 + g * 0.5, g], [0.62, 0.72, 1.35]), 0.4))
    return ops


def _splash(sea_z, c, rad, hgt, n, rng, lean=0.55):
    """A torn crown of water round c: a thin sheet rising to n leaning points, a few of them with a drop at the tip."""
    ops = []
    m = 5 * n
    peak = hgt * rng.uniform(0.5, 1.0, n)
    ph = rng.uniform(0, 2 * math.pi)
    for i in range(m):
        k, w = i // 5, abs(i % 5 - 2) / 2.0  # w = 0 at a point of the crown, 1 in the notch beside it
        a = ph + 2 * math.pi * (i + 0.5) / m
        o = V(math.cos(a), math.sin(a), 0)
        low = 0.32 * min(peak[k], peak[(k + (1 if i % 5 > 2 else -1)) % n])
        L = low + (peak[k] - low) * (1 - w) ** 1.3
        x, y = c[0] + o[0] * rad, c[1] + o[1] * rad
        if math.hypot(x, y) > 21.4:
            continue
        b = V(x, y, sea_z(x, y) - 0.4)
        e = b + o * L * lean + V(0, 0, L + 0.3)
        mid = b + o * L * lean * 0.3 + V(0, 0, 0.55 * L + 0.3)
        rt = config.r_feature(0.35)
        ops.append(("add", _taper([b, mid, e], [0.62 + 0.05 * L, max(0.46, rt), rt], 5), 0.3))
        if i % 5 == 2 and k % 3 == 0:
            ops.append(("add", Sphere(e + V(0, 0, 0.15), 0.46), 0.12))
    return ops


def _foam(sea_z, c, r0, r1, n, rng):
    ops = []
    for _ in range(n):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(r0, r1)
        x, y = c[0] + r * math.cos(a), c[1] + r * math.sin(a)
        if math.hypot(x, y) < 21.6:
            q = rng.uniform(0.32, 0.62) * config.fdm_pick(1.0, 1.25)
            ops.append(("add", Sphere(V(x, y, sea_z(x, y) + 0.1 * q), q), 0.1))
    return ops


def build(seed=1838):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    r_out = R_top - 0.2
    sea = Sea(seed, r_out)
    zz = lambda x, y: H + sea.z(x, y)

    ops, neck, vert = _spine(H)
    Ms = rot_matrix(0, 0, 7) @ rot_matrix(0, -5, 0) @ rot_matrix(-9, 0, 0)
    sc = neck + V(0, -0.9, 0.5)
    ops += _skull(sc, Ms, 24.0, rng)
    # left flipper slaps the water; the right one is thrown up and back
    ops += _flipper(V(7.2, -2.0, H + 13.6), V(10.6, -3.2, H + 11.4), V(13.0, -4.0, H + 8.2),
                    [V(15.6, -10.6, zz(15.6, -10.6) - 0.5), V(17.6, -8.8, zz(17.6, -8.8) - 0.5), V(18.9, -6.4, zz(18.9, -6.4) - 0.5), V(18.9, -3.6, zz(18.9, -3.6) - 0.5)],
                    (V(4.6, 0.6, H + 19.0), V(6.2, 5.0, H + 16.4)), V(0.6, 0, 0.8))
    ops += _flipper(V(-7.2, -2.0, H + 14.2), V(-10.8, -1.6, H + 15.2), V(-13.9, 0.2, H + 16.6),
                    [V(-20.4, 0.4, H + 20.0), V(-21.9, 3.2, H + 21.8), V(-21.2, 6.0, H + 21.6), V(-19.0, 7.6, H + 20.2)],
                    (V(-4.8, 0.6, H + 19.0), V(-6.4, 5.0, H + 16.4)), V(0.2, 0, 1.0))
    ops += _flukes(H)

    # crows: one lands on the beak, one rides the back
    bk = sc + Ms @ V(0, -10.2, 4.75)
    ops += _crow(bk, rot_matrix(0, 0, 24), 1.0, True)
    q, t, side, dor = vert[9]
    ops += _crow(q + dor * 4.2 - t * 0.7, rot_matrix(0, 0, -62), 1.0, False)
    # harpoon stuck in between the ribs, its rope trailing
    a, d = V(-2.2, 4.4, H + 8.6), _n(V(-0.86, 0.10, 0.42))
    rh = config.r_haft(0.45)
    e = a + d * 14.5
    ops += [("add", Cone(a, e, rh, rh), 0.05), ("add", Cone(a, a - d * 2.4, 0.75, _tip(0.2)), 0.1)]
    for sg in (-1, 1):
        ops.append(("add", Cone(a - d * 1.2, a + d * 0.6 + V(0, sg * 1.0, 0), 0.4, _tip(0.25)), 0.1))
    ops += [("add", Tube([e - d * (0.8 + 0.5 * i) + rh * 0.55 * V(0, math.cos(w), math.sin(w)) for i, w in enumerate(np.linspace(0, 12, 6))], [0.4] * 6), 0.05)]
    # fishing boat rearing on the wave at the front right, with its oar and a mast stump
    bx, by = -11.6, -11.4
    Rb = rot_matrix(0, 0, 142) @ rot_matrix(13, -10, 0)
    bc = V(bx, by, zz(bx, by) + 0.45)
    boat = Boat(bc, Rb, t=config.fdm_pick(0.66, 0.98))
    B = lambda *p: bc + Rb @ V(*p)
    ops.append(("add", boat, 0.0))
    for y in (-2.6, 0.2, 2.4):
        ops.append(("add", Box(B(0, y, 1.35), (1.8 if y < 2 else 1.4, 0.5, config.fdm_pick(0.32, 0.5)), 0.08, Rb), 0.05))
    ops.append(("add", Cone(B(0, 4.6, 2.2), B(0, 5.9, 3.3), 0.55, config.r_feature(0.42)), 0.2))
    o0, o1 = B(-0.6, -3.4, 2.0), B(-4.4, -5.0, -0.1)
    o1[2] = zz(o1[0], o1[1]) + 0.1
    ops += [("add", Cone(B(1.0, -2.0, 2.0), o1, rh, rh), 0.05), ("add", Ellipsoid(o1, (0.75, 1.5, 0.45), _basis(V(0, 0, 1), o1 - o0)), 0.15)]
    # fish leaping round the whale
    for (x, y, zf, yaw, pit, s) in ((8.6, -16.4, 6.0, 38, -24, 1.0), (1.0, -17.6, 4.2, -30, -32, 0.85), (-13.4, 13.4, 6.6, -64, -22, 1.0), (20.0, 2.8, 5.0, 12, -26, 0.8)):
        ops += _fish(V(x, y, H + zf), yaw, pit, s, zz)
        ops += _splash(zz, (x + 0.3, y + 0.5), 1.5, 1.0, 6, rng)
    ops += _splash(zz, BREACH, 4.6, 4.2, 15, rng) + _foam(zz, BREACH, 4.4, 8.0, 60, rng)
    ops += _splash(zz, FLUKE, 2.5, 2.4, 9, rng) + _foam(zz, FLUKE, 2.2, 4.0, 24, rng)
    ops += _splash(zz, SLAP + V(0.6, -1.6), 4.4, 2.6, 12, rng) + _foam(zz, SLAP, 1.5, 5.6, 40, rng)
    ops += _foam(zz, (bx, by), 3.2, 5.6, 26, rng)

    h = config.vox(0.115)
    f = Field((-R, -R, H - 0.7), (R, R, H + 34.0), h)
    f.apply_ops(ops)
    # weathered bone: fine pitting, only evaluated near the surface (FDM: grown by 0.05 mm, so pits stay above the minimum)
    near = np.nonzero(np.abs(f.d) < 0.35)
    P = [f.lo[k] + f.h * near[k] for k in range(3)]
    f.d[near] += (0.05 * Noise3(0.75, seed + 7)(*P) + 0.05 * Noise3(2.2, seed + 8)(*P) - config.fdm_pick(0.0, 0.05)).astype(np.float32)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.where(Z < H + 3.0, np.sqrt(X ** 2 + Y ** 2) - r_out, -1e3)).astype(np.float32)
    fig = f.to_manifold().simplify(config.vox(0.008))

    g = Field((-r_out - 0.4, -r_out - 0.4, H - 0.6), (r_out + 0.4, r_out + 0.4, H + 7.0), config.vox(0.16))
    X, Y, Z = g.grid()
    top = H + sea(X[:, :, 0], Y[:, :, 0])[:, :, None]
    # the sea stops at the boat's planks, so the hull stays dry inside
    g.d = np.maximum(np.maximum((Z - top) * 0.75, (H - 0.5) - Z), np.sqrt(X ** 2 + Y ** 2) - r_out).astype(np.float32)
    dry = Func(lambda X, Y, Z: _hold(boat, X, Y, Z), *boat.bbox())
    g.sub(dry, 0.0)
    m = bevel_base(D) + g.to_manifold().simplify(config.vox(0.008)) + fig
    global HEAD_TOP
    HEAD_TOP = float((sc + Ms @ V(0, -6.0, 6.0))[2] - H)
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in sorted(parts, key=lambda q: -q.volume())[1:8]])
        m = max(parts, key=lambda q: q.volume())
    return m


def _hold(boat, X, Y, Z):
    """Inside of the boat, open at the top: where no water may stand."""
    d = [X - boat.c[0], Y - boat.c[1], Z - boat.c[2]]
    x, y, z = [boat.R[0, i] * d[0] + boat.R[1, i] * d[1] + boat.R[2, i] * d[2] for i in range(3)]
    u = np.clip(y / boat.L, -1, 1)
    w = boat.W * (1.0 - np.maximum(u, 0.0) ** 2.3) - 0.35 * np.maximum(-u, 0) ** 2
    zz = np.clip(z / boat.Ht, 0, 1.4)
    side = (np.abs(x) - w * (0.62 + 0.38 * zz)) * 0.85
    ends = np.maximum(y - boat.L * (0.86 + 0.12 * zz), -boat.L - y)
    return np.maximum(np.maximum(side, ends) + boat.t * 0.6, boat.t * 0.5 - z)


def measure_height(m):
    """Top of the skull above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bake_kujira.py",
#  "items": [
#   {"id": "detail:bake_kujira", "name": "Bake-kujira", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/bake_kujira.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["coast", "water"],
#     "features": ["gaping jaws", "ribcage", "sea", "whale skeleton"],
#     "origin": ["japanese"],
#     "pose": ["breaching from the sea"],
#     "race": ["bake-kujira"],
#     "role": ["omen"],
#     "weapons": ["bite", "slam"]}}
#  ]}
# ///
