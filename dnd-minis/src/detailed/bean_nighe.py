"""Bean-nighe, Medium, 25 mm base: the washer at the ford of Scottish Highland folklore, a small, stooped
crone who kneels at a lonely stream washing the grave-clothes of those about to die. She has one nostril, one
long front tooth and the webbed feet of a duck. She looks up here from her wringing, at whoever has come to ask
whose shroud it is.

Detail pass (modelled from scratch; she was a bald egg of a head on a bell of a skirt):
- Head: hooked nose with its single nostril, sunken cheeks, bagged eyes under a heavy brow, a thin mouth with the
  one tooth over its lip, a jutting chin, wet hair hanging out of the hood.
- Clothes: a hooded plaid with a woven check and a torn hem; pushed-up sleeves; a heavy
  skirt that spreads in folds over her knees and the rock.
- Hands and feet: bony fists closed round the shroud; webbed feet behind her, soles up.
- Shroud: wrung into a rope between the fists, water running out of it; one end hangs in pleats into the stream
  and drifts on the current.
- Base: a bedded rock bank over running water, a washing stone with a dead man's shirt on it (the sword cut over
  the heart), the washing beetle, a coopered tub of laundry, and rushes.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Prim, Sphere, frame, rot_matrix
from detailed.canine import _n, _smoothstep
from detailed.folk import Torus
from detailed.loft import Loft, cord, no_specks
from detailed.wulver import Rock

META = {"name": "Bean-nighe", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 132, 116)}
TAGS = {"category": "monster", "race": "bean-nighe", "creature_type": "fey", "role": "omen",
        "weapons": [], "gear": ["shroud", "hooded plaid", "washing beetle", "wash tub", "shirt"], "armor": "none",
        "features": ["hood", "hooked nose", "single tooth", "webbed feet", "lank hair", "stream"],
        "pose": "kneeling at a stream, wringing a shroud"}
TOP = None
BANK = 2.2  # top of the rock she kneels on, above the base top
STONE = np.array([-5.3, -6.0, 2.3])  # washing stone: middle and top
HEAD, HROT, HS = np.array([-0.1, -2.2, 14.3]), rot_matrix(-9, 0, -14), 1.16
SH = {-1: (-2.6, 0.5, 11.6), 1: (2.6, 0.4, 11.4)}
EL = {-1: (-5.0, -1.2, 8.6), 1: (5.0, -1.4, 7.9)}
FIST = {-1: (-2.9, -5.2, 9.5), 1: (2.9, -5.3, 8.5)}


def A(q, H):
    return np.asarray(q, float) + (0, 0, H)


def tube(pts, rs):
    """`cord`, never thinner than 1.05 mm on FDM."""
    return cord(pts, [config.fdm_pick(r, max(r, 0.53)) for r in rs])


def folds(th, n, seed, warp=0.35):
    """Uneven cloth folds round an axis, -1..1: broad rounded ridges with narrower valleys."""
    p = np.random.default_rng(seed).uniform(0, 2 * math.pi, 3)
    q = n * th + warp * n * 0.3 * np.sin(2 * th + p[0]) + 0.55 * np.sin(3 * th + p[1])
    return (1 - 2 * np.abs(np.sin(q / 2 + p[2])) ** 1.5) * -(0.75 + 0.25 * np.sin(2 * th + p[1]))


# ------------------------------------------------------------------ rock and water
def rocks(H):
    r = lambda x, y, a, b, top, seed: ("add", Rock((x, y, H + 0.4), (a, b, 12.0), H + top, seed, n=15), 0.12)  # noqa: E731
    return r(0.3, 4.4, 10.5, 8.6, BANK, 6), [r(STONE[0], STONE[1], 3.9, 3.3, STONE[2], 11), r(7.6, -3.2, 1.8, 1.5, 1.75, 23),
            r(6.5, -7.8, 1.2, 1.0, 1.35, 31), r(-9.3, -1.6, 1.6, 1.6, 1.9, 41)]


def water(f, H, seed):
    """Current running from her left to her right, bunching up on the stones, with rings under the drip."""
    X, Y, Z = f.grid()
    k = int(round((H + 1.0 - f.lo[2]) / f.h))
    dr = np.maximum(f.d[:, :, k:k + 1], 0)
    x, y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
    n1, n2 = Noise2(2.6, seed), Noise2(0.8, seed + 1)
    s = y + 0.75 * n1(x * 0.55, y) + 0.35 * np.sin(x * 0.55)
    w = 0.95 + 0.13 * np.sin(s * 4.6) * (0.6 + 0.4 * n1(x * 0.4 + 9, y)) + 0.1 * n1(x * 0.8, y * 1.6)
    q = np.hypot(x - 0.1, y + 6.0)
    ring = np.exp(-(q / 2.3) ** 4)
    w = w * (1 - ring) + ring * (0.95 + 0.17 * np.cos(q * 2 * math.pi / 1.05))
    lace = np.clip(1 - (n2(x, y) / 0.5) ** 2, 0, 1) ** 2
    w = w + np.exp(-(dr / 0.6) ** 2) * (0.22 + config.fdm_pick(0.22, 0.1) * lace)
    w = w * (1 - 0.6 * _smoothstep(9.6, 11.6, np.hypot(x, y)))
    f.d = np.minimum(f.d, 0.8 * (Z - H - w)).astype(np.float32)


def rush_ops(H):
    """Rushes out of a cleft at the back of the bank, two of them in flower."""
    rng = np.random.default_rng(5)
    ops = []
    for c, n, hh in (((-7.6, 5.2), 7, 6.4), ((7.4, 6.6), 6, 5.2)):
        ops.append(("add", Ellipsoid(A((*c, BANK), H), (1.3, 1.2, 0.7)), 0.4))
        for i in range(n):
            a = 2 * math.pi * i / n + rng.uniform(-0.3, 0.3)
            o = np.array([math.cos(a), math.sin(a), 0])
            L = hh * rng.uniform(0.7, 1.0)
            b = A((*c, BANK), H) + o * 0.6
            p = [b, b + o * 0.25 + (0, 0, L * 0.5), b + o * (0.55 + 0.12 * L * rng.uniform(0.3, 1.0)) + (0, 0, L)]
            ops.append(("add", tube(p, [0.42, 0.36, 0.31]), 0.15))
            if i % 3 == 0:  # seed head
                q = p[1] * 0.25 + p[2] * 0.75
                ops.append(("add", Cone(p[1] * 0.4 + p[2] * 0.6, p[1] * 0.1 + p[2] * 0.9, 0.52, 0.5), 0.05))
    return ops


# ------------------------------------------------------------------ laundry
def shirt(f, H):
    """A dead man's shirt spread on the washing stone, following its top and hanging over the front edge."""
    X, Y, Z = f.grid()
    lo = np.array([STONE[0] - 4.6, STONE[1] - 4.6])
    i0 = np.clip(((lo - f.lo[:2]) / f.h).astype(int), 0, None)
    i1 = np.minimum(i0 + int(9.2 / f.h), f.n[:2])
    k1 = int((H + 4.0 - f.lo[2]) / f.h)
    sl = (slice(i0[0], i1[0]), slice(i0[1], i1[1]), slice(0, k1))
    zs = Z[0, 0, :k1]
    top = zs[0] + f.h * (k1 - 1 - np.argmax(f.d[sl][:, :, ::-1] < 0, axis=2))
    top = gaussian_filter(top, 0.35 / f.h)
    x, y = X[sl[0], :, 0], Y[:, sl[1], 0]
    M = rot_matrix(0, 0, 32)[:2, :2]
    u = (x - STONE[0]) * M[0, 0] + (y - STONE[1]) * M[1, 0]
    v = (x - STONE[0]) * M[0, 1] + (y - STONE[1]) * M[1, 1]
    bx = lambda cu, cv, a, b, t=0.0: np.maximum(np.abs((u - cu) * math.cos(t) + (v - cv) * math.sin(t)) - a, np.abs(-(u - cu) * math.sin(t) + (v - cv) * math.cos(t)) - b)  # noqa: E731
    wob = 0.12 * Noise2(0.9, 71)(u, v)
    out = bx(0, -0.5, 1.45, 2.6)  # body, tails toward the water
    for s in (-1, 1):
        out = np.minimum(out, bx(s * 2.1, 1.0, 1.5, 0.68, s * -0.45))
    out = np.maximum(out, 0.62 - np.hypot(u, (v - 2.15) * 1.1)) + wob  # neck
    wr = 0.1 * np.sin(4.2 * u + 1.6 * np.sin(1.1 * v) + 0.7 * v) + 0.05 * Noise2(0.8, 72)(u, v)
    cut = np.exp(-((u - 0.55 + 0.45 * (v - 0.3)) / 0.16) ** 2) * (np.abs(v - 0.3) < 0.75)  # the wound
    seam = np.exp(-(np.abs(np.abs(u) - 1.42) / 0.09) ** 2) * (v > 0.3) * (v < 1.7) + np.exp(-((v + 2.7) / 0.09) ** 2) * (np.abs(u) < 1.5)
    t = config.fdm_pick(0.5, 0.6) + wr - 0.4 * cut - config.fdm_pick(0.12, 0.0) * seam
    steep = np.clip(np.hypot(*np.gradient(top, f.h)), 0, 2.2)
    steep = np.sqrt(1 + steep ** 2)  # as thick where it hangs as where it lies
    th = np.minimum(t * steep, np.sqrt(np.maximum(0.55 ** 2 - np.clip(out + 0.5, 0, 0.55) ** 2, 0)) * steep)[:, :, None]  # rounded hem
    d = np.maximum((np.abs(Z[:, :, :k1] - top[:, :, None]) - th) / steep[:, :, None], out[:, :, None])
    f.d[sl] = np.minimum(f.d[sl], 0.7 * d).astype(np.float32)


