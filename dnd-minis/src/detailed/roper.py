"""Roper, Large, 50 mm base: the stalagmite that was not one, hauling a halfling miner off the cave floor feet first into its maw.

Detail pass, sculpted from scratch:
- Body: a leaning column of flowstone with its tip hooked forward: fluted curtains, drip ledges with small stalactites
  hanging from them, terraces that run out over the floor and hide a skirt of gripping feet.
- Face: a maw wider than a man is thick, with a lumpy lip and two rows of stone fangs round a ringed gullet; over it
  one great eye with a slit pupil, turned to its catch, under a scowling brow of broken slabs.
- Six tendrils, ringed, with suckers below and a barbed pad at the tip: one round the miner's ankles, one holding up the pickaxe it
  has snatched, one drawn back to strike, one wound round a stalagmite, one arched over the back and one feeling along the floor.
- The miner: stretched between the tendril and the stalagmite he hugs, one bare foot kicking free, mouth open in a yell.
- Joke for the back: a climber took it for rock; the piton and the knotted rope are still in it.
- Base: cave floor with stalagmites, a rimstone pool, the miner's fallen lantern, and the bones of earlier meals below the maw.
In FDM the tendrils, fangs and rope are thicker and the suckers are left out.

Engraved HP 93 (SRD 5.1 Roper).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.bone_golem import _facing, _long_bone
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _curve, _limb
from detailed.skeleton_mage import _skull
from detailed.yokai_kit import A, axes, finish, ground, lay, new_field

META = {"name": "Roper", "diam": 50.0, "size": "L", "height": 40.5, "color": (138, 132, 124)}
TAGS = {"category": "monster", "race": "roper", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "tendrils"], "gear": ["lantern", "pickaxe", "rope"], "armor": "none",
        "features": ["stalagmite body", "single eye", "fanged mouth", "tendrils", "cave base", "victim"],
        "pose": "leaning forward, hauling a halfling miner into its maw"}
HEAD_TOP = None

# centre line and radius of the body by height
_ZS = (0, 3, 8, 14, 20, 26, 31, 35, 38.5, 41)
_CX = (-2.6, -2.6, -2.5, -2.3, -2.0, -1.8, -1.9, -2.2, -2.6, -3.0)
_CY = (4.6, 4.5, 4.2, 3.4, 2.2, 0.6, -1.3, -3.4, -5.6, -7.4)
_RR = (11.6, 10.2, 9.5, 9.3, 8.4, 6.9, 5.0, 3.4, 2.1, 0.9)
MAW_Z, MAW_W, MAW_H = 12.6, 6.7, 5.3
ANK = A(5.2, -11.6, 17.6)         # the caught ankles
GRIP = A(18.2, -9.4, 0.0)        # foot of the stalagmite the miner holds
PICK = A(-17.0, -8.0, 27.0)       # where the tendril holds the pickaxe


def _at(z, col):
    return np.interp(z, _ZS, col)


def _mid(z):
    return A(_at(z, _CX), _at(z, _CY), z)


# ------------------------------------------------------------------ body
def _column(f, seed):
    n1, n2, n3 = Noise3(5.0, seed), Noise3(1.7, seed + 1), Noise3(0.6, seed + 2)
    pick = config.fdm_pick

    def fn(X, Y, Z):
        z = np.clip(Z, 0, 41)
        x, y = X - _at(z, _CX), Y - _at(z, _CY)
        a = np.arctan2(y, x)
        big = n1(X, Y, Z)
        r = _at(z, _RR)
        g = np.clip(r / 9.0, 0.15, 1.1)
        w = np.abs(np.sin(5.5 * a + 0.9 * big + 0.05 * z))              # curtains of flowstone
        flute = 1.0 * (w ** 0.7 - 0.6)
        t = z / 5.6 + 0.35 * np.sin(2 * a + 1.0) + 0.5 * big            # drip ledges: swell downward, then cut back
        s = t - np.floor(t)
        ledge = np.where(s > 0.22, (1 - s) / 0.78, s / 0.22) - 0.5
        r = r + g * (0.75 * flute + 1.15 * ledge + 0.5 * big) + 0.16 * n2(X, Y, Z) + pick(0.1, 0.03) * n3(X, Y, Z)
        d = np.sqrt(x * x + y * y) - r
        return smax(d * 0.62, Z - 41.0, 0.8)
    f.add(Func(fn, (-17.5, -13, -0.6), (12.5, 19, 41.6)), k=0.5)
    f.add(Sphere(_mid(40.6), 1.0), k=0.5)


def _skirt(f, rng):
    """Terraces of flowstone and the feet that creep out from under them."""
    for i in range(17):
        a = 2 * math.pi * i / 17 + rng.uniform(-0.08, 0.08)
        d = A(math.cos(a), math.sin(a), 0)
        c = A(-2.6, 4.6, 0) + d * 11.6
        f.add(Ellipsoid(c + A(0, 0, 0.9), (2.6, 1.5, 1.2), rot_matrix(0, 12, math.degrees(a))), k=0.6)
        for q in (-0.5, 0.5):                                         # two blunt toes
            e = rot_matrix(0, 0, q * 34) @ d
            f.add(_limb([c + d * 1.4 + A(0, 0, 0.7), c + d * 2.2 + e * 0.7 + A(0, 0, 0.75), c + d * 2.4 + e * 1.7 + A(0, 0, 0.35)], [0.75, 0.68, 0.5], 4), k=0.15)


def _drips(f, rng):
    """Small stalactites under the drip ledges."""
    for _ in range(config.fdm_pick(80, 36)):
        z, a = rng.uniform(7.0, 32.0), rng.uniform(0, 2 * math.pi)
        d = A(math.cos(a), math.sin(a), 0)
        if d[1] < -0.55 and z < 29:                                   # keep the face clear
            continue
        o = _mid(z)
        p, q = f.surface_point(o, d, 14.0), f.surface_point(o - A(0, 0, 1.4), d, 14.0)
        if p is None or q is None or (p - q) @ d < 0.35:
            continue
        L = rng.uniform(1.4, 3.0)
        r = rng.uniform(0.5, 0.75)
        f.add(Cone(p - d * 0.45, p - d * 0.5 - A(0, 0, L), r, config.fdm_pick(0.32, 0.5)), k=0.3)


def _maw(f, rng):
    pick = config.fdm_pick
    c = _mid(MAW_Z)
    P = []
    for t in np.linspace(0, 2 * math.pi, 29)[:-1]:
        x, z = MAW_W * math.cos(t), MAW_H * math.sin(t)
        z = z + (0.09 * x * x * (0.35 if z > 0 else 0.0)) - 0.06 * x * x   # corners pulled down
        o = A(c[0] + x, 1.0, MAW_Z + z)
        p = f.surface_point(o, (0, -1, 0), 16.0)
        P.append(p if p is not None else o + A(0, -4, 0))
    P = np.array(P)
    for _ in range(3):
        P[:, 1] = 0.5 * P[:, 1] + 0.25 * (np.roll(P[:, 1], 1) + np.roll(P[:, 1], -1))
    n = len(P)
    f.add(_limb(list(P) + [P[0]], [1.55] * (n + 1), 2), k=0.7)               # lip
    for i in range(n):
        f.add(Sphere(P[i] + A(rng.uniform(-0.3, 0.3), -0.75, rng.uniform(-0.3, 0.3)), rng.uniform(0.85, 1.25)), k=0.35)
    mid = P.mean(0)
    f.sub(Ellipsoid(mid + A(0, -1.0, 0), (MAW_W - 1.0, 5.2, MAW_H - 0.9)), k=0.5)
    f.sub(_limb([mid, mid + A(0, 3.6, 0), mid + A(0, 6.4, -1.2)], [4.4, 3.6, 2.0], 5), k=0.5)
    for y, r in ((3.0, 4.2), (4.7, 3.6), (6.2, 2.8)):                          # rings of the gullet
        f.add(Torus(mid + A(0, y, -0.12 * y), (0, 1, 0), r, 0.55), k=0.3)
    # fangs: long ones on the lip, a second row behind
    for row, (m, back, s) in enumerate(((pick(18, 14), 0.15, 1.0), (pick(15, 10), 2.0, 0.72))):
        for i in range(m):
            t = 2 * math.pi * (i + 0.5 * row + rng.uniform(-0.15, 0.15)) / m
            j = t / (2 * math.pi) * n
            p = P[int(j) % n] * (1 - j % 1) + P[(int(j) + 1) % n] * (j % 1)
            inn = _n((mid - p) * A(0.5, 0, 1.0))
            L = s * (rng.uniform(3.4, 4.6) if abs(math.sin(t)) > 0.5 else rng.uniform(2.0, 2.6))
            b = p + inn * 0.5 + A(0, back - 0.4, 0)
            r = max(0.78 * s, pick(0.5, 0.72))
            f.add(_limb([b - inn * 0.7, b + inn * L * 0.5 + A(0, -0.45, 0), b + inn * L + A(0, 0.25, 0)], [r * 1.15, r * 0.8, pick(0.24, 0.42)], 5), k=0.12)
    for x in (-3.6, 3.9):                                                     # strings of slime at the corners
        a, b = mid + A(x, -0.4, 3.6), mid + A(x * 1.05, -0.4, -3.4)
        r = pick(0.32, 0.55)
        f.add(_limb([a, 0.5 * (a + b), b], [r * 2.2, r, r * 2.2], 4), k=0.25)


def _eye(f, seed):
    pick = config.fdm_pick
    z = 24.4
    n = _n(A(0.10, -1.0, -0.12))
    p = f.surface_point(_mid(z), n, 14.0)
    c = p - n * 0.5
    r = 3.35
    L = Local(c, np.stack([_n(np.cross(-n, (0, 0, 1.0))), -n, _n(np.cross(np.cross(-n, (0, 0, 1.0)), -n))], 1))
    f.add(L.ell((0, 1.2, 0.4), (4.9, 3.0, 4.6)), k=1.0)
    f.add(L.ell((0, 2.2, 4.6), (5.4, 3.7, 3.4)), k=1.4)                            # swollen socket
    f.sub(Sphere(c - A(0, 0.3, 0), r + 0.35), k=0.35)
    f.add(Sphere(c, r), k=0.0)
    look = _n(A(0.36, -1.0, -0.02))                                           # at its catch
    M = axes(look, (1.0, 0.0, 0.0))
    f.sub(Torus(c + look * r * 0.80, look, r * 0.60, 0.17), k=0.06)            # edge of the iris
    f.add(Ellipsoid(c + look * r * 0.86, (1.75, 1.75, 0.62), M), k=0.08)
    up = _n(A(0, 0, 1.0) - look * look[2])
    s = np.cross(up, look)
    f.sub(Ellipsoid(c + look * (r + 0.05), (0.48, 1.45, 0.75), np.stack([s, up, look], 1)), k=0.06)   # slit pupil
    if not config.FDM:                                                        # rays of the iris, veins of the white
        for i in range(16):
            w = 2 * math.pi * i / 16
            d = s * math.cos(w) + up * math.sin(w)
            f.sub(Cone(c + look * r * 1.005 + d * 0.85, c + look * r * 0.965 + d * 1.5, 0.1), k=0.03)
    lid = lambda q, z0, x: L.p((x, -math.sqrt(max((r + q) ** 2 - x * x - z0 * z0, 0.1)), z0))  # noqa: E731
    f.add(_limb([lid(0.1, -0.6, -3.2), lid(0.15, -1.9, -2.0), lid(0.2, -2.5, 0), lid(0.15, -1.9, 2.0), lid(0.1, -0.6, 3.2)], [0.8, 0.85, 0.95, 0.85, 0.8], 6), k=0.25)
    f.add(_limb([L.p(q) for q in ((-3.6, -1.3, -2.6), (-1.6, -2.6, -3.7), (1.6, -2.6, -3.7), (3.6, -1.3, -2.6))], [0.55, 0.75, 0.75, 0.55], 5), k=0.4)  # bag below it
    rng = np.random.default_rng(seed + 8)
    for q in (-1, 1):                                                         # scowling brow: a shelf of broken slabs
        for t, h in ((0.0, 3.6), (0.33, 4.6), (0.66, 5.2), (1.0, 4.2)):
            e = L.p((q * (1.0 + 4.0 * t), -2.5 + 3.0 * t * t, 3.5 + 1.7 * t))
            B = L.R @ rot_matrix(rng.uniform(-14, 2), -q * 22 + rng.uniform(-9, 9), q * (8 + 34 * t))
            f.add(Box(e, (1.15, 1.6, 0.95), 0.3, B), k=0.22)
            f.add(Cone(e + L.R @ A(0, 0.9, 0.2), e + L.R @ A(q * 0.35 * h, 0.12 * h, h), 1.25, pick(0.35, 0.55)), k=0.35)   # shard standing on it
    _weather(f, seed, c[2] + 3.9, 33.0, 0.2, 0.0)


def _weather(f, seed, z0, z1, a1, a2):
    """Roughens the front of the body between two heights like the rest of the stone."""
    i, j = (int(round((z - f.lo[2]) / f.h)) for z in (z0, z1))
    X, Y, Z = f.grid(np.array([0, 0, i]), np.array([f.n[0], f.n[1], j]))
    v = np.zeros((f.n[0], f.n[1], j - i), np.float32)
    near = np.abs(f.d[:, :, i:j]) < 1.0
    P = [np.broadcast_to(q, v.shape)[near] for q in (X, Y, Z)]
    w = np.clip((Z - z0) / 0.8, 0, 1) * np.clip((z1 - Z) / 0.8, 0, 1)
    v[near] = a1 * Noise3(1.7, seed + 1)(*P) + (a2 or a1 * 0.5) * Noise3(0.6, seed + 2)(*P)
    v *= np.broadcast_to(w * np.clip((2.0 - Y) / 2.0, 0, 1), v.shape)
    f.d[:, :, i:j] += v


# ------------------------------------------------------------------ tendrils
def _coil(c, d, r, turns, pitch, start, n=9):
    """Points of a helix round the axis d through c; start: direction from which it is entered."""
    d = _n(d)
    u = A(start)
    u = _n(u - d * (u @ d))
    v = np.cross(d, u)
    return [c + d * pitch * t / (2 * math.pi) + (u * math.cos(t) + v * math.sin(t)) * r for t in np.linspace(0, 2 * math.pi * turns, int(turns * n) + 1)]


def _tendril(f, pts, r0, r1, under, pad=True, bare=0.0):
    """Ringed tendril; under: side on which the suckers sit. The first point is the root. bare: length at the end without suckers."""
    pick = config.fdm_pick
    r1 = max(r1, pick(0.62, 0.75))
    Q = _curve(pts, 6)
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    T = L[-1]
    rad = lambda s: r1 + (r0 - r1) * (1 - s / T) ** 1.25  # noqa: E731
    at = lambda s: A(*[np.interp(s, L, Q[:, i]) for i in range(3)])  # noqa: E731
    f.add(Sphere(Q[0], r0 * 1.7), k=1.0)
    m = max(int(T / 1.0), 8)
    S = np.linspace(0, T, m)
    f.add(_limb([at(s) for s in S], [rad(s) for s in S], 2), k=0.2)
    s = 1.2
    while s < T - 1.0:                                                        # rings
        r = rad(s)
        t = _n(at(s + 0.2) - at(s - 0.2))
        f.add(Torus(at(s), t, r * 0.93, 0.13 * r + 0.13), k=0.1)
        s += 0.62 * r + 0.42
    if not config.FDM:
        s = 2.6
        while s < T - 0.8 - bare:                                               # suckers
            r = rad(s)
            t = _n(at(s + 0.2) - at(s - 0.2))
            u = A(under) if not callable(under) else under(at(s))
            u = u - t * (u @ t)
            if np.linalg.norm(u) > 0.2:
                u = _n(u)
                p = at(s) + u * r * 1.02
                q = max(0.46 * r, 0.36)
                f.add(Ellipsoid(p, (q * 1.25, q * 1.25, q * 0.8), axes(u)), k=0.1)
                f.sub(Sphere(p + u * q * 0.95, q * 0.62), k=0.05)
            s += 1.05 * r + 0.55
    if pad:                                                                   # leaf-shaped pad with barbs
        t = _n(Q[-1] - Q[-3])
        e = Q[-1]
        u = A(under) if not callable(under) else under(e)
        u = _n(u - t * (u @ t))
        w = np.cross(t, u)
        M = np.stack([w, u, t], 1)
        f.add(Ellipsoid(e + t * 1.5, (1.35, 0.72, 2.4), M), k=0.4)
        for i in range(3):
            for q in (-1, 1):
                b = e + t * (0.4 + 1.05 * i) + w * q * (1.0 - 0.12 * i)
                f.add(Cone(b, b + (w * q * 0.7 + t * 0.5 + u * 0.35) * 1.15, 0.45, pick(0.26, 0.55)), k=0.15)
        f.add(Cone(e + t * 3.4, e + t * 4.7 + u * 0.3, 0.5, pick(0.28, 0.45)), k=0.2)


def _root(f, z, deg):
    a = math.radians(deg)
    d = A(math.cos(a), math.sin(a), 0)
    p = f.surface_point(_mid(z), d, 14.0)
    return p - d * 0.6, d


def _tendrils(f):
    up = A(0, 0, 1.0)
    # 1 round the miner's ankles
    p, d = _root(f, 20.5, -32)
    w = _n(A(-0.62, 0.22, 0.75))
    _tendril(f, [p, p + d * 3.6 + up * 3.2, p + d * 4.5 + A(1.4, -4.0, 4.4)] + _coil(ANK - w * 0.4, -w, 1.75, 2.0, 1.75, (0.4, 0.3, 1), 8), 2.0, 0.75, lambda q: ANK - q, pad=False, bare=9)
    # 2 holds the pickaxe up
    p, d = _root(f, 20.0, -152)
    h = _n(A(-0.35, -0.25, 1.0))
    _tendril(f, [p, p + d * 4.0 + up * 0.5, A(-18.2, -4.2, 20.0), A(-18.6, -5.4, 24.0)] + _coil(PICK - h * 1.6, h, 1.25, 2.0, 1.6, (-0.3, 1, 0), 8), 2.0, 0.72, lambda q: PICK - q, pad=False, bare=8)
    # 3 drawn back to strike
    p, d = _root(f, 26.0, 20)
    _tendril(f, [p, p + d * 4.0 + up * 2.0, A(12.4, 6.5, 32.0), A(14.0, 6.0, 38.0), A(12.8, 1.8, 43.0), A(10.5, -3.0, 42.6), A(9.4, -5.2, 39.8)], 1.9, 0.72, lambda q: A(8, -3, 34) - q)
    # 4 wound round the stalagmite on its right
    p, d = _root(f, 14.5, 172)
    s = A(-19.2, 5.0, 0)
    _tendril(f, [p, p + d * 2.6 + up * 1.5, s + A(2.9, -0.6, 9.4)] + _coil(s + up * 7.4, -up, 2.35, 1.75, 2.2, (1, -0.5, 0), 9), 1.9, 0.72, lambda q: s * A(1, 1, 0) + A(0, 0, q[2]) - q, pad=False)
    # 5 arched over the back
    p, d = _root(f, 25.0, 118)
    _tendril(f, [p, p + d * 4.0 + up * 3.4, A(-8.6, 13.6, 33.0), A(-12.4, 13.4, 36.4), A(-15.6, 11.4, 36.8), A(-17.0, 8.8, 33.8), A(-16.4, 8.6, 31.0)], 1.9, 0.72, lambda q: A(-10, 9, 28) - q)
    # 6 along the floor, up over a rock
    p, d = _root(f, 9.5, 24)
    _tendril(f, [p, p + d * 3.6 + up * 0.6, A(14.2, 9.5, 4.6), A(17.8, 7.0, 1.1), A(20.0, 2.2, 0.9), A(18.6, -2.4, 0.9), A(15.0, -3.4, 1.1), A(13.4, -5.4, 1.4)], 1.9, 0.72, -up)


# ------------------------------------------------------------------ the miner
def _hand(f, c, d, palm):
    """Small gripping hand: d along the back of the hand, fingers curling toward palm."""
    s = np.cross(d, palm)
    f.add(Ellipsoid(c + d * 0.5, (0.85, 0.55, 0.95), np.stack([s, palm, d], 1)), k=0.15)
    r = config.fdm_pick(0.33, 0.5)
    for i in range(config.fdm_pick(4, 3)):
        q = c + d * 1.0 + s * (i - config.fdm_pick(1.5, 1.0)) * config.fdm_pick(0.5, 0.65)
        f.add(_limb([q, q + d * 0.8 + palm * 0.25, q + d * 1.1 + palm * 1.0], [r, r, r * 0.9], 3), k=0.05)
    f.add(_limb([c + d * 0.2, c + d * 0.7 + palm * 0.8 - s * 0.6], [r, r], 2), k=0.08)


def _foot(f, an, d, toe):
    """Big hairy halfling foot; d: down the shin, toe: where the toes point."""
    toe = _n(toe - d * (toe @ d))
    s = np.cross(toe, d)
    M = np.stack([s, toe, d], 1)
    pick = config.fdm_pick
    f.add(Ellipsoid(an + d * 0.7 + toe * 1.1, (0.95, 2.1, 0.62), M), k=0.4)
    f.add(Ellipsoid(an + d * 0.5 - toe * 0.4, (0.82, 0.9, 0.85), M), k=0.3)
    f.add(Ellipsoid(an + d * 0.8 + toe * 2.4, (1.15, 0.8, 0.52), M), k=0.3)
    for i, x in enumerate(pick((-0.85, -0.35, 0.1, 0.5, 0.88), (-0.75, 0.05, 0.75))):
        r = pick((0.46, 0.36, 0.34, 0.32, 0.3)[i], 0.5)
        f.add(Sphere(an + d * 0.75 + toe * (3.25 - 0.14 * i) + s * x, r), k=0.06)
    for x, y in ((-0.35, 0.7), (0.3, 1.0), (-0.1, 1.6)):                         # tuft on the instep
        b = an + s * x + toe * y + d * 0.2
        f.add(Cone(b, b - d * 0.35 + toe * 0.75, 0.36, 0.26), k=0.08)


def _miner(f, seed):
    pick = config.fdm_pick
    hip, sh = A(10.0, -12.6, 12.8), A(13.8, -13.6, 8.9)
    ax = _n(sh - hip)
    back = _n(A(0.35, -0.25, 1.0) - ax * (A(0.35, -0.25, 1.0) @ ax))              # belly down
    side = np.cross(ax, back)                                                  # toward -y or +y
    if side[1] > 0:
        side = -side                                                           # side: toward the viewer
    M = np.stack([side, back, ax], 1)
    # stalagmite he holds on to
    _stalagmite(f, GRIP[0], GRIP[1], 10.6, 2.3, 3, tilt=(-0.6, 0.2))
    # tunic and breeches
    f.add(_limb([hip - ax * 0.6, (hip + sh) / 2, sh - ax * 0.2], [2.15, 1.95, 2.05], 6), k=0.3)
    f.add(Ellipsoid(sh - ax * 0.5, (2.75, 1.5, 1.5), M), k=0.5)
    f.add(Ellipsoid(hip - ax * 0.4, (2.35, 1.9, 1.9), M), k=0.5)
    for i, t in enumerate((0.35, 0.52, 0.7, 0.86)):                               # folds of the stretched shirt
        c = hip + (sh - hip) * t
        f.add(Torus(c, _n(ax + side * (0.35 if i % 2 else -0.35)), 1.93, 0.27), k=0.22)
    f.add(Torus(hip + ax * 0.9, ax, 2.0, pick(0.42, 0.55)), k=0.08)                 # belt
    f.add(Box(hip + ax * 0.9 + _n(side - back * 0.5) * 2.1, (0.65, 0.35, 0.65), 0.12, M), k=0.05)
    f.add(Ellipsoid(hip + ax * 1.1 + _n(side + back * 0.7) * 2.6, (0.95, 0.9, 1.15), M), k=0.15)   # pouch
    # legs: the near one caught, the other kicking
    for q, kn, an, toe in ((-0.5, A(8.6, -11.2, 17.0), ANK, A(-0.3, -0.8, 0.8)), (1.0, A(7.4, -16.4, 13.6), A(4.0, -17.2, 10.2), A(-0.6, -0.5, 0.6))):
        h = hip - ax * 0.9 + side * q
        f.add(_limb([h, (h + kn) / 2, kn], [1.6, 1.4, 1.15], 5), k=0.35)
        d = _n(an - kn)
        f.add(_limb([kn, kn + d * 1.7], [1.2, 1.12], 3), k=0.15)
        f.add(Torus(kn + d * 1.8, d, 0.95, pick(0.38, 0.5)), k=0.1)                   # breeches cuff
        f.add(_limb([kn + d * 1.4, kn + d * 2.4, an], [0.95, 1.0, 0.72], 4), k=0.1)
        for e in (0.3, 0.75):                                                    # creases at the knee
            f.add(Torus(kn + d * e, _n(d + side * 0.3), 1.08, 0.24), k=0.15)
        if q < 0:
            f.add(_limb([an, an + d * 2.0], [0.75, 0.8], 2), k=0.1)
        _foot(f, an + d * (1.5 if q < 0 else 0.0), d, toe)
    # arms round the stalagmite
    for q, el, wr, pm in ((1.0, A(17.4, -14.6, 6.9), A(19.8, -11.9, 6.3), A(-0.7, 0.75, 0)), (-1.0, A(14.3, -9.8, 7.6), A(16.6, -7.5, 7.8), A(0.6, -0.9, 0))):
        s0 = sh + side * q * 1.9 - ax * 0.2
        f.add(_limb([s0, (s0 + el) / 2, el], [1.2, 1.1, 0.95], 5), k=0.35)
        f.add(_limb([el, el * 0.55 + wr * 0.45], [0.98, 1.0], 3), k=0.15)
        d = _n(wr - el)
        f.add(Torus(el * 0.5 + wr * 0.5, d, 0.85, pick(0.36, 0.5)), k=0.08)          # rolled sleeve
        f.add(_limb([el * 0.5 + wr * 0.5, wr], [0.8, 0.66], 3), k=0.08)
        pm = _n(pm)
        g = _n(A(pm[1], -pm[0], 0) * (1 if d @ A(pm[1], -pm[0], 0) > 0 else -1) + pm * 0.35)
        pm = _n(pm - g * (pm @ g))
        _hand(f, wr, g, pm)
    # head, thrown up and toward the viewer, yelling
    hc = sh + ax * 1.0 + back * 2.7 + side * 0.4
    f.add(_limb([sh, hc], [1.15, 1.0], 3), k=0.3)
    face = _n(A(0.12, -1.0, 0.12))
    H = _facing(hc, face, 1.0, up=(0.45, -0.1, 1.0))
    ops = [("add", H.ell((0, 0.15, 0.35), (1.72, 1.75, 1.75)), 0.2), ("add", H.ell((0, -0.4, -0.75), (1.35, 1.25, 1.35)), 0.4),
           ("add", H.ell((0, -0.75, -1.55), (0.85, 0.85, 0.6)), 0.3)]
    for q in (-1, 1):
        ops += [("add", H.ell((q * 0.88, -1.25, -0.45), (0.6, 0.5, 0.5)), 0.2),                                     # cheek
                ("sub", H.ell((q * 0.66, -1.72, 0.22), (0.44, 0.36, 0.34)), 0.12),
                ("add", H.sphere((q * 0.64, -1.38, 0.2), 0.36), 0.03),
                ("add", H.cone((q * 0.3, -1.68, 0.78), (q * 1.05, -1.3, 0.62), 0.28, 0.24), 0.1),                     # brows, raised in the middle
                ("add", H.ell((q * 1.75, 0.0, -0.05), (0.32, 0.62, 0.75), rot_matrix(0, 0, q * 20)), 0.12),
                ("add", H.cone((q * 1.8, 0.2, 0.3), (q * 2.15, 0.45, 1.15), 0.36, pick(0.26, 0.4)), 0.12)]            # pointed ear
    ops += [("add", H.cone((0, -1.6, 0.25), (0, -2.0, -0.28), 0.27, 0.4), 0.12),
            ("sub", H.ell((0, -1.75, -1.12), (0.62, 0.8, 0.62)), 0.12), ("add", H.ell((0, -1.05, -1.5), (0.4, 0.5, 0.25)), 0.08)]
    f.apply_ops(ops)
    rng = np.random.default_rng(seed + 3)
    for i in range(pick(46, 26)):                                                # curls
        w, v = rng.uniform(-0.25, math.pi + 0.25), rng.uniform(-0.3, 1.45)
        n = A(math.cos(w) * math.cos(v), math.sin(w) * math.cos(v), math.sin(v))
        if n[1] < 0.05 and n[2] < 0.6:
            continue
        f.add(H.sphere(n * A(1.7, 1.75, 1.75) + A(0, 0.15, 0.4), rng.uniform(0.42, 0.62)), k=0.06)
    # neckerchief and braces
    f.add(Torus(sh + ax * 0.75 + back * 0.6, _n(ax + back * 0.8), 1.15, pick(0.45, 0.55)), k=0.1)
    for q in (-1, 1):
        P = [f.surface_point(hip + (sh - hip) * t + side * q * 0.9, back, 5.0) for t in (0.15, 0.4, 0.65, 0.9)]
        P = [p for p in P if p is not None]
        if len(P) > 1:
            f.add(_limb(P, [pick(0.34, 0.5)] * len(P), 4), k=0.06)


def _pickaxe(f):
    pick = config.fdm_pick
    h = _n(A(-0.35, -0.25, 1.0))
    a, b = PICK - h * 6.4, PICK + h * 5.6
    f.add(_limb([a, PICK, b + h * 1.0], [pick(0.62, 0.7), pick(0.5, 0.62), pick(0.62, 0.7)], 4), k=0.05)
    s = _n(np.cross(h, A(0.25, 1.0, 0.2)))
    f.add(Box(b, (1.0, 0.85, 0.9), 0.2, np.stack([s, np.cross(h, s), h], 1)), k=0.08)
    f.add(_limb([b, b + s * 3.0 - h * 0.35, b + s * 5.6 - h * 1.7], [0.85, 0.7, pick(0.32, 0.5)], 6), k=0.1)
    f.add(_limb([b, b - s * 2.6 - h * 0.25], [0.85, 0.7], 5), k=0.1)
    f.add(FlatCone(b - s * 2.2 - h * 0.2, b - s * 4.6 - h * 1.1, 0.75, 1.15, pick(0.75, 1.15), side=np.cross(h, s), rr=0.2), k=0.15)


# ------------------------------------------------------------------ cave
def _stalagmite(f, x, y, h, r, seed, broken=False, tilt=(0, 0)):
    """Dripstone: stacked drip skirts with fluted sides and a worn dimple at the tip."""
    n1 = Noise3(1.6, seed + 900)

    def fn(X, Y, Z):
        t = np.clip(Z / h, 0, 1)
        q = np.sqrt((X - x - tilt[0] * t) ** 2 + (Y - y - tilt[1] * t) ** 2)
        a = np.arctan2(Y - y - tilt[1] * t, X - x - tilt[0] * t)
        k = Z / (0.42 * r + 1.1) + 0.12 * np.sin(2 * a + seed) + 0.15 * n1(X, Y, Z)
        s = k - np.floor(k)
        led = np.where(s > 0.25, (1 - s) / 0.75, s / 0.25) - 0.5
        R = r * (1.12 - (0.35 if broken else 0.68) * t ** 0.8) + 0.24 * r ** 0.7 * led + 0.09 * np.sin(7 * a + seed) + 0.1 * n1(X, Y, Z)
        d = (q - R) * 0.7
        top = Z - h + (0.35 * (X - x) + 0.2 * (Y - y) + 0.3 * n1(3 * X, 3 * Y, Z) if broken else 0.0)
        return smax(d, top, 0.1 if broken else 0.6)
    e = r * 1.6 + 1.0
    f.add(Func(fn, (x - e, y - e, -0.6), (x + e, y + e, h + (1.6 if broken else 0.4))), k=0.5)
    if not broken:
        f.sub(Sphere(A(x + tilt[0], y + tilt[1], h + 0.15), 0.42), k=0.15)
    f.add(Ellipsoid(A(x, y, 0.0), (r * 1.7, r * 1.7, 0.75)), k=0.6)                   # apron on the floor


def _cave(f):
    _stalagmite(f, -19.2, 5.0, 14.5, 2.4, 11)
    _stalagmite(f, -16.8, 11.8, 6.4, 1.7, 12)
    _stalagmite(f, 10.8, 17.6, 9.6, 2.2, 13, broken=True)
    _stalagmite(f, 14.6, 15.4, 4.6, 1.4, 14)
    _stalagmite(f, 5.0, 21.0, 5.4, 1.5, 15)
    _stalagmite(f, -20.6, -3.2, 4.4, 1.3, 16)
    _stalagmite(f, 21.4, -7.2, 3.8, 1.2, 17)
    f.add(_limb([A(15.6, 18.4, 0.9), A(14.3, 19.4, 0.8)], [1.0, 0.8], 3), k=0.1)   # the piece that broke off


def _pool(f):
    """Rimstone pool with the rings of a falling drop."""
    c = A(-14.2, -14.4, 0)
    pick = config.fdm_pick

    def fn(X, Y, Z):
        x, y = X - c[0], Y - c[1]
        a = np.arctan2(y, x)
        q = np.sqrt((x / 1.2) ** 2 + (y / 0.95) ** 2)
        r = 4.0 + 0.32 * np.abs(np.sin(4.5 * a)) + 0.2 * np.sin(2 * a + 1)
        rim = 1.0 * np.exp(-((q - r) / pick(0.45, 0.6)) ** 2) + 0.45 * np.exp(-((q - r - 1.0) / 0.5) ** 2)
        water = 0.28 + pick(0.10, 0.14) * np.cos(4.4 * np.sqrt((x + 0.6) ** 2 + (y - 0.3) ** 2)) * np.exp(-0.32 * np.sqrt((x + 0.6) ** 2 + (y - 0.3) ** 2))
        return (Z - np.where(q < r, np.maximum(water, rim), rim)) * 0.6
    f.sub(Ellipsoid(c + A(0, 0, 0.9), (4.6, 3.7, 0.85)), k=0.2)
    f.add(Func(fn, c - A(6.6, 5.4, 0.6), c + A(6.6, 5.4, 1.4)), k=0.12)


def _lantern(f):
    pick = config.fdm_pick
    R = rot_matrix(0, 78, 25)
    L = Local(A(7.6, -20.0, 1.55), R)
    f.add(L.ell((0, 0, 0), (1.15, 1.15, 1.35)), k=0.05)                              # glass
    for z in (-1.35, 1.35):
        f.add(L.cone((0, 0, z - 0.2), (0, 0, z + 0.2), 1.15), k=0.05)
    f.add(L.cone((0, 0, 1.7), (0, 0, 2.5), 0.9, 0.5), k=0.08)
    for i in range(4):
        w = math.pi * (i + 0.5) / 2
        f.add(L.cone((1.25 * math.cos(w), 1.25 * math.sin(w), -1.3), (1.25 * math.cos(w), 1.25 * math.sin(w), 1.3), pick(0.3, 0.45)), k=0.05)
    f.add(Torus(L.p((0, 0, 3.1)), R @ A(0.35, 1, 0), 0.95, pick(0.33, 0.5)), k=0.08)


def _meals(f):
    for x, y, a, s in ((-6.0, -13.5, 20, 2.3), (-1.6, -16.4, 120, 2.6), (2.4, -13.0, 160, 2.2), (-5.4, -18.6, 75, 2.0), (1.6, -20.2, 35, 2.2), (4.6, -16.6, 100, 1.9), (-9.0, -10.6, 130, 1.9)):
        d = A(math.cos(math.radians(a)), math.sin(math.radians(a)), 0) * s
        _long_bone(f, lay(f, x + d[0], y + d[1], 0.25, 4.0), lay(f, x - d[0], y - d[1], 0.25, 4.0), 0.55)
    _skull(f, _facing(A(-3.4, -14.6, 1.75), (-0.25, -1, 0.2), 1.0, roll=18))
    _skull(f, _facing(A(-7.6, -20.4, 1.6), (0.5, -1, 0.35), 0.95, roll=-28))
    for i in range(3):                                                        # ribs still standing
        x = 0.4 + 1.6 * i
        f.add(_limb([A(x, -18.6, 0.0), A(x + 0.2, -18.9, 2.2), A(x + 0.5, -17.7, 3.4 - 0.3 * i)], [0.55, 0.48, config.fdm_pick(0.34, 0.5)], 5), k=0.1)


def _piton(f):
    """A climber's piton in its back, the rope hanging from it."""
    pick = config.fdm_pick
    o = _mid(24.0)
    d = _n(A(0.35, 1.0, 0.12))
    p = f.surface_point(o, d, 14.0)
    f.add(Cone(p - d * 1.0, p + d * 1.3, 0.55), k=0.1)
    f.add(Torus(p + d * 1.8, _n(A(1, -0.3, 0.1)), 0.85, pick(0.4, 0.52)), k=0.06)
    r = pick(0.5, 0.6)
    P = [p + d * 1.8 + A(0, 0, -0.8)]
    for z in np.arange(21.0, 3.0, -1.5):                                           # rope lies on the stone
        o = _mid(z)
        q = f.surface_point(o, d, 14.0)
        P.append(q + d * r * 0.55 + A(0.35 * math.sin(z), 0, 0))
    P = np.array(P)
    for _ in range(2):
        P[1:-1, 1] = np.maximum(P[1:-1, 1], 0.5 * (P[:-2, 1] + P[2:, 1]))
    f.add(_limb(list(P), [r] * len(P), 4), k=0.05)
    Q = _curve(P, 8)
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    if not config.FDM:                                                        # strands
        for s in np.arange(0.5, L[-1], 0.62):
            c = A(*[np.interp(s, L, Q[:, i]) for i in range(3)])
            t = _n(A(*[np.interp(s + 0.2, L, Q[:, i]) - np.interp(s - 0.2, L, Q[:, i]) for i in range(3)]))
            f.add(Torus(c, _n(t + A(0.7, 0, 0)), r * 0.78, 0.24), k=0.04)
    for j in (4, 8):                                                          # climbing knots
        f.add(Ellipsoid(P[j], (0.95, 0.85, 0.8)), k=0.12)
    f.add(Sphere(P[-1], 0.85), k=0.1)
    f.add(Cone(P[-1], P[-1] + A(0.1, 0.3, -1.3), 0.5, 0.7), k=0.1)


