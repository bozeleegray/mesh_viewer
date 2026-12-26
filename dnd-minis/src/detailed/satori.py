"""Satori, Medium, 25 mm base: the mind-reading ape of the mountains of Hida and Mino in Japanese folklore. It comes to a
woodcutter's fire, says each of his thoughts aloud before he can, and mocks him for them, until something nobody had
thought of happens: the branch he is bending over the fire slips and whips it in the face, and it runs from people whose
hands do things their minds never planned.

Second detail pass, sculpted from scratch:
- Pose: squatting on the woodcutter's felled log, toes hooked over its edge, one hand arched over its head to tap the
  temple with a finger; the other long arm points straight at whoever is thinking.
- Head: a macaque's bare, heart-shaped face with a heavy brow, one side cocked, wide eyes, a flat nose, round ears and a
  broad, toothy grin with folds up the cheeks; crest swept back, ruff and beard.
- Body: bare chest, belly, palms and soles; overlapping locks down the back, arms, flanks and legs.
- Base: the log with furrowed bark, growth rings and a hatchet bitten into it; a fire in a ring of stones; a branch bent
  over the fire that has just slipped and is springing up at the ape; a finished snowshoe; a roped bundle of split wood;
  maple leaves.
In FDM the locks are fewer and thicker, the bark is shallower, and the cheek folds and small creases are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import copy
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.barlgura import _coat, lock
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import _ground, _leaf, _rock

META = {"name": "Satori", "diam": 25.0, "size": "M", "height": 22.8, "color": (150, 118, 88)}
TAGS = {"category": "monster", "race": "satori", "creature_type": "fey", "role": "mind reader",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["shaggy ape", "knowing grin", "reads thoughts", "felled log", "campfire", "hatchet", "snowshoe"],
        "pose": "squatting on a felled log, tapping its temple and pointing at the viewer"}
HEAD_TOP = None
A = np.array
UP = A([0, 0, 1.0])
LOG_A, LOG_B, LOG_R = A([-10.6, 3.2, 3.0]), A([10.4, 4.6, 3.2]), 3.15
LOG_D = _n(LOG_B - LOG_A)
PELVIS = A([0.0, 5.0, 9.3])
BELLY = A([0.0, 3.2, 11.6])
CHEST = A([0.0, 1.2, 15.2])
HEAD = Local((-0.2, -2.5, 19.4), rot_matrix(6, 7, -9), 1.06)
FIRE = A([4.6, -6.6, 0.3])


def _on_log(x, out=0.0):
    """Point on top of the log at x."""
    t = (x - LOG_A[0]) / (LOG_B[0] - LOG_A[0])
    return LOG_A + (LOG_B - LOG_A) * t + UP * (LOG_R + out)


# ------------------------------------------------------------------ hands and feet
def _hand(f, wr, d, n, side, curls, spread=0.12, thumb=(0.9, 0.5)):
    """Long ape's hand. d: finger direction, n: palm side, side: +1 if the thumb lies toward cross(d, n).
    curls: bend per joint (radians) of the index, middle, ring and little finger."""
    pick = config.fdm_pick
    d = _n(d)
    n = _n(A(n, float) - d * float(np.dot(n, d)))
    w = np.cross(d, n) * side
    M = np.stack([np.cross(n, d), n, d], 1)
    f.add(Ellipsoid(wr + d * 1.0, (1.12, 0.62, 1.35), M), k=0.3)
    r = pick(0.42, 0.54)
    for i, c in enumerate(curls):
        x = (1.5 - i) * pick(0.62, 0.7)
        e = _n(d + w * spread * (1.5 - i))
        p = wr + d * (1.95 - 0.12 * abs(i - 1)) + w * x
        P, a = [p - e * 0.5, p], 0.0
        for q, ln in enumerate((1.25, 0.95, 0.75)):
            a += c * (0.8, 1.1, 0.8)[q]
            p = p + (e * math.cos(a) + n * math.sin(a)) * ln * (1.1, 1.05, 1.0, 0.82)[i]
            P.append(p)
        f.add(_limb(P, [r, r * 1.05, r, r * 0.95, pick(0.33, 0.52)], 4), k=0.04)
        f.add(Sphere(P[1] - n * 0.12, r * 1.18), k=0.08)
        f.add(Sphere(P[2] - (n * math.cos(c) - e * math.sin(c)) * 0.06, r * 1.1), k=0.06)
    p = wr + d * 0.5 + w * 0.75
    a, b = thumb
    u = _n(d * math.cos(a) + w * math.sin(a) + n * 0.35)
    v = _n(u + n * b + d * 0.4)
    f.add(_limb([p, p + u * 1.0, p + u * 1.0 + v * 1.0], [0.55, pick(0.46, 0.55), pick(0.35, 0.53)], 5), k=0.08)


def _foot(f, s, an, yaw):
    """Grasping foot on the log: four long toes hooked over its front edge and a thumb-like big toe."""
    pick = config.fdm_pick
    L = Local(an, rot_matrix(0, 0, yaw))
    f.add(_limb([an + UP * 0.3, L.p((0, 0.7, -0.75))], [0.95, 0.85]), k=0.3)
    f.add(L.ell((0, -0.7, -0.75), (1.15, 2.0, 0.62), rot_matrix(6, 0, 0)), k=0.3)
    for i in range(4):
        x = s * (-0.75 + 0.62 * i)
        ln = (1.0, 1.05, 0.95, 0.8)[i]
        P = [L.p((x * 0.9, -1.9, -0.75)), L.p((x * 1.1, -1.9 - 1.25 * ln, -0.65)), L.p((x * 1.2, -1.9 - 2.1 * ln, -1.35)), L.p((x * 1.22, -1.9 - 2.25 * ln, -2.35))]
        f.add(_limb(P, [0.5, pick(0.46, 0.54), pick(0.43, 0.54), pick(0.33, 0.52)], 5), k=0.05)
        f.add(Sphere(P[1] + UP * 0.08, pick(0.5, 0.56)), k=0.06)
    P = [L.p((-s * 0.7, -0.4, -0.8)), L.p((-s * 1.6, -1.4, -0.65)), L.p((-s * 1.9, -2.4, -1.1))]
    f.add(_limb(P, [0.6, 0.5, pick(0.38, 0.54)], 5), k=0.1)


# ------------------------------------------------------------------ body
TAP_D, TAP_N, TAP_C = _n(A([-0.93, -0.12, 0.3])), A([-0.3, 0.15, -1.0]), 0.5  # tapping hand: direction, palm side, bend of the index


def _tap_wrist():
    """Wrist of the tapping hand, solved so that the tip of its index finger lands on the temple (lengths as in _hand)."""
    n = _n(TAP_N - TAP_D * float(np.dot(TAP_N, TAP_D)))
    w = np.cross(TAP_D, n)
    e = _n(TAP_D + w * 0.2 * 1.5)
    q, a = TAP_D * 1.83 + w * 1.5 * config.fdm_pick(0.62, 0.7), 0.0
    for k, ln in ((0.8, 1.25), (1.1, 0.95), (0.8, 0.75)):
        a += TAP_C * k
        q = q + (e * math.cos(a) + n * math.sin(a)) * ln * 1.1
    return HEAD.p((2.35, -0.9, 1.75)) - q


def _pose():
    legs = {s: (PELVIS + A([s * 1.7, -0.4, 0.2]), A([s * 5.3, -1.3, 12.4]), _on_log(s * 3.7, 1.35) + A([0, -0.7, 0])) for s in (-1, 1)}
    arms = {1: (CHEST + A([3.3, 0.3, 1.5]), A([7.3, -2.2, 14.6]), _tap_wrist()),
            -1: (CHEST + A([-3.3, 0.2, 1.4]), A([-7.3, -0.6, 14.9]), A([-5.6, -5.0, 15.7]))}
    return legs, arms


def _body(f, legs, arms):
    pick = config.fdm_pick
    f.add(Ellipsoid(PELVIS, (2.9, 2.3, 2.1)), k=0.0)
    f.add(Ellipsoid(BELLY, (2.75, 2.5, 2.7), rot_matrix(28, 0, 0)), k=0.7)
    f.add(Ellipsoid(CHEST, (3.35, 2.5, 3.0), rot_matrix(24, 0, 0)), k=0.8)
    f.add(_limb([CHEST + A([0, 0.6, 1.6]), CHEST + A([0, -1.2, 3.0]), HEAD.p((0, 0.9, 0))], [2.3, 1.95, 1.8]), k=0.8)
    for s in (-1, 1):
        f.add(Ellipsoid(CHEST + A([s * 1.35, -1.95, 0.1]), (1.5, 0.8, 1.15), rot_matrix(20, 0, s * 18)), k=0.3)  # breast
        f.add(Sphere(CHEST + A([s * 1.6, -2.72, -0.25]), 0.3), k=0.1)
        hip, kn, an = legs[s]
        f.add(_limb([hip, hip * 0.5 + kn * 0.5 + A([0, 0, 0.3]), kn], [1.85, 1.75, 1.25]), k=0.6)
        f.add(_limb([kn, kn * 0.55 + an * 0.45 + A([0, 0.5, 0]), an], [1.2, 1.15, 0.8]), k=0.3)
        f.add(Sphere(kn + A([0, -0.3, 0.2]), 1.2), k=0.3)
        sh, el, wr = arms[s]
        f.add(Sphere(sh, 1.65), k=0.7)
        f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.5, 1.3, 1.05]), k=0.4)
        f.add(_limb([el, el * 0.6 + wr * 0.4, wr], [1.05, 1.1, 0.72]), k=0.3)
    for i in range(pick(3, 0)):  # creases of the squeezed belly
        z = 12.6 - 0.95 * i
        y = f.surface_point(A([0, 3.0, z]), (0, -1.0, 0), 6.0)
        if y is not None:
            f.sub(_limb([y + A([-1.7, 0.75, 0.3]), y + A([0, 0.02, 0]), y + A([1.7, 0.75, 0.3])], [0.1, 0.2, 0.1]), k=0.18)


# ------------------------------------------------------------------ head
def _head(f, rng):
    global HEAD_TOP
    K, pick = HEAD, config.fdm_pick
    tube = lambda P, r, k: ("add", _limb([K.p(q) for q in P], r, 6), k)  # noqa: E731
    ops = [("add", K.ell((0, 0.4, 0.6), (2.5, 2.6, 2.45)), 0.3),
           ("add", K.ell((0, -1.2, -0.1), (2.2, 1.35, 2.2)), 0.4),
           ("add", K.ell((0, -1.95, -1.3), (1.95, 1.5, 1.3)), 0.4),
           ("add", K.ell((0, -1.6, -2.25), (1.45, 1.35, 0.8)), 0.35)]
    for s in (-1, 1):
        ops += [("add", K.ell((s * 1.6, -1.9, -0.45), (0.75, 0.75, 0.6)), 0.3),  # cheekbones
                ("sub", K.ell((s * 0.98, -2.75, 0.5), (0.85, 0.7, 0.72)), 0.15),
                ("add", K.sphere((s * 0.98, -2.0, 0.48), 0.78), 0.02),
                ("sub", K.sphere((s * 0.93, -2.86, 0.48), pick(0.29, 0.31)), 0.02)]
        lift = 0.45 if s > 0 else 0.0  # one brow cocked
        ops += [tube([(s * 0.15, -2.75, 0.95), (s * 0.95, -2.7, 1.5 + lift), (s * 1.75, -2.05, 1.35 + lift), (s * 2.05, -1.35, 0.75)], [0.42, 0.44, 0.42, 0.36], 0.32),
                tube([(s * 0.35, -2.55, 0.05), (s * 1.0, -2.7, -0.32), (s * 1.7, -2.15, 0.05)], [pick(0.22, 0.42), pick(0.26, 0.44), pick(0.22, 0.42)], 0.1)]
        if not config.FDM:
            ops.append(tube([(s * 0.35, -2.55, 0.85), (s * 0.98, -2.66, 1.17), (s * 1.7, -2.1, 0.85)], [0.2, 0.23, 0.2], 0.06))
        # ears
        ops += [("add", K.ell((s * 3.15, -0.35, 0.45), (0.85, 0.7, 1.3), rot_matrix(0, s * 12, s * 25)), 0.12),
                ("sub", K.ell((s * 3.3, -0.98, 0.45), (0.5, 0.5, 0.85), rot_matrix(0, s * 12, s * 25)), 0.12)]
    ops += [("add", K.ell((0, -2.75, 0.1), (0.42, 0.5, 0.8)), 0.2), ("add", K.ell((0, -3.25, -0.42), (0.72, 0.42, 0.36)), 0.12)]
    for s in (-1, 1):
        ops.append(("sub", K.ell((s * 0.34, -3.62, -0.5), (pick(0.2, 0.24), 0.3, 0.17), rot_matrix(0, s * 20, 0)), 0.05))
    # the grin: a wide crescent cut in the muzzle, two rows of teeth, lips
    arc = lambda dz, dy, x=1.0: [(x * -1.95, -2.2 + dy, -0.62 + dz * 0.2), (x * -1.3, -3.0 + dy, -1.3 + dz * 0.8), (0, -3.42 + dy, -1.62 + dz), (x * 1.3, -3.0 + dy, -1.3 + dz * 0.8), (x * 1.95, -2.2 + dy, -0.62 + dz * 0.2)]  # noqa: E731
    ops.append(("sub", _limb([K.p(q) for q in arc(0, 0)], [0.24, 0.6, 0.72, 0.6, 0.24], 6), 0.05))
    ops.append(tube(arc(0, 0.62), [0.3, 0.55, 0.62, 0.55, 0.3], 0.02))
    n = pick(8, 6)
    for i in range(n):
        x = (i / (n - 1) - 0.5) * 2.7
        y = -2.98 + 0.27 * x * x * 0.85
        for dz, r in ((0.3, 0.36), (-0.34, 0.33)):
            ops.append(("add", K.ell((x, y - 0.14, -1.6 + 0.24 * x * x + dz * (1 - 0.12 * x * x)), (pick(0.215, 0.28), 0.32, r)), 0.02))
    ops += [tube(arc(0.82, 0.12), [pick(0.22, 0.34), pick(0.29, 0.38), pick(0.3, 0.38), pick(0.29, 0.38), pick(0.22, 0.34)], 0.1),
            tube(arc(-0.84, 0.18), [pick(0.22, 0.34), pick(0.29, 0.38), pick(0.33, 0.4), pick(0.29, 0.38), pick(0.22, 0.34)], 0.1)]
    for s in (-1, 1):
        for i in range(pick(2, 0)):  # folds the grin pushes up the cheeks
            q = 0.36 * i
            ops.append(tube([(s * (0.9 + q), -2.95 + 0.3 * i, -0.55 + 0.05 * i), (s * (1.75 + q * 0.8), -2.45 + 0.35 * i, -0.65), (s * (2.15 + 0.3 * q), -1.85 + 0.35 * i, -1.25)], [0.2, 0.27, 0.2], 0.12))
        if not config.FDM:  # wrinkles over the nose
            for i in range(2):
                ops.append(("sub", _limb([K.p((s * 0.12, -3.0, 0.35 + 0.3 * i)), K.p((s * 0.5, -2.75, 0.5 + 0.3 * i))], [0.08, 0.06]), 0.06))
    f.apply_ops(ops)
    # hair: rows of locks from the brow over the crown to the nape, then the ruff and the beard
    c0, rad = A([0, 0.4, 0.6]), A([2.5, 2.6, 2.45])
    L0, L1, w = 2.3, 3.0, pick(0.6, 0.76)

    def tuft(q, t, ln, bend, lift=0.45):
        nr = _n(q)
        p = c0 + rad * nr * 0.93
        t = _n(A(t, float) - nr * float(np.dot(t, nr)))
        f.add(lock(K.p(p), K.R @ (t + nr * lift), ln, w * rng.uniform(0.9, 1.15), K.R @ np.cross(nr, t), K.R @ _n(bend), t=0.45, wob=rng.uniform(-0.08, 0.08)), k=0.06)
    for i, el in enumerate(pick((33, 50, 68, 88, 108, 130, 152), (36, 60, 86, 114, 144))):  # angle from the front, over the top
        n = pick(9, 6)
        for j in range(n):
            b = math.radians((j / (n - 1) - 0.5) * 168 + 8 * (-1) ** i)
            e = math.radians(el)
            q = A([math.sin(b), -math.cos(e) * math.cos(b), math.sin(e) * math.cos(b)])
            if q[2] < 0.36 and q[1] < 0:
                continue
            tuft(q, (0.5 * q[0], math.sin(e) + 0.15, math.cos(e) - 0.1), rng.uniform(L0, L1), (0.25 * q[0], 0.7, -0.6))
    for s in (-1, 1):
        n = pick(8, 5)
        for i in range(n):  # ruff round the face
            t = i / (n - 1)
            for b in range(2):
                a = math.radians(38 - 118 * t)
                p = A([s * (2.1 + 0.2 * b) * math.cos(a) ** 0.6, -0.75 + 0.75 * b, -0.1 + 2.3 * math.sin(a) + 0.2 * b])
                if -0.7 < p[2] < 1.7:
                    continue  # the ear shows
                o = _n(A([s * math.cos(a) * 0.9, 0.35, math.sin(a) * 0.6 - 0.35]))
                f.add(lock(K.p(p), K.R @ o, rng.uniform(2.1, 2.8), w, K.R @ A([0.1, 1.0, 0]), K.R @ _n(A([s * 0.25, 0.3, -1.0])), t=0.45, wob=0.0), k=0.08)
    for j in range(-2, 3):
        f.add(lock(K.p((j * 0.55, -1.75 + 0.18 * abs(j), -2.6)), K.R @ A([j * 0.18, -0.35, -1.0]), 2.7 - 0.3 * abs(j), w, K.R @ A([1.0, 0, 0]), K.R @ A([0, 0.3, -1.0]), t=0.45), k=0.08)
    HEAD_TOP = float(K.p((0, 0.4, 3.2))[2])


# ------------------------------------------------------------------ the woodcutter's camp
def _log(seed):
    e1 = _n(np.cross(UP, LOG_D))
    e2 = np.cross(LOG_D, e1)
    L = float(np.linalg.norm(LOG_B - LOG_A))
    nz, fine = Noise3(2.2, seed), Noise3(0.8, seed + 1)
    amp = config.fdm_pick(0.34, 0.16)

    def fn(X, Y, Z):
        q = (X - LOG_A[0], Y - LOG_A[1], Z - LOG_A[2])
        a, x, y = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (LOG_D, e1, e2))
        r, th = np.sqrt(x * x + y * y), np.arctan2(y, x)
        n = nz(X, Y, Z)
        w = np.abs(np.sin(9 * th + 1.5 * n + 0.35 * np.sin(0.9 * a)))  # lengthwise furrows, broken across
        bark = amp * (np.sqrt(w) - 0.75) - 0.12 * np.clip(np.sin(1.6 * a + 5 * n + 3 * np.sin(3 * th)) - 0.6, 0, 1) + 0.08 * fine(X, Y, Z)
        side = r - LOG_R + 0.12 * n - bark - 0.35 * np.exp(-a / 1.5)
        rr = r + 0.18 * n
        rings = config.fdm_pick(0.1, 0.07) * np.cos(2 * math.pi * rr / config.fdm_pick(0.62, 0.95)) * (r < LOG_R - 0.45)
        crack = 0.28 * np.exp(-(np.sin(th - 0.7) * r / 0.16) ** 2) * (np.cos(th - 0.7) > 0) * (r > 0.3)
        ends = np.maximum(-a + 0.12 * x, a - L - 0.12 * x) + crack - rings
        return smax(side * 0.75, ends * 0.8, 0.12)
    m = LOG_R + 1.2
    return Func(fn, np.minimum(LOG_A, LOG_B) - m, np.maximum(LOG_A, LOG_B) + m)


def _hatchet(f):
    """Bitten into the log, its haft standing up and back."""
    pick = config.fdm_pick
    p = _on_log(8.3, 0.0)
    d = _n(A([0.12, 0.62, 0.8]))  # along the haft
    x = _n(np.cross(d, LOG_D))  # from poll to edge, down into the wood
    x = x if x[2] < 0 else -x
    R = np.stack([x, np.cross(d, x), d], 1)
    c = p - x * 1.05
    f.add(Box(c + x * 0.4, (0.95, pick(0.42, 0.55), 0.8), 0.1, R), k=0.0)

    def blade(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        u, v, w = (R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3))
        t = np.clip((u - 0.6) / 1.8, 0, 1)
        return smax(smax(np.abs(v) - (pick(0.46, 0.55) - pick(0.14, 0.03) * t), np.abs(w + 0.25 * t) - 0.75 - 0.65 * t * t, 0.1), smax(u - 2.5, -u, 0.1), 0.1) * 0.85
    f.add(Func(blade, c - 3.2, c + 3.2), k=0.04)
    r = config.r_haft(0.44)
    f.add(_limb([c - d * 1.2, c + d * 2.2, c + d * 4.6 - x * 0.25, c + d * 6.6 + x * 0.1], [r, r, r, r + 0.12]), k=0.04)


def _fire(f, rng):
    pick = config.fdm_pick
    for i in range(8):  # ring of stones
        a = 2 * math.pi * i / 8 + 0.2
        f.add(_rock(FIRE + A([2.75 * math.cos(a), 2.6 * math.sin(a), 0.1]), (0.95, 0.85, 0.75), 60 + i, 10), k=0.05)
    f.add(Ellipsoid(FIRE + A([0, 0, 0]), (2.3, 2.2, 0.7)), k=0.1)
    for i in range(5):  # billets leaning together
        a = 2 * math.pi * i / 5 + 0.5
        o = A([math.cos(a), math.sin(a), 0])
        f.add(Cone(FIRE + o * 1.9 + UP * 0.35, FIRE + o * 0.25 + UP * 2.0, 0.5, 0.46), k=0.04)
    f.add(Cone(FIRE + UP * 0.6, FIRE + UP * 2.6, 1.15, 0.7), k=0.2)
    n = pick(7, 5)
    for i in range(n):  # tongues of flame: they swell, lean out and flick back to a point
        a = 2 * math.pi * i / n + 0.3
        o, t = A([math.cos(a), math.sin(a), 0]), A([-math.sin(a), math.cos(a), 0])
        h = rng.uniform(2.4, 3.2) if i % 2 else rng.uniform(3.6, 4.6)
        P = [FIRE + o * 0.8 + UP * 0.8, FIRE + o * 1.45 + t * 0.2 + UP * (0.8 + h * 0.35), FIRE + o * 1.35 + t * 0.6 + UP * (0.8 + h * 0.7), FIRE + o * 1.95 + t * 0.5 + UP * (0.8 + h)]
        f.add(_limb(P, [0.6, 0.7, 0.5, pick(0.31, 0.52)], 6), k=0.06)
    P = [FIRE + UP * 2.0, FIRE + A([0.45, 0.1, 3.8]), FIRE + A([-0.4, 0.2, 5.6]), FIRE + A([0.35, 0, 7.4])]
    f.add(_limb(P, [1.0, 0.95, 0.62, pick(0.31, 0.52)], 6), k=0.1)


def _branch(f):
    """The green branch he was bending over the fire: one end wedged under a stone, the other just slipped and springing up."""
    pick = config.fdm_pick
    r = config.r_haft(0.47)
    P = [A(q) for q in ((10.0, -3.4, 0.2), (9.9, -5.0, 3.0), (7.8, -8.0, 6.0), (4.2, -9.6, 8.2), (1.4, -8.9, 10.6), (0.2, -7.4, 12.6))]
    f.add(_limb(P, [r + 0.12, r + 0.08, r, r, r, pick(0.45, 0.52)], 8), k=0.05)
    f.add(_rock((9.6, -3.0, 0.4), (1.5, 1.2, 1.0), 81, 11), k=0.06)
    for q, d in ((P[2], (0.5, -0.4, 1.0)), (P[3], (-0.2, -0.5, 1.0))):  # trimmed side twigs
        f.add(Cone(q, q + _n(d) * 1.15, pick(0.42, 0.54), pick(0.36, 0.53)), k=0.1)
    e = P[-1]
    for d in ((-0.5, 0.3, 1.0), (0.35, 0.65, 0.7)):  # split end
        f.add(Cone(e - _n(d) * 0.2, e + _n(d) * 1.2, pick(0.38, 0.53), pick(0.31, 0.52)), k=0.05)


def _snowshoe(f):
    """A finished kanjiki: a hoop of two bent branches lashed at the sides, cross ropes, leaning on the log."""
    pick = config.fdm_pick
    c = A([-6.4, -1.9, 3.0])
    up = _n(A([0.12, 0.62, 1.0]))
    x = _n(np.cross(A([0.15, 1.0, 0]), up))
    n = np.cross(x, up)
    r = pick(0.42, 0.56)
    at = lambda a, k=1.0: c + x * 2.1 * k * math.cos(a) + up * 3.1 * k * math.sin(a)  # noqa: E731
    f.add(_limb([at(a) for a in np.linspace(0, 2 * math.pi, 29)], [r] * 29, 2), k=0.03)
    for s in (0, math.pi):  # lashings
        for i in range(pick(5, 3)):
            a = s + (i - pick(2, 1)) * pick(0.17, 0.3)
            f.add(Torus(at(a), at(a + 0.05) - at(a - 0.05), r + 0.06, pick(0.2, 0.3)), k=0.03)
    q = pick(0.32, 0.52)
    for a0, a1 in ((0.75, math.pi - 0.75), (-0.75, math.pi + 0.75)):  # cross ropes
        f.add(_limb([at(a0), (at(a0) + at(a1)) / 2 + n * 0.1, at(a1)], [q] * 3, 4), k=0.04)
    for a0, a1 in ((1.25, -1.25), (math.pi - 1.25, math.pi + 1.25)):
        f.add(_limb([at(a0), (at(a0) + at(a1)) / 2 - n * 0.1, at(a1)], [q] * 3, 4), k=0.04)


def _bundle(f, rng):
    """Split wood tied with rope, behind the log."""
    pick = config.fdm_pick
    c = A([-1.6, 9.2, 0.2])
    d = _n(A([1.0, -0.12, 0]))
    s = np.cross(UP, d)
    k = 0
    for row, (m, z) in enumerate(((3, 0.75), (2, 1.95), (1, 3.05))):
        for i in range(m):
            o = (i - (m - 1) / 2) * 1.55
            L = rng.uniform(3.6, 4.3)
            R = np.stack([d, s, UP], 1) @ rot_matrix(rng.uniform(-25, 25) + 60 * k, 0, 0)
            q = c + s * o + UP * z + d * rng.uniform(-0.5, 0.5)

            def wedge(X, Y, Z, q=q, R=R, L=L, k=k):
                v = (X - q[0], Y - q[1], Z - q[2])
                a, y, z = (R[0, j] * v[0] + R[1, j] * v[1] + R[2, j] * v[2] for j in range(3))
                g = np.sqrt(y * y + (z + 0.6) ** 2) - 1.5  # rounded bark side
                for t in (0.62, math.pi - 0.62):  # two split faces
                    g = smax(g, -(z + 0.62) * math.sin(t) * 0 + (-(z + 0.75) * math.cos(t) * (1 if t < 1.5 else -1) + y * (1 if t < 1.5 else -1) * 0.75) * 0.8, 0.08)
                g = g + config.fdm_pick(0.05, 0.0) * np.sin(7 * y + 0.4 * np.sin(a + k))
                return smax(g, np.abs(a) - L, 0.08) * 0.85
            f.add(Func(wedge, q - L - 0.6, q + L + 0.6), k=0.03)
            k += 1
    for t in (-2.0, 2.0):  # two ropes
        P = []
        for a in np.linspace(-0.35, math.pi + 0.35, 13):
            o = s * math.cos(a) + UP * math.sin(a)
            p = f.surface_point(c + d * t + UP * 1.2, o, 3.3)
            if p is not None:
                P.append(p + o * 0.05)
        f.add(_limb(P, [pick(0.36, 0.52)] * len(P), 4), k=0.04)
        f.add(Sphere(P[len(P) // 2] + UP * 0.2, 0.6), k=0.08)


def build(seed=7171):
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    h = config.vox(0.1)
    f = Field((-R, -R, -0.7), (R, R, 25.5), h)
    g = Field((-R, -R, -0.7), (R, R, 15.5), h)
    # ---- the camp
    g.add(_ground(R_top, seed))
    for i, (x, y, r) in enumerate(((-8.7, -3.9, 1.2), (6.6, 7.7, 1.5), (-7.0, 7.4, 1.4), (4.4, 9.4, 1.0), (-0.6, -10.0, 0.9))):
        g.add(_rock((x, y, 0.3), (r, r * 0.85, r * 0.7), seed + 10 + i, 11), k=0.06)
    g.add(_log(seed), k=0.12)
    _hatchet(g)
    _fire(g, rng)
    _bundle(g, rng)
    _branch(g)
    _snowshoe(g)
    for x, y, a, r in ((-3.4, -7.6, 30, 1.35), (-7.4, -7.6, 100, 1.2), (-1.4, -4.2, 200, 1.2), (8.6, 7.3, 60, 1.2), (0.6, -1.4, 330, 1.1), (-9.0, 3.2, 140, 1.15)):
        q = g.surface_point(A([x, y, -0.4]), UP, 8.0)
        if q is not None:
            _leaf(g, q + UP * 0.14, (0.15, -0.15, 1.0), a, r)
    # ---- the ape
    legs, arms = _pose()
    _body(f, legs, arms)
    snap = copy.copy(f)
    snap.d = f.d.copy()
    lw = pick(0.58, 0.76)

    def coat(a, b, rows, n, flow, L, rmax, skip=None, **k):
        _coat(f, snap, rng, a, b, pick(rows, max(2, round(rows * 0.7))), pick(n, round(n * 0.68)), flow, L, lw, rmax, skip, **k)
    coat(CHEST + A([0, 1.0, 2.4]), BELLY + A([0, 0.8, 0.8]), 6, 20, (0, 0.35, -1), 3.0, 6.0, lambda t, d: d[1] < -0.35, droop=0.6)
    coat(BELLY + A([0, 0.8, 0.8]), PELVIS + A([0, 0, -0.7]), 5, 20, (0, 0.2, -1), 2.9, 6.0, lambda t, d: d[1] < 0.0, droop=0.6)
    coat(HEAD.p((0, 1.0, -0.6)), CHEST + A([0, 1.2, 1.6]), 4, 18, (0, 1.0, -0.6), 3.0, 6.0, lambda t, d: d[1] < 0.0 and d[2] < 0.5, droop=0.5)
    for s in (-1, 1):  # over the shoulders
        coat(CHEST + A([s * 1.2, 0.9, 1.9]), arms[s][0] + A([s * 0.9, 0.2, 0]), 4, 12, (s * 0.7, 0.5, -0.7), 2.9, 5.0, lambda t, d: d[2] < -0.2 or d[1] < -0.8, droop=0.6)
        hip, kn, an = legs[s]
        coat(hip + (kn - hip) * 0.2, kn, 5, 12, _n(kn - hip) * 0.25 - UP * 0.9, 2.6, 3.5, lambda t, d, s=s: d[0] * s < -0.6)
        coat(kn, an + (kn - an) * 0.25, 5, 11, an - kn, 2.4, 3.0, lambda t, d: t < 0.12)
        sh, el, wr = arms[s]
        coat(sh - _n(el - sh) * 0.8, el, 6, 12, _n(el - sh) * 0.7 - UP * 0.5, 2.9, 3.5, lambda t, d, s=s: d[0] * s < -0.75, droop=0.7)
        coat(el, wr - _n(wr - el) * 0.6, 6, 11, (-UP * 0.9 if s > 0 else _n(wr - el) * 0.3 - UP * 0.8), 2.9, 3.0, droop=0.8)
        _foot(f, s, an, s * 9)
    # tapping hand: the index finger on the temple; pointing hand
    _hand(f, arms[1][2], TAP_D, TAP_N, 1, (TAP_C, 0.75, 0.9, 1.0), 0.2)
    wr = arms[-1][2]
    _hand(f, wr, _n(A([0.12, -1.0, 0.0])), A([0.25, 0, -1.0]), -1, (0.02, 1.35, 1.4, 1.45), 0.05, (0.35, 0.9))
    _head(f, rng)
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/satori.py",
#  "items": [
#   {"id": "detail:satori", "name": "Satori", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.8, "preview": "dnd-minis/previews/detail/satori.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "mountain"],
#     "features": ["campfire", "felled log", "hatchet", "knowing grin", "reads thoughts", "shaggy ape", "snowshoe"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a felled log, tapping its temple and pointing at the viewer"],
#     "race": ["satori"],
#     "role": ["mind reader"]}}
#  ]}
# ///
