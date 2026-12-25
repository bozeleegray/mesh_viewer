"""Lindworm, Large, 50 mm base: the wingless serpent-dragon of Norse and Germanic folklore, which lives deep in
the forest and broods over a treasure that grows as it grows. Swedish accounts give it a mane down the neck, eyes
like saucers, a forked tongue and a mouth full of white teeth. It lies in a ring round its hoard, climbs the back of
an old runestone and leans out over the top, its only two feet hooked over the stone's shoulders.

Detail pass (modelled from scratch; it was a Young Dragon's head and claws on a thin tube):
- Body: one form (`Hide`) from the skull over the stone and once round the base to a raised tail, with lapped scales
  that follow it, broad belly scutes, a mane of locks down the neck and hooked spines from there to the tail.
- Head: long jaws open on two full rows of teeth, ringed saucer eyes with slit pupils under heavy brows, a curled
  nose, short ringed horns, jowl spines and a forked tongue.
- Runestone: a rune serpent like those on the Swedish stones, its head and tail knotted in the middle. The band reads
  "raistu stain þinsi" ("raised this stone") in younger futhark.
- Hoard: a mound of coins with an iron-bound chest, a sword driven into it, a goblet, a crown, arm rings, a round
  shield and the helmeted skull of the last man who came for it.

Base (earth): forest floor with mossy stones and toadstools.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Prim, Sphere, frame, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.chuul import Cyl
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus, mushroom_ops
from detailed.loft import Loft, curve, lock, no_specks
from detailed.loft import cord as _cord
from detailed.mushhushshu import Swept, scale_height

META = {"name": "Lindworm", "diam": 50.0, "size": "L", "height": 36.0, "color": (86, 104, 70)}
TAGS = {"category": "monster", "race": "lindworm", "creature_type": "dragon", "role": "hoard guardian",
        "weapons": ["bite", "claws"], "gear": ["treasure hoard", "runestone"], "armor": "scale",
        "features": ["two legs", "wingless", "serpent body", "mane", "saucer eyes", "forked tongue", "horns", "back spines",
                     "runestone", "coins", "treasure chest", "goblet", "crown"],
        "pose": "coiled round its hoard and leaning out over a runestone, jaws open"}
TOP = None

# centreline from the nape to the tail tip (above the base top) and radius
BODY = [(0.6, -6.6, 34.4, 2.1), (0.4, -3.2, 35.0, 2.3), (0.0, -0.7, 32.6, 2.6), (0.0, -0.9, 29.2, 3.1), (0.0, 1.3, 26.4, 3.6),
        (0.0, 5.6, 25.0, 3.7), (-0.5, 9.8, 21.4, 3.6), (-0.4, 11.2, 15.5, 3.45), (1.6, 12.2, 9.4, 3.3), (6.6, 12.9, 4.9, 3.2),
        (13.0, 10.2, 3.0, 3.05), (17.4, 2.5, 2.7, 2.9), (17.1, -6.5, 2.55, 2.75), (11.6, -14.2, 2.4, 2.6), (2.0, -18.0, 2.2, 2.4),
        (-8.0, -16.5, 2.0, 2.2), (-15.4, -10.0, 1.8, 2.0), (-18.6, -1.0, 1.65, 1.8), (-17.4, 7.5, 1.45, 1.6), (-13.0, 14.2, 1.3, 1.4),
        (-7.4, 18.2, 1.7, 1.2), (-3.0, 19.4, 4.0, 1.0), (-1.9, 19.0, 7.2, 0.85), (-3.6, 18.8, 9.4, 0.62)]
STONE_Y, STONE_T, STONE_W, STONE_Z, STONE_TOP = 3.3, 2.5, 7.9, 14.0, 22.0  # middle, half thickness, half width, spring of the arch, top
MOUND, MOUND_R = np.array([0.0, -7.2]), np.array([12.0, 7.8, 4.7])
# younger futhark, strokes in a unit cell (width, height)
RUNES = {"r": [[(0, 0), (0, 1), (0.6, 0.76), (0, 0.5), (0.6, 0)]], "a": [[(0.3, 0), (0.3, 1)], [(0, 0.66), (0.6, 0.4)]],
         "i": [[(0.3, 0), (0.3, 1)]], "s": [[(0, 1), (0, 0.45), (0.5, 0.62), (0.5, 0)]], "t": [[(0.35, 0), (0.35, 1), (0, 0.66)], [(0.35, 1), (0.7, 0.66)]],
         "u": [[(0, 0), (0, 1), (0.6, 0.6), (0.6, 0)]], "n": [[(0.3, 0), (0.3, 1)], [(0, 0.4), (0.6, 0.66)]], "þ": [[(0, 0), (0, 1)], [(0, 0.82), (0.5, 0.52), (0, 0.24)]],
         ":": [[(0.3, 0.25), (0.3, 0.3)], [(0.3, 0.7), (0.3, 0.75)]]}
TEXT = "raistu:stain:þinsi"


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord(pts, [config.fdm_pick(r, max(r, 0.55)) for r in rs])


class Hide(Swept):
    """The body with lapped scales and belly scutes in its surface."""

    def __init__(self, rows, hint, n_round, scutes=True):
        super().__init__(rows, (0, 0, 1.0))
        U = np.array([hint(p) for p in self.c])
        U = U - (U * self.T).sum(1)[:, None] * self.T
        self.U = U / np.linalg.norm(U, axis=1)[:, None]
        self.S = np.cross(self.T, self.U)
        self.n_round, self.scutes, self.pad = n_round, scutes, 0.4

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d, j, th = self.coords(P)
        near = np.abs(d) < 1.2
        j, th = j[near], th[near]
        r = self.r[j].mean(1)
        t = self.t[j] + ((P[near] - self.c[j]) * self.T[j]).sum(1) / r
        belly = _smoothstep(math.radians(122), math.radians(134), np.abs(th)) if self.scutes else np.zeros(len(j))
        amp = np.clip(0.115 * r, 0.16, 0.34) * config.fdm_pick(1.0, 1.1)
        d[near] -= amp * (scale_height(t, th, self.n_round, belly) - 0.4)
        return d.reshape(X.shape)

    def at(self, s):
        return int(np.argmin(np.abs(self.s - s)))

    def skin(self, i, a, out=0.0):
        """Surface point and normal at sample i, a degrees round from the back."""
        a = math.radians(a)
        o = self.S[i] * math.sin(a) + self.U[i] * math.cos(a)
        return self.c[i] + o * (self.r[i, 0] + out), o


class Part(Prim):
    """A stretch of a Swept form, so that each window holds only the points near it."""

    def __init__(self, p, i0, i1):
        self.p, self.i0, self.i1, self.pad = p, i0, i1, 0.5

    def bbox(self):
        c, m = self.p.c[self.i0:self.i1], self.p.r[self.i0:self.i1].max(1)[:, None]
        return (c - m).min(0), (c + m).max(0)

    def __call__(self, X, Y, Z):
        return self.p(X, Y, Z)


def back_hint(H):
    def hint(p):
        w = _smoothstep(H + 5.0, H + 11.0, np.array(p[2]))
        if p[0] < -1.0 and p[1] > 15:  # raised tail
            w = _smoothstep(H + 3.0, H + 6.0, np.array(p[2]))
        return (1 - w) * np.array([0, 0, 1.0]) + w * np.array([0, 1.0, 0.45])
    return hint


def head_ops(C, R):
    """Head in its own frame (faces -Y). Returns (masses, details)."""
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, R if rr is None else R @ rr)  # noqa: E731
    rf, fp = config.r_feature, config.fdm_pick
    up = [(4.0, -0.3, 2.3, 2.3, 2.2), (1.6, 0.5, 3.1, 2.4, 2.2), (-1.4, 0.6, 3.1, 2.1, 1.5), (-4.4, 0.1, 2.35, 1.6, 1.1), (-7.4, -0.1, 1.95, 1.35, 0.95), (-9.6, 0.1, 1.75, 1.35, 0.9), (-10.8, 0.2, 1.3, 1.05, 0.8)]
    lo = [(2.6, -1.7, 2.3, 1.1, 1.4), (-0.6, -2.1, 2.4, 0.7, 1.25), (-4.0, -2.1, 1.9, 0.55, 1.05), (-7.2, -2.0, 1.55, 0.5, 0.95), (-9.2, -1.7, 1.15, 0.5, 0.85)]
    hinge, Rj = np.array([0, 1.6, -1.4]), rot_matrix(31, 0, 0)
    J = lambda *q: P(*(hinge + Rj @ (np.asarray(q, float) - hinge)))  # noqa: E731
    U, D = R @ np.array([0, 0, 1.0]), R @ Rj @ np.array([0, 0, 1.0])
    b = [("add", Swept([(*P(0, y, z), a, h, d) for y, z, a, h, d in up], U), 1.0), ("add", Swept([(*J(0, y, z), a, h, d) for y, z, a, h, d in lo], D), 0.35)]
    d = []
    wid = lambda rows, y: np.interp(-y, [-q[0] for q in rows], [q[2] for q in rows])  # noqa: E731
    for s in (-1, 1):
        b += [("add", E((s * 2.2, 1.7, -0.9), (1.3, 1.9, 1.7), rot_matrix(20, 0, s * 8)), 0.7),  # jaw muscle
              ("add", E((s * 1.9, -5.2, 0.35), (0.7, 2.7, 0.7), rot_matrix(4, 0, s * 9)), 0.5),  # cheekbone running down the snout
              ("add", E((s * 0.95, -9.9, 1.0), (0.75, 0.95, 0.7)), 0.35)]
        d.append(("add", cord([J(s * 2.5, 1.2, -1.2), P(s * 2.6, 0.4, -1.7), P(s * 2.2, 0.5, -2.6), J(s * 2.2, -0.8, -1.7)], [0.5, 0.42, 0.42, 0.45]), 0.35))  # stretched corner of the mouth
        # curled nose and nostril
        d.append(("add", cord([P(s * 0.5, -7.6, 1.3), P(s * 0.8, -9.3, 1.75), P(s * 1.0, -10.7, 1.55), P(s * 1.45, -11.1, 0.7), P(s * 1.65, -10.2, 0.45)], [0.3, 0.48, 0.52, 0.45, 0.34]), 0.2))
        d.append(("sub", E((s * 1.1, -10.75, 0.95), (0.4, 0.55, 0.33)), 0.08))
        # lips, then the teeth in them
        for f, rows, z, k in ((P, up, -0.75, 1), (J, lo, -1.55, -1)):
            ys = np.linspace(0.2, -9.8 if k > 0 else -8.6, 7)
            d.append(("add", cord([f(s * 0.93 * wid(rows, y), y, z + 0.1 * math.sin(y * 1.3)) for y in ys], [0.42] * 7), 0.15))
            y, i = (-10.2 if k > 0 else -8.7), 0
            while y < -1.0:
                L = (1.9 if i == 1 else 1.55 if i in (0, 5) else 1.0 + 0.22 * (i % 2)) * (1 if k > 0 else 0.9)
                x = s * (0.86 * wid(rows, y) - 0.05)
                r = 0.42 if L > 1.5 else 0.34
                d.append(("add", _cord([f(x, y, z), f(x * 1.03, y - 0.1, z - k * L * 0.6), f(x * 0.97, y + 0.22, z - k * L)], [r, r * 0.86, rf(0.2)] if not config.FDM else [0.55, 0.52, 0.47]), 0.05))
                y += fp(1.0, 1.5) * (1.15 if L > 1.5 else 1.0)
                i += 1
        # saucer eye: a ball in a raised ring, slit pupil, under a heavy brow
        e, look = np.array([s * 2.35, -2.1, 1.55]), _n((s * 1.0, -0.62, 0.14))
        u, v, w = frame(look)
        M = R @ np.stack([u, v, w], 1)
        d += [("sub", Sphere(P(*(e + look * 0.75)), 1.3), 0.2), ("add", Sphere(P(*e), 1.32), 0.03), ("add", Torus(P(*(e + look * 0.72)), R @ look, 1.25, fp(0.3, 0.36)), 0.08),
              ("sub", Ellipsoid(P(*(e + look * 1.35)), (0.27, 0.86, 0.5), M), 0.05)]
        d.append(("add", cord([P(s * 1.0, -4.6, 1.5), P(s * 1.75, -3.6, 2.6), P(s * 2.6, -1.9, 3.15), P(s * 3.2, 0.0, 2.8), P(s * 3.7, 1.5, 2.6)], [0.4, 0.66, 0.74, 0.6, rf(0.3)]), 0.25))
        # ringed horns, swept back
        hp = [(s * 1.6, 1.0, 2.4), (s * 2.3, 2.8, 4.3), (s * 2.9, 5.4, 5.6), (s * 3.0, 8.0, 5.9), (s * 2.6, 10.0, 6.7)]
        h = curve([(*P(*q), r) for q, r in zip(hp, (1.05, 0.95, 0.78, 0.58, rf(0.32)))], 16)
        d.append(("add", cord(h[:, :3], h[:, 3]), 0.35))
        for i in range(3, 13, fp(1, 2)):
            d.append(("add", Torus(h[i, :3], _n(h[i + 1, :3] - h[i - 1, :3]), h[i, 3] * 0.95, fp(0.2, 0.28)), 0.08))
        # jowl spines
        for y, z, L, up_ in ((2.6, 0.6, 3.4, 0.35), (2.7, -0.7, 3.9, 0.0), (2.5, -2.0, 3.3, -0.35), (1.7, -3.0, 2.5, -0.6)):
            a = np.array([s * 2.5, y, z])
            v = _n((s * 0.75, 0.9, up_))
            d.append(("add", cord([P(*a), P(*(a + v * L * 0.55 + (0, 0, -0.15))), P(*(a + v * L + (0, 0.3, 0.25)))], [0.62, 0.5, rf(0.28)]), 0.25))
        d.append(("add", cord([J(s * 0.8, -7.8, -2.6), J(s * 0.9, -7.7, -3.7), J(s * 0.7, -7.0, -4.8)], [0.42, 0.38, rf(0.28)]), 0.15))  # chin barbels
    for y, z in ((-8.4, 1.35), (-7.1, 1.4), (-5.8, 1.62), (-4.5, 1.9)):  # bosses along the nose
        d.append(("add", E((0, y, z), (0.62, 0.6, 0.45)), 0.12))
    # tongue, up out of the throat and forked
    tg = [J(0, 0.4, -1.3), J(0, -3.0, -1.0), J(0, -6.6, -0.55), J(0.2, -9.6, -0.5), J(0.4, -11.6, -1.3)]
    d.append(("add", Loft([(*p, a, c, c) for p, a, c in zip(tg, (0.9, 0.95, 0.8, 0.62, 0.55), fp((0.45, 0.45, 0.42, 0.4, 0.36), (0.55,) * 5))], D), 0.12))
    for s in (-1, 1):
        d.append(("add", cord([tg[4], J(0.4 + s * 0.75, -12.8, -1.7), J(0.4 + s * 1.7, -13.7, -1.2)], [rf(0.38), rf(0.34), rf(0.3)]), 0.1))
    return b, d


def mane_ops(body, C, R):
    """Locks down the back of the neck, from the crown to the shoulders."""
    rng = np.random.default_rng(8)
    ops = []
    rows = config.fdm_pick((-62, -37, -12, 14, 39, 64), (-56, -20, 18, 56))
    for s0 in np.arange(0.4, 14.5, config.fdm_pick(1.75, 2.2)):
        for a in rows:
            i = body.at(s0 + rng.uniform(-0.5, 0.5))
            p, o = body.skin(i, a + rng.uniform(-6, 6), -0.35)
            T = body.T[i]
            L = (4.6 - 0.05 * s0) * rng.uniform(0.85, 1.2) * (1.12 if abs(a) < 20 else 0.95)
            ops.append(("add", lock(p, o * 0.85 + T * 0.75, L, 0.72, np.cross(T, o), T + o * 0.12 + np.array([0, 0.25, -0.35]), t=0.42, wob=rng.uniform(-0.16, 0.16)), 0.12))
    return ops


def spine_ops(body):
    """Hooked blades along the back from the shoulders to the tail."""
    ops, s, L_ = [], 15.6, body.s[-1]
    tf = config.fdm_pick(0.4, 0.56)
    while s < L_ - 2.5:
        i = body.at(s)
        r, T, U = body.r[i, 0], body.T[i], body.U[i]
        h = 0.6 + 0.5 * r
        w = 0.36 * r + 0.25
        q = body.c[i] + U * (r - 0.3)
        ops.append(("add", Loft([(*q, tf, w, w), (*(q + U * h * 0.55 + T * 0.1 * h), tf, w * 0.85, w * 0.85), (*(q + U * h + T * 0.55 * h), tf, max(tf, w * 0.5), max(tf, w * 0.5)), (*(q + U * h * 1.15 + T * 1.1 * h), tf * 0.95, tf, tf)], T, blade=True, n=9), 0.1))
        s += 0.78 * r + 0.6
    return ops


def foot_ops(c, u, n, s):
    """Three clawed toes and a thumb; c: palm, u: where the toes point, n: normal of the back of the foot."""
    u = _n(u)
    n = _n(np.asarray(n, float) - (np.asarray(n, float) @ u) * u)
    v = np.cross(n, u)
    ops = [("add", Ellipsoid(c, (1.6, 1.5, 0.95), np.stack([v, u, n], 1)), 0.45)]
    for a, L in ((-34, 2.8), (0, 3.2), (34, 2.8)):
        d = u * math.cos(math.radians(a)) + v * math.sin(math.radians(a))
        k, t = c + d * L * 0.62 + n * 0.5, c + d * L - n * 0.15
        ops += [("add", cord([c + d * 0.6 + n * 0.1, k, t], [0.8, 0.78, 0.62]), 0.18), ("add", Sphere(k + n * 0.2, 0.68), 0.15),
                ("add", cord([t + n * 0.15, t + d * 1.0 + n * 0.1, t + d * 1.8 - n * 0.75], [0.52, 0.44, config.r_feature(0.28)]), 0.05)]
    ops.append(("add", cord([c - u * 0.5 - v * s * 0.8, c - u * 0.4 - v * s * 2.0 + n * 0.1, c + u * 0.4 - v * s * 2.6 - n * 0.5], [0.66, 0.52, config.r_feature(0.28)]), 0.15))
    return ops


def leg_ops(s, H):
    Z = lambda *q: np.array([s * q[0], q[1], q[2] + H], float)  # noqa: E731
    pts = [Z(2.4, 1.2, 26.6), Z(5.8, 3.0, 28.0), Z(8.6, 4.2, 26.6), Z(8.0, 2.8, 23.8), Z(6.7, 1.7, 21.0)]
    leg = Hide([(*p, r, r * 1.08, r) for p, r in zip(pts, (2.4, 2.1, 1.65, 1.35, 1.15))], lambda p: np.array([s * 0.5, 0.75, 0.6]), config.fdm_pick(12, 9), scutes=False)
    ops = [("add", leg, 0.8), ("add", Ellipsoid(Z(3.0, 1.4, 27.0), (2.1, 2.5, 2.6)), 0.9)]
    for dz, L in ((0.7, 2.6), (-0.5, 3.0), (-1.8, 2.2)):  # spurs behind the elbow
        q = Z(8.9, 4.7, 26.3 + dz)
        ops.append(("add", cord([q, q + (s * 0.5, L * 0.6, 0.0), q + (s * 0.6, L, 0.5)], [0.62, 0.48, config.r_feature(0.28)]), 0.2))
    return ops + foot_ops(Z(6.1, 1.0, 20.1), (s * 0.12, -0.55, -0.85), (s * 0.5, -0.65, 0.45), s)


def groove(f, pts, r, face):
    """Line of round-bottomed grooves cut into the face of the stone through (x, z) points."""
    for (x0, z0), (x1, z1) in zip(pts, pts[1:]):
        f.append(("sub", Cone((x0, face, z0), (x1, face, z1), r), 0.02))


def stone_ops(H):
    """The runestone with its serpent band."""
    n1, n2 = Noise3(3.2, 41), Noise3(0.9, 42)

    def slab(X, Y, Z):
        z = Z - H
        e = np.sqrt((X / STONE_W) ** 2 + (np.maximum(z - STONE_Z, 0) / (STONE_TOP - STONE_Z)) ** 2)
        d = smax((e - 1) * 7.9, np.abs(Y - STONE_Y) - STONE_T, 1.3)
        side = np.maximum(_smoothstep(0.86, 1.0, e), _smoothstep(STONE_Y - 0.5, STONE_Y + 1.5, Y))  # only the carved face is dressed
        return d + side * (0.45 * n1(X, Y, Z) + 0.16 * n2(X, Y, Z))

    ops = [("add", Func(slab, (-8.8, STONE_Y - 3.4, H - 1.0), (8.8, STONE_Y + 3.4, H + 22.8)), 0.0)]
    face = STONE_Y - STONE_T
    g = config.fdm_pick(0.27, 0.36)
    hw = 1.12  # half width of the band
    line = curve([(-1.6, 5.4), (-4.2, 5.0), (-5.8, 7.4), (-5.9, 11.0), (-5.6, 14.6), (-3.9, 17.6), (0.0, 19.0), (3.9, 17.6), (5.6, 14.6), (5.9, 11.0), (5.8, 7.4), (4.2, 5.0), (1.6, 5.4)], 70)
    T = np.gradient(line, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    N = np.stack([-T[:, 1], T[:, 0]], 1)  # to the outside of the loop
    up = lambda q: [(x, z + H) for x, z in q]  # noqa: E731
    for k in (-hw, hw):
        groove(ops, up(line + N * k), g, face)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    if config.FDM:
        text = TEXT.replace(":", "")
    else:
        text = TEXT
    pitch = (s[-1] - 3.0) / len(text)
    for i, ch in enumerate(text):
        s0 = 1.6 + pitch * (i + 0.2)
        for stroke in RUNES[ch]:
            pts = []
            for a, b in stroke:
                q = s0 + a * 1.25
                c = np.array([np.interp(q, s, line[:, 0]), np.interp(q, s, line[:, 1])])
                m = np.array([np.interp(q, s, N[:, 0]), np.interp(q, s, N[:, 1])])
                pts.append(c + m * (b - 0.5) * 1.5)
            groove(ops, up(pts), config.fdm_pick(0.2, 0.27), face)
    # inside the loop: the serpent's head (left) and tail (right) knotted round each other
    for q in (curve([(-1.6, 6.2), (0.9, 7.4), (2.6, 9.6), (1.6, 12.0), (-0.6, 13.2), (-2.4, 14.4), (-2.0, 15.8), (-0.4, 15.9)], 26), curve([(-1.6, 4.6), (1.6, 6.0), (3.8, 9.2), (2.7, 12.8), (0.0, 14.2), (-1.2, 14.8)], 26),
              curve([(1.6, 6.3), (-0.6, 7.6), (-2.7, 9.6), (-2.3, 11.6), (-0.4, 11.6), (0.5, 10.2), (-0.4, 9.2)], 26)):
        groove(ops, up(q), g, face)
    ops.append(("sub", Sphere((-1.25, face, H + 15.2), 0.4), 0.02))
    for x, y, z, r in ((-7.4, 1.6, 0.3, 2.0), (7.6, 2.2, 0.2, 2.2), (-8.4, 4.8, 0.2, 1.8), (4.6, 6.6, 0.0, 1.8)):  # packing stones
        ops.append(("add", Displace(Ellipsoid((x, y, H + z), (r, r * 0.8, r * 0.75), rot_matrix(0, 0, x * 20)), lambda X, Y, Z: 0.22 * n1(X, Y, Z), 0.3), 0.15))
    return ops


def mound_z(x, y):
    """Height of the hoard above the base top."""
    q = ((x - MOUND[0]) / MOUND_R[0]) ** 2 + ((y - MOUND[1]) / MOUND_R[1]) ** 2
    return MOUND_R[2] * math.sqrt(max(0.0, 1.0 - q))


def chest_ops(c, M):
    """Iron-bound chest on the mound, lid thrown back, full of coins. Local frame: the front is -y."""
    P = lambda *q: c + M @ np.asarray(q, float)  # noqa: E731
    B = lambda q, e, r=0.1, rr=None: Box(P(*q), e, r, M if rr is None else M @ rr)  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", B((0, 0, 0), (3.1, 2.0, 1.6)), 0.0), ("sub", B((0, 0, 1.5), fp((2.4, 1.3, 1.0), (2.05, 1.0, 1.0))), 0.0)]
    for z in (-0.55, 0.45):  # plank seams
        for y in (-2.0, 2.0):
            ops.append(("sub", Cone(P(-3.2, y, z), P(3.2, y, z), 0.13), 0.02))
    # half-round lid, open past the vertical
    Rl = rot_matrix(-102, 0, 0)
    hinge = np.array([0, 2.0, 1.6])
    L = lambda *q: hinge + Rl @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Cyl(P(*L(-3.1, -2.0, 0)), P(*L(3.1, -2.0, 0)), 2.0, 2.0), 0.0), ("sub", B(L(0, -2.0, -1.1), (3.6, 2.4, 1.1), 0.0, Rl), 0.0),
            ("sub", Cyl(P(*L(-2.5, -2.0, 0)), P(*L(2.5, -2.0, 0)), fp(1.3, 0.9), fp(1.3, 0.9)), 0.03)]
    for x in (-2.35, 0.0, 2.35):  # iron straps
        ops += [("add", B((x, 0, -0.05), (fp(0.38, 0.5), 2.18, 1.7), 0.08), 0.0), ("sub", B((x, 0, 1.6), (0.6, fp(1.3, 1.0), 1.0)), 0.0),
                ("add", Torus(P(*L(x, -2.0, 0)), M[:, 0], 2.0, fp(0.27, 0.34)), 0.02)]
        for z in (-0.95, 0.0, 0.95):
            ops.append(("add", Sphere(P(x, -2.2, z), 0.24), 0.03))
    ops.append(("sub", B(L(0, -2.0, -1.25), (3.8, 2.6, 1.2), 0.0, Rl), 0.0))
    ops += [("add", B((0, 0, 0.6), (2.8, 1.7, 0.7)), 0.0), ("add", B((0, -2.3, 0.9), (0.62, 0.35, 0.62), 0.1), 0.03), ("sub", Sphere(P(0, -2.72, 0.85), 0.22), 0.02)]
    ops.append(("add", Ellipsoid(P(0, 0, 1.1), (2.4, 1.35, 0.95), M), 0.0))
    return ops


def coin(c, n, r):
    n = _n(n)
    u = _n(np.cross(n, (0.3, 1.0, 0.2)))
    return ("add", _FlatEllipse(c, u, np.cross(n, u), n, r, r, config.fdm_pick(0.24, 0.4)), 0.03)


def skull_ops(c, M):
    """Skull in a nasal helmet, resting on the coins; faces local -y."""
    P = lambda *q: c + M @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad: Ellipsoid(P(*q), rad, M)  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", E((0, 0, 0), (1.55, 1.8, 1.6)), 0.0), ("add", E((0, -0.95, -1.15), (1.05, 0.85, 0.95)), 0.3)]
    for s in (-1, 1):
        ops += [("sub", E((s * 0.62, -1.75, -0.3), (0.42, 0.6, 0.42)), 0.05), ("add", E((s * 1.05, -1.2, -0.8), (0.38, 0.5, 0.3)), 0.15)]
    ops += [("sub", E((0, -1.95, -0.95), (0.24, 0.4, 0.34)), 0.05), ("sub", Cone(P(-0.8, -1.75, -1.6), P(0.8, -1.75, -1.6), 0.14), 0.03)]
    ops += [("add", E((0, 0.05, 0.75), (1.85, 2.05, 1.6)), 0.0), ("add", Torus(P(0, 0.05, 0.45), M[:, 2], 1.85, fp(0.3, 0.38)), 0.05)]
    ops += [("add", cord([P(0, -1.95, 0.6), P(0, -1.6, 1.7), P(0, 0.05, 2.35), P(0, 1.7, 1.7), P(0, 2.0, 0.6)], [0.34, 0.36, 0.4, 0.36, 0.34]), 0.08), ("add", cord([P(-1.85, 0, 0.6), P(-1.35, 0, 1.75), P(0, 0.05, 2.35), P(1.35, 0, 1.75), P(1.85, 0, 0.6)], [0.3] * 5), 0.08)]
    ops.append(("add", Cone(P(0, -2.0, 0.5), P(0, -2.15, -0.75), 0.36, fp(0.32, 0.5)), 0.05))
    return ops


def hoard_ops(H, seed):
    rng = np.random.default_rng(seed)
    n1 = Noise3(1.4, seed + 1)
    rf, fp = config.r_feature, config.fdm_pick
    at = lambda x, y, dz=0.0: np.array([x, y, H + mound_z(x, y) + dz])  # noqa: E731
    g = [("add", Displace(Ellipsoid((*MOUND, H - 0.1), MOUND_R), lambda X, Y, Z: 0.18 * n1(X, Y, Z), 0.3), 0.0)]
    for _ in range(620):
        a, q = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1.1))
        x, y = MOUND[0] + math.cos(a) * MOUND_R[0] * q, MOUND[1] + math.sin(a) * MOUND_R[1] * q
        n = np.array([(x - MOUND[0]) / MOUND_R[0] ** 2 * 6, (y - MOUND[1]) / MOUND_R[1] ** 2 * 6, 1.0]) + rng.normal(0, 0.28, 3)
        g.append(coin(at(x, y, 0.12), n, rng.uniform(0.62, 0.85)))
    # chest
    M = rot_matrix(6, -5, -28)
    c = at(-6.4, -6.2, 1.0)
    g += chest_ops(c, M)
    for _ in range(26):
        q = rng.uniform((-2.2, -1.2), (2.2, 1.2))
        h = 1.1 + 0.95 * math.sqrt(max(0, 1 - (q[0] / 2.4) ** 2 - (q[1] / 1.35) ** 2))
        g.append(coin(c + M @ np.array([q[0], q[1], h]), M @ (np.array([q[0] * 0.25, q[1] * 0.4, 1.0]) + rng.normal(0, 0.25, 3)), 0.68))
    # sword driven into the mound
    a, d = at(6.8, -5.6, -0.6), _n((0.26, 0.05, 1.0))
    e = _n(np.cross(d, (0.25, -1.0, 0)))  # breadth of the blade and guard
    t = fp(0.36, 0.55)
    g.append(("add", Loft([(*(a + d * q), t, w, w) for q, w in ((0, 0.85), (3.0, 0.9), (6.2, 0.95), (8.4, 0.98))], e, blade=True), 0.0))
    g += [("add", cord([a + d * 8.5 - e * 1.9 - d * 0.1, a + d * 8.5, a + d * 8.5 + e * 1.9 - d * 0.1], [0.5, 0.58, 0.5]), 0.05), ("add", Cone(a + d * 8.6, a + d * 11.4, config.r_haft(0.52)), 0.05)]
    g += [("add", Torus(a + d * q, d, 0.52, 0.2), 0.04) for q in np.arange(9.3, 11.2, fp(0.5, 0.75))]
    for q, r in ((-0.72, 0.52), (0.0, 0.72), (0.72, 0.52)):  # lobed pommel
        g.append(("add", Sphere(a + d * (11.8 + 0.15 * (q == 0)) + e * q, r), 0.06))
    # goblet
    c, ax = at(-1.2, -11.2, -0.1), _n((-0.25, -0.3, 1.0))
    g += [("add", Cyl(c - ax * 0.2, c + ax * 0.2, 1.05, 1.0), 0.05), ("add", Cone(c, c + ax * 1.7, 0.7, rf(0.4)), 0.15), ("add", Torus(c + ax * 1.5, ax, 0.42, 0.26), 0.05),
          ("add", Ellipsoid(c + ax * 3.1, (1.25, 1.25, 1.5), np.stack(frame(ax), 1)), 0.1), ("sub", Cyl(c + ax * 3.7, c + ax * 5.6, 1.6, 1.6), 0.0),
          ("add", Torus(c + ax * 3.65, ax, 1.2, fp(0.27, 0.36)), 0.04), ("sub", Ellipsoid(c + ax * 3.7, fp((0.76, 0.76, 1.0), (0.62, 0.62, 0.9)), np.stack(frame(ax), 1)), 0.04)]
    for i in range(6):
        q = math.pi * i / 3
        u, v, _w = frame(ax)
        g.append(("add", Sphere(c + ax * 2.9 + (u * math.cos(q) + v * math.sin(q)) * 1.22, 0.32), 0.05))
    # crown
    c, ax = at(3.4, -10.6, 0.45), _n((0.3, -0.5, 1.0))
    u, v, _w = frame(ax)
    g += [("add", Torus(c, ax, 1.5, 0.42), 0.05), ("add", Torus(c + ax * 0.55, ax, 1.52, 0.33), 0.05)]
    for j in range(6):
        o = u * math.cos(j * math.pi / 3) + v * math.sin(j * math.pi / 3)
        tall = j % 2 == 0
        tip = c + o * 1.7 + ax * (2.2 if tall else 1.6)
        g += [("add", Cone(c + o * 1.5 + ax * 0.5, tip, 0.44, rf(0.3)), 0.06), ("add", Sphere(tip, 0.4 if tall else 0.3), 0.04)]
        if tall:
            g.append(("add", Sphere(c + o * 1.95 + ax * 0.25, 0.3), 0.04))
    # arm rings
    for x, y, n in ((0.6, -7.4, (0.3, -0.5, 1.0)), (4.1, -7.2, (-0.3, -0.7, 0.8))):
        c = at(x, y, 0.35)
        g.append(("add", Torus(c, _n(n), 1.25, 0.36), 0.03))
        u, v, _w = frame(n)
        g += [("add", Sphere(c + (u * math.cos(q) + v * math.sin(q)) * 1.25, 0.46), 0.05) for q in np.linspace(0, 2 * math.pi, 9)[:-1]]
    # round shield, half buried, and the skull
    c, n = at(9.6, -9.4, 0.9), _n((0.45, -0.75, 0.62))
    u, v, _w = frame(n)
    g += [("add", _FlatEllipse(c, u, v, n, 2.7, 2.7, fp(0.45, 0.55)), 0.0), ("add", Torus(c + n * 0.15, n, 2.65, fp(0.33, 0.4)), 0.04), ("add", Ellipsoid(c + n * 0.35, (0.95, 0.95, 0.95)), 0.08)]
    for k in (-1.6, -0.55, 0.55, 1.6):  # plank seams
        w = math.sqrt(2.4 ** 2 - k * k)
        g.append(("sub", Cone(c + n * 0.55 + u * k - v * w, c + n * 0.55 + u * k + v * w, 0.14), 0.02))
    g.append(("add", Ellipsoid(c + n * 0.4, (0.9, 0.9, 0.9)), 0.03))
    g += skull_ops(at(1.4, -5.0, 2.3), rot_matrix(-8, 8, 12))
    # forest floor: mossy stones, toadstools
    n2 = Noise3(0.7, seed + 2)
    for x, y, r in ((9.6, 19.0, 2.4), (12.6, 17.4, 1.6), (-9.6, 9.0, 2.4), (-11.6, 6.0, 1.5), (21.4, 6.6, 1.3)):
        g.append(("add", Displace(Ellipsoid((x, y, H + 0.2), (r, r * 0.8, r * 0.75), rot_matrix(0, 0, x * 13)), lambda X, Y, Z: 0.3 * n1(X, Y, Z) + 0.13 * n2(X, Y, Z), 0.45), 0.2))
    for x, y, sc in ((6.4, 18.8, 1.25), (5.0, 20.4, 0.9), (7.4, 21.0, 0.75), (-10.6, 11.4, 1.1), (-7.4, 11.6, 0.8), (-19.4, -11.6, 1.0), (-17.6, -14.0, 0.75), (18.8, -13.0, 0.9)):
        g += mushroom_ops(np.array([x, y, H - 0.1]), (0.05, -0.1, 1.0), s=sc)
    return g


def build(seed=2061):
    global TOP
    D = META["diam"]
    _, H, _ = base_dims(D)
    lo, hi = (-24.4, -24.4, H - 0.9), (24.4, 24.4, H + 43.5)
    f = Field(lo, hi, config.vox(config.fdm_pick(0.128, 0.13)))
    f.apply_ops(stone_ops(H) + hoard_ops(H, seed))
    body = Hide([(x, y, z + H, r, r, r * 0.97) for x, y, z, r in BODY], back_hint(H), config.fdm_pick(20, 15))
    w = Field(lo, hi, f.h)
    n = len(body.c)
    edges = np.linspace(0, n, 17).astype(int)
    w.apply_ops([("add", Part(body, a, min(b + 1, n)), 0.0) for a, b in zip(edges, edges[1:])])
    C, R = np.array([0.9, -9.6, H + 34.0]), rot_matrix(13, 0, 13)
    mass, det = head_ops(C, R)
    w.apply_ops(mass + leg_ops(-1, H) + leg_ops(1, H))
    w.apply_ops(mane_ops(body, C, R) + spine_ops(body) + det)
    TOP = 37.0
    f.d = np.minimum(f.d, w.d)
    del w
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - 23.8, f.d.shape)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01)
    base, _ = textured_base(D, "earth", seed=seed)
    out = no_specks(base + m, n=400)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Crown of the skull above the base top (horns and mane excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lindworm.py",
#  "items": [
#   {"id": "detail:lindworm", "name": "Lindworm", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/lindworm.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["forest"],
#     "features": ["back spines", "coins", "crown", "forked tongue", "goblet", "horns", "mane", "runestone", "saucer eyes", "serpent body", "treasure chest", "two legs", "wingless"],
#     "gear": ["runestone", "treasure hoard"],
#     "origin": ["germanic", "norse"],
#     "pose": ["coiled round its hoard and leaning out over a runestone, jaws open"],
#     "race": ["lindworm"],
#     "role": ["hoard guardian"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
