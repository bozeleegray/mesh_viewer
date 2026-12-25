"""Taotie, Large, 50 mm base: the glutton of Chinese myth, whose mask is cast on bronze ritual vessels: raised
eyes, curled horns, a central flange and no lower jaw. The Lüshi Chunqiu says the taotie on the Zhou bronzes
has a head but no body: it was devouring a man, and before it could swallow him the harm reached its own body.
Here the mask has come alive at that moment, dragging itself over a temple floor on two clawed forelegs with
the man half down its throat and its own neck ending in a torn stump.

Detail pass (modelled from scratch; it was a ball with a face on the front):
- Head: one swept form (`Bronze`) from the brow to the stump, cast all over in raised square thunder-pattern
  spirals that follow the form, twice as large on the narrow neck. Hooked flanges run from the nose over the crown and
  down the nape; bulging ringed eyes with drilled pupils under brows that end in volutes; volute horns with
  raised rings; leaf ears; a mane of hooked locks; an upper lip that curls out into scrolls over fangs.
- Forelegs: the claws that flank the mask on the bronzes, scaled, one flat on the floor, one on a cauldron.
- Stump: a ragged edge of torn hide, a hollow throat, and the last vertebrae trailing out of it.
- Base (flagstone): the man in a crossed-collar robe clawing at the floor, a tripod ding on its side with the
  meat and bones spilled out of it, his dagger-axe, a stone altar with a wine beaker, and a fallen bell.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, frame, rot_matrix
from detailed.canine import _n, _smoothstep
from detailed.chuul import Cyl
from detailed.folk import Torus
from detailed.loft import Loft, lock, no_specks
from detailed.loft import cord as _cord
from detailed.mushhushshu import Swept, scale_height

META = {"name": "Taotie", "diam": 50.0, "size": "L", "height": 20.0, "color": (122, 132, 104)}
TAGS = {"category": "monster", "race": "taotie", "creature_type": "aberration", "role": "devourer",
        "weapons": ["bite", "claws", "horns"], "gear": ["ding", "wine beaker", "bell", "dagger-axe"], "armor": "none",
        "features": ["bodiless head", "no lower jaw", "raised eyes", "volute horns", "thunder pattern", "bronze",
                     "central flange", "fangs", "torn neck", "half-swallowed victim"],
        "pose": "dragging itself forward on two forelegs, swallowing a man"}
TOP = None

# head and neck in the head's frame: y, z, half width, height above and depth below the line
SKULL = [(-5.0, 11.4, 6.2, 5.2, 4.0), (-2.6, 11.6, 8.0, 6.8, 5.6), (1.2, 10.8, 8.9, 7.6, 7.2), (5.2, 9.2, 8.2, 7.0, 7.4),
         (9.0, 7.4, 6.5, 5.7, 6.2), (12.4, 5.9, 5.0, 4.6, 5.0), (15.4, 5.0, 4.2, 4.0, 4.3)]
SPIRAL = np.array([(-0.37, -0.37), (0.37, -0.37), (0.37, 0.37), (-0.37, 0.37), (-0.37, -0.12), (0.12, -0.12), (0.12, 0.12), (-0.1, 0.12)])
SPIRAL_FDM = np.array([(-0.33, -0.33), (0.33, -0.33), (0.33, 0.33), (-0.33, 0.33), (-0.33, 0.0), (0.0, 0.0)])


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord(pts, [config.fdm_pick(r, max(r, 0.55)) for r in rs])


def spiral_relief(a, b):
    """Relief 0..1 of square spirals, one to each unit cell of (a, b), mirrored from cell to cell."""
    ia, ib = np.floor(a), np.floor(b)
    u, v = a - ia - 0.5, b - ib - 0.5
    u = np.where(np.mod(ia, 2) == 0, u, -u)
    v = np.where(np.mod(ib, 2) == 0, v, -v)
    path = config.fdm_pick(SPIRAL, SPIRAL_FDM)
    d = np.full(u.shape, 9.0)
    for p, q in zip(path[:-1], path[1:]):
        e = q - p
        t = np.clip(((u - p[0]) * e[0] + (v - p[1]) * e[1]) / (e @ e), 0, 1)
        d = np.minimum(d, np.maximum(np.abs(u - p[0] - e[0] * t), np.abs(v - p[1] - e[1] * t)))
    w = config.fdm_pick(0.07, 0.1)
    return 1 - _smoothstep(w, w + 0.055, d)


class Bronze(Swept):
    """Swept form with thunder-pattern spirals (or scales) raised on it, n_round to the circumference."""

    def __init__(self, rows, dorsal, n_round, amp, scales=False):
        super().__init__(rows, dorsal)
        self.n_round, self.amp, self.scales, self.pad = n_round, amp, scales, amp
        # from the row of panels where the form grows narrow, half as many panels, twice as large
        thin = np.nonzero((self.r.mean(1) < 6.2) & (self.s > 0.4 * self.s[-1]))[0]
        self.split = 2 * round(self.t[thin[0]] * n_round / (4 * math.pi)) if len(thin) else 10 ** 6

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d, j, th = self.coords(P)
        near = np.abs(d) < 1.2
        j, th = j[near], th[near]
        t = self.t[j] + ((P[near] - self.c[j]) * self.T[j]).sum(1) / self.r[j].mean(1)
        if self.scales:
            h = scale_height(t, th, self.n_round, np.zeros_like(t))
        else:
            q = self.n_round / (2 * math.pi)
            a, b = t * q, th * q
            big = a > self.split
            h = spiral_relief(np.where(big, (a - self.split) / 2, a), np.where(big, b / 2, b))
        d[near] -= self.amp * h
        return d.reshape(X.shape)


def volute(P, pts, rs, k):
    """Cord through local points."""
    return ("add", cord([P(*p) for p in pts], rs), k)


def cheek_spiral(P, c, rad, look, size, s):
    """Raised round spiral cast on the ellipsoid (c, rad), centred where `look` leaves it."""
    c, rad = np.asarray(c, float), np.asarray(rad, float)
    u, v, w = frame(look)
    pts = []
    for q in np.linspace(0, 1, 15):
        a, r = s * (0.6 + q * 3.3 * math.pi), size * (0.12 + 0.88 * q)
        o = _n(w + (u * math.cos(a) + v * math.sin(a)) * r)
        pts.append(P(*(c + o / np.linalg.norm(o / rad))))
    r = config.fdm_pick(0.27, 0.34)
    return ("add", _cord(pts, [r] * 15), 0.1)


def head_ops(C, R):
    """Returns (masses, details, skull form) of the mask; local frame: faces -Y, z = 0 on the floor."""
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    skull = Bronze([(*P(0, y, z), a, b, c) for y, z, a, b, c in SKULL], R @ np.array([0, 0, 1.0]), config.fdm_pick(16, 12), config.fdm_pick(0.34, 0.36))
    b = [("add", skull, 0.0)]
    b += [("add", E((0, -7.0, 13.6), (5.6, 2.2, 2.6)), 0.8), ("add", E((0, -8.2, 9.2), (4.4, 3.4, 2.9)), 1.0), ("add", E((0, -7.4, 7.0), (6.0, 3.6, 1.9)), 0.8)]
    for s in (-1, 1):
        b += [("add", E((s * 6.2, -4.6, 9.0), (2.6, 3.0, 3.2)), 0.8), ("add", E((s * 6.5, -2.8, 4.6), (2.4, 3.6, 4.4), rot_matrix(0, s * 8, 0)), 1.0)]
    b.append(("sub", E((0, -7.2, 2.6), (4.7, 8.2, 4.5)), 0.5))  # the maw, open to the floor: no lower jaw
    d = []
    # nose: broad bulb, wrinkled bridge, flared nostrils
    d.append(("add", E((0, -11.0, 9.3), (1.6, 1.4, 1.35)), 0.5))
    for z, w in ((10.9, 1.9), (11.9, 1.7), (12.9, 1.5)):
        d.append(volute(P, [(-w, -9.6 + (z - 10.9) * 0.55, z + 0.35), (0, -10.7 + (z - 10.9) * 0.7, z), (w, -9.6 + (z - 10.9) * 0.55, z + 0.35)], [0.3, 0.48, 0.3], 0.2))
    for s in (-1, 1):
        d.append(volute(P, [(s * 0.7, -11.9, 8.5), (s * 1.9, -11.9, 8.3), (s * 2.8, -11.0, 9.0), (s * 2.3, -11.0, 10.1), (s * 1.4, -11.4, 10.0)], [0.45, 0.6, 0.65, 0.5, 0.42], 0.15))
        d.append(("sub", E((s * 1.55, -12.1, 9.2), (0.55, 0.9, 0.5)), 0.1))
        # eyes: a bulging ball in a raised almond rim, the inner corner drawn down
        e = np.array([s * 4.1, -8.5, 11.7])
        d.append(("sub", Sphere(P(*(e + (0, -0.6, 0))), 2.0), 0.25))
        d.append(("add", Sphere(P(*e), 1.85), 0.05))
        rim = [e + np.array(q) * (s, 1, 1) for q in ((-2.9, -1.2, -1.7), (-1.7, -0.9, 0.6), (0.0, -0.7, 1.85), (1.9, 0.5, 1.1), (3.1, 1.7, 0.4))]
        d.append(volute(P, rim, [0.32, 0.5, 0.62, 0.55, 0.32], 0.15))
        rim = [e + np.array(q) * (s, 1, 1) for q in ((-2.9, -1.2, -1.7), (-1.3, -1.1, -1.45), (0.3, -0.8, -1.8), (1.9, 0.4, -1.0), (3.1, 1.7, 0.4))]
        d.append(volute(P, rim, [0.32, 0.42, 0.5, 0.45, 0.32], 0.15))
        look = _n((-s * 0.12, -1.0, -0.12))
        d.append(("add", Torus(P(*(e + look * 1.68)), R @ look, 0.82, config.fdm_pick(0.2, 0.3)), 0.05))
        d.append(("sub", Sphere(P(*(e + look * 1.95)), 0.55), 0.05))
        # brow: thick, knotted at the root, ending in a volute beside the eye
        d.append(volute(P, [(s * 0.9, -9.7, 13.5), (s * 2.6, -9.6, 14.7), (s * 5.0, -8.5, 15.4), (s * 7.4, -6.4, 15.0), (s * 8.7, -4.7, 13.5), (s * 8.5, -4.9, 11.9), (s * 7.4, -5.9, 11.9), (s * 7.2, -6.1, 13.0)],
                        [0.95, 1.05, 1.05, 0.95, 0.8, 0.66, 0.55, 0.5], 0.25))
        d.append(volute(P, [(s * 1.5, -8.8, 15.2), (s * 3.4, -8.0, 16.4), (s * 5.4, -6.6, 16.8)], [0.4, 0.55, 0.35], 0.2))
        # upper lip: out from under the nose, over the fangs, down the jowl and out into a scroll
        d.append(volute(P, [(0.0, -11.3, 7.0), (s * 1.8, -11.2, 6.7), (s * 3.9, -9.9, 6.6), (s * 5.5, -8.2, 5.6), (s * 6.0, -7.2, 3.6), (s * 6.8, -6.8, 1.7), (s * 8.7, -5.7, 1.3), (s * 9.9, -4.6, 2.7), (s * 9.3, -5.1, 4.2), (s * 8.1, -6.0, 3.8)],
                        [0.7, 0.85, 0.92, 0.95, 0.9, 0.95, 0.9, 0.78, 0.62, 0.5], 0.25))
        d.append(volute(P, [(s * 3.4, -11.0, 8.6), (s * 5.0, -9.3, 8.5), (s * 6.8, -7.4, 7.2), (s * 8.0, -5.6, 6.2)], [0.35, 0.5, 0.5, 0.3], 0.2))  # snarl fold
        d.append(cheek_spiral(P, (s * 6.2, -4.6, 9.0), (2.75, 3.15, 3.35), (s * 1.0, -0.75, -0.02), 0.75, s))
        d.append(cheek_spiral(P, (s * 6.5, -2.8, 4.6), (2.5, 3.7, 4.5), (s * 1.0, -0.3, 0.0), 0.7, -s))
        # fangs and teeth
        d.append(volute(P, [(s * 3.7, -9.7, 6.4), (s * 4.0, -10.6, 4.4), (s * 3.7, -10.5, 2.4), (s * 3.2, -10.0, 1.0)], [0.95, 0.82, 0.58, rf(0.28)], 0.12))
        d.append(volute(P, [(s * 5.2, -7.8, 4.6), (s * 5.0, -8.7, 3.2), (s * 4.6, -8.9, 1.9)], [0.7, 0.56, rf(0.28)], 0.1))
        for x, L in ((0.55, 1.5), (1.6, 1.7), (2.6, 1.6)):
            y = -11.0 + 0.1 * x * x
            d.append(("add", Cone(P(s * x, y, 6.4), P(s * x, y - 0.1, 6.3 - L), 0.52, rf(0.26)), 0.06))
        # volute horns
        hp = [(s * 5.0, -2.2, 16.0), (s * 8.4, -2.6, 18.2), (s * 11.8, -3.6, 20.2), (s * 13.9, -5.0, 23.2), (s * 13.2, -6.4, 26.4), (s * 10.4, -7.2, 27.8), (s * 8.0, -7.2, 26.2), (s * 8.2, -7.0, 23.9), (s * 9.9, -7.0, 23.5)]
        horn = Swept([(*P(*p), r, r, r) for p, r in zip(hp, [2.5, 2.2, 1.95, 1.72, 1.48, 1.22, 0.98, 0.78, 0.6])], R @ np.array([0, -1.0, 0.0]))
        d.append(("add", horn, 0.5))
        L = horn.s[-1]
        for q in np.arange(3.6, L * 0.93, config.fdm_pick(1.75, 2.3)):  # raised rings, closer toward the tip
            i = int(np.argmin(np.abs(horn.s - q)))
            d.append(("add", Torus(horn.c[i], horn.T[i], horn.r[i, 0] * 0.96, config.fdm_pick(0.3, 0.34)), 0.12))
        # leaf ears with a hollow inside
        a, m, t = (s * 7.8, -1.0, 12.8), (s * 10.6, -1.8, 13.4), (s * 14.2, -1.4, 12.4)
        d.append(("add", Loft([(*P(*a), 0.6, 1.0, 1.0), (*P(*m), 0.6, 1.8, 1.7), (*P(*((np.array(m) + t) / 2)), 0.55, 1.35, 1.3), (*P(*t), rf(0.36), rf(0.4), rf(0.4))], R @ np.array([0, 0, 1.0]), blade=True), 0.3))
        d.append(("sub", Loft([(*P(s * 9.2, -2.75, 13.1), 0.3, 0.5, 0.5), (*P(s * 11.0, -2.9, 13.3), 0.35, 0.95, 0.9), (*P(s * 12.8, -2.6, 12.9), 0.25, 0.35, 0.35)], R @ np.array([0, 0, 1.0]), blade=True), 0.1))
    # hooked flanges, from the nose over the crown and down the nape
    tf = config.fdm_pick(0.42, 0.56)
    for y, z, dy, dz, L in ((-9.6, 13.6, -0.75, 0.65, 1.5), (-8.7, 15.6, -0.5, 0.85, 1.9), (-6.6, 17.0, -0.3, 0.95, 2.2), (-3.9, 18.0, -0.1, 1.0, 2.4), (-1.0, 18.4, 0.05, 1.0, 2.6), (2.0, 18.0, 0.2, 1.0, 2.6),
                            (4.9, 16.4, 0.4, 0.9, 2.5), (7.5, 14.1, 0.5, 0.85, 2.3), (9.9, 11.9, 0.5, 0.85, 2.1), (12.2, 10.3, 0.4, 0.9, 1.8), (14.4, 9.1, 0.35, 0.95, 1.5)):
        o, up = np.array([0, y, z]), _n((0, dy, dz))
        back = np.array([0, up[2], -up[1]])  # along the ridge, to the rear
        d.append(("add", Loft([(*P(*(o - up * 0.9)), tf, 1.25, 1.1), (*P(*(o + up * 0.45 * L)), tf, 1.1, 0.95), (*P(*(o + up * 0.85 * L + back * 0.7)), tf, 0.75, 0.6), (*P(*(o + up * L + back * 1.6)), tf, 0.42, 0.42)], R @ back, blade=True), 0.12))
    return b, d, skull


def mane_ops(skull, R):
    """Hooked locks in two rings behind the ears and jowls."""
    ops = []
    rng = np.random.default_rng(11)
    for ring, (y, L, n) in enumerate(((3.4, 5.0, 7), (7.6, 4.4, 6))):
        i = int(np.argmin(np.abs(skull.s - y - 5.0)))
        for s in (-1, 1):
            for a in np.linspace(24, 128, n) + 6 * ring:
                t = math.radians(a)
                S = skull.S[i] * (1 if skull.S[i][0] * s > 0 else -1)
                U, T, r = skull.U[i], skull.T[i], skull.r[i]
                o = S * math.sin(t) + U * math.cos(t)
                q = skull.c[i] + S * math.sin(t) * r[0] * 0.93 + U * math.cos(t) * (r[1] if a < 90 else r[2]) * 0.93
                side = _n(np.cross(T, o))
                ops.append(("add", lock(q, _n(o * 0.75 + T), L * rng.uniform(0.9, 1.15), 0.85, side, T * 0.9 + o * 0.5, t=0.52, wob=0.14 * (-1) ** int(a) * s), 0.15))
    return ops


def stump_ops(C, R):
    """Torn end of the neck: hollow throat, ragged hide, trailing vertebrae."""
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    rf = config.r_feature
    y0, z0 = 16.0, 4.9
    ops = [("sub", Ellipsoid(P(0, y0 + 3.8, z0), (3.15, 4.3, 3.05), R), 0.2)]
    rng = np.random.default_rng(5)
    n = config.fdm_pick(13, 10)
    for i in range(n):
        a = 2 * math.pi * (i + 0.5) / n
        o = np.array([math.sin(a), 0, math.cos(a)])
        q = np.array([0, y0 - 0.6, z0]) + o * (3.9, 0, 3.7)
        ops.append(("add", lock(P(*q), R @ (np.array([0, 1.0, 0]) + o * 0.1), rng.uniform(2.6, 4.4), 1.05, R @ np.cross(o, (0, 1.0, 0)), R @ (np.array([0, 0.8, 0]) + o * rng.uniform(-0.2, 0.9)), t=0.62), 0.2))
    sp = [(0, 13.4, 5.6), (0.1, 15.6, 5.3), (0.4, 17.5, 4.5), (0.9, 19.2, 3.3), (1.6, 20.7, 2.0)]
    ops.append(("add", cord([P(*p) for p in sp], [1.0, 0.9, 0.8, 0.7, 0.6]), 0.0))
    for i, p in enumerate(sp[1:]):
        k = 1 - 0.13 * i
        T = _n(np.array(sp[i + 1]) - sp[i])
        up = _n(np.cross((1.0, 0, 0), T))
        ops.append(("add", Ellipsoid(P(*p), (1.35 * k, 0.75 * k, 1.2 * k), R @ rot_matrix(-20 - 10 * i, 0, 0)), 0.12))
        ops.append(("add", Cone(P(*p), P(*(p + up * 2.0 * k + T * 0.5)), 0.6 * k, rf(0.34)), 0.12))
        for s in (-1, 1):
            ops.append(("add", Cone(P(*p), P(*(p + np.array([s * 2.0 * k, 0.3, 0.1]))), 0.55 * k, rf(0.34)), 0.12))
    return ops


def paw_ops(c, yaw, drop):
    """Clawed foot; c: middle of the paw's back. drop(i): how far below c each claw tip comes down."""
    R = rot_matrix(0, 0, yaw)
    P = lambda *q: np.asarray(c, float) + R @ np.asarray(q, float)  # noqa: E731
    rf = config.r_feature
    ops = [("add", Ellipsoid(P(0, 0, 0), (2.2, 2.1, 1.25), R), 0.6)]
    for i, a in enumerate((-40, -13, 14, 42)):
        u = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a))])
        L = (3.3, 3.9, 3.9, 3.3)[i]
        z = -drop(i)
        q = lambda r, h: P(u[0] * r, u[1] * r, h)  # noqa: E731,B023
        ops.append(("add", cord([q(0.9, 0.1), q(L * 0.62, 0.65), q(L, z * 0.5 + 0.15)], [0.95, 0.92, 0.75]), 0.2))
        ops.append(("add", Ellipsoid(q(L * 0.62, 0.95), (0.72, 0.72, 0.55), R), 0.15))
        ops.append(("add", cord([q(L - 0.2, z * 0.5 + 0.3), q(L + 1.2, z * 0.5 + 0.35), q(L + 2.1, z)], [0.62, 0.52, rf(0.28)]), 0.06))
    ops.append(("add", cord([P(1.4 * (1 if yaw < 0 else -1), 0.8, 0.1), P(2.7 * (1 if yaw < 0 else -1), 0.2, 0.1), P(3.1 * (1 if yaw < 0 else -1), -0.7, -0.8)], [0.7, 0.55, rf(0.3)]), 0.15))
    return ops


