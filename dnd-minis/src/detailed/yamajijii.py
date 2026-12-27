"""Yama-jijii, Medium, 25 mm base: the mountain old man of Japanese (Tosa) folklore, a shaggy hermit with one great eye and
one leg, who hops through the deep mountains, leaves a line of single footprints in the snow and has a voice that
shakes the forest.

Second detail pass (#77), sculpted from scratch:
- Pose: he has just landed on a snowy boulder, his one leg coiled under him and the heel still up. He leans over it on
  a gnarled branch, throws the other arm wide and bellows.
- Head: one huge eye under a shaggy brow, a broad hooked nose, and a mouth stretched open round a tongue and a few
  crooked teeth; wild hair streaming back, moustache and a long beard blown aside.
- Body: a wiry, bare old chest, a tiered straw cape and skirt, a rope belt with a gourd, and a load of firewood roped
  across his back.
- Base: the shout has split a chopping log down the middle; splinters fly out of the cleft and the snow round it is
  thrown into rings. Single footprints lead up from behind, past a cut stump and a young pine laden with snow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up from the top of the base, he faces -Y, x > 0 is his left side.
"""
import copy
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.barlgura import _coat, lock
from detailed.canine import _n
from detailed.rusalka import _limb
from detailed.tengu import _fist, _rock

META = {"name": "Yama-jijii", "diam": 25.0, "size": "M", "height": 23.0, "color": (170, 160, 140)}
TAGS = {"category": "monster", "race": "yamajijii", "creature_type": "fey", "role": "mountain hermit",
        "weapons": [], "gear": ["walking branch", "firewood bundle", "straw cape", "gourd"], "armor": "none",
        "features": ["one great eye", "one leg", "shattering shout", "long white beard", "wild hair", "split log",
                     "single footprints", "snow", "snow-laden pine"],
        "pose": "landed on a boulder on his one leg, leaning on a branch, bellowing at a log that splits apart"}
HEAD_TOP = None
A = np.array
UP = A([0, 0, 1.0])
ROCK = A([0.2, 0.9, 0.3])
ROCK_TOP = 2.5
ANKLE = A([0.3, 3.4, 5.6])
KNEE = A([0.9, -2.3, 9.0])
PELVIS = A([0.1, 3.1, 11.3])
CHEST = A([0.0, 0.7, 15.6])
HEAD = Local((0.1, -3.3, 19.6), rot_matrix(2, 5, 10), 1.06)
LOG = A([1.6, -7.7, 0.3])
STAFF = [A(q) for q in ((-6.3, -7.2, 0.2), (-6.9, -5.6, 6.5), (-6.7, -4.7, 13.4), (-7.5, -3.7, 19.0), (-7.0, -2.9, 23.4))]
HAND_R = A([-6.7, -4.7, 13.4])
STEPS = ((-1.6, 8.4, 6), (-6.0, 9.0, 60))  # footprints: x, y, heading


# ------------------------------------------------------------------ the mountain
def _snow(R, seed):
    """Drifted snow, thrown into rings round the split log by the shout."""
    n1, n2 = Noise3(3.6, seed), Noise3(1.0, seed + 1)
    amp = config.fdm_pick(0.2, 0.17)

    def fn(X, Y, Z):
        h = 0.55 + 0.3 * n1(X, Y, 0 * Z) + 0.05 * n2(X, Y, 0 * Z)
        r = np.sqrt((X - LOG[0]) ** 2 + (Y - LOG[1]) ** 2) + 0.25 * n2(X * 0.6, Y * 0.6, 0 * Z)
        w = np.clip((r - 2.3) / 0.5, 0, 1) * np.clip((9.5 - r) / 5.0, 0, 1)
        h = h + amp * w * (np.cos(2 * math.pi * r / 1.45) + 0.3)
        q = np.clip((R - 0.2 - np.sqrt(X * X + Y * Y)) / 1.3, 0, 1)
        return (Z - 0.05 - h * np.sqrt(q)) * 0.8
    return Func(fn, (-R, -R, -0.7), (R, R, 1.9))


def _footprint(f, x, y, yaw):
    L = Local((x, y, 0.8), rot_matrix(0, 0, yaw), 1.0)
    f.sub(L.ell((0, 0.9, 0), (0.85, 1.0, 0.6)), k=0.1)
    f.sub(L.ell((0, -0.7, 0), (1.05, 1.2, 0.6)), k=0.15)
    for i in range(config.fdm_pick(5, 0)):
        f.sub(L.sphere((-0.95 + 0.47 * i, -2.15 - 0.3 * math.sin(i * 0.8 + 0.4), 0.0), 0.3), k=0.05)


