"""Siren, Medium, 25 mm base: the singer of Greek myth, a woman to the waist and a bird below, as the sirens of Attic
grave monuments show her. She stands on a reef over the ship that her song has just wrecked, head thrown back,
playing a tortoiseshell lyre.

Detail pass: sculpted from scratch (it was a smooth egg hovering over a ball, with a lyre balanced on its toes).
- Figure: an upright body feathered from the collar down, bird's thighs, scaled shanks, and toes that grip the rock.
- Head: singing with the mouth open, eyes closed under browed lids, a pointed diadem, and hair parted in the middle
  that streams down her back in waves.
- Lyre: a tortoise's shell with its scutes, horn arms, a yoke with pegs, and strings; the left hand damps them from
  behind and the right one draws a plectrum across. Bare arms with bracelets.
- Wings: half raised, the arm under primaries and secondaries with shafts and barbs, and coverts on both faces.
- Tail: a fan of long feathers that comes down on the rock behind her.

Base: a sea that breaks white round the reef, the bow of a Greek ship going down with its painted eye and curled stem
post, a sailor's hand still reaching for her, a skull on a ledge, and a broken oar.

The feathers and rock are the Thunderbird's (`thunderbird._feather`, `thunderbird._shard`).

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise2, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.parts import skull_ops
from detailed.thunderbird import _feather, _grad, _limb, _shard
from detailed.undead import spline

META = {"name": "Siren", "diam": 25.0, "size": "M", "height": 21.0, "color": (176, 160, 140)}
TAGS = {"category": "monster", "race": "siren", "creature_type": "monstrosity", "role": "lure",
        "weapons": ["talons", "song"], "gear": ["lyre", "plectrum", "diadem", "bracelets"], "armor": "none",
        "features": ["feathered wings", "human head", "bird body", "long hair", "talons", "fanned tail", "shipwreck"],
        "pose": "standing on a reef, head back in song, playing a lyre, wings half raised"}
HEAD_TOP = None
REEF = ((-0.2, 0.6, 3.9, 5.7, 0, 0), (3.6, 2.6, 2.8, 4.0, -5, 8), (-3.6, 3.4, 2.6, 3.6, -6, -8), (0.3, 6.9, 2.9, 5.5, -5, 2),
        (3.9, -2.6, 2.9, 2.7, 8, 4), (-2.6, -3.0, 1.7, 2.2, 12, -8), (6.8, 5.6, 1.5, 1.9, -8, 12))


def _sea(f, H, R, seed):
    """Swell that runs in from the front left, and foam piled round the reef."""
    n1, n2 = Noise2(2.6, seed), Noise2(0.95, seed + 1)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)[:2]
        s = (0.75 * X + 0.66 * Y) / 3.1 + 0.33 * n1(X, Y)
        s = s - np.floor(s)
        crest = np.where(s < 0.72, (s / 0.72) ** 2.2, ((1 - s) / 0.28) ** 1.0) * 0.9  # slow rise, steep lee
        d = np.min([np.hypot(X - c[0], Y - c[1]) - c[2] for c in REEF], axis=0)
        foam = np.exp(-((d - 0.55) / 0.75) ** 2)
        h = 0.3 + 0.75 * crest * (1 - 0.6 * foam) + foam * (0.65 + 0.5 * np.abs(n2(X * 1.3, Y * 1.3))) + 0.12 * n2(X, Y)
        r = np.hypot(X, Y)
        t = np.clip((R - 1.15 - r) / 2.0, 0, 1)
        h = -0.12 + (h + 0.12) * t * t * (3 - 2 * t)
        return (Z - H - h) * 0.7
    f.add(Func(fn, (-R, -R, H - 0.6), (R, R, H + 2.4)), k=0.12)


def _bow(f, H, fp):
    """The bow of a galley, going down stern first: lapped planks, a wale, a painted eye, and a curled stem post."""
    M = rot_matrix(0, 0, 28) @ rot_matrix(-24, 0, 0) @ rot_matrix(0, -14, 0)
    o = np.array([-6.5, -3.9, H + 0.9])
    B, Hh, L = 2.45, 3.9, 5.6  # half beam, depth of side, length to the stem
    th = fp(0.5, 0.68)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - o[0], Y - o[1], Z - o[2]
        u, v, z = (dx * M[0, i] + dy * M[1, i] + dz * M[2, i] for i in range(3))
        v = -v + 1.6  # forward along -Y
        q = np.clip(v / L, 0, 1)
        up = np.clip((z + 1.2) / Hh, 0, 1)
        w = B * np.sqrt(np.clip(1 - q ** 1.9, 0, 1)) * (0.35 + 0.65 * np.sqrt(up))
        s = (z + 1.2) / 0.82
        s = s - np.floor(s)
        lap = 0.17 * np.where(s < 0.75, 1 - s / 0.75, (s - 0.75) / 0.25) + 0.2 * np.clip(1 - np.abs(z - Hh + 1.45) / 0.26, 0, 1)
        au = np.abs(u)
        d = au - w - lap
        shell = np.maximum(d, (w - 2 * th) - au)
        solid = np.where(z < -0.1, d, shell)
        torn = 0.55 * np.sin(z * 4.1) + 0.35 * np.sin(z * 9.3 + 1.0 + 2 * np.sign(u))  # the break
        return np.maximum(np.maximum(solid, v - L), np.maximum(-(v + torn), np.maximum(z - (Hh - 1.2) - 0.35 * q, -z - 1.3))) * 0.62
    W = lambda u, v, z: o + M @ np.array([u, 1.6 - v, z], float)  # noqa: E731
    f.add(Func(fn, o - 6.2, o + 6.2), k=0.05)
    f.add(_limb([W(0, 4.4, -1.4), W(0, 5.1, 0.2), W(0, 5.3, 2.0), W(0, 5.5, 3.3), W(0, 5.1, 4.5), W(0, 4.2, 4.9), W(0, 3.5, 4.3), W(0, 3.9, 3.7)],
                [0.5, 0.52, 0.5, 0.48, 0.46, 0.44, 0.42, 0.46]), k=0.12)  # stem post curling back over the deck
    f.add(_limb([W(-1.5, 2.4, 1.75), W(1.5, 2.4, 1.75)], [0.42, 0.42], 2), k=0.08)  # deck beam
    for sg in (-1, 1):  # eye
        q, z = 3.1 / L, 1.0
        w = B * math.sqrt(1 - q ** 1.9) * (0.35 + 0.65 * math.sqrt((z + 1.2) / Hh)) + 0.1
        e = W(sg * w, 3.1, z)
        a = _n(M @ np.array([0, -1.0, 0]) + M @ np.array([-sg * 0.45, 0, 0]))
        c = M @ np.array([0, 0, 1.0])
        f.add(_limb([e - a * 1.0, e - a * 0.3 + c * 0.55, e + a * 0.5 + c * 0.45, e + a * 1.05], [0.26] * 4), k=0.04)
        f.add(_limb([e - a * 1.0, e - a * 0.3 - c * 0.5, e + a * 0.5 - c * 0.4, e + a * 1.05], [0.26] * 4), k=0.04)
        f.add(Sphere(e, 0.36), k=0.03)


# wing: shoulder, elbow, wrist, end of the hand; then feather directions and lengths along it
W_S = np.array([0.0, 0.32, 0.66, 1.0])
W_P = np.array([(1.2, 0.7, 15.6), (3.9, 2.6, 17.0), (6.0, 1.9, 20.6), (7.6, 2.3, 23.4)])
D_S = np.array([0.0, 0.2, 0.42, 0.66, 0.78, 0.9, 1.0])
D_V = np.array([(0.12, 0.35, -1.0), (0.22, 0.25, -1.0), (0.38, 0.15, -0.92), (0.68, 0.1, -0.7), (0.9, 0.1, -0.15), (0.8, 0.1, 0.5), (0.5, 0.1, 0.9)])
D_L = np.array([4.0, 5.4, 6.4, 6.0, 5.2, 5.0, 4.9])
ARM = ([0, 0.12, 0.32, 0.5, 0.66, 0.82, 1.0], [1.05, 0.95, 0.75, 0.72, 0.7, 0.56, 0.42])


def _wing(f, sx, H, rng, turn):
    M = np.array([sx, 1.0, 1.0])
    T = rot_matrix(0, turn, 0)
    piv = W_P[0]
    line = np.array(spline(list(W_P), 12))
    ls = np.interp(np.linspace(0, 1, len(line)), [0, 1 / 3, 2 / 3, 1], W_S)
    fp = config.fdm_pick

    def at(s):
        p = np.array([np.interp(s, ls, line[:, i]) for i in range(3)])
        N = _n((1 - s) * np.array([-0.25, -0.95, -0.2]) + s * np.array([-0.45, -0.9, 0.05]))
        d = np.array([np.interp(s, D_S, D_V[:, i]) for i in range(3)])
        d = _n(d - N * float(d @ N))
        return (piv + T @ (p - piv) + (0, 0, H)) * M, (T @ d) * M, (T @ N) * M, float(np.interp(s, D_S, D_L))
    ops = [("add", _limb([at(s)[0] for s in np.linspace(0, 1, 12)], np.interp(np.linspace(0, 1, 12), *ARM), 4), 0.4)]
    for i, s in enumerate(list(np.linspace(0.08, 0.62, 9)) + list(np.linspace(0.69, 1.0, 8))):  # flight feathers
        p, d, N, L = at(s)
        side = np.cross(d, N) * sx
        prim = i >= 9
        ops.append(("add", _feather(p, d - N * 0.03, N + side * 0.2, L * rng.uniform(0.96, 1.04), 0.72 if prim else 0.86, fp(0.4, 0.55),
                                    lift=0.3, sweep=0.35 * sx * (1 if prim else 0.3), barbs=0.11, point=5.0), 0.03))
    for face in (1, -1):
        for frac, off, n, w in ((0.58, 0.32, 13, 0.72), (0.34, 0.55, 15, 0.6)):
            for j in range(n):
                s = 0.03 + 0.95 * (j + 0.4 * (n == 15)) / n
                p, d, N, L = at(s)
                side = np.cross(d, N) * sx
                ops.append(("add", _feather(p + N * face * off * (1 - 0.2 * s), d - N * face * 0.04, N * face + side * 0.15 * face, L * frac * rng.uniform(0.93, 1.07), w,
                                            fp(0.32, 0.4), lift=0.1, barbs=0.08, point=3.2), 0.04))
        for j in range(16):  # marginal coverts over the leading edge
            s = 0.05 + 0.93 * j / 16
            p, d, N, L = at(s)
            r = float(np.interp(s, *ARM))
            for u, l_ in ((0.62, 1.1), (-0.25, 1.15)):
                q = _n(N * face * math.sqrt(1 - u * u) - d * u)
                ops.append(("add", _feather(p + q * (r + 0.02), d + q * 0.04, q, l_, 0.5, 0.28, lift=0.05, point=3.0), 0.05))
    f.apply_ops(ops)


def _head(g, hc, HM, fp, rf):
    """Singing head with a diadem, and the hair down her back. g: the fine field."""
    L = lambda x, y, z: hc + HM @ np.array([x, y, z], float)  # noqa: E731
    E = lambda q, r, R=None: Ellipsoid(L(*q), r, HM if R is None else HM @ R)  # noqa: E731
    ops = [("add", E((0, 0.2, 0.4), (1.28, 1.45, 1.32)), 0.0), ("add", E((0, -0.5, -0.3), (1.05, 1.0, 1.35)), 0.3),
           ("add", E((0, -0.85, -1.62), (0.5, 0.45, 0.34)), 0.35)]  # chin, dropped
    for sx in (-1, 1):
        ops += [("add", E((sx * 0.62, -1.05, -0.45), (0.42, 0.4, 0.36)), 0.25),  # cheeks
                ("sub", E((sx * 0.5, -1.62, 0.08), (0.42, 0.3, 0.25)), 0.12),
                ("add", E((sx * 0.5, -1.17, 0.05), (0.36, 0.26, 0.24)), 0.03),  # closed lid
                ("sub", _limb([L(sx * 0.17, -1.55, -0.02), L(sx * 0.5, -1.56, -0.13), L(sx * 0.85, -1.36, -0.02)], [0.07, 0.1, 0.08], 4), 0.02),  # lash line
                ("add", _limb([L(sx * 0.17, -1.45, 0.38), L(sx * 0.5, -1.45, 0.52), L(sx * 0.92, -1.12, 0.38)], [0.12, 0.13, 0.1]), 0.08)]  # brow
    ops += [("add", _limb([L(0, -1.4, 0.35), L(0, -1.62, -0.05), L(0, -1.84, -0.42)], [0.15, 0.17, 0.2]), 0.1),
            ("add", E((-0.19, -1.6, -0.47), (0.16, 0.2, 0.13)), 0.06), ("add", E((0.19, -1.6, -0.47), (0.16, 0.2, 0.13)), 0.06),
            ("add", E((0, -1.35, -1.02), (0.5, 0.28, 0.42)), 0.1),  # lips
            ("sub", E((0, -1.62, -1.02), (0.29, 0.6, 0.25)), 0.05)]  # open mouth
    # hair cap, then locks from the parting
    ops += [("add", E((0, 0.45, 0.55), (1.34, 1.34, 1.3)), 0.05)]
    sway = lambda t, p: 0.38 * math.sin(5.2 * t + p)  # noqa: E731
    r = fp(0.31, 0.46)
    for sx in (-1, 1):
        n = fp(6, 4)
        for i in range(n):
            y0 = -0.75 + 2.2 * i / (n - 1)
            side = 1.0 - 0.75 * i / (n - 1)
            q = [L(sx * 0.1, y0 * 0.95, 1.85 - 0.3 * abs(y0 - 0.3) ** 1.7), L(sx * (0.5 + 0.6 * side), y0 * 0.95 + 0.2, 1.45 - 0.15 * (1 - side)), L(sx * (0.35 + 1.15 * side), 0.55 + 0.5 * y0 + 0.75 * (1 - side), 0.35),
                 L(sx * (0.0 + 1.5 * side), 1.1 + 0.75 * (1 - side), -0.7)]
            end = q[-1]
            for m in range(1, 5):  # falls behind the shoulders
                t = m / 4
                x = sx * (0.02 + 1.4 * side) * (1 - 0.15 * t) + sway(t, i * 0.9 + sx) + 0.3 * t
                q.append(np.array([hc[0] + x, end[1] + 0.3 * t + 0.35 * math.sin(4.4 * t + i), end[2] - 1.25 * m]))
            ops.append(("add", _limb(q, [r * 0.85, r, r * 1.1, r * 1.15, r * 1.15, r * 1.1, r, rf(0.34)], 6), 0.06))
        # loose lock in front of the ear
        ops.append(("add", _limb([L(sx * 1.05, -0.7, 0.7), L(sx * 1.25, -0.6, -0.3), L(sx * 1.2, -0.75, -1.2), hc + (sx * 1.35, -0.35, -2.6), hc + (sx * 1.15, -0.65, -3.6)],
                                 [0.3, 0.36, 0.37, 0.37, rf(0.34)], 6), 0.05))
    back = [L(0, 0.75, -0.2), hc + (0.1, 0.95, -2.0), hc + (0.3, 1.2, -3.8), hc + (0.4, 1.5, -4.9)]
    ops.append(("add", _limb(back, [0.95, 0.8, 0.7, 0.5]), 0.12))  # mass that ties the locks together
    for x in fp((-0.52, 0.0, 0.52), (-0.4, 0.4)):  # locks from the crown down the middle
        q = [L(x * 0.5, 1.0, 1.55), L(x, 1.62, 0.9), L(x * 1.1, 1.85, 0.0), L(x * 1.1, 1.75, -0.9)]
        q += [np.array([hc[0] + x * 1.1 + sway(m / 4, 2.0 * x) + 0.08 * m, q[3][1] + 0.05 * m, q[3][2] - 1.2 * m]) for m in (1, 2, 3)]
        ops.append(("add", _limb(q, [r * 0.9, r * 1.1, r * 1.2, r * 1.2, r * 1.15, r * 1.05, rf(0.3)], 6), 0.06))
    # diadem
    band = [L(1.46 * math.sin(a), 0.32 - 1.42 * math.cos(a), 1.02 + 0.12 * math.cos(a)) for a in np.linspace(-1.9, 1.9, 13)]
    ops.append(("add", _limb(band, [fp(0.3, 0.34)] * 13, 3), 0.03))
    for a, h in ((-0.95, 0.5), (-0.48, 0.7), (0, 1.0), (0.48, 0.7), (0.95, 0.5)):
        p = L(1.46 * math.sin(a), 0.32 - 1.42 * math.cos(a), 1.05 + 0.12 * math.cos(a))
        ops.append(("add", _limb([p, p + HM @ np.array([0.18 * math.sin(a), -0.05, h])], [0.4, fp(0.32, 0.4)], 2), 0.04))
    g.apply_ops(ops)


def _hand(ops, wrist, d, palm, thumb, curl, spread=1.0, s=1.0):
    """A hand: d along the fingers, palm the way the palm faces, thumb the side the thumb is on."""
    d = _n(d)
    palm = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    t = np.cross(d, palm)
    t = t if float(np.dot(t, thumb)) > 0 else -t
    c = wrist + d * 0.75 * s
    ops.append(("add", Ellipsoid(c, np.array([0.72, 0.42, 0.9]) * s, np.stack([t, palm, d], 1)), 0.2))
    r = config.r_feature(0.3)
    ls = config.fdm_pick((1.25, 1.4, 1.3, 1.05), (1.25, 1.45, 1.15))  # room for a gap between thicker fingers
    for i, l_ in enumerate(ls):
        k = 0.6 - 1.2 * i / (len(ls) - 1)
        a = c + (d * 0.55 + t * k) * s
        b = a + (d * l_ * 0.55 + t * k * 0.5 * spread + palm * curl * 0.35) * s
        e = b + (d * l_ * 0.5 * (1 - 0.5 * curl) + t * k * 0.45 * spread + palm * curl * 0.7) * s
        ops.append(("add", _limb([a, b, e], [r * 1.05, r, r * 0.95], 4), 0.06))
    a = c + (t * 0.45 - d * 0.4) * s
    ops.append(("add", _limb([a, a + (t * 0.6 + d * 0.45 + palm * 0.3) * s, a + (t * 0.75 + d * 1.0 + palm * 0.6) * s], [r * 1.15, r * 1.05, r], 4), 0.08))
    return c


def _lyre(g, c, M, fp, rf):
    """Chelys lyre; M columns: across, toward the listener, up."""
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    shell = Ellipsoid(c, (1.72, 1.0, 1.5), M)
    seeds = np.array([(0, 0), (0, 0.95), (0, -0.95), (0.95, 0.5), (0.95, -0.5), (-0.95, 0.5), (-0.95, -0.5), (0, 1.9), (0, -1.9), (1.75, 0), (-1.75, 0), (1.5, 1.3), (-1.5, 1.3), (1.5, -1.3), (-1.5, -1.3)])

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (dx * M[0, i] + dy * M[1, i] + dz * M[2, i] for i in range(3))
        dd = np.sort(np.stack([np.hypot(x - a, z - b) for a, b in seeds]), 0)
        scute = 0.16 * np.clip(1 - (dd[1] - dd[0]) / 0.22, 0, 1)
        d = shell(X, Y, Z)
        rim = -0.16 * np.clip(1 - np.abs(np.hypot(x / 1.72, z / 1.5) - 0.93) / 0.1, 0, 1)
        return smax(d + np.where(y < 0, scute, rim), y - 0.42, 0.1) * 0.8  # flat skin toward the strings
    ops = [("add", Func(fn, shell.bbox()[0] - 0.2, shell.bbox()[1] + 0.2), 0.0)]
    for sx in (-1, 1):  # horn arms
        ops.append(("add", _limb([L(sx * 0.95, 0.1, 0.8), L(sx * 1.55, 0.05, 1.9), L(sx * 1.75, 0, 3.2), L(sx * 1.35, 0, 4.4), L(sx * 1.6, -0.1, 5.3)], [0.5, 0.46, 0.4, 0.36, rf(0.3)]), 0.1))
    ops.append(("add", _limb([L(-1.95, 0.1, 4.3), L(1.95, 0.1, 4.3)], [rf(0.34)] * 2, 2), 0.05))
    ops.append(("add", Box(L(0, 0.55, -0.35), (0.95, 0.24, 0.24), 0.1, M), 0.05))  # bridge
    if config.FDM:
        ops.append(("add", Box(L(0, 0.35, 2.1), (0.95, 0.5, 2.3), 0.1, M), 0.05))
        for x in (-0.48, 0, 0.48):
            ops.append(("sub", _limb([L(x, 0.95, 0.3), L(x, 0.95, 3.9)], [0.2, 0.2], 2), 0.02))
    else:
        for x in (-0.78, 0.0, 0.78):
            ops.append(("add", _limb([L(x, 0.55, -0.35), L(x, 0.2, 4.3)], [0.32, 0.32], 2), 0.03))
            ops.append(("add", Sphere(L(x, 0.1, 4.45), 0.4), 0.05))
    return ops


def build(seed=480):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-12.6, -12.6, H - 0.6), (12.6, 12.6, H + 31.0), config.vox(fp(0.125, 0.13)))
    for i, (x, y, r, h, lx, ly) in enumerate(REEF):
        f.add(_shard((x, y), H, r, h, (lx, ly), seed + 11 * i, sides=5 + i % 3, slope=0.05 if i == 0 else 0.28), k=0.08)
    top = lambda x, y: float(f.surface_point(P(x, y, -0.3), (0, 0, 1), t_max=9)[2] - H)  # noqa: E731
    ft = {-1: np.array([-1.55, -0.9]), 1: np.array([1.55, -1.3])}
    fz = {s: top(*ft[s]) for s in ft}
    _sea(f, H, R, seed + 90)
    _bow(f, H, fp)

    # ---- body, also kept alone as the form that the feathers follow
    b = Field((-5.5, -6.0, H + 6.0), (5.5, 7.0, H + 20.0), config.vox(0.14))
    root = P(0, 3.3, 10.0)
    ops = [("add", Ellipsoid(P(0, 1.2, 10.9), (1.95, 2.7, 1.75), rot_matrix(20, 0, 0)), 0.0), ("add", Ellipsoid(root, (1.25, 1.6, 0.95), rot_matrix(28, 0, 0)), 0.7),
           ("add", _limb([P(0, 0.6, 11.2), P(0, -0.1, 12.6), P(0, -0.3, 14.0), P(0, -0.1, 15.6)], [1.75, 1.32, 1.5, 1.35]), 0.7),
           ("add", Ellipsoid(P(0, -0.25, 14.9), (1.85, 1.3, 1.5)), 0.5), ("add", _limb([P(-1.9, 0.05, 16.0), P(0, 0.05, 16.4), P(1.9, 0.05, 16.0)], [0.78, 0.8, 0.78]), 0.5)]
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P(sx * 0.82, -1.15, 14.55), (0.86, 0.72, 0.82)), 0.4))
    legs = {}
    for sx in (-1, 1):
        fx, fy = ft[sx]
        z = fz[sx]
        legs[sx] = (P(sx * 1.0, 0.9, 10.6), P(sx * 1.75, -1.3, 9.9), P(fx * 1.02, fy + 1.5, z + 2.3), P(fx, fy, z + 0.55))
        hp, kn, an, _ = legs[sx]
        ops += [("add", _limb([hp, (hp + kn) / 2, kn], [1.45, 1.35, 1.0]), 0.5), ("add", _limb([kn, (kn + an) / 2, an], [1.0, 0.72, 0.5]), 0.3)]
    b.apply_ops(ops)
    f.apply_ops(ops)
    # ---- tail fan, down on the rock behind
    down = _n(np.array([0, 0.78, -0.62]))
    up = _n(np.cross((1.0, 0, 0), down))
    for n, L_, sp, off, w in ((9, 7.6, 46, 0.0, 0.85), (8, 4.7, 40, 0.38, 0.75), (7, 2.9, 38, 0.68, 0.66)):
        for a in np.linspace(-sp, sp, n):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            d = down * c + np.array([s, 0, 0])
            f.add(_feather(root + np.array([s * 0.9, 0, 0]) + up * (off + 0.1), d, up + np.array([s * 0.5, 0, 0]), L_ * (1 - 0.08 * abs(s)), w, fp(0.42, 0.55), lift=0.3, barbs=0.11, point=5.0), k=0.05)
    for sx, turn in ((-1, 7.0), (1, -3.0)):
        _wing(f, sx, H, rng, turn)

    # ---- contour feathers
    def shingle(a0, a1, rad, flow, pitch, L, w, lift=0.12, skip=None, t_max=3.6):
        A = _n(a1 - a0)
        u = _n(np.cross(A, (0.31, 0.2, 0.93) if abs(A[2]) < 0.9 else (1.0, 0, 0)))
        v = np.cross(A, u)
        n = max(1, int(np.linalg.norm(a1 - a0) / pitch))
        for i in range(n + 1):
            o = a0 + (a1 - a0) * i / n
            m = max(6, int(2 * math.pi * rad / (w * 1.55)))
            for j in range(m):
                an = 2 * math.pi * (j + 0.5 * (i % 2) + rng.uniform(-0.08, 0.08)) / m
                tp = b.surface_point(o, u * math.cos(an) + v * math.sin(an), t_max=t_max)
                if tp is None or (skip is not None and skip(tp)):
                    continue
                q = _grad(b, tp, 0.2)
                fl = np.asarray(flow, float) - q * float(np.dot(flow, q))
                if np.linalg.norm(fl) > 0.2:
                    f.add(_feather(tp - q * 0.15, _n(fl) + q * 0.08, q, L * rng.uniform(0.92, 1.1), w, 0.27, lift=lift, point=2.6), k=0.04)
    fall = np.array([0, 0.12, -1.0])
    shingle(root, P(0, 0.4, 11.6), 2.0, _n(np.array([0, 0.9, -0.5])), 0.75, 1.45, 0.52)
    shingle(P(0, 0.1, 12.0), P(0, 0.0, 15.9), 1.7, fall, 0.62, 1.2, 0.42, lift=0.1, skip=lambda q: abs(q[0]) > 1.95 and q[2] > H + 15.0)
    for sx, (hp, kn, an, foot) in legs.items():
        shingle(hp, kn, 1.35, _n(kn - hp) * 0.6 + _n(an - kn), 0.72, 1.35, 0.48, skip=lambda q, sx=sx: q[0] * sx < 0.5)
        shingle(kn, kn + (an - kn) * 0.75, 0.95, _n(an - kn), 0.55, 1.25, 0.4, lift=0.18)
        f.add(_limb([an, (an + foot) / 2, foot], [0.5, 0.46, 0.55]), k=0.12)
        ax = _n(foot - an)
        for i in range(4):  # scutes down the front of the shank
            q = an + (foot - an) * (0.2 + 0.2 * i)
            f.add(Ellipsoid(q + np.array([0, -0.32, 0.1]), (0.42, 0.3, 0.24), rot_matrix(20, 0, 0)), k=0.04)
        for a, l_ in ((-125, 2.0), (-90, 2.35), (-55, 2.0), (90, 1.3)):  # toes laid over the rock
            pts = [foot]
            for t in (0.4, 0.75, 1.0):
                x, y = foot[0] + l_ * t * math.cos(math.radians(a)), foot[1] + l_ * t * math.sin(math.radians(a))
                tp = f.surface_point((x, y, H - 0.2), (0, 0, 1), t_max=foot[2] - H + 0.5)
                zz = max(tp[2], foot[2] - 1.0 * t - 0.4) if tp is not None else foot[2] - 1.0 * t
                pts.append(np.array([x, y, min(zz, foot[2]) + (0.42 if t < 1 else -0.1)]))
            f.add(_limb(pts, [0.5, 0.44, 0.42, fp(0.31, 0.45)], 4), k=0.08)

    # ---- head, arms and lyre in a finer field
    g = Field((-5.4, -6.4, H + 10.4), (5.6, 3.9, H + 23.0), config.vox(fp(0.085, 0.1)))
    hc = P(0.0, -0.75, 19.4)
    HM = rot_matrix(-17, 5, 12)
    ops = [("add", _limb([P(0, 0.05, 16.2), P(0, -0.15, 17.2), hc + (0, 0.25, -0.6)], [0.85, 0.72, 0.78]), 0.0),
           ("add", _limb([P(-1.2, -0.2, 16.35), P(0, -0.35, 16.45), P(1.2, -0.2, 16.35)], [0.62, 0.66, 0.62]), 0.35)]
    for i in range(9):  # necklace
        a = math.radians(-100 + 25 * i)
        ops.append(("add", Sphere(P(0.93 * math.sin(a), -0.15 - 0.9 * math.cos(a), 16.95 - 0.32 * math.cos(a)), rf(0.37)), 0.05))
    LM = np.stack([_n(np.array([0.93, -0.36, -0.1])), np.zeros(3), _n(np.array([0.1, -0.16, 1.0]))], 1)
    LM[:, 1] = -_n(np.cross(LM[:, 2], LM[:, 0]))
    LM[:, 0] = np.cross(LM[:, 1], LM[:, 2])
    lc = P(2.3, -3.0, 12.9)
    ops += _lyre(g, lc, LM, fp, rf)
    LL = lambda x, y, z: lc + LM @ np.array([x, y, z], float)  # noqa: E731
    armL = [P(2.1, 0.0, 16.0), P(3.9, 0.1, 13.7), LL(0.4, -1.15, 1.6)]
    armR = [P(-2.1, 0.0, 16.0), P(-3.5, -1.5, 12.9), LL(-2.1, 1.3, 1.95)]
    for (sh, el, wr) in (armL, armR):
        ops += [("add", _limb([sh, (sh + el) / 2 + (0, -0.1, 0.05), el], [0.86, 0.68, 0.5]), 0.2), ("add", _limb([el, el + (wr - el) * 0.3 + (0, -0.12, 0.06), el + (wr - el) * 0.7, wr], [0.5, 0.67, 0.47, 0.38]), 0.12)]
        a = _n(wr - el)
        e1 = _n(np.cross(a, (0.2, 0.3, 1.0)))
        e2 = np.cross(a, e1)
        q = el + (wr - el) * 0.78
        ops.append(("add", _limb([q + (e1 * math.cos(t) + e2 * math.sin(t)) * 0.44 for t in np.linspace(0, 2 * math.pi, 13)], [0.2] * 13, 2), 0.03))
    _hand(ops, armL[2], LM[:, 2] - LM[:, 0] * 0.25, LM[:, 1], -LM[:, 0], 0.35, 0.9, 0.9)
    c = _hand(ops, armR[2], LM[:, 0] - LM[:, 2] * 0.05, -LM[:, 1], LM[:, 2], 0.45, 0.4, 0.9)
    ops.append(("add", _limb([c + LM[:, 0] * 0.9 - LM[:, 1] * 0.5 + LM[:, 2] * 0.7, LL(0.1, 0.65, 0.9)], [rf(0.32), rf(0.32)], 2), 0.05))  # plectrum
    g.apply_ops(ops)
    _head(g, hc, HM, fp, rf)
    HEAD_TOP = float(hc[2] + 1.8 - H)

    # ---- the drowning: a hand out of the water, a skull on the ledge, a broken oar
    ops = []
    wr = P(6.9, -5.3, 3.3)
    ops += [("add", _limb([P(8.1, -6.1, -0.3), P(7.6, -5.9, 1.4), wr], [0.85, 0.72, 0.5]), 0.25)]
    _hand(ops, wr, (-0.45, 0.35, 1.0), (-0.7, 0.6, -0.2), (0.4, 0.9, 0.2), 0.3, fp(1.3, 1.9), 1.05)
    ops += skull_ops(P(3.6, -3.4, top(3.6, -3.4) + 0.95), yaw=24.0, pitch=-6.0, scale=0.55)
    oa, ob = P(-1.6, -8.7, 0.9), P(4.6, -8.6, 1.15)
    ops += [("add", _limb([oa, ob], [0.44, 0.44], 2), 0.1)]
    ax = _n(ob - oa)
    ops += [("add", Box(ob + ax * 1.3, (1.7, 0.8, fp(0.36, 0.5)), 0.25, np.stack([ax, np.cross((0, 0, 1.0), ax), np.array([0, 0, 1.0])], 1)), 0.15)]
    f.apply_ops(ops)
    for i in range(14):  # barnacles
        a = 2 * math.pi * i / 14 + rng.uniform(-0.2, 0.2)
        d = np.array([math.cos(a), math.sin(a), 0])
        o = P(-0.2 + 2.5 * d[0], 1.2 + 2.5 * d[1], rng.uniform(1.6, 3.6))
        tp = f.surface_point(o, d, t_max=6.5)
        if tp is not None and math.hypot(tp[0], tp[1]) < 9:
            f.add(_limb([tp - d * 0.2, tp + d * 0.32], [0.52, 0.38], 2), k=0.04)
            f.sub(Sphere(tp + d * 0.68, 0.24), k=0.03)

    if config.FDM:
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.9) - 0.13
        g.d = gaussian_filter(np.clip(g.d, -1.0, 1.0), 0.6) - 0.06  # lighter, to keep the face
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.4, R_top - 0.2, R - 0.1)).astype(np.float32)
    out = bevel_base(D)
    for q in (f, g):
        q.d[q.d == 0] = 1e-4
    m = f.to_manifold() + g.to_manifold()
    for q in m.decompose():
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.02:
            print("loose piece", round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()])
    return out


def measure_height(m):
    """Top of the head above the base top (diadem excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/siren.py",
#  "items": [
#   {"id": "detail:siren", "name": "Siren", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/siren.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["bird body", "fanned tail", "feathered wings", "human head", "long hair", "shipwreck", "talons"],
#     "gear": ["bracelets", "diadem", "lyre", "plectrum"],
#     "origin": ["greek", "roman"],
#     "pose": ["standing on a reef, head back in song, playing a lyre, wings half raised"],
#     "race": ["siren"],
#     "role": ["lure"],
#     "weapons": ["song", "talons"]}}
#  ]}
# ///
