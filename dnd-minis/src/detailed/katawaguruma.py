"""Katawaguruma, Medium, 25 mm base: the one-wheeled cart of Japanese (Omi) folklore, a burning ox-cart wheel ridden by
a wailing woman, that rolls through the village at night. Whoever peeps out at it finds their child gone.

Second detail pass, sculpted from scratch:
- Pose: the wheel comes down hard on the shutter somebody hid behind and splits it. She rides side-saddle on the nave,
  leaning out over the lane, one foot braced on a spoke, clawing at whoever is looking; the child she has already
  taken is clutched in her other arm.
- Head: a gaunt face with hollow eyes, brows drawn up in grief and a wide open, wailing mouth with teeth; her hair
  streams back across the wheel in twisted locks and runs into the fire.
- Dress: a kimono with doubled collars, a broad obi with a cord, deep folds over the knees, and torn hems and sleeves
  that blow back with the flames.
- Wheel: a gissha wheel with a turned, iron-banded nave, squared spokes, seven felloes with open joints, iron cramps and
  nails, charred cracks along the grain, and the snapped-off stump of its axle behind.
- Fire: tongues that follow the turning rim, small ones at the front, long ones trailing.
- Base: a rutted lane with a burning track, the broken lattice shutter with the mother's poem pasted on it, a temari
  ball and a dropped straw sandal.
In FDM the spokes, strands, fingers and tongues are fewer and thicker, and the finest relief is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top;
the wheel, the rider and the fire are placed in the wheel's own frame (x along the lane, trailing side positive;
-y out of the wheel's face; origin at the nave).
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _folded

META = {"name": "Katawaguruma", "diam": 25.0, "size": "M", "height": 23.0, "color": (150, 84, 52)}
TAGS = {"category": "monster", "race": "katawaguruma", "creature_type": "undead", "role": "burning wheel",
        "weapons": [], "gear": ["cartwheel", "swaddled child", "broken shutter", "temari ball", "straw sandal"], "armor": "none",
        "features": ["flaming wheel", "wailing woman", "streaming hair", "kimono", "claws"],
        "pose": "riding side-saddle on the nave of a burning wheel, clawing at the viewer, a stolen child in her arm"}
HEAD_TOP = None
A = np.array
WR = 8.6  # outer radius of the wheel
RW = rot_matrix(-5, 0, 24)
W = Local((-0.7, 2.2, 9.0), RW)
TORSO = Local(W.p((-0.5, -4.0, 5.9)), RW @ rot_matrix(20, -12, -14))
HEAD = Local(W.p((-1.5, -5.7, 10.7)), RW @ rot_matrix(14, -10, -36), 1.08)
RUT = _n(A([RW[0, 0], RW[1, 0]]))


def _loc(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return tuple(L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))


# ------------------------------------------------------------------ lane and props
def _lane(f, R_top, seed):
    """Packed earth with the wheel's rut burnt along it."""
    pick = config.fdm_pick
    n1, n2, n3 = Noise2(3.2, seed), Noise2(0.8, seed + 1), Noise2(1.5, seed + 2)
    c = W.p((0, 0, 0))[:2]

    def fn(X, Y, Z):
        s = (X - c[0]) * RUT[0] + (Y - c[1]) * RUT[1]
        t = -(X - c[0]) * RUT[1] + (Y - c[1]) * RUT[0] + 0.15 * n3(X, Y)
        h = 0.32 + 0.2 * n1(X, Y) + pick(0.07, 0.03) * n2(X, Y)
        w = np.clip((s + 1.0) / 2.0, 0, 1)
        h = h + w * (0.38 * np.exp(-((np.abs(t) - 1.55) / 0.45) ** 2) - 0.42 * np.exp(-(t / 0.95) ** 4))
        return np.maximum((Z - h) * 0.8, np.sqrt(X ** 2 + Y ** 2) - R_top)
    f.add(Func(fn, (-R_top, -R_top, -0.7), (R_top, R_top, 1.4)))
    rng = np.random.default_rng(seed)
    for _ in range(pick(34, 18)):  # pebbles
        a, r = rng.uniform(0, 6.28), 11.2 * math.sqrt(rng.uniform(0.05, 1))
        e = rng.uniform(0.35, 0.75, 3) * pick(1, 1.25)
        f.add(Ellipsoid((r * math.cos(a), r * math.sin(a), 0.3), (e[0], e[1], 0.5 * e[2] + 0.15), rot_matrix(0, 0, rng.uniform(0, 180))), k=0.08)
    for s, h, q in ((2.6, 2.0, 0.3), (4.2, 3.2, -0.2), (5.7, 1.9, 0.35), (7.2, 2.5, -0.3), (8.7, 1.6, 0.1)):  # the track still burns
        p = A([c[0] + RUT[0] * s - RUT[1] * q, c[1] + RUT[1] * s + RUT[0] * q, 0.0])
        d = A([RUT[0], RUT[1], 0])
        for o, m in ((0.0, 1.0), (0.55, 0.6)):
            b = p + d * o + A([-RUT[1], RUT[0], 0]) * (0.5 if o else 0)
            f.add(_limb([b, b + d * 0.05 + A([0, 0, 0.45 * h * m]), b + d * 0.55 * m + A([0, 0, 0.75 * h * m]), b + d * 0.6 * m + A([0, 0, h * m + 0.3])],
                        [0.75, 0.62, 0.45, pick(0.31, 0.53)], 5), k=0.3)


