"""Kuchisake-onna, Medium, 25 mm base: the slit-mouthed woman of Japanese urban legend, the ghost of a woman whose mouth was
cut from ear to ear. She stops people walking home alone, asks from behind a mask "Am I pretty?", and then takes it off.

Second detail pass, sculpted from scratch:
- Pose: the second question, "Even like this?" She steps off the kerb at the viewer, head on one side, pulling the mask
  away from her face by its loop with one hand, a huge pair of tailor's shears opening over her shoulder in the other.
- Face: wide staring eyes under a straight fringe, and a gash of a grin that runs up the cheeks to the ears, with two rows
  of teeth and peeled lips.
- Hair and dress: long hair and the skirts of a belted trench coat torn sideways by the same gust; storm flap, epaulettes,
  turned-up collar, buttons, a buckled belt with a loose end, bare legs and court shoes.
- Base: a street corner at dusk: kerb and paving slabs, a gutter grating, the iron lamp, and what the last child dropped:
  a school satchel, a shoe, and the hard candies that are said to buy the time to run.
In FDM the fingers, locks and blades are thicker, the grin has fewer teeth, and the stitching is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise2, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _hand, _limb
from detailed.tengu import _fist, _folded
from detailed.yokai_kit import A, cloth, finish, lay, merge, new_field, on, robe, rod

META = {"name": "Kuchisake-onna", "diam": 25.0, "size": "M", "height": 21.9, "color": (150, 130, 120)}
TAGS = {"category": "monster", "race": "kuchisake_onna", "creature_type": "undead", "role": "vengeful ghost",
        "weapons": ["shears"], "gear": ["surgical mask"], "armor": "none",
        "features": ["slit mouth", "long coat", "long black hair"],
        "pose": "stepping off the kerb, pulling her mask away, shears raised"}
HEAD_TOP = None

KERB = 1.0  # height of the pavement above the road
HEAD = Local((0.1, -1.5, 18.9), rot_matrix(6, 13, 4), 1.22)
SH_R, EL_R, HD_R = A(-2.6, -0.2, 14.9), A(-5.9, 0.6, 14.0), A(-6.5, -1.9, 17.9)
SH_L, EL_L, WR_L = A(2.6, -0.3, 15.0), A(5.7, -1.7, 13.2), A(4.2, -4.4, 15.4)
SHEAR_D = _n(A(-0.12, -0.25, 1.0))
BELT = 11.2


def _legs(f):
    pick = config.fdm_pick
    for hip, kn, an, yaw, z in ((A(-0.9, 0.2, 9.5), A(-1.5, -3.0, 6.0), A(-1.5, -4.0, 1.75), -4, 0.15), (A(1.0, 0.5, 9.5), A(1.5, 0.9, 5.6), A(1.6, 2.6, 2.75), 14, KERB + 0.1)):
        f.add(_limb([hip, (hip + kn) / 2, kn], [1.35, 1.2, 0.86], 6), k=0.2)
        f.add(_limb([kn, kn * 0.62 + an * 0.38 + A(0, 0.28, 0), an], [0.84, 0.9, 0.52], 6), k=0.2)
        f.add(Sphere(kn + A(0, -0.3, 0), 0.68), k=0.2)
        # court shoe: sole, toe box, heel
        F = Local((an[0], an[1], z), rot_matrix(0, 0, yaw))
        h = an[2] - z
        f.add(_limb([an + A(0, 0.1, -0.1), F.p((0, -0.9, h * 0.62)), F.p((0, -1.9, 0.5))], [0.6, 0.62, 0.55], 5), k=0.12)
        f.add(F.ell((0, -2.15, 0.42), (0.68, 1.15, 0.5)), k=0.15)
        f.add(_limb([F.p((0, 0.35, h - 0.25)), F.p((0, 0.6, 0.0))], [0.62, pick(0.42, 0.56)], 3), k=0.12)
        if not config.FDM:  # edge of the shoe over the instep
            f.add(_limb([F.p((-0.55, -0.2, h * 0.75)), F.p((-0.5, -1.3, h * 0.42 + 0.2)), F.p((0, -1.75, h * 0.3 + 0.45)), F.p((0.5, -1.3, h * 0.42 + 0.2)), F.p((0.55, -0.2, h * 0.75))], [0.22] * 2, 5), k=0.05)


def _coat(f):
    pick = config.fdm_pick
    half = pick(0.42, 0.6)
    b = BELT
    f.add(robe([(b - 2.6, 0.1, 0.4, 2.45, 2.0), (b, 0.0, 0.1, 1.72, 1.4), (b + 1.9, 0.0, 0.0, 2.15, 1.62), (b + 3.4, 0.0, 0.0, 2.35, 1.5), (b + 4.3, 0.0, 0.0, 1.75, 1.2), (b + 5.0, 0.0, -0.15, 0.9, 0.9)], 9, ((8, 0.2), (b, 0.12), (b + 1.5, 0.05), (16, 0.0))), k=0.0)
    f.add(_limb([SH_R + A(0.3, 0, 0.1), A(0, 0.15, b + 4.3), SH_L + A(-0.3, 0, 0.1)], [0.95, 1.05, 0.95], 5), k=0.35)
    for s in (-1, 1):
        f.add(Ellipsoid(A(s * 0.95, -1.2, b + 2.35), (0.95, 0.75, 0.95)), k=0.35)
    # skirts blown to her left: back panel, a front panel on each side of the stepping leg
    f.add(cloth([A(-1.9, 0.0, b - 0.2), A(-1.2, 1.3, b), A(0.4, 1.7, b), A(1.6, 1.0, b)], [A(-2.2, 3.4, 4.0), A(0.2, 4.6, 3.3), A(3.4, 5.2, 4.2), A(6.6, 4.0, 5.6)], 0.55, 2.5, half, 0.35, 0.4, 0.6, (0.1, 1, 0.1), 14), k=0.25)
    f.add(cloth([A(0.2, -1.55, b - 0.2), A(1.2, -1.2, b), A(1.9, 0.1, b)], [A(4.0, -4.6, 5.6), A(6.5, -2.6, 5.4), A(7.4, 0.8, 6.0)], 0.5, 1.5, half, 0.35, 1.0, 0.7, (0.2, -0.6, 0.4), 12), k=0.25)
    f.add(cloth([A(-1.9, 0.3, b), A(-1.5, -1.0, b), A(-0.3, -1.55, b - 0.2)], [A(-4.0, 1.8, 4.4), A(-4.1, -1.6, 4.8), A(-2.9, -3.8, 6.0)], 0.35, 1.5, half, 0.35, 2.0, 0.5, (-0.8, -0.4, 0), 12), k=0.25)
    # belt, buckle and flying end
    f.add(_limb([A(1.85 * math.cos(t), 0.1 + 1.55 * math.sin(t), b + 0.06 * math.sin(3 * t)) for t in np.linspace(0, 2 * math.pi, 17)], [0.42, 0.42], 3), k=0.05)
    f.add(_limb([A(1.85 * math.cos(t), 0.1 + 1.55 * math.sin(t), b + 0.45) for t in np.linspace(0, 2 * math.pi, 17)], [0.36, 0.36], 3), k=0.1)
    c = A(0.35, -1.62, b + 0.2)
    f.add(Box(c, (0.7, 0.36, 0.62), 0.15), k=0.03)
    f.sub(Box(c - A(0, 0.45, 0), (0.38, 0.16, 0.3), 0.05), k=0.03)
    f.add(cloth([c + A(0.6, 0, 0.45), c + A(0.6, 0, -0.45)], [c + A(3.3, -1.3, -3.4), c + A(2.4, -1.5, -3.9)], 0.0, 1, pick(0.36, 0.58), 0.0, 0.0, 0.6, (0, 0.6, 1), 6), k=0.08)
    # double-breasted front: overlap edge, buttons, storm flap, lapels, epaulettes
    P = [on(f, A(0, 0, z), (x, -1, 0), 0.0) for x, z in ((0.75, b + 0.8), (0.72, b + 1.8), (0.5, b + 2.8))]
    f.add(_limb(P, [0.24, 0.24], 5), k=0.05)
    for z in (b + 1.1, b + 2.1):
        for x in (-0.55, 0.3):
            f.add(Sphere(on(f, A(x, 0, z), (0, -1, 0)), pick(0.3, 0.56)), k=0.03)
    for s in (-1, 1):
        f.add(cloth([A(s * 0.35, -1.25, b + 4.6), A(s * 1.5, -1.3, b + 4.2)], [A(s * 0.1, -2.0, b + 2.6), A(s * 0.95, -2.15, b + 3.1)], 0, 1, pick(0.32, 0.56), 0, 0, 0.15, (0, -1, 0), 5), k=0.05)
        q = A(s * 2.0, -0.1, b + 4.35)
        f.add(_limb([q - A(s * 0.75, 0, -0.25), q + A(s * 0.75, 0, -0.25)], [0.42, 0.46], 3), k=0.05)
        f.add(Sphere(q + A(-s * 0.6, 0, 0.62), 0.26), k=0.04)
    # turned-up collar
    n = 9
    top, bot = [], []
    for i in range(n):
        t = math.radians(-58 + 296 * i / (n - 1))
        e = 0.25 * abs(i - 4) / 4
        top.append(A(1.3 * math.cos(t), -0.15 + 1.2 * math.sin(t), b + 4.4))
        bot.append(A((1.85 + e) * math.cos(t), -0.25 + (1.7 + e) * math.sin(t), b + 5.95 + 0.25 * (1 - e)))
    f.add(cloth(top, bot, 0.0, 1, pick(0.36, 0.56), 0.0, 0, 0, (0, 1, 0), 9), k=0.12)
    # sleeves
    for sh, el, hd, sd in ((SH_R, EL_R, HD_R, 1), (SH_L, EL_L, WR_L, 2)):
        d = _n(hd - el)
        wr = hd - d * 1.15
        f.add(_folded([sh, (sh + el) / 2, el, (el + wr) / 2, wr], [1.15, 1.08, 1.1, 0.98, 1.1], [0.02, 0.1, 0.2, 0.12, 0.06], 5, 0.6, sd, 7, 0.3), k=0.2)
        for t in (0.0, 0.18):
            f.add(Torus(el + (sh - el) * t + A(0, 0, 0.0), _n(_n(el - sh) + d * (0.8 - 3 * t)), 0.92, 0.26), k=0.15)  # creases of the elbow
        f.add(Torus(wr - d * 0.45, d, 0.98, 0.3), k=0.06)  # cuff strap
        f.add(_limb([wr - d * 0.2, hd], [0.55, 0.5], 3), k=0.05)


def _blade(pv, d, n, e, L):
    """One blade of the shears from the rivet pv along d, in the plane with normal n; e: side of the cutting edge."""
    d, n = _n(d), _n(n)
    v = np.cross(n, d) * e
    c = pv + n * e * config.fdm_pick(0.3, 0.56)
    h = config.fdm_pick(0.4, 0.68)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        a, b, w = (k[0] * q[0] + k[1] * q[1] + k[2] * q[2] for k in (d, v, n))
        t = np.clip(a / L, 0, 1)
        back = -(0.72 + 0.25 * t) * (1 - t ** 3) - 0.12
        edge = 0.42 - config.fdm_pick(0.14, -0.12) * t
        g = smax(smax(b - edge, back - b, 0.08), np.maximum(a - L, -a - 0.7), 0.15)
        half = h - 0.1 * np.clip((b - (edge + back) / 2) / 0.6, 0, 1) + 0.07 * np.exp(-((b - back - 0.25) / 0.14) ** 2) * (t < 0.75)
        return smax(g * 0.9, np.abs(w) - half, 0.08) * 0.9
    m = L + 1.2
    return Func(fn, np.minimum(c - 1.8, c + d * m - 1.8), np.maximum(c + 1.8, c + d * m + 1.8))


def _shears(f):
    """Tailor's shears held at the bows, blades gaping."""
    pick = config.fdm_pick
    d = SHEAR_D
    n = _n(A(-0.25, -1.0, -0.2) - d * float(np.dot(A(-0.25, -1.0, -0.2), d)))
    s = np.cross(n, d)
    pv = HD_R + d * 2.5
    for e in (-1, 1):
        a = math.radians(17)
        f.add(_blade(pv, d * math.cos(a) + s * e * math.sin(a), n, -e, 7.0), k=0.0)
        c = HD_R + s * -e * 1.15 - d * 0.15
        f.add(rod([pv + s * e * 0.15, pv - d * 1.0 - s * e * 0.7, c + d * 1.1], [0.55, 0.46, 0.42], 5), k=0.1)
        f.add(rod([c + (s * -e * 0.72 * math.cos(t) + d * 1.15 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 11)], [pick(0.4, 0.56)] * 2, 3), k=0.08)
    f.add(Cone(pv - n * 0.85, pv + n * 0.95, 0.5, 0.5), k=0.05)
    if not config.FDM:
        f.sub(Box(pv + n * 1.42, (0.09, 0.4, 0.4), 0.02, np.stack([s, n, d], 1)), k=0.02)
    _fist(f, HD_R - d * 0.1, d, A(-0.6, 0.75, 0.0), 0.5, 1)