def tub_ops(H):
    """Coopered tub: staves, two withy hoops, two lugs, heaped with wet linen."""
    c = A((6.5, 1.6, BANK - 0.1), H)
    fp = config.fdm_pick
    hh, n = 2.9, 14

    def staves(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        r, th = np.hypot(X, Y), np.arctan2(Y, X)
        R = 1.95 + 0.12 * Z - fp(0.13, 0.1) * np.exp(-(np.sin(n * th / 2) / 0.22) ** 2)
        d = np.maximum(np.maximum(r - R, Z - hh), -0.4 - Z)
        return 0.9 * np.maximum(d, -np.maximum(r - (1.95 + 0.12 * Z - fp(0.62, 0.95)), hh - 1.0 - Z))

    ops = [("add", Func(staves, c + (-2.5, -2.5, -0.5), c + (2.5, 2.5, hh + 0.1)), 0.04)]
    for z in (0.75, 2.05):
        for dz in (-0.17, 0.17):
            ops.append(("add", Torus(c + (0, 0, z + dz), (0, 0, 1.0), 1.95 + 0.12 * z, fp(0.2, 0.28)), 0.04))
    for a in (70, 250):
        o = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        ops.append(("add", Box(c + o * 1.95 + (0, 0, hh + 0.2), (0.36, 0.62, 0.75), 0.25, rot_matrix(0, 0, a)), 0.06))
    t = c + (0, 0, hh)
    ops.append(("add", Ellipsoid(t + (0, 0, -0.5), (1.6, 1.6, 1.2)), 0.1))
    rng = np.random.default_rng(9)
    for i in range(7):  # heaped folds
        a = 2.4 * i
        p = t + (0.75 * math.cos(a) * (i > 0), 0.75 * math.sin(a) * (i > 0), 0.35 - 0.05 * i)
        b = rng.uniform(0, math.pi)
        e = np.array([math.cos(b), math.sin(b), 0]) * 1.0
        ops.append(("add", tube([p - e - (0, 0, 0.3), p + (0.2 * e[1], -0.2 * e[0], 0.35), p + e - (0, 0, 0.3)], [0.4, 0.55, 0.4]), 0.12))
    for j, a in enumerate((262, 280, 298)):  # a sleeve hanging over the rim, in front
        o = np.array([math.cos(math.radians(a - 25)), math.sin(math.radians(a - 25)), 0])
        ops.append(("add", tube([t + o * 0.9 + (0, 0, 0.4), t + o * 2.25 + (0, 0, 0.25), t + o * 2.45 - (0, 0, 1.0), t + o * 2.4 - (0, 0, 1.9 + 0.25 * j)], [0.45, 0.48, 0.46, 0.44]), 0.2))
    return ops


def beetle_ops(H):
    """Washing beetle: a ribbed bat propped on the edge of the bank at her right."""
    a, b = A((-6.6, 0.6, BANK + 0.35), H), A((-5.6, -3.6, STONE[2] + 0.75), H)
    t = _n(b - a)
    s = _n(np.cross(t, (0, 0, 1.0)))
    n = np.cross(s, t)
    M = np.stack([s, t, n], 1)
    m = a + t * 2.9
    ops = [("add", Box(m, (0.95, 1.6, 0.42), 0.22, M), 0.0), ("add", tube([m - t * 1.3, a + t * 0.7, a - t * 0.8], [0.52, 0.46, 0.5]), 0.25), ("add", Sphere(a - t * 0.9, 0.58), 0.08)]
    for i in range(5):
        c = m + t * (0.55 * (i - 2)) + n * 0.46
        ops.append(("sub", Cone(c - s * 1.1, c + s * 1.1, 0.13), 0.04))
    return ops


# ------------------------------------------------------------------ the washer
def head_ops(H):
    """Crone's head, local frame: faces -Y, z up, origin in the middle of the skull."""
    C = A(HEAD, H)
    P = lambda *q: C + HS * (HROT @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), np.array(rad) * HS, HROT if rr is None else HROT @ rr)  # noqa: E731
    T = lambda pts, rs: cord([P(*p) for p in pts], [r * HS for r in rs])  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", E((0, 0.2, 0.5), (1.42, 1.7, 1.6)), 0), ("add", E((0, -0.5, -0.95), (0.98, 1.15, 1.0)), 0.5), ("add", E((0, -1.65, -1.72), (0.48, 0.5, 0.42)), 0.35),
           ("add", E((0, -1.3, -1.0), (0.7, 0.5, 0.45)), 0.3)]
    for s in (-1, 1):
        ops += [("add", E((s * 0.88, -0.98, -0.2), (0.5, 0.45, 0.34)), 0.25), ("sub", E((s * 1.12, -1.2, -0.95), (0.36, 0.45, 0.5)), 0.25),
                ("sub", E((s * 0.6, -1.62, 0.34), (0.48, 0.42, 0.36), rot_matrix(0, s * 12, 0)), 0.1), ("add", E((s * 0.58, -1.2, 0.34), (0.42, 0.42, 0.4)), 0.02),
                ("sub", E((s * 0.58 - 0.02, -1.62, 0.32), (0.15, 0.15, 0.15)), 0.02)]
        ops.append(("add", T([(s * 0.14, -1.68, 0.62), (s * 0.55, -1.66, 0.86), (s * 1.0, -1.3, 0.85), (s * 1.3, -0.8, 0.6)], [0.2, 0.25, 0.25, 0.2]), 0.16))  # brow
        ops.append(("add", T([(s * 0.22, -1.55, 0.6), (s * 0.58, -1.58, 0.62), (s * 0.98, -1.25, 0.42)], [0.1, 0.13, 0.1]), 0.05))  # upper lid
        ops.append(("add", T([(s * 0.24, -1.52, 0.14), (s * 0.6, -1.58, -0.02), (s * 1.0, -1.25, 0.16)], [0.12, 0.17, 0.12]), 0.07))  # bag under the eye
        ops.append(("sub", T([(s * 0.42, -1.85, -0.3), (s * 0.72, -1.62, -0.75), (s * 0.82, -1.35, -1.3)], [0.08, 0.11, 0.08]), 0.08))  # nose to mouth
    # hooked nose, one nostril
    ops += [("add", T([(0, -1.45, 0.6), (0, -1.95, 0.3), (0, -2.45, 0.02), (0, -2.7, -0.3), (0, -2.62, -0.56)], [0.26, 0.34, 0.36, 0.36, 0.31]), 0.14),
            ("add", E((0, -2.1, -0.42), (0.5, 0.42, 0.28)), 0.15), ("sub", E((0.0, -2.2, -0.72), (0.25, 0.17, 0.24)), 0.03), ("add", Sphere(P(0.32, -2.32, 0.05), fp(0.24, 0.3)), 0.05)]
    # mouth and its tooth
    ops += [("sub", T([(-0.78, -1.35, -1.28), (-0.4, -1.72, -1.14), (0, -1.88, -1.1), (0.4, -1.72, -1.14), (0.78, -1.35, -1.28)], [0.09, 0.16, 0.2, 0.16, 0.09]), 0.05),
            ("add", T([(-0.62, -1.5, -1.42), (0, -1.86, -1.36), (0.62, -1.5, -1.42)], [0.12, 0.17, 0.12]), 0.08), ("add", T([(-0.6, -1.52, -0.98), (0, -1.82, -0.86), (0.6, -1.52, -0.98)], [0.12, 0.15, 0.12]), 0.08),
            ("add", Loft([(*P(0.14, -1.8, -0.92), fp(0.32, 0.45), 0.32, 0.32), (*P(0.16, -2.04, -1.3), fp(0.33, 0.48), fp(0.3, 0.45), 0.4), (*P(0.17, -2.06, -1.66), fp(0.29, 0.45), fp(0.28, 0.42), fp(0.3, 0.42))], HROT @ np.array([0, -1.0, 0]), n=8, cap=0.5), 0.02),
            ("add", Sphere(P(-0.3, -2.02, -1.72), fp(0.2, 0.3)), 0.05)]
    for z in (1.15, 1.42):  # forehead
        ops.append(("sub", T([(-0.8, -1.22, z - 0.05), (0, -1.62 + 0.35 * (z - 1.15), z), (0.8, -1.22, z - 0.05)], [0.05, 0.09, 0.05]), 0.05))
    # neck
    ops.append(("add", tube([A((0, 0.8, 11.8), H), P(0, 0.4, -1.4)], [1.2, 0.95]), 0.4))
    return ops


