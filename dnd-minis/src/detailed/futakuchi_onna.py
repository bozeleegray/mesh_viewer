"""Futakuchi-onna, Medium, 25 mm base: the two-mouthed woman of Japanese folklore. A miser is delighted with a wife who
never eats, until he sees why his rice store is empty: a second mouth gapes in the back of her head, and her own hair
feeds it.

Detail pass 2 (modelled from scratch; she was a stiff doll and the mouth was lost behind her):
- Pose: she stands in a trailing kimono, weight on one hip, and takes a single grain of rice from a small bowl with her
  chopsticks, eyes lowered. Her head is turned to her right, which brings the second mouth out to the side.
- Second mouth: wider than her face, with fat lips, gums, two rows of teeth and a long tongue out for the next bite.
- Hair: combed flat from a parting in front; behind, it opens round the mouth into five ropes of strands. One feeds the
  mouth a rice ball, one swings a fish by the tail, one is deep in the rice tub, one steals from the tray and one has
  the sake flask.
- Dress: crossed collars, a wide patterned obi with a cord and a bow, hanging sleeves, plum blossom, a padded hem that
  opens over a pleated under-robe and trails behind her.
- Base: a plank kitchen floor with a lacquered tray-table, a hooped rice tub heaped full, its lid, a fish skeleton and
  spilled rice.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. Built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Displace, Ellipsoid, Field, Func, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.bean_nighe import Sleeve
from detailed.canine import _n, _smoothstep
from detailed.domovoi import FLOOR, _floor
from detailed.la_llorona import band, hand, tube
from detailed.loft import Loft, cord, curve, no_specks

META = {"name": "Futakuchi-onna", "diam": 25.0, "size": "M", "height": 27.0, "color": (156, 74, 84)}
TAGS = {"category": "monster", "race": "futakuchi-onna", "creature_type": "monstrosity", "role": "devourer",
        "weapons": [], "gear": ["kimono", "obi", "chopsticks", "rice bowl", "hairpins"], "armor": "none",
        "features": ["second mouth in the back of the head", "tentacle hair", "rice balls", "stolen fish", "rice tub",
                     "tray-table", "sake flask", "fish skeleton", "plank floor"],
        "pose": "standing with lowered eyes over a single grain of rice while her hair feeds the mouth behind"}
TOP = None

A = lambda *v: np.asarray(v, float)  # noqa: E731
HEAD = Local((-0.3, -0.85, 22.9), rot_matrix(0, 0, -32) @ rot_matrix(9, 7, 0), 1.2)
SH = {-1: A(-2.1, 0.0, 18.5), 1: A(1.85, -0.1, 18.2)}
EL = {-1: A(-4.7, -1.5, 16.4), 1: A(3.9, -2.0, 15.2)}
WR = {-1: A(-4.1, -4.6, 18.9), 1: A(1.7, -5.0, 16.0)}
BOWL = A(-0.1, -6.3, 17.1)
MOUTH = HEAD.p((0, 2.6, -0.1))
TRAY, TUB = A(-6.7, -4.5, FLOOR), A(6.4, -4.9, FLOOR)


# ------------------------------------------------------------------ kimono
_ZS = (0.0, 0.5, 1.2, 2.4, 4.5, 8.0, 11.5, 13.2, 14.8, 16.2, 17.5, 18.5, 19.2, 19.9)
_RX = (4.5, 4.35, 3.65, 3.05, 2.7, 2.6, 2.75, 2.45, 2.1, 2.1, 2.35, 2.15, 1.45, 0.95)
_RY = (4.3, 4.15, 3.5, 2.95, 2.65, 2.4, 2.4, 2.05, 1.7, 1.7, 1.7, 1.45, 1.15, 0.95)
_CX = (0.0, 0.0, 0.05, 0.1, 0.25, 0.45, 0.6, 0.45, 0.2, 0.0, -0.1, -0.15, -0.2, -0.2)
_CY = (0.6, 0.6, 0.6, 0.6, 0.55, 0.5, 0.5, 0.4, 0.3, 0.2, 0.1, 0.0, -0.1, -0.2)
_rx, _ry, _cx, _cy = (PchipInterpolator(_ZS, q) for q in (_RX, _RY, _CX, _CY))
_BLOSSOMS = ((-1.15, 2.6, 0.95), (-0.75, 5.2, 0.8), (-1.6, 7.0, 0.7), (0.85, 1.9, 0.95), (1.05, 4.6, 0.85), (1.75, 6.6, 0.8), (0.75, 7.9, 0.65),
             (2.3, 3.4, 0.95), (-2.1, 3.9, 0.95), (3.05, 6.2, 0.8), (-2.55, 8.2, 0.7), (-1.0, 9.6, 0.6), (2.35, 9.4, 0.6))


def blossom(u, v, r):
    """Relief 0..1 of a five-petalled plum blossom of radius r."""
    q, g = np.hypot(u, v), np.arctan2(v, u)
    e = r * (0.74 + 0.26 * np.abs(np.cos(2.5 * g)) ** 0.7)
    return np.clip((e - q) / 0.1, 0, 1) * (1 - 0.75 * np.exp(-((q - 0.36 * r) / 0.09) ** 2))


def robe_radius(th, z, relief=True):
    """Radius of the kimono at bearing th (0 = front, + toward her left) and height z, about its own axis."""
    z = np.asarray(z, float)
    zc = np.clip(z, 0, _ZS[-1])
    Rx, Ry = _rx(zc), _ry(zc)
    s, c = np.sin(th), np.cos(th)
    R = 1 / np.sqrt((s / Rx) ** 2 + (c / Ry) ** 2)
    low = _smoothstep(3.4, 0.1, z)
    a = np.angle(np.exp(1j * (th - 2.75)))
    R = R + 3.6 * np.exp(-(a / 0.62) ** 2) * low ** 1.6  # the train
    # folds: straight falls that open toward the hem, and pulls slanting up to the hip she stands on
    amp = np.interp(z, (0, 1.5, 5, 9, 12.5), (0.42, 0.36, 0.25, 0.15, 0.0))
    R = R + amp * np.sin(7 * th + 0.8 * np.sin(2 * th + 0.35 * z) + 0.22 * z)
    R = R + 0.17 * np.sin(1.35 * z - 2.6 * th) * np.exp(-((z - 10.2) / 2.0) ** 2) * (0.6 + 0.4 * np.sin(th + 0.7))
    if not relief:
        return R
    # left panel over the right one; it swings open at the hem over a pleated under-robe
    e = np.interp(z, (0.0, 3.0, 7.0, 13.5), (0.42, 0.2, -0.18, -0.42))
    R = R + 0.28 * _smoothstep(e - 0.035, e + 0.035, th) * (np.abs(th) < 1.9) * np.clip((1.9 - np.abs(th)) / 0.8, 0, 1) * (z < 14)
    o = np.interp(z, (0.0, 5.4), (0.42, 0.0))
    gap = np.clip((o - np.abs(th - e + o)) / 0.05, 0, 1) * (z < 5.4)
    R = R - gap * (0.36 - 0.08 * np.cos(34 * th))
    hem = np.exp(-((z - 0.42) / 0.34) ** 2)
    R = R + 0.2 * hem * (1 - gap)
    f = np.zeros(np.broadcast(th, z).shape)
    for t0, z0, r in _BLOSSOMS:
        u = np.angle(np.exp(1j * (th - t0))) * float(_rx(z0))
        f = np.maximum(f, blossom(u, z - z0, r * config.fdm_pick(1.0, 1.15)))
    return R + config.fdm_pick(0.15, 0.2) * f * (1 - gap)


def _axis(z):
    z = np.clip(z, 0, _ZS[-1])
    return _cx(z), _cy(z)


def surf(th, z, lift=0.0):
    cx, cy = _axis(z)
    r = float(robe_radius(np.float64(th), np.float64(z), False)) + lift
    return A(cx + r * math.sin(th), cy - r * math.cos(th), z)


def robe_ops():
    pick = config.fdm_pick

    def robe(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        cx, cy = _axis(Z)
        th, rho = np.arctan2(X - cx, -(Y - cy)), np.hypot(X - cx, Y - cy)
        k = np.interp(Z, (0, 1.0, 2.5, 5, 17.5, 19), (0.5, 0.5, 0.75, 0.85, 0.85, 0.6))
        return np.maximum((rho - robe_radius(th, Z)) * k, Z - 19.6)

    def obi(X, Y, Z):  # diamond brocade between two plain borders
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        cx, cy = _axis(Z)
        th, rho = np.arctan2(X - cx, -(Y - cy)), np.hypot(X - cx, Y - cy)
        R = robe_radius(th, Z, False) + pick(0.42, 0.5)
        u = th * 2.1 + 0.375
        v = np.abs(((u / 1.5 + (Z - 15.05) / 1.5) % 1) - 0.5) + np.abs(((u / 1.5 - (Z - 15.05) / 1.5) % 1) - 0.5)
        mid = np.clip((1.0 - np.abs(Z - 15.05)) / 0.08, 0, 1)
        R = R - pick(0.11, 0.1) * mid * np.clip((np.abs(v - 0.5) - 0.12) / 0.06, 0, 1)
        return smax((rho - R) * 0.85, np.abs(Z - 15.05) - 1.55, 0.15)
    ops = [("add", Func(robe, (-9.8, -5.6, -0.5), (9.8, 9.8, 19.8)), 0.0), ("add", Func(obi, (-3.4, -2.7, 13.3), (3.4, 3.2, 16.8)), 0.0)]
    ring = lambda z, l, r: cord([surf(g, z, l) for g in np.linspace(0, 2 * math.pi, 21)], [r] * 21)  # noqa: E731
    ops += [("add", ring(15.05, 0.5, pick(0.33, 0.38)), 0.03), ("add", Ellipsoid(surf(0, 15.05, 0.7), (0.5, 0.3, 0.36)), 0.05)]
    ops.append(("add", ring(16.75, 0.12, 0.34), 0.08))  # the scarf tucked in at the top of the obi
    # collars: white under-collar, then the kimono, left over right, set back off the nape
    for lay, (l, w, d) in enumerate(((0.05, 0.42, 0.0), (0.14, 0.5, 0.36))):
        for s in (-1, 1):
            q = l + (0.12 if s > 0 else 0.0)
            P = [(0, 1.75 + 0.1 * lay, 19.5 - 0.15 * lay), (s * (1.05 + 0.3 * d), 1.2, 19.55 - d * 0.4), (s * (1.22 + d), -0.05, 19.2 - 0.3 * d)]
            P += [tuple(surf(s * a, z, q)) for a, z in ((0.72 + 0.3 * d, 18.4), (0.3 + 0.28 * d, 17.5), (-0.12 + 0.2 * d, 16.75))]
            ops.append(("add", band([(*p, w) for p in P], (s * 0.75, 0.25, 0.65), t=pick(0.27, 0.36)), 0.04))
    # neck
    ops.append(("add", tube([(-0.2, 0.15, 18.6), (-0.25, -0.1, 20.0), HEAD.p((0, 0.35, -0.8))], [0.95, 0.78, 0.86]), 0.25))
    # bow at her back: two loops, a knot and two tails
    b = surf(math.pi, 15.1, 0.5)
    for s in (-1, 1):
        L = Loft([(*(b + (s * 0.2, 0.3, 0.1)), 0.42, 0.6, 0.6), (*(b + (s * 1.3, 0.75, 0.55)), 0.6, 1.15, 1.15), (*(b + (s * 2.5, 0.7, 0.35)), 0.62, 1.35, 1.35), (*(b + (s * 3.0, 0.5, 0.2)), 0.56, 1.2, 1.2)], (0, 0, 1.0), n=16, cap=0.4)
        ops += [("add", Displace(L, lambda X, Y, Z, s=s: 0.07 * np.sin(5.0 * (Z - b[2]) + 1.1 * s * X), 0.1), 0.05),
                ("sub", Ellipsoid(b + (s * 3.35, 0.6, 0.25), (0.55, pick(0.16, 0.08), 0.7)), 0.05),
                ("add", band([(*(b + (s * 0.35, 0.35, -0.3)), 0.5), (*(b + (s * 0.85, 0.75, -1.9)), 0.8), (*(b + (s * 1.15, 0.7, -3.7)), 0.95), (*(b + (s * 1.3, 0.95, -5.2)), 1.05)], (1.0, 0, 0), t=pick(0.34, 0.45)), 0.06)]
    ops.append(("add", Ellipsoid(b + (0, 0.65, 0.0), (0.62, 0.55, 0.85)), 0.05))
    return ops


def arm_ops(s):
    """Upper sleeve, the long hanging sleeve with its open cuff, and the forearm."""
    sh, el, wr = SH[s], EL[s], WR[s]
    pick = config.fdm_pick
    d = _n(wr - el)
    ln = np.linalg.norm(wr - el)
    fold = Noise3(0.9, 90 + s)
    ops = [("add", Sleeve(sh, el, 1.12, 1.0, 0.1, 1.5, 1.0 + s), 0.45), ("add", Sphere(el, 0.98), 0.3)]
    drop = {-1: 6.0, 1: 5.0}[s]
    dh = _n(A(d[0], d[1], 0))
    lh = ln * math.hypot(d[0], d[1])
    slope = d[2] / math.hypot(d[0], d[1])
    a0, a1 = -0.75, 0.76 * lh

    def panel(X, Y, Z, t, b0, b1, lo, hi):
        """Hanging cloth from b0 to b1 along the forearm, between lo and hi below or above it, 2 t thick."""
        X, Y, Z = np.broadcast_arrays(X - el[0], Y - el[1], Z - el[2])
        b = X * dh[0] + Y * dh[1]
        w = -X * dh[1] + Y * dh[0]
        h = Z - slope * b * (0.75 + 0.25 * _smoothstep(-3, 0, Z))
        low = _smoothstep(0.0, -2.5, h)
        w = w + low * (0.24 * np.sin(2.9 * b + 0.35 * h + 1.0 * fold(X, Y, Z * 0.5)) + 0.05 * h * s * 0.5)
        lo = lo - 0.25 * np.sin(2.9 * b + 1.0)
        f = 0
        for u0, h0, r in ((1.0, -3.7, 0.85), (0.1, -2.0, 0.62), (2.1, -2.0, 0.6)):
            f = np.maximum(f, blossom(b - u0, h - h0, r))
        q = [np.abs(b - (b0 + b1) / 2) - (b1 - b0) / 2 + 0.25, np.maximum(h - hi, lo - h) + 0.25, np.abs(w) - t + 0.25 - pick(0.14, 0.18) * f]
        return 0.75 * (np.sqrt(sum(np.maximum(v, 0) ** 2 for v in q)) + np.minimum(np.maximum(np.maximum(q[0], q[1]), q[2]), 0) - 0.25)
    lo_, hi_ = np.minimum(el, wr) - (1.6, 1.6, drop + 0.6), np.maximum(el, wr) + (1.6, 1.6, 1.4)
    ops += [("add", tube([el - d * 0.2, el + d * ln * 0.45, el + d * ln * 0.76], [0.98, 0.93, 0.86]), 0.25),
            ("add", Func(lambda X, Y, Z: panel(X, Y, Z, pick(0.92, 1.0), a0, a1, -drop, 0.5), lo_, hi_), 0.25),
            ("sub", Func(lambda X, Y, Z: panel(X, Y, Z, pick(0.19, 0.18), a1 - pick(0.65, 0.35), a1 + 1.5, -drop + 0.95, -0.95), lo_, hi_), 0.05),
            ("add", tube([el + d * 0.4, wr], [0.6, 0.47]), 0.05)]
    return ops


# ------------------------------------------------------------------ head
def face_ops():
    L, pick = HEAD, config.fdm_pick
    T = lambda pts, rs: cord([L.p(p) for p in pts], [r * L.s for r in rs])  # noqa: E731
    mass = [("add", L.ell((0, 0.3, 0.45), (1.42, 1.65, 1.5)), 0.0), ("add", L.ell((0, -0.42, -0.5), (1.18, 1.17, 1.32)), 0.4), ("add", L.sphere((0, -1.0, -1.62), 0.34), 0.45)]
    for s in (-1, 1):
        mass += [("add", L.ell((s * 0.62, -1.02, -0.5), (0.46, 0.36, 0.42)), 0.45),  # full cheeks
                 ("sub", L.ell((s * 0.56, -1.72, 0.08), (0.44, 0.36, 0.24), rot_matrix(0, -s * 6, 0)), 0.2)]
    mass += [("add", L.cone((0, -1.4, 0.3), (0, -1.66, -0.36), 0.12, 0.15), 0.16), ("add", L.ell((0, -1.56, -0.42), (0.22, 0.17, 0.11)), 0.08)]
    ops = []
    for s in (-1, 1):
        mass.append(("add", L.ell((s * 0.47, -1.24, 0.92), (0.24, 0.14, 0.12), rot_matrix(-18, -s * 14, s * 20)), 0.08))  # smudged court brows
        ops += [("add", L.ell((s * 0.56, -1.14, 0.1), (0.4, 0.33, 0.27)), 0.04),  # lowered lid
                ("sub", T([(s * 0.2, -1.5, -0.02), (s * 0.55, -1.56, -0.13), (s * 0.95, -1.3, 0.05)], [pick(0.055, 0.1)] * 3), 0.03),
                ("add", T([(s * 0.2, -1.4, 0.03), (s * 0.55, -1.44, -0.05), (s * 0.98, -1.17, 0.13)], [0.05, 0.075, 0.05]), 0.03)]  # lashes
    # small painted lips, corners up
    ops += [("add", L.ell((s * 0.13, -1.52, -0.86), (0.19, 0.15, 0.1), rot_matrix(0, -s * 12, 0)), 0.04) for s in (-1, 1)]
    ops += [("add", L.ell((0, -1.49, -1.06), (0.24, 0.16, 0.12)), 0.05),
            ("sub", T([(-0.48, -1.42, -0.84), (-0.2, -1.68, -0.96), (0, -1.72, -0.95), (0.2, -1.68, -0.96), (0.48, -1.42, -0.84)], [pick(0.05, 0.09)] * 5), 0.03)]
    return mass, ops


def maw_ops():
    """The second mouth, set in a swelling of the skull behind."""
    L, pick = HEAD, config.fdm_pick
    mass = [("add", L.ell((0, 1.35, -0.1), (1.8, 1.15, 1.6)), 0.35)]
    ring = lambda g, a, b, y: A(a * math.cos(g), y - 0.42 * (a * math.cos(g)) ** 2 * 0.6 - 0.1 * abs(b * math.sin(g)), -0.1 + b * math.sin(g) + 0.16 * math.cos(2 * g) * -1)  # noqa: E731
    G = np.linspace(0, 2 * math.pi, 25)
    lips = cord([L.p(ring(g, 1.5, 1.14, 2.52)) for g in G], [L.s * (0.3 + 0.07 * abs(math.sin(g))) for g in G])
    mass.append(("add", lips, 0.16))
    ops = [("sub", L.ell((0, 2.35, -0.1), (1.38, 1.6, 0.96)), 0.08)]
    gum = cord([L.p(ring(g, 1.32, 0.99, 2.2)) for g in G], [L.s * 0.2] * 25)
    ops.append(("add", gum, 0.08))
    n = pick(7, 5)
    for up in (1, -1):
        for i in range(n):
            g = up * (math.pi / 2 + (i - (n - 1) / 2) * pick(0.33, 0.46))
            a = L.p(ring(g, 1.27, 1.0, 2.28))
            e = L.p(ring(g, 1.12, pick(0.42, 0.46) + 0.06 * (i % 2), 2.42))
            r = pick(0.24, 0.29) * (1.15 if i in (1, n - 2) else 1.0)
            ops.append(("add", Loft([(*a, r, r, r), (*((a + e) / 2), r, r, r), (*e, 0.5 * r, 0.5 * r, 0.5 * r)], None, n=7, cap=1.0), 0.02))
    P = [(0, 1.3, -0.55), (0, 2.3, -0.62), (0.05, 3.0, -0.8), (0.2, 3.35, -1.3), (0.3, 3.55, -2.1), (0.3, 4.05, -2.55), (0.2, 4.6, -2.3)]
    ops.append(("add", Loft([(*L.p(p), w * L.s, t * L.s, t * L.s) for p, w, t in zip(P, (0.5, 0.56, 0.58, 0.55, 0.48, 0.38, 0.24), (0.22, 0.24, 0.25, 0.25, 0.25, 0.25, 0.23))], L.R @ A(0, 0.5, 1.0), n=24), 0.03))
    ops.append(("sub", cord([L.p(p) + L.R @ A(0, q, w) for p, q, w in zip(P[1:5], (0.05, 0.22, 0.32, 0.32), (0.3, 0.24, 0.1, 0.02))], [0.1] * 4), 0.05))
    for x, l in ((-0.75, 1.0), (0.95, 0.75)):  # drool
        q = L.p((x, 2.42 - 0.25 * x * x, -0.95))
        ops.append(("add", Loft([(*(q + (0, 0, z)), a, a, a) for z, a in ((0.3, 0.3), (-0.5 * l, pick(0.26, 0.42)), (-l, pick(0.33, 0.48)))], None, n=7, cap=1.0), 0.1))
    return mass, ops


def cap_ops():
    """Hair combed flat from a centre parting, swept back over the ears and open round the second mouth."""
    L, pick = HEAD, config.fdm_pick

    def cap(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = ((X * L.R[0, i] + Y * L.R[1, i] + Z * L.R[2, i]) / L.s for i in range(3))
        w = 1.68 + 0.2 * np.exp(-((z - 0.0) / 0.7) ** 2)  # fuller over the ears
        d = (np.sqrt((x / w) ** 2 + ((y - 0.45) / 1.95) ** 2 + ((z - 0.45) / 1.78) ** 2) - 1) * 1.65
        ang = np.arctan2(np.abs(x), z - 0.2)
        d = d - pick(0.06, 0.03) * np.cos(7.5 * (y + 0.55 * ang)) * np.clip(ang * 1.5, 0, 1) + pick(0.16, 0.2) * np.exp(-(x / 0.14) ** 2) * ((z > 0.3) & (y < 0.7))
        face = np.sqrt((x / 1.2) ** 2 + ((z + 0.4) / 1.86) ** 2) - 1
        d = smax(d, -np.maximum(face * 1.3, y + 0.35), 0.2)
        maw = np.sqrt((x / 1.72) ** 2 + ((z + 0.12) / 1.42) ** 2) - 1
        return smax(d, -np.maximum(maw * 1.3, 0.9 - y), 0.2) * 0.8 * L.s
    ops = [("add", Func(cap, L.c - 3.6, L.c + 3.6), 0.1)]
    return ops


def pins_ops():
    """Topknot, comb and two pins."""
    L, pick = HEAD, config.fdm_pick
    k = L.p((0, 0.35, 2.55))
    R = L.R
    bun = Ellipsoid(k, (1.25, 1.05, 0.85), R)

    def twist(X, Y, Z):
        x, y = X - k[0], Y - k[1]
        return 0.1 * np.sin(4 * np.arctan2(y, x) + 3.2 * (Z - k[2]))
    ops = [("add", L.cone((0, 0.4, 1.8), (0, 0.38, 2.3), 0.75, 0.7), 0.2), ("add", Displace(bun, twist, 0.12), 0.1)]
    c = L.p((0, -0.62, 2.3))
    C = R @ rot_matrix(22, 0, 0)

    def comb(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = (X * C[0, i] + Y * C[1, i] + Z * C[2, i] for i in range(3))
        q = np.hypot(x, (z + 0.55) * 1.2)
        rim = pick(0.1, 0.0) * _smoothstep(0.95, 1.05, q)
        return 0.8 * np.maximum(np.maximum(q - 1.45, np.abs(y) - pick(0.3, 0.45) - rim), -0.7 - z)
    ops.append(("add", Func(comb, c - 1.7, c + 1.7), 0.03))
    for s in (-1, 1):
        a, b = L.p((s * 0.4, 0.3, 2.5)), L.p((s * 2.15, -0.15, 2.95))
        ops += [("add", tube([a, b], [0.3, 0.3]), 0.03), ("add", Sphere(b, pick(0.46, 0.6)), 0.03)]
    return ops


# ------------------------------------------------------------------ the hair that feeds it
class Tress(Prim):
    """A rope of n strands twisted along a smooth line: rows of (x, y, z, radius)."""

    def __init__(self, rows, n=5, twist=0.55, ph=0.0):
        L = sum(np.linalg.norm(np.diff(np.asarray(rows, float)[:, :3], axis=0), axis=1))
        q = curve(rows, int(L / 0.12) + 4)
        self.c, self.r = q[:, :3], q[:, 3]
        T = np.gradient(self.c, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        u, U = A(0.31, 0.2, 0.9), []
        for t in self.T:
            u = _n(u - (u @ t) * t)
            U.append(u)
        self.U = np.array(U)
        self.S = np.cross(self.T, self.U)
        self.s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(self.c, axis=0), axis=1))]
        self.n, self.twist, self.ph = n, twist, ph
        self.tree = cKDTree(self.c)
        self.wob = np.random.default_rng(int(ph * 100) + 7).uniform(-0.8, 0.8, 40)

    def bbox(self):
        m = self.r.max() * 1.25
        return self.c.min(0) - m, self.c.max(0) + m

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d, j = self.tree.query(P, distance_upper_bound=self.r.max() * 1.3 + 1.0, workers=-1)
        far = ~np.isfinite(d)
        j[far] = 0
        v = P - self.c[j]
        a, u, q = ((v * M[j]).sum(1) for M in (self.S, self.U, self.T))
        rho = np.sqrt(a * a + u * u + np.where((j == 0) | (j == len(self.c) - 1), q * q, 0))
        s = self.s[j] + q
        g = self.n / 2 * (np.arctan2(a, u) + self.ph - self.twist * s - 0.5 * np.interp(s, np.arange(40) * 1.3, self.wob))
        r = self.r[j]
        f = np.sqrt(np.sin(g) ** 2 + 0.015)  # round strands
        out = (rho - r * (1.12 - config.fdm_pick(0.34, 0.2) * (1 - f))) * 0.75
        out[far] = 2.0
        return out.reshape(X.shape)


def coil(c, axis, r, a0, turns, start, rt=(0.5, 0.33), n=9, rise=0.9):
    """Rows for the end of a tress wound round something at c."""
    ax = _n(axis)
    u = _n(np.cross(ax, (0.2, 0.9, 0.1)) if abs(ax[1]) < 0.9 else np.cross(ax, (1.0, 0, 0)))
    v = np.cross(ax, u)
    return [(*(c + (u * math.cos(g) + v * math.sin(g)) * r + ax * (start + rise * k)), rt[0] + (rt[1] - rt[0]) * k)
            for k, g in ((k, a0 + turns * 2 * math.pi * k) for k in np.linspace(0, 1, n))]


FEED = MOUTH + HEAD.R @ A(0.3, 2.9, 2.75)
FISH = A(-8.6, -1.3, 25.6)
STOLEN = A(-7.4, -4.0, 7.6)
FLASK = A(-3.8, 8.2, 0.0)


def tresses():
    L, pick = HEAD, config.fdm_pick
    t = lambda *r: [max(q, pick(0.33, 0.52)) for q in r]  # noqa: E731
    p = lambda x, y, z: tuple(L.p((x, y, z)))  # noqa: E731
    rows = {}
    rows["feed"] = [(*q, r) for q, r in zip((p(1.0, 0.5, 1.6), p(1.75, 0.95, 2.3), (4.2, 1.5, 27.5), (6.6, 3.0, 28.9), (7.4, 5.2, 28.4)), t(0.7, 0.95, 0.95, 0.85, 0.72))] + \
        [(*(FEED + o), r) for o, r in zip(((2.5, 1.0, 1.35), (1.45, -0.55, 0.8), (0.1, -1.3, 0.35), (-1.35, -0.6, 0.0), (-1.25, 0.65, -0.3), (-0.2, 1.2, -0.6)), t(0.6, 0.53, 0.48, 0.44, 0.4, 0.34))]
    rows["fish"] = [(*q, r) for q, r in zip((p(-1.0, 0.6, 1.6), p(-1.7, 1.1, 2.3), (-3.6, 2.0, 27.8), (-5.9, 1.6, 29.3), (-8.3, 0.4, 29.0), (-9.6, -0.8, 27.3)), t(0.7, 0.92, 0.9, 0.8, 0.7, 0.6))] + coil(FISH, (0, 0, -1), 0.62, 2.2, 1.2, -0.5, t(0.5, 0.34), rise=1.0)
    rows["tub"] = [(*q, r) for q, r in zip((p(1.35, 0.9, 0.4), p(2.1, 1.3, 0.2), (5.0, 0.9, 22.0), (7.9, 0.3, 19.4), (8.9, -1.6, 14.4), (7.4, -3.3, 9.8), (6.2, -4.4, 6.6), (6.4, -5.3, 4.2)), t(0.7, 1.0, 1.05, 1.0, 0.9, 0.82, 0.75, 0.62))]
    rows["tray"] = [(*q, r) for q, r in zip((p(-1.35, 0.9, 0.3), p(-2.1, 1.3, 0.0), (-4.2, 2.8, 21.0), (-7.2, 2.7, 18.2), (-9.4, 0.8, 14.0), (-9.3, -2.0, 10.8)), t(0.7, 1.0, 1.05, 0.98, 0.86, 0.72))] + \
        [(*(STOLEN + o), r) for o, r in zip(((-1.0, 1.25, 1.1), (0.75, 1.2, 0.5), (1.6, -0.1, -0.1), (0.8, -1.2, -0.6), (-0.6, -1.3, -0.75)), t(0.6, 0.53, 0.47, 0.4, 0.34))]
    rows["flask"] = [(*q, r) for q, r in zip((p(-0.9, 1.3, -0.9), p(-1.1, 1.9, -1.9), (-1.9, 4.0, 18.2), (-3.7, 6.0, 14.6), (-5.8, 7.0, 10.4), (-5.6, 7.7, 6.9)), t(0.7, 0.95, 1.0, 0.95, 0.82, 0.68))] + coil(FLASK + (0, 0, 3.9), (0, 0, -1), 1.0, 2.6, 1.25, -0.9, t(0.55, 0.34), rise=1.1)
    # loose falls beside the bow
    rows["fall"] = [(*q, r) for q, r in zip((p(0.95, 1.2, -0.9), p(1.2, 1.75, -1.9), (2.9, 2.9, 18.0), (3.0, 3.6, 15.4), (3.6, 3.7, 12.6), (3.2, 4.3, 10.4), (3.9, 4.9, 9.2)), t(0.7, 0.95, 0.95, 0.8, 0.62, 0.46, 0.33))]
    return rows


def hair_ops():
    pick = config.fdm_pick
    ops = []
    for i, (k, rows) in enumerate(tresses().items()):
        tr = Tress(rows, pick(6, 5), (0.5, -0.45, 0.42, -0.5, 0.45, -0.4)[i], ph=0.7 * i)
        ops.append(("add", tr, 0.18))
        m = len(tr.c)
        # stray locks that leave the rope and curl away
        for j, (u, ln, sg) in enumerate(((0.34, 3.0, 1), (0.52, 2.6, -1))):
            if config.FDM and j:
                continue
            a = int(u * m)
            c, T, r = tr.c[a], tr.T[a], tr.r[a]
            o = _n(A(0.45 * sg * T[1], -0.45 * sg * T[0], -1.0) - T * (-T[2]) + tr.S[a] * 0.15 * sg)  # out of the underside
            g = A(0, 0, -1.0) * ln * (1 - abs(T[2]))
            P = [c + o * r * 0.5 - T * 0.9, c + o * r * 0.9 + T * 0.1, c + o * (r + 0.12) + T * ln * 0.4 + g * 0.06, c + o * (r + 0.3) + T * ln * 0.68 + g * 0.3, c + o * (r + 0.15) + T * ln * 0.85 + g * 0.65]
            ops.append(("add", cord(P, [0.3, 0.36, pick(0.36, 0.52), pick(0.33, 0.5), pick(0.29, 0.5)]), 0.1))
    L = HEAD
    for s in (-1, 1):  # locks before the ears
        P = [L.p((s * 1.35, -0.35, 0.7)), L.p((s * 1.62, -0.5, -0.4)), L.p((s * 1.5, -0.75, -1.6)), L.p((s * 1.62, -0.8, -2.7)), L.p((s * 1.35, -1.0, -3.5))]
        ops.append(("add", Loft([(*q, pick(0.3, 0.46), w, w) for q, w in zip(P, (0.35, 0.5, 0.46, 0.4, 0.3))], (0.2, 1.0, 0), n=14, blade=True), 0.08))
    return ops


# ------------------------------------------------------------------ food
def grains(c, rad, n, seed, R=None, zmin=-9):
    """Rice grains over an ellipsoid."""
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    R = np.eye(3) if R is None else R
    ops = []
    m = int(n * pick(1, 0.45))
    for i in range(m):
        z = 1 - 2 * (i + 0.5) / m
        g = i * 2.39996
        q = A(math.sqrt(1 - z * z) * math.cos(g), math.sqrt(1 - z * z) * math.sin(g), z)
        if q[2] < zmin:
            continue
        o = _n(np.cross(q, rng.normal(size=3)))
        w = pick(0.2, 0.32)
        M = np.stack([_n(np.cross(o, q)), q, o], 1)
        ops.append(("add", Ellipsoid(c + R @ (q * rad), (w, w, 1.9 * w), R @ M), 0.03))
    return ops


def onigiri(c, R, s=1.0, seed=1):
    """Rounded triangle of rice with a strip of seaweed; local z up, y the thin way."""
    c = A(*c)
    pick = config.fdm_pick
    V = [A(0, 0, 1.2) * s, A(-1.12, 0, -0.75) * s, A(1.12, 0, -0.75) * s]

    def tri(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = ((X * R[0, i] + Y * R[1, i] + Z * R[2, i]) / s for i in range(3))
        e = smax(smax(0.866 * x + 0.5 * z - 0.72, -0.866 * x + 0.5 * z - 0.72, 0.75), -z - 0.84, 0.6)
        return 0.9 * s * smax(e, np.abs(y) - 0.62, 0.45)
    ops = [("add", Func(tri, c - 1.9 * s, c + 1.9 * s), 0.0)]
    if not config.FDM:
        rng = np.random.default_rng(seed)
        for _ in range(46):
            a, b = rng.dirichlet((1, 1, 1)), rng.choice((-1, 1))
            q = sum(w * v for w, v in zip(a, V)) * 0.66 + A(0, b * 0.52 * s, 0)
            if abs(q[0]) < 0.45 * s and q[2] < 0.25:
                continue
            g = rng.uniform(0, math.pi)
            ops.append(("add", Ellipsoid(c + R @ q, (0.36, 0.2, 0.2), R @ rot_matrix(0, math.degrees(g), 0)), 0.03))
    ops.append(("add", Box(c + R @ A(0, 0, -0.4 * s), (0.46 * s, pick(0.7, 0.8) * s, 0.62 * s), 0.12, R), 0.03))
    return ops


def fish_ops():
    """A sea bream held by the tail, head down."""
    pick = config.fdm_pick
    c = FISH
    X_ = _n(A(0.25, -0.1, -1.0))  # from tail to nose
    U = _n(A(0.95, 0.15, 0.2) - X_ * (A(0.95, 0.15, 0.2) @ X_))  # its back
    q = lambda a, u=0.0, w=0.0: c + X_ * a + U * u + np.cross(X_, U) * w  # noqa: E731
    B = Loft([(*q(a), w, h, h2) for a, w, h, h2 in ((-0.3, 0.32, 0.36, 0.36), (0.8, 0.42, 0.55, 0.5), (2.2, 0.68, 1.2, 0.95), (3.5, 0.74, 1.35, 1.05), (4.5, 0.62, 1.0, 0.85), (5.3, 0.36, 0.4, 0.45))], U, n=18, cap=0.7)
    sc = lambda X, Y, Z: -0.07 * np.abs(np.sin(((X - c[0]) * (X_ + U)[0] + (Y - c[1]) * (X_ + U)[1] + (Z - c[2]) * (X_ + U)[2]) * 4.2) * np.sin(((X - c[0]) * (X_ - U)[0] + (Y - c[1]) * (X_ - U)[1] + (Z - c[2]) * (X_ - U)[2]) * 4.2)) * (((X - c[0]) * X_[0] + (Y - c[1]) * X_[1] + (Z - c[2]) * X_[2]) < 3.7)  # noqa: E731
    f = pick(0.29, 0.45)
    ops = [("add", Displace(B, sc, 0.08), 0.0)]
    for e in (0.95, -0.95):
        ops.append(("add", Loft([(*q(0.1), f, 0.4, 0.4), (*q(-0.9, 0.5 * e), f, 0.42, 0.42), (*q(-1.8, 1.0 * e), f, 0.34, 0.34)], U, n=9, blade=True), 0.08))
    ops += [("add", Loft([(*q(1.3, 0.75), f, 0.35, 0.35), (*q(2.4, 1.35), f, 0.6, 0.5), (*q(3.7, 1.35), f, 0.45, 0.45)], U, n=9, blade=True), 0.08),
            ("add", Loft([(*q(1.2, -0.6), f, 0.3, 0.35), (*q(2.1, -1.05), f, 0.4, 0.4)], U, n=6, blade=True), 0.08)]
    for w in (-1, 1):
        ops += [("add", Sphere(q(4.55, 0.25, w * 0.56), 0.24), 0.02), ("sub", cord([q(3.75, 0.8, w * 0.75), q(4.0, 0.1, w * 0.84), q(3.75, -0.6, w * 0.72)], [0.1] * 3), 0.04),
                ("add", Loft([(*q(3.5, -0.1, w * 0.72), 0.24, 0.24, 0.24), (*q(2.6, -0.25, w * 0.95), 0.24, 0.4, 0.4)], U, n=6, blade=True), 0.05)]
    ops.append(("sub", cord([q(5.6, -0.12, -0.5), q(5.35, -0.12, 0), q(5.6, -0.12, 0.5)], [0.12] * 3), 0.03))
    return ops


def bowl_ops():
    """Her own meal: a small bowl on her left palm and one grain between the chopsticks."""
    pick = config.fdm_pick
    c = BOWL

    def bowl(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        r = np.hypot(X, Y)
        o = np.maximum(np.sqrt(r ** 2 + (Z - 1.0) ** 2) - 1.75, Z - 1.0)
        o = np.minimum(o, np.maximum(r - 0.8, np.abs(Z + 0.72) - 0.3))
        i = np.sqrt(r ** 2 + (Z - 1.15) ** 2) - pick(1.12, 1.0)
        return 0.9 * np.maximum(o, -i)
    ops = [("add", Func(bowl, c - (1.9, 1.9, 1.2), c + (1.9, 1.9, 1.2)), 0.03)]
    ops += grains(c + (0, 0, 0.3), A(0.95, 0.95, 0.35), 26, 5, zmin=0)
    ops.append(("add", Ellipsoid(c + (0, 0, 0.25), (1.15, 1.15, 0.38)), 0.05))
    return ops


def sticks_ops():
    pick = config.fdm_pick
    w = WR[-1]
    tip = HEAD.p((-0.3, -2.85, -1.75))
    h = w + A(0.95, -0.75, 1.0)
    d = _n(tip - h)
    sd = _n(np.cross(d, (0, 0, 1.0)))
    ops = []
    for s in (-1, 1):
        ops.append(("add", tube([h - d * 2.4 + sd * s * 0.62 + A(0, 0, 0.15) * s, h + sd * s * 0.4, tip + sd * s * pick(0.16, 0.2)], [0.33, 0.31, 0.29]), 0.02))
    ops.append(("add", Ellipsoid(tip + d * 0.35, (0.34, 0.34, 0.5), rot_matrix(20, 30, 0)), 0.05))
    return ops


# ------------------------------------------------------------------ kitchen
def tray_ops():
    pick = config.fdm_pick
    M = rot_matrix(0, 0, 14)
    q = lambda x, y, z: TRAY + M @ A(x, y, z)  # noqa: E731
    ops = [("add", Box(q(0, 0, 2.35), (2.55, 2.05, 0.42), 0.08, M), 0.0), ("sub", Box(q(0, 0, 3.05), (pick(1.93, 1.75), pick(1.43, 1.25), 0.42), 0.08, M), 0.03)]
    for sx in (-1, 1):
        ops += [("add", Box(q(sx * 2.0, 0, 1.05), (pick(0.42, 0.52), 1.75, 1.15), 0.08, M), 0.04), ("sub", Box(q(sx * 2.0, 0, 0.4), (0.9, 0.95, 0.95), 0.4, M), 0.04)]
    ops += onigiri(q(0.95, 0.5, 3.36), M @ rot_matrix(0, 0, 12), 0.92, 3)
    ops += onigiri(q(-0.95, 0.5, 3.36), M @ rot_matrix(0, 0, -14), 0.92, 4)
    # pickles on a leaf dish
    ops.append(("add", Ellipsoid(q(0.1, -0.85, 2.82), (1.4, 0.55, 0.3), M), 0.05))
    for i, x in enumerate((-0.75, 0.05, 0.85)):
        ops.append(("add", Ellipsoid(q(x, -0.85, 3.12), (0.42, 0.42, 0.22), M @ rot_matrix(20, 25 - 20 * i, 0)), 0.03))
    return ops


def tub_ops():
    pick = config.fdm_pick
    c = TUB

    def tub(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        r, g = np.hypot(X, Y), np.arctan2(Y, X)
        R = 2.35 + 0.06 * Z - 0.12 * np.exp(-(((g * 14 / (2 * math.pi)) % 1 - 0.5) / 0.07) ** 2)
        for z in (0.65, 2.1):
            R = R + 0.2 * np.exp(-((Z - z) / 0.2) ** 4) * (1 + 0.25 * np.sin(g * 30 + 6 * Z))
        o = np.maximum(np.maximum((r - R) * 0.85, Z - 3.0), -0.3 - Z)
        return np.maximum(o, -np.maximum(r - 1.85, 2.2 - Z))
    ops = [("add", Func(tub, c - (2.8, 2.8, 0.4), c + (2.8, 2.8, 3.2)), 0.0), ("add", Ellipsoid(c + (0, 0, 2.6), (1.8, 1.8, 1.25)), 0.05)]
    ops += grains(c + (0, 0, 2.6), A(1.75, 1.75, 1.22), 150, 11, zmin=0.12)
    # lid leaning on the tub
    l = c + A(-2.2, -2.75, 1.45)
    ax = _n(A(-0.62, -0.72, 0.42))
    u = _n(np.cross(ax, (0, 0, 1.0)))
    F = np.stack([u, np.cross(ax, u), ax], 1)

    def lid(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - l[0], Y - l[1], Z - l[2])
        x, y, z = (X * F[0, i] + Y * F[1, i] + Z * F[2, i] for i in range(3))
        r = np.hypot(x, y)
        o = np.maximum(r - 1.75, np.abs(z) - pick(0.4, 0.5) + 0.08 * (np.abs((x + 0.6) % 1.2 - 0.6) < 0.06) * (z > 0))
        return 0.9 * np.minimum(o, np.maximum(np.maximum(np.abs(x) - 1.3, np.abs(y) - 0.32), np.abs(z - 0.45) - 0.35))
    ops.append(("add", Func(lid, l - 2.1, l + 2.1), 0.03))
    return ops


def flask_ops():
    c = FLASK
    return [("add", Loft([(*(c + (0, 0, z)), r, r, r) for z, r in ((0.3, 1.15), (1.3, 1.4), (2.4, 1.2), (3.3, 0.62), (4.2, 0.55), (4.7, 0.85))], (0, 1.0, 0), n=22, cap=0.3), 0.05),
            ("sub", Sphere(c + (0, 0, 5.15), 0.5), 0.05)]


def litter_ops():
    pick = config.fdm_pick
    ops = []
    # a picked fish: head, spine, ribs and tail
    M = rot_matrix(0, 0, 14)
    c = A(-0.6, -8.7, FLOOR + 0.2)
    q = lambda x, y, z=0.0: c + M @ A(x, y, z)  # noqa: E731
    ops += [("add", Loft([(*q(-2.6, 0), 0.5, 0.3, 0.45), (*q(-1.7, 0), 0.85, 0.42, 0.45), (*q(-1.2, 0), 0.6, 0.36, 0.45)], (0, 0, 1.0), n=9), 0.0), ("sub", Sphere(q(-1.95, -0.3, 0.52), 0.19), 0.03),
            ("add", cord([q(-1.4, 0), q(0.4, 0.08), q(2.2, 0)], [0.34, 0.32, 0.3]), 0.05)]
    for i in range(pick(5, 3)):
        x = -0.75 + i * pick(0.6, 0.95)
        h = 0.95 - 0.1 * i
        for s in (-1, 1):
            ops.append(("add", cord([q(x, 0), q(x + 0.18, s * h * 0.6, 0.02), q(x + 0.5, s * h, -0.12)], [0.24, 0.24, 0.22]), 0.04))
    for s in (-1, 1):
        ops.append(("add", cord([q(2.1, 0), q(2.6, s * 0.35), q(3.0, s * 0.7, -0.05)], [0.3, 0.32, 0.26]), 0.06))
    rng = np.random.default_rng(4)
    for k in range(pick(46, 22)):  # spilled rice
        g, r = (rng.normal(-0.95, 0.42), rng.uniform(5.6, 10.6)) if k % 3 else (rng.normal(-2.4, 0.5), rng.uniform(7.0, 10.6))
        ops.append(("add", Ellipsoid((r * math.cos(g), r * math.sin(g), FLOOR + 0.12), (pick(0.44, 0.55), pick(0.29, 0.38), pick(0.3, 0.38)), rot_matrix(0, 0, rng.uniform(0, 180))), 0.03))
    return ops


def build(seed=71):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.2, -R - 0.2, -0.8), (R + 0.2, R + 0.2, 31.0), config.vox(0.08))
    X, Y, Z = f.grid()
    new = lambda: Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)  # noqa: E731

    def merge(*lists):  # parts that must not melt into what is already there
        for ops in lists:
            q = new()
            q.apply_ops(ops)
            np.minimum(f.d, q.d, out=f.d)
    f.apply(_floor(seed, R_top - 0.2))
    merge(litter_ops() + tray_ops() + tub_ops() + flask_ops(), robe_ops() + arm_ops(-1) + arm_ops(1))
    q = new()
    mass, features = face_ops()
    m2, maw = maw_ops()
    q.apply_ops(mass + m2 + cap_ops())
    q.d = gaussian_filter(np.minimum(q.d, 1.5), 0.05 / f.h)
    q.d[q.d > 1.3] = 9.0
    q.apply_ops(pins_ops() + hair_ops() + features + maw)
    np.minimum(f.d, q.d, out=f.d)
    del q
    merge(onigiri(FEED, HEAD.R, 1.2, 8) + onigiri(STOLEN, rot_matrix(-12, 10, 25), 1.2, 9), fish_ops(),
          bowl_ops(), sticks_ops() + hand(WR[-1], (0.42, -0.4, 0.75), (0.8, 0.1, -0.5), (0.3, -1.0, 0.3), 5, (38, 42, 48, 52)),
          hand(WR[1], (-0.8, -0.62, 0.08), (0, 0.0, 1.0), (0.3, -1.0, 0.2), 13, (14, 12, 14, 20)))
    if config.FDM:
        f.d -= 0.12
    f.d = np.maximum(f.d, -0.6 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.hypot(X, Y) - np.where(Z < 2.0, R_top - 0.2, R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[np.abs(f.d) < 1e-3] = 1e-3  # no surface exactly through a grid point
    TOP = float(HEAD.p((0, 0.35, 3.4))[2])
    m = f.to_manifold().translate((0, 0, H))
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.008)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = no_specks(base + m, n=200)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Top of the topknot above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/futakuchi_onna.py",
#  "items": [
#   {"id": "detail:futakuchi_onna", "name": "Futakuchi-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/futakuchi_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["fish skeleton", "plank floor", "rice balls", "rice tub", "sake flask", "second mouth in the back of the head", "stolen fish", "tentacle hair", "tray-table"],
#     "gear": ["chopsticks", "hairpins", "kimono", "obi", "rice bowl"],
#     "origin": ["japanese"],
#     "pose": ["standing with lowered eyes over a single grain of rice while her hair feeds the mouth behind"],
#     "race": ["futakuchi-onna"],
#     "role": ["devourer"]}}
#  ]}
# ///