def leg_ops(pts, rs, H):
    pts = [np.asarray(p, float) + (0, 0, H) for p in pts]
    leg = Bronze([(*p, a, a * 1.05, a) for p, a in zip(pts, rs)], (0, 0.4, 1.0), config.fdm_pick(11, 8), config.fdm_pick(0.3, 0.32), scales=True)
    ops = [("add", leg, 0.7)]
    e, rf = pts[2], config.r_feature
    out = _n((np.sign(e[0]), 1.4, 0.5))
    for k, (dz, L) in enumerate(((0.9, 3.0), (-0.8, 3.4), (-2.3, 2.6))):  # flame-shaped locks at the elbow
        q = e + (0, 0.4, dz) + out * 0.9
        ops.append(("add", lock(q, out, L, 0.7, (0, 0, 1.0), out + (0, 0.2, 0.9 - 0.3 * k), t=0.45), 0.15))
    ops[1:1] = [("add", Ellipsoid(pts[0] + (0, 0, 0.3), (2.6, 3.2, 3.2)), 0.7)]
    return ops


def man_ops(H):
    """The man it is swallowing: belly down out of the maw, one hand clawing the floor, one braced."""
    Z = lambda *q: np.array([q[0], q[1], q[2] + H], float)  # noqa: E731
    rf = config.r_feature
    ops = [("add", Loft([(*Z(0.2, -5.0, 3.2), 2.5, 1.6, 2.0), (*Z(0.4, -8.6, 3.0), 2.2, 1.45, 1.7), (*Z(0.7, -11.6, 2.9), 2.6, 1.5, 1.6), (*Z(1.0, -14.0, 3.3), 2.7, 1.25, 1.4), (*Z(1.1, -15.2, 3.6), 1.7, 1.0, 1.1)], (0, 0, 1)), 0.0)]
    for i, y in enumerate((-9.2, -10.6, -12.2)):  # folds dragged toward the maw
        for s in (-1, 1):
            ops.append(("add", cord([Z(0.6 + s * 2.5, y - 1.6, 3.2), Z(0.5 + s * 1.5, y - 0.2, 4.3), Z(0.4 + s * 0.3, y + 1.4, 4.55)], [0.26, 0.34, 0.26]), 0.15))
    ops.append(("add", cord([Z(-1.8, -8.6, 3.9), Z(0.4, -8.7, 4.65), Z(2.6, -8.6, 3.9)], [0.45, 0.5, 0.45]), 0.1))  # sash
    # head, thrown up and screaming; crossed collar
    C, R = Z(1.2, -17.2, 5.3), rot_matrix(-16, 6, 10)
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, R if rr is None else R @ rr)  # noqa: E731
    ops += [("add", Cone(Z(1.1, -14.6, 3.7), P(0, 0.5, -0.8), 1.0, 0.95), 0.3),
            ("add", cord([P(-1.5, 1.4, -1.3), P(-1.1, -0.4, -2.2), P(0.5, -1.1, -2.6)], [0.4, 0.42, 0.36]), 0.1), ("add", cord([P(1.5, 1.4, -1.3), P(1.1, -0.4, -2.2), P(-0.4, -1.1, -2.7)], [0.4, 0.42, 0.36]), 0.1),
            ("add", E((0, 0.1, 0.45), (1.5, 1.7, 1.55)), 0.15), ("add", E((0, -0.65, -0.75), (1.1, 1.05, 1.3)), 0.35)]
    for s in (-1, 1):
        ops += [("sub", E((s * 0.6, -1.65, 0.2), (0.42, 0.4, 0.34)), 0.1), ("add", Sphere(P(s * 0.6, -1.3, 0.17), 0.3), 0.02), ("add", cord([P(s * 0.2, -1.65, 0.55), P(s * 0.65, -1.6, 0.85), P(s * 1.15, -1.2, 0.55)], [0.2, 0.24, 0.18]), 0.08),
                ("add", E((s * 0.75, -1.25, -0.4), (0.4, 0.35, 0.3)), 0.15), ("add", E((s * 1.45, 0.1, -0.1), (0.25, 0.4, 0.55)), 0.08)]
    ops += [("add", cord([P(0, -1.6, 0.45), P(0, -2.05, -0.2)], [0.24, 0.36]), 0.1), ("sub", E((0, -1.65, -1.05), (0.5, 0.6, 0.48)), 0.06),
            ("add", lock(P(0, -1.45, -1.75), R @ np.array([0, -0.4, -1.0]), 1.5, 0.5, R @ np.array([1.0, 0, 0]), R @ np.array([0, 0.3, -1.0]), t=0.35), 0.1)]
    for i in range(9):  # hair combed up to a topknot
        a = math.radians(-112 + 28 * i)
        q = np.array([1.45 * math.sin(a), 0.15 + 1.6 * math.cos(a), 0.95 - 0.3 * math.cos(a)])
        ops.append(("add", cord([P(*q), P(q[0] * 0.75, 0.2 + (q[1] - 0.2) * 0.75, 1.75), P(0, 0.35, 2.15)], [0.3, 0.36, 0.3]), 0.08))
    ops += [("add", Sphere(P(0, 0.35, 2.6), 0.72), 0.08), ("add", Torus(P(0, 0.35, 2.15), R[:, 2], 0.55, 0.24), 0.04), ("add", Cone(P(-1.35, 0.35, 2.55), P(1.35, 0.35, 2.75), rf(0.28)), 0.03)]
    # arms in wide sleeves, hands
    for s, sh, el, wr, hd in ((1, (3.0, -14.0, 3.4), (5.6, -16.0, 3.2), (6.1, -18.6, 1.5), (0.1, -1.0, -0.12)), (-1, (-1.0, -14.0, 3.4), (-3.6, -15.8, 2.5), (-3.3, -19.0, 1.3), (0.12, -1.0, -0.12))):
        sh, el, wr = Z(*sh), Z(*el), Z(*wr)
        f = _n(wr - el)
        ops.append(("add", cord([sh, (sh + el) / 2 + (0, 0, 0.3), el], [1.2, 1.1, 1.0]), 0.35))
        ops.append(("add", Loft([(*el, 0.95, 0.95, 0.95), (*(el + f * 1.4), 1.0, 0.95, 1.3), (*(el + f * 2.3), 1.05, 0.95, 1.6)], (0, 0, 1), cap=0.3), 0.3))
        ops.append(("add", Torus(el + f * 2.35 + (0, 0, -0.1), f, 0.98, 0.26), 0.12))
        ops.append(("add", Cone(el + f * 1.8, wr, 0.6, 0.52), 0.05))
        u = _n(hd)
        si = _n(np.cross((0, 0, 1.0), u))
        ops.append(("add", Ellipsoid(wr + u * 0.7 - (0, 0, 0.15), (0.8, 0.85, 0.42), np.stack([si, u, np.cross(si, u)], 1)), 0.15))
        for k in (-1.5, -0.5, 0.5, 1.5):
            a = wr + u * 1.2 + si * k * 0.42
            ops.append(("add", cord([a, a + u * 0.7 + si * k * 0.18 + (0, 0, 0.25), a + u * 1.35 + si * k * 0.28 - (0, 0, 0.75)], [rf(0.3), rf(0.3), rf(0.27)]), 0.04))
    return ops