def hood_ops(H):
    C = A(HEAD, H)
    P = lambda *q: C + HS * (HROT @ np.asarray(q, float))  # noqa: E731
    V = lambda *q: HROT @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), np.array(rad) * HS, HROT if rr is None else HROT @ rr)  # noqa: E731
    rim = lambda a: np.array([1.9 * math.sin(a), -1.0 - 0.45 * math.cos(a) + 0.1 * math.sin(5 * a), 0.3 + 2.15 * math.cos(a)])  # noqa: E731
    ops = [("add", E((0, 0.75, 0.55), (2.05, 2.25, 2.2)), 0), ("add", E((0, 1.9, 1.35), (1.1, 1.5, 1.1), rot_matrix(-20, 0, 0)), 0.8), ("add", E((0, 0.6, -1.3), (1.95, 1.9, 1.5)), 0.6),
           ("add", Loft([(*P(0, 1.5, 0.9), 1.7, 1.5, 1.5), (*P(0, 2.2, -0.9), 1.95, 1.4, 1.6), (*A((0, 2.2, 11.6), H), 2.5, 1.5, 1.8)], (0, 1.0, 0), n=14), 0.8),
           ("add", Loft([(*P(0, 1.2, 0.35), 2.1 * HS, 2.4 * HS, 2.4 * HS), (*P(0, 0.0, 0.33), 2.16 * HS, 2.4 * HS, 2.4 * HS), (*P(0, -1.15, 0.3), 2.12 * HS, 2.42 * HS, 2.42 * HS)], V(0, 0, 1.0), n=10, cap=0.12), 0.5),  # brim
           ("add", Loft([(*P(*rim(a)), 0.33, 0.33, 0.33) for a in np.linspace(-2.15, 2.15, 13)], None, n=40), 0.55)]
    # folds from the rim back to the peak and down to the shoulders
    for s in (-1, 1):
        for a, y1, z1, r in ((0.45, 1.6, 2.35, 0.24), (0.95, 2.6, 1.5, 0.27), (1.5, 2.7, 0.3, 0.27), (2.05, 2.5, -1.0, 0.3)):
            p = rim(a) * (s, 1, 1)
            e = np.array([s * 0.55, y1, z1])
            m = (p + e) / 2
            m = np.array([0, 0.75, 0.4]) + _n((m - (0, 0.75, 0.4)) / (2.05, 2.25, 2.2)) * (2.05, 2.25, 2.2)
            ops.append(("add", cord([P(*p), P(*m), P(*e)], [r * 1.1, r, r * 0.7]), 0.3))
    for j, (y, z, sag) in enumerate(((2.75, 0.9, 0.5), (3.3, -0.3, 0.7), (3.65, -1.4, 0.8))):  # cloth sagging behind the head
        pts = [P(sx * (1.75 + 0.15 * j), y - 1.5 - 0.1 * j, z + 0.5) if abs(sx) == 1 else P(sx * 1.9, y - 0.12 * (sx != 0) - 0.45 * abs(sx), z - sag * (1 - abs(sx))) for sx in (-1, -0.5, 0, 0.5, 1)]
        ops.append(("add", cord(pts, [0.16, 0.3, 0.36, 0.3, 0.16]), 0.35))
    ops.append(("sub", E((0, -1.5, 0.05), (1.66, 2.1, 2.08)), 0.12))
    return ops


