"""Ushi-oni, Large, 50 mm base: the ox demon of western Japan's coasts, a bull-headed, fanged giant on the body of a
spider, that comes out of the surf to take fishermen.

Second detail pass, sculpted from scratch:
- Pose: it hauls itself over the tide rocks, forequarters high, bellowing, both forelegs thrown up to strike and one of
  the second pair crushing the bow of a fishing boat.
- Head: much larger than before. Wide, sweeping, ridged horns, a furrowed brow over bulging eyes, flared
  nostrils with a ring, a gaping mouth with ox teeth, tusks above and below, tongue and strings of spittle; a shaggy
  mane and beard.
- Body: a high spider's abdomen in bands of fur locks with bald, ringed skin between, on a furred thorax; eight jointed
  legs with muscle, joint collars, combs of bristles and a great hooked claw each.
- Base: bedded shore rocks in a running swell, the broken bow with its split planks and frames, an oar, a straw hat, a
  basket with its catch spilled, kelp, barnacles and limpets.
In FDM the bristles, claws and kelp are thicker, and the fine fur, wood grain, barnacle pits and small teeth are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.sazae_oni import _kelp
from detailed.tengu import _rock
from detailed.yokaikit import A, axes, finish, straw_hat, top_at

META = {"name": "Ushi-oni", "diam": 50.0, "size": "L", "height": 32.9, "color": (92, 74, 64)}
TAGS = {"category": "monster", "race": "ushi-oni", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["horns", "claws", "bite"], "gear": [], "armor": "none",
        "features": ["ox head", "spider body", "eight legs", "horns", "fangs", "hair ruff", "broken boat", "shore rocks"],
        "pose": "hauling itself over the shore rocks, bellowing, forelegs raised, a claw through a fishing boat"}

HEAD = Local((0.6, -8.6, 18.2), rot_matrix(-15, -6, -12), 1.05)
THORAX = [(0.0, 5.5, 13.0), (0.1, 1.5, 13.6), (0.2, -2.5, 14.8), (0.4, -6.0, 16.6)]
# coxa, knee, ankle, claw tip for each leg; right side x < 0
LEGS = [((3.4, -3.6, 14.6), (10.4, -7.6, 24.0), (14.4, -15.0, 24.4), (13.0, -19.4, 17.6), "strike"),
        ((-3.4, -3.6, 14.6), (-11.6, -6.6, 22.4), (-15.6, -13.6, 21.0), (-13.8, -17.4, 13.8), "strike"),
        ((4.2, -0.8, 13.4), (13.6, -3.4, 17.6), (14.6, -10.2, 9.4), (13.6, -12.9, 3.0), "plant"),
        ((-4.2, -0.8, 13.4), (-13.6, -1.6, 17.0), (-19.4, -4.4, 7.2), (-20.4, -5.8, 1.6), "plant"),
        ((4.2, 2.2, 13.0), (14.0, 4.0, 17.2), (20.0, 5.0, 7.0), (20.9, 5.2, 1.4), "plant"),
        ((-4.2, 2.2, 13.0), (-14.0, 5.4, 17.0), (-19.4, 8.4, 7.0), (-20.0, 9.0, 1.4), "plant"),
        ((3.2, 5.0, 12.6), (11.2, 11.6, 16.6), (14.2, 17.2, 6.4), (14.4, 18.4, 1.0), "plant"),
        ((-3.2, 5.0, 12.6), (-10.6, 12.6, 16.4), (-12.2, 18.6, 6.4), (-12.2, 19.8, 1.0), "plant")]


# ------------------------------------------------------------------ shore
def _sea(f, R, seed):
    pick = config.fdm_pick
    n1, n2 = Noise3(5.0, seed), Noise3(1.5, seed + 1)

    def fn(X, Y, Z):
        O = 0 * Z
        r = np.sqrt(X * X + Y * Y)
        a = np.arctan2(Y - 1, X)
        n = n1(X, Y, O)
        w = ((r + 1.5 * n + 0.8 * np.sin(3 * a)) / 3.9) % 1.0
        crest = w ** 2.2 * np.clip((1 - w) / 0.14, 0, 1)
        h = 0.35 + 1.25 * crest + 0.22 * n + pick(0.08, 0) * np.sin(12 * w + 4 * n2(X, Y, O)) * (1 - w)
        return (Z - 0.05 - h * np.clip((R - 0.25 - r) / 1.2, 0, 1)) * 0.65
    f.add(Func(fn, (-R, -R, -0.7), (R, R, 2.4)))


def _boat(f, B):
    """Bow of a fishing boat, broken off amidships: local x runs to the stem, z up."""
    pick = config.fdm_pick
    L, th = 10.8, pick(0.5, 0.62)
    nz = Noise3(0.35, 5)

    def loc(X, Y, Z):
        q = (X - B.c[0], Y - B.c[1], Z - B.c[2])
        return (B.R[0, i] * q[0] + B.R[1, i] * q[1] + B.R[2, i] * q[2] for i in range(3))

    def fn(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        rake = 0.35 * z
        u = np.clip((x - rake) / L, 0, 1)
        w = 3.6 * np.sqrt(np.clip(1 - u ** 2.2, 0, 1)) * (0.62 + 0.38 * np.clip(z / 3.6, 0, 1))
        plank = 0.0 if config.FDM else 0.2 * np.clip(1 - np.abs((z / 1.3) % 1 - 0.5) * 2 / 0.22, 0, 1) - 0.06 * nz(x * 0.1, y, z)
        out = np.maximum(np.abs(y) - w, x - rake - L) * 0.8 + 0.5 * plank
        inn = np.maximum(np.abs(y) - w + 2 * th, x - rake - L + 1.8) * 0.8
        hollow = np.maximum(inn, 0.8 - z)
        top = z - 3.7 - 1.5 * u * u
        jag = -x + 0.9 * np.sin(2.1 * z + 1.0) + 0.7 * np.sin(4.4 * y + 2 * z)
        return np.maximum(np.maximum(np.maximum(out, -hollow), np.maximum(top, -z - 0.6)), jag)
    P = A([B.p((x, y, z)) for x in (-1.6, L + 2.4) for y in (-3.9, 3.9) for z in (-0.8, 5.6)])
    f.add(Func(fn, P.min(0), P.max(0)), k=0.05)
    # gunwales, stem post, frames
    for s in (-1, 1):
        G = [B.p((x + 0.35 * 3.7, s * (3.6 * math.sqrt(max(1 - (x / L) ** 2.2, 0)) - 0.35), 3.7 + 1.5 * (x / L) ** 2)) for x in (0.2, 3.0, 5.6, 8.0, 9.7, 10.6)]
        f.add(_limb(G, [pick(0.5, 0.62)] * 6, 5), k=0.05)
        for x in (1.7, 4.2, 6.7):
            w = 3.6 * math.sqrt(1 - (x / L) ** 2.2)
            f.add(_limb([B.p((x, 0, 0.8)), B.p((x + 0.3, s * (w * 0.62 - 0.9), 1.0)), B.p((x + 1.0, s * (w - 1.05), 3.4))], [pick(0.42, 0.58)] * 3, 5), k=0.05)
    f.add(_limb([B.p((L - 0.3, 0, -0.3)), B.p((L + 1.0, 0, 2.6)), B.p((L + 2.4, 0, 6.2))], [0.75, 0.72, 0.6], 5), k=0.08)
    f.add(B.box((8.0, 0, 3.6), (0.7, 2.3, 0.35), 0.12), k=0.05)  # thwart
    # planks sprung where the claw went through
    for x, y, a, ln in ((5.6, 2.4, 40, 3.2), (3.9, 3.1, 75, 2.6), (6.9, 1.6, 15, 2.4), (0.0, -2.2, 200, 2.6), (-0.2, 2.0, 160, 2.8)):
        t = math.radians(a)
        d = _n(A([0.8 * math.cos(t), math.sin(t) * 0.8, 0.75]))
        c = B.p(A([x, y, 2.6]) + d * ln * 0.4)
        f.add(Box(c, (ln * 0.62, pick(0.55, 0.62), pick(0.32, 0.57)), 0.1, B.R @ axes(d)[:, [2, 0, 1]]), k=0.05)


def _shore(f, rng, seed):
    pick = config.fdm_pick
    # oar, snapped
    a, b = A([-20.0, -9.6, 1.6]), A([-10.6, -19.4, 2.0])
    d = _n(b - a)
    f.add(_limb([a, (a + b) / 2, b], [0.62, 0.6, 0.6], 4), k=0.08)
    f.add(Box(b + d * -1.0 + A([0, 0, 0.1]), (3.2, 1.15, pick(0.42, 0.55)), 0.3, np.stack([d, _n(np.cross((0, 0, 1), d)), A([0, 0, 1])], 1)), k=0.15)
    for j in range(pick(4, 3)):
        f.add(Cone(a + rng.uniform(-0.25, 0.25, 3), a - d * rng.uniform(1.0, 2.2) + A([0, 0, 0.25 * j]), 0.45, pick(0.3, 0.57)), k=0.05)
    # hat on the rock
    p = top_at(f, -8.6, -13.6, reach=8)
    straw_hat(f, p + A([0, 0, 0.5]), rot_matrix(16, 12, 0), 3.4, 1.9)
    # basket on its side, fish spilled out
    c, ax = top_at(f, 0.4, -18.4, reach=6) + A([0, 0, 1.5]), _n(A([-0.75, -0.55, 0.12]))
    M = axes(ax, (0, 0, 1))

    def basket(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        r, t = np.sqrt(x * x + y * y), np.arctan2(y, x)
        w = 2.0 + 0.16 * z
        weave = pick(0.13, 0.0) * np.sin(9 * t) * np.sin(2 * math.pi * z / 1.1)
        return np.maximum(np.maximum(r - w - weave, np.abs(z) - 2.1), -np.maximum(r - w + pick(0.75, 1.15), 0.9 - z)) * 0.85
    f.add(Func(basket, c - 3.4, c + 3.4), k=0.06)
    f.add(Torus(c + ax * 2.0, ax, 2.2, pick(0.42, 0.55)), k=0.06)
    for x, y, yaw, s in ((-3.2, -20.0, 200, 1.0), (-4.6, -17.4, 120, 0.85), (-0.9, -21.8, 250, 0.9), (-2.0, -18.8, 170, 0.8)):
        p = top_at(f, x, y, reach=6)
        F = Local(p + A([0, 0, 0.35]), rot_matrix(10, 0, yaw), s)
        f.add(F.ell((0, 0, 0), (1.9, 0.62, 0.75)), k=0.05)
        f.add(_limb([F.p((-1.4, 0, 0)), F.p((-2.2, 0, 0.35)), F.p((-2.9, 0, 0.9))], [0.5 * s, 0.4, pick(0.32, 0.57)], 3), k=0.1)
        f.add(_limb([F.p((-1.8, 0, 0)), F.p((-2.4, 0, -0.1)), F.p((-3.0, 0, -0.35))], [0.45 * s, 0.4, pick(0.32, 0.57)], 3), k=0.1)
        if not config.FDM:
            for q in (-1, 1):
                f.sub(F.sphere((1.35, q * 0.5, 0.22), 0.16), k=0.03)
                f.sub(_limb([F.p((0.85, q * 0.66, 0.6)), F.p((0.65, q * 0.72, 0)), F.p((0.85, q * 0.66, -0.5))], [0.07, 0.12, 0.07], 3), k=0.03)
    # kelp over the rocks
    for i, (x, y, a, ln) in enumerate(((-9, 3, 200, 7), (9.5, 7.5, 20, 6.5), (-6, 12, 120, 7), (5, 14.5, 70, 6.5), (-15, -10.5, 230, 6), (8.5, -4, -60, 6), (-3, -11, 260, 6))):
        t = math.radians(a)
        P = []
        for k in np.linspace(0, 1, 5):
            q = A([x + math.cos(t) * ln * k + 0.8 * math.sin(5 * k + i), y + math.sin(t) * ln * k + 0.8 * math.cos(4 * k + i)])
            P.append(top_at(f, q[0], q[1], reach=9) + A([0, 0, 0.25]))
        f.add(_kelp(P, A([-math.sin(t), math.cos(t), 0]), 0.95, 0.3, pick(0.36, 0.56), i), k=0.12)
    # barnacles and limpets
    n = 0
    for i in range(400):
        x, y = rng.uniform(-21, 21, 2)
        if math.hypot(x, y) > 21.5:
            continue
        p = top_at(f, x, y, reach=9)
        if p[2] < 1.9 or p[2] > 9:
            continue
        r = rng.uniform(0.5, 0.95)
        f.add(Cone(p - A([0, 0, 0.3]), p + A([0, 0, r * 0.75]), r, r * 0.6), k=0.08)
        if not config.FDM and r > 0.62:
            f.sub(Sphere(p + A([0, 0, r * 1.35]), r * 0.42), k=0.04)
        n += 1
        if n > 44:
            break


# ------------------------------------------------------------------ the beast
def _along(P, rs, t):
    """Point, direction and radius at the fraction t of the path P."""
    C = CubicSpline(np.linspace(0, 1, len(P)), A(P))
    return C(t), _n(C(t, 1)), float(np.interp(t, np.linspace(0, 1, len(rs)), rs))


def _coat(f, P, rows, span, w, seed):
    """Rows of pointed fur locks lying backward over the body round the path P: (place, locks, length). span = degrees
    from the ridge of the back to the last lock on each side."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    sg = 1.0 if P[-1][1] > P[0][1] else -1.0  # the hair always points to the tail
    for j, (t, n, ln) in enumerate(rows):
        c, d, _r = _along(P, [1, 1], t)
        d = d * sg
        x = _n(np.cross(d, (0, 0, 1)))
        z = np.cross(x, d)
        m = pick(n, int(n * 0.72))
        for i in range(m):
            a = math.radians(-span + 2 * span * (i + 0.5 + 0.35 * (-1) ** j + rng.uniform(-0.2, 0.2)) / m)
            o = z * math.cos(a) + x * math.sin(a)
            p = f.surface_point(c, o, 9.0)
            if p is None:
                continue
            q = f.surface_point(c + d * 0.6 * ln, o, 9.0)
            v = _n((q - p) if q is not None else d) if q is not None and np.linalg.norm(q - p) < 1.4 * ln else d
            L = ln * rng.uniform(0.8, 1.2)
            sw = np.cross(v, o) * rng.uniform(-0.35, 0.35)
            f.add(_limb([p - o * 0.35, p + v * L * 0.35 + o * 0.28 + sw, p + v * L * 0.72 + o * 0.22 + sw * 0.4, p + v * L + o * 0.42 - sw], [w * 0.8, w, w * 0.72, pick(0.33, 0.57)], 5), k=0.12)