def bone(c, a, L):
    d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
    n = np.array([-d[1], d[0], 0.0])
    r = config.r_haft(0.45)
    c = np.asarray(c, float)
    ops = [("add", Cone(c - d * L / 2, c + d * L / 2, r), 0.0)]
    return ops + [("add", Sphere(c + d * e * L / 2 + n * o * 0.42, r + 0.1), 0.12) for e in (-1, 1) for o in (-1, 1)]


def ding_ops(c, ax):
    """Tripod cauldron on its side, its mouth along ax; spirals and flanges in a band round the bowl."""
    u, v, w = frame(ax)
    M = np.stack([u, v, w], 1)
    P = lambda *q: c + M @ np.asarray(q, float)  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", Ellipsoid(P(0, 0, 0), (3.9, 3.9, 3.7), M), 0.0), ("add", Cyl(P(0, 0, -0.2), P(0, 0, 1.9), 3.95, 3.95), 0.3), ("sub", Box(P(0, 0, 4.1), (5.0, 5.0, 2.0), 0.0, M), 0.05),
           ("add", Torus(P(0, 0, 1.95), w, 3.95, fp(0.42, 0.55)), 0.1), ("sub", Ellipsoid(P(0, 0, 1.2), fp((3.2, 3.2, 3.6), (2.9, 2.9, 3.3)), M), 0.1), ("add", Torus(P(0, 0, -1.1), w, 3.75, fp(0.24, 0.32)), 0.08)]
    for i in range(6):  # flanges and eye bosses of a small mask band
        a = math.pi * i / 3 + 0.3
        ops.append(("add", Box(P(3.95 * math.cos(a), 3.95 * math.sin(a), 0.4), (0.5, fp(0.3, 0.52), 1.1), 0.1, M @ rot_matrix(0, 0, math.degrees(a))), 0.05))
        for da in (-0.27, 0.27):
            ops.append(("add", Sphere(P(3.9 * math.cos(a + da), 3.9 * math.sin(a + da), 0.6), fp(0.45, 0.6)), 0.05))
    for s in (-1, 1):  # upright loop handles
        q = [P(s * 3.9, t * 1.15, z) for t, z in ((-1, 1.8), (-1, 3.4), (0, 4.0), (1, 3.4), (1, 1.8))]
        ops.append(("add", cord(q, [config.r_haft(0.5)] * 5), 0.08))
    for i in range(3):  # legs, swelling at the hip and foot
        a = 2 * math.pi * i / 3 + 0.5
        o = np.array([math.cos(a), math.sin(a)])
        ops.append(("add", cord([P(*(o * 2.3), -3.0), P(*(o * 2.8), -3.8), P(*(o * 2.8), -5.2), P(*(o * 2.9), -6.2)], [1.15, 0.8, 0.66, 0.85]), 0.25))
    return ops