def _bark(axis_pt, d, r0, L, seed, cut=None):
    """Length of log along d from axis_pt, furrowed bark and ringed ends. cut: (normal, offset) of a split face, keeping the side it points away from."""
    d = _n(d)
    e1 = _n(np.cross(d, (0.2, 1.0, 0.1)))
    e2 = np.cross(d, e1)
    nz = Noise3(1.5, seed)
    small = r0 < 1.2
    amp, pitch = config.fdm_pick(0.2, 0.12) * (0.55 if small else 1.0), config.fdm_pick(0.6, 0.95)
    m0 = 3 if small else 8

    def fn(X, Y, Z):
        q = (X - axis_pt[0], Y - axis_pt[1], Z - axis_pt[2])
        a, x, y = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (d, e1, e2))
        r, th = np.sqrt(x * x + y * y), np.arctan2(y, x)
        n = nz(X, Y, Z)
        side = r - r0 - amp * (np.sqrt(np.abs(np.sin(m0 * th + 1.3 * n + 0.4 * np.sin(1.3 * a)))) - 0.7) - 0.08 * n
        rings = config.fdm_pick(0.09, 0.05) * np.cos(2 * math.pi * r / pitch) * (r < r0 - 0.4)
        g = smax(side * 0.75, (np.maximum(-a, a - L) - rings) * 0.85, 0.12)
        if cut is not None:
            c, o = cut
            g = smax(g, (c[0] * q[0] + c[1] * q[1] + c[2] * q[2] - o + 0.13 * np.sin(5.5 * (np.cross(d, c)[0] * q[0] + np.cross(d, c)[1] * q[1] + np.cross(d, c)[2] * q[2]) + 0.8 * n)) * 0.8, 0.08)
        return g
    e = axis_pt + d * L
    m = r0 + 0.6
    return Func(fn, np.minimum(axis_pt, e) - m, np.maximum(axis_pt, e) + m)


def _split_log(f, rng):
    """The chopping log: two halves falling apart, splinters bursting out of the cleft."""
    pick = config.fdm_pick
    for s in (-1, 1):
        a = math.radians(21 * s)
        d = A([math.sin(a), 0.06, math.cos(a)])
        c = _n(np.cross(A([0, 1.0, 0]), d)) * -s  # split face, toward the cleft
        f.add(_bark(LOG + A([s * 0.25, 0, -0.3]), d, 2.25, 5.0, 40 + s, (c, 0.0)), k=0.05)
    f.add(Ellipsoid(LOG + UP * 0.2, (1.6, 2.0, 1.2)), k=0.2)
    for x, y, z, ln in ((-0.35, -0.9, 1.0, 4.4), (0.3, -0.2, 1.0, 6.2), (-0.15, 0.8, 1.0, 5.1), (0.55, -1.2, 1.0, 3.2), (-0.7, 0.2, 1.0, 3.6), (0.5, 0.9, 1.0, 4.0)):
        d = _n(A([x, y * 0.42, z]))
        p = LOG + A([x * 0.6, y, 0.5])
        t = np.cross(d, (0, 1.0, 0)) * rng.uniform(-0.5, 0.5)
        f.add(_limb([p, p + d * ln * 0.55 + t * 0.4, p + d * ln], [0.62, 0.5, pick(0.3, 0.57)], 4), k=0.06)
    for x, y, a in ((5.6, -8.0, 30), (-2.3, -9.6, 140), (5.2, -4.6, 80)):  # chips on the snow
        q = f.surface_point(A([x, y, -0.4]), UP, 4.0)
        if q is not None:
            f.add(Ellipsoid(q + UP * 0.12, (1.15, pick(0.42, 0.6), pick(0.34, 0.55)), rot_matrix(12, -14, a)), k=0.05)


