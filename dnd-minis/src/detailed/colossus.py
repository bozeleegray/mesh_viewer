"""Colossus (#1116), on the 50 mm Large base: the bronze giant that carried a harbour's beacon has stepped off its plinth.
One foot still stands in the sea, the other comes down on a harbour tower. It is far larger than its base can show, so the
town and the ships at its feet give the scale.

- Body: a classical statue, bare chest and limbs, built of cast bronze plates: seams round the limbs and the trunk with a
  row of rivets beside each, and a torn-open flank that shows the iron frame inside.
- Head: stern, blank-eyed face, a cap of curls and a crown of sun rays, two of them snapped off.
- Clothing: a belt with a sun buckle, a kilt of straps draped over the raised thigh, a cloak pinned at the left shoulder.
- Hands: the right one holds up the beacon, a fire bowl on a stem; the left one has plucked a war galley out of the water.
- Ground: choppy sea with a splash round the shin and two small boats, a quay, houses, the tower split under the foot.

No stat block in SRD 5.1 or 5.2. The sculpt is an original design: no artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.undead import Tube, spline

META = {"name": "Colossus", "diam": 50.0, "size": "L", "height": 54.0, "color": (134, 172, 154)}
TAGS = {"category": "monster", "race": "colossus", "creature_type": "construct", "role": "harbour titan",
        "weapons": ["fist", "beacon fire"], "gear": ["fire bowl", "war galley", "cloak"], "armor": "none",
        "features": ["bronze plates", "rivets", "torn flank with iron frame", "sun-ray crown", "blank eyes", "strap kilt",
                     "tiny houses", "crushed tower", "boats", "waves"],
        "pose": "stepping out of the sea onto a harbour tower, beacon raised, a galley in the other hand"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def grip(o, c, ax, back, out, r, s, fp):
    """Hand closed round a rod through c along ax. back: from the rod to the palm; out: from the wrist to the knuckles."""
    P = lambda t, a, q: c + ax * t + (back * math.cos(a) + out * math.sin(a)) * q  # noqa: E731
    M = np.stack([ax, out, back], 1)
    o.add(Ellipsoid(c + back * (r + 0.75 * s) - out * 0.6 * s, np.array([2.35, 2.3, 1.25]) * s, M), 0.5)
    for i in range(4):
        t = (i - 1.5) * 1.22 * s
        k = (0.94, 1.0, 0.97, 0.86)[i]
        q = r + 0.62 * s
        pts = [P(t, a * k, q + e) for a, e in ((0.35, 0.5 * s), (1.0, 0.4 * s), (1.75, 0.2 * s), (2.5, 0.05), (3.2, 0.0))]
        o.add(Tube(pts, np.array([0.8, 0.8, 0.74, 0.68, 0.6]) * s), 0.12)
        o.add(Sphere(pts[1], 0.88 * s), 0.15)
    q = r + 0.65 * s
    th = [P(1.6 * s, -0.7, q + 0.5 * s), P(2.2 * s, -1.4, q + 0.2 * s), P(1.6 * s, -2.1, q), P(0.8 * s, -2.7, q)]
    o.add(Tube(th, np.array([1.0, 0.9, 0.78, 0.66]) * s), 0.3)


def head(o, L, fp):
    s = L.s
    o.add(L.ell((0, 0.5, 1.0), (2.75, 3.2, 3.0)), 0.5)
    o.add(L.ell((0, -0.9, -1.5), (2.2, 2.2, 2.7)), 0.9)
    o.add(L.ell((0, -2.35, -3.3), (1.15, 0.95, 0.85)), 0.6)  # chin
    for sx in (-1, 1):
        o.add(L.ell((sx * 1.75, -0.6, -2.4), (0.85, 1.6, 1.0), rot_matrix(-20, 0, 0)), 0.6)  # jaw
        o.add(L.ell((sx * 1.55, -2.05, -0.75), (0.8, 0.75, 0.6)), 0.5)  # cheekbone
        o.sub(L.ell((sx * 1.12, -3.0, 0.3), (0.82, 0.85, 0.5)), 0.2)  # socket
        o.add(L.ell((sx * 1.1, -2.2, 0.27), (0.68, 0.55, 0.45)), 0.05)  # blank eye
        o.add(Tube([L.p((sx * x, y, z)) for x, y, z in ((0.45, -3.0, 0.72), (1.25, -3.0, 1.12), (2.15, -2.2, 0.95))], np.array([0.42, 0.45, 0.36]) * s), 0.2)
        o.add(L.ell((sx * 0.5, -3.15, -1.0), (0.42, 0.5, 0.36)), 0.15)  # nostril wing
        o.add(L.ell((sx * 2.75, 0.3, -0.2), (0.45, 0.8, 1.05), rot_matrix(0, 0, sx * 20)), 0.2)
    o.add(L.cone((0, -2.95, 0.85), (0, -3.6, -0.85), 0.42, 0.52), 0.2)
    o.add(L.ell((0, -2.75, -1.95), (1.05, 0.62, 0.32)), 0.15)
    o.add(L.ell((0, -2.75, -2.5), (0.85, 0.62, 0.34)), 0.12)
    o.sub(Tube([L.p(p) for p in ((-1.15, -2.85, -2.38), (0, -3.5, -2.2), (1.15, -2.85, -2.38))], [0.17 * s] * 3), 0.08)
    # curls: three rows of coiled locks below the crown
    for row, (z, n, k, a0, a1) in enumerate(((1.7, 13, 1.0, -62, 242), (0.3, 9, 1.02, -12, 192), (-1.2, 8, 0.96, -2, 182))):
        for i in range(n):
            a = math.radians(a0 + (a1 - a0) * i / (n - 1))
            c = np.array([2.75 * k * math.cos(a), 0.5 + 3.1 * k * math.sin(a), z])
            d = np.array([math.cos(a), math.sin(a), 0])
            t = np.array([-d[1], d[0], 0])
            o.add(L.ell(c, (0.85, 0.85, 0.85)), 0.15)
            sp = [L.p(c + d * 0.62 + (t * math.cos(w + i) + UP * math.sin(w + i)) * (0.12 + 0.095 * w)) for w in np.linspace(0, 6.6, 12)]
            o.add(Tube(sp, [0.27 * s] * 12), 0.05)
    # crown
    for i in range(48):
        a = 2 * math.pi * i / 48
        b = a + 2 * math.pi / 48
        q = lambda w: L.p((2.95 * math.cos(w), 0.45 + 3.35 * math.sin(w), 2.75 - 0.18 * math.sin(w)))  # noqa: E731
        o.add(Cone(q(a), q(b), 0.55 * s), 0.05)
    for i in range(11):
        a = math.radians(-90 + (i - 5) * 26)
        d = np.array([math.cos(a), math.sin(a), 0])
        p = np.array([2.9 * d[0], 0.45 + 3.3 * d[1], 2.9])
        ln = 1.6 if i in (3, 8) else (4.8 if i % 2 else 3.9)
        e = p + (d * 0.42 + UP * 0.9) * ln
        tip = 0.5 if ln < 2 else fp(0.38, 0.52) / s
        o.add(L.cone(p, e, 0.62, tip), 0.12)


def galley(o, c, M, s, fp):
    """War galley, bow along local -y, deck up +z."""
    L = Local(c, M, s)

    def hull(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.stack([X - c[0], Y - c[1], Z - c[2]], -1) @ M / s
        x, y, z = d[..., 0], d[..., 1], d[..., 2]
        u = np.clip(y / 9.0, -1, 1)
        w = 2.0 * (1 - np.abs(u) ** 2.6) + fp(0.4, 0.75)
        sheer = 1.1 + 1.2 * u ** 4
        keel = -1.6 + 1.0 * np.abs(u) ** 3
        zz = np.clip((z - keel) / (sheer - keel), 0.0, 1.2)
        side = np.abs(x) - w * np.sqrt(0.12 + 0.88 * zz)
        return np.maximum(np.maximum(side * 0.8, np.maximum(z - sheer, keel - z)), np.abs(y) - 9.0) * s * 0.85

    e = 10.5 * s
    o.add(Func(hull, c - e, c + e), 0.1)
    o.sub(L.box((0, 0.3, 1.7), (fp(1.25, 1.0), fp(6.3, 5.6), 0.75), 0.3), 0.1)  # sunk deck
    for y in (-4.6, -2.6, 2.8, 4.8):
        o.add(L.box((0, y, 0.95), (1.6, 0.4, 0.35), 0.1), 0.05)  # rowing benches
    o.add(L.cone((0, -8.6, -0.7), (0, -11.0, -0.9), 0.75, 0.5), 0.3)  # ram
    o.add(Tube([L.p(p) for p in ((0, 8.4, 1.6), (0, 9.6, 3.0), (0, 9.2, 4.6), (0, 8.0, 5.0))], np.array([0.75, 0.62, 0.55, 0.5]) * s), 0.2)
    o.add(L.cone((0, -5.8, 0.8), (0.3, -6.4, 5.0), 0.55, 0.5), 0.15)  # snapped mast
    for sx in (-1, 1):
        o.add(Tube([L.p((sx * w, y, z)) for w, y, z in ((0.5, -8.6, 1.9), (1.75, -5, 0.95), (2.2, 0, 0.75), (1.75, 5, 0.95), (0.5, 8.6, 1.9))], [fp(0.34, 0.5) * s] * 5), 0.08)
        for y in (-6.0, -4.4, 4.4, 6.0):  # stumps of the oars
            o.add(L.cone((sx * 1.5, y, 0.1), (sx * 3.0, y + 0.5, -0.9), fp(0.4, 0.52) / s, fp(0.4, 0.52) / s), 0.1)
    return L


def flame(o, c, r, h, seed, n, fp):
    """Bed of fire with n twisting tongues, the tallest in the middle."""
    rng = np.random.default_rng(seed)
    o.add(Ellipsoid(c, (r, r, r * 0.42)), 0)
    for i in range(n):
        a = 2.4 * i
        k = math.sqrt(i / n)
        d = np.array([math.cos(a), math.sin(a), 0])
        tw = np.array([-d[1], d[0], 0])
        b = c + d * r * k * 0.8
        g = h * (1.0 - 0.55 * k) * rng.uniform(0.88, 1.05)
        sp = spline([b, b + UP * g * 0.3 + d * 0.5 + tw * 0.5, b + UP * g * 0.62 + d * 0.15 - tw * 0.45, b + UP * g + d * 0.5 + tw * 0.7], 6)
        t = np.linspace(0, 1, len(sp))
        o.add(Tube(sp, np.maximum(1.75 * (1 - 0.3 * k) * (1 - t ** 1.9), fp(0.36, 0.52))), 0.25)


def house(o, x, y, z, w, d, h, yaw, fp, chimney=False):
    L = Local((x, y, z), rot_matrix(0, 0, yaw))
    o.add(L.box((0, 0, h / 2 - 0.5), (w, d, h / 2 + 0.5), 0.1), 0.0)
    M, c = L.R, L.c

    def roof(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X - c[0], Y - c[1], Z - c[2]], -1) @ M
        rib = fp(0.09, 0.05) * np.cos(q[..., 1] * 2 * math.pi / 0.95)
        a = (np.abs(q[..., 0]) * 0.75 + (q[..., 2] - h) - (w + 0.9) * 0.75) / 1.25 - rib
        a = np.maximum(a, np.abs(q[..., 0]) - w - 0.55)  # upright edge at the eaves
        return np.maximum(np.maximum(a, h - fp(0.5, 0.85) - q[..., 2]), np.abs(q[..., 1]) - d - 0.35)

    e = np.array([w + d + 1, w + d + 1, 0])
    o.add(Func(roof, c - e + UP * (h - 1.0), c + e + UP * (h + w + 1)), 0.0)
    o.sub(L.box((0, -d, 0.8), (0.5, 0.45, 0.95), 0.1), 0)
    for sx in (-1, 1):
        for q in (-0.5, 0.5):
            o.sub(L.box((sx * w, q * d, h * 0.62), (0.4, 0.38, 0.45), 0.08), 0)
    o.sub(L.box((0, -d, h + 0.25), (0.35, 0.8, 0.4), 0.08), 0)
    if chimney:
        o.add(L.box((w * 0.5, d * 0.4, h + w * 0.6), (0.5, 0.5, 1.2), 0.08), 0.05)


def build(seed=1116):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    W = R_top + 0.5
    f = Field((-W, -W, H - 0.7), (W, W, H + 76.0), config.vox(0.2))
    o = OpList()

    # ---- joints
    hip = {-1: V(-3.5, 0.4, 26.6), 1: V(3.7, -0.2, 26.8)}
    kn = {-1: V(-6.2, -0.4, 15.0), 1: V(7.0, -9.2, 21.6)}
    an = {-1: V(-7.6, 4.2, 4.2), 1: V(7.4, -7.6, 9.6)}
    toe = {-1: _n(np.array([-0.28, -1, -0.1])), 1: _n(np.array([0.2, -1, -0.12]))}
    sh = {-1: V(-8.4, -0.6, 43.6), 1: V(8.3, 0.2, 42.0)}
    el = {-1: V(-16.2, 0.6, 47.2), 1: V(13.6, 2.6, 32.6)}
    wr = {-1: V(-16.4, -4.2, 56.0), 1: V(15.0, -4.6, 27.0)}

    # ---- trunk
    o.add(Ellipsoid(V(0, 0.2, 27.2), (5.9, 4.3, 3.6)), 0)
    o.add(Ellipsoid(V(0, -0.2, 32.0), (5.1, 3.7, 5.0)), 1.6)
    o.add(Ellipsoid(V(0, -0.2, 39.0), (7.0, 4.7, 5.6), rot_matrix(0, -4, 0)), 1.8)
    o.add(Cone(V(-6.6, -0.2, 43.0), V(6.6, 0.1, 42.0), 2.9), 1.6)
    o.add(Cone(V(0, 0.3, 43.0), V(0.2, -1.0, 47.6), 3.0, 2.3), 1.2)
    for sx in (-1, 1):
        o.add(Cone(V(sx * 1.6, 0.6, 46.0), V(sx * 6.2, 0.2, 44.4), 1.5, 1.6), 0.9)  # trapezius
        o.add(Box(V(sx * 3.15, -3.35, 40.6 - sx * 0.3), (3.0, 1.35, 2.1), 1.3, rot_matrix(12, sx * 8, -sx * 16)), 0.55)
        o.add(Ellipsoid(V(sx * 6.0, 1.2, 38.0), (2.2, 3.2, 5.2), rot_matrix(0, sx * 12, 0)), 0.9)  # broad back muscle
        o.add(Ellipsoid(V(sx * 4.7, -1.0, 30.6), (1.6, 2.7, 2.2)), 0.6)  # flank over the belt
        for k in range(3):
            o.add(Ellipsoid(V(sx * 1.25, -3.35 + 0.1 * k, 36.1 - 2.3 * k), (1.3, 0.95, 1.1)), 0.25)
            o.add(Ellipsoid(V(sx * (4.5 - 0.15 * k), -2.7, 36.4 - 1.5 * k), (1.5, 0.8, 0.6), rot_matrix(0, sx * 25, sx * 30)), 0.6)

    # ---- legs
    for sx in (-1, 1):
        a, b, c = hip[sx], kn[sx], an[sx]
        d1, d2 = _n(b - a), _n(c - b)
        fr = _n(np.array([0, -1.0, 0]) - d1 * (-d1[1]))  # front of the thigh
        o.add(Tube([a, (a + b) / 2, b], [3.7, 3.35, 2.3]), 1.0)
        for q, e, r in ((0.42, 1.0, 2.3), (0.72, 0.9, 1.7)):
            for sd in (-1, 1):
                x = np.cross(d1, fr)
                o.add(Ellipsoid(a + (b - a) * q + fr * e + x * sd * 1.35, (3.1, r * 0.75, r), np.stack([d1, x, fr], 1)), 0.4)
        fr2 = _n(np.array([toe[sx][0], toe[sx][1], 0]) - d2 * (np.array([toe[sx][0], toe[sx][1], 0]) @ d2))
        o.add(Sphere(b + fr2 * 0.9, 1.75), 0.45)  # kneecap
        o.add(Tube([b, b + (c - b) * 0.3 - fr2 * 0.6, b + (c - b) * 0.7, c], [2.2, 2.45, 1.75, 1.6]), 0.8)
        for sd in (-1, 1):
            o.add(Ellipsoid(b + (c - b) * 0.33 - fr2 * 1.3 + np.cross(d2, fr2) * sd * 0.85, (3.3, 1.2, 1.5), np.stack([d2, np.cross(d2, fr2), fr2], 1)), 0.45)
        o.add(Cone(b + d2 * 2 + fr2 * 1.35, c + fr2 * 0.6, 0.8), 0.6)  # shin bone
        # foot
        t = toe[sx]
        x = _n(np.cross(t, UP))
        up = np.cross(x, t)
        Mf = np.stack([x, t, up], 1)
        o.add(Ellipsoid(c - up * 1.6 - t * 1.0, (1.7, 1.9, 1.5), Mf), 0.8)
        o.add(Cone(c + t * 0.5 - up * 0.5, c + t * 4.6 - up * 2.0, 1.7, 1.25), 0.9)
        o.add(Ellipsoid(c + t * 4.0 - up * 2.3, (2.3, 2.2, 0.95), Mf), 0.5)
        o.add(Box(c + t * 2.2 - up * 3.2, (2.35, 5.2, 0.45), 0.4, Mf), 0.15)  # sole of the sandal
        inn = 1 if x[0] * sx < 0 else -1
        for i in range(5):
            u = inn * (1.65 - 0.86 * i)
            r = (0.78, 0.6, 0.56, 0.53, 0.5)[i]
            ln = 6.6 - 0.35 * i
            o.add(Tube([c + t * (ln - 1.9) + x * u - up * 2.0, c + t * (ln - 0.6) + x * u * 1.05 - up * 1.95, c + t * ln + x * u * 1.05 - up * 2.4], [r, r, r * 0.95]), 0.12)
        for q in (1.7, 3.5):  # sandal straps
            o.add(Tube([c + t * (q + 0.6) + x * sd * w - up * z for sd, w, z in ((-1, 2.1, 2.9), (-1, 1.55, 1.2 + q * 0.2), (1, 0.0, -0.75 + q * 0.42), (1, 1.55, 1.2 + q * 0.2), (1, 2.1, 2.9))], [0.42] * 5), 0.1)

    # ---- arms
    for sx in (-1, 1):
        a, b, c = sh[sx], el[sx], wr[sx]
        d1, d2 = _n(b - a), _n(c - b)
        M1 = np.stack(frame(d1)[::-1], 1)
        bend = _n(c - b - d1 * ((c - b) @ d1))
        o.add(Ellipsoid(a + d1 * 0.9, (3.6, 3.0, 3.0), M1), 0.8)
        o.add(Tube([a, (a + b) / 2, b], [2.6, 2.2, 1.85]), 0.8)
        o.add(Ellipsoid(a + (b - a) * 0.6 + bend * 0.95, (2.7, 1.55, 1.55), M1), 0.35)
        o.add(Ellipsoid(a + (b - a) * 0.55 - bend * 0.95, (3.0, 1.5, 1.5), M1), 0.4)
        o.add(Tube([b, b + (c - b) * 0.3, b + (c - b) * 0.7, c], [1.85, 2.2, 1.75, 1.4]), 0.6)
        bend = _n(bend - d2 * (bend @ d2))
        side = np.cross(d2, bend)
        o.add(Ellipsoid(b + (c - b) * 0.28 + side * 0.8, (2.8, 1.3, 1.5), np.stack([d2, side, bend], 1)), 0.45)
        # bracer
        for q in (0.5, 0.86):
            p = b + (c - b) * q
            r = 2.15 if q < 0.6 else 1.8
            o.add(Func(lambda X, Y, Z, p=p, d=d2, r=r: _disc(X, Y, Z, p, d, r, 0.45), p - 4, p + 4), 0.12)

    f.apply_ops(o.ops)

    # ---- plate seams and rivets
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.6
    P = np.stack([np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z)], -1)
    limbs = [(hip[s], kn[s], 5.0, (0.5, 0.88)) for s in (-1, 1)] + [(kn[s], an[s], 4.0, (0.2, 0.62)) for s in (-1, 1)] \
        + [(sh[s], el[s], 4.0, (0.42, 0.85)) for s in (-1, 1)]
    groove = np.zeros(len(P))
    riv = []
    for a, b, rr, ts in limbs:
        ax = b - a
        ln = np.linalg.norm(ax)
        ax = ax / ln
        t = (P - a) @ ax
        rad = np.linalg.norm(P - a - t[:, None] * ax, axis=1)
        u, v, _ = frame(ax)
        for q in ts:
            groove = np.maximum(groove, np.where(rad < rr, np.clip(1.6 - np.abs(t - q * ln) / 0.17, 0, 1), 0))
            for sd in (-0.85,):
                for k in range(11):
                    w = 2 * math.pi * k / 11
                    riv.append((a + ax * (q * ln + sd), u * math.cos(w) + v * math.sin(w), rr))
    for z0, w in ((32.4, 9.0),):  # trunk
        zz = P[:, 2] - H - z0 - 0.12 * np.abs(P[:, 0])
        m = (np.abs(P[:, 0]) < w) & (np.linalg.norm(P[:, None] - np.array([sh[1] + (el[1] - sh[1]) * q for q in (0.3, 0.6, 1)]), axis=2).min(1) > 3.2)
        groove = np.maximum(groove, np.where(m, np.clip(1.6 - np.abs(zz) / 0.17, 0, 1), 0))
        for k in range(20):
            w_ = 2 * math.pi * k / 20
            riv.append((V(0, 0, z0 + 0.9), np.array([math.cos(w_), math.sin(w_), 0.1]), 8.0))
    nz = Noise3(1.7, seed)
    f.d[band] += (0.26 * groove + 0.05 * nz(P[:, 0], P[:, 1], P[:, 2])).astype(np.float32)
    pts = [f.surface_point(p, d, t) for p, d, t in riv]
    for p in pts:
        if p is not None:
            f.add(Sphere(p, fp(0.4, 0.5)), 0.05)

    # ---- torn flank with the iron frame inside
    o = OpList()
    hc = V(-5.7, -2.7, 35.6)
    n = _n(np.array([-0.75, -0.75, 0.05]))
    u, v, _ = frame(n)
    edge = [(2.5 + 0.55 * math.sin(3 * a + 1) + 0.45 * math.sin(5 * a)) for a in np.linspace(0, 2 * math.pi, 14, endpoint=False)]
    ring = [hc + (u * math.cos(a) * 0.85 + v * math.sin(a) * 1.15) * r for a, r in zip(np.linspace(0, 2 * math.pi, 14, endpoint=False), edge)]
    for p in ring:
        q = (p + hc) / 2
        o.sub(Cone(p + n * 2.0 - (p - hc) * 0.25, q - n * 1.6, 0.8, 1.2), 0.08)
    o.sub(Ellipsoid(hc, (2.3, 3.2, 2.9), np.stack([u, v, n], 1)), 0.1)
    for k in (-1.25, 1.25):
        o.add(Cone(hc - n * 1.7 + u * k * 0.7 - v * 3.2, hc - n * 1.7 + u * k * 0.7 + v * 3.2, fp(0.42, 0.52)), 0.05)
    for k in (-1.5, 0.0, 1.5):
        o.add(Cone(hc - n * 1.8 + v * k - u * 2.2, hc - n * 1.8 + v * k + u * 2.2, fp(0.42, 0.52)), 0.05)
    f.apply_ops(o.ops)

    # ---- kilt: straps that slide down over whatever is under them
    o = OpList()
    o.add(Ellipsoid(V(0, 0.2, 25.0), (5.8, 4.4, 4.4)), 0.8)
    f.apply_ops(o.ops)
    o = OpList()

    def drape(p, out, ln, gap):
        path = [p]
        for _ in range(int(ln / 0.5)):
            q = path[-1] + _n(out * 0.16 - UP) * 0.5
            for _ in range(8):
                d0 = float(f.sample(q[None])[0])
                if d0 >= gap or d0 > 50:
                    break
                g = np.array([f.sample((q + e)[None])[0] - f.sample((q - e)[None])[0] for e in np.eye(3) * 0.4])
                q = q + _n(g + out * 0.05) * min(gap - d0, 0.5)
            path.append(path[-1] + _n(q - path[-1]) * 0.5)
        return path

    ns = fp(24, 20)
    for row, (ln, gap, off) in enumerate(((8.0, 0.25, 0.0), (4.6, 0.75, 0.5))):
        for i in range(ns):
            a = 2 * math.pi * (i + off) / ns
            d = np.array([math.cos(a), math.sin(a), 0])
            p0 = V(5.75 * d[0], 0.2 + 4.35 * d[1], 28.0) + d * gap
            path = drape(p0, d, ln, gap)[::2]
            x = np.cross(d, UP)
            r = fp(0.52, 0.6)
            for sd in (-0.35, 0.35):  # two cords make one flat strap
                o.add(Tube([p + x * sd for p in path], [r] * len(path)), 0.1)
            o.add(Sphere(path[-1], r * 1.5), 0.12)
    for i in range(60):  # belt
        a, b = 2 * math.pi * i / 60, 2 * math.pi * (i + 1) / 60
        q = lambda w, z: V(6.0 * math.cos(w), 0.2 + 4.6 * math.sin(w), z)  # noqa: E731
        for z, r in ((28.3, 0.85), (29.2, 0.45), (27.4, 0.45)):
            o.add(Cone(q(a, z), q(b, z), r), 0.05)
    bc = V(0, -4.9, 28.3)
    o.add(Func(lambda X, Y, Z: _disc(X, Y, Z, bc, np.array([0, -1.0, 0]), 1.7, 0.7), bc - 3, bc + 3), 0.05)
    for i in range(12):
        a = 2 * math.pi * i / 12
        d = np.array([math.cos(a), 0, math.sin(a)])
        o.add(Cone(bc + d * 1.2 - np.array([0, 0.35, 0]), bc + d * 2.5 + np.array([0, 0.05, 0]), 0.5, 0.36), 0.08)
    o.add(Sphere(bc - np.array([0, 0.5, 0]), 0.95), 0.05)

    # ---- cloak
    def cloak(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - H
        t = np.clip((44.5 - z) / 35.0, 0, 1)
        xc = 0.8 + 3.2 * t ** 1.5
        hw = 7.4 + 3.0 * t
        x = X - xc
        fold = np.sin(x * 1.12 + 1.6 * t + 0.6 * np.sin(z * 0.16)) + 0.35 * np.sin(x * 2.1 + 2.0 - z * 0.1)
        yc = 4.7 + 5.5 * t ** 1.35 - 0.035 * x ** 2 * (1 - 0.6 * t) + (0.22 + 1.15 * t) * fold
        th = fp(0.72, 0.9)
        slope = (0.22 + 1.15 * t) * (1.12 * np.cos(x * 1.12 + 1.6 * t + 0.6 * np.sin(z * 0.16)) + 0.735 * np.cos(x * 2.1 + 2.0 - z * 0.1)) \
            - 0.07 * x * (1 - 0.6 * t)
        d = np.abs(Y - yc) / np.sqrt(1 + slope ** 2) - th
        hem = 9.4 + 0.9 * np.sin(x * 0.8 + 0.6)
        return np.maximum(np.maximum(d, np.abs(x) - hw), np.maximum(hem - z, z - 44.2)) * 0.9

    o.add(Func(cloak, V(-9, 0, 7), V(16, 14, 45)), 0.35)
    for sx in (-1, 1):  # rolled side hems
        pts = []
        for z in np.linspace(43.8, 10.0, 24):
            t = (44.5 - z) / 35.0
            x = sx * (7.0 + 3.0 * t)
            fold = math.sin(x * 1.12 + 1.6 * t + 0.6 * math.sin(z * 0.16)) + 0.35 * math.sin(x * 2.1 + 2.0 - z * 0.1)
            pts.append(V(x + 0.8 + 3.2 * t ** 1.5, 4.7 + 5.5 * t ** 1.35 - 0.035 * x ** 2 * (1 - 0.6 * t) + (0.22 + 1.15 * t) * fold, z))
        o.add(Tube(pts, [fp(0.74, 0.9)] * 24), 0.2)
    # roll of cloth over the shoulders and across the chest to the pin
    pin = V(6.2, -3.6, 43.4)
    for k, (dz, r) in enumerate(((0.0, 1.0), (-1.15, 0.85), (-2.1, 0.7))):
        pts = [V(-7.0 + k * 0.5, 4.0, 43.2 + dz), V(-1.0, 4.4, 44.6 + dz), V(4.5, 3.6, 45.2 + dz), V(7.6, 1.0, 45.6 + dz * 0.6), V(7.4 + k * 0.4, -1.8, 45.0 + dz * 0.5), pin]
        o.add(Tube(spline(pts, 6), [r] * 31), 0.3)
    o.add(Func(lambda X, Y, Z: _disc(X, Y, Z, pin, _n(np.array([0.35, -1, 0.35])), 1.6, 0.8), pin - 3, pin + 3), 0.08)
    o.add(Sphere(pin + _n(np.array([0.35, -1, 0.35])) * 0.8, 0.8), 0.05)

    # ---- head
    hs = 1.12
    HL = Local(V(0.3, -2.0, 51.2), rot_matrix(12, 0, 10), hs)
    head(o, HL, fp)
    f.apply_ops(o.ops)

    # ---- beacon and hand
    o = OpList()
    back = np.array([-1.0, 0, 0])
    out = np.array([0, -1.0, 0])
    gc = wr[-1] + np.array([1.5, -2.2, 1.6])
    rs = 1.15
    o.add(Cone(gc - UP * 4.6, gc + UP * 5.0, rs, rs), 0)
    o.add(Sphere(gc - UP * 5.0, 1.75), 0.2)
    o.add(Cone(gc - UP * 6.2, gc - UP * 7.4, 0.9, 0.5), 0.2)
    o.add(Func(lambda X, Y, Z: _disc(X, Y, Z, gc + UP * 3.6, UP, 1.9, 0.45), gc - 5, gc + 8), 0.1)
    bz = float(gc[2]) + 4.2

    def bowl(X, Y, Z):
        rr = np.hypot(X - gc[0], Y - gc[1])
        z = Z - bz
        ang = np.arctan2(Y - gc[1], X - gc[0])
        prof = 1.3 + 3.7 * np.sqrt(np.clip(z / 4.0, 0, 1)) + 0.14 * np.cos(16 * ang) * np.clip(z, 0, 1) * (z < 3.0)
        return np.maximum((rr - prof) * 0.7, np.maximum(-z, z - 4.0))

    o.add(Func(bowl, gc + np.array([-6, -6, 3.8]), gc + np.array([6, 6, 9])), 0.15)
    for i in range(48):
        a, b = 2 * math.pi * i / 48, 2 * math.pi * (i + 1) / 48
        q = lambda w: np.array([gc[0] + 5.05 * math.cos(w), gc[1] + 5.05 * math.sin(w), bz + 3.8])  # noqa: E731
        o.add(Cone(q(a), q(b), 0.62), 0.05)
    flame(o, np.array([gc[0], gc[1], bz + 3.6]), 4.3, 9.2, 7, 11, fp)
    grip(o, gc, UP, back, out, rs, 0.98, fp)
    o.add(Cone(wr[-1], gc + back * (rs + 0.7) - out * 0.8, 1.45, 1.4), 0.5)

    # ---- galley and hand
    gax = _n(np.array([0.10, -1.0, -0.16]))
    gb = _n(np.array([1.0, 0.1, 0.12]) - gax * (np.array([1.0, 0.1, 0.12]) @ gax))
    go = np.cross(gax, gb)
    go = go if go[2] < 0 else -go
    c2 = wr[1] + np.array([-0.3, -1.4, -3.4])
    Mg = np.stack([_n(np.cross(-gax, -go)), -gax, -go], 1)
    galley(o, c2 - go * 0.2, Mg, 1.15, fp)
    grip(o, c2, gax, gb, go, 1.95, 1.1, fp)
    o.add(Cone(wr[1], c2 + gb * 2.8 - go * 0.6, 1.45, 1.5), 0.6)
    f.apply_ops(o.ops)

    # ---- ground: sea to the right, quay to the left
    o = OpList()
    qx = lambda y: 0.6 + 0.12 * y  # noqa: E731  edge of the quay
    n1, n2 = Noise3(3.2, seed + 1), Noise3(1.1, seed + 2)

    def sea(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z0 = np.full_like(X, 0.0)
        w = 0.75 * np.sin(0.62 * X + 0.95 * Y + 1.3 * n1(X, Y, z0))
        rr = np.hypot(X - an[-1][0], (Y - an[-1][1] + 1.0) * 0.8)
        ringw = 0.7 * np.cos((rr - 5.4) * 1.5) * np.exp(-((rr - 5.4) / 3.2) ** 2)
        fade = np.clip((R_top - 0.3 - np.hypot(X, Y)) / 1.4, 0, 1)
        top = H + (1.15 + np.abs(w) * 1.0 + ringw + 0.12 * n2(X, Y, z0)) * fade
        return np.maximum((Z - top) * 0.75, X - qx(Y) - 0.8)

    o.add(Func(sea, V(-W, -W, -1), V(5, W, 4)), 0)
    nv = Noise3(1.3, seed + 3)
    qh = 2.9

    def quay(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - H
        course = np.clip(1.4 - np.abs(np.mod(z + 0.1, 1.15) - 0.55 + 0.0) / 0.16, 0, 1) * (z < qh - 0.5)
        rowi = np.floor((z + 0.1 - 0.55) / 1.15)
        joint = np.clip(1.4 - np.abs(np.mod(Y + rowi * 1.4, 2.8) - 1.4) / 0.16, 0, 1) * (z < qh - 0.5)
        side = qx(Y) - X + 0.22 * np.maximum(course, joint) + 0.05 * nv(X, Y, Z)
        px, py = np.mod(X + 0.9 * np.floor(Y / 1.8), 2.4) - 1.2, np.mod(Y, 1.8) - 0.9
        pav = np.clip(1.4 - np.minimum(np.abs(np.abs(px) - 1.2), np.abs(np.abs(py) - 0.9)) / 0.16, 0, 1)
        top = z - qh + 0.22 * pav + 0.07 * nv(X, Y, Z)
        rim = np.hypot(X, Y) - (R_top - 0.6) + 0.22 * course
        return np.maximum(np.maximum(side, top), rim)

    o.add(Func(quay, V(-4, -W, -1), V(W, W, 4)), 0)
    for y in (-19, -2.0, 9.5):  # bollards
        x = qx(y) + 1.0
        o.add(Cone(V(x, y, qh - 0.5), V(x, y, qh + 0.9), 0.5), 0.05)
        o.add(Sphere(V(x, y, qh + 1.1), 0.72), 0.05)

    # tower under the foot: split, leaning apart
    tc = V(8.0, -10.2, qh)

    def tower(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - tc[0], Y - tc[1], Z - tc[2]
        a, rr = np.arctan2(y, x), np.hypot(x, y)
        r0 = 5.0 - 0.10 * z
        rowi = np.floor(z / 1.05)
        c_ = np.clip(1.4 - np.abs(np.mod(z, 1.05) - 0.52) / 0.15, 0, 1)
        j_ = np.clip(1.4 - np.abs(np.mod(a * 5.0 + 1.0 * np.floor((z + 0.52) / 1.05), 2.094) - 1.047) / 0.15, 0, 1)
        side = rr - r0 + 0.24 * np.maximum(c_, j_)
        top = z - 3.3 - 0.8 * np.sin(2 * a + 0.5) - 0.8 * nv(X, Y, Z * 0) - 0.7 * np.sin(5 * a)
        return np.maximum(side, np.maximum(top * 0.7, -z - 1)) * 0.9

    o.add(Func(tower, tc + np.array([-6, -6, -1]), tc + np.array([6, 6, 6.5])), 0)
    o.sub(Box(tc + np.array([-1.0, -5.0, 0.9]), (0.75, 1.0, 1.4), 0.3), 0)  # gate
    for a, tl, ln in ((-2.5, 0.5, 5), (-0.95, -0.5, 4.5), (0.4, 0.4, 5)):  # cracks
        d = np.array([math.cos(a), math.sin(a), 0])
        s_ = np.array([-d[1], d[0], 0])
        o.sub(Tube([tc + d * 4.9 + s_ * w + UP * z for w, z in ((0, 5), (tl, 3.4), (-tl * 0.6, 2.0), (tl * 0.5, 0.8))], [0.5, 0.42, 0.34, 0.26]), 0.05)
    # stones thrown out by the blow, and pieces of the battlement
    for i in range(20):
        a = rng.uniform(-2.9, 0.5)
        r = rng.uniform(5.2, 8.6)
        p = tc + np.array([math.cos(a) * r, math.sin(a) * r, 0.25])
        if np.hypot(p[0], p[1]) > R_top - 2.0 or p[0] < qx(p[1]) + 1.2:
            continue
        e = rng.uniform(0.55, 1.05, 3)
        o.add(Box(p, e, 0.12, rot_matrix(*rng.uniform(-40, 40, 3))), 0.05)
    for a, rr in ((2.6, 4.4), (-0.4, 4.3)):
        p = tc + np.array([math.cos(a) * rr, math.sin(a) * rr, 2.9])
        o.add(Box(p, (0.8, 1.0, 1.6), 0.12, rot_matrix(0, 14 * math.cos(a), math.degrees(a))), 0.05)

    zq = H + qh
    house(o, 7.0, 16.6, zq, 2.3, 2.9, 3.6, 12, fp, True)
    house(o, 13.6, 13.0, zq, 2.0, 2.5, 3.0, -38, fp)
    house(o, 18.6, 6.4, zq, 1.9, 2.4, 3.4, -68, fp, True)
    house(o, 15.2, 1.2, zq, 1.7, 2.1, 2.7, -80, fp)
    house(o, 19.4, -4.6, zq, 1.6, 2.0, 2.9, -96, fp)

    # boats
    for x, y, yaw, s, z in ((-15.6, -10.2, 38, 0.52, 2.0), (-16.5, 11.5, -25, 0.45, 2.0)):
        M = rot_matrix(6, 10, yaw)
        L = Local(V(x, y, z), M, s)
        n_ = 9
        o.add(Tube([L.p((0, -7 + 14 * i / n_, 0.5 + 1.3 * abs(i / n_ * 2 - 1) ** 3)) for i in range(n_ + 1)], [s * (0.7 + 2.3 * math.sin(math.pi * i / n_) ** 0.7) for i in range(n_ + 1)]), 0.1)
        o.sub(L.ell((0, 0, 3.6), (2.3, 5.4, 2.2)), 0.1)
        o.add(Cone(L.p((0, -0.8, -0.5)), L.p((0, -0.8, 13)), fp(0.42, 0.55)), 0.15)
        # full sail
        Ls = L
        c0 = Ls.p((0, -1.2, 8.2))

        def sail(X, Y, Z, c0=c0, M=M, s=s):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            q = np.stack([X - c0[0], Y - c0[1], Z - c0[2]], -1) @ M / s
            yb = -1.7 * (1 - (q[..., 0] / 4.6) ** 2) * (1 - (q[..., 2] / 5.2) ** 2 * 0.8) + 0.9
            th = fp(0.40, 0.56) / s
            return np.maximum(np.maximum(np.abs(q[..., 1] - yb) - th, np.abs(q[..., 0]) - 3.6 + 0.12 * q[..., 2]), np.abs(q[..., 2]) - 3.9) * s * 0.85
        o.add(Func(sail, c0 - 5 * s - 1, c0 + 5 * s + 1), 0.15)
    # splash round the shin
    ac = an[-1] + np.array([-0.1, -1.4, 0])
    for i in range(17):
        a = 2 * math.pi * i / 17 + rng.uniform(-0.1, 0.1)
        d = np.array([math.cos(a), math.sin(a), 0])
        b = np.array([ac[0], ac[1], H + 1.0]) + d * np.array([3.7, 6.2, 0])
        if b[0] > qx(b[1]) - 0.8:
            continue
        h = rng.uniform(2.6, 4.8)
        sp = [b, b + UP * h * 0.5 + d * 0.35, b + UP * h * 0.85 + d * 1.0, b + UP * h * 0.9 + d * 1.8]
        o.add(Tube(spline(sp, 4), np.linspace(1.25, fp(0.42, 0.56), 13)), 0.6)
        if i % 3 == 0:
            o.add(Sphere(sp[-1] + d * 0.1, 0.62), 0.15)
    f.apply_ops(o.ops)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    HEAD_TOP = float(HL.p((0, 0.5, 4.0))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only crumbs may be dropped
        if q.volume() > 0.05:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def _disc(X, Y, Z, c, ax, r, h):
    """Round slab with softened edges, centre c, half height h."""
    d = (X - c[0], Y - c[1], Z - c[2])
    w = d[0] * ax[0] + d[1] * ax[1] + d[2] * ax[2]
    rr = np.sqrt(np.maximum(d[0] ** 2 + d[1] ** 2 + d[2] ** 2 - w ** 2, 0))
    a, b = rr - (r - 0.25), np.abs(w) - (h - 0.25)
    return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - 0.25


def measure_height(m):
    """Top of the head above the base top (the beacon is higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/colossus.py",
#  "items": [
#   {"id": "detail:colossus", "name": "Colossus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 54.0, "preview": "dnd-minis/previews/detail/colossus.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["coast", "ruins", "urban"],
#     "features": ["blank eyes", "boats", "bronze plates", "crushed tower", "rivets", "strap kilt", "sun-ray crown", "tiny houses", "torn flank with iron frame", "waves"],
#     "gear": ["cloak", "fire bowl", "war galley"],
#     "pose": ["stepping out of the sea onto a harbour tower, beacon raised, a galley in the other hand"],
#     "race": ["colossus"],
#     "role": ["harbour titan"],
#     "weapons": ["beacon fire", "fist"]}}
#  ]}
# ///
