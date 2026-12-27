"""Awakened Shrub, Small, 25 mm base: a rose bush that has had enough of being pruned, climbing out of its burst garden urn with the
gardener's own shears in its fist.

Detail pass, sculpted from scratch:
- Pose: one root-leg swung over the rim and planted on the gardener's straw hat, the other forced out through the broken front
  of the urn; the right branch brandishes the open shears, the left rakes forward with long thorn claws.
- Body: a squat trunk of twisted bark ridges with a face split into it: knothole eyes under a scowling brow, a snapped-off
  twig for a nose, and a jagged crack of a mouth with splinter teeth.
- Foliage: a wild, wind-swept head of clumps shingled with single veined leaves, roses in bloom among them, and thorny canes
  that spring out at the back.
- Base: a terracotta urn with a moulded rim and swags, cracked and spilling soil, its shards on the ground, roots trailing over
  the rim, a snail on the rim, a dropped trowel, and a seedling in a small pot that has just opened its eyes as well.
In FDM the leaves are fewer and larger, and claws, thorns and tools thicker.

Engraved HP 10 (SRD 5.1 Awakened Shrub).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline, PchipInterpolator

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailkit.bases import base_dims
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, ground, lay, new_field, on

META = {"name": "Awakened Shrub", "diam": 25.0, "size": "S", "height": 18.2, "color": (92, 120, 66)}
TAGS = {"category": "monster", "race": "awakened shrub", "creature_type": "plant", "role": "minion",
        "weapons": ["raking branches", "garden shears"], "gear": [], "armor": "none",
        "features": ["leaves", "branches", "root legs", "knothole face", "roses", "thorns", "broken urn"],
        "pose": "climbing out of its broken urn, shears raised"}
HEAD_TOP = None

POT = A(1.2, 4.3, 0.0)
CROWN = A(0.3, 0.5, 14.0)
HAND_R, HAND_L = A(-7.2, -2.6, 13.6), A(5.7, -5.6, 9.2)


def _axis(z):
    """Centre line of the leaning trunk."""
    t = (np.asarray(z, float) - 4.5) / 8.0
    return 0.7 - 0.6 * t, 2.6 - 3.0 * t


def _trunk(f, seed):
    n1, n2 = Noise3(1.7, seed), Noise3(1.0, seed + 1)
    rad = PchipInterpolator([4.0, 5.2, 6.8, 9.2, 11.4, 13.5], [3.0, 2.5, 2.3, 2.85, 2.7, 1.9])

    def fn(X, Y, Z):
        z = np.clip(Z, 4.0, 13.5)
        cx, cy = _axis(z)
        x, y = X - cx, Y - cy
        a = np.arctan2(y, x)
        r = rad(z)
        g = n1(X, Y, Z * 0.45)
        w = np.sqrt(np.sin(5.5 * a + 0.32 * Z + 1.3 * g) ** 2 + 0.03)
        w = w - 0.55 * np.exp(-(np.sin(2.1 * Z + 5 * a + 4 * g) / 0.16) ** 2) * (n2(X, Y, Z) > 0.05)  # plates of bark
        return np.maximum(np.sqrt(x * x + y * y) - r - 0.5 * np.maximum(w, 0) ** 0.7 + 0.28, np.maximum(4.0 - Z, Z - 13.5)) * 0.72
    f.add(Func(fn, (-3.8, -5.0, 3.9), (4.6, 6.4, 13.6)), k=0.3)
    for a0, da, z0, z1, q in ((60, 70, 4.6, 12.6, 0.62), (128, -60, 4.6, 12.4, 0.55), (20, 95, 5.0, 11.0, 0.45), (170, 60, 4.8, 12.0, 0.5)):  # stems grown into it
        P = []
        for t in np.linspace(0, 1, 8):
            z, a = z0 + (z1 - z0) * t, math.radians(a0 + da * t)
            cx, cy = _axis(z)
            P.append(A(cx, cy, z) + A(math.cos(a), math.sin(a), 0) * (float(rad(z)) + 0.15))
        f.add(_limb(P, [q * 1.2, q, q * 0.95, q * 0.9, q], 3), k=0.12)
    for a, z in ((85, 9.6), (15, 8.0)):  # pruned stubs
        cx, cy = _axis(z)
        o, u = A(cx, cy, z), A(math.cos(math.radians(a)), math.sin(math.radians(a)), 0.35)
        f.add(_limb([o + u * 2.0, o + u * 3.7], [0.85, 0.72], 2), k=0.2)
        f.sub(Sphere(o + u * 4.75, 0.72), k=0.05)


def _root(f, P, r0, r1, n=3, twist=5.0, k=0.14):
    """Root or branch of n strands wound round each other along P."""
    P = A(P)
    u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    S = CubicSpline(u / u[-1], P)
    ts = np.linspace(0, 1, 14)
    f.add(_limb([S(t) for t in ts[::2]] + [S(1.0)], [(r0 + (r1 - r0) * t) * 0.9 for t in ts[::2]] + [r1 * 0.9], 4), k=0.25)
    for i in range(n):
        Q = []
        for t in ts:
            M = axes(S(t, 1))
            w = 2 * math.pi * i / n + twist * t
            Q.append(S(t) + (M[:, 0] * math.cos(w) + M[:, 1] * math.sin(w)) * (r0 + (r1 - r0) * t) * 0.62)
        f.add(_limb(Q, [(r0 + (r1 - r0) * t) * 0.58 for t in ts], 2), k=k)


def _spike(f, c, d, L, r, k=0.12):
    """Rose thorn, hooked down."""
    d = _n(d)
    r1 = config.fdm_pick(0.25, 0.42)
    f.add(_limb([c - d * 0.3, c + d * L * 0.55, c + d * L + A(0, 0, -0.22 * L)], [max(r, r1), max(r * 0.65, r1), r1], 3), k=k)


# ------------------------------------------------------------------ urn
def _urn(f, seed, rng):
    pick = config.fdm_pick
    cx, cy = POT[0], POT[1]
    prof = PchipInterpolator([-1, 0.55, 0.95, 1.5, 3.0, 4.4, 5.3, 9], [3.25, 3.25, 2.6, 2.95, 4.0, 4.3, 4.1, 4.1])

    def body(X, Y, Z):
        r = np.sqrt((X - cx) ** 2 + (Y - cy) ** 2)
        d = np.maximum(r - prof(Z), np.maximum(-0.5 - Z, Z - 5.2)) * 0.8
        rim = np.maximum(np.abs(r - 4.2) - 0.75, np.abs(Z - 5.6) - 0.62)
        d = np.minimum(d, rim + 0.0)
        inner = np.maximum(r - np.minimum(prof(Z), 4.2) + pick(1.0, 1.7), 0.9 - Z)
        return np.maximum(d, -inner * 0.8)
    n = Noise3(1.1, seed + 5)

    def breach(X, Y, Z):  # jagged V in the front, down to a stub of wall
        a = np.arctan2(X - cx - 0.4, -(Y - cy))
        zig = 0.10 * np.abs((Z * 1.25) % 2 - 1) + 0.03 * n(X, Y, Z)
        half = 0.16 + 0.11 * Z + zig
        return np.maximum(np.maximum((np.abs(a) - half) * 3.6, 1.1 - Z), Y - cy) * 0.7
    urn = Func(lambda X, Y, Z: np.maximum(body(X, Y, Z), -breach(X, Y, Z)), POT + A(-5.1, -5.1, -0.5), POT + A(5.1, 5.1, 6.4))
    f.add(urn, k=0.05)
    f.add(Torus(POT + A(0, 0, 6.15), (0, 0, 1.0), 4.45, 0.3), k=0.08)
    f.sub(Func(breach, POT + A(-5.4, -5.4, 0.9), POT + A(5.4, 0.2, 7.0)), k=0.05)
    r = pick(0.27, 0.42)
    m = 7
    for i in range(m):  # swags hung from rosettes
        a0, a1 = (math.radians(-28 + 236 * (i + e) / m) for e in (0, 1))
        P = []
        for t in np.linspace(0, 1, 7):
            a = a0 + (a1 - a0) * t
            z = 4.3 - 1.35 * math.sin(math.pi * t)
            q = float(prof(z)) + 0.06
            P.append(POT + A(q * math.cos(a), q * math.sin(a), z))
        f.add(_limb(P, [r, r * 1.2, r * 1.5, r * 1.7, r * 1.5, r * 1.2, r], 3), k=0.06)
        c = POT + A(4.25 * math.cos(a0), 4.25 * math.sin(a0), 4.3)
        f.add(Sphere(c, pick(0.52, 0.62)), k=0.05)
    for w0 in (-30, 212):  # cracks running back from the breach
        a, z, P = math.radians(w0), 5.8, []
        s = 1 if w0 < 0 else -1
        for j in range(6):
            q = float(prof(min(z, 4.8))) + (0.9 if z > 5 else 0.06)
            P.append(POT + A(q * math.cos(a), q * math.sin(a), z))
            a += s * rng.uniform(0.02, 0.24)
            z -= rng.uniform(0.6, 1.0)
        f.sub(_limb(P, [0.3, 0.26, 0.24, 0.22, 0.18, 0.1], 2), k=0.04)
    # soil inside and pouring from the breach
    n2 = Noise3(0.9, seed + 6)

    def soil(X, Y, Z):
        r = np.sqrt((X - cx) ** 2 + (Y - cy) ** 2)
        top = 5.3 - 0.05 * r * r - np.clip(-(Y - cy) - 2.0, 0, 9) * 1.45
        fan = np.abs(X - cx - 0.5) - 1.7 - 0.42 * np.clip(-(Y - cy) - 2.2, 0, 9)
        side = np.minimum(r - prof(Z) + 0.35, np.maximum(fan, Y - cy))
        return np.maximum(Z - top + 0.32 * n2(X, Y, Z), side) * 0.55
    f.add(Func(soil, (cx - 6.0, cy - 7.5, -0.5), (cx + 6.0, cy + 4.0, 6.2)), k=0.12)
    for i in range(pick(26, 13)):  # clods rolling out
        x, y = cx + 0.5 + rng.uniform(-3.0, 3.0), cy - rng.uniform(3.4, 8.0)
        q = rng.uniform(*pick((0.28, 0.6), (0.45, 0.7)))
        f.add(Ellipsoid(lay(f, x, y, 0.1, 5.0), (q, q * 0.85, q * 0.8), rot_matrix(*rng.uniform(0, 180, 3))), k=0.08)


def _shards(f, rng):
    for x, y, yaw, tilt, s in ((-0.6, -5.4, 20, 26, 1.25), (1.9, -7.4, 100, -18, 1.05), (-1.4, -9.0, 60, 20, 0.85), (6.6, -5.6, -40, 24, 1.05)):
        L = Local(lay(f, x, y, 0.35), rot_matrix(tilt, 8, yaw), s)
        t = config.fdm_pick(0.42, 0.6) / s
        V = A([(-1.3, -0.7), (0.2, -1.2), (1.35, -0.2), (0.6, 1.0), (-0.9, 0.8)])

        def fn(X, Y, Z, L=L, t=t, V=V):
            q = [(L.R[0, i] * (X - L.c[0]) + L.R[1, i] * (Y - L.c[1]) + L.R[2, i] * (Z - L.c[2])) / L.s for i in range(3)]
            d = np.abs(q[2] + 0.13 * q[0] ** 2) - t
            for i in range(5):
                e = V[(i + 1) % 5] - V[i]
                nx, ny = e[1], -e[0]
                k = math.hypot(nx, ny)
                d = np.maximum(d, ((q[0] - V[i][0]) * nx + (q[1] - V[i][1]) * ny) / k)
            return d * L.s * 0.9
        f.add(Func(fn, L.c - 1.9 * s, L.c + 1.9 * s), k=0.06)


# ------------------------------------------------------------------ legs
def _foot(f, c, yaw, s=1.0, toes=5, skip=()):
    """Root toes that grip whatever is under them."""
    for i in range(toes):
        if i in skip:
            continue
        a = math.radians(yaw + (i - (toes - 1) / 2) * 46)
        u, v = A(math.sin(a), -math.cos(a), 0), A(math.cos(a), math.sin(a), 0) * (0.3 if i % 2 else -0.3)
        P = [c + A(0, 0, 0.5), c + u * 0.9 * s + A(0, 0, 0.35)]
        for t, w in ((1.8, 1.0), (2.8, -0.4)):
            q = c + u * t * s + v * w
            P.append(lay(f, q[0], q[1], 0.12, 2.0))
        f.add(_limb(P, [0.72 * s, 0.6 * s, 0.46 * s, config.fdm_pick(0.3, 0.42)], 6), k=0.12)


def _legs(f):
    pick = config.fdm_pick
    # over the rim, onto the hat
    _root(f, [(-0.6, 1.6, 6.4), (-2.6, 0.2, 7.9), (-4.3, -1.9, 7.3), (-4.9, -3.2, 4.6), (-4.4, -3.7, 1.7)], 1.25, 0.8, 3, 5.0)
    f.add(Ellipsoid(A(-4.45, -2.6, 7.1), (0.95, 1.0, 0.9)), k=0.3)  # knee burl
    f.sub(Sphere(A(-4.9, -3.4, 7.5), 0.3), k=0.15)
    _foot(f, A(-4.4, -3.8, 1.05), -22)
    # through the breach
    _root(f, [(1.6, 1.4, 5.6), (2.6, -0.9, 5.0), (3.4, -2.6, 3.6), (3.4, -3.6, 1.6), (3.4, -3.9, 0.6)], 1.25, 0.85, 3, -5.0)
    _foot(f, A(3.4, -4.0, 0.5), 14)
    # roots still trailing over the rim
    for a, L, s in ((35, 4.6, 1), (78, 3.0, -1), (118, 5.0, 1), (160, 3.6, -1), (8, 3.2, 1)):
        P = []
        for t in np.linspace(0, 1, 6):
            w = math.radians(a + s * 16 * t * t + 5 * math.sin(7 * t))
            z = 6.5 - L * max(0.0, t - 0.3) / 0.7
            q = 2.4 + 2.75 * min(1.0, t / 0.35) - 0.75 * max(0.0, t - 0.45) / 0.55
            P.append(POT + A(q * math.cos(w), q * math.sin(w), z - (0.4 if t == 0 else 0)))
        f.add(_limb(P, [0.62, 0.58, 0.55, 0.5, 0.42, pick(0.3, 0.42)], 5), k=0.15)


# ------------------------------------------------------------------ face
def _face(f):
    pick = config.fdm_pick

    def at(x, z, lift=0.0):
        cx, cy = _axis(z)
        return on(f, A(cx, cy, z), A(x * 0.36 - 0.03, -1.0, 0), lift, 5.0)
    # smooth the ridges under the face a little
    for x, z, r in ((0, 9.6, 1.9), (0, 8.2, 1.5)):
        f.add(Ellipsoid(at(x, z, -1.0), (r, 1.05, r * 0.8)), k=0.5)
    P = {}
    for s in (-1, 1):
        P[s] = at(s * 1.12, 10.0)
    chin = [at(x, z) for x, z in ((-1.75, 8.55), (-1.1, 7.75), (-0.45, 8.1), (0.2, 7.55), (0.85, 8.05), (1.6, 8.65))]
    lip = [p + A(0, 0, 0.62) for p in chin]
    nose = at(0.05, 9.2)
    for s in (-1, 1):  # knothole rims, brow
        d = _n(A(s * 0.3, -1, -0.05))
        f.add(Torus(P[s] - d * 0.05, d, pick(0.74, 0.8), 0.3), k=0.12)
        f.sub(Ellipsoid(P[s] + d * 0.1, pick((0.62, 0.85, 0.58), (0.66, 0.9, 0.62))), k=0.08)
        f.add(Sphere(P[s] - d * 0.35 + A(-s * 0.08, 0, -0.08), pick(0.29, 0.31)), k=0.04)  # ember of an eye
        b = [at(s * 0.22, 10.25, 0.25), at(s * 1.0, 10.85, 0.42), at(s * 1.9, 11.4, 0.3), at(s * 2.5, 11.55, 0.5)]
        f.add(_limb(b, [0.42, 0.55, 0.48, pick(0.3, 0.42)], 6), k=0.14)
        f.add(_limb([at(s * 1.6, 9.2, 0.0), at(s * 2.0, 8.7, 0.05), at(s * 2.05, 8.0, 0.0)], [pick(0.3, 0.45), pick(0.42, 0.55), pick(0.3, 0.45)], 4), k=pick(0.15, 0.3))  # cheek
    f.add(_limb([nose - A(0, -0.4, -0.3), nose + A(0.1, -0.7, -0.1), nose + A(0.18, -1.35, -0.25)], [0.52, 0.46, 0.4], 4), k=0.15)  # broken-off twig
    f.sub(Sphere(nose + A(0.2, -1.85, -0.25), 0.3), k=0.05)
    mid = [(a + b) / 2 + A(0, -0.15, 0) for a, b in zip(chin, lip)]
    f.add(_limb([p + A(0, 0.15, pick(0.62, 0.9)) for p in mid], [pick(0.32, 0.5)] * 6, 3), k=0.15)
    f.add(_limb([p + A(0, 0.1, -pick(0.68, 0.98)) for p in mid], [pick(0.34, 0.5)] * 6, 3), k=0.15)
    f.sub(_limb(mid, [q * pick(1.0, 1.15) for q in (0.25, 0.48, 0.57, 0.59, 0.48, 0.23)], 3), k=pick(0.06, 0.25))
    for i, x in enumerate(pick((0.7, 1.6, 2.5, 3.4, 4.3), (1.5, 3.4))):  # splinter teeth, up and down in turn
        j = min(int(x), 4)
        p = mid[j] + (mid[j + 1] - mid[j]) * (x - j) + A(0, 0.12, 0)
        s = 1 if i % 2 else -1
        f.add(Cone(p + A(0, 0.1, s * 0.6), p + A(0, -0.1, -s * 0.12), pick(0.32, 0.42), pick(0.2, 0.32)), k=0.03)


# ------------------------------------------------------------------ arms
def _shears(f, c, d, side):
    """Open hedge shears: c the grip, d the way the blades point, side across them."""
    pick = config.fdm_pick
    d = _n(d)
    s = _n(side - d * (side @ d))
    n = np.cross(s, d)
    piv = c + d * 2.9
    t = pick(0.62, 1.1)
    for q in (-1, 1):
        o = n * q * pick(0.16, 0.2)
        tip = piv + d * 5.6 + s * q * 1.75
        f.add(FlatCone(piv - d * 0.4 - s * q * 0.15 + o, tip + o, 1.0, pick(0.3, 0.42), t, side=s, rr=0.12), k=0.04)
        f.add(_limb([piv - s * q * 0.1 + o, c + d * 1.2 - s * q * 0.62, c - d * 0.4 - s * q * 0.62], [pick(0.4, 0.55)] * 3, 4), k=0.08)
        f.add(_limb([c + d * 0.7 - s * q * 0.62, c - d * 1.0 - s * q * 0.66, c - d * 2.0 - s * q * 0.72], [0.52, 0.62, 0.58], 4), k=0.05)
    f.add(Ellipsoid(piv, (0.62, 0.62, 0.62)), k=0.05)
    M = np.stack([s, n, d], 1)
    for i, z in enumerate((-0.75, 0.0, 0.75)):  # twigs wound round both handles
        P = [c + M @ A(1.45 * math.cos(w), 0.86 * math.sin(w), z + 0.12 * w - 0.35) for w in np.linspace(0.3 * i, 0.3 * i + 5.6, 12)]
        f.add(_limb(P, [0.46] * 9 + [0.42, 0.38, pick(0.28, 0.4)], 3), k=0.08)


def _arms(f):
    pick = config.fdm_pick
    d, side = A(-0.22, -0.18, 1.0), A(1.0, -0.35, 0)
    _root(f, [(-1.4, 0.0, 10.9), (-3.8, -0.4, 10.6), (-6.4, -0.9, 10.9), (-7.4, -1.4, 12.2), tuple(HAND_R + A(0.2, 0.7, -0.2))], 1.0, 0.72, 3, 5.0)
    _shears(f, HAND_R, d, side)
    _root(f, [(1.6, -0.4, 10.6), (3.9, -1.2, 10.2), (5.7, -2.4, 9.4), (6.0, -4.2, 9.1), tuple(HAND_L)], 1.0, 0.75, 3, -5.0)
    f.add(Ellipsoid(HAND_L, (1.0, 0.95, 0.75)), k=0.25)
    for a, L, z in ((-52, 2.6, 0.15), (-18, 3.4, 0.45), (14, 3.5, 0.45), (46, 2.9, 0.1)):  # long thorn claws
        u = rot_matrix(0, 0, a - 6) @ A(0, -1.0, 0)
        P = [HAND_L + u * 0.3, HAND_L + u * L * 0.42 + A(0, 0, z), HAND_L + u * L * 0.8 + A(0, 0, z - 0.7), HAND_L + u * L * 0.95 + A(0, 0, z - 2.0)]
        f.add(_limb(P, [0.55, 0.52, 0.42, pick(0.27, 0.42)], 6), k=0.1)
        f.add(Sphere(P[1], 0.6), k=0.1)
    P = [HAND_L + A(-0.6, 0.2, 0), HAND_L + A(-1.7, -0.6, -0.5), HAND_L + A(-1.8, -1.5, -1.5)]
    f.add(_limb(P, [0.5, 0.46, pick(0.27, 0.42)], 5), k=0.1)
    for c, u in ((A(-5.0, -0.7, 10.7), (0, -0.3, -1)), (A(-3.6, -0.5, 10.6), (0, -1, 0.2)), (A(-7.2, -1.2, 11.8), (-1, 0.2, 0)), (A(-6.0, -0.8, 10.8), (0, 0.8, 0.7)),
                 (A(4.6, -1.7, 9.9), (0.7, 0.6, 0.5)), (A(5.9, -3.2, 9.2), (1, 0.2, 0.2)), (A(3.6, -1.1, 10.2), (0.2, -0.8, -0.7)), (A(5.95, -4.0, 9.1), (-0.8, 0, 0.7))):
        _spike(f, on(f, c, u, 0.0, 2.0), A(u), 0.95, 0.42)


# ------------------------------------------------------------------ foliage
def _leaf(c, along, nrm, L, W, t, droop=0.25, under=None):
    """Pointed leaf from its stalk at c: a fold along the midrib, side veins, the tip curling down. t: half thickness; under: depth below the fold
    where the leaf is backed by the bush."""
    under = under or t
    y = _n(along)
    z = _n(A(nrm) - y * (A(nrm) @ y))
    x = np.cross(y, z)

    U, V = (0, 0.12, 0.3, 0.45, 0.65, 0.85, 1.0), (0.25, 0.68, 0.97, 1.0, 0.8, 0.5, config.fdm_pick(0.22, 0.4))

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        a, b, e = (v[0] * q[0] + v[1] * q[1] + v[2] * q[2] for v in (x, y, z))
        u = np.clip(b / L, 0, 1)
        w = W * np.interp(u, U, V)
        ab = np.abs(a)
        mid = 0.30 * ab - droop * L * u * u
        if not config.FDM:
            mid = mid + 0.045 * np.cos((b - 0.9 * ab) * 2 * math.pi / (0.24 * L)) * np.clip((w - ab) / 0.25, 0, 1)
        top = mid - config.fdm_pick(0.15, 0.2) * np.exp(-(ab / 0.13) ** 2)
        return smax(np.maximum(ab - w, np.maximum(-b, b - L)) * 0.8, np.maximum(e - top - t, mid - under - e) * 0.85, config.fdm_pick(0.2, 0.35))
    m = c + y * L * 0.5
    r = 0.5 * L + W * 0.6 + 0.4 + under - t
    return Func(fn, m - r, m + r)


def _grad(f, p, e=0.35):
    P = np.array([p + s * e * np.eye(3)[i] for i in range(3) for s in (-1, 1)])
    v = f.sample(P)
    return _n(A(v[1] - v[0], v[3] - v[2], v[5] - v[4]))


def _rose(f, p, n, r):
    """Open rose: a bud wrapped in rings of petals."""
    M = axes(n)
    f.add(Ellipsoid(p, (r * 0.95, r * 0.95, r * 0.6), M), k=0.08)
    t = config.fdm_pick(0.33, 0.44)
    rings = ((5, 0.86, 0.10, 0.62), (4, 0.5, 0.42, 0.44)) if not config.FDM else ((5, 0.84, 0.12, 0.62),)
    for m, q, h, w in rings:
        for i in range(m):
            a = 2 * math.pi * i / m + 9 * q
            u, v = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a), -M[:, 0] * math.sin(a) + M[:, 1] * math.cos(a)
            tl = _n(M[:, 2] + u * (0.85 if q > 0.7 else 0.3))
            R = np.stack([np.cross(v, tl), v, tl], 1)
            f.add(Ellipsoid(p + u * r * q + M[:, 2] * r * h, (t, r * w, r * 0.62), R), k=0.03)
    f.add(Sphere(p + M[:, 2] * r * 0.55, r * 0.36), k=0.05)


def _foliage(f, rng):
    pick = config.fdm_pick
    clumps = [((0, 0.4, 0.2), (3.7, 3.5, 2.7)), ((-2.9, -0.2, 0.2), (2.2, 2.2, 1.9)), ((3.0, 0.0, 0.0), (2.2, 2.3, 1.9)), ((-1.5, -1.5, 1.4), (2.1, 1.8, 1.7)),
              ((1.7, -1.6, 1.2), (2.0, 1.8, 1.7)), ((-1.9, 2.7, 0.9), (2.4, 2.4, 2.1)), ((2.2, 2.9, 0.3), (2.4, 2.4, 2.1)), ((0.2, 1.4, 2.6), (2.4, 2.4, 1.7)),
              ((0.1, 4.2, -1.0), (2.2, 2.0, 2.0)), ((-3.3, 2.4, -1.2), (1.7, 1.8, 1.6)), ((3.8, 2.0, -1.4), (1.6, 1.8, 1.5))]
    f.apply_ops([("add", Ellipsoid(CROWN + A(c), e), 0.35) for c, e in clumps])
    # single leaves, laid from the lowest upward and swept back
    pts = []
    n = pick(3000, 1500)
    gap = pick(1.12, 1.55)
    for i in range(n):
        z = 1 - 2 * (i + 0.5) / n
        a = i * 2.39996 + rng.uniform(-0.1, 0.1)
        q = math.sqrt(1 - z * z)
        d = A(q * math.cos(a), q * math.sin(a), z)
        if z < -0.62 or (d[1] < -0.35 and z < -0.12):
            continue
        p = f.surface_point(CROWN, d, 8.5)
        if p is None or p[2] < 10.4 or np.linalg.norm(p - CROWN) > 7.0 or p[0] < -5.6:
            continue
        pts.append(p)
    rng.shuffle(pts)
    keep = []
    for p in pts:
        if all(np.linalg.norm(p - q) > gap for q in keep):
            keep.append(p)
    keep.sort(key=lambda p: p[2] - 0.35 * p[1])
    leaves = []
    for p in keep:
        g = _grad(f, p, 0.5)
        flow = A(p[0] - CROWN[0], (p[1] - CROWN[1]) * 0.9 + 1.2, 0) * 0.35 + A(0, 0.3, -0.75) + rng.normal(size=3) * 0.32
        if p[1] < CROWN[1] - 1.5 and p[2] < 14.2:  # fringe over the brow parts to the sides
            flow = A(np.sign(p[0] - 0.2) * 0.9, -0.5, -0.35)
        y = _n(flow - g * (flow @ g)) + g * (rng.uniform(0.08, 0.36) - pick(0.0, 0.1))
        L = rng.uniform(2.0, 2.7) * pick(1.0, 1.2)
        leaves.append(_leaf(p - g * pick(0.2, 0.05) - _n(y) * 0.5, y, g, L, L * pick(0.33, 0.36), pick(0.32, 0.42), 0.25, pick(0.75, 1.3)))
    for q in leaves:
        f.add(q, k=pick(0.04, 0.1))
    # canes springing out of the crown, with thorns and leaves of their own
    for P in ([(1.0, 2.6, 15.6), (1.8, 4.6, 18.0), (3.0, 6.2, 18.8), (4.2, 7.4, 18.0)], [(-1.4, 2.6, 15.6), (-2.4, 3.8, 18.2), (-4.0, 4.6, 19.4), (-5.4, 5.2, 18.9)],
              [(3.0, 1.4, 14.0), (5.6, 2.2, 15.4), (7.2, 2.6, 15.2), (8.2, 2.6, 13.9)]):
        P = A(P)
        r = pick(0.48, 0.6)
        f.add(_limb(list(P), [0.65, r, r, pick(0.4, 0.55)], 8), k=0.12)
        t = _n(P[3] - P[2])
        up = _n(np.cross(np.cross(t, A(0, 0, 1.0)), t))
        up = _n(up + np.cross(t, up) * 0.35 - A(0, 0.55, 0))
        up = _n(up - t * (up @ t))
        side = np.cross(t, up)
        t0 = pick(0.42, 0.6)
        f.add(_leaf(P[3] - t * 0.5, t + A(0, 0, -0.15), up, 2.3, 0.85, t0, 0.15), k=0.12)
        for s in (-1, 1):
            f.add(_leaf(P[2] + t * 0.15, side * s + t * 0.6, up, 2.0, 0.78, t0, 0.2), k=0.12)
        for i, u in ((1, up * -1), (1, side), (2, -up)):
            _spike(f, P[i] * 0.75 + P[i + 1] * 0.25 + _n(A(u)) * 0.3, A(u), 0.85, 0.36)
    # roses
    for d, r in (((-0.62, -0.75, 0.42), 1.3), ((0.75, -0.6, 0.55), 1.2), ((0.1, -0.35, 1.0), 1.15), ((-0.95, 0.5, 0.25), 1.2), ((0.35, 0.95, 0.35), 1.35), ((-0.35, 0.8, 0.8), 1.15), ((1.0, 0.35, 0.05), 1.05)):
        p = f.surface_point(CROWN, _n(A(d)), 8.0)
        if p is not None:
            _rose(f, p + _n(A(d)) * 0.1, _n(A(d)), r)


# ------------------------------------------------------------------ garden things
def _hat(f):
    """The gardener's straw hat, trodden flat on one side."""
    c, pick = A(-5.4, -6.2, 0.25), config.fdm_pick
    R = rot_matrix(4, -5, 0)
    L = Local(c, R)

    def fn(X, Y, Z):
        x, y, z = (R[0, i] * (X - c[0]) + R[1, i] * (Y - c[1]) + R[2, i] * (Z - c[2]) for i in range(3))
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        weave = pick(0.09, 0.07) * np.cos(2 * math.pi * r / pick(0.62, 0.9)) + pick(0.05, 0.0) * np.cos(26 * a) * (r > 1.2)
        rim = 3.1 + 0.18 * np.sin(3 * a + 1) + 0.12 * np.sin(8 * a)
        h = 0.32 + 0.3 * np.sin(2 * a + 0.6) * np.clip((r - 1.9) / 1.5, 0, 1)
        brim = np.maximum(r - rim, np.abs(z - h * 0.5) - h * 0.5 - 0.3)
        dome = smax(np.sqrt((x / 1.75) ** 2 + (y / 1.75) ** 2 + (z / 2.5) ** 2) * 1.75 - 1.75, 1.3 - np.sqrt((x - 0.3) ** 2 + (y / 1.4) ** 2 + (z - 3.0) ** 2), 0.3)
        return (np.minimum(brim, dome) - weave) * 0.75
    f.add(Func(fn, c - A(4.0, 4.0, 1.2), c + A(4.0, 4.0, 3.2)), k=0.08)
    f.add(Torus(L.p((0, 0, 0.8)), R[:, 2], 1.7, pick(0.32, 0.45)), k=0.05)  # ribbon