def _shutter(f, L, hx, hy, brk, seed):
    """Piece of a sliding lattice shutter; `brk` is the side (+1 or -1, along x) with the splintered edge."""
    pick = config.fdm_pick
    nz = Noise2(0.55, seed)

    def board(X, Y, Z):
        x, y, z = _loc(L, X, Y, Z)
        edge = hx + 0.55 * np.abs((y / 0.62) % 2 - 1) * (1 + 0.8 * nz(y, 0 * y)) - 0.3
        e = np.where(x * brk > 0, x * brk - edge, -x * brk - hx)
        grain = pick(0.05, 0.0) * np.sin(9 * y + 1.5 * np.sin(0.9 * x))
        seam = pick(0.12, 0.0) * np.exp(-((np.abs((y / 1.5) % 1 - 0.5) * 1.5) / 0.1) ** 2)
        return smax(np.maximum(np.abs(y) - hy, e), np.abs(z) - pick(0.36, 0.52) + seam + grain, 0.06) * 0.85
    f.add(Func(board, L.c - hx - hy - 1, L.c + hx + hy + 1), k=0.03)
    r = pick(0.3, 0.45)
    zt = pick(0.5, 0.65)
    for s in (-1, 1):
        f.add(L.box((0, s * (hy - 0.3), 0.1), (hx, pick(0.4, 0.55), zt), 0.08), k=0.03)
    f.add(L.box((-brk * (hx - 0.3), 0, 0.1), (pick(0.4, 0.55), hy, zt), 0.08), k=0.03)
    return r, zt


def _props(f, seed):
    pick = config.fdm_pick
    # front half of the shutter, thrown down in front of the wheel, with the poem on it
    S = Local((-6.1, -4.3, 0.95), rot_matrix(-7, -9, 33))
    r, zt = _shutter(f, S, 3.0, 3.3, 1, seed + 3)
    for y in (-1.75, 1.75):
        f.add(S.box((0.2, y, 0.12), (2.9, r, zt - 0.1), 0.05), k=0.03)
    P = Local(S.p((-0.2, 0.0, 0.62)), S.R @ rot_matrix(0, 0, 7))
    ink = Noise2(0.42, seed + 9)

    def slip(X, Y, Z):  # paper slip, one corner curling, with columns of brush writing
        x, y, z = _loc(P, X, Y, Z)
        z = z - 0.7 * np.clip((x * 0.6 + y * 0.8 - 1.2) / 1.4, 0, 1) ** 2
        col = np.abs(((y + 0.93) / 0.62) % 1 - 0.5) * 0.62
        mark = pick(0.13, 0.0) * np.clip((0.17 + 0.09 * ink(3 * x, y) - np.abs(col - 0.0)) / 0.05, 0, 1) * (np.abs(x) < 1.75) * (np.abs(y) < 0.95) * (ink(x + 40, y) > -0.35)
        return smax(np.maximum(np.abs(x) - 2.15, np.abs(y) - 1.2), np.abs(z) - pick(0.32, 0.5) + mark, 0.06) * 0.8
    f.add(Func(slip, P.c - 2.8, P.c + 2.8), k=0.02)
    # the other half, flat behind the rim
    S = Local((-4.0, 6.0, 0.95), rot_matrix(7, -6, 14))
    r, zt = _shutter(f, S, 2.7, 3.0, 1, seed + 4)
    for y in (-1.0, 1.0):
        f.add(S.box((0.0, y, 0.12), (2.6, r, zt - 0.1), 0.05), k=0.03)
    f.add(S.box((-0.4, 0, 0.12), (r, 2.8, zt - 0.1), 0.05), k=0.03)
    for x, y, z, a, b, ln in ((-1.9, -2.4, 0.75, 20, 24, 1.7), (-0.6, -6.3, 0.5, 8, -50, 1.5), (-9.0, 0.6, 0.55, 6, 70, 1.4), (-0.2, 6.6, 0.55, 10, 10, 1.6)):  # splinters
        f.add(Box((x, y, z), (ln, pick(0.33, 0.5), pick(0.32, 0.5)), 0.06, rot_matrix(12, -a, b)), k=0.05)
    # temari ball: bands of thread wound over the poles
    B = Local((4.3, -8.6, 1.75), rot_matrix(28, 18, 10))

    def ball(X, Y, Z):
        x, y, z = _loc(B, X, Y, Z)
        q = np.sqrt(x * x + y * y + z * z) + 1e-6
        a, la = np.arctan2(y, x), np.arcsin(np.clip(z / q, -1, 1))
        star = np.abs(la) - 0.62 * np.abs(((a / (math.pi / 4)) % 2) - 1) - 0.12
        d = pick(0.13, 0.1) * np.exp(-(star / 0.1) ** 2) + pick(0.12, 0.1) * np.exp(-(la / 0.07) ** 2)
        d = d + pick(0.045, 0.0) * np.cos(34 * star) * (star > 0.2)
        return (q - 1.6 + d) * 0.85
    f.add(Func(ball, B.c - 1.75, B.c + 1.75), k=0.06)
    # child's straw sandal
    Q = Local((8.7, -4.6, 0.85), rot_matrix(4, -5, -38))

    def sole(X, Y, Z):
        x, y, z = _loc(Q, X, Y, Z)
        e = np.sqrt((x / (1.0 + 0.1 * y)) ** 2 + (np.abs(y) / 1.75) ** 2.6 + 1e-9) - 1
        return smax(e * 0.9, np.abs(z) - pick(0.4, 0.56) + pick(0.09, 0.0) * (0.5 + 0.5 * np.cos(2 * math.pi * y / 0.55)), 0.12) * 0.85
    f.add(Func(sole, Q.c - 2.2, Q.c + 2.2), k=0.04)
    for s in (-1, 1):
        f.add(_limb([Q.p((0, -1.0, 0.25)), Q.p((s * 0.5, -0.4, 0.75)), Q.p((s * 0.85, 0.5, 0.3))], [pick(0.32, 0.52)] * 3, 5), k=0.05)


