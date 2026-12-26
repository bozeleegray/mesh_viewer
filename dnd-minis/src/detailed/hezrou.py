"""Hezrou, Large, 50 mm base: the toad demon of the Abyss, whose stench drops a man before its claws do.

Detail pass, sculpted from scratch:
- Pose: squatting toad-fashion in its bog, knees up and out, one webbed hand planted in the mud, the other raised to
  strike. Its tongue has shot out and wound twice round a dwarf, whom it is hauling in.
- Head: a broad, flat toad's head with the jaws wide open on rows of crooked fangs, a ribbed palate, bulging eyes with
  slit pupils under horned brows, pitted poison glands behind them, and a blown-out throat sac.
- Body: hanging belly with rolls of skin, a humped back with a crest of plates and rows of curved spines, long shanks,
  webbed hands and feet, and warts of all sizes, the large ones pitted.
- Dwarf: leaning back against the pull, one heel ploughing the mud and the other boot kicking, holding his nose with one
  hand and swinging a warhammer with the other; mail shirt, forked beard with rings, eyes screwed shut.
- Base: a bog with a pool where its spawn hatch (strings of eggs and fanged tadpoles), dead reeds, the dwarf's
  dropped shield and a crow that the stench has killed.
In FDM there are fewer warts and teeth, the webs and spines are thicker and the finest relief is left out.

Engraved HP 136 (SRD 5.1 Hezrou).

Conventions: millimetres, Z up, the hezrou faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, heightfield
from detailkit.sdf import Cone, Displace, Ellipsoid, Func, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Inside, Torus
from detailed.loft import curve
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, lay, new_field, rod

META = {"name": "Hezrou", "diam": 50.0, "size": "L", "height": 35.0, "color": (96, 110, 70)}
TAGS = {"category": "monster", "race": "hezrou", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["toad head", "gaping jaws", "long tongue", "spines", "warts", "webbed claws", "captured dwarf", "spawning pool"],
        "pose": "squatting, tongue wound round a struggling dwarf, claw raised"}
HEAD_TOP = None

HR = rot_matrix(6, -5, 13)
HC = A(0.0, -4.0, 25.2)  # hinge of the jaws
UP = Local(HC, HR @ rot_matrix(-19, 0, 0))
LO = Local(HC, HR @ rot_matrix(25, 0, 0))
DW = Local((9.4, -14.4, 6.9), rot_matrix(-24, 6, 14), 1.06)  # the dwarf's pelvis
POOL = (-11.0, 13.0, 8.6)


class Tri(Prim):
    """Triangular plate a, b, c of half thickness r with round edges (skin between toes, frills)."""

    def __init__(self, a, b, c, r):
        self.v, self.r = [A(a), A(b), A(c)], float(r)

    def bbox(self):
        return np.min(self.v, 0) - self.r, np.max(self.v, 0) + self.r

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X, Y, Z], -1)
        a, b, c = self.v
        n = np.cross(b - a, a - c)
        e2, inside = None, np.zeros(X.shape)
        for p, q in ((a, b), (b, c), (c, a)):
            e, w = q - p, P - p
            t = np.clip((w @ e) / (e @ e), 0, 1)
            d2 = ((w - t[..., None] * e) ** 2).sum(-1)
            e2 = d2 if e2 is None else np.minimum(e2, d2)
            inside += np.sign(w @ np.cross(e, n))
        pl = ((P - a) @ n) ** 2 / (n @ n)
        return np.sqrt(np.where(inside < 2, e2, pl)) - self.r


# ------------------------------------------------------------------ the demon
def _torso(f):
    f.add(Ellipsoid((0, 6.5, 8.5), (8.4, 6.8, 6.4)))
    f.add(Ellipsoid((0, 1.6, 12.2), (9.6, 8.6, 8.6)), k=2.0)
    f.add(Ellipsoid((0, -1.2, 8.6), (8.6, 6.6, 5.4)), k=1.6)  # the belly hangs between the knees
    f.add(Ellipsoid((0, 2.6, 20.6), (9.3, 7.4, 7.0)), k=2.2)
    f.add(Ellipsoid((0, 6.4, 21.0), (7.6, 5.8, 7.2)), k=2.0)  # hump
    for s in (-1, 1):
        f.add(Ellipsoid((s * 8.2, 1.4, 22.8), (4.3, 4.4, 4.2)), k=1.4)  # shoulders
        f.add(Ellipsoid((s * 5.4, 7.6, 24.2), (3.6, 3.2, 4.2), rot_matrix(20, s * 24, 0)), k=1.0)  # trapezius over the blades
        f.add(Ellipsoid((s * 6.6, 8.4, 18.0), (3.2, 2.9, 5.0), rot_matrix(-8, s * -14, 0)), k=1.0)
        f.add(Ellipsoid((s * 4.6, -4.4, 18.2), (4.2, 2.6, 2.7), rot_matrix(0, s * 14, 0)), k=0.9)  # slack breast
    # rolls of skin under the belly and at the flanks
    for y, z, rx, r in ((-5.9, 12.6, 7.4, 1.15), (-6.5, 9.4, 7.0, 1.25), (-5.4, 6.2, 6.0, 1.2)):
        pts = [A(rx * math.sin(t) * 1.12, y + 5.4 * (1 - math.cos(t)), z + 1.6 * (1 - math.cos(t))) for t in np.linspace(-1.35, 1.35, 9)]
        f.add(_limb(pts, [0.6, r, r * 1.1, r, 0.6], 3), k=0.9)
    f.add(Cone((0, -2.0, 24.0), (0, 2.0, 22.5), 6.2, 6.6), k=1.8)  # no neck


def _leg(f, s, hip, kn, an, toe):
    f.add(Cone(hip, kn, 4.7, 2.9), k=1.6)
    m = (hip + kn) / 2
    f.add(Ellipsoid(m + A(0, 0, 1.3), (4.6, 3.0, 2.9), axes(kn - hip) @ rot_matrix(0, 90, 0)), k=1.0)  # thigh muscle
    f.add(Ellipsoid(m + A(0, 1.8, -1.6), (4.4, 2.6, 2.4), axes(kn - hip) @ rot_matrix(0, 90, 0)), k=1.0)
    f.add(Sphere(kn + A(s * 0.5, -0.4, 0.3), 2.5), k=0.7)
    d = _n(an - kn)
    f.add(_limb([kn, kn * 0.62 + an * 0.38 + A(s * 0.2, 0.9, 0), an], [2.5, 2.75, 1.6], 7), k=0.8)
    f.add(_limb([kn + d * 1.0 + A(s * 0.6, -1.6, 0), an + A(s * 0.2, -0.8, 1.2)], [0.95, 0.7], 5), k=0.7)  # shin
    f.add(Sphere(an + A(0, 0.9, -0.3), 1.45), k=0.6)  # heel
    fw = _n(A(toe[0], toe[1], 0))
    ball = A(an[0], an[1], 1.25) + fw * 4.4
    f.add(Cone(an, ball, 1.7, 1.55), k=0.7)
    sd = A(-fw[1], fw[0], 0)
    f.add(Ellipsoid(ball, (2.6, 1.7, 1.25), np.stack([sd, fw, A(0, 0, 1.0)], 1)), k=0.6)
    _digits(f, ball + A(0, 0, -0.15), fw, sd, A(0, 0, 1.0), (4.0, 5.2, 5.4, 4.4), (-38, -13, 11, 35), 0.98, 0.35, 1.5, 0.0)


def _digits(f, c, fw, sd, up, lens, angs, r, arch, claw, curl, spread=0.62, web=0.8):
    """Webbed fingers or toes fanned from the palm c. up: back of the hand; curl: how far the tips bend toward the palm."""
    pick = config.fdm_pick
    P = []
    for ln, a in zip(lens, angs):
        t = math.radians(a)
        d = fw * math.cos(t) + sd * math.sin(t)
        b = c + sd * spread * 3.2 * math.sin(t) * 1.2 + fw * 0.7
        m = b + d * ln * 0.52 + up * arch * 1.6
        e = b + d * ln * (1.0 - 0.18 * curl) + up * (arch * 0.6 - curl * 0.42 * ln)
        P.append((b, m, e))
        f.add(_limb([b, b * 0.5 + m * 0.5 + up * 0.12, m, m * 0.5 + e * 0.5 + up * 0.1, e], [r * 1.05, r * 0.86, r * 1.05, r * 0.8, r * 0.88], 3), k=0.35)
        q = _n(e - m)
        f.add(Sphere(e, r * 0.95), k=0.2)
        g = _n(q - up * 0.45)
        f.add(_limb([e + up * 0.15, e + q * 0.55 * claw + up * 0.18, e + (q + g) * 0.55 * claw - up * 0.1], [r * 0.74, r * 0.6, pick(0.27, 0.5)], 5), k=0.07)
    h = pick(0.36, 0.56)
    for (b0, m0, e0), (b1, m1, e1) in zip(P, P[1:]):  # skin between them, scooped at the edge
        k0, k1 = m0 * (1 - web) + e0 * web, m1 * (1 - web) + e1 * web
        mid = (b0 + b1) * 0.1 + (k0 + k1) * 0.4 - up * 0.1
        c0 = (b0 + b1) / 2 - fw * 0.3
        for t in ((c0, b0, mid), (b0, k0, mid), (c0, b1, mid), (b1, k1, mid)):
            f.add(Tri(*t, h), k=0.3)


def _arm(f, s, sh, el, wr, bulge):
    f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [3.5, 2.9, 2.1], 8), k=1.0)
    m = sh * 0.45 + el * 0.55
    f.add(Ellipsoid(m + bulge * 1.2, (1.7, 1.7, 3.1), axes(el - sh)), k=0.8)  # biceps
    f.add(Ellipsoid(m - bulge * 1.1, (1.6, 1.7, 3.3), axes(el - sh)), k=0.8)  # triceps
    f.add(Sphere(el - _n(sh + wr - 2 * el) * 0.7, 1.75), k=0.6)  # elbow
    f.add(_limb([el, el * 0.68 + wr * 0.32, wr], [2.1, 2.55, 1.5], 8), k=0.8)
    M = axes(wr - el, tuple(bulge))
    for o in (-0.8, 0.0, 0.8):  # tendons
        f.add(_limb([el * 0.55 + wr * 0.45 + M[:, 0] * o * 1.5 - M[:, 1] * 1.4, wr + M[:, 0] * o * 0.9 - M[:, 1] * 0.95], [0.75, 0.5], 4), k=0.45)


def _limbs(f):
    _leg(f, -1, A(-5.6, 7.2, 8.6), A(-14.8, 1.4, 12.2), A(-13.4, 7.4, 3.0), (-0.62, -1.0))
    _leg(f, 1, A(5.6, 7.2, 8.6), A(14.8, 0.8, 12.4), A(13.6, 7.0, 3.0), (0.52, -1.0))
    # right hand planted in the mud
    sh, el, wr = A(-9.2, 0.6, 22.6), A(-17.4, -5.6, 17.6), A(-11.4, -9.2, 5.4)
    _arm(f, -1, sh, el, wr, _n(A(0.2, -1, 0.3)))
    c = A(-10.7, -10.5, 2.5)
    f.add(Cone(wr, c, 1.6, 1.7), k=0.6)
    fw, sd = _n(A(-0.12, -1, -0.28)), _n(A(1.0, -0.12, 0))
    up = np.cross(sd, fw)
    f.add(Ellipsoid(c, (2.5, 2.2, 1.35), np.stack([sd, fw, up], 1)), k=0.6)
    _digits(f, c, fw, sd, up, (4.5, 5.4, 5.4, 4.6), (-50, -19, 13, 46), 1.02, 0.5, 1.8, 0.35)
    # left hand raised, claws spread
    sh, el, wr = A(9.2, 1.2, 23.0), A(17.6, 3.4, 25.2), A(16.8, -1.6, 32.6)
    _arm(f, 1, sh, el, wr, _n(A(-0.1, -0.5, 0.9)))
    c = A(16.2, -2.7, 35.0)
    f.add(Cone(wr, c, 1.6, 1.6), k=0.6)
    fw, sd = _n(A(-0.16, -0.42, 0.9)), _n(A(-1.0, 0.1, -0.13))
    sd = _n(sd - fw * (sd @ fw))
    up = np.cross(sd, fw)
    if up[1] < 0:
        up = -up
    f.add(Ellipsoid(c, (2.5, 2.3, 1.35), np.stack([sd, fw, up], 1)), k=0.6)
    _digits(f, c, fw, sd, up, (5.2, 6.6, 6.6, 5.4), (-54, -20, 14, 48), 1.04, 0.35, 2.5, 0.45)


def _head_mass(f):
    U, L = UP, LO
    top = lambda X, Y, Z: _loc(U, X, Y, Z)[2]  # noqa: E731
    low = lambda X, Y, Z: _loc(L, X, Y, Z)[2]  # noqa: E731
    f.add(Inside(U.ell((0, -1.6, 0.2), (8.9, 10.2, 5.4)), lambda X, Y, Z: -top(X, Y, Z), 0.7), k=1.2)
    f.add(Inside(L.ell((0, -1.4, 0.1), (8.7, 9.8, 3.6)), lambda X, Y, Z: low(X, Y, Z), 0.7), k=1.0)
    f.add(U.ell((0, -7.6, 2.3), (4.4, 3.2, 1.9)), k=1.2)  # snout
    f.add(L.ell((0, -3.4, -4.2), (6.4, 5.4, 4.3)), k=1.2)  # throat sac
    for s in (-1, 1):
        f.add(U.sphere((s * 5.0, -2.9, 4.6), 2.55), k=0.9)  # eye turrets
        f.add(U.ell((s * 6.4, 3.4, 3.4), (2.5, 4.3, 2.1), rot_matrix(18, s * 12, s * 16)), k=0.6)  # poison gland


def _loc(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return [(L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3)]


def _hide(f, seed):
    """Lumpy, granular skin and wrinkles, worked into the whole body before the hard parts go on."""
    pick = config.fdm_pick
    n1, n2, n3 = Noise3(2.4, seed + 1), Noise3(0.95, seed + 2), Noise3(0.5, seed + 3)
    for i in range(0, f.d.shape[0], 64):
        d = f.d[i:i + 64]
        ix = np.nonzero(np.abs(d) < 0.9)
        x, y, z = (f.lo[k] + f.h * (ix[k] + (i if k == 0 else 0)) for k in range(3))
        d[ix] += (-0.2 * n1(x, y, z) - pick(0.12, 0.1) * np.clip(n2(x, y, z), -0.2, 1) - pick(0.1, 0.0) * np.clip(n3(x, y, z), 0, 1)).astype(np.float32)


def _mouth(f, rng):
    pick = config.fdm_pick
    U, L = UP, LO
    f.sub(U.ell((0, -2.6, -0.3), (7.1, 8.1, 2.7)), k=0.35)
    f.sub(L.ell((0, -2.4, 0.3), (7.0, 7.7, 2.1)), k=0.35)
    # the gullet, and the skin at the corners of the mouth
    f.sub(Ellipsoid(HC + HR @ A(0, 1.4, -0.9), (4.4, 5.6, 2.5), HR @ rot_matrix(12, 0, 0)), k=0.7)
    g = [HC + HR @ A(*q) for q in ((0, 4.6, -1.3), (0, 7.5, -2.6), (0, 10.0, -5.0))]
    f.sub(_limb(g, [2.7, 2.3, 1.5], 6), k=0.4)
    for y, r in ((4.0, 3.3), (5.6, 2.75)):  # folds round the gullet
        f.add(Torus(HC + HR @ A(0, y, -1.2 - 0.3 * (y - 4)), HR @ _n(A(0, 1, -0.35)), r, 0.55), k=0.4)
    for s in (-1, 1):
        for y, r in ((-1.0, 0.95), (-2.7, 0.62)):
            a, b = U.p((s * 7.95, y, 0.5)), L.p((s * 7.75, y, -0.4))
            f.add(_limb([a, (a + b) / 2 - HR @ A(s * 0.8, -0.9, 0), b], [r, r * 0.8, r], 5), k=0.35)
    for y in (-7.6, -6.0, -4.4, -2.8):  # ribs of the palate
        w = 5.6 * math.sqrt(max(0.0, 1 - ((y + 2.6) / 8.1) ** 2))
        f.add(_limb([U.p((x * w, y - 0.8 * (1 - x * x), 0.05 + 2.2 * math.sqrt(max(0, 1 - x * x * 0.9)) * math.sqrt(max(0.05, 1 - ((y + 2.6) / 8.1) ** 2)))) for x in np.linspace(-1, 1, 7)], [pick(0.36, 0.5)] * 2, 3), k=0.2)
    # lips
    for J, w, l, y0, z, r in ((U, 8.35, 9.6, -1.6, 0.3, 0.8), (L, 8.2, 9.2, -1.4, -0.25, 0.85)):
        pts = [J.p((w * math.sin(t), y0 - l * math.cos(t), z)) for t in np.linspace(-1.55, 1.55, 15)]
        f.add(_limb(pts, [r * 0.9, r, r * 1.1, r, r * 0.9], 3), k=0.3)
    n = pick(19, 13)
    for J, w, l, y0, sg in ((U, 7.75, 9.0, -1.6, -1), (L, 7.6, 8.6, -1.4, 1)):
        for j in range(n):
            t = -1.3 + 2.6 * (j + (0.0 if sg < 0 else 0.5)) / (n - 1) + rng.uniform(-0.03, 0.03)
            if t > 1.33 or (sg > 0 and abs(t - 0.12) < 0.2):  # the tongue lies here
                continue
            big = j % 5 == 2
            ln = 2.7 if big else rng.uniform(1.1, 1.8)
            q = A(w * math.sin(t), y0 - l * math.cos(t), sg * -0.1)
            o = A(-math.sin(t) * 0.22 + rng.uniform(-0.14, 0.14), math.cos(t) * 0.22 + rng.uniform(-0.1, 0.1), 0)
            r = pick(0.52, 0.64) * (1.25 if big else 1.0)
            f.add(_limb([J.p(q), J.p(q + A(0, 0, sg * ln * 0.55) + o * 0.1), J.p(q + A(0, 0, sg * ln) + o * ln)], [r * 1.15, r * 0.85, pick(0.24, 0.5)], 4), k=0.08)
    for x in (-4.6, -3.0, -1.5, 3.4, 4.9):  # veins on the floor of the mouth
        q = [f.surface_point(L.p((x * w, y, -3.4)), L.R[:, 2], 4.4) for y, w in ((2.0, 0.6), (-0.8, 0.85), (-3.6, 1.0), (-6.4, 0.8))]
        q = [v for v in q if v is not None]
        if len(q) > 2:
            f.add(_limb(q, [0.6, pick(0.45, 0.55), 0.35], 4), k=0.3)
    # slime between the jaws
    for t in (-0.95, -0.5, 0.75):
        a, b = U.p((7.5 * math.sin(t), -1.6 - 8.8 * math.cos(t), 0.0)), L.p((7.4 * math.sin(t), -1.4 - 8.5 * math.cos(t), 0.0))
        f.add(_limb([a, a * 0.5 + b * 0.5 - A(0, 0, 0.2), b], [pick(0.55, 0.65), pick(0.31, 0.52), pick(0.55, 0.65)], 6), k=0.15)


def _face(f):
    pick = config.fdm_pick
    U = UP
    for s in (-1, 1):
        e = A(s * 5.35, -3.7, 4.9)
        f.sub(U.sphere(e + A(s * 0.3, -0.75, 0.1), 1.95), k=0.3)
        f.add(U.sphere(e, 1.95), k=0.04)
        look = _n(A(s * 0.62, -1.0, 0.05))
        M = U.R @ np.stack([_n(np.cross(look, (0, 0, 1))), np.cross(_n(np.cross(look, (0, 0, 1))), look), look], 1)
        c = U.p(e)
        f.sub(Ellipsoid(c + M[:, 2] * 2.0, (1.3, pick(0.42, 0.5), 0.6), M), k=0.06)  # a toad's pupil lies flat
        for up, z in ((1, 1.5), (-1, 1.5)):  # lids
            pts = []
            for t in np.linspace(-1, 1, 9):
                p = A(2.15 * t, up * z * (1 - t * t) ** 0.5 + 0.0, 0)
                p[2] = math.sqrt(max(0.05, 2.2 ** 2 - p[0] ** 2 - p[1] ** 2)) if abs(t) < 1 else 0.4
                pts.append(c + M @ p)
            f.add(_limb(pts, [0.45, 0.62 if up > 0 else 0.5, 0.45], 3), k=0.15)
        # brow: a bony ridge that runs back into a horn
        pts = [U.p((s * 2.2, -6.6, 4.3)), U.p((s * 3.5, -5.7, 6.7)), U.p((s * 5.8, -4.2, 7.7)), U.p((s * 7.5, -1.9, 7.6)), U.p((s * 8.6, 0.9, 8.4))]
        f.add(_limb(pts, [0.7, 1.0, 1.15, 0.95, pick(0.38, 0.52)], 5), k=0.35)
        f.add(_limb([U.p((s * 1.4, -9.4, 2.6)), U.p((s * 2.3, -7.4, 3.8)), U.p((s * 2.9, -5.2, 4.7))], [0.5, 0.75, 0.6], 5), k=0.5)
        # nostril
        f.add(Torus(U.p((s * 1.75, -10.2, 2.9)), U.R @ _n(A(s * 0.5, -0.7, 0.75)), 0.62, 0.32), k=0.25)
        f.sub(U.ell((s * 1.75, -10.3, 3.0), (0.42, 0.7, 0.42)), k=0.1)
        # wrinkles at the corner of the mouth
        for i in range(3):
            y = 0.6 + 1.25 * i
            q = [f.surface_point(U.p((s * 3, y, z)), U.R @ A(s * 1.0, 0.1, 0), 12.0) for z in (1.6, 0.2, -1.4)]
            if not any(p is None or abs((U.R.T @ (p - U.c))[0]) > 9.4 for p in q):
                f.add(_limb(q, [0.4, 0.6, 0.4], 4), k=0.3)
        # ear drum
        q = f.surface_point(U.p((s * 4, 0.6, 1.9)), U.R @ A(s, 0, 0.15), 9.0)
        if q is not None:
            nn = U.R @ _n(A(s, -0.05, 0.3))
            f.add(Torus(q, nn, 1.1, 0.34), k=0.2)
        for y in (-0.2, 1.8, 3.8, 5.6):  # pores of the gland
            q = f.surface_point(U.p((s * 6.2, y, 2.4)), U.R @ _n(A(s * 0.35, 0.05, 1)), 7.0)
            if q is not None:
                f.sub(Sphere(q + U.R @ A(0, 0, 0.1), 0.34), k=0.15)
    # wrinkles across the throat sac
    for i, z in enumerate((-3.4, -5.0, -6.5)):
        pts = []
        for a in np.linspace(-1.0, 1.0, 7):
            q = f.surface_point(LO.p((0, -2.0, z)), LO.R @ A(math.sin(a), -math.cos(a), -0.1), 9.0)
            if q is not None:
                pts.append(q)
        if len(pts) > 3:
            f.add(_limb(pts, [0.3, 0.5, 0.3], 3), k=0.35)


def _back(f, rng):
    """Crest of plates down the spine, and rows of curved spines either side."""
    pick = config.fdm_pick
    S = curve([A(0, 3.0, 25.0), A(0, 4.5, 22.5), A(0, 4.6, 18.0), A(0, 4.4, 13.0), A(0, 4.6, 8.0)], 60)
    D = curve([A(0, 0.35, 1), A(0, 0.8, 0.62), A(0, 1, 0.12), A(0, 1, -0.05), A(0, 1, -0.2)], 60)
    for j, i in enumerate(range(1, 60, 6)):
        d = _n(D[i])
        q = f.surface_point(S[i], d, 12.0)
        if q is None:
            continue
        h = (2.0, 2.7, 3.3, 3.5, 3.4, 3.1, 2.7, 2.3, 1.8, 1.4)[j]
        t = _n(np.cross((1, 0, 0), d))
        t = t if t[2] < 0 else -t  # down the back
        a, b, c = q - d * 0.7 - t * 1.25, q - d * 0.7 + t * 1.35, q + d * h + t * 0.9
        f.add(Tri(a, b, c, pick(0.44, 0.6)), k=0.25)
        f.add(_limb([a + d * 0.2, q + d * h * 0.55 - t * 0.1, c], [0.7, 0.58, pick(0.4, 0.56)], 5), k=0.2)
    for s in (-1, 1):
        for row, (x, w, h0) in enumerate(((3.4, 0.36, 2.7), (6.3, 0.85, 2.1))):
            for i in range(4 + 3 * row, 56, 8):
                d = _n(D[i] + A(s * w, 0, 0))
                q = f.surface_point(S[i] + A(s * x * 0.6, 0, 0), d, 12.0)
                if q is None:
                    continue
                h = h0 * rng.uniform(0.75, 1.2) * (1 - 0.35 * i / 60)
                f.add(Sphere(q - d * 0.2, 1.0), k=0.4)
                f.add(_limb([q - d * 0.4, q + d * h * 0.55 + A(0, 0, 0.1), q + d * h + A(s * 0.1, 0, 0.5)], [0.78, 0.56, pick(0.27, 0.5)], 5), k=0.15)
    for s, a, b in ((-1, A(-9.2, 0.6, 22.6), A(-17.4, -5.6, 17.6)), (1, A(9.2, 1.2, 23.0), A(18.2, 3.4, 25.2))):  # and on the upper arms
        for t in (0.15, 0.5, 0.85):
            d = _n(A(s * 0.45, 0.75, 0.75))
            q = f.surface_point(a + (b - a) * t, d, 6.0)
            if q is not None:
                f.add(_limb([q - d * 0.4, q + d * 1.0, q + d * 1.9 + A(0, 0, 0.35)], [0.75, 0.52, pick(0.27, 0.5)], 5), k=0.2)


def _warts(f, rng):
    pick = config.fdm_pick
    seg = [(A(0, 3, 9), A(0, 3, 21), 0.9), (UP.p((0, -5, 1.2)), UP.p((0, 3, 1.5)), 0.5)]
    for a, b in ((A(-9.2, 0.6, 22.6), A(-17.4, -5.6, 17.6)), (A(-17.4, -5.6, 17.6), A(-13.0, -11.6, 5.4)), (A(9.2, 1.2, 23.0), A(18.2, 3.4, 25.2)),
                 (A(18.2, 3.4, 25.2), A(18.6, -1.6, 32.8)), (A(-5.6, 7.2, 8.6), A(-14.8, 1.4, 12.2)), (A(5.6, 7.2, 8.6), A(14.8, 0.8, 12.4)),
                 (A(-14.8, 1.4, 12.2), A(-13.4, 7.4, 3.0)), (A(14.8, 0.8, 12.4), A(13.6, 7.0, 3.0))):
        seg.append((a, b, 0.32))
    w = A([s[2] for s in seg])
    done = []
    for i in range(pick(520, 200)):
        a, b, _ = seg[rng.choice(len(seg), p=w / w.sum())]
        d = _n(rng.normal(size=3))
        o = a + (b - a) * rng.uniform(0, 1)
        if np.all(o == a):
            continue
        q = f.surface_point(o, d, 11.0)
        if q is None or q[2] < 2.0:
            continue
        v = UP.R.T @ (q - HC)
        if v[1] < -1.0 and v[2] < 1.6 and abs(v[0]) < 9:  # not in the mouth
            continue
        if min(np.linalg.norm(q - UP.p((s * 5.35, -3.7, 4.9))) for s in (-1, 1)) < 3.5:
            continue
        r = rng.choice([pick(0.32, 0.5), 0.5, 0.75, 1.05], p=[0.4, 0.33, 0.19, 0.08])
        if any(np.linalg.norm(q - p) < 0.95 * (r + s) for p, s in done):
            continue
        done.append((q, r))
        f.add(Sphere(q - d * r * 0.3, r), k=0.22 * r + 0.06)
        if r > 0.7 and not config.FDM:
            f.sub(Sphere(q + d * r * 0.8, r * 0.42), k=0.08)


def _tongue(f):
    """Out over the lower lip, round the dwarf twice."""
    pick = config.fdm_pick
    pts = [LO.p((0.4, -0.5, -0.2)), LO.p((0.9, -5.0, 0.2)), LO.p((1.3, -9.6, 1.15)), LO.p((1.7, -11.9, 0.6))]
    q = pts[-1]
    e = DW.p((-3.9, 2.4, 4.6))
    pts += [q * 0.6 + e * 0.4 + A(-0.9, -0.8, -0.2), e]
    m = len(pts)
    for t in np.linspace(0, 1, 15):
        a = math.radians(168 + 560 * t)
        pts.append(DW.p((3.45 * math.cos(a), 3.0 * math.sin(a), 3.3 - 2.5 * t)))
    pts += [DW.p((3.9, -2.6, 0.6)), DW.p((4.9, -4.0, 1.4)), DW.p((5.2, -4.4, 2.6))]
    C = curve(pts, 110)
    R = np.interp(np.linspace(0, len(pts) - 1, 110), (0, 2, 4, m, m + 14, len(pts) - 1), (2.0, 1.75, 1.15, 0.98, 0.9, pick(0.6, 0.7)))
    f.add(_limb(list(C), list(R), 1), k=0.08)
    if not config.FDM:  # papillae
        for i in range(12, 100, 2):
            t = _n(C[i + 1] - C[i - 1])
            o = _n(np.cross(t, A(0.2, 0.3, 1.0)))
            u = np.cross(o, t)
            for a in (-0.7, 0.1, 0.9):
                a += 0.4 * (i % 4 == 0)
                n = _n(o * math.sin(a) + u * math.cos(a)) if i < 45 else _n(o * math.cos(a) + u * math.sin(a))
                f.add(Sphere(C[i] + n * R[i] * 0.95, 0.24), k=0.1)
    f.sub(_limb([C[4] + LO.R @ A(0, 0, 1.75), C[12] + LO.R @ A(0, 0, 1.75), C[17] + LO.R @ A(0, -0.4, 1.5)], [0.3, 0.3, 0.2], 6), k=0.25)


# ------------------------------------------------------------------ the dwarf
def _dwarf(f):
    pick = config.fdm_pick
    D = DW
    lm = lambda q, r, n=6, k=0.12: f.add(_limb([D.p(x) for x in q], [x * D.s for x in r], n), k=k)  # noqa: E731

    def mail(X, Y, Z):  # rows of rings, laid like bricks
        x, y, z = _loc(D, X, Y, Z)
        a = np.arctan2(y, x) * 2.9
        j = np.floor(z / 0.42)
        return -pick(0.13, 0.0) * np.abs(np.sin(math.pi * (z / 0.42))) * np.abs(np.sin(math.pi * (a / 0.55 + 0.5 * (j % 2)))) ** 0.6
    # trunk, and the skirt of the mail shirt
    f.add(D.ell((0, 0, 0.3), (2.7, 2.2, 1.9)), k=0.0)
    f.add(Displace(D.ell((0, -0.15, 3.0), (3.1, 2.65, 3.6)), mail, 0.14), k=0.4)
    f.add(Displace(D.ell((0, 0.2, 5.1), (3.45, 2.3, 1.9)), mail, 0.14), k=0.3)

    def skirt(X, Y, Z):
        x, y, z = _loc(D, X, Y, Z)
        a = np.arctan2(y, x)
        r = np.sqrt((x / 1.12) ** 2 + (y + 0.1) ** 2)
        lo = -2.3 + 0.25 * np.abs(np.sin(6 * a))
        rad = 2.35 + 0.3 * np.clip(0.5 - z, 0, 3) + 0.16 * np.sin(7 * a)
        return smax(smax(r - rad, lo - z, 0.2), z - 1.0, 0.4) * 0.8
    f.add(Displace(Func(skirt, D.p((0, 0, -0.6)) - 4.4, D.p((0, 0, -0.6)) + 4.4), mail, 0.14), k=0.15)
    # legs: the right heel ploughs the mud, the left kicks
    for s, kn, an, toe in ((-1, (-2.0, -3.2, -2.3), (-2.3, -3.5, -6.1), (0.1, -0.7, 0.95)), (1, (2.4, -4.0, -0.7), (2.9, -7.4, -2.6), (0.25, -0.35, 1.0))):
        lm([(s * 1.4, -0.4, -1.2), kn], [1.6, 1.3], 5, 0.3)
        kn, an = A(kn), A(an)
        lm([kn, kn * 0.5 + an * 0.5, an], [1.25, 1.2, 1.05], 5, 0.25)
        lm([kn * 0.62 + an * 0.38, an], [1.4, 1.2], 5, 0.05)  # boot
        d = _n(an - kn)
        f.add(Torus(D.p(kn * 0.62 + an * 0.38), D.R @ d, 1.36 * D.s, pick(0.36, 0.42)), k=0.08)
        t = _n(A(toe))
        d = _n(d - t * (d @ t))  # square to the sole
        lm([an + d * 0.25 - t * 0.3, an + d * 0.35 + t * 1.3, an + d * 0.2 + t * 2.4], [1.1, 1.05, 0.95], 4, 0.2)
        sole = np.stack([_n(np.cross(d, t)), t, d], 1)
        f.add(D.box(an + d * 1.2 + t * 1.0, (1.05, 2.1, 0.32), 0.25, sole), k=0.06)
        f.add(D.box(an + d * 1.45 - t * 0.55, (0.98, 0.62, 0.4), 0.15, sole), k=0.05)
        lm([an - A(0.95 * s, 0, 0) + d * 0.1, an + t * 1.1 - d * 0.75, an + A(0.95 * s, 0, 0) + d * 0.1], [0.32, 0.34, 0.32], 4, 0.06)  # strap
    # pauldrons and arms
    for s in (-1, 1):
        f.add(D.ell((s * 3.25, 0.1, 5.7), (1.7, 1.75, 1.45), rot_matrix(0, s * 28, 0)), k=0.08)
        f.add(D.ell((s * 3.75, 0.1, 4.95), (1.55, 1.65, 1.0), rot_matrix(0, s * 28, 0)), k=0.05)
        f.add(D.sphere((s * 3.5, -1.0, 6.3), pick(0.32, 0.42)), k=0.05)
    N = A(0.0, -2.35, 8.75)  # nose
    for sh, el, wr in (((-3.5, -0.2, 5.0), (-5.0, -3.2, 4.4), (-1.75, -4.0, 7.35)), ((3.5, 0, 5.2), (6.3, -0.4, 5.6), (7.3, -1.5, 8.3))):
        sh, el, wr = A(sh), A(el), A(wr)
        lm([sh, sh * 0.5 + el * 0.5, el], [1.25, 1.2, 1.0], 5, 0.2)
        lm([el, el * 0.5 + wr * 0.5, wr], [1.0, 1.15, 0.8], 5, 0.15)
        v = _n(wr - el)
        for t in (0.35, 0.85):
            f.add(Torus(D.p(el + (wr - el) * t), D.R @ v, (1.12 if t < 0.5 else 0.92) * D.s, pick(0.27, 0.36)), k=0.08)
    # the hand on his nose
    h = A(-1.15, -3.75, 8.1)
    f.add(D.ell(h, (0.95, 0.75, 1.0), rot_matrix(0, 30, 20)), k=0.25)
    lm([h + A(0.1, 0.1, 0.5), h + A(0.45, 0.0, 1.35), N + A(-0.5, -0.65, 0.35)], [0.46, 0.46, 0.42], 4, 0.05)
    lm([h + A(0.35, -0.35, -0.1), h + A(1.35, -0.5, 0.1), N + A(0.5, -0.75, -0.1)], [0.5, 0.48, 0.42], 4, 0.05)
    for i, z in enumerate((-0.1, -0.75)):  # the rest curled
        lm([h + A(-0.55, -0.35, z + 0.4), h + A(0.0, -0.95, z + 0.25), h + A(0.6, -0.55, z)], [0.44, 0.46, 0.4], 4, 0.05)
    _hammer(f, D)
    _dwarf_head(f, D, N)


def _hammer(f, D):
    pick = config.fdm_pick
    c = A(7.5, -1.8, 9.2)
    d = _n(A(0.28, -0.22, 1.0))
    H = Local(D.p(c), D.R @ np.stack([_n(np.cross((0, -1.0, 0), d)), np.cross(d, _n(np.cross((0, -1.0, 0), d))), d], 1), D.s)
    r = pick(0.48, 0.58)
    f.add(H.cone((0, 0, -3.0), (0, 0, 6.6), r), k=0.05)
    f.add(H.sphere((0, 0, -3.1), 0.75), k=0.1)
    if not config.FDM:
        for i in range(5):
            f.add(Torus(H.p((0, 0, -2.4 + 0.5 * i)), H.R @ _n(A(0.25, 0, 1)), 0.5, 0.17), k=0.04)
    # fist
    f.add(H.ell((0, 0.1, 0), (1.05, 1.0, 1.15)), k=0.1)
    for i in range(4):
        z = 0.85 - 0.56 * i
        f.add(_limb([H.p((-0.85, 0.3, z)), H.p((-0.55, -0.85, z)), H.p((0.6, -0.8, z - 0.05))], [0.42, 0.42, 0.36], 4), k=0.04)
    # head: a square face with a chiselled edge, and a beak
    for x, e, rr in ((0.0, (0.95, 0.95, 1.1), 0.12), (-1.75, (1.0, 0.8, 0.85), 0.1), (-2.75, (0.5, 1.2, 1.25), 0.15)):
        f.add(H.box((x, 0, 6.0), e, rr), k=0.05)
    f.add(_limb([H.p((0.6, 0, 6.0)), H.p((2.1, 0, 5.9)), H.p((3.5, 0, 5.1))], [0.9, 0.7, pick(0.32, 0.5)], 5), k=0.08)
    f.add(H.box((0, 0, 7.2), (0.55, 0.55, 0.35), 0.1), k=0.05)
    if not config.FDM:
        for y in (-0.95, 0.95):  # rune
            f.sub(H.box((0, y, 6.0), (0.12, 0.2, 0.75), 0.02), k=0.02)
            f.sub(H.box((0.2, y, 6.25), (0.4, 0.2, 0.11), 0.02, rot_matrix(0, 40, 0)), k=0.02)


def _dwarf_head(f, D, N):
    pick = config.fdm_pick
    G = Local(D.p((0, -0.25, 8.6)), D.R @ rot_matrix(14, 0, -6), D.s)
    lm = lambda q, r, n=5, k=0.1: f.add(_limb([G.p(x) for x in q], [max(x * G.s, pick(0.0, 0.46)) for x in r], n), k=k)  # noqa: E731
    f.add(G.ell((0, 0.2, 0.4), (1.95, 2.0, 2.05)), k=0.2)
    f.add(G.ell((0, -0.7, -0.6), (1.6, 1.3, 1.2)), k=0.3)
    # screwed-up eyes under bushy brows, puffed cheeks
    for s in (-1, 1):
        f.sub(G.ell((s * 0.85, -1.8, 0.55), (0.6, 0.45, 0.36)), k=0.2)
        lm([(s * 0.3, -1.72, 0.45), (s * 0.85, -1.72, 0.62), (s * 1.4, -1.42, 0.42)], [0.2, 0.3, 0.2], 4, 0.08)
        if not config.FDM:
            lm([(s * 0.3, -1.76, 0.32), (s * 0.85, -1.82, 0.3), (s * 1.4, -1.45, 0.3)], [0.16, 0.2, 0.16], 4, 0.05)
        lm([(s * 0.2, -1.95, 0.85), (s * 0.95, -1.98, 1.3), (s * 1.75, -1.35, 1.2)], [0.36, 0.48, 0.3], 4, 0.08)
        f.add(G.ell((s * 1.1, -1.35, -0.45), (0.78, 0.68, 0.62)), k=0.2)
        f.add(G.ell((s * 1.95, 0.25, 0.25), (0.32, 0.6, 0.75), rot_matrix(0, s * 12, s * -18)), k=0.08)
    f.add(G.ell((0, -1.95, 0.3), (0.5, 0.8, 0.75)), k=0.15)
    # hair swept back into a braid, with a circlet
    for a in np.linspace(-80, 80, 11):
        t = math.radians(a)
        lm([(1.35 * math.sin(t), -1.2 * math.cos(t), 1.95), (1.75 * math.sin(t), 0.6, 2.55 - 0.75 * abs(math.sin(t))), (1.45 * math.sin(t), 2.0, 1.0), (0.7 * math.sin(t), 2.2, -0.8)],
           [0.34, 0.52, 0.52, 0.45], 5, 0.07)
    f.add(G.ell((0, 0.5, 0.9), (1.85, 1.75, 1.7)), k=0.1)
    f.add(Torus(G.p((0, 0.1, 1.45)), G.R @ _n(A(0, -0.12, 1)), 1.98 * G.s, pick(0.28, 0.4)), k=0.05)
    for i in range(6):  # braid
        f.add(G.sphere((0.35 * (-1) ** i, 2.55 + 0.12 * i, -0.9 - 0.62 * i), 0.62), k=0.08)
    # moustache and forked beard, flung over his chest
    for s in (-1, 1):
        lm([(s * 0.15, -2.2, -0.35), (s * 1.0, -2.25, -0.75), (s * 1.95, -1.75, -1.3), (s * 2.5, -1.85, -1.2)], [0.42, 0.52, 0.42, 0.26], 5, 0.07)
        for i, x in enumerate((0.25, 0.75, 1.25, 1.65)):
            tip = A(s * (1.0 + 0.12 * i), -3.15 + 0.1 * i, -3.6 + 0.12 * i)
            lm([(s * x, -1.65 + 0.45 * (x > 1.1), -0.9), (s * (x * 0.95 + 0.25), -2.5 + 0.3 * (x > 1.1), -2.0), tip], [0.52, 0.62, 0.5], 5, 0.07)
        lm([(s * 1.1, -3.05, -3.6), (s * 1.25, -3.55, -4.6), (s * 1.6, -4.2, -5.0)], [0.66, 0.62, 0.3], 5, 0.08)
        f.add(Torus(G.p((s * 1.12, -3.12, -3.75)), G.R @ _n(A(0.1 * s, -0.45, -1)), 0.62 * G.s, pick(0.27, 0.38)), k=0.05)
    f.sub(G.ell((0, -2.35, -1.15), (0.5, 0.45, 0.24)), k=0.08)  # gasp


# ------------------------------------------------------------------ the bog
def _bog(f, R, seed):
    pick = config.fdm_pick
    n1, n2 = Noise3(3.0, seed + 5), Noise3(1.1, seed + 6)
    heel = DW.p((-2.3, -3.6, -7.3))
    px, py, pr = POOL
    prints = [(-14.5, 1.0, 5.6), (15.0, 1.0, 5.6), (-11.2, -12.8, 5.2)]

    def fn(X, Y, Z):
        x, y = X[:, :, :1], Y[:, :, :1]
        z0 = np.zeros(np.broadcast_shapes(x.shape, y.shape))
        h = 0.75 + 0.35 * n1(x, y, z0) + 0.14 * n2(x, y, z0) + 0.35 * heightfield("earth", x, y, seed)
        for cx, cy, r in prints:  # mud squeezed up round the feet and the hand
            q = np.sqrt((x - cx) ** 2 + (y - cy) ** 2)
            h = h + 0.55 * np.exp(-((q - r) / 0.8) ** 2) * (0.7 + 0.5 * n2(x + 9, y, z0)) - 0.25 * np.clip(1 - q / r, 0, 1)
        # furrow ploughed by the heel, from the edge of the base
        t = (y - heel[1])
        cx = heel[0] - 0.12 * t - 0.25 * np.sin(1.1 * t)
        q = np.abs(x - cx)
        on = np.clip((heel[1] + 1.4 - y) / 1.2, 0, 1)
        h = h + on * (0.7 * np.exp(-((q - 1.85) / 0.6) ** 2) - 0.8 * np.exp(-(q / 1.1) ** 2))
        # the pool: ripples, and a scalloped bank
        a = np.arctan2(y - py, x - px)
        r = np.sqrt((x - px) ** 2 + ((y - py) * 1.15) ** 2) / (1 + 0.07 * np.sin(3 * a + 1) + 0.05 * np.sin(7 * a))
        w = 0.12 + pick(0.1, 0.08) * np.sin(3.3 * np.sqrt((x + 13.5) ** 2 + (y - 11.5) ** 2))
        m = np.clip((r - pr + 0.5) / 0.8, 0, 1)
        m = m * m * (3 - 2 * m)
        h = w * (1 - m) + (h + 0.55 * np.exp(-((r - pr - 0.6) / 0.8) ** 2)) * m
        q = np.clip((R - 0.2 - np.sqrt(x * x + y * y)) / 0.9, 0, 1)
        return (Z - h * q) * 0.7
    f.add(Func(fn, (-R, -R, -0.7), (R, R, 2.8)))


def _spawn(f, rng):
    """Strings of eggs in the pool, and tadpoles that already have teeth."""
    pick = config.fdm_pick
    pts = [A(-16.5, 15.0, 0.4), A(-13.0, 17.3, 0.5), A(-10.2, 15.8, 0.5), A(-12.4, 13.6, 0.5), A(-9.4, 11.6, 0.55), A(-6.4, 13.4, 0.5), A(-4.6, 16.4, 0.8), A(-1.6, 16.0, 1.4)]
    C = curve(pts, 400)
    f.add(_limb(list(C[::20]), [0.55, 0.55], 2), k=0.12)
    s, last = 0.0, -9.0
    for i in range(1, 400):
        s += np.linalg.norm(C[i] - C[i - 1])
        if s - last > pick(1.12, 1.45):
            last = s
            f.add(Sphere(C[i] + A(0, 0, 0.12), pick(0.66, 0.78)), k=0.1)
            if not config.FDM:
                f.sub(Sphere(C[i] + A(0, 0, 0.92), 0.26), k=0.06)
    for x, y, deg, sc in ((-16.4, 11.2, 150, 1.15), (-7.2, 8.7, 20, 0.95), (-8.6, 18.6, -75, 1.0)):
        L = Local((x, y, 0.55), rot_matrix(0, 0, deg), sc)
        f.add(L.ell((0, 0, 0.2), (1.35, 1.7, 0.95)), k=0.1)
        f.add(_limb([L.p((0, 1.0, 0.1)), L.p((0.5, 2.4, 0)), L.p((-0.3, 3.6, 0)), L.p((0.4, 4.7, 0.1))], [0.8, 0.52, 0.45, 0.33], 5), k=0.2)
        f.add(Tri(L.p((0.5, 2.0, 0.6)), L.p((-0.2, 3.4, 0.95)), L.p((0.4, 4.6, 0.2)), pick(0.3, 0.5)), k=0.15)
        for s_ in (-1, 1):
            f.add(L.sphere((s_ * 0.85, -0.75, 0.75), pick(0.42, 0.5)), k=0.05)
        f.sub(L.ell((0, -1.6, 0.15), (0.85, 0.6, 0.32)), k=0.08)
        if not config.FDM:
            for x_ in (-0.5, 0.0, 0.5):
                f.add(L.cone((x_, -1.35, 0.5), (x_, -1.5, 0.08), 0.2, 0.14), k=0.03)


def _reeds(f, rng):
    pick = config.fdm_pick
    for cx, cy, n in ((3.6, 19.8, 7), (-20.3, 7.8, 4), (20.0, 9.6, 4)):
        g = lay(f, cx, cy)
        f.add(Ellipsoid(g + A(0, 0, 0.1), (2.0, 1.7, 1.0)), k=0.5)
        for j in range(n):
            a = 2 * math.pi * j / n + rng.uniform(-0.3, 0.3)
            o = A(math.cos(a), math.sin(a), 0)
            p = g + o * rng.uniform(0.4, 1.2)
            ln = rng.uniform(5.0, 9.0) * (1.0 if n > 5 else 0.75)
            up = _n(o * 0.18 + A(0, 0, 1))
            q = p + up * ln
            if (q[0] ** 2 + q[1] ** 2) > 22.5 ** 2:
                q[:2] *= 22.5 / math.hypot(q[0], q[1])
            if j % 3 == 0:  # bulrush
                f.add(rod([p - up * 0.5, (p + q) / 2 + o * 0.2, q], [0.46, 0.42, 0.38], 5), k=0.12)
                f.add(Cone(q - up * 2.0, q - up * 0.6, 0.78), k=0.06)
            else:  # snapped and hanging
                e = q + o * 1.5 - A(0, 0, 2.6 + rng.uniform(0, 1))
                e[:2] *= min(1.0, 22.8 / math.hypot(e[0], e[1]))
                f.add(rod([p - up * 0.5, (p + q) / 2, q], [0.55, 0.5, 0.42], 5), k=0.12)
                f.add(rod([q, q * 0.5 + e * 0.5 + A(0, 0, 0.3), e], [0.44, 0.46, 0.33], 4), k=0.05)


def _shield(f):
    """His round shield, dropped and half trodden in: boss, rivets and a painted anvil in relief."""
    pick = config.fdm_pick
    L = Local((-1.6, -17.6, 3.1), rot_matrix(38, 10, 8))
    n = L.R[:, 2]
    Rr = 4.1

    def board(X, Y, Z):
        x, y, z = _loc(L, X, Y, Z)
        r = np.sqrt(x * x + y * y)
        g = np.abs(((x + 0.8) % 1.6) - 0.8)
        return np.maximum(np.abs(z + 0.03 * r * r) - pick(0.55, 0.7) + 0.18 * np.clip(1 - g / 0.2, 0, 1) * (z > 0), r - Rr) * 0.85
    f.add(Func(board, L.c - 4.6, L.c + 4.6), k=0.08)
    f.add(Torus(L.p((0, 0, -0.45)), n, Rr, pick(0.55, 0.66)), k=0.06)
    f.add(L.ell((0, 0, 0.3), (1.35, 1.35, 1.1)), k=0.08)
    f.add(Torus(L.p((0, 0, 0.45)), n, 1.45, 0.32), k=0.06)
    for i in range(8):
        a = 2 * math.pi * i / 8 + 0.2
        f.add(L.sphere((Rr * math.cos(a), Rr * math.sin(a), 0.1), pick(0.33, 0.42)), k=0.05)
    for i in range(4):  # straps from the boss to the rim
        a = 2 * math.pi * i / 4 + 0.6
        f.add(L.box((2.7 * math.cos(a), 2.7 * math.sin(a), 0.33), (1.2, 0.42, 0.28), 0.08, rot_matrix(0, 0, math.degrees(a))), k=0.05)


def _crow(f):
    """Dropped out of the air by the smell: on its back, feet up, tongue out."""
    pick = config.fdm_pick
    g = lay(f, 18.2, -10.4)
    L = Local(g + A(0, 0, 0.75), rot_matrix(0, 8, 128), 1.05)
    f.add(L.ell((0, 0, 0.35), (1.35, 2.2, 1.2)), k=0.15)
    f.add(L.sphere((0.2, -2.5, 0.2), 0.98), k=0.25)
    f.add(_limb([L.p((0.3, -3.2, 0.3)), L.p((0.6, -4.2, 0.35)), L.p((0.8, -4.9, 0.0))], [0.6, 0.45, pick(0.28, 0.46)], 4), k=0.08)
    f.add(Torus(L.p((0.75, -2.75, 0.85)), L.R @ _n(A(0.5, -0.2, 1)), 0.32, 0.17), k=0.05)
    for s in (-1, 1):  # wings thrown open on the mud
        for i in range(5):
            a = math.radians(12 + 26 * i)
            b = L.p((s * 1.0, -0.8 + 0.3 * i, -0.3))
            e = L.p((s * (1.2 + 3.5 * math.cos(a) * (1 - 0.06 * i)), -1.0 + 3.8 * math.sin(a), 0.1 - 0.1 * i))
            f.add(_limb([b, (b + e) / 2 + A(0, 0, 0.15), e], [0.55, 0.62, pick(0.4, 0.55)], 4), k=0.07)
        k, t = L.p((s * 0.6, 1.0, 1.9)), L.p((s * 0.75, 0.8, 3.1))
        f.add(rod([L.p((s * 0.6, 0.8, 0.8)), k, t], [0.6, 0.4, 0.34], 4), k=0.1)
        for x, y in ((-0.5, -0.5), (0.5, -0.5), (0.0, 0.7)):
            f.add(rod([t, t + L.R @ A(x * 0.8, y * 0.8, 0.45), t + L.R @ A(x * 1.0, y * 1.0, 0.2)], [0.33, 0.33, 0.31], 3), k=0.05)
    for x in (-0.5, 0.0, 0.5):  # tail
        f.add(_limb([L.p((x * 0.6, 1.8, 0.1)), L.p((x * 1.9, 4.2, -0.35))], [0.55, 0.55], 3), k=0.06)


def build(seed=1366):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    f = new_field(META["diam"], 45.0, 0.125)
    R = base_dims(META["diam"])[2]
    _torso(f)
    _head_mass(f)
    _limbs(f)
    _hide(f, seed)
    _mouth(f, rng)
    _face(f)
    _warts(f, rng)  # before the spines, or they would land on the tips
    _back(f, rng)
    HEAD_TOP = float(f.surface_point(UP.p((5.2, -3.0, 4.6)), (0, 0, 1), 8.0)[2])
    _bog(f, R, seed)
    _spawn(f, rng)
    _reeds(f, rng)
    _shield(f)
    _crow(f)
    _dwarf(f)
    _tongue(f)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the eyes and brows above the base top (raised claw excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hezrou.py",
#  "items": [
#   {"id": "detail:hezrou", "name": "Hezrou", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 35.0, "preview": "dnd-minis/previews/detail/hezrou.jpg", "hp": 136, "armor_class": 16, "challenge": 8.0, "stat_block": "Hezrou (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["captured dwarf", "gaping jaws", "long tongue", "spawning pool", "spines", "toad head", "warts", "webbed claws"],
#     "immunity": ["poison"],
#     "pose": ["squatting, tongue wound round a struggling dwarf, claw raised"],
#     "race": ["hezrou"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
