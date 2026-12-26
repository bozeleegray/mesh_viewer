"""Saci, Small, 25 mm base: the one-legged trickster of Tupi and Guarani (Brazilian, Latin American) folklore, who
rides in dust devils, smokes a pipe, has a hole in each palm and owes his magic to his red cap. He is caught by throwing a sieve
over the whirlwind and corking him up in a bottle.

Second detail pass, sculpted from scratch:
- Pose: the trap has failed. He spins up out of the dust devil on the toes of his one leg, waving the sieve he has burst
  through in his left hand and showing the hole in his right palm.
- Head: laughing, a clay pipe in the corner of the open mouth, raised cheeks, creased eyes; the soft cap has a
  rolled edge and a long tail blown out behind him, and the smoke of the pipe curls away with it.
- Body: lean and wiry, with ribs, navel, shoulder blades and spine; ragged short trousers on a knotted rope, the empty
  right leg tied off and its loose end flying.
- Dust devil: a leaning funnel of overlapping sheets of wind, streamers peeling off its rim, dust rolling at its foot,
  leaves carried round in it.
- Base: a farmyard: a snapped rail fence, a hen running for her life, the bottle with its cork out, a maize cob.
In FDM the fingers, streamers, feathers and rails are thicker, and the weave of the sieve, the streaks in the wind, the
wood grain, the ribs, the hair and the maize kernels are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _feather, _fist, _folded

META = {"name": "Saci", "diam": 25.0, "size": "S", "height": 26.2, "color": (128, 98, 80)}
TAGS = {"category": "monster", "race": "saci", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["red cap", "pipe", "short trousers", "sieve"], "armor": "none",
        "features": ["one leg", "red cap", "pipe", "holes in palms", "dust devil", "bottle", "hen", "broken fence"],
        "pose": "spinning up out of a dust devil on one leg, torn sieve in hand, palm raised"}
HEAD_TOP = None
A = lambda v: np.asarray(v, float)  # noqa: E731

RIM = 8.3  # rim of the funnel
FOOT = A([0.35, 0.2, 8.4])
KNEE = A([1.5, -2.5, 12.3])
HIP = A([0.75, 0.35, 15.2])
PELVIS = A([-0.1, 0.5, 15.9])
TORSO = Local((-0.45, 0.25, 19.6), rot_matrix(-6, 7, 14))
HEAD = Local((-0.55, -0.75, 23.9), rot_matrix(2, -8, -8), 1.1)
ELB_R, HAND_R = A([-5.6, 0.3, 20.1]), A([-6.6, -1.5, 24.0])
ELB_L, HAND_L = A([4.4, 0.6, 18.7]), A([6.5, -2.2, 20.4])
SIEVE_N = _n(A([0.12, -1.0, 0.22]))


# ------------------------------------------------------------------ the dust devil
_FR = PchipInterpolator((-1, 0, 0.8, 2.2, 4.5, 7.0, 9.0, 11), (5.2, 4.4, 3.2, 2.5, 2.8, 3.8, 4.9, 5.6))


def _axis(z):
    return 0.35 + 0.8 * np.sin(0.42 * z - 0.4), 0.5 + 0.6 * np.cos(0.4 * z)


def _funnel(f, seed):
    """Overlapping sheets of wind climbing round a leaning funnel, each with a sharp lip."""
    pick = config.fdm_pick
    noise = Noise3(1.8, seed)

    def fn(X, Y, Z):
        z = np.clip(Z, -1, 11)
        cx, cy = _axis(z)
        x, y = X - cx, Y - cy
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        n = noise(X, Y, Z)
        w = 4 * a / (2 * math.pi) - 0.44 * z + 0.07 * n
        q = w % 1.0
        lip = q ** 1.4 * np.clip((1 - q) / 0.3, 0, 1)
        g = r - _FR(z) - pick(1.0, 0.85) * lip * (1 - 0.65 * np.clip((z - 5.5) / 2.5, 0, 1)) - 0.1 * n - pick(0.06, 0.0) * np.sin(2 * math.pi * 4 * q)
        top = RIM - 0.7 + 0.5 * np.sin(3 * a + 0.5) * np.clip(r / 4, 0, 1) + 0.03 * r * r
        return smax(g * 0.55, (Z - top) * 0.7, 0.6)
    f.add(Func(fn, (-8, -8, -0.7), (8, 8, RIM + 2.6)), k=0.0)


def _streamers(f):
    """Ribbons of dust that peel off the funnel and end in curls."""
    pick = config.fdm_pick
    for a0, z0, turn, dz, dr, w in ((200, 5.2, 175, 5.2, 2.2, 0.85), (20, 4.6, 160, 4.6, 2.6, 0.85), (110, 6.2, 150, 5.4, 1.8, 0.75),
                                    (290, 3.0, 150, 3.0, 2.5, 0.75), (75, 1.6, 140, 2.4, 2.8, 0.7)):
        def fn(u, v, a0=a0, z0=z0, turn=turn, dz=dz, dr=dr, w=w):
            a = np.radians(a0 + turn * u)
            z = z0 + dz * u ** 1.25
            cx, cy = _axis(z0 + 0.3 * dz * u)
            r = _FR(min(z0, 8.0)) + 0.25 + dr * u ** 1.3
            b = (v - 0.5) * 2 * w * (1 - 0.8 * u ** 2.2)
            return cx + (r + 0.35 * b) * np.cos(a), cy + (r + 0.35 * b) * np.sin(a), z + b + 0.25 * np.sin(5 * u)
        f.add(Sheet(fn, pick(0.36, 0.56), 12.0), k=0.25)
        e = [A([float(q) for q in fn(A(t), A(0.5))]) for t in (0.94, 1.0)]
        t = _n(e[1] - e[0])
        up = _n(A([0, 0, 1.0]) - t * t[2])
        P = [e[0]] + [e[1] + up * 0.8 + (t * math.sin(b) - up * math.cos(b)) * 0.8 * (1 - 0.09 * b) for b in np.linspace(0, 4.4, 9)]
        f.add(_limb(P, [pick(0.38, 0.56), pick(0.36, 0.56), pick(0.34, 0.54)], 4), k=0.1)


def _dust(f, rng):
    """Dust rolling outward at the foot of the funnel."""
    for i in range(15):
        a = 2 * math.pi * i / 15 + rng.uniform(-0.12, 0.12)
        r = rng.uniform(4.0, 4.9)
        s = rng.uniform(0.75, 1.15)
        c = A([0.3 + r * math.cos(a), 0.9 + r * math.sin(a), 0.35 * s])
        f.add(Ellipsoid(c, (1.25 * s, 0.95 * s, 0.9 * s), rot_matrix(0, 0, math.degrees(a) + 60)), k=0.18)
        t = A([-math.sin(a), math.cos(a), 0])
        if not config.FDM:  # its curl
            o = A([math.cos(a), math.sin(a), 0])
            f.sub(_limb([c + o * 0.95 * s + A([0, 0, 0.1]) - t * 0.7 * s, c + o * 0.8 * s + A([0, 0, 0.62 * s]), c + o * 0.2 * s + t * 0.4 * s + A([0, 0, 0.85 * s])], [0.1, 0.16, 0.08], 4), k=0.1)


def _leaf(f, c, n, ang, L=1.3):
    """Pointed leaf with a midrib and a stalk, cupped, its blade across n."""
    pick = config.fdm_pick
    n = _n(n)
    u = _n(np.cross(n, (0.3, 0.7, 0.2)))
    v = np.cross(n, u)
    d = u * math.cos(ang) + v * math.sin(ang)
    s = np.cross(n, d)
    c = A(c)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        a, b, w = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (d, s, n))
        W = 0.72 * np.sqrt(np.maximum(1 - (a / L) ** 2, 0)) * (1 - 0.3 * a / L)
        w = w - 0.22 * np.abs(b) - 0.16 * (a / L) ** 2
        half = pick(0.36, 0.57) + 0.1 * np.exp(-(b / 0.14) ** 2) - pick(0.06, 0) * np.abs(np.sin(5 * (a - np.abs(b))))
        return smax(np.maximum(np.abs(b) - W, np.abs(a) - L) * 0.7, (np.abs(w) - half) * 0.8, 0.15)
    f.add(Func(fn, c - L - 0.4, c + L + 0.4), k=0.06)
    f.add(_limb([c - d * L * 0.7, c - d * L * 1.45 + s * 0.2 + n * 0.1], [pick(0.3, 0.5)] * 2, 3), k=0.05)


# ------------------------------------------------------------------ body
def _body(f):
    pick = config.fdm_pick
    T = TORSO
    f.add(Ellipsoid(PELVIS, (1.75, 1.35, 1.25)), k=0.0)
    f.add(_limb([PELVIS, PELVIS * 0.5 + T.p((0, 0.1, -0.5)) * 0.5, T.p((0, 0.05, 0))], [1.45, 1.3, 1.6]), k=0.4)
    f.add(T.ell((0, 0.05, 0.15), (2.0, 1.4, 1.9)), k=0.5)
    f.add(T.ell((0, 0.2, 1.35), (2.15, 0.95, 0.8)), k=0.45)
    f.add(_limb([T.p((0, 0.15, 1.5)), HEAD.p((0, 0.35, -1.2))], [0.98, 0.9]), k=0.4)
    for s in (-1, 1):
        f.add(T.ell((s * 0.95, -0.72, 0.8), (1.05, 0.5, 0.75), rot_matrix(0, s * 12, -s * 14)), k=0.35)  # chest
        f.add(_limb([T.p((s * 0.25, -0.75, 1.75)), T.p((s * 1.9, -0.25, 1.85))], [0.26, 0.28]), k=0.15)  # collarbone
        f.add(T.ell((s * 1.0, 1.25, 0.7), (0.7, 0.38, 0.95), rot_matrix(0, -s * 14, s * 10)), k=0.2)  # shoulder blade
        f.add(_limb([T.p((s * 0.5, 1.3, 0.0)), T.p((s * 0.55, 1.2, -1.6)), PELVIS + A([s * 0.5, 1.1, 0.4])], [0.4, 0.45, 0.4]), k=0.25)
        for i in range(pick(4, 0)):  # ribs
            z = 0.0 - 0.42 * i
            f.sub(_limb([T.p((s * 0.75, -1.38 + 0.05 * i, z - 0.25)), T.p((s * 1.5, -1.0, z - 0.12)), T.p((s * 1.9, -0.2, z + 0.12))], [0.05, 0.09, 0.05]), k=0.12)
        f.sub(_limb([T.p((s * 0.72, -1.4, -0.7)), T.p((s * 0.65, -1.5, -1.6)), PELVIS + A([s * 0.6, -1.4, 0.9])], [0.05, 0.1, 0.06]), k=0.12)
    f.sub(_limb([T.p((0, -1.6, 1.0)), T.p((0, -1.5, -0.4)), T.p((0, -1.45, -1.7))], [0.1, 0.12, 0.08]), k=0.14)
    f.sub(_limb([T.p((0, 1.6, 1.3)), T.p((0, 1.55, 0)), T.p((0, 1.4, -2.2))], [0.12, 0.16, 0.14]), k=0.16)
    p = f.surface_point(T.p((0, 0, -2.15)), T.R @ A([0, -1.0, 0]))
    if p is not None:
        f.sub(Sphere(p, 0.17), k=0.06)


def _legs(f):
    pick = config.fdm_pick
    # the leg he has: calf, shin, knee
    d = _n(FOOT - KNEE)
    f.add(_limb([HIP, HIP * 0.5 + KNEE * 0.5 + A([0, -0.15, 0.1]), KNEE], [1.35, 1.2, 0.85]), k=0.4)
    f.add(Sphere(KNEE + A([0.05, -0.2, 0.05]), 0.82), k=0.2)
    ank = FOOT + A([0, 0.45, 1.0])
    f.add(_limb([KNEE, KNEE * 0.62 + ank * 0.38 + A([0, 0.25, 0]), ank], [0.82, 0.86, pick(0.5, 0.6)]), k=0.2)
    f.add(Ellipsoid(KNEE * 0.62 + ank * 0.38 + A([0.05, 0.6, 0.1]), (0.68, 0.62, 1.25), rot_matrix(-34, 0, 0)), k=0.3)
    for s in (-1, 1):
        f.add(Sphere(ank + A([s * 0.4, 0, 0]), 0.34), k=0.12)
    # foot up on its toes
    F = Local(FOOT, rot_matrix(0, 0, 10))
    f.add(F.ell((0, 0.85, 1.0), (0.6, 0.62, 0.62)), k=0.25)  # heel
    f.add(_limb([F.p((0, 0.4, 1.0)), F.p((0, -0.5, 0.45)), F.p((0, -1.15, -0.1))], [0.62, 0.72, 0.66]), k=0.2)
    for i in range(5):
        x = -0.72 + 0.36 * i
        L = (1.05, 0.95, 0.9, 0.8, 0.65)[i]
        r = pick((0.36, 0.29, 0.28, 0.27, 0.27)[i], 0.44)
        f.add(_limb([F.p((x, -1.2, -0.05)), F.p((x * 1.12, -1.35 - L * 0.5, -0.02)), F.p((x * 1.16, -1.35 - L * 0.9, -0.3))], [r, r * 1.05, r], 4), k=0.04)


def _trousers(f):
    pick = config.fdm_pick
    f.add(Ellipsoid(PELVIS + A([0, 0.05, -0.15]), (2.05, 1.65, 1.35)), k=0.15)
    e = HIP * 0.42 + KNEE * 0.58
    f.add(_folded([HIP + A([-0.1, 0, 0.3]), HIP * 0.6 + KNEE * 0.4, e], [1.7, 1.76, 1.56], [0.03, 0.14, 0.24], 9, 0.7, 1.0, 10, 0.3), k=0.3)
    d = _n(KNEE - HIP)
    u = _n(np.cross(d, (0, 0, 1.0)))
    v = np.cross(d, u)
    for i in range(pick(9, 6)):  # ragged hem
        a = 2 * math.pi * i / pick(9, 6)
        o = u * math.cos(a) + v * math.sin(a)
        L = 0.75 if i % 2 else 0.45
        f.add(_limb([e + o * 1.18 - d * 0.3, e + o * 1.22 + d * L], [0.42, pick(0.35, 0.48)], 3), k=0.08)
    # the empty leg: a short limp sleeve of cloth knotted at its end, two short ends flying from the knot
    h = PELVIS + A([-0.95, -0.1, -0.35])
    k = A([-1.75, -0.5, 13.95])
    f.add(_folded([h, h * 0.45 + k * 0.55 + A([-0.1, -0.1, 0.1]), k], [1.45, 1.2, 0.6], [0.04, 0.2, 0.16], 8, 0.8, 2.0, 10, 0.3), k=0.35)
    t = _n(k - h)
    f.add(Torus(k, t, 0.5, pick(0.32, 0.42)), k=0.05)
    f.add(Sphere(k + t * 0.35, 0.55), k=0.08)
    for q in (A([-0.9, 0.5, -0.1]), A([-0.35, 0.75, -0.8])):
        o = k + t * 0.45
        f.add(_limb([o, o + q * 0.8 + A([0, 0, 0.12]), o + q * 1.5], [0.34, pick(0.42, 0.52), pick(0.34, 0.5)], 4), k=0.06)
    # rope belt
    R = rot_matrix(-4, 4, 0)
    c = PELVIS + A([0, 0.02, 0.85])
    n = 56
    for ph in (0, math.pi):
        P = []
        for i in range(n + 1):
            a = 2 * math.pi * i / n
            w = 9 * a + ph
            o = A([math.sin(a), -math.cos(a), 0])
            P.append(c + R @ (o * A([1.8, 1.48, 1]) + o * 0.17 * math.cos(w) + A([0, 0, 0.17 * math.sin(w)])))
        f.add(_limb(P, [pick(0.26, 0.38)] * (n + 1), 1), k=0.03)
    q = c + A([-0.5, -1.6, 0.0])
    f.add(Sphere(q, 0.46), k=0.05)
    for dx, L in ((-0.45, 1.7), (0.35, 1.3)):
        f.add(_limb([q, q + A([dx * 0.6, -0.25, -L * 0.45]), q + A([dx - 0.3, -0.1, -L])], [0.3, pick(0.3, 0.44), pick(0.33, 0.46)], 4), k=0.05)


def _arm(f, sh, el, hd):
    pick = config.fdm_pick
    d = _n(hd - el)
    wr = hd - d * 0.75
    u = _n(el - sh)
    f.add(Sphere(sh, 0.98), k=0.35)
    f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [0.88, 0.76, 0.62]), k=0.3)
    f.add(Ellipsoid(sh * 0.45 + el * 0.55 + _n(np.cross(np.cross(u, d), u)) * 0.22, (0.62, 0.62, 1.05), _basis(u)), k=0.2)  # biceps
    f.add(_limb([el, el * 0.68 + wr * 0.32, wr], [0.62, 0.72, pick(0.47, 0.56)]), k=0.2)
    return wr


def _basis(d):
    d = _n(d)
    u = _n(np.cross(d, (0.31, 0.9, 0.2)))
    return np.stack([u, np.cross(d, u), d], 1)


def _open_hand(f, wr, up, palm):
    """Right hand held up open, with the hole right through its palm."""
    pick = config.fdm_pick
    up = _n(up)
    pn = _n(A(palm) - up * float(np.dot(palm, up)))
    x = np.cross(up, pn)  # toward the thumb for a right hand
    H = Local(wr, np.stack([x, -pn, up], 1))
    f.add(_limb([H.p((0, 0, -0.3)), H.p((0, 0, 0.5))], [pick(0.47, 0.55), 0.55]), k=0.1)
    f.add(H.ell((0, 0.02, 1.15), (pick(1.1, 1.28), pick(0.52, 0.62), pick(1.12, 1.25))), k=0.15)
    r = pick(0.33, 0.5)
    for i in range(4):
        q = -0.85 + i * 0.57
        a = math.radians(pick(-24 + 15 * i, -33 + 21 * i))
        L = (1.35, 1.75, 1.85, 1.6)[i]
        v = A([math.sin(a), 0, math.cos(a)])
        p0 = A([q, 0, 1.85 + 0.12 * (i in (1, 2))])
        f.add(_limb([H.p(p0 - v * 0.5), H.p(p0 + v * L * 0.5 + A([0, 0.08, 0])), H.p(p0 + v * L + A([0, -0.18, 0]))], [r * 1.1, r * 1.05, r], 4), k=0.05)
    f.add(_limb([H.p((0.55, -0.05, 0.6)), H.p((1.35, -0.2, 1.05)), H.p((1.85, -0.25, 1.75))], [0.42, r * 1.15, r], 4), k=0.1)
    c = H.p((0, 0, 1.12))
    f.add(Torus(c - H.R[:, 1] * 0.38, H.R[:, 1], 0.6, 0.2), k=0.12)  # puckered rim
    f.sub(Cone(c - pn * 1.5, c + pn * 1.5, pick(0.37, 0.38)), k=0.06)


# ------------------------------------------------------------------ head
def _head(f):
    L, pick = HEAD, config.fdm_pick
    f.add(L.ell((0, 0.2, 0.35), (1.62, 1.8, 1.75)), k=0.2)
    f.add(L.ell((0, -0.5, -0.65), (1.32, 1.22, 1.25)), k=0.45)
    f.add(L.ell((0, -1.2, -1.62), (0.6, 0.5, 0.4)), k=0.3)  # chin
    ops = []
    for s in (-1, 1):
        ops += [("sub", L.ell((s * 0.7, -1.78, 0.2), (0.5, 0.36, 0.36)), 0.2),
                ("add", L.ell((s * 0.7, -1.33, 0.2), (0.48, 0.42, 0.42)), 0.03),
                ("sub", L.sphere((s * 0.62, -1.86, 0.2), pick(0.21, 0.23)), 0.03),
                ("add", _limb([L.p((s * 0.3, -1.7, 0.66)), L.p((s * 0.75, -1.68, 0.86)), L.p((s * 1.25, -1.3, 0.66))], [pick(0.17, 0.28), pick(0.22, 0.34), pick(0.16, 0.28)], 5), pick(0.08, 0.15)),  # raised brow
                ("add", _limb([L.p((s * 0.24, -1.55, 0.26)), L.p((s * 0.7, -1.66, 0.52)), L.p((s * 1.16, -1.3, 0.24))], [pick(0.13, 0.2), pick(0.17, 0.24), pick(0.13, 0.2)], 5), pick(0.04, 0.12)),  # upper lid
                ("add", L.ell((s * 0.98, -1.22, -0.42), (0.5, 0.42, 0.4)), 0.3),  # cheek raised by the grin
                ("add", L.ell((s * 0.3, -1.82, -0.3), (0.23, 0.26, 0.2)), 0.1)]  # nostril
        E = Local(L.p((s * 1.62, 0.15, 0.0)), L.R @ rot_matrix(0, 0, s * 28), L.s)
        ops += [("add", E.ell((s * 0.12, 0, 0.0), (pick(0.36, 0.52), pick(0.52, 0.6), 0.75)), 0.12), ("sub", E.ell((s * 0.48, -0.12, 0.08), (pick(0.18, 0.12), 0.27, 0.45)), 0.08)]
    ops += [("add", _limb([L.p((0, -1.55, 0.4)), L.p((0, -1.78, 0.05)), L.p((0, -1.98, -0.25))], [0.2, 0.22, 0.3], 5), 0.12)]

    def grin(X, Y, Z, grow, y0, low=-1.42, bend=1.2):
        """Crescent of the open mouth, curved with the face; grow widens it, y0 is how deep it reaches, low and bend set its lower edge."""
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (sum(L.R[j, i] * q[j] for j in range(3)) / L.s for i in range(3))
        top = z - (-0.78 + 0.25 * x * x)
        bot = (low + bend * x * x) - z
        return smax(smax(top, bot, 0.08) - grow, y - (y0 + 0.36 * x * x), 0.05) * 0.75 * L.s
    c = L.p((0, -1.5, -1.0))
    ops += [("sub", Func(lambda X, Y, Z: grin(X, Y, Z, 0.03, pick(-0.95, -1.42)), c - 1.7, c + 1.7), 0.08)]
    lower = [L.p((x, -1.6 + 0.4 * x * x, -1.5 + 1.15 * x * x)) for x in (-0.8, -0.4, 0, 0.4, 0.8)]
    ops += [("add", _limb(lower, [0.15, 0.2, 0.23, 0.2, 0.15], 5), 0.08)]  # lower lip

    def teeth(X, Y, Z):  # the upper row
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y = (sum(L.R[j, i] * q[j] for j in range(3)) / L.s for i in (0, 1))
        front = (-1.52 + 0.36 * x * x) - y
        return smax(grin(X, Y, Z, 0.1, -0.6, -1.05, 0.55), front * L.s, 0.05)
    ops += [("add", Func(teeth, c - 1.5, c + 1.5), 0.02)]
    f.apply_ops(ops)
    if not config.FDM:
        for s in (-1, 1):  # laugh lines
            f.sub(_limb([L.p((s * 0.55, -1.72, -0.25)), L.p((s * 1.0, -1.5, -0.62)), L.p((s * 1.12, -1.25, -1.0))], [0.05, 0.1, 0.05], 5), k=0.1)
    # nape: short curled hair under the cap
    for i in range(pick(16, 0)):
        a = math.radians(-105 + 210 * (i % 8) / 7)
        z = -0.35 - 0.5 * (i // 8)
        f.add(L.sphere((1.55 * math.sin(a), 0.2 + 1.55 * math.cos(a), z), 0.33), k=0.05)


CAP = [(0, 0.35, 1.2), (0.05, 0.7, 2.5), (0.6, 1.7, 3.6), (1.7, 3.0, 3.75), (3.0, 4.1, 3.0), (4.2, 5.0, 3.1), (5.2, 5.4, 3.9)]


def _cap(f):
    L, pick = HEAD, config.fdm_pick
    f.add(L.ell((0, 0.32, 1.25), (1.8, 1.95, 1.35)), k=0.05)
    f.add(_folded([L.p(q) for q in CAP], [1.75, 1.6, 1.25, 1.0, 0.8, 0.62, pick(0.42, 0.55)], [0.0, 0.16, 0.24, 0.2, 0.14, 0.08, 0.0], 7, 1.6, 0.5, 9, 0.3), k=0.2)
    for s, z in ((-1, 0), (1, 0.25), (-1, 0.55)):  # creases where it folds over
        if not config.FDM:
            f.sub(_limb([L.p((s * 1.5, 0.3 - z, 2.2 + z)), L.p((s * 0.8, -0.9, 2.45 + z)), L.p((-s * 0.3, -1.2, 2.2 + z))], [0.06, 0.13, 0.05], 5), k=0.12)
    n = 24
    P = [L.p((1.86 * math.sin(a), 0.22 - 1.98 * math.cos(a), 1.42 - 0.8 * (1 - math.cos(a)) / 2 + 0.05 * math.sin(5 * a))) for a in np.linspace(0, 2 * math.pi, n + 1)]
    f.add(_limb(P, [0.4 + 0.04 * math.sin(2.4 * i) for i in range(n + 1)], 3), k=0.06)  # rolled edge
    f.add(Sphere(L.p(CAP[-1]), pick(0.55, 0.65)), k=0.1)


def _pipe(f):
    L, pick = HEAD, config.fdm_pick
    a, b = L.p((0.75, -1.2, -0.9)), L.p((2.75, -3.0, -1.75))
    f.add(_limb([a, a * 0.5 + b * 0.5 + A([0, 0, -0.08]), b], [pick(0.36, 0.56), pick(0.37, 0.56), pick(0.42, 0.56)], 5), k=0.04)
    u = L.R @ _n(A([0.12, -0.18, 1.0]))
    f.add(_limb([b - u * 0.15, b + u * 0.5, b + u * 1.15], [0.52, 0.7, 0.66], 5), k=0.08)
    f.add(Torus(b + u * 1.15, u, 0.54, 0.24), k=0.04)
    f.sub(Cone(b + u * pick(1.05, 1.35), b + u * 2.2, pick(0.32, 0.25)), k=0.05)
    # smoke, drawn away toward the tail of the cap
    s0 = b + u * 0.9
    P = [s0, s0 + A([0.3, 0.1, 1.3]), s0 + A([1.0, 0.8, 2.4]), s0 + A([0.5, 1.9, 3.6]), s0 + A([1.2, 3.0, 4.8]), s0 + A([0.9, 4.2, 5.5]), L.p((2.3, 3.5, 3.6))]
    f.add(_limb(P, [pick(0.36, 0.55), pick(0.42, 0.57), pick(0.5, 0.58), pick(0.46, 0.56), pick(0.5, 0.58), pick(0.42, 0.55), pick(0.4, 0.55)], 6), k=0.1)
    c = P[4]
    f.add(_limb([c, c + A([0.8, -0.3, 0.7]), c + A([0.9, -0.5, 1.7]), c + A([0.1, -0.4, 2.0]), c + A([0.0, -0.4, 1.3])], [pick(0.4, 0.55), pick(0.4, 0.55), pick(0.38, 0.55), pick(0.34, 0.54), pick(0.31, 0.54)], 6), k=0.1)


# ------------------------------------------------------------------ sieve
def _sieve(f):
    """Peneira: a hoop of bent wood with a woven cane bottom, burst open from below."""
    pick = config.fdm_pick
    n = SIEVE_N
    up = _n(A([0, 0, 1.0]) - n * n[2])
    x = np.cross(up, n)
    R0 = 3.0
    c = HAND_L + x * -0.0 + _n(x * (1 if x[0] > 0 else -1) * 0.75 + up * 0.75) * (R0 + 0.05)
    x = x * (1 if x[0] > 0 else -1)

    def loc(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        return [e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (x, up, n)]

    def fn(X, Y, Z):
        a, b, w = loc(X, Y, Z)
        r = np.sqrt(a * a + b * b)
        t = np.arctan2(b, a)
        g = 0.78
        U, V = a / g, b / g
        over = (np.floor(U) + np.floor(V)) % 2 == 0
        fu, fv = np.abs(np.sin(math.pi * U)), np.abs(np.sin(math.pi * V))
        rel = np.where(over, np.sqrt(fv) * np.minimum(1, 2.5 * fu), np.sqrt(fu) * np.minimum(1, 2.5 * fv))
        half = pick(0.31, 0.55) + pick(0.15, 0.0) * rel
        hole = 1.3 + 0.38 * np.sin(5 * t + 0.6) + 0.22 * np.sin(9 * t)
        plate = smax(smax(np.abs(w) - half, hole - r, 0.08), r - R0, 0.05)
        hoop = smax(np.abs(r - R0) - pick(0.34, 0.52), np.abs(w - 0.25) - 0.85, 0.12)
        return np.minimum(plate, hoop) * 0.7
    f.add(Func(fn, c - R0 - 0.9, c + R0 + 0.9), k=0.03)
    for i in range(pick(9, 5)):  # broken canes bent outward round the hole
        t = 2 * math.pi * i / pick(9, 5) + 0.35
        o = x * math.cos(t) + up * math.sin(t)
        f.add(_limb([c + o * 2.0, c + o * 1.35 + n * 0.2, c + o * (0.95 + 0.12 * (i % 2)) + n * (0.75 + 0.3 * (i % 3))], [pick(0.35, 0.55)] * 3, 4), k=0.04)
    for t in (0.9, 2.6, 5.2):  # bindings of the hoop
        o = x * math.cos(t) + up * math.sin(t)
        f.add(Ellipsoid(c + o * R0 + n * 0.25, (0.3, 0.56, 1.0), np.stack([np.cross(n, o), o, n], 1)), k=0.05)
    return c, x, up


# ------------------------------------------------------------------ farmyard
def _ground(R, seed):
    def fn(X, Y, Z):
        h = heightfield("earth", X, Y, seed)
        q = np.clip((R - 0.25 - np.sqrt(X * X + Y * Y)) / 0.8, 0, 1)
        r, a = np.sqrt((X - 0.3) ** 2 + (Y - 0.9) ** 2), np.arctan2(Y - 0.9, X - 0.3)
        sw = 0.17 * np.sin(5 * a - 1.5 * r) * np.clip((10.5 - r) / 3, 0, 1)  # swept by the wind
        return (Z - 0.12 - (h + sw) * q) * 0.75
    return Func(fn, (-R, -R, -0.7), (R, R, 1.3))


def _wood(a, b, ra, rb, seed, sharp=0.0):
    """Split pole with grain; the end at b is torn into splinters when sharp > 0."""
    a, b = A(a), A(b)
    M = _basis(b - a)
    L = float(np.linalg.norm(b - a))
    noise = Noise3(1.0, seed)
    grain = config.fdm_pick(0.07, 0.0)

    def fn(X, Y, Z):
        q = (X - a[0], Y - a[1], Z - a[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        t = np.arctan2(y, x)
        r = np.sqrt(x * x + y * y)
        R = ra + (rb - ra) * np.clip(z / L, 0, 1) - 0.07 * np.abs(np.sin(2 * t + 0.5)) + grain * np.sin(9 * t + 1.5 * noise(X, Y, Z))
        end = L + sharp * (np.sin(2.0 * x / ra * 1.6 + 1) + 0.8 * np.sin(3.1 * y / ra + 2)) * 0.5
        return smax(r - R, np.maximum(z - end, -z), 0.1) * 0.75
    m = max(ra, rb) + sharp + 0.3
    return Func(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def _fence(f):
    pick = config.fdm_pick
    r = pick(0.56, 0.68)
    P = [((-7.7, 5.0, -0.3), (-8.2, 5.4, 6.4)), ((-1.6, 9.2, -0.3), (-1.4, 9.9, 6.9)), ((6.0, 7.6, -0.3), (7.4, 8.6, 5.2))]
    for i, (a, b) in enumerate(P):
        f.add(_wood(a, b, 0.92, 0.82, 40 + i, 0.25), k=0.08)
        f.add(Ellipsoid((a[0], a[1], 0.2), (1.6, 1.5, 0.6)), k=0.3)
    at = lambda i, t: A(P[i][0]) * (1 - t) + A(P[i][1]) * t  # noqa: E731
    out = A([0.3, 0.55, 0])
    d = at(1, 0.5) - at(0, 0.5)
    f.add(_wood(at(0, 0.38) - d * 0.12 - out * 0.7, at(1, 0.4) + d * 0.1 - out * 0.7, r, r, 50), k=0.05)
    f.add(_wood(at(0, 0.78) - d * 0.12 - out * 0.7, at(0, 0.78) + d * 0.55 - out * 0.7 + A([0, 0, 0.7]), r, r, 51, 0.8), k=0.05)
    d = at(2, 0.5) - at(1, 0.5)
    f.add(_wood(at(1, 0.78) - d * 0.12 - A([0, 0.9, 0]), at(1, 0.74) + d * 0.42 - A([0, 0.9, 0.9]), r, r, 52, 0.8), k=0.05)
    f.add(_wood(at(1, 0.4) - d * 0.1 - A([0, 0.8, 0]), at(2, 0.42) + d * 0.12 - A([0, 0.8, 0]), r, r, 54), k=0.05)
    f.add(_wood((8.6, 1.4, 0.55), (6.0, 6.4, 0.75), r, r, 53, 0.7), k=0.08)  # blown down
    for i, t in ((0, 0.38), (0, 0.78), (1, 0.4), (1, 0.78), (2, 0.42)):  # lashings
        c = at(i, t)
        f.add(Torus(c + A([0, 0, 0.35]), _n(A([0.2, 0.2, 1.0])), 0.86, pick(0.33, 0.4)), k=0.06)
        f.add(Torus(c - A([0, 0, 0.35]), _n(A([-0.2, 0.1, 1.0])), 0.88, pick(0.33, 0.4)), k=0.06)


def _hen(f):
    """Hen running for her life: neck out, beak open, wings and tail up."""
    pick = config.fdm_pick
    H = Local((6.4, -6.0, 2.75), rot_matrix(0, 0, 38), 1.0)
    f.add(H.ell((0, 0.2, 0), (1.15, 1.75, 1.2), rot_matrix(-14, 0, 0)), k=0.0)
    f.add(H.ell((0, -0.9, 0.15), (0.92, 0.95, 0.95)), k=0.3)
    f.add(_limb([H.p((0, -1.1, 0.5)), H.p((0, -2.0, 1.2)), H.p((0, -2.6, 2.0))], [0.85, 0.62, 0.55], 5), k=0.3)
    f.add(H.sphere((0, -2.7, 2.2), 0.64), k=0.15)
    f.add(_limb([H.p((0, -3.1, 2.3)), H.p((0, -3.95, 2.35))], [0.34, pick(0.3, 0.52)]), k=0.06)
    f.add(_limb([H.p((0, -3.0, 2.0)), H.p((0, -3.65, 1.6))], [0.32, pick(0.3, 0.52)]), k=0.05)
    for y, z in ((-3.0, 2.8), (-2.6, 2.98), (-2.2, 2.85)):  # comb
        f.add(_limb([H.p((0, -2.65, 2.4)), H.p((0, y, z))], [pick(0.33, 0.5), pick(0.32, 0.52)], 3), k=0.06)
    f.add(H.ell((0, -3.0, 1.45), (0.29, 0.3, 0.42)), k=0.06)  # wattle
    for s in (-1, 1):
        f.add(H.sphere((s * 0.52, -2.88, 2.35), pick(0.22, 0.26)), k=0.03)
        for i in range(pick(5, 4)):  # wing
            a = math.radians(-8 + pick(21, 28) * i)
            v = H.R @ _n(A([s * 0.95 * math.cos(a), math.sin(a) + 0.15, 0.75]))
            f.add(_feather(H.p((s * 0.75, -0.55 + 0.25 * i, 0.45)), v, H.R @ A([0, -0.45, 0.9]), 2.9 - 0.25 * abs(i - 1), pick(0.5, 0.6), pick(0.35, 0.61), 0.2), k=0.05)
        f.add(_limb([H.p((s * 0.7, -0.7, 0.4)), H.p((s * 1.7, -0.65, 1.15)), H.p((s * 2.5, -0.4, 1.75))], [0.5, 0.42, pick(0.33, 0.48)], 4), k=0.1)
    for i in range(pick(5, 3)):  # tail
        q = i - (pick(5, 3) - 1) / 2
        f.add(_feather(H.p((0.14 * q, 1.3, 0.45)), H.R @ _n(A([0.22 * q, 0.75, 1.0 - 0.06 * abs(q)])), H.R @ A([0.35 * q, 1.0, -0.7]), 2.6, pick(0.5, 0.62), pick(0.35, 0.61), 0.2), k=0.05)
    # legs at full stretch
    for hip, kn, an, yaw in (((0.5, -0.2, -0.8), (0.55, -0.9, -1.5), (0.55, -1.3, -2.3), 0), ((-0.5, 0.5, -0.8), (-0.55, 1.1, -1.5), (-0.55, 1.6, -2.3), 0)):
        r = pick(0.36, 0.52)
        f.add(_limb([H.p(hip), H.p(kn)], [0.55, 0.36]), k=0.12)
        f.add(_limb([H.p(kn), H.p(an)], [r * 1.1, r]), k=0.05)
        for x, y in ((-0.6, -0.8), (0, -1.05), (0.6, -0.8), (0, 0.6)):
            f.add(_limb([H.p(an), H.p(A(an) + (x, y, -0.12))], [r, r]), k=0.04)


def _bottle(f):
    pick = config.fdm_pick
    d = _n(A([0.82, -0.5, 0.0]))
    c = A([-7.3, -5.0, 1.35])
    f.add(_limb([c - d * 1.5, c + d * 0.9, c + d * 1.6, c + d * 2.1, c + d * 3.3], [1.15, 1.15, 0.92, 0.64, 0.64], 4), k=0.03)
    f.sub(Ellipsoid(c - d * 2.75, (0.75, 0.75, 0.5), _basis(d)), k=0.1)  # punt
    f.add(Torus(c + d * 3.35, d, 0.58, 0.3), k=0.04)
    f.sub(Cone(c + d * pick(3.3, 3.65), c + d * 5.0, pick(0.3, 0.26)), k=0.04)
    for q in (-1.0, 0.75):
        f.add(Torus(c + d * q, d, 1.06, 0.2), k=0.06)
    f.add(Torus(c - d * 0.1 + A([0, 0, 0.98]), (0.1, 0.05, 1.0), 0.42, 0.2), k=0.05)  # seal
    # cork, with the cross cut in it that should have held him
    k = A([-2.6, -9.0, 0.95])
    u = _n(A([0.35, -0.75, 0.55]))
    
    def cork(X, Y, Z):
        q = (X - k[0], Y - k[1], Z - k[2])
        w = u[0] * q[0] + u[1] * q[1] + u[2] * q[2]
        r = np.sqrt(np.maximum(q[0] ** 2 + q[1] ** 2 + q[2] ** 2 - w * w, 0))
        return smax(r - 0.8 - 0.1 * w, np.abs(w) - 0.8, 0.12) * 0.9
    f.add(Func(cork, k - 1.4, k + 1.4), k=0.03)
    B = _basis(u)
    if not config.FDM:
        for e in (B[:, 0], B[:, 1]):
            f.sub(Cone(k + u * 0.8 - e * 0.5, k + u * 0.8 + e * 0.5, 0.13), k=0.03)


def _maize(f):
    pick = config.fdm_pick
    c, d = A([1.3, -8.6, 0.85]), _n(A([0.9, 0.3, 0.08]))
    M = _basis(d)
    f.add(_limb([c - d * 1.3, c, c + d * 1.5], [0.62, 0.72, 0.4]), k=0.05)
    for i in range(pick(9, 0)):
        for j in range(7):
            a = 2 * math.pi * j / 7 + 0.4 * (i % 2)
            r = 0.66 - 0.05 * max(i - 5, 0)
            f.add(Sphere(c + d * (-1.1 + 0.31 * i) + (M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)) * r, 0.22), k=0.02)
    for a in pick((0.6, 2.4, 4.2), (2.4,)):  # husk
        o = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        f.add(_feather(c - d * 1.5, _n(-d * 0.3 + o), d, 1.9, 0.55, pick(0.36, 0.57), 0.5), k=0.06)


def build(seed=1917):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    f = Field((-R, -R, -0.7), (R, R, 30.5), config.vox(0.08))
    # ---- farmyard and whirlwind
    g = Field((-R, -R, -0.7), (R, R, 15.0), f.h)
    g.add(_ground(R_top, seed))
    _fence(g)
    _bottle(g)
    _maize(g)
    _hen(g)
    w = Field((-R, -R, -0.7), (R, R, 15.0), f.h)
    _funnel(w, seed)
    _dust(w, rng)
    _streamers(w)
    for a, z, o in ((-60, 5.0, 0.5), (-125, 6.6, 0.6), (-95, 2.6, 0.5), (15, 6.4, 0.5), (150, 4.6, 0.5), (75, 7.0, 0.5)):  # leaves in the wind
        t = math.radians(a)
        d = A([math.cos(t), math.sin(t), 0])
        cx, cy = _axis(z)
        p = w.surface_point(A([cx, cy, z]), d, 7.0)
        if p is not None:
            _leaf(w, p + d * 0.2, d + A([0, 0, 0.5]), rng.uniform(0, 6.3))
    for x, y in pick(((-5.0, -9.0), (4.2, -9.8)), ()) + ((-9.6, -1.0), (10.0, -1.5), (-5.4, 8.6), (3.0, 10.0)):
        p = g.surface_point(A([x, y, -0.5]), (0, 0, 1.0), 4.0)
        _leaf(g, p + A([0, 0, -0.02]), (rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12), 1.0), rng.uniform(0, 6.3))
    # ---- saci
    _body(f)
    _legs(f)
    T = TORSO
    wr = _arm(f, T.p((-2.05, 0.15, 1.4)), ELB_R, HAND_R)
    _arm(f, T.p((2.05, 0.15, 1.4)), ELB_L, HAND_L)
    _trousers(f)
    _head(f)
    _cap(f)
    _pipe(f)
    _open_hand(f, wr, _n(HAND_R - ELB_R) + A([0.1, 0.15, 0.6]), A([0.15, -1.0, 0.05]))
    c, x, up = _sieve(f)
    o = _n(HAND_L - c)
    _fist(f, c + o * 3.0 + SIEVE_N * 0.2, np.cross(SIEVE_N, o), o, pick(0.45, 0.55), 1)
    n = g.d.shape[2]
    sl = (slice(None), slice(None), slice(0, n))
    g.d = -smax(-g.d, -w.d, 0.12)
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 0.2, 2.1))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the head above the base top (the cap's tail and the raised hand excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/saci.py",
#  "items": [
#   {"id": "detail:saci", "name": "Saci", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 26.2, "preview": "dnd-minis/previews/detail/saci.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "grassland"],
#     "features": ["bottle", "broken fence", "dust devil", "hen", "holes in palms", "one leg", "pipe", "red cap"],
#     "gear": ["pipe", "red cap", "short trousers", "sieve"],
#     "origin": ["latin american"],
#     "pose": ["spinning up out of a dust devil on one leg, torn sieve in hand, palm raised"],
#     "race": ["saci"],
#     "role": ["trickster"]}}
#  ]}
# ///