def _stump(f):
    c = A([-7.4, 3.7, 0.0])
    f.add(_bark(c, A([0.05, 0.1, 1.0]), 2.1, 3.4, 51), k=0.12)
    for a in (150, 215, 280, 20):  # roots
        o = A([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        f.add(_limb([c + o * 1.6 + UP * 1.5, c + o * 2.4 + UP * 0.8, c + o * 3.1 + UP * 0.2], [0.7, 0.6, 0.45], 4), k=0.3)
    f.add(Func(_cap(c + A([-0.7, 1.1, 3.55]), (2.1, 1.75, 0.95), 5), c + A([-3.2, -1.2, 2.4]), c + A([2.0, 3.3, 5.0])), k=0.25)
    f.add(_limb([c + A([-1.9, 1.3, 3.5]), c + A([-2.4, 1.5, 2.8]), c + A([-2.4, 1.5, 2.0])], [0.8, 0.62, 0.42], 5), k=0.3)  # slipping over the edge


def _cap(c, rad, seed):
    """Pillow of snow with a flat underside."""
    e, nz = Ellipsoid(c, rad), Noise3(0.9, seed)
    return lambda X, Y, Z: smax(e(X, Y, Z) + 0.2 * nz(X * 0.7, Y * 0.7, Z * 0.7), c[2] - config.fdm_pick(0.3, 0.85) * rad[2] - 0.2 * nz(X, Y, 0 * Z) - Z, 0.2)


def _pine(f, rng):
    """Young pine: needled boughs weighed down by a ridge of snow along each."""
    pick = config.fdm_pick
    P = [A(q) for q in ((7.4, 5.6, 0.2), (7.6, 6.2, 4.0), (7.0, 6.6, 8.0), (6.5, 6.6, 11.0), (6.6, 6.4, 13.2))]
    f.add(_limb(P, [0.9, 0.75, 0.62, 0.52, pick(0.36, 0.57)]), k=0.15)
    at = lambda z: A([np.interp(z, [q[2] for q in P], [q[i] for q in P]) for i in range(3)])  # noqa: E731
    nz = Noise3(0.9, 31)
    for z, a, L in ((3.4, 250, 3.9), (3.9, 130, 4.2), (4.6, 10, 2.6), (6.2, 200, 3.7), (6.8, 305, 3.4), (7.2, 85, 3.4), (9.0, 145, 2.9), (9.4, 255, 2.8), (9.7, 20, 2.5), (11.4, 200, 1.9), (11.6, 320, 1.8), (11.8, 85, 1.8)):
        a = math.radians(a)
        o, q = A([math.cos(a), math.sin(a), 0]), A([-math.sin(a), math.cos(a), 0])
        b = at(z)
        while np.hypot(*(b + o * (L + 0.75))[:2]) > 12.2:  # keep clear of the rim
            L -= 0.1
        B = [b, b + o * L * 0.45 + UP * 0.35, b + o * L * 0.8 - UP * 0.2, b + o * L - UP * 0.75]
        f.add(_limb(B, [0.5, 0.48, 0.44, pick(0.34, 0.57)], 5), k=0.1)
        m = pick(max(2, int(L / 0.8)), max(2, int(L / 1.05)))
        for i in range(m):  # needle sprays to both sides, pointing outward and down
            t = 0.3 + 0.66 * i / (m - 1)
            c = b + o * L * t + UP * (0.35 * math.sin(math.pi * min(t / 0.9, 1)) - 0.65 * max(t - 0.5, 0))
            ln = (0.65 + 0.42 * L * (1 - t) ** 0.7) * rng.uniform(0.85, 1.1) + 0.35
            for s in (-1, 1):
                d = _n(o * 0.75 + q * s - UP * rng.uniform(0.3, 0.55))
                f.add(_limb([c, c + d * ln * 0.55 + UP * 0.1, c + d * ln], [pick(0.4, 0.57), pick(0.4, 0.57), pick(0.33, 0.57)], 3), k=0.05)
        S = [b + o * L * 0.18 + UP * 0.5, b + o * L * 0.5 + UP * 0.7, b + o * L * 0.82 + UP * 0.1]
        snow = _limb(S, [0.5, 0.4 + 0.09 * L, 0.42], 6)
        lo, hi = snow.bbox()
        f.add(Func(lambda X, Y, Z, snow=snow: snow(X, Y, Z) + 0.14 * nz(X, Y, Z), lo - 0.2, hi + 0.2), k=0.12)


# ------------------------------------------------------------------ body
def _body(f):
    pick = config.fdm_pick
    f.add(Ellipsoid(PELVIS, (2.35, 2.1, 1.9)), k=0.0)
    f.add(_limb([PELVIS, PELVIS * 0.5 + CHEST * 0.5 + A([0, 0.35, 0]), CHEST], [2.1, 1.95, 2.2]), k=0.6)
    f.add(Ellipsoid(CHEST, (3.0, 2.1, 2.7), rot_matrix(30, 0, 0)), k=0.7)
    f.add(_limb([CHEST + A([-2.6, 0.6, 1.5]), CHEST + A([0, 1.0, 2.0]), CHEST + A([2.6, 0.8, 1.6])], [1.35, 1.5, 1.35]), k=0.6)
    f.add(_limb([CHEST + A([0, 0.3, 1.8]), HEAD.p((0, 1.2, -1.2)), HEAD.p((0, 0.4, 0))], [1.7, 1.45, 1.5]), k=0.5)
    for i in range(pick(4, 0)):  # ribs of the lean old chest
        for s in (-1, 1):
            c = CHEST + A([0, -0.55 * i * 0 + 0.35 * i - 0.3, 0.5 - 0.72 * i])
            P = [f.surface_point(c, _n(A([s * math.sin(b), -math.cos(b), -0.25 - 0.1 * b])), 5.0) for b in (0.35, 0.8, 1.25)]
            if all(p is not None for p in P):
                f.sub(_limb(P, [0.1, 0.17, 0.1]), k=0.2)


def _leg(f):
    """The one leg: heavy thigh, bony knee, knotted calf, and a great splayed foot gripping the boulder."""
    pick = config.fdm_pick
    f.add(_limb([PELVIS + A([0.1, -0.2, -0.3]), PELVIS * 0.5 + KNEE * 0.5 + UP * 0.1, KNEE], [2.15, 2.05, 1.45]), k=0.6)
    f.add(_limb([KNEE, KNEE * 0.55 + ANKLE * 0.45 + A([0, 0.35, -0.15]), ANKLE], [1.4, 1.5, 0.95]), k=0.3)
    f.add(Ellipsoid(KNEE + A([0, -0.65, 0.05]), (1.1, 0.9, 1.15)), k=0.3)
    for i in range(pick(2, 0)):  # skin wrinkled over the kneecap
        f.sub(_limb([KNEE + A([-1.0, -0.95, 0.95 - 1.75 * i]), KNEE + A([0, -1.62 + 0.1 * i, 0.75 - 1.5 * i]), KNEE + A([1.0, -0.95, 0.95 - 1.75 * i])], [0.1, 0.17, 0.1]), k=0.15)
    f.add(_limb([KNEE * 0.35 + ANKLE * 0.65 + A([0, 0.9, 0.2]), ANKLE + A([0, 0.75, -0.6])], [0.6, 0.5]), k=0.3)  # tendon
    z = ROCK_TOP
    heel, ball = ANKLE + A([0, 0.85, -1.35]), A([0.35, -1.1, z + 0.75])
    f.add(_limb([ANKLE, heel], [1.0, 1.1]), k=0.3)
    f.add(_limb([ANKLE + A([0, -0.3, -0.4]), ANKLE * 0.5 + ball * 0.5 + UP * 0.1, ball], [1.05, 1.05, 0.9]), k=0.4)
    f.add(_limb([heel, ball], [1.0, 0.85]), k=0.4)
    f.add(Ellipsoid(ball, (1.95, 1.35, 0.85), rot_matrix(8, 0, 0)), k=0.4)
    for s in (-1, 1):
        f.add(Sphere(ANKLE + A([s * 0.85, 0.1, -0.1]), 0.5), k=0.2)
    for i in range(5):  # toes spread and curled over the edge, the big toe on his left
        x = (-1.75, -0.95, -0.15, 0.7, 1.85)[i]
        r, ln = (0.46, 0.5, 0.52, 0.55, 0.78)[i], (1.5, 1.9, 2.15, 2.3, 2.2)[i]
        r = max(r, pick(0, 0.54))
        b = A([0.35 + x * 0.85, -1.5, z + 0.75])
        P = [b, b + A([x * 0.16, -ln * 0.5, 0.25]), b + A([x * 0.26, -ln, -0.2]), b + A([x * 0.28, -ln - 0.15, -0.75])]
        f.add(_limb(P, [r, r * pick(0.95, 1.0), r, r * pick(0.8, 0.95)], 5), k=0.08)
        if not config.FDM:  # nail
            f.add(Ellipsoid(P[2] + A([0, -r * 0.55, r * 0.55]), (r * 0.62, r * 0.55, r * 0.4), rot_matrix(40, 0, 0)), k=0.02)


def _hand(f, wr, d, n, side, curls, spread, thumb=(0.9, 0.5)):
    """Knuckly old hand. d: finger direction, n: palm side, side: +1 if the thumb lies toward cross(d, n)."""
    pick = config.fdm_pick
    d = _n(d)
    n = _n(A(n, float) - d * float(np.dot(n, d)))
    w = np.cross(d, n) * side
    f.add(Ellipsoid(wr + d * 0.95, (1.15, 0.6, 1.3), np.stack([np.cross(n, d), n, d], 1)), k=0.3)
    r = pick(0.38, 0.57)
    for i, c in enumerate(curls):
        e = _n(d + w * spread * (1.5 - i))
        p = wr + d * (1.85 - 0.12 * abs(i - 1)) + w * (1.5 - i) * pick(0.62, 0.7)
        P, a = [p - e * 0.5, p], 0.0
        for q, ln in enumerate((1.2, 0.95, 0.8)):
            a += c * (0.6, 1.1, 0.9)[q]
            p = p + (e * math.cos(a) + n * math.sin(a)) * ln * (1.05, 1.12, 1.05, 0.88)[i]
            P.append(p)
        f.add(_limb(P, [r, r * 1.05, r, r * 0.95, pick(0.33, 0.57)], 4), k=0.04)
        for q in (1, 2, 3):
            f.add(Sphere(P[q] - n * 0.08, r * 1.2), k=0.06)
    a, b = thumb
    p = wr + d * 0.4 + w * 0.7
    u = _n(d * math.cos(a) + w * math.sin(a) + n * 0.3)
    v = _n(u + n * b + d * 0.4)
    f.add(_limb([p, p + u * 1.1, p + u * 1.1 + v * 1.05], [0.55, pick(0.46, 0.55), pick(0.35, 0.57)], 5), k=0.08)


def _arm(f, sh, el, wr):
    f.add(Sphere(sh, 1.25), k=0.6)
    f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.15, 1.05, 0.8]), k=0.4)
    f.add(_limb([el, el * 0.62 + wr * 0.38, wr], [0.85, 0.95, 0.58]), k=0.25)
    f.add(Sphere(el + _n(el * 2 - sh - wr) * 0.35, 0.65), k=0.2)  # bony elbow
    if not config.FDM:  # sinews
        d = _n(wr - el)
        e = _n(np.cross(d, (0.3, 0.2, 1.0)))
        for b in (0.3, 1.4, 2.5):
            o = e * math.cos(b) + np.cross(d, e) * math.sin(b)
            f.add(_limb([el * 0.7 + wr * 0.3 + o * 0.72, el * 0.4 + wr * 0.6 + o * 0.6, wr + o * 0.42], [0.2, 0.24, 0.2], 4), k=0.15)