def _head(f):
    L, pick = HEAD, config.fdm_pick
    f.add(_limb([A(0, 0, BELT + 4.4), L.p((0, 0.4, -0.9))], [0.92, 0.85], 4), k=0.2)
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    ad(L.ell((0, 0.35, 0.55), (1.5, 1.75, 1.6)), 0.1)
    ad(L.ell((0, -0.35, -0.65), (1.36, 1.32, 1.4)), 0.4)
    ad(L.ell((0, -1.05, -1.72), (0.5, 0.45, 0.4)), 0.4)  # chin
    for s in (-1, 1):
        cut(L.ell((s * 0.6, -1.68, 0.12), (0.46, 0.38, 0.34)), 0.12)
        ad(L.sphere((s * 0.6, -1.12, 0.1), 0.42), 0.0)
        ad(_limb([L.p((s * 0.2, -1.5, 0.12)), L.p((s * 0.6, -1.55, 0.46)), L.p((s * 1.05, -1.25, 0.2))], [0.12, 0.15, 0.12], 5), 0.04)  # upper lid
        ad(_limb([L.p((s * 0.22, -1.48, 0.0)), L.p((s * 0.6, -1.48, -0.27)), L.p((s * 1.02, -1.22, 0.02))], [0.1, 0.13, 0.1], 5), 0.05)
        cut(L.sphere((s * 0.57, -1.62, 0.1), pick(0.14, 0.17)), 0.02)
    ad(_limb([L.p((0, -1.5, 0.3)), L.p((0, -1.82, -0.32))], [0.15, 0.24], 4), 0.12)
    ad(L.ell((0, -1.66, -0.4), (0.33, 0.22, 0.15)), 0.08)
    # the gash: an arc from ear to ear, its ends cut up into the cheeks
    arc = lambda t, r, dz=0.0: L.p((1.42 * math.sin(t), 0.12 - r * math.cos(t), -1.08 + 0.95 * abs(math.sin(t)) ** 2.4 + dz))  # noqa: E731
    T = np.linspace(-1.18, 1.18, 13)
    w = lambda t: pick(0.2, 0.26) * math.cos(t * 1.15) ** 0.7 + 0.07  # noqa: E731
    cut(_limb([arc(t, 1.66) for t in T], [w(t) * L.s for t in T], 3), 0.05)
    ad(_limb([arc(t, 1.12) for t in T], [(w(t) + 0.12) * L.s for t in T], 3), 0.0)  # gums
    for i in range(pick(11, 0)):
        t = -0.9 + 1.8 * i / 10
        for q in (-1, 1):
            o = w(t) * 0.52
            ad(_limb([arc(t, 1.38, q * (o + 0.1)), arc(t, 1.42, q * 0.07)], [0.18, 0.14], 3), 0.02)
    if config.FDM:
        for t in (-0.75, -0.38, 0.0, 0.38, 0.75):
            ad(_limb([arc(t, 1.3, 0.35), arc(t, 1.35, -0.35)], [0.26, 0.26], 3), 0.04)
    for q in (-1, 1):  # peeled lips
        ad(_limb([arc(t, 1.52 + 0.06 * math.cos(3 * t), q * (w(t) + 0.12)) for t in T], [0.12 if abs(i - 6) > 5 else 0.18 for i in range(13)], 3), 0.06)
    f.apply_ops(ops)