def _trowel(f):
    pick = config.fdm_pick
    c = lay(f, 5.0, -8.2, 0.4)
    d = _n(A(1.0, 0.42, 0.02))
    f.add(FlatCone(c - d * 0.2, c - d * 2.6, 0.95, 0.35, pick(0.65, 1.0), side=np.cross(d, A(0, 0, 1.0)), rr=0.15), k=0.05)
    f.add(_limb([c - d * 0.4 + A(0, 0, 0.2), c + d * 0.5 + A(0, 0, 0.45), c + d * 1.2 + A(0, 0, 0.25)], [0.4, 0.4, 0.42], 4), k=0.08)
    f.add(_limb([c + d * 1.1 + A(0, 0, 0.25), c + d * 2.0 + A(0, 0, 0.22), c + d * 2.9 + A(0, 0, 0.15)], [0.5, 0.62, 0.55], 4), k=0.05)


def _seedling(f):
    """A small pot whose sprout has woken up too."""
    pick = config.fdm_pick
    c = A(8.3, -1.6, 0.0)
    f.add(Cone(c + A(0, 0, 0.4), c + A(0, 0, 1.5), 1.0, 1.3), k=0.05)
    f.add(Torus(c + A(0, 0, 1.95), (0, 0, 1.0), 1.2, 0.36), k=0.05)
    f.add(_limb([c + A(0, 0, 1.6), c + A(0, -0.1, 2.8), c + A(0, -0.2, 3.7)], [0.7, 0.6, 0.85], 5), k=0.12)
    h = c + A(0, -0.2, 3.8)
    f.add(Sphere(h, 0.95), k=0.1)
    for s in (-1, 1):
        f.sub(Sphere(h + A(s * 0.38, -0.88, 0.12), pick(0.24, 0.3)), k=0.04)
        f.add(_leaf(h + A(s * 0.1, 0.1, 0.6), A(s * 0.8, 0.2, 0.75), A(-s * 0.7, -0.1, 0.7), 2.1, 0.85, pick(0.42, 0.6), 0.2), k=0.15)
    f.sub(Ellipsoid(h + A(0, -0.95, -0.38), (0.24, 0.25, 0.16)), k=0.04)


