"""Wulver, Medium, 25 mm base: the wolf-headed man of Shetland folklore, a solitary, peaceable creature
with a man's body covered in short brown hair and the head of a wolf. He fishes from a rock in the water, the
Wulver's Stane, and leaves his catch on the windowsills of poor families. He sits on it here with a coalfish on
the line, too busy with it to see the gull robbing his creel.

Detail pass (modelled from scratch; he was a stiff standing figure with a bent wire for a rod):
- Head: long muzzle with a nose pad, a lip line and two fangs, brow ridges over deep eyes, hollow ears, cheek
  locks and a ruff that runs into a mane down the back.
- Body: lean and sinewy, in short hair that lies along each limb, with longer locks at the elbows, chest and
  shins; hands that close round the rod; clawed feet, one braced on a ledge, one trailing its toes in the sea.
- Clothes: torn wool breeches with a patch, a rope belt, a sheathed gutting knife and a coil of spare line.
- Rod: a knotty driftwood pole, bent by the fish that breaks the surface in a crown of spray.
- Base: a layered rock stack with limpets, mussels and bladder wrack, a swell that foams against it, a woven
  creel of fish, and a gull on its rim with one in its beak.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise2, Noise3, Prim, Sphere, frame, rot_matrix
from detailed.bodyfur import LockFur
from detailed.canine import _n, _smoothstep, fur_pass
from detailed.folk import Torus
from detailed.loft import Loft, lock, muscle, no_specks
from detailed.loft import cord as _cord

META = {"name": "Wulver", "diam": 25.0, "size": "M", "height": 21.0, "color": (146, 116, 88)}
TAGS = {"category": "monster", "race": "wulver", "creature_type": "fey", "role": "hermit",
        "weapons": ["claws"], "gear": ["fishing rod", "fish", "breeches", "creel", "gutting knife"], "armor": "none",
        "features": ["wolf head", "fur", "pointed ears", "clawed feet", "gull"], "pose": "seated on a sea rock, landing a fish"}
TOP = None
CREEL = np.array([6.3, 6.3, 3.9])  # middle of its foot, above the base top
FISH = np.array([-6.7, -6.6])


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.05 mm on FDM."""
    return _cord(pts, [config.fdm_pick(r, max(r, 0.53)) for r in rs])


# ------------------------------------------------------------------ the sea
class Rock(Prim):
    """Broken block: flat faces at the ellipsoid (c, rad), a level top at `top`, tilted beds that weather in and out."""

    def __init__(self, c, rad, top, seed, n=13):
        self.c, self.rad, self.top = np.asarray(c, float), np.asarray(rad, float), top
        rng = np.random.default_rng(seed)
        N = []
        for i in range(n):
            a = 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / n
            N.append(_n((math.cos(a), math.sin(a), rng.uniform(-0.05, 0.5))))
        self.N = np.array(N)
        self.o = np.linalg.norm(self.N * self.rad, axis=1) * rng.uniform(0.82, 1.0, n)
        self.n1, self.n2 = Noise3(1.5, seed + 1), Noise3(0.5, seed + 2)
        self.pad = 0.4

    def bbox(self):
        e = self.rad * 1.15
        return self.c - e, np.array([self.c[0] + e[0], self.c[1] + e[1], self.top + 0.3])

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.full(X.shape, -9.0)
        for n, o in zip(self.N, self.o):
            d = np.maximum(d, (X - self.c[0]) * n[0] + (Y - self.c[1]) * n[1] + (Z - self.c[2]) * n[2] - o)
        big = self.n1(X, Y, Z)
        t = (Z + 0.16 * X - 0.1 * Y + 0.3 * big) / 1.15
        fr = t - np.floor(t)
        bed = 0.27 * _smoothstep(0.0, 0.3, fr) * (1 - 0.5 * _smoothstep(0.55, 1.0, fr))  # undercut joint, then a rounded face
        cap = _smoothstep(self.top - 1.3, self.top - 0.7, Z)  # no joint so near the top that it leaves a thin slab
        d = d + 0.16 - bed * (1 - cap) - 0.2 * cap
        top = Z - self.top - 0.1 * big
        return np.maximum(d, top) + 0.1 * big + 0.05 * self.n2(X, Y, Z)


def rocks(H):
    r = lambda x, y, a, b, top, seed: ("add", Rock((x, y, H + 0.5), (a, b, 12.0), H + top, seed), 0.15)  # noqa: E731
    return [r(0.2, 4.6, 5.3, 4.9, 7.0, 3), r(-3.5, -2.9, 2.9, 2.9, 4.7, 8), r(6.1, 6.0, 3.6, 3.6, 3.9, 21), r(2.6, -0.7, 2.6, 1.9, 5.0, 5),
            r(-6.8, 4.6, 2.7, 3.0, 3.4, 13), r(7.9, -2.8, 1.6, 1.8, 2.1, 31), r(-8.9, 0.4, 1.3, 1.5, 2.1, 41)]


def sea(f, H, seed):
    """Swell over the whole base, foam where it meets the rock, rings round the fish."""
    X, Y, Z = f.grid()
    k = int(round((H + 1.2 - f.lo[2]) / f.h))
    dr = f.d[:, :, k:k + 1]
    x, y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
    n1, n2 = Noise2(3.0, seed), Noise2(0.75, seed + 1)
    w = 1.0 + 0.2 * np.sin((0.35 * x + 0.94 * y) * 2.1 + 1.3 * n1(x, y)) + 0.12 * n1(x * 1.9, y * 1.9)
    q = np.hypot(x - FISH[0], y - FISH[1])
    ring = np.exp(-(q / 3.4) ** 2)
    w = w * (1 - 0.35 * ring) + ring * (0.35 + 0.2 * np.cos(q * 2 * math.pi / 1.25))
    lace = np.clip(1 - (n2(x, y) / 0.45) ** 2, 0, 1) ** 2  # rounded crests
    w = w + np.exp(-(np.maximum(dr, 0) / 0.75) ** 2) * config.fdm_pick(1.0, 0.6) * (0.35 + 0.3 * lace) + config.fdm_pick(0.13, 0.08) * lace * np.exp(-(np.maximum(dr, 0) / 2.2) ** 2)
    w = w * (1 - 0.55 * _smoothstep(9.6, 11.6, np.hypot(x, y)))  # falls away to the rim
    f.d = np.minimum(f.d, 0.8 * (Z - H - w)).astype(np.float32)


