"""Pegasus, Large, 50 mm base: the winged horse of Greek myth on Mount Helicon, rearing over the spring its hoof has
just struck from the rock. The Hippocrene, the "horse's spring" of the Muses, leaps after the striking hoof.

Detail pass: sculpted from scratch (it was the Horse kit at a trot with the Griffon's small wings, on a bare base).
- Body: rearing on bent hind legs, neck arched, head turned and tucked, mouth open; shoulder, forearm, barrel,
  quarter and gaskin muscles, tendons and hocks, feathered fetlocks, hooves with coronets.
- Wings: full-sized and raised, on a muscled arm that grows out of the shoulder; slotted primaries, secondaries,
  three rows of coverts on both faces and small feathers rolled over the leading edge.
- Mane and tail: wind-blown locks. The tail falls to the rock behind and braces the figure.
- Base: ledged rock split by the blow, a crescent hoofprint, the water surging up to the right forehoof out of a
  double splash crown in a rippled pool, and the Muses' lyre with a sprig of laurel.

Engraved HP 59 (SRD 5.1 Pegasus).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import label

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise2, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.thunderbird import _feather, _limb, _shard
from detailed.undead import Tube, spline

META = {"name": "Pegasus", "diam": 50.0, "size": "L", "height": 44.0, "color": (236, 234, 228)}
TAGS = {"category": "monster", "race": "pegasus", "creature_type": "celestial", "role": "mount",
        "weapons": ["hooves"], "gear": [], "armor": "none",
        "features": ["feathered wings", "flowing mane", "horse", "spring", "lyre"],
        "pose": "rearing over a spring, wings raised"}
HEAD_TOP = None
LEDGE = 3.0  # height of the rock under the hind hooves


# ---------------------------------------------------------------- wings
# stations along the left arm: shoulder, elbow, wrist, end of the hand, relative to the rock ledge
W_P = np.array([(2.6, -2.6, 28.6), (7.4, 1.4, 32.6), (12.0, -0.6, 39.6), (15.2, 1.8, 45.0)])
W_S = np.array([0.0, 0.30, 0.64, 1.0])
D_S = np.array([0.0, 0.16, 0.30, 0.48, 0.64, 0.80, 0.92, 1.0])
D_V = np.array([(0.30, 0.80, -0.52), (0.42, 0.80, -0.42), (0.55, 0.78, -0.30), (0.68, 0.72, -0.10), (0.72, 0.66, 0.20),
                (0.62, 0.55, 0.56), (0.48, 0.42, 0.77), (0.34, 0.28, 0.90)])
D_L = np.array([6.5, 8.0, 9.4, 10.2, 10.8, 11.6, 11.8, 11.0])
R_SX = np.array([0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0])
R_V = np.array([2.3, 1.85, 1.3, 1.45, 1.15, 0.9, 0.55])


def _wing(f, sx, g, rng):
    """One raised wing. The feathers of both faces are laid on a blade that runs back and out from the arm."""
    turn = rot_matrix(0, 0, 0) if sx > 0 else rot_matrix(0, 5, -4)  # the wings are not a mirrored pair
    M = np.array([sx, 1.0, 1.0])
    root = W_P[0]
    line = np.array(spline(list(W_P), 12))
    ls = np.interp(np.linspace(0, 1, len(line)), [0, 1 / 3, 2 / 3, 1], W_S)
    at = lambda T, s, S: np.array([np.interp(s, S, T[:, i]) for i in range(3)])  # noqa: E731

    def frame_at(s):
        p = root + turn @ (at(line, s, ls) - root)
        N = _n((1 - s) * np.array([0.72, -0.62, -0.30]) + s * np.array([0.52, -0.84, 0.02]))  # outer (ventral) face
        d = at(D_V, s, D_S)
        d = _n(d - N * float(d @ N))
        return (p + (0, 0, g)) * M, (turn @ d) * M, (turn @ N) * M, float(np.interp(s, D_S, D_L))
    fine = np.linspace(0, 1, 60)
    ops = [("add", Tube([frame_at(s)[0] for s in fine], np.interp(fine, R_SX, R_V), exact=True), 0.7)]
    t = config.fdm_pick(0.42, 0.76)
    for i, s in enumerate(list(np.linspace(0.05, 0.62, 15)) + list(np.linspace(0.66, 1.0, 10))):
        p, d, N, L = frame_at(s)
        prim = i >= 15
        L *= 1 + rng.uniform(-0.03, 0.03)
        side = np.cross(d, N) * sx
        ops.append(("add", _feather(p, d, N + side * 0.16, L, 1.02 if prim else 1.14, t, lift=0.9 if prim else 0.5,
                                    sweep=(-0.5 if prim else 0.25) * sx, barbs=0.13, point=3.2 if prim else 6.0), 0.03))
    for face in (1, -1):
        for frac, off, n, w in ((0.54, 0.42, 22, 1.0), (0.36, 0.74, 24, 0.88), (0.21, 1.0, 26, 0.78)):
            for j in range(n):
                s = 0.03 + 0.95 * (j + 0.5 * (n == 24)) / n
                p, d, N, L = frame_at(s)
                k = float(np.interp(s, [0, 0.8, 1.0], [1.0, 1.0, 0.72]))
                side = np.cross(d, N) * sx
                ops.append(("add", _feather(p + N * face * off * k - d * 0.15, d - N * face * 0.05, N * face + side * 0.14 * face,
                                            L * frac * k * rng.uniform(0.94, 1.06), w * (0.8 + 0.2 * k), config.fdm_pick(0.36, 0.52),
                                            lift=0.12, barbs=0.09, point=5.0), 0.04))
        for j in range(30):  # marginal coverts rolling over the leading edge
            s = 0.02 + 0.96 * j / 30
            p, d, N, L = frame_at(s)
            r = float(np.interp(s, R_SX, R_V))
            for u, l_ in ((0.93, 1.6), (0.62, 1.7), (0.2, 1.8), (-0.25, 1.8)):
                o = _n(N * face * math.sqrt(1 - u * u) - d * u)
                ops.append(("add", _feather(p + o * (r + 0.02) - d * 0.3, d + o * 0.12, o, l_, 0.78, config.fdm_pick(0.32, 0.55), lift=config.fdm_pick(0.1, 0.0), barbs=0.06, point=3.5), 0.03))
    f.apply_ops(ops)


# ---------------------------------------------------------------- horse
def _hoof(sole, ax, front, r):
    """Hoof with its sole centre at `sole`; ax points up the pastern, front to the toe."""
    ax = _n(ax)
    front = _n(front - ax * float(front @ ax))
    M = np.stack([np.cross(front, ax), front, ax], 1)

    def fn(X, Y, Z):
        dx, dy, dz = X - sole[0], Y - sole[1], Z - sole[2]
        x, y, z = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        q = np.clip(z / (1.75 * r), 0, 1)
        y = y + 0.42 * r * q  # the wall slopes back from the toe
        rad = r * (1.18 - 0.32 * q) + 0.09 * r * np.clip(1 - np.abs(q - 0.93) / 0.12, 0, 1)
        return smax(np.sqrt(x * x + (y * 0.94) ** 2) - rad, np.maximum(-z, z - 1.75 * r), 0.16) * 0.9
    return Func(fn, sole - 2.2 * r, sole + 2.2 * r), M


def _horse(f, g):
    """The horse without its hair. Returns the points the hair hangs from."""
    fp = config.fdm_pick
    S = lambda x, y, z: np.array([x, y, g + z], float)  # noqa: E731
    ops = []
    E = lambda c, r, R=None, k=1.0: ops.append(("add", Ellipsoid(c, r, R), k))  # noqa: E731
    hip, sh = S(0, 5.6, 16.4), S(0, -4.2, 26.8)
    ax = _n(sh - hip)
    X_ = np.array([1.0, 0, 0])
    dor = np.cross(X_, ax)
    dor = dor if dor[2] > 0 else -dor
    BM = np.stack([X_, dor, ax], 1)
    mid = (hip + sh) / 2
    B = lambda x, d, a: mid + X_ * x + dor * d + ax * a  # noqa: E731  body coordinates: side, toward the back, toward the head
    # ---- trunk
    E(B(0, -0.1, 0.8), (4.35, 4.7, 7.6), BM, 0)
    E(B(0, -0.5, 6.0), (3.9, 4.9, 4.4), BM, 1.6)  # chest
    E(B(0, 0.5, -6.0), (4.3, 4.5, 4.9), BM, 1.6)  # quarters
    E(B(0, 3.6, -7.0), (2.9, 1.7, 3.4), BM, 1.0)  # croup
    E(B(0, 4.0, 5.2), (1.7, 1.7, 3.8), BM, 1.4)  # withers
    for sx in (-1, 1):
        E(B(sx * 1.35, -2.2, 8.6), (1.75, 3.0, 1.9), BM, 0.8)  # breast, parted down the middle
        ops.append(("add", _limb([B(sx * 2.0, 3.4, 5.0), B(sx * 3.5, 0.6, 6.6), B(sx * 3.0, -2.6, 8.4)], [1.4, 1.9, 1.5]), 0.7))  # shoulder blade
        E(B(sx * 3.3, -2.4, 5.4), (1.35, 2.5, 1.9), BM @ rot_matrix(0, 0, 0), 0.6)  # triceps
        E(B(sx * 2.6, 2.4, -2.6), (1.5, 1.7, 3.6), BM, 0.9)  # loin
        E(B(sx * 3.5, 1.4, -5.6), (1.6, 2.4, 2.6), BM, 0.7)  # gluteal
    for sx in (-1, 1):  # a trace of ribs behind the girth
        for a in (2.4, 1.0, -0.4, -1.8):
            ops.append(("sub", _limb([B(sx * 4.45, 1.6, a), B(sx * 4.75, -0.6, a - 0.3), B(sx * 4.2, -2.8, a - 1.0)], [0.22, 0.3, 0.2]), 0.5))
    # ---- hind legs: both planted, the right one half a step ahead
    hooves = []
    for sx, dy in ((1, 0.9), (-1, -0.9)):
        x = sx * 2.9
        hj, st, hk = S(x * 1.0, 5.6, 16.0), S(sx * 3.5, 2.3 + dy * 0.4, 12.6), S(x, 7.6 + dy, 7.9)
        fl, so = S(x, 6.0 + dy, 2.5), S(x, 5.0 + dy, 0.0)
        ops += [("add", _limb([hj, (hj + st) / 2 + (sx * 0.3, 0.6, 0), st], [3.4, 2.7, 1.65]), 1.1),  # thigh
                ("add", _limb([st + (0, 0.2, 0.3), S(sx * 3.0, 0.4, 15.6), S(sx * 2.4, -1.0, 18.6)], [1.3, 1.2, 1.0]), 1.3),  # fold of the flank
                ("add", _limb([hj + (0, 2.0, -0.4), S(x, 7.2, 12.6), S(x, 6.6 + dy * 0.7, 9.8)], [2.2, 1.8, 0.95]), 0.6),  # hamstrings
                ("add", _limb([st, st * 0.6 + hk * 0.4, hk], [1.6, 1.6, 0.95]), 0.6),  # gaskin
                ("add", _limb([S(x, 7.0 + dy * 0.7, 10.6), hk + (0, 1.05, 0.55)], [0.7, 0.62]), 0.25),  # Achilles tendon
                ("add", Ellipsoid(hk + (0, 0.25, 0.1), (1.0, 1.3, 1.2)), 0.3),
                ("add", _limb([hk, fl], [0.86, 0.72]), 0.3),
                ("add", _limb([hk + (0, 0.9, -0.6), fl + (0, 0.7, 0.6)], [0.45, 0.42]), 0.15),  # flexor tendon
                ("add", Sphere(fl, 0.98), 0.25), ("add", _limb([fl, so + (0, 0.35, 1.3)], [0.82, 0.86]), 0.2)]
        hf, _ = _hoof(so, np.array([0, 0, 1.0]), np.array([0, -1.0, 0]), 1.25)
        hooves.append((hf, fl, np.array([0, 0.15, -1.0])))
        E(st + (sx * 0.1, -0.5, 0.2), (0.95, 0.9, 1.2), None, 0.6)  # kneecap
    # ---- forelegs: left folded, right striking down at the spring
    legs = {1: ((2.6, -13.4, 26.8), (2.5, -12.3, 22.0), (2.5, -10.7, 20.3), (0, -0.55, -0.85)),
            -1: ((-2.6, -13.2, 22.6), (-2.5, -15.7, 18.6), (-2.4, -16.4, 16.1), (0, -1, 0.1))}
    for sx, (kn, fl, so, fr) in legs.items():
        el, kn, fl, so = B(sx * 2.7, -4.2, 5.4), S(*kn), S(*fl), S(*so)
        d = _n(kn - el)
        out = np.array([sx * 1.0, 0, 0])
        ops += [("add", _limb([el, el + (kn - el) * 0.35, kn], [1.75, 1.6, 0.98]), 0.7),  # forearm
                ("add", _limb([el + out * 0.5, el + (kn - el) * 0.4 + out * 0.45, el + (kn - el) * 0.8], [0.9, 0.95, 0.6]), 0.3),  # extensor
                ("add", Ellipsoid(kn, (1.02, 1.08, 1.12)), 0.25), ("add", _limb([kn, fl], [0.82, 0.7]), 0.25),
                ("add", Sphere(fl, 0.95), 0.25), ("add", _limb([fl, fl + (so - fl) * 0.45], [0.8, 0.86]), 0.2)]
        back = -np.cross(X_, _n(fl - kn))
        back = back if float(back @ d) < 0 else -back
        ops.append(("add", _limb([kn + back * 0.7 + (fl - kn) * 0.12, fl + back * 0.65 - (fl - kn) * 0.1], [0.42, 0.42]), 0.15))
        hf, _ = _hoof(so, fl - so, np.array(fr, float), 1.2)
        hooves.append((hf, fl, _n(so - fl)))
    # ---- neck, arched and turning to its left
    poll = S(1.0, -9.6, 39.2)
    crest = [B(0, 4.6, 6.0), S(0.0, -4.6, 34.2), S(0.4, -6.2, 38.0), poll + (0, 1.0, 1.0)]
    under = [B(0, -2.4, 9.0), S(0.0, -10.4, 30.6), S(0.5, -10.6, 34.0), poll + (0.1, -0.9, -2.8)]
    C, U = np.array(spline(crest, 7)), np.array(spline(under, 7))
    tt = np.linspace(0, 1, len(C))
    for i in range(0, len(C), 2):
        c, a = (C[i] + U[i]) / 2, C[i] - U[i]
        r = np.linalg.norm(a) / 2
        a = _n(a)
        E(c, (2.5 - 0.95 * tt[i], r, 1.9), np.stack([_n(np.cross(a, np.cross(X_, a))), a, _n(np.cross(X_, a))], 1), 0.9)
    for sx in (-1, 1):  # the strap muscle down the side of the neck
        ops.append(("add", _limb([poll + (sx * 1.1, 0.4, -1.8), S(sx * 1.6 + 0.3, -8.6, 33.8), S(sx * 1.9, -8.8, 30.0), B(sx * 1.6, -1.6, 9.4)], [0.8, 0.85, 0.95, 0.9]), 0.45))
    # ---- head
    L = 9.0
    fwd = _n(np.array([0.32, -0.62, -0.74]))
    side = _n(np.cross(fwd, (0, 0, 1.0)))
    side = side if side[0] > 0 else -side
    up = np.cross(fwd, side)
    up = up if up[1] < 0 or up[2] > 0 else -up
    hR = np.stack([side, -fwd, up], 1)
    P = lambda t, x=0.0, z=0.0: poll + fwd * L * t + side * x + up * z  # noqa: E731
    jaw = rot_matrix(7, 0, 0)  # the lower jaw drops about the cheek
    J = lambda t, x=0.0, z=0.0: P(0.2, 0, -1.2) + hR @ (jaw @ np.array([x, -(t - 0.2) * L, z + 1.2]))  # noqa: E731
    E(P(0.12, 0, 0.0), (1.75, 1.95, 1.65), hR, 0.7)
    ops += [("add", _limb([P(0.12, 0, 0.55), P(0.45, 0, 0.55), P(0.74, 0, 0.18), P(0.92, 0, -0.05)], [1.55, 1.3, 1.12, 1.12]), 0.5),
            ("add", _limb([J(0.3, 0, -1.6), J(0.6, 0, -1.4), J(0.86, 0, -1.2)], [1.25, 0.95, 0.82]), 0.35),
            ("add", Ellipsoid(J(0.92, 0, -1.2), (0.92, 0.85, 0.76), hR), 0.2),
            ("add", _limb([P(0.3, 0, -0.6), P(0.6, 0, -0.75)], [1.2, 0.72]), 0.3)]  # the mouth ends in front of the cheek
    for sx in (-1, 1):
        ops += [("add", Ellipsoid(P(0.25, sx * 0.95, -1.05), (0.85, 1.9, 1.75), hR), 0.3),  # cheek
                ("add", _limb([P(0.28, sx * 1.25, 0.05), P(0.55, sx * 0.98, -0.1)], [0.42, 0.28]), 0.2),  # facial crest
                ("add", _limb([P(0.13, sx * 1.35, 1.15), P(0.21, sx * 1.5, 1.2), P(0.31, sx * 1.35, 0.85)], [0.38, 0.4, 0.3]), 0.15),  # brow
                ("add", Ellipsoid(P(0.225, sx * 1.56, 0.42), (0.46, 0.64, 0.52), hR), 0.05),  # eye
                ("add", Ellipsoid(P(0.9, sx * 0.62, 0.2), (0.55, 0.75, 0.7), hR), 0.2),
                ("sub", Ellipsoid(P(0.92, sx * 1.12, 0.3), (0.36, 0.42, 0.34), hR @ rot_matrix(25, 0, 0)), 0.1)]  # nostril
        er = hR @ rot_matrix(-34, sx * 12, sx * 24)  # ears pricked and cupped
        ec, t = P(-0.13, sx * 1.0, 2.1), fp(0.46, 0.62)
        ops += [("add", Ellipsoid(ec, (0.78, t, 1.9), er), 0.25),
                ("sub", Ellipsoid(ec + er @ np.array([0, -t, 0.15]), (0.42, t * 0.75, 1.15), er), 0.08)]
    f.apply_ops(ops)
    for hf, _, _ in hooves:
        f.add(hf, k=0.06)
    return {"poll": poll, "P": P, "up": up, "side": side, "fwd": fwd, "crest": C, "hooves": hooves, "B": B, "strike": S(*legs[-1][2])}


def _lock(pts, r, tip=0.3, belly=0.25, n=6):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    t = np.linspace(0, 1, len(Q))
    rr = np.maximum(r * (0.85 + belly * np.sin(math.pi * t)) * (1 - t ** 3) + tip * t ** 3, config.fdm_pick(0.31, 0.5))
    return Tube(Q, rr, exact=True)


def _hair(f, info, g, rng):
    crest, poll, P, up, side, fwd = (info[k] for k in ("crest", "poll", "P", "up", "side", "fwd"))
    # ---- mane: locks rise off the crest and stream back and to either side
    n = len(crest)
    for j in range(22):
        t = j / 21
        q = t * (n - 1)
        i = min(int(q), n - 2)
        root = crest[i] + (crest[i + 1] - crest[i]) * (q - i)
        T = _n(crest[i + 1] - crest[i])
        out = _n(np.cross((1.0, 0, 0), T))
        out = out if out[1] > 0 else -out
        for m, sx in enumerate((-1, 0, 1)):
            ln = (4.4 + 2.8 * math.sin(math.pi * (0.15 + 0.7 * t))) * rng.uniform(0.85, 1.12) * (1.12 if sx == 0 else 0.95)
            w = rng.uniform(0.35, 0.8) * (1 if (j + m) % 2 else -1)
            flow = _n(np.array([sx * 0.38, 1.0, -0.42 + 0.35 * t]))
            wav = _n(np.cross(flow, (1.0, 0, 0)))
            a = root + (sx * 0.55, 0, 0) - out * 0.5
            f.add(_lock([a, a + out * 1.3 + flow * 0.5, a + out * 1.5 + flow * ln * 0.45 + wav * w,
                         a + out * 1.2 + flow * ln * 0.75 - wav * w * 0.8, a + out * 1.3 + flow * ln + wav * w * 0.9], 0.62), k=0.14)
    for j, x in enumerate((-0.8, -0.3, 0.3, 0.8)):  # forelock blown back between the ears and over the brow
        a = P(-0.02, x * 0.8, 1.5)
        f.add(_lock([a, P(0.1, x, 2.2), P(0.24, x * 1.3, 1.9), P(0.36 + 0.05 * (j % 2), x * 1.5 + 0.2, 2.0)], 0.52), k=0.15)
    # ---- tail: carried high, then falling in a long plume to the rock
    dock = info["B"](0, 3.2, -10.0)
    for j in range(26):
        a = 2 * math.pi * j * 0.382
        r = math.sqrt((j + 0.5) / 26)
        u, v = r * math.cos(a), r * math.sin(a)  # place in the plume's section
        w = 0.5 * math.sin(2.1 * j)
        L = rng.uniform(0.9, 1.0) if j % 4 else 1.0
        pts = [dock + (u * 0.5, -0.8, v * 0.5), dock + (u * 0.9, 1.7, 1.2 + v * 0.8), dock + (u * 1.7 + 0.2, 4.6 + v * 1.3, 0.0 + v * 0.7),
               dock + (u * 2.4 + 0.9 + w, 6.4 + v * 1.9, -4.4), dock + (u * 2.4 + 0.4 - w, 6.0 + v * 2.0, -9.0),
               dock + (u * 2.5 + 1.2 + w, 5.6 + v * 1.8, -13.6 * L), dock + (u * 3.0 + 2.6, 6.4 + v * 2.0, -19.6 * L)]
        f.add(_lock(pts, 0.8, belly=0.3, n=10), k=0.16)
    f.add(_limb([dock + (0, 1.5, 0.8), dock + (0.2, 4.6, -0.4), dock + (0.9, 6.4, -4.4), dock + (0.5, 6.0, -9.0), dock + (1.4, 5.8, -14.0), dock + (2.4, 6.3, -18.6)],
                [1.0, 1.5, 1.9, 1.9, 1.7, 1.5]), k=0.2)  # solid core, so no hollows are sealed between the locks
    # ---- feathering at the fetlocks
    for _, fl, dn in info["hooves"]:
        s_ = np.array([1.0, 0, 0])
        bk = _n(np.cross(s_, dn))
        bk = bk if bk[1] > 0 else -bk
        for j in range(7):
            a = math.radians(-96 + 32 * j)
            o = bk * math.cos(a) + s_ * math.sin(a)
            f.add(_lock([fl + o * 0.55 - dn * 0.6, fl + o * 0.95 + dn * 0.4, fl + o * 1.12 + dn * (1.35 + 0.3 * (j % 2))], 0.44, n=4), k=0.14)


# ---------------------------------------------------------------- the spring on Helicon
SPRING = np.array([-1.6, -12.6])


def _rock(f, H, seed):
    rng = np.random.default_rng(seed)
    for i, (x, y, r, h, lx, ly) in enumerate((
            (0.0, 6.4, 6.6, LEDGE + 0.2, 0, 0), (7.6, 9.2, 4.0, 2.6, -5, 8), (-7.6, 8.4, 4.2, 3.4, -4, -7), (0.5, 14.6, 5.0, 2.4, -6, 0), (-3.4, 0.4, 3.6, 2.4, 5, -4),
            (4.0, -0.4, 3.6, 2.0, 6, 5), (-5.6, -9.6, 2.6, 4.2, -5, -12), (2.6, -9.4, 2.4, 3.4, -6, 12), (-1.6, -8.2, 2.4, 4.4, -8, 0), (-13.4, 4.4, 2.8, 2.0, 2, -10), (13.6, 5.0, 2.6, 1.6, 0, 10), (15.6, -1.4, 2.5, 3.6, 4, 0))):
        f.add(_shard((x, y), H, r, h, (lx, ly), seed + 7 * i, sides=5 + i % 3, slope=0.02 if i == 0 else 0.22), k=0.08)
    f.add(_shard((-13.0, -4.2), H, 4.0, 2.3, (0, 0), seed + 91, sides=7, slope=0.02), k=0.05)
    top = f.surface_point((-13.0, -4.2, H - 0.3), (0, 0, 1), t_max=6)[2]

    def shoe(X, Y, Z):  # the print of a hoof: a crescent sunk in the slab, open behind
        x, y = X + 13.0, Y + 4.4
        a = np.arctan2(np.abs(x), -y)
        ring = np.abs(np.hypot(x, y * 0.9) - 1.75) - (0.62 - 0.22 * np.clip(a / 2.4, 0, 1))
        return smax(smax(ring, (a - 2.35) * 1.6, 0.2), (top - 0.75) - Z, 0.1) * 0.85
    f.sub(Func(shoe, (-16.0, -7.4, top - 1.0), (-10.0, -1.4, top + 1.0)), k=0.12)
    for _ in range(18):
        a, rr = rng.uniform(-0.3, math.pi + 0.3), rng.uniform(13.5, 21.5)
        s = rng.uniform(0.5, 1.2)
        f.add(_shard((rr * math.cos(a), rr * math.sin(a)), H - 0.1, s, s * rng.uniform(0.8, 1.2), rng.uniform(-14, 14, 2), int(rng.integers(1e6)), sides=5), k=0.05)


def _water(f, H, R_top, hoof, rng, seed):
    fp = config.fdm_pick
    n2 = Noise2(3.4, seed)
    c = SPRING

    def pool(X, Y, Z):  # rippled sheet round the spring, running out to the front rim
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        r = np.hypot(X - c[0], Y - c[1])
        edge = np.hypot((X - 0.5) * 0.80, Y + 15.0) - 11.6 + 1.3 * n2(X, Y)
        top = H + 0.75 + 0.2 * np.sin(2.5 * r) * np.clip(1.25 - r / 16, 0.25, 1) + 0.05 * n2(X * 2, Y * 2)
        return smax(smax(Z - top, edge * 0.8, 0.5), np.hypot(X, Y) - (R_top - 0.25), 0.3) * 0.85
    f.add(Func(pool, (-20, -24, H - 1), (20, 0, H + 1.4)), k=0.12)
    a, b = np.array([c[0], c[1], H + 0.2]), hoof + (0.0, 0.1, 0.3)
    w = b - a
    span = float(w[2])

    def surge(X, Y, Z):  # one body of water, wide where it breaks out, drawn thin, swelling under the hoof
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        t = np.clip((Z - a[2]) / span, 0, 1)
        x, y = X - a[0] - w[0] * t ** 1.4, Y - a[1] - w[1] * t ** 1.4
        r, an = np.hypot(x, y), np.arctan2(y, x)
        rad = 1.15 + 2.9 * (1 - t) ** 3.2 + 0.55 * np.clip((t - 0.7) / 0.3, 0, 1) ** 2
        flute = np.abs(np.sin(2.5 * an + 5.0 * t + 0.6 * np.sin(2 * an + 9 * t)))  # sharp furrows between rounded cords
        return smax(r - rad * (0.76 + 0.34 * flute ** 0.7), np.maximum(a[2] - 1 - Z, Z - b[2]), 0.3) * 0.7
    f.add(Func(surge, (a[0] - 5, b[1] - 3, H - 0.5), (a[0] + 5, a[1] + 5, b[2] + 0.3)), k=0.35)
    th = fp(0.36, 0.66)

    def crown(o, r0, flare, hgt, n, ph, amp):
        """A sheet of water thrown up and out in a ring: flaring wall, lobed rim, a drop on every point."""
        lobe = lambda an: 0.5 + 0.5 * np.cos(n * an + ph + 0.5 * np.sin(2 * an + ph))  # noqa: E731
        rim = lambda an: hgt * (1 + 0.16 * np.sin(an + ph)) + amp * lobe(an) ** 1.6  # noqa: E731

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            x, y, z = X - o[0], Y - o[1], Z - o[2]
            an = np.arctan2(y, x)
            q = np.clip(z / hgt, 0, 2)
            wall = np.abs(np.hypot(x, y) - (r0 + flare * q ** 1.5) - 0.12 * np.cos(n * an + ph)) * 0.8 - th * (1.35 - 0.3 * np.minimum(q, 1))
            return smax(wall, np.maximum(-z - 0.6, z - rim(an)), 0.3) * 0.8
        e = r0 + flare * 2.9 + 1
        f.add(Func(fn, o - (e, e, 0.6), o + (e, e, (hgt + amp) * 1.2 + 0.3)), k=0.3)
        for an in np.linspace(0, 2 * math.pi, 720, endpoint=False):
            l0, l1, l2 = lobe(an - 0.0088), lobe(an), lobe(an + 0.0088)
            if l1 > l0 and l1 >= l2:
                z = float(rim(an))
                rr = r0 + flare * (z / hgt) ** 1.5 + 0.12
                f.add(Sphere(o + np.array([math.cos(an) * rr, math.sin(an) * rr, z - 0.1]), fp(0.56, 0.68)), k=0.25)
    crown(a + (0, 0, 0.3), 4.5, 1.0, 1.7, 9, 0.4, 1.5)
    crown(a + (0, 0, 0.4), 2.7, 0.8, 3.4, 6, 1.9, 1.7)
    crown(b - (0, 0, 2.0), 1.15, 1.15, 1.7, 7, 0.9, 1.1)


def _lyre(f, H, o, R):
    """The Muses' lyre: tortoiseshell body, horn arms, crossbar and strings."""
    rf, fp = config.r_feature, config.fdm_pick
    W = lambda x, y, z: o + R @ np.array([x, y, z], float)  # noqa: E731
    f.add(Ellipsoid(W(0, 0.1, 1.7), (1.95, 0.95, 1.75), R), k=0.1)
    for sx in (-1, 1):
        f.add(_limb([W(sx * 1.2, 0, 2.6), W(sx * 2.15, 0, 4.3), W(sx * 1.75, 0, 6.0), W(sx * 1.45, 0, 7.0), W(sx * 1.9, 0, 7.9)], [0.62, 0.58, 0.5, 0.5, fp(0.45, 0.55)]), k=0.1)
    f.add(_limb([W(-2.2, 0, 6.7), W(2.2, 0, 6.7)], [0.46, 0.46]), k=0.05)
    n = fp(4, 3)
    for j in range(n):  # strings
        x = (j - (n - 1) / 2) * fp(0.55, 0.8)
        f.add(_limb([W(x, -0.55, 1.7), W(x * 1.05, 0, 6.7)], [rf(0.25)] * 2, 2), k=0.02)
    f.add(Box(W(0, -0.85, 1.7), (1.1, 0.35, 0.3), 0.1, R), k=0.05)  # bridge