def _staff(f):
    """A gnarled branch: burls, a twist of bark, stubs of twigs and a forked head."""
    pick = config.fdm_pick
    nz = Noise3(0.8, 77)
    t = _limb(STAFF, [0.55, 0.6, 0.56, 0.62, 0.55], 8)
    lo, hi = t.bbox()
    amp = pick(0.12, 0.05)
    f.add(Func(lambda X, Y, Z: t(X, Y, Z) + amp * nz(X * 1.5, Y * 1.5, Z * 0.4), lo - 0.2, hi + 0.2), k=0.03)
    for q, r in ((STAFF[1], 0.85), (STAFF[3], 0.9), (STAFF[1] * 0.5 + STAFF[2] * 0.5 + A([0.1, 0, 0]), 0.72)):
        f.add(Sphere(q + A([0.15, -0.1, 0]), r), k=0.25)
    e = STAFF[4]
    f.add(_limb([e - UP * 0.4, e + A([0.9, 0.2, 1.3]), e + A([0.8, 0.5, 2.8])], [0.55, 0.48, pick(0.34, 0.57)], 5), k=0.12)
    f.add(_limb([e - UP * 0.4, e + A([-1.1, -0.1, 0.9]), e + A([-1.5, -0.5, 2.1])], [0.52, 0.46, pick(0.34, 0.57)], 5), k=0.12)
    for q, d in ((STAFF[1], (-0.8, -0.3, 0.7)), (STAFF[3], (0.7, -0.6, 0.6))):
        f.add(Cone(q, q + _n(d) * 1.7, 0.5, pick(0.38, 0.57)), k=0.12)