def hair_ops(H):
    """Wet hair hanging out of the hood on both sides of the face, down over the breast."""
    C = A(HEAD, H)
    P = lambda *q: C + HS * (HROT @ np.asarray(q, float))  # noqa: E731
    ops = []
    for s in (-1, 1):
        for j, (x, y, z, L, w) in enumerate(((1.0, -1.3, 0.9, 3.7, 0.3), (1.25, -1.15, 0.9, 5.2, 0.32), (1.42, -1.2, 0.2, 4.3, 0.33), (1.55, -0.95, 0.2, 5.0, 0.3))):
            p = P(s * x, y, z)
            e = np.array([s * (1.15 + 0.42 * j), -3.0 + 0.2 * j - 0.25 * (j % 2), 0]) + (0, 0, p[2] - L)
            ops.append(("add", Loft([(*p, 0.3, w * 0.8, w * 0.8), (*(p * 0.6 + e * 0.4 + (s * 0.18, -0.25, 0)), 0.33, w, w), (*(p * 0.25 + e * 0.75 + (-s * 0.12, -0.2, 0)), 0.33, w * 0.9, w * 0.9), (*e, config.fdm_pick(0.3, 0.5), 0.3, 0.3)], (1.0, 0, 0), n=14, blade=True), 0.03))
    for x, L in ((-0.65, 1.3), (-0.1, 0.9), (0.5, 1.5)):  # wisps over the forehead
        ops.append(("add", cord([P(x, -0.75, 1.9), P(x * 1.2, -1.28, 1.35), P(x * 1.7, -1.42, 1.6 - L * 0.7)], [config.fdm_pick(0.31, 0.45)] * 3), 0.05))
    return ops