def shore_life(f, H):
    """Limpets, mussels, barnacles and bladder wrack, each set on the rock where a ray from outside meets it."""
    rng = np.random.default_rng(77)
    fp = config.fdm_pick
    ops = []

    def hit(c, a, z):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
        return f.surface_point((c[0], c[1], H + z), d, 9.0), d

    for c, a, z, r in (((0.2, 4.6), 150, 4.6, 0.75), ((0.2, 4.6), 128, 5.6, 0.6), ((0.2, 4.6), 95, 3.2, 0.8), ((0.2, 4.6), 82, 4.6, 0.6), ((-3.5, -2.9), 250, 2.9, 0.7),
                       ((-3.5, -2.9), 285, 3.7, 0.55), ((6.3, 6.1), 330, 2.7, 0.65), ((2.6, -0.7), 300, 3.7, 0.6), ((-6.8, 4.6), 200, 2.4, 0.6)):
        p, d = hit(c, a, z)
        if p is None:
            continue
        n = _n(d + (0, 0, 0.35))
        ops.append(("add", Cone(p - n * 0.2, p + n * r * 0.75, r, fp(0.3, 0.42)), 0.05))
        u, v, _w = frame(n)
        if not config.FDM:
            for t in np.linspace(0, 2 * math.pi, 9)[:-1]:
                o = u * math.cos(t) + v * math.sin(t)
                ops.append(("add", Cone(p + o * r * 0.9, p + n * r * 0.72, 0.16, 0.14), 0.08))
    for c, a, z, n in (((0.2, 4.6), 112, 2.0, 7), ((-3.5, -2.9), 215, 2.1, 6), ((6.3, 6.1), 20, 2.1, 6), ((2.6, -0.7), 325, 2.3, 5)):
        for _ in range(n):  # mussels
            p, d = hit(c, a + rng.uniform(-14, 14), z + rng.uniform(-0.5, 0.6))
            if p is None:
                continue
            up = _n(rng.normal(size=3) * 0.5 + (0, 0, 1.0))
            s = _n(np.cross(up, d))
            ops.append(("add", Ellipsoid(p, (fp(0.33, 0.45), 0.48, 0.8), np.stack([s, np.cross(up, s), up], 1)), 0.06))
    for c, a, z, L in (((0.2, 4.6), 172, 3.6, 2.4), ((0.2, 4.6), 70, 6.0, 3.6), ((0.2, 4.6), 104, 6.2, 3.0), ((-3.5, -2.9), 195, 4.0, 2.4), ((6.3, 6.1), 350, 3.3, 2.0),
                       ((-6.8, 4.6), 150, 3.0, 2.2), ((7.9, -2.8), 300, 1.9, 1.2)):
        for j in range(3):  # wrack: forked straps with paired bladders
            p, d = hit(c, a + (j - 1) * 13, z)
            if p is None:
                continue
            s = _n(np.cross(d, (0, 0, 1.0)))
            ops.append(("add", lock(p + (0, 0, 0.2), d * 0.5 + (0, 0, 0.1) + s * 0.4 * (j - 1), L * rng.uniform(0.8, 1.1), 0.5, s, (0, 0, -1.0), t=config.fdm_pick(0.42, 0.54), wob=0.12), 0.12))
            for sg in (-1, 1):
                q = p + d * 0.5 - (0, 0, 0.4 * L * (0.6 + 0.2 * j)) + s * sg * 0.32
                ops.append(("add", Sphere(q, fp(0.34, 0.45)), 0.06))
    return ops


# ------------------------------------------------------------------ fish, creel, gull
def fish_ops(pts, r, belly, fins=True):
    """Coalfish along pts from the snout to the root of the tail, r its half depth, `belly` the way its belly faces."""
    pts = [np.asarray(p, float) for p in pts]
    rf, fp = config.r_feature, config.fdm_pick
    prof = np.interp(np.linspace(0, 1, len(pts)), (0, 0.12, 0.35, 0.65, 1.0), (0.38, 0.75, 1.0, 0.75, 0.34))
    up = -np.asarray(belly, float)
    body = Loft([(*p, max(rf(0.3), 0.62 * r * k), max(0.3, r * k), max(0.3, r * k * 1.05)) for p, k in zip(pts, prof)], up, n=20, cap=0.8)
    ops = [("add", body, 0.05)]
    c, T, U, S, _r = body.at(1.0)
    t = fp(0.31, 0.5)
    for sg in (-1, 1):  # tail lobes
        ops.append(("add", Loft([(*(c - T * 0.2), t, 0.3, 0.3), (*(c + T * r * 0.7 + U * sg * r * 0.45), t, 0.42, 0.42), (*(c + T * r * 1.5 + U * sg * r * 0.95), t, 0.3, 0.3)], U, n=8, blade=True), 0.08))
    if fins:
        for u, L, sg in ((0.36, 0.55, 1), (0.6, 0.45, 1), (0.82, 0.3, 1), (0.6, 0.45, -1), (0.8, 0.3, -1)):
            c, T, U, S, q = body.at(u)
            e = q[1] * 0.8
            ops.append(("add", Loft([(*(c + U * sg * e), t, 0.55, 0.5), (*(c + U * sg * (e + L * r) + T * 0.35), t, 0.32, 0.3)], T, n=6, blade=True), 0.06))
        for sx in (-1, 1):
            c, T, U, S, q = body.at(0.3)
            ops.append(("add", Loft([(*(c + S * sx * q[0] * 0.8 - U * 0.15), t, 0.3, 0.3), (*(c + S * sx * (q[0] + 0.45) + T * 0.8 - U * 0.4), t, 0.36, 0.36)], U, n=6, blade=True), 0.06))
    c, T, U, S, q = body.at(0.1)
    for sx in (-1, 1):
        e = c + S * sx * q[0] * 0.82 + U * q[1] * 0.3
        ops += [("add", Sphere(e, 0.24 * r + 0.08), 0.02), ("sub", Sphere(e + S * sx * (0.2 * r + 0.1), 0.13), 0.02)]
        g, T2, U2, S2, q2 = body.at(0.24)
        a = [g + S2 * sx * q2[0] * math.cos(w) * 1.02 + U2 * q2[1] * math.sin(w) * 1.02 + T2 * 0.18 * math.cos(w) for w in np.linspace(-1.0, 1.0, 5)]
        ops += [("sub", Cone(p0, p1, 0.1), 0.03) for p0, p1 in zip(a, a[1:])]
        a = [body.at(u) for u in np.linspace(0.34, 0.95, 6)]
        a = [q[0] + q[3] * sx * q[4][0] * 1.02 + q[2] * 0.12 * r for q in a]
        ops += [("sub", Cone(p0, p1, 0.07), 0.03) for p0, p1 in zip(a, a[1:])]
    return ops