def _firewood(f, rng):
    """Load of branches roped across his back."""
    pick = config.fdm_pick
    c = A([0.1, 5.1, 16.9])
    d = _n(A([1.0, 0.06, 0.1]))
    v = _n(A([0, 0.35, 1.0]))
    s = np.cross(v, d)
    r = 0.88
    rows = ((-1, (-0.5, 0.5)), (0, (-1.0, 0.0, 1.0)), (1, (-0.5, 0.5)))
    k = 0
    for i, xs in rows:
        for x in xs:
            q = c + v * i * r * 1.62 + s * x * r * 1.88
            L0, L1 = rng.uniform(4.3, 5.4, 2)
            w = s * rng.uniform(-0.3, 0.3) + v * rng.uniform(-0.3, 0.3)
            f.add(_bark(q - d * L0, _n(d + w * 0.1), r, L0 + L1, 60 + k), k=0.03)
            if k in (1, 4, 6):
                e = q + d * (L1 - 1.6 if k != 4 else -L0 + 1.7)
                f.add(Cone(e, e + _n(v * (1.0 if i >= 0 else -0.6) + s * 0.4 + d * 0.5) * 1.7, 0.5, pick(0.4, 0.57)), k=0.08)
            k += 1
    for t in (-2.3, 2.3):  # ropes round the load, then over the shoulders
        P = []
        for a in np.linspace(0, 2 * math.pi, 25)[:-1]:
            o = s * math.cos(a) + v * math.sin(a)
            p = f.surface_point(c + d * t, o, 3.6)
            P.append((p if p is not None else c + d * t + o * 2.4) + o * 0.02)
        f.add(_limb(P + P[:1], [pick(0.33, 0.57)] * 25, 3), k=0.04)
    for s_ in (-1, 1):
        o = CHEST
        P = [c + A([s_ * 2.0, -0.6, 1.6])]
        for b in np.linspace(0.15, 1.0, 6):
            a = math.pi * b
            q = f.surface_point(o + A([s_ * 1.95, 0.4, 0.4]), (0, math.cos(a), math.sin(a) + 0.05), 4.5)
            if q is not None:
                P.append(q)
        f.add(_limb(P, [pick(0.4, 0.57)] * len(P), 4), k=0.05)


def _belt(f):
    pick = config.fdm_pick
    c = PELVIS + A([0, -0.1, 1.3])
    for z in (-0.3, 0.35):
        P = []
        for a in np.linspace(0, 2 * math.pi, 29)[:-1]:
            o = A([math.sin(a), -math.cos(a), 0.0])
            q = f.surface_point(c + UP * z, _n(o + A([0, 0, 0.15 * o[1]])), 4.0)
            P.append(q if q is not None else c + o * 2.3)
        f.add(_limb(P + P[:1], [pick(0.4, 0.5)] * 29, 3), k=0.05)
    g = PELVIS + A([3.1, -1.4, 0.0])  # gourd on his left hip
    f.add(Ellipsoid(g - UP * 0.9, (1.1, 1.05, 1.15)), k=0.05)
    f.add(Sphere(g + UP * 0.55, 0.72), k=0.25)
    f.add(Cone(g + UP * 1.1, g + UP * 1.7, 0.42, 0.42), k=0.05)
    f.add(_limb([g + UP * 0.05 + A([0.45, -0.3, 0]), g + A([0, -0.6, 0.9]), PELVIS + A([1.9, -1.4, 1.4])], [pick(0.32, 0.5)] * 3, 5), k=0.06)


