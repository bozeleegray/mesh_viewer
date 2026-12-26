"""Draugr, Medium, 25 mm base: the barrow-dead of the Norse sagas, a corpse that guards its hoard and breaks whoever
comes for it.

Second detail pass, sculpted from scratch:
- Pose: heaving itself out of its burial mound, one foot still in the grave and one on the toppled capstone, bearded axe
  cocked over the shoulder, hacked shield thrust forward.
- Head: a dried face, roaring, with bared teeth, hollow cheeks and empty sockets behind the rings of a spectacle helm;
  hair and beard in long matted locks.
- Dress: a mail shirt of separate rings, torn open over the ribs and ragged at the hem, a wolfskin collar with a ring
  brooch, a cloak in tatters, wrapped legs, an arm ring, and a belt with a seax.
- Base: a turfed mound broken open, its kerb stones round the pit, a runestone, grave goods, and the grave robber caught
  under the capstone with the spade just out of reach.
In FDM the mail is plain, the locks are fewer and thicker, and the runes, rivets and small wrinkles are left out.

Folklore undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import _fist, _folded

META = {"name": "Draugr", "diam": 25.0, "size": "M", "height": 26.5, "color": (120, 124, 120)}
TAGS = {"category": "monster", "race": "draugr", "creature_type": "undead", "role": "warrior",
        "weapons": ["bearded axe", "round shield", "seax"], "gear": ["spectacle helm", "mail shirt", "wolfskin cloak", "arm ring"], "armor": "mail",
        "features": ["beard", "withered", "exposed ribs", "burial mound", "runestone", "grave robber"],
        "pose": "climbing out of its barrow, foot on the capstone, axe raised, shield forward"}
HEAD_TOP = None
A = np.array
PELVIS = A([0.0, 0.9, 13.9])
CHEST = A([0.0, -0.9, 18.9])
TORSO = Local(CHEST, rot_matrix(20, 0, 8))
HEAD = Local((0.3, -4.0, 23.9), rot_matrix(4, -5, 12), 1.08)
HAND_R = A([-7.0, -1.3, 27.0])
AXE = _n(A([0.42, 0.42, 0.8]))
HAND_L = A([6.2, -4.7, 16.8])
SHIELD_N = _n(A([0.5, -0.86, 0.1]))
PIT = A([-3.0, 4.9, 0.0])
SLAB = Local((3.3, -4.7, 2.95), rot_matrix(3, 3, -14))


# ------------------------------------------------------------------ shapes
class Cloth(Prim):
    """Sheet fn(u, v) -> (x, y, z), u and v in 0..1, of half thickness `half`. bump(u, v) adds relief; points where
    keep(u, v) is false are left out, which gives holes and ragged edges."""

    def __init__(self, fn, half, su, sv, bump=None, keep=None):
        u, v = np.meshgrid(np.linspace(0, 1, int(su / 0.07)), np.linspace(0, 1, int(sv / 0.07)), indexing="ij")
        P = np.stack(np.broadcast_arrays(*fn(u, v)), -1).reshape(-1, 3)
        b = np.zeros(u.shape) if bump is None else np.broadcast_to(bump(u, v), u.shape)
        ok = np.ones(u.size, bool) if keep is None else np.broadcast_to(keep(u, v), u.shape).ravel()
        self.P, self.b, self.half = P[ok], b.ravel()[ok], half
        self.tree = cKDTree(self.P)

    def bbox(self):
        return self.P.min(0) - self.half - 0.1, self.P.max(0) + self.half + 0.1

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        far = self.half + 1.2
        d, i = self.tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=far, workers=-1)
        b = np.append(self.b, 0.0)[i]
        return (np.minimum(d, far) - b).reshape(X.shape) - self.half


def _rings(cu, cv):
    """Relief of mail: rows of rings, every other row shifted by half a ring; cu, cv are the lengths of the sheet (mm)."""
    p = 0.86
    nu, nv = round(cu / p), max(1, round(cv / (0.8 * p)))

    def bump(u, v):
        if config.FDM:
            return np.zeros(np.shape(u))
        row = np.floor(v * nv)
        a = (u * nu + 0.5 * (row % 2)) % 1 - 0.5
        b = (v * nv) % 1 - 0.5
        return 0.17 * np.exp(-((np.hypot(a, b) - 0.34) / 0.14) ** 2) - 0.05
    return bump


def _oriented(c, R, fn, r):
    """Func of the local coordinates (x, y, z) in the frame R at c, inside a ball of radius r."""
    c, R = A(c, float), A(R, float)

    def g(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        return fn(*(R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3)))
    return Func(g, c - r, c + r)


def _axes(n, up=(0, 0, 1.0)):
    """Rotation matrix with columns (across, up-ish, n)."""
    n = _n(n)
    x = _n(np.cross(up, n))
    return np.stack([x, np.cross(n, x), n], 1)


def _disc(c, n, r, h, e=0.08):
    return _oriented(c, _axes(n, (0.13, 1.0, 0.2)), lambda x, y, z: smax(np.sqrt(x * x + y * y) - r, np.abs(z) - h, e), r + h + 0.2)


def _poly(x, y, V):
    """Signed distance to the polygon V in the plane."""
    x, y = np.broadcast_arrays(x, y)
    d = np.full(x.shape, 1e9)
    s = np.ones(x.shape)
    for i in range(len(V)):
        a, b = V[i], V[i - 1]
        e = b - a
        wx, wy = x - a[0], y - a[1]
        t = np.clip((wx * e[0] + wy * e[1]) / (e @ e), 0, 1)
        d = np.minimum(d, (wx - e[0] * t) ** 2 + (wy - e[1] * t) ** 2)
        c1, c2, c3 = y >= a[1], y < b[1], e[0] * wy > e[1] * wx
        s = np.where((c1 & c2 & c3) | (~c1 & ~c2 & ~c3), -s, s)
    return s * np.sqrt(d)


def _stone(c, e, seed, R=None, n=9, rough=0.12):
    """Undressed slab: a box with half extents e, its corners knocked off by n random planes, and a rough skin."""
    rng = np.random.default_rng(seed)
    e = A(e, float)
    N = _n(rng.normal(size=3))[None] if n < 2 else rng.normal(size=(n, 3))
    N = N / np.linalg.norm(N, axis=1)[:, None]
    off = (np.abs(N) @ e) * rng.uniform(0.66, 0.85, len(N))
    noise, fine = Noise3(1.8, seed), Noise3(0.6, seed + 1)

    def fn(x, y, z):
        g = smax(smax(np.abs(x) - e[0], np.abs(y) - e[1], 0.25), np.abs(z) - e[2], 0.2)
        for v, o in zip(N, off):
            g = smax(g, v[0] * x + v[1] * y + v[2] * z - o, 0.12)
        return (g + rough * noise(x, y, z) + 0.05 * fine(x, y, z)) * 0.85
    return _oriented(c, np.eye(3) if R is None else R, fn, float(np.linalg.norm(e)) + 0.3)


# ------------------------------------------------------------------ body
def _torso(f):
    pick = config.fdm_pick
    T = TORSO
    f.add(Ellipsoid(PELVIS, (2.1, 1.65, 1.6)), k=0.0)
    f.add(_limb([PELVIS, PELVIS * 0.5 + CHEST * 0.5 + A([0, 0.5, 0]), CHEST], [1.75, 1.4, 1.8]), k=0.4)
    f.add(T.ell((0, 0.2, 0.4), (2.45, 1.7, 2.5)), k=0.5)
    f.add(T.ell((0, 0.5, 2.1), (2.8, 1.15, 0.95)), k=0.5)
    f.add(_limb([T.p((0, 0.3, 2.3)), T.p((0, -0.6, 3.6)), HEAD.p((0, 0.7, -0.9))], [1.25, 0.95, 1.05]), k=0.4)
    for s in (-1, 1):  # cords of the neck
        f.add(_limb([T.p((s * 0.9, -0.9, 2.7)), T.p((s * 0.85, -1.3, 3.6)), HEAD.p((s * 0.95, 0.0, -1.5))], [0.36, 0.3, 0.36], 4), k=0.1)
    # the wound: ribs over a dark hollow
    f.sub(T.ell((-1.25, -1.55, -0.55), (1.35, 1.0, 1.75)), k=0.1)
    for i in range(pick(4, 3)):
        z = 0.85 - i * pick(0.85, 1.1)
        P = [T.p((-2.75, -0.1, z + 0.25)), T.p((-2.2, -1.25, z)), T.p((-1.2, -1.85, z - 0.25)), T.p((0.1, -1.75, z - 0.1))]
        f.add(_limb(P, [pick(0.32, 0.52)] * 4), k=0.04)

    # mail shirt, from the neck to the thigh
    zz = A([3.25, 2.95, 2.2, 0.6, -1.4, -3.4, -4.9, -7.0, -9.2])
    vv = np.linspace(0, 1, len(zz))
    rx = A([1.3, 2.35, 3.05, 3.0, 2.65, 2.45, 2.65, 3.15, 3.6])
    ry = A([1.2, 1.5, 1.75, 2.2, 2.0, 1.9, 2.15, 2.6, 3.0])
    yy = A([0.1, 0.3, 0.35, 0.15, 0.25, 0.5, 0.8, 0.95, 1.0])

    def shirt(u, v):
        a = 2 * math.pi * u
        w = np.clip((v - 0.66) / 0.34, 0, 1)
        fold = 1 + w * 0.12 * np.sin(7 * a + 0.6) + 0.02 * np.sin(5 * a + 9 * v)
        q = (np.interp(v, vv, rx) * fold * np.sin(a), np.interp(v, vv, yy) - np.interp(v, vv, ry) * fold * np.cos(a), np.interp(v, vv, zz))
        lean = np.clip(-q[2] - 3.0, 0, None)  # below the belt it hangs plumb instead of along the leaning trunk
        p = [T.c[k] + T.R[k, 0] * q[0] + T.R[k, 1] * q[1] + T.R[k, 2] * q[2] for k in range(3)]
        return p[0], p[1] - 0.30 * lean + 0.12 * w, p[2]

    def keep(u, v):
        a = 2 * math.pi * u
        hem = 0.92 + 0.045 * np.sin(5 * a + 1.0) + 0.05 * np.sin(11 * a + 2.0) - 0.16 * np.exp(-((u - 0.12) / 0.045) ** 2) - 0.13 * np.exp(-((u - 0.66) / 0.03) ** 2)
        d = np.minimum(np.abs(u - 0.93), 1 - np.abs(u - 0.93))
        r = np.hypot(d / 0.082, (v - 0.47) / 0.135)
        return (v < hem) & (r > 1 + 0.16 * np.sin(7 * np.arctan2(v - 0.47, (u - 0.93) * 2)))
    f.add(Cloth(shirt, pick(0.38, 0.58), 19, 14, _rings(17.5, 13.5), keep), k=0.05)
    # belt with a buckle, and the seax in its sheath across the front
    B = Local(T.p((0, 0.45, -3.55)), rot_matrix(12, 0, 4))
    ring = [B.p((2.72 * math.sin(a), -2.2 * math.cos(a), 0.06 * math.sin(3 * a))) for a in np.linspace(0, 2 * math.pi, 37)]
    f.add(_limb(ring, [pick(0.42, 0.5)] * 37, 2), k=0.05)
    f.add(Torus(B.p((0.2, -2.45, 0)), (0.05, -1, 0.2), 0.52, pick(0.27, 0.42)), k=0.03)
    f.add(_limb([B.p((0.6, -2.6, -0.1)), B.p((1.0, -2.85, -1.2)), B.p((0.9, -3.0, -2.5))], [0.36, 0.38, pick(0.34, 0.5)], 4), k=0.05)
    a, b = B.p((-3.1, -1.2, -0.75)), B.p((-3.0, 2.6, -1.7))
    f.add(_limb([a, a * 0.5 + b * 0.5 + A([-0.1, 0, -0.1]), b], [0.6, 0.56, 0.42]), k=0.06)
    d = _n(a - b)
    f.add(Cone(a, a + d * 0.4, 0.68), k=0.03)
    f.add(_limb([a + d * 0.4, a + d * 2.0, a + d * 2.6], [0.42, 0.45, 0.6], 4), k=0.04)
    for t in (0.25, 0.7):
        f.add(Torus(a + (b - a) * t, d, 0.55, pick(0.24, 0.32)), k=0.04)


def _leg(f, s, hip, kn, an, yaw, top):
    """Shrunken leg in torn breeches, bound from the knee down, in a rotted shoe with the toes through it."""
    pick = config.fdm_pick
    f.add(_folded([hip, hip * 0.5 + kn * 0.5, kn, kn + (an - kn) * 0.2], [1.5, 1.45, 1.3, 1.0], [0.05, 0.2, 0.22, 0.1], 8, 0.9, s + 3), k=0.35)
    f.add(Ellipsoid(kn + A([0, -0.35, 0.05]), (0.95, 0.9, 1.0)), k=0.2)
    d = _n(an - kn)
    f.add(_limb([kn, kn * 0.6 + an * 0.4 + A([0, 0.3, 0]), an], [1.0, 1.02, 0.7]), k=0.15)
    L = float(np.linalg.norm(an - kn))
    for i, q in enumerate(np.arange(1.0, L - 0.2, pick(0.66, 0.9))):  # leg bindings, each turn lapping the next
        n = _n(d + A([0.16 * s * (-1) ** i, 0.12, 0]))
        c = kn + d * q + A([0, 0.3 * math.sin(math.pi * q / L), 0])
        f.add(Torus(c, n, 0.92 - 0.24 * (q / L) ** 2, pick(0.3, 0.4)), k=0.04)
    F = Local((an[0], an[1], top), rot_matrix(0, 0, yaw))
    h = float(an[2] - top)
    f.add(_limb([an, F.p((0, 0.25, h * 0.55)), F.p((0, 0.45, 0.6))], [0.75, 0.8, 0.72], 4), k=0.15)
    f.add(_limb([F.p((0, 0.4, 0.55)), F.p((0, -0.8, 0.75)), F.p((0, -1.8, 0.55))], [0.72, 0.82, 0.72], 4), k=0.2)
    f.add(F.box((0, -0.75, 0.2), (0.95, 1.85, 0.32), 0.22), k=0.15)  # sole
    f.add(Torus(F.p((0, 0.05, h * 0.72)), F.R @ A([0, -0.35, 1.0]), 0.82, pick(0.3, 0.4)), k=0.06)
    for i in range(pick(4, 3)):
        x = (i - pick(1.5, 1.0)) * pick(0.46, 0.62)
        P = [F.p((x * 0.9, -1.7, 0.68)), F.p((x * 1.05, -2.5, 0.78)), F.p((x * 1.1, -3.05 + 0.15 * abs(x), 0.35))]
        f.add(_limb(P, [pick(0.33, 0.48), pick(0.33, 0.52), pick(0.31, 0.52)], 4), k=0.04)


def _arm(f, s, sh, el, hd):
    """Withered arm: a torn mail sleeve, then skin dried onto the two bones of the forearm."""
    pick = config.fdm_pick
    d1, d2 = _n(el - sh), _n(hd - el)
    f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.2, 0.95, 0.72]), k=0.4)
    f.add(Sphere(el, 0.78), k=0.15)
    n = _n(np.cross(d2, d1))
    wr = hd - d2 * 1.1
    for q in (-1, 1):
        f.add(_limb([el + n * 0.3 * q, el * 0.55 + wr * 0.45 + n * 0.42 * q, wr + n * 0.26 * q], [0.55, 0.47, 0.42], 5), k=0.06)
    f.add(_limb([el - d1 * 0.1, el * 0.7 + wr * 0.3 + np.cross(n, d2) * 0.35, wr], [0.6, 0.55, 0.4]), k=0.12)
    f.add(_limb([wr, hd], [0.55, 0.6], 3), k=0.1)
    u1 = _n(np.cross(d1, (0.1, 0.2, 1.0)))
    u2 = np.cross(d1, u1)
    L = float(np.linalg.norm(el - sh))

    def sleeve(u, v):
        a = 2 * math.pi * u
        r = 1.5 - 0.05 * v + 0.1 * np.sin(4 * a) * v
        return tuple(sh[k] + d1[k] * (v * 0.8 * L - 0.3) + r * (u1[k] * np.cos(a) + u2[k] * np.sin(a)) for k in range(3))
    f.add(Cloth(sleeve, pick(0.38, 0.58), 9.5, 0.8 * L, _rings(9.4, 0.8 * L), lambda u, v: v < 0.86 + 0.13 * np.sin(6 * math.pi * u + s)), k=0.12)
    f.add(_limb([sh, sh + d1 * 0.62 * L], [1.42, 1.3], 3), k=0.05)


def _spiral_ring(f, el, hd):
    """Twisted arm ring on the raised forearm."""
    d = _n(hd - el)
    c = el + (hd - el) * 0.36
    for q in (-0.28, 0.28):
        f.add(Torus(c + d * q, d + A([0.12, 0, 0]), 0.86, config.fdm_pick(0.32, 0.46)), k=0.04)


# ------------------------------------------------------------------ head
def _head(f, rng):
    L, pick = HEAD, config.fdm_pick
    ops = [("add", L.ell((0, 0.15, 0.45), (1.7, 1.95, 1.7)), 0.3), ("add", L.ell((0, -1.05, -0.45), (1.12, 0.95, 0.95)), 0.2)]
    for s in (-1, 1):
        ops.append(("add", _limb([L.p(q) for q in ((s * 1.5, 0.1, -0.35), (s * 1.28, -1.0, -0.42), (s * 0.85, -1.75, -0.62))], [0.34, 0.36, 0.3]), 0.12))  # cheekbone
        ops.append(("add", _limb([L.p(q) for q in ((s * 1.4, 0.3, -0.7), (s * 1.35, -0.1, -2.1), (s * 1.0, -1.3, -3.35), (0, -1.9, -3.65))], [0.45, 0.48, 0.45, 0.46]), 0.1))  # jaw
        ops.append(("add", _limb([L.p(q) for q in ((s * 1.3, -0.65, -0.6), (s * 1.18, -0.75, -1.7), (s * 1.05, -1.1, -3.05))], [pick(0.32, 0.5)] * 3, 4), 0.06))  # dried cheek
    ops.append(("add", L.ell((0, -1.2, -1.15), (1.0, 0.78, 0.45)), 0.1))  # upper jaw
    ops.append(("sub", L.ell((0, -1.7, -2.25), (0.98, 1.3, pick(0.92, 0.8))), 0.08))  # the roar
    ops.append(("add", _limb([L.p(q) for q in ((0, -0.4, -2.7), (0, -1.1, -2.75), (0, -1.65, -2.6))], [0.4, 0.42, pick(0.32, 0.5)], 4), 0.05))  # tongue
    n = pick(7, 4)
    for i in range(n):
        a = -0.95 + 1.9 * i / (n - 1)
        x, y = 0.88 * math.sin(a), -1.05 - 0.85 * math.cos(a)
        w = pick(0.21, 0.32)
        ops.append(("add", L.ell((x, y, -1.42), (w, w, pick(0.38, 0.42) + 0.12 * (i in (1, n - 2)))), 0.02))
        ops.append(("add", L.ell((x * 0.95, y - 0.08, -3.12), (w, w, 0.36)), 0.02))
    for s in (-1, 1):
        ops += [("sub", L.ell((s * 0.76, -1.8, 0.02), (0.52, 1.05, 0.48)), 0.06)]
    f.apply_ops(ops)

    # spectacle helm: riveted bowl, brow band, eye rings and nasal
    H = L

    def bowl(x, y, z):
        s = H.s
        x, y, z = x / s, y / s, z / s
        k0 = np.sqrt((x / 2.08) ** 2 + ((y - 0.12) / 2.3) ** 2 + ((z - 0.5) / 2.1) ** 2)
        return smax((k0 - 1) * 2.05, 0.55 - z, 0.1) * s
    f.add(_oriented(H.c, H.R, bowl, 3.2), k=0.02)
    f.add(_limb([H.p((2.1 * math.sin(a), 0.12 - 2.3 * math.cos(a), 0.78)) for a in np.linspace(0, 2 * math.pi, 33)], [pick(0.33, 0.44)] * 33, 2), k=0.04)
    arc = np.linspace(-1.45, 1.45, 11)
    f.add(_limb([H.p((0, 0.12 - 2.3 * math.sin(a), 0.5 + 2.12 * math.cos(a))) for a in arc], [pick(0.3, 0.4)] * 11, 2), k=0.05)
    f.add(_limb([H.p((2.08 * math.sin(a), 0.12, 0.5 + 2.1 * math.cos(a))) for a in arc], [pick(0.3, 0.4)] * 11, 2), k=0.05)
    f.add(_limb([H.p((0, 0.12, 2.5)), H.p((0, 0.18, 3.0)), H.p((0, 0.25, 3.45))], [0.55, 0.42, pick(0.3, 0.46)], 3), k=0.08)
    if not config.FDM:
        for i in range(16):  # rivets
            a = 2 * math.pi * (i + 0.5) / 16
            f.add(Sphere(H.p((2.36 * math.sin(a), 0.12 - 2.58 * math.cos(a), 0.8)), 0.2), k=0.03)
    for s in (-1, 1):
        ring = [H.p((s * 0.8 + 0.74 * math.cos(a), -2.02 + 0.42 * max(0.0, s * (s * 0.8 + 0.74 * math.cos(a)) - 0.6), 0.03 + 0.62 * math.sin(a) + 0.2 * math.cos(a) * s)) for a in np.linspace(0, 2 * math.pi, 21)]
        f.add(_limb(ring, [pick(0.3, 0.46)] * 21, 2), k=0.04)
        f.add(_limb([H.p((s * 0.12, -2.5, 0.35)), H.p((s * 0.85, -2.4, 0.72)), H.p((s * 1.7, -1.6, 1.05))], [pick(0.36, 0.46)] * 3, 4), k=0.05)
    f.add(_limb([H.p((0, -2.35, 0.8)), H.p((0, -2.4, 0.1)), H.p((0, -2.4, -0.75))], [0.36, pick(0.32, 0.44), pick(0.36, 0.46)], 4), k=0.05)

    # hair: matted locks from under the bowl, thrown back and to its left
    for row, m in enumerate((pick(13, 8), pick(11, 7))):
        for i in range(m):
            a = 0.95 + (2 * math.pi - 1.9) * i / (m - 1)  # 0 = the face
            o = A([math.sin(a), -math.cos(a), 0])
            p0 = A([1.75 * o[0], 0.15 + 1.95 * o[1], 0.55 - 0.75 * row])
            l1 = rng.uniform(3.0, 4.6) * (0.75 if abs(o[1]) < 0.5 and o[1] < 0.3 else 1.0)
            w = rng.uniform(-0.35, 0.35)
            P = [p0, p0 + o * 0.6 + A([w, 0.25, -l1 * 0.35]), p0 + o * 0.7 + A([0.3 - w, 0.9, -l1 * 0.7]), p0 + o * 0.9 + A([0.8 + w, 1.7, -l1])]
            f.add(_limb([L.p(q) for q in P], [0.42, pick(0.47, 0.58), pick(0.42, 0.55), pick(0.32, 0.55)], 5), k=0.05)
    # moustache and beard
    for s in (-1, 1):
        for i in range(pick(2, 1)):
            P = [(s * 0.3, -1.95, -1.0), (s * (1.1 + 0.1 * i), -1.8, -1.15 - 0.1 * i), (s * (1.5 + 0.12 * i), -1.45, -2.3), (s * (1.6 + 0.2 * i), -1.6, -3.9 + 0.7 * i)]
            f.add(_limb([L.p(q) for q in P], [pick(0.33, 0.5), pick(0.36, 0.55), pick(0.37, 0.58), pick(0.34, 0.56)], 5), k=0.05)
    m = pick(9, 5)
    for i in range(m):  # locks, alternately in front and behind
        a = -1.45 + 2.9 * i / (m - 1)
        o, fr = A([math.sin(a), -math.cos(a), 0]), (i % 2) * 0.5
        p0 = A([1.2 * o[0], -0.8 + 1.1 * o[1], -3.55])
        l1 = 2.9 + 1.7 * math.cos(a) - 0.9 * fr + rng.uniform(-0.3, 0.3)
        w = rng.uniform(-0.25, 0.25)
        P = [p0, p0 + o * (0.45 + fr * 0.6) + A([w, 0, -l1 * 0.35]), p0 + o * (0.55 + fr * 0.5) + A([-w, 0, -l1 * 0.7]), p0 + o * (0.35 + fr) + A([w, 0, -l1])]
        f.add(_limb([L.p(q) for q in P], [0.44, pick(0.43, 0.58), pick(0.4, 0.58), pick(0.34, 0.56)], 5), k=0.02)
    for s in (-1, 1):  # braids, each tied off with a bead
        P0, P1 = L.p((s * 0.6, -2.0, -3.8)), L.p((s * 0.95, -2.3, -7.4))
        d = _n(P1 - P0)
        x = _n(np.cross(d, (0, 1.0, 0)))
        k = pick(8, 5)
        for i in range(k):
            t = i / (k - 1)
            c = P0 + (P1 - P0) * t + x * 0.2 * (-1) ** i
            r = pick(0.42, 0.52) * (1 - 0.2 * t)
            f.add(Ellipsoid(c, (r, r, r * 1.35), rot_matrix(0, 28 * (-1) ** i, 0)), k=0.03)
        f.add(Cone(P1 + d * 0.3, P1 + d * 0.75, pick(0.5, 0.6)), k=0.03)
        f.add(_limb([P1 + d * 0.7, P1 + d * 1.7], [0.42, pick(0.3, 0.5)], 3), k=0.04)


# ------------------------------------------------------------------ cloak
def _cloak(f, rng):
    """Rotten cloak streaming off the back under a wolfskin collar, pinned at the right shoulder."""
    pick = config.fdm_pick
    T = TORSO

    def fn(u, v):
        a = (u - 0.5) * 2  # -1 at its right edge
        x = a * (2.6 + 2.6 * v) + 2.2 * v * v + 0.35 * np.sin(6 * v + 2 * a) * v
        y = 2.35 - 0.9 * a * a * (1 - v) + 4.2 * v ** 1.2 + (0.15 + 0.75 * v) * np.sin(6.3 * a + 1.9 * np.sin(2.1 * a + 0.8) + 1.8 * v + 0.5) + 0.3 * v * np.sin(13 * a - 4 * v)
        z = 21.6 - 0.7 * a * a - 14.6 * v + 0.5 * np.sin(4 * a + 1.0) * v
        return x, y, z

    def keep(u, v):
        hem = 0.86 + 0.07 * np.sin(23 * u + 1) + 0.07 * np.sin(41 * u) - 0.25 * np.exp(-((u - 0.3) / 0.03) ** 2) - 0.2 * np.exp(-((u - 0.74) / 0.025) ** 2)
        ok = v < hem
        for a, b, r in ((0.56, 0.6, 0.1), (0.2, 0.5, 0.085), (0.85, 0.42, 0.085)):  # moth holes
            ok = ok & (np.hypot(u - a, (v - b) * 1.7) > r * (1 + 0.25 * np.sin(5 * np.arctan2(v - b, u - a))))
        return ok
    f.add(Cloth(fn, pick(0.4, 0.58), 14, 16, None, keep), k=0.1)
    # collar: rows of pointed tufts over the shoulders
    for row in range(pick(3, 2)):
        m = pick(19, 11) - row
        for i in range(m):
            a = math.radians(-128 + 256 * (i + 0.5 * (row % 2)) / (m - 0.5))
            o = A([math.sin(a), math.cos(a), 0])
            r = 1.35 + 0.62 * row
            p0 = T.p((o[0] * r * 1.35, 0.35 + o[1] * r * 0.95, 3.6 - 0.42 * row - 0.1 * abs(o[0])))
            u = T.R @ _n(A([o[0], o[1] * 0.9, -0.6 - 0.25 * row]))
            u = _n(u + rng.normal(0, 0.12, 3))
            ln = rng.uniform(1.6, 2.2)
            f.add(_limb([p0 - u * 0.2, p0 + u * ln * 0.55 + A([0, 0, 0.12]), p0 + u * ln + A([0, 0, -0.35])], [0.5, pick(0.5, 0.6), pick(0.32, 0.55)], 4), k=0.06)
    c = T.p((-1.95, -1.75, 2.1))  # ring brooch
    n = _n(T.R @ A([-0.25, -1.0, 0.35]))
    f.add(Sphere(c - n * 0.35, 0.7), k=0.1)
    f.add(Torus(c, n, 0.68, pick(0.27, 0.42)), k=0.02)
    x = _axes(n)
    f.add(_limb([c + x @ A([-0.9, -1.0, 0.2]), c + x @ A([0.8, 0.95, 0.2])], [pick(0.27, 0.42)] * 2, 2), k=0.02)


# ------------------------------------------------------------------ arms
def _axe(f):
    """Bearded axe: ash haft with a knob, and a broad blade drawn down into the beard, nicked along the edge."""
    pick = config.fdm_pick
    r = config.r_haft(0.46)
    a, b = HAND_R - AXE * 3.6, HAND_R + AXE * 8.35
    f.add(_limb([a, HAND_R, b], [r, r, r], 4), k=0.03)
    f.add(Sphere(a, r + 0.18), k=0.08)
    e = _n(A([-0.45, -0.9, 0.0]) - AXE * float(np.dot(A([-0.45, -0.9, 0.0]), AXE)))  # toward the edge
    R = np.stack([e, AXE, np.cross(e, AXE)], 1)
    c = HAND_R + AXE * 7.2
    V = [(-0.6, 0.85), (0.9, 0.7), (2.6, 1.1), (4.3, 2.3)]
    V += [(4.3 + 0.75 * math.sin(math.pi * t), 2.3 - 6.9 * t) for t in np.linspace(0.12, 0.88, 7)] + [(4.1, -4.6), (3.0, -3.9), (2.3, -2.2), (1.7, -1.2), (0.9, -0.8), (-0.6, -0.9)]
    V = A(V)
    nick = ((5.2, 0.7), (5.15, -1.7))

    def blade(x, y, z):
        g = _poly(x, y, V)
        for p in nick:
            g = smax(g, 0.42 - np.sqrt((x - p[0]) ** 2 + (y - p[1]) ** 2), 0.05)
        half = np.interp(np.clip(x, 0, 5), [0, 1.2, 3.4, 5.0], [0.85, 0.55, pick(0.48, 0.58), pick(0.3, 0.46)])
        return smax(g, (np.abs(z) - half) * 0.95, 0.08)
    f.add(_oriented(c, R, blade, 6.8), k=0.05)
    f.add(Cone(c - AXE * 0.95, c + AXE * 0.8, 0.74), k=0.08)
    f.add(Box(c - e * 0.85, (0.4, 0.75, 0.6), 0.1, R), k=0.08)  # poll
    if not config.FDM:  # knotwork: one interlaced line on either face
        for s in (-1, 1):
            P = [c + R @ A([1.5 + 2.1 * t, 0.15 + (0.45 + 0.3 * t) * math.sin(3 * math.pi * t) - 0.5 * t, s * (0.62 - 0.12 * t)]) for t in np.linspace(0, 1, 13)]
            f.sub(_limb(P, [0.16] * 13, 2), k=0.03)
    for q in (-2.9, -2.4, -1.9):  # leather grip
        f.add(Torus(HAND_R + AXE * q, AXE, r - 0.03, pick(0.22, 0.24)), k=0.04)


def _shield(f):
    """Round shield: seven planks, one split away at the rim, iron boss and rim, two arrows still in it."""
    pick = config.fdm_pick
    R = _axes(SHIELD_N) @ rot_matrix(0, 0, 14)
    c = HAND_L + SHIELD_N * 1.15
    r = 4.6
    t = pick(0.43, 0.6)

    def planks(x, y, z):
        q = np.sqrt(x * x + y * y)
        w = 1.42
        i = np.round(x / w)
        seam = np.abs(x - (i - 0.5) * w)
        seam = np.minimum(seam, np.abs(x - (i + 0.5) * w))
        step = 0.06 * np.sin(12.9 * i)
        grain = pick(0.045, 0.0) * np.sin(9 * x + 0.9 * np.sin(1.4 * y + 3 * i))
        half = t + step + grain - pick(0.15, 0.12) * np.exp(-(seam / 0.13) ** 2)
        g = smax(q - r, np.abs(z + 0.02 * q * q) - half, 0.06)
        # the broken plank, with a splintered end
        gap = np.maximum(np.abs(x - 2 * w) - 0.5 * w, 2.0 + 0.55 * np.abs((x * 1.9) % 1 - 0.5) * 2 - y)
        return smax(g, -gap, 0.05)
    f.add(_oriented(c, R, planks, r + 0.6), k=0.02)
    L = Local(c, R)
    a0, a1 = math.radians(82), math.radians(400)  # the rim is gone where the plank is
    P = [L.p((r * math.cos(a), r * math.sin(a), -0.02 * r * r)) for a in np.linspace(a0, a1, 49)]
    f.add(_limb(P, [pick(0.42, 0.56)] * 49, 2), k=0.03)
    f.add(_disc(L.p((0, 0, 0.35)), R[:, 2], 1.75, 0.3), k=0.03)
    f.add(L.ell((0, 0, 0.5), (1.25, 1.25, 1.15)), k=0.08)
    f.add(L.cone((0, 0, 1.4), (0, 0, 2.0), 0.45, pick(0.32, 0.48)), k=0.12)
    for i in range(6):
        a = 2 * math.pi * (i + 0.5) / 6
        f.add(L.sphere((1.5 * math.cos(a), 1.5 * math.sin(a), 0.66), pick(0.23, 0.32)), k=0.03)
    for i in range(10):  # clamps of the rim
        a = a0 + (a1 - a0) * (i + 0.5) / 10
        f.add(L.box((4.25 * math.cos(a), 4.25 * math.sin(a), -0.36), (0.62, 0.36, pick(0.52, 0.66)), 0.1, rot_matrix(0, 0, math.degrees(a))), k=0.03)
    f.sub(L.cone((-3.6, 1.6, 0.62), (-1.6, 2.9, 0.62), 0.2, 0.26), k=0.03)  # axe cuts
    f.sub(L.cone((1.2, -3.2, 0.5), (3.1, -2.2, 0.5), 0.2, 0.24), k=0.03)
    # arrows
    for (x, y), v, ln in (((-2.0, -2.2), (-0.3, -0.12, 1.0), 4.2), ((-0.6, 3.0), (0.3, 0.2, 1.0), 2.2)):
        v = _n(v)
        a, b = L.p((x, y, 0)), L.p(A([x, y, 0]) + v * ln)
        f.add(Cone(a, b, config.r_haft(0.45)), k=0.08)
        if ln > 3:  # fletching
            d = R @ v
            Q = _axes(d)
            for i in range(3):
                g = math.radians(120 * i + 20)
                o = Q @ A([math.cos(g), math.sin(g), 0])
                M = np.stack([o, np.cross(d, o), d], 1)
                f.add(Box(b - d * 0.95 + o * 0.5, (0.65, pick(0.34, 0.6), 0.95), 0.12, M), k=0.03)


# ------------------------------------------------------------------ barrow
def _mound_z(X, Y):
    q = np.clip((11.2 - np.sqrt((X * 1.0) ** 2 + (Y - 0.6) ** 2)) / 6.0, 0, 1)
    return 3.9 * q * q * (3 - 2 * q) * (1 - 0.85 * np.exp(-((X - 0.6) / 5.6) ** 4 - ((Y + 8.6) / 3.9) ** 4))  # dug away in front


def _mound(R, seed):
    def fn(X, Y, Z):
        h = heightfield("earth", X, Y, seed) + _mound_z(X, Y)
        return (Z - h * np.clip((R - np.sqrt(X * X + Y * Y)) / 0.9, 0, 1) ** 0.7) * 0.72
    return Func(fn, (-R, -R, -0.7), (R, R, 5.2))


RUNES = {"f": ((0, 0, 0, 1), (0, .55, .5, .85), (0, .25, .5, .55)), "u": ((0, 0, 0, 1), (0, 1, .5, .6), (.5, .6, .5, 0)),
         "th": ((0, 0, 0, 1), (0, .75, .45, .5), (.45, .5, 0, .25)), "r": ((0, 0, 0, 1), (0, 1, .45, .75), (.45, .75, 0, .5), (0, .5, .5, 0)),
         "k": ((0, 0, 0, 1), (0, .45, .5, .95)), "n": ((.25, 0, .25, 1), (0, .65, .5, .35)), "t": ((.25, 0, .25, 1), (.25, 1, 0, .7), (.25, 1, .5, .7)),
         "l": ((0, 0, 0, 1), (0, 1, .45, .65))}


def _runes(f, L, text, x0, y0, z, sz, step):
    """Runes cut into the face z of the frame L, along x."""
    if config.FDM:
        return
    for i, ch in enumerate(text):
        ox, oy = x0 + i * step, y0
        for a, b, c, d in RUNES[ch]:
            f.sub(L.cone((ox + a * sz, oy + b * sz, z), (ox + c * sz, oy + d * sz, z), 0.21), k=0.03)


def _runestone(f):
    pick = config.fdm_pick
    L = Local((-8.0, -3.0, 4.2), rot_matrix(-7, 5, -24) @ rot_matrix(90, 0, 0))  # local z faces the front, local y is up

    def fn(x, y, z):
        w = np.interp(np.clip(y, -4, 4.8), [-4, 0, 2.5, 4.0, 4.8], [2.1, 2.15, 1.9, 1.2, 0.35])
        n = 0.1 * noise(x, y, z) + 0.04 * fine(x, y, z)
        return (smax(smax(np.abs(x + 0.08 * y) - w, np.abs(y - 0.3) - 4.5, 0.4), np.abs(z) - 0.85, 0.2) + n) * 0.85
    noise, fine = Noise3(1.6, 5), Noise3(0.6, 6)
    f.add(_oriented(L.c, L.R, fn, 5.6), k=0.08)
    # a serpent along the edge, its head coming down in the middle
    P = [(1.25, -2.9), (1.45, -0.6), (1.2, 1.7), (0.45, 3.2), (-0.7, 3.3), (-1.4, 1.9), (-1.5, -0.6), (-1.3, -2.9)]
    f.add(_limb([L.p((x, y, 0.86)) for x, y in P], [pick(0.32, 0.42)] * 8), k=0.03)
    P = [(0.7, 2.6), (-0.1, 2.0), (0.35, 1.1), (-0.25, 0.4)]
    f.add(_limb([L.p((x, y, 0.88)) for x, y in P], [pick(0.27, 0.4), pick(0.32, 0.42), pick(0.32, 0.42), pick(0.42, 0.5)]), k=0.03)
    for i, ch in enumerate("ftuk"):
        _runes(f, L, ch, -0.85 + 1.0 * (i % 2), -1.5 - 1.55 * (i // 2), 0.82, 1.2, 0.7)
    f.add(_stone((-7.2, -5.0, 0.5), (1.1, 0.8, 0.7), 31), k=0.06)


def _robber(f):
    """The thief: an arm and shoulder out from under the capstone, fingers dug in, the spade just beyond them."""
    pick = config.fdm_pick
    z = 0.7
    sh, el, wr = A([1.9, -6.7, 1.5]), A([-0.4, -8.6, 1.3]), A([-2.5, -7.9, z + 0.35])
    f.add(_folded([sh, sh * 0.5 + el * 0.5, el, el * 0.4 + wr * 0.6], [1.05, 1.0, 0.95, 0.9], [0.04, 0.14, 0.16, 0.05], 6, 0.6, 2), k=0.12)
    d = _n(wr - el)
    f.add(Torus(el * 0.4 + wr * 0.6, d, 0.72, pick(0.3, 0.4)), k=0.05)
    f.add(_limb([el * 0.4 + wr * 0.6, wr], [0.55, 0.52], 3), k=0.05)
    hd = wr + d * 0.75
    f.add(Ellipsoid(hd, (0.85, 0.72, 0.45), rot_matrix(0, 0, math.degrees(math.atan2(d[1], d[0])))), k=0.12)
    x = _n(np.cross(d, (0, 0, 1.0)))
    for i in range(pick(4, 3)):
        o = (i - pick(1.5, 1.0)) * pick(0.44, 0.6)
        P = [hd + d * 0.4 + x * o, hd + d * 1.15 + x * o * 1.35 + A([0, 0, 0.35]), hd + d * 1.75 + x * o * 1.5 + A([0, 0, -0.5])]
        f.add(_limb(P, [pick(0.33, 0.48), pick(0.33, 0.5), pick(0.31, 0.5)], 4), k=0.04)
    f.add(_limb([hd + x * 0.5, hd + x * 1.1 + d * 0.3 + A([0, 0, 0.1]), hd + x * 1.3 + d * 0.8 + A([0, 0, -0.4])], [0.36, 0.34, pick(0.3, 0.42)], 4), k=0.05)
    # face down beside the arm: the back of a hooded head
    f.add(Ellipsoid((3.0, -8.3, 1.25), (1.2, 1.25, 1.1), rot_matrix(0, 0, 20)), k=0.12)
    f.add(_limb([A([1.9, -8.6, 0.9]), A([2.4, -9.5, 1.2]), A([3.5, -9.5, 1.2]), A([4.1, -8.4, 0.9])], [pick(0.4, 0.46)] * 4), k=0.1)
    f.add(_limb([A([3.0, -8.2, 2.2]), A([3.6, -7.6, 2.4]), A([4.6, -7.9, 1.5])], [0.6, 0.5, pick(0.35, 0.5)]), k=0.2)  # tail of the hood
    # spade: wooden, with an iron shoe
    a, b = A([-7.4, -7.2, 0.75]), A([-2.2, -10.4, 0.75])
    d = _n(b - a)
    f.add(Cone(a + d * 0.2, b - d * 1.6, config.r_haft(0.45)), k=0.06)
    f.add(Cone(a + A([0.45, 0.75, 0]), a - A([0.35, 0.55, 0]), pick(0.42, 0.5)), k=0.06)
    R = np.stack([d, np.cross((0, 0, 1.0), d), A([0, 0, 1.0])], 1)
    f.add(Box(b - d * 0.4, (1.35, 0.95, pick(0.36, 0.5)), 0.2, R), k=0.06)
    f.add(Box(b + d * 0.45, (0.5, 1.1, pick(0.5, 0.62)), 0.2, R), k=0.04)


def _hoard(f, rng):
    """Grave goods spilled down the side of the mound: coins, a gold-bound horn, a neck ring, a cup, an old skull."""
    pick = config.fdm_pick

    def on(x, y, up=0.0):
        p = f.surface_point(A([x, y, -0.4]), (0, 0, 1.0), 8.0)
        return (A([x, y, 0.4]) if p is None else p) + A([0, 0, up])
    f.add(Ellipsoid(on(8.2, 1.6, -0.2), (2.0, 2.3, 0.7)), k=0.3)
    pts = [(8.2 + 2.0 * math.sqrt(i / 17) * math.cos(2.4 * i), 1.6 + 2.6 * math.sqrt(i / 17) * math.sin(2.4 * i)) for i in range(pick(18, 9))]
    for x, y in pts:
        if math.hypot(x, y) < 10.6:
            f.add(_disc(on(x, y, 0.08), A([rng.uniform(-0.5, 0.6), rng.uniform(-0.5, 0.5), 1.0]), pick(0.66, 0.8), pick(0.32, 0.5)), k=0.0)
    p = on(8.0, 1.2, 0.35)
    f.add(Torus(p, (0.45, -0.5, 0.8), 1.15, pick(0.36, 0.56)), k=0.02)
    # drinking horn
    q = on(8.8, -3.0, 0.45)
    P = [q + A(v) for v in ((-0.5, -1.6, 0.35), (0.2, -0.5, 0.25), (0.3, 0.8, 0.3), (-0.3, 1.9, 0.75), (-1.0, 2.5, 1.5))]
    f.add(_limb(P, [1.0, 0.85, 0.66, 0.52, pick(0.4, 0.56)]), k=0.06)
    d = _n(P[0] - P[1])
    f.add(Torus(P[0], d, 0.88, pick(0.27, 0.36)), k=0.03)
    f.sub(Ellipsoid(P[0] + d * 1.05, (0.55, 0.55, 0.55)), k=0.05)
    f.add(Torus(P[2], P[3] - P[1], 0.62, pick(0.24, 0.3)), k=0.03)
    # skull of the last one
    c = on(5.6, 7.2, 0.75)
    L = Local(c, rot_matrix(-12, 14, 150), 0.95)
    f.add(L.ell((0, 0.2, 0.25), (1.15, 1.4, 1.1)), k=0.06)
    f.add(L.ell((0, -0.95, -0.4), (0.72, 0.55, 0.6)), k=0.12)
    for s in (-1, 1):
        f.sub(L.sphere((s * 0.48, -1.2, 0.05), pick(0.33, 0.36)), k=0.05)
        f.add(L.ell((s * 0.85, -0.7, -0.35), (0.3, 0.5, 0.26)), k=0.08)
    f.sub(L.sphere((0, -1.5, -0.35), 0.18), k=0.04)


def _grass(f, rng):
    pick = config.fdm_pick
    for x, y in ((-9.8, 2.4), (-8.0, 6.6), (1.4, 10.0), (8.9, 5.2), (7.7, -7.2), (-4.4, -5.7)):
        p = f.surface_point(A([x, y, -0.4]), (0, 0, 1.0), 8.0)
        if p is None:
            continue
        f.add(Ellipsoid(p, (0.95, 0.95, 0.4)), k=0.25)
        n = pick(7, 4)
        for i in range(n):  # stiff pointed blades fanning out of one clump
            a = 2 * math.pi * i / (n - 1) + x
            q = 0.0 if i == n - 1 else 1.0
            o = A([math.cos(a), math.sin(a), 0]) * q
            ln = rng.uniform(1.5, 2.1) + 0.5 * (1 - q)
            P = [p + o * 0.4 - A([0, 0, 0.2]), p + o * 0.72 + A([0, 0, ln * 0.5]), p + o * 1.25 + A([0, 0, ln])]
            f.add(_limb(P, [pick(0.52, 0.65), pick(0.45, 0.62), pick(0.33, 0.56)], 4), k=0.12)


def _barrow(g, rng, seed, R_top):
    pick = config.fdm_pick
    g.add(_mound(R_top, seed))
    # the pit, with kerb stones standing in its edge
    g.sub(Cone(PIT + A([0, 0, 4.4]), PIT + A([0.2, 0, 7.5]), 3.1, 4.3), k=0.35)
    g.sub(Ellipsoid(PIT + A([0, 0, 3.6]), (3.2, 3.2, 2.2)), k=0.3)
    for i, (a, w, h) in enumerate(((150, 1.35, 1.9), (103, 1.5, 2.3), (55, 1.3, 2.0), (8, 1.2, 1.7), (196, 1.15, 1.5))):
        t = math.radians(a)
        o = A([math.cos(t), math.sin(t), 0])
        g.add(_stone(PIT + o * 3.9 + A([0, 0, 3.1]), (0.75, w, h), seed + 20 + i, rot_matrix(0, 0, a) @ rot_matrix(0, 9, 0), 7), k=0.08)
    g.add(_stone(SLAB.c, (4.1, 3.1, 0.75), seed + 3, SLAB.R, 6, 0.07), k=0.05)
    _runes(g, SLAB, ("th", "r", "u", "t", "n", "k"), -3.0, -2.5, 0.72, 1.1, 1.05)
    _runestone(g)
    _robber(g)
    for x, y, r in ((-1.6, -4.6, 0.9), (7.6, -0.9, 0.8), (-9.6, 4.4, 0.9), (0.4, 9.0, 0.8)):
        g.add(_stone((x, y, float(_mound_z(x, y)) + 0.3), (r, r * 0.8, r * 0.65), seed + int(40 + 7 * x), None, 9), k=0.06)
    _hoard(g, rng)
    _grass(g, rng)


def build(seed=873):
    global HEAD_TOP
    pick = config.fdm_pick
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 38.5), config.vox(0.098))
    g = Field((-R, -R, -0.7), (R, R, 13.0), f.h)
    _barrow(g, rng, seed, R_top)
    # ---- the draugr
    _torso(f)
    _leg(f, 1, PELVIS + A([1.2, -0.2, -0.5]), A([3.8, -4.7, 10.9]), A([3.4, -3.2, 5.0]), 8, 3.62)
    _leg(f, -1, PELVIS + A([-1.2, 0.1, -0.5]), A([-3.1, 0.9, 7.8]), A([-3.1, 4.5, 3.0]), -14, 1.5)
    sh_r, el_r = TORSO.p((-2.75, 0.4, 2.0)), A([-6.9, 0.6, 22.2])
    sh_l, el_l = TORSO.p((2.75, 0.4, 2.0)), A([6.7, -0.4, 17.9])
    _arm(f, -1, sh_r, el_r, HAND_R)
    _arm(f, 1, sh_l, el_l, HAND_L)
    _spiral_ring(f, el_r, HAND_R)
    _cloak(f, rng)
    _head(f, rng)
    _axe(f)
    _shield(f)
    _fist(f, HAND_R, AXE, A([-0.5, 0.6, 0]), config.r_haft(0.46), 1)
    f.add(_limb([HAND_L - A([0, 0, 1.6]), HAND_L + A([0, 0, 1.6])], [0.45, 0.45], 2), k=0.03)
    f.add(_limb([HAND_L + A([0, 0, 1.6]), HAND_L + A([0, 0, 1.9]) + SHIELD_N * 1.0], [0.45, 0.5], 2), k=0.05)
    f.add(_limb([HAND_L - A([0, 0, 1.6]), HAND_L - A([0, 0, 1.9]) + SHIELD_N * 1.0], [0.45, 0.5], 2), k=0.05)
    _fist(f, HAND_L, A([0, 0, 1.0]), -SHIELD_N, 0.45, 1)
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 0.12, 2.6))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the helm above the base top (its spike and the axe excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/draugr.py",
#  "items": [
#   {"id": "detail:draugr", "name": "Draugr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.5, "preview": "dnd-minis/previews/detail/draugr.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["undead"],
#     "environment": ["arctic", "tomb"],
#     "features": ["beard", "burial mound", "exposed ribs", "grave robber", "runestone", "withered"],
#     "gear": ["arm ring", "mail shirt", "spectacle helm", "wolfskin cloak"],
#     "origin": ["norse"],
#     "pose": ["climbing out of its barrow, foot on the capstone, axe raised, shield forward"],
#     "race": ["draugr"],
#     "role": ["warrior"],
#     "weapons": ["bearded axe", "round shield", "seax"]}}
#  ]}
# ///