# ------------------------------------------------------------------ wheel
def _wheel(f, seed):
    pick = config.fdm_pick
    nz, nf = Noise3(1.0, seed), Noise3(0.45, seed + 1)
    rc, half, th = WR - 0.75, 0.75, 0.78
    n = pick(14, 10)
    for i in range(n):  # squared spokes, waisted toward the rim
        a = 2 * math.pi * (i + 0.5) / n
        d, t = A([math.cos(a), 0, math.sin(a)]), A([-math.sin(a), 0, math.cos(a)])
        R = RW @ np.stack([d, A([0.0, 1, 0]), t], 1)
        f.add(Box(W.p(d * 4.4), (3.2, pick(0.4, 0.52), pick(0.36, 0.52)), 0.12, R), k=0.05)
        f.add(Box(W.p(d * 2.45), (0.6, pick(0.52, 0.6), pick(0.48, 0.58)), 0.12, R), k=0.1)
        f.add(Box(W.p(d * (WR - 1.65)), (0.35, pick(0.52, 0.6), pick(0.5, 0.6)), 0.12, R), k=0.08)

    def rim(X, Y, Z):
        x, y, z = _loc(W, X, Y, Z)
        r, a = np.sqrt(x * x + z * z), np.arctan2(z, x)
        g = smax(np.abs(r - rc) - half, np.abs(y) - th, 0.2)
        j = np.abs((a / (2 * math.pi / 7) + 0.3) % 1 - 0.5) * (2 * math.pi / 7) * r  # felloe joints
        g = g + pick(0.24, 0.25) * np.exp(-(j / pick(0.13, 0.2)) ** 2)
        # chamfer line inside the face, grain, charring
        g = g + pick(0.1, 0.0) * np.exp(-((r - rc - 0.42) / 0.09) ** 2)
        g = g + pick(0.045, 0.0) * np.sin(13 * r + 2.0 * nz(x, y, z))
        crack = np.abs(nz(x * 0.9, y * 0.9, z * 0.9))
        g = g + pick(0.1, 0.0) * np.clip(1 - crack / 0.05, 0, 1) + pick(0.05, 0.0) * nf(x, y, z)
        return g * 0.8
    f.add(Func(rim, W.c - WR - 0.3, W.c + WR + 0.3), k=0.04)
    for i in range(7):  # iron cramps across the joints, on both faces, and tread nails
        a = 2 * math.pi / 7 * (i + 0.2)
        d, t = A([math.cos(a), 0, math.sin(a)]), A([-math.sin(a), 0, math.cos(a)])
        R = RW @ np.stack([t, A([0.0, 1, 0]), d], 1)
        for s in (-1, 1):
            f.add(Box(W.p(d * (rc - 0.1) + A([0, s * (th + 0.02), 0])), (0.95, 0.2, pick(0.3, 0.45)), 0.06, R), k=0.02)
            for q in (-1, 1):
                f.add(Sphere(W.p(d * (rc - 0.1) + t * q * 0.68 + A([0, s * (th + 0.18), 0])), pick(0.22, 0.32)), k=0.02)
        for q in (0.25, 0.5, 0.75):
            b = a + 2 * math.pi / 7 * q
            f.add(Ellipsoid(W.p((WR * math.cos(b), 0, WR * math.sin(b))), (0.4, 0.4, 0.4)), k=0.03)

    def nave(X, Y, Z):  # turned hub, iron bands, an axle hole at the face
        x, y, z = _loc(W, X, Y, Z)
        r, a = np.sqrt(x * x + z * z), np.arctan2(z, x)
        u = np.abs(y + 0.55)
        prof = 2.05 - 0.55 * np.clip((u - 0.9) / 2.2, 0, 1) ** 1.3
        for c, w in ((1.35, 0.26), (2.75, 0.3)):
            prof = prof + 0.2 * np.clip((w - np.abs(u - c)) / 0.07, 0, 1)
        prof = prof - pick(0.05, 0.0) * np.abs(np.sin(9 * a + 0.6 * np.sin(3 * y))) - pick(0.12, 0.0) * np.exp(-((u - 0.85) / 0.1) ** 2)
        g = smax(r - prof, u - 3.2, 0.15)
        return smax(g, -smax(r - 0.85, y + 2.9, 0.05), 0.08) * 0.85
    f.add(Func(nave, W.c - 4.4, W.c + 4.4), k=0.1)
    # snapped axle: a stump that ends in splinters
    f.add(Cone(W.p((0, 0, 0)), W.p((0, 3.7, 0)), 0.95, 0.9), k=0.05)
    f.add(Torus(W.p((0, 3.0, 0)), RW[:, 1], 0.9, 0.24), k=0.05)
    for a, ln in ((0.3, 1.5), (1.7, 0.9), (2.9, 1.9), (4.1, 1.1), (5.3, 0.7)):
        o = A([0.5 * math.cos(a), 0, 0.5 * math.sin(a)])
        f.add(Cone(W.p(o + A([0, 3.3, 0])), W.p(o * 1.1 + A([0, 3.8 + ln, 0])), pick(0.5, 0.58), pick(0.32, 0.54)), k=0.05)