# ------------------------------------------------------------------ head
def _head(f, rng):
    global HEAD_TOP
    K, pick = HEAD, config.fdm_pick
    tube = lambda P, r, k: ("add", _limb([K.p(q) for q in P], r, 6), k)  # noqa: E731
    E = A([0, -1.75, 0.85])  # the eye
    M = A([0, -2.3, -2.55])  # the mouth
    ops = [("add", K.ell((0, 0.4, 0.8), (2.45, 2.6, 2.5)), 0.3),
           ("add", K.ell((0, -0.9, 0.3), (2.3, 1.5, 2.2)), 0.4),
           ("add", K.ell((0, -1.1, -2.2), (1.9, 1.75, 2.0)), 0.5)]
    for s in (-1, 1):
        ops += [("add", K.ell((s * 1.6, -1.65, -0.85), (0.85, 0.9, 0.65), rot_matrix(0, s * 25, 0)), 0.3),  # cheekbones
                ("add", K.ell((s * 2.5, 0.2, 0.2), (0.45, 0.75, 1.05), rot_matrix(0, 0, s * 25)), 0.12),  # ears
                ("sub", K.ell((s * 2.95, -0.1, 0.3), (0.3, 0.42, 0.65), rot_matrix(0, 0, s * 25)), 0.1)]
    # one great eye: ball, raised iris, pupil, heavy lids
    ops += [("sub", K.ell(E + A([0, -0.9, 0]), (1.8, 1.05, 1.5)), 0.2), ("add", K.sphere(E + A([0, 0.05, 0]), 1.6), 0.02),
            ("add", K.ell(E + A([0, -1.2, -0.05]), (0.92, 0.5, 0.92)), 0.02), ("sub", K.sphere(E + A([0, -1.8, -0.05]), pick(0.48, 0.5)), 0.03)]
    if not config.FDM:
        ops.append(("add", K.sphere(E + A([0.26, -1.52, 0.24]), 0.24), 0.02))  # glint
    lid = lambda up, x, y: [(-x, E[1] - 0.2, E[2] - 0.05), (-x * 0.62, E[1] - 1.1 - y, E[2] + up * 0.72), (0, E[1] - 1.42 - y, E[2] + up), (x * 0.62, E[1] - 1.1 - y, E[2] + up * 0.72), (x, E[1] - 0.2, E[2] - 0.05)]  # noqa: E731
    ops += [tube(lid(1.38, 1.8, -0.05), [0.34, 0.42, 0.46, 0.42, 0.34], 0.1), tube(lid(-1.25, 1.8, -0.05), [pick(0.28, 0.42), pick(0.33, 0.44), pick(0.35, 0.46), pick(0.33, 0.44), pick(0.28, 0.42)], 0.08)]
    if not config.FDM:  # bags under it
        ops.append(tube(lid(-1.72, 1.9, -0.1), [0.18, 0.26, 0.28, 0.26, 0.18], 0.12))
    # hooked nose with flaring nostrils
    ops += [tube([(0, -2.85, -0.45), (0, -3.45, -0.8), (0, -3.65, -1.2)], [0.42, 0.55, 0.52], 0.2)]
    for s in (-1, 1):
        ops += [("add", K.ell((s * 0.58, -3.0, -0.95), (0.42, 0.5, 0.36)), 0.12), ("sub", K.sphere((s * 0.42, -3.3, -1.27), pick(0.19, 0.2)), 0.05)]
    # the bellow
    ops += [("sub", K.ell(M + A([0, -0.4, 0]), (pick(1.45, 1.25), pick(1.6, 1.15), pick(1.32, 1.15))), 0.12)]
    ring = [M + A([1.55 * math.sin(a), -0.72 + 0.42 * math.sin(a) ** 2 + 0.12 * math.cos(a), 1.4 * math.cos(a)]) for a in np.linspace(0, 2 * math.pi, 21)]
    ops.append(tube(ring, [pick(0.32, 0.5)] * 21, 0.12))
    ops.append(tube([M + A([0, 0.9, -0.9]), M + A([0, 0.1, -0.8]), M + A([0.1, -0.65, -0.85]), M + A([0.2, -1.1, -1.25])], [0.65, 0.6, 0.56, 0.46], 0.08))
    for x, up, ln, r in ((-0.75, 1, 0.75, 0.3), (0.2, 1, 0.62, 0.32), (0.85, 1, 0.55, 0.28), (-0.62, -1, 0.7, 0.3), (0.78, -1, 0.8, 0.3)):
        if config.FDM and up < 0:
            continue
        z = 1.25 * math.sqrt(1 - (x / 1.5) ** 2)
        p = M + A([x, -0.5 + 0.3 * x * x, up * z])
        ops.append(("add", K.cone(p, p + A([-0.1 * x, 0.0, -up * ln]), pick(r, 0.42), pick(r * 0.85, 0.4)), 0.03))
    for s in (-1, 1):
        for i in range(pick(2, 0)):  # folds pulled round the mouth
            ops.append(tube([(s * (0.95 + 0.38 * i), -2.75 + 0.35 * i, -0.75), (s * (1.75 + 0.3 * i), -2.2 + 0.45 * i, -1.7), (s * (1.75 + 0.3 * i), -2.0 + 0.45 * i, -2.8)], [0.18, 0.26, 0.18], 0.12))
    f.apply_ops(ops)
    if not config.FDM:  # furrowed forehead
        for i in range(2):
            f.sub(_limb([K.p((-1.3, -1.75, 2.45 + 0.42 * i)), K.p((0, -2.15 + 0.3 * i, 2.62 + 0.42 * i)), K.p((1.3, -1.75, 2.45 + 0.42 * i))], [0.08, 0.15, 0.08]), k=0.12)
    w = pick(0.5, 0.74)

    def hair(p, t, ln, bend, wd=1.0, k=0.06, wob=0.1):
        t = _n(t)
        x = np.cross(A(bend, float), t)
        x = x if np.linalg.norm(x) > 0.05 else np.cross(t, (0.3, 0.2, 1.0))
        f.add(lock(K.p(p), K.R @ t, ln, w * wd * rng.uniform(0.9, 1.15), K.R @ _n(x), K.R @ _n(bend), t=0.45, wob=rng.uniform(-wob, wob)), k=k)
    # shaggy brow, bristling up clear of the eye
    n = pick(10, 6)
    for i in range(n):
        x = (i / (n - 1) - 0.5) * 3.6
        hair((x, -2.1 + 0.16 * x * x, 2.55 - 0.2 * x * x), (0.5 * x, -0.5, 0.9), rng.uniform(1.3, 1.8), (0.9 * np.sign(x), 0.5, 0.1), 0.9)
    # hair streaming back from the shout, wilder toward the ends
    c0, rad = A([0, 0.4, 0.8]), A([2.45, 2.6, 2.5])
    rows = pick((42, 58, 76, 96, 118, 142, 166), (48, 74, 102, 132, 162))
    for i, el in enumerate(rows):
        n = pick(10, 6)
        for j in range(n):
            b = math.radians((j / (n - 1) - 0.5) * 165 + 7 * (-1) ** i)
            e = math.radians(el)
            q = A([math.sin(b), -math.cos(e) * math.cos(b), math.sin(e) * math.cos(b)])
            if q[2] < 0.42 and q[1] < 0.1:
                continue
            nr = _n(q)
            t = A([0.7 * q[0], math.sin(e) + 0.35, math.cos(e) * 0.8 + 0.1])
            t = _n(t - nr * float(np.dot(t, nr)))
            hair(c0 + rad * nr * 0.93, t + nr * rng.uniform(0.35, 0.8), rng.uniform(2.6, 3.8), (0.5 * q[0], 0.8, rng.uniform(-0.7, 0.3)), wob=0.2)
    for s in (-1, 1):  # side whiskers from the ears to the jaw
        n = pick(7, 5)
        for i in range(n):
            t = i / (n - 1)
            for b in range(2):
                hair((s * (2.1 - 0.35 * t), -0.75 - 0.35 * t + 0.75 * b, -0.6 - 2.9 * t), (s * 0.8, 0.35 + 0.3 * b, -0.7), rng.uniform(2.3, 3.1), (0.35, 0.5, -0.8), k=0.08)
    # moustache, blown out to both sides
    for s in (-1, 1):
        for i in range(pick(3, 2)):
            f.add(_limb([K.p(q) for q in ((s * 0.35, -3.05, -1.35 + 0.05 * i), (s * (1.35 + 0.1 * i), -2.95 + 0.1 * i, -1.35 - 0.28 * i), (s * (2.3 + 0.1 * i), -2.55, -2.0 - 0.45 * i), (s * (3.0 - 0.1 * i), -2.75, -2.7 - 0.6 * i))], [0.36, pick(0.42, 0.56), pick(0.38, 0.57), pick(0.32, 0.57)], 5), k=0.05)
    # beard: tiers from the chin, blown to his left
    for row, (m, ln) in enumerate(((pick(8, 5), 4.8), (pick(9, 6), 3.8), (pick(8, 5), 2.7))):
        for i in range(m):
            x = (i / (m - 1) - 0.5) * (2.6 + 0.2 * row)
            p = A([x, -1.9 - 0.42 * row + 0.16 * x * x, -4.0 + 0.12 * row + 0.12 * x * x])
            l1 = ln * rng.uniform(0.85, 1.12) * (1 - 0.1 * abs(x))
            sw = rng.uniform(-0.25, 0.25)
            P = [p, p + A([0.12 * x + 0.1, -0.35, -0.33 * l1]), p + A([0.3 * x + 0.5 + sw, -0.35, -0.68 * l1]), p + A([0.32 * x + 1.5 + sw, -0.9 - 0.2 * row, -0.98 * l1])]
            f.add(_limb([K.p(q) for q in P], [0.46, pick(0.52, 0.62), pick(0.46, 0.58), pick(0.32, 0.57)], 6), k=0.05)
    HEAD_TOP = float(K.p((0, 0.4, 3.4))[2])