def _hair(f):
    """Straight fringe, long hair torn sideways by the wind."""
    L, pick = HEAD, config.fdm_pick

    def cap(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = ((L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3))
        px, py, pz = x / 1.86, (y - 0.42) / 2.08, (z - 0.55) / 1.92
        d = (np.sqrt(px * px + py * py + pz * pz) - 1) * 1.9
        a = np.arctan2(y - 0.3, x)
        d = d - pick(0.07, 0.06) * np.sin(pick(22, 16) * a + 1.2 * z) * np.clip((np.hypot(x, y - 0.3) - 0.45) / 0.7, 0, 1)
        fr = 0.66 + 0.1 * np.sin(9 * x + 1)  # fringe
        face = np.maximum(z - fr, np.maximum(y + 0.15, np.abs(x) - 1.42 + 0.0 * z))
        return smax(d * 0.75, -face * 0.7, 0.12) * L.s
    f.add(Func(cap, L.c - 3.0, L.c + 3.0), k=0.0)
    r = pick(0.36, 0.56)
    # locks: (start on the head, reach to her left, back, fall)
    rows = ((-1.5, 0.4, 0.2, 2.6, 2.2, 6.4), (-1.3, 1.4, 0.3, 4.0, 3.0, 6.8), (-0.6, 2.1, 0.3, 5.2, 3.0, 6.0), (0.2, 2.2, 0.4, 6.6, 2.8, 5.0),
            (0.9, 1.9, 0.6, 7.6, 2.2, 3.8), (1.4, 1.3, 0.8, 8.2, 1.4, 2.4), (1.6, 0.6, 0.6, 7.8, 0.8, 1.0), (0.4, 2.0, 1.3, 8.2, 2.4, 1.6), (-0.9, 1.9, 0.9, 6.0, 3.4, 4.0))
    for i, (x, y, z, dx, dy, dz) in enumerate(rows):
        p = L.p((x, y, z))
        P = [L.p((x * 0.7, y * 0.75, z + 0.7)), p, p + A(dx * 0.28, dy * 0.6, -dz * 0.42), p + A(dx * 0.64, dy * 0.95, -dz * 0.66 + 0.5 * math.sin(i)), p + A(dx, dy, -dz * 0.86 + 0.9 * math.cos(1.7 * i))]
        f.add(rod(P, [0.6, 0.95, 0.9, 0.62, pick(0.29, 0.56)], 8), k=0.12)
        o = A(0.15, 0.3, 0.62)
        for q in pick((-1, 1), ()):
            f.add(rod([P[1] + o * q * 0.7, P[2] + o * q * 0.95, P[3] + o * q * 0.85, P[4] + o * q * 1.0 + A(0.4 * q, 0, 0)], [0.55, 0.5, 0.42, 0.29], 8), k=0.12)
    for s, k in ((-1, 0.0), (1, 1.0)):  # locks in front of the ears
        f.add(rod([L.p((s * 1.45, -0.55, 1.0)), L.p((s * 1.68, -0.5, -0.4)), L.p((s * 1.6 + 0.3, -0.5, -1.9)), L.p((s * 1.6 + 1.2 + k, -0.6 + k, -3.0))], [0.45, 0.4, r, pick(0.29, 0.56)], 6), k=0.08)


def _mask(f):
    """Gauze mask swinging from the pinched loop."""
    pick = config.fdm_pick
    d = _n(A(-0.45, -0.3, 0.8))
    f.apply_ops(_hand(WR_L, d, (-0.75, -0.5, -0.5), (95, 70, 50, 35), 0.2, 1.12, 1))
    p = WR_L + d * 1.6 + A(-0.55, -0.75, 0.1)
    c = p + A(1.0, -1.5, -2.6)
    M = rot_matrix(-6, 14, 24)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        bow = -0.35 * np.cos(x * 0.9) + 0.06 * z * z
        pleat = pick(0.11, 0.0) * np.sin(z * 6.5)
        g = np.maximum(np.abs(x) - 1.65, np.abs(z) - 1.15)
        rim = 0.1 * np.exp(-((g + 0.18) / 0.14) ** 2)
        return smax(g, np.abs(y - bow - pleat) - pick(0.34, 0.56) - rim, 0.12) * 0.8
    f.add(Func(fn, c - 2.5, c + 2.5), k=0.0)
    e = lambda x, z: c + M @ A(x, 0, z)  # noqa: E731
    r = pick(0.31, 0.56)
    f.add(rod([e(-1.5, 0.9), p + A(-0.55, -0.3, -0.6), p, p + A(0.5, 0.1, -0.5), e(-0.5, 1.0)], [r, r], 5), k=0.08)
    f.add(rod([e(1.5, 0.95), e(2.7, 0.7), e(2.9, -0.8), e(1.5, -0.95)], [r, r], 6), k=0.08)


# ------------------------------------------------------------------ the street
def _street(R, seed):
    n1, n2 = Noise2(1.3, seed), Noise2(0.45, seed + 1)

    def fn(X, Y, Z):
        x, y = X[:, :, :1], Y[:, :, :1]
        yy = y + 0.08 * x  # kerb line runs a little askew
        fine = 0.05 * n1(x, y) + pick * n2(x, y)
        road = 0.12 + fine + 0.1 * np.clip(n1(x * 2.1, y * 2.1), 0, 1)
        gx = np.abs(((x + 1.2) / 5.2) % 1 - 0.5) * 5.2
        gy = np.abs(((yy + 0.2) / 4.6) % 1 - 0.5) * 4.6
        joint = np.clip(1 - np.minimum(2.6 - gx, 2.3 - gy) / 0.16, 0, 1)
        pave = KERB + 0.6 * fine - 0.3 * joint
        kj = np.abs(((x + 3.4) / 6.0) % 1 - 0.5) * 6.0
        kerb = KERB + 0.12 + 0.5 * fine - 0.3 * np.clip(1 - (3.0 - kj) / 0.16, 0, 1)
        h = np.where(yy > 0.55, pave, kerb)
        t = np.clip((yy + 0.75) / 0.3, 0, 1)
        h = np.where(yy > 0.3, np.where(yy < 0.5, KERB - 0.22, h), road + (h - road) * t)
        q = np.clip((R - 0.2 - np.sqrt(X * X + Y * Y)) / 0.5, 0, 1)
        return (Z - h * q) * 0.6
    pick = config.fdm_pick(0.05, 0.0)
    return Func(fn, (-R, -R, -0.7), (R, R, 1.9))


def _lamp(g):
    """Cast-iron street lamp, its neck bent over her."""
    pick = config.fdm_pick
    x, y = -6.4, 7.0
    b = A(x, y, KERB)
    g.add(Cone(b - A(0, 0, 0.3), b + A(0, 0, 0.7), 1.5, 1.35), k=0.05)
    g.add(Cone(b + A(0, 0, 0.6), b + A(0, 0, 3.4), 1.05, 0.72), k=0.12)
    for j in range(pick(8, 0)):
        t = j * math.pi / 4
        o = A(math.cos(t), math.sin(t), 0)
        g.add(rod([b + o * 1.0 + A(0, 0, 1.0), b + o * 0.75 + A(0, 0, 3.1)], [0.24, 0.2], 3), k=0.06)
    for z, r in ((0.95, 1.05), (3.5, 0.72), (4.0, 0.6), (12.6, 0.52)):
        g.add(Torus(b + A(0, 0, z), (0, 0, 1), r, 0.3), k=0.06)
    P = [b + A(0, 0, 3.0), b + A(0, 0, 13.0), b + A(0.1, -0.1, 18.0), b + A(0.6, -0.6, 21.0), b + A(1.9, -1.6, 22.2), b + A(3.3, -2.6, 21.4), b + A(3.7, -2.9, 20.4)]
    g.add(rod(P, [0.58, 0.55, 0.5, 0.48, 0.46, 0.46, 0.46], 7), k=0.08)
    g.add(rod([b + A(0, 0, 17.0), b + A(1.2, -0.9, 17.8), b + A(1.9, -1.45, 19.4), b + A(1.3, -1.0, 20.5), b + A(0.75, -0.6, 19.8)], [0.38, 0.38], 6), k=0.08)  # scroll
    c = P[-1]
    g.add(Cone(c + A(0, 0, 0.4), c - A(0, 0, 0.6), 0.6, 0.75), k=0.08)
    g.add(Cone(c - A(0, 0, 0.6), c - A(0, 0, 1.5), 0.8, 1.75), k=0.05)
    g.add(Torus(c - A(0, 0, 1.6), (0, 0, 1), 1.75, pick(0.34, 0.6)), k=0.08)
    g.add(Sphere(c - A(0, 0, 1.75), pick(1.2, 1.45)), k=0.05)
    # enamel street sign on the post
    s = b + A(0.35, -0.85, 7.6)
    M = rot_matrix(0, 4, 20)
    g.add(Box(s, (1.0, pick(0.42, 0.58), 2.1), 0.12, M), k=0.05)
    if not config.FDM:
        for z, hw in ((1.2, 0.5), (0.45, 0.35), (-0.3, 0.55), (-1.05, 0.4)):
            q = s + M @ A(0, -0.45, z)
            g.sub(Box(q, (hw, 0.12, 0.09), 0.02, M), k=0.03)
            g.sub(Box(q - M @ A(0.1, 0, 0.2), (0.09, 0.12, 0.28), 0.02, M), k=0.03)


def _dropped(g):
    """School satchel, shoe and candies, and the gutter grating."""
    pick = config.fdm_pick
    S = Local(A(6.7, -5.5, 1.35), rot_matrix(-14, 8, -32), 1.0)
    g.add(S.box((0, 0, 0), (1.95, 1.25, 1.5), 0.4), k=0.08)
    flap = [S.p((0, 1.2, 1.2)), S.p((0, 0.2, 1.75)), S.p((0, -1.1, 2.15)), S.p((0, -2.4, 1.75))]
    ux = S.R @ A(1.95, 0, 0)

    def fl(u, v):
        t = u * 3
        i = np.clip(t.astype(int), 0, 2)
        F = A(flap)
        p = F[i] + (F[i + 1] - F[i]) * (t - i)[..., None] + ux * (2 * v - 1)[..., None]
        return p[..., 0], p[..., 1], p[..., 2]
    from detailed.tengu import Sheet
    g.add(Sheet(fl, pick(0.36, 0.56), 7.0), k=0.1)
    for s in (-1, 1):  # straps
        g.add(rod([S.p((s * 0.9, 1.2, 1.2)), S.p((s * 1.3, 2.3, 0.9)), S.p((s * 1.4, 2.9, -0.4)), S.p((s * 1.1, 1.6, -1.1))], [0.42, 0.42], 6), k=0.08)
    g.add(S.box((0, -1.25, 0.2), (0.42, 0.3, 0.55), 0.1), k=0.05)  # clasp
    if not config.FDM:
        for s in (-1, 1):
            g.add(rod([S.p((s * 1.6, -1.25, -1.1)), S.p((s * 1.6, -1.25, 1.0))], [0.16, 0.16], 2), k=0.06)
    # candies: some still in their twisted wrappers
    for i, (x, y, a) in enumerate(((3.6, -8.4, 20), (1.6, -9.6, 100), (5.2, -9.0, 60), (0.9, -7.9, 150), (-3.6, -9.4, 40), (3.1, -10.6, 170))):
        p = lay(g, x, y, 0.32)
        g.add(Sphere(p, 0.58), k=0.05)
        if i % 2 == 0 or config.FDM:
            o = A(math.cos(math.radians(a)), math.sin(math.radians(a)), 0)
            v = np.cross((0, 0, 1.0), o)
            for q in (-1, 1):
                for h in pick((-0.35, 0.35), (0,)):
                    g.add(rod([p + o * q * 0.45, p + o * q * 1.2 + v * h - A(0, 0, 0.12)], [0.3, pick(0.3, 0.56)], 3), k=0.05)
    # the child's shoe on its side
    F = Local(lay(g, -5.9, -6.9, 0.55), rot_matrix(8, 24, 205), 1.0)
    g.add(rod([F.p((0, 1.0, 0.05)), F.p((0, -0.1, 0)), F.p((0, -1.1, -0.1))], [0.72, 0.62, 0.72], 5), k=0.05)
    g.add(F.ell((0, 1.0, 0.45), (0.72, 0.75, 0.5)), k=0.1)
    g.sub(F.ell((0, 0.75, 0.85), (0.38, 0.75, 0.55)), k=0.06)
    g.add(rod([F.p((-0.7, 0.0, 0.2)), F.p((0, -0.1, 0.72)), F.p((0.7, 0.0, 0.2))], [pick(0.28, 0.56)] * 2, 5), k=0.05)
    # grating
    c = A(-8.4, -3.0, 0.15)
    g.add(Box(c, (2.0, 1.35, 0.32), 0.1, rot_matrix(0, 0, -5)), k=0.05)
    for i in range(pick(4, 2)):
        g.sub(Box(c + A(pick(-1.35, -1.2) + pick(0.9, 2.1) * i, 0, 0.45), (0.15, 0.95, 0.5), 0.05, rot_matrix(0, 0, -5)), k=0.03)


def build(seed=4343):
    global HEAD_TOP
    R_top = base_dims(META["diam"])[2]
    f = new_field(META["diam"], 31.0)
    g = new_field(META["diam"], 26.0)
    g.add(_street(R_top, seed))
    _lamp(g)
    _dropped(g)
    _coat(f)
    _legs(f)
    _head(f)
    _hair(f)
    _shears(f)
    _mask(f)
    merge(f, g)
    m = finish(f, META["diam"])
    HEAD_TOP = float(HEAD.p((0, 0.4, 2.45))[2])
    return m


def measure_height(m):
    """Crown of the head above the base top (shears and lamp excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kuchisake_onna.py",
#  "items": [
#   {"id": "detail:kuchisake_onna", "name": "Kuchisake-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.9, "preview": "dnd-minis/previews/detail/kuchisake_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["long black hair", "long coat", "slit mouth"],
#     "gear": ["surgical mask"],
#     "origin": ["japanese"],
#     "pose": ["stepping off the kerb, pulling her mask away, shears raised"],
#     "race": ["kuchisake_onna"],
#     "role": ["vengeful ghost"],
#     "weapons": ["shears"]}}
#  ]}
# ///