def _fire(f, seed):
    """Tongues that follow the turn of the rim (its top runs toward -x), short at the front, long where they trail."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed + 7)
    n = pick(23, 15)

    def fits(P):
        return max(math.hypot(*W.p(p)[:2]) for p in P) < 11.6

    for i in range(n):
        th = math.radians(-52 + 257 * i / (n - 1))
        o = A([math.cos(th), 0, math.sin(th)])
        tau = A([math.sin(th), 0, -math.cos(th)])  # back over the top, against the turn
        w = float(np.clip((th - 0.5) / 1.1, 0, 1))
        tr = _n(w * tau + (1 - w) * A([-0.05, 0, 1.0]))
        trail = float(np.clip((2.9 - th) / 2.2, 0, 1))
        ln = (2.0 + 2.1 * trail) * (1.0, 0.62, 0.85)[i % 3] * rng.uniform(0.9, 1.12)
        y = (0.1, 0.5, -0.2)[i % 3]
        b = o * (WR - 0.15) + A([0, y, 0])
        s = (1, -1)[i % 2]
        c = np.cross(tr, (0, 1.0, 0))

        def path(ln):
            return [b, b + o * 0.32 * ln + tr * 0.22 * ln, b + o * 0.45 * ln + tr * 0.62 * ln + c * 0.10 * s * ln, b + o * 0.58 * ln + tr * 0.98 * ln - c * 0.06 * s * ln + A([0, 0.3 * s, 0]),
                    b + o * 0.8 * ln + tr * 1.3 * ln + c * 0.1 * s * ln]
        while not fits(path(ln)) and ln > 1.0:  # stay inside the base
            ln *= 0.94
        P = path(ln)
        r = pick(0.52, 0.58) + 0.16 * trail
        f.add(_limb([W.p(p) for p in P], [r, r, r * 0.85, max(r * 0.6, pick(0.34, 0.54)), pick(0.31, 0.53)], 6), k=0.22)
        if i % 2 == 0 and trail > 0.2:  # a lick that parts from the side of the tongue
            q = P[1] * 0.4 + P[2] * 0.6
            g = _n(o - 0.35 * tr)
            f.add(_limb([W.p(q), W.p(q + g * 0.32 * ln + tr * 0.1 * ln), W.p(q + g * 0.42 * ln + tr * 0.5 * ln)], [r * 0.7, max(r * 0.55, pick(0.34, 0.54)), pick(0.31, 0.53)], 5), k=0.2)
    for a, ln in ((62, 2.2), (28, 2.6), (-8, 2.4), (-38, 2.0), (105, 1.8)) if not config.FDM else ((28, 2.4), (-20, 2.2)):  # fire running in along the spokes
        t = math.radians(a)
        b = A([math.cos(t), 0, math.sin(t)]) * (WR - 1.4)
        f.add(_limb([W.p(b), W.p(b + A([-0.25, -0.35, 0.4 * ln])), W.p(b + A([0.15, -0.3, 0.72 * ln])), W.p(b + A([-0.05, -0.2, ln]))], [0.7, 0.62, 0.42, pick(0.31, 0.53)], 5), k=0.3)


# ------------------------------------------------------------------ rider
def _body(f):
    pick, T = config.fdm_pick, TORSO
    pel = W.p((0.1, -2.9, 2.9))
    f.add(Ellipsoid(pel, (2.15, 1.75, 1.6), RW), k=0.25)
    f.add(_limb([pel, T.p((0, 0.1, -1.6)), T.p((0, 0, 0))], [1.7, 1.6, 1.75], 5), k=0.4)
    f.add(T.ell((0, 0.05, 1.2), (2.25, 1.35, 1.35)), k=0.45)
    for s in (-1, 1):  # folds pulled into the obi
        for x, r in ((1.5, 0.34), (0.9, 0.28)):
            f.add(_limb([T.p((s * (x + 0.45), -0.85, 1.7)), T.p((s * x, -1.45, 0.5)), T.p((s * x * 0.7, -1.55, -0.9))], [r * 0.8, r, r * 0.7], 5), k=0.22)
    n0, n1 = T.p((0, 0.1, 1.9)), HEAD.p((0, 0.4, -1.1))
    f.add(_limb([n0, n0 * 0.5 + n1 * 0.5 + W.R @ A([0, 0.1, 0]), n1], [1.0, 0.74, 0.8], 5), k=0.3)
    if not config.FDM:
        for s in (-1, 1):  # neck cords
            f.add(_limb([HEAD.p((s * 0.95, 0.1, -1.0)), T.p((s * 0.28, -0.95, 1.8))], [0.27, 0.27], 4), k=0.15)
    for q, r, zz in ((1.0, pick(0.42, 0.55), 0.0), (0.72, pick(0.31, 0.46), 0.12)):  # collars, left over right
        for s in (-1, 1):
            y = -0.12 if s > 0 else 0.08
            f.add(_limb([T.p((0, 1.35 * q + 0.1, 2.55 + zz)), T.p((s * 1.0 * q, 0.85 * q, 2.65 + zz)), T.p((s * 1.35 * q, -0.2, 2.3 + zz)), T.p((s * 0.95 * q, -1.25 + y, 1.4 + zz)), T.p((-s * 0.1, -1.66 + y, 0.2 + 1.2 * (1 - q))), T.p((-s * 0.8 * q, -1.62 + y, -0.8 + 2.0 * (1 - q)))], [r] * 6, 6), k=0.05)
    # obi with its cord, and the knot and tails behind
    L = Local(T.p((0, 0.05, -1.75)), T.R @ rot_matrix(-6, 4, 0))

    def obi(X, Y, Z):
        x, y, z = _loc(L, X, Y, Z)
        e = np.sqrt((x / 2.08) ** 2 + (y / 1.92) ** 2)
        a = np.arctan2(x, -y)
        band = pick(0.09, 0.0) * np.cos(11 * a + 2 * np.abs((z / 0.55) % 2 - 1))
        return smax((e - 1) * 1.9 + band, np.abs(z) - 1.1, 0.2) * 0.85
    f.add(Func(obi, L.c - 2.6, L.c + 2.6), k=0.06)
    for z, r in ((0.0, pick(0.32, 0.46)), (1.05, pick(0.3, 0.46)), (-1.05, pick(0.3, 0.46))):
        f.add(_limb([L.p((2.13 * math.sin(a), -1.97 * math.cos(a), z)) for a in np.linspace(0, 2 * math.pi, 29)], [r] * 29, 2), k=0.06)
    f.add(L.ell((0.3, -2.1, 0.0), (0.5, 0.36, 0.42)), k=0.05)
    f.add(L.box((0.3, 2.1, 0.5), (0.8, 0.7, 0.85), 0.3), k=0.1)
    for s in (-1, 1):  # obi tails blown back along the wheel
        p0 = W.p((1.6, -2.4, 4.3 + 0.5 * s))

        def tail(u, v, p0=p0, s=s):
            b = (2 * v - 1) * (0.55 + 0.6 * u)
            x = 4.7 * u
            y = -0.2 + 0.45 * np.sin(5 * u + s) + 0.18 * np.sin(5 * (2 * v - 1)) * u
            z = 0.4 * s * u + 0.7 * np.sin(4.5 * u + 0.9 * s) + b
            return tuple(p0[k] + RW[k, 0] * x + RW[k, 1] * y + RW[k, 2] * z for k in range(3))
        f.add(Sheet(tail, pick(0.36, 0.54), 6.0), k=0.1)


def _foot(f, an, d, n):
    """Bare foot from the ankle along d, sole facing -n."""
    pick = config.fdm_pick
    d = _n(d)
    n = _n(n - d * float(n @ d))
    s = np.cross(d, n)
    f.add(_limb([an - d * 0.35 - n * 0.2, an + d * 0.9 - n * 0.2, an + d * 1.75 - n * 0.45], [0.55, 0.52, 0.5], 5), k=0.15)
    m = pick(5, 3)
    for i in range(m):
        q = (i / (m - 1) - 0.5) * 2
        b = an + d * 1.7 - n * 0.45 + s * q * 0.55
        f.add(_limb([b, b + d * (0.6 - 0.12 * q) + n * 0.12, b + d * (0.95 - 0.2 * q) - n * 0.12], [pick(0.32, 0.54), pick(0.32, 0.54), pick(0.31, 0.53)], 4), k=0.04)


def _legs(f):
    pick = config.fdm_pick
    P = lambda *q: W.p(q)  # noqa: E731
    # (hip, knee, ankle) in the wheel frame
    h1, k1, a1 = P(-0.9, -3.4, 2.7), P(-4.1, -5.7, 2.9), P(-4.7, -2.7, -1.9)
    h2, k2, a2 = P(1.0, -3.4, 2.4), P(2.9, -6.0, 0.7), P(4.6, -2.7, -3.0)
    for h, k, a, sd in ((h1, k1, a1, 1), (h2, k2, a2, 4)):
        e = k + (a - k) * 0.72
        f.add(_folded([h, h * 0.5 + k * 0.5 + A([0, 0, 0.35]), k], [1.6, 1.5, 1.3], [0.06, 0.14, 0.05], 8, 1.0, sd), k=0.45)
        f.add(_folded([k, k * 0.5 + e * 0.5 + A([0, -0.1, 0]), e], [1.3, 1.25, 1.35], [0.05, 0.2, 0.3], 8, -0.8, sd + 1), k=0.35)
        f.add(_limb([k * 0.3 + a * 0.7, a], [0.72, 0.52], 4), k=0.1)
        f.add(Sphere(a, pick(0.55, 0.6)), k=0.1)
    _foot(f, a1, RW @ A([-0.55, 0.25, -0.8]), RW @ A([-0.75, -0.55, 0.35]))
    _foot(f, a2, RW @ A([0.6, 0.15, -0.8]), RW @ A([0.4, -0.85, 0.3]))
    n = pick(3.5, 2.5)
    # lap cloth stretched between the shins
    c0, c1 = k1 * 0.95 + h1 * 0.05, k2

    def lap(u, v):
        g = 0.55 * np.sin(2 * math.pi * n * u + 1.2 * v) * v ** 0.8
        sag = np.sin(math.pi * u)
        e1, e2 = k1 + (a1 - k1) * 0.75, k2 + (a2 - k2) * 0.75
        out = []
        for k in range(3):
            top = c0[k] + (c1[k] - c0[k]) * u + sag * (RW[k, 1] * 1.6 - RW[k, 2] * 0.3)
            bot = e1[k] + (e2[k] - e1[k]) * u + sag * (-RW[k, 1] * 0.6 - RW[k, 2] * 0.5) - RW[k, 2] * 0.55 * np.abs(np.sin(2.5 * math.pi * u))
            out.append(top + (bot - top) * v + RW[k, 1] * g)
        return tuple(out)
    f.add(Sheet(lap, pick(0.45, 0.58), 9.5), k=0.3)
    # the torn train of the skirt, blown back between the spokes and the fire
    q0, q1 = P(1.6, -3.0, 3.6), P(3.6, -4.2, -1.2)

    def train(u, v):
        ln = 4.9 * (0.62 + 0.38 * np.abs(np.sin(math.pi * 2.5 * v + 0.5))) - 0.8 * v
        y = 0.55 * np.sin(6.0 * v + 3.2 * u) * (0.35 + 0.65 * u) + 1.7 * u
        return tuple(q0[k] + (q1[k] - q0[k]) * v + RW[k, 0] * ln * u + RW[k, 1] * y + RW[k, 2] * (1.1 * u + 0.4 * np.sin(4 * u)) for k in range(3))
    f.add(Sheet(train, pick(0.44, 0.58), 8.5), k=0.3)


def _finger(f, P, r):
    """Bony finger through P with a long nail: the last point is the nail's tip."""
    pick = config.fdm_pick
    f.add(_limb(P[:-1], [r * 1.12, r, r * 0.97, r * 0.95][:len(P) - 1], 5), k=0.05)
    if not config.FDM:
        for p in P[1:-2]:
            f.add(Sphere(p, r * 1.2), k=0.1)
    f.add(_limb([P[-2], P[-1]], [r * 0.95, pick(0.3, 0.52)], 4), k=0.02)