def build(seed=7575):
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    h = config.vox(0.1)
    f = Field((-R, -R, -0.7), (R, R, 28.0), h)
    g = Field((-R, -R, -0.7), (R, R, 15.5), h)
    # ---- the clearing
    g.add(_snow(R_top, seed))
    g.add(_rock(ROCK, (3.9, 4.7, ROCK_TOP - ROCK[2]), seed + 1, 15), k=0.25)
    g.add(_rock((0.6, -0.7, 0.3), (4.4, pick(3.1, 3.7), ROCK_TOP + 0.05 - 0.3), seed + 6, 16), k=0.12)  # ledge under the foot
    g.add(_rock((3.6, 3.2, 0.2), (2.4, 2.2, 1.5), seed + 2, 12), k=0.2)
    g.add(_rock((-9.0, -2.6, 0.2), (1.5, 1.9, 1.3), seed + 3, 11), k=0.15)
    for c, r in ((ROCK + A([-1.9, 2.4, 2.05]), (1.5, 1.7, 0.6)), (A([4.3, 3.4, 1.75]), (1.5, 1.3, 0.6)), (A([-9.0, -2.6, 1.55]), (1.1, 1.5, 0.55))):
        g.add(Func(_cap(c, r, 9), c - A(r) - 0.3, c + A(r) + 0.3), k=0.15)
    for x, y, a in STEPS:
        _footprint(g, x, y, a)
    _split_log(g, rng)
    _stump(g)
    _pine(g, rng)
    # ---- the old man
    _body(f)
    _leg(f)
    sr, er, wr = CHEST + A([-2.7, 0.3, 1.4]), A([-6.6, 0.2, 14.0]), HAND_R + A([0.35, 1.25, 0.1])
    sl, el, wl = CHEST + A([2.7, 0.4, 1.5]), A([6.5, 1.3, 15.6]), A([8.5, -1.2, 18.6])
    _arm(f, sr, er, wr)
    _arm(f, sl, el, wl)
    snap = copy.copy(f)
    snap.d = f.d.copy()

    def straw(a, b, rows, n, flow, L, rmax, skip=None, w=0.46, **k):
        _coat(f, snap, rng, a, b, pick(rows, max(2, round(rows * 0.7))), pick(n, round(n * 0.62)), flow, L, pick(w, 0.74), rmax, skip, **k)
    # straw skirt, then the cape in tiers from the hem up
    straw(PELVIS + A([0, 0, -0.6]), PELVIS + A([0, 0, 1.2]), 3, 22, (0, 0.05, -1), 3.4, 5.0, lift=0.45, droop=0.5)
    straw(PELVIS + A([0, 0.2, 1.6]), CHEST + A([0, 0.6, 0.6]), 4, 24, (0, 0.25, -1), 3.6, 5.0, lambda t, d: d[1] < 0.15, lift=0.4, droop=0.6)
    for s, a, b in ((-1, sr, er), (1, sl, el)):
        straw(CHEST + A([s * 0.8, 0.6, 1.7]), a + (b - a) * 0.55, 5, 14, _n(b - a) * 0.6 - UP * 0.8, 3.3, 4.0, lambda t, d: d[2] < -0.35 or d[1] < -0.75, lift=0.35, droop=0.7)
    straw(HEAD.p((0, 1.6, -1.0)), CHEST + A([0, 0.9, 1.6]), 2, 16, (0, 0.8, -0.8), 3.0, 5.0, lambda t, d: d[1] < 0, lift=0.4)
    # hair on the shin and forearms
    straw(KNEE * 0.8 + ANKLE * 0.2, KNEE * 0.25 + ANKLE * 0.75, 4, 11, ANKLE - KNEE, 1.7, 3.0, w=0.4, lift=0.2, droop=0.4)
    _belt(f)
    _firewood(f, rng)
    _hand(f, wl, A([0.35, -0.45, 1.0]), A([-0.2, -1.0, -0.2]), 1, (0.22, 0.12, 0.2, 0.38), 0.3)
    _staff(f)
    _fist(f, HAND_R, STAFF[3] - STAFF[1], A([0.35, 1.0, 0]), 0.56, 1)
    _head(f, rng)
    s_ = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[s_] = -smax(-f.d[s_], -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:6]])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the head above the base top (hair and branch excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamajijii.py",
#  "items": [
#   {"id": "detail:yamajijii", "name": "Yama-jijii", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/yamajijii.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "forest", "mountain"],
#     "features": ["long white beard", "one great eye", "one leg", "shattering shout", "single footprints", "snow", "snow-laden pine", "split log", "wild hair"],
#     "gear": ["firewood bundle", "gourd", "straw cape", "walking branch"],
#     "origin": ["japanese"],
#     "pose": ["landed on a boulder on his one leg, leaning on a branch, bellowing at a log that splits apart"],
#     "race": ["yamajijii"],
#     "role": ["mountain hermit"]}}
#  ]}
# ///