def creel_ops(H):
    """Woven straw creel (a kishie) with a carrying band, heaped with fish."""
    c = CREEL + (0, 0, H)
    fp = config.fdm_pick
    hh, n = 3.7, fp(14, 9)
    row = fp(0.62, 0.95)

    def weave(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        r, th = np.hypot(X, Y), np.arctan2(Y, X)
        u = np.clip(Z / hh, 0, 1)
        R = 1.65 + 0.75 * u ** 0.7
        rel = fp(0.15, 0.17) * np.cos(n * th) * np.cos(math.pi * Z / row) - 0.1 * np.abs(np.sin(math.pi * Z / row)) ** 6
        return 0.85 * np.maximum(np.maximum(r - R - rel, Z - hh), -0.4 - Z)

    ops = [("add", Func(weave, c + (-2.8, -2.8, -0.5), c + (2.8, 2.8, hh + 0.1)), 0.05)]
    top = c + (0, 0, hh)
    ops.append(("sub", Ellipsoid(top + (0, 0, 0.35), (1.75, 1.75, 1.3)), 0.1))
    for ph in (0, math.pi):  # twisted rim
        q = [top + (2.32 * math.cos(a), 2.32 * math.sin(a), 0) + 0.2 * np.array([math.cos(a) * math.cos(9 * a + ph), math.sin(a) * math.cos(9 * a + ph), math.sin(9 * a + ph)]) for a in np.linspace(0, 2 * math.pi, 73)]
        ops.append(("add", Loft([(*p, 0.3, 0.3, 0.3) for p in q], None, n=110, cap=1.0), 0.05))
    a = math.radians(-60)  # band hanging down the front
    o, s = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
    ops.append(("add", cord([top + o * 2.3 - s * 1.0, top + o * 2.75 - s * 1.0 - (0, 0, 1.0), top + o * 2.55 - (0, 0, 2.2), top + o * 2.75 + s * 1.0 - (0, 0, 1.0), top + o * 2.3 + s * 1.0], [0.3] * 5), 0.1))
    for a, lean, L, flip in ((205, 0.55, 2.6, 1), (285, 0.6, 2.5, 1), (330, 0.5, 2.2, 1), (150, 0.5, 2.3, 1), (245, 0.2, 2.8, 1)):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        b = top + d * 0.6 - (0, 0, 1.7)
        e = top + d * (0.9 + lean) + (0, 0, L - 1.3)
        side = _n(np.cross(d, (0, 0, 1.0)))
        ops += fish_ops([e, (e * 2 + b) / 3 + (0, 0, 0.1), (e + 2 * b) / 3, b], 0.72, side, fins=False)
    return ops


def gull_ops(H):
    """Gull standing on the back rim of the creel, a fish in its beak, one eye on the Wulver."""
    rf, fp = config.r_feature, config.fdm_pick
    top = CREEL + (0.75, 1.75, H + 3.9)
    M = rot_matrix(0, 0, 68)  # local -Y is ahead
    P = lambda *q: top + M @ np.asarray(q, float)  # noqa: E731
    V = lambda *q: M @ np.asarray(q, float)  # noqa: E731
    ops = []
    for s in (-1, 1):
        ops += [("add", cord([P(s * 0.5, 0.1, 1.7), P(s * 0.5, 0.0, 0.0)], [0.5, 0.36]), 0.15)]
        ops += [("add", cord([P(s * 0.5, 0.1, 0.1), P(s * 0.5 + d, -0.7, -0.05)], [0.33, 0.28]), 0.08) for d in (-0.3, 0.3)]
    body = Loft([(*P(0, -1.5, 2.7), 0.9, 0.9, 0.95), (*P(0, -0.4, 2.3), 1.3, 1.1, 1.2), (*P(0, 1.0, 2.2), 1.1, 0.85, 0.9), (*P(0, 2.4, 2.35), 0.6, 0.4, 0.45)], (0, 0, 1), n=18)
    ops.append(("add", body, 0.1))
    ops.append(("add", Loft([(*P(0, -1.4, 2.8), 0.85, 0.9, 0.9), (*P(0, -1.9, 3.7), 0.66, 0.66, 0.66), (*P(0, -2.1, 4.4), 0.7, 0.7, 0.7)], V(0, 1, 0), n=12, cap=0.9), 0.35))
    h = P(0, -2.25, 4.75)
    ops.append(("add", Ellipsoid(h, (0.74, 0.95, 0.76), M), 0.2))
    ops.append(("add", cord([P(0, -2.9, 4.75), P(0, -3.7, 4.7), P(0, -4.15, 4.4)], [0.42, 0.36, 0.3]), 0.08))
    ops.append(("add", cord([P(0, -2.9, 4.45), P(0, -3.6, 4.2)], [0.34, 0.3]), 0.05))
    for s in (-1, 1):
        ops += [("add", Sphere(P(s * 0.6, -2.6, 4.95), 0.2), 0.02), ("sub", Sphere(P(s * 0.79, -2.65, 4.95), 0.09), 0.01)]
        # folded wing: shoulder, then three tiers of feathers, the primaries crossing over the tail
        for j, (y0, z0, y1, z1, w) in enumerate(((-1.3, 2.9, 1.7, 2.75, 0.75), (-1.0, 2.5, 2.4, 2.6, 0.62), (-0.6, 2.1, 1.6, 2.15, 0.5))):
            ops.append(("add", Loft([(*P(s * 0.95, y0, z0), fp(0.33, 0.5), w * 0.8, w * 0.8), (*P(s * (1.3 - 0.05 * j), (y0 + y1) / 2 - 0.4, (z0 + z1) / 2 + 0.05), fp(0.33, 0.5), w, w), (*P(s * (0.75 if j else 0.55), y1, z1), fp(0.31, 0.5), 0.36, 0.36)], (0, 0, 1), n=12, blade=True), 0.05))
        ops.append(("add", cord([P(s * 0.8, 1.2, 2.75), P(s * 0.4, 2.7, 2.75), P(-s * 0.15, 3.8, 2.8)], [0.42, 0.4, 0.3]), 0.06))
        for y in (0.3, 0.9, 1.5):  # feather edges
            ops.append(("sub", Cone(P(s * 1.72, y - 0.5, 2.3), P(s * 1.5, y + 0.2, 3.1), 0.09), 0.03))
    for a in (-14, 0, 14):
        ops.append(("add", Loft([(*P(0, 2.0, 2.3), fp(0.33, 0.5), 0.4, 0.4), (*P(3.7 * math.sin(math.radians(a)) * 0.6, 3.7, 2.35), fp(0.31, 0.5), 0.42, 0.42)], V(1, 0, 0), n=6, blade=True), 0.04))
    fs = [P(*q) for q in ((1.7, -3.9, 4.35), (0.7, -3.75, 4.6), (-0.3, -3.7, 4.55), (-1.4, -3.9, 4.1))]
    return ops + fish_ops(fs, 0.62, V(0, 0, -1.0), fins=False)


# ------------------------------------------------------------------ the Wulver
J = {"hip": {-1: (-1.6, 2.7, 8.5), 1: (1.6, 2.7, 8.4)}, "knee": {-1: (-3.5, -2.4, 10.7), 1: (3.4, -2.9, 8.7)},
     "ankle": {-1: (-3.3, -2.7, 5.5), 1: (3.9, -4.3, 3.6)}, "sh": {-1: (-3.6, 2.2, 15.4), 1: (3.6, 2.8, 15.3)},
     "el": {-1: (-5.9, 0.1, 12.6), 1: (6.0, 2.5, 11.7)}}
ROD = [(4.3, -0.7, 10.2), (2.7, -1.7, 11.2), (-1.7, -4.0, 13.7), (-5.0, -5.6, 15.8), (-7.0, -6.6, 16.5), (-8.2, -7.1, 16.0), (-8.5, -7.3, 15.1)]
HEAD, HROT = np.array([-0.25, 0.5, 19.0]), rot_matrix(13, 5, -24)


def A(q, H):
    return np.asarray(q, float) + (0, 0, H)


def grip(H, s):
    """(rod point, rod direction, palm direction) of the fist on side s."""
    r = [A(p, H) for p in ROD]
    p = r[1] if s > 0 else r[2]
    w = _n(r[2] - r[1]) if s > 0 else _n(r[3] - r[1])
    e = A(J["el"][s], H) - p
    return p, w, _n(e - (e @ w) * w)


def flesh_ops(H):
    a = lambda *q: A(q, H)  # noqa: E731
    ops = [("add", Loft([(*a(0, 3.5, 8.3), 2.35, 1.6, 1.8), (*a(0.1, 3.8, 10.3), 1.95, 1.35, 1.5), (*a(0.1, 3.7, 12.3), 2.45, 1.65, 1.75), (*a(0.0, 3.2, 14.2), 3.05, 1.8, 2.0),
                         (*a(0, 2.6, 15.9), 2.4, 1.5, 1.8), (*a(-0.1, 1.7, 17.4), 1.4, 1.4, 1.6), (*a(-0.2, 1.0, 18.6), 1.25, 1.3, 1.4)], (0, -1.0, 0), n=30), 0.0)]
    for s in (-1, 1):
        sh, el = A(J["sh"][s], H), A(J["el"][s], H)
        p, w, n = grip(H, s)
        wr = p + n * 1.35
        ops += [("add", Ellipsoid(a(s * 1.4, 1.7, 14.4), (1.5, 0.85, 1.15), rot_matrix(12, 0, s * -14)), 0.5),  # chest
                ("add", muscle(a(s * 2.6, 4.2, 14.8), a(s * 1.7, 4.8, 10.8), 1.0, 0.8), 0.7), ("add", muscle(a(s * 0.8, 2.6, 17.6), sh + (0, 0.5, 0.5), 0.8, 0.85, 0.6), 0.7),
                ("add", Ellipsoid(a(s * 1.7, 4.9, 14.2), (1.2, 0.6, 1.5), rot_matrix(0, s * 14, 0)), 0.4),  # shoulder blade
                ("add", Sphere(sh, 1.45), 0.7), ("add", cord([sh, (sh + el) / 2, el], [1.15, 1.05, 0.88]), 0.4),
                ("add", muscle(sh * 0.75 + el * 0.25, sh * 0.15 + el * 0.85, 1.05, 1.1), 0.4), ("add", Sphere(el, 0.85), 0.3),
                ("add", cord([el, el * 0.65 + wr * 0.35, wr], [0.88, 1.02, 0.62]), 0.3)]
        kn, an = A(J["knee"][s], H), A(J["ankle"][s], H)
        back = _n(np.array([0, 1.0, 0.1]))
        ops += [("add", cord([kn, kn * 0.6 + an * 0.4 + back * 0.25, an], [1.15, 1.05, 0.68]), 0.3), ("add", muscle(kn * 0.95 + an * 0.05 + back * 0.4, kn * 0.4 + an * 0.6 + back * 0.45, 0.95, 0.9), 0.4)]
    for z, w in ((11.0, 0.9), (12.2, 1.0)):  # stomach
        for s in (-1, 1):
            ops.append(("add", Ellipsoid(a(s * 0.75, 2.35, z), (0.75, 0.4, 0.6)), 0.3))
    return ops


def foot_ops(an, yaw, pitch):
    """Clawed foot below the ankle; local -Y is ahead."""
    R = rot_matrix(0, 0, yaw) @ rot_matrix(pitch, 0, 0)
    P = lambda *q: an + R @ np.asarray(q, float)  # noqa: E731
    rf = config.r_feature
    ops = [("add", Loft([(*P(0, 0.75, -0.55), 0.62, 0.7, 0.5), (*P(0, -0.4, -0.3), 0.72, 0.75, 0.6), (*P(0, -1.6, -0.5), 1.0, 0.55, 0.45)], R @ np.array([0, 0, 1.0]), n=12, cap=0.8), 0.3)]
    for x, L in ((-0.84, 1.0), (-0.29, 1.25), (0.29, 1.25), (0.84, 1.0)):
        ops.append(("add", cord([P(x * 0.8, -1.6, -0.5), P(x * 1.1, -1.7 - L * 0.55, -0.28), P(x * 1.15, -1.7 - L, -0.6)], [0.42, 0.42, 0.36]), 0.1))
        ops.append(("add", cord([P(x * 1.15, -1.65 - L, -0.4), P(x * 1.2, -2.15 - L, -0.5), P(x * 1.2, -2.4 - L, -0.85)], [0.33, 0.3, rf(0.24)]), 0.04))
    return ops


def fist_ops(H, s):
    p, w, n = grip(H, s)
    b = np.cross(w, n)
    if b[2] < 0:
        b = -b
    rf = config.r_feature
    M = np.stack([w, b, n], 1)
    ops = [("add", Ellipsoid(p + n * 0.72 + b * 0.1, (1.15, 0.82, 0.62), M), 0.25)]
    q = config.r_haft(0.45) + 0.24
    for i in range(4):  # fingers over the top and round the front
        c = p + w * (0.62 * (i - 1.5))
        pts = [c + (n * math.cos(t) + b * math.sin(t)) * q * (1.12 if j == 1 else 1.0) for j, t in enumerate(np.radians((35, 90, 150, 205)))]
        ops.append(("add", _cord(pts, [0.37, 0.4, 0.36, 0.31]), 0.05))
        ops.append(("add", Cone(pts[-1], pts[-1] - b * 0.35 + n * 0.1, 0.27, rf(0.2)), 0.03))
    c = p + w * (1.0 if s < 0 else 1.1)
    pts = [c * 0.4 + p * 0.6 + n * 0.8 - b * 0.4, c - b * q * 1.05 + n * 0.1, c + w * 0.35 - n * q * 0.8 - b * 0.35]
    ops.append(("add", _cord(pts, [0.42, 0.4, 0.32]), 0.1))
    return ops


def breeches_ops(H):
    """Wool breeches, torn off below the knee, with a patch, a rope belt, a knife and a coil of line."""
    a = lambda *q: A(q, H)  # noqa: E731
    fp = config.fdm_pick
    rng = np.random.default_rng(4)
    ops = [("add", Loft([(*a(0, 3.3, 7.6), 2.9, 2.0, 2.2), (*a(0, 3.5, 8.8), 2.7, 1.9, 2.05), (*a(0.05, 3.7, 10.0), 2.25, 1.6, 1.75)], (0, -1.0, 0), n=14, cap=0.5), 0.0)]
    for s in (-1, 1):
        hp, kn, an = A(J["hip"][s], H), A(J["knee"][s], H), A(J["ankle"][s], H)
        t, d = _n(kn - hp), _n(an - kn)
        side = np.array([s, 0, 0.0])
        ops.append(("add", Loft([(*hp, 1.8, 1.7, 1.7), (*(hp * 0.55 + kn * 0.45), 1.72, 1.6, 1.75), (*(kn - t * 0.4), 1.45, 1.45, 1.4)], (0, 0, 1), n=16, cap=0.7), 0.5))
        ops.append(("add", Sphere(kn, 1.42), 0.4))
        cuff = kn + d * 1.9
        ops.append(("add", Loft([(*(kn + d * 0.2), 1.4, 1.4, 1.4), (*(kn + d * 1.1), 1.38, 1.35, 1.45), (*cuff, 1.55, 1.5, 1.6)], (0, -1.0, 0), n=10, cap=0.2), 0.35))
        u, v, _w = frame(d)
        for i in range(9):  # torn edge
            g = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / 9
            o = u * math.cos(g) + v * math.sin(g)
            ops.append(("add", lock(cuff - d * 0.4 + o * 1.25, d + o * 0.15, rng.uniform(1.0, 1.9), 0.62, np.cross(d, o), d, t=0.36, wob=0.0), 0.12))
        for q, r0 in ((0.18, 0.33), (0.36, 0.3), (0.86, 0.28)):  # folds drawn across the thigh and at the knee
            c = hp * (1 - q) + kn * q
            up = _n(np.array([0, 0, 1.0]) - t[2] * t)
            sd = np.cross(t, up) * (1 if np.cross(t, up)[0] * s > 0 else -1)
            r = 1.75 - 0.3 * q
            pts = [c + (sd * math.cos(g) + up * math.sin(g)) * r * 1.0 + t * (0.9 * math.sin(g) - 0.5) for g in np.radians((-35, 10, 55, 105, 140))]
            ops.append(("add", cord(pts, [0.18, r0, r0, r0 * 0.9, 0.16]) if not config.FDM else _cord(pts, [0.3, 0.4, 0.4, 0.4, 0.3]), 0.3))
        for g in (40, 160, 265):
            o = u * math.cos(math.radians(g)) + v * math.sin(math.radians(g))
            ops.append(("add", _cord([kn + o * 1.2 + d * 0.2, kn + o * 1.42 + d * 1.0, cuff + o * 1.5], [0.2, 0.3, 0.26]), 0.3))
        # patch on the outside of the left knee, square with stitches
        if s > 0:
            n = _n(np.array([0.35, -0.55, 0.75]))
            uu, vv, ww = frame(n)
            c = kn + n * 1.36
            ops.append(("add", Ellipsoid(c - n * 0.05, (1.15, 1.0, 0.3), np.stack([uu, vv, ww], 1)), 0.03))
            for i in range(10):
                g = 2 * math.pi * i / 10
                o = uu * math.cos(g) * 1.05 + vv * math.sin(g) * 0.92
                ops.append(("add", Cone(c + o * 0.8 + n * 0.1, c + o * 1.2 - n * 0.22, fp(0.19, 0.24)), 0.05))
    # rope belt, twisted, knotted in front
    c = a(0.05, 3.68, 10.05)
    for ph in (0, math.pi):
        q = []
        for g in np.linspace(0, 2 * math.pi, 61):
            m, e = math.cos(12 * g + ph) * 0.2, math.sin(12 * g + ph) * 0.2
            q.append(c + (math.sin(g) * (2.3 + m), -math.cos(g) * ((1.66 if math.cos(g) > 0 else 1.82) + m), e))
        ops.append(("add", Loft([(*p, 0.3, 0.3, 0.3) for p in q], None, n=110, cap=1.0), 0.05))
    k = a(0.6, 1.95, 10.05)
    ops += [("add", Sphere(k, 0.55), 0.08), ("add", cord([k, k + (0.35, -0.45, -0.8), k + (0.5, -0.75, -1.9)], [0.34, 0.32, 0.38]), 0.05), ("add", cord([k, k + (-0.35, -0.4, -0.8), k + (-0.5, -0.75, -1.5)], [0.34, 0.32, 0.38]), 0.05)]
    # sheathed knife behind the right hip
    kp, d = a(-1.7, 5.25, 9.9), _n((-0.5, 0.35, -1.0))
    s = _n(np.cross(d, (0.4, 1.0, 0)))
    ops += [("add", Loft([(*(kp + d * 0.1), 0.42, 0.62, 0.62), (*(kp + d * 1.6), 0.4, 0.56, 0.56), (*(kp + d * 2.8), 0.36, 0.34, 0.34)], s, n=8, blade=True), 0.05), ("add", Cone(kp, kp - d * 1.7, 0.42, 0.46), 0.03), ("add", Sphere(kp - d * 1.8, 0.52), 0.05)]
    # coil of spare line on the left
    c = a(1.6, 5.75, 9.0)
    for j, (r, z) in enumerate(((1.15, 0.0), (0.98, 0.3), (1.2, -0.3))):
        ops.append(("add", Torus(c + (0.1 * j, 0.1 * j, z * 0.4), _n((0.45, 1.0, 0.1 + z * 0.5)), r, fp(0.3, 0.42)), 0.04))
    ops.append(("add", cord([c + (-0.1, 0, 1.1), a(1.3, 5.5, 10.2)], [0.42, 0.42]), 0.08))
    return ops


def head_ops(H):
    """(masses, details) of the wolf's head; local frame: faces -Y, z up, origin in the middle of the skull."""
    C = HEAD + (0, 0, H)
    P = lambda *q: C + HROT @ np.asarray(q, float)  # noqa: E731
    V = lambda *q: HROT @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, HROT if rr is None else HROT @ rr)  # noqa: E731
    rf, fp = config.r_feature, config.fdm_pick
    up = V(0, 0, 1.0)
    m = [("add", E((0, 0.3, 0.35), (1.75, 1.95, 1.55)), 0.4), ("add", E((0, 1.2, -0.7), (1.6, 1.7, 1.8)), 0.6)]
    d = [("add", Loft([(*P(0, -0.7, 0.0), 1.38, 1.05, 0.75), (*P(0, -1.9, -0.22), 1.06, 0.82, 0.52), (*P(0, -3.1, -0.38), 0.88, 0.7, 0.44), (*P(0, -4.0, -0.46), 0.76, 0.6, 0.4)], up, n=16, cap=0.7), 0.35),
         ("add", Loft([(*P(0, -0.2, -1.1), 1.15, 0.5, 0.6), (*P(0, -1.7, -1.12), 0.76, 0.42, 0.42), (*P(0, -3.45, -1.13), 0.52, 0.36, 0.34)], up, n=14, cap=0.8), 0.12)]
    # lip line, nose, nostrils
    d += [("add", E((0, -4.45, -0.18), (0.62, 0.46, 0.48)), 0.08), ("sub", Cone(P(0, -4.95, -0.25), P(0, -4.75, -0.7), 0.08), 0.03)]
    for s in (-1, 1):
        d.append(("sub", E((s * 0.3, -4.86, -0.2), (0.13, 0.2, 0.15)), 0.03))
        lip = [P(s * 0.45, -4.45, -0.82), P(s * 0.74, -3.5, -0.86), P(s * 0.92, -2.2, -0.86), P(s * 1.2, -1.0, -0.72), P(s * 1.42, -0.45, -0.45)]
        d += [("sub", Cone(p, q, 0.13), 0.04) for p, q in zip(lip, lip[1:])]
        d.append(("add", _cord([p + V(-s * 0.05, 0, 0.27) for p in lip], [0.2, 0.24, 0.26, 0.26, 0.2]), 0.12))
        d.append(("add", Cone(P(s * 0.58, -3.75, -0.75), P(s * 0.6, -3.8, -1.35), 0.24, fp(0.17, 0.26)), 0.03))
        for y in (-3.2, -2.75, -2.3):  # whisker pits
            d.append(("sub", Sphere(P(s * 0.86, y, -0.25), 0.09), 0.03))
        # eye under a slanting brow
        e = np.array([s * 1.02, -1.28, 0.72])
        d += [("sub", E(e + (s * 0.12, -0.22, 0.02), (0.6, 0.45, 0.4), rot_matrix(0, -s * 22, 0)), 0.1), ("add", Sphere(P(*(e + (-s * 0.02, 0.0, 0))), 0.42), 0.02), ("sub", Sphere(P(*(e + (s * 0.1, -0.42, 0))), 0.14), 0.02)]
        d.append(("add", _cord([P(s * 0.4, -1.6, 0.9), P(s * 0.85, -1.5, 1.3), P(s * 1.38, -0.88, 1.36), P(s * 1.62, -0.2, 1.1)], [0.22, 0.28, 0.32, 0.26]), 0.3))
        d.append(("add", _cord([P(s * 0.5, -1.85, 0.5), P(s * 1.0, -1.6, 0.26), P(s * 1.55, -0.95, 0.5)], [0.14, 0.18, 0.16]), 0.1))
        # ears: broad blades, hollow in front
        b, t = np.array([s * 1.15, 0.5, 1.5]), np.array([s * 1.9, 0.55, 3.55])
        side = V(1.0, -0.0, 0.0)
        ax = b * 0.55 + t * 0.45
        d.append(("add", Loft([(*P(*b), 0.5, 1.05, 1.05), (*P(*ax), fp(0.42, 0.52), 1.0, 1.0), (*P(*(b * 0.2 + t * 0.8)), fp(0.36, 0.5), 0.56, 0.56), (*P(*t), rf(0.31), 0.32, 0.32)], side, n=12, blade=True), 0.2))
        d.append(("sub", Loft([(*P(*(b + (s * 0.08, -0.62, 0.35))), 0.2, 0.6, 0.6), (*P(*(ax + (0, -0.55, 0))), 0.24, 0.62, 0.62), (*P(*(b * 0.25 + t * 0.75 + (0, -0.5, 0))), 0.12, 0.2, 0.2)], side, n=10, blade=True), 0.08))
        d.append(("add", lock(P(s * 0.85, -0.05, 1.6), V(s * 0.25, -0.2, 1.0), 1.3, 0.3, V(1, 0, 0), V(s * 0.3, 0.1, 1.0), t=0.3), 0.08))
        # cheek locks in three rows, sweeping back
        for y, a0, L in ((-0.35, 0, 1.7), (0.55, 8, 2.1), (1.5, 0, 2.4)):
            for a in np.arange(58, 160, 21) + a0:
                g = math.radians(a)
                o = np.array([s * math.sin(g), 0, math.cos(g)])
                p = np.array([0, y, -0.25]) + o * (1.6, 0, 1.55)
                d.append(("add", lock(P(*p), V(o[0] * 0.7, 0.8, o[2] * 0.7 - 0.2), L * (0.9 + 0.2 * math.sin(a * 7)), 0.45, V(*np.cross(o, (0, 1.0, 0))), V(o[0] * 0.3, 0.6, -0.8), t=0.33, wob=0.1), 0.1))
    d.append(("sub", Cone(P(0, -1.9, 0.62), P(0, -0.6, 1.72), 0.14, 0.2), 0.15))  # furrow of the brow
    for x, y, L in ((-0.6, 0.0, 1.5), (0.0, -0.2, 1.7), (0.6, 0.0, 1.5), (-0.35, 0.9, 1.9), (0.35, 0.9, 1.9)):
        d.append(("add", lock(P(x, y, 1.6), V(x * 0.2, 1.0, 0.45), L, 0.4, V(1, 0, 0), V(0, 0.8, -0.5), t=0.32), 0.1))
    for z, L, n in ((1.1, 2.0, 5), (0.2, 2.1, 5), (-0.7, 2.2, 5)):
        for x in np.linspace(-1.2, 1.2, n) + (0.25 if z == 0.2 else 0.0):
            d.append(("add", lock(P(x, 2.05 - 0.28 * x * x + 0.25 * (1.1 - z), z), V(x * 0.3, 0.9, -0.25), L, 0.46, V(1, 0, 0), V(x * 0.1, 0.25, -1.0), t=0.34), 0.12))
    return m, d