def _sleeve(f, top, cuff, ln, blow, seed):
    """Long sleeve hanging from the forearm top-cuff, blown along `blow`, its hem torn into tongues."""
    pick = config.fdm_pick
    d = _n(cuff - top)
    side = _n(np.cross(d, (0, 0, -1.0)))
    n = pick(3.5, 2.5)

    def fn(u, v):
        h = ln * v * (0.72 + 0.28 * np.abs(np.sin(math.pi * n * u + 0.7)) * v + 0.12 * u)
        w = (0.5 * np.sin(7.0 * u + 1.8 * v + seed) + 0.13 * np.sin(15 * u + seed)) * v ** 0.7
        return tuple(top[k] + (cuff[k] - top[k]) * u + (-h if k == 2 else 0) + blow[k] * v ** 1.4 + side[k] * w for k in range(3))
    f.add(Sheet(fn, pick(0.44, 0.58), 8.0), k=0.25)
    E = [A([float(q) for q in fn(A(1.0), A(float(v)))]) for v in np.linspace(0, 1, 6)]
    f.add(_limb(E, [pick(0.52, 0.62)] * 6, 5), k=0.1)


def _arms(f):
    pick, T = config.fdm_pick, TORSO
    r = pick(0.35, 0.55)
    # right: thrown out at the viewer, claws spread
    sh, el, wr = T.p((-2.2, 0.0, 1.3)), W.p((-6.1, -5.6, 6.0)), W.p((-7.8, -8.2, 7.3))
    d = _n(wr - el)
    cuff = el + d * 2.0
    f.add(_folded([sh, sh * 0.5 + el * 0.5 + A([0, 0, 0.3]), el], [1.25, 1.2, 1.15], [0.05, 0.16, 0.2], 7, 1.0, 1), k=0.4)
    f.add(_folded([el, cuff], [1.15, 1.35], [0.2, 0.1], 7, -0.8, 2), k=0.3)
    _sleeve(f, el + A([0.2, 0.7, -0.1]), cuff, 5.6, RW @ A([2.0, 2.0, 0.6]), 0.4)
    f.sub(Cone(cuff - d * 0.2, cuff + d * 1.5, pick(0.6, 0.45), pick(0.66, 0.5)), k=0.15)
    f.add(_limb([el, el * 0.4 + wr * 0.6, wr], [0.75, pick(0.58, 0.68), pick(0.46, 0.6)], 6), k=0.1)
    x = _n(np.cross(d, (0, 0, 1.0)))
    if not config.FDM:
        for s in (-1, 1):  # tendons
            f.add(_limb([el + x * s * 0.3 + A([0, 0, 0.3]), wr + x * s * 0.28 + A([0, 0, 0.12])], [0.28, 0.27], 4), k=0.12)
    up = _n(d * 0.5 + A([0, 0, 1.0]))  # hand bent back at the wrist, palm to the viewer
    pn = _n(d - up * float(d @ up))
    s = _n(np.cross(up, pn))
    if s[0] > 0:
        s = -s  # s points to the little finger (her right hand, outer side)
    hand = wr + up * 0.75 + pn * 0.15
    f.add(Ellipsoid(hand, (0.95, 0.44, 0.95), np.stack([s, pn, up], 1)), k=0.15)
    m = pick(4, 3)
    for i in range(m):
        q = (i / (m - 1) - 0.5) * 2
        o = _n(up + s * q * 0.6)
        ln = 1.05 - 0.13 * q * q
        k0 = hand + up * 0.45 + s * q * 0.62
        a = k0 + (o * 1.2 - pn * 0.15) * ln
        b = a + (o * 0.8 + pn * 0.6) * ln
        c = b + (o * 0.25 + pn * 0.7) * ln
        _finger(f, [k0, a, b, c, c + pn * 0.75 - o * 0.1], r)
    k0 = hand - s * 0.65 - up * 0.2
    a = k0 - s * 1.0 + up * 0.3 + pn * 0.3
    b = a - s * 0.4 + up * 0.55 + pn * 0.5
    _finger(f, [k0, a, b, b + up * 0.3 + pn * 0.8], r * 1.05)
    # left: round the child
    sh, el, wr = T.p((2.2, 0.0, 1.3)), W.p((4.3, -5.0, 4.6)), W.p((1.9, -7.3, 4.2))
    d = _n(wr - el)
    cuff = el + d * 1.9
    f.add(_folded([sh, sh * 0.5 + el * 0.5 + RW @ A([0.4, 0, 0.3]), el], [1.25, 1.2, 1.15], [0.05, 0.16, 0.2], 7, 1.2, 4), k=0.35)
    f.add(_folded([el, cuff], [1.15, 1.25], [0.2, 0.1], 7, -0.8, 5), k=0.3)
    _sleeve(f, el + RW @ A([0.3, 0.5, 0]), cuff, 4.6, RW @ A([2.6, 0.5, 0.5]), 2.1)
    f.add(_limb([el, wr], [0.75, pick(0.48, 0.6)], 5), k=0.1)
    f.add(Ellipsoid(wr + RW @ A([-0.65, 0.0, 0.1]), (0.95, 0.5, 0.8), RW), k=0.15)
    for i in range(m):  # nails dug into the swaddling
        k0 = wr + RW @ A([-1.1, -0.1, 0.65 - 0.5 * i * (3 / (m - 1))])
        _finger(f, [k0, k0 + RW @ A([-0.95, -0.3, 0.12]), k0 + RW @ A([-1.65, 0.05, 0.05]), k0 + RW @ A([-2.15, 0.55, 0.0])], r)