def plaid(H, seed):
    """Hooded plaid over shoulders and back: folds fanning out from the neck, woven check, torn hem."""
    o, w = A((0, -0.7, 13.6), H), _n((0, 0.5, -1.0))
    u, v = np.array([1.0, 0, 0]), np.cross(w, (1.0, 0, 0))  # v points ahead
    if v[1] > 0:
        v = -v
    n1 = Noise3(0.8, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - o[0], Y - o[1], Z - o[2])
        t = X * w[0] + Y * w[1] + Z * w[2]
        a, b = X * u[0] + Y * u[1] + Z * u[2], X * v[0] + Y * v[1] + Z * v[2]
        q = np.clip(t, 0, 7.5)
        rx = np.interp(q, (0, 1.0, 2.2, 3.8, 7.5), (1.7, 2.7, 3.75, 4.1, 4.3))
        ry = np.where(b > 0, np.interp(q, (0, 1.0, 2.2, 3.8, 7.5), (1.3, 1.9, 2.2, 2.3, 2.4)), np.interp(q, (0, 1.0, 2.2, 3.8, 7.5), (1.7, 2.5, 3.0, 3.0, 2.7)))
        th = np.arctan2(a / rx, b / ry)  # 0 ahead, +-pi behind
        k = np.sqrt((a / rx) ** 2 + (b / ry) ** 2)
        r = np.hypot(a, b) + 1e-6
        rr = r / np.maximum(k, 1e-3)
        amp = np.interp(q, (0, 1.5, 4.0, 7.0), (0.05, 0.16, 0.36, 0.42))
        d = r - rr - amp * folds(th, 10, seed, 0.2) - 0.05 * n1(X, Y, Z)
        if not config.FDM:  # check: pairs of shallow lines both ways
            line = lambda c, p: np.exp(-(((c / p + 0.5) % 1 - 0.5) * p / 0.085) ** 2)  # noqa: E731
            g = np.maximum(np.maximum(line(t, 1.25), line(t + 0.34, 1.25)), np.maximum(line(th * 3.4, 1.25), line(th * 3.4 + 0.34, 1.25)))
            d = d + 0.1 * g * _smoothstep(1.6, 2.3, t + 1.2 * (np.abs(th) > 1.2))
        hem = 5.0 + 1.5 * _smoothstep(1.7, 3.1, np.abs(th)) - 0.9 * _smoothstep(1.0, 0.3, np.abs(th)) + 0.4 * np.sin(5 * th + 1) + 0.3 * np.sin(9 * th)
        return 0.8 * np.maximum(np.maximum(d, (t - hem) * 0.85), -t - 0.6)

    lo = np.array([-4.9, -5.0, 4.8 + H])
    return Func(fn, lo, np.array([4.9, 7.0, 14.8 + H]))