def hair_ops(H):
    """Ruff, mane and the longer locks on chest, elbows, shins and shoulders."""
    a = lambda *q: A(q, H)  # noqa: E731
    rng = np.random.default_rng(12)
    ops = []
    for z, r, L, n, y0 in ((15.7, 1.9, 2.0, 11, 2.3), (16.7, 1.65, 2.2, 11, 1.9), (17.7, 1.5, 2.2, 10, 1.3)):  # ruff, lowest ring first
        for i in range(n):
            g = 2 * math.pi * (i + 0.5 * (n % 2) + rng.uniform(-0.15, 0.15)) / n
            o = np.array([math.sin(g), -math.cos(g), 0])
            if z < 16 and abs(o[0]) > 0.75:
                continue
            ops.append(("add", lock(a(-0.1, y0, z) + o * (r, r * 0.95, 0), o * 0.9 + (0, 0, -0.35), L * rng.uniform(0.85, 1.2), 0.52, np.cross(o, (0, 0, 1.0)), o * 0.25 + (0, 0, -1.0), t=0.34, wob=0.12), 0.12))
    for i, z in enumerate((15.6, 14.4, 13.2, 12.0)):  # mane down the spine
        for x in (-0.7, 0.0, 0.7):
            w = 1 - 0.14 * i
            ops.append(("add", lock(a(x * w, 4.75 + 0.18 * i - 0.12 * abs(x), z + 0.25 * abs(x)), (x * 0.3, 0.9, -0.5), 2.0 * w * rng.uniform(0.9, 1.15), 0.46, (1.0, 0, 0), (x * 0.1, 0.1, -1.0), t=0.33), 0.12))
    for x, z, L in ((-0.9, 14.6, 1.6), (0.9, 14.7, 1.6), (0.0, 14.7, 2.0), (-0.45, 13.6, 1.6), (0.45, 13.5, 1.6), (0.0, 12.7, 1.5)):  # chest
        ops.append(("add", lock(a(x, 1.35 + 0.1 * abs(x) + 0.12 * (14.7 - z), z), (x * 0.2, -0.6, -0.6), L, 0.42, (1.0, 0, 0), (-x * 0.2, 0.05, -1.0), t=0.32), 0.12))
    for s in (-1, 1):
        sh, el = A(J["sh"][s], H), A(J["el"][s], H)
        out = _n((el - sh) + (el - grip(H, s)[0]))
        for g in (-0.4, 0.4):  # point of the elbow
            ops.append(("add", lock(el + (0, g, 0.35), out + (0, 0, 0.2), 1.25, 0.5, (0, 1.0, 0), (0, 0, -1.0), t=0.4, wob=0.05), 0.35))
        for g in (-50, 0, 50):  # tufts capping the shoulder
            t = math.radians(g)
            ops.append(("add", lock(sh + (s * 0.85, -1.0 * math.sin(t), 0.75), (s * 0.6, -0.3 * math.sin(t), -0.7), 1.5, 0.5, (0, 1.0, 0), (-s * 0.1, 0, -1.0), t=0.36), 0.35))
        an, kn = A(J["ankle"][s], H), A(J["knee"][s], H)
        for q in (0.55, 0.78):
            for e in (-1, 1):
                ops.append(("add", lock(kn * (1 - q) + an * q + (e * 0.4, 0.55, 0), (e * 0.4, 0.7, -0.6), 1.4, 0.38, (1.0, 0, 0), (0, 0.15, -1.0), t=0.32), 0.12))
    return ops


