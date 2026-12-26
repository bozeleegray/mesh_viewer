"""Fachan, Medium, 25 mm base: the one-eyed, one-handed, one-legged giant of Scottish Highland and Irish folklore (also
fachen, fathach). J. F. Campbell (Popular Tales of the West Highlands) gives it one hand out of the middle of its breast,
one leg out of its haunch, one eye in the front of its face and a tuft that would sooner break a mountain than bend;
Douglas Hyde (Beside the Fire) adds an iron flail with venomous apples on its chains, a girdle of deerskin and a mantle
of hard, twisted feathers.

Detail pass, sculpted from scratch:
- Pose: landed on a crag on its one bent leg, hunched under the mantle, the arm out of its breast whirling the flail.
- Head: one bulging eye under a knotted brow, a broken nose, a snarl full of crooked teeth, bat-like ears and the stiff tuft.
- Arm and leg: sinew, veins and hair; a fist closed round the haft; a broad foot with gripping toes and thick nails.
- Flail: an iron-bound haft, open chain links and studded iron apples.
- Mantle: overlapping feathers with a quill and barbs, a ragged hem and a ruff; below it a hide girdle on a twisted
  thong, with a deer's hooves hanging from it.
- Base: a split crag with heather in flower, a cloven targe and a snapped claymore.
In FDM the feathers, links and teeth are fewer and thicker, and the hair is coarser.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix, smax
from detailed.amabie import Skin
from detailed.canine import _n
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb

META = {"name": "Fachan", "diam": 25.0, "size": "M", "height": 20.0, "color": (128, 116, 104)}
TAGS = {"category": "monster", "race": "fachan", "creature_type": "giant", "role": "glen guardian",
        "weapons": ["chain flail"], "gear": ["deerskin girdle", "feather mantle"], "armor": "none",
        "features": ["one eye", "one arm from the chest", "one leg", "feather tuft", "tusks", "heather", "broken targe",
                     "broken claymore"],
        "pose": "crouched on its one leg on a crag, whirling a chain flail"}
HEAD_TOP = None
V = np.array


def _pick(a, b):
    return config.fdm_pick(a, b)


# ------------------------------------------------------------------ small parts
def _feather(root, d, out, L, W, t, curl=0.12, tip=0.93):
    """Feather from root along d, its face toward `out`: quill, slanted barbs, a rounded point; curl lifts the tip."""
    root, d = V(root, float), _n(d)
    out = _n(V(out, float) - d * float(np.dot(out, d)))
    sd = np.cross(d, out)
    nb, ab = _pick(0.42, 0.7), _pick(0.05, 0.05)

    def fn(X, Y, Z):
        o = [X - root[0], Y - root[1], Z - root[2]]
        x, y, z = (sum(o[k] * w[k] for k in range(3)) for w in (sd, d, out))
        q = np.clip(y / L, 0, 1)
        z = z - curl * L * q * q
        ax = np.abs(x)
        w = W * (0.55 + 0.45 * np.sin(math.pi * np.clip(q * 1.25, 0, 1) * 0.5)) * np.sqrt(np.clip(1 - np.clip((q - 0.5) / 0.5, 0, 1) ** 2 * tip, 0, 1))
        rib = _pick(0.17, 0.15) * np.exp(-(x / _pick(0.15, 0.22)) ** 2)
        barb = ab * np.sin(2 * math.pi * (y - 1.1 * ax) / nb) * np.clip(ax / 0.2 - 0.6, 0, 1)
        th = t * (1 - 0.25 * (ax / W) ** 2) + (rib + barb) * (z > 0)
        return smax(smax(np.abs(z) - th, ax - w, 0.12), np.abs(y - L / 2) - L / 2, 0.35) * 0.75
    e = [abs(sd[k]) * W + abs(d[k]) * L / 2 + abs(out[k]) * (t + 0.3 + abs(curl) * L) for k in range(3)]
    c = root + d * L / 2
    return Func(fn, c - e, c + e)


def _link(c, d, side, hl, hw, r):
    """Chain link: a wire of radius r round a stadium of half length hl along d and half width hw along side."""
    c, d = V(c, float), _n(d)
    side = _n(V(side, float) - d * float(np.dot(side, d)))
    nn = np.cross(d, side)

    def fn(X, Y, Z):
        o = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(o[k] * w[k] for k in range(3)) for w in (side, d, nn))
        q = np.hypot(x, np.maximum(np.abs(y) - (hl - hw), 0)) - hw
        return np.hypot(q, z) - r
    e = hl + r
    return Func(fn, c - e, c + e)


def _ring(c, ax, R, r):
    c = V(c, float)
    _u, _v, w = frame(ax)

    def fn(X, Y, Z):
        o = [X - c[0], Y - c[1], Z - c[2]]
        h = sum(o[k] * w[k] for k in range(3))
        q = np.sqrt(np.maximum(sum(k * k for k in o) - h * h, 0))
        return np.hypot(q - R, h) - r
    return Func(fn, c - R - r, c + R + r)


def _hair(m, amp, wave, ph=0.0):
    """Relief of coarse hair lying along a limb: broken strands round it (m) that waver along it."""
    def fn(a, s):
        g = np.cos(0.5 * m * (a + 0.12 * np.sin(wave * s + 2 * a + ph)) + 1.2 * np.floor(s / 1.1 + 0.3 * np.sin(3 * a)))
        return amp * (np.sqrt(g * g + 0.05) - 0.62)
    return fn


# ------------------------------------------------------------------ base
ROCK = V([0.2, 0.0])


def _ground(seed):
    n1, n2, n3 = Noise2(2.6, seed), Noise2(0.9, seed + 1), Noise2(0.42, seed + 2)

    def fn(X, Y, Z):
        R = np.hypot(X, Y)
        h = 0.45 + 0.35 * n1(X, Y) + 0.16 * n2(X, Y) + _pick(0.09, 0.05) * n3(X, Y)
        fade = np.clip((11.5 - R) / 1.2, 0, 1)
        return (Z - ((h + 0.25) * fade * fade * (3 - 2 * fade) - 0.25)) * 0.6
    return Func(fn, (-11.6, -11.6, -0.7), (11.6, 11.6, 1.6))


def _crag(c, r, top, seed, n=9, split=0.5):
    """Faceted boulder with a nearly flat top at height `top`, bedding ledges and one split of depth `split`."""
    nz, nf = Noise3(1.8, seed), Noise3(0.6, seed + 1)
    rng = np.random.default_rng(seed)
    P = []
    for i in range(n):
        a = 2 * math.pi * i / n + rng.uniform(-0.25, 0.25)
        P.append((_n((math.cos(a), math.sin(a), rng.uniform(0.15, 0.75))), r * rng.uniform(0.86, 1.08)))
    sa = rng.uniform(0, math.pi)

    def fn(X, Y, Z):
        x, y = X - c[0], Y - c[1]
        d = Z - top - 0.05 * x + 0.04 * y
        for m, q in P:
            d = smax(d, x * m[0] + y * m[1] + (Z - 0.4 * top) * m[2] - q, 0.12)
        led = 0.2 * np.abs(np.sin(2.1 * (Z + 0.18 * x + 0.1 * y) + 0.5 * nz(X, Y, Z))) ** 8
        u = x * math.cos(sa) + y * math.sin(sa) + 0.35 * nz(X, Y, Z) - 0.55 * r
        return (d + 0.22 * nz(X, Y, Z) + _pick(0.1, 0.05) * nf(X, Y, Z) + led * _pick(1.0, 0.7) + split * np.exp(-(u / 0.22) ** 2)) * 0.7
    return Func(fn, (c[0] - r * 1.4, c[1] - r * 1.4, -0.7), (c[0] + r * 1.4, c[1] + r * 1.4, top + 0.7))


def _heather(f, c, n, h, rng):
    """Clump of heather: a leafy cushion and leaning sprigs, each a spike of bells."""
    c = V([c[0], c[1], 0.3])
    nz = Noise3(0.45, int(rng.integers(1e6)))
    f.add(Displace(Ellipsoid(c, (1.2, 1.1, 0.75)), lambda X, Y, Z: 0.2 * nz(X, Y, Z), 0.25), k=0.2)
    for j in range(n):
        a = 2 * math.pi * (j + rng.uniform(-0.2, 0.2)) / n
        o = V([math.cos(a), math.sin(a), 0]) * (0.25 if j % 3 == 0 else 1.0)
        L = h * rng.uniform(0.8, 1.15)
        p = [c + o * 0.55, c + o * 0.85 + (0, 0, L * 0.55), c + o * 1.35 + (0, 0, L)]
        r = _pick(0.35, 0.54)
        f.add(_limb(p, [r * 1.1, r, r * 0.95], 5), k=0.08)
        Q = _curve(p, 8)
        for i, t in enumerate(np.linspace(0.42, 0.98, _pick(8, 4))):  # bells in a spiral
            q = Q[int(t * (len(Q) - 1))]
            b = 2.4 * i
            f.add(Ellipsoid(q + V([math.cos(b), math.sin(b), -0.1]) * _pick(0.27, 0.36), (_pick(0.27, 0.4),) * 2 + (_pick(0.33, 0.45),)), k=0.04)


def _targe(f, c, nrm):
    """Cloven Highland targe: a leather-faced round shield with a boss and studs, a wedge split out of it."""
    c, (u, v, w) = V(c, float), frame(nrm)
    R0, t = 2.75, _pick(0.36, 0.55)

    def fn(X, Y, Z):
        o = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(o[k] * q[k] for k in range(3)) for q in (u, v, w))
        r, a = np.hypot(x, y), np.arctan2(y, x)
        z = z + 0.035 * r * r
        rel = 0.16 * np.exp(-((r - 2.5) / 0.17) ** 2) + 0.12 * np.exp(-((r - 1.35) / 0.13) ** 2)
        for R1, m in ((1.93, _pick(12, 8)),):  # ring of studs
            da = (a * m / (2 * math.pi) - np.round(a * m / (2 * math.pi))) * 2 * math.pi / m
            rel = rel + 0.24 * np.sqrt(np.clip(1 - ((r - R1) ** 2 + (R1 * da) ** 2) / _pick(0.05, 0.09), 0, 1))
        rel = rel + 0.62 * np.sqrt(np.clip(1 - (r / 0.72) ** 2, 0, 1))
        d = smax(np.abs(z) - t - rel * (z > 0), r - R0, 0.12)
        y2 = y - 0.35 + 0.16 * np.sin(4.5 * x)
        cut = np.abs(y2) - 0.3 * np.clip(x - 0.35, 0, 3)  # the cut, opening to the rim
        return smax(d, -cut, 0.05) * 0.75
    f.add(Func(fn, c - 3.2, c + 3.2), k=0.05)


def _claymore(f, g, d, up):
    """Snapped claymore driven into the turf at g, hilt up: sloping quillons with quatrefoils, grip, wheel pommel."""
    g, d = V(g, float), _n(d)
    side = _n(np.cross(d, up))
    fl = np.cross(side, d)
    B = np.column_stack([side, fl, d])
    L = 4.6

    def blade(X, Y, Z):
        o = [X - g[0], Y - g[1], Z - g[2]]
        x, y, z = (sum(o[k] * B[k, j] for k in range(3)) for j in range(3))
        w, t = _pick(0.68, 0.85), _pick(0.5, 0.72)
        s = np.abs(x) * t / w + np.abs(y) - t
        s = np.maximum(s, np.abs(x) - w * 0.86) + 0.13 * np.exp(-(x / 0.16) ** 2)
        return smax(s * 0.85, np.abs(z - L / 2 + 0.6) - L / 2 - 0.6, 0.03)
    e = L + 1.0
    f.add(Func(blade, g - (e, e, 1.5), g + e), k=0.03)
    q = g + d * L
    r = _pick(0.36, 0.52)
    for s in (-1, 1):
        t = q + side * s * 1.95 - d * 0.75
        f.add(_limb([q, q + side * s * 1.0 - d * 0.3, t], [r * 1.25, r * 1.1, r], 4), k=0.05)
        for a in range(3):
            b = math.radians(-90 + 90 * a)
            f.add(Sphere(t + (side * s * math.cos(b) + d * math.sin(b)) * 0.36, _pick(0.34, 0.45)), k=0.04)
    f.add(_limb([q, q + d * 1.0, q + d * 2.1], [r * 1.25, r * 1.4, r * 1.15], 4), k=0.05)
    for i in range(_pick(5, 3)):
        f.add(_ring(q + d * (0.45 + i * _pick(0.33, 0.55)), d + side * 0.25, r * 1.27, 0.14), k=0.04)
    f.add(Ellipsoid(q + d * 2.55, (0.72, _pick(0.42, 0.55), 0.72), B), k=0.05)
    f.add(Ellipsoid(q + d * 2.55, (0.3, _pick(0.58, 0.7), 0.3), B), k=0.03)


# ------------------------------------------------------------------ leg
def _leg(f, rng):
    hip, kn, an = V([0.0, 0.7, 9.6]), V([0.35, -2.0, 6.7]), V([0.1, 1.0, 4.1])
    f.add(_limb([hip, hip * 0.5 + kn * 0.5 + (0, -0.3, 0.3), kn], [2.1, 1.75, 1.3], 8), k=0.3)
    hair = _hair(_pick(26, 14), _pick(0.13, 0.06), 1.5)
    f.add(Skin([kn + (0, 0.1, 0.3), kn * 0.65 + an * 0.35 + (0, 0.35, 0), kn * 0.3 + an * 0.7 + (0, 0.25, 0), an], [1.3, 1.42, 1.08, 0.88],
               [1.25, 1.45, 1.08, 0.95], (0, -1.0, 0), hair, 0.2), k=0.25)
    f.add(Ellipsoid(kn + (0, -0.35, 0.1), (1.05, 0.75, 1.0), rot_matrix(30, 0, 0)), k=0.2)  # kneecap
    f.add(_limb([kn + (0, -0.6, -0.75), kn + (0, 0.05, -1.7)], [0.5, 0.42], 3), k=0.2)  # shin tendon
    for s in (-1, 1):  # calf bellies, hamstrings, ankle bones
        f.add(Ellipsoid(kn * 0.62 + an * 0.38 + (s * 0.62, 0.75, 0.1), (0.72, 0.72, 1.35), rot_matrix(-50, 0, 0)), k=0.22)
        f.add(Sphere(an + (s * 0.8, 0.0, -0.05), 0.42), k=0.18)
    f.add(_limb([kn * 0.35 + an * 0.65 + (0, 1.1, 0.35), an + (0, 0.85, 0.1), an + (0, 1.0, -0.8)], [0.5, 0.38, 0.55], 5), k=0.15)
    # foot: heel, high arch, broad ball, five gripping toes with nails
    z0 = 2.75
    f.add(Ellipsoid((0.1, 1.45, z0 + 0.45), (0.95, 1.0, 0.8)), k=0.3)
    f.add(_limb([an + (0, -0.1, -0.2), (0.12, -0.6, z0 + 1.0), (0.2, -2.0, z0 + 0.62)], [0.95, 0.95, 0.72], 6), k=0.4)
    f.add(Ellipsoid((0.2, -2.0, z0 + 0.4), (1.65, 1.1, 0.62)), k=0.4)
    f.add(Ellipsoid((0.15, -0.2, z0 + 0.25), (0.95, 1.7, 0.5)), k=0.3)
    toes = ((-1.5, 28, 1.25, 0.56), (-0.62, 13, 1.35, 0.48), (0.2, 0, 1.3, 0.46), (0.98, -14, 1.15, 0.44), (1.62, -30, 0.95, 0.42))
    for x, a, L, r in toes:
        a = math.radians(a)
        r = max(r, _pick(0, 0.56))
        d = V([-math.sin(a), -math.cos(a), 0.0])
        p = V([0.2 + x * 0.88, -2.65 + 0.12 * abs(x) ** 2 * 0.6, z0 + 0.5])
        k1, k2 = p + d * L * 0.55 + (0, 0, 0.28), p + d * L + (0, 0, -0.16)
        f.add(_limb([p - d * 0.4, k1, k2], [r, r * 1.05, r * 0.95], 5), k=0.12)
        f.add(Sphere(k1 + (0, 0, 0.12), r * 0.85), k=0.12)
        nl = k2 + d * 0.3 + (0, 0, 0.18)
        f.add(_limb([nl - d * 0.2, nl + d * 0.3, nl + d * 0.62 - (0, 0, 0.35)], [r * 0.66, r * 0.72, _pick(0.3, 0.54)], 4), k=_pick(0.03, 0.15))
        f.add(_limb([V([0.15 + 0.35 * x, -0.7, z0 + 1.42 - 0.1 * abs(x)]), p + (0, 0.35, 0.42)], [0.2, 0.22], 3), k=0.15)  # tendons
    # veins on the shin and the instep
    for P in ([(0.95, -1.3, 6.6), (1.25, -0.5, 6.0), (1.02, 0.1, 5.3), (0.95, 0.3, 4.6), (0.75, -0.5, 4.2)],
              [(-0.8, -1.8, 6.9), (-1.2, -0.9, 6.2), (-1.0, -0.2, 5.5), (-0.95, 0.4, 4.9)]):
        f.add(_limb(P, [0.16, 0.2, 0.17, 0.15], 6), k=0.1)


# ------------------------------------------------------------------ trunk, girdle, mantle
BODY = [(0, 0.8, 8.6), (0, 0.55, 10.4), (0, 0.5, 12.4), (0, 0.45, 14.4), (0, -0.2, 16.0), (0, -1.0, 17.2)]


def _trunk(f):
    f.add(Skin(BODY, [2.6, 3.05, 3.1, 3.1, 2.2, 1.5], [2.3, 2.65, 2.6, 2.5, 2.0, 1.5], (0, -1.0, 0),
               lambda a, s: _pick(0.05, 0.03) * np.sin(3.1 * s + 1.4 * np.sin(4 * a)) * np.clip(2 - s / 3, 0, 1), 0.1), k=0.3)
    f.add(Ellipsoid((0, -1.1, 10.7), (2.3, 1.6, 1.6)), k=0.5)  # belly
    f.sub(Ellipsoid((0, -2.85, 10.45), (0.26, 0.5, 0.2)), k=0.12)  # navel
    for z, w in ((11.55, 1.5), (9.85, 1.7)):  # belly creases
        P = [(-w, -1.7, z + 0.15), (-w * 0.5, -2.5, z - 0.1), (0, -2.75, z - 0.18), (w * 0.5, -2.5, z - 0.1), (w, -1.7, z + 0.15)]
        f.sub(_limb(P, [0.1, 0.2, 0.22, 0.2, 0.1], 5), k=0.15)
    for s in (-1, 1):  # ribs running back from the breast
        for i in range(3):
            z = 14.3 - 0.85 * i
            f.add(_limb([(s * 1.3, -2.1, z), (s * 2.2, -1.5, z - 0.15), (s * 2.95, -0.4, z + 0.1)], [0.3, 0.3, 0.22], 5), k=0.2)


def _girdle(f, rng, seed):
    """Deerskin girdle: hanging folds with the hair on, a torn hem that is higher in front over the knee."""
    nz, nf = Noise2(1.3, seed + 20), Noise3(0.45, seed + 21)

    def fn(X, Y, Z):
        x, y = X, Y - 0.6
        a = np.arctan2(x, -y)  # 0 in front
        r = np.hypot(x, y)
        z = np.clip((9.9 - Z) / 3.6, 0, 1.2)
        fold = np.sqrt(np.sin(4.5 * a + 0.5 * np.sin(2 * a) + 0.4) ** 2 + 0.06)
        R = 2.85 + 0.75 * z + 0.95 * z * np.exp(-(a / 0.75) ** 2) - 0.55 * z * fold + 0.15 * nz(4 * a, Z)
        fur = _pick(0.09, 0.07) * np.sin(_pick(34, 18) * a + 2.0 * np.sin(1.9 * Z + 3 * a)) * np.clip(1.5 * z, 0.2, 1)
        hem = 7.35 + 0.55 * np.exp(-(a / 0.5) ** 2) + _pick(0.42, 0.25) * np.sin(7 * a + 1.0) + _pick(0.28, 0.0) * np.sin(13 * a)
        return smax(smax(r - R - fur, hem - Z, 0.2), Z - 10.1, 0.3) * 0.65
    f.add(Func(fn, (-4.6, -4.6, 5.8), (4.6, 5.2, 10.2)), k=0.1)
    th = np.linspace(0, 2 * math.pi, 49)
    for ph in (0, math.pi):  # twisted thong
        P = [((3.02 + 0.2 * math.cos(9 * t + ph)) * math.sin(t), 0.45 - (3.05 + 0.2 * math.cos(9 * t + ph)) * math.cos(t),
              9.75 + 0.22 * math.sin(9 * t + ph)) for t in th]
        f.add(_limb(P, [_pick(0.3, 0.4)] * 2, 3), k=0.03)
    for x, s, dz in ((-1.75, -1, 0.0), (-2.6, -1, 0.7), (2.35, 1, 0.3)):  # deer shanks hanging from it
        y = 0.45 - math.sqrt(max(3.35 ** 2 - x * x, 0.1)) - 0.25
        r = _pick(0.36, 0.52)
        p = [V([x, y, 9.8]), V([x + 0.1 * s, y - 0.3, 8.6 + dz]), V([x + 0.15 * s, y - 0.1, 7.5 + dz])]
        f.add(_limb(p, [r * 1.35, r, r * 1.05], 5), k=_pick(0.08, 0.3))
        f.add(Sphere(p[1], r * 1.25), k=0.12)
        for t in (-1, 1):  # cloven hoof
            f.add(_limb([p[2] + (t * 0.17, 0, 0), p[2] + (t * 0.24, -0.25, -0.75)], [r * 0.95, r * 0.72], 3), k=0.03)


def _mantle(f, rng):
    """Cloak solid behind the trunk, then rows of overlapping feathers laid on it from the hem up."""
    P = [(0, 1.75, 8.3), (0, 1.6, 9.4), (0, 1.35, 11.0), (0, 1.15, 13.0), (0, 0.85, 14.8), (0, 0.25, 15.9)]
    f.add(Skin(P, [3.45, 3.55, 3.75, 3.85, 3.4, 2.1], [2.35, 2.45, 2.7, 2.75, 2.4, 1.6], (0, -1.0, 0)), k=0.12)
    todo = []
    rows = _pick(8, 6)
    for i, z in enumerate(np.linspace(9.5, 16.0, rows)):
        q = i / (rows - 1)
        cy = float(np.interp(z, [p[2] for p in P], [p[1] for p in P]))
        am = math.radians(108 + 34 * q)
        n = int(round(_pick(11, 7) - _pick(2, 0) * q ** 3))
        for j in range(n + i % 2):
            a = am * (2 * (j + 0.5) / (n + i % 2) - 1) + rng.uniform(-0.04, 0.04)
            o = V([math.sin(a), math.cos(a), 0.0])
            s = f.surface_point((0, cy, z), o + (0, 0, 0.12 * q), 7.0)
            if s is None:
                continue
            L = (3.3 - 0.7 * q) * rng.uniform(0.85, 1.2)
            W = (1.12 - 0.12 * q) * rng.uniform(0.92, 1.08) * _pick(1.0, 1.35)
            tilt = 0.08 + 0.5 * max(0.0, q - 0.55)
            tw = rng.uniform(-0.24, 0.24)
            d = _n(V([0, 0, -1.0]) + o * tilt + V([math.cos(a), -math.sin(a), 0]) * tw)
            todo.append((s - o * 0.12 + (0, 0, 0.3), d, o + V([math.cos(a), -math.sin(a), 0]) * rng.uniform(-0.25, 0.25), L, W, 0.12 + 0.05 * (i == 0)))
    m = _pick(13, 8)  # the ruff, spread over the shoulders round the neck
    for j in range(m):
        a = math.radians(150) * (2 * (j + 0.5) / m - 1)
        o = V([math.sin(a), math.cos(a), 0.0])
        s = f.surface_point((0, 0.1, 16.9), o, 6.0)
        if s is not None:
            d = _n(o * 0.9 + (0, 0, -0.3 - 0.35 * (j % 2)))
            todo.append((s - d * 0.7, d, V([0, 0, 1.0]) + o * 0.3, 2.9 * rng.uniform(0.9, 1.1), _pick(1.05, 1.35), 0.1))
    for s, d, o, L, W, c in todo:
        f.add(_feather(s, d, o, L, W, _pick(0.39, 0.67), c), k=_pick(0.03, 0.08))


# ------------------------------------------------------------------ arm and flail
HAND = V([4.9, -5.2, 17.0])
HD = _n((0.3, 0.42, 0.85))  # the haft, butt to head


def _arm(f, rng):
    sh, el = V([0.15, -2.1, 13.0]), V([3.9, -5.7, 12.3])
    # muscles of the breast gather into the root of the arm
    f.add(Ellipsoid(sh + (0.1, -0.1, 0), (1.75, 1.15, 1.6)), k=0.45)
    for a in (150, 115, 200, 240, 300, 40):
        o = V([math.cos(math.radians(a)), 0, math.sin(math.radians(a))])
        f.add(_limb([sh + o * 2.35 + (0, 0.75, 0), sh + o * 1.2 + (0, -0.35, 0), sh + (0.5, -0.9, 0)], [0.35, 0.52, 0.55], 5), k=0.16)
    f.add(_limb([sh, sh * 0.5 + el * 0.5 + (0, 0, -0.05), el], [1.45, 1.12, 0.95], 8), k=0.3)
    m = sh * 0.45 + el * 0.55
    _u, _v, w = frame(el - sh)
    up = _n(V([0, 0, 1.0]) - w * w[2])
    B = np.column_stack([np.cross(up, w), up, w])
    f.add(Ellipsoid(m + up * 0.55, (0.85, 0.8, 1.55), B), k=0.15)  # biceps
    f.add(Ellipsoid(m - up * 0.5, (0.8, 0.7, 1.5), B), k=0.15)  # triceps
    f.add(Ellipsoid(el - (0.0, 0.25, 0.4), (0.62, 0.65, 0.6)), k=0.2)  # elbow
    fa = HAND - el
    f.add(Skin([el, el + fa * 0.3 + (0.15, -0.2, 0), el + fa * 0.65, HAND - _n(fa) * 0.5], [0.95, 1.2, 0.85, 0.68], [0.9, 1.05, 0.75, 0.62], (0, -1.0, 0),
               _hair(_pick(22, 12), _pick(0.13, 0.1), 1.6, 0.7), 0.2), k=0.2)
    for j in range(_pick(9, 5)):  # shaggy locks off the forearm
        t = rng.uniform(0.02, 0.6)
        a = rng.uniform(math.radians(-60), math.radians(120))
        o = V([math.cos(a) * 0.9, math.sin(a) * 0.9, 0])
        p = el + fa * t + o * 0.85
        f.add(_limb([p, p + o * 0.4 - (0, 0, 0.35), p + o * 0.5 - (0, 0, 1.0)], [0.42, 0.4, _pick(0.3, 0.5)], 4), k=0.1)
    f.add(_limb([sh + (1.1, -1.7, 0.95), m + up * 1.25, el + (-0.35, -0.5, 0.75), el + fa * 0.25 + (-0.3, -1.1, 0), el + fa * 0.55 + (0.1, -0.85, 0), HAND - fa * 0.18 + (0, -0.6, 0)],
                [0.16, 0.2, 0.19, 0.17, 0.16], 7), k=0.08)  # vein
    # fist: the palm behind the haft (toward the body), four fingers over the front, thumb across them
    h, d = HAND, HD
    ot = _n(V([0.45, -0.85, 0.1]) - d * float(np.dot((0.45, -0.85, 0.1), d)))  # knuckle side
    sd = np.cross(d, ot)
    f.add(Ellipsoid(h - sd * 0.75 + ot * 0.1, (0.72, 1.0, 1.3), np.column_stack([sd, ot, d])), k=0.2)
    f.add(_limb([HAND - _n(fa) * 1.1, h - sd * 0.75], [0.7, 0.8], 3), k=0.25)
    fr = _pick(0.37, 0.48)
    for i in range(4):
        c = h + d * (1.02 - 0.68 * i)
        P = [c - sd * 0.85 + ot * 0.35, c - sd * 0.7 + ot * 1.0, c + sd * 0.45 + ot * 0.9, c + sd * 0.88 + ot * 0.2, c + sd * 0.6 - ot * 0.4]
        f.add(_limb(P, [fr * 1.08, fr * 1.12, fr, fr, fr * 0.92], 5), k=0.05)
        f.add(Sphere(P[1], fr * 1.18), k=0.06)
    f.add(_limb([h - sd * 0.8 - ot * 0.3 + d * 0.5, h - ot * 0.95 + d * 0.95, h + sd * 0.75 - ot * 0.65 + d * 0.85], [0.5, 0.44, 0.4], 5), k=0.08)


def _apple(f, c, stem, rng):
    """Iron apple: dimpled at the stem, with studs round it."""
    c, (u, v, w) = V(c, float), frame(stem)
    r = _pick(1.12, 1.4)

    def fn(X, Y, Z):
        o = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(o[k] * q[k] for k in range(3)) for q in (u, v, w))
        h, a = np.hypot(x, y), np.arctan2(y, x)
        R = r * (1 + 0.05 * np.cos(5 * a) * np.clip(-z, 0, 1))
        return (np.sqrt(h * h + (z * 1.06) ** 2) - R + 0.32 * np.exp(-(h / 0.42) ** 2)) * 0.8
    f.add(Func(fn, c - r - 0.25, c + r + 0.25), k=0.02)
    n = _pick(6, 5)
    for ring, z in ((0, 0.3), (1, -0.55)):
        for j in range(n - ring):
            a = 2 * math.pi * (j + 0.5 * ring) / (n - ring) + 0.3
            o = _n(u * math.cos(a) + v * math.sin(a) + w * z)
            f.add(Cone(c + o * (r - 0.25), c + o * (r + _pick(0.42, 0.28)), _pick(0.45, 0.6), _pick(0.3, 0.54)), k=0.03)


def _flail(f, rng):
    a, b = HAND - HD * 2.0, HAND + HD * 5.2
    r = _pick(0.5, 0.58)
    f.add(_limb([a, HAND, b], [r, r, r * 1.15], 4), k=0.04)
    f.add(Sphere(a, r * 1.4), k=0.05)
    for t in (0.35, 3.0, 3.5, 4.4):  # iron bands (the first at the butt)
        p = a + HD * 0.45 if t < 1 else HAND + HD * t
        f.add(_ring(p, HD, r * 1.05, _pick(0.2, 0.25)), k=0.03)
    f.add(_limb([b - HD * 0.3, b + HD * 0.35], [r * 1.65, r * 1.65], 3), k=0.05)  # the head cap that the chains hang from
    T = b + HD * 0.4
    hw, wire = _pick(0.52, 0.6), _pick(0.32, 0.54)
    hl = _pick(0.86, 0.95)
    ends = [((9.3, 0.6, 20.2), (8.7, -1.7, 22.7)), ((7.9, 5.2, 18.6), (8.0, 1.6, 22.2)), ((4.0, 6.8, 20.2), (5.6, 2.2, 23.2)), ((0.2, 3.6, 22.6), (3.6, 0.2, 24.0))]
    for e, mid in ends[:_pick(4, 2)] + ends[_pick(4, 3):]:  # one chain fewer in FDM
        e, mid = V(e), V(mid)
        C = _curve([T, mid, e], 40)
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
        end = s[-1] - _pick(1.1, 1.35)
        n = max(3, int(round(end / (2 * (hl - wire * 0.85)))))
        for j in range(n):
            q = 0.25 + (end - 0.05) * (j + 0.35) / n
            p = V([np.interp(q, s, C[:, k]) for k in range(3)])
            p2 = V([np.interp(q + 0.2, s, C[:, k]) for k in range(3)])
            u, v, w = frame(p2 - p)
            f.add(_link(p, w, u + v if j % 2 else u - v, end / n * 0.5 + wire * 0.75, hw, wire), k=0.02)
        _apple(f, e, C[-12] - C[-1], rng)
        f.add(_limb([e, e + _n(C[-12] - C[-1]) * 1.15], [_pick(0.42, 0.55)] * 2, 3), k=0.05)


# ------------------------------------------------------------------ head
def _head(f, L, rng):
    s0 = L.s
    lm = lambda P, r, n=6: _limb([L.p(q) for q in P], [q * s0 for q in r], n)  # noqa: E731
    f.add(L.ell((0, 0.25, 0.4), (1.72, 1.95, 1.75)), k=0.5)
    f.add(L.ell((0, -0.75, -1.1), (1.55, 1.35, 1.0)), k=0.45)  # jaw
    f.add(L.ell((0, -1.75, -1.72), (0.75, 0.55, 0.5)), k=0.3)  # chin
    for s in (-1, 1):
        f.add(L.ell((s * 1.25, -0.95, -0.6), (0.5, 0.55, 0.36)), k=0.45)  # cheekbones
    # the eye: socket, ball, iris, pupil, heavy lids
    lip = _pick(0.0, 0.12)  # extra radius of lids and lips
    e = V([0, -1.2, 0.42])
    f.sub(L.ell(e + (0, -0.45, 0), (1.3, 0.75, 1.0)), k=0.2)
    f.add(L.ell(e, (1.05, 1.02, 1.0)), k=0.02)
    f.add(_ring(L.p(e + (0.0, -0.86, -0.05)), L.R @ (0, 1.0, 0.05), 0.47 * s0, 0.13 * s0), k=0.03)
    f.sub(L.ell(e + (0.0, -1.08, -0.05), (_pick(0.26, 0.3),) * 3), k=0.02)
    f.add(lm([(-1.32, -1.2, 0.4), (-0.75, -1.85, 1.06), (0.0, -2.1, 1.12), (0.75, -1.85, 1.06), (1.32, -1.2, 0.4)], [0.2 + lip, 0.28 + lip, 0.3 + lip, 0.28 + lip, 0.2 + lip]), k=0.04)
    f.add(lm([(-1.32, -1.2, 0.38), (-0.7, -1.85, -0.22), (0.0, -2.05, -0.38), (0.7, -1.85, -0.22), (1.32, -1.2, 0.38)], [0.2, 0.22, 0.24, 0.22, 0.2]), k=0.05)
    f.sub(lm([(-1.0, -1.5, -0.3), (-0.55, -1.95, -0.66), (0.0, -2.2, -0.72)], [0.06, 0.12, 0.06]), k=0.08)  # bag under it
    f.sub(lm([(1.0, -1.5, -0.3), (0.55, -1.95, -0.66), (0.0, -2.2, -0.72)], [0.06, 0.12, 0.06]), k=0.08)
    # one brow right across, knotted down in the middle, of bristling locks
    f.add(lm([(-1.7, -0.75, 1.0), (-1.05, -1.45, 1.7), (0.0, -1.85, 1.42), (1.05, -1.45, 1.7), (1.7, -0.75, 1.0)], [0.3, 0.4, 0.44, 0.4, 0.3]), k=0.12)
    for j in range(_pick(9, 5)):
        t = 2 * j / (_pick(9, 5) - 1) - 1
        p = V([1.4 * t, -1.95 + 0.85 * t * t, 1.6 + 0.3 * abs(t) - 0.42 * t ** 4])
        d = V([0.95 * np.sign(t) * abs(t) ** 0.4, -0.12 + 0.3 * abs(t), 0.16 + 0.22 * (j % 2)])
        f.add(lm([p, p + d * 0.45, p + d * 0.85 + (0, 0, 0.18)], [_pick(0.3, 0.42), _pick(0.28, 0.42), _pick(0.25, 0.42)], 4), k=0.05)
    for i in range(2):  # furrows of the forehead
        z = 2.2 + 0.3 * i
        f.sub(lm([(-1.0, -1.25 + 0.3 * i, z + 0.05), (0, -1.68 + 0.33 * i, z - 0.12), (1.0, -1.25 + 0.3 * i, z + 0.05)], [0.06, 0.13, 0.06]), k=0.08)
    # broken nose
    f.add(lm([(0.0, -2.05, -0.22), (0.16, -2.55, -0.5), (-0.04, -2.75, -0.82)], [0.34, 0.42, 0.46]), k=0.12)
    for s in (-1, 1):
        f.add(L.ell((s * 0.46 - 0.02, -2.4, -0.86), (0.36, 0.42, 0.3)), k=0.08)
        f.sub(L.ell((s * 0.3 - 0.02, -2.72, -1.06), (_pick(0.16, 0.12), _pick(0.24, 0.14), _pick(0.17, 0.12))), k=0.04)
        f.sub(lm([(s * 0.72, -2.15, -0.72), (s * 1.12, -1.95, -1.1), (s * 1.42, -1.35, -1.62)], [0.06, 0.15, 0.06]), k=0.1)  # sneer folds
    # snarl: a wide crooked mouth, gums, separate teeth, tusks up from the lower jaw
    f.sub(L.ell((0, -1.95, -1.52), (1.15, 0.85, 0.56), rot_matrix(0, 4, 0)), k=0.08)
    f.add(lm([(-1.25, -1.45, -1.5), (-0.7, -2.05, -0.98), (0, -2.24, -1.02), (0.7, -2.05, -1.06), (1.25, -1.45, -1.6)], [0.18 + lip, 0.2 + lip, 0.2 + lip, 0.2 + lip, 0.18 + lip]), k=0.05)
    f.add(lm([(-1.25, -1.45, -1.5), (-0.65, -2.0, -2.06), (0, -2.15, -2.12), (0.65, -2.0, -2.08), (1.25, -1.45, -1.6)], [0.18 + lip, 0.22 + lip, 0.24 + lip, 0.22 + lip, 0.18 + lip]), k=0.05)
    if config.FDM:  # one row of teeth as a solid band with grooves: single teeth would be under 1 mm
        f.add(lm([(-0.8, -1.7, -1.35), (0, -2.0, -1.38), (0.8, -1.7, -1.35)], [0.42, 0.44, 0.42]), k=0.05)
        for x in (-0.42, 0.0, 0.42):
            f.sub(lm([(x, -2.55, -0.9), (x, -2.55, -1.9)], [0.17, 0.17], 2), k=0.05)
    n = _pick(5, 0)
    for j in range(n):
        t = 2 * (j + 0.5) / n - 1
        x, y = 0.86 * t, -2.1 + 0.52 * t * t
        r = 0.23 * rng.uniform(0.97, 1.12)
        f.add(lm([(x, y, -1.0), (x, y, -1.36 - rng.uniform(0, 0.14))], [r, r * 0.85], 2), k=0.02)
        if j not in (0, n - 1):
            f.add(lm([(x * 0.9, y + 0.05, -2.08), (x * 0.9, y + 0.03, -1.78)], [r, r * 0.8], 2), k=0.02)
    for s, h in ((-1, 0.78), (1, 0.62)):
        f.add(lm([(s * 0.74, -1.98, -2.0), (s * 0.86, -2.22, -1.4), (s * 0.84, -2.22, -1.85 + h * 1.35)], [0.3, 0.27, _pick(0.25, 0.42)], 5), k=0.03)
    for s in (-1, 1):  # tattered pointed ears
        up, o = L.R @ (0, 0.35, 1.0), L.R @ (s * 1.0, 0.5, 0.35)
        c0 = L.p((s * 1.5, 0.15, -0.05))
        f.add(_limb([c0, c0 + o * 0.9 * s0, c0 + (o * 2.0 + up * 0.35) * s0], [0.62, 0.68, _pick(0.36, 0.56)], 6), k=0.12)
        f.sub(_limb([c0 + (o * 0.35 + L.R @ (0, -0.62, 0)) * s0, c0 + (o * 1.35 + up * 0.15 + L.R @ (0, -0.6, 0)) * s0], [_pick(0.32, 0.22), _pick(0.16, 0.08)], 5), k=0.1)
    # wisps under the jaw
    for j in range(_pick(7, 5)):
        t = 2 * j / (_pick(7, 5) - 1) - 1
        p = V([1.15 * t, -1.85 + 0.9 * t * t, -1.95 + 0.25 * t * t])
        f.add(lm([p, p + (0.12 * t, -0.2, -0.6), p + (0.25 * t, -0.05, -1.15 - 0.4 * (1 - abs(t)))], [_pick(0.32, 0.45), _pick(0.3, 0.45), _pick(0.26, 0.43)], 5), k=_pick(0.08, 0.12))
    # the nape: rolls of skin and lank wisps down to the ruff
    for z in (0.55, -0.1):
        f.sub(lm([(-1.5, 1.2, z + 0.15), (-0.7, 1.95, z), (0, 2.15, z - 0.05), (0.7, 1.95, z), (1.5, 1.2, z + 0.15)], [0.08, 0.17, 0.19, 0.17, 0.08]), k=0.12)
    m = _pick(8, 5)
    for j in range(m):
        t = 2 * j / (m - 1) - 1
        a = 1.35 * t
        o = V([math.sin(a), math.cos(a), 0])
        w = 0.25 * math.sin(3.1 * j)
        c = V([0, 0.3, 0])
        f.add(lm([c + o * 1.35 + (0, 0, 1.45), c + o * (2.1 + 0.12 * (j % 2)) + (0, 0, 0.6), c + o * 2.4 + (w, 0, -0.4), c + o * 2.75 + (w * 0.4, 0, -1.2 + 0.3 * (j % 2))],
                 [0.36, 0.38, _pick(0.34, 0.44), _pick(0.26, 0.43)], 6), k=0.08)
    # the tuft: a crest of hard quills from the brow to the nape
    f.add(L.ell((0, 0.35, 1.85), (0.75, 1.25, 0.45)), k=0.2)
    N = _pick(6, 4)
    for i in range(N):
        q = i / (N - 1)
        for s in ((-1, 1) if i % 2 else (0,)):
            r = V([s * 0.42, -0.65 + 2.1 * q, 1.95 - 0.35 * (2 * q - 0.8) ** 2])
            d = _n(V([s * 0.3, -0.42 + 1.1 * q, 1.0]))
            ln = (2.7 + 0.8 * math.sin(math.pi * min(1, q + 0.25))) * (1.0 if s == 0 else 0.84)
            f.add(_feather(L.p(r - d * 0.2), L.R @ d, L.R @ V([s * 1.0 + 0.35, -0.6, 0.2]), ln * s0, _pick(0.66, 0.85) * s0, _pick(0.42, 0.6), 0.0, 0.985), k=0.05)


# ------------------------------------------------------------------ build
def build(seed=4407):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 25.8), config.vox(0.085))
    rng = np.random.default_rng(seed)
    f.add(_ground(seed))
    f.add(_crag(ROCK, 4.6, 2.75, seed + 3, 10), k=0.15)
    f.add(_crag((-6.6, 3.6), 2.2, 1.9, seed + 6, 7, 0.0), k=_pick(0.15, 0.6))
    f.add(_crag((2.4, 6.6), 1.8, 1.3, seed + 9, 7, 0.0), k=0.1)
    f.add(Ellipsoid((-5.7, -5.7, 0.6), (2.0, 1.9, 1.0)), k=0.3)  # turf under the targe
    _targe(f, (-5.6, -6.0, 1.75), (-0.25, -0.62, 0.8))
    _claymore(f, (6.3, 5.4, 0.3), (0.1, 0.05, 1.0), (0.6, -1.0, 0))
    for c, n, h in (((6.6, -5.4), 7, 2.3), ((-8.4, -0.4), 6, 1.9), ((-3.4, 8.2), 7, 2.3), ((8.7, 0.6), 6, 1.8), ((1.6, -8.4), 5, 1.5)):
        _heather(f, c, n, h, rng)
    _leg(f, rng)
    _trunk(f)
    _girdle(f, rng, seed)
    _mantle(f, rng)
    _arm(f, rng)
    _flail(f, rng)
    L = Local((-0.35, -2.5, 17.3), rot_matrix(-9, -5, -8), 1.26)
    f.add(_limb([(0, -0.3, 15.3), L.p((0, 0.6, -0.4))], [2.0, 1.75], 4), k=0.4)  # bull neck
    _head(f, L, rng)
    HEAD_TOP = float(L.p((0, 0.25, 2.15))[2])
    # ---- keep it on the plate, then seat it
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, np.broadcast_to(np.hypot(X, Y) - (R_top - 0.15), f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(-0.6 - Z, f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[np.abs(f.d) < 1e-4] = 1e-4
    m = f.to_manifold()
    parts = sorted(m.decompose(), key=lambda p: -p.volume())
    if len(parts) > 1:
        print("loose pieces dropped:", [(round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts[1:]])
    return bevel_base(META["diam"]) + parts[0].simplify(0.005).translate((0, 0, H))


def measure_height(m):
    """Top of the skull, without the tuft, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fachan.py",
#  "items": [
#   {"id": "detail:fachan", "name": "Fachan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/fachan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["hills", "mountain"],
#     "features": ["broken claymore", "broken targe", "feather tuft", "heather", "one arm from the chest", "one eye", "one leg", "tusks"],
#     "gear": ["deerskin girdle", "feather mantle"],
#     "origin": ["irish", "scottish"],
#     "pose": ["crouched on its one leg on a crag, whirling a chain flail"],
#     "race": ["fachan"],
#     "role": ["glen guardian"],
#     "weapons": ["chain flail"]}}
#  ]}
# ///
