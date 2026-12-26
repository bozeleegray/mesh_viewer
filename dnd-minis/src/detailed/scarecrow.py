"""Scarecrow, Medium, 25 mm base: a field guardian that has woken up and is tearing itself off its cross.

Detail pass, sculpted from scratch:
- Pose: lunging down off a leaning post. Its left arm is still roped to the crossbar; the right has ripped free, claws
  raised, and the snapped lashing dangles from the bar.
- Head: a burlap sack gathered into the neck with rope, slanted eye holes under scowling folds and a jagged gash of a mouth
  sewn shut with coarse stitches, under a slouched hat with a torn, drooping brim.
- Body: a ragged, open frock coat over a burlap shirt, sewn-on patches, a rope belt, baggy trousers tied with twine, one
  gaping boot and one leg that ends in a bound sheaf. Straw bursts from the collar, cuffs, chest, knee and hat.
- Hands: sickle blades set in the straw of the cuffs.
- Base: ploughed furrows with dead, broken corn, a pumpkin on its vine, and a crow cawing on the crossbar.
In FDM the blades, straw, ropes and leaves are thicker and fewer, and the weave, the stitches round the patches and the kernels are left out.

Engraved HP 36 (Scarecrow).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb

META = {"name": "Scarecrow", "diam": 25.0, "size": "M", "height": 23.2, "color": (170, 140, 90)}
TAGS = {"category": "monster", "race": "scarecrow", "creature_type": "construct", "role": "horror",
        "weapons": ["sickle claws"], "gear": ["hat", "pole", "rope"], "armor": "none",
        "features": ["sack head", "stitched mouth", "straw", "sickle claws", "crow", "patched coat", "corn", "pumpkin"],
        "pose": "tearing itself off its cross, claw raised"}
HEAD_TOP = None
A = np.array
HEAD = Local((0.15, -2.9, 20.9), rot_matrix(4, 9, 12), 1.0)
HAT = Local(HEAD.p((0, 0.2, 1.3)), HEAD.R @ rot_matrix(-21, -5, 0), 1.0)
BAR = (A([-9.6, 4.25, 19.8]), A([10.2, 3.2, 17.4]))
POST = (A([1.0, 6.0, -0.5]), A([-0.2, 3.7, 22.6]))
# joints, by side: -1 = its right
SHO = {-1: A([-2.7, -0.9, 18.0]), 1: A([2.7, -0.3, 17.9])}
ELB = {-1: A([-6.5, -1.6, 17.0]), 1: A([5.2, 0.9, 17.5])}
WRI = {-1: A([-7.1, -3.3, 21.0]), 1: A([7.7, 1.75, 17.4])}
HIP = {-1: A([-1.35, 0.2, 10.8]), 1: A([1.35, 0.7, 10.8])}
KNE = {-1: A([-2.4, -3.8, 8.1]), 1: A([2.6, -0.6, 6.6])}
ANK = {-1: A([-2.7, -3.9, 2.7]), 1: A([3.0, 2.3, 3.0])}
BELT_Z = 11.6


def _frame(d, u=(0.0, 0.0, 1.0)):
    """Columns (x, y, z): z along d, y as near to u as it can be."""
    d = _n(A(d, float))
    u = A(u, float)
    if abs(_n(u) @ d) > 0.97:
        u = A([0.3, 1.0, 0.1])
    y = _n(u - d * (u @ d))
    return np.stack([np.cross(y, d), y, d], 1)


def _inside(P, r=10.9):
    """Points pulled in to radius r round the base axis, so that nothing is cut off at the rim."""
    P = np.array(P, float)
    q = np.linalg.norm(P[:, :2], axis=1)
    P[:, :2] *= np.minimum(1, r / np.maximum(q, 1e-6))[:, None]
    return P


def _ribbon(f, P, W, t, up, k=0.04, n=6):
    """Flat strip through the points P: half-widths W, half-thickness t, its face turned to `up`."""
    C = _inside(_curve(P, n))
    w = np.interp(np.linspace(0, 1, len(C)), np.linspace(0, 1, len(W)), W)
    for i in range(len(C) - 1):
        d = C[i + 1] - C[i]
        L = float(np.linalg.norm(d))
        f.add(Ellipsoid((C[i] + C[i + 1]) / 2, (max((w[i] + w[i + 1]) / 2, t), t, L * 0.5 + 0.3), _frame(d, up)), k=0.12)


def _rope(f, C, r, pitch=1.3):
    """Two-strand rope of outer radius about r along the polyline C."""
    C = np.asarray(C, float)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    if config.FDM:
        for a, b in zip(C[:-1], C[1:]):
            f.add(Cone(a, b, max(r, 0.57)), k=0.03)
        return
    n = max(6, int(L[-1] / 0.2))
    s = np.linspace(0, L[-1], n)
    P = np.stack([np.interp(s, L, C[:, i]) for i in range(3)], 1)
    T = np.gradient(P, axis=0)
    y = _frame(T[0])[:, 1]
    S = [[], []]
    for i in range(n):
        t = _n(T[i])
        y = _n(y - t * (y @ t))
        x = np.cross(y, t)
        a = 2 * math.pi * s[i] / pitch
        for j in (0, 1):
            S[j].append(P[i] + (x * math.cos(a + j * math.pi) + y * math.sin(a + j * math.pi)) * r * 0.45)
    for Q in S:
        for a, b in zip(Q[:-1], Q[1:]):
            f.add(Cone(a, b, r * 0.62), k=0.02)


def _tuft(f, c, d, n, L, spread, rng, r0=0.45, droop=0.25):
    """Burst of straw out of c along d: bent stalks that share their roots."""
    pick = config.fdm_pick
    r = pick(0.35, 0.58)
    n = pick(n, max(3, n // 3))
    R = _frame(d)
    for i in range(n):
        a = i * 2.399 + rng.uniform(-0.3, 0.3)
        q = math.sqrt((i + 0.4) / n)
        o = R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)
        e = _n(R[:, 2] + o * spread * q)
        ln = L * rng.uniform(0.7, 1.15)
        p = c + o * r0 * q
        f.add(_limb(_inside([p - R[:, 2] * 0.7, p + e * ln * 0.5, p + e * ln + A([0, 0, -droop * ln * q]) + rng.normal(size=3) * 0.12], 11.1), [r, r, r * 0.97], 4), k=0.03)


def _patch(f, p, n, w, hh, ang, up=(0, 0, 1)):
    """Cloth patch sewn on the surface at p (normal n): a raised square with a frayed edge and stitches over it."""
    R = _frame(n, up) @ rot_matrix(0, 0, ang)
    ext = max(w, hh) + 0.5
    i0 = np.clip(np.floor((p - ext * 1.2 - f.lo) / f.h).astype(int), 0, f.n)
    i1 = np.clip(np.ceil((p + ext * 1.2 - f.lo) / f.h).astype(int), 0, f.n)
    X, Y, Z = np.broadcast_arrays(*f.grid(i0, i1))
    q = [(X - p[0]) * R[0, i] + (Y - p[1]) * R[1, i] + (Z - p[2]) * R[2, i] for i in range(3)]
    e = np.maximum(np.abs(q[0]) - w - 0.05 * np.sin(9 * q[1]), np.abs(q[1]) - hh - 0.05 * np.sin(8 * q[0]))
    m = np.clip(-e / 0.12 + 0.5, 0, 1) * np.clip((0.95 - np.abs(q[2])) / 0.3, 0, 1)
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    f.d[sl] -= (config.fdm_pick(0.17, 0.24) * m).astype(np.float32)
    if config.FDM:
        return
    for sx, sy, ln in [(1, 0, hh), (-1, 0, hh), (0, 1, w), (0, -1, w)]:
        for t in np.arange(-ln + 0.3, ln - 0.1, 0.72):
            c = A([sx * w, sy * hh, 0.0]) + A([sy, sx, 0]) * t
            o = A([sx, sy, 0]) * 0.27
            ends = []
            for u in (c - o, c + o):
                s = f.surface_point(p + R @ (u - A([0, 0, 0.9])), R[:, 2], t_max=1.8)
                if s is None:
                    break
                ends.append(s)
            if len(ends) == 2:
                f.add(Cone(ends[0], ends[1], 0.15), k=0.03)


# ------------------------------------------------------------------ cross
def _cross(f, rng):
    pick = config.fdm_pick

    def pole(a, b, ra, rb, seed):
        d = b - a
        L = float(np.linalg.norm(d))
        R = _frame(d, (0, -1, 0))
        n1 = Noise2(0.55, seed)

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            p = [(X - a[0]) * R[0, i] + (Y - a[1]) * R[1, i] + (Z - a[2]) * R[2, i] for i in range(3)]
            th = np.arctan2(p[0], p[1])
            rr = ra + (rb - ra) * p[2] / L
            g = pick(0.06, 0.02) * n1(th * 1.6, p[2] * 0.16) + 0.06 * np.sin(p[2] * 0.7 + seed)
            end = 0.1 * np.sin(3 * th + seed)  # sawn, splintered ends
            return smax(np.sqrt(p[0] ** 2 + p[1] ** 2) - rr - g, np.maximum(p[2] - L - end, -p[2] + end), 0.08) * 0.85
        e = max(ra, rb) + 0.4
        f.add(Func(fn, np.minimum(a, b) - e, np.maximum(a, b) + e), k=0.06)
    pole(POST[0], POST[1], 0.95, 0.78, 3)
    pole(BAR[0], BAR[1], 0.72, 0.66, 5)
    # crossed lashing where they meet
    c = A([0.05, 3.72, 18.6])
    for s in (-1, 1):
        for o in pick((-0.35, 0.35), (0.0,)):
            P = [c + A([s * 1.15 * math.cos(t) + o * 0.6, -1.0 * math.sin(t), 1.15 * math.cos(t) - s * o * 0.6]) for t in np.linspace(0, 2 * math.pi, 25)]
            _rope(f, P, 0.42)


def _lashings(f, rng):
    """Rope that still ties the left arm to the bar, and the snapped one on the other side."""
    pick = config.fdm_pick
    bar = lambda x: BAR[0] + (BAR[1] - BAR[0]) * (x - BAR[0][0]) / (BAR[1][0] - BAR[0][0])  # noqa: E731
    for x in pick((5.0, 5.65, 6.3), (5.0, 6.3)):
        b = bar(x)
        u = (x - ELB[1][0]) / (WRI[1][0] - ELB[1][0])
        a = ELB[1] + (WRI[1] - ELB[1]) * u
        m, half = (a + b) / 2, (b - a) / 2
        d = _n(half)
        z = _n(np.cross(BAR[1] - BAR[0], d))
        r1, r2 = float(np.linalg.norm(half)) + 1.0, 1.28
        P = [m + d * r1 * math.cos(t) + z * r2 * math.sin(t) + A([0.25 * math.sin(t + x), 0, 0]) for t in np.linspace(0, 2 * math.pi, 29)]
        _rope(f, P, 0.36)
    for x in pick((-4.9, -4.2), (-4.6,)):
        b = bar(x)
        _rope(f, [b + A([0.12 * t, 0.85 * math.cos(t), 0.85 * math.sin(t)]) for t in np.linspace(0, 2 * math.pi, 21)], 0.42)
    b = bar(-4.5)
    E = [b + A([0, -0.85, 0]), b + A([0.1, -1.1, -1.3]), b + A([-0.3, -0.9, -2.7]), b + A([0.15, -1.15, -3.9])]
    _rope(f, _curve(E, 8), 0.43)
    _tuft(f, E[-1], (0.1, -0.1, -1), 5, 0.8, 0.7, rng, 0.15, 0)


# ------------------------------------------------------------------ coat, shirt, limbs
def _pc(*p):
    z, v = zip(*p)
    return lambda q: np.interp(q, z, v)


_RX = _pc((3.0, 5.0), (5.0, 4.4), (8.0, 3.5), (10.4, 2.75), (11.6, 2.4), (13.2, 2.55), (15.5, 3.0), (17.3, 3.1), (18.5, 2.5), (19.4, 1.3))
_RY = _pc((3.0, 4.0), (5.0, 3.5), (8.0, 2.8), (10.4, 2.15), (11.6, 1.8), (13.2, 1.9), (15.5, 2.1), (17.3, 2.0), (18.5, 1.75), (19.4, 1.2))
_CY = _pc((3.0, 1.7), (5.0, 1.35), (8.0, 0.85), (11.6, 0.35), (15.0, -0.25), (17.3, -0.85), (19.4, -1.9))


def _coat(f):
    pick = config.fdm_pick
    n1 = Noise2(0.9, 11)

    def shape(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        y = Y - _CY(Z)
        a = np.arctan2(X, -y)  # 0 = front, positive to its left
        rx, ry = _RX(Z), _RY(Z)
        R = 1 / np.sqrt((np.sin(a) / rx) ** 2 + (np.cos(a) / ry) ** 2)
        return np.sqrt(X ** 2 + y ** 2), a, R, Z

    def shirt(X, Y, Z):
        r, a, R, Z = shape(X, Y, Z)
        weave = 0 if config.FDM else 0.05 * np.sin(a * 26) * np.sin(Z * 11)
        fold = 0.1 * np.sin(5 * a + 1.3 * Z)
        return np.maximum(np.maximum(r - (R - 0.45 + fold + weave), Z - 19.4), 9.7 - Z) * 0.75

    def coat(X, Y, Z):
        r, a, R, Z = shape(X, Y, Z)
        g = np.clip((BELT_Z - Z) / 7.0, 0, 1)  # 0 at the belt, 1 at the hem
        w = a + 0.12 * np.sin(2 * a + 0.6) + 0.12 * np.sin(0.6 * Z)
        fold = (0.1 + pick(0.5, 0.4) * g) * (np.sin(6 * w + 0.5) + 0.2 * np.sin(11 * w + 1.0)) * np.where(Z < BELT_Z, 1, 0)
        up = np.clip((Z - BELT_Z) / 1.5, 0, 1)
        fold = fold + up * 0.13 * np.sin(4 * a - 1.5 * Z + 1.0) + 0.05 * n1(a * 2.5, Z)
        cinch = -0.3 * np.exp(-((Z - BELT_Z) / 0.55) ** 2)
        out = r - (R + fold + cinch)
        t = pick(1.35, 2.0)
        cav = np.maximum(r - (R + 0.6 * fold) + t, Z - 9.6)  # hollow under the skirts
        # ragged hem: long and short tatters
        k = a * pick(10, 8) / (2 * math.pi)
        tooth = np.abs((k % 1.0) - 0.5) * 2
        hem = 4.6 + 1.0 * np.sin(2.3 * a + 0.7) + 0.6 * np.sin(5 * a) + pick(1.5, 0.7) * tooth
        # front opening: a V over the chest, closed at the belt, wide open at the hem
        op = np.where(Z > BELT_Z, 0.10 + 0.62 * np.clip((Z - BELT_Z) / 6.0, 0, 1), 0.10 + 1.15 * g ** 0.75)
        edge = (op - np.abs(a + 0.06)) * r
        return smax(smax(smax(out, -cav, 0.1), (hem - Z) * 0.6, 0.12), np.maximum(edge, Z - 19.2), 0.12) * 0.6
    lo, hi = (-6.4, -5.4, 2.6), (6.4, 6.6, 19.8)
    f.add(Func(shirt, lo, hi), k=0.1)
    f.add(Func(coat, lo, hi), k=0.03)

    def at(a, z, o=0.0):
        rx, ry = float(_RX(z)), float(_RY(z))
        R = 1 / math.sqrt((math.sin(a) / rx) ** 2 + (math.cos(a) / ry) ** 2) + o
        return A([R * math.sin(a), float(_CY(z)) - R * math.cos(a), z])
    for s in (-1, 1):  # lapels, turned back
        P = [at(s * 0.2 - 0.06, 12.6, 0.12), at(s * 0.42 - 0.06, 14.4, 0.2), at(s * 0.68 - 0.06, 16.2, 0.25), at(s * 0.95, 17.5, 0.2), at(s * 1.5, 18.5, 0.25), at(s * 2.4, 18.9, 0.3)]
        _ribbon(f, P, [0.35, 0.62, 0.95, 0.85, 0.7, 0.7], pick(0.36, 0.57), (0, -1, 0.35))
        for z in pick((13.0,), ()):
            f.add(Sphere(at(0.32, z, 0.15), 0.36), k=0.03)
    # rope belt, knot and ends
    _rope(f, [at(t, BELT_Z + 0.2 * math.cos(t), 0.12) for t in np.linspace(0, 2 * math.pi, 49)], 0.42)
    k = at(-0.25, BELT_Z, 0.35)
    f.add(Sphere(k, 0.72), k=0.08)
    for s, L in ((-1, 3.4), (1, 2.6)):
        C = _curve([k, k + A([s * 0.45, -0.5, -0.8]), k + A([s * 0.5, -0.45, -L * 0.6]), k + A([s * 0.75, -0.25, -L])], 7)
        _rope(f, C, 0.42)
        f.add(Sphere(C[-1], pick(0.45, 0.6)), k=0.05)
    return at


def _arms(f, rng):
    pick = config.fdm_pick
    for s in (-1, 1):
        sh, el, wr = SHO[s], ELB[s], WRI[s]
        d = _n(wr - el)
        f.add(Sphere(sh, 1.45), k=0.6)
        f.add(_limb([sh, (sh + el) / 2 + A([0, 0, -0.25]), el, (el + wr) / 2 + A([0, 0, -0.1 * s]), wr], [1.4, 1.2, 1.15, 1.2, 1.4], 7), k=0.35)
        # wrinkles bunched at the elbow and the shoulder
        for c, t, r in ((el - _n(el - sh) * 0.75, el - sh, 1.1), (el - _n(el - sh) * 0.1, wr - sh, 1.1), (el + d * 0.7, d, 1.12), (sh + _n(el - sh) * 1.3, el - sh, 1.18)):
            f.add(Torus(c, _n(_n(t) + rng.normal(size=3) * 0.22), r, 0.2), k=0.25)
        # ragged cuff: tatters round a hollow filled with straw
        R = _frame(d)
        n = pick(8, 6)
        for i in range(n):
            a = 2 * math.pi * i / n
            o = R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)
            L = (1.3 if i % 2 else 0.75) * rng.uniform(0.85, 1.2)
            f.add(Cone(wr + o * 1.05 - d * 0.3, wr + o * 1.35 + d * L, 0.42, pick(0.36, 0.57)), k=0.15)
        f.sub(Ellipsoid(wr + d * 1.3, (0.95, 0.95, 1.0), R), k=0.1)
        f.add(Cone(wr - d * 0.4, wr + d * 0.8, 0.75, 0.6), k=0.05)
        _tuft(f, wr + d * 0.7, d, 16, 2.3, 1.15, rng, 0.6)


def _blade(f, o, d, bend, L, w):
    """Sickle blade from o: sets off along d and hooks over to `bend`; back thick, inner edge thinner."""
    d = _n(d)
    bend = _n(bend - d * (bend @ d))
    nn = np.cross(d, bend)
    t = config.fdm_pick(0.36, 0.57)
    sweep = 1.95
    Rm = L / sweep
    n = 26
    P, W = [], []
    for i in range(n):
        u = i / (n - 1)
        a = sweep * u
        P.append(o + d * Rm * math.sin(a) + bend * Rm * (1 - math.cos(a)))
        W.append(max(w * (0.45 + 1.83 * u) if u < 0.3 else w * (1 - ((u - 0.3) / 0.7) ** 1.6), t))
    for i in range(n - 1):
        T = _n(P[i + 1] - P[i])
        r = np.stack([np.cross(nn, T), nn, T], 1)
        f.add(Ellipsoid((P[i] + P[i + 1]) / 2, ((W[i] + W[i + 1]) / 2, t * 1.04, float(np.linalg.norm(P[i + 1] - P[i])) * 0.5 + 0.32), r), k=0.05)
        f.add(Cone(P[i], P[i + 1], t), k=0.05)
    f.add(Cone(o - d * 1.5, o + d * 0.4, config.fdm_pick(0.36, 0.52)), k=0.05)  # tang


def _claws(f):
    # raised hand: three hooked blades, broad side to the front
    wr = WRI[-1]
    d = _n(wr - ELB[-1])
    out = _n(A([0.8, -0.72, 0.0]) - d * (A([0.8, -0.72, 0.0]) @ d))
    side = np.cross(d, out)
    for j, L in zip((-1, 0, 1), (5.6, 6.3, 5.6)):
        o = wr + d * 1.3 + side * j * 0.55 + A([0.65 * j + 0.35, 0, 0])
        _blade(f, o, A([-0.42, 0.05, 1.0]) + side * j * 0.3 + A([0.3 * j + 0.1, 0, 0]), out, L, 1.0)
    # tied hand: blades hanging, clawing at the air
    wr = WRI[1]
    d = _n(wr - ELB[1])
    for j, L in ((-1, 3.9), (0, 4.4), (1, 3.7)):
        o = wr + d * 0.7 + A([0.15 * j, j * 0.8 - 0.2, -0.3])
        _blade(f, o, d * 0.5 + A([0, j * 0.35 - 0.15, -0.75]), A([-0.8, -0.1, -0.5]), L, 0.85)


def _legs(f, rng):
    pick = config.fdm_pick
    for s in (-1, 1):
        hp, kn, an = HIP[s], KNE[s], ANK[s]
        f.add(_limb([hp, (hp + kn) / 2 + A([s * 0.1, 0, -0.1]), kn, (kn + an) / 2 + A([0, 0.15 * s, 0]), an + A([0, 0, 0.5])], [1.5, 1.42, 1.3, 1.35, 1.2], 7), k=0.3)
        for c, t, r in ((kn - _n(kn - hp) * 0.8, kn - hp, 1.28), (kn + _n(an - kn) * 0.8, an - kn, 1.25), (an - _n(an - kn) * 0.75, an - kn, 1.22), (an - _n(an - kn) * 1.5, an - kn, 1.26)):
            f.add(Torus(c, _n(_n(t) + rng.normal(size=3) * 0.2), r, 0.22), k=0.28)
        t = _n(an - kn)
        for o in pick((0.0, 0.5), (0.2,)):  # twine
            R = _frame(t)
            _rope(f, [an + t * o + (R[:, 0] * math.cos(q) + R[:, 1] * math.sin(q)) * 1.12 for q in np.linspace(0, 2 * math.pi, 21)], 0.3)
    # right: a worn-out boot, its sole gaping, straw for toes
    an = ANK[-1]
    B = Local((an[0], an[1], 0.35), rot_matrix(0, 0, -12), 1.0)
    f.add(B.cone((0, 0.1, 2.6), (0, 0.2, 0.9), 1.05, 0.98), k=0.12)
    f.add(B.ell((0, -1.0, 0.95), (1.0, 1.7, 0.78)), k=0.35)
    f.add(B.box((0, -0.75, 0.15), (1.02, 2.0, 0.27), 0.25), k=0.03)
    f.add(B.box((0, 0.75, -0.05), (0.95, 0.55, 0.42), 0.15), k=0.03)
    f.sub(B.ell((0, -2.75, 0.62), (1.2, 0.85, 0.24)), k=0.05)
    _tuft(f, B.p((0, -2.2, 0.62)), B.R @ A([0, -1, 0.08]), 7, 1.1, 0.8, rng, 0.45, 0)
    if not config.FDM:
        for i in range(3):  # laces
            f.add(B.cone((-0.4, -0.95 - 0.45 * i, 1.85 - 0.17 * i), (0.4, -1.1 - 0.45 * i, 1.83 - 0.17 * i), 0.2), k=0.03)
    # left: no foot, only the bound end of a sheaf
    an = ANK[1]
    d = _n(A([0.12, 0.35, -1.0]))
    f.add(Cone(an, an + d * 1.6, 0.95, 0.8), k=0.1)
    f.add(Cone(an + d * 1.2, an + d * 3.0, 0.8, 1.2), k=0.1)
    _tuft(f, an + d * 0.9, d, 26, 2.8, 0.75, rng, 0.9, 0)
    _tuft(f, an, -d, 9, 1.0, 1.8, rng, 1.0, 0)


# ------------------------------------------------------------------ head and hat
def _head(f, rng):
    pick = config.fdm_pick
    H = HEAD
    f.add(Cone(A([0, -1.0, 17.8]), H.p((0, 0.4, -1.8)), 1.2, 0.95), k=0.3)

    def sack(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = [(X - H.c[0]) * H.R[0, i] + (Y - H.c[1]) * H.R[1, i] + (Z - H.c[2]) * H.R[2, i] for i in range(3)]
        a = np.arctan2(p[0], -p[1])
        z = p[2]
        R = np.interp(z, [-3.3, -2.7, -2.2, -1.7, -1.0, 0.0, 1.0, 1.8, 2.4], [1.75, 1.35, 1.0, 1.35, 1.85, 2.15, 2.1, 1.75, 1.0])
        g = np.clip((-0.7 - z) / 1.3, 0, 1)
        fold = pick(0.13, 0.08) * g * np.cos(a * 9 + 0.5 * np.sin(3 * a))
        lump = 0.1 * np.sin(2 * a + 1.5) * np.cos(z) + 0.09 * np.sin(3.1 * z + 2 * a)
        weave = 0 if config.FDM else 0.05 * np.sin(a * 2.1 * 5.6) * np.sin(z * 11.5) * (1 - g)
        return smax(np.sqrt(p[0] ** 2 + (p[1] * 1.04) ** 2) - R - fold - lump - weave, np.abs(z + 0.15) - 2.5, 0.35) * 0.65
    f.add(Func(sack, H.c - 3.9, H.c + 3.9), k=0.08)
    _rope(f, [H.p((1.13 * math.sin(t), -1.13 * math.cos(t), -2.2 + 0.1 * math.sin(t))) for t in np.linspace(0, 2 * math.pi, 29)], pick(0.45, 0.58))
    k = H.p((0.75, -1.05, -2.2))
    f.add(Sphere(k, 0.52), k=0.06)

    def on(x, z, o=0.0):  # a point of the face
        s = f.surface_point(H.p((x, 0, z)), H.R @ A([0, -1.0, 0]), t_max=3.2)
        return (s if s is not None else H.p((x, -2.0, z))) + H.R @ A([0, -o, 0])
    # scowling folds over the eyes, a pinched fold for a nose
    for s in (-1, 1):
        P = [on(s * 0.12, -0.02), on(s * 0.5, 0.42), on(s * 1.05, 0.95), on(s * 1.6, 1.15)]
        f.add(_limb(P, [0.3, 0.42, 0.42, 0.3], 6), k=0.2)
        P = [on(s * 0.65, -0.55), on(s * 1.2, -0.35), on(s * 1.65, 0.0)]
        f.add(_limb(P, [0.2, 0.3, 0.2], 5), k=0.25)
    f.add(_limb([on(0, 0.35), on(0.02, -0.25, 0.12), on(0, -0.65, 0.05)], [0.3, 0.36, 0.25], 5), k=0.2)
    eyes = []
    for s in (-1, 1):
        q = on(s * 0.92, 0.2)
        R = rot_matrix(0, -s * 27, s * 20)
        eyes.append((q, R))
        f.sub(Ellipsoid(q + H.R @ A([0, 0.1, 0]), (pick(0.66, 0.6), 0.8, pick(0.36, 0.38)), H.R @ R), k=0.06)
    # mouth: jagged gash, corners up, sewn with coarse stitches
    X = np.linspace(-1.5, 1.5, pick(9, 7))
    zz = [-1.25 + 0.27 * x * x + (0.17 if i % 2 else -0.17) for i, x in enumerate(X)]
    M = [on(x, z) for x, z in zip(X, zz)]
    for i, (a, b) in enumerate(zip(M[:-1], M[1:])):
        f.sub(Cone(a, b, pick(0.27, 0.32) if 0 < i < len(M) - 2 else pick(0.2, 0.27)), k=0.04)
    for i in range(1, len(M) - 1, pick(1, 2)):
        x, z = X[i], -1.25 + 0.27 * X[i] ** 2
        o = A([rng.uniform(-0.08, 0.08), 0, pick(0.52, 0.6)])
        a, b = H.p((x, 0, z)) - H.R @ o, H.p((x, 0, z)) + H.R @ o
        y = max(-(H.R.T @ (M[i] - H.c))[1], 0.3) + 0.06
        P = [a - H.R @ A([0, y - 0.18, 0]), (a + b) / 2 - H.R @ A([0, y + 0.05, 0]), b - H.R @ A([0, y - 0.14, 0])]
        f.add(_limb(P, [pick(0.2, 0.44)] * 3, 4), k=0.03)


def _hat(f, rng):
    pick = config.fdm_pick
    T = HAT
    n1 = Noise2(1.4, 21)
    nt = pick(0.42, 0.7)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = [(X - T.c[0]) * T.R[0, i] + (Y - T.c[1]) * T.R[1, i] + (Z - T.c[2]) * T.R[2, i] for i in range(3)]
        r = np.sqrt(p[0] ** 2 + p[1] ** 2)
        a = np.arctan2(p[0], -p[1])
        q = np.clip((r - 1.9) / 2.8, 0, 1.3)
        sag = q ** 1.5 * (-0.95 * np.sin(a) ** 2 - 0.55 * (np.cos(a) < 0) * np.cos(a) ** 2 + 0.28 * np.sin(3 * a + 0.8)) + 0.05 * n1(p[0], p[1])
        k = a * 17 / (2 * math.pi)
        edge = 4.65 - 0.3 * np.abs((k % 1) - 0.5) - 0.25 * np.sin(4 * a + 1.0)
        for ac, dp, wd in ((0.95, 1.7, 0.17), (-2.2, 1.3, 0.2)):  # tears in the brim
            da = np.abs((a - ac + math.pi) % (2 * math.pi) - math.pi)
            edge = edge - pick(1.0, 0.7) * dp * np.clip(1 - da / wd, 0, 1)
        return smax(np.abs(p[2] - sag) - nt, r - edge, 0.15) * 0.7
    f.add(Func(fn, T.c - 5.3, T.c + 5.3), k=0.06)
    f.add(T.cone((0, 0, 0.1), (0, 0.1, 1.5), 2.05, 1.75), k=0.2)
    f.add(_limb([T.p(p) for p in ((0, 0.1, 1.3), (0.05, 0.3, 2.6), (0.35, 0.9, 3.8), (1.0, 1.9, 4.3), (1.6, 2.9, 3.9))], [1.75, 1.45, 1.05, 0.75, 0.45], 7), k=0.3)
    for z, y, r, tx in ((1.9, 0.15, 1.62, 12), (2.75, 0.4, 1.36, -14), (3.55, 0.85, 1.08, -30)):  # creases of the slouch
        f.add(Torus(T.p((0.1 * z - 0.1, y, z)), T.R @ rot_matrix(tx, 8, 0) @ A([0, 0, 1.0]), r, 0.2), k=0.25)
    _rope(f, [T.p((2.03 * math.sin(t), -2.03 * math.cos(t), 0.62)) for t in np.linspace(0, 2 * math.pi, 41)], pick(0.38, 0.5))
    _patch(f, f.surface_point(T.p((0, 0.2, 1.75)), T.R @ A([0.75, -1, 0.15]), 3.0), T.R @ _n(A([0.75, -1, 0.3])), 0.72, 0.62, 12)
    # crow feather and straw in the band
    _ribbon(f, [T.p(p) for p in ((-1.85, -0.5, 0.5), (-2.3, 0.0, 1.8), (-2.7, 0.8, 3.0), (-2.8, 1.7, 3.9))], [0.3, 0.6, 0.62, 0.25], pick(0.36, 0.57), T.R @ A([-1, -0.5, 0.2]))
    for a in (-2.6, -1.9, 1.9, 2.6):  # straw hair under the brim at the back and sides
        _tuft(f, HEAD.p((1.75 * math.sin(a), -1.75 * math.cos(a), 0.7)), HEAD.R @ A([math.sin(a), -math.cos(a), -0.9]), 6, 2.2, 0.8, rng, 0.5, 0.5)


# ------------------------------------------------------------------ crow
def _crow(f):
    pick = config.fdm_pick
    x = 8.3
    b = BAR[0] + (BAR[1] - BAR[0]) * (x - BAR[0][0]) / (BAR[1][0] - BAR[0][0])
    C = Local(b + A([0, 0.0, 1.75]), rot_matrix(0, 0, 38), 1.0)
    f.add(C.ell((0, 0.1, 0.35), (0.95, 1.65, 1.0), rot_matrix(-32, 0, 0)), k=0.1)
    f.add(C.cone((0, -0.75, 1.0), (0, -1.5, 1.95), 0.75, 0.62), k=0.3)
    f.add(C.sphere((0, -1.6, 2.05), 0.68), k=0.15)
    f.add(C.cone((0, -2.0, 2.2), (0, -3.3, 2.6), 0.42, pick(0.35, 0.57)), k=0.06)  # open beak
    f.add(C.cone((0, -1.95, 1.8), (0, -2.95, 1.4), 0.36, pick(0.35, 0.57)), k=0.06)
    for s in (-1, 1):
        if not config.FDM:
            f.sub(C.sphere((s * 0.62, -1.85, 2.25), 0.17), k=0.03)
        f.add(C.cone((s * 0.42, 0.05, -0.3), (s * 0.45, -0.1, -1.2), pick(0.36, 0.57)), k=0.1)
        for t in (-0.3, 0.3):
            f.add(C.cone((s * 0.45, -0.1, -1.05), (s * 0.45 + t, -0.75, -1.15), pick(0.35, 0.57)), k=0.05)
        # raised wing: overlapping flight feathers fanned from the wrist
        sh, wr = A([s * 0.75, -0.3, 0.9]), A([s * 2.0, -0.2, 2.5])
        f.add(C.cone(sh, wr, 0.55, 0.42), k=0.2)
        n = pick(6, 5)
        for i in range(n):
            u = i / (n - 1)
            o = sh + (wr - sh) * (1 - 0.75 * u)
            d = _n(A([s * (0.55 - 0.15 * u), 0.15 + 1.1 * u, 1.0 - 0.95 * u]))
            L = 3.0 - 0.9 * u
            _ribbon(f, [C.p(o), C.p(o + d * L * 0.55), C.p(o + d * L + A([0, 0.25, 0]))], [0.45, 0.55, 0.32], pick(0.36, 0.57), C.R @ A([s * 0.75, -0.75, -0.3]), n=4)
    for t in (-0.5, 0, 0.5):  # tail
        _ribbon(f, [C.p((t * 0.5, 1.1, -0.1)), C.p((t, 2.3, -0.55)), C.p((t * 1.5, 3.3, -0.8 - abs(t) * 0.1))], [0.4, 0.5, 0.42], pick(0.36, 0.57), C.R @ A([0, 0.2, 1]), n=4)


# ------------------------------------------------------------------ field
PUMP = A([6.2, -6.2, 1.55])


def _ground(seed, RT):
    n1, n2, n3 = Noise2(3.0, seed), Noise2(0.95, seed + 1), Noise2(0.42, seed + 2)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[:, :, 0], Y[:, :, 0]
        r = np.sqrt(x * x + y * y)
        u = x * math.cos(0.45) - y * math.sin(0.45) + 0.35 * n1(x, y)
        row = 0.5 + 0.5 * np.cos(2 * math.pi * (u - 0.3) / 3.7)
        t = 0.08 + 0.75 * row ** 0.8 + (0.13 + 0.12 * row) * n2(x, y) + 0.06 * n3(x, y)
        q = np.sqrt((x - 1.0) ** 2 + (y - 6.0) ** 2)
        t = t + 0.7 * np.exp(-(q / 1.9) ** 2)  # soil heaved up round the post
        flat = np.exp(-(((x - ANK[-1][0]) / 1.8) ** 2 + ((y - ANK[-1][1] + 0.8) / 2.6) ** 2) ** 2)
        t = t * (1 - flat) + 0.4 * flat
        t = np.maximum(t, 0.06) * np.clip((RT - r) / 1.1, 0, 1) ** 0.5
        return np.maximum(np.maximum(Z - t[:, :, None], -0.6 - Z), np.sqrt(X * X + Y * Y) - RT) * 0.75
    return Func(fn, (-RT, -RT, -0.7), (RT, RT, 2.4))


def _corn(f, x, y, z1, lean, leaves, rng, broken=None, cob=None):
    """Dead maize: jointed stalk, papery leaves arching over, a ragged or snapped top."""
    pick = config.fdm_pick
    b, t = A([x, y, -0.2]), A([x + lean[0], y + lean[1], z1])
    C = _curve([b, (b + t) / 2 + A([lean[1], -lean[0], 0]) * 0.12, t], 10)
    r = pick(0.48, 0.58)
    for p, q in zip(C[:-1], C[1:]):
        f.add(Cone(p, q, r), k=0.03)
    at = lambda z: A([np.interp(z, C[:, 2], C[:, i]) for i in range(3)])  # noqa: E731
    for z in np.arange(1.6, z1 - 0.3, 2.1):
        f.add(Torus(at(z), t - b, r, 0.2), k=0.12)
    for z, a, L in leaves:
        a = math.radians(a)
        o = A([math.cos(a), math.sin(a), 0])
        p = at(z)
        tw = A([-o[1], o[0], 0]) * rng.uniform(-0.6, 0.6)
        P = [p - A([0, 0, 0.7]), p + o * 0.55 + A([0, 0, 0.7]), p + o * L * 0.5 + A([0, 0, 1.0]), p + o * L * 0.82 + tw * 0.6 + A([0, 0, -0.3]), p + o * L + tw - A([0, 0, L * 0.6])]
        _ribbon(f, P, [0.5, 0.66, 0.72, 0.55, 0.31], pick(0.36, 0.57), o * 0.4 + A([0, 0, 1.0]))
    if broken is not None:  # snapped over, still hanging by its fibres
        a = math.radians(broken)
        o = A([math.cos(a), math.sin(a), 0])
        f.add(Sphere(t, r * 1.25), k=0.1)
        f.add(Cone(t, t + o * 1.8 - A([0, 0, 2.7]), r, pick(0.42, 0.58)), k=0.08)
        _ribbon(f, [t + o * 0.8 - A([0, 0, 1.2]), t + o * 2.1 - A([0, 0, 1.5]), t + o * 2.9 - A([0, 0, 3.0])], [0.5, 0.6, 0.31], pick(0.36, 0.57), o + A([0, 0, 1.0]))
    else:
        _tuft(f, t, t - b, 7, 1.9, 0.8, rng, 0.2, 0.3)
    if cob is not None:
        z, a = cob
        a = math.radians(a)
        o = A([math.cos(a), math.sin(a), 0])
        p = at(z)
        d = _n(o * 0.75 + A([0, 0, 1.0]))
        R = _frame(d)
        c = p + o * 0.5 + d * 1.5
        f.add(Ellipsoid(c, (0.72, 0.72, 1.7), R), k=0.1)
        if not config.FDM:
            for i in range(6):  # rows of kernels
                for j in range(9):
                    v = (j - 4) / 5.0
                    an = 2 * math.pi * i / 6 + (j % 2) * math.pi / 6
                    q = 0.72 * math.sqrt(1 - v * v)
                    f.add(Sphere(c + R @ A([q * math.cos(an), q * math.sin(an), 1.7 * v]), 0.23), k=0.03)
        for an in (0.4, 2.4, 4.4):  # husk peeled back
            q = R @ A([math.cos(an), math.sin(an), 0])
            _ribbon(f, [c - d * 1.7, c - d * 0.7 + q * 0.8, c + d * 0.4 + q * 1.15, c + d * 0.9 + q * 1.9], [0.4, 0.6, 0.5, 0.31], pick(0.36, 0.57), q, n=4)


def _pumpkin(f, rng):
    pick = config.fdm_pick
    c = PUMP
    R = rot_matrix(-14, 12, 0)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = [(X - c[0]) * R[0, i] + (Y - c[1]) * R[1, i] + (Z - c[2]) * R[2, i] for i in range(3)]
        r = np.sqrt(p[0] ** 2 + p[1] ** 2)
        a = np.arctan2(p[0], p[1])
        rib = 0.24 * (1 - np.abs(np.cos(a * 5.5)) ** 0.7) * np.clip(r / 1.2, 0, 1)
        dimple = 0.55 * np.exp(-(r / 0.75) ** 2) * (p[2] > 0)
        k = np.sqrt((r / 2.3) ** 2 + (p[2] / 1.85) ** 2)
        return ((k - 1) * 1.85 + rib + dimple) * 0.8
    f.add(Func(fn, c - 2.6, c + 2.6), k=0.12)
    top = c + R @ A([0, 0, 1.2])
    f.add(_limb([top, top + A([0.1, 0.1, 0.9]), top + A([-0.45, 0.35, 1.5])], [0.62, pick(0.46, 0.62), pick(0.5, 0.64)], 5), k=0.15)
    # vine over the furrows, two leaves
    V = _curve([top + A([-0.45, 0.35, 1.4]), c + A([-1.6, 1.4, 1.3]), c + A([-2.5, 2.4, -0.6]), c + A([-1.6, 4.6, -0.8]), c + A([0.6, 6.4, -0.8]), c + A([2.9, 7.6, -0.9])], 9)
    for a, b in zip(V[:-1], V[1:]):
        f.add(Cone(a, b, pick(0.36, 0.57)), k=0.05)
    for q, a, s in ((c + A([-0.9, 5.2, -0.5]), 150, 1.0), (c + A([1.6, 5.6, -0.5]), -20, 0.85)):
        a = math.radians(a)
        for da, L in ((0, 1.5), (0.8, 1.25), (-0.8, 1.25), (1.7, 0.9), (-1.7, 0.9)):
            o = A([math.cos(a + da), math.sin(a + da), 0.12])
            f.add(Ellipsoid(q + o * L * 0.5 * s, (0.62 * s, pick(0.36, 0.57), L * 0.75 * s), _frame(o)), k=0.12)


def build(seed=1036):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.085, 0.09))
    rng = np.random.default_rng(seed)
    RT = R_top - 0.2

    def clip(f):
        X, Y, Z = f.grid()
        f.d = np.maximum(f.d, np.maximum(np.sqrt(X * X + Y * Y) - (R_top - 0.05), -0.6 - Z)).astype(np.float32)
        return f

    f = Field((-11.7, -11.7, -0.7), (11.7, 11.7, 28.5), h)
    _legs(f, rng)
    _coat(f)
    _arms(f, rng)
    if not config.FDM:  # coarse cloth
        b = np.abs(f.d) < 0.3
        g = [np.broadcast_to(q, f.d.shape)[b] for q in f.grid()]
        f.d[b] += (0.045 * Noise3(0.5, seed + 7)(*g)).astype(np.float32)
    for o, d, w, hh, an in (((1.4, 0.0, 14.6), (0.75, -1.0, 0.0), 0.8, 0.95, 10), ((-1.6, 0.5, 15.2), (-0.7, 1.0, 0.1), 1.2, 1.1, -12),
                            (KNE[-1], (-0.35, -0.8, 0.5), 0.95, 0.9, 8), ((KNE[1] + ANK[1]) / 2, (0.9, -0.5, 0), 0.75, 0.8, 5)):
        d = _n(A(d, float))
        p = f.surface_point(o, d, 4.0)
        if p is not None:
            _patch(f, p, d, w, hh, an)
    # straw through the torn seams: chest, collar, shoulder, knee
    _tuft(f, A([-0.55, -2.0, 15.2]), (-0.35, -1.0, -0.15), 12, 2.5, 1.1, rng, 0.75, 0.5)
    for a in (-1.4, -0.7, 0.9, 1.7):
        _tuft(f, A([1.3 * math.sin(a), -1.5 - 1.0 * math.cos(a), 18.6]), (math.sin(a), -math.cos(a), 0.05), 5, 1.7, 0.8, rng, 0.45, 0.5)
    _tuft(f, SHO[-1] + A([-0.5, 0.3, 1.0]), (-0.5, 0.2, 1), 8, 1.4, 1.2, rng, 0.45)
    _tuft(f, KNE[1] + A([0.3, -1.0, 0.1]), (0.3, -1, 0), 9, 1.4, 1.2, rng, 0.45, 0.4)
    _cross(f, rng)
    _lashings(f, rng)
    _claws(f)
    _head(f, rng)
    _hat(f, rng)
    _crow(f)
    f.add(_ground(seed, RT))
    _corn(f, -7.0, 6.4, 11.5, (-0.6, 0.5), ((3.2, 185, 3.0), (5.4, 20, 3.4), (7.6, 215, 3.2), (9.6, 60, 2.6)), rng, cob=(6.2, 275))
    _corn(f, 6.6, 6.6, 9.6, (0.5, 0.2), ((2.8, 30, 2.6), (5.0, 235, 3.2), (7.2, 100, 2.8)), rng, broken=-10)
    _corn(f, -7.8, -2.6, 5.4, (-0.5, 0.4), ((2.0, 250, 3.0), (3.6, 100, 2.8)), rng, broken=205)
    _pumpkin(f, rng)
    global HEAD_TOP
    HEAD_TOP = float(HEAD.p((0, 0, 2.3))[2])
    f.fill_voids()
    m = clip(f).to_manifold()
    if config.QUALITY == "print":
        m = m.simplify(0.01)
    m = bevel_base(D) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", sorted(((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts), key=lambda q: q[0])[:-1])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the sack head above the base top (hat excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/scarecrow.py",
#  "items": [
#   {"id": "detail:scarecrow", "name": "Scarecrow", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.2, "preview": "dnd-minis/previews/detail/scarecrow.jpg", "hp": 36, "armor_class": 11, "challenge": 1.0, "stat_block": "Scarecrow (Monster Manual 2014)", "engraved": "HP 36",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["slashing"],
#     "environment": ["grassland", "ruins"],
#     "features": ["corn", "crow", "patched coat", "pumpkin", "sack head", "sickle claws", "stitched mouth", "straw"],
#     "gear": ["hat", "pole", "rope"],
#     "immunity": ["poison"],
#     "pose": ["tearing itself off its cross, claw raised"],
#     "race": ["scarecrow"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["horror"],
#     "vulnerability": ["fire"],
#     "weapons": ["sickle claws"]}}
#  ]}
# ///