def _child(f):
    """Swaddled infant, crying, held against her front."""
    pick = config.fdm_pick
    c, h = W.p((-0.6, -6.5, 3.5)), W.p((2.3, -7.0, 6.2))
    ax = _n(h - c)
    f.add(_limb([c - ax * 0.7, c * 0.5 + h * 0.5, h - ax * 0.4], [0.85, 1.3, 1.1], 6), k=0.12)
    y = _n(RW @ A([0.05, -1.0, 0.25]))
    y = _n(y - ax * float(y @ ax))
    x = np.cross(-y, ax)
    B = Local(h + ax * 0.45, np.stack([x, -y, ax], 1))
    for z in pick((-3.4, -2.55, -1.7), (-3.2, -1.8)):  # bands of the swaddling, crossed
        ctr = B.p((0, 0.15, z))
        f.add(Torus(ctr, _n(ax + x * 0.35), 1.13 + 0.16 * min(1, (z + 3.6) / 1.2), pick(0.31, 0.46)), k=0.06)
    f.add(B.ell((0, 0.0, 0.1), (1.2, 1.15, 1.25)), k=0.08)
    f.add(_limb([B.p((1.02 * math.sin(a), -0.5, 0.1 + 1.12 * math.cos(a))) for a in np.linspace(0, 2 * math.pi, 17)], [pick(0.32, 0.46)] * 17, 2), k=0.06)  # hood
    f.add(B.ell((0, -0.55, 0.02), (0.82, 0.72, 0.9)), k=0.03)
    for s in (-1, 1):
        f.add(B.ell((s * 0.42, -1.0, -0.2), (0.32, 0.27, 0.28)), k=0.08)  # cheeks
        f.sub(_limb([B.p((s * 0.16, -1.28, 0.2)), B.p((s * 0.5, -1.15, 0.12))], [pick(0.1, 0.14)] * 2, 3), k=0.03)  # eyes screwed shut
    f.add(B.sphere((0, -1.26, 0.0), 0.16), k=0.06)
    f.sub(B.ell((0, -1.25, -0.42), (0.26, 0.3, 0.22)), k=0.03)


