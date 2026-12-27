"""Dretch, Small, 25 mm base: a goose thief who has picked the wrong goose.

Detail pass, sculpted from scratch.
- Pose: squatting over a robbed nest. One fist has the goose by the legs, the other holds up an egg. The goose, wings up,
  has the demon by the ear and pulls; it howls, one eye screwed shut, the other bulging.
- Body: a sack of a belly hanging between the knees, with a navel and rolls of slack skin; hunched back with knobs of spine
  and ribs, thin arms, splayed feet, warts and sores.
- Head: too large, bald and lumpy, with horn stubs, a flat snout, crooked teeth and big ragged ears.
- A gosling has the big toe of its right foot.

Base (mud): the straw nest with eggs, one of them trodden on, a broken picket fence, webbed footprints, and behind the
demon its fetid cloud, rolling out from under it.

Engraved HP 18 (SRD 5.1 Dretch).

Conventions: millimetres, z = 0 at the base top, the dretch faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Displace, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.figkit import feather, grip
from detailed.folk import Torus
from detailed.hezrou import Tri
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, ground, lay, merge, new_field

META = {"name": "Dretch", "diam": 25.0, "size": "S", "height": 18.0, "color": (128, 112, 96)}
TAGS = {"category": "monster", "race": "dretch", "creature_type": "fiend", "role": "minion",
        "weapons": ["claws", "bite"], "gear": ["egg"], "armor": "none",
        "features": ["pot belly", "fangs", "fetid cloud", "warts", "ragged ears", "goose", "gosling", "nest"],
        "pose": "squatting, howling, a stolen goose biting its ear, an egg in the other hand"}
HEAD_TOP = None

HD = Local(A(-0.5, -2.7, 14.2), rot_matrix(-10, 13, 6), 1.08)   # head; local -y is the face
BEAK = A(5.3, -3.6, 17.2)                                       # where the goose has the ear
GB = A(7.2, 0.5, 13.7)                                          # goose's body
GF = _n(A(-0.55, -0.8, 0.22))                                   # the way it faces
FIST = A(8.0, -1.1, 9.7)
EGG = A(-8.7, -3.6, 14.6)
TOE = A(-6.7, -4.4, 0.75)                                       # the one the gosling has


def _in(L, r, fn):
    """fn(x, y, z) in the frame L, within r of its origin."""
    def g(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        return fn(*[(L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3)]) * L.s
    return Func(g, L.c - r, L.c + r)


# ------------------------------------------------------------------ the demon
LEGS = {-1: (A(-2.7, 2.6, 4.2), A(-6.6, -0.6, 7.0), A(-5.9, 1.5, 1.5), _n(A(-0.35, -1, 0))),
        1: (A(2.7, 2.6, 4.2), A(6.4, -1.0, 6.6), A(5.8, 1.3, 1.5), _n(A(0.42, -1, 0)))}
ARMS = {-1: (A(-3.7, 0.8, 11.3), A(-7.6, 2.0, 9.0), A(-8.5, -1.9, 11.7)),
        1: (A(3.7, 1.2, 11.3), A(7.0, 4.6, 9.0), A(8.4, 0.9, 9.4))}


def _mass(f):
    f.add(Ellipsoid((0, 2.4, 4.4), (4.3, 3.7, 3.3)))
    f.add(Ellipsoid((0, -0.6, 6.3), (5.0, 4.7, 4.5)), k=1.2)
    f.add(Ellipsoid((0.2, -1.9, 4.3), (4.4, 3.7, 2.9)), k=1.0)                         # hangs between the knees
    f.add(Ellipsoid((0, 1.6, 10.3), (3.9, 3.1, 3.2)), k=1.3)
    f.add(Ellipsoid((0, 3.0, 11.2), (3.2, 2.6, 2.9)), k=1.0)                           # hump
    f.add(_limb([A(0, 2.0, 12.2), A(-0.2, 0.0, 13.2), HD.p((0, 1.0, 0))], [2.5, 2.1, 2.2], 5), k=0.8)
    for s in (-1, 1):
        f.add(Ellipsoid((s * 2.1, -1.9, 9.7), (1.75, 1.0, 1.35), rot_matrix(-20, 0, s * 18)), k=0.5)  # slack breast
        f.add(Ellipsoid((s * 2.5, 4.1, 10.7), (1.3, 1.0, 2.0), rot_matrix(-12, s * 16, 0)), k=0.5)    # shoulder blade
        f.add(Ellipsoid((s * 2.0, 4.5, 3.4), (1.9, 1.7, 1.9)), k=0.5)                                 # buttock
        hip, kn, an, fw = LEGS[s]
        f.add(_limb([hip, hip * 0.5 + kn * 0.5 + A(0, 0, 0.3), kn], [2.2, 1.65, 1.15], 6), k=0.8)
        f.add(Sphere(kn + A(s * 0.15, -0.25, 0.15), 1.25), k=0.3)
        f.add(_limb([kn, kn * 0.6 + an * 0.4 + A(s * 0.1, 0.6, 0), an], [1.0, 1.1, 0.72], 6), k=0.35)
        f.add(_limb([kn - fw * -0.6 + A(0, 0, -0.9), an + fw * 0.45 + A(0, 0, 0.7)], [0.5, 0.42], 4), k=0.3)
        f.add(Sphere(an - fw * 0.5 + A(0, 0, -0.35), 0.85), k=0.3)
        sh, el, wr = ARMS[s]
        f.add(Sphere(sh, 1.55), k=0.8)
        f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.35, 1.05, 0.8], 5), k=0.6)
        f.add(Sphere(el + _n(2 * el - sh - wr) * 0.25, 0.95), k=0.2)
        f.add(_limb([el, el * 0.62 + wr * 0.38, wr], [0.85, 1.05, 0.64], 6), k=0.25)
        M = axes(wr - el)
        for o in (-0.45, 0.45):
            f.add(_limb([el * 0.55 + wr * 0.45 + M[:, 0] * o * 1.4, wr + M[:, 0] * o], [0.42, 0.3], 3), k=0.2)
    # rolls of slack skin under the breast and round the belly
    for y, z, rx, r in ((-3.9, 8.55, 3.5, 0.5), (-5.0, 3.5, 3.4, 0.62)):
        f.add(_limb([A(rx * 1.15 * math.sin(t), y + 3.3 * (1 - math.cos(t)), z + 1.1 * (1 - math.cos(t))) for t in np.linspace(-1.2, 1.2, 9)], [0.3, r, r * 1.1, r, 0.3], 3), k=0.4)
    # head
    f.add(HD.ell((0, 0.3, 0.9), (2.95, 3.0, 2.45)), k=0.6)
    f.add(HD.ell((0, 1.3, 1.5), (2.4, 2.3, 2.2)), k=0.5)
    f.add(HD.ell((0, -1.9, -0.1), (2.35, 1.5, 1.15)), k=0.5)
    f.add(_limb([HD.p(q) for q in ((-2.4, 0.3, -0.7), (-2.1, -1.6, -2.7), (0, -2.75, -3.75), (2.1, -1.6, -2.7), (2.4, 0.3, -0.7))], [1.0, 0.85, 0.95, 0.85, 1.0], 6), k=0.4)
    f.add(HD.ell((0, -0.9, -2.9), (1.9, 1.8, 1.1)), k=0.5)
    for s in (-1, 1):
        f.add(HD.ell((s * 2.05, -1.35, 0.15), (0.95, 0.95, 0.8)), k=0.4)                                # cheek


def _hide(f, seed):
    pick = config.fdm_pick
    n1, n2, n3 = Noise3(1.5, seed + 1), Noise3(0.55, seed + 2), Noise3(1.35, seed + 3)
    ix = np.nonzero(np.abs(f.d) < 0.7)
    x, y, z = (f.lo[k] + f.h * ix[k] for k in range(3))
    crease = np.clip(1 - np.abs(n3(x, y, z * 1.8)) / 0.36, 0, 1)
    crease = pick(0.17, 0.07) * crease * crease * (3 - 2 * crease) * np.clip(0.55 + n1(z, x, y), 0, 1)     # wrinkles run round the body
    f.d[ix] += (-0.1 * n1(x, y, z) - pick(0.07, 0.03) * np.clip(n2(x, y, z), -0.4, 1) + crease).astype(np.float32)


def _toes(f):
    pick = config.fdm_pick
    for s, (_h, _k, an, fw) in LEGS.items():
        S = A(-fw[1], fw[0], 0)
        ball = A(an[0], an[1], 0.85) + fw * 2.3
        f.add(_limb([an, an * 0.5 + ball * 0.5 + A(0, 0, 0.2), ball], [0.8, 0.85, 0.9], 4), k=0.3)
        f.add(Ellipsoid(ball, (1.55, 0.95, 0.75), np.stack([S, fw, A(0, 0, 1.0)], 1)), k=0.3)
        for t, ln in ((-0.62, 1.9), (-0.05, 2.4), (0.5, 2.1)):
            d = fw * math.cos(t) + S * math.sin(t)
            b = ball + S * math.sin(t) * 1.1
            e = b + d * ln
            if s < 0 and t < -0.5:
                e = TOE + _n(b - TOE) * 0.5
            f.add(_limb([b, b * 0.45 + e * 0.55 + A(0, 0, 0.5), e], [0.66, 0.6, 0.56], 5), k=0.15)
            f.add(_limb([e + A(0, 0, 0.12), e + d * 0.75 + A(0, 0, 0.1), e + d * 1.35 - A(0, 0, 0.35)], [pick(0.46, 0.58), pick(0.4, 0.58), pick(0.32, 0.56)], 4), k=0.05)


def _egg_hand(f):
    """Fingers up round the egg."""
    pick = config.fdm_pick
    wr = ARMS[-1][2]
    up = _n(EGG - wr)
    M = axes(up)
    c = EGG - up * 2.0
    f.add(_limb([wr, c], [0.66, 0.85], 4), k=0.25)
    f.add(Ellipsoid(c, (1.2, 1.1, 0.75), M), k=0.25)
    f.add(Ellipsoid(EGG, (1.45, 1.45, 1.95), rot_matrix(8, 14, 0)), k=0.03)
    for a, ln in ((-28, 0.55), (62, 0.9), (118, 0.95), (205, 0.6)):   # azimuth round the egg: the front stays open
        a = math.radians(a)
        o = A(math.cos(a), math.sin(a), 0)
        o = _n(o - up * float(o @ up))
        r = 1.45 + 0.38
        P = [c + o * 0.8, EGG - up * 1.0 + o * (r - 0.05), EGG - up * 0.2 * (1 - ln) + o * (r + 0.1), EGG + up * 0.8 * ln + o * (r - 0.15)]
        f.add(_limb(P, [0.6, 0.58, pick(0.5, 0.58), pick(0.46, 0.58)], 5), k=0.12)
        f.add(Sphere(P[1], 0.6), k=0.08)
        f.add(_limb([P[3], P[3] + up * 0.6 - o * 0.25, P[3] + up * 1.05 - o * 0.6], [pick(0.42, 0.58), pick(0.38, 0.58), pick(0.32, 0.56)], 4), k=0.05)


def _face(f, rng):
    pick = config.fdm_pick
    L = HD
    f.sub(L.ell((0, -2.6, -1.75), (1.75, 2.6, 1.45)), k=0.2)
    f.sub(L.ell((0, -0.7, -1.6), (1.1, 1.3, 0.9)), k=0.3)
    ring = [A(1.95 * math.cos(t), -2.75 + 0.75 * math.cos(t) ** 2, -1.75 + 1.62 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 21)]
    f.add(_limb([L.p(q) for q in ring], [0.42] * 2, 2), k=0.2)
    f.add(_limb([L.p(q) for q in ((0.1, -0.4, -2.6), (0.1, -1.8, -2.35), (0.25, -3.0, -2.5), (0.45, -3.9, -3.1))], [0.9, 0.85, 0.75, 0.55], 6), k=0.15)  # tongue
    f.sub(_limb([L.p(q) for q in ((0.1, -1.6, -1.45), (0.25, -3.0, -1.72), (0.45, -4.1, -2.5))], [0.15, 0.2, 0.12], 5), k=0.15)
    for x, z, ln, sg in ((-1.45, -0.62, 0.8, -1), (-0.75, -0.3, 1.35, -1), (0.0, -0.22, 0.75, -1), (0.75, -0.3, 1.0, -1), (1.45, -0.62, 0.75, -1),
                         (-1.5, -2.65, 1.3, 1), (-0.75, -3.15, 0.75, 1), (1.45, -2.75, 1.45, 1)):
        p = A(x, -2.75 + 0.3 * abs(x), z)
        o = A(rng.uniform(-0.2, 0.2), -0.1, sg)
        w = pick(0.42, 0.62)
        f.add(_limb([L.p(p - o * 0.25), L.p(p + o * ln * 0.6), L.p(p + o * ln)], [w, w * 0.9, pick(0.3, 0.56)], 3), k=0.06)
    # snout, flat, with the nostrils to the front
    f.add(L.ell((0, -3.1, 0.75), (1.15, 0.7, 0.75)), k=0.25)
    for s in (-1, 1):
        f.add(L.sphere((s * 0.85, -3.15, 0.55), 0.5), k=0.15)
        f.sub(L.ell((s * 0.5, -3.75, 0.62), (0.27, 0.45, 0.36)), k=0.08)
        f.add(_limb([L.p(q) for q in ((s * 1.05, -2.95, 0.35), (s * 2.0, -2.5, -0.35), (s * 2.35, -1.7, -1.3))], [0.25, 0.36, 0.3], 5), k=0.2)  # fold to the corner of the mouth
    for z in (1.35, 1.75):
        f.sub(_limb([L.p((x, -2.95 + 0.1 * x * x, z + 0.25 * x * x)) for x in (-0.7, 0, 0.7)], [0.1, pick(0.17, 0.2), 0.1], 4), k=0.1)
    # right eye bulging
    e = A(-1.35, -2.2, 1.75)
    f.sub(L.sphere(e + A(0, -0.4, 0), 0.95), k=0.2)
    f.add(L.sphere(e, 0.98), k=0.03)
    look = L.R.T @ _n(BEAK - L.p(e))
    look = _n(A(0.3, -1.0, 0.12) + 0.4 * look)
    f.sub(L.sphere(e + look * 1.02, pick(0.3, 0.36)), k=0.04)
    for sg, w in ((1, 0.3), (-1, 0.32)):
        f.add(_limb([L.p(e + A(1.1 * math.cos(t), -0.42 - 0.35 * math.sin(t), sg * 1.0 * math.sin(t))) for t in np.linspace(0, math.pi, 9)], [w, w], 2), k=0.12)
    f.add(_limb([L.p(q) for q in ((-0.5, -2.65, 2.55), (-1.4, -2.3, 3.05), (-2.5, -1.4, 2.6))], [0.45, 0.6, 0.45], 5), k=0.4)      # brow flung up
    # left eye screwed shut
    c = A(1.35, -2.35, 1.6)
    f.add(L.ell(c + A(0, 0.35, 0), (1.0, 0.75, 0.8)), k=0.2)
    f.sub(_limb([L.p(q) for q in (c + A(-0.75, -0.35, 0.0), c + A(0, -0.55, -0.14), c + A(0.95, 0.05, 0.12))], [0.14, pick(0.22, 0.25), 0.14], 5), k=0.08)
    f.add(_limb([L.p(q) for q in ((0.35, -2.95, 1.75), (1.2, -2.85, 2.25), (2.4, -1.8, 2.35))], [0.45, 0.6, 0.4], 5), k=0.15)
    for a in (-0.35, 0.1, 0.5):
        q = c + A(1.15, 0.15, 0.1)
        f.sub(_limb([L.p(q), L.p(q + A(0.55, 0.55, a * 1.2))], [pick(0.17, 0.2), 0.1], 3), k=0.1)
    # horn stubs, one broken
    for s, ln in ((-1, 1.7), (1, 0.8)):
        b = A(s * 1.45, -0.7, 3.0)
        d = _n(A(s * 0.35, 0.15, 1.0))
        f.add(L.sphere(b, 0.85), k=0.3)
        f.add(_limb([L.p(b), L.p(b + d * ln * 0.6), L.p(b + d * ln + A(-s * 0.1, 0.25 * ln, 0))], [0.75, 0.62, pick(0.34, 0.52) if s < 0 else 0.55], 5), k=0.06)
    # drool
    f.add(_limb([L.p((-0.75, -3.3, -3.6)), L.p((-0.75, -3.65, -4.4)), L.p((-0.72, -3.4, -5.1))], [0.42, pick(0.35, 0.56), pick(0.44, 0.56)], 4), k=0.12)


def _ear(f, s, tip, up):
    """Ragged bat ear: a cupped fan between a front rib and the tip."""
    pick = config.fdm_pick
    L = HD
    h = pick(0.35, 0.59)
    tip = A(tip)
    a, b = L.p((s * 2.5, -0.7, 1.6)), L.p((s * 2.5, 0.9, -0.5))
    m = (a + b) / 2
    e1 = a * 0.45 + tip * 0.55 + up * 0.75
    e2 = b * 0.55 + tip * 0.45 - up * 0.75
    back = _n(np.cross(tip - m, up)) * s
    back = back if back[1] > 0 else -back
    c = m * 0.55 + tip * 0.45 + back * 0.55
    for t in ((a, e1, c), (e1, tip, c), (tip, e2 * 0.75 + tip * 0.25 + up * 0.3, c), (e2, b, c), (a, b, c), (e2 * 0.55 + tip * 0.45 + up * 0.5, e2, c)):
        f.add(Tri(*t, h), k=0.15)
    f.add(_limb([a, e1, tip], [0.55, 0.44, pick(0.38, 0.54)], 6), k=0.12)
    f.add(_limb([b, e2], [0.55, 0.42], 4), k=0.15)
    f.add(_limb([m, c - back * 0.1, c * 0.4 + tip * 0.6], [0.6, 0.4, 0.3], 4), k=0.2)


def _skin(f, rng):
    """Navel, ribs, knobs of spine, warts, sores."""
    pick = config.fdm_pick
    p = f.surface_point(A(0.1, 0, 5.9), A(0, -1.0, 0), 9.0)
    f.add(Torus(p + A(0, 0.1, 0), (0, -1.0, 0.1), 0.62, 0.3), k=0.3)
    f.sub(Ellipsoid(p, (0.32, 0.8, 0.4)), k=0.12)
    for z, y, d in ((13.0, 2.4, A(0, 0.6, 1)), (12.0, 3.0, A(0, 1, 0.6)), (10.8, 3, A(0, 1, 0.2)), (9.5, 3, A(0, 1, 0)), (8.2, 2.5, A(0, 1, -0.05)), (7.0, 2.4, A(0, 1, -0.05)), (5.8, 2.4, A(0, 1, 0))):
        q = f.surface_point(A(0, y * 0.5, z), d, 8.0)
        if q is not None:
            f.add(Ellipsoid(q - _n(d) * 0.1, (0.55, 0.6, 0.45)), k=0.2)
    for s in (-1, 1):
        for z in (10.2, 9.3, 8.4):
            q = [f.surface_point(A(0, 1.5, z + 0.3), A(s * math.sin(t), math.cos(t), -0.25 * math.sin(t)), 7.0) for t in (0.3, 0.6, 0.9, 1.2)]
            q = [v for v in q if v is not None]
            if len(q) == 4:
                f.add(_limb(q, [0.1, 0.3, 0.1], 4), k=0.5)
    seg = [(A(0, 0.5, 4.5), A(0, 1.8, 11.5), 1.0), (HD.p((0, 0.5, 0.8)), HD.p((0, 1.2, 1.3)), 0.35)]
    seg += [(v[0], v[1], 0.25) for v in LEGS.values()] + [(v[0], v[1], 0.2) for v in ARMS.values()]
    w = A([v[2] for v in seg])
    done = []
    for i in range(pick(230, 70)):
        a, b, _ = seg[rng.choice(len(seg), p=w / w.sum())]
        d = _n(rng.normal(size=3))
        q = f.surface_point(a + (b - a) * rng.uniform(), d, 7.0)
        r = rng.choice([0.3, 0.36, 0.45, 0.6], p=[0.4, 0.3, 0.2, 0.1])
        face = HD.R.T @ (q - HD.c) if q is not None else None
        if q is None or q[2] < 1.6 or any(np.linalg.norm(q - v) < r + s + 0.35 for v, s in done) or (face[1] < -1.2 and np.linalg.norm(face) < 5.2):
            continue
        done.append((q, r))
        f.add(Ellipsoid(q - d * 0.12, (r, r, r * 0.8), axes(d)), k=0.12)
        if r > 0.4 and not config.FDM:
            f.sub(Sphere(q + d * r * 0.75, 0.24), k=0.08)


# ------------------------------------------------------------------ the goose
def _goose(f):
    pick = config.fdm_pick
    S = _n(np.cross(GF, (0, 0, 1.0)))                    # to its right
    U = np.cross(S, GF)
    M = np.stack([S, GF, U], 1)
    p = lambda x, y, z: GB + M @ A(x, y, z)  # noqa: E731
    f.add(Ellipsoid(GB, (1.65, 2.5, 1.6), M), k=0.05)
    f.add(Ellipsoid(p(0, 1.2, -0.1), (1.4, 1.5, 1.4), M), k=0.4)
    neck = [p(0, 1.9, 0.5), p(0, 3.1, 1.9), p(-0.15, 2.9, 3.6), BEAK + A(1.75, 0.5, 2.0), BEAK + A(0.85, 0.15, 1.3)]
    f.add(_limb(neck, [1.2, 0.86, 0.72, 0.76, 0.8], 8), k=0.35)
    hd = neck[-1]
    d = _n(BEAK - hd)
    N = axes(d)
    f.add(Ellipsoid(hd, (0.98, 0.98, 1.25), N), k=0.15)
    f.add(Sphere(hd + d * 0.75 + A(0, -0.2, 0.62), 0.36), k=0.2)     # knob of the bill
    f.add(_limb([hd + d * 0.6, BEAK + d * 0.25], [0.72, pick(0.46, 0.56)], 3), k=0.08)
    side = _n(np.cross(d, (0, -0.5, 1.0)))
    for s in (-1, 1):
        q = hd + side * s * 0.86 + A(0, 0, 0.2)
        f.add(Sphere(q, 0.36), k=0.02)
    if not config.FDM:
        f.sub(_limb([hd + d * 0.9 + A(-0.55, -0.4, -0.1), BEAK + d * 0.3 + A(-0.4, -0.35, 0)], [0.1, 0.1], 3), k=0.05)
        for j in range(7):                                # furrows down a goose's neck
            a = 2 * math.pi * j / 7
            P = [n + (S * math.cos(a) + GF * math.sin(a)) * r for n, r in zip(neck[1:4], (0.86, 0.72, 0.74))]
            f.sub(_limb(P, [0.06, 0.09, 0.05], 6), k=0.08)
    # breast and back: rows of small feathers
    for i, y in enumerate((-1.6, -0.8, 0.0, 0.8, 1.6)):
        rr = math.sqrt(max(0.05, 1 - (y / 2.6) ** 2))
        n = pick(10, 7)
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n
            o = M @ A(math.cos(a), 0, math.sin(a))
            q = GB + M @ A(1.62 * rr * math.cos(a), y, 1.58 * rr * math.sin(a))
            f.add(Ellipsoid(q - GF * 0.15, (0.52, 0.72, 0.26), np.stack([np.cross(GF, o), GF, o], 1) @ rot_matrix(-14, 0, 0)), k=0.06)
    # tail
    th = pick(0.36, 0.6)
    for j in (-2, -1, 0, 1, 2):
        f.add(feather(p(0.3 * j, -1.8, 0.1), p(0.85 * j, -4.0 + 0.2 * abs(j), 0.9), 0.55, S, th), k=0.05)
    # wings, up and beating
    for s in (-1, 1):
        u = _n(S * s * (0.6 if S[0] * s < 0 else 0.42) + U * 0.95)
        b = -GF
        n = _n(np.cross(u, b))
        n = n if n @ S * s > 0 else -n
        s0 = p(s * 1.15, 0.7, 0.9)
        el, wr = s0 + u * 1.7 + b * 0.7, s0 + u * 3.4 - b * 0.35
        f.add(_limb([s0, el, wr], [0.85, 0.66, 0.6], 6), k=0.25)
        for j in range(5):                                # primaries
            t = math.radians(2 + 15 * j)
            q = wr + (el - wr) * 0.12 * j
            f.add(feather(q, q + (u * math.cos(t) + b * math.sin(t)) * (3.8 - 0.18 * j) + n * 0.25, 0.62, u * -math.sin(t) + b * math.cos(t), th, 0.15, n), k=0.04)
        for j in range(4):                                # secondaries
            t = math.radians(74 + 9 * j)
            q = wr + (el - wr) * (0.62 + 0.2 * j) - u * 0.35 * j
            f.add(feather(q, q + (u * math.cos(t) + b * math.sin(t)) * (3.0 - 0.15 * j), 0.62, u * -math.sin(t) + b * math.cos(t), th, 0.15, n), k=0.04)
        for j in range(7):                                # coverts
            t = math.radians(8 + 13 * j)
            q = wr * (1 - j / 7) + s0 * (j / 7) + n * 0.3
            f.add(feather(q, q + (u * math.cos(t) + b * math.sin(t)) * 1.9 + n * 0.05, 0.52, u * -math.sin(t) + b * math.cos(t), pick(0.32, 0.45)), k=0.04)
    # legs through the fist, feet paddling below it
    ax = _n(p(0, -0.3, -1.2) - FIST)
    for s in (-1, 1):
        a = p(s * 0.6, -0.4, -1.1)
        q = FIST + S * s * 0.22
        ft = FIST - ax * 2.0 + S * s * 0.95
        f.add(_limb([a, q, ft], [pick(0.55, 0.6), pick(0.42, 0.52), pick(0.4, 0.52)], 5), k=0.12)
        d = _n(GF * 0.8 - ax * 0.75 + S * s * 0.25)
        w = _n(np.cross(d, ax))
        T = [ft + d * 1.7 * math.cos(v) + w * 1.7 * math.sin(v) for v in (-0.6, 0, 0.6)]
        for t in T:
            f.add(_limb([ft, t], [pick(0.42, 0.6), pick(0.36, 0.6)], 2), k=0.06)
        for t0, t1 in zip(T, T[1:]):
            f.add(Tri(ft, t0, t1, pick(0.35, 0.6)), k=0.08)
    wr = ARMS[1][2]
    w = grip(f, FIST, ax, _n(wr - FIST), 0.62, 0.68, 1, 1, 0.8)
    f.add(_limb([w, wr], [0.8, 0.66], 3), k=0.25)


def _gosling(f):
    pick = config.fdm_pick
    d = _n(A(-0.86, 0.5, 0))
    S = A(d[1], -d[0], 0)
    c = A(TOE[0], TOE[1], 0) - d * 3.75 + A(0, 0, 1.75)
    M = np.stack([S, d, A(0, 0, 1.0)], 1)
    fuzz = Noise3(0.4, 5)
    fn = lambda X, Y, Z: pick(0.05, 0.0) * fuzz(X, Y, Z)  # noqa: E731
    f.add(Displace(Ellipsoid(c, (1.15, 1.45, 1.1), M @ rot_matrix(10, 0, 0)), fn, 0.06), k=0.1)
    f.add(Ellipsoid(c - d * 1.5 + A(0, 0, 0.45), (0.6, 0.65, 0.5), M), k=0.3)          # tail
    hd = A(TOE[0], TOE[1], 0) - d * 1.75 + A(0, 0, 3.0)
    f.add(_limb([c + d * 0.7 + A(0, 0, 0.4), hd], [0.8, 0.6], 3), k=0.2)
    f.add(Displace(Sphere(hd, 0.92), fn, 0.06), k=0.1)
    b = _n(TOE + A(0, 0, 0.3) - hd)
    f.add(_limb([hd + b * 0.6, TOE + A(0, 0, 0.35)], [0.58, pick(0.42, 0.55)], 3), k=0.05)
    for s in (-1, 1):
        f.sub(Sphere(hd + S * s * 0.88 + d * 0.25 + A(0, 0, 0.2), pick(0.22, 0.27)), k=0.03)
        f.add(Ellipsoid(c + S * s * 1.0 - d * 0.3 + A(0, 0, 0.25), (0.42, 0.85, 0.5), M @ rot_matrix(22, 0, 0)), k=0.05)
        ft = A(*(c + S * s * 0.6)[:2], 0.4)
        f.add(_limb([c + S * s * 0.6 - A(0, 0, 0.7), ft], [0.45, 0.45], 2), k=0.1)
        f.add(Tri(ft - d * 0.2, ft + d * 0.9 + S * 0.5, ft + d * 0.9 - S * 0.5, pick(0.33, 0.5)), k=0.08)


# ------------------------------------------------------------------ the farmyard
def _nest(g, rng):
    pick = config.fdm_pick
    c = A(2.3, -8.0, 0.35)
    for k in range(pick(46, 26)):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(1.9, 2.75)
        t = a + math.pi / 2 + rng.normal(0, 0.35)
        o, d = A(math.cos(a) * 1.15, math.sin(a) * 0.85, 0), A(math.cos(t), math.sin(t), rng.normal(0, 0.12))
        m = c + o * r + A(0, 0, rng.uniform(0.0, 0.8) * (1.4 - abs(r - 2.35)))
        ln = rng.uniform(1.0, 1.7)
        q = [m - d * ln - o * 0.25, m, m + d * ln - o * 0.25]
        g.add(_limb(q, [pick(0.33, 0.55)] * 2, 3), k=0.05)
    g.add(Ellipsoid(c - A(0, 0, 0.1), (2.4, 1.8, 0.6)), k=0.2)
    for x, y, r in ((-0.85, 0.35, 20), (0.95, 0.55, 80)):
        g.add(Ellipsoid(c + A(x, y, 0.95), (0.95, 1.25, 0.95), rot_matrix(12, 0, r)), k=0.03)
    # the trodden one: a cup of shell with a broken rim, yolk running out
    L = Local(c + A(0.3, -0.95, 0.85), rot_matrix(25, 10, 0))
    n = 7
    f_ = lambda x, y, z: smax(smax(np.sqrt(x * x + y * y + z * z) - 1.05, 0.62 - pick(0.0, 0.3) - np.sqrt(x * x + y * y + z * z), 0.05), z - 0.25 - 0.3 * np.abs(((np.arctan2(y, x) / (2 * math.pi) * n) % 1) - 0.5) * 2, 0.05)  # noqa: E731
    g.add(_in(L, 1.3, f_), k=0.03)
    g.add(L.ell((0, 0, -0.35), (0.62, 0.62, 0.5)), k=0.05)


def _fence(g):
    """Four pickets on their rails, one of them snapped."""
    pick = config.fdm_pick
    P = [(105, 0.1, 6.2, 0), (127, -0.12, 6.9, 0), (149, 0.22, 4.2, 1), (171, 0.05, 6.4, 0)]
    tops = []
    for a, lean, h, broken in P:
        a = math.radians(a)
        o = A(math.cos(a), math.sin(a), 0)
        s = np.cross((0, 0, 1.0), o)
        u = _n(A(0, 0, 1.0) + s * lean - o * 0.06)
        x = _n(np.cross(o, u))
        L = Local(o * 9.75, np.stack([x, np.cross(u, x), u], 1))
        w, t = pick(0.8, 0.95), pick(0.43, 0.62)

        def slat(x, y, z, h=h, b=broken):
            if b:                                         # snapped: splinters on resin, a slant on FDM
                top = h - (0.7 * x + 0.5 if config.FDM else 0.8 * np.abs(np.sin(3 * x + 1)) + 0.5 * np.sin(6 * x))
            else:
                top = h - 0.95 * np.abs(x)
            return smax(smax(np.abs(x) - w, np.abs(y) - t - pick(0.06, 0) * np.sin(8 * x + 0.8 * np.sin(1.4 * z)), 0.1), np.maximum((z - top) * 0.7, -0.8 - z), 0.1) * 0.85
        g.add(_in(L, 7.6, slat), k=0.05)
        for z in (1.9, 4.6):
            if not (broken and z > 3):
                g.add(L.sphere((0, t + 0.05, z), 0.3), k=0.03)
        tops.append(L)
    for z, k in ((1.9, 3), (4.6, 1)):
        for i in range(k):
            g.add(_limb([tops[i].p((0, -0.65, z)), tops[i + 1].p((0, -0.65, z))], [pick(0.45, 0.55)] * 2, 2), k=0.05)


def _cloud(g, seed):
    """The stench, rolling out behind it."""
    nz = Noise3(1.1, seed + 9)
    pick = config.fdm_pick
    for x, y, z, r in ((0.3, 7.6, 1.0, 1.9), (2.8, 7.9, 0.8, 1.7), (5.2, 6.6, 0.7, 1.6), (7.4, 4.6, 0.6, 1.4), (1.3, 9.0, 0.6, 1.4), (4.2, 8.9, 0.5, 1.3), (-1.6, 8.6, 0.5, 1.2),
                       (1.7, 7.4, 2.7, 1.45), (3.9, 7.4, 2.2, 1.25), (2.6, 7.9, 4.0, 1.1), (3.3, 8.2, 5.1, 0.85), (2.7, 8.5, 5.9, 0.62), (9.0, 3.0, 0.4, 1.0)):
        c = A(x, y, z)
        g.add(Displace(Ellipsoid(c, (r, r, r * 0.88)), lambda X, Y, Z, r=r: 0.14 * r * nz(X, Y, Z), 0.15 * r), k=0.12)
        if r > 1.0:                                       # a scroll on each puff
            d = _n(c - A(0.5, 1.5, -1.0))
            M = axes(d)
            q = [c + (d * math.sqrt(max(0.1, 1 - (0.75 * (1 - t / 9.5)) ** 2)) + (M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)) * 0.75 * (1 - t / 9.5)) * r * 1.03 for t in np.linspace(0, 7.5, 18)]
            g.sub(_limb(q, [pick(0.17, 0.2)] * 2, 2), k=0.08)


def _prints(g):
    for x, y, a in ((-2.2, -9.2, 100), (-1.2, -6.9, 80), (9.0, -5.0, 60), (7.4, -7.3, 70), (-9.8, -1.2, 110)):
        a = math.radians(a)
        d, s = A(math.cos(a), math.sin(a), 0), A(-math.sin(a), math.cos(a), 0)
        c = lay(g, x, y, 0.12)
        for t in (-0.5, 0, 0.5):
            g.sub(_limb([c - d * 0.6, c + (d * math.cos(t) + s * math.sin(t)) * 0.9], [0.18, 0.24], 2), k=0.12)


def build(seed=1818):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R_top = base_dims(D)[2]
    f, g = new_field(D, 24.0, 0.085), new_field(D, 9.0, 0.085)
    g.add(ground(R_top, "earth", seed, 0.15, 1.1))
    _prints(g)
    _nest(g, rng)
    _fence(g)
    _cloud(g, seed)
    _mass(f)
    _hide(f, seed)
    _toes(f)
    _skin(f, rng)
    _face(f, rng)
    HEAD_TOP = float(f.surface_point(HD.p((0, 0, 1)), HD.R[:, 2], 6.0)[2])
    _ear(f, -1, HD.p((-6.6, 1.6, 1.4)), HD.R @ _n(A(-0.25, 0, 1.0)))
    _ear(f, 1, BEAK + A(0.1, 0, -0.15), _n(A(-0.45, 0, 1.0)))
    _egg_hand(f)
    _goose(f)
    _gosling(f)
    X, Y, Z = g.grid()
    g.d = smax(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15 + 0.1 * np.clip(Z, 0, 6)), 0.2).astype(np.float32)
    merge(f, g, 0.1)
    return finish(f, D, 0.01)


def measure_height(m):
    """Crown of the head above the base top (horns and goose excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dretch.py",
#  "items": [
#   {"id": "detail:dretch", "name": "Dretch", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/dretch.jpg", "hp": 18, "armor_class": 11, "challenge": 0.25, "stat_block": "Dretch (SRD 5.1)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["fangs", "fetid cloud", "goose", "gosling", "nest", "pot belly", "ragged ears", "warts"],
#     "gear": ["egg"],
#     "immunity": ["poison"],
#     "pose": ["squatting, howling, a stolen goose biting its ear, an egg in the other hand"],
#     "race": ["dretch"],
#     "resistance": ["cold", "fire", "lightning"],
#     "role": ["minion"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