def skirt(H, seed):
    """Heavy skirt over the knees, spread on the rock in deep folds."""
    zs = (-0.5, 0.0, 0.5, 1.3, 2.3, 3.3, 4.4, 6.5)
    cy = (1.2, 1.2, 1.3, 1.5, 1.75, 2.4, 2.8, 2.6)
    ry = (4.95, 4.9, 4.65, 4.3, 3.95, 3.15, 2.4, 1.8)
    rx = (4.4, 4.35, 4.05, 3.65, 3.35, 3.0, 2.5, 2.1)
    z0 = H + BANK
    prof = [PchipInterpolator(zs, q) for q in (cy, rx, ry)]
    n1 = Noise3(0.9, seed + 3)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z - z0)
        c, a, b = (q(np.clip(Z, zs[0], zs[-1])) for q in prof)
        x, y = X, Y - c
        th = np.arctan2(x / a, -y / b)
        r = np.hypot(x, y) + 1e-6
        k = np.sqrt((x / a) ** 2 + (y / b) ** 2)
        amp = np.interp(Z, (0, 1.0, 3.0, 5.5), (0.55, 0.48, 0.32, 0.15))
        d = r - r / np.maximum(k, 1e-3) - amp * folds(th + 0.05 * Z * np.sin(3 * th), 12, seed, 0.12) - 0.05 * n1(X, Y, Z)
        d = d + 0.1 * np.exp(-((Z - 0.75 - 0.15 * np.sin(4 * th)) / 0.1) ** 2)  # stitched hem
        return 0.75 * np.maximum(np.maximum(d, Z - 6.4), -0.5 - Z)

    return Func(fn, (-5.0, -4.6, z0 - 0.5), (5.0, 7.0, z0 + 6.5))


class Sleeve(Prim):
    """Tapered sleeve from a to b with folds that wind round it, deepest toward b."""

    def __init__(self, a, b, ra, rb, amp, pitch, ph):
        self.a, self.b, self.ra, self.rb, self.amp, self.pitch, self.ph = a, b, ra, rb, amp, pitch, ph
        self.u, self.v, self.w = frame(b - a)
        self.L = float(np.linalg.norm(b - a))

    def bbox(self):
        m = max(self.ra, self.rb) + self.amp
        return np.minimum(self.a, self.b) - m, np.maximum(self.a, self.b) + m

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - self.a[0], Y - self.a[1], Z - self.a[2])
        x, y, z = (X * q[0] + Y * q[1] + Z * q[2] for q in (self.u, self.v, self.w))
        t = np.clip(z / self.L, 0, 1)
        g = np.arctan2(y, x)
        fold = _smoothstep(0.0, 0.3, z / self.L) * _smoothstep(1.0, 0.75, z / self.L) * np.sin(2 * math.pi * z / self.pitch + 1.7 * np.sin(g + self.ph) + 0.6 * np.sin(2 * g + z))
        r = self.ra + (self.rb - self.ra) * t + self.amp * (0.35 + 0.65 * t) * fold * (0.65 + 0.35 * np.sin(g * 2 + self.ph + 2 * z))
        return 0.8 * (np.sqrt(x * x + y * y + (z - t * self.L) ** 2) - r)


def arm_ops(H, s):
    sh, el, fi = A(SH[s], H), A(EL[s], H), A(FIST[s], H)
    d = _n(fi - el)
    wr = fi - d * 1.25
    cuff = el * 0.62 + wr * 0.38
    ops = [("add", Sleeve(sh, el, 1.45, 1.22, 0.24, 1.25, s), 0.4), ("add", Sphere(el, 1.15), 0.3),
           ("add", Sleeve(el, cuff, 1.15, 1.05, 0.17, 0.95, 2.0 + s), 0.25)]
    for q, r in ((0.0, 1.05), (-0.42, 1.12)):  # sleeve pushed up in rolls
        ops.append(("add", Torus(cuff + d * q, _n(d + (0, 0.15 * (q < 0), 0.1)), r - 0.12, 0.27), 0.1))
    u = _n(sh - el)
    side = np.cross(d, u)
    side = _n(side if side[0] * s > 0 else -side)
    for g, k in ((0.35, 0.95), (0.95, 1.05), (1.55, 0.95)):  # creases at the elbow
        m = _n(-u * math.cos(g) + d * -math.sin(g))
        ops.append(("add", cord([el + u * (0.9 * g) + side * 0.6 - d * 0.6, el + m * k * 0.3 + side * 1.06 + u * 0.4 * g, el + d * (1.7 - 0.5 * g) + side * 0.75], [0.14, 0.24, 0.14]), 0.22))
    # bony forearm with its two tendons
    ops.append(("add", tube([cuff - d * 0.4, cuff * 0.5 + wr * 0.5, wr, fi - d * 0.5], [0.8, 0.68, 0.52, 0.6]), 0.05))
    up = _n(np.array([0, 0, 1.0]) - d[2] * d)
    for g in (-0.5, 0.5):
        c = np.cross(d, up) * g
        ops.append(("add", cord([cuff + up * 0.6 + c, wr + up * 0.42 + c * 0.6, fi + up * 0.5 + c], [0.17, 0.17, 0.2]), 0.12))
    ops.append(("add", Sphere(wr + np.cross(d, up) * s * -0.42, 0.3), 0.15))
    return ops