# ------------------------------------------------------------------ head
def _face(f):
    pick, L = config.fdm_pick, HEAD
    ops = [("add", L.ell((0, 0.2, 0.55), (1.6, 1.8, 1.6)), 0.0), ("add", L.ell((0, -0.5, -0.45), (1.25, 1.2, 1.5)), 0.35),
           ("add", L.ell((0, -1.05, -2.15), (0.58, 0.6, 0.5)), 0.35)]
    for s in (-1, 1):
        ops += [("add", _limb([L.p((s * 0.72, -1.5, -0.42)), L.p((s * 1.18, -1.0, -0.25)), L.p((s * 1.48, -0.2, 0.0))], [0.38, 0.4, 0.36], 5), 0.2),
                ("add", _limb([L.p((s * 1.33, -0.1, -0.9)), L.p((s * 1.02, -0.6, -1.75)), L.p((s * 0.38, -1.15, -2.3))], [0.4, 0.42, 0.42], 5), 0.25),
                ("sub", L.ell((s * 1.18, -1.15, -1.05), (0.3, 0.45, 0.46)), 0.3),
                ("sub", L.ell((s * 0.64, -1.78, 0.16), (0.5, 0.55, 0.4), rot_matrix(0, s * 18, 0)), 0.08)]
        if not config.FDM:
            ops += [("add", L.sphere((s * 0.62, -1.3, 0.14), 0.36), 0.02),
                    ("sub", L.sphere((s * 0.58, -1.72, 0.08), 0.14), 0.02)]
        ops += [("add", _limb([L.p((s * 0.2, -1.7, 0.92)), L.p((s * 0.62, -1.68, 0.76)), L.p((s * 1.12, -1.34, 0.42)), L.p((s * 1.4, -0.95, 0.15))], [pick(0.28, 0.38), pick(0.28, 0.38), pick(0.26, 0.36), 0.26], 5), 0.12),
                ("add", L.sphere((s * 0.22, -1.84, -0.36), 0.23), 0.1)]
    ops += [("add", _limb([L.p((0, -1.62, 0.5)), L.p((0, -1.83, 0.1)), L.p((0, -2.02, -0.34))], [0.23, 0.23, 0.29], 5), 0.12)]
    # the wail: a tall mouth with its corners dragged down
    for x, z, a, h in ((0, -1.34, pick(0.68, 0.62), 0.7), (0.46, -1.5, pick(0.38, 0.3), 0.42), (-0.46, -1.5, pick(0.38, 0.3), 0.42)):
        ops += [("sub", L.ell((x, -1.5, z), (a, pick(0.85, 0.6), h), rot_matrix(0, 16 * np.sign(x), 0)), 0.04)]
    m = pick(4, 3)
    w = pick(0.15, 0.26)
    for i in range(m):
        b = (i - (m - 1) / 2) * pick(0.295, 0.48)
        y, zz = pick(-1.36, -1.4) + 0.45 * b * b, -0.25 * b * b
        ops += [("add", L.box((b, y, -0.82 + zz), (w, 0.28, 0.22), 0.05), pick(0.015, 0.1)), ("add", L.box((b * 0.9, y + 0.08, -1.98 - 0.2 * zz), (w, 0.28, 0.2), 0.05), pick(0.015, 0.1))]
    lip = [L.p((0.82 * math.cos(a), -1.62 + 0.42 * math.cos(a) ** 2, -1.36 + 0.8 * math.sin(a) - 0.12 * math.cos(a) ** 2)) for a in np.linspace(0, 2 * math.pi, 17)]
    ops += [("add", _limb(lip, [pick(0.19, 0.24)] * 17, 2), 0.1)]
    if not config.FDM:
        ops += [("add", L.ell((0, -1.0, -1.78), (0.36, 0.45, 0.2)), 0.05)]  # tongue
    f.apply_ops(ops)