def _snail(f):
    pick = config.fdm_pick
    a = math.radians(172)
    t, o = A(-math.sin(a), math.cos(a), 0) * -1, A(math.cos(a), math.sin(a), 0)
    c = POT + o * 4.3 + A(0, 0, 6.4)
    f.add(_limb([c - t * 1.3, c, c + t * 1.1 + A(0, 0, 0.15), c + t * 1.6 + A(0, 0, 0.7)], [0.3, 0.45, 0.42, 0.42], 5), k=0.1)
    s = c - t * 0.1 + A(0, 0, 1.15)
    f.add(Ellipsoid(s, (0.72, 1.15, 1.15), np.stack([o, t, A(0, 0, 1.0)], 1)), k=0.05)
    f.sub(_limb([s + o * q * 0.68 + t * r * math.cos(w) + A(0, 0, r * math.sin(w)) for q in (1,) for w, r in zip(np.linspace(0, 9, 16), np.linspace(0.85, 0.1, 16))], [pick(0.2, 0.26)] * 16, 2), k=0.04)
    for q in (-1, 1):
        f.add(_limb([c + t * 1.6 + A(0, 0, 0.8), c + t * 1.95 + o * q * 0.3 + A(0, 0, 1.45)], [pick(0.3, 0.42)] * 2, 2), k=0.06)