def _laurel(f, pts, rng):
    Q = np.array(spline([np.asarray(p, float) for p in pts], 5))
    f.add(Tube(Q, np.full(len(Q), config.r_feature(0.34)), exact=True), k=0.05)
    for i in range(1, len(Q), 3):
        T = _n(Q[i] - Q[i - 1])
        for sx in (-1, 1):
            s_ = _n(np.cross(T, (0, 0, 1.0))) * sx
            f.add(_feather(Q[i], T * 1.0 + s_ * 0.75 + (0, 0, 0.3), (0, 0, 1.0), 2.7, 0.72, config.fdm_pick(0.32, 0.62), lift=0.15, point=2.2), k=0.05)


def build(seed=1543):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    g = H + LEDGE
    f = Field((-24.6, -24.6, H - 0.6), (24.6, 24.6, H + 62.0), config.vox(0.155))
    _rock(f, H, seed)
    info = _horse(f, g)
    _wing(f, 1, g, rng)
    _wing(f, -1, g, rng)
    _hair(f, info, g, rng)
    _water(f, H, R_top, info["strike"], rng, seed)
    _lyre(f, H, np.array([14.0, -4.6, H + 0.2]), rot_matrix(-14, 6, 38))
    _laurel(f, [(9.6, -7.4, H + 0.9), (12.4, -8.6, H + 1.1), (15.4, -8.8, H + 1.0), (18.2, -7.6, H + 0.9)], rng)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.55) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.6, R_top - 0.2, R - 0.35)).astype(np.float32)
    air, n = label(f.d > 0)  # fill hollows sealed inside the figure: they would trap resin
    if n > 1:
        f.d[(air > 0) & (air != air[0, 0, -1])] = -0.05
    HEAD_TOP = float(info["poll"][2] + 1.6 - H)
    m = f.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    m = base + m
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda q: -q.volume())[1:6]])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the poll above the base top (wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pegasus.py",
#  "items": [
#   {"id": "detail:pegasus", "name": "Pegasus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/pegasus.jpg", "hp": 59, "armor_class": 12, "challenge": 2.0, "stat_block": "Pegasus (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning"],
#     "environment": ["astral-plane", "feywild", "forest", "grassland", "hills", "mountain"],
#     "features": ["feathered wings", "flowing mane", "horse", "lyre", "spring"],
#     "origin": ["greek", "roman"],
#     "pose": ["rearing over a spring, wings raised"],
#     "race": ["pegasus"],
#     "role": ["mount"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