def coat(f, H):
    """Short hair over the bare body, lying along each limb."""
    a = lambda *q: A(q, H)  # noqa: E731
    amp, W, L = config.fdm_pick(0.17, 0.15), 0.5, 1.15
    regs = []
    for s in (-1, 1):
        sh, el, kn, an = (A(J[k][s], H) for k in ("sh", "el", "knee", "ankle"))
        p, w, n = grip(H, s)
        for i, (p0, p1, r) in enumerate(((sh, el, 1.8), (el, p + n * 1.6, 1.5), (kn, an, 1.7))):
            regs.append(LockFur([(p0, p1, r)], _n(p1 - p0 + (0, 0, -0.5)), W, L, amp, 50 + 7 * i + s))
    regs.append(LockFur([(a(0, 3.6, 9.5), a(0, 2.8, 15.4), 3.0)], (0, 0.1, -1.0), W * 1.1, L * 1.1, amp, 91))
    p = HEAD + (0, 0, H)
    regs.append(LockFur([(p, p, 2.4)], HROT @ np.array([0, 1.0, -0.2]), 0.42, 0.9, amp * 0.8, 95))
    fur_pass(f, regs, LockFur([], (0, 0.1, -1.0), W, L, amp, 99), band=0.6)


def rod_ops(H):
    """Knotty driftwood rod with whippings, the line and the fish on it in its crown of spray."""
    r = [A(p, H) for p in ROD]
    rf, rh = config.r_feature, config.r_haft
    rod = _cord(r, [rh(0.54), rh(0.5), rh(0.46), rh(0.4), rh(0.36), rh(0.33), rh(0.33)])
    ops = [("add", rod, 0.04)]
    n = len(rod.c)
    for q, k in ((0.04, 1.35), (0.27, 1.25), (0.52, 1.3), (0.66, 1.3)):  # knots
        c, T, U, S, rr = rod.at(q)
        ops.append(("add", Ellipsoid(c + U * 0.12, (rr[0] * k, rr[0] * k, 0.55), np.stack([S, U, T], 1)), 0.15))
    c, T, U, S, rr = rod.at(0.6)
    ops.append(("add", Cone(c, c + _n(U + T * 0.6) * 1.2, 0.36, rf(0.3)), 0.12))  # stub of a twig
    for q in (0.55, 0.57, 0.59, 0.74, 0.76, 0.93, 0.95, 0.97):
        c, T, *_x, rr = rod.at(q)
        ops.append(("add", Torus(c, T, rr[0], config.fdm_pick(0.15, 0.2)), 0.03))
    mouth = np.array([FISH[0] - 0.55, FISH[1] - 0.1, H + 6.6])
    ops.append(("add", _cord([r[-1], (r[-1] + mouth) / 2 + (0.05, 0, 0), mouth - (0, 0, 0.3)], [config.fdm_pick(0.31, 0.5)] * 3), 0.05))
    x, y = FISH
    body = [mouth, (x - 0.35, y - 0.35, H + 5.2), (x + 0.15, y - 0.3, H + 3.6), (x + 0.45, y + 0.1, H + 2.2), (x + 0.4, y + 0.3, H + 0.9)]
    ops += fish_ops(body, 1.12, (1.0, -0.15, 0.0))
    rng = np.random.default_rng(8)
    for ring, (rad, L, m, lean) in enumerate(((0.95, 2.1, 7, 0.45), (1.45, 1.6, 10, 0.75))):
        for i in range(m):
            g = 2 * math.pi * (i + 0.5 * ring + rng.uniform(-0.2, 0.2)) / m
            o = np.array([math.cos(g), math.sin(g), 0])
            q = np.array([x + 0.4, y + 0.2, H + 0.75]) + o * rad
            LL = L * rng.uniform(0.8, 1.25)
            tip = q + (0, 0, LL) + o * lean * 0.8
            ops.append(("add", _cord([q, (q + tip) / 2 - o * 0.1, tip], [0.55, 0.42, config.fdm_pick(0.32, 0.5)]), 0.25))
            if i % 2 == 0:
                ops.append(("add", Sphere(tip, config.fdm_pick(0.42, 0.56)), 0.12))
    return ops