def gu_ops(c):
    """Standing wine beaker: trumpet mouth, flanged knop, spreading foot."""
    c = np.asarray(c, float)
    z = lambda h: c + (0, 0, h)  # noqa: E731
    prof = [(0.0, 1.45), (0.8, 1.2), (1.9, 0.85), (2.6, 0.95), (3.3, 0.82), (4.6, 1.05), (5.8, 1.6), (6.5, 2.1)]
    ops = [("add", Cyl(z(h0), z(h1), r0, r1), 0.12) for (h0, r0), (h1, r1) in zip(prof, prof[1:])]
    ops += [("sub", Cone(z(5.2), z(7.4), 0.25, config.fdm_pick(1.95, 1.5)), 0.05), ("add", Torus(z(2.6), (0, 0, 1.0), 0.9, 0.3), 0.08)]
    for i in range(4):
        a = math.pi * i / 2 + 0.4
        ops.append(("add", Box(z(2.6) + (math.cos(a) * 1.1, math.sin(a) * 1.1, 0), (0.45, config.fdm_pick(0.3, 0.52), 0.65), 0.1, rot_matrix(0, 0, math.degrees(a))), 0.05))
    return ops


def bell_ops(c, M):
    """Bronze bell (zhong), almond in section, with rows of bosses and a shank; its axis along local z."""
    P = lambda *q: c + M @ np.asarray(q, float)  # noqa: E731
    fp = config.fdm_pick
    body = Loft([(*P(0, 0, z), a, b, b) for z, a, b in ((-3.4, 2.9, 2.2), (-1.0, 2.6, 2.0), (1.4, 2.3, 1.8), (3.0, 2.0, 1.55))], M[:, 1], cap=0.25)
    ops = [("add", body, 0.0), ("sub", Ellipsoid(P(0, 0, -4.2), fp((2.2, 1.55, 3.6), (1.85, 1.2, 3.2)), M), 0.05),
           ("add", Cone(P(0, 0, 3.0), P(0, 0, 6.0), 0.75, 0.6), 0.15), ("add", Torus(P(0, 0, 4.4), M[:, 2], 0.75, 0.3), 0.06), ("add", Sphere(P(0, 0, 6.0), 0.78), 0.08)]
    for f in (-1, 1):
        for z, w in ((0.2, 1.0), (1.5, 0.9), (2.7, 0.8)):
            for x in (-1.45, -0.72, 0.72, 1.45):
                yy = 1.86 - 0.12 * z
                y = yy * math.sqrt(max(0.05, 1 - (x * w / 2.45) ** 2))
                ops.append(("add", Cone(P(x * w, f * (y - 0.2), z), P(x * w * 1.05, f * (y + 0.35), z), fp(0.32, 0.42), fp(0.3, 0.4)), 0.04))
        ops.append(("add", cord([P(x, f * 1.98 * math.sqrt(1 - (x / 2.62) ** 2), -0.75) for x in np.linspace(-2.3, 2.3, 7)], [fp(0.24, 0.32)] * 7), 0.05))
    return ops