def build(seed=1811):
    global HEAD_TOP
    D = META["diam"]
    rng = np.random.default_rng(seed)
    f = new_field(D, 23.5, 0.083)
    f.add(ground(base_dims(D)[0], "earth", seed), k=0.0)
    _urn(f, seed, rng)
    _hat(f)
    _shards(f, rng)
    _trunk(f, seed)
    _legs(f)
    _arms(f)
    _face(f)
    _foliage(f, rng)
    _trowel(f)
    _seedling(f)
    _snail(f)
    f.d -= config.fdm_pick(0.055, 0.1)  # a little thicker all over: leaf edges, petals, thorns
    p = f.surface_point(CROWN, (0, 0, 1.0), 6.0)
    HEAD_TOP = float(p[2])
    return finish(f, D, config.vox(0.007))


def measure_height(m):
    """Top of the foliage above the base top (canes and shears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/awakened_shrub.py",
#  "items": [
#   {"id": "detail:awakened_shrub", "name": "Awakened Shrub", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.2, "preview": "dnd-minis/previews/detail/awakened_shrub.jpg", "hp": 10, "armor_class": 9, "challenge": 0.0, "stat_block": "Awakened Shrub (SRD 5.1)", "engraved": "HP 10",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["slashing"],
#     "environment": ["forest", "jungle", "laboratory", "swamp"],
#     "features": ["branches", "broken urn", "knothole face", "leaves", "root legs", "roses", "thorns"],
#     "pose": ["climbing out of its broken urn, shears raised"],
#     "race": ["awakened shrub"],
#     "resistance": ["piercing"],
#     "role": ["minion"],
#     "vulnerability": ["fire"],
#     "weapons": ["garden shears", "raking branches"]}}
#  ]}
# ///