def _body(f, rng):
    pick = config.fdm_pick
    f.add(_limb(THORAX, [4.4, 4.9, 4.6, 3.7], 10), k=0.0)
    _coat(f, THORAX, ((0.05, 9, 3.0), (0.28, 11, 3.4), (0.5, 11, 3.6)), 105, 0.8, 1)
    # abdomen: raised and heavy, tapering to the spinnerets; tufted tiger bands with bald, ringed skin between
    P = [(0, 7.2, 13.6), (0, 10.5, 15.8), (0.1, 14.4, 16.6), (0.1, 18.2, 14.6), (0.1, 20.4, 11.4)]
    body = _limb(P, [3.0, 6.2, 7.2, 5.4, 1.9], 12)
    body.near = 4.0
    f.add(body, k=0.7)
    for t in (0.33, 0.515, 0.7, 0.86):
        c, d, r = _along(P, [3.0, 6.2, 7.2, 5.4, 1.9], t)
        for o in pick((-0.42, 0.42), (0.0,)):
            f.sub(Torus(c + d * o, d, r + 0.12, pick(0.26, 0.3)), k=0.22)
    _coat(f, P, ((0.22, 13, 3.4), (0.4, 17, 3.6), (0.455, 17, 2.9), (0.595, 17, 3.5), (0.645, 16, 2.8), (0.775, 14, 3.0), (0.82, 12, 2.4), (0.93, 9, 1.9)), 128, 0.72, 2)
    for s in (-1, 0, 1):
        f.add(_limb([(0.1 + s * 0.7, 20.6, 11.0), (0.1 + s * 1.0, 21.9, 10.0), (0.1 + s * 0.9, 22.5, 9.2)], [0.75, 0.6, pick(0.42, 0.55)], 4), k=0.25)
    # long guard hairs along the ridge of the back
    for i in range(pick(34, 18)):
        a = rng.uniform(-0.95, 0.95)
        y = rng.uniform(7.5, 19.0)
        c = A([0, y, np.interp(y, (7.2, 10.5, 14.4, 18.2, 20.4), (13.6, 15.8, 16.6, 14.6, 11.4))])
        d = A([math.sin(a), 0.15, math.cos(a)])
        p = f.surface_point(c, d, 11.0)
        if p is None:
            continue
        ln = rng.uniform(1.3, 2.3)
        o = _n(d + A([0, 0.9, 0]))
        f.add(_limb([p - d * 0.3, p + o * ln * 0.55, p + o * ln - A([0, 0, 0.2])], [pick(0.48, 0.62), pick(0.4, 0.56), pick(0.31, 0.57)], 4), k=0.1)
    # chelicerae under the throat
    for s in (-1, 1):
        f.add(_limb([(0.4 + s * 1.7, -6.0, 14.0), (0.5 + s * 2.1, -7.6, 11.8), (0.5 + s * 1.5, -7.6, 9.6)], [1.35, 1.1, pick(0.4, 0.55)], 6), k=0.3)


