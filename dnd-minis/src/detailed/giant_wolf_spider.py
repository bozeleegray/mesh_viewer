"""Giant Wolf Spider (#1094), Medium, 25 mm base: a mother reared up over her burrow, her brood riding on her back.

The two front pairs of legs are thrown up in threat, the two hind pairs brace on the ground. A crowd of spiderlings clings to the
abdomen; one has climbed onto the carapace and one is late, hauling itself up a hind leg. The empty egg sac still hangs at the
spinnerets. The burrow has a silk-lined collar of twigs and pebbles, and a goblin's skull and spear that came too close.

Legs come from the forward kinematics and podomeres of giant_spider.py. Eyes as in the family Lycosidae: four small ones in a row
over the jaws, two large ones above them looking forward and two more set back on top; a pale band runs down the carapace.

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.giant_spider import _limb_ops, _limb_points, _spines
from detailed.human import Union
from detailed.octopus import finish
from detailed.undead import Tube, skull_ops, spline

META = {"name": "Giant Wolf Spider", "diam": 25.0, "size": "M", "height": 17.7, "color": (142, 124, 104)}
TAGS = {"category": "monster", "race": "giant wolf spider", "creature_type": "beast", "role": "animal", "weapons": [], "gear": [], "armor": "none",
        "features": ["fangs", "many legs", "spiderlings", "egg sac", "burrow", "web", "goblin skull"],
        "pose": "reared up over her burrow with the front legs raised, her brood on her back"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
TOP = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


def D(x, y, z):
    return np.array([x, y, z], float)


# frame of the front body: +z out of the carapace, -y forward; reared, so the face looks up and ahead
C = Local(V(0, -1.5, 9.4), rot_matrix(-36, 0, 0))
A = Local(V(0, 4.6, 7.6), rot_matrix(6, 0, 0))
AR = (3.75, 4.7, 3.5)


def body(f):
    hair, h2 = Noise3(0.55, 3), Noise3(0.75, 8)
    amp = config.fdm_pick(0.1, 0.05)
    fur = lambda X, Y, Z: amp * np.clip(2.2 * h2(X * 2.2, Y * 0.6, Z * 2.0), -0.3, 1)
    f.add(Union([C.ell((0, 0, 0), (2.75, 3.3, 1.65)), C.ell((0, -2.0, 0.55), (1.75, 1.7, 1.55)), C.ell((0, 0.2, -1.0), (2.1, 2.6, 1.0))], 0.7))
    f.add(Cone(C.p((0, 2.7, -0.4)), A.p((0, -3.9, -0.6)), 0.85, 0.95), k=0.4)
    f.add(Displace(Ellipsoid(A.c, AR, A.R), fur, 0.15), k=0.35)
    f.add(Displace(A.ell((0, 1.4, -0.5), (3.6, 3.4, 3.2)), fur, 0.15), k=0.8)
    # pale band down the carapace with dark, radiating stripes beside it
    f.add(Tube([C.p((0, -1.6, 1.75)), C.p((0, 0.4, 1.38)), C.p((0, 2.4, 0.8))], [0.55, 0.62, 0.4]), k=0.2)
    for s in (-1, 1):
        for t in (-0.75, -0.2, 0.35, 0.9):
            P = [f.surface_point(C.p((0, 0.3, -0.2)), C.R @ D(s * math.cos(t) * e, math.sin(t) * e, 1.0 - 0.5 * e), t_max=5) for e in (0.75, 1.1, 1.5)]
            P = [p for p in P if p is not None]
            if len(P) > 1:
                f.sub(Tube(P, [0.2] * len(P)), k=0.12)
    # spinnerets with the torn egg sac
    q = A.p((0, 4.6, -1.3))
    for s in (-1, 1):
        f.add(Cone(q + D(s * 0.45, -0.7, 0), q + D(s * 0.6, 0.55, -0.45), 0.55, 0.46), k=0.12)
    c = q + D(0.2, 1.1, -2.7)
    f.add(Displace(Sphere(c, 1.95), lambda X, Y, Z: 0.11 * np.sin(5 * h2(X, Y, Z)) * config.fdm_pick(1, 0.3), 0.15), k=0.1)
    f.sub(Union([Sphere(c + D(1.0, 1.7, 0.9), 0.95), Sphere(c + D(1.7, 1.0, 0.7), 0.75)], 0.1), k=0.08)
    for x in (-0.5, 0.45):
        f.add(Tube([q + D(x, 0.3, -0.2), c + D(x * 1.4, 0, 1.6)], [config.fdm_pick(0.36, 0.52)] * 2), k=0.2)


def face(f):
    rf = config.r_feature
    for s in (-1, 1):  # chelicerae, spread, fangs out
        K = Local(C.p((s * 0.95, -3.2, -0.65)), C.R @ rot_matrix(-24, s * 12, 0))
        f.add(K.ell((0, 0, -0.5), (0.86, 0.9, 1.5)), k=0.3)
        a = K.p((s * 0.1, -0.35, -1.75))
        f.add(Sphere(a, 0.52), k=0.15)
        f.add(Tube(spline([a, a + K.R @ D(s * 0.25, -0.75, -0.55), a + K.R @ D(-s * 0.1, -0.8, -1.45)], 5), np.linspace(0.44, config.fdm_pick(0.3, 0.5), 11)), k=0.05)
        # palps, half raised
        hip = C.p((s * 1.55, -2.5, -0.95))
        P = spline([hip, hip + D(s * 0.9, -1.0, 0.7), hip + D(s * 1.6, -2.1, 1.2), hip + D(s * 1.5, -3.2, 0.3), hip + D(s * 1.2, -3.7, -0.7)], 5)
        f.add(Tube(P, np.interp(np.linspace(0, 1, len(P)), [0, 0.3, 0.5, 0.75, 1], [0.56, 0.52, 0.44, 0.52, config.fdm_pick(0.4, 0.54)])), k=0.12)
    hc = C.p((0, -1.9, 0.6))
    eyes = [(0.3, -1.0, -0.12, 0.3), (0.85, -0.95, -0.06, 0.28), (0.48, -1.0, 0.62, 0.62), (0.95, -0.25, 1.0, 0.5)]
    for x, y, z, r in eyes:
        for s in (-1, 1):
            n = _n(C.R @ D(s * x, y, z))
            p = f.surface_point(hc, n, t_max=4)
            f.add(Sphere(p - n * r * 0.75, r * 1.25), k=0.12)
            f.sub(Sphere(p + n * r * 0.25, r * 1.05), k=0.05)
            f.add(Sphere(p - n * r * 0.25, rf(r)), k=0.02)


def legs(f):
    ops = []
    hair = Noise3(0.6, 14)
    amp = config.fdm_pick(0.05, 0.0)
    rng = np.random.default_rng(4)
    tip = config.fdm_pick(0.46, 0.56)
    late = None
    for s in (-1, 1):
        for i, y, yaw, step, lens, el, ground in (
                (0, -1.7, -58 if s > 0 else -50, 5, [0.8, 0.6, 3.6, 1.4, 3.2, 2.7, 1.5], [15, 45, 74 if s > 0 else 64, 58 if s > 0 else 46, 46 if s > 0 else 24, 30 if s > 0 else 52, 8 if s > 0 else 34], None),
                (1, -0.6, -20 if s > 0 else -16, -6, [0.8, 0.6, 3.8, 1.3, 2.9, 2.7, 1.3], [5, 35, 62, 30, 4 if s > 0 else 22, -18 if s > 0 else 6, -38 if s > 0 else -16], None),
                (2, 0.7, 18, 4, [0.8, 0.6, 3.9, 1.4, 3.0, 3.6, 1.5], [-12, 20, 50, 4, -36], H + 0.45),
                (3, 1.8, 56, 3, [0.8, 0.7, 4.3, 1.4, 3.6, 4.0, 1.6], [-14, 14, 42, 0, -34], H + 0.45)):
            hip = C.p((s * 1.95, y, -0.75))
            k = 1.0
            while True:
                P = _limb_points(hip, s, yaw, step, [l * (k if j > 1 else 1) for j, l in enumerate(lens)], el, ground)
                if max(np.hypot(*p[:2]) for p in P) <= 11.0:
                    break
                k *= 0.97
            rj = [0.8, 0.74, 0.68, 0.7, 0.66, 0.56, 0.5, tip]
            mids = [(0.86, 0.5), (0.74, 0.5), (0.86, 0.4), (0.76, 0.5), (0.72, 0.35), (0.6, 0.3), (0.52, 0.3)]
            mids = [(max(r, tip + 0.02), t) for r, t in mids]
            _limb_ops(ops, P, rj, mids, hair, amp, waist=config.fdm_pick(0.84, 0.95), k_base=0.25)
            ops.append(("add", Sphere(P[-1], tip * 1.12), 0.08))
            if not config.FDM:
                _spines(ops, P[4], P[5], lambda t: 0.6, rng, (-2.2, 2.2), 3, 0.62, 0.2, 0.85)
                _spines(ops, P[5], P[6], lambda t: 0.5, rng, (-2.2, 2.2), 2, 0.55, 0.15, 0.7)
            if s > 0 and i == 3:
                late = P
    f.apply_ops(ops)
    return late


def spiderling(f, q, n, fwd, s=1.0):
    """A spiderling on a surface at q with normal n: carapace, round abdomen and legs that lie along the surface."""
    w = _n(n)
    y = -_n(np.asarray(fwd, float) - w * (np.asarray(fwd, float) @ w))
    L = Local(q, np.stack([np.cross(y, w), y, w], 1), s)
    f.add(L.ell((0, 0.55, 0.5), (0.62, 0.72, 0.58)), k=0.08)
    f.add(L.ell((0, -0.42, 0.38), (0.48, 0.55, 0.45)), k=0.08)
    r = config.fdm_pick(0.3, 0.5)
    A_ = (-1.0, -0.33, 0.33, 1.0) if not config.FDM else (-0.75, 0.6)
    for sx in (-1, 1):
        for t in A_:
            d = D(sx * math.cos(t), math.sin(t), 0)
            k, e = L.p(d * 0.85 + [0, -0.25, 0.32]), L.p(d * 1.4 + [0, -0.25, -0.15])
            f.add(Cone(L.p((0, -0.25, 0.25)), k, r), k=0.04)
            f.add(Cone(k, e, r, r), k=0.1)


def brood(f, leg):
    rng = np.random.default_rng(17)
    P = []
    s = config.fdm_pick(1.0, 1.2)
    gap = config.fdm_pick(2.05, 2.9)
    for _ in range(900):
        d = _n(rng.normal(size=3) * [1, 1, 1])
        if d[2] < -0.1 or d[1] < -0.86:
            continue
        q = A.p(d * np.array(AR))
        if any(np.linalg.norm(q - p[0]) < gap for p in P):
            continue
        n = _n(A.R @ (d / np.array(AR)))
        P.append((q, n))
    for q, n in P:
        spiderling(f, q + n * 0.05, n, rng.normal(size=3) + D(0, -0.6, 0.5), s * rng.uniform(0.92, 1.08))
    q = C.p((1.0, 1.0, 1.42))
    spiderling(f, q, C.R @ D(0.35, 0.15, 1), C.R @ D(-0.25, -1, 0), s)
    m = leg[5] * 0.45 + leg[4] * 0.55
    d = _n(leg[4] - leg[5])
    spiderling(f, m + _n(np.cross(d, np.cross(UP, d))) * 0.5, np.cross(d, np.cross(UP, d)), d, s)


def ground(f, R_top):
    n1, n2, n3 = Noise2(3.2, 2), Noise2(1.1, 6), Noise2(0.5, 7)
    hole = (0.0, -5.6)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        e = np.hypot(x - hole[0], (y - hole[1]) * 1.1)
        mound = 1.9 * np.exp(-((e - 3.0) / 1.5) ** 2) + 1.5 * np.exp(-(((x) / 3.2) ** 2 + ((y - 1.0) / 2.6) ** 2))
        top = 0.35 + 0.22 * n1(x, y) + 0.12 * n2(x, y) + 0.05 * n3(x, y) + mound
        top = top - 0.55 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2 * (1 + mound)
        pit = np.clip((2.3 - e) / 0.5, 0, 1)
        top = top * (1 - pit) - 0.45 * pit
        return np.maximum(0.55 * (Z - H - top), r - R_top - 1)
    f.add(Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 4.6)))
    # boulder under the body, split into ledges: it carries her
    n, n4 = Noise3(1.5, 21), Noise3(0.55, 22)
    f.add(Displace(Union([Ellipsoid(V(0, 1.2, 1.5), (2.7, 2.5, 3.6)), Ellipsoid(V(0.2, 0.8, 5.0), (1.7, 1.6, 3.4))], 0.6), lambda X, Y, Z: 0.5 * n(X, Y, Z) + 0.13 * n4(X, Y, Z) + 0.7 * np.abs(((Z - H + 0.25 * X + 0.7 * n(X, Y, Z)) / 1.5) % 1 - 0.5), 0.9), k=0.35)
    # collar of twigs and pebbles, silk strands into the hole
    rng = np.random.default_rng(9)
    m = config.fdm_pick(20, 13)
    for i in range(m):
        a = 2 * math.pi * i / m + rng.uniform(-0.08, 0.08)
        o = D(math.cos(a), math.sin(a) / 1.1, 0)
        c = V(hole[0], hole[1], 2.1) + o * 2.75
        if i % 4 == 3:
            f.add(Ellipsoid(c, (0.85, 0.7, 0.62), rot_matrix(0, 0, rng.uniform(0, 180))), k=0.08)
            continue
        t = _n(D(-math.sin(a), math.cos(a), rng.uniform(-0.25, 0.25)) + o * rng.uniform(-0.3, 0.3))
        r = config.fdm_pick(rng.uniform(0.36, 0.46), 0.55)
        f.add(Cone(c - t * 1.3, c + t * 1.3 + UP * rng.uniform(0, 0.5), r), k=0.06)
    for i in range(config.fdm_pick(12, 8)):
        a = 2 * math.pi * (i + 0.5) / config.fdm_pick(12, 8)
        o = D(math.cos(a), math.sin(a) / 1.1, 0)
        c = V(hole[0], hole[1], 0)
        f.add(Tube(spline([c + o * 3.4 + UP * 2.0, c + o * 2.6 + UP * 2.65, c + o * 2.05 + UP * 1.4, c + o * 1.7 - UP * 0.3], 4), [config.fdm_pick(0.32, 0.5)] * 13), k=0.12)
    # the last visitor
    f.apply_ops(skull_ops(V(-6.6, -5.6, 2.25), rot_matrix(-14, 12, -30), s=0.92, teeth=not config.FDM)[0])
    a, b = V(3.6, -9.4, 1.0), V(8.4, -0.9, 0.95)
    d = _n(b - a)
    r = config.r_haft(0.5)
    f.add(Tube([a, (a + b) / 2 + UP * 0.1, b], [r] * 3), k=0.08)
    s = _n(np.cross(d, UP))
    f.add(Union([Cone(b, b + d * 0.5, 0.75, 0.7)], 0), k=0.08)
    f.add(Ellipsoid(b + d * 1.5, (1.0, 1.75, 0.6), np.stack([s, d, np.cross(s, d)], 1)), k=0.1)
    for t in (-0.2, 0.25):
        f.add(Torus(b + d * t, d, r + 0.05, 0.27), k=0.05)
    r = config.fdm_pick(0.36, 0.54)  # grass
    for x, y in ((-9.6, 2.4), (-6.8, 8.0), (7.8, 7.2), (-9.0, -1.4)):
        for i in range(config.fdm_pick(6, 3)):
            t = rng.uniform(0, 6.28)
            o = D(math.cos(t), math.sin(t), 0)
            h = rng.uniform(2.0, 3.8)
            p = V(x, y, 0.1) + o * 0.4
            f.add(Tube([p, p + o * 0.15 + UP * h * 0.6, p + o * 0.95 + UP * h], [r * 1.1, r, r * 0.92]), k=0.12)


def build(seed=1094):
    global TOP
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 24.0), config.vox(0.11))
    ground(f, R_top)
    body(f)
    leg = legs(f)
    face(f)
    brood(f, leg)
    TOP = float(f.lo[2] + np.nonzero((f.d < 0).any((0, 1)))[0].max() * f.h - H)
    return finish(f, META["diam"])


def measure_height(m):
    """Tip of the raised front legs above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_wolf_spider.py",
#  "items": [
#   {"id": "detail:giant_wolf_spider", "name": "Giant Wolf Spider", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.7, "preview": "dnd-minis/previews/detail/giant_wolf_spider.jpg", "hp": 11, "armor_class": 13, "challenge": 0.25, "stat_block": "Giant Wolf Spider (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "feywild", "forest", "grassland", "hills", "ruins"],
#     "features": ["burrow", "egg sac", "fangs", "goblin skull", "many legs", "spiderlings", "web"],
#     "pose": ["reared up over her burrow with the front legs raised, her brood on her back"],
#     "race": ["giant wolf spider"],
#     "role": ["animal"]}}
#  ]}
# ///