def build(seed=9393):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    rng = np.random.default_rng(seed)
    f = new_field(D, 46.5, config.fdm_pick(0.105, 0.13))
    f.add(ground(R, "rocky", seed), k=0.0)
    _column(f, seed)
    _skirt(f, rng)
    _drips(f, rng)
    HEAD_TOP = float(f.surface_point(_mid(39.0), (0, 0, 1.0), 8.0)[2])
    _maw(f, rng)
    _weather(f, seed, 3.0, 31.0, 0.12, 0.1)
    _eye(f, seed)
    _cave(f)
    _pool(f)
    _piton(f)
    _meals(f)
    _lantern(f)
    _miner(f, seed)
    _pickaxe(f)
    _tendrils(f)
    f.d -= config.fdm_pick(0.0, 0.035)                                          # a little thicker all over in FDM
    return finish(f, D, config.vox(0.009))


def measure_height(m):
    """Top of the body above the base top (tendrils excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/roper.py",
#  "items": [
#   {"id": "detail:roper", "name": "Roper", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.5, "preview": "dnd-minis/previews/detail/roper.jpg", "hp": 93, "armor_class": 20, "challenge": 5.0, "stat_block": "Roper (SRD 5.1)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "fanged mouth", "single eye", "stalagmite body", "tendrils", "victim"],
#     "gear": ["lantern", "pickaxe", "rope"],
#     "pose": ["leaning forward, hauling a halfling miner into its maw"],
#     "race": ["roper"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "tendrils"]}}
#  ]}
# ///