def _leg(f, hip, knee, ank, tip, kind, i):
    pick = config.fdm_pick
    hip, knee, ank, tip = A(hip), A(knee), A(ank), A(tip)
    up = A([0, 0, 1.0])
    d1, d2, d3 = _n(knee - hip), _n(ank - knee), _n(tip - ank)
    L1, L2 = np.linalg.norm(knee - hip), np.linalg.norm(ank - knee)
    f.add(Ellipsoid(hip, (2.0, 1.9, 1.9)), k=0.6)
    m1 = hip + d1 * L1 * 0.5 + up * 0.35
    f.add(_limb([hip, m1, knee - d1 * 0.4], [1.55, 1.75, 1.15], 7), k=0.4)
    f.add(Ellipsoid(m1 + up * 0.45, (1.35, 1.35, L1 * 0.33), axes(d1)), k=0.35)  # thigh
    f.add(Ellipsoid(knee + up * 0.1, (1.25, 1.25, 1.35), axes(d1 - d2)), k=0.7)
    k2 = knee + d2 * 2.0
    f.add(_limb([knee, k2, knee + d2 * L2 * 0.45, ank], [1.25, 1.3, 1.2, 0.85], 6), k=0.2)
    f.add(Sphere(ank, 1.05), k=0.2)
    # hooked claw: one great talon and a spur
    side = _n(np.cross(d3, up) + A([1e-3, 0, 0]))
    bow = _n(np.cross(side, d3))
    bow = bow * (1 if np.dot(bow, A([hip[0], hip[1], 0]) - A([ank[0], ank[1], 0])) < 0 else -1)
    mid = (ank + tip) / 2 + bow * 0.9
    f.add(_limb([ank, mid, tip], [1.0, 0.85, pick(0.42, 0.55)], 8), k=0.12)
    f.add(_limb([ank - bow * 0.4, ank - bow * 1.4 + d3 * 0.7, ank - bow * 1.7 + d3 * 1.8], [0.7, 0.52, pick(0.33, 0.57)], 5), k=0.15)
    # collars at the joints
    for p, d, r in ((hip + d1 * 2.1, d1, 1.72), (knee - d1 * 1.5, d1, 1.32), (knee + d2 * 1.6, d2, 1.36), (ank - d2 * 0.9, d2, 1.05)):
        f.add(Torus(p, d, r - 0.05, pick(0.33, 0.4)), k=0.15)
    if not config.FDM:  # tendon grooves in the femur
        for q in (-0.75, 0.0, 0.75):
            n = _n(np.cross(d1, up) * math.sin(q + 1.57) + np.cross(np.cross(d1, up), d1) * math.sin(q))
            c = [hip + d1 * L1 * t + n * w for t, w in ((0.36, 1.82), (0.55, 1.95), (0.75, 1.62))]
            f.sub(_limb(c, [0.08, 0.2, 0.08], 4), k=0.12)
    # comb of bristles along the back of each segment
    out = _n(np.cross(np.cross(d2, up), d2))
    for t in pick((0.26, 0.4, 0.55, 0.7, 0.84), (0.25, 0.5, 0.75)):
        r = np.interp(t, (0, 0.45, 1), (1.25, 1.2, 0.85))
        for q in (-0.75, 0.75) if not config.FDM else (0.0,):
            jt = t + 0.05 * math.sin(9 * t + 3 * q + i)
            wv = 0.35 * math.sin(23 * t + 2 * q + i)
            n = _n(out * math.cos(q + wv) + np.cross(d2, out) * math.sin(q + wv))
            m = 1.05 + 0.4 * math.sin(17 * t + q + 2 * i)
            b = knee + d2 * L2 * jt + n * r * 0.75
            e = _n(n + d2 * 0.95)
            f.add(_limb([b, b + e * 0.95 * m, b + (e * 1.6 + d2 * 0.55) * m], [pick(0.52, 0.6), pick(0.38, 0.57), pick(0.31, 0.57)], 3), k=0.08)
    for t in pick((0.36, 0.5, 0.64, 0.78), (0.4, 0.7)):
        n = _n(up - d1 * float(np.dot(up, d1)))
        for q in (-0.5, 0.5) if not config.FDM else (0.0,):
            v = _n(n * math.cos(q) + np.cross(d1, n) * math.sin(q))
            b = hip + d1 * L1 * t + v * 1.75
            e = _n(v + d1 * 0.9)
            f.add(_limb([b - v * 0.2, b + e * 0.9, b + e * 1.6 + d1 * 0.2], [pick(0.46, 0.58), pick(0.38, 0.57), pick(0.31, 0.57)], 3), k=0.08)