def props(H):
    Z = lambda *q: np.array([q[0], q[1], q[2] + H], float)  # noqa: E731
    ops = ding_ops(Z(-13.6, -11.4, 3.9), _n((0.62, -0.78, -0.10)))
    # meat, bones and grain spilled from the ding
    ops += [("add", Ellipsoid(Z(-10.6, -15.0, 1.2), (1.9, 1.4, 1.3), rot_matrix(0, 0, 40)), 0.2), ("add", Ellipsoid(Z(-9.6, -13.2, 1.0), (1.3, 1.1, 1.0)), 0.2)]
    ops += [("add", cord([Z(-10.0, -15.6, 1.3), Z(-7.4, -17.8, 1.0)], [0.6, 0.52]), 0.1), ("add", Sphere(Z(-7.0, -17.7, 1.0), 0.72), 0.1), ("add", Sphere(Z(-7.6, -18.4, 0.95), 0.7), 0.1)]
    for x, y, a, L in ((-12.2, -18.4, 25, 3.0), (-8.4, -20.8, -30, 2.8), (19.6, 2.8, 100, 3.0), (-20.4, 1.0, 80, 3.0)):
        ops += bone(Z(x, y, 0.45), a, L)
    # dagger-axe (ge) dropped to the man's left
    a, d = Z(12.6, -19.0, 0.65), _n((0.45, 0.9, 0.0))
    n = np.array([-d[1], d[0], 0.0])
    ops.append(("add", Cone(a - d * 1.2, a + d * 10.5, config.r_haft(0.5)), 0.0))
    b = a - d * 0.1
    t = config.fdm_pick(0.36, 0.55)
    ops.append(("add", Loft([(*(b - n * 1.6), t, 0.65, 0.65), (*b, t, 0.95, 0.95), (*(b + n * 2.2), t, 0.72, 0.72), (*(b + n * 3.8), t, 0.4, 0.4)], d, blade=True), 0.05))
    for q in (0.9, 1.5, 2.1):
        ops.append(("add", Torus(a + d * q, d, config.r_haft(0.5), 0.2), 0.04))
    # altar: two courses of dressed stone with a moulding
    for (x, y, z, w, h, k) in ((15.0, 13.4, 0.8, 4.4, 1.2, 0.18), (15.0, 13.4, 3.4, 3.4, 1.6, 0.15), (15.0, 13.4, 5.4, 4.0, 0.6, 0.18)):
        ops.append(("add", Box(Z(x, y, z), (w, w * 0.82, h), k, rot_matrix(0, 0, -42)), 0.05))
    M = rot_matrix(0, 0, -42)
    for f, half in ((0, 3.4), (1, 2.8), (2, 3.4), (3, 2.8)):  # a spiral on each face of the die
        N = M @ rot_matrix(0, 0, 90 * f)
        dist = (2.8, 3.4)[f % 2]
        for sx in (-1, 1):
            q = [Z(15.0, 13.4, 3.4) + N @ np.array([sx * (half * 0.48 + half * 0.8 * p[0]), -dist, 2.3 * p[1]]) for p in config.fdm_pick(SPIRAL, SPIRAL_FDM)]
            ops += [("add", Cone(p0, p1, config.fdm_pick(0.2, 0.3)), 0.02) for p0, p1 in zip(q, q[1:])]
    ops += gu_ops(Z(15.6, 13.6, 5.9))
    ops += [("add", Ellipsoid(Z(12.9, 14.6, 6.4), (0.9, 0.9, 0.7)), 0.1), ("add", Ellipsoid(Z(14.2, 11.4, 6.4), (0.9, 0.85, 0.7)), 0.1)]
    ops += bell_ops(Z(-14.6, 12.8, 2.0), np.stack([_n((0.62, 0.78, 0.0)), np.array([0, 0, 1.0]), _n((0.78, -0.62, 0.0))], 1))
    return ops