def build(seed=1880):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.2, -R - 0.2, H - 0.8), (R + 0.2, R + 0.2, H + 24.5), config.vox(0.083))
    f.apply_ops(rocks(H))
    X, Y, Z = f.grid()  # weather the outer rocks back from the rim, so the sea runs round them
    edge = np.hypot(X, Y) - (R_top - 0.95) + 0.35 * Noise3(1.3, seed + 9)(X, Y, Z * 1.6)
    f.d = np.maximum(f.d, edge).astype(np.float32)
    sea(f, H, seed)
    f.apply_ops(shore_life(f, H))
    f.apply_ops(creel_ops(H))
    f.apply_ops(gull_ops(H))
    g = Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)
    mass, det = head_ops(H)
    g.apply_ops(flesh_ops(H) + mass)
    coat(g, H)
    ops = hair_ops(H) + det
    for s, yaw, pitch in ((-1, -8, 0), (1, 12, 30)):
        ops += foot_ops(A(J["ankle"][s], H), yaw, pitch)
    g.apply_ops(ops)
    b = Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)
    b.apply_ops(breeches_ops(H))
    nz = Noise3(0.22, seed + 5)
    band = np.nonzero(np.abs(b.d) < 0.3)
    q = b.lo + b.h * np.stack(band, 1)
    b.d[band] += (0.035 * nz(q[:, 0], q[:, 1], q[:, 2])).astype(np.float32)  # wool
    g.d = np.minimum(g.d, b.d)
    del b
    g.apply_ops(rod_ops(H) + fist_ops(H, -1) + fist_ops(H, 1))
    f.d = np.minimum(f.d, g.d)
    del g
    if config.FDM:
        f.d -= 0.09  # thicker all over
    X, Y, Z = f.grid()
    r = np.hypot(X, Y)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    # the water ends at the bevel; what overhangs it higher up may reach the edge of the base
    f.d = np.maximum(f.d, np.broadcast_to(r - np.where(Z < H + 2.6, R_top - 0.2, R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    TOP = float(HEAD[2] + 1.8)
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
    """Top of the skull above the base top (ears excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wulver.py",
#  "items": [
#   {"id": "detail:wulver", "name": "Wulver", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/wulver.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["clawed feet", "fur", "gull", "pointed ears", "wolf head"],
#     "gear": ["breeches", "creel", "fish", "fishing rod", "gutting knife"],
#     "origin": ["scottish"],
#     "pose": ["seated on a sea rock, landing a fish"],
#     "race": ["wulver"],
#     "region": ["shetland"],
#     "role": ["hermit"],
#     "weapons": ["claws"]}}
#  ]}
# ///