def _head(f, rng):
    L, pick = HEAD, config.fdm_pick
    # neck and skull
    f.add(_limb([A(THORAX[2]), A(THORAX[3]), L.p((0, 1.5, 0.2))], [4.3, 3.9, 3.5], 8), k=0.8)
    f.add(L.ell((0, 0.2, 1.2), (3.7, 3.6, 3.0)), k=0.6)
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    # upper jaw: the ox's long, broad-nosed face
    ad(_limb([L.p((0, -1.5, 1.2)), L.p((0, -4.2, 0.4)), L.p((0, -7.0, -0.5))], [3.0, 2.35, 2.25], 8), 0.6)
    ad(L.ell((0, -8.0, -0.6), (2.75, 1.5, 1.75)), 0.5)
    ad(L.ell((0, -6.4, -1.7), (2.5, 2.7, 0.85)), 0.4)
    # lower jaw, dropped
    J = Local(L.p((0, -0.6, -1.9)), L.R @ rot_matrix(27, 0, 0))
    ad(_limb([J.p((-2.6, 0.6, 0.6)), J.p((-2.1, -2.5, -0.6)), J.p((-1.2, -5.9, -0.6)), J.p((0, -6.9, -0.5)), J.p((1.2, -5.9, -0.6)), J.p((2.1, -2.5, -0.6)), J.p((2.6, 0.6, 0.6))], [1.2, 1.05, 0.95, 0.95, 0.95, 1.05, 1.2], 6), 0.5)
    ad(J.ell((0, -3.0, -1.0), (2.0, 3.8, 0.75)), 0.5)
    cut(L.ell((0, -3.6, -2.9), (2.0, 3.4, 1.05), rot_matrix(14, 0, 0)), 0.3)
    for s in (-1, 1):  # cheeks, stretched at the corner of the mouth
        ad(L.ell((s * 2.55, -0.8, -1.1), (1.2, 2.0, 2.2), rot_matrix(18, 0, 0)), 0.5)
        ad(_limb([L.p((s * 2.5, -1.7, -1.0)), J.p((s * 2.45, -1.9, 0.2))], [0.75, 0.75], 4), 0.3)
    # tongue
    ad(_limb([J.p((0, -1.0, 0.3)), J.p((0.1, -3.8, 0.6)), J.p((0.6, -6.6, 1.0)), J.p((1.3, -8.4, 0.3)), J.p((1.6, -9.0, -1.0))], [1.05, 1.1, 0.95, 0.8, pick(0.55, 0.62)], 8), 0.15)
    # nose: nostrils, ring, wrinkles, lip
    for s in (-1, 1):
        ad(L.ell((s * 1.45, -8.7, -0.35), (1.15, 0.95, 1.0)), 0.3)
        cut(L.ell((s * 1.4, -9.7, -0.35), (0.62, 0.8, 0.45), rot_matrix(0, s * 28, 0)), 0.15)
        ad(_limb([L.p((s * 0.75, -9.4, 0.15)), L.p((s * 1.5, -9.5, 0.4)), L.p((s * 2.25, -9.0, 0.05))], [0.35, 0.42, 0.33], 4), 0.15)
        if not config.FDM:
            for j in range(4):
                cut(_limb([L.p((s * 0.2, -7.3 + 1.1 * j, 1.95 + 0.42 * j)), L.p((s * 1.1, -7.0 + 1.1 * j, 1.65 + 0.45 * j)), L.p((s * 2.0, -6.7 + 1.1 * j, 0.7 + 0.45 * j))], [0.1, 0.24, 0.12], 5), 0.18)
        # eye under a knotted brow
        cut(L.ell((s * 2.5, -3.3, 2.0), (0.95, 1.15, 0.95)), 0.25)
        ad(L.sphere((s * 2.15, -3.0, 2.0), 1.05), 0.05)
        ad(_limb([L.p((s * 1.2, -4.7, 2.4)), L.p((s * 2.45, -4.2, 3.0)), L.p((s * 3.4, -2.6, 3.0)), L.p((s * 3.6, -1.2, 2.3))], [0.7, 0.85, 0.75, 0.5], 6), 0.25)
        ad(_limb([L.p((s * 1.75, -4.3, 1.45)), L.p((s * 2.75, -3.5, 1.05)), L.p((s * 3.3, -2.2, 1.4))], [0.42, 0.48, 0.4], 5), 0.18)
        cut(L.sphere((s * 2.95, -3.75, 2.02), pick(0.33, 0.4)), 0.05)
        # ear
        ad(_limb([L.p((s * 3.2, 0.6, 1.4)), L.p((s * 5.0, 1.0, 1.0)), L.p((s * 6.6, 0.8, 0.0)), L.p((s * 7.4, 0.5, -0.9))], [0.8, 1.15, 0.9, pick(0.42, 0.55)], 6), 0.3)
        cut(_limb([L.p((s * 4.2, 0.0, 0.9)), L.p((s * 5.4, -0.1, 0.5)), L.p((s * 6.6, 0.0, -0.3))], [0.25, 0.5, 0.2], 5), 0.2)
        # horn: out, forward and up, ridged at the root
        H = [L.p(q) for q in ((s * 2.2, 0.0, 3.2), (s * 5.2, 0.2, 4.4), (s * 8.4, -1.2, 6.0), (s * 9.6, -2.8, 9.0), (s * 8.2, -3.8, 12.2))]
        rr = [1.6, 1.45, 1.15, 0.8, pick(0.42, 0.55)]
        ad(_limb(H, rr, 10), 0.3)
        ad(Ellipsoid(H[0], (1.95, 1.9, 1.7)), 0.4)
        for j in range(pick(8, 5)):
            t = 0.2 + pick(0.21, 0.34) * j
            k = int(t)
            q = H[k] + (H[k + 1] - H[k]) * (t - k)
            v = H[min(k + 1, 4)] - H[max(k - 1, 0)] if t - k < 0.5 else H[min(k + 2, 4)] - H[k]
            bulge = 4 * (t - k) * (1 - (t - k)) * 0.22
            q = q + _n(L.R @ A([s * 0.3, 0.3, -1.0])) * bulge * (1.0 if k else 0.3)
            ad(Torus(q, _n(v), np.interp(t, range(5), rr) - 0.05, pick(0.27, 0.32)), 0.18)
    # nose ring
    ad(Torus(L.p((0, -9.7, -1.45)), _n(L.R @ A([0, 1, -0.5])), 0.85, pick(0.36, 0.57)), 0.05)
    # upper lip edge and teeth
    ad(_limb([L.p((-2.5, -3.6, -2.0)), L.p((-2.3, -6.6, -2.1)), L.p((0, -8.8, -2.0)), L.p((2.3, -6.6, -2.1)), L.p((2.5, -3.6, -2.0))], [0.5, 0.55, 0.55, 0.55, 0.5], 7), 0.2)
    tr = pick(0.33, 0.57)
    for s in (-1, 1):
        ad(_limb([L.p((s * 1.75, -7.2, -2.0)), L.p((s * 1.95, -7.5, -3.3)), L.p((s * 1.75, -7.3, -4.5))], [0.68, 0.58, tr], 5), 0.08)  # fang
        ad(_limb([J.p((s * 1.45, -5.6, -0.1)), J.p((s * 2.15, -6.0, 1.4)), J.p((s * 2.25, -5.4, 2.9))], [0.75, 0.62, tr], 6), 0.1)  # tusk
        for y in pick((-6.0, -4.9, -3.8), (-5.2,)):
            ad(L.box((s * 1.95, y, -2.45), (0.42, pick(0.42, 0.57), 0.62), 0.14), 0.05)
        for y in pick((-4.4, -3.3, -2.3), (-3.6,)):
            ad(J.box((s * 1.9, y, 0.5), (0.42, pick(0.42, 0.57), 0.6), 0.14), 0.05)
    for x in pick((-0.75, 0.0, 0.75), (-0.6, 0.6)):
        ad(J.box((x, -6.6, 0.45), (pick(0.32, 0.57), 0.36, 0.6), 0.1), 0.05)
    # spittle
    for x, y, z0, z1 in ((-1.35, -5.3, -2.3, 1.1),):
        ad(_limb([L.p((x, -6.4, z0)), J.p((x, -5.2, 0.2))], [pick(0.31, 0.57), pick(0.31, 0.57)], 3), 0.12)
    f.apply_ops(ops)
    # beard
    for i, (x, y, ln) in enumerate(((-1.9, -2.6, 3.4), (-1.1, -4.6, 4.0), (0.0, -6.0, 4.6), (1.1, -4.6, 4.2), (1.9, -2.6, 3.2), (0.0, -3.4, 4.4))):
        p = J.p((x, y, -1.0))
        f.add(_limb([p + A([0, 0, 0.4]), p + A([0.3 * math.sin(i), 0.5, -ln * 0.5]), p + A([0.7 * math.sin(2 * i), 1.3, -ln])], [0.9, 0.72, pick(0.36, 0.57)], 6), k=0.2)
    # forelock and mane: thick locks swept back over neck and shoulders
    n = 0
    for row, (y, z, ln, m) in enumerate(((-1.6, 3.9, 3.0, 5), (0.8, 4.2, 5.0, 9), (3.0, 3.0, 6.0, 11), (5.2, 1.0, 6.4, 11))):
        for j in range(m):
            a = math.radians(-118 + 236 * (j + 0.5 * (row % 2)) / (m - 0.5)) if row else math.radians(-40 + 80 * j / (m - 1))
            o = A([math.sin(a), 0, math.cos(a)])
            c = L.p((0, y, 0.6 - 0.5 * row))
            w = 3.1 + 0.35 * row
            b = c + (L.R @ o) * w
            back = A([0, 0.95 if row else -0.8, 0.12])
            e = _n(back + o * A([0.75, 0, 0.55]) - A([0, 0, 0.28 * row * (1 - o[2])]))
            q = _n(np.cross(e, o)) * 0.5 * math.sin(2.1 * n)
            f.add(_limb([b - o * 0.5, b + e * ln * 0.4 + o * 0.5 + q, b + e * ln * 0.75 + o * 0.25 - q, b + e * ln + q * 0.8 - A([0, 0, 0.5])], [1.0, 0.95, 0.72, pick(0.36, 0.57)], 6), k=0.12)
            n += 1