def fist_ops(H, s):
    """Bony fist over the wrung cloth: knuckles on top, fingers down the front, thumb under."""
    p = A(FIST[s], H)
    w = _n(A(FIST[1], H) - A(FIST[-1], H))
    e = A(EL[s], H) - p
    n = _n(e - (e @ w) * w)
    b = np.cross(w, n)
    b = -b if b[2] < 0 else b
    M = np.stack([w, b, n], 1)
    ops = [("add", Ellipsoid(p + n * 0.72 + b * 0.25, (1.12, 0.72, 0.68), M), 0.2)]
    q = 0.98
    for i in range(4):
        c = p + w * (0.6 * (i - 1.5))
        pts = [c + (n * math.cos(t) + b * math.sin(t)) * q * k for t, k in zip(np.radians((30, 78, 130, 180, 222)), (1.0, 1.12, 1.03, 1.1, 0.95))]
        ops.append(("add", cord(pts, [0.33, 0.37, 0.29, 0.33, 0.27]), 0.04))
        ops.append(("add", Sphere(pts[1], 0.4), 0.06))  # knuckle
    c = p - w * s * 1.15  # thumb along the inside of the fist
    ops.append(("add", cord([p + n * 0.8 - b * 0.3 - w * s * 0.5, c + n * 0.35 - b * 0.75, c - n * 0.6 - b * 0.75], [0.4, 0.36, 0.3]), 0.08))
    return ops


def foot_ops(H, s):
    """Duck's foot behind the hem, sole up: heel, three long toes and the web scalloped between them."""
    R = rot_matrix(0, 0, s * -13)
    h = A((s * 1.75, 5.6, BANK + 1.05), H)
    P = lambda *q: h + R @ np.asarray(q, float)  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", tube([P(0, -1.4, 0.35), P(0, 0.0, 0.25), P(0, 0.9, -0.1)], [0.75, 0.68, 0.62]), 0.0), ("add", Sphere(P(0, -0.1, 0.55), 0.62), 0.25)]
    tips = [P(1.65 * math.sin(a) * 1.35, 0.8 + 2.5 * math.cos(a), -0.55) for a in (-0.62, 0.0, 0.62)]
    k = P(0, 0.7, -0.05)

    def web(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - h[0], Y - h[1], Z - h[2])
        x, y = X * R[0, 0] + Y * R[1, 0], X * R[0, 1] + Y * R[1, 1] - 0.7
        a, r = np.arctan2(x, y), np.hypot(x, y)
        lim = 2.6 - 0.45 * np.sin(np.clip(np.abs(a) / 0.72, 0, 1) * math.pi) ** 2
        z0 = 0.0 - 0.17 * r + 0.1 * np.cos(a * 2 * math.pi / 0.72)
        return 0.8 * np.maximum(np.maximum(r - lim, (np.abs(a) - 0.74) * r), np.maximum(Z - z0 - 0.12, -1.3 - Z))

    ops.append(("add", Func(web, h + (-2.4, -0.2, -1.4), h + (2.4, 3.6, 0.3)), 0.1))
    for t in tips:
        m = (k + t) / 2
        ops.append(("add", tube([k, m + (0, 0, 0.18), t], [0.42, 0.33, 0.3]), 0.06))
        ops.append(("add", Sphere(m + (0, 0, 0.2), 0.37), 0.08))
        ops.append(("add", tube([t, t + _n(t - k) * 0.55 - (0, 0, 0.1)], [0.3, fp(0.3, 0.5)]), 0.03))
    return ops


def shroud_ops(H):
    """The shroud: a rope of wrung linen between the fists, one end bunched, the other falling into the stream."""
    a, b = A(FIST[-1], H), A(FIST[1], H)
    w = _n(b - a)
    fp = config.fdm_pick
    pts = [a - w * 1.5, a, (a + b) / 2 - (0, 0, 0.35), b, b + w * 1.3]
    core = Loft([(*p, 0.55, 0.55, 0.55) for p in pts], (0, 0, 1), n=24)
    ops = [("add", core, 0.0)]
    n = 90
    for ph in range(3):  # three strands of twist, tight in the middle
        rows = []
        for q in np.linspace(0, 1, n):
            c, _T, U, S, _r = core.at(q)
            g = 2 * math.pi * (ph / 3 + 1.55 * q)
            bulge = 0.4 + 0.06 * math.cos(2 * math.pi * q)
            rows.append((*(c + (U * math.cos(g) + S * math.sin(g)) * bulge), 0.42, 0.42, 0.42))
        ops.append(("add", Loft(rows[::3], None, n=n), 0.05))
    # bunched end past the right fist
    e = a - w * 1.35
    for i, (dx, dy, L) in enumerate(((-0.5, -0.45, 2.6), (-0.95, 0.05, 3.3), (-0.45, 0.45, 2.5), (-0.15, -0.05, 2.0))):
        ops.append(("add", tube([e, e + (dx * 0.9, dy * 0.6, -0.5), e + (dx * 1.1, dy * 1.2, -0.55 * L), e + (dx * 0.9, dy * 1.5, -L)], [0.55, 0.52, 0.52, 0.4]), 0.14))
    # pleats from the left fist down into the water, then away on the current
    e = b + w * 1.2
    for i in range(6):
        t = (i - 2.5) / 2.5
        f0 = np.array([e[0] + 0.4 + 0.55 * t, e[1] - 0.25 * t, e[2] - 0.8])
        f1 = np.array([e[0] + 0.45 + 0.95 * t, e[1] - 0.75 - 0.5 * t + 0.45 * (i % 2), H + 4.4])
        f2 = np.array([e[0] + 0.1 + 1.35 * t, e[1] - 1.1 - 0.75 * t + 0.6 * (i % 2), H + 1.55])
        ln = 3.2 + 1.2 * math.sin(1.3 * i)
        f3 = f2 + (-0.9, -0.55 - 0.1 * t, -0.55)
        f4 = f3 + (-ln * 0.6, -0.35 - 0.3 * t, -0.1)
        f5 = f3 + (-ln, 0.1 - 0.35 * t, -0.35)
        ops.append(("add", Loft([(*p, r, r, r) for p, r in zip((e, f0, f1, f2, f3, f4, f5), (0.55, 0.46, 0.46, 0.5, 0.5, 0.46, 0.35))], None, n=26, cap=1.0), 0.1))
    # water wrung out of it
    m = (a + b) / 2 - (0, 0, 0.9)
    z = np.linspace(m[2], H + 0.8, 9)
    r = fp(0.33, 0.53)
    ops.append(("add", Loft([(m[0] + 0.05 * math.sin(3 * i), -6.0 * i / 8 + m[1] * (1 - i / 8), q, *([r * (1 + 0.3 * (i % 2) + (0.6 if i in (0, 8) else 0))] * 3)) for i, q in enumerate(z)], None, n=33, cap=1.0), 0.15))
    for i in range(8):  # splash
        g = 2 * math.pi * i / 8 + 0.2
        o = np.array([math.cos(g), math.sin(g), 0])
        q = np.array([m[0], -6.0, H + 0.8]) + o * 0.55
        ops.append(("add", tube([q, q + o * 0.3 + (0, 0, 0.55), q + o * 0.7 + (0, 0, 0.75 + 0.25 * (i % 2))], [0.42, 0.34, 0.33]), 0.15))
    return ops