def _hair(f, rng):
    """Combed back from the parting, then torn away along the lane in twisted locks that run into the fire."""
    pick, L = config.fdm_pick, HEAD
    r = pick(0.32, 0.5)

    def lock(P, w, m):
        """Lock of m strands round the path P (world), half width w."""
        ax = _n(P[-1] - P[0])
        u = _n(np.cross(ax, (0.3, 0.2, 1.0)))
        v = np.cross(ax, u)
        t = np.linspace(0, 1, len(P))
        prof = np.interp(t, (0, 0.35, 1), (0.8, 1.0, 0.3))
        n = len(P) - 1
        f.add(_limb(P, [w * 0.8, w * 0.95] + [w * 0.6] * (len(P) - 3) + [r], 6), k=0.12)
        a0 = rng.uniform(0, 6.3)
        end = _n(P[-1] - P[-2])
        for i in range(m):
            a = a0 + 2 * math.pi * i / m + 1.6 * t
            S = [p + (u * math.cos(b) + v * math.sin(b)) * w * q for p, b, q in zip(P, a, prof)]
            S[n] = S[n] + end * rng.uniform(-1.8, 0.5)
            f.add(_limb(S, [r * 1.1, r * 1.15] + [r * 1.05] * (len(P) - 3) + [pick(0.31, 0.53)], 6), k=0.05)
    f.add(L.ell((0, 0.65, 0.95), (1.75, 1.7, 1.45)), k=0.1)
    n = pick(13, 7)
    for i in range(n):
        b = -1 + 2 * i / (n - 1)
        x, z = 1.68 * math.sin(1.35 * b), 0.6 + 1.35 * math.cos(1.35 * b)
        f.add(_limb([L.p((x * 0.92, -0.95 + 0.7 * b * b, z * 0.95)), L.p((x * 1.12, -0.2, z * 1.12 + 0.05)), L.p((x * 1.15, 1.0, z * 1.1 + 0.1)), L.p((x * 0.9, 2.2, z * 0.8 + 0.3))], [r * 0.9, r, r, r], 5), k=0.05)
    f.add(L.ell((0.2, 1.6, 0.1), (1.4, 1.1, 1.5)), k=0.3)
    m = pick(5, 3)
    w = lambda *q: W.p(q)  # noqa: E731
    for h, P, q in (((0.3, 1.0, 1.9), ((1.5, -4.2, 13.1), (4.2, -3.0, 12.7), (7.0, -2.0, 14.0)), 0.8),
                    ((0.9, 1.4, 1.4), ((2.1, -4.1, 11.9), (4.8, -2.8, 10.9), (8.0, -1.6, 11.8)), 0.9),
                    ((1.2, 1.2, 0.6), ((2.2, -4.4, 10.5), (4.9, -3.2, 9.0), (8.2, -1.8, 9.6)), 0.85),
                    ((0.9, 1.6, -0.2), ((2.0, -4.0, 9.2), (4.4, -2.7, 7.6), (7.6, -1.6, 7.4)), 0.8),
                    ((-0.5, 1.6, 1.4), ((0.6, -3.2, 12.6), (2.7, -1.6, 13.0), (4.8, -0.5, 15.0)), 0.85),
                    ((-0.7, 1.7, 0.4), ((0.6, -2.6, 10.8), (2.6, -1.2, 10.4), (5.6, -0.6, 12.0)), 0.9),
                    ((-0.4, 1.7, -0.6), ((0.8, -2.5, 9.2), (3.0, -1.6, 8.2), (5.4, -0.8, 8.8)), 0.8)):
        lock([L.p(h)] + [w(*p) for p in P], q, m)
    for s in (-1, 1):  # locks that frame the face, dragged the same way
        lock([L.p((s * 1.45, -0.35, 1.1)), L.p((s * 1.9 + 0.1, -0.5, -0.5)), L.p((s * 1.75 + 0.5, -0.2, -2.1)), L.p((s * 1.7 + 1.5, 0.3, -3.4))], 0.4, pick(3, 2))
        f.add(_limb([L.p((s * 0.8, -1.0, 1.75)), L.p((s * 1.62, -1.2, 1.0)), L.p((s * 1.85, -1.2, -0.3)), L.p((s * 1.75 + 0.3, -1.1, -1.4))], [r, r, r, pick(0.31, 0.53)], 6), k=0.05)


def build(seed=6767):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 27.0), config.vox(0.088))
    _lane(f, R_top, seed)
    _props(f, seed)
    _wheel(f, seed)
    _fire(f, seed)
    g = Field((-R, -R, -0.7), (R, R, 27.0), f.h)  # the rider keeps a crease where she meets the wheel
    _body(g)
    _legs(g)
    _arms(g)
    _child(g)
    _hair(g, rng)
    _face(g)
    f.d = -smax(-f.d, -g.d, 0.1)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 0.5, 2.55))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Top of her hair above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/katawaguruma.py",
#  "items": [
#   {"id": "detail:katawaguruma", "name": "Katawaguruma", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/katawaguruma.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["claws", "flaming wheel", "kimono", "streaming hair", "wailing woman"],
#     "gear": ["broken shutter", "cartwheel", "straw sandal", "swaddled child", "temari ball"],
#     "origin": ["japanese"],
#     "pose": ["riding side-saddle on the nave of a burning wheel, clawing at the viewer, a stolen child in her arm"],
#     "race": ["katawaguruma"],
#     "role": ["burning wheel"]}}
#  ]}
# ///