def build(seed=5521):
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    h = config.vox(0.14)
    g = Field((-R, -R, -0.7), (R, R, 13.0), h)
    _sea(g, R_top, seed)
    for i, (c, rad, n) in enumerate((((0, 3.0, 0.5), (11.5, 11.0, 3.4), 18), ((-1.5, 5.5, 2.0), (8.0, 8.0, 5.4), 16), ((-3.0, -8.0, 0.5), (7.6, 6.6, 2.7), 16), ((-16.5, -8.0, 0.0), (5.0, 5.0, 2.2), 13),
                                     ((17.0, 7.0, 0.0), (5.6, 5.0, 2.0), 13), ((-16.8, 9.6, 0.0), (5.6, 5.4, 2.0), 13), ((12.0, 17.0, 0.0), (4.6, 4.0, 1.7), 12), ((-10.5, 18.0, 0.0), (4.2, 3.6, 1.6), 12), ((3.0, 1.0, 3.0), (4.2, 4.6, 5.6), 14))):
        g.add(_rock(c, rad, seed + i, n), k=0.1)
    boat = Local((6.9, -12.4, 0.9), rot_matrix(0, 0, -7) @ rot_matrix(12, -8, 0), 1.0)
    _boat(g, boat)
    _shore(g, rng, seed)
    f = Field((-R, -R, -0.7), (R, R, 33.0), h)
    _body(f, rng)
    for i, q in enumerate(LEGS):
        _leg(f, *q, i)
    _head(f, rng)
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.4)
    return finish(f, META["diam"], "ushi_oni", config.vox(0.009))


def measure_height(m):
    """Highest point above the base top (the horns)."""
    return m.bounding_box()[5] - base_dims(META["diam"])[1]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ushi_oni.py",
#  "items": [
#   {"id": "detail:ushi_oni", "name": "Ushi-oni", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.9, "preview": "dnd-minis/previews/detail/ushi_oni.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["broken boat", "eight legs", "fangs", "hair ruff", "horns", "ox head", "shore rocks", "spider body"],
#     "pose": ["hauling itself over the shore rocks, bellowing, forelegs raised, a claw through a fishing boat"],
#     "race": ["ushi-oni"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws", "horns"]}}
#  ]}
# ///