def build(seed=1745):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.2, -R - 0.2, H - 0.8), (R + 0.2, R + 0.2, H + 18.6), config.vox(0.08))
    X, Y, Z = f.grid()
    bank, stones = rocks(H)
    f.apply_ops([bank])
    f.d = np.maximum(f.d, -(Y + 3.9 + 0.3 * np.sin(X * 0.9) + 0.25 * np.sin(Z * 5.0) - 0.02 * X * X)).astype(np.float32)  # water's edge
    f.apply_ops(stones)
    edge = np.hypot(X, Y) - (R_top - 0.8) + 0.35 * Noise3(1.3, seed + 9)(X, Y, Z * 1.6)
    f.d = np.maximum(f.d, edge).astype(np.float32)
    water(f, H, seed)
    shirt(f, H)
    f.apply_ops(rush_ops(H) + tub_ops(H) + beetle_ops(H))
    new = lambda: Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)  # noqa: E731
    g = new()  # clothes
    g.add(skirt(H, seed))
    for s in (-1, 1):
        g.apply_ops(arm_ops(H, s))
    g.add(Ellipsoid(A((0, 1.4, 11.0), H), (2.6, 2.3, 3.0), rot_matrix(28, 0, 0)), 0.3)
    g.add(Loft([(*A((0, 2.65, 7.4), H), 1.9, 1.6, 1.7), (*A((0, 2.6, 8.8), H), 2.0, 1.6, 1.8), (*A((0, 2.0, 10.4), H), 2.2, 1.7, 1.9)], (0, -1.0, 0), n=10), 0.3)  # waist
    c = new()
    c.apply_ops(hood_ops(H))
    if not config.FDM:  # the check of the plaid carries on over the hood
        x, y, z = (a - b for a, b in zip((X, Y, Z), A(HEAD, H)))
        x, y, z = (x * HROT[0, i] + y * HROT[1, i] + z * HROT[2, i] for i in range(3))
        line = lambda q, p: np.exp(-(((q / p + 0.5) % 1 - 0.5) * p / 0.085) ** 2)  # noqa: E731
        q = np.arctan2(x, z + 1.5) * 3.2
        m = (np.abs(c.d) < 0.4) & (y > -0.95) & (z > -1.7)
        gr = np.maximum(np.maximum(line(y, 1.25), line(y + 0.34, 1.25)), np.maximum(line(q, 1.25), line(q + 0.34, 1.25)))
        c.d[m] += (0.1 * gr[m]).astype(np.float32)
    c.add(plaid(H, seed), 0.35)
    g.d = np.minimum(g.d, c.d)
    del c
    b = new()
    b.apply_ops(head_ops(H))
    g.d = np.minimum(g.d, b.d)
    del b
    g.apply_ops(hair_ops(H) + foot_ops(H, -1) + foot_ops(H, 1))
    g.apply_ops(shroud_ops(H))
    g.apply_ops(fist_ops(H, -1) + fist_ops(H, 1))
    f.d = np.minimum(f.d, g.d)
    del g
    if config.FDM:
        f.d -= 0.09  # thicker all over
    r = np.hypot(X, Y)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(r - np.where(Z < H + 2.0, R_top - 0.2, R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[np.abs(f.d) < 1e-3] = 1e-3  # no surface exactly through a grid point
    TOP = float(HEAD[2] + 2.75 * HS)
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.008)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = no_specks(base + m, n=200)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Top of the hood above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bean_nighe.py",
#  "items": [
#   {"id": "detail:bean_nighe", "name": "Bean-nighe", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/bean_nighe.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["water"],
#     "features": ["hood", "hooked nose", "lank hair", "single tooth", "stream", "webbed feet"],
#     "gear": ["hooded plaid", "shirt", "shroud", "wash tub", "washing beetle"],
#     "origin": ["scottish"],
#     "pose": ["kneeling at a stream, wringing a shroud"],
#     "race": ["bean-nighe"],
#     "role": ["omen"]}}
#  ]}
# ///