def build(seed=6161):
    global TOP
    D = META["diam"]
    _, H, _ = base_dims(D)
    f = Field((-24.4, -24.4, H - 0.9), (24.4, 24.4, H + 30.5), config.vox(config.fdm_pick(0.125, 0.128)))
    f.apply_ops(props(H))
    C, R = np.array([0.0, 0.6, H]), rot_matrix(0, 0, 6)
    mass, det, skull = head_ops(C, R)
    head = Field((-24.4, -24.4, H - 0.9), (24.4, 24.4, H + 30.5), f.h)
    head.apply_ops(mass)
    left = [(7.0, 0.6, 7.6), (11.6, 2.4, 9.0), (15.4, 1.6, 7.8), (16.4, -2.6, 4.6), (16.2, -6.2, 1.9)]
    right = [(-7.0, 1.2, 7.8), (-11.4, 3.4, 10.4), (-15.2, 2.0, 11.6), (-15.6, -3.4, 10.4), (-14.8, -8.2, 8.6)]
    legs = leg_ops(left, [2.9, 2.6, 2.3, 1.75, 1.45], H) + leg_ops(right, [2.9, 2.6, 2.3, 1.75, 1.45], H)
    legs += paw_ops((16.2, -7.4, H + 1.35), 8, lambda i: 1.25) + paw_ops((-14.4, -9.6, H + 8.3), 12, lambda i: (2.6, 1.7, 1.7, 2.6)[i])
    head.apply_ops(legs)
    head.apply_ops(mane_ops(skull, R) + stump_ops(C, R) + det)
    f.d = np.minimum(f.d, head.d)
    del head
    f.apply_ops(man_ops(H))
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - 23.8, f.d.shape)).astype(np.float32)
    f.fill_voids()
    TOP = 18.4
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = no_specks(base + m, n=400)
    parts = out.decompose()
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Crown of the head above the base top (flanges and horns excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/taotie.py",
#  "items": [
#   {"id": "detail:taotie", "name": "Taotie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/taotie.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["temple"],
#     "features": ["bodiless head", "bronze", "central flange", "fangs", "half-swallowed victim", "no lower jaw", "raised eyes", "thunder pattern", "torn neck", "volute horns"],
#     "gear": ["bell", "dagger-axe", "ding", "wine beaker"],
#     "origin": ["chinese"],
#     "pose": ["dragging itself forward on two forelegs, swallowing a man"],
#     "race": ["taotie"],
#     "role": ["devourer"],
#     "weapons": ["bite", "claws", "horns"]}}
#  ]}
# ///
